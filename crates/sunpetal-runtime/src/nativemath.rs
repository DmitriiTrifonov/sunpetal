//! The game's vector math as host code (K-231, step Э5.2, `docs/NATIVE-ENGINE-PLAN.md`): `VEC_DotProduct`
//! `0x02002B7C`, `VEC_CrossProduct` `0x02002BB8`, `VEC_Normalize` `0x02002C9C` and `MTX_LookAt` `0x02001E1C` of the
//! NitroSDK, and the game's projection of a point to the screen `0x0203948C` (the camera follows the hero by it),
//! behind `SUNPETAL_NATIVE_MATH=1`. Fixed point 1.19.12 as the ARM code: 64-bit products that wrap, `+0x800`
//! and the shift by 12. The normalisation asks the DS divider and square root, as the game does, through their
//! registers: the results and what is left in them are the same.
use crate::abi::Cpu;
use crate::services::{mem_read32, mem_write16, mem_write32};

pub type V = [i32; 3];

const DOT: u32 = 0x0200_2B7C;
const CROSS: u32 = 0x0200_2BB8;
const NORMALIZE: u32 = 0x0200_2C9C;
const LOOKAT: u32 = 0x0200_1E1C;
const PROJECT: u32 = 0x0203_948C;
/// The view (4×3) and the projection (4×4) the game keeps for the 3D engine, and the viewport word (x1, y1, x2, y2).
pub(crate) const VIEW: u32 = 0x0207_1108;
const PROJ: u32 = 0x0207_10C4;
const VIEWPORT: u32 = 0x0207_10BC + 0xA0;

/// `(a·b + 0x800) >> 12`, the sum wrapping in 64 bits as `smull`/`smlal`.
pub fn dot(a: V, b: V) -> i32 {
    let s = (0..3).fold(0i64, |s, i| s.wrapping_add((a[i] as i64).wrapping_mul(b[i] as i64)));
    (s.wrapping_add(0x800) >> 12) as i32
}

pub fn cross(a: V, b: V) -> V {
    let m = |x: i32, y: i32, z: i32, w: i32| ((x as i64 * y as i64).wrapping_sub(z as i64 * w as i64).wrapping_add(0x800) >> 12) as i32;
    [m(a[1], b[2], a[2], b[1]), m(a[2], b[0], a[0], b[2]), m(a[0], b[1], a[1], b[0])]
}

/// The normalised vector from the divider's quotient `q = 2^56 / |v|²` and the root `s = √(4|v|²)`, as the game puts them together.
pub fn normalize_with(v: V, q: u64, s: u32) -> V {
    let t = q.wrapping_mul(s as i32 as i64 as u64);
    v.map(|x| ((((t.wrapping_mul(x as i64 as u64)) >> 32) as i32).wrapping_add(0x1000)) >> 13)
}

/// `VEC_Normalize` without the machine: the divider and root as `nds/system.rs` gives them (no register is touched).
pub fn normalize_host(v: V) -> V {
    let l = (0..3).fold(0i64, |s, i| s.wrapping_add(v[i] as i64 * v[i] as i64));
    let q = if l == 0 { u64::MAX } else { ((1i64 << 56) / l) as u64 };
    let s = ((4 * l as u64) as f64).sqrt() as u64;
    let s = (s.saturating_sub(2)..s + 3).filter(|r| r * r <= 4 * l as u64).max().unwrap_or(0);
    normalize_with(v, q, s as u32)
}

unsafe fn read_v(c: *mut Cpu, a: u32) -> V {
    [mem_read32(c, a) as i32, mem_read32(c, a + 4) as i32, mem_read32(c, a + 8) as i32]
}

unsafe fn write_v(c: *mut Cpu, a: u32, v: V) {
    for (i, x) in v.iter().enumerate() {
        mem_write32(c, a + 4 * i as u32, *x as u32);
    }
}

/// `VEC_Normalize` on the machine: the same register writes in the same order (the divider 64/64 of `2^56` by
/// `|v|²`, the 64-bit root of `4|v|²`), then the results read back.
unsafe fn normalize_m(c: *mut Cpu, v: V) -> V {
    let l = (0..3).fold(0i64, |s, i| s.wrapping_add(v[i] as i64 * v[i] as i64)) as u64;
    mem_write16(c, 0x0400_0280, 2);
    mem_write32(c, 0x0400_0290, 0);
    mem_write32(c, 0x0400_0294, 0x0100_0000);
    mem_write32(c, 0x0400_0298, l as u32);
    mem_write32(c, 0x0400_029C, (l >> 32) as u32);
    mem_write16(c, 0x0400_02B0, 1);
    mem_write32(c, 0x0400_02B8, (l as u32) << 2);
    mem_write32(c, 0x0400_02BC, ((l >> 32) as u32) << 2 | (l as u32) >> 30);
    let s = mem_read32(c, 0x0400_02B4);
    let q = mem_read32(c, 0x0400_02A0) as u64 | (mem_read32(c, 0x0400_02A4) as u64) << 32;
    normalize_with(v, q, s)
}

