//! PS2 audio replacement seam (У7.11–У7.12, `docs/ULTIMATE-IMPORT.md`): knows which DS BGM/SE ids
//! the app has PS2 tracks/samples for (registered from the `AUDI` index and the mapping tables),
//! suppresses the DS BGM/SE start for them (so its player channels sum to zero) and emits the
//! same [`SoundEvent`]s as the native sound manager when the ARM sound code is running.
use crate::abi::Cpu;
use crate::nativesound::SoundEvent;
use crate::services::{call_original, mem_read16};
use std::cell::Cell;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const BGM_CURRENT_ID: u32 = 0x0209_94C8;
const BGM_ID_TABLE: u32 = 0x0206_0C00;
/// Replaced game functions (Thumb entry keys, as in `nativesound.rs`).
const BGM_STOP: u32 = 0x0202_5BA9;
const BGM_START_RAW: u32 = 0x0205_69E9;
const BGM_STOP_RAW: u32 = 0x0205_6A21;
const SE_PLAY: u32 = 0x0205_6775;
const SE_STOP: u32 = 0x0205_69E1;

static REPLACED: OnceLock<Mutex<HashSet<i32>>> = OnceLock::new();
static REPLACED_SE: OnceLock<Mutex<HashSet<i32>>> = OnceLock::new();
static RUNTIME_ENABLED: AtomicBool = AtomicBool::new(false);
static SUPPRESSED_STARTS: AtomicU64 = AtomicU64::new(0);
static SUPPRESSED_SE_STARTS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static IN_BGM_STOP: Cell<bool> = const { Cell::new(false) };
}

/// Whether `SUNPETAL_ULT_AUDIO` is explicitly set in the environment.
pub fn env_enabled() -> bool {
    std::env::var("SUNPETAL_ULT_AUDIO").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// Enables or disables PS2 audio replacement from the app menu (`[ultimate] audio`, У10.3).
pub fn set_enabled(on: bool) {
    RUNTIME_ENABLED.store(on, Ordering::Relaxed);
}

/// Whether PS2 audio replacement is active (`SUNPETAL_ULT_AUDIO` or the menu toggle).
pub fn enabled() -> bool {
    env_enabled() || RUNTIME_ENABLED.load(Ordering::Relaxed)
}

fn replaced_set() -> &'static Mutex<HashSet<i32>> {
    REPLACED.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Sets the DS BGM ids that have a PS2 replacement track (called by the app before boot).
pub fn set_replaced_bgm<I: IntoIterator<Item = i32>>(ids: I) {
    let mut guard = replaced_set().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *guard = ids.into_iter().collect();
}

/// Whether the DS BGM id has a PS2 replacement.
pub fn replaced_bgm(id: i32) -> bool {
    replaced_set().lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&id)
}

/// Whether the DS BGM start for `id` must be skipped and replaced by the PS2 stream.
pub fn should_replace(id: i32) -> bool {
    enabled() && replaced_bgm(id)
}

fn replaced_se_set() -> &'static Mutex<HashSet<i32>> {
    REPLACED_SE.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Sets the DS SE ids that have a PS2 sample (called by the app before boot).
pub fn set_replaced_se<I: IntoIterator<Item = i32>>(ids: I) {
    let mut guard = replaced_se_set().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *guard = ids.into_iter().collect();
}

/// Whether the DS SE id has a PS2 replacement.
pub fn replaced_se(id: i32) -> bool {
    replaced_se_set().lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&id)
}

/// Whether the DS SE start for `id` must be skipped and replaced by the PS2 sample.
pub fn should_replace_se(id: i32) -> bool {
    enabled() && replaced_se(id)
}

/// Counts DS BGM starts suppressed for PS2 replacement (a diagnostic for the CT).
pub fn note_suppressed() {
    SUPPRESSED_STARTS.fetch_add(1, Ordering::Relaxed);
}

/// How many DS BGM starts were suppressed since boot.
pub fn suppressed_starts() -> u64 {
    SUPPRESSED_STARTS.load(Ordering::Relaxed)
}

/// Counts DS SE starts suppressed for PS2 replacement (a diagnostic for the CT).
pub fn note_suppressed_se() {
    SUPPRESSED_SE_STARTS.fetch_add(1, Ordering::Relaxed);
}

/// How many DS SE starts were suppressed since boot.
pub fn suppressed_se_starts() -> u64 {
    SUPPRESSED_SE_STARTS.load(Ordering::Relaxed)
}

