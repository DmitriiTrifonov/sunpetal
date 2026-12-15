//! Headless DS audio renderer via the game's NitroSDK ARM9/ARM7 sound driver (У7.2).
//!
//! Boots the ROM with 2D/3D drawing off, waits until the NitroSDK sound manager is ready,
//! locks out the game's own sound calls, and drives the real `NNS_Snd*` wrappers directly
//! while capturing the SPU mixer's 32 728 Hz stereo PCM (`nds::take_samples`).
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::abi::Cpu;
use crate::nds::{self, debug, Config};
use crate::nitrofs::NitroFs;

/// DS SPU output sample rate (`33_513_982 / 1024` Hz, matching `sunpetal-headless`).
pub const DS_SAMPLE_RATE: u32 = 32_728;
/// DS VBlank rate (`33_513_982 / (355 * 263 * 2)` Hz ≈ 59.8261 Hz).
const DS_FPS: f32 = 59.8261;

/// `NNS_SndMain` (ARM): called every frame right before flushing NitroSDK sound commands to ARM7.
const FRAME_HOOK: u32 = 0x0202_CB7C;
/// Pointer to the game's sound manager struct (non-zero once NitroSDK sound is initialized).
const SND_MGR_PTR: u32 = 0x0207_8610;

// Game's Thumb wrappers around NitroSystem `NNS_Snd*` (`docs/NATIVE-SOUND.md`).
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

static LOCKED: AtomicBool = AtomicBool::new(false);
static IN_RENDER: AtomicBool = AtomicBool::new(false);

macro_rules! guard_fn {
    ($name:ident, $addr:expr) => {
        unsafe extern "C" fn $name(c: *mut Cpu) {
            if LOCKED.load(Ordering::Relaxed) && !IN_RENDER.load(Ordering::Relaxed) {
                (*c).r[0] = 0;
                let lr = (*c).r[14];
                (*c).pc = if lr & 1 != 0 { lr } else { lr & !3 };
            } else {
                crate::services::call_original(c, $addr);
            }
        }
    };
}

guard_fn!(g_heap_load_se, SND_HEAP_LOAD_SE);
guard_fn!(g_heap_load_bgm, SND_HEAP_LOAD_BGM);
guard_fn!(g_load_group_se, SND_LOAD_GROUP_SE);
guard_fn!(g_load_group_bgm, SND_LOAD_GROUP_BGM);
guard_fn!(g_bgm_start_seq, SND_BGM_START_SEQ);
guard_fn!(g_bgm_stop_seq, SND_BGM_STOP_SEQ);
guard_fn!(g_se_start, SND_SE_START);
guard_fn!(g_se_stop, SND_SE_STOP);
guard_fn!(g_bgm_start_strm, SND_BGM_START_STRM);
guard_fn!(g_bgm_stop_strm, SND_BGM_STOP_STRM);

const GUARDS: &[(u32, unsafe extern "C" fn(*mut Cpu))] = &[
    (SND_HEAP_LOAD_SE, g_heap_load_se),
    (SND_HEAP_LOAD_BGM, g_heap_load_bgm),
    (SND_LOAD_GROUP_SE, g_load_group_se),
    (SND_LOAD_GROUP_BGM, g_load_group_bgm),
    (SND_BGM_START_SEQ, g_bgm_start_seq),
    (SND_BGM_STOP_SEQ, g_bgm_stop_seq),
    (SND_SE_START, g_se_start),
    (SND_SE_STOP, g_se_stop),
    (SND_BGM_START_STRM, g_bgm_start_strm),
    (SND_BGM_STOP_STRM, g_bgm_stop_strm),
];

/// How to load and start a single DS track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    /// Load `group` into the BGM heap and play `id` as an SSEQ.
    SseqBgm,
    /// Load `group` into the SE heap and play `id` as an SSEQ (ambient SSEQs in `GROUP_C*`).
    SseqSe,
    /// Optionally load `group` into the SE heap and play `id` as an SSAR SE.
    Se,
    /// Play `id` as an SDAT STRM.
    Strm,
}

impl TrackKind {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "sseq_bgm" => Ok(Self::SseqBgm),
            "sseq_se" => Ok(Self::SseqSe),
            "se" => Ok(Self::Se),
            "strm" => Ok(Self::Strm),
            _ => Err(format!("unknown track kind `{s}` (expected sseq_bgm|sseq_se|se|strm)")),
        }
    }
}

