//! The PS2 disc's file system against the reference export (docs/ULTIMATE-IMPORT.md, У1.1).
//! Needs SUNPETAL_PS2_ISO (the English v1.0 disc: the export was made from it, the Japanese one differs in the
//! patched pages, e.g. NAKA block 16_223) and SUNPETAL_PS2_EXPORT (`sunpetal-ee/out/export/v1`); skipped without them.
use std::fs::File;
use std::path::PathBuf;
use sunpetal_data::ps2::{iso::Iso, sha1::sha1_hex};

fn env(name: &str) -> Option<PathBuf> {
    let v = std::env::var_os(name);
    if v.is_none() {
        eprintln!("skipped: no {name}");
    }
    v.map(PathBuf::from)
}

fn field(manifest: &str, key: &str) -> String {
    let at = manifest.find(&format!("\"{key}\"")).expect("key");
    manifest[at..].split('"').nth(3).expect("value").to_string()
}

#[test]
fn the_disc_has_44_files_and_the_executable_matches_the_export() {
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let manifest = std::fs::read_to_string(export.join("manifest.json")).unwrap();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let files = iso.files().unwrap();
    assert_eq!(files.len(), 44, "{:?}", files.iter().map(|f| &f.0).collect::<Vec<_>>());
    let elf = iso.file("SLPS_250.34").unwrap();
    assert_eq!(sha1_hex(&elf), field(&manifest, "elf_sha1"));
}

#[test]
fn the_lf_archives_hold_their_records_end_to_end() {
    let Some(iso) = env("SUNPETAL_PS2_ISO") else {
        return;
    };
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let (mut archives, mut records, mut loose) = (0, 0, Vec::new());
    for (path, e) in iso.files().unwrap() {
        // the plan counts the data archives: not the empty VBST.BIN nor the sound and video (MOVIE, PCM0-2)
        if path.contains("PCM") || path.contains("MOVIE") || path.contains("VBST") {
            continue;
        }
        let raw = iso.read(e.lba, e.size).unwrap();
        if raw.len() < 2 || &raw[..2] != b"LF" {
            continue;
        }
        let a = sunpetal_data::ps2::lf::parse(&raw).unwrap_or_else(|err| panic!("{path}: {err}"));
        archives += 1;
        records += a.records.len();
        if a.tail != 0 || !a.ids_follow_sectors() {
            loose.push(format!("{path}: tail {} ids {}", a.tail, a.ids_follow_sectors()));
        }
    }
    eprintln!("{archives} archives, {records} records; loose: {loose:?}");
    assert_eq!((archives, records), (31, 1717));
}

#[test]
fn bpe_gives_the_reference_bytes_of_271_naka_blocks_and_6_yoshi_records() {
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    use sunpetal_data::ps2::{bpe, lf};
    let reference = export.join("../../naka/bpe");
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let raw = iso.file("DATA/NAKA/NAKA.BIN").unwrap();
    let arc = lf::parse(&raw).unwrap();
    let mut blocks: Vec<(String, &[u8])> = (20..48).map(|i| (i.to_string(), arc.data(&raw, i).unwrap())).collect();
    let b16 = arc.data(&raw, 16).unwrap();
    let u32at = |b: &[u8], p: usize| u32::from_le_bytes(b[p..p + 4].try_into().unwrap()) as usize;
    for k in 0..u32at(b16, 0) {
        let (off, sz) = (u32at(b16, 4 + 8 * k), u32at(b16, 8 + 8 * k));
        let r = &b16[off..off + sz];
        if sz >= 8 && u32at(r, 4) == sz - 8 {
            blocks.push((format!("16_{k}"), r));
        }
    }
    assert_eq!(blocks.len(), 271);
    for (name, rec) in &blocks {
        let want = std::fs::read(reference.join(format!("{name}.bin"))).unwrap();
        assert_eq!(bpe::decode(rec).unwrap_or_else(|e| panic!("{name}: {e}")), want, "block {name}");
    }
    let raw = iso.file("DATA/YOSHI/YOSHI.BIN").unwrap();
    let arc = lf::parse(&raw).unwrap();
    assert_eq!(arc.records.len(), 6);
    for i in 0..6 {
        let rec = arc.data(&raw, i).unwrap();
        let out = bpe::decode(rec).unwrap_or_else(|e| panic!("YOSHI {i}: {e}"));
        assert_eq!(out.len(), u32at(rec, 0));
    }
}

fn read_png(path: &std::path::Path) -> (u32, u32, Vec<u8>) {
    let mut r = png::Decoder::new(File::open(path).unwrap()).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).unwrap();
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}

#[test]
fn gs_uploads_decode_to_the_reference_pictures_of_the_export() {
    use sunpetal_data::ps2::{gs, lf};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let tex = export.join("../../assets/tex");
    let mut want: std::collections::BTreeSet<String> =
        std::fs::read_dir(&tex).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().trim_end_matches(".png").to_string()).collect();
    let total = want.len();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let (mut checked, mut bad, mut seen) = (0, Vec::new(), std::collections::BTreeSet::new());
    for (path, e) in iso.files().unwrap() {
        if ["PCM", "MOVIE", "VBST", "SLPS"].iter().any(|s| path.contains(s)) {
            continue;
        }
        let raw = iso.read(e.lba, e.size).unwrap();
        let Ok(arc) = lf::parse(&raw) else { continue };
        for rec in &arc.records {
            let ups = gs::uploads(&raw, rec.range());
            for (i, im) in ups.iter().enumerate() {
                if im.is_clut() {
                    continue;
                }
                let clut = if matches!(im.psm, gs::PSM_T8 | gs::PSM_T4) {
                    ups[i + 1..].iter().take_while(|u| u.is_clut()).find(|u| u.psm == gs::PSM_CT32 && u.w * u.h == if im.psm == gs::PSM_T8 { 256 } else { 16 })
                } else {
                    None
                };
                let hash = |r: std::ops::Range<usize>| sha1_hex(&raw[r]);
                let name = format!("{}_{}", &hash(im.data.clone())[..10], clut.map_or("-".to_string(), |c| hash(c.data.clone())[..8].to_string()));
                if !want.contains(&name) || !seen.insert(name.clone()) {
                    continue;
                }
                let (w, h, px) = read_png(&tex.join(format!("{name}.png")));
                let ours = gs::to_rgba(&raw, im, clut);
                checked += 1;
                if ours.as_deref().ok() != Some(&px[..]) || (w, h) != (im.w, im.h) {
                    bad.push(format!("{name} {path}#{} psm {:#x} {}x{}: {:?}", rec.at, im.psm, im.w, im.h, ours.err()));
                }
            }
        }
    }
    for n in &seen {
        want.remove(n);
    }
    eprintln!(
        "{total} reference pictures, {checked} decoded, {} wrong, {} not found: {:?} {:?}",
        bad.len(),
        want.len(),
        &bad[..bad.len().min(5)],
        want.iter().take(5).collect::<Vec<_>>()
    );
    assert!(bad.is_empty());
    assert!(want.is_empty(), "{} of {total} pictures not found", want.len());
}

