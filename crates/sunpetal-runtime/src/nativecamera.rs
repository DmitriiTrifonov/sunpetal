//! The game's camera as host state (K-231, step Э5.3, `docs/NATIVE-ENGINE-PLAN.md`): the type `Camera` is the camera
//! object (on the heap, C02_01 `0x022A3118`; fields in `docs/NATIVE-CAMERA.md` §Э5.1, §Э5.3), all of its 0x104 bytes:
//! the fields known by name, the rest as raw words. Who moves it: `0x02026D8C` sets it up when a scene starts (once),
//! the script step's camera motion `0x02047780` (`MOVECAMERA*`, `CHARFOCUS*`, every tick), and `0x02026088` builds
//! the view from it (`MTX_LookAt` into `0x02071108`, four times a tick). Behind `SUNPETAL_NATIVE_CAMSTATE=1` an
//! observer reads it after the set-up and after every view, writes it back (the game goes on from the host's copy) and
//! counts the round trips that lost a word and the views that are not `LookAt` of the state read. Not under the
//! `SUNPETAL_NATIVE` umbrella: it changes nothing, it is the check before Э5.4 moves the camera's code.
use crate::abi::Cpu;
use crate::nativemath::{look_at, normalize_host, V, VIEW};
use crate::services::{mem_read32, mem_write32};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The scene's set-up of the camera (Thumb), called by the world set-up `0x02027740`.
const SETUP: u32 = 0x0202_6D8D;
/// The view from the camera (Thumb): `LookAt(this + 0x14, this + 0x2C, this + 0x20)` into the game's view.
const BUILD_VIEW: u32 = 0x0202_6089;

/// The object's size: the last word the game writes is the previous target's z at `+0x100`.
pub const SIZE: u32 = 0x104;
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
    /// All words, the unnamed ones (`+0x38…+0x73`, `+0x78…+0x97`, `+0xA4…+0xEB`: the script motion's state among
    /// them) kept as they are.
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
            raw: *w,
        }
    }

    pub fn to_words(&self) -> [u32; WORDS] {
        let mut w = self.raw;
        for (k, x) in [self.fov_sin, self.fov_cos, self.aspect, self.near, self.far].into_iter().enumerate() {
            w[k] = x as u32;
        }
        for (at, v) in [(EYE, self.eye), (TARGET, self.target), (UP, self.up), (PREV_EYE, self.prev_eye), (PREV_TARGET, self.prev_target)] {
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
    if view != cam.view() {
        VIEW_OTHER.fetch_add(1, Relaxed);
    }
}

/// The counters since start: set-ups and views seen, round trips that lost a word, views that are not the state's
/// `LookAt`, round trips that found the object changed since the last one, the last object's address, the set-ups in
/// each mode (−1…5).
#[derive(Clone, Copy, Debug, Default)]
#[cfg_attr(feature = "debug-tools", derive(serde::Serialize))]
pub struct Summary {
    pub setups: u64,
    pub views: u64,
    pub lost: u64,
    pub view_other: u64,
    pub moved: u64,
    pub object: u32,
    pub modes: [u64; 7],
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

#[cfg(test)]
mod tests {
    use super::*;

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
