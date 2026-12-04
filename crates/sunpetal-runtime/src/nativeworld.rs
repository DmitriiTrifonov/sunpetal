//! Native map visibility, culling, drawing, stage animation, and map-zone helpers (K-231, step Э6,
//! `docs/NATIVE-WORLD.md`). Behind `SUNPETAL_NATIVE_WORLD=1` (also included under the `SUNPETAL_NATIVE=1`
//! umbrella; a comma-separated key list selects a subset for bisection).
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write32, mem_write8};

const MAP_ZONE_CUR: u32 = 0x0209_94AC + 0x1F; // i8 current map zone category
const SINCOS_TABLE: u32 = 0x0205_B1B8; // FX_SinCosTable_ (i16 sin, i16 cos pairs)
const PAD_STATE: u32 = 0x0206_B344; // +4: u16 held key mask
const TOUCH_WALK: u32 = 0x0207_862C; // +0x6C mode, +0x70 dx, +0x74 dy
const RUN_FLAGS: u32 = 0x0209_C9B4; // +0x68 bit 0x1000: fast run unlocked
const WALK_LOCK: u32 = 0x0206_B478; // != 0 zeroes hero velocity

const CHECK_MAP: u32 = 0x0202_5D89;
const SPHERES_HIT: u32 = 0x0201_DB89;
const VEC3_DOT_SAFE: u32 = 0x0201_FE79;
const VEC3_IS_ZERO: u32 = 0x0201_FED5;
const MAT22_MUL: u32 = 0x0201_FEF1;
const WRAP_ANGLE16: u32 = 0x0202_0245;
const HERO_WALK: u32 = 0x0202_9A55;
const CROSS2D: u32 = 0x0202_A075;
const SEG_INTERSECT: u32 = 0x0202_A0D5;
const AABB_FROM_8: u32 = 0x0202_A149;
const POINT_IN_AABB: u32 = 0x0202_A1AD;
const FRUSTUM_HITS: u32 = 0x0202_A1E1;
const MAP_DRAW: u32 = 0x0202_A3F9;
const BUILD_BOXES: u32 = 0x0202_A565;
const MAP_CULL: u32 = 0x0202_A649;
const MAP_STAGE_ANIM: u32 = 0x0202_AEDD;

// ARM / Thumb helpers kept on the ARM side (NitroSDK / G3D / water / soft-float)
const FX_DIV: u32 = 0x0200_293C; // ARM FX_Div (updates HW divider registers)
const VEC_DOT: u32 = 0x0200_2B7C; // ARM VEC_DotProduct (native under NATIVE_MATH)
const FX_ATAN2: u32 = 0x0200_3014; // ARM FX_Atan2
const AEABI_FDIV: u32 = 0x0201_87FC; // ARM soft-float division
const AEABI_F2IZ: u32 = 0x0201_8BB4; // ARM soft-float f32 -> i32
const AEABI_I2F: u32 = 0x0201_8BE8; // ARM soft-float i32 -> f32
const ANIM_SET: u32 = 0x0201_EF65; // Thumb G3D clip set (native under NATIVE_CHARS)
const ANIM_TICK: u32 = 0x0201_F1A1; // Thumb G3D clip tick (native under NATIVE_CHARS)
const MODEL_DRAW: u32 = 0x0201_F229; // Thumb G3D model draw
const G3D_BEGIN: u32 = 0x0201_F8ED; // Thumb G3D map pass begin
const SET_MOTION: u32 = 0x0202_8BC1; // Thumb char set motion (native under NATIVE_CHARS)
const G3D_RESET1: u32 = 0x0203_5B84; // ARM G3D state reset 1
const G3D_RESET2: u32 = 0x0203_8D94; // ARM G3D state reset 2
const WATER_PRE: u32 = 0x0205_3601; // Thumb water/env draw prep
const HINT_DRAW: u32 = 0x0205_41D1; // Thumb trigger hint draw

const SLOT_STRIDE: u32 = 0x794;
const CHAR_STRIDE: u32 = 0x1E80;
const AABB_NEG_INF: i32 = 0xE796_1000_u32 as i32; // -99999 << 12
const AABB_POS_INF: i32 = 0x1869_F000; // +99999 << 12

#[inline]
fn fx_mul(a: i32, b: i32) -> i32 {
    (((a as i64).wrapping_mul(b as i64).wrapping_add(0x800)) >> 12) as i32
}

#[inline]
unsafe fn ret(c: *mut Cpu, lr: u32) {
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
}

unsafe fn call(c: *mut Cpu, target: u32, ret_addr: u32, args: [u32; 4]) -> u32 {
    (*c).r[0] = args[0];
    (*c).r[1] = args[1];
    (*c).r[2] = args[2];
    (*c).r[3] = args[3];
    (*c).r[14] = ret_addr;
    crate::nativechar::spend(c, 1);
    crate::call(&mut *c, target);
    (*c).r[0]
}

/// Zone/lighting category of `map_id` (`0x02025D88`), compared with `[0x020994AC + 0x1F]` by `CHANGEMAP*`.
pub fn map_zone(map_id: i32) -> i32 {
    let mut z = 0;
    if matches!(map_id, 8 | 0x46 | 0x58 | 0x4E..=0x50 | 0x13..=0x3B) {
        z = 0;
    }
    if matches!(map_id, 0x43 | 0x53 | 3..=7 | 9..=0xC) {
        z = 1;
    }
    if matches!(map_id, 0x10 | 0x3C | 0x52 | 0x3E..=0x42 | 0x47..=0x49) {
        z = 2;
    }
    if matches!(map_id, 1 | 2 | 0xD | 0xE | 0x12 | 0x4D | 0x5B) {
        z = 3;
    }
    if matches!(map_id, 0x3D | 0x44 | 0x45 | 0x4A | 0x4B | 0x59 | 0x5A | 0x54..=0x57) {
        z = 4;
    }
    if map_id == 0xF {
        z = 5;
    }
    z
}

/// `0x02025D88(map_id) -> 0|1`: returns 1 if `map_id` belongs to a different zone category than current.
unsafe extern "C" fn check_map(c: *mut Cpu) {
    let lr = (*c).r[14];
    let z = map_zone((*c).r[0] as i32);
    let cur = mem_read8(c, MAP_ZONE_CUR) as i8 as i32;
    (*c).r[0] = u32::from(z != cur);
    ret(c, lr);
}

