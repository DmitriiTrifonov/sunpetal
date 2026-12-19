//! У8.5 CT: intercepts DS movie start/end (`MOVIE_START` / `MOVIE_STOP`) on `blind.input`,
//! verifying `movie00 start/end` and deterministic start vblank across runs (both ARM and native).
//! Needs `SUNPETAL_ROM`; skipped without.
#![cfg(has_generated)]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use sunpetal_runtime::nds::{self, Config};
use sunpetal_runtime::ultvideo::{set_sink, MovieEvent};

fn run_once(rom: PathBuf, input: String, native: bool, tag: &str) -> Vec<(u64, MovieEvent)> {
    std::env::set_var("SUNPETAL_VIDEO_LOG", "1");
    if native {
        std::env::set_var("SUNPETAL_NATIVE", "1");
    } else {
        std::env::set_var("SUNPETAL_NATIVE", "0");
        std::env::set_var("SUNPETAL_NATIVE_UI", "0");
    }
    let events: Arc<Mutex<Vec<(u64, MovieEvent)>>> = Arc::new(Mutex::new(Vec::new()));
    let got = events.clone();
    set_sink(Some(Box::new(move |vb, ev| {
        got.lock().unwrap().push((vb, ev));
    })));
    let mut cfg = Config::new(rom);
    cfg.out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("ult_video_{tag}"));
    cfg.stop_vblanks = 1200;
    cfg.input = input;
    nds::boot(cfg).expect("boot");
    while nds::run_frame() {}
    set_sink(None);
    let out = events.lock().unwrap().clone();
    out
}

#[test]
fn movie00_start_and_end_are_intercepted_stably_on_blind_input() {
    let Some(rom) = std::env::var_os("SUNPETAL_ROM").map(PathBuf::from) else {
        eprintln!("skipped: SUNPETAL_ROM is not set");
        return;
    };
    let blind_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../build/gpu-parity/blind.input");
    let input = std::fs::read_to_string(&blind_path).unwrap_or_else(|_| "500:START:9,900:A:9".to_string()).trim().to_string();

    let run1 = {
        let r = rom.clone();
        let i = input.clone();
        std::thread::Builder::new().stack_size(64 << 20).spawn(move || run_once(r, i, false, "arm1")).unwrap().join().unwrap()
    };
    let run2 = {
        let r = rom.clone();
        let i = input.clone();
        std::thread::Builder::new().stack_size(64 << 20).spawn(move || run_once(r, i, false, "arm2")).unwrap().join().unwrap()
    };
    let run_native = {
        let r = rom;
        let i = input;
        std::thread::Builder::new().stack_size(64 << 20).spawn(move || run_once(r, i, true, "native")).unwrap().join().unwrap()
    };

    for (label, evs) in [("arm1", &run1), ("arm2", &run2), ("native", &run_native)] {
        eprintln!("{label}: {evs:?}");
        let start = evs.iter().find(|(_, e)| matches!(e, MovieEvent::Start { name, .. } if name == "movie00"));
        let end = evs.iter().find(|(_, e)| matches!(e, MovieEvent::End { name, .. } if name == "movie00"));
        let (vb_start, _) = start.unwrap_or_else(|| panic!("{label}: missing movie00 start"));
        let (vb_end, _) = end.unwrap_or_else(|| panic!("{label}: missing movie00 end"));
        assert!(vb_end > vb_start, "{label}: movie00 end ({vb_end}) must be after start ({vb_start})");
    }
    assert_eq!(run1, run2, "movie00 events/vblanks must be identical across runs");
    assert_eq!(run1, run_native, "movie00 events/vblanks must match between ARM and native");
}

