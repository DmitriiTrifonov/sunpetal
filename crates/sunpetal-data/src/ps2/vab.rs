//! PS2 VAB v7 (`pBAV`) sound banks (`GDB.BIN`, `WAT.BIN`; У7.3, `docs/ULTIMATE-IMPORT.md`).
//!
//! Each bank is stored in an `LF` archive as two consecutive records: the `pBAV` header + tables
//! (programs, tones, VAG size table) and the raw SPU ADPCM body (`VB`).
use crate::ps2::lf;

pub const SAMPLE_RATE: u32 = 44_100;
pub const MAX_PROGRAMS: usize = 128;
pub const TONES_PER_PROGRAM: usize = 16;

const FILTER_COEFF: [(i32, i32); 5] = [(0, 0), (60, 0), (115, -52), (98, -55), (122, -60)];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub version: u16,
    pub id: u16,
    pub bank_no: u32,
    pub total_size: u32,
    pub nprog: u16,
    pub ntone: u16,
    pub nvag: u16,
    pub master_vol: u8,
    pub master_pan: u8,
    pub attr: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub tones: u8,
    pub vol: u8,
    pub priority: u8,
    pub mode: u8,
    pub pan: u8,
    pub attr: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tone {
    /// Slot index `program * 16 + slot`.
    pub index: usize,
    pub priority: u8,
    pub mode: u8,
    pub vol: u8,
    pub pan: u8,
    pub center: u8,
    pub shift: u8,
    pub min_note: u8,
    pub max_note: u8,
    pub vib_width: u8,
    pub vib_time: u8,
    pub port_width: u8,
    pub port_time: u8,
    pub adsr1: u16,
    pub adsr2: u16,
    pub unk_12: u16,
    pub program: u16,
    /// 1-based VAG index (`0` = empty slot).
    pub vag: u16,
}

#[derive(Clone, Debug)]
pub struct Vab {
    pub header: Header,
    pub programs: Vec<Program>,
    pub tones: Vec<Tone>,
    /// Byte offset and byte length in `VB` for each VAG (0-indexed; VAG `i` is `vags[i - 1]`).
    pub vags: Vec<(usize, usize)>,
}