/// One track to render into a WAV file.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackSpec {
    pub name: String,
    pub kind: TrackKind,
    pub group: i32,
    pub id: u32,
    pub seconds: f32,
}

/// Per-track render report.
#[derive(Clone, Debug, Serialize)]
pub struct TrackReport {
    pub name: String,
    pub kind: TrackKind,
    pub id: u32,
    pub group: i32,
    pub samples: usize,
    pub duration_s: f64,
    pub peak: i32,
    pub rms: f64,
    pub silent: bool,
}

/// Overall batch report.
#[derive(Clone, Debug, Serialize)]
pub struct RenderReport {
    pub total: usize,
    pub non_silent: usize,
    pub silent: usize,
    pub tracks: Vec<TrackReport>,
}

/// Parses a TSV spec (`name\tkind\tgroup\tid\tseconds`, `#` comments and header allowed).
pub fn parse_spec_tsv(text: &str, default_seconds: f32) -> Result<Vec<TrackSpec>, String> {
    let mut out = Vec::new();
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if out.is_empty() && cols.first().copied() == Some("name") {
            continue;
        }
        if cols.len() < 4 {
            return Err(format!("spec line {}: expected at least 4 tab-separated columns", lineno + 1));
        }
        let name = cols[0].trim().to_string();
        let kind = TrackKind::parse(cols[1].trim())?;
        let group: i32 = cols[2].trim().parse().map_err(|_| format!("spec line {}: bad group `{}`", lineno + 1, cols[2]))?;
        let id: u32 = cols[3].trim().parse().map_err(|_| format!("spec line {}: bad id `{}`", lineno + 1, cols[3]))?;
        let seconds: f32 = if cols.len() >= 5 && !cols[4].trim().is_empty() {
            cols[4].trim().parse().map_err(|_| format!("spec line {}: bad seconds `{}`", lineno + 1, cols[4]))?
        } else {
            default_seconds
        };
        if seconds <= 0.0 {
            return Err(format!("spec line {}: seconds must be > 0", lineno + 1));
        }
        out.push(TrackSpec { name, kind, group, id, seconds });
    }
    Ok(out)
}

