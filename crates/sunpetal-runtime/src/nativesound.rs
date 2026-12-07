//! Native sound script handlers and ARM9 sound manager (K-231, step Э7, `docs/NATIVE-SOUND.md`).
//! Behind `SUNPETAL_NATIVE_SOUND=1` (also included under the `SUNPETAL_NATIVE=1` umbrella;
//! a comma-separated key list selects a subset for bisection).
use crate::abi::Cpu;
use crate::services::{mem_read32, mem_write16, mem_write32};

const SCRIPT_CTX: u32 = 0x0207_596C; // +0x1C: current command node ptr
const SCRIPT_STATE: u32 = 0x0207_59EC; // +0x1C: saved SE heap state
const SE_SAVED_IDS: u32 = 0x0207_5A40; // 3 x i16 active script SE ids
const SE_COMMON_HANDLE: u32 = 0x0207_5A90; // default SE handle (slot outside 1..=3)
const SE_OBJ_SLOTS: u32 = 0x0207_5B38; // 6 x u32 ambient/poem SE object pointers
const SE_HANDLES: u32 = 0x0207_5B6C; // 3 x 12-byte script SE handles
const SE_PERSIST_IDS: u32 = 0x0209_94C2; // 3 x i16 persisted SE ids (in save block)
const POEM_GROUP_IDX: u32 = 0x0207_40A4; // active poem SE group index (>0 -> table)
const POEM_GROUP_TABLE: u32 = 0x0206_57D4; // 8-byte stride table of SDAT group ids

// Hooked Thumb addresses (Э7.2: 5 remaining sound script command handlers)
const CMD_PLAYSE: u32 = 0x0204_81A5;
const CMD_PLAYBGM: u32 = 0x0204_8201;
const CMD_LOAD_POEM_SE: u32 = 0x0204_A545;
const CMD_STOPSE: u32 = 0x0204_A7E9;
const CMD_CHAPTER_BGM: u32 = 0x0204_AC81;

// ARM9 callees (until Э7.3–Э7.4 replace the manager layer)
const GET_CHAPTER: u32 = 0x0202_4A0D;
const BGM_STOP: u32 = 0x0202_5BA9;
const BGM_MAP: u32 = 0x0202_5C05;
const BGM_PLAY: u32 = 0x0202_5C19;
const SND_HEAP_SAVE_SE: u32 = 0x0204_DC05;
const SND_HEAP_LOAD_SE: u32 = 0x0204_DC35;
const SND_HEAP_LOAD_BGM: u32 = 0x0204_DC51;
const SND_LOAD_GROUP_SE: u32 = 0x0204_DC6D;
const SE_PLAY: u32 = 0x0205_6775;
const SE_STOP: u32 = 0x0205_69E1;
const SE_OBJ_STOP: u32 = 0x0205_6CE9;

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

const ALL: &[(&str, u32, unsafe extern "C" fn(*mut Cpu))] = &[
    ("playse", CMD_PLAYSE, cmd_playse),
    ("playbgm", CMD_PLAYBGM, cmd_playbgm),
    ("load_poem_se", CMD_LOAD_POEM_SE, cmd_load_poem_se),
    ("stopse", CMD_STOPSE, cmd_stopse),
    ("chapter_bgm", CMD_CHAPTER_BGM, cmd_chapter_bgm),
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
}
