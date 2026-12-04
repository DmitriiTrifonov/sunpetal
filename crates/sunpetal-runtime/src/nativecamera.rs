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
//! Behind `SUNPETAL_NATIVE_CAMERA=1` (Э5.4) both camera drivers are host code: all modes of the set-up `0x02026D8C`
//! (−1, 0, 1, 2 with/without following, 3/4) and the script camera `0x02047780` (exp/linear motion, orbit, focus,
//! shake, cycle/random effects). `MTX_LookAt`, the projection `0x0203948C`, the copy `0x02009624`, the character
//! finder `0x020245B0`, `0x0202C2A8` and `0x02046DD0` are called with the stack frame and return addresses the ARM
//! code has; the safe points are its own.
use crate::abi::Cpu;
use crate::nativemath::{look_at, normalize_host, V, VIEW};
use crate::services::{mem_read16, mem_read32, mem_read8, mem_write16, mem_write32, mem_write8};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The scene's set-up of the camera (Thumb), called by the world set-up `0x02027740`.
const SETUP: u32 = 0x0202_6D8D;
/// The script step's camera motion (Thumb), called by `0x02045BC4` at `0x020463D4`.
const SCRIPT_CAM: u32 = 0x0204_7781;
/// The view from the camera (Thumb): `LookAt(this + 0x14, this + 0x2C, this + 0x20)` into the game's view.
const BUILD_VIEW: u32 = 0x0202_6089;
const LOOKAT: u32 = 0x0200_1E1C;
const PROJECT: u32 = 0x0203_948C;
const COPY: u32 = 0x0200_9624;
const FIND_CHAR: u32 = 0x0202_45B1;
const RAND: u32 = 0x0202_C2A9;
const EFFECT_CAM: u32 = 0x0204_6DD1;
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
static SCRIPT: AtomicU64 = AtomicU64::new(0);
static ORBITS: AtomicU64 = AtomicU64::new(0);
static SHAKES: AtomicU64 = AtomicU64::new(0);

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
    /// Script camera ticks (`0x02047780`) done by host code, and how many orbited or shook.
    pub script: u64,
    pub orbits: u64,
    pub shakes: u64,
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
        script: SCRIPT.load(Relaxed),
        orbits: ORBITS.load(Relaxed),
        shakes: SHAKES.load(Relaxed),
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

/// Mode 0 (`0x02026DD6…0x02026ECA`): with sub-mode `[scene+0x160]` ≠ 0 adds `[scene+0x24]` to the previous target;
/// otherwise projects the hero and, when off-centre, eases the previous target towards him by `0x19A/0x1000`.
unsafe fn setup_mode0(c: *mut Cpu, obj: u32, sc: u32) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    for (i, r) in [4, 5, 6, 7, 14].into_iter().enumerate() {
        mem_write32(c, sp0.wrapping_sub(20) + 4 * i as u32, (*c).r[r]);
    }
    let sp = sp0.wrapping_sub(20 + 0x9C);
    (*c).r[13] = sp;
    let prev = obj + 0xF8;
    call(c, COPY, 0x0202_6DE1, [sc + 0x18, sp + 0x90, 12, (*c).r[3]]);
    mem_write32(c, sp + 0x94, mem_read32(c, sp + 0x94).wrapping_add(mem_read32(c, sc + 0x40)));
    if mem_read32(c, sc + 0x160) != 0 {
        spend(c, 1);
        let sum = add(rv(c, prev), rv(c, sc + 0x24));
        wv(c, sp + 0x84, sum);
        wv(c, prev, sum);
    } else {
        project(c, sp, 0x0202_6E2B);
        let (x, y) = (mem_read32(c, sp + 8) as i32, mem_read32(c, sp + 4) as i32);
        let off_x = x < 0x76 || (x > 0x8A && x < 0xFF);
        let off_y = y < 0x4E || (y > 0x67 && y < 0xC4);
        if off_x || off_y {
            spend(c, 2);
            let diff = sub(rv(c, sp + 0x90), rv(c, prev));
            wv(c, sp + 0x78, diff);
            let p = rv(c, prev);
            for i in 0..3 {
                spend(c, 1);
                mem_write32(c, prev + 4 * i as u32, p[i].wrapping_add(mul_fx(diff[i], 0x19A)) as u32);
            }
        }
    }
    (*c).r[13] = sp0;
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
    NATIVE.fetch_add(1, Relaxed);
}

/// Mode 1 (`0x020272F0…0x0202732E`): copies the record's fixed eye and target pointers into `prev_eye`/`prev_target`.
unsafe fn setup_mode1(c: *mut Cpu, obj: u32, rec: u32) {
    let lr = (*c).r[14];
    wv(c, obj + 0xEC, rv(c, mem_read32(c, rec + 0x2C)));
    wv(c, obj + 0xF8, rv(c, mem_read32(c, rec + 0x30)));
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
    NATIVE.fetch_add(1, Relaxed);
}