fn u16_le(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn u32_le(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

impl Vab {
    /// Parses a VAB v7 header record paired with its `VB` ADPCM body.
    pub fn parse(hdr: &[u8], vb: &[u8]) -> Result<Self, String> {
        if hdr.len() < 0x820 || &hdr[..4] != b"pBAV" {
            return Err("not a pBAV header".into());
        }
        let header = Header {
            version: u16_le(hdr, 0x04),
            id: u16_le(hdr, 0x06),
            bank_no: u32_le(hdr, 0x08),
            total_size: u32_le(hdr, 0x0C),
            nprog: u16_le(hdr, 0x12),
            ntone: u16_le(hdr, 0x14),
            nvag: u16_le(hdr, 0x16),
            master_vol: hdr[0x18],
            master_pan: hdr[0x19],
            attr: hdr[0x1A],
        };
        if header.version != 7 {
            return Err(format!("unsupported VAB version {}", header.version));
        }
        if header.total_size as usize != hdr.len() + vb.len() {
            return Err(format!("VAB total_size {} != header {} + vb {}", header.total_size, hdr.len(), vb.len()));
        }
        if header.nprog as usize > MAX_PROGRAMS {
            return Err(format!("VAB nprog {} > {MAX_PROGRAMS}", header.nprog));
        }

        let mut programs = Vec::with_capacity(header.nprog as usize);
        for i in 0..header.nprog as usize {
            let p = 0x20 + i * 0x10;
            programs.push(Program { tones: hdr[p], vol: hdr[p + 1], priority: hdr[p + 2], mode: hdr[p + 3], pan: hdr[p + 4], attr: hdr[p + 5] });
        }

        let tone_slots = header.nprog as usize * TONES_PER_PROGRAM;
        let tones_end = 0x820 + tone_slots * 0x20;
        let sizes_off = tones_end + 2; // 2 zero bytes before the VAG size table
        let sizes_end = sizes_off + header.nvag as usize * 2;
        if sizes_end > hdr.len() {
            return Err(format!("VAB header too short ({} < {sizes_end})", hdr.len()));
        }

        let mut tones = Vec::with_capacity(tone_slots);
        for idx in 0..tone_slots {
            let t = 0x820 + idx * 0x20;
            tones.push(Tone {
                index: idx,
                priority: hdr[t],
                mode: hdr[t + 1],
                vol: hdr[t + 2],
                pan: hdr[t + 3],
                center: hdr[t + 4],
                shift: hdr[t + 5],
                min_note: hdr[t + 6],
                max_note: hdr[t + 7],
                vib_width: hdr[t + 8],
                vib_time: hdr[t + 9],
                port_width: hdr[t + 10],
                port_time: hdr[t + 11],
                adsr1: u16_le(hdr, t + 0x0E),
                adsr2: u16_le(hdr, t + 0x10),
                unk_12: u16_le(hdr, t + 0x12),
                program: u16_le(hdr, t + 0x14),
                vag: u16_le(hdr, t + 0x16),
            });
        }

        let mut vags = Vec::with_capacity(header.nvag as usize);
        let mut cursor = 0usize;
        for i in 0..header.nvag as usize {
            let len = u16_le(hdr, sizes_off + i * 2) as usize * 8;
            vags.push((cursor, len));
            cursor += len;
        }
        if cursor != vb.len() {
            return Err(format!("VAB VAG size sum {cursor} != VB len {}", vb.len()));
        }

        Ok(Vab { header, programs, tones, vags })
    }

    /// Used tones (those with `vag != 0`).
    pub fn used_tones(&self) -> impl Iterator<Item = &Tone> {
        self.tones.iter().filter(|t| t.vag != 0)
    }

    /// Raw SPU ADPCM bytes for a 1-based VAG index.
    pub fn vag_bytes<'a>(&self, vb: &'a [u8], vag_1based: u16) -> Option<&'a [u8]> {
        let idx = vag_1based.checked_sub(1)? as usize;
        let &(off, len) = self.vags.get(idx)?;
        vb.get(off..off + len)
    }
}

/// Decodes raw PS1/PS2 SPU ADPCM blocks (16 bytes -> 28 signed 16-bit samples each).
pub fn decode_vag(data: &[u8]) -> Vec<i16> {
    decode_vag_loop(data).0
}

/// Decodes raw PS1/PS2 SPU ADPCM blocks and extracts the loop range `(start_sample, end_sample)`
/// from block flag bytes (`bit 0` = loop end, `bit 1` = loop repeat, `bit 2` = loop start).
pub fn decode_vag_loop(data: &[u8]) -> (Vec<i16>, Option<(usize, usize)>) {
    let blocks = data.len() / 16;
    let mut out = Vec::with_capacity(blocks * 28);
    let (mut p1, mut p2) = (0i32, 0i32);
    let mut loop_start: Option<usize> = None;
    let mut loop_end: Option<usize> = None;
    let mut loop_repeat = false;
    for (bi, blk) in data.chunks_exact(16).enumerate() {
        let shift = (blk[0] & 0x0F) as u32;
        let flt = (blk[0] >> 4) as usize;
        let flags = blk[1];
        if (flags & 0x04) != 0 && loop_start.is_none() {
            loop_start = Some(bi * 28);
        }
        let (c1, c2) = FILTER_COEFF[if flt < FILTER_COEFF.len() { flt } else { 0 }];
        for &byte in &blk[2..16] {
            for nib in [byte >> 4, byte & 0x0F] {
                let s = ((nib as i32) << 28) >> 28; // 4-bit sign extend
                let pred = (p1 * c1 + p2 * c2) >> 6;
                let sample = ((s << 12) >> shift).wrapping_add(pred).clamp(-32768, 32767);
                p2 = p1;
                p1 = sample;
                out.push(sample as i16);
            }
        }
        if (flags & 0x02) != 0 {
            loop_repeat = true;
        }
        if (flags & 0x01) != 0 && loop_end.is_none() {
            loop_end = Some((bi + 1) * 28);
        }
    }
    let range = if loop_repeat {
        let start = loop_start.unwrap_or(0);
        let end = loop_end.unwrap_or(out.len());
        (end > start && end <= out.len()).then_some((start, end))
    } else {
        None
    };
    (out, range)
}