#[test]
fn materials_find_the_reference_pictures_in_the_t_blocks() {
    use sunpetal_data::ps2::{gs, lf, tblock};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let assets = export.join("../../assets");
    // role of a record, from the reference table (the scene database is a later step of the reader)
    let roles: std::collections::HashMap<(String, usize), String> = std::fs::read_to_string(assets.join("roles.tsv"))
        .unwrap()
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .map(|c| ((c[0].to_string(), c[1].parse().unwrap()), c[4].to_string()))
        .collect();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut archives = std::collections::HashMap::new();
    let mut cache: std::collections::HashMap<(String, usize), (Vec<gs::Upload>, tblock::Memory)> = Default::default();
    let png_rgba = |name: &str| read_png(&export.join("textures").join(format!("{name}.png"))).2;
    let (mut total, mut found, mut missed, mut null_ok, mut null_total) = (0, 0, Vec::new(), 0, 0);
    let (mut keys, mut keys_ok) = (0, 0);
    let mut paths: Vec<_> = std::fs::read_dir(export.join("models")).unwrap().map(|e| e.unwrap().path()).collect();
    paths.sort();
    for p in paths.iter().filter(|p| p.extension().is_some_and(|e| e == "json")) {
        let j: serde_json::Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        let occ: Vec<(String, usize, tblock::Role)> = j["occurrences"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|o| {
                let (file, rest) = o.as_str()?.split_once('#')?;
                let idx: usize = rest.split('@').next()?.parse().ok()?;
                let role = match roles.get(&(file.to_string(), idx))?.as_str() {
                    "Scene3D" => tblock::Role::Scene3D,
                    "Chara" => tblock::Role::Chara,
                    _ => return None,
                };
                Some((file.to_string(), idx, role))
            })
            .collect();
        if occ.is_empty() {
            continue;
        }
        for (file, idx, role) in &occ {
            let key = (file.clone(), *idx);
            if cache.contains_key(&key) {
                continue;
            }
            if !archives.contains_key(file) {
                let raw = iso.file(&format!("DATA/EVENT/{file}")).unwrap();
                let arc = lf::parse(&raw).unwrap();
                archives.insert(file.clone(), (raw, arc));
            }
            let (raw, arc) = &archives[file];
            let rec = arc.data(raw, *idx).unwrap();
            let ups = tblock::uploads(rec, *role).unwrap();
            let mem = tblock::assemble(rec, &ups);
            cache.insert(key, (ups, mem));
        }
        for m in j["materials"].as_array().unwrap() {
            let prim = u64::from_str_radix(m["prim"].as_str().unwrap().trim_start_matches("0x"), 16).unwrap();
            if prim & 0x10 == 0 {
                continue;
            }
            let t = tblock::Tex0::from_bits(u64::from_str_radix(m["tex0"].as_str().unwrap().trim_start_matches("0x"), 16).unwrap());
            let mut mine = Vec::new();
            for (file, idx, _) in &occ {
                let (raw, arc) = &archives[file];
                let rec = arc.data(raw, *idx).unwrap();
                let (ups, mem) = &cache[&(file.clone(), *idx)];
                if let Some(px) = tblock::material_rgba(rec, ups, mem, &t).unwrap() {
                    mine.push(px);
                }
                if t.psm == 0x13 {
                    if let (Some((a, b)), Some(name)) = (tblock::material_key(rec, mem, ups, &t), m["texture"].as_str()) {
                        keys += 1;
                        keys_ok += usize::from(name == format!("{:016x}", a)[..10].to_string() + "_" + &format!("{:016x}", b)[..8]);
                    }
                }
            }
            let mut names: Vec<String> = m["texture"].as_str().map(|s| vec![s.to_string()]).unwrap_or_default();
            names.extend(m["texture_alt"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(String::from)));
            if names.is_empty() {
                null_total += 1;
                null_ok += usize::from(mine.is_empty());
                continue;
            }
            total += 1;
            let refs: Vec<Vec<u8>> = names.iter().map(|n| png_rgba(n)).collect();
            if mine.iter().any(|px| refs.contains(px)) {
                found += 1;
            } else {
                missed.push(format!("{} {} {:?} found {}", p.file_name().unwrap().to_string_lossy(), m["texture"], t, mine.len()));
            }
        }
    }
    eprintln!(
        "{found}/{total} materials with a reference picture found; materials without one: {null_ok}/{null_total} give nothing; first misses: {:?}",
        &missed[..missed.len().min(5)]
    );
    eprintln!("T8 keys equal to the export's ids: {keys_ok}/{keys}");
    assert!(missed.is_empty(), "{} misses", missed.len());
    assert!(keys > 100 && keys_ok * 100 >= keys * 95, "keys {keys_ok}/{keys}");
}

#[test]
fn gig_headers_match_the_model_catalogue() {
    use sunpetal_data::ps2::gig;
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let assets = export.join("../../assets");
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files: std::collections::HashMap<String, Vec<u8>> = Default::default();
    let (mut checked, mut bad) = (0, Vec::new());
    // scene and character models: id, size, object and joint counts from models.tsv
    for l in std::fs::read_to_string(assets.join("models.tsv")).unwrap().lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        let (file, rest) = c[6].split_once('#').unwrap();
        let at = usize::from_str_radix(rest.split_once("@0x").unwrap().1, 16).unwrap();
        let path = load_file(&mut iso, &mut files, file);
        let d = &files[&path][at..];
        let g = gig::parse(d).unwrap_or_else(|e| panic!("{}: {e}", c[0]));
        let id = &sunpetal_data::ps2::sha1::sha1_hex(&d[..gig::size(d).unwrap()])[..10];
        let ok = id == c[0]
            && gig::size(d).unwrap() - 0x20 == c[1].parse::<usize>().unwrap()
            && g.objects.len() == c[2].parse::<usize>().unwrap()
            && g.joint_count() == c[3].parse::<usize>().unwrap()
            // 2a8972749b (an effect model) declares 2 joints but the second is overlapped by its data: the links are garbage
            && (c[0] == "2a8972749b" || g.objects.iter().all(|o| {
                let n = o.joints.len() as i16;
                o.joints.iter().all(|j| j.child < n && j.next < n && j.child >= -1 && j.next >= -1)
            }));
        if let Err(e) = check_geometry(&export, c[0], &g) {
            bad.push(format!("{}: {e}", c[0]));
        }
        checked += 1;
        if !ok {
            bad.push(format!(
                "{} id {id} size {} nobj {} joints {:?}",
                c[0],
                gig::size(d).unwrap() - 0x20,
                g.objects.len(),
                g.objects.iter().map(|o| o.joints.iter().map(|j| (j.child, j.next)).collect::<Vec<_>>()).collect::<Vec<_>>()
            ));
        }
    }
    eprintln!("{checked} scene models, {} bad: {bad:?}", bad.len());
    assert_eq!(checked, 268);
    assert!(bad.is_empty());
    // models outside the scene records: object count only (the table has no joint count)
    let mut extra = 0;
    for l in std::fs::read_to_string(assets.join("models_extra.tsv")).unwrap().lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        let (file, rest) = c[5].split_once("@0x").unwrap();
        let at = usize::from_str_radix(rest, 16).unwrap();
        let path = load_file(&mut iso, &mut files, file);
        let d = &files[&path][at..];
        let g = gig::parse(d).unwrap_or_else(|e| panic!("{}: {e}", c[0]));
        assert_eq!(g.objects.len(), c[2].parse::<usize>().unwrap(), "{}", c[0]);
        check_geometry(&export, c[0], &g).unwrap_or_else(|e| panic!("{}: {e}", c[0]));
        extra += 1;
    }
    assert_eq!(checked + extra, 325);
}

fn load_file(iso: &mut Iso<File>, files: &mut std::collections::HashMap<String, Vec<u8>>, name: &str) -> String {
    // the tables name a file as "R00.BIN", "event/R03.BIN" or "data/EFFECT.BIN" (a folder per file on the disc): find it by name
    let base = name.rsplit('/').next().unwrap().to_uppercase();
    let path = iso.files().unwrap().into_iter().map(|f| f.0).find(|p| p.to_uppercase().ends_with(&format!("/{base}"))).unwrap_or_else(|| panic!("no {name} on the disc"));
    if !files.contains_key(&path) {
        files.insert(path.clone(), iso.file(&path).unwrap());
    }
    path
}