/// Modes −1, 3 and 4 (`0x02027330`, `0x02027350`): copies the hero's position (+ height) directly to `prev_target`.
unsafe fn setup_snap_hero(c: *mut Cpu, obj: u32, sc: u32, ret: u32) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    for (i, r) in [4, 5, 6, 7, 14].into_iter().enumerate() {
        mem_write32(c, sp0.wrapping_sub(20) + 4 * i as u32, (*c).r[r]);
    }
    (*c).r[13] = sp0.wrapping_sub(20 + 0x9C);
    call(c, COPY, ret, [sc + 0x18, obj + 0xF8, 12, (*c).r[3]]);
    mem_write32(c, obj + 0xFC, mem_read32(c, obj + 0xFC).wrapping_add(mem_read32(c, sc + 0x40)));
    (*c).r[13] = sp0;
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
    NATIVE.fetch_add(1, Relaxed);
}

/// `0x02026D8C(this)`: all modes by host code.
unsafe extern "C" fn setup_fn(c: *mut Cpu) {
    let obj = (*c).r[0];
    let sc = mem_read32(c, obj + 0x74);
    let rec = mem_read32(c, mem_read32(c, obj + 0x9C) + 0xC).wrapping_add(0x44u32.wrapping_mul(mem_read32(c, obj + 0xA0)));
    let mode = if mem_read32(c, sc + 0x8F4) != 0 { -1 } else { mem_read32(c, rec + 0x24) as i32 };
    match mode {
        -1 => setup_snap_hero(c, obj, sc, 0x0202_735D),
        0 => setup_mode0(c, obj, sc),
        1 => setup_mode1(c, obj, rec),
        2 if mem_read32(c, rec + 0x20) & 4 != 0 => {
            follow(c, obj, sc);
            FOLLOWS.fetch_add(1, Relaxed);
        }
        2 => turn_to_hero(c, obj, sc),
        3 | 4 => setup_snap_hero(c, obj, sc, 0x0202_733D),
        _ => {
            let lr = (*c).r[14];
            (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
            NATIVE.fetch_add(1, Relaxed);
        }
    }
}

// ---- Э5.4.2: the script camera `0x02047780` as host code ----

const SCAM_S: u32 = 0x0207_58EC;
const SCAM_T: u32 = 0x0207_596C;
const SCAM_M: u32 = 0x0207_59EC;
const SCAM_A: u32 = 0x0207_5A2C;
const SCAM_Q: u32 = 0x0207_5A6C;
const SCAM_CYC: u32 = 0x0206_577C;
const SCAM_TBL: u32 = 0x0207_5C18;
const SCAM_RNG: u32 = 0x0207_85A8;

/// Shortest signed difference between two u16 orbit angles, wrapped by ±`0xFFFC` outside `[−0x7FFE, 0x7FFE]` as the game does.
pub fn orbit_angle_diff(goal: u16, cur: u16) -> i32 {
    let mut d = goal as i32 - cur as i32;
    if d > 0x7FFE {
        d -= 0xFFFC;
    }
    if d < -0x7FFE {
        d += 0xFFFC;
    }
    d
}

/// One axis of the camera shake LCG: advances `s` and returns the signed offset in `[−amp, amp)`.
pub fn shake_step(s: u64, a: u64, b: u64, amp: u32) -> (u64, u32) {
    let s = a.wrapping_mul(s).wrapping_add(b);
    let hi = (s >> 32) as u32;
    let span = amp << 1;
    let v = if span == 0 { hi } else { ((hi as u64 * span as u64) >> 32) as u32 };
    (s, v.wrapping_sub(amp))
}

unsafe fn call_effect(c: *mut Cpu, sp: u32, ret: u32, w: [u32; 6]) {
    mem_write32(c, sp, w[4]);
    mem_write32(c, sp + 4, w[5]);
    call(c, EFFECT_CAM, ret, [w[0], w[1], w[2], w[3]]);
}

unsafe fn read_u64(c: *mut Cpu, a: u32) -> u64 {
    mem_read32(c, a) as u64 | ((mem_read32(c, a + 4) as u64) << 32)
}

unsafe fn write_u64(c: *mut Cpu, a: u32, v: u64) {
    mem_write32(c, a, v as u32);
    mem_write32(c, a + 4, (v >> 32) as u32);
}

/// `0x02047780()`: one tick of the script's camera (`docs/NATIVE-CAMERA.md` §Э5.4).
unsafe extern "C" fn script_cam_fn(c: *mut Cpu) {
    let (sp0, lr, r3_saved) = ((*c).r[13], (*c).r[14], (*c).r[3]);
    // push {r3, r4, r5, r6, r7, lr}; sub sp, #0x50
    for (i, r) in [3, 4, 5, 6, 7, 14].into_iter().enumerate() {
        mem_write32(c, sp0.wrapping_sub(24) + 4 * i as u32, (*c).r[r]);
    }
    let sp = sp0.wrapping_sub(24 + 0x50);
    (*c).r[13] = sp;

    // 1. Remove last tick's shake from target and clear it
    let obj = mem_read32(c, SCAM_S + 0x4C);
    wv(c, obj + 0x20, sub(rv(c, obj + 0x20), rv(c, SCAM_Q + 0x48)));
    wv(c, SCAM_Q + 0x48, [0, 0, 0]);

    // 2. Cycle `0x0206577C+4`: on 0, 50, 100 invoke `0x02046DD0`; advance modulo 150
    let cyc = mem_read32(c, SCAM_CYC + 4) as i32;
    if cyc >= 0 {
        let w0 = mem_read32(c, SCAM_S + 0x58);
        match cyc {
            0 => call_effect(c, sp, 0x0204_77E7, [w0, 0x1000, 0, 0x1388, 0, 0x1388]),
            0x32 => call_effect(c, sp, 0x0204_781F, [w0, 0x12C, 0x5A, 0x2134, 0, 0x1770]),
            0x64 => call_effect(c, sp, 0x0204_7855, [w0, 0x1000, 0xB4, 0x1388, 0, 0x1388]),
            _ => {}
        }
        let next = (mem_read32(c, SCAM_CYC + 4) as i32).wrapping_add(1);
        mem_write32(c, SCAM_CYC + 4, if next >= 0x96 { 0 } else { next as u32 });
    }

    // 3. Random effect timer
    let period = mem_read32(c, SCAM_T + 0x50) as i32;
    if period > 0 {
        let limit = mem_read32(c, SCAM_T + 0x58) as i32;
        if limit > 0 {
            let timer = (mem_read32(c, SCAM_T + 0x70) as i32).wrapping_add(1);
            mem_write32(c, SCAM_T + 0x70, timer as u32);
            if timer >= period {
                let idx = mem_read8(c, SCAM_S);
                let (entry, ret) = if limit >= ((idx.wrapping_add(1)) << 1) as i32 {
                    let rnd = call(c, RAND, 0x0204_788F, [2, (*c).r[1], (*c).r[2], (*c).r[3]]);
                    let idx2 = mem_read8(c, SCAM_S);
                    (rnd.wrapping_add(idx2 << 1), 0x0204_78B9)
                } else {
                    (idx << 1, 0x0204_78DF)
                };
                let base = SCAM_TBL.wrapping_add(entry.wrapping_mul(0x18));
                let w: [u32; 6] = std::array::from_fn(|k| mem_read32(c, base + 4 * k as u32));
                call_effect(c, sp, ret, w);
                let limit2 = mem_read32(c, SCAM_T + 0x58) as i32;
                let next = mem_read8(c, SCAM_S).wrapping_add(1);
                mem_write8(c, SCAM_S, if limit2 <= (next << 1) as i32 { 0 } else { next });
                mem_write32(c, SCAM_T + 0x70, 0);
            }
        }
    }

    // 4. Eye: orbit (`M+0x44 != 0`) or direct move
    if mem_read32(c, SCAM_M + 0x44) == 0 {
        let law = mem_read32(c, SCAM_T + 0x34);
        if law == 1 {
            for i in 0..3u32 {
                let obj = mem_read32(c, SCAM_S + 0x4C);
                let goal = mem_read32(c, SCAM_M + 0x5C + 4 * i) as i32;
                let cur = mem_read32(c, obj + 0x14 + 4 * i) as i32;
                let k = mem_read32(c, SCAM_S + 0x2C) as i32;
                spend(c, 1);
                mem_write32(c, obj + 0x14 + 4 * i, cur.wrapping_add(mul_fx(goal.wrapping_sub(cur), k)) as u32);
            }
        } else if law == 0 {
            let rem = mem_read32(c, SCAM_S + 0x54) as i32;
            if rem > 0 {
                let rets = [0x0204_79A5, 0x0204_79BD, 0x0204_79D5];
                for i in 0..3u32 {
                    let obj = mem_read32(c, SCAM_S + 0x4C);
                    let goal = mem_read32(c, SCAM_M + 0x5C + 4 * i) as i32;
                    let cur = mem_read32(c, obj + 0x14 + 4 * i) as i32;
                    let q = call(c, DIV, rets[i as usize], [goal.wrapping_sub(cur) as u32, rem as u32, (*c).r[2], (*c).r[3]]) as i32;
                    mem_write32(c, obj + 0x14 + 4 * i, cur.wrapping_add(q) as u32);
                }
                mem_write32(c, SCAM_S + 0x54, rem.wrapping_sub(1) as u32);
            }
        }
    } else {
        ORBITS.fetch_add(1, Relaxed);
        let law = mem_read32(c, SCAM_T + 0x34);
        if law == 1 {
            let k = mem_read32(c, SCAM_S + 0x2C) as i32;
            let r = mem_read32(c, SCAM_M + 0x74) as i32;
            let gr = mem_read32(c, SCAM_Q) as i32;
            spend(c, 1);
            mem_write32(c, SCAM_M + 0x74, r.wrapping_add(mul_fx(gr.wrapping_sub(r), k)) as u32);

            let a = mem_read16(c, SCAM_A + 0x38) as u16;
            let ga = mem_read16(c, SCAM_Q + 4) as u16;
            let d = orbit_angle_diff(ga, a);
            spend(c, 1);
            mem_write16(c, SCAM_A + 0x38, a.wrapping_add(mul_fx(d, k) as u16) as u32);

            let h = mem_read32(c, SCAM_M + 0x7C) as i32;
            let gh = mem_read32(c, SCAM_Q + 8) as i32;
            spend(c, 1);
            mem_write32(c, SCAM_M + 0x7C, h.wrapping_add(mul_fx(gh.wrapping_sub(h), k)) as u32);
        } else if law == 0 {
            let rem = mem_read32(c, SCAM_S + 0x54) as i32;
            if rem > 0 {
                let r = mem_read32(c, SCAM_M + 0x74) as i32;
                let gr = mem_read32(c, SCAM_Q) as i32;
                let q = call(c, DIV, 0x0204_7AAD, [gr.wrapping_sub(r) as u32, rem as u32, (*c).r[2], (*c).r[3]]) as i32;
                mem_write32(c, SCAM_M + 0x74, r.wrapping_add(q) as u32);

                let a = mem_read16(c, SCAM_A + 0x38) as u16;
                let ga = mem_read16(c, SCAM_Q + 4) as u16;
                let d = orbit_angle_diff(ga, a);
                let q = call(c, DIV, 0x0204_7AD9, [d as u32, rem as u32, (*c).r[2], (*c).r[3]]) as u16;
                mem_write16(c, SCAM_A + 0x38, a.wrapping_add(q) as u32);

                let h = mem_read32(c, SCAM_M + 0x7C) as i32;
                let gh = mem_read32(c, SCAM_Q + 8) as i32;
                let q = call(c, DIV, 0x0204_7B27, [gh.wrapping_sub(h) as u32, rem as u32, (*c).r[2], (*c).r[3]]) as i32;
                mem_write32(c, SCAM_M + 0x7C, h.wrapping_add(q) as u32);

                mem_write32(c, SCAM_S + 0x54, rem.wrapping_sub(1) as u32);
            }
        }
        let obj = mem_read32(c, SCAM_S + 0x4C);
        let r = mem_read32(c, SCAM_M + 0x74) as i32;
        let idx = mem_read16(c, SCAM_A + 0x38) >> 4;
        let sin = mem_read16(c, SIN_COS + 4 * idx) as i16 as i32;
        spend(c, 1);
        let ex = (mem_read32(c, obj + 0x20) as i32).wrapping_add(mul_fx(sin, r));
        mem_write32(c, obj + 0x14, ex as u32);
        let cos = mem_read16(c, SIN_COS + 4 * idx + 2) as i16 as i32;
        spend(c, 1);
        let ez = (mem_read32(c, obj + 0x28) as i32).wrapping_add(mul_fx(cos, r));
        mem_write32(c, obj + 0x1C, ez as u32);
        let ey = (mem_read32(c, obj + 0x24) as i32).wrapping_add(mem_read32(c, SCAM_M + 0x7C) as i32);
        mem_write32(c, obj + 0x18, ey as u32);
        wv(c, SCAM_M + 0x5C, [ex, ey, ez]);
    }

    // 5. Target: locked to eye, focus character, or direct move
    if mem_read32(c, SCAM_M + 0x14) != 0 {
        let obj = mem_read32(c, SCAM_S + 0x4C);
        wv(c, obj + 0x20, add(rv(c, obj + 0x14), rv(c, SCAM_Q + 0x6C)));
    } else {
        let focus = mem_read16(c, SCAM_S + 0x0C) as i16 as i32;
        if focus == -1 {
            let law = mem_read32(c, SCAM_T + 0x34);
            if law == 1 {
                for i in 0..3u32 {
                    let obj = mem_read32(c, SCAM_S + 0x4C);
                    let goal = mem_read32(c, SCAM_M + 0x68 + 4 * i) as i32;
                    let cur = mem_read32(c, obj + 0x20 + 4 * i) as i32;
                    let k = mem_read32(c, SCAM_S + 0x2C) as i32;
                    spend(c, 1);
                    mem_write32(c, obj + 0x20 + 4 * i, cur.wrapping_add(mul_fx(goal.wrapping_sub(cur), k)) as u32);
                }
            } else if law == 0 {
                let rem = mem_read32(c, SCAM_S + 0x64) as i32;
                if rem > 0 {
                    let rets = [0x0204_7C91, 0x0204_7CA9, 0x0204_7CC1];
                    for i in 0..3u32 {
                        let obj = mem_read32(c, SCAM_S + 0x4C);
                        let goal = mem_read32(c, SCAM_M + 0x68 + 4 * i) as i32;
                        let cur = mem_read32(c, obj + 0x20 + 4 * i) as i32;
                        let q = call(c, DIV, rets[i as usize], [goal.wrapping_sub(cur) as u32, rem as u32, (*c).r[2], (*c).r[3]]) as i32;
                        mem_write32(c, obj + 0x20 + 4 * i, cur.wrapping_add(q) as u32);
                    }
                    mem_write32(c, SCAM_S + 0x64, rem.wrapping_sub(1) as u32);
                }
            }
        } else {
            let ch = call(c, FIND_CHAR, 0x0204_7CD5, [focus as u32, (*c).r[1], (*c).r[2], (*c).r[3]]);
            if ch != 0 {
                let obj = mem_read32(c, SCAM_S + 0x4C);
                wv(c, obj + 0x20, add(rv(c, ch + 0x18), rv(c, SCAM_Q + 0x30)));
            }
        }
    }

    // 6. Camera shake
    let amp = mem_read32(c, SCAM_M + 0x2C);
    if amp != 0 {
        SHAKES.fetch_add(1, Relaxed);
        let span = amp << 1;
        for i in 0..3u32 {
            let s = read_u64(c, SCAM_RNG);
            let a = read_u64(c, SCAM_RNG + 8);
            let b = read_u64(c, SCAM_RNG + 0x10);
            spend(c, 1);
            if span != 0 {
                spend(c, 1);
            }
            let (s2, off) = shake_step(s, a, b, amp);
            write_u64(c, SCAM_RNG, s2);
            mem_write32(c, SCAM_Q + 0x48 + 4 * i, off);
        }
        let obj = mem_read32(c, SCAM_S + 0x4C);
        wv(c, obj + 0x20, add(rv(c, obj + 0x20), rv(c, SCAM_Q + 0x48)));
    }

    (*c).r[3] = r3_saved;
    (*c).r[13] = sp0;
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
    SCRIPT.fetch_add(1, Relaxed);
}

// ---- Э5.7.2: 15 script camera commands as host code ----

const CMD_SETCAMPOS: u32 = 0x0204_8109;
const CMD_SETCAMTARGET: u32 = 0x0204_8155;
const CMD_MOVECAMERA: u32 = 0x0204_8725;
const CMD_SETCAMPOS2: u32 = 0x0204_8A1D;
const CMD_MOVECAMERA2: u32 = 0x0204_8B05;
const CMD_SETCAMTARGET2: u32 = 0x0204_8BE5;
const CMD_SETCAMPOS3: u32 = 0x0204_8CD1;
const CMD_MOVECAMERA3: u32 = 0x0204_8D49;
const CMD_MOVECAMTARGET: u32 = 0x0204_8ED5;
const CMD_MOVECAMTARGET2: u32 = 0x0204_8F0D;
const CMD_CAMTARGET_LOCKON: u32 = 0x0204_90C9;
const CMD_SETFOVY: u32 = 0x0204_9D61;
const CMD_CAM_FANTASISTA: u32 = 0x0204_9DC5;
const CMD_CAMERAMOTION: u32 = 0x0204_A091;
const CMD_ADD_AUTOCAMERA: u32 = 0x0204_A671;

const GET_CAM_MOTION: u32 = 0x0202_49B9;
const CAM_MOTION_LOAD: u32 = 0x0202_8415;
const CAM_MOTION_ENABLE: u32 = 0x0202_84ED;
const CAM_MOTION_PLAY: u32 = 0x0202_84F9;

#[inline]
unsafe fn cam_ret(c: *mut Cpu, lr: u32) {
    (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
}

unsafe fn cmd_ptr(c: *mut Cpu) -> u32 {
    mem_read32(c, SCAM_T + 0x1C)
}

unsafe fn cmd_v3(c: *mut Cpu, cmd: u32) -> V {
    [mem_read32(c, cmd + 8) as i32, mem_read32(c, cmd + 0xC) as i32, mem_read32(c, cmd + 0x10) as i32]
}

/// `SETCAMPOS` (`0x02048108`): snap eye and eye goal to `(x, y, z)`.
unsafe extern "C" fn cmd_setcampos(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = mem_read32(c, SCAM_S + 0x4C);
    if obj != 0 {
        let p = cmd_v3(c, cmd_ptr(c));
        wv(c, obj + 0x14, p);
        wv(c, SCAM_M + 0x5C, p);
        mem_write32(c, SCAM_M + 0x48, 1);
        mem_write32(c, SCAM_M + 0x44, 0);
        mem_write32(c, SCAM_S + 0x54, 0);
    }
    cam_ret(c, lr);
}

/// `SETCAMTARGET` (`0x02048154`): snap target and target goal to `(x, y, z)`, clear focus.
unsafe extern "C" fn cmd_setcamtarget(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = mem_read32(c, SCAM_S + 0x4C);
    if obj != 0 {
        let p = cmd_v3(c, cmd_ptr(c));
        wv(c, obj + 0x20, p);
        wv(c, SCAM_M + 0x68, p);
        mem_write32(c, SCAM_M + 0x48, 1);
        mem_write32(c, SCAM_S + 0x64, 0);
        mem_write16(c, SCAM_S + 0x0C, 0xFFFF);
    }
    cam_ret(c, lr);
}

/// `MOVECAMERA` (`0x02048724`): move eye goal to `(x, y, z)`.
unsafe extern "C" fn cmd_movecamera(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = cmd_v3(c, cmd_ptr(c));
    wv(c, SCAM_M + 0x5C, p);
    if mem_read32(c, SCAM_T + 0x34) == 0 {
        mem_write32(c, SCAM_S + 0x54, mem_read32(c, SCAM_S + 0x30));
    }
    mem_write32(c, SCAM_M + 0x48, 1);
    mem_write32(c, SCAM_M + 0x44, 0);
    cam_ret(c, lr);
}

/// `MOVECAMTARGET` (`0x02048ED4`): move target goal to `(x, y, z)`, clear focus.
unsafe extern "C" fn cmd_movecamtarget(c: *mut Cpu) {
    let lr = (*c).r[14];
    let p = cmd_v3(c, cmd_ptr(c));
    wv(c, SCAM_M + 0x68, p);
    if mem_read32(c, SCAM_T + 0x34) == 0 {
        mem_write32(c, SCAM_S + 0x64, mem_read32(c, SCAM_S + 0x30));
    }
    mem_write32(c, SCAM_M + 0x48, 1);
    mem_write16(c, SCAM_S + 0x0C, 0xFFFF);
    cam_ret(c, lr);
}

/// Shared body for `SETCAMPOS2`, `MOVECAMERA2`, `SETCAMTARGET2`, `MOVECAMTARGET2`:
/// polar offset `(dist, deg, dy)` relative to character `id`.
unsafe fn do_cam_polar2(c: *mut Cpu, is_target: bool, is_move: bool, find_ret: u32) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    let cmd = cmd_ptr(c);
    let id = mem_read32(c, cmd + 8);
    let dist = mem_read32(c, cmd + 0xC) as i32;
    let deg = mem_read32(c, cmd + 0x10) as i32;
    let dy = mem_read32(c, cmd + 0x14) as i32;
    let ang = crate::nativechar::direction(deg);
    spend(c, 2); // idiv(deg*0x3243, 180) + mul64
    let obj = mem_read32(c, SCAM_S + 0x4C);
    if obj != 0 {
        (*c).r[13] = sp0.wrapping_sub(24);
        let ch = call(c, FIND_CHAR, find_ret, [id, (*c).r[1], (*c).r[2], (*c).r[3]]);
        (*c).r[13] = sp0;
        if ch != 0 {
            let sc = crate::nativechar::sincos(c, ang);
            spend(c, 2); // mul_fx(sin, dist) + mul_fx(cos, dist)
            let [x, z] = crate::nativechar::polar_xz([mem_read32(c, ch + 0x18) as i32, mem_read32(c, ch + 0x20) as i32], sc, dist);
            let y = (mem_read32(c, ch + 0x1C) as i32).wrapping_add(dy);
            let p = [x, y, z];
            let obj = mem_read32(c, SCAM_S + 0x4C);
            if !is_target {
                if !is_move {
                    wv(c, obj + 0x14, p);
                    wv(c, SCAM_M + 0x5C, p);
                    mem_write32(c, SCAM_M + 0x48, 1);
                    mem_write32(c, SCAM_M + 0x44, 0);
                    mem_write32(c, SCAM_S + 0x54, 0);
                } else {
                    wv(c, SCAM_M + 0x5C, p);
                    if mem_read32(c, SCAM_T + 0x34) == 0 {
                        mem_write32(c, SCAM_S + 0x54, mem_read32(c, SCAM_S + 0x30));
                    }
                    mem_write32(c, SCAM_M + 0x48, 1);
                    mem_write32(c, SCAM_M + 0x44, 0);
                }
            } else if !is_move {
                wv(c, obj + 0x20, p);
                wv(c, SCAM_M + 0x68, p);
                mem_write32(c, SCAM_M + 0x48, 1);
                mem_write32(c, SCAM_S + 0x64, 0);
                mem_write16(c, SCAM_S + 0x0C, 0xFFFF);
            } else {
                wv(c, SCAM_M + 0x68, p);
                if mem_read32(c, SCAM_T + 0x34) == 0 {
                    mem_write32(c, SCAM_S + 0x64, mem_read32(c, SCAM_S + 0x30));
                }
                mem_write32(c, SCAM_M + 0x48, 1);
                mem_write32(c, SCAM_M + 0x44, 0);
                mem_write16(c, SCAM_S + 0x0C, 0xFFFF);
            }
        }
    }
    cam_ret(c, lr);
}

unsafe extern "C" fn cmd_setcampos2(c: *mut Cpu) {
    do_cam_polar2(c, false, false, 0x0204_8A57);
}
unsafe extern "C" fn cmd_movecamera2(c: *mut Cpu) {
    do_cam_polar2(c, false, true, 0x0204_8B3F);
}
unsafe extern "C" fn cmd_setcamtarget2(c: *mut Cpu) {
    do_cam_polar2(c, true, false, 0x0204_8C1F);
}
unsafe extern "C" fn cmd_movecamtarget2(c: *mut Cpu) {
    do_cam_polar2(c, true, true, 0x0204_8F47);
}

/// `SETCAMPOS3` (`0x02048CD0`): snap orbit coordinates `(radius, deg, y)`.
unsafe extern "C" fn cmd_setcampos3(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = cmd_ptr(c);
    let r = mem_read32(c, cmd + 8);
    let deg = mem_read32(c, cmd + 0xC) as i32;
    let y = mem_read32(c, cmd + 0x10);
    let ang = crate::nativechar::direction(deg);
    spend(c, 2);
    if mem_read32(c, SCAM_S + 0x4C) != 0 {
        mem_write32(c, SCAM_M + 0x74, r);
        mem_write16(c, SCAM_A + 0x38, ang);
        mem_write32(c, SCAM_M + 0x7C, y);
        mem_write32(c, SCAM_Q, r);
        mem_write16(c, SCAM_Q + 4, ang);
        mem_write32(c, SCAM_Q + 8, y);
        mem_write32(c, SCAM_M + 0x48, 1);
        mem_write32(c, SCAM_M + 0x44, 1);
        mem_write32(c, SCAM_S + 0x54, 0);
    }
    cam_ret(c, lr);
}

/// `MOVECAMERA3` (`0x02048D48`): orbit goal `(radius, deg, y)` when already in orbit mode.
unsafe extern "C" fn cmd_movecamera3(c: *mut Cpu) {
    let lr = (*c).r[14];
    if mem_read32(c, SCAM_M + 0x44) != 0 {
        let cmd = cmd_ptr(c);
        let r = mem_read32(c, cmd + 8) as i32;
        let deg = mem_read32(c, cmd + 0xC) as i32;
        let y = mem_read32(c, cmd + 0x10) as i32;
        let ang = crate::nativechar::direction(deg);
        spend(c, 2);
        if mem_read32(c, SCAM_S + 0x4C) != 0 {
            mem_write32(c, SCAM_Q, r as u32);
            mem_write16(c, SCAM_Q + 4, ang);
            mem_write32(c, SCAM_Q + 8, y as u32);
            if mem_read32(c, SCAM_T + 0x34) == 0 {
                let steps = mem_read32(c, SCAM_S + 0x30) as i32;
                let cur_r = mem_read32(c, SCAM_M + 0x74) as i32;
                spend(c, 1);
                mem_write32(c, SCAM_Q + 0xC, crate::nativechar::idiv(r.wrapping_sub(cur_r), steps) as u32);
                let cur_a = mem_read16(c, SCAM_A + 0x38) as u16;
                let da = orbit_angle_diff(ang as u16, cur_a);
                let steps2 = mem_read32(c, SCAM_S + 0x30);
                spend(c, 1);
                mem_write16(c, SCAM_Q + 0x10, crate::nativechar::idiv(da, steps) as u32);
                let cur_y = mem_read32(c, SCAM_M + 0x7C) as i32;
                spend(c, 1);
                mem_write32(c, SCAM_Q + 0x14, crate::nativechar::idiv(y.wrapping_sub(cur_y), steps) as u32);
                mem_write32(c, SCAM_S + 0x54, steps2);
            }
            mem_write32(c, SCAM_M + 0x48, 1);
        }
    }
    cam_ret(c, lr);
}

/// `CAMTARGET_LOCKON` (`0x020490C8`): lock target onto character `id` with polar offset `(dist, deg, dy)`.
unsafe extern "C" fn cmd_camtarget_lockon(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = cmd_ptr(c);
    let id = mem_read32(c, cmd + 8);
    let dist = mem_read32(c, cmd + 0xC) as i32;
    let deg = mem_read32(c, cmd + 0x10) as i32;
    let dy = mem_read32(c, cmd + 0x14);
    let ang = crate::nativechar::direction(deg);
    spend(c, 2);
    mem_write16(c, SCAM_S + 0x0C, id);
    let sc = crate::nativechar::sincos(c, ang);
    spend(c, 2);
    mem_write32(c, SCAM_Q + 0x30, crate::nativechar::mul_fx(sc.0, dist) as u32);
    mem_write32(c, SCAM_Q + 0x34, dy);
    mem_write32(c, SCAM_Q + 0x38, crate::nativechar::mul_fx(sc.1, dist) as u32);
    mem_write32(c, SCAM_M + 0x48, 1);
    mem_write32(c, SCAM_M + 0x44, 0);
    cam_ret(c, lr);
}

/// `SETFOVY` (`0x02049D60`): set camera `fov_sin` and `fov_cos` from script angle in degrees.
unsafe extern "C" fn cmd_setfovy(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = mem_read32(c, SCAM_S + 0x4C);
    if obj != 0 {
        let deg = mem_read32(c, cmd_ptr(c) + 8) as i32;
        let ang = crate::nativechar::direction(deg);
        spend(c, 2);
        let (s, co) = crate::nativechar::sincos(c, ang);
        mem_write32(c, obj, s as u32);
        mem_write32(c, obj + 4, co as u32);
    }
    cam_ret(c, lr);
}

/// `CAM_FANTASISTA` (`0x02049DC4`): set or clear the special effect camera mode.
unsafe extern "C" fn cmd_cam_fantasista(c: *mut Cpu) {
    let lr = (*c).r[14];
    let v = mem_read32(c, cmd_ptr(c) + 8) as i32;
    if v >= 0 {
        mem_write32(c, SCAM_CYC + 4, 0);
        mem_write32(c, SCAM_S + 0x58, v as u32);
        mem_write32(c, SCAM_M + 0x48, 1);
    } else {
        mem_write32(c, SCAM_CYC + 4, u32::MAX);
    }
    cam_ret(c, lr);
}

/// `CAMERAMOTION` (`0x0204A090`): hand control to the camera motion player.
unsafe extern "C" fn cmd_cameramotion(c: *mut Cpu) {
    let (sp0, lr) = ((*c).r[13], (*c).r[14]);
    mem_write32(c, SCAM_M + 0x48, 0);
    (*c).r[13] = sp0.wrapping_sub(8);
    let cm = call(c, GET_CAM_MOTION, 0x0204_A09D, [SCAM_M, 0, (*c).r[2], (*c).r[3]]);
    if cm != 0 {
        let cmd = cmd_ptr(c);
        let p0 = mem_read32(c, cmd + 8);
        let p1 = mem_read32(c, cmd + 0xC);
        call(c, CAM_MOTION_LOAD, 0x0204_A0AD, [cm, p0, p1, (*c).r[3]]);
        call(c, CAM_MOTION_ENABLE, 0x0204_A0B5, [cm, 1, (*c).r[2], (*c).r[3]]);
        call(c, CAM_MOTION_PLAY, 0x0204_A0BD, [cm, 1, (*c).r[2], (*c).r[3]]);
    }
    (*c).r[13] = sp0;
    cam_ret(c, lr);
}

/// `ADD_AUTOCAMERA` (`0x0204A670`): append a 6-word camera preset to the 10-entry table `0x02075C18`.
unsafe extern "C" fn cmd_add_autocamera(c: *mut Cpu) {
    let lr = (*c).r[14];
    let idx = mem_read32(c, SCAM_T + 0x58) as i32;
    if idx < 10 {
        let cmd = cmd_ptr(c);
        let base = SCAM_TBL.wrapping_add((idx as u32).wrapping_mul(0x18));
        for k in 0..6u32 {
            mem_write32(c, base + 4 * k, mem_read32(c, cmd + 8 + 4 * k));
        }
        mem_write32(c, SCAM_T + 0x58, (idx + 1) as u32);
    }
    cam_ret(c, lr);
}

pub fn native_wanted() -> bool {
    crate::nativeflag::on("SUNPETAL_NATIVE_CAMERA")
}

pub fn install_native() {
    crate::machine(|m| {
        m.override_fn(9, SETUP, setup_fn);
        m.override_fn(9, SCRIPT_CAM, script_cam_fn);
        m.override_fn(9, CMD_SETCAMPOS, cmd_setcampos);
        m.override_fn(9, CMD_SETCAMTARGET, cmd_setcamtarget);
        m.override_fn(9, CMD_MOVECAMERA, cmd_movecamera);
        m.override_fn(9, CMD_SETCAMPOS2, cmd_setcampos2);
        m.override_fn(9, CMD_MOVECAMERA2, cmd_movecamera2);
        m.override_fn(9, CMD_SETCAMTARGET2, cmd_setcamtarget2);
        m.override_fn(9, CMD_SETCAMPOS3, cmd_setcampos3);
        m.override_fn(9, CMD_MOVECAMERA3, cmd_movecamera3);
        m.override_fn(9, CMD_MOVECAMTARGET, cmd_movecamtarget);
        m.override_fn(9, CMD_MOVECAMTARGET2, cmd_movecamtarget2);
        m.override_fn(9, CMD_CAMTARGET_LOCKON, cmd_camtarget_lockon);
        m.override_fn(9, CMD_SETFOVY, cmd_setfovy);
        m.override_fn(9, CMD_CAM_FANTASISTA, cmd_cam_fantasista);
        m.override_fn(9, CMD_CAMERAMOTION, cmd_cameramotion);
        m.override_fn(9, CMD_ADD_AUTOCAMERA, cmd_add_autocamera);
    });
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
    fn the_orbit_angle_diff_wraps_at_7ffe() {
        assert_eq!(orbit_angle_diff(100, 50), 50);
        assert_eq!(orbit_angle_diff(0x7FFE, 0), 0x7FFE);
        assert_eq!(orbit_angle_diff(0x7FFF, 0), 0x7FFF - 0xFFFC);
        assert_eq!(orbit_angle_diff(0, 0x7FFE), -0x7FFE);
        assert_eq!(orbit_angle_diff(0, 0x7FFF), -0x7FFF + 0xFFFC);
    }

    #[test]
    fn the_shake_step_advances_lcg_and_centers_around_zero() {
        let (s, off) = shake_step(1, 0x5D58_8B65_6C07_8965, 0x0026_9EC3, 100);
        assert_eq!(s, 0x5D58_8B65_6C07_8965u64.wrapping_add(0x0026_9EC3));
        assert!((-100..100).contains(&(off as i32)));
        // amp = 0x8000_0000 makes span = 0, returning hi - amp directly
        let (_, off0) = shake_step(0, 1, 0x0000_0005_0000_0000, 0x8000_0000);
        assert_eq!(off0, 5u32.wrapping_sub(0x8000_0000));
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