/// `0x0201FEF0(v2, mat22, out2)`: 2D fixed-point vector × 2×2 matrix.
pub fn mat22_mul_vec2(v: [i32; 2], m: [i32; 4]) -> [i32; 2] {
    [fx_mul(m[0], v[0]).wrapping_add(fx_mul(m[2], v[1])), fx_mul(m[1], v[0]).wrapping_add(fx_mul(m[3], v[1]))]
}

unsafe extern "C" fn mat22_mul_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let vp = (*c).r[0];
    let mp = (*c).r[1];
    let out = (*c).r[2];
    let v = [mem_read32(c, vp) as i32, mem_read32(c, vp + 4) as i32];
    let m = [mem_read32(c, mp) as i32, mem_read32(c, mp + 4) as i32, mem_read32(c, mp + 8) as i32, mem_read32(c, mp + 12) as i32];
    let r = mat22_mul_vec2(v, m);
    mem_write32(c, out, r[0] as u32);
    mem_write32(c, out + 4, r[1] as u32);
    crate::nativechar::spend(c, 4);
    ret(c, lr);
}

/// `0x0202A074(a, b, p)`: 2D cross product `((a - p) >> 3) × ((b - p) >> 3)` in fx32.
pub fn cross2d(a: [i32; 2], b: [i32; 2], p: [i32; 2]) -> i32 {
    let p1 = fx_mul(a[0].wrapping_sub(p[0]) >> 3, b[1].wrapping_sub(p[1]) >> 3);
    let p2 = fx_mul(a[1].wrapping_sub(p[1]) >> 3, b[0].wrapping_sub(p[0]) >> 3);
    p1.wrapping_sub(p2)
}

unsafe extern "C" fn cross2d_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let (ap, bp, pp) = ((*c).r[0], (*c).r[1], (*c).r[2]);
    let a = [mem_read32(c, ap) as i32, mem_read32(c, ap + 4) as i32];
    let b = [mem_read32(c, bp) as i32, mem_read32(c, bp + 4) as i32];
    let p = [mem_read32(c, pp) as i32, mem_read32(c, pp + 4) as i32];
    (*c).r[0] = cross2d(a, b, p) as u32;
    crate::nativechar::spend(c, 2);
    ret(c, lr);
}

/// `0x0202A0D4(a, b, p, q)`: strict 2D segment intersection test; returns `(intersects, arm_polls)`.
pub fn seg_intersect2d(a: [i32; 2], b: [i32; 2], p: [i32; 2], q: [i32; 2]) -> (bool, u32) {
    let c1 = cross2d(a, b, q);
    let c2 = cross2d(a, b, p);
    if fx_mul(c1 >> 3, c2 >> 3) >= 0 {
        return (false, 7);
    }
    let c3 = cross2d(p, q, a);
    let c4 = c3.wrapping_add(c2).wrapping_sub(c1);
    if fx_mul(c3 >> 3, c4 >> 3) >= 0 {
        return (false, 11);
    }
    (true, 11)
}

unsafe extern "C" fn seg_intersect_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let (ap, bp, pp, qp) = ((*c).r[0], (*c).r[1], (*c).r[2], (*c).r[3]);
    let a = [mem_read32(c, ap) as i32, mem_read32(c, ap + 4) as i32];
    let b = [mem_read32(c, bp) as i32, mem_read32(c, bp + 4) as i32];
    let p = [mem_read32(c, pp) as i32, mem_read32(c, pp + 4) as i32];
    let q = [mem_read32(c, qp) as i32, mem_read32(c, qp + 4) as i32];
    let (hit, polls) = seg_intersect2d(a, b, p, q);
    crate::nativechar::spend(c, polls);
    (*c).r[0] = u32::from(hit);
    ret(c, lr);
}

/// `0x0202A148(verts8, out_aabb)`: builds `[max_x, max_y, max_z, min_x, min_y, min_z]` from 8 vertices.
pub fn aabb_from_8(verts: &[[i32; 3]; 8]) -> [i32; 6] {
    let mut b = [AABB_NEG_INF, AABB_NEG_INF, AABB_NEG_INF, AABB_POS_INF, AABB_POS_INF, AABB_POS_INF];
    for v in verts {
        for axis in 0..3 {
            if b[axis] < v[axis] {
                b[axis] = v[axis];
            }
        }
        for axis in 0..3 {
            if b[3 + axis] > v[axis] {
                b[3 + axis] = v[axis];
            }
        }
    }
    b
}

unsafe extern "C" fn aabb_from_8_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let vp = (*c).r[0];
    let out = (*c).r[1];
    let mut verts = [[0i32; 3]; 8];
    for (i, v) in verts.iter_mut().enumerate() {
        let base = vp + (i as u32) * 12;
        v[0] = mem_read32(c, base) as i32;
        v[1] = mem_read32(c, base + 4) as i32;
        v[2] = mem_read32(c, base + 8) as i32;
    }
    let b = aabb_from_8(&verts);
    for (i, &val) in b.iter().enumerate() {
        mem_write32(c, out + (i as u32) * 4, val as u32);
    }
    crate::nativechar::spend(c, 7);
    ret(c, lr);
}

/// `0x0202A1AC(aabb, point)`: inclusive check `min <= pt <= max` on all three axes.
pub fn point_in_aabb(aabb: [i32; 6], pt: [i32; 3]) -> bool {
    aabb[3] <= pt[0] && pt[0] <= aabb[0] && aabb[4] <= pt[1] && pt[1] <= aabb[1] && aabb[5] <= pt[2] && pt[2] <= aabb[2]
}

unsafe fn point_in_aabb_mem(c: *mut Cpu, aabb_ptr: u32, pt_ptr: u32) -> bool {
    let aabb = [
        mem_read32(c, aabb_ptr) as i32,
        mem_read32(c, aabb_ptr + 4) as i32,
        mem_read32(c, aabb_ptr + 8) as i32,
        mem_read32(c, aabb_ptr + 12) as i32,
        mem_read32(c, aabb_ptr + 16) as i32,
        mem_read32(c, aabb_ptr + 20) as i32,
    ];
    let pt = [mem_read32(c, pt_ptr) as i32, mem_read32(c, pt_ptr + 4) as i32, mem_read32(c, pt_ptr + 8) as i32];
    point_in_aabb(aabb, pt)
}

