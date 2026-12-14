//! PS2 `PCM0–2.BIN` streaming BGM/voice tracks (У7.4, `docs/ULTIMATE-IMPORT.md`).
//!
//! Each `PCM*.BIN` is an `LF` archive of raw stereo 16-bit LE PCM at 48 000 Hz stored in
//! SPU2 AutoDMA (ADMA) blocks: 1024 bytes = 512 bytes left channel (256 samples) followed by
//! 512 bytes right channel (256 samples). Only the 2048-byte LF header sector is read to index
//! all tracks directly by LBA on the ISO without loading the multi-gigabyte files into RAM.
use std::io::{Read, Seek};

use crate::ps2::iso::{Iso, SECTOR};
use crate::ps2::lf::ALIGN;

pub const SAMPLE_RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
/// Half-block size in bytes for SPU2 ADMA interleave (512 B L + 512 B R = 1024 B).
pub const ADMA_HALF_BLOCK: usize = 512;
pub const ADMA_BLOCK: usize = ADMA_HALF_BLOCK * 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    pub index: usize,
    pub file_offset: u64,
    pub lba: u32,
    pub size: u32,
    pub id: u32,
}

impl Track {
    /// Duration in seconds at 48 000 Hz stereo 16-bit PCM.
    pub fn seconds(&self) -> f64 {
        self.size as f64 / (SAMPLE_RATE as f64 * 2.0 * CHANNELS as f64)
    }
}

/// Parses the 2048-byte LF header sector of a `PCM*.BIN` file without loading the track bodies.
pub fn parse_header(file_lba: u32, file_size: u64, sector0: &[u8]) -> Result<Vec<Track>, String> {
    if sector0.len() < ALIGN || &sector0[..2] != b"LF" {
        return Err("not an LF PCM header".into());
    }
    let count = u16::from_le_bytes([sector0[2], sector0[3]]) as usize;
    let mut off = ALIGN as u64;
    let mut tracks = Vec::with_capacity(count);
    for i in 0..count {
        let h = sector0.get(8 + 8 * i..16 + 8 * i).ok_or("PCM LF header truncated")?;
        let size = u32::from_le_bytes(h[..4].try_into().unwrap());
        let id = u32::from_le_bytes(h[4..8].try_into().unwrap());
        if off + size as u64 > file_size {
            return Err(format!("PCM track {i} runs past file end ({} > {file_size})", off + size as u64));
        }
        let lba = file_lba + (off / SECTOR) as u32;
        tracks.push(Track { index: i, file_offset: off, lba, size, id });
        off += (size as u64).div_ceil(ALIGN as u64) * ALIGN as u64;
    }
    if off != file_size {
        return Err(format!("PCM LF sum {off} != file_size {file_size}"));
    }
    Ok(tracks)
}

/// Reads the track table of `DATA/PCM0.BIN`..`PCM2.BIN` directly from an ISO image.
pub fn read_tracks<R: Read + Seek>(iso: &mut Iso<R>, path: &str) -> Result<Vec<Track>, String> {
    let entry = iso.find(path)?;
    let sector0 = iso.read(entry.lba, ALIGN as u32)?;
    parse_header(entry.lba, entry.size as u64, &sector0)
}

/// Deinterleaves SPU2 ADMA stereo blocks (512 B L + 512 B R) into standard interleaved `[L, R, ...]` i16 samples.
pub fn deinterleave_adma(raw: &[u8]) -> Vec<i16> {
    let blocks = raw.len() / ADMA_BLOCK;
    let mut out = Vec::with_capacity(blocks * ADMA_HALF_BLOCK);
    for blk in raw.chunks_exact(ADMA_BLOCK) {
        let (left, right) = blk.split_at(ADMA_HALF_BLOCK);
        for (l, r) in left.chunks_exact(2).zip(right.chunks_exact(2)) {
            out.push(i16::from_le_bytes([l[0], l[1]]));
            out.push(i16::from_le_bytes([r[0], r[1]]));
        }
    }
    out
}

/// Encodes interleaved stereo 16-bit PCM samples into a RIFF/WAVE file.
pub fn encode_wav_stereo(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes()); // block align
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
    fn adma_deinterleave_splits_512_byte_left_and_right_halves() {
        let mut blk = vec![0u8; ADMA_BLOCK];
        for i in 0..256usize {
            let l = (i as i16) + 1;
            let r = -((i as i16) + 1);
            blk[i * 2..i * 2 + 2].copy_from_slice(&l.to_le_bytes());
            blk[ADMA_HALF_BLOCK + i * 2..ADMA_HALF_BLOCK + i * 2 + 2].copy_from_slice(&r.to_le_bytes());
        }
        let samples = deinterleave_adma(&blk);
        assert_eq!(samples.len(), 512);
        assert_eq!(samples[0], 1);
        assert_eq!(samples[1], -1);
        assert_eq!(samples[510], 256);
        assert_eq!(samples[511], -256);
    }

    #[test]
    fn parse_header_computes_offsets_lbas_and_durations() {
        let mut s0 = vec![0u8; ALIGN];
        s0[..2].copy_from_slice(b"LF");
        s0[2..4].copy_from_slice(&2u16.to_le_bytes());
        s0[4..8].copy_from_slice(&1u32.to_le_bytes());
        // 1 second of 48kHz stereo 16-bit = 192000 bytes (aligned to 0x800 -> 192512)
        let sz0 = 192_512u32;
        let sz1 = 385_024u32;
        s0[8..12].copy_from_slice(&sz0.to_le_bytes());
        s0[12..16].copy_from_slice(&95u32.to_le_bytes());
        s0[16..20].copy_from_slice(&sz1.to_le_bytes());
        s0[20..24].copy_from_slice(&0u32.to_le_bytes());

        let total = ALIGN as u64 + sz0 as u64 + sz1 as u64;
        let tracks = parse_header(1000, total, &s0).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].lba, 1001);
        assert_eq!(tracks[1].lba, 1001 + sz0 / 2048);
        assert!((tracks[0].seconds() - sz0 as f64 / 192_000.0).abs() < 1e-9);
    }
}
