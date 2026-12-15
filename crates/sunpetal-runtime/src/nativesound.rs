//! Native sound script handlers and ARM9 sound manager (K-231, step Э7, `docs/NATIVE-SOUND.md`).
//! Behind `SUNPETAL_NATIVE_SOUND=1` (also included under the `SUNPETAL_NATIVE=1` umbrella;
//! a comma-separated key list selects a subset for bisection).
use crate::abi::Cpu;
use crate::services::{mem_read16, mem_read32, mem_write16, mem_write32, mem_write8};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

const SCRIPT_CTX: u32 = 0x0207_596C; // +0x1C: current command node ptr
const SCRIPT_STATE: u32 = 0x0207_59EC; // +0x1C: saved SE heap state
const SE_SAVED_IDS: u32 = 0x0207_5A40; // 3 x i16 active script SE ids
const SE_COMMON_HANDLE: u32 = 0x0207_5A90; // default SE handle (slot outside 1..=3)
const SE_OBJ_SLOTS: u32 = 0x0207_5B38; // 6 x u32 ambient/poem SE object pointers
const SE_HANDLES: u32 = 0x0207_5B6C; // 3 x 12-byte script SE handles
const SE_PERSIST_IDS: u32 = 0x0209_94C2; // 3 x i16 persisted SE ids (in save block)
const BGM_CURRENT_ID: u32 = 0x0209_94C8; // i16 active BGM id (-1 = none)
const POEM_GROUP_IDX: u32 = 0x0207_40A4; // active poem SE group index (>0 -> table)
const POEM_GROUP_TABLE: u32 = 0x0206_57D4; // 8-byte stride table of SDAT group ids
const GAME_ROOT: u32 = 0x0206_B45C; // +0x04: game struct ptr; +0x20: map 9 ambient flag
const GAME_AMBIENT_SE_OFF: u32 = 0x0002_3A60; // offset of ambient SE handle in game struct
const GAME_PROGRESS_OFF: u32 = 0x0001_EC24; // offset of progress struct ptr in game struct (+0x08 = step)
const C12_07_STR: u32 = 0x0206_23AC; // RODATA "C12_07.TXT"

const SE_3D_RIGHT_VEC: u32 = 0x0206_0BF4; // RODATA fx32[3] = {4096, 0, 0}
const BGM_ID_TABLE: u32 = 0x0206_0C00; // 0x47 x (i16 sdat_id, i16 bank_id)
const SE_ID_TABLE: u32 = 0x0206_0D1C; // 0x464 x i16 sdat_id
const SE_3D_RANGE: u32 = 0x0206_6410; // [0]=min_dist, [4]=attenuation_range
const CAM_MTX_43: u32 = 0x0207_1108; // camera 4x3 matrix for 3D SE panning
const LISTENER_POS: u32 = 0x0207_12FC; // listener/camera position for 3D SE distance

// Hooked Thumb addresses (Э7.2: 5 remaining sound script command handlers)
const CMD_PLAYSE: u32 = 0x0204_81A5;
const CMD_PLAYBGM: u32 = 0x0204_8201;
const CMD_LOAD_POEM_SE: u32 = 0x0204_A545;
const CMD_STOPSE: u32 = 0x0204_A7E9;
const CMD_CHAPTER_BGM: u32 = 0x0204_AC81;

// Hooked Thumb addresses (Э7.3: BGM controller for maps & chapters)
const BGM_MAP_UPDATE: u32 = 0x0202_3515;
const BGM_STOP: u32 = 0x0202_5BA9;
const BGM_MAP: u32 = 0x0202_5C05;
const BGM_PLAY: u32 = 0x0202_5C19;

// Hooked Thumb addresses (Э7.4: SE/BGM/3D sound manager & SE object slots)
const SE_WAVE_INIT: u32 = 0x0205_641D;
const SE_POOL_PICK: u32 = 0x0205_64A9;
const SE_RESOLVE_ID: u32 = 0x0205_64C9;
const BGM_SDAT_ID: u32 = 0x0205_6735;
const BGM_BANK_ID: u32 = 0x0205_6755;
const SE_PLAY: u32 = 0x0205_6775;
const SE_STOP: u32 = 0x0205_69E1;
const BGM_START_RAW: u32 = 0x0205_69E9;
const BGM_STOP_RAW: u32 = 0x0205_6A21;
const SE_LOAD_GROUP_OFF: u32 = 0x0205_6A35;
const SND_HEAP_LOAD_BOTH: u32 = 0x0205_6A41;
const BGM_LOAD_BANK: u32 = 0x0205_6A51;
const SE_ID_VALID: u32 = 0x0205_6A65;
const BGM_ID_VALID: u32 = 0x0205_6A7D;
const SE_OBJ_CTOR: u32 = 0x0205_6A8D;
const SE_OBJ_DTOR: u32 = 0x0205_6A99;
const SE_OBJ_SET_POS: u32 = 0x0205_6CB9;
const SE_OBJ_RESET: u32 = 0x0205_6CD1;
const SE_OBJ_STOP: u32 = 0x0205_6CE9;
const SE_OBJ_ACTIVE: u32 = 0x0205_6CF9;

// ARM9 callees (NitroSDK math, runtime helpers, and NNS_Snd* wrappers)
const MTX_MULT_VEC43: u32 = 0x0200_1D7C; // ARM
const FX_DIV: u32 = 0x0200_293C; // ARM
const VEC_DOT: u32 = 0x0200_2B7C; // ARM
const VEC_NORMALIZE: u32 = 0x0200_2C9C; // ARM
const VEC_DISTANCE: u32 = 0x0200_2F98; // ARM
const MEMSET: u32 = 0x0200_9568; // ARM
const AEABI_LMUL: u32 = 0x0201_929C; // ARM
const FIND_SCRIPT_STATE: u32 = 0x0202_49CD;
const GET_CHAPTER: u32 = 0x0202_4A0D;
const RAND_RANGE: u32 = 0x0202_C2A9;
const GET_SCENARIO_STATE: u32 = 0x0203_F76D;
const SND_HEAP_SAVE_SE: u32 = 0x0204_DC05;
const SND_HEAP_LOAD_SE: u32 = 0x0204_DC35;
const SND_HEAP_LOAD_BGM: u32 = 0x0204_DC51;
const SND_LOAD_GROUP_SE: u32 = 0x0204_DC6D;
const SND_LOAD_GROUP_BGM: u32 = 0x0204_DC7D;
const SND_BGM_START_SEQ: u32 = 0x0204_DC8D;
const SND_BGM_STOP_SEQ: u32 = 0x0204_DCB9;
const SND_SE_START: u32 = 0x0204_DCD5;
const SND_SE_STOP: u32 = 0x0204_DD01;
const SND_BGM_START_STRM: u32 = 0x0204_DD1D;
const SND_BGM_STOP_STRM: u32 = 0x0204_DD39;
const SND_APPLY_3D: u32 = 0x0204_DD95;
const SND_DEFAULT_HANDLE: u32 = 0x0204_DDB1;

const DS_BGM_TSV: &str = include_str!("../../../data/ult/ds_bgm.tsv");

/// Kind of sound dispatched by `se_play` (`0x02056774`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeKind {
    Se,
    Sseq(u32),
    Strm(u32),
}

/// 3D attenuation and panning computed for a positional SE (`0x02056774`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Se3d {
    pub volume: u8,
    pub pan: i8,
    pub dist: i32,
}

/// High-level sound event emitted by the native ARM9 sound manager (seam for У7.8 / K-146).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEvent {
    BgmStart { bgm_id: i32, sdat_id: i32, is_strm: bool, slot: u32 },
    BgmStop { bgm_id: i32, fade: u32, slot: u32 },
    BgmPause { bgm_id: i32, fade: u32 },
    SePlay { se_id: i32, sdat_id: i32, kind: SeKind, handle: u32, spatial: Option<Se3d> },
    SeStop { handle: u32, fade: u32 },
}

/// Callback subscribed to [`SoundEvent`]s emitted by `nativesound`.
pub type SoundSink = Box<dyn FnMut(u64, SoundEvent) + Send>;

static SINK: Mutex<Option<SoundSink>> = Mutex::new(None);
static HAS_SINK: AtomicBool = AtomicBool::new(false);

thread_local! {
    static IN_BGM_STOP: Cell<bool> = const { Cell::new(false) };
}