unsafe extern "C" fn point_in_aabb_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let hit = point_in_aabb_mem(c, (*c).r[0], (*c).r[1]);
    (*c).r[0] = u32::from(hit);
    ret(c, lr);
}

/// `0x0202A1E0(cam, box8)`: tests XZ intersection between the camera's 2D view triangle and the slot's 4 base corners.
unsafe extern "C" fn frustum_hits_box(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (cam, box8) = ((*c).r[0], (*c).r[1]);
    (*c).r[13] = sp0.wrapping_sub(0x78);

    let div = call(c, FX_DIV, 0x0202_A1F9, [mem_read32(c, cam), mem_read32(c, cam + 4), 0, 0]) as i32;
    let far = 0x1E << 12;
    let half_w = fx_mul(div, far);
    crate::nativechar::spend(c, 1); // mul64

    let yaw_idx = ((mem_read16(c, cam + 0x6E) as i32) >> 4) as u32;
    let sin = mem_read16(c, SINCOS_TABLE + yaw_idx * 4) as i16 as i32;
    let cos = mem_read16(c, SINCOS_TABLE + yaw_idx * 4 + 2) as i16 as i32;
    let m = [cos, sin, sin.wrapping_neg(), cos];
    crate::nativechar::spend(c, 1); // bl 0x02000DC4 (MTX_Rot22_)

    let left = mat22_mul_vec2([half_w, far], m);
    let right = mat22_mul_vec2([half_w.wrapping_neg(), far], m);
    crate::nativechar::spend(c, 10); // 2 * (bl 0x0201FEF0 + 4 internal mul64)

    let eye = [mem_read32(c, cam + 0x14) as i32, mem_read32(c, cam + 0x1C) as i32];
    let tri = [eye, [left[0].wrapping_add(eye[0]), left[1].wrapping_add(eye[1])], [right[0].wrapping_add(eye[0]), right[1].wrapping_add(eye[1])]];
    let mut quad = [[0i32; 2]; 4];
    for (i, q) in quad.iter_mut().enumerate() {
        let base = box8 + (i as u32) * 12;
        q[0] = mem_read32(c, base) as i32;
        q[1] = mem_read32(c, base + 8) as i32;
    }
    crate::nativechar::spend(c, 3); // 3 back-edges of copy loop

    let mut found = 0u32;
    for t in 0..3 {
        let a = tri[t];
        let b = tri[(t + 2) % 3];
        for q in 0..4 {
            let p = quad[q];
            let r = quad[(q + 3) % 4];
            let (hit, polls) = seg_intersect2d(a, b, p, r);
            crate::nativechar::spend(c, 1 + polls);
            if hit {
                found = 1;
                break;
            }
            if q + 1 < 4 {
                crate::nativechar::spend(c, 1);
            }
        }
        if found != 0 {
            break;
        }
        if t + 1 < 3 {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[0] = found;
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// Builds the 8 box corners in the exact order written by `0x0202A564`.
pub fn box_corners(min: [i32; 3], ext: [i32; 3], scale: i32) -> [[i32; 3]; 8] {
    let x0 = scale.wrapping_mul(min[0]);
    let y0 = scale.wrapping_mul(min[1]);
    let z0 = scale.wrapping_mul(min[2]);
    let x1 = x0.wrapping_add(scale.wrapping_mul(ext[0]));
    let y1 = y0.wrapping_add(scale.wrapping_mul(ext[1]));
    let z1 = z0.wrapping_add(scale.wrapping_mul(ext[2]));
    [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]]
}

/// `0x0202A564(map)`: populates 8 box corners (`+0xC..+0x6B`), visibility flag (`+8`), and AABB (`+0x6C..+0x83`) for each map slot.
unsafe extern "C" fn build_slot_boxes(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    (*c).r[13] = sp0.wrapping_sub(0x28);

    let mut count = mem_read32(c, map) as i32;
    let mut i = 0i32;
    while i < count {
        let slot = map + (i as u32) * SLOT_STRIDE;
        let mdl = mem_read32(c, slot + 0x124);
        if mdl != 0 {
            let raw_scale = mem_read32(c, mdl + 0x1C);
            let f = call(c, AEABI_I2F, 0x0202_A595, [raw_scale, 0, 0, 0]);
            let f = call(c, AEABI_FDIV, 0x0202_A59B, [f, 0x4580_0000, 0, 0]);
            let s = call(c, AEABI_F2IZ, 0x0202_A59F, [f, 0, 0, 0]) as i32;
            let min = [mem_read16(c, mdl + 0x2C) as i16 as i32, mem_read16(c, mdl + 0x2E) as i16 as i32, mem_read16(c, mdl + 0x30) as i16 as i32];
            let ext = [mem_read16(c, mdl + 0x32) as i16 as i32, mem_read16(c, mdl + 0x34) as i16 as i32, mem_read16(c, mdl + 0x36) as i16 as i32];
            let corners = box_corners(min, ext, s);
            for (k, v) in corners.iter().enumerate() {
                let base = slot + 0x0C + (k as u32) * 12;
                mem_write32(c, base, v[0] as u32);
                mem_write32(c, base + 4, v[1] as u32);
                mem_write32(c, base + 8, v[2] as u32);
            }
            mem_write32(c, slot + 8, 1);
            let aabb = aabb_from_8(&corners);
            for (k, &val) in aabb.iter().enumerate() {
                mem_write32(c, slot + 0x6C + (k as u32) * 4, val as u32);
            }
            crate::nativechar::spend(c, 8); // bl 0x0202A148 + 7 internal loop polls
        }
        i += 1;
        count = mem_read32(c, map) as i32;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// Body of `0x0202A648(map)`: visibility pass over map slots (compatible with `nativecam::with_cull_camera`).
unsafe fn map_cull_body(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    (*c).r[13] = sp0.wrapping_sub(0x18);

    let mut count = mem_read32(c, map) as i32;
    let mut i = 0i32;
    while i < count {
        mem_write32(c, map + (i as u32) * SLOT_STRIDE + 8, 1);
        count = mem_read32(c, map) as i32;
        i += 1;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    i = 0;
    while i < count {
        let slot = map + (i as u32) * SLOT_STRIDE;
        let cam = mem_read32(c, map + 0xF30);
        let in_box = point_in_aabb_mem(c, slot + 0x6C, cam + 0x14);
        crate::nativechar::spend(c, 1); // bl 0x0202A1AC
        if in_box {
            mem_write32(c, slot + 8, 1);
        } else {
            let cam2 = mem_read32(c, map + 0xF30);
            let hit = call(c, FRUSTUM_HITS, 0x0202_A69D, [cam2, slot + 0x0C, 0, 0]);
            if hit != 0 {
                mem_write32(c, slot + 8, 1);
            }
        }
        i += 1;
        count = mem_read32(c, map) as i32;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

unsafe extern "C" fn map_cull(c: *mut Cpu) {
    crate::nativecam::with_cull_camera(c, |c| map_cull_body(c));
}

#[inline]
unsafe fn anm_frame_count_fx(c: *mut Cpu, slot: u32) -> u32 {
    let anm = mem_read32(c, slot + 0x130);
    let hdr = mem_read32(c, anm + 8);
    mem_read16(c, hdr + 4) << 12
}

/// `0x0202A3F8(map)`: runs visibility, advances map slot animations, draws slots and trigger hint.
unsafe extern "C" fn map_draw(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    (*c).r[13] = sp0.wrapping_sub(0x18);

    if mem_read32(c, map + 0x4454) != 0 {
        call(c, WATER_PRE, 0x0202_A40B, [1, 0, 0, 0]);
    }
    call(c, MAP_CULL, 0x0202_A411, [map, 0, 0, 0]);
    call(c, G3D_BEGIN, 0x0202_A415, [0, 0, 0, 0]);
    call(c, G3D_RESET1, 0x0202_A419, [0, 0, 0, 0]);
    call(c, G3D_RESET2, 0x0202_A41D, [0, 0, 0, 0]);

    let mut count = mem_read32(c, map) as i32;
    let mut i = 0i32;
    while i < count {
        let slot = map + (i as u32) * SLOT_STRIDE;
        let ctrl = slot + 0x84;
        if mem_read32(c, slot + 0xCC) != 0 && mem_read32(c, slot + 8) != 0 {
            let mode = mem_read8(c, slot + 0x790);
            if mode != 0 {
                let flag = mem_read32(c, slot + 0x794);
                if flag == 1 {
                    if mode == 1 && mem_read32(c, slot + 0x798) > mem_read32(c, slot + 0xBC) {
                        let f = mem_read32(c, slot + 0xBC).wrapping_add(0x1000);
                        mem_write32(c, slot + 0xBC, f);
                    }
                    if mem_read8(c, slot + 0x790) == 2 && mem_read32(c, slot + 0x798) < mem_read32(c, slot + 0xBC) {
                        let f = mem_read32(c, slot + 0xBC).wrapping_sub(0x1000);
                        mem_write32(c, slot + 0xBC, f);
                    }
                }
                let flag2 = mem_read32(c, slot + 0x794);
                if flag2 == 2 {
                    if mem_read8(c, slot + 0x790) == 1 {
                        let limit = anm_frame_count_fx(c, slot).wrapping_sub(0x1000) as i32;
                        let cur = mem_read32(c, slot + 0xBC) as i32;
                        if cur < limit {
                            mem_write32(c, slot + 0xBC, cur.wrapping_add(0x1000) as u32);
                        }
                    }
                    if mem_read8(c, slot + 0x790) == 2 {
                        let cur = mem_read32(c, slot + 0xBC) as i32;
                        if cur > 0 {
                            mem_write32(c, slot + 0xBC, cur.wrapping_sub(0x1000) as u32);
                        }
                    }
                }
                if mem_read32(c, slot + 0x794) == 0 && mem_read8(c, slot + 0x790) == 1 {
                    let f = mem_read32(c, slot + 0xBC).wrapping_add(0x1000);
                    mem_write32(c, slot + 0xBC, f);
                }
                call(c, ANIM_TICK, 0x0202_A52D, [ctrl, 0, 0, 0]);
            }
            call(c, MODEL_DRAW, 0x0202_A533, [ctrl, 0, 0, 0]);
        }
        i += 1;
        count = mem_read32(c, map) as i32;
        if i < count {
            crate::nativechar::spend(c, 1);
        }
    }

    call(c, G3D_RESET1, 0x0202_A547, [0, 0, 0, 0]);
    call(c, G3D_RESET2, 0x0202_A54B, [0, 0, 0, 0]);
    call(c, HINT_DRAW, 0x0202_A553, [map + 0xF38, 0, 0, 0]);

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0202AEDC(map, mode, flag, frame, [sp]=anim_slot)`: starts/sets a stage animation on slot 0.
unsafe extern "C" fn map_stage_anim(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let map = (*c).r[0];
    let mode = (*c).r[1] as u8;
    let flag = (*c).r[2];
    let frame = (*c).r[3];
    let anim_slot = mem_read32(c, sp0);
    (*c).r[13] = sp0.wrapping_sub(0x18);

    mem_write8(c, map + 0x790, mode as u32);
    mem_write32(c, map + 0x794, flag);
    call(c, ANIM_SET, 0x0202_AEFD, [map + 0x84, anim_slot, 1, 0]);

    let limit = if mode == 1 && flag == 2 { anm_frame_count_fx(c, map).wrapping_sub(1) } else { frame << 12 };
    mem_write32(c, map + 0x798, limit);

    let start_frame = if mode == 2 { anm_frame_count_fx(c, map) } else { 0 };
    mem_write32(c, map + 0xBC, start_frame);

    if flag == 3 {
        mem_write32(c, map + 0x794, 1);
        mem_write32(c, map + 0xBC, frame << 12);
        let end_fx = anm_frame_count_fx(c, map).wrapping_sub(1);
        mem_write32(c, map + 0x798, end_fx);
    }

    if mem_read8(c, map + 0x790) == 0 {
        call(c, ANIM_TICK, 0x0202_AF6F, [map + 0x84, 0, 0, 0]);
    }

    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02020244(angle)`: wraps an angle into `[0, 0x10000)` using the exact bit sequence of the ARM Thumb routine.
pub fn wrap_angle16(a: u32) -> u32 {
    let sign = a >> 31;
    let mut r = (a << 16).wrapping_sub(sign).rotate_right(16).wrapping_add(sign) as i32;
    if r >= 0x10000 {
        r = r.wrapping_sub(0x10000);
    }
    if r < 0 {
        r = r.wrapping_add(0x10000);
    }
    if r < 0 {
        r = r.wrapping_neg();
    }
    r as u32
}

/// Converts `FX_Atan2` output (fx12 radians) to u16 angle exactly like `0x02029B6A`/`0x02029CF2`.
pub fn atan2_to_u16(a: i32) -> u32 {
    let prod = (a as i64).wrapping_mul(0x0000_28BE_60DB_9391_i64);
    let hi = (prod >> 32) as u32;
    let cf = ((a as u32) >> 30) & 1;
    let r1 = hi.wrapping_add(0x800).wrapping_add(cf);
    (r1 << 4) >> 16
}

unsafe extern "C" fn wrap_angle16_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = wrap_angle16((*c).r[0]);
    ret(c, lr);
}

unsafe extern "C" fn vec3_is_zero_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = (*c).r[0];
    let zero = mem_read32(c, p) == 0 && mem_read32(c, p + 4) == 0 && mem_read32(c, p + 8) == 0;
    (*c).r[0] = u32::from(zero);
    ret(c, lr);
}

unsafe extern "C" fn vec3_dot_safe_hook(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (a, b) = ((*c).r[0], (*c).r[1]);
    if a == 0 || b == 0 {
        (*c).r[0] = 0;
        ret(c, lr);
        return;
    }
    (*c).r[13] = sp0.wrapping_sub(8);
    let d = call(c, VEC_DOT, 0x0201_FE8B, [a, b, 0, 0]);
    (*c).r[0] = d;
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x0201DB88(p1, r1, p2, r2)`: 3D sphere-sphere overlap test with per-axis `FX_Div` early-out.
unsafe extern "C" fn spheres_hit_hook(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (p1, r1, p2, r2) = ((*c).r[0], (*c).r[1] as i32, (*c).r[2], (*c).r[3] as i32);
    (*c).r[13] = sp0.wrapping_sub(0x30);

    let r_sum = r1.wrapping_add(r2);
    let r_sum_sq = fx_mul(r_sum, r_sum);
    crate::nativechar::spend(c, 1); // blx 0x0201929C

    let diff = if p2 != 0 && p1 != 0 {
        crate::nativechar::spend(c, 2); // bl 0x0201FDC4 + blx 0x02002AE0
        [
            (mem_read32(c, p2) as i32).wrapping_sub(mem_read32(c, p1) as i32),
            (mem_read32(c, p2 + 4) as i32).wrapping_sub(mem_read32(c, p1 + 4) as i32),
            (mem_read32(c, p2 + 8) as i32).wrapping_sub(mem_read32(c, p1 + 8) as i32),
        ]
    } else {
        crate::nativechar::spend(c, 1);
        [0, 0, 0]
    };

    const DIV_RETS: [u32; 3] = [0x0201_DBC5, 0x0201_DBE1, 0x0201_DBFD];
    for axis in 0..3 {
        let mut d = diff[axis];
        if d < 0 {
            d = d.wrapping_neg();
        }
        let q = call(c, FX_DIV, DIV_RETS[axis], [d as u32, r_sum_sq as u32, 0, 0]) as i32;
        if q > (10 << 12) {
            (*c).r[0] = 0;
            (*c).r[13] = sp0;
            ret(c, lr);
            return;
        }
    }

    let d2 = fx_mul(diff[2], diff[2]);
    let d0 = fx_mul(diff[0], diff[0]);
    let d1 = fx_mul(diff[1], diff[1]);
    crate::nativechar::spend(c, 3); // 3 * blx 0x0201929C
    let dist_sq = d2.wrapping_add(d0.wrapping_add(d1));

    (*c).r[0] = u32::from(dist_sq <= r_sum_sq);
    (*c).r[13] = sp0;
    ret(c, lr);
}

/// `0x02029A54(hero, npc_count, npcs)`: DS hero movement, camera-relative heading, walk/run clips, and NPC/camera sphere blocks.
unsafe extern "C" fn hero_walk_tick(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let (hero, npc_count, npcs) = ((*c).r[0], (*c).r[1] as i32, (*c).r[2]);
    let sp = sp0.wrapping_sub(0x78);
    (*c).r[13] = sp;

    mem_write32(c, hero + 0x1E84, 1);
    let saved_yaw = mem_read32(c, hero + 0x4C);
    let mut dir_angle = 0u32;
    let mut slow_walk = 0u32;
    let mut keep_dir = 0u32;
    let mut touch_active = 0u32;
    let mut moved_input = 0u32;
    let special_char_map = u32::from(mem_read32(c, hero + 0x5C) == 0x19 && mem_read32(c, hero + 0x0C) == 0x48);

    if mem_read32(c, hero + 0x8F4) == 0 {
        let cam = mem_read32(c, hero + 0x1E88);
        if mem_read32(c, cam + 0x9C) != 0 {
            let cur_idx = mem_read32(c, cam + 0xA0);
            if cur_idx != 0xFFFF_FFFF && cur_idx != mem_read32(c, hero + 0x1E8C) {
                keep_dir = 1;
            }
        }
    }

    if mem_read32(c, hero + 0x1E9C) == 0 {
        let touch_mode = mem_read32(c, TOUCH_WALK + 0x6C);
        if touch_mode == 0 {
            let keys = mem_read16(c, PAD_STATE + 4);
            let up = keys & 0x40 != 0;
            let down = keys & 0x80 != 0;
            let left = keys & 0x20 != 0;
            let right = keys & 0x10 != 0;
            if up && left {
                dir_angle = 0xFFFF_E000;
            } else if up && right {
                dir_angle = 0x2000;
            } else if up {
                dir_angle = 0;
            } else if down && left {
                dir_angle = 0xFFFF_A000;
            } else if down && right {
                dir_angle = 0x6000;
            } else if down {
                dir_angle = 0x8000;
            } else if left {
                dir_angle = 0xFFFF_C000;
            } else if right {
                dir_angle = 0x4000;
            } else {
                mem_write32(c, hero + 0x1E84, 0);
            }
            if mem_read32(c, hero + 0x1E94) != dir_angle && keep_dir != 0 {
                keep_dir = 0;
            }
            if mem_read32(c, hero + 0x1E84) == 0 {
                keep_dir = 0;
                mem_write32(c, hero + 0x1E94, 0xFFFF_FFFF);
            } else {
                mem_write32(c, hero + 0x1E94, dir_angle);
            }
        } else {
            if touch_mode == 1 {
                slow_walk = 1;
            }
            let tx = mem_read32(c, TOUCH_WALK + 0x70);
            let ty = 0u32.wrapping_sub(mem_read32(c, TOUCH_WALK + 0x74));
            let a = call(c, FX_ATAN2, 0x0202_9B6B, [tx, ty, 0, 0]) as i32;
            dir_angle = atan2_to_u16(a);
            crate::nativechar::spend(c, 1); // blx 0x0201929C
            touch_active = 1;
            mem_write32(c, hero + 0x1E84, 1);
            if mem_read32(c, hero + 0x1E90) != dir_angle && keep_dir != 0 {
                keep_dir = 0;
            }
            mem_write32(c, hero + 0x1E90, dir_angle);
        }

        if mem_read32(c, hero + 0x8F4) != 0 {
            keep_dir = 0;
            mem_write32(c, hero + 0x1E94, 0xFFFF_FFFF);
            mem_write32(c, hero + 0x1E90, 0xFFFF_FFFF);
        }
        if mem_read32(c, hero + 0x1E7C) != 0 && keep_dir != 0 {
            keep_dir = 0;
        }
        let step_cnt = if mem_read32(c, hero + 0x1E84) != 0 { mem_read32(c, hero + 0x1E80).wrapping_add(1) } else { 0 };
        mem_write32(c, hero + 0x1E80, step_cnt);

        let vel_zero = mem_read32(c, hero + 0x24) == 0 && mem_read32(c, hero + 0x28) == 0 && mem_read32(c, hero + 0x2C) == 0;
        crate::nativechar::spend(c, 1); // bl 0x0201FED4
        if vel_zero && mem_read32(c, hero + 0x1E7C) == 0 {
            keep_dir = 0;
        }

        if mem_read32(c, hero + 0x1E84) == 0 && mem_read32(c, hero + 0x8F4) == 0 {
            if mem_read32(c, hero + 0x160) != 0 {
                call(c, SET_MOTION, 0x0202_9DFF, [hero, 1, 0, 1]);
            }
            mem_write32(c, hero + 0x24, 0);
            mem_write32(c, hero + 0x2C, 0);
            mem_write32(c, hero + 0x28, 0);
        } else {
            let map_id = mem_read32(c, hero + 0x0C) as i32;
            if (0x1E..=0x20).contains(&map_id) || (0x25..=0x3B).contains(&map_id) || map_id == 0x58 {
                if mem_read32(c, hero + 0x5C) == 2 {
                    if touch_active == 0 && slow_walk != 0 {
                        slow_walk = 0;
                    }
                } else {
                    mem_write32(c, hero + 0x1E80, 0);
                    slow_walk = 1;
                }
            }

            let speed: i32;
            if mem_read32(c, hero + 0x8F4) == 0 {
                let keys = mem_read16(c, PAD_STATE + 4);
                if (keys & 2) != 0 || slow_walk != 0 {
                    if special_char_map != 0 {
                        call(c, SET_MOTION, 0x0202_9C5D, [hero, 1, 3, 1]);
                    } else {
                        call(c, SET_MOTION, 0x0202_9C6B, [hero, 1, 1, 1]);
                    }
                    speed = 0x112;
                    moved_input = 1;
                } else if (mem_read32(c, RUN_FLAGS + 0x68) & 0x1000) != 0 && ((keys & 0x200) != 0 || (keys & 0x100) != 0) {
                    if special_char_map != 0 {
                        call(c, SET_MOTION, 0x0202_9C9B, [hero, 1, 4, 1]);
                    } else {
                        call(c, SET_MOTION, 0x0202_9CA9, [hero, 0, 2, 1]);
                    }
                    speed = 0x666;
                    moved_input = 1;
                } else {
                    if special_char_map != 0 {
                        call(c, SET_MOTION, 0x0202_9CC3, [hero, 1, 4, 1]);
                    } else {
                        call(c, SET_MOTION, 0x0202_9CD1, [hero, 0, 2, 1]);
                    }
                    speed = 0x333;
                    moved_input = 1;
                }

                dir_angle = wrap_angle16(dir_angle);
                crate::nativechar::spend(c, 1); // bl 0x02020244
                let cam = mem_read32(c, hero + 0x1E88);
                let dx = mem_read32(c, cam + 0x20).wrapping_sub(mem_read32(c, cam + 0x14));
                let dz = mem_read32(c, cam + 0x28).wrapping_sub(mem_read32(c, cam + 0x1C));
                let cam_a = call(c, FX_ATAN2, 0x0202_9CF3, [dx, dz, 0, 0]) as i32;
                let cam_yaw = atan2_to_u16(cam_a);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
                let yaw = wrap_angle16(cam_yaw.wrapping_sub(dir_angle));
                crate::nativechar::spend(c, 1); // bl 0x02020244
                mem_write32(c, hero + 0x4C, yaw);
            } else {
                call(c, SET_MOTION, 0x0202_9D1B, [hero, 0, 2, 1]);
                speed = 0x333;
            }

            if mem_read32(c, hero + 0x8F4) == 0 && keep_dir != 0 {
                mem_write32(c, hero + 0x4C, saved_yaw);
            }
            if mem_read32(c, hero + 0x8F4) != 0 || keep_dir == 0 || moved_input != 0 {
                let idx1 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                let sin = mem_read16(c, SINCOS_TABLE + idx1 * 4) as i16 as i32;
                mem_write32(c, hero + 0x24, fx_mul(sin, speed) as u32);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
                let idx2 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                let cos = mem_read16(c, SINCOS_TABLE + idx2 * 4 + 2) as i16 as i32;
                mem_write32(c, hero + 0x2C, fx_mul(cos, speed) as u32);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
            }
            mem_write32(c, hero + 0x28, 0);
        }
    }

    // NPC and camera sphere blocking checks (`L_02029E06`)
    let hero_r = ((mem_read32(c, npcs + 0x44) as i32) >> 1) as u32;
    let next_ptr = sp + 0x54;
    let nx = mem_read32(c, hero + 0x18).wrapping_add(mem_read32(c, hero + 0x24));
    let ny = mem_read32(c, hero + 0x1C).wrapping_add(mem_read32(c, hero + 0x28));
    let nz = mem_read32(c, hero + 0x20).wrapping_add(mem_read32(c, hero + 0x2C));
    mem_write32(c, next_ptr, nx);
    mem_write32(c, next_ptr + 4, ny);
    mem_write32(c, next_ptr + 8, nz);

    if npc_count > 0 {
        for i in 0..npc_count {
            let npc = npcs.wrapping_add((i as u32).wrapping_mul(CHAR_STRIDE));
            let mut npc_r = (mem_read32(c, npc + 0x44) as i32) >> 1;
            let kind = mem_read32(c, npc + 0x5C);
            if kind == 0x33 || kind == 0x34 {
                npc_r = (((npc_r as i64) << 15).wrapping_add(0x800) >> 12) as i32;
            }
            if (0x3B..=0x3D).contains(&kind) {
                npc_r = fx_mul(npc_r, 0x3000);
                crate::nativechar::spend(c, 1); // blx 0x0201929C
            }
            if mem_read32(c, npc + 0x54) != 0 && mem_read32(c, hero + 0x0C) == mem_read32(c, npc + 0x0C) {
                let hit = call(c, SPHERES_HIT, 0x0202_9E95, [next_ptr, hero_r, npc + 0x18, npc_r as u32]);
                if hit != 0 {
                    let idx1 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                    let sin = mem_read16(c, SINCOS_TABLE + idx1 * 4) as i16 as i32;
                    let idx2 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                    let cos = mem_read16(c, SINCOS_TABLE + idx2 * 4 + 2) as i16 as i32;
                    mem_write32(c, sp + 0x48, sin as u32);
                    mem_write32(c, sp + 0x4C, 0);
                    mem_write32(c, sp + 0x50, cos as u32);
                    mem_write32(c, sp + 0x3C, mem_read32(c, npc + 0x18).wrapping_sub(mem_read32(c, hero + 0x18)));
                    mem_write32(c, sp + 0x40, mem_read32(c, npc + 0x1C).wrapping_sub(mem_read32(c, hero + 0x1C)));
                    mem_write32(c, sp + 0x44, mem_read32(c, npc + 0x20).wrapping_sub(mem_read32(c, hero + 0x20)));
                    let dot = call(c, VEC3_DOT_SAFE, 0x0202_9F0F, [sp + 0x48, sp + 0x3C, 0, 0]) as i32;
                    if dot > 0 {
                        mem_write32(c, hero + 0x24, 0);
                        mem_write32(c, hero + 0x2C, 0);
                    }
                    break;
                }
            }
            if i + 1 < npc_count {
                crate::nativechar::spend(c, 1); // loop back-edge
            }
        }
    }

    if mem_read32(c, hero + 0x8F4) == 0 {
        let cam = mem_read32(c, hero + 0x1E88);
        let cam_data = mem_read32(c, cam + 0x9C);
        if cam_data != 0 {
            let cam_idx = mem_read32(c, cam + 0xA0);
            if cam_idx != 0xFFFF_FFFF {
                let rec_list = mem_read32(c, cam_data + 0x0C);
                let cam_mode = mem_read32(c, rec_list + cam_idx.wrapping_mul(0x44) + 0x24);
                if cam_mode == 0 || cam_mode == 2 {
                    let cx = mem_read32(c, cam + 0xEC);
                    let cz = mem_read32(c, cam + 0xF4);
                    mem_write32(c, sp + 0x30, cx);
                    mem_write32(c, sp + 0x34, ny);
                    mem_write32(c, sp + 0x38, cz);
                    let cam_r = if mem_read32(c, hero + 0x0C) == 0x52 { 0x666 } else { 0xA66 };
                    let hit = call(c, SPHERES_HIT, 0x0202_9F89, [next_ptr, hero_r, sp + 0x30, cam_r]);
                    if hit != 0 {
                        let idx1 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                        let sin = mem_read16(c, SINCOS_TABLE + idx1 * 4) as i16 as i32;
                        let idx2 = ((mem_read32(c, hero + 0x4C) as i32) >> 4) as u32;
                        let cos = mem_read16(c, SINCOS_TABLE + idx2 * 4 + 2) as i16 as i32;
                        mem_write32(c, sp + 0x24, sin as u32);
                        mem_write32(c, sp + 0x28, 0);
                        mem_write32(c, sp + 0x2C, cos as u32);
                        mem_write32(c, sp + 0x18, cx.wrapping_sub(mem_read32(c, hero + 0x18)));
                        mem_write32(c, sp + 0x1C, ny.wrapping_sub(mem_read32(c, hero + 0x1C)));
                        mem_write32(c, sp + 0x20, cz.wrapping_sub(mem_read32(c, hero + 0x20)));
                        let dot = call(c, VEC3_DOT_SAFE, 0x0202_9FF7, [sp + 0x24, sp + 0x18, 0, 0]) as i32;
                        if dot > 0 {
                            mem_write32(c, hero + 0x24, 0);
                            mem_write32(c, hero + 0x2C, 0);
                        }
                    }
                }
                if mem_read32(c, WALK_LOCK) != 0 {
                    mem_write32(c, hero + 0x24, 0);
                    mem_write32(c, hero + 0x28, 0);
                    mem_write32(c, hero + 0x2C, 0);
                }
            }
        }
    }

    (*c).r[13] = sp0;
    ret(c, lr);
    #[cfg(feature = "debug-tools")]
    crate::nativewalk::after_hero_tick(c);
}

const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("checkmap", CHECK_MAP, check_map),
    ("spheres", SPHERES_HIT, spheres_hit_hook),
    ("vec_dot", VEC3_DOT_SAFE, vec3_dot_safe_hook),
    ("vec_zero", VEC3_IS_ZERO, vec3_is_zero_hook),
    ("mat22", MAT22_MUL, mat22_mul_hook),
    ("wrap_ang", WRAP_ANGLE16, wrap_angle16_hook),
    ("herowalk", HERO_WALK, hero_walk_tick),
    ("cross2d", CROSS2D, cross2d_hook),
    ("seg2d", SEG_INTERSECT, seg_intersect_hook),
    ("aabb", AABB_FROM_8, aabb_from_8_hook),
    ("in_aabb", POINT_IN_AABB, point_in_aabb_hook),
    ("frustum", FRUSTUM_HITS, frustum_hits_box),
    ("boxes", BUILD_BOXES, build_slot_boxes),
    ("cull", MAP_CULL, map_cull),
    ("mapdraw", MAP_DRAW, map_draw),
    ("stageanim", MAP_STAGE_ANIM, map_stage_anim),
];

/// Whether `SUNPETAL_NATIVE_WORLD` (or the `SUNPETAL_NATIVE` umbrella) requests any world/map hooks.
pub fn enabled() -> bool {
    match std::env::var("SUNPETAL_NATIVE_WORLD") {
        Ok(v) if v == "0" || v.is_empty() => false,
        Ok(_) => true,
        Err(_) => crate::nativeflag::all(),
    }
}

/// Installs the selected world/map native hooks (`SUNPETAL_NATIVE_WORLD=1` or comma-separated keys).
pub fn install() -> usize {
    let raw = std::env::var("SUNPETAL_NATIVE_WORLD").ok();
    let pick: Option<Vec<&str>> = match raw.as_deref() {
        Some("1") => None,
        Some(s) if !s.is_empty() && s != "0" => Some(s.split(',').collect()),
        Some(_) => return 0,
        None if crate::nativeflag::all() => None,
        None => return 0,
    };
    let mut n = 0;
    crate::machine(|m| {
        for &(name, addr, f) in ALL {
            if pick.as_ref().is_none_or(|p| p.contains(&name)) {
                m.override_fn(9, addr, f);
                n += 1;
            }
        }
    });
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_zone_covers_all_arm_branches() {
        assert_eq!(map_zone(0), 0);
        assert_eq!(map_zone(8), 0);
        assert_eq!(map_zone(46), 0);
        assert_eq!(map_zone(78), 0);
        assert_eq!(map_zone(3), 1);
        assert_eq!(map_zone(12), 1);
        assert_eq!(map_zone(67), 1);
        assert_eq!(map_zone(83), 1);
        assert_eq!(map_zone(16), 2);
        assert_eq!(map_zone(62), 2);
        assert_eq!(map_zone(82), 2);
        assert_eq!(map_zone(1), 3);
        assert_eq!(map_zone(18), 3);
        assert_eq!(map_zone(91), 3);
        assert_eq!(map_zone(61), 4);
        assert_eq!(map_zone(85), 4);
        assert_eq!(map_zone(90), 4);
        assert_eq!(map_zone(15), 5);
    }

    #[test]
    fn seg_intersect2d_matches_crossing_and_parallel_cases() {
        let a = [0, 0];
        let b = [16 << 12, 16 << 12];
        let p = [0, 16 << 12];
        let q = [16 << 12, 0];
        assert_eq!(seg_intersect2d(a, b, p, q), (true, 11));
        // disjoint on one side: early exit with 7 polls
        let p2 = [0, 20 << 12];
        let q2 = [4 << 12, 24 << 12];
        assert_eq!(seg_intersect2d(a, b, p2, q2), (false, 7));
        // straddles first line, misses second line: 11 polls
        let p3 = [20 << 12, 24 << 12];
        let q3 = [24 << 12, 20 << 12];
        assert_eq!(seg_intersect2d(a, b, p3, q3), (false, 11));
    }

    #[test]
    fn box_corners_and_aabb_roundtrip() {
        let corners = box_corners([-2, 0, -4], [6, 10, 8], 4096);
        let aabb = aabb_from_8(&corners);
        assert_eq!(aabb, [4 * 4096, 10 * 4096, 4 * 4096, -2 * 4096, 0, -4 * 4096]);
        assert!(point_in_aabb(aabb, [0, 5 * 4096, 0]));
        assert!(point_in_aabb(aabb, [-2 * 4096, 0, -4 * 4096]));
        assert!(!point_in_aabb(aabb, [4 * 4096 + 1, 0, 0]));
    }

    #[test]
    fn mat22_rotates_90_degrees() {
        // cos=0, sin=4096 -> [0, 4096, -4096, 0]
        let m = [0, 4096, -4096, 0];
        assert_eq!(mat22_mul_vec2([4096, 0], m), [0, 4096]);
        assert_eq!(mat22_mul_vec2([0, 4096], m), [-4096, 0]);
    }

    #[test]
    fn wrap_angle16_matches_arm_boundaries() {
        assert_eq!(wrap_angle16(0), 0);
        assert_eq!(wrap_angle16(0x4000), 0x4000);
        assert_eq!(wrap_angle16(0x10000), 0);
        assert_eq!(wrap_angle16(0x1_2345), 0x2345);
        assert_eq!(wrap_angle16((-1i32) as u32), 0xFFFF);
        assert_eq!(wrap_angle16((-0x2000i32) as u32), 0xE000);
        assert_eq!(wrap_angle16((-0x10000i32) as u32), 0);
        assert_eq!(wrap_angle16((-0x10001i32) as u32), 0xFFFF);
    }

    #[test]
    fn atan2_to_u16_converts_cardinal_angles() {
        // 0 rad -> 0, pi/2 (~6434) -> ~0x4000, pi (~12868) -> ~0x8000, -pi/2 (~-6434) -> ~0xC000
        assert_eq!(atan2_to_u16(0), 0);
        assert!((atan2_to_u16(6434) as i32 - 0x4000).abs() <= 2);
        assert!((atan2_to_u16(12868) as i32 - 0x8000).abs() <= 4);
        assert!((atan2_to_u16(-6434) as i32 - 0xC000).abs() <= 2);
    }
}
