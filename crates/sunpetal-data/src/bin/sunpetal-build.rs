//! The data builder: makes `sunpetal.data` from the player's own copies of the game.
//!
//!     sunpetal-build --rom GAME.nds [--profile standard|ultimate] [--disc GAME.iso]
//!                    [--textures PACK.spdata] [--translation FILE.spdata]...
//!                    [--ult-export DIR] [--catalog catalog.tsv]
//!                    [--video-codec av1|vp9] [--ffmpeg ffmpeg]
//!                    [--no-textures] [--no-models] [--no-anim] [--no-audio] [--no-video]
//!                    [--out sunpetal.data] [--cache DIR] [--dump DIR] [--tools DIR] [--python python3]
//!
//! The ROM goes in as it is (the `NDS ` section).
//!
//! With `--profile ultimate` (or `--ultimate`, У10.1), `--disc GAME.iso` is required and the builder
//! assembles all available PS2 ultimate layers in one command:
//! - `NDS ` (DS ROM)
//! - `TEXS` (PS2 textures matched to DS, unless `--no-textures`)
//! - `MODL` + `TEXS` + `MOTN` (PS2 room models/motions when `--ult-export` is given, unless `--no-models`)
//! - `ANIM` (PS2 character motions from the disc when `--ult-export` is given, unless `--no-anim`)
//! - `AUDI` (PS2 BGM in Ogg Opus + SE in PCM16 from `PCM0–2.BIN`/`GDB.BIN`, unless `--no-audio`)
//! - `MOVI` (PS2 movies from `MOVIE.BIN` transcoded via `ffmpeg`, unless `--no-video`; skipped with a clear
//!   message if `ffmpeg` is not installed)
//! - `TRAN` / `CTLG` (if `--translation` / `--catalog` are passed).
//!
//! The result is whole or not there, and carries `META`.
//! The file holds the game: it is for the machine it is built on and never shared.
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use sunpetal_data::audio;
use sunpetal_data::container::{verify_file, Container};
use sunpetal_data::delta::crc32;
use sunpetal_data::dsrom;
use sunpetal_data::fingerprint::fingerprint;
use sunpetal_data::translate::Translation;
use sunpetal_data::video::{self, VideoCodec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    Standard,
    Ultimate,
}

