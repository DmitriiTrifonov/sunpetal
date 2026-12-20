//! `GIM0100` motions (У1.9): skeletal animation keys per joint. Layout from the game's debug types
//! (`GIM_HEADER`, `GIM_PHEADER`, per-joint key lists). Offsets inside a motion are from its start.
//! Interpolation and playback are a consumer's job; this only reads what is stored.

pub const MAGIC: &[u8; 8] = b"GIM0100\0";

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub frame: u16,
    pub flag: i16,
    /// Absent in a rotation-only joint (flag 1): there the key is 0x10 bytes, not 0x20.
    pub pos: Option<[f32; 3]>,
    /// Radians, applied as `Ry·Rz·Rx` after the translation.
    pub rot: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub flag: i32,
    pub child: u8,
    pub next: u8,
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    pub bone_type: u16,
    /// `STPTable`: for every standard joint, the motion's joint that drives it.
    pub stp_table: Vec<u8>,
    pub flags: u16,
    /// Last frame (`AnimRange`).
    pub range: u32,
    /// `None`: no data for this joint (offset 0).
    pub joints: Vec<Option<Joint>>,
}

fn rd<const N: usize>(d: &[u8], at: usize) -> Result<[u8; N], String> {
    d.get(at..at + N).map(|b| b.try_into().unwrap()).ok_or_else(|| format!("read past the end at {at:#x}"))
}

fn u16_at(d: &[u8], at: usize) -> Result<u16, String> {
    rd(d, at).map(u16::from_le_bytes)
}

fn u32_at(d: &[u8], at: usize) -> Result<u32, String> {
    rd(d, at).map(u32::from_le_bytes)
}

fn f32_at(d: &[u8], at: usize) -> Result<f32, String> {
    u32_at(d, at).map(f32::from_bits)
}

/// Reads a motion from a slice that starts at the `GIM0100` magic.
pub fn parse(d: &[u8]) -> Result<Motion, String> {
    if d.get(..8) != Some(MAGIC) {
        return Err("not a GIM0100 motion".into());
    }
    let bone_type = u16_at(d, 8)?;
    let n_std = u16_at(d, 10)? as usize;
    let ph = u32_at(d, 12)? as usize;
    let stp_table = d.get(0x10..0x10 + n_std).ok_or("STPTable past the end")?.to_vec();
    let nj = u16_at(d, ph)? as usize;
    let flags = u16_at(d, ph + 2)?;
    let range = u32_at(d, ph + 4)?;
    let mut joints = Vec::with_capacity(nj);
    for j in 0..nj {
        let o = u32_at(d, ph + 0x10 + 4 * j)? as usize;
        if o == 0 {
            joints.push(None);
            continue;
        }
        let flag = i32::from_le_bytes(rd(d, o)?);
        let (child, next) = (d[o + 4], d[o + 5]);
        let nk = u16_at(d, o + 6)? as usize;
        let rot_only = flag == 1;
        let size = if rot_only { 0x10 } else { 0x20 };
        let mut keys = Vec::with_capacity(nk);
        for k in 0..nk {
            let q = o + 0x10 + k * size;
            let f3 = |at: usize| Ok::<_, String>([f32_at(d, at)?, f32_at(d, at + 4)?, f32_at(d, at + 8)?]);
            let (pos, rot) = if rot_only { (None, f3(q + 4)?) } else { (Some(f3(q + 8)?), f3(q + 0x14)?) };
            keys.push(Key { frame: u16_at(d, q)?, flag: i16::from_le_bytes(rd(d, q + 2)?), pos, rot });
        }
        joints.push(Some(Joint { flag, child, next, keys }));
    }
    Ok(Motion { bone_type, stp_table, flags, range, joints })
}

/// A `MotionPack` record: `u32 count`, then `count × {motion id, offset of the GIM, 0}`.
pub fn pack_items(pk: &[u8]) -> Result<Vec<(u32, usize)>, String> {
    let n = u32_at(pk, 0)? as usize;
    (0..n).map(|i| Ok((u32_at(pk, 4 + 12 * i)?, u32_at(pk, 8 + 12 * i)? as usize))).collect()
}