/// The view matrix (4×3, by columns as `MTX_MULT_4x3` takes it) of `MTX_LookAt(eye, up, target)`, `norm` the
/// normalisation (the machine's, or a host one in tests).
pub fn look_at(eye: V, up: V, target: V, mut norm: impl FnMut(V) -> V) -> [i32; 12] {
    let z = norm([eye[0].wrapping_sub(target[0]), eye[1].wrapping_sub(target[1]), eye[2].wrapping_sub(target[2])]);
    let x = norm(cross(up, z));
    let y = cross(z, x);
    let d = |a: V| dot(eye, a).wrapping_neg();
    [x[0], y[0], z[0], x[1], y[1], z[1], x[2], y[2], z[2], d(x), d(y), d(z)]
}

/// `(Σ a_i·b_i) >> 12`, the low word, as `smull`/`smlal` and `lsr`/`orr` leave it (no rounding).
fn mac(a: [i32; 3], b: [i32; 3]) -> i32 {
    ((0..3).fold(0i64, |s, i| s.wrapping_add(a[i] as i64 * b[i] as i64)) >> 12) as i32
}

/// The clip coordinates of `p` through the view `m` (4×3) and the projection `pr` (4×4): x, y and w.
pub fn clip(p: V, m: &[i32; 12], pr: &[i32; 16]) -> (i32, i32, i32) {
    let v: V = std::array::from_fn(|i| mac(p, [m[i], m[3 + i], m[6 + i]]).wrapping_add(m[9 + i]));
    let row = |k: usize| mac(v, [pr[k], pr[4 + k], pr[8 + k]]).wrapping_add(pr[12 + k]);
    (row(0), row(1), row(3))
}

/// A clip coordinate over w as the game takes it: `q = 2^44 / w` from the divider, the product rounded at bit 31,
/// `+0x1000` and halved towards zero — the screen's 0…0x1000.
pub fn ndc(q: u64, c: i32) -> i32 {
    let t = q.wrapping_mul(c as i64 as u64).wrapping_add(0x8000_0000);
    let v = ((t >> 32) as i32).wrapping_add(0x1000);
    v.wrapping_add((v as u32 >> 31) as i32) >> 1
}

/// The pixel of `(sx, sy)` (0…0x1000) in the viewport `(x1, y1, x2, y2)`, y from the top: what the game hands back.
pub fn pixel(sx: i32, sy: i32, vp: [i32; 4]) -> (i32, i32) {
    let x = vp[0].wrapping_add((vp[2].wrapping_sub(vp[0]).wrapping_mul(sx).wrapping_add(0x800)) >> 12);
    let y = (0xBF - vp[1]).wrapping_sub((vp[3].wrapping_sub(vp[1]).wrapping_mul(sy).wrapping_add(0x800)) >> 12);
    (x, y)
}

unsafe fn ret(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
}

unsafe extern "C" fn dot_fn(c: *mut Cpu) {
    (*c).r[0] = dot(read_v(c, (*c).r[0]), read_v(c, (*c).r[1])) as u32;
    ret(c);
}

unsafe extern "C" fn cross_fn(c: *mut Cpu) {
    let v = cross(read_v(c, (*c).r[0]), read_v(c, (*c).r[1]));
    write_v(c, (*c).r[2], v);
    ret(c);
}

unsafe extern "C" fn normalize_fn(c: *mut Cpu) {
    let v = normalize_m(c, read_v(c, (*c).r[0]));
    write_v(c, (*c).r[1], v);
    ret(c);
}

unsafe extern "C" fn look_at_fn(c: *mut Cpu) {
    let r = (*c).r;
    let m = look_at(read_v(c, r[0]), read_v(c, r[1]), read_v(c, r[2]), |v| normalize_m(c, v));
    for (i, x) in m.iter().enumerate() {
        mem_write32(c, r[3] + 4 * i as u32, *x as u32);
    }
    (*c).r[0] = m[11] as u32;
    crate::nativechar::spend(c, 7); // its seven calls
    ret(c);
    if crate::nativecam::HOOKED.load(std::sync::atomic::Ordering::Relaxed) {
        crate::nativecam::after(c);
    }
}