impl Profile {
    fn from_name(s: &str) -> Result<Profile, String> {
        match s.to_ascii_lowercase().as_str() {
            "standard" => Ok(Profile::Standard),
            "ultimate" => Ok(Profile::Ultimate),
            _ => Err(format!("unknown --profile `{s}` (expected `standard` or `ultimate`)")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Options {
    rom: PathBuf,
    profile: Profile,
    disc: Option<PathBuf>,
    textures: Option<PathBuf>,
    translations: Vec<PathBuf>,
    ult_export: Option<PathBuf>,
    catalog: Option<PathBuf>,
    out: PathBuf,
    cache: Option<PathBuf>,
    dump: Option<PathBuf>,
    tools: PathBuf,
    python: String,
    ffmpeg: String,
    video_codec: VideoCodec,
    no_textures: bool,
    no_models: bool,
    no_anim: bool,
    no_audio: bool,
    no_video: bool,
}

impl Options {
    fn parse_from<I, S>(iter: I) -> Result<Options, String>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut args = iter.into_iter().map(Into::into);
        let mut rom = None;
        let mut profile = Profile::Standard;
        let mut disc = None;
        let mut textures = None;
        let mut out = PathBuf::from("sunpetal.data");
        let mut cache = None;
        let mut dump = None;
        let mut ult_export = None;
        let mut catalog = None;
        let mut tools = PathBuf::from("tools");
        let mut python = "python3".to_string();
        let mut ffmpeg = "ffmpeg".to_string();
        let mut video_codec = VideoCodec::Av1;
        let mut translations = Vec::new();
        let (mut no_textures, mut no_models, mut no_anim, mut no_audio, mut no_video) = (false, false, false, false, false);

        while let Some(a) = args.next() {
            let mut v = || args.next().ok_or_else(|| format!("{} wants a value", a));
            match a.as_str() {
                "--rom" => rom = Some(PathBuf::from(v()?)),
                "--profile" => profile = Profile::from_name(&v()?)?,
                "--ultimate" => profile = Profile::Ultimate,
                "--disc" => disc = Some(PathBuf::from(v()?)),
                "--textures" => textures = Some(PathBuf::from(v()?)),
                "--translation" => translations.push(PathBuf::from(v()?)),
                "--ult-export" => ult_export = Some(PathBuf::from(v()?)),
                "--catalog" => catalog = Some(PathBuf::from(v()?)),
                "--out" => out = PathBuf::from(v()?),
                "--cache" => cache = Some(PathBuf::from(v()?)),
                "--dump" => dump = Some(PathBuf::from(v()?)),
                "--tools" => tools = PathBuf::from(v()?),
                "--python" => python = v()?,
                "--ffmpeg" => ffmpeg = v()?,
                "--video-codec" => video_codec = VideoCodec::from_name(&v()?)?,
                "--no-textures" => no_textures = true,
                "--no-models" => no_models = true,
                "--no-anim" => no_anim = true,
                "--no-audio" => no_audio = true,
                "--no-video" => no_video = true,
                _ => return Err(format!("unknown argument {}", a)),
            }
        }
        let Some(rom) = rom else {
            return Err("usage: sunpetal-build --rom GAME.nds [--profile standard|ultimate] [--disc GAME.iso] [--textures PACK.spdata] [--translation FILE.spdata]... [--out sunpetal.data]".into());
        };
        if profile == Profile::Ultimate && disc.is_none() {
            return Err("--profile ultimate requires --disc GAME.iso (the PS2 disc image)".into());
        }
        if disc.is_some() && textures.is_some() {
            return Err("--disc and --textures both give the textures: take one".into());
        }
        if ult_export.is_some() && disc.is_none() {
            return Err("--ult-export needs --disc".into());
        }
        Ok(Options {
            rom,
            profile,
            disc,
            textures,
            translations,
            ult_export,
            catalog,
            out,
            cache,
            dump,
            tools,
            python,
            ffmpeg,
            video_codec,
            no_textures,
            no_models,
            no_anim,
            no_audio,
            no_video,
        })
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn say(s: &str) {
    println!("{}", s);
}

fn cache_dir(opts: &Options) -> Result<PathBuf, String> {
    let dir = opts.cache.clone().unwrap_or_else(|| PathBuf::from("build/cache"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {}", dir.display(), e))?;
    Ok(dir)
}

fn write_cached_section(path: &Path, tag: &[u8; 4], bytes: Vec<u8>) -> Result<(), String> {
    let part = path.with_extension("part");
    let mut c = Container::new();
    c.add(tag, bytes);
    c.write(&part)?;
    std::fs::rename(&part, path).map_err(|e| e.to_string())
}

fn run() -> Result<(), String> {
    let opts = Options::parse_from(std::env::args().skip(1))?;
    let t0 = Instant::now();

    say(&format!(
        "ROM: {} (profile: {})",
        opts.rom.display(),
        match opts.profile {
            Profile::Standard => "standard",
            Profile::Ultimate => "ultimate",
        }
    ));
    let image = std::fs::read(&opts.rom).map_err(|e| format!("{}: {}", opts.rom.display(), e))?;
    let code: [u8; 4] = image.get(0xC..0x10).ok_or("the ROM is too short")?.try_into().unwrap();
    if &code != b"YHNP" {
        return Err(format!("{}: not the supported ROM (game code {:?}; the game's European release, YHNP, is the one)", opts.rom.display(), String::from_utf8_lossy(&code)));
    }
    let crc = crc32(&image);
    say(&format!("  game code YHNP, CRC-32 {:08X}, {} bytes", crc, image.len()));

    let mut c = Container::new();
    c.add(dsrom::TAG, dsrom::pack(&image)?);

    let disc_key = match &opts.disc {
        Some(d) => Some(fingerprint(d)?),
        None => None,
    };

    // 1. Textures (`TEXS`): made from the disc (cached by ROM + disc), or taken ready
    let pack = if opts.no_textures {
        say("PS2 textures: skipped (--no-textures)");
        None
    } else if let Some(disc) = &opts.disc {
        let cache = cache_dir(&opts)?;
        let key = disc_key.as_deref().unwrap();
        let made = cache.join(format!("textures-{:08X}-{}.spdata", crc, key));
        if made.is_file() && verify_file(&made).is_ok() {
            say(&format!("PS2 textures: from the cache {}", made.display()));
        } else {
            say(&format!("PS2 textures: matching {} with the ROM (a long time the first time)", disc.display()));
            let script = opts.tools.join("build-data.py");
            if !script.is_file() {
                return Err(format!("{} not found (--tools DIR names the folder with build-data.py)", script.display()));
            }
            let part = made.with_extension("part");
            let mut cmd = Command::new(&opts.python);
            cmd.arg(&script).arg(&opts.rom).arg(disc).arg(&part).arg("--cache").arg(cache.join(format!("disc-index-{}.pickle", key)));
            if let Some(d) = &opts.dump {
                cmd.arg("--dump").arg(d);
            }
            let st = cmd.status().map_err(|e| format!("{}: {}", opts.python, e))?;
            if !st.success() {
                return Err("build-data.py failed (see above)".into());
            }
            std::fs::rename(&part, &made).map_err(|e| e.to_string())?;
        }
        Some(made)
    } else {
        opts.textures.clone()
    };
    if let Some(p) = pack {
        let t = Container::read(&p)?;
        let n = t.all(b"TEXS").count();
        if n == 0 {
            return Err(format!("{} has no textures", p.display()));
        }
        say(&format!("  {} texture section from {}", n, p.display()));
        c.sections.extend(t.sections.into_iter().filter(|s| &s.tag == b"TEXS"));
    } else if !opts.no_textures {
        say("PS2 textures: none (no --disc or --textures)");
    }

    // 2. Models + room motions + character motions (`MODL`, `TEXS`, `MOTN`, `ANIM`)
    if let (Some(export), Some(disc)) = (&opts.ult_export, &opts.disc) {
        let t = Instant::now();
        let cache = cache_dir(&opts)?;
        let key = disc_key.as_deref().unwrap();
        let work = cache.join(format!("ult-{:08X}-{}", crc, key));
        if !opts.no_models {
            let run_py = |cmd: &mut Command, what: &str| -> Result<(), String> {
                let st = cmd.status().map_err(|e| format!("{}: {}", opts.python, e))?;
                st.success().then_some(()).ok_or_else(|| format!("{} failed (see above)", what))
            };
            let areas = opts.tools.join("ult").join("build_areas.py");
            let pack_tool = opts.tools.join("ps2").join("spdata.py");
            for f in [&areas, &pack_tool] {
                if !f.is_file() {
                    return Err(format!("{} not found (--tools DIR)", f.display()));
                }
            }
            say(&format!("PS2 models: {} -> {}", export.display(), work.display()));
            let _ = std::fs::remove_dir_all(&work);
            run_py(Command::new(&opts.python).arg(&areas).arg(&opts.rom).arg(export).arg(&work), "build_areas.py")?;
            let pictures = work.join("pictures.spdata");
            run_py(Command::new(&opts.python).arg(&pack_tool).arg("pack").arg(work.join("pack")).arg(&pictures), "spdata.py pack")?;
            let part = sunpetal_data::models::pack_dir(&work.join("models"))?;
            let n = sunpetal_data::models::entries(&part)?.len();
            say(&format!("  {} models, {} bytes", n, part.len()));
            c.add(sunpetal_data::models::TAG, part);
            let pics = Container::read(&pictures)?;
            let np = pics.all(b"TEXS").count();
            c.sections.extend(pics.sections.into_iter().filter(|s| &s.tag == b"TEXS"));
            say(&format!("  {} picture section", np));

            // the room motions the table of events names (K-244): the game then needs no export
            let events = opts.tools.join("..").join("data").join("ult").join("room_events.json");
            if let Ok(text) = std::fs::read_to_string(&events) {
                let table = sunpetal_data::ps2::roomevent::parse(&text)?;
                let motions = sunpetal_data::ps2::roomevent::collect_motions_multi(&table, export)?;
                let bytes = sunpetal_data::ps2::roomevent::pack_motions_multi(&motions);
                say(&format!("  {} room motions, {} bytes", motions.len(), bytes.len()));
                c.add(sunpetal_data::ps2::roomevent::TAG, bytes);
            }
        } else {
            say("PS2 models: skipped (--no-models)");
        }

        if !opts.no_anim {
            let roles = std::fs::read_to_string(export.join("../../assets/roles.tsv")).map_err(|e| format!("roles.tsv beside the export: {}", e))?;
            let mut iso = sunpetal_data::ps2::iso::Iso::open(std::fs::File::open(disc).map_err(|e| format!("{}: {}", disc.display(), e))?)?;
            let anim = sunpetal_data::anim::Anim::from_disc(&mut iso, &roles)?;
            let bytes = anim.pack();
            say(&format!("  {} motions, {} ids, {} bytes", anim.motions.len(), anim.ids.len(), bytes.len()));
            c.add(sunpetal_data::anim::TAG, bytes);
        } else {
            say("PS2 motions: skipped (--no-anim)");
        }
        say(&format!("PS2 models stage: {:.1} s", t.elapsed().as_secs_f32()));
    }

    // 3. PS2 audio (`AUDI`, У7 / У10.1): enabled in `ultimate` profile
    if opts.profile == Profile::Ultimate {
        if opts.no_audio {
            say("PS2 audio: skipped (--no-audio)");
        } else if let Some(disc) = &opts.disc {
            let t = Instant::now();
            let cache = cache_dir(&opts)?;
            let key = disc_key.as_deref().unwrap();
            let has_ffmpeg = video::ffmpeg_available(&opts.ffmpeg);
            let cached = cache.join(format!("audio-{}-{}.spdata", if has_ffmpeg { "full" } else { "se" }, key));
            let audi_bytes = if cached.is_file() && verify_file(&cached).is_ok() {
                say(&format!("PS2 audio: from the cache {}", cached.display()));
                let loaded = Container::read_only(&cached, |tag| tag == audio::TAG)?;
                loaded.sections.into_iter().find(|s| &s.tag == audio::TAG).ok_or("cached audio file has no AUDI section")?.data
            } else {
                let data_ult = opts.tools.join("..").join("data").join("ult");
                let audio_map = std::fs::read_to_string(data_ult.join("audio_map.tsv")).map_err(|e| format!("audio_map.tsv: {e}"))?;
                let se_map = std::fs::read_to_string(data_ult.join("se_map.tsv")).map_err(|e| format!("se_map.tsv: {e}"))?;
                if !has_ffmpeg {
                    say(&format!("PS2 audio: `{}` not found — packing SE only (install ffmpeg for Opus BGM)", opts.ffmpeg));
                } else {
                    say("PS2 audio: encoding BGM (Ogg Opus 80 kbps) and SE (PCM16) from the disc");
                }
                let mut iso = sunpetal_data::ps2::iso::Iso::open(std::fs::File::open(disc).map_err(|e| format!("{}: {}", disc.display(), e))?)?;
                let pack = audio::build_audio_pack_from_iso(&mut iso, &audio_map, &se_map, has_ffmpeg, 80)?;
                let encoded = pack.encode()?;
                write_cached_section(&cached, audio::TAG, encoded.clone())?;
                encoded
            };
            let idx = audio::AudioIndex::parse(&audi_bytes)?;
            let (opus, pcm) = idx.counts();
            say(&format!("  AUDI: {} tracks ({} Opus, {} PCM, {} bytes, {:.1} s)", idx.entries.len(), opus, pcm, audi_bytes.len(), t.elapsed().as_secs_f32()));
            c.add(audio::TAG, audi_bytes);
        }
    }

    // 4. PS2 movies (`MOVI`, У8.2 / У10.1): enabled in `ultimate` profile; skipped cleanly if ffmpeg is absent
    if opts.profile == Profile::Ultimate {
        if opts.no_video {
            say("PS2 movies: skipped (--no-video)");
        } else if !video::ffmpeg_available(&opts.ffmpeg) {
            say(&format!("PS2 movies: skipped (`{}` not found in PATH; install ffmpeg to include MOVI)", opts.ffmpeg));
        } else if let Some(disc) = &opts.disc {
            let t = Instant::now();
            let cache = cache_dir(&opts)?;
            let key = disc_key.as_deref().unwrap();
            let codec_tag = opts.video_codec.name().to_ascii_lowercase();
            let cached = cache.join(format!("movies-{}-{}.spdata", codec_tag, key));
            let movi_bytes = if cached.is_file() && verify_file(&cached).is_ok() {
                say(&format!("PS2 movies: from the cache {}", cached.display()));
                let loaded = Container::read_only(&cached, |tag| tag == video::TAG)?;
                loaded.sections.into_iter().find(|s| &s.tag == video::TAG).ok_or("cached movies file has no MOVI section")?.data
            } else {
                say(&format!("PS2 movies: transcoding MOVIE.BIN ({} + Opus) via `{}`", opts.video_codec.name(), opts.ffmpeg));
                let mut iso = sunpetal_data::ps2::iso::Iso::open(std::fs::File::open(disc).map_err(|e| format!("{}: {}", disc.display(), e))?)?;
                let pack = video::build_movie_pack_from_iso(&mut iso, opts.video_codec, &opts.ffmpeg)?;
                let encoded = pack.encode()?;
                write_cached_section(&cached, video::TAG, encoded.clone())?;
                encoded
            };
            let idx = video::VideoIndex::parse(&movi_bytes)?;
            say(&format!("  MOVI: {} movies ({}, {} bytes, {:.1} s)", idx.entries.len(), opts.video_codec.name(), movi_bytes.len(), t.elapsed().as_secs_f32()));
            c.add(video::TAG, movi_bytes);
        }
    }

    // 5. Translations (`TRAN`)
    for p in &opts.translations {
        let t = Container::read_only(p, |t| t == b"TRAN" || t == b"META")?;
        if let Some(m) = t.meta()? {
            m.check_rom(crc).map_err(|e| format!("{}: {}", p.display(), e))?;
        }
        let mut n = 0;
        for s in t.all(b"TRAN") {
            let tr = Translation::from_bytes(&s.data).map_err(|e| format!("{}: {}", p.display(), e))?;
            if tr.rom_crc != crc {
                return Err(format!("{}: translation `{}` is for another ROM (CRC-32 {:08X}; this one is {:08X})", p.display(), tr.lang, tr.rom_crc, crc));
            }
            // a later file wins for a language
            c.sections.retain(|x| &x.tag != b"TRAN" || Translation::from_bytes(&x.data).map_or(true, |o| o.lang != tr.lang));
            say(&format!("  translation `{}` ({} texts, {} bytes) from {}", tr.lang, tr.table.texts(), s.data.len(), p.display()));
            c.add(b"TRAN", s.data.clone());
            n += 1;
        }
        if n == 0 {
            return Err(format!("{} has no translation", p.display()));
        }
    }
    if opts.translations.is_empty() {
        say("translations: none (no --translation)");
    }

    // 6. Resource catalog (`CTLG`, K-141)
    if let Some(p) = &opts.catalog {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {}", p.display(), e))?;
        let cat = sunpetal_data::catalog::Catalog::parse(&text).map_err(|e| format!("{}: {}", p.display(), e))?;
        say(&format!("catalog: {} ids from {}", cat.entries.len(), p.display()));
        c.add(sunpetal_data::catalog::TAG, cat.pack());
    }

    c.set_rom(code, crc);
    c.write(&opts.out)?;
    // read back as the game will: whole, and each part as recorded
    let meta = verify_file(&opts.out)?.ok_or("the file written has no META")?;
    let size = std::fs::metadata(&opts.out).map_or(0, |m| m.len());
    say(&format!("{}: {} parts, {} bytes, checked ({:.1} s)", opts.out.display(), meta.parts.len(), size, t0.elapsed().as_secs_f32()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ultimate_profile_requires_disc_with_clear_message() {
        let err = Options::parse_from(["--rom", "game.nds", "--profile", "ultimate"]).unwrap_err();
        assert!(err.contains("--profile ultimate") && err.contains("--disc"), "{err}");

        let err2 = Options::parse_from(["--rom", "game.nds", "--ultimate"]).unwrap_err();
        assert!(err2.contains("--disc"), "{err2}");
    }

    #[test]
    fn parse_options_supports_ultimate_flags_and_part_toggles() {
        let opts = Options::parse_from([
            "--rom",
            "game.nds",
            "--profile",
            "ultimate",
            "--disc",
            "ps2.iso",
            "--video-codec",
            "vp9",
            "--ffmpeg",
            "/opt/homebrew/bin/ffmpeg",
            "--no-textures",
            "--no-models",
            "--no-anim",
            "--no-audio",
            "--no-video",
            "--out",
            "out.data",
        ])
        .unwrap();
        assert_eq!(opts.profile, Profile::Ultimate);
        assert_eq!(opts.video_codec, VideoCodec::Vp9);
        assert_eq!(opts.ffmpeg, "/opt/homebrew/bin/ffmpeg");
        assert!(opts.no_textures && opts.no_models && opts.no_anim && opts.no_audio && opts.no_video);
        assert_eq!(opts.out, PathBuf::from("out.data"));
    }

    #[test]
    fn rejects_unknown_profile_and_video_codec() {
        assert!(Options::parse_from(["--rom", "g.nds", "--profile", "turbo"]).unwrap_err().contains("unknown --profile"));
        assert!(Options::parse_from(["--rom", "g.nds", "--video-codec", "h264"]).unwrap_err().contains("unknown video codec"));
    }
}