/// Installs the ARM-mode observer/replacement hooks (when native sound is not installed).
/// Returns the number of hooked functions.
pub fn install() -> usize {
    crate::machine(|m| {
        m.override_fn(9, BGM_START_RAW, bgm_start_raw_hook);
        m.override_fn(9, BGM_STOP_RAW, bgm_stop_raw_hook);
        m.override_fn(9, BGM_STOP, bgm_stop_hook);
        m.override_fn(9, SE_PLAY, crate::nativesound::se_play_observer);
        m.override_fn(9, SE_STOP, crate::nativesound::se_stop_observer);
    });
    5
}

unsafe fn bgm_table_ids(c: *mut Cpu, id: i32) -> (i32, i32) {
    if (0..0x47).contains(&id) {
        let off = BGM_ID_TABLE + (id as u32) * 4;
        let sdat = (mem_read16(c, off) as u16 as i16) as i32;
        let bank = (mem_read16(c, off + 2) as u16 as i16) as i32;
        (sdat, bank)
    } else {
        (-1, -1)
    }
}

unsafe extern "C" fn bgm_start_raw_hook(c: *mut Cpu) {
    let lr = (*c).r[14];
    let bgm_id = (*c).r[0] as i32;
    let slot = (*c).r[1];
    let (sdat, bank) = bgm_table_ids(c, bgm_id);
    if should_replace(bgm_id) {
        note_suppressed();
        if sdat >= 0 {
            crate::nativesound::emit_event(SoundEvent::BgmStart { bgm_id, sdat_id: sdat, is_strm: bank == -2, slot });
        }
        (*c).r[0] = 1;
        (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
        return;
    }
    call_original(c, BGM_START_RAW);
    let res = (*c).r[0];
    if sdat >= 0 && res != 0 {
        crate::nativesound::emit_event(SoundEvent::BgmStart { bgm_id, sdat_id: sdat, is_strm: bank == -2, slot });
    }
}

unsafe extern "C" fn bgm_stop_raw_hook(c: *mut Cpu) {
    let slot = (*c).r[0];
    let fade = (*c).r[1];
    let prev_bgm = (mem_read16(c, BGM_CURRENT_ID) as u16 as i16) as i32;
    call_original(c, BGM_STOP_RAW);
    if !IN_BGM_STOP.with(Cell::get) {
        crate::nativesound::emit_event(SoundEvent::BgmStop { bgm_id: prev_bgm, fade, slot });
    }
}

unsafe extern "C" fn bgm_stop_hook(c: *mut Cpu) {
    let pause = (*c).r[0];
    let fade = (*c).r[1];
    let prev_bgm = (mem_read16(c, BGM_CURRENT_ID) as u16 as i16) as i32;
    IN_BGM_STOP.with(|f| f.set(true));
    call_original(c, BGM_STOP);
    IN_BGM_STOP.with(|f| f.set(false));
    if pause != 0 {
        crate::nativesound::emit_event(SoundEvent::BgmPause { bgm_id: prev_bgm, fade });
    } else {
        crate::nativesound::emit_event(SoundEvent::BgmStop { bgm_id: prev_bgm, fade, slot: 0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaced_set_is_gated_by_the_flag_and_clears() {
        // one test body: the env is the process's and the set is global
        std::env::remove_var("SUNPETAL_ULT_AUDIO");
        set_replaced_bgm([5, 64]);
        assert!(replaced_bgm(64));
        assert!(!replaced_bgm(7));
        assert!(!should_replace(64), "off without SUNPETAL_ULT_AUDIO");
        std::env::set_var("SUNPETAL_ULT_AUDIO", "1");
        assert!(should_replace(64));
        assert!(!should_replace(7));
        std::env::set_var("SUNPETAL_ULT_AUDIO", "0");
        assert!(!should_replace(64));
        set_replaced_bgm([]);
        assert!(!replaced_bgm(64));
        // У7.12: the SE set is gated by the same flag and clears too
        set_replaced_se([61, 68]);
        assert!(replaced_se(61));
        assert!(!should_replace_se(61), "off without SUNPETAL_ULT_AUDIO");
        std::env::set_var("SUNPETAL_ULT_AUDIO", "1");
        assert!(should_replace_se(61));
        assert!(!should_replace_se(62));
        set_replaced_se([]);
        assert!(!replaced_se(61));
        std::env::remove_var("SUNPETAL_ULT_AUDIO");
    }
}