/// Parses all `(Vab, header_record_idx, vb_record_idx)` banks from an `LF` archive (`GDB.BIN`, `WAT.BIN`).
pub fn parse_lf_banks(raw: &[u8]) -> Result<Vec<(Vab, usize, usize)>, String> {
    let arch = lf::parse(raw)?;
    let mut banks = Vec::new();
    let mut i = 0;
    while i + 1 < arch.records.len() {
        let hdr = arch.data(raw, i).ok_or("missing VAB header record")?;
        if hdr.len() >= 4 && &hdr[..4] == b"pBAV" {
            let vb = arch.data(raw, i + 1).ok_or("missing VAB body record")?;
            banks.push((Vab::parse(hdr, vb)?, i, i + 1));
            i += 2;
        } else {
            i += 1;
        }
    }
    Ok(banks)
}

/// Encodes mono 16-bit PCM samples into a standard 44-byte-header RIFF/WAVE file.
pub fn encode_wav_mono(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_vag_silence_and_impulse() {
        // 16 zero bytes -> 28 zero samples
        let z = decode_vag(&[0u8; 16]);
        assert_eq!(z.len(), 28);
        assert!(z.iter().all(|&s| s == 0));

        // Filter 0, shift 12, high nibble = 1, low nibble = 0xF (-1)
        let mut blk = [0u8; 16];
        blk[0] = 12; // filter 0, shift 12
        blk[2] = 0x1F; // hi=1, lo=-1
        let s = decode_vag(&blk);
        assert_eq!(s.len(), 28);
        assert_eq!(s[0], 1);
        assert_eq!(s[1], -1);
    }

    #[test]
    fn parse_synthetic_vab_and_wav_round_trip() {
        let vb = vec![0u8; 32]; // 2 ADPCM blocks
        let mut hdr = vec![0u8; 0x820 + 16 * 0x20 + 2 + 2];
        hdr[..4].copy_from_slice(b"pBAV");
        hdr[0x04..0x06].copy_from_slice(&7u16.to_le_bytes());
        let total = (hdr.len() + vb.len()) as u32;
        hdr[0x0C..0x10].copy_from_slice(&total.to_le_bytes());
        hdr[0x12..0x14].copy_from_slice(&1u16.to_le_bytes()); // nprog = 1
        hdr[0x14..0x16].copy_from_slice(&1u16.to_le_bytes()); // ntone = 1
        hdr[0x16..0x18].copy_from_slice(&1u16.to_le_bytes()); // nvag = 1
                                                              // Tone 0 uses VAG 1
        hdr[0x820 + 0x16..0x820 + 0x18].copy_from_slice(&1u16.to_le_bytes());
        // VAG size table: 32 / 8 = 4
        let sz_off = 0x820 + 16 * 0x20 + 2;
        hdr[sz_off..sz_off + 2].copy_from_slice(&4u16.to_le_bytes());

        let vab = Vab::parse(&hdr, &vb).unwrap();
        assert_eq!(vab.used_tones().count(), 1);
        let vag = vab.vag_bytes(&vb, 1).unwrap();
        assert_eq!(vag.len(), 32);
        let pcm = decode_vag(vag);
        assert_eq!(pcm.len(), 56);
        let wav = encode_wav_mono(&pcm, SAMPLE_RATE);
        assert_eq!(wav.len(), 44 + 56 * 2);
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
    }
}
