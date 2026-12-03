//! The game's camera as host state (K-231, step Э5.3, `docs/NATIVE-ENGINE-PLAN.md`): the type `Camera` is the camera
//! object (on the heap, C02_01 `0x022A3118`; fields in `docs/NATIVE-CAMERA.md` §Э5.1, §Э5.3, §Э5.4), its first 0x114
//! bytes: the fields known by name, the rest as raw words. Who moves it: in free walking the set-up `0x02026D8C` every
//! tick (mode 2: the target follows the hero), in the script's pieces the script step's camera motion `0x02047780`
//! (`MOVECAMERA*`, `CHARFOCUS*`); `0x02026088` builds the view from it (`MTX_LookAt` into `0x02071108`, four times a
//! tick). Behind `SUNPETAL_NATIVE_CAMSTATE=1` an observer reads it after the set-up and after every view, writes it
//! back (the game goes on from the host's copy), counts the round trips that lost a word and the views that are not
//! `LookAt` of the state read, and hashes the object and the view of every one (two runs with the same hash saw the
//! same camera at every view). Not under the `SUNPETAL_NATIVE` umbrella: it changes nothing.
//!
//! Behind `SUNPETAL_NATIVE_CAMERA=1` (Э5.4.1) the set-up's mode 2 with following (record flag 4) is host code; the
//! other modes go to the game's body. `MTX_LookAt`, the projection `0x0203948C` and the copy `0x02009624` are the
//! game's functions (native themselves under `SUNPETAL_NATIVE_MATH`), called with the stack frame and return
//! addresses the ARM code has; the safe points are its own.
use crate::abi::Cpu;
use crate::nativemath::{look_at, normalize_host, V, VIEW};
use crate::services::{mem_read32, mem_write32};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The scene's set-up of the camera (Thumb), called by the world set-up `0x02027740`.
const SETUP: u32 = 0x0202_6D8D;
/// The view from the camera (Thumb): `LookAt(this + 0x14, this + 0x2C, this + 0x20)` into the game's view.
const BUILD_VIEW: u32 = 0x0202_6089;
const LOOKAT: u32 = 0x0200_1E1C;
const PROJECT: u32 = 0x0203_948C;
const COPY: u32 = 0x0200_9624;
/// The 3D engine's copy of the camera (eye, up, target at `+0x40…+0x63`) and its flags word (`+0x7C`, bits 0xE8 —
/// the matrices to build again).
const G3_CAMERA: u32 = 0x0207_12BC;
const G3_FLAGS: u32 = 0x0207_113C + 0x7C;

/// The object's bytes the type covers: up to the word at `+0x110` (read by `0x02046915`); `+0x104…+0x10F` is the
/// following offset.
pub const SIZE: u32 = 0x114;
const WORDS: usize = SIZE as usize / 4;
/// The word index of each named field (`+offset / 4`).
const EYE: usize = 0x14 / 4;
const TARGET: usize = 0x20 / 4;
const UP: usize = 0x2C / 4;
const SCENE: usize = 0x74 / 4;
const MAP: usize = 0x98 / 4;
const RECORDS: usize = 0x9C / 4;
const RECORD: usize = 0xA0 / 4;
const PREV_EYE: usize = 0xEC / 4;
const PREV_TARGET: usize = 0xF8 / 4;
const FOLLOW: usize = 0x104 / 4;

/// The camera object (fixed point 1.19.12 unless said). `raw` holds every word; the named fields are views of their
/// words and win over `raw` when written back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Camera {
    /// sin and cos of half the field of view (`G3_Perspective`'s input): C02_01 2048, 3547 (60°).
    pub fov_sin: i32,
    pub fov_cos: i32,
    pub aspect: i32,
    pub near: i32,
    pub far: i32,
    pub eye: V,
    pub target: V,
    pub up: V,
    /// The scene state (`[+0x8F4]` ≠ 0 forces mode −1).
    pub scene: u32,
    pub map: u32,
    /// The table of camera records (`[[+0x9C]+0xC]`, 0x44 bytes each) and the current one's index.
    pub records: u32,
    pub record: u32,
    /// Last tick's eye and target (the smoothing's).
    pub prev_eye: V,
    pub prev_target: V,
    /// What the set-up adds to the previous target in mode 2 (`+0x104`).
    pub follow: V,
    /// All words, the unnamed ones (`+0x38…+0x73`, `+0x78…+0x97`, `+0xA4…+0xEB`, `+0x110`) kept as they are.
    pub raw: [u32; WORDS],
}