/// Series of the model against the export: counts and the whole `vtx.bin` byte for byte.
fn check_geometry(export: &std::path::Path, id: &str, g: &sunpetal_data::ps2::gig::Gig) -> Result<(), String> {
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(export.join("models").join(format!("{id}.json"))).map_err(|e| e.to_string())?).unwrap();
    let want = std::fs::read(export.join("models").join(format!("{id}.vtx.bin"))).map_err(|e| e.to_string())?;
    let all: Vec<_> = g.objects.iter().flat_map(|o| o.series.iter()).collect();
    let (nv, nt) = (all.iter().map(|s| s.verts.len()).sum::<usize>(), all.iter().map(|s| s.triangles()).sum::<usize>());
    let c = &j["counts"];
    if (c["series"].as_u64(), c["vertices"].as_u64(), c["triangles"].as_u64()) != (Some(all.len() as u64), Some(nv as u64), Some(nt as u64)) {
        return Err(format!("counts {} {nv} {nt} vs {c}", all.len()));
    }
    let mine: Vec<u8> = all.iter().flat_map(|s| s.verts.iter().flat_map(|v| v.export_bytes())).collect();
    if mine != want {
        return Err("vtx.bin differs".into());
    }
    for o in &g.objects {
        if o.series.iter().any(|s| s.bones.iter().any(|&b| usize::from(b) >= o.joints.len().max(1)) || s.verts.iter().any(|v| v.slot as usize >= s.bones.len().max(1))) {
            return Err("bone index out of range".into());
        }
    }
    for (a, b) in all.iter().zip(j["series"].as_array().unwrap()) {
        let bones: Vec<u64> = b["bones"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        if a.pass as u64 != b["pass"] || a.verts.len() as u64 != b["count"] || a.bones.iter().map(|&x| u64::from(x)).collect::<Vec<_>>() != bones {
            return Err(format!("series {b}"));
        }
    }
    Ok(())
}

#[test]
fn gim_motions_match_the_export() {
    use sunpetal_data::ps2::{gim, lf, sha1::sha1_hex};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let roles = std::fs::read_to_string(export.join("../../assets/roles.tsv")).unwrap();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let mut seen = std::collections::HashSet::new();
    let mut bad = Vec::new();
    for l in roles.lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        if c[4] != "MotionPack" {
            continue;
        }
        let path = load_file(&mut iso, &mut files, c[0]);
        let raw = &files[&path];
        let arc = lf::parse(raw).unwrap();
        let pk = arc.data(raw, c[1].parse().unwrap()).unwrap();
        let items = gim::pack_items(pk).unwrap();
        for &(_, off) in &items {
            if pk.get(off..off + 8) != Some(&gim::MAGIC[..]) {
                continue;
            }
            let Ok(m) = gim::parse(&pk[off..]) else { continue };
            let next = items.iter().map(|i| i.1).filter(|&x| x > off).min().unwrap_or(pk.len());
            let id = sha1_hex(&pk[off..next])[..10].to_string();
            if !seen.insert(id.clone()) {
                continue;
            }
            let j: serde_json::Value = serde_json::from_slice(&std::fs::read(export.join("motions").join(format!("{id}.json"))).unwrap()).unwrap();
            let f3 = |v: &serde_json::Value| -> Vec<f32> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect() };
            let mut ok = j["bone_type"] == m.bone_type
                && j["n_std"] == m.stp_table.len()
                && j["range"] == m.range
                && j["njoints"] == m.joints.len()
                && j["stp_table"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect::<Vec<_>>() == m.stp_table;
            for (a, b) in m.joints.iter().zip(j["joints"].as_array().unwrap()) {
                match a {
                    None => ok &= b.is_null(),
                    Some(a) => {
                        ok &= b["flag"] == a.flag && b["child"] == a.child && b["next"] == a.next && b["keys"].as_array().unwrap().len() == a.keys.len();
                        for (k, kj) in a.keys.iter().zip(b["keys"].as_array().unwrap()) {
                            ok &= kj["frame"] == k.frame && kj["flag"] == k.flag && f3(&kj["rot"]) == k.rot;
                            ok &= match k.pos {
                                Some(p) => f3(&kj["pos"]) == p,
                                None => kj.get("pos").is_none(),
                            };
                        }
                    }
                }
            }
            if !ok {
                bad.push(id);
            }
        }
    }
    eprintln!("{} motions, bad {bad:?}", seen.len());
    assert!(bad.is_empty());
    assert_eq!(seen.len(), 399);
}

/// У1.10: poses against `tools/ult/pose_vectors.py` (the reference `gigpose.py`): needs build/ult/pose_vectors.json.
#[test]
fn poses_match_the_reference_vectors() {
    use sunpetal_data::ps2::{gig, gim, lf, pose};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let vectors = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/ult/pose_vectors.json");
    let Ok(vectors) = std::fs::read(&vectors) else {
        eprintln!("skipped: no build/ult/pose_vectors.json (tools/ult/pose_vectors.py)");
        return;
    };
    let vectors: serde_json::Value = serde_json::from_slice(&vectors).unwrap();
    let assets = export.join("../../assets");
    let first = |tsv: &str, id: &str| -> String {
        std::fs::read_to_string(assets.join(tsv)).unwrap().lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).find(|c| c[0] == id).unwrap()[6].to_string()
    };
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let (mut worst, mut frames) = (0f64, 0);
    for pair in vectors.as_array().unwrap() {
        let (mid, mo) = (pair["model"].as_str().unwrap(), pair["motion"].as_str().unwrap());
        let (mf, mrest) = first("models.tsv", mid).split_once('#').map(|(a, b)| (a.to_string(), b.to_string())).unwrap();
        let at = usize::from_str_radix(mrest.split_once("@0x").unwrap().1, 16).unwrap();
        let path = load_file(&mut iso, &mut files, &mf);
        let g = gig::parse(&files[&path][at..]).unwrap();
        let (gf, grest) = first("motions.tsv", mo).split_once('#').map(|(a, b)| (a.to_string(), b.to_string())).unwrap();
        let (idx, off) = grest.split_once("@0x").unwrap();
        let path = load_file(&mut iso, &mut files, &gf);
        let raw = &files[&path];
        let pk = lf::parse(raw).unwrap().data(raw, idx.parse().unwrap()).unwrap().to_vec();
        let m = gim::parse(&pk[usize::from_str_radix(off, 16).unwrap()..]).unwrap();
        let joints = &g.objects[0].joints;
        for f in pair["frames"].as_array().unwrap() {
            let keys = pose::sample(joints, &m, f["frame"].as_f64().unwrap(), true);
            let world = pose::world(joints, &keys);
            for (k, kj) in keys.iter().zip(f["keys"].as_array().unwrap()) {
                for (a, b) in k.iter().zip(kj.as_array().unwrap()) {
                    worst = worst.max((a - b.as_f64().unwrap()).abs());
                }
            }
            for (w, wj) in world.iter().zip(f["world"].as_array().unwrap()) {
                for (a, b) in w.iter().flatten().zip(wj.as_array().unwrap()) {
                    worst = worst.max((a - b.as_f64().unwrap()).abs());
                }
            }
            frames += 1;
        }
    }
    eprintln!("{} pairs, {frames} frames, worst deviation {worst:e}", vectors.as_array().unwrap().len());
    assert!(worst < 1e-4);
    assert_eq!(vectors.as_array().unwrap().len(), 20);
}