fn sound_log_enabled() -> bool {
    static LOG: OnceLock<bool> = OnceLock::new();
    *LOG.get_or_init(|| std::env::var("SUNPETAL_SOUND_LOG").ok().is_some_and(|v| !v.is_empty() && v != "0"))
}

/// Installs or clears the global [`SoundEvent`] subscriber (zero-cost when unset).
pub fn set_sink(sink: Option<SoundSink>) {
    let mut guard = SINK.lock().unwrap();
    HAS_SINK.store(sink.is_some(), Ordering::Relaxed);
    *guard = sink;
}

/// Formats one [`SoundEvent`] line for `SUNPETAL_SOUND_LOG=1`.
pub fn format_event(vblank: u64, ev: SoundEvent) -> String {
    match ev {
        SoundEvent::BgmStart { bgm_id, sdat_id, is_strm, slot } => {
            let kind = if is_strm { "strm" } else { "sseq" };
            format!("sound-event vb={vblank} BGM {bgm_id} start sdat={sdat_id} kind={kind} slot={slot}")
        }
        SoundEvent::BgmStop { bgm_id, fade, slot } => {
            format!("sound-event vb={vblank} BGM {bgm_id} stop fade={fade} slot={slot}")
        }
        SoundEvent::BgmPause { bgm_id, fade } => {
            format!("sound-event vb={vblank} BGM {bgm_id} pause fade={fade}")
        }
        SoundEvent::SePlay { se_id, sdat_id, kind, handle, spatial } => {
            let k = match kind {
                SeKind::Se => "se".to_string(),
                SeKind::Sseq(id) => format!("sseq:{id}"),
                SeKind::Strm(id) => format!("strm:{id}"),
            };
            match spatial {
                Some(s) => format!("sound-event vb={vblank} SE {se_id} start sdat={sdat_id} kind={k} handle={handle:#x} vol={} pan={} dist={}", s.volume, s.pan, s.dist),
                None => format!("sound-event vb={vblank} SE {se_id} start sdat={sdat_id} kind={k} handle={handle:#x}"),
            }
        }
        SoundEvent::SeStop { handle, fade } => {
            format!("sound-event vb={vblank} SE stop handle={handle:#x} fade={fade}")
        }
    }
}

pub(crate) fn emit(ev: SoundEvent) {
    emit_event(ev);
}

/// Emits one [`SoundEvent`] to the installed sink and/or `SUNPETAL_SOUND_LOG`.
pub(crate) fn emit_event(ev: SoundEvent) {
    let log = sound_log_enabled();
    let has_sink = HAS_SINK.load(Ordering::Relaxed);
    if !log && !has_sink {
        return;
    }
    let vb = crate::nds::vblanks();
    if log {
        eprintln!("{}", format_event(vb, ev));
    }
    if has_sink {
        if let Ok(mut guard) = SINK.lock() {
            if let Some(cb) = guard.as_mut() {
                cb(vb, ev);
            }
        }
    }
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

/// Decoded action for `<PLAYBGM>` (`0x02048200`) and `<CHAPTER_BGM>` (`0x0204AC80`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgmAction {
    Play(i32),
    StopFade(u32),
    MapDefault,
    StopAndResetHeap,
    None,
}

/// Pure helper for `<PLAYBGM>`: maps script argument `bgm_id` to the BGM action.
pub fn decode_playbgm(bgm_id: i32) -> BgmAction {
    if bgm_id >= 0 {
        BgmAction::Play(bgm_id)
    } else if bgm_id == -1 {
        BgmAction::StopFade(15)
    } else if bgm_id == -2 {
        BgmAction::MapDefault
    } else if bgm_id == -3 {
        BgmAction::StopAndResetHeap
    } else {
        BgmAction::None
    }
}

/// Pure helper for `<CHAPTER_BGM>`: picks the first `(max_ch, bgm_id)` where `chapter <= max_ch`,
/// returning `(action, arm_loop_polls)`.
pub fn pick_chapter_bgm(chapter: i32, max_ch: [i32; 4], bgm: [i32; 4]) -> (BgmAction, u32) {
    for i in 0..4 {
        if chapter <= max_ch[i] {
            let act = if bgm[i] <= -2 {
                BgmAction::MapDefault
            } else if bgm[i] == -1 {
                BgmAction::StopFade(15)
            } else {
                BgmAction::Play(bgm[i])
            };
            return (act, i as u32);
        }
    }
    (BgmAction::None, 3)
}

/// `0x020481A4` (`<PLAYSE>`): plays SE on script slot `1..=3` (stopping previous + persisting id) or default handle.
unsafe extern "C" fn cmd_playse(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = mem_read32(c, SCRIPT_CTX + 0x1C);
    let se_id = mem_read32(c, cmd + 8);
    let slot = mem_read32(c, cmd + 12) as i32;
    if (1..=3).contains(&slot) {
        let idx = (slot - 1) as u32;
        let handle = SE_HANDLES + idx * 12;
        call(c, SE_STOP, 0x0204_81C9, [handle, 0, 0, 0]);
        call(c, SE_PLAY, 0x0204_81D3, [se_id, handle, 0, 0]);
        mem_write16(c, SE_SAVED_IDS + idx * 2, se_id);
        mem_write16(c, SE_PERSIST_IDS + idx * 2, se_id);
    } else {
        call(c, SE_PLAY, 0x0204_81EB, [se_id, SE_COMMON_HANDLE, 0, 0]);
    }
    ret(c, lr);
}

/// `0x02048200` (`<PLAYBGM>`): starts BGM (`>=0`), fades out (`-1`), restores map BGM (`-2`), or hard-stops + resets heap (`-3`).
unsafe extern "C" fn cmd_playbgm(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = mem_read32(c, SCRIPT_CTX + 0x1C);
    let bgm_id = mem_read32(c, cmd + 8) as i32;
    match decode_playbgm(bgm_id) {
        BgmAction::Play(id) => {
            call(c, BGM_PLAY, 0x0204_8211, [id as u32, 0, 0, 0]);
        }
        BgmAction::StopFade(fade) => {
            call(c, BGM_STOP, 0x0204_8223, [0, fade, 0, 0]);
        }
        BgmAction::MapDefault => {
            call(c, BGM_MAP, 0x0204_822F, [0, 0, 0, 0]);
        }
        BgmAction::StopAndResetHeap => {
            call(c, BGM_STOP, 0x0204_823F, [0, 0, 0, 0]);
            call(c, SND_HEAP_LOAD_BGM, 0x0204_8245, [0, 0, 0, 0]);
        }
        BgmAction::None => {}
    }
    ret(c, lr);
}

/// `0x0204A544` (`<LOAD_POEM_SE>`): reloads SE sound heap group (0/1 + active poem group) and clears 6 SE object slots.
unsafe extern "C" fn cmd_load_poem_se(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = mem_read32(c, SCRIPT_CTX + 0x1C);
    let arg = mem_read32(c, cmd + 8);
    let saved = mem_read32(c, SCRIPT_STATE + 0x1C);
    call(c, SND_HEAP_LOAD_SE, 0x0204_A555, [saved, 0, 0, 0]);
    if arg == 0 {
        call(c, SND_LOAD_GROUP_SE, 0x0204_A55F, [0, 0, 0, 0]);
    } else if arg == 1 {
        call(c, SND_LOAD_GROUP_SE, 0x0204_A56B, [1, 0, 0, 0]);
    }
    let st = call(c, SND_HEAP_SAVE_SE, 0x0204_A56F, [0, 0, 0, 0]);
    mem_write32(c, SCRIPT_STATE + 0x1C, st);

    let grp_idx = mem_read32(c, POEM_GROUP_IDX) as i32;
    if grp_idx > 0 {
        let grp = mem_read32(c, POEM_GROUP_TABLE + (grp_idx as u32) * 8);
        call(c, SND_LOAD_GROUP_SE, 0x0204_A585, [grp, 0, 0, 0]);
    }

    for i in 0..6u32 {
        let p = mem_read32(c, SE_OBJ_SLOTS + i * 4);
        if p != 0 {
            call(c, SE_OBJ_STOP, 0x0204_A593, [p, 0, 0, 0]);
        }
        if i + 1 < 6 {
            crate::nativechar::spend(c, 1);
        }
    }
    ret(c, lr);
}