impl Camera {
    pub fn from_words(w: &[u32; WORDS]) -> Camera {
        let i = |k: usize| w[k] as i32;
        let v = |k: usize| [i(k), i(k + 1), i(k + 2)];
        Camera {
            fov_sin: i(0),
            fov_cos: i(1),
            aspect: i(2),
            near: i(3),
            far: i(4),
            eye: v(EYE),
            target: v(TARGET),
            up: v(UP),
            scene: w[SCENE],
            map: w[MAP],
            records: w[RECORDS],
            record: w[RECORD],
            prev_eye: v(PREV_EYE),
            prev_target: v(PREV_TARGET),
            follow: v(FOLLOW),
            raw: *w,
        }
    }

    pub fn to_words(&self) -> [u32; WORDS] {
        let mut w = self.raw;
        for (k, x) in [self.fov_sin, self.fov_cos, self.aspect, self.near, self.far].into_iter().enumerate() {
            w[k] = x as u32;
        }
        for (at, v) in [(EYE, self.eye), (TARGET, self.target), (UP, self.up), (PREV_EYE, self.prev_eye), (PREV_TARGET, self.prev_target), (FOLLOW, self.follow)] {
            for (k, x) in v.into_iter().enumerate() {
                w[at + k] = x as u32;
            }
        }
        for (at, x) in [(SCENE, self.scene), (MAP, self.map), (RECORDS, self.records), (RECORD, self.record)] {
            w[at] = x;
        }
        w
    }

    /// The view `MTX_LookAt(eye, up, target)` gives (4×3, as the game keeps it at `0x02071108`).
    pub fn view(&self) -> [i32; 12] {
        look_at(self.eye, self.up, self.target, normalize_host)
    }
}

unsafe fn read_words(c: *mut Cpu, obj: u32) -> [u32; WORDS] {
    std::array::from_fn(|k| mem_read32(c, obj.wrapping_add(4 * k as u32)))
}

/// Writes `cam` into the object at `obj`.
pub(crate) unsafe fn write(c: *mut Cpu, obj: u32, cam: &Camera) {
    for (k, x) in cam.to_words().into_iter().enumerate() {
        mem_write32(c, obj.wrapping_add(4 * k as u32), x);
    }
}

/// The record's mode (`+0x24`, the set-up's branch), −1 when the scene forces it.
pub(crate) unsafe fn mode(c: *mut Cpu, cam: &Camera) -> i32 {
    if cam.scene != 0 && mem_read32(c, cam.scene + 0x8F4) != 0 {
        return -1;
    }
    let table = mem_read32(c, cam.records + 0xC);
    mem_read32(c, table + 0x44 * cam.record + 0x24) as i32
}

static SETUPS: AtomicU64 = AtomicU64::new(0);
static VIEWS: AtomicU64 = AtomicU64::new(0);
static LOST: AtomicU64 = AtomicU64::new(0);
static VIEW_OTHER: AtomicU64 = AtomicU64::new(0);
static MOVED: AtomicU64 = AtomicU64::new(0);
static OBJECT: AtomicU64 = AtomicU64::new(0);
static LAST: std::sync::Mutex<Option<[u32; WORDS]>> = std::sync::Mutex::new(None);
static MODES: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
static HASH: AtomicU64 = AtomicU64::new(0xCBF2_9CE4_8422_2325);
static NATIVE: AtomicU64 = AtomicU64::new(0);
static FOLLOWS: AtomicU64 = AtomicU64::new(0);

/// FNV-1a over the words, folded into `HASH`.
fn fold(words: impl Iterator<Item = u32>) {
    let mut h = HASH.load(Relaxed);
    for w in words {
        for b in w.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01B3);
        }
    }
    HASH.store(h, Relaxed);
}