#[test]
fn scene_databases_give_the_reference_roles_and_edges() {
    use sunpetal_data::ps2::{lf, scenedb};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let assets = export.join("../../assets");
    let table =
        |name: &str| -> Vec<Vec<String>> { std::fs::read_to_string(assets.join(name)).unwrap().lines().skip(1).map(|l| l.split('\t').map(String::from).collect()).collect() };
    let roles_ref = table("roles.tsv");
    let mut names: Vec<String> = roles_ref.iter().map(|r| r[0].clone()).collect();
    names.dedup();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let (mut roles_mine, mut edges_mine) = (Vec::new(), Vec::new());
    for name in &names {
        let path = load_file(&mut iso, &mut files, name);
        let raw = &files[&path];
        let arc = lf::parse(raw).unwrap();
        let db = scenedb::parse_db(arc.data(raw, 0).unwrap()).unwrap();
        for (i, r) in scenedb::roles(&db, arc.records.len()).into_iter().enumerate() {
            roles_mine.push(vec![name.clone(), i.to_string(), arc.records[i].at.to_string(), arc.records[i].size.to_string(), r]);
        }
        edges_mine.extend(scenedb::edges(name, raw).unwrap().into_iter().map(Vec::from));
    }
    roles_mine.sort();
    let mut want = roles_ref.clone();
    want.sort();
    assert_eq!(roles_mine, want, "roles");
    let mut edges_ref: Vec<Vec<String>> = table("edges.tsv");
    for e in &mut edges_ref {
        e.resize(4, String::new());
    }
    edges_ref.sort();
    edges_mine.sort();
    eprintln!("{} scenes, {} roles, {} edges", names.len(), roles_mine.len(), edges_mine.len());
    let missing: Vec<_> = edges_ref.iter().filter(|e| edges_mine.binary_search(e).is_err()).take(5).collect();
    let extra: Vec<_> = edges_mine.iter().filter(|e| edges_ref.binary_search(e).is_err()).take(5).collect();
    assert!(missing.is_empty() && extra.is_empty(), "missing {missing:?} extra {extra:?}");
    assert_eq!((names.len(), edges_mine.len()), (20, 4270));
}

#[test]
fn events_disassemble_and_their_calls_match_the_export() {
    use sunpetal_data::ps2::{events, lf, scenedb};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let roles = std::fs::read_to_string(export.join("../../assets/roles.tsv")).unwrap();
    let mut names: Vec<&str> = roles.lines().skip(1).map(|l| l.split('\t').next().unwrap()).collect();
    names.dedup();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let (mut total, mut bad_ops, mut no_end, mut ncalls) = (0, 0, 0, 0);
    for name in names {
        let path = load_file(&mut iso, &mut files, name);
        let raw = &files[&path];
        let arc = lf::parse(raw).unwrap();
        let rec0 = arc.data(raw, 0).unwrap();
        let db = scenedb::parse_db(rec0).unwrap();
        let mut mine = Vec::new();
        for (ei, words) in events::static_events(rec0, &db).unwrap() {
            total += 1;
            let mut ops = events::dis(&words, 0, 20000, false);
            while matches!(ops.last(), Some((_, events::Op::Bad(0)))) {
                ops.pop();
            }
            if !matches!(ops.last(), Some((_, events::Op::End | events::Op::Simple(0x1B)))) {
                no_end += 1;
            }
            bad_ops += ops.iter().filter(|o| matches!(o.1, events::Op::Bad(_))).count();
            mine.extend(events::calls(ei, &ops));
        }
        let stem = name.trim_end_matches(".BIN");
        let jsonl = std::fs::read_to_string(export.join("events").join(format!("{stem}.jsonl"))).unwrap();
        let want: Vec<serde_json::Value> = jsonl.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(mine.len(), want.len(), "{name}: calls");
        for (a, b) in mine.iter().zip(&want) {
            let args_ok = a.args.len() == b["args"].as_array().unwrap().len()
                && a.args.iter().zip(b["args"].as_array().unwrap()).all(|(x, y)| match (x, y) {
                    (None, y) => y.is_null(),
                    (Some(events::Value::Int(i)), y) => y.as_i64() == Some(*i),
                    (Some(events::Value::Float(f)), y) => y.as_f64().map(|v| v as f32) == Some(*f as f32), // serde_json parses doubles inexactly
                });
            let ok = b["event"] == a.event
                && b["pc"] == a.pc
                && b["seq"] == a.seq
                && b["x"] == a.x
                && b["m"] == a.m
                && b["method"].as_str().and_then(|s| s.parse::<u16>().ok()) == Some(a.method)
                && b["class"] == events::class_name(a.class).map_or(a.class.to_string(), String::from)
                && args_ok;
            assert!(ok, "{name}: {a:?} vs {b}");
        }
        ncalls += mine.len();
    }
    eprintln!("{total} events, {ncalls} calls, unknown ops {bad_ops}, without end {no_end}");
    assert_eq!((bad_ops, no_end), (0, 0));
    assert_eq!(total, 1384);
}

#[test]
fn mesh_triangles_add_up_to_the_exports_counts() {
    use sunpetal_data::ps2::{gig, mesh};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let assets = export.join("../../assets");
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let (mut models, mut degenerate) = (0, 0);
    for (tsv, col) in [("models.tsv", 6), ("models_extra.tsv", 5)] {
        for l in std::fs::read_to_string(assets.join(tsv)).unwrap().lines().skip(1) {
            let c: Vec<&str> = l.split('\t').collect();
            let (file, rest) = c[col].split_once("@0x").map_or((c[col], ""), |(a, b)| (a, b));
            let (file, at) = if col == 6 { (file.split('#').next().unwrap(), rest) } else { (file, rest) };
            let at = usize::from_str_radix(at, 16).unwrap();
            let path = load_file(&mut iso, &mut files, file);
            let d = &files[&path];
            let model = &d[at..at + gig::size(&d[at..]).unwrap()];
            let m = mesh::entry_mesh(model);
            let j: serde_json::Value = serde_json::from_slice(&std::fs::read(export.join("models").join(format!("{}.json", c[0]))).unwrap()).unwrap();
            assert_eq!((m.triangles.len() + m.degenerate as usize) as u64, j["counts"]["triangles"].as_u64().unwrap(), "{}", c[0]);
            degenerate += m.degenerate;
            models += 1;
        }
    }
    eprintln!("{models} models, {degenerate} degenerate triangles dropped");
    assert_eq!(models, 325);
}

#[test]
fn anim_section_holds_every_motion_and_round_trips() {
    use sunpetal_data::anim::Anim;
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let roles = std::fs::read_to_string(export.join("../../assets/roles.tsv")).unwrap();
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let anim = Anim::from_disc(&mut iso, &roles).unwrap();
    let bytes = anim.encode();
    eprintln!("{} motions, {} ids, {} bytes", anim.motions.len(), anim.ids.len(), bytes.len());
    assert_eq!(anim.motions.len(), 399);
    eprintln!("lz10: {} bytes", sunpetal_data::lz10::compress(&bytes).len());
    assert_eq!(Anim::decode(&bytes).unwrap(), anim);
}

#[test]
fn item_models_have_their_own_t_blocks() {
    use sunpetal_data::ps2::{lf, tblock};
    let Some(iso) = env("SUNPETAL_PS2_ISO") else {
        return;
    };
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    // (file, record, gig offset of the item model: the occurrence of the export's model 1067453636 / 25ed554922)
    for (file, idx, gig) in [("R04.BIN", 11, 0x37220), ("R03.BIN", 9, 0x5f210)] {
        let raw = iso.file(&format!("DATA/EVENT/{file}")).unwrap();
        let arc = lf::parse(&raw).unwrap();
        let rec = arc.data(&raw, idx).unwrap();
        let item = tblock::item_uploads(rec).unwrap().into_iter().find(|i| i.gig == gig).unwrap_or_else(|| panic!("{file}#{idx}: no item at {gig:#x}"));
        assert!(item.uploads.iter().any(|u| u.psm == 19), "{file}#{idx}: no PSMT8 picture");
        assert!(item.uploads.iter().any(|u| u.psm == 0), "{file}#{idx}: no palette");
    }
}