/// Encodes a `Motion` back into the `GIM0100` binary format (readable by [`parse`]).
pub fn encode(m: &Motion) -> Vec<u8> {
    let n_std = m.stp_table.len();
    let ph = (0x10 + n_std + 15) & !15;
    let nj = m.joints.len();
    let mut out = vec![0u8; ph + 0x10 + 4 * nj];
    out[..8].copy_from_slice(MAGIC);
    out[8..10].copy_from_slice(&m.bone_type.to_le_bytes());
    out[10..12].copy_from_slice(&(n_std as u16).to_le_bytes());
    out[12..16].copy_from_slice(&(ph as u32).to_le_bytes());
    out[0x10..0x10 + n_std].copy_from_slice(&m.stp_table);
    out[ph..ph + 2].copy_from_slice(&(nj as u16).to_le_bytes());
    out[ph + 2..ph + 4].copy_from_slice(&m.flags.to_le_bytes());
    out[ph + 4..ph + 8].copy_from_slice(&m.range.to_le_bytes());
    for (j, slot) in m.joints.iter().enumerate() {
        let Some(jt) = slot else { continue };
        while !out.len().is_multiple_of(16) {
            out.push(0);
        }
        let o = out.len();
        out[ph + 0x10 + 4 * j..ph + 0x10 + 4 * j + 4].copy_from_slice(&(o as u32).to_le_bytes());
        let mut hdr = [0u8; 16];
        hdr[0..4].copy_from_slice(&jt.flag.to_le_bytes());
        hdr[4] = jt.child;
        hdr[5] = jt.next;
        hdr[6..8].copy_from_slice(&(jt.keys.len() as u16).to_le_bytes());
        out.extend_from_slice(&hdr);
        let rot_only = jt.flag == 1;
        for k in &jt.keys {
            if rot_only {
                let mut b = [0u8; 0x10];
                b[0..2].copy_from_slice(&k.frame.to_le_bytes());
                b[2..4].copy_from_slice(&k.flag.to_le_bytes());
                for a in 0..3 {
                    b[4 + 4 * a..8 + 4 * a].copy_from_slice(&k.rot[a].to_le_bytes());
                }
                out.extend_from_slice(&b);
            } else {
                let mut b = [0u8; 0x20];
                b[0..2].copy_from_slice(&k.frame.to_le_bytes());
                b[2..4].copy_from_slice(&k.flag.to_le_bytes());
                let pos = k.pos.unwrap_or([0.0; 3]);
                for a in 0..3 {
                    b[8 + 4 * a..12 + 4 * a].copy_from_slice(&pos[a].to_le_bytes());
                    b[0x14 + 4 * a..0x18 + 4 * a].copy_from_slice(&k.rot[a].to_le_bytes());
                }
                out.extend_from_slice(&b);
            }
        }
    }
    out
}

/// Magic for a character motion pack (`SPCM`, У5.5): maps DS motion codes (`M0102`) to PS2 `GIM0100` motions.
pub const CHAR_PACK_MAGIC: &[u8; 4] = b"SPCM";

/// One entry in a character motion pack (`SPCM`): the DS clip length and the paired PS2 `GIM0100` motion.
#[derive(Clone, Debug, PartialEq)]
pub struct CharMotion {
    pub ds_frames: u16,
    pub motion: Motion,
}

/// Encodes a map of `ds_code -> CharMotion` into the `SPCM` binary container.
pub fn encode_char_pack(entries: &std::collections::BTreeMap<String, CharMotion>) -> Vec<u8> {
    let mut out = CHAR_PACK_MAGIC.to_vec();
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (code, cm) in entries {
        let cb = code.as_bytes();
        out.extend_from_slice(&(cb.len() as u16).to_le_bytes());
        out.extend_from_slice(cb);
        out.extend_from_slice(&cm.ds_frames.to_le_bytes());
        let gim = encode(&cm.motion);
        out.extend_from_slice(&(gim.len() as u32).to_le_bytes());
        out.extend_from_slice(&gim);
    }
    out
}

