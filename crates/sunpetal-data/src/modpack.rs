//! A mod (K-141 К4.3, `docs/ASSET-CATALOG.md`): a folder with `mod.toml` that names resources by their catalog id,
//! so a modder need not know the loaders' keys:
//!
//! ```toml
//! [mod]                       # optional
//! name = "my pictures"
//!
//! [pictures]
//! "ui.case.jack" = "jack.png" # the file, relative to the folder
//!
//! [textures]                  # 3D textures (К4.6.3)
//! "tex.A46_00.bg_402r_001" = "wall.png"
//!
//! [models]                    # replacement models, SPM2 (К4.6.4.2)
//! "map.A46" = "room.spm"
//! ```
//!
//! `pictures` turns the ids into (2D key, file) pairs, the same pairs a 2D pack's manifest gives, by the catalog;
//! `textures` into (texture pack key, file). 2D: only ids whose keys are one size (one picture fits each); an id made
//! of sprites of several sizes waits for its cut (К4.5).
use crate::catalog::Catalog;
use std::path::{Path, PathBuf};

/// The file a mod folder is known by.
pub const MANIFEST: &str = "mod.toml";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mod {
    pub dir: PathBuf,
    pub name: String,
    /// (catalog id, picture file) in the file's order.
    pub pictures: Vec<(String, PathBuf)>,
    /// (catalog id of a 3D texture, picture file).
    pub textures: Vec<(String, PathBuf)>,
    /// (catalog id of a model, SPM2 file).
    pub models: Vec<(String, PathBuf)>,
}

/// Reads `mod.toml` of `dir`. Unknown tables and keys are errors, so a typo is not passed over.
pub fn read(dir: &Path) -> Result<Mod, String> {
    let path = dir.join(MANIFEST);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {}", path.display(), e))?;
    parse(dir, &text).map_err(|e| format!("{}: {}", path.display(), e))
}

pub fn parse(dir: &Path, text: &str) -> Result<Mod, String> {
    let t: toml::Table = text.parse().map_err(|e: toml::de::Error| e.message().to_string())?;
    let mut m =
        Mod { dir: dir.to_path_buf(), name: dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), pictures: vec![], textures: vec![], models: vec![] };
    for (k, v) in &t {
        let table = v.as_table().ok_or_else(|| format!("`{}` is not a table", k))?;
        match k.as_str() {
            "mod" => {
                for (f, v) in table {
                    match (f.as_str(), v.as_str()) {
                        ("name", Some(s)) => m.name = s.to_string(),
                        _ => return Err(format!("[mod] has no field `{}` (or it is not text)", f)),
                    }
                }
            }
            "pictures" | "textures" | "models" => {
                for (id, v) in table {
                    let file = v.as_str().ok_or_else(|| format!("[{}] `{}`: the file is to be text", k, id))?;
                    let list = match k.as_str() {
                        "pictures" => &mut m.pictures,
                        "textures" => &mut m.textures,
                        _ => &mut m.models,
                    };
                    list.push((id.clone(), PathBuf::from(file)));
                }
            }
            _ => return Err(format!("unknown table [{}] (there are [mod], [pictures], [textures] and [models])", k)),
        }
    }
    Ok(m)
}

/// The size part of a 2D key: `obj0_16x32_…` → `16x32`; a background layer's key (`bg10_…`) is its layer.
fn size_of(key: &str) -> &str {
    let base = key.split('@').next().unwrap_or(key);
    let mut parts = base.split('_');
    match (parts.next(), parts.next()) {
        (Some(o), Some(s)) if o.starts_with("obj") => s,
        (Some(b), _) => b,
        _ => base,
    }
}

/// The mod's pictures as (2D key, file): every key of each id gets the id's file.
pub fn pictures(m: &Mod, cat: &Catalog) -> Result<Vec<(String, PathBuf)>, String> {
    pairs(m, cat, &m.pictures, &["pic2d", "label"], "[pictures] takes 2D pictures and labels")
}

/// The mod's 3D textures as (texture pack key, file): every key of the id (its palettes) gets the id's file.
pub fn textures(m: &Mod, cat: &Catalog) -> Result<Vec<(String, PathBuf)>, String> {
    pairs(m, cat, &m.textures, &["tex3d"], "[textures] takes 3D textures (tex.*)")
}

/// The mod's models as (the DS model they stand for — its name in its file's dictionary, from the catalog's key
/// `BMD0:file:model` — and the SPM2 file).
pub fn models(m: &Mod, cat: &Catalog) -> Result<Vec<(String, PathBuf)>, String> {
    let mut out = Vec::new();
    for (key, file) in pairs(m, cat, &m.models, &["model"], "[models] takes models (map.*)")? {
        let name = key.strip_prefix("BMD0:").and_then(|k| k.rsplit(':').next()).filter(|n| !n.is_empty());
        let name = name.ok_or_else(|| format!("mod {}: the catalog's key {} names no DS model", m.name, key))?;
        out.push((name.to_string(), file));
    }
    Ok(out)
}