#[cfg(feature = "debug-tools")]
fn save_upper_png(path: &std::path::Path, scale: usize, rgba: &[u8]) {
    let (w, h) = (256 * scale, 192 * scale);
    let mut rgb = Vec::with_capacity(w * h * 3);
    for p in rgba[..w * h * 4].chunks_exact(4) {
        rgb.extend_from_slice(&p[..3]);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let f = std::fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}

/// У8.8 helper/CT: boots the ROM, switches the mode controller to `mode 5` (`arm9_ov5`, which
/// `<PLAYMOVIE>` in `C00_13` / `C00_13a` invokes to play `Move/movie01.vx`), verifies `movie01`
/// start/end, and when `SUNPETAL_U88_OUT` is set dumps 10 evenly-spaced upper-screen PNGs plus
/// `manifest.tsv` for correlation against PS2 `MOVIE.BIN` stream 1.
#[cfg(feature = "debug-tools")]
#[test]
fn movie01_plays_via_ov5_and_optionally_dumps_frames() {
    let Some(rom) = std::env::var_os("SUNPETAL_ROM").map(PathBuf::from) else {
        eprintln!("skipped: SUNPETAL_ROM is not set");
        return;
    };
    let out_dir = std::env::var_os("SUNPETAL_U88_OUT").map(PathBuf::from);
    if out_dir.is_none() {
        eprintln!("skipped: SUNPETAL_U88_OUT is not set (full ~16k vblank movie01 run)");
        return;
    }
    let out_dir = out_dir.unwrap();
    let res = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            std::env::set_var("SUNPETAL_VIDEO_LOG", "1");
            std::env::set_var("SUNPETAL_NATIVE", "0");
            std::env::set_var("SUNPETAL_NATIVE_UI", "0");
            let events: Arc<Mutex<Vec<(u64, MovieEvent)>>> = Arc::new(Mutex::new(Vec::new()));
            let got = events.clone();
            set_sink(Some(Box::new(move |vb, ev| {
                got.lock().unwrap().push((vb, ev));
            })));
            let mut cfg = Config::new(rom);
            cfg.out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ult_video_movie01");
            cfg.stop_vblanks = 20_000;
            nds::boot(cfg).expect("boot");
            nds::set_draw(false);

            // Wait for mode controller to initialise, then switch to mode 5 (arm9_ov5 = Move/movie01.vx)
            const MODE_CONTROL: u32 = 0x0206_9B64;
            const MODE_MOVIE: u32 = 5;
            let mut switched = false;
            let sample_dts: [u64; 10] = [1200, 2700, 4200, 5700, 7200, 8700, 10200, 11700, 13200, 14700];
            let mut next_sample = 0usize;
            let mut vb_start: Option<u64> = None;
            let mut vb_end: Option<u64> = None;
            let mut manifest = String::from("index\tdt_vblanks\tvb\tfile\n");

            loop {
                let vb = nds::vblanks();
                let want_shot = vb_start.is_some() && next_sample < sample_dts.len() && vb >= vb_start.unwrap() + sample_dts[next_sample];
                if want_shot {
                    nds::set_draw(true);
                }
                if !nds::run_frame() {
                    break;
                }
                if want_shot {
                    let (scale, rgba) = nds::screens_rgba();
                    nds::set_draw(false);
                    let fname = format!("ds_{:02}.png", next_sample);
                    save_upper_png(&out_dir.join(&fname), scale, &rgba);
                    let cur_vb = nds::vblanks();
                    manifest.push_str(&format!("{}\t{}\t{}\t{}\n", next_sample, cur_vb - vb_start.unwrap(), cur_vb, fname));
                    next_sample += 1;
                }

                if !switched && nds::vblanks() >= 200 {
                    if let Some(b) = nds::debug::peek(MODE_CONTROL, 4) {
                        let task = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                        if task != 0 {
                            assert!(nds::debug::poke(task + 0x14, &[0; 8]));
                            assert!(nds::debug::poke(MODE_CONTROL + 4, &MODE_MOVIE.to_le_bytes()));
                            assert!(nds::debug::poke(MODE_CONTROL + 8, &0u32.to_le_bytes()));
                            switched = true;
                        }
                    }
                }

                {
                    let evs = events.lock().unwrap();
                    if vb_start.is_none() {
                        if let Some((v, _)) = evs.iter().find(|(_, e)| matches!(e, MovieEvent::Start { name, .. } if name == "movie01")) {
                            vb_start = Some(*v);
                        }
                    }
                    if vb_end.is_none() {
                        if let Some((v, _)) = evs.iter().find(|(_, e)| matches!(e, MovieEvent::End { name, .. } if name == "movie01")) {
                            vb_end = Some(*v);
                            break;
                        }
                    }
                }
            }
            set_sink(None);
            std::fs::create_dir_all(&out_dir).unwrap();
            std::fs::write(out_dir.join("manifest.tsv"), manifest).unwrap();
            (vb_start, vb_end, next_sample)
        })
        .unwrap()
        .join()
        .unwrap();

    eprintln!("movie01: start={:?} end={:?} samples={}", res.0, res.1, res.2);
    let vb_start = res.0.expect("movie01 did not start");
    let vb_end = res.1.expect("movie01 did not finish");
    assert!(vb_end > vb_start + 10_000, "movie01 too short: {}..{}", vb_start, vb_end);
    assert_eq!(res.2, 10, "expected 10 sampled frames");
}