/// Decodes a `SPCM` character motion pack into `ds_code -> CharMotion`.
pub fn decode_char_pack(d: &[u8]) -> Result<std::collections::HashMap<String, CharMotion>, String> {
    if d.get(..4) != Some(CHAR_PACK_MAGIC) {
        return Err("not an SPCM character motion pack".into());
    }
    let count = u32_at(d, 4)? as usize;
    let mut at = 8usize;
    let mut out = std::collections::HashMap::with_capacity(count);
    for _ in 0..count {
        let clen = u16_at(d, at)? as usize;
        at += 2;
        let code = std::str::from_utf8(d.get(at..at + clen).ok_or("SPCM code cut short")?).map_err(|_| "SPCM code not utf8")?.to_string();
        at += clen;
        let ds_frames = u16_at(d, at)?;
        at += 2;
        let glen = u32_at(d, at)? as usize;
        at += 4;
        let gim = d.get(at..at + glen).ok_or("SPCM GIM payload cut short")?;
        at += glen;
        let motion = parse(gim)?;
        out.insert(code, CharMotion { ds_frames, motion });
    }
    if at != d.len() {
        return Err("SPCM pack has trailing bytes".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_only_joint_has_short_keys() {
        let mut d = vec![0u8; 0x100];
        d[..8].copy_from_slice(MAGIC);
        d[8..10].copy_from_slice(&1u16.to_le_bytes());
        d[10..12].copy_from_slice(&1u16.to_le_bytes());
        d[12..16].copy_from_slice(&0x20u32.to_le_bytes());
        d[0x10] = 0;
        d[0x20..0x22].copy_from_slice(&2u16.to_le_bytes());
        d[0x24..0x28].copy_from_slice(&9u32.to_le_bytes());
        d[0x30..0x34].copy_from_slice(&0x40u32.to_le_bytes());
        d[0x38..0x3C].copy_from_slice(&0u32.to_le_bytes());
        d[0x40..0x44].copy_from_slice(&1i32.to_le_bytes());
        d[0x46..0x48].copy_from_slice(&2u16.to_le_bytes());
        d[0x50..0x52].copy_from_slice(&0u16.to_le_bytes());
        d[0x54..0x58].copy_from_slice(&1.5f32.to_le_bytes());
        d[0x60..0x62].copy_from_slice(&3u16.to_le_bytes());
        d[0x64..0x68].copy_from_slice(&2.5f32.to_le_bytes());
        let m = parse(&d).unwrap();
        assert_eq!((m.range, m.joints.len()), (9, 2));
        assert!(m.joints[1].is_none());
        let j = m.joints[0].as_ref().unwrap();
        assert_eq!(j.keys.len(), 2);
        assert_eq!((j.keys[0].pos, j.keys[0].rot[0], j.keys[1].frame, j.keys[1].rot[0]), (None, 1.5, 3, 2.5));
    }

    #[test]
    fn encode_and_char_pack_round_trip() {
        let m = Motion {
            bone_type: 1,
            stp_table: vec![0, 1, 0xFF],
            flags: 0x10,
            range: 60,
            joints: vec![
                Some(Joint {
                    flag: 0,
                    child: 1,
                    next: 255,
                    keys: vec![
                        Key { frame: 0, flag: 0, pos: Some([0.0, 8.5, 0.0]), rot: [0.1, 0.2, 0.3] },
                        Key { frame: 30, flag: 0, pos: Some([0.0, 9.0, 0.0]), rot: [-0.1, 0.0, 0.2] },
                    ],
                }),
                Some(Joint { flag: 1, child: 255, next: 255, keys: vec![Key { frame: 0, flag: 0, pos: None, rot: [0.5, -0.5, 0.25] }] }),
                None,
            ],
        };
        let bytes = encode(&m);
        assert_eq!(parse(&bytes).unwrap(), m);

        let mut map = std::collections::BTreeMap::new();
        map.insert("M0102".to_string(), CharMotion { ds_frames: 30, motion: m.clone() });
        let packed = encode_char_pack(&map);
        let unpacked = decode_char_pack(&packed).unwrap();
        assert_eq!(unpacked.len(), 1);
        assert_eq!(unpacked["M0102"], CharMotion { ds_frames: 30, motion: m });
    }
}