fn pairs(m: &Mod, cat: &Catalog, list: &[(String, PathBuf)], kinds: &[&str], takes: &str) -> Result<Vec<(String, PathBuf)>, String> {
    let mut out = Vec::new();
    for (id, file) in list {
        let e = cat.get(id).ok_or_else(|| format!("mod {}: no id `{}` in the catalog", m.name, id))?;
        if !kinds.contains(&e.kind.as_str()) {
            return Err(format!("mod {}: `{}` is a {}; {}", m.name, id, e.kind, takes));
        }
        if e.keys.is_empty() {
            return Err(format!("mod {}: `{}` has no keys in the catalog yet", m.name, id));
        }
        let first = size_of(&e.keys[0]);
        if let Some(k) = e.keys.iter().find(|k| size_of(k) != first) {
            return Err(format!("mod {}: `{}` is made of sprites of several sizes ({} and {}); such ids are not cut yet", m.name, id, first, size_of(k)));
        }
        let path = m.dir.join(file);
        if !path.is_file() {
            return Err(format!("mod {}: `{}` wants {}, and there is no such file", m.name, id, path.display()));
        }
        out.extend(e.keys.iter().map(|k| (k.clone(), path.clone())));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAT: &str = "id\tkind\tkeys\tsource\tvariants\tstatus\tnote\n\
        p_a\tpic2d\tobj1_32x8_62f13d9cc3070d65_97c39ef519088427\tpack2d\t\tredrawn\t\n\
        p_l\tlabel\tobj0_64x32_11_22@labels.x;obj0_64x32_11_22@labels.y\tpack2d\tlabels.x;labels.y\tredrawn\t\n\
        ui.mix\tpic2d\tobj1_32x8_aa_bb;obj1_8x16_cc_dd\tds\t\toriginal\t\n\
        ui.none\tpic2d\t\tds\t\toriginal\t\n\
        map.A00\tmodel\tBMD0:f:m\tps2:x\t\tswap\t\n\
        tex.A46_00.w\ttex3d\t64x64_5_0000000000000001_0000000000000002;64x64_5_0000000000000001_0000000000000003\tds\t\toriginal\t\n";

    fn folder(files: &[&str]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sunpetal-mod-{}-{}", std::process::id(), files.join("+").len()));
        std::fs::create_dir_all(&d).unwrap();
        for f in files {
            std::fs::write(d.join(f), b"png").unwrap();
        }
        d
    }

    #[test]
    fn ids_become_the_keys_they_stand_for() {
        let d = folder(&["a.png", "l.png"]);
        let m = parse(&d, "[mod]\nname = \"test\"\n[pictures]\np_a = \"a.png\"\n\"p_l\" = \"l.png\"\n").unwrap();
        assert_eq!((m.name.as_str(), m.pictures.len()), ("test", 2));
        let cat = Catalog::parse(CAT).unwrap();
        let p = pictures(&m, &cat).unwrap();
        assert_eq!(p.len(), 3, "the label's two variants both get the picture");
        assert_eq!(p[0], ("obj1_32x8_62f13d9cc3070d65_97c39ef519088427".to_string(), d.join("a.png")));
        assert!(p[1..].iter().all(|(k, f)| k.starts_with("obj0_64x32_11_22@labels.") && f == &d.join("l.png")));
    }

    #[test]
    fn what_cannot_be_served_is_named() {
        let d = folder(&["x.png"]);
        let cat = Catalog::parse(CAT).unwrap();
        let err = |toml: &str| pictures(&parse(&d, toml).unwrap(), &cat).unwrap_err();
        assert!(err("[pictures]\nnope = \"x.png\"").contains("no id `nope`"));
        assert!(err("[pictures]\n\"map.A00\" = \"x.png\"").contains("model"));
        assert!(err("[pictures]\n\"tex.A46_00.w\" = \"x.png\"").contains("tex3d"));
        assert!(err("[pictures]\n\"ui.none\" = \"x.png\"").contains("no keys"));
        assert!(err("[pictures]\n\"ui.mix\" = \"x.png\"").contains("several sizes"));
        assert!(err("[pictures]\np_a = \"missing.png\"").contains("no such file"));
        // a typo in the file is not passed over
        assert!(parse(&d, "[picture]\np_a = \"x.png\"").unwrap_err().contains("unknown table"));
        assert!(parse(&d, "[mod]\nnmae = \"x\"").is_err());
        assert!(parse(&d, "[pictures]\np_a = 1").is_err());
        assert!(parse(&d, "[pictures\n").is_err());
    }

    #[test]
    fn a_texture_id_gives_every_palette_of_it() {
        let d = folder(&["w.png", "a.png"]);
        let cat = Catalog::parse(CAT).unwrap();
        let m = parse(&d, "[textures]\n\"tex.A46_00.w\" = \"w.png\"\n").unwrap();
        let t = textures(&m, &cat).unwrap();
        assert_eq!(t.len(), 2);
        assert!(t.iter().all(|(k, f)| k.starts_with("64x64_5_0000000000000001_") && f == &d.join("w.png")));
        assert!(pictures(&m, &cat).unwrap().is_empty());
        let wrong = parse(&d, "[textures]\np_a = \"a.png\"\n").unwrap();
        assert!(textures(&wrong, &cat).unwrap_err().contains("3D textures"));
    }

    #[test]
    fn a_model_id_names_the_ds_model_it_stands_for() {
        let d = folder(&["room.spm"]);
        let cat = Catalog::parse(CAT).unwrap();
        let m = parse(&d, "[models]\n\"map.A00\" = \"room.spm\"\n").unwrap();
        assert_eq!(models(&m, &cat).unwrap(), vec![("m".to_string(), d.join("room.spm"))]);
        let wrong = parse(&d, "[models]\np_a = \"room.spm\"\n").unwrap();
        assert!(models(&wrong, &cat).unwrap_err().contains("models (map.*)"));
    }
}