/// `0x0204A7E8` (`<STOPSE>`): stops all script SE (`slot=0`), one slot (`1..=3`), or 6 SE objects (`slot=-1`).
unsafe extern "C" fn cmd_stopse(c: *mut Cpu) {
    let lr = (*c).r[14];
    let cmd = mem_read32(c, SCRIPT_CTX + 0x1C);
    let slot = mem_read32(c, cmd + 8) as i32;
    let fade = mem_read32(c, cmd + 12);
    if slot == 0 {
        for i in 0..3u32 {
            call(c, SE_STOP, 0x0204_A809, [SE_HANDLES + i * 12, 0, 0, 0]);
            mem_write16(c, SE_SAVED_IDS + i * 2, 0xFFFF);
            mem_write16(c, SE_PERSIST_IDS + i * 2, 0xFFFF);
            if i + 1 < 3 {
                crate::nativechar::spend(c, 1);
            }
        }
        call(c, SE_STOP, 0x0204_A82B, [SE_COMMON_HANDLE, fade, 0, 0]);
    } else if (1..=3).contains(&slot) {
        let idx = (slot - 1) as u32;
        call(c, SE_STOP, 0x0204_A843, [SE_HANDLES + idx * 12, fade, 0, 0]);
        mem_write16(c, SE_SAVED_IDS + idx * 2, 0xFFFF);
        mem_write16(c, SE_PERSIST_IDS + idx * 2, 0xFFFF);
    } else if slot == -1 {
        for i in 0..6u32 {
            let p = mem_read32(c, SE_OBJ_SLOTS + i * 4);
            if p != 0 {
                call(c, SE_OBJ_STOP, 0x0204_A86B, [p, 0, 0, 0]);
            }
            if i + 1 < 6 {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    ret(c, lr);
}

/// `0x0204AC80` (`<CHAPTER_BGM>`): chooses BGM action by current chapter against 4 `(max_ch, bgm_id)` pairs.
unsafe extern "C" fn cmd_chapter_bgm(c: *mut Cpu) {
    let lr = (*c).r[14];
    let ch = call(c, GET_CHAPTER, 0x0204_AC87, [0, 0, 0, 0]) as i32;
    let cmd = mem_read32(c, SCRIPT_CTX + 0x1C);
    let max_ch = [mem_read32(c, cmd + 8) as i32, mem_read32(c, cmd + 12) as i32, mem_read32(c, cmd + 16) as i32, mem_read32(c, cmd + 20) as i32];
    let bgm = [mem_read32(c, cmd + 0x18) as i32, mem_read32(c, cmd + 0x1C) as i32, mem_read32(c, cmd + 0x20) as i32, mem_read32(c, cmd + 0x24) as i32];
    let (act, polls) = pick_chapter_bgm(ch, max_ch, bgm);
    crate::nativechar::spend(c, polls);
    match act {
        BgmAction::MapDefault => {
            call(c, BGM_MAP, 0x0204_ACA7, [0, 0, 0, 0]);
        }
        BgmAction::StopFade(fade) => {
            call(c, BGM_STOP, 0x0204_ACB7, [0, fade, 0, 0]);
        }
        BgmAction::Play(id) => {
            call(c, BGM_PLAY, 0x0204_ACBD, [id as u32, 0, 0, 0]);
        }
        BgmAction::StopAndResetHeap | BgmAction::None => {}
    }
    ret(c, lr);
}

/// Condition for a `rule` row in `data/ult/ds_bgm.tsv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgmCond {
    Always,
    ProgEq(i32),
    ProgGe(i32),
    ProgRange(i32, i32),
    State0Ge(i32),
    State4Eq(i32),
    C1207AndProgEq(i32),
}

/// Action resolved for a map BGM update (`0x02023514`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapBgmAction {
    None,
    PlayBgm(i32),
    AmbientSe(i32),
}

/// One `rule` or `map` row from `data/ult/ds_bgm.tsv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BgmRule {
    pub map_id: Option<i32>,
    pub chapter: Option<i32>,
    pub cond: BgmCond,
    pub action: MapBgmAction,
}

/// Ambient SE stop behavior for a map in `bgm_stop` (`0x02025BA8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopAmbientEntry {
    pub map_id: i32,
    pub clear_map9_flag: bool,
}

/// Parsed `data/ult/ds_bgm.tsv`.
#[derive(Debug, Clone)]
pub struct DsBgmTable {
    pub rules: Vec<BgmRule>,
    pub maps: Vec<BgmRule>,
    pub stop_ambient: Vec<StopAmbientEntry>,
}

/// Pure inputs to `resolve_map_bgm` (mirrors `0x02023514`).
#[derive(Debug, Clone, Copy, Default)]
pub struct MapBgmCtx {
    pub map_id: i32,
    pub chapter: i32,
    pub prog: i32,
    pub state0: i32,
    pub state4: i32,
    pub c12_07: bool,
}

fn parse_opt_i32(s: &str) -> Option<i32> {
    if s == "*" {
        None
    } else {
        Some(s.parse().expect("ds_bgm.tsv: invalid int"))
    }
}

fn parse_cond(s: &str) -> BgmCond {
    if s == "-" {
        BgmCond::Always
    } else if let Some(rest) = s.strip_prefix("prog:") {
        let (lo, hi) = rest.split_once("..=").expect("ds_bgm.tsv: invalid prog range");
        BgmCond::ProgRange(lo.parse().unwrap(), hi.parse().unwrap())
    } else if let Some(v) = s.strip_prefix("prog>=") {
        BgmCond::ProgGe(v.parse().unwrap())
    } else if let Some(v) = s.strip_prefix("prog==") {
        BgmCond::ProgEq(v.parse().unwrap())
    } else if let Some(v) = s.strip_prefix("state0>=") {
        BgmCond::State0Ge(v.parse().unwrap())
    } else if let Some(v) = s.strip_prefix("state4==") {
        BgmCond::State4Eq(v.parse().unwrap())
    } else if let Some(v) = s.strip_prefix("c12_07&prog==") {
        BgmCond::C1207AndProgEq(v.parse().unwrap())
    } else {
        panic!("ds_bgm.tsv: unknown cond {s}");
    }
}

fn parse_action(act: &str, id: i32) -> MapBgmAction {
    match act {
        "skip" => MapBgmAction::None,
        "bgm" => MapBgmAction::PlayBgm(id),
        "ambient_se" => MapBgmAction::AmbientSe(id),
        _ => panic!("ds_bgm.tsv: unknown action {act}"),
    }
}

/// Parses `data/ult/ds_bgm.tsv` into rules, map defaults, and ambient-stop maps.
pub fn parse_ds_bgm_tsv(text: &str) -> DsBgmTable {
    let mut rules = Vec::new();
    let mut maps = Vec::new();
    let mut stop_ambient = Vec::new();
    for line in text.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 6, "ds_bgm.tsv: expected 6 columns");
        let kind = cols[0];
        let map_id = parse_opt_i32(cols[1]);
        let chapter = parse_opt_i32(cols[2]);
        let cond = parse_cond(cols[3]);
        let act = cols[4];
        let id: i32 = cols[5].parse().expect("ds_bgm.tsv: invalid id");
        match kind {
            "rule" => rules.push(BgmRule { map_id, chapter, cond, action: parse_action(act, id) }),
            "map" => maps.push(BgmRule { map_id, chapter, cond, action: parse_action(act, id) }),
            "stop_ambient" => {
                stop_ambient.push(StopAmbientEntry { map_id: map_id.expect("ds_bgm.tsv: stop_ambient needs map_id"), clear_map9_flag: act == "stop_ambient_clear_flag" })
            }
            _ => panic!("ds_bgm.tsv: unknown kind {kind}"),
        }
    }
    DsBgmTable { rules, maps, stop_ambient }
}

fn bgm_table() -> &'static DsBgmTable {
    static TABLE: OnceLock<DsBgmTable> = OnceLock::new();
    TABLE.get_or_init(|| parse_ds_bgm_tsv(DS_BGM_TSV))
}

fn cond_matches(cond: BgmCond, ctx: MapBgmCtx) -> bool {
    match cond {
        BgmCond::Always => true,
        BgmCond::ProgEq(v) => ctx.prog == v,
        BgmCond::ProgGe(v) => ctx.prog >= v,
        BgmCond::ProgRange(lo, hi) => (lo..=hi).contains(&ctx.prog),
        BgmCond::State0Ge(v) => ctx.state0 >= v,
        BgmCond::State4Eq(v) => ctx.state4 == v,
        BgmCond::C1207AndProgEq(v) => ctx.c12_07 && ctx.prog == v,
    }
}

fn rule_matches(rule: &BgmRule, ctx: MapBgmCtx) -> bool {
    rule.map_id.is_none_or(|m| m == ctx.map_id) && rule.chapter.is_none_or(|ch| ch == ctx.chapter) && cond_matches(rule.cond, ctx)
}