/// The object read into `Camera`, written back and read again: a word that is not the same is a loss.
unsafe fn round_trip(c: *mut Cpu, obj: u32) -> Camera {
    let before = read_words(c, obj);
    let cam = Camera::from_words(&before);
    write(c, obj, &cam);
    OBJECT.store(obj as u64, Relaxed);
    if read_words(c, obj) != before {
        LOST.fetch_add(1, Relaxed);
    }
    let mut last = LAST.lock().unwrap();
    if last.is_some_and(|l| l != before) {
        MOVED.fetch_add(1, Relaxed);
    }
    *last = Some(before);
    fold(before.into_iter());
    cam
}

unsafe extern "C" fn after_setup(c: *mut Cpu) {
    let cam = round_trip(c, crate::services::after_entry()[0]);
    SETUPS.fetch_add(1, Relaxed);
    let m = mode(c, &cam);
    if (-1..=5).contains(&m) {
        MODES[(m + 1) as usize].fetch_add(1, Relaxed);
    }
}

/// After a view: the state round-trips, and the view the game left is `LookAt` of it.
unsafe extern "C" fn after_view(c: *mut Cpu) {
    let cam = round_trip(c, crate::services::after_entry()[0]);
    VIEWS.fetch_add(1, Relaxed);
    let view: [i32; 12] = std::array::from_fn(|i| mem_read32(c, VIEW + 4 * i as u32) as i32);
    fold(view.iter().map(|x| *x as u32));
    if view != cam.view() {
        VIEW_OTHER.fetch_add(1, Relaxed);
    }
}

/// The counters since start: set-ups and views seen, round trips that lost a word, views that are not the state's
/// `LookAt`, round trips that found the object changed since the last one, the last object's address, the set-ups in
/// each mode (−1…5), the hash of the objects and views seen, the set-ups done by host code (`SUNPETAL_NATIVE_CAMERA`).
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "debug-tools", derive(serde::Serialize))]
pub struct Summary {
    pub setups: u64,
    pub views: u64,
    pub lost: u64,
    pub view_other: u64,
    pub moved: u64,
    pub object: u32,
    pub modes: [u64; 7],
    pub hash: String,
    pub native: u64,
    /// Of `native`, the ones with following (record flag 4).
    pub follows: u64,
}

pub fn summary() -> Summary {
    Summary {
        setups: SETUPS.load(Relaxed),
        views: VIEWS.load(Relaxed),
        lost: LOST.load(Relaxed),
        view_other: VIEW_OTHER.load(Relaxed),
        moved: MOVED.load(Relaxed),
        object: OBJECT.load(Relaxed) as u32,
        modes: std::array::from_fn(|i| MODES[i].load(Relaxed)),
        hash: format!("{:016X}", HASH.load(Relaxed)),
        native: NATIVE.load(Relaxed),
        follows: FOLLOWS.load(Relaxed),
    }
}

pub fn wanted() -> bool {
    std::env::var("SUNPETAL_NATIVE_CAMSTATE").is_ok_and(|v| v == "1")
}

pub fn install() {
    crate::machine(|m| {
        m.after_fn(9, SETUP, after_setup);
        m.after_fn(9, BUILD_VIEW, after_view);
    });
}

// ---- Э5.4.1: the set-up's mode 2 as host code ----

use crate::nativechar::spend;

unsafe fn rv(c: *mut Cpu, a: u32) -> V {
    [mem_read32(c, a) as i32, mem_read32(c, a + 4) as i32, mem_read32(c, a + 8) as i32]
}

unsafe fn wv(c: *mut Cpu, a: u32, v: V) {
    for (i, x) in v.into_iter().enumerate() {
        mem_write32(c, a + 4 * i as u32, x as u32);
    }
}

fn add(a: V, b: V) -> V {
    [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1]), a[2].wrapping_add(b[2])]
}

fn sub(a: V, b: V) -> V {
    [a[0].wrapping_sub(b[0]), a[1].wrapping_sub(b[1]), a[2].wrapping_sub(b[2])]
}

/// `(a·b + 0x800) >> 12` in 64 bits, the low word (`0x0201929C` and the shifts after it).
fn mul_fx(a: i32, b: i32) -> i32 {
    ((a as i64).wrapping_mul(b as i64).wrapping_add(0x800) >> 12) as i32
}

