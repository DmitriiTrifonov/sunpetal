//! The resource catalog (K-141, `docs/ASSET-CATALOG.md`): one index over the formats the loaders already read, an id
//! for each resource with its kind and keys. Made by `tools/catalog/build.py` (`catalog.tsv`), carried in the data file
//! as the part `CTLG` (the same table as text, so it can be read by eye), or named by `SUNPETAL_CATALOG`.
use std::collections::BTreeMap;

/// The part's tag in the data file.
pub const TAG: &[u8; 4] = b"CTLG";

/// The table's columns, in order; `keys` and `variants` are lists joined by `;`.
pub const COLUMNS: [&str; 7] = ["id", "kind", "keys", "source", "variants", "status", "note"];

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Entry {
    pub id: String,
    /// `pic2d`, `label`, `model`, `tex3d`…
    pub kind: String,
    /// The keys the loaders know the resource by (a 2D key, `BMD0:file:model`…).
    pub keys: Vec<String>,
    pub source: String,
    pub variants: Vec<String>,
    pub status: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Catalog {
    pub entries: Vec<Entry>,
}

fn list(s: &str) -> Vec<String> {
    s.split(';').filter(|k| !k.is_empty()).map(str::to_string).collect()
}

impl Catalog {
    /// Reads the table: `#` lines are comments, the first other line is the header and must be `COLUMNS`; ids are unique.
    pub fn parse(text: &str) -> Result<Catalog, String> {
        let mut lines = text.lines().enumerate().filter(|(_, l)| !l.starts_with('#') && !l.is_empty());
        let (_, head) = lines.next().ok_or("the catalog has no header")?;
        if head.split('\t').collect::<Vec<_>>() != COLUMNS {
            return Err(format!("the catalog's header is not {:?}: {:?}", COLUMNS, head));
        }
        let mut entries = Vec::new();
        let mut seen = BTreeMap::new();
        for (n, line) in lines {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() != COLUMNS.len() {
                return Err(format!("catalog line {}: {} columns, not {}", n + 1, f.len(), COLUMNS.len()));
            }
            if f[0].is_empty() {
                return Err(format!("catalog line {}: no id", n + 1));
            }
            if let Some(first) = seen.insert(f[0].to_string(), n + 1) {
                return Err(format!("catalog line {}: the id {} is on line {} too", n + 1, f[0], first));
            }
            entries.push(Entry { id: f[0].into(), kind: f[1].into(), keys: list(f[2]), source: f[3].into(), variants: list(f[4]), status: f[5].into(), note: f[6].into() });
        }
        Ok(Catalog { entries })
    }

    /// The part's bytes: the table as text (header and rows, no comments).
    pub fn pack(&self) -> Vec<u8> {
        let mut o = COLUMNS.join("\t") + "\n";
        for e in &self.entries {
            let row = [e.id.clone(), e.kind.clone(), e.keys.join(";"), e.source.clone(), e.variants.join(";"), e.status.clone(), e.note.clone()];
            o += &row.join("\t");
            o += "\n";
        }
        o.into_bytes()
    }

    pub fn unpack(d: &[u8]) -> Result<Catalog, String> {
        Catalog::parse(std::str::from_utf8(d).map_err(|_| "the catalog part is not UTF-8 text")?)
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// The number of entries of each kind.
    pub fn kinds(&self) -> BTreeMap<&str, usize> {
        let mut k = BTreeMap::new();
        for e in &self.entries {
            *k.entry(e.kind.as_str()).or_insert(0) += 1;
        }
        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "# made by build.py\nid\tkind\tkeys\tsource\tvariants\tstatus\tnote\n\
        p_a\tlabel\tobj0_8x8_00_11@labels.x;obj0_8x8_00_11\tpack2d\tlabels.x\tredrawn\t\n\
        map.A00\tmodel\tBMD0:Model/Area/A00/A00_00.nsbmd:bg_room\tps2:f1940d2707\t\tswap\trooms R00#0\n\
        ui.case.jack\tpic2d\t\tds\t\toriginal\t8е.1 #19\n";

    #[test]
    fn the_table_reads_and_comes_back_through_the_part() {
        let c = Catalog::parse(T).unwrap();
        assert_eq!(c.entries.len(), 3);
        let a = c.get("p_a").unwrap();
        assert_eq!((a.keys.len(), a.variants.as_slice()), (2, &["labels.x".to_string()][..]));
        assert!(c.get("ui.case.jack").unwrap().keys.is_empty());
        assert_eq!(c.kinds().get("model"), Some(&1));
        assert_eq!(Catalog::unpack(&c.pack()).unwrap(), c);
    }

    #[test]
    fn a_damaged_part_is_refused() {
        assert!(Catalog::unpack(&[0xFF, 0xFE]).is_err());
        assert!(Catalog::parse("").is_err());
        assert!(Catalog::parse("id\tkind\n").is_err(), "a wrong header");
        let short = T.replace("\tswap\trooms R00#0", "\tswap");
        assert!(Catalog::parse(&short).is_err(), "a row missing a column");
        let twice = format!("{}p_a\tpic2d\t\tds\t\toriginal\t\n", T);
        assert!(Catalog::parse(&twice).unwrap_err().contains("p_a"));
    }
}