/// Pure resolver for `0x02023514`: evaluates chapter rules in order, then map defaults.
pub fn resolve_map_bgm(table: &DsBgmTable, ctx: MapBgmCtx) -> MapBgmAction {
    for r in &table.rules {
        if rule_matches(r, ctx) {
            return r.action;
        }
    }
    for m in &table.maps {
        if rule_matches(m, ctx) {
            return m.action;
        }
    }
    MapBgmAction::None
}

unsafe fn read_progress(c: *mut Cpu) -> i32 {
    let game = mem_read32(c, GAME_ROOT + 4);
    let prog_ptr = mem_read32(c, game + GAME_PROGRESS_OFF);
    mem_read32(c, prog_ptr + 8) as i32
}

/// `0x02023514(map_id)`: stops ambient SE, evaluates chapter/progress rules and `data/ult/ds_bgm.tsv`,
/// and starts the map's BGM or ambient SE.
unsafe extern "C" fn bgm_map_update(c: *mut Cpu) {
    let lr = (*c).r[14];
    let map_id = (*c).r[0] as i32;
    let chapter = call(c, GET_CHAPTER, 0x0202_351D, [0, 0, 0, 0]) as i32;
    let game = mem_read32(c, GAME_ROOT + 4);
    call(c, SE_STOP, 0x0202_352D, [game + GAME_AMBIENT_SE_OFF, 1, 0, 0]);

    let mut ctx = MapBgmCtx { map_id, chapter, ..MapBgmCtx::default() };
    match chapter {
        6 | 7 => {
            ctx.prog = read_progress(c);
        }
        8 => {
            let p = call(c, GET_SCENARIO_STATE, 0x0202_3585, [0, 0, 0, 0]);
            ctx.state4 = mem_read32(c, p + 4) as i32;
        }
        9 => {
            let p = call(c, GET_SCENARIO_STATE, 0x0202_3593, [0, 0, 0, 0]);
            ctx.state0 = mem_read32(c, p) as i32;
        }
        10 => {
            let p = call(c, GET_SCENARIO_STATE, 0x0202_35A9, [0, 0, 0, 0]);
            ctx.state0 = mem_read32(c, p) as i32;
        }
        12 => {
            ctx.prog = read_progress(c);
            if ctx.prog != 0 && map_id != 23 {
                let ev = call(c, FIND_SCRIPT_STATE, 0x0202_35D3, [C12_07_STR, 0, 0, 0]);
                ctx.c12_07 = mem_read32(c, ev + 0x30) != 0;
                if ctx.c12_07 {
                    ctx.prog = read_progress(c);
                }
                if !(ctx.c12_07 && ctx.prog == 30) {
                    let p = call(c, GET_SCENARIO_STATE, 0x0202_35EB, [0, 0, 0, 0]);
                    ctx.state0 = mem_read32(c, p) as i32;
                }
            }
        }
        14 if map_id == 16 => {
            ctx.prog = read_progress(c);
        }
        17 if map_id == 9 => {
            ctx.prog = read_progress(c);
        }
        _ => {}
    }

    match resolve_map_bgm(bgm_table(), ctx) {
        MapBgmAction::None => {}
        MapBgmAction::PlayBgm(id) => {
            call(c, BGM_PLAY, 0x0202_3729, [id as u32, 0, 0, 0]);
        }
        MapBgmAction::AmbientSe(se_id) => {
            call(c, BGM_STOP, 0x0202_3711, [0, 15, 0, 0]);
            let game = mem_read32(c, GAME_ROOT + 4);
            call(c, SE_PLAY, 0x0202_3721, [se_id as u32, game + GAME_AMBIENT_SE_OFF, 0, 0]);
        }
    }
    ret(c, lr);
}

/// `0x02025BA8(pause, fade)`: stops/pauses BGM, clears current BGM id when `pause == 0`,
/// and stops ambient SE on maps listed in `data/ult/ds_bgm.tsv`.
unsafe extern "C" fn bgm_stop(c: *mut Cpu) {
    let lr = (*c).r[14];
    let pause = (*c).r[0];
    let fade = (*c).r[1];
    let prev_bgm = mem_read16(c, BGM_CURRENT_ID) as i16 as i32;
    IN_BGM_STOP.with(|f| f.set(true));
    call(c, BGM_STOP_RAW, 0x0202_5BB5, [0, fade, 0, 0]);
    IN_BGM_STOP.with(|f| f.set(false));
    if pause != 0 {
        emit(SoundEvent::BgmPause { bgm_id: prev_bgm, fade });
    } else {
        emit(SoundEvent::BgmStop { bgm_id: prev_bgm, fade, slot: 0 });
    }
    if pause == 0 {
        mem_write16(c, BGM_CURRENT_ID, 0xFFFF);
    }
    let game = mem_read32(c, GAME_ROOT + 4);
    let map_id = mem_read32(c, mem_read32(c, game) + 0xC) as i32;
    let table = bgm_table();
    if table.stop_ambient.iter().any(|e| e.map_id == map_id) {
        call(c, SE_STOP, 0x0202_5BE7, [game + GAME_AMBIENT_SE_OFF, fade, 0, 0]);
        let game2 = mem_read32(c, GAME_ROOT + 4);
        let map_id2 = mem_read32(c, mem_read32(c, game2) + 0xC) as i32;
        if table.stop_ambient.iter().any(|e| e.map_id == map_id2 && e.clear_map9_flag) {
            mem_write32(c, GAME_ROOT + 0x20, 0);
        }
    }
    ret(c, lr);
}

/// `0x02025C04()`: tail-calls `0x02023514(current_map_id)` without an extra poll.
unsafe extern "C" fn bgm_restore_map(c: *mut Cpu) {
    let lr = (*c).r[14];
    let game = mem_read32(c, GAME_ROOT + 4);
    let map_id = mem_read32(c, mem_read32(c, game) + 0xC);
    (*c).r[0] = map_id;
    crate::call(&mut *c, BGM_MAP_UPDATE);
    ret(c, lr);
}

/// `0x02025C18(bgm_id)`: starts BGM if `bgm_id != current` and `bgm_id != -1`
/// (resets BGM heap, loads bank, starts playback, persists current BGM id).
unsafe extern "C" fn bgm_play(c: *mut Cpu) {
    let lr = (*c).r[14];
    let id = (*c).r[0] as i32;
    let cur = mem_read16(c, BGM_CURRENT_ID) as i16 as i32;
    if cur != id && id != -1 {
        call(c, SND_HEAP_LOAD_BGM, 0x0202_5C31, [0, 0, 0, 0]);
        call(c, BGM_LOAD_BANK, 0x0202_5C37, [id as u32, 0, 0, 0]);
        call(c, BGM_START_RAW, 0x0202_5C3F, [id as u32, 0, 0, 0]);
        mem_write16(c, BGM_CURRENT_ID, id as u32);
    }
    ret(c, lr);
}

/// RODATA voice-blip pool addresses for negative SE IDs `-9999..=-9965` (`0x020564C8`).
const SE_VOICE_POOLS: [u32; 35] = [
    0x0206_0B68,
    0x0206_0B98,
    0x0206_0B88,
    0x0206_0BE8,
    0x0206_0BA0, // -9999..-9995
    0x0206_0BB8,
    0x0206_0BEC,
    0x0206_0BBC,
    0x0206_0BB4,
    0x0206_0BA4, // -9994..-9990
    0x0206_0BF0,
    0x0206_0BCC,
    0x0206_0B84,
    0x0206_0B80,
    0x0206_0BD0, // -9989..-9985
    0x0206_0BD8,
    0x0206_0BE0,
    0x0206_0BB0,
    0x0206_0BC8,
    0x0206_0B70, // -9984..-9980
    0x0206_0BC4,
    0x0206_0B7C,
    0x0206_0BC0,
    0x0206_0B8C,
    0x0206_0BDC, // -9979..-9975
    0x0206_0B9C,
    0x0206_0BD4,
    0x0206_0BA8,
    0x0206_0BE4,
    0x0206_0B94, // -9974..-9970
    0x0206_0B90,
    0x0206_0B78,
    0x0206_0B74,
    0x0206_0BAC,
    0x0206_0B6C, // -9969..-9965
];