/// A call of the game's function at `key` from the return address `ret` (Thumb, bit 0), its safe point first.
unsafe fn call(c: *mut Cpu, key: u32, ret: u32, args: [u32; 4]) -> u32 {
    for (i, a) in args.into_iter().enumerate() {
        (*c).r[i] = a;
    }
    (*c).r[14] = ret;
    spend(c, 1);
    crate::call(&mut *c, key);
    (*c).r[0]
}

/// The view from `eye` (`obj + 0x14`), `up` (`obj + 0x2C`) and the target at `tgt`: the 3D engine's copy of the
/// camera, `MTX_LookAt` into the game's view, the engine's matrices marked to build again.
unsafe fn look(c: *mut Cpu, obj: u32, tgt: u32, ret: u32) {
    let (eye, up, t) = (rv(c, obj + 0x14), rv(c, obj + 0x2C), rv(c, tgt));
    wv(c, G3_CAMERA + 0x40, eye);
    wv(c, G3_CAMERA + 0x4C, up);
    wv(c, G3_CAMERA + 0x58, t);
    call(c, LOOKAT, ret, [obj + 0x14, obj + 0x2C, tgt, VIEW]);
    mem_write32(c, G3_FLAGS, mem_read32(c, G3_FLAGS) & !0xE8);
}

/// The hero's place on the screen through the view just built: 0, or −1 when it is out of the view.
unsafe fn project(c: *mut Cpu, sp: u32, ret: u32) -> i32 {
    call(c, PROJECT, ret, [sp + 0x90, sp + 8, sp + 4, (*c).r[3]]) as i32
}

/// Mode 2 with following (`0x02026ECC…0x020271D6`): the target is tried shifted towards the hero (the scene's
/// sub-mode `[scene + 0x160]` 1/3 or 2/4 decides how), and when the hero is still out of the middle of the screen
/// the previous target eases towards him by 0x19A/0x1000 a tick.
unsafe fn follow(c: *mut Cpu, obj: u32, sc: u32) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    // push {r4, r5, r6, r7, lr}; sub sp, #0x9C
    for (i, r) in [4, 5, 6, 7, 14].into_iter().enumerate() {
        mem_write32(c, sp0.wrapping_sub(20) + 4 * i as u32, (*c).r[r]);
    }
    let sp = sp0.wrapping_sub(20 + 0x9C);
    (*c).r[13] = sp;
    let (prev, off) = (obj + 0xF8, obj + 0x104);
    spend(c, 1);
    wv(c, sp + 0x84, add(rv(c, prev), rv(c, off)));
    spend(c, 2);
    let d = sub(rv(c, sc + 0x24), rv(c, off));
    wv(c, sp + 0x6C, d);
    look(c, obj, sp + 0x84, 0x0202_6F2D);
    call(c, COPY, 0x0202_6F43, [sc + 0x18, sp + 0x90, 12, (*c).r[3]]);
    mem_write32(c, sp + 0x94, mem_read32(c, sp + 0x94).wrapping_add(mem_read32(c, sc + 0x40)));
    project(c, sp, 0x0202_6F57);
    let mode = mem_read32(c, sc + 0x160);
    let mut moved = false;
    if matches!(mode, 1..=4) {
        spend(c, 1);
        wv(c, sp + 0x84, add(rv(c, sp + 0x84), d));
        let (l, p) = if mode & 1 == 1 { (0x0202_6FA7, 0x0202_6FBB) } else { (0x0202_7051, 0x0202_7065) };
        look(c, obj, sp + 0x84, l);
        project(c, sp, p);
        let x = mem_read32(c, sp + 8) as i32;
        let near = x <= 0x6C || (0x94..=0xFF).contains(&x);
        if near && mode & 1 == 1 {
            wv(c, prev, rv(c, sp + 0x84)); // stores, no call
        } else {
            spend(c, 1);
            let to = add(rv(c, prev), rv(c, off));
            let lift = if near { 0 } else { mem_read32(c, sc + 0x28) as i32 };
            wv(c, prev, [to[0], to[1].wrapping_add(lift), to[2]]);
        }
        moved = near;
    }
    look(c, obj, obj + 0x20, 0x0202_70E1);
    if project(c, sp, 0x0202_710B) == -1 {
        call(c, COPY, 0x0202_7121, [sc + 0x18, prev, 12, (*c).r[3]]);
        mem_write32(c, obj + 0xFC, mem_read32(c, obj + 0xFC).wrapping_add(mem_read32(c, sc + 0x40)));
    }
    if !moved {
        let (x, y) = (mem_read32(c, sp + 8) as i32, mem_read32(c, sp + 4) as i32);
        let off_x = x < 0x76 || (x > 0x8A && x < 0xFF);
        let off_y = y <= 0x44 || (0x80..=0xC4).contains(&y);
        if off_x || off_y {
            spend(c, 2);
            let diff = sub(rv(c, sp + 0x90), rv(c, prev));
            wv(c, sp + 0x78, diff);
            let p = rv(c, prev);
            let mut to = p;
            for i in 0..3 {
                spend(c, 1);
                to[i] = p[i].wrapping_add(mul_fx(diff[i], 0x19A));
                mem_write32(c, prev + 4 * i as u32, to[i] as u32);
            }
        }
    }
    (*c).r[13] = sp0;
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
    NATIVE.fetch_add(1, Relaxed);
}

