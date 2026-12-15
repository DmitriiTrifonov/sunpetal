//! У7.11–У7.12 CT: on PLAYBGM/PLAYSE the replaced DS BGM sequence/SE is never started (its player
//! channels stay silent) and the SoundEvent seam reports the PS2 track/sample to play. Needs the
//! ROM; skipped without.
#![cfg(has_generated)]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use sunpetal_runtime::nativesound::{set_sink, SoundEvent};
use sunpetal_runtime::nds::{self, Config};

fn run(arm: bool) -> (Vec<SoundEvent>, u64, u16, usize, u64, u16, usize) {
    let Some(rom) = std::env::var_os("SUNPETAL_ROM").map(PathBuf::from) else {
        return (Vec::new(), 0, 0, 0, 0, 0, 0);
    };
    std::env::set_var("SUNPETAL_ULT_AUDIO", "1");
    if arm {
        std::env::set_var("SUNPETAL_NATIVE_SOUND", "0");
        std::env::set_var("SUNPETAL_NATIVE", "0");
    } else {
        std::env::set_var("SUNPETAL_NATIVE_SOUND", "1");
        std::env::remove_var("SUNPETAL_NATIVE");
    }
    // replace every BGM/SE id: the boot/menu sound must come from the app, not from the DS hardware
    sunpetal_runtime::ultaudio::set_replaced_bgm(0..0x47);
    sunpetal_runtime::ultaudio::set_replaced_se(0..0x464);
    let events: Arc<Mutex<Vec<SoundEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let got = events.clone();
    set_sink(Some(Box::new(move |_vb, ev| {
        if matches!(ev, SoundEvent::BgmStart { .. } | SoundEvent::BgmStop { .. } | SoundEvent::BgmPause { .. } | SoundEvent::SePlay { .. } | SoundEvent::SeStop { .. }) {
            got.lock().unwrap().push(ev);
        }
    })));
    let mut cfg = Config::new(rom);
    cfg.out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(if arm { "ult_audio_arm" } else { "ult_audio_native" });
    cfg.stop_vblanks = 1600;
    cfg.input = (400..1500).step_by(100).map(|v| format!("{}:START", v)).collect::<Vec<_>>().join(",");
    nds::boot(cfg).expect("boot");
    nds::set_sound_keep(true);
    let mut saw_start = false;
    let mut after_start_frames = 0u32;
    let mut active_after_start = 0u16;
    let mut loud_after_start = 0usize;
    let mut saw_se = false;
    let mut after_se_frames = 0u32;
    let mut active_after_se = 0u16;
    let mut loud_after_se = 0usize;
    let suppressed_before = sunpetal_runtime::ultaudio::suppressed_starts();
    let suppressed_se_before = sunpetal_runtime::ultaudio::suppressed_se_starts();
    loop {
        if !nds::run_frame() {
            break;
        }
        let samples = nds::take_samples();
        let evs = events.lock().unwrap().clone();
        if !saw_start && evs.iter().any(|e| matches!(e, SoundEvent::BgmStart { .. })) {
            saw_start = true;
        }
        if saw_start && after_start_frames < 10 {
            // the first frames after PLAYBGM: the DS BGM player must not have keyed on any channel
            after_start_frames += 1;
            active_after_start |= nds::sound_active_channels();
            loud_after_start += samples.iter().filter(|s| s.unsigned_abs() > 1000).count();
        }
        if !saw_se && evs.iter().any(|e| matches!(e, SoundEvent::SePlay { .. })) {
            saw_se = true;
        }
        if saw_se && after_se_frames < 10 {
            after_se_frames += 1;
            active_after_se |= nds::sound_active_channels();
            loud_after_se += samples.iter().filter(|s| s.unsigned_abs() > 1000).count();
        }
    }
    let evs = events.lock().unwrap().clone();
    set_sink(None);
    sunpetal_runtime::ultaudio::set_replaced_bgm([]);
    sunpetal_runtime::ultaudio::set_replaced_se([]);
    let suppressed = sunpetal_runtime::ultaudio::suppressed_starts() - suppressed_before;
    let suppressed_se = sunpetal_runtime::ultaudio::suppressed_se_starts() - suppressed_se_before;
    (evs, suppressed, active_after_start, loud_after_start, suppressed_se, active_after_se, loud_after_se)
}

#[test]
fn replaced_playbgm_suppresses_ds_sequence_and_emits_start() {
    if std::env::var_os("SUNPETAL_ROM").is_none() {
        eprintln!("skipped: SUNPETAL_ROM is not set");
        return;
    }
    for (name, arm) in [("native", false), ("arm", true)] {
        // a fresh thread: the runtime keeps its machine (and its overrides) per thread
        let (events, suppressed, active, loud, suppressed_se, active_se, loud_se) =
            std::thread::Builder::new().stack_size(64 << 20).spawn(move || run(arm)).unwrap().join().unwrap();
        eprintln!("{} events={} suppressed={}/{} active_mask={:#06x}/{:#06x} loud={}/{}", name, events.len(), suppressed, suppressed_se, active, active_se, loud, loud_se);
        assert!(events.iter().any(|e| matches!(e, SoundEvent::BgmStart { .. })), "{}: no BgmStart event", name);
        assert!(suppressed > 0, "{}: no DS BGM start was suppressed", name);
        assert_eq!(loud, 0, "{}: DS output is loud after the replaced BGM start (active mask {:#06x})", name, active);
        assert!(events.iter().any(|e| matches!(e, SoundEvent::SePlay { .. })), "{}: no SePlay event", name);
        assert!(suppressed_se > 0, "{}: no DS SE start was suppressed", name);
        assert_eq!(loud_se, 0, "{}: DS output is loud after the replaced SE start (active mask {:#06x})", name, active_se);
    }
}