/// Return address in `0x020564C8` for each of the 35 voice-pool `bl 0x020564A8` call sites.
const SE_VOICE_POOL_RETS: [u32; 35] = [
    0x0205_6533,
    0x0205_6619,
    0x0205_6641,
    0x0205_6551,
    0x0205_6605, // -9999..-9995
    0x0205_65C9,
    0x0205_6547,
    0x0205_65BF,
    0x0205_65D3,
    0x0205_65FB, // -9994..-9990
    0x0205_653D,
    0x0205_6597,
    0x0205_664B,
    0x0205_6655,
    0x0205_658D, // -9989..-9985
    0x0205_6579,
    0x0205_6565,
    0x0205_65DD,
    0x0205_65A1,
    0x0205_65E7, // -9984..-9980
    0x0205_65AB,
    0x0205_665F,
    0x0205_65B5,
    0x0205_6637,
    0x0205_656F, // -9979..-9975
    0x0205_660F,
    0x0205_6583,
    0x0205_65F1,
    0x0205_655B,
    0x0205_6623, // -9974..-9970
    0x0205_662D,
    0x0205_6669,
    0x0205_6673,
    0x0205_667D,
    0x0205_6687, // -9969..-9965
];

/// Pure helper: looks up the RODATA pool struct address and call-site LR for a negative voice SE ID.
pub fn se_voice_pool(se_id: i32) -> Option<(u32, u32)> {
    let idx = (se_id as u32).wrapping_add(0x270F) as usize;
    if idx < SE_VOICE_POOLS.len() {
        Some((SE_VOICE_POOLS[idx], SE_VOICE_POOL_RETS[idx]))
    } else {
        None
    }
}

/// Pure helper: checks whether a game SE ID is in range `0..0x464` (`0x02056A64`).
pub fn is_valid_se_id(se_id: i32) -> bool {
    (0..0x464).contains(&se_id)
}

/// Pure helper: checks whether a game BGM ID is in range `0..0x47` (`0x02056A7C`).
pub fn is_valid_bgm_id(bgm_id: i32) -> bool {
    (0..0x47).contains(&bgm_id)
}

/// Dispatch target for a resolved SDAT SE ID inside `se_play` (`0x02056774`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeDispatch {
    Sseq { seq_id: u32, ret_addr: u32 },
    Strm { strm_id: u32, ret_addr: u32 },
    Se { sdat_id: u32 },
}

/// Pure helper for `0x02056774`: maps a non-negative resolved SDAT ID to SSEQ, STRM, or normal SE.
pub fn classify_se_sdat(sdat_id: i32) -> SeDispatch {
    match sdat_id {
        0x800 => SeDispatch::Sseq { seq_id: 0x24, ret_addr: 0x0205_67F9 },
        0x801 => SeDispatch::Sseq { seq_id: 0x0E, ret_addr: 0x0205_67ED },
        0x802 => SeDispatch::Sseq { seq_id: 0x19, ret_addr: 0x0205_6805 },
        0x803 => SeDispatch::Sseq { seq_id: 0x1A, ret_addr: 0x0205_6811 },
        0x804 => SeDispatch::Sseq { seq_id: 0x18, ret_addr: 0x0205_681D },
        0x805..=0x80C => {
            let strm_id = (sdat_id - 0x805) as u32;
            SeDispatch::Strm { strm_id, ret_addr: 0x0205_6827 + strm_id * 10 }
        }
        0x80E..=0x81C => {
            let strm_id = (sdat_id - 0x806) as u32;
            SeDispatch::Strm { strm_id, ret_addr: 0x0205_6827 + strm_id * 10 }
        }
        _ => SeDispatch::Se { sdat_id: sdat_id as u32 },
    }
}

/// Pure helper: converts a 64-bit `dot * (127 << 12)` product into the DS 3D SE pan value.
pub fn finish_3d_pan(prod: u64) -> i32 {
    (((prod.wrapping_add(0x800)) >> 12) as i32) >> 12
}

/// `0x0205641C(obj, flag)`: sets portrait/wave active flag and seeds 3 LCG-randomized tracks when `flag != 0`.
unsafe extern "C" fn se_wave_init(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    let flag = (*c).r[1];
    mem_write32(c, obj + 0x1C, flag);
    if flag != 0 {
        let mut s = mem_read16(c, obj + 0x18);
        const A: u32 = 0x5D58_8B65;
        const B: u32 = 0x0026_9EC3;
        mem_write32(c, obj + 0x3C, s);
        mem_write32(c, obj + 0x40, A);
        mem_write32(c, obj + 0x44, B);
        for i in 0..3u32 {
            s = s.wrapping_mul(A).wrapping_add(B);
            mem_write32(c, obj + 0x3C, s);
            let v1 = (((s >> 16).wrapping_mul(0x48) >> 16) & 0xFFFF).wrapping_sub(0xC) << 12;
            mem_write32(c, obj + 0x20 + i * 4, v1);

            s = s.wrapping_mul(A).wrapping_add(B);
            mem_write32(c, obj + 0x3C, s);
            let v2 = (((s >> 16) << 12) >> 16).wrapping_add(0x800);
            mem_write32(c, obj + 0x30 + i * 4, v2);

            s = s.wrapping_mul(A).wrapping_add(B);
            mem_write32(c, obj + 0x3C, s);
            let v3 = (((s >> 16) << 1) >> 16).wrapping_add(2);
            mem_write8(c, obj + 0x2C + i, v3);

            if i + 1 < 3 {
                crate::nativechar::spend(c, 1);
            }
        }
    }
    ret(c, lr);
}

/// `0x020564A8(pool_ptr)`: picks a random SE ID from `{ base: i16, count: u16 }`, or `-1` if null.
unsafe extern "C" fn se_pool_pick(c: *mut Cpu) {
    let lr = (*c).r[14];
    let pool = (*c).r[0];
    if pool == 0 {
        (*c).r[0] = 0xFFFF_FFFF;
    } else {
        let count = mem_read16(c, pool + 2);
        let off = call(c, RAND_RANGE, 0x0205_64B7, [count, 0, 0, 0]);
        let base = mem_read16(c, pool) as i16 as i32;
        let res = (base.wrapping_add(off as i32) as i16) as i32;
        (*c).r[0] = res as u32;
    }
    ret(c, lr);
}