const ATAN2: u32 = 0x0200_3014;
const ROT_Y33: u32 = 0x0200_0F55;
const MULT_VEC33: u32 = 0x0200_15D8;
const DIV: u32 = 0x0201_92EC;
/// `FX_SinCosTable_`: (sin, cos) s16 pairs, 4096 steps.
const SIN_COS: u32 = 0x0205_B1B8;
/// π in 1.19.12.
const PI: i32 = 0x3243;

/// The yaw step of mode 2 from the turn `d` (radians 1.19.12, the game's s16): within ±600 none, beyond it a quarter
/// of what is left, wrapped to (−π, π] first; then as the index of the sin/cos table.
pub fn yaw_step(d: i32) -> u32 {
    let mut d = d as i16 as i32;
    if d > PI {
        d = (d - 2 * PI) as i16 as i32;
    } else if d < -PI {
        d = (d + 2 * PI) as i16 as i32;
    }
    let d = if d > 600 {
        (d - 600) << 14 >> 16
    } else if d < -600 {
        (d + 600) << 14 >> 16
    } else {
        0
    };
    // d · 0x28BE60DB9391 (65536 / 2π over 4096, 0x0201929C), the high word plus 0x800 and the carry `asrs #31` left
    let hi = ((d as i64).wrapping_mul(0x28BE_60DB_9391) >> 32) as u32;
    let hi = hi.wrapping_add(0x800).wrapping_add((d < 0) as u32);
    ((hi << 4 >> 16) as i32 >> 4) as u32
}

/// Mode 2 without the flag 4 (`0x020271D8…0x020272EE`), the walk's camera: the eye stands, the target turns about it
/// towards the hero by `yaw_step`, from the previous eye; its height eases to the hero's by a tenth a tick.
unsafe fn turn_to_hero(c: *mut Cpu, obj: u32, sc: u32) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    for (i, r) in [4, 5, 6, 7, 14].into_iter().enumerate() {
        mem_write32(c, sp0.wrapping_sub(20) + 4 * i as u32, (*c).r[r]);
    }
    let sp = sp0.wrapping_sub(20 + 0x9C);
    (*c).r[13] = sp;
    let (e, t, hero) = (rv(c, obj + 0x14), rv(c, obj + 0x20), rv(c, sc + 0x18));
    wv(c, sp + 0x54, e);
    wv(c, sp + 0x48, t);
    spend(c, 1);
    let back = sub(rv(c, obj + 0xEC), e);
    wv(c, sp + 0x3C, back);
    spend(c, 1);
    let from = add(e, back);
    wv(c, sp + 0x30, from);
    spend(c, 1);
    wv(c, sp + 0x60, sub(t, e));
    let a0 = call(c, ATAN2, 0x0202_722F, [t[0].wrapping_sub(e[0]) as u32, t[2].wrapping_sub(e[2]) as u32, sp + 0x60, sp + 0x30]);
    mem_write32(c, sp, a0);
    let a1 = call(c, ATAN2, 0x0202_723D, [hero[0].wrapping_sub(e[0]) as u32, hero[2].wrapping_sub(e[2]) as u32, sp + 0x60, sp + 0x30]);
    spend(c, 1);
    let k = yaw_step(a1.wrapping_sub(a0) as i32);
    let sin = mem_read32(c, (SIN_COS + 4 * k) & !3) as u16 as i16 as i32; // ldrsh at k·4 (aligned)
    let cos = (mem_read32(c, SIN_COS + 4 * k) >> 16) as u16 as i16 as i32;
    call(c, ROT_Y33, 0x0202_72AB, [sp + 0xC, sin as u32, cos as u32, SIN_COS]);
    call(c, MULT_VEC33, 0x0202_72B5, [sp + 0x60, sp + 0xC, sp + 0x60, (*c).r[3]]);
    let y = mem_read32(c, obj + 0xFC);
    spend(c, 1);
    wv(c, obj + 0xF8, add(from, rv(c, sp + 0x60)));
    mem_write32(c, obj + 0xFC, y);
    let want = hero[1].wrapping_add(mem_read32(c, sc + 0x40) as i32).wrapping_sub(y as i32);
    let q = call(c, DIV, 0x0202_72E1, [want as u32, 10, (*c).r[2], (*c).r[3]]);
    mem_write32(c, obj + 0xFC, mem_read32(c, obj + 0xFC).wrapping_add(q));
    (*c).r[13] = sp0;
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
    NATIVE.fetch_add(1, Relaxed);
}