/// `sunpetal-ee` X-08 (`out/refs/pose/*.json`): the keys and world matrices of the recomp's runtime on live frames, against
/// `pose::sample`/`pose::world`. The probe's `frame` is already the key (F-201's `FrameNo − 1` is taken): key `n` agrees to
/// float rounding, `n − 1` is off by up to 0.017 — checked, so a shift by one cannot creep in.
#[test]
fn poses_match_the_runtime_probes() {
    use sunpetal_data::ps2::{gig, gim, lf, pose};
    let (Some(iso), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let refs = export.join("../../refs/pose");
    let Ok(dir) = std::fs::read_dir(&refs) else {
        eprintln!("skipped: no {}", refs.display());
        return;
    };
    let assets = export.join("../../assets");
    let first = |tsv: &str, id: &str| -> String {
        std::fs::read_to_string(assets.join(tsv)).unwrap().lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).find(|c| c[0] == id).unwrap()[6].to_string()
    };
    let mut iso = Iso::open(File::open(iso).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let mut paths: Vec<_> = dir.map(|e| e.unwrap().path()).collect();
    paths.sort();
    let (mut pairs, mut frames) = (0, 0);
    let mut worst = [0f64; 3];
    for p in paths {
        let r: serde_json::Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        let (mid, mo, chara) = (r["model"].as_str().unwrap(), r["motion"].as_str().unwrap(), r["chara"].as_bool().unwrap());
        // a character's model is in `models_extra.tsv` (`data/TORUKURO.BIN@0x33800`, no record number)
        let place = std::fs::read_to_string(assets.join("models.tsv"))
            .unwrap()
            .lines()
            .chain(std::fs::read_to_string(assets.join("models_extra.tsv")).unwrap().lines())
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .find(|c| c[0] == mid)
            .map(|c| c.last().unwrap().to_string())
            .unwrap();
        let (mf, off) = place.split_once("@0x").unwrap();
        let mf = mf.split('#').next().unwrap().to_string();
        let at = usize::from_str_radix(off, 16).unwrap();
        let path = load_file(&mut iso, &mut files, &mf);
        let g = gig::parse(&files[&path][at..]).unwrap();
        let (gf, grest) = first("motions.tsv", mo).split_once('#').map(|(a, b)| (a.to_string(), b.to_string())).unwrap();
        let (idx, off) = grest.split_once("@0x").unwrap();
        let path = load_file(&mut iso, &mut files, &gf);
        let raw = &files[&path];
        let pk = lf::parse(raw).unwrap().data(raw, idx.parse().unwrap()).unwrap().to_vec();
        let m = gim::parse(&pk[usize::from_str_radix(off, 16).unwrap()..]).unwrap();
        let joints = &g.objects[0].joints;
        for f in r["frames"].as_array().unwrap() {
            let n = f["frame"].as_f64().unwrap();
            for (i, key) in [n - 1.0, n].into_iter().enumerate() {
                let keys = pose::sample(joints, &m, key, chara);
                let mut d = 0f64;
                for (k, kj) in keys.iter().zip(f["runtime_current_key"].as_array().unwrap()) {
                    for (a, b) in k.iter().zip(kj.as_array().unwrap()) {
                        d = d.max((a - b.as_f64().unwrap()).abs());
                    }
                }
                if i == 1 {
                    for (w, wj) in pose::world(joints, &keys).iter().zip(f["gigpose_world"].as_array().unwrap()) {
                        for (row, rj) in w.iter().zip(wj.as_array().unwrap()) {
                            for (a, b) in row.iter().zip(rj.as_array().unwrap()) {
                                worst[2] = worst[2].max((a - b.as_f64().unwrap()).abs());
                            }
                        }
                    }
                }
                worst[i] = worst[i].max(d);
            }
            frames += 1;
        }
        pairs += 1;
    }
    eprintln!("{pairs} pairs, {frames} frames; keys worst: n-1 {:e}, n {:e}; world {:e}", worst[0], worst[1], worst[2]);
    assert_eq!((pairs, frames), (8, 338));
    assert!(worst[1] < 1e-6 && worst[0] > 1e-3 && worst[2] < 1e-4);
}

#[test]
fn se_map_points_at_real_vab_tones() {
    use sunpetal_data::ps2::{lf, vab};
    let Some(iso_path) = env("SUNPETAL_PS2_ISO") else {
        return;
    };
    let mut iso = Iso::open(File::open(iso_path).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let gdb_path = load_file(&mut iso, &mut files, "GDB.BIN");
    let gdb_raw = &files[&gdb_path];
    let arch = lf::parse(gdb_raw).unwrap();
    let banks = vab::parse_lf_banks(gdb_raw).unwrap();
    let table = include_str!("../../../data/ult/se_map.tsv");
    let (mut rows, mut unique) = (0usize, std::collections::BTreeSet::new());
    for line in table.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let c: Vec<&str> = line.split('\t').collect();
        let (ps2, bank_id, prog, note): (i32, usize, usize, u8) = (c[1].parse().unwrap(), c[2].parse().unwrap(), c[3].parse().unwrap(), c[4].parse().unwrap());
        let (vab, _, vb_idx) = &banks[bank_id];
        let vb = arch.data(gdb_raw, *vb_idx).unwrap();
        let tone = vab
            .used_tones()
            .find(|t| t.index / 16 == prog && t.min_note <= note && note <= t.max_note)
            .unwrap_or_else(|| panic!("se {ps2}: no tone in bank {bank_id} prog {prog} note {note}"));
        let pcm = vab::decode_vag(vab.vag_bytes(vb, tone.vag).unwrap());
        assert!(pcm.len() > 27 && pcm.iter().any(|s| s.unsigned_abs() > 100), "se {ps2}: silent VAG");
        rows += 1;
        unique.insert((bank_id, prog, note));
    }
    eprintln!("se_map: {rows} DS ids -> {} PS2 tones", unique.len());
    assert_eq!((rows, unique.len()), (21, 16));
}

#[test]
fn vab_banks_match_the_export_wavs_by_sha1() {
    use sunpetal_data::ps2::{lf, sha1::sha1_hex, vab};
    let (Some(iso_path), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let mut iso = Iso::open(File::open(iso_path).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let gdb_path = load_file(&mut iso, &mut files, "GDB.BIN");
    let wat_path = load_file(&mut iso, &mut files, "WAT.BIN");
    let gdb_raw = &files[&gdb_path];
    let wat_raw = &files[&wat_path];
    let gdb_arch = lf::parse(gdb_raw).unwrap();
    let wat_arch = lf::parse(wat_raw).unwrap();
    let gdb_banks = vab::parse_lf_banks(gdb_raw).unwrap();
    let wat_banks = vab::parse_lf_banks(wat_raw).unwrap();
    assert_eq!(gdb_banks.len(), 36);
    assert_eq!(wat_banks.len(), 2);

    let tsv = std::fs::read_to_string(export.join("audio/vab.tsv")).unwrap();
    let mut wav_checked = 0usize;
    let mut bad = Vec::new();
    for line in tsv.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let bank_id: usize = c[1].parse().unwrap();
        let (vab_bank, vb) = if c[0] == "GDB.BIN" {
            let (ref b, _, vb_idx) = gdb_banks[bank_id];
            (b, gdb_arch.data(gdb_raw, vb_idx).unwrap())
        } else {
            let (ref b, _, vb_idx) = wat_banks[bank_id - 36];
            (b, wat_arch.data(wat_raw, vb_idx).unwrap())
        };
        assert_eq!(vab_bank.header.nprog as usize, c[2].parse::<usize>().unwrap());
        assert_eq!(vab_bank.header.ntone as usize, c[3].parse::<usize>().unwrap());
        assert_eq!(vab_bank.header.nvag as usize, c[4].parse::<usize>().unwrap());
        assert_eq!(vab_bank.used_tones().count(), c[5].parse::<usize>().unwrap());
        assert_eq!(vb.len(), c[6].parse::<usize>().unwrap());

        for tone in vab_bank.used_tones() {
            let vag = vab_bank.vag_bytes(vb, tone.vag).unwrap();
            let pcm = vab::decode_vag(vag);
            let wav = vab::encode_wav_mono(&pcm, vab::SAMPLE_RATE);
            let ref_path = export.join(format!("audio/vab/{bank_id}/tone_{:03}.wav", tone.index));
            let want = std::fs::read(&ref_path).unwrap();
            if sha1_hex(&wav) != sha1_hex(&want) {
                bad.push(format!("bank {bank_id} tone {:03} (len {} vs {})", tone.index, wav.len(), want.len()));
            }
            wav_checked += 1;
        }
    }
    eprintln!("VAB checked: 38 banks, {wav_checked} WAVs, {} mismatches", bad.len());
    assert!(bad.is_empty(), "VAB WAV SHA-1 mismatches: {:?}", &bad[..bad.len().min(10)]);
    assert_eq!(wav_checked, 671);
}

#[test]
fn pcm_tracks_match_the_export_table_and_decode_non_silent() {
    use sunpetal_data::ps2::pcm;
    let (Some(iso_path), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let mut iso = Iso::open(File::open(iso_path).unwrap()).unwrap();
    let mut by_file = std::collections::HashMap::new();
    for name in ["PCM0.BIN", "PCM1.BIN", "PCM2.BIN"] {
        let tracks = pcm::read_tracks(&mut iso, &format!("DATA/{name}")).unwrap();
        by_file.insert(name.to_string(), tracks);
    }
    assert_eq!(by_file["PCM0.BIN"].len(), 32);
    assert_eq!(by_file["PCM1.BIN"].len(), 32);
    assert_eq!(by_file["PCM2.BIN"].len(), 24);

    let tsv = std::fs::read_to_string(export.join("audio/pcm.tsv")).unwrap();
    let mut count = 0usize;
    for line in tsv.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let idx: usize = c[1].parse().unwrap();
        let tr = &by_file[c[0]][idx];
        assert_eq!(tr.file_offset, c[2].parse::<u64>().unwrap());
        assert_eq!(tr.lba, c[3].parse::<u32>().unwrap());
        assert_eq!(tr.size, c[4].parse::<u32>().unwrap());
        assert_eq!(tr.id, c[5].parse::<u32>().unwrap());
        assert!((tr.seconds() - c[6].parse::<f64>().unwrap()).abs() < 0.06);
        count += 1;
    }
    assert_eq!(count, 88);

    // Decode 64 KiB from PCM0#0 (start) and PCM2#0 (at +5s past fade-in) and verify non-silent audio
    for (file, idx, skip_sectors) in [("PCM0.BIN", 0usize, 0u32), ("PCM2.BIN", 0usize, 512u32)] {
        let tr = &by_file[file][idx];
        let raw = iso.read(tr.lba + skip_sectors, 65_536).unwrap();
        let samples = pcm::deinterleave_adma(&raw);
        assert_eq!(samples.len(), 32_768);
        let rms = (samples.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / samples.len() as f64).sqrt();
        assert!(rms > 100.0, "{file}#{idx} unexpectedly quiet: rms={rms}");
    }
}

#[test]
fn audi_section_opus_size_budget_on_ps2_pcm() {
    use sunpetal_data::audio::{encode_ogg_opus_via_ffmpeg, AudioPack, Codec, Entry};
    use sunpetal_data::ps2::pcm;
    let Some(iso_path) = env("SUNPETAL_PS2_ISO") else {
        return;
    };
    let mut iso = Iso::open(File::open(iso_path).unwrap()).unwrap();
    let mut total_bytes = 0u64;
    let mut total_secs = 0.0f64;
    let mut sample_tracks = Vec::new();
    for name in ["PCM0.BIN", "PCM1.BIN", "PCM2.BIN"] {
        let tracks = pcm::read_tracks(&mut iso, &format!("DATA/{name}")).unwrap();
        for tr in &tracks {
            total_bytes += tr.size as u64;
            total_secs += tr.seconds();
        }
        sample_tracks.push((name, tracks[0].clone()));
    }

    // Encode 30 seconds of each of the 3 PCM archives at 80 kbps Opus and measure real compression ratio
    let chunk_bytes = 30 * pcm::SAMPLE_RATE * 4; // 30s stereo 16-bit = 5,760,000 B
    let mut raw_sampled = 0usize;
    let mut opus_sampled = 0usize;
    let mut entries = Vec::new();
    for (name, tr) in sample_tracks {
        let take = (tr.size as usize).min(chunk_bytes as usize) / pcm::ADMA_BLOCK * pcm::ADMA_BLOCK;
        let raw = iso.read(tr.lba, take as u32).unwrap();
        let samples = pcm::deinterleave_adma(&raw);
        let opus = encode_ogg_opus_via_ffmpeg(&samples, pcm::SAMPLE_RATE, 2, 80).unwrap();
        raw_sampled += take;
        opus_sampled += opus.len();
        entries.push(Entry {
            id: format!("{}:0", name.trim_end_matches(".BIN").to_lowercase()),
            codec: Codec::OggOpus,
            channels: 2,
            sample_rate: pcm::SAMPLE_RATE,
            total_samples: (samples.len() / 2) as u64,
            loop_start: 0,
            loop_end: (samples.len() / 2) as u64,
            volume: 1.0,
            data: opus,
        });
    }
    let pack = AudioPack { entries };
    let encoded = pack.encode().unwrap();
    let decoded = AudioPack::decode(&encoded).unwrap();
    assert_eq!(decoded, pack);

    let ratio = opus_sampled as f64 / raw_sampled as f64;
    let projected_mb = (total_bytes as f64 * ratio) / (1024.0 * 1024.0);
    eprintln!(
        "PS2 PCM total: {:.1} MB ({:.1} min), sampled 3x30s at 80 kbps Opus -> ratio {:.4}, projected AUDI size: {:.1} MB",
        total_bytes as f64 / (1024.0 * 1024.0),
        total_secs / 60.0,
        ratio,
        projected_mb
    );
    assert!(projected_mb < 150.0, "projected AUDI music size {projected_mb:.1} MB >= 150 MB");
}

#[test]
fn seq_tracks_match_export_and_synthesize_all_14() {
    use sunpetal_data::ps2::{lf, seq, sha1::sha1_hex, vab};
    let (Some(iso_path), Some(export)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_EXPORT")) else {
        return;
    };
    let mut iso = Iso::open(File::open(iso_path).unwrap()).unwrap();
    let mut files = std::collections::HashMap::new();
    let gdb_path = load_file(&mut iso, &mut files, "GDB.BIN");
    let gdb_raw = &files[&gdb_path];
    let gdb_arch = lf::parse(gdb_raw).unwrap();
    let gdb_banks = vab::parse_lf_banks(gdb_raw).unwrap();
    let vab_table = seq::vab_table_from_gdb(gdb_raw).unwrap();
    assert_eq!(vab_table, seq::DEFAULT_VAB_TABLE);

    let seqs = seq::parse_gdb_seqs(gdb_raw).unwrap();
    assert_eq!(seqs.len(), seq::SEQ_COUNT);

    let ref_json: Vec<serde_json::Value> = serde_json::from_slice(&std::fs::read(export.join("audio/seq.json")).unwrap()).unwrap();
    assert_eq!(ref_json.len(), seq::SEQ_COUNT);

    let mut smf_matches = 0usize;
    let mut quiet = Vec::new();
    for ((i, (s, vab_id)), r) in seqs.iter().enumerate().zip(ref_json.iter()) {
        assert_eq!(i as u64, r["id"].as_u64().unwrap());
        assert_eq!(*vab_id as u64, r["vab_id"].as_u64().unwrap());
        assert_eq!(s.header.resolution as u64, r["resolution"].as_u64().unwrap());
        assert_eq!(s.duration_ticks(), r["duration_ticks"].as_u64().unwrap());
        let ref_secs = r["duration_seconds"].as_f64().unwrap();
        assert!((s.duration_seconds() - ref_secs).abs() < 1e-5, "SEQ {i}: dur {} vs {ref_secs}", s.duration_seconds());
        assert_eq!(s.events.len() as u64, r["events"].as_u64().unwrap());
        assert_eq!(s.byte_len as u64, r["bytes"].as_u64().unwrap());

        let ref_tempos: Vec<(u64, u32)> = r["tempos"].as_array().unwrap().iter().map(|t| (t["tick"].as_u64().unwrap(), t["tempo_us"].as_u64().unwrap() as u32)).collect();
        assert_eq!(s.tempos(), ref_tempos, "SEQ {i} tempos mismatch");

        let smf = s.to_smf();
        let ref_mid = std::fs::read(export.join(format!("audio/seq/{i}.mid"))).unwrap();
        if sha1_hex(&smf) == sha1_hex(&ref_mid) {
            smf_matches += 1;
        }

        // Synthesize through the paired VAB bank and check duration (±1%) and non-silence
        let (ref bank, _, vb_idx) = gdb_banks[*vab_id];
        let vb = gdb_arch.data(gdb_raw, vb_idx).unwrap();
        let pcm = seq::render(s, bank, vb, seq::SAMPLE_RATE);
        let rendered_secs = (pcm.len() / 2) as f64 / f64::from(seq::SAMPLE_RATE);
        let rel_err = (rendered_secs - ref_secs).abs() / ref_secs.max(1e-6);
        assert!(rel_err < 0.01, "SEQ {i}: rendered {rendered_secs:.4}s vs ref {ref_secs:.4}s (err {rel_err:.4})");
        let peak = pcm.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0);
        let rms = (pcm.iter().map(|&x| f64::from(x) * f64::from(x)).sum::<f64>() / pcm.len().max(1) as f64).sqrt();
        eprintln!("SEQ {i:2}: vab={vab_id:2} dur={rendered_secs:7.3}s (ref {ref_secs:7.3}s) peak={peak:5} rms={rms:6.1}");
        if peak < 100 {
            quiet.push((i, peak));
        }
    }
    eprintln!("SEQ checked: 14/14, SMF SHA-1 exact matches: {smf_matches}/14, quiet: {quiet:?}");
    assert_eq!(smf_matches, 14, "SMF export should match sunpetal-ee audio/seq/*.mid byte-for-byte");
    assert!(quiet.is_empty(), "some SEQ tracks synthesized silently: {quiet:?}");
}

#[test]
fn pss_movies_match_recon_frame_counts_and_audio_durations() {
    use sunpetal_data::ps2::pss;
    let Some(iso_path) = env("SUNPETAL_PS2_ISO") else {
        return;
    };
    let mut iso = Iso::open(File::open(iso_path).unwrap()).unwrap();
    let movies = pss::read_movies(&mut iso).unwrap();
    assert_eq!(movies.len(), 2, "MOVIE.BIN should contain 2 PSS streams");
    assert_eq!(movies[0].file_offset, 0x800);
    assert_eq!(movies[1].file_offset, 0x1117_D000);

    for m in &movies {
        let raw = iso.read(m.lba, m.size).unwrap();
        let st = pss::inspect(&raw).unwrap();
        let vh = st.video_header.expect("MPEG-2 sequence header");
        let a0 = &st.audio[&0];
        let a1 = &st.audio[&1];
        let d0 = a0.duration_seconds().unwrap();
        let d1 = a1.duration_seconds().unwrap();
        eprintln!(
            "movie #{}: size={} video={} B ({}x{}, {:.2} fps, {} frames), audio0={:.2}s ({} B, decl {:?}), audio1={:.2}s ({} B, decl {:?})",
            m.index,
            m.size,
            st.video_bytes,
            vh.width,
            vh.height,
            vh.fps().unwrap_or(0.0),
            st.video_frames,
            d0,
            a0.raw_bytes,
            a0.declared_len,
            d1,
            a1.raw_bytes,
            a1.declared_len
        );
        for tr in [a0, a1] {
            let h = tr.header.unwrap();
            assert_eq!((h.codec, h.sample_rate, h.channels, h.interleave), (1, 48_000, 2, 0x200));
            assert_eq!(tr.declared_len, Some(tr.raw_bytes as u32));
        }
        if m.index == 0 {
            assert_eq!((vh.width, vh.height), (720, 480));
            assert_eq!(st.video_frames, 5940);
            assert!((d0 - 194.4).abs() < 0.2, "movie 0 audio0 duration {d0}");
            assert!((d1 - 194.4).abs() < 0.2, "movie 0 audio1 duration {d1}");
        } else {
            assert_eq!((vh.width, vh.height), (640, 480));
            assert!((7870..=7900).contains(&st.video_frames), "movie 1 frames {}", st.video_frames);
            assert!((d0 - 257.7).abs() < 0.2, "movie 1 audio0 duration {d0}");
            assert!((d1 - 261.1).abs() < 0.2, "movie 1 audio1 duration {d1}");
        }
    }
}

fn hash_iso_file(f: &mut File, lba: u32, size: u32) -> String {
    use std::io::{Read, Seek, SeekFrom};
    use sunpetal_data::ps2::{iso::SECTOR, sha1::Sha1};
    f.seek(SeekFrom::Start(u64::from(lba) * SECTOR)).unwrap();
    let mut h = Sha1::new();
    let mut left = size as usize;
    let mut buf = vec![0u8; 1 << 20];
    while left > 0 {
        let take = left.min(buf.len());
        f.read_exact(&mut buf[..take]).unwrap();
        h.update(&buf[..take]);
        left -= take;
    }
    h.finish_hex()
}

#[test]
fn jp_and_en_discs_compare_files_and_sections() {
    use std::collections::BTreeMap;
    use sunpetal_data::ps2::{lf, scenedb, sha1::Sha1};
    let (Some(en_path), Some(jp_path)) = (env("SUNPETAL_PS2_ISO"), env("SUNPETAL_PS2_ISO_JP")) else {
        return;
    };
    let mut en_iso = Iso::open(File::open(&en_path).unwrap()).unwrap();
    let mut jp_iso = Iso::open(File::open(&jp_path).unwrap()).unwrap();
    let en_files: BTreeMap<String, _> = en_iso.files().unwrap().into_iter().collect();
    let jp_files: BTreeMap<String, _> = jp_iso.files().unwrap().into_iter().collect();
    assert_eq!(en_files.keys().collect::<Vec<_>>(), jp_files.keys().collect::<Vec<_>>(), "file lists differ");
    assert_eq!(en_files.len(), 44);

    let mut en_raw_f = File::open(&en_path).unwrap();
    let mut jp_raw_f = File::open(&jp_path).unwrap();

    let mut same_files = 0usize;
    let mut diff_files = Vec::new();
    let mut file_hashes: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (path, en_e) in &en_files {
        let jp_e = &jp_files[path];
        let en_h = hash_iso_file(&mut en_raw_f, en_e.lba, en_e.size);
        let jp_h = hash_iso_file(&mut jp_raw_f, jp_e.lba, jp_e.size);
        file_hashes.insert(path.clone(), (jp_h.clone(), en_h.clone()));
        if en_h == jp_h && en_e.size == jp_e.size {
            same_files += 1;
        } else {
            diff_files.push((path.clone(), jp_e.size, en_e.size, jp_h, en_h));
        }
    }
    eprintln!("ISO files: total={} identical={} differing={}", en_files.len(), same_files, diff_files.len());
    for (p, jsz, esz, jh, eh) in &diff_files {
        eprintln!("  DIFF {p}: jp={jsz} ({}) vs en={esz} ({})", &jh[..12], &eh[..12]);
    }

    // Aggregate section digests for MODL (Scene3D/Chara/Item/Shadow), ANIM (MotionPack),
    // AUDI (GDB/WAT/PCM0..2), MOVI (MOVIE.BIN + NAKA ipum records 10,11,13,14).
    let mut h_modl_jp = Sha1::new();
    let mut h_modl_en = Sha1::new();
    let mut h_anim_jp = Sha1::new();
    let mut h_anim_en = Sha1::new();
    let mut h_audi_jp = Sha1::new();
    let mut h_audi_en = Sha1::new();
    let mut h_movi_jp = Sha1::new();
    let mut h_movi_en = Sha1::new();

    for path in en_files.keys() {
        let up = path.to_uppercase();
        if up.ends_with("GDB.BIN") || up.ends_with("WAT.BIN") || up.contains("PCM") {
            let (jh, eh) = &file_hashes[path];
            h_audi_jp.update(path.as_bytes());
            h_audi_jp.update(jh.as_bytes());
            h_audi_en.update(path.as_bytes());
            h_audi_en.update(eh.as_bytes());
        }
        if up.ends_with("MOVIE.BIN") {
            let (jh, eh) = &file_hashes[path];
            h_movi_jp.update(path.as_bytes());
            h_movi_jp.update(jh.as_bytes());
            h_movi_en.update(path.as_bytes());
            h_movi_en.update(eh.as_bytes());
        }
    }

    // Inspect scene archives (OP.BIN, R00..R19.BIN) and NAKA/YOSHI record-by-record
    let mut scene_diff_by_role: BTreeMap<String, usize> = BTreeMap::new();
    let mut modl_diffs = Vec::new();
    let mut anim_diffs = Vec::new();
    for path in en_files.keys() {
        let up = path.to_uppercase();
        if !up.contains("EVENT/") && !up.ends_with("NAKA.BIN") && !up.ends_with("YOSHI.BIN") {
            continue;
        }
        let en_raw = en_iso.file(path).unwrap();
        let jp_raw = jp_iso.file(path).unwrap();
        let (Ok(en_arc), Ok(jp_arc)) = (lf::parse(&en_raw), lf::parse(&jp_raw)) else {
            continue;
        };
        let n = en_arc.records.len().max(jp_arc.records.len());
        if up.contains("EVENT/") {
            let db = scenedb::parse_db(en_arc.data(&en_raw, 0).unwrap()).unwrap();
            let roles = scenedb::roles(&db, en_arc.records.len());
            for i in 0..n {
                let er = en_arc.data(&en_raw, i).unwrap_or(&[]);
                let jr = jp_arc.data(&jp_raw, i).unwrap_or(&[]);
                let role = roles.get(i).map(|s| s.as_str()).unwrap_or("oob");
                if matches!(role, "Scene3D" | "Chara" | "Item" | "Shadow") {
                    h_modl_jp.update(path.as_bytes());
                    h_modl_jp.update(&(i as u32).to_le_bytes());
                    h_modl_jp.update(jr);
                    h_modl_en.update(path.as_bytes());
                    h_modl_en.update(&(i as u32).to_le_bytes());
                    h_modl_en.update(er);
                    if er != jr {
                        modl_diffs.push((path.clone(), i, role.to_string(), jr.len(), er.len()));
                    }
                } else if role == "MotionPack" {
                    h_anim_jp.update(path.as_bytes());
                    h_anim_jp.update(&(i as u32).to_le_bytes());
                    h_anim_jp.update(jr);
                    h_anim_en.update(path.as_bytes());
                    h_anim_en.update(&(i as u32).to_le_bytes());
                    h_anim_en.update(er);
                    if er != jr {
                        anim_diffs.push((path.clone(), i, jr.len(), er.len()));
                    }
                }
                if er != jr {
                    *scene_diff_by_role.entry(role.to_string()).or_insert(0) += 1;
                }
            }
        } else if up.ends_with("NAKA.BIN") {
            let mut naka_diffs = Vec::new();
            for i in 0..n {
                let er = en_arc.data(&en_raw, i).unwrap_or(&[]);
                let jr = jp_arc.data(&jp_raw, i).unwrap_or(&[]);
                if matches!(i, 10 | 11 | 13 | 14) {
                    h_movi_jp.update(b"NAKA");
                    h_movi_jp.update(&(i as u32).to_le_bytes());
                    h_movi_jp.update(jr);
                    h_movi_en.update(b"NAKA");
                    h_movi_en.update(&(i as u32).to_le_bytes());
                    h_movi_en.update(er);
                }
                if er != jr {
                    naka_diffs.push((i, jr.len(), er.len()));
                }
            }
            eprintln!("NAKA.BIN differing records ({}/{}): {:?}", naka_diffs.len(), n, naka_diffs);
        } else if up.ends_with("YOSHI.BIN") {
            let mut yoshi_diffs = Vec::new();
            for i in 0..n {
                let er = en_arc.data(&en_raw, i).unwrap_or(&[]);
                let jr = jp_arc.data(&jp_raw, i).unwrap_or(&[]);
                if er != jr {
                    yoshi_diffs.push((i, jr.len(), er.len()));
                }
            }
            eprintln!("YOSHI.BIN differing records ({}/{}): {:?}", yoshi_diffs.len(), n, yoshi_diffs);
        }
    }

    let (modl_jp, modl_en) = (h_modl_jp.finish_hex(), h_modl_en.finish_hex());
    let (anim_jp, anim_en) = (h_anim_jp.finish_hex(), h_anim_en.finish_hex());
    let (audi_jp, audi_en) = (h_audi_jp.finish_hex(), h_audi_en.finish_hex());
    let (movi_jp, movi_en) = (h_movi_jp.finish_hex(), h_movi_en.finish_hex());

    eprintln!("Scene record diffs by role: {scene_diff_by_role:?}");
    eprintln!("Section SHA-1 comparison (JP vs EN):");
    eprintln!("  MODL: jp={modl_jp} en={modl_en} eq={}", modl_jp == modl_en);
    eprintln!("  ANIM: jp={anim_jp} en={anim_en} eq={}", anim_jp == anim_en);
    eprintln!("  AUDI: jp={audi_jp} en={audi_en} eq={}", audi_jp == audi_en);
    eprintln!("  MOVI: jp={movi_jp} en={movi_en} eq={}", movi_jp == movi_en);
    if !modl_diffs.is_empty() {
        eprintln!("  MODL diffs ({}): {:?}", modl_diffs.len(), modl_diffs);
    }
    if !anim_diffs.is_empty() {
        eprintln!("  ANIM diffs ({}): {:?}", anim_diffs.len(), anim_diffs);
    }

    assert_eq!(modl_jp, modl_en, "MODL records differ between JP and EN");
    assert_eq!(anim_jp, anim_en, "ANIM MotionPack records differ between JP and EN");
    assert_eq!(audi_jp, audi_en, "AUDI files differ between JP and EN");
    assert_eq!(movi_jp, movi_en, "MOVI streams differ between JP and EN");
}