/// `0x020564C8(se_id)`: resolves a game SE ID (voice pool `-9999..=-9965` or table `0..0x464`) to an SDAT ID or `-1`.
unsafe extern "C" fn se_resolve_id(c: *mut Cpu) {
    let lr = (*c).r[14];
    let se_id = (*c).r[0] as i32;
    let res = if let Some((pool_ptr, ret_addr)) = se_voice_pool(se_id) {
        call(c, SE_POOL_PICK, ret_addr, [pool_ptr, 0, 0, 0])
    } else if call(c, SE_ID_VALID, 0x0205_6691, [se_id as u32, 0, 0, 0]) != 0 {
        (mem_read16(c, SE_ID_TABLE + ((se_id as u32) << 1)) as i16 as i32) as u32
    } else {
        0xFFFF_FFFF
    };
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x02056734(bgm_id)`: looks up the SDAT sequence/stream ID for `bgm_id`, or `-1` if out of range.
unsafe extern "C" fn bgm_sdat_id(c: *mut Cpu) {
    let lr = (*c).r[14];
    let bgm_id = (*c).r[0];
    let res = if call(c, BGM_ID_VALID, 0x0205_6741, [bgm_id, 0, 0, 0]) != 0 { (mem_read16(c, BGM_ID_TABLE + (bgm_id << 2)) as i16 as i32) as u32 } else { 0xFFFF_FFFF };
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x02056754(bgm_id)`: looks up the SDAT bank/group ID (`-2` = STRM) for `bgm_id`, or `-1` if out of range.
unsafe extern "C" fn bgm_bank_id(c: *mut Cpu) {
    let lr = (*c).r[14];
    let bgm_id = (*c).r[0];
    let res = if call(c, BGM_ID_VALID, 0x0205_6761, [bgm_id, 0, 0, 0]) != 0 { (mem_read16(c, BGM_ID_TABLE + 2 + (bgm_id << 2)) as i16 as i32) as u32 } else { 0xFFFF_FFFF };
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x02056774(se_id, handle, pos_ptr)`: plays an SE (or special SSEQ/STRM in `0x800..=0x81C`) and applies 3D attenuation/pan.
unsafe extern "C" fn se_play(c: *mut Cpu) {
    se_play_body(c);
}

/// ARM-mode observer for `se_play` (У7.12): a replaced DS SE is run by the Rust implementation
/// (which suppresses the DS channel and emits the event); any other SE runs the game's function.
pub(crate) unsafe extern "C" fn se_play_observer(c: *mut Cpu) {
    let se_id = (*c).r[0] as i32;
    if crate::ultaudio::should_replace_se(se_id) {
        se_play_body(c);
    } else {
        crate::services::call_original(c, SE_PLAY);
    }
}

unsafe fn se_play_body(c: *mut Cpu) {
    let lr = (*c).r[14];
    let se_id = (*c).r[0];
    let orig_handle = (*c).r[1];
    let mut handle = orig_handle;
    let pos_ptr = (*c).r[2];

    let sdat_id = call(c, SE_RESOLVE_ID, 0x0205_6783, [se_id, handle, pos_ptr, (*c).r[3]]) as i32;
    let mut kind = SeKind::Se;
    let res = if sdat_id < 0 {
        0
    } else {
        match classify_se_sdat(sdat_id) {
            SeDispatch::Sseq { seq_id, ret_addr } => {
                kind = SeKind::Sseq(seq_id);
                call(c, SND_BGM_START_SEQ, ret_addr, [handle, seq_id, sdat_id as u32, 0])
            }
            SeDispatch::Strm { strm_id, ret_addr } => {
                kind = SeKind::Strm(strm_id);
                call(c, SND_BGM_START_STRM, ret_addr, [0, strm_id, sdat_id as u32, 0])
            }
            SeDispatch::Se { sdat_id } => {
                if crate::ultaudio::should_replace_se(se_id as i32) {
                    // У7.12: the PS2 sample plays instead of this short DS SE; no DS channel starts
                    crate::ultaudio::note_suppressed_se();
                    1
                } else {
                    call(c, SND_SE_START, 0x0205_690F, [handle, 0, sdat_id, 0])
                }
            }
        }
    };

    let mut spatial = None;
    if res != 0 && pos_ptr != 0 {
        let sp_orig = (*c).r[13];
        let sp = sp_orig.wrapping_sub(0x28);
        (*c).r[13] = sp;

        for i in 0..3u32 {
            mem_write32(c, sp + 4 + i * 4, mem_read32(c, SE_3D_RIGHT_VEC + i * 4));
        }

        let saved = if handle == 0 {
            handle = call(c, SND_DEFAULT_HANDLE, 0x0205_692F, [0, 0, 0, 0]);
            Some([mem_read32(c, handle), mem_read32(c, handle + 4), mem_read32(c, handle + 8)])
        } else {
            None
        };

        let mut vol = 0x7Fi32;
        mem_write32(c, handle + 4, 0x7F);
        let dist = call(c, VEC_DISTANCE, 0x0205_694B, [pos_ptr, LISTENER_POS, 0, 0]) as i32;
        let min_dist = mem_read32(c, SE_3D_RANGE) as i32;
        if dist > min_dist {
            let range = mem_read32(c, SE_3D_RANGE + 4) as i32;
            if dist > min_dist.wrapping_add(range) {
                vol = 0;
                mem_write32(c, handle + 4, 0);
            } else {
                let num = dist.wrapping_sub(min_dist).wrapping_mul(0x7F) as u32;
                let q = call(c, FX_DIV, 0x0205_696F, [num, range as u32, 0, 0]) as i32;
                vol = 0x7Fi32.wrapping_sub(q >> 12);
                mem_write32(c, handle + 4, vol as u32);
            }
        }

        call(c, MTX_MULT_VEC43, 0x0205_6981, [pos_ptr, CAM_MTX_43, sp + 0x10, 0]);
        call(c, VEC_NORMALIZE, 0x0205_6989, [sp + 0x10, sp + 0x10, 0, 0]);
        let dot = call(c, VEC_DOT, 0x0205_6991, [sp + 0x10, sp + 4, 0, 0]) as i32;
        let lo = call(c, AEABI_LMUL, 0x0205_699D, [dot as u32, (dot >> 31) as u32, 0x7F << 12, 0]);
        let hi = (*c).r[1];
        let pan = finish_3d_pan(((hi as u64) << 32) | (lo as u64));
        mem_write32(c, handle + 8, pan as u32);
        call(c, SND_APPLY_3D, 0x0205_69B9, [handle, 0, 0, 0]);
        spatial = Some(Se3d { volume: vol.clamp(0, 127) as u8, pan: pan.clamp(-127, 127) as i8, dist });

        if let Some(s) = saved {
            mem_write32(c, handle, s[0]);
            mem_write32(c, handle + 4, s[1]);
            mem_write32(c, handle + 8, s[2]);
        }
        (*c).r[13] = sp_orig;
    }

    if sdat_id >= 0 && res != 0 {
        emit(SoundEvent::SePlay { se_id: se_id as i32, sdat_id, kind, handle: orig_handle, spatial });
    }

    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x020569E0(handle, fade)`: tail-calls `NNS` SE stop (`0x0204DD00`) without an extra poll.
unsafe extern "C" fn se_stop(c: *mut Cpu) {
    let lr = (*c).r[14];
    let handle = (*c).r[0];
    let fade = (*c).r[1];
    crate::call(&mut *c, SND_SE_STOP);
    emit(SoundEvent::SeStop { handle, fade });
    ret(c, lr);
}

/// ARM-mode observer for `se_stop` (У7.12): runs the game's stop and reports the handle to the app.
pub(crate) unsafe extern "C" fn se_stop_observer(c: *mut Cpu) {
    let handle = (*c).r[0];
    let fade = (*c).r[1];
    crate::services::call_original(c, SE_STOP);
    emit(SoundEvent::SeStop { handle, fade });
}

/// `0x020569E8(bgm_id, slot)`: starts a BGM as STRM (`bank == -2`) or SSEQ.
unsafe extern "C" fn bgm_start_raw(c: *mut Cpu) {
    let lr = (*c).r[14];
    let bgm_id = (*c).r[0];
    let slot = (*c).r[1];
    let sdat_id = call(c, BGM_SDAT_ID, 0x0205_69F5, [bgm_id, slot, 0, 0]) as i32;
    let bank_id = call(c, BGM_BANK_ID, 0x0205_69FD, [bgm_id, 0, 0, 0]) as i32;
    let res = if sdat_id < 0 {
        0
    } else if crate::ultaudio::should_replace(bgm_id as i32) {
        // У7.11: the PS2 stream plays instead of this DS BGM; the DS sequence is never started
        crate::ultaudio::note_suppressed();
        1
    } else if bank_id == -2 {
        call(c, SND_BGM_START_STRM, 0x0205_6A0F, [0, sdat_id as u32, 0, 0])
    } else {
        call(c, SND_BGM_START_SEQ, 0x0205_6A1B, [slot, sdat_id as u32, 0, 0])
    };
    if sdat_id >= 0 && res != 0 {
        emit(SoundEvent::BgmStart { bgm_id: bgm_id as i32, sdat_id, is_strm: bank_id == -2, slot });
    }
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x02056A20(slot, fade)`: stops both SSEQ and STRM BGM channels.
unsafe extern "C" fn bgm_stop_raw(c: *mut Cpu) {
    let lr = (*c).r[14];
    let slot = (*c).r[0];
    let fade = (*c).r[1];
    call(c, SND_BGM_STOP_SEQ, 0x0205_6A29, [slot, fade, 0, 0]);
    call(c, SND_BGM_STOP_STRM, 0x0205_6A31, [0, fade, 0, 0]);
    if !IN_BGM_STOP.with(Cell::get) {
        let prev_bgm = mem_read16(c, BGM_CURRENT_ID) as i16 as i32;
        emit(SoundEvent::BgmStop { bgm_id: prev_bgm, fade, slot });
    }
    ret(c, lr);
}

/// `0x02056A34(group)`: tail-calls SE group loader with `group + 3` (`0x0204DC6C`).
unsafe extern "C" fn se_load_group_off(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = (*c).r[0].wrapping_add(3);
    crate::call(&mut *c, SND_LOAD_GROUP_SE);
    ret(c, lr);
}

/// `0x02056A40(se_state, bgm_state)`: restores both SE and BGM sound heap states.
unsafe extern "C" fn snd_heap_load_both(c: *mut Cpu) {
    let lr = (*c).r[14];
    let se_state = (*c).r[0];
    let bgm_state = (*c).r[1];
    call(c, SND_HEAP_LOAD_SE, 0x0205_6A49, [se_state, bgm_state, 0, 0]);
    call(c, SND_HEAP_LOAD_BGM, 0x0205_6A4F, [bgm_state, 0, 0, 0]);
    ret(c, lr);
}

/// `0x02056A50(bgm_id)`: loads the SDAT BGM bank/group for `bgm_id` if `bank >= 0`.
unsafe extern "C" fn bgm_load_bank(c: *mut Cpu) {
    let lr = (*c).r[14];
    let bgm_id = (*c).r[0];
    let bank = call(c, BGM_BANK_ID, 0x0205_6A57, [bgm_id, 0, 0, 0]) as i32;
    let res = if bank >= 0 { call(c, SND_LOAD_GROUP_BGM, 0x0205_6A5F, [bank as u32, 0, 0, 0]) } else { 0 };
    (*c).r[0] = res;
    ret(c, lr);
}

/// `0x02056A64(se_id)`: returns 1 if `0 <= se_id < 0x464`, else 0.
unsafe extern "C" fn se_id_valid(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = u32::from(is_valid_se_id((*c).r[0] as i32));
    ret(c, lr);
}

/// `0x02056A7C(bgm_id)`: returns 1 if `0 <= bgm_id < 0x47`, else 0.
unsafe extern "C" fn bgm_id_valid(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = u32::from(is_valid_bgm_id((*c).r[0] as i32));
    ret(c, lr);
}

/// `0x02056A8C(obj)`: initializes a 3D SE/beacon object via `0x02056CD0` and returns `obj`.
unsafe extern "C" fn se_obj_ctor(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    call(c, SE_OBJ_RESET, 0x0205_6A95, [obj, 0, 0, 0]);
    (*c).r[0] = obj;
    ret(c, lr);
}

/// `0x02056A98()`: empty destructor.
unsafe extern "C" fn se_obj_dtor(c: *mut Cpu) {
    ret(c, (*c).r[14]);
}

/// `0x02056CB8(obj, x, y, z)`: enables object (`+0xC = 1`) and stores its 3D position.
unsafe extern "C" fn se_obj_set_pos(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    mem_write32(c, obj + 0xC, 1);
    mem_write32(c, obj, (*c).r[1]);
    mem_write32(c, obj + 4, (*c).r[2]);
    mem_write32(c, obj + 8, (*c).r[3]);
    ret(c, lr);
}

/// `0x02056CD0(obj)`: zeroes a 0x18-byte SE object struct.
unsafe extern "C" fn se_obj_reset(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    call(c, MEMSET, 0x0205_6CDD, [obj, 0, 0x18, 0]);
    mem_write32(c, obj + 0xC, 0);
    mem_write32(c, obj + 0x10, 0);
    mem_write32(c, obj + 0x14, 0);
    ret(c, lr);
}

/// `0x02056CE8(obj)`: marks an active SE object as dismissed (`+0x14 = 1`, `+0x10 = 0`).
unsafe extern "C" fn se_obj_stop(c: *mut Cpu) {
    let lr = (*c).r[14];
    let obj = (*c).r[0];
    if mem_read32(c, obj + 0x10) != 0 {
        mem_write32(c, obj + 0x14, 1);
        mem_write32(c, obj + 0x10, 0);
    }
    ret(c, lr);
}

/// `0x02056CF8(obj)`: returns the active flag at `[obj + 0x10]`.
unsafe extern "C" fn se_obj_active(c: *mut Cpu) {
    let lr = (*c).r[14];
    (*c).r[0] = mem_read32(c, (*c).r[0] + 0x10);
    ret(c, lr);
}

const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("playse", CMD_PLAYSE, cmd_playse),
    ("playbgm", CMD_PLAYBGM, cmd_playbgm),
    ("load_poem_se", CMD_LOAD_POEM_SE, cmd_load_poem_se),
    ("stopse", CMD_STOPSE, cmd_stopse),
    ("chapter_bgm", CMD_CHAPTER_BGM, cmd_chapter_bgm),
    ("bgm_map_update", BGM_MAP_UPDATE, bgm_map_update),
    ("bgm_stop", BGM_STOP, bgm_stop),
    ("bgm_restore_map", BGM_MAP, bgm_restore_map),
    ("bgm_play", BGM_PLAY, bgm_play),
    ("se_wave_init", SE_WAVE_INIT, se_wave_init),
    ("se_pool_pick", SE_POOL_PICK, se_pool_pick),
    ("se_resolve_id", SE_RESOLVE_ID, se_resolve_id),
    ("bgm_sdat_id", BGM_SDAT_ID, bgm_sdat_id),
    ("bgm_bank_id", BGM_BANK_ID, bgm_bank_id),
    ("se_play", SE_PLAY, se_play),
    ("se_stop", SE_STOP, se_stop),
    ("bgm_start_raw", BGM_START_RAW, bgm_start_raw),
    ("bgm_stop_raw", BGM_STOP_RAW, bgm_stop_raw),
    ("se_load_group_off", SE_LOAD_GROUP_OFF, se_load_group_off),
    ("snd_heap_load_both", SND_HEAP_LOAD_BOTH, snd_heap_load_both),
    ("bgm_load_bank", BGM_LOAD_BANK, bgm_load_bank),
    ("se_id_valid", SE_ID_VALID, se_id_valid),
    ("bgm_id_valid", BGM_ID_VALID, bgm_id_valid),
    ("se_obj_ctor", SE_OBJ_CTOR, se_obj_ctor),
    ("se_obj_dtor", SE_OBJ_DTOR, se_obj_dtor),
    ("se_obj_set_pos", SE_OBJ_SET_POS, se_obj_set_pos),
    ("se_obj_reset", SE_OBJ_RESET, se_obj_reset),
    ("se_obj_stop", SE_OBJ_STOP, se_obj_stop),
    ("se_obj_active", SE_OBJ_ACTIVE, se_obj_active),
];

/// Whether `SUNPETAL_NATIVE_SOUND` (or the `SUNPETAL_NATIVE` umbrella) requests any sound hooks.
pub fn enabled() -> bool {
    match std::env::var("SUNPETAL_NATIVE_SOUND") {
        Ok(v) if v == "0" || v.is_empty() => false,
        Ok(_) => true,
        Err(_) => crate::nativeflag::all(),
    }
}

/// Installs the selected sound native hooks (`SUNPETAL_NATIVE_SOUND=1` or comma-separated keys).
pub fn install() -> usize {
    let raw = std::env::var("SUNPETAL_NATIVE_SOUND").ok();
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
    fn decode_playbgm_covers_all_special_ids() {
        assert_eq!(decode_playbgm(0), BgmAction::Play(0));
        assert_eq!(decode_playbgm(12), BgmAction::Play(12));
        assert_eq!(decode_playbgm(-1), BgmAction::StopFade(15));
        assert_eq!(decode_playbgm(-2), BgmAction::MapDefault);
        assert_eq!(decode_playbgm(-3), BgmAction::StopAndResetHeap);
        assert_eq!(decode_playbgm(-4), BgmAction::None);
    }

    #[test]
    fn pick_chapter_bgm_matches_thresholds_and_polls() {
        let max_ch = [3, 8, 12, 18];
        let bgm = [5, -1, -2, 9];
        assert_eq!(pick_chapter_bgm(1, max_ch, bgm), (BgmAction::Play(5), 0));
        assert_eq!(pick_chapter_bgm(3, max_ch, bgm), (BgmAction::Play(5), 0));
        assert_eq!(pick_chapter_bgm(5, max_ch, bgm), (BgmAction::StopFade(15), 1));
        assert_eq!(pick_chapter_bgm(12, max_ch, bgm), (BgmAction::MapDefault, 2));
        assert_eq!(pick_chapter_bgm(15, max_ch, bgm), (BgmAction::Play(9), 3));
        assert_eq!(pick_chapter_bgm(19, max_ch, bgm), (BgmAction::None, 3));
    }

    #[test]
    fn ds_bgm_tsv_parses_and_resolves_map_defaults() {
        let t = bgm_table();
        assert_eq!(t.rules.len(), 19);
        assert_eq!(t.maps.len(), 12);
        assert_eq!(t.stop_ambient.len(), 5);

        let def = |map_id, chapter| resolve_map_bgm(t, MapBgmCtx { map_id, chapter, ..Default::default() });
        assert_eq!(def(8, 1), MapBgmAction::None);
        assert_eq!(def(8, 8), MapBgmAction::PlayBgm(18));
        assert_eq!(def(9, 1), MapBgmAction::PlayBgm(19));
        assert_eq!(def(16, 1), MapBgmAction::PlayBgm(36));
        assert_eq!(def(23, 1), MapBgmAction::PlayBgm(7));
        assert_eq!(def(24, 1), MapBgmAction::AmbientSe(281));
        assert_eq!(def(62, 1), MapBgmAction::PlayBgm(29));
        assert_eq!(def(63, 1), MapBgmAction::PlayBgm(25));
        assert_eq!(def(71, 1), MapBgmAction::PlayBgm(29));
        assert_eq!(def(73, 1), MapBgmAction::PlayBgm(29));
        assert_eq!(def(78, 1), MapBgmAction::AmbientSe(60));
        assert_eq!(def(79, 1), MapBgmAction::AmbientSe(281));
        assert_eq!(def(82, 1), MapBgmAction::PlayBgm(25));
        assert_eq!(def(46, 1), MapBgmAction::None);
    }

    #[test]
    fn ds_bgm_tsv_resolves_chapter_overrides() {
        let t = bgm_table();
        // Ch 0 map 78 skipped
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 78, chapter: 0, ..Default::default() }), MapBgmAction::None);
        // Ch 6 progress guards
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 6, prog: 15, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 6, prog: 20, ..Default::default() }), MapBgmAction::PlayBgm(19));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 6, prog: 90, ..Default::default() }), MapBgmAction::None);
        // Ch 7 map 23 override vs guard vs default
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 7, prog: 21, ..Default::default() }), MapBgmAction::PlayBgm(17));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 7, prog: 89, ..Default::default() }), MapBgmAction::PlayBgm(7));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 7, prog: 90, ..Default::default() }), MapBgmAction::None);
        // Ch 8/9/10 state guards
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 8, chapter: 8, state4: 1, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 9, state0: 12, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 10, state0: 110, ..Default::default() }), MapBgmAction::None);
        // Ch 12 prog/map/script/state guards
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 12, prog: 0, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 23, chapter: 12, prog: 1, ..Default::default() }), MapBgmAction::PlayBgm(28));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 12, prog: 30, c12_07: true, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 12, prog: 30, c12_07: false, state0: 39, ..Default::default() }), MapBgmAction::PlayBgm(19));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 12, prog: 1, state0: 40, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 73, chapter: 12, prog: 1, ..Default::default() }), MapBgmAction::None);
        // Ch 14 map 16 progress ranges
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 16, chapter: 14, prog: 30, ..Default::default() }), MapBgmAction::PlayBgm(56));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 16, chapter: 14, prog: 110, ..Default::default() }), MapBgmAction::PlayBgm(57));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 16, chapter: 14, prog: 180, ..Default::default() }), MapBgmAction::PlayBgm(49));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 16, chapter: 14, prog: 260, ..Default::default() }), MapBgmAction::PlayBgm(36));
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 16, chapter: 14, prog: 310, ..Default::default() }), MapBgmAction::PlayBgm(36));
        // Ch 17 map 9 guard
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 17, prog: 30, ..Default::default() }), MapBgmAction::None);
        assert_eq!(resolve_map_bgm(t, MapBgmCtx { map_id: 9, chapter: 17, prog: 29, ..Default::default() }), MapBgmAction::PlayBgm(19));
    }

    #[test]
    fn se_and_bgm_id_ranges_and_voice_pools() {
        assert!(!is_valid_se_id(-1));
        assert!(is_valid_se_id(0));
        assert!(is_valid_se_id(0x463));
        assert!(!is_valid_se_id(0x464));

        assert!(!is_valid_bgm_id(-1));
        assert!(is_valid_bgm_id(0));
        assert!(is_valid_bgm_id(0x46));
        assert!(!is_valid_bgm_id(0x47));

        assert_eq!(se_voice_pool(-10000), None);
        assert_eq!(se_voice_pool(-9999), Some((0x0206_0B68, 0x0205_6533)));
        assert_eq!(se_voice_pool(-9965), Some((0x0206_0B6C, 0x0205_6687)));
        assert_eq!(se_voice_pool(-9964), None);
        assert_eq!(se_voice_pool(0), None);
    }

    #[test]
    fn classify_se_sdat_routes_sseq_strm_and_se() {
        assert_eq!(classify_se_sdat(0x800), SeDispatch::Sseq { seq_id: 0x24, ret_addr: 0x0205_67F9 });
        assert_eq!(classify_se_sdat(0x801), SeDispatch::Sseq { seq_id: 0x0E, ret_addr: 0x0205_67ED });
        assert_eq!(classify_se_sdat(0x804), SeDispatch::Sseq { seq_id: 0x18, ret_addr: 0x0205_681D });
        assert_eq!(classify_se_sdat(0x805), SeDispatch::Strm { strm_id: 0, ret_addr: 0x0205_6827 });
        assert_eq!(classify_se_sdat(0x80C), SeDispatch::Strm { strm_id: 7, ret_addr: 0x0205_686D });
        assert_eq!(classify_se_sdat(0x80D), SeDispatch::Se { sdat_id: 0x80D });
        assert_eq!(classify_se_sdat(0x80E), SeDispatch::Strm { strm_id: 8, ret_addr: 0x0205_6877 });
        assert_eq!(classify_se_sdat(0x81C), SeDispatch::Strm { strm_id: 22, ret_addr: 0x0205_6903 });
        assert_eq!(classify_se_sdat(0x81D), SeDispatch::Se { sdat_id: 0x81D });
        assert_eq!(classify_se_sdat(42), SeDispatch::Se { sdat_id: 42 });
    }

    #[test]
    fn finish_3d_pan_matches_fx32_rounding() {
        let mul = |dot: i32| ((dot as i64).wrapping_mul(0x7F << 12)) as u64;
        assert_eq!(finish_3d_pan(mul(0)), 0);
        assert_eq!(finish_3d_pan(mul(4096)), 127);
        assert_eq!(finish_3d_pan(mul(-4096)), -127);
        assert_eq!(finish_3d_pan(mul(2048)), 63);
    }

    #[test]
    fn format_event_covers_all_variants() {
        assert_eq!(format_event(100, SoundEvent::BgmStart { bgm_id: 7, sdat_id: 12, is_strm: false, slot: 0 }), "sound-event vb=100 BGM 7 start sdat=12 kind=sseq slot=0");
        assert_eq!(format_event(105, SoundEvent::BgmStart { bgm_id: 19, sdat_id: 3, is_strm: true, slot: 0 }), "sound-event vb=105 BGM 19 start sdat=3 kind=strm slot=0");
        assert_eq!(format_event(110, SoundEvent::BgmStop { bgm_id: 7, fade: 15, slot: 0 }), "sound-event vb=110 BGM 7 stop fade=15 slot=0");
        assert_eq!(format_event(115, SoundEvent::BgmPause { bgm_id: 7, fade: 15 }), "sound-event vb=115 BGM 7 pause fade=15");
        assert_eq!(
            format_event(120, SoundEvent::SePlay { se_id: 42, sdat_id: 55, kind: SeKind::Se, handle: 0x0207_5A90, spatial: None }),
            "sound-event vb=120 SE 42 start sdat=55 kind=se handle=0x2075a90"
        );
        assert_eq!(
            format_event(
                125,
                SoundEvent::SePlay { se_id: 281, sdat_id: 0x805, kind: SeKind::Strm(0), handle: 0x0207_5B6C, spatial: Some(Se3d { volume: 96, pan: -32, dist: 4096 }) }
            ),
            "sound-event vb=125 SE 281 start sdat=2053 kind=strm:0 handle=0x2075b6c vol=96 pan=-32 dist=4096"
        );
        assert_eq!(format_event(130, SoundEvent::SeStop { handle: 0x0207_5B6C, fade: 1 }), "sound-event vb=130 SE stop handle=0x2075b6c fade=1");
    }

    #[test]
    fn sound_sink_receives_and_clears_events() {
        use std::sync::{Arc, Mutex as StdMutex};
        let got: Arc<StdMutex<Vec<(u64, SoundEvent)>>> = Arc::new(StdMutex::new(Vec::new()));
        let got_c = Arc::clone(&got);
        set_sink(Some(Box::new(move |vb, ev| {
            got_c.lock().unwrap().push((vb, ev));
        })));
        let ev = SoundEvent::BgmStart { bgm_id: 19, sdat_id: 2, is_strm: true, slot: 0 };
        emit(ev);
        set_sink(None);
        emit(SoundEvent::BgmStop { bgm_id: 19, fade: 15, slot: 0 });
        let events = got.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].1, ev);
    }
}