fn le32(b: &[u8], off: usize) -> Result<u32, String> {
    let s = b.get(off..off + 4).ok_or_else(|| format!("SDAT truncated at 0x{off:x}"))?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn le16(b: &[u8], off: usize) -> Result<u16, String> {
    let s = b.get(off..off + 2).ok_or_else(|| format!("SDAT truncated at 0x{off:x}"))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn cstr(b: &[u8], off: usize) -> String {
    let end = b[off..].iter().position(|&c| c == 0).map_or(b.len(), |n| off + n);
    String::from_utf8_lossy(&b[off..end]).into_owned()
}

fn parse_symb_list(data: &[u8], symb_off: usize, rel: usize) -> Result<Vec<String>, String> {
    if rel == 0 {
        return Ok(Vec::new());
    }
    let base = symb_off + rel;
    let count = le32(data, base)? as usize;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let r = le32(data, base + 4 + i * 4)? as usize;
        out.push(if r == 0 { String::new() } else { cstr(data, symb_off + r) });
    }
    Ok(out)
}

/// Extracts all SSEQ specs (71 tracks for `MR_Sound_YM.sdat`) directly from an SDAT blob.
///
/// For each SSEQ, picks its SDAT group (`GROUP_Bgm*` → `SseqBgm`, otherwise `SseqSe`).
pub fn sseq_specs_from_sdat(data: &[u8], seconds: f32) -> Result<Vec<TrackSpec>, String> {
    if data.len() < 0x40 || &data[0..4] != b"SDAT" {
        return Err("not an SDAT archive".into());
    }
    let nblk = le16(data, 14)? as usize;
    if nblk < 2 {
        return Err("SDAT missing INFO block".into());
    }
    let symb_off = le32(data, 16)? as usize;
    let info_off = le32(data, 24)? as usize;

    let (seq_names, grp_names) = if symb_off != 0 && data.get(symb_off..symb_off + 4) == Some(b"SYMB") {
        let seq_rel = le32(data, symb_off + 8)? as usize;
        let grp_rel = le32(data, symb_off + 8 + 5 * 4)? as usize;
        (parse_symb_list(data, symb_off, seq_rel)?, parse_symb_list(data, symb_off, grp_rel)?)
    } else {
        (Vec::new(), Vec::new())
    };

    if info_off == 0 || data.get(info_off..info_off + 4) != Some(b"INFO") {
        return Err("SDAT missing INFO header".into());
    }
    let seq_info_rel = le32(data, info_off + 8)? as usize;
    let grp_info_rel = le32(data, info_off + 8 + 5 * 4)? as usize;

    let seq_count = if seq_info_rel == 0 { 0 } else { le32(data, info_off + seq_info_rel)? as usize };
    let mut seq_groups: Vec<Vec<(usize, bool)>> = vec![Vec::new(); seq_count];

    if grp_info_rel != 0 {
        let gbase = info_off + grp_info_rel;
        let gcount = le32(data, gbase)? as usize;
        for gi in 0..gcount {
            let erel = le32(data, gbase + 4 + gi * 4)? as usize;
            if erel == 0 {
                continue;
            }
            let pos = info_off + erel;
            let icnt = le32(data, pos)? as usize;
            let is_bgm_group = grp_names.get(gi).is_some_and(|n| n.starts_with("GROUP_Bgm"));
            for j in 0..icnt {
                let gtype = le32(data, pos + 4 + j * 8)?;
                let gidx = le32(data, pos + 8 + j * 8)? as usize;
                // 0x0700 = SEQ item in NitroSDK SDAT GROUP
                if gtype == 0x0700 && gidx < seq_count {
                    seq_groups[gidx].push((gi, is_bgm_group));
                }
            }
        }
    }

    let mut out = Vec::with_capacity(seq_count);
    for sid in 0..seq_count {
        let sname = seq_names.get(sid).map(String::as_str).unwrap_or("");
        let clean: String = sname.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
        let fname = if clean.is_empty() { format!("sseq_{sid:02}.wav") } else { format!("sseq_{sid:02}_{clean}.wav") };
        // Prefer a BGM group if the SSEQ appears in both BGM and chapter SE groups.
        let picked = seq_groups[sid].iter().copied().find(|&(_, bgm)| bgm).or_else(|| seq_groups[sid].first().copied());
        let (group, kind) = match picked {
            Some((gi, true)) => (gi as i32, TrackKind::SseqBgm),
            Some((gi, false)) => (gi as i32, TrackKind::SseqSe),
            None => (-1, TrackKind::SseqBgm),
        };
        out.push(TrackSpec { name: fname, kind, group, id: sid as u32, seconds });
    }
    Ok(out)
}

/// Computes `(peak, rms)` over interleaved 16-bit PCM samples.
pub fn pcm_stats(samples: &[i16]) -> (i32, f64) {
    if samples.is_empty() {
        return (0, 0.0);
    }
    let mut peak = 0i32;
    let mut sum_sq = 0.0f64;
    for &s in samples {
        let v = (s as i32).abs();
        if v > peak {
            peak = v;
        }
        let f = s as f64 / 32768.0;
        sum_sq += f * f;
    }
    (peak, (sum_sq / samples.len() as f64).sqrt())
}

/// Writes 16-bit stereo PCM at [`DS_SAMPLE_RATE`] (32 728 Hz) to `path`.
pub fn write_wav_stereo(path: &Path, samples: &[i16]) -> Result<(), String> {
    let data = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&2u16.to_le_bytes()); // stereo
    b.extend_from_slice(&DS_SAMPLE_RATE.to_le_bytes());
    b.extend_from_slice(&(DS_SAMPLE_RATE * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for &s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(path, b).map_err(|e| format!("{}: {e}", path.display()))
}

/// Calls a guest ARM9 Thumb function from inside a `debug::inject` callback with a safe stack frame.
fn guest_call(c: &mut Cpu, target: u32, args: [u32; 4]) -> u32 {
    let sp0 = c.r[13];
    c.r[0] = args[0];
    c.r[1] = args[1];
    c.r[2] = args[2];
    c.r[3] = args[3];
    c.r[13] = sp0.wrapping_sub(0x100) & !7;
    c.r[14] = FRAME_HOOK;
    crate::call(c, target);
    let res = c.r[0];
    c.r[13] = sp0;
    res
}

/// Runs `f` once at the next `FRAME_HOOK` entry with `IN_RENDER = true`, stepping up to `limit` frames.
fn run_injected<T: Copy + Default + 'static>(limit: usize, f: impl FnOnce(&mut Cpu) -> T + 'static) -> Result<T, String> {
    let done = Rc::new(Cell::new(false));
    let out = Rc::new(Cell::new(T::default()));
    let (done2, out2) = (done.clone(), out.clone());
    debug::inject(FRAME_HOOK, move |c| {
        IN_RENDER.store(true, Ordering::Relaxed);
        let v = f(c);
        IN_RENDER.store(false, Ordering::Relaxed);
        out2.set(v);
        done2.set(true);
    });
    for _ in 0..limit {
        if !nds::run_frame() {
            return Err("machine stopped while waiting for sound hook".into());
        }
        if done.get() {
            return Ok(out.get());
        }
    }
    Err(format!("sound hook 0x{FRAME_HOOK:08X} did not fire within {limit} frames"))
}

fn sound_mgr_ready() -> bool {
    debug::peek(SND_MGR_PTR, 4).and_then(|b| b.try_into().ok()).is_some_and(|a: [u8; 4]| u32::from_le_bytes(a) != 0)
}

/// Renders all `specs` from `rom` into `out_dir` in a single headless boot.
pub fn render_tracks(rom: &Path, out_dir: &Path, specs: &[TrackSpec]) -> Result<RenderReport, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;

    LOCKED.store(false, Ordering::Relaxed);
    IN_RENDER.store(false, Ordering::Relaxed);

    let cfg = Config::new(rom.to_path_buf());
    nds::boot(cfg)?;
    nds::set_draw(false);
    nds::set_sound_keep(false);

    crate::machine(|m| {
        for &(addr, f) in GUARDS {
            m.override_fn(9, addr, f);
        }
    });

    // Wait for NitroSDK sound manager initialization on boot.
    let mut ready = false;
    for _ in 0..600 {
        if !nds::run_frame() {
            return Err("machine stopped during boot before sound init".into());
        }
        if sound_mgr_ready() {
            ready = true;
            break;
        }
    }
    if !ready {
        return Err("NitroSDK sound manager did not initialize within 600 frames".into());
    }

    // Lock out game's own sound calls, stop any boot audio, and snapshot the clean SE heap baseline.
    let se_base = run_injected(120, |c| {
        LOCKED.store(true, Ordering::Relaxed);
        guest_call(c, SND_BGM_STOP_SEQ, [0, 0, 0, 0]);
        guest_call(c, SND_BGM_STOP_STRM, [0, 0, 0, 0]);
        guest_call(c, SND_SE_STOP, [0, 0, 0, 0]);
        guest_call(c, SND_HEAP_SAVE_SE, [0, 0, 0, 0])
    })?;

    let mut tracks = Vec::with_capacity(specs.len());
    let mut non_silent = 0usize;
    let mut silent = 0usize;

    for spec in specs {
        // Silence previous track and let ARM7 flush SPU channels.
        run_injected(60, |c| {
            guest_call(c, SND_BGM_STOP_SEQ, [0, 0, 0, 0]);
            guest_call(c, SND_BGM_STOP_STRM, [0, 0, 0, 0]);
            guest_call(c, SND_SE_STOP, [0, 0, 0, 0]);
        })?;
        for _ in 0..4 {
            if !nds::run_frame() {
                return Err("machine stopped while silencing channels".into());
            }
        }
        let _ = nds::take_samples();
        nds::set_sound_keep(true);

        let kind = spec.kind;
        let group = spec.group;
        let id = spec.id;
        run_injected(60, move |c| match kind {
            TrackKind::SseqBgm => {
                guest_call(c, SND_HEAP_LOAD_BGM, [0, 0, 0, 0]);
                if group >= 0 {
                    guest_call(c, SND_LOAD_GROUP_BGM, [group as u32, 0, 0, 0]);
                }
                guest_call(c, SND_BGM_START_SEQ, [0, id, 0, 0]);
            }
            TrackKind::SseqSe => {
                guest_call(c, SND_HEAP_LOAD_SE, [se_base, 0, 0, 0]);
                if group >= 0 {
                    guest_call(c, SND_LOAD_GROUP_SE, [group as u32, 0, 0, 0]);
                }
                guest_call(c, SND_BGM_START_SEQ, [0, id, 0, 0]);
            }
            TrackKind::Se => {
                guest_call(c, SND_HEAP_LOAD_SE, [se_base, 0, 0, 0]);
                if group >= 0 {
                    guest_call(c, SND_LOAD_GROUP_SE, [group as u32, 0, 0, 0]);
                }
                guest_call(c, SND_SE_START, [0, 0, id, 0]);
            }
            TrackKind::Strm => {
                guest_call(c, SND_BGM_START_STRM, [0, id, 0, 0]);
            }
        })?;

        let nframes = (spec.seconds * DS_FPS).ceil().max(1.0) as usize;
        let mut samples = Vec::with_capacity(nframes * 1100);
        samples.extend(nds::take_samples());
        for _ in 0..nframes {
            if !nds::run_frame() {
                return Err(format!("machine stopped while rendering {}", spec.name));
            }
            samples.extend(nds::take_samples());
        }
        nds::set_sound_keep(false);

        let wav_path = out_dir.join(&spec.name);
        write_wav_stereo(&wav_path, &samples)?;

        let (peak, rms) = pcm_stats(&samples);
        let is_silent = peak == 0;
        if is_silent {
            silent += 1;
        } else {
            non_silent += 1;
        }
        tracks.push(TrackReport {
            name: spec.name.clone(),
            kind: spec.kind,
            id: spec.id,
            group: spec.group,
            samples: samples.len() / 2,
            duration_s: (samples.len() as f64 / 2.0) / DS_SAMPLE_RATE as f64,
            peak,
            rms,
            silent: is_silent,
        });
    }

    Ok(RenderReport { total: tracks.len(), non_silent, silent, tracks })
}