/// `0x0203948C(point, &x, &y)`: the point's pixel on the screen; 0 if it is inside the view (0…0x1000 both ways),
/// -1 if not. The divider gets `2^44 / w` (64/32) the way the game asks it.
unsafe extern "C" fn project_fn(c: *mut Cpu) {
    let (p, ox, oy) = ((*c).r[0], (*c).r[1], (*c).r[2]);
    let m: [i32; 12] = std::array::from_fn(|i| mem_read32(c, VIEW + 4 * i as u32) as i32);
    let pr: [i32; 16] = std::array::from_fn(|i| mem_read32(c, PROJ + 4 * i as u32) as i32);
    let (x, y, w) = clip(read_v(c, p), &m, &pr);
    mem_write16(c, 0x0400_0280, 1);
    mem_write32(c, 0x0400_0290, 0);
    mem_write32(c, 0x0400_0294, 0x1000);
    mem_write32(c, 0x0400_0298, w as u32);
    mem_write32(c, 0x0400_029C, 0);
    let q = mem_read32(c, 0x0400_02A0) as u64 | (mem_read32(c, 0x0400_02A4) as u64) << 32;
    let (sx, sy) = (ndc(q, x), ndc(q, y));
    let inside = (0..=0x1000).contains(&sx) && (0..=0x1000).contains(&sy);
    let vp = mem_read32(c, VIEWPORT);
    let (px, py) = pixel(sx, sy, [vp & 0xFF, vp >> 8 & 0xFF, vp >> 16 & 0xFF, vp >> 24].map(|b| b as i32));
    mem_write32(c, ox, px as u32);
    mem_write32(c, oy, py as u32);
    (*c).r[0] = if inside { 0 } else { u32::MAX };
    crate::nativechar::spend(c, 4); // its four calls
    ret(c);
}

pub fn wanted() -> bool {
    crate::nativeflag::on("SUNPETAL_NATIVE_MATH")
}

pub fn install() {
    crate::machine(|m| {
        m.override_fn(9, DOT, dot_fn);
        m.override_fn(9, CROSS, cross_fn);
        m.override_fn(9, NORMALIZE, normalize_fn);
        m.override_fn(9, LOOKAT, look_at_fn);
        m.override_fn(9, PROJECT, project_fn);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::normalize_host as norm;

    #[test]
    fn unit_vectors_stay_and_others_come_to_one() {
        assert_eq!(norm([0, 4096, 0]), [0, 4096, 0]);
        assert_eq!(norm([0, 0, -100]), [0, 0, -4096]);
        let n = norm([3 * 4096, 4 * 4096, 0]);
        assert!((n[0] - 2458).abs() <= 1 && (n[1] - 3277).abs() <= 1, "{:?}", n);
        assert_eq!(dot([4096, 0, 0], [4096, 0, 0]), 4096);
        assert_eq!(cross([4096, 0, 0], [0, 4096, 0]), [0, 0, 4096]);
    }

    #[test]
    fn the_middle_of_the_view_is_the_middle_of_the_screen() {
        // w = 1.0: q = 2^44 / 4096 = 2^32; x = y = 0 → the middle (0x800), pixel (128, 95) of the full screen
        let q = 1u64 << 32;
        assert_eq!((ndc(q, 0), ndc(q, 4096), ndc(q, -4096)), (0x800, 0x1000, 0));
        assert_eq!(pixel(0x800, 0x800, [0, 0, 255, 191]), (128, 95)); // 191 − (191·0x800 + 0x800) >> 12
        assert_eq!(pixel(0, 0, [0, 0, 255, 191]), (0, 191));
        let m = [4096, 0, 0, 0, 4096, 0, 0, 0, 4096, 0, 0, 0];
        let pr = [4096, 0, 0, 0, 0, 4096, 0, 0, 0, 0, 4096, 0, 0, 0, 0, 4096];
        assert_eq!(clip([100, 200, 300], &m, &pr), (100, 200, 4096));
    }

    #[test]
    fn the_view_of_c02_01_is_the_one_the_game_built() {
        // eye, up, target of the room at C02_01 and the matrix ARM left in 0x02071108 (`docs/NATIVE-CAMERA.md`)
        let m = look_at([-4915, 6554, -15225], [0, 4096, 0], [4218, 7121, -9134], norm);
        // the rotation's columns are unit vectors, and the eye lands at the origin
        for k in 0..3 {
            let l: i64 = (0..3).map(|i| (m[3 * i + k] as i64).pow(2)).sum();
            assert!((l - 4096 * 4096).abs() < 4096 * 8, "column {} {:?}", k, m);
        }
        assert_eq!(m[3], 0, "x has no y: {:?}", m); // x ⟂ up (x is m[0], m[3], m[6])
    }
}