/// `0x02026D8C(this)`: mode 2 by host code, the rest by the game's body.
unsafe extern "C" fn setup_fn(c: *mut Cpu) {
    let obj = (*c).r[0];
    let sc = mem_read32(c, obj + 0x74);
    let rec = mem_read32(c, mem_read32(c, obj + 0x9C) + 0xC).wrapping_add(0x44u32.wrapping_mul(mem_read32(c, obj + 0xA0)));
    let mode = if mem_read32(c, sc + 0x8F4) != 0 { -1 } else { mem_read32(c, rec + 0x24) as i32 };
    if mode == 2 && mem_read32(c, rec + 0x20) & 4 != 0 {
        follow(c, obj, sc);
        FOLLOWS.fetch_add(1, Relaxed);
    } else if mode == 2 {
        turn_to_hero(c, obj, sc);
    } else {
        crate::services::call_original(c, SETUP);
    }
}

pub fn native_wanted() -> bool {
    std::env::var("SUNPETAL_NATIVE_CAMERA").is_ok_and(|v| v == "1")
}

pub fn install_native() {
    crate::machine(|m| m.override_fn(9, SETUP, setup_fn));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_yaw_step_has_a_dead_zone_and_wraps() {
        assert_eq!((yaw_step(0), yaw_step(600), yaw_step(-600)), (0, 0, 0));
        // 100 past the dead zone, a quarter of it: 25/4096 rad ≈ 4 steps of 4096 a turn
        assert_eq!((yaw_step(700), yaw_step(-700)), (4, 4092));
        // past π the turn goes the short way round
        assert_eq!(yaw_step(2 * PI - 700), yaw_step(-700));
    }

    #[test]
    fn the_words_come_back_as_they_went() {
        let w: [u32; WORDS] = std::array::from_fn(|k| (k as u32).wrapping_mul(0x9E37_79B9) ^ 0x8000_0001);
        assert_eq!(Camera::from_words(&w).to_words(), w);
        // C02_01's room (docs/NATIVE-CAMERA.md §Э5.1)
        let mut w = [0u32; WORDS];
        w[..14].copy_from_slice(&[2048, 3547, 5571, 1228, 3_276_800, -4915i32 as u32, 6554, -15225i32 as u32, 4218, 7121, -9134i32 as u32, 0, 4096, 0]);
        w[MAP] = 46;
        let mut cam = Camera::from_words(&w);
        assert_eq!((cam.eye, cam.target, cam.up, cam.map), ([-4915, 6554, -15225], [4218, 7121, -9134], [0, 4096, 0], 46));
        // a named field wins over its raw word
        cam.target[1] = 8000;
        assert_eq!(cam.to_words()[TARGET + 1], 8000);
        assert_eq!(cam.to_words()[MAP], 46);
    }
}