/// Extracts all SSEQ specs from `/sound/MR_Sound_YM.sdat` inside `rom`.
pub fn sseq_specs_from_rom(rom: &Path, seconds: f32) -> Result<Vec<TrackSpec>, String> {
    let image = std::fs::read(rom).map_err(|e| format!("{}: {e}", rom.display()))?;
    let fs = NitroFs::parse(&image)?;
    let sdat = fs.file(&image, "sound/MR_Sound_YM.sdat").or_else(|| fs.file(&image, "/sound/MR_Sound_YM.sdat")).ok_or("ROM has no sound/MR_Sound_YM.sdat")?;
    sseq_specs_from_sdat(sdat, seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_spec_tsv_handles_header_comments_and_defaults() {
        let tsv = "\
# comment
name\tkind\tgroup\tid\tseconds
sseq_00.wav\tsseq_bgm\t42\t0\t15.5
sseq_14.wav\tsseq_se\t3\t14
se_10.wav\tse\t-1\t10\t2.0
strm_0.wav\tstrm\t-1\t0\t3.0
";
        let specs = parse_spec_tsv(tsv, 20.0).unwrap();
        assert_eq!(specs.len(), 4);
        assert_eq!(specs[0], TrackSpec { name: "sseq_00.wav".into(), kind: TrackKind::SseqBgm, group: 42, id: 0, seconds: 15.5 });
        assert_eq!(specs[1], TrackSpec { name: "sseq_14.wav".into(), kind: TrackKind::SseqSe, group: 3, id: 14, seconds: 20.0 });
        assert_eq!(specs[2], TrackSpec { name: "se_10.wav".into(), kind: TrackKind::Se, group: -1, id: 10, seconds: 2.0 });
        assert_eq!(specs[3], TrackSpec { name: "strm_0.wav".into(), kind: TrackKind::Strm, group: -1, id: 0, seconds: 3.0 });
    }

    #[test]
    fn pcm_stats_and_wav_header() {
        assert_eq!(pcm_stats(&[]), (0, 0.0));
        assert_eq!(pcm_stats(&[0, 0, 0, 0]), (0, 0.0));
        let (peak, rms) = pcm_stats(&[16384, -16384, 16384, -16384]);
        assert_eq!(peak, 16384);
        assert!((rms - 0.5).abs() < 1e-6);

        let dir = std::env::temp_dir().join(format!("sunpetal-audio-render-{}", std::process::id()));
        let wav = dir.join("test.wav");
        write_wav_stereo(&wav, &[100, -100, 200, -200]).unwrap();
        let bytes = std::fs::read(&wav).unwrap();
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), DS_SAMPLE_RATE);
        assert_eq!(bytes.len(), 44 + 8);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sseq_specs_from_synthetic_sdat() {
        // Minimal valid SDAT with SYMB (2 SEQ names, 2 GROUP names) + INFO (2 SEQs, 2 GROUPs).
        let mut d = vec![0u8; 0x200];
        d[0..4].copy_from_slice(b"SDAT");
        d[14..16].copy_from_slice(&2u16.to_le_bytes()); // nblk = 2
        let symb = 0x40usize;
        let info = 0x100usize;
        d[16..20].copy_from_slice(&(symb as u32).to_le_bytes());
        d[24..28].copy_from_slice(&(info as u32).to_le_bytes());

        // SYMB
        d[symb..symb + 4].copy_from_slice(b"SYMB");
        // seq list at symb+0x30, grp list at symb+0x40
        d[symb + 8..symb + 12].copy_from_slice(&0x30u32.to_le_bytes());
        d[symb + 8 + 20..symb + 8 + 24].copy_from_slice(&0x40u32.to_le_bytes());
        // seq names: "alpha", "beta" at symb+0x60, symb+0x68
        d[symb + 0x30..symb + 0x34].copy_from_slice(&2u32.to_le_bytes());
        d[symb + 0x34..symb + 0x38].copy_from_slice(&0x60u32.to_le_bytes());
        d[symb + 0x38..symb + 0x3C].copy_from_slice(&0x68u32.to_le_bytes());
        d[symb + 0x60..symb + 0x66].copy_from_slice(b"alpha\0");
        d[symb + 0x68..symb + 0x6D].copy_from_slice(b"beta\0");
        // group names: "GROUP_C00", "GROUP_BgmTest" at symb+0x70, symb+0x80
        d[symb + 0x40..symb + 0x44].copy_from_slice(&2u32.to_le_bytes());
        d[symb + 0x44..symb + 0x48].copy_from_slice(&0x70u32.to_le_bytes());
        d[symb + 0x48..symb + 0x4C].copy_from_slice(&0x80u32.to_le_bytes());
        d[symb + 0x70..symb + 0x7A].copy_from_slice(b"GROUP_C00\0");
        d[symb + 0x80..symb + 0x8E].copy_from_slice(b"GROUP_BgmTest\0");

        // INFO
        d[info..info + 4].copy_from_slice(b"INFO");
        d[info + 8..info + 12].copy_from_slice(&0x30u32.to_le_bytes()); // seq list
        d[info + 8 + 20..info + 8 + 24].copy_from_slice(&0x40u32.to_le_bytes()); // grp list
        d[info + 0x30..info + 0x34].copy_from_slice(&2u32.to_le_bytes()); // 2 SEQs
                                                                          // 2 GROUPs at info+0x60 and info+0x70
        d[info + 0x40..info + 0x44].copy_from_slice(&2u32.to_le_bytes());
        d[info + 0x44..info + 0x48].copy_from_slice(&0x60u32.to_le_bytes());
        d[info + 0x48..info + 0x4C].copy_from_slice(&0x70u32.to_le_bytes());
        // GROUP 0 (GROUP_C00): 1 item -> SEQ 0
        d[info + 0x60..info + 0x64].copy_from_slice(&1u32.to_le_bytes());
        d[info + 0x64..info + 0x68].copy_from_slice(&0x0700u32.to_le_bytes());
        d[info + 0x68..info + 0x6C].copy_from_slice(&0u32.to_le_bytes());
        // GROUP 1 (GROUP_BgmTest): 1 item -> SEQ 1
        d[info + 0x70..info + 0x74].copy_from_slice(&1u32.to_le_bytes());
        d[info + 0x74..info + 0x78].copy_from_slice(&0x0700u32.to_le_bytes());
        d[info + 0x78..info + 0x7C].copy_from_slice(&1u32.to_le_bytes());

        let specs = sseq_specs_from_sdat(&d, 10.0).unwrap();
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0], TrackSpec { name: "sseq_00_alpha.wav".into(), kind: TrackKind::SseqSe, group: 0, id: 0, seconds: 10.0 });
        assert_eq!(specs[1], TrackSpec { name: "sseq_01_beta.wav".into(), kind: TrackKind::SseqBgm, group: 1, id: 1, seconds: 10.0 });
    }
}
