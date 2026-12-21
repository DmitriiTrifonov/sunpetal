//! What a data file holds, for the player and the builder: the check of `META` and a readable list
//! of the parts (`sunpetal-check`).
use std::path::Path;

use crate::container::{verify_file, Container};
use crate::translate::Translation;

fn size(n: u64) -> String {
    if n >= 1 << 20 {
        format!("{:.1} MB", n as f64 / (1 << 20) as f64)
    } else {
        format!("{:.1} KB", n as f64 / 1024.0)
    }
}

/// Checks the file as the game would (`verify_file`) and says what is inside. A file without
/// `META` is listed but said to be unchecked; a damaged or cut file is an error.
pub fn report(path: &Path) -> Result<String, String> {
    let meta = verify_file(path)?;
    let c = Container::read_only(path, |t| matches!(t, b"TRAN" | b"MODL" | b"ANIM" | b"TEXS" | b"CTLG"))?;
    let mut o = format!("{}\n", path.display());
    match &meta {
        Some(m) => {
            o += &format!("game {}, ROM CRC-32 {:08X}, built by {}\n", String::from_utf8_lossy(&m.game), m.rom_crc, if m.builder.is_empty() { "?" } else { &m.builder });
            for p in &m.parts {
                let what = match &p.tag {
                    b"NDS " => "the DS ROM",
                    b"TEXS" => "PS2 textures",
                    b"TRAN" => "a translation",
                    b"2DPK" => "2D pictures",
                    b"MODL" => "3D models",
                    b"ANIM" => "PS2 motions",
                    b"CTLG" => "the resource catalog",
                    b"AUDI" => "PS2 audio",
                    b"MOVI" => "PS2 movies",
                    _ => "(a part this program does not know)",
                };
                o += &format!("  {}  {:>9}  CRC-32 {:08X}  {}\n", String::from_utf8_lossy(&p.tag), size(p.len), p.crc, what);
            }
            o += &format!("{} parts, every length and checksum holds\n", m.parts.len());
        }
        None => o += "no META: the file was made before it and is not checked\n",
    }
    for s in c.all(b"TRAN") {
        match Translation::from_bytes(&s.data) {
            Ok(t) => o += &format!("translation `{}`: {} texts, for ROM CRC-32 {:08X}\n", t.lang, t.table.texts(), t.rom_crc),
            Err(e) => o += &format!("a translation that cannot be read: {}\n", e),
        }
    }
    for s in c.all(crate::models::TAG) {
        match (crate::models::unpack(&s.data), crate::spm2::unpack(&s.data)) {
            (Ok(old), Ok(new)) => {
                let verts: usize = old.iter().map(|m| m.verts.len()).sum::<usize>() + new.iter().map(|m| m.verts.len()).sum::<usize>();
                let (pics, bones) = (new.iter().flat_map(|m| &m.materials).filter(|m| m.picture.is_some()).count(), new.iter().map(|m| m.bones.len()).sum::<usize>());
                o += &format!("models: {} in SPM2 ({} bones, {} materials with a picture), {} in SPM1, {} vertices\n", new.len(), bones, pics, old.len(), verts);
            }
            (a, b) => o += &format!("a models part that cannot be read: {}\n", a.err().or(b.err()).unwrap_or_default()),
        }
    }
    for s in c.all(crate::anim::TAG) {
        match crate::anim::Anim::unpack(&s.data) {
            Ok(a) => {
                let scenes: std::collections::BTreeSet<&str> = a.ids.iter().map(|i| i.0.as_str()).collect();
                o += &format!("motions: {} motions, {} ids in {} scenes\n", a.motions.len(), a.ids.len(), scenes.len());
            }
            Err(e) => o += &format!("a motions part that cannot be read: {}\n", e),
        }
    }
    for s in c.all(crate::catalog::TAG) {
        match crate::catalog::Catalog::unpack(&s.data) {
            Ok(cat) => {
                let kinds: Vec<String> = cat.kinds().iter().map(|(k, n)| format!("{} {}", k, n)).collect();
                o += &format!("catalog: {} ids ({})\n", cat.entries.len(), kinds.join(", "));
            }
            Err(e) => o += &format!("a catalog part that cannot be read: {}\n", e),
        }
    }
    if let Some(ar) = crate::audio::AudioReader::open_container(path)? {
        let (opus, pcm) = ar.index.counts();
        o += &format!("audio: {} tracks ({} Opus, {} PCM, {})\n", ar.index.entries.len(), opus, pcm, size(ar.index.total_payload_bytes()));
    }
    if let Some(vr) = crate::video::VideoReader::open_container(path)? {
        let desc: Vec<String> = vr.index.entries.iter().map(|e| format!("{} {}x{} {} {}f", e.id, e.width, e.height, e.video_codec.name(), e.frame_count)).collect();
        o += &format!("movies: {} ({}, {})\n", vr.index.entries.len(), desc.join(", "), size(vr.index.total_payload_bytes()));
    }
    for s in c.all(b"TEXS") {
        match s.data.get(..4) {
            Some(n) => o += &format!("textures: {} pictures\n", u32::from_le_bytes(n.try_into().unwrap())),
            None => o += "a texture part that cannot be read\n",
        }
    }
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn it_lists_the_parts_and_refuses_a_damaged_file() {
        let mut c = Container::new();
        c.add(b"TEXS", vec![0, 0, 0, 0]);
        c.add(b"TRAN", b"not a translation".to_vec());
        let m = crate::spm2::Model { name: "room".into(), unit: 1.0, bind: None, bones: vec![], materials: vec![], verts: vec![], parts: vec![], idx: vec![] };
        c.add(b"MODL", crate::models::pack(&[("room", m.encode())]));
        let a = crate::anim::Anim { motions: vec![], ids: vec![] };
        c.add(b"ANIM", a.pack());
        let cat = crate::catalog::Catalog::parse("id\tkind\tkeys\tsource\tvariants\tstatus\tnote\np_a\tpic2d\tk\tpack2d\t\tredrawn\t\n").unwrap();
        c.add(crate::catalog::TAG, cat.pack());
        let aud = crate::audio::AudioPack {
            entries: vec![crate::audio::Entry {
                id: "pcm0:0".into(),
                codec: crate::audio::Codec::OggOpus,
                channels: 2,
                sample_rate: 48_000,
                total_samples: 48_000,
                loop_start: 0,
                loop_end: 0,
                volume: 1.0,
                data: b"OggS".to_vec(),
            }],
        };
        c.add(crate::audio::TAG, aud.encode().unwrap());
        let mov = crate::video::VideoPack {
            entries: vec![crate::video::Entry {
                id: "movie00".into(),
                video_codec: crate::video::VideoCodec::Av1,
                width: 720,
                height: 398,
                sar_num: 8,
                sar_den: 9,
                fps_num: 30_000,
                fps_den: 1_001,
                frame_count: 5940,
                video: b"DKIF_test".to_vec(),
                audio: None,
            }],
        };
        c.add(crate::video::TAG, mov.encode().unwrap());
        c.set_rom(*b"YHNP", 0x1234_ABCD);
        let dir = std::env::temp_dir().join(format!("sunpetal-report-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("r.spdata");
        c.write(&path).unwrap();
        let r = report(&path).unwrap();
        assert!(
            r.contains("YHNP")
                && r.contains("1234ABCD")
                && r.contains("PS2 textures")
                && r.contains("cannot be read")
                && r.contains("models: 1 in SPM2")
                && r.contains("motions: 0 motions")
                && r.contains("textures: 0 pictures")
                && r.contains("catalog: 1 ids (pic2d 1)")
                && r.contains("audio: 1 tracks (1 Opus, 0 PCM")
                && r.contains("movies: 1 (movie00 720x398 AV1 5940f"),
            "{}",
            r
        );
        let mut bytes = fs::read(&path).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&path, bytes).unwrap();
        let e = report(&path).unwrap_err();
        assert!(e.contains("damaged"), "{}", e);
        fs::remove_dir_all(&dir).unwrap();
    }
}
