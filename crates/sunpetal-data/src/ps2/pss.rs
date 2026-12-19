//! PS2 `MOVIE.BIN` (MPEG-2 Program Stream / PSS) demuxer (У8.1, `docs/ULTIMATE-IMPORT.md`).
//!
//! `DATA/NAKA/MOVIE/MOVIE.BIN` is an `LF` archive of PSS streams aligned to 0x800.
//! Each PSS stream contains:
//! - MPEG-2 elementary video in PES stream `0xE0`
//! - Uncompressed PCM audio in private stream 1 (`0xBD`) with sub-stream header `FF A0 00 NN`
//!   (`NN` = track index), `SShd` parameter chunk (`codec=1` PCM s16le, 48 kHz, 2 ch, interleave
//!   0x200 bytes/channel), and `SSbd` data chunk followed by raw continuation packets.
use std::collections::BTreeMap;
use std::io::{Read, Seek};

use crate::ps2::iso::{Iso, SECTOR};
use crate::ps2::lf::ALIGN;

pub const MOVIE_PATH: &str = "DATA/NAKA/MOVIE/MOVIE.BIN";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieEntry {
    pub index: usize,
    pub file_offset: u64,
    pub lba: u32,
    pub size: u32,
    pub id: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioHeader {
    pub codec: u32,
    pub sample_rate: u32,
    pub channels: u32,
    pub interleave: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoSeqHeader {
    pub width: u16,
    pub height: u16,
    pub aspect_code: u8,
    pub fps_code: u8,
}

impl VideoSeqHeader {
    /// Standard MPEG-2 frame rate table (ISO/IEC 13818-2 Table 6-4).
    pub fn fps(&self) -> Option<f64> {
        match self.fps_code {
            1 => Some(24_000.0 / 1001.0),
            2 => Some(24.0),
            3 => Some(25.0),
            4 => Some(30_000.0 / 1001.0),
            5 => Some(30.0),
            6 => Some(50.0),
            7 => Some(60_000.0 / 1001.0),
            8 => Some(60.0),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioStats {
    pub header: Option<AudioHeader>,
    pub declared_len: Option<u32>,
    pub raw_bytes: u64,
}

impl AudioStats {
    /// Duration in seconds for 16-bit PCM (`codec == 1`), truncating to whole interleave blocks.
    pub fn duration_seconds(&self) -> Option<f64> {
        let h = self.header?;
        if h.codec != 1 || h.sample_rate == 0 || h.channels == 0 || h.interleave == 0 {
            return None;
        }
        let block = h.channels as u64 * h.interleave as u64;
        let usable = (self.raw_bytes / block) * block;
        let frames = usable / (h.channels as u64 * 2);
        Some(frames as f64 / h.sample_rate as f64)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioTrack {
    pub header: Option<AudioHeader>,
    pub declared_len: Option<u32>,
    pub raw: Vec<u8>,
}

impl AudioTrack {
    pub fn duration_seconds(&self) -> Option<f64> {
        AudioStats { header: self.header, declared_len: self.declared_len, raw_bytes: self.raw.len() as u64 }.duration_seconds()
    }

    /// Deinterleaves `SSbd` PCM blocks into standard interleaved `[L, R, ...]` i16 samples.
    pub fn deinterleave(&self) -> Result<Vec<i16>, String> {
        let h = self.header.ok_or("missing SShd header")?;
        if h.codec != 1 {
            return Err(format!("unsupported PSS audio codec {}", h.codec));
        }
        deinterleave(&self.raw, h.channels, h.interleave)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovieStats {
    pub video_bytes: u64,
    pub video_frames: u64,
    pub video_header: Option<VideoSeqHeader>,
    pub audio: BTreeMap<u8, AudioStats>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemuxedMovie {
    pub video: Vec<u8>,
    pub audio: BTreeMap<u8, AudioTrack>,
}

pub enum AudioEvent<'a> {
    Header(AudioHeader),
    BodyStart(u32),
    Data(&'a [u8]),
}

/// Parses the 2048-byte LF header sector of `MOVIE.BIN` without loading the 612 MB archive.
pub fn parse_header(file_lba: u32, file_size: u64, sector0: &[u8]) -> Result<Vec<MovieEntry>, String> {
    if sector0.len() < ALIGN || &sector0[..2] != b"LF" {
        return Err("not an LF MOVIE.BIN header".into());
    }
    let count = u16::from_le_bytes([sector0[2], sector0[3]]) as usize;
    let mut off = ALIGN as u64;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let h = sector0.get(8 + 8 * i..16 + 8 * i).ok_or("MOVIE.BIN LF header truncated")?;
        let size = u32::from_le_bytes(h[..4].try_into().unwrap());
        let id = u32::from_le_bytes(h[4..8].try_into().unwrap());
        if off + size as u64 > file_size {
            return Err(format!("movie {i} runs past file end ({} > {file_size})", off + size as u64));
        }
        let lba = file_lba + (off / SECTOR) as u32;
        out.push(MovieEntry { index: i, file_offset: off, lba, size, id });
        off += (size as u64).div_ceil(ALIGN as u64) * ALIGN as u64;
    }
    if off != file_size {
        return Err(format!("MOVIE.BIN LF sum {off} != file_size {file_size}"));
    }
    Ok(out)
}

/// Reads the movie table of `DATA/NAKA/MOVIE/MOVIE.BIN` directly from an ISO image.
pub fn read_movies<R: Read + Seek>(iso: &mut Iso<R>) -> Result<Vec<MovieEntry>, String> {
    let entry = iso.find(MOVIE_PATH)?;
    let sector0 = iso.read(entry.lba, ALIGN as u32)?;
    parse_header(entry.lba, entry.size as u64, &sector0)
}

/// Streams a PSS buffer through `on_video` (elementary MPEG-2 chunks) and `on_audio` (track events).
pub fn demux_with<FV, FA>(data: &[u8], mut on_video: FV, mut on_audio: FA) -> Result<(), String>
where
    FV: FnMut(&[u8]),
    FA: FnMut(u8, AudioEvent<'_>),
{
    let n = data.len();
    let mut p = 0usize;
    while p + 4 <= n {
        if data[p] != 0 || data[p + 1] != 0 || data[p + 2] != 1 {
            let Some(rel) = find_start_code(&data[p + 1..]) else {
                break;
            };
            p += 1 + rel;
            continue;
        }
        let sid = data[p + 3];
        if sid == 0xBA {
            // MPEG-2 pack header: 14 bytes + pack_stuffing_length (low 3 bits of byte 13)
            if p + 14 > n {
                break;
            }
            let stuff = (data[p + 13] & 7) as usize;
            p += 14 + stuff;
        } else if sid == 0xB9 {
            // MPEG program end code
            break;
        } else if sid >= 0xBB {
            if p + 6 > n {
                break;
            }
            let len = u16::from_be_bytes([data[p + 4], data[p + 5]]) as usize;
            let body_start = p + 6;
            let body_end = (body_start + len).min(n);
            let body = &data[body_start..body_end];
            if (sid == 0xE0 || sid == 0xBD) && body.len() > 3 {
                let hdr_len = body[2] as usize;
                if let Some(payload) = body.get(3 + hdr_len..) {
                    if sid == 0xE0 {
                        if !payload.is_empty() {
                            on_video(payload);
                        }
                    } else if payload.len() >= 4 && payload[0] == 0xFF && payload[1] == 0xA0 {
                        let track = payload[3];
                        let mut b = &payload[4..];
                        while b.len() >= 8 && (&b[..4] == b"SShd" || &b[..4] == b"SSbd") {
                            let clen = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
                            if &b[..4] == b"SShd" {
                                if b.len() < 8 + clen || clen < 16 {
                                    return Err(format!("truncated SShd chunk (len={clen}, avail={})", b.len()));
                                }
                                let codec = u32::from_le_bytes(b[8..12].try_into().unwrap());
                                let sample_rate = u32::from_le_bytes(b[12..16].try_into().unwrap());
                                let channels = u32::from_le_bytes(b[16..20].try_into().unwrap());
                                let interleave = u32::from_le_bytes(b[20..24].try_into().unwrap());
                                on_audio(track, AudioEvent::Header(AudioHeader { codec, sample_rate, channels, interleave }));
                                b = &b[8 + clen..];
                            } else {
                                on_audio(track, AudioEvent::BodyStart(clen as u32));
                                if b.len() > 8 {
                                    on_audio(track, AudioEvent::Data(&b[8..]));
                                }
                                b = &[];
                            }
                        }
                        if !b.is_empty() {
                            on_audio(track, AudioEvent::Data(b));
                        }
                    }
                }
            }
            p = body_start + len;
        } else {
            p += 4;
        }
    }
    Ok(())
}

/// Demuxes a PSS stream into elementary MPEG-2 video and raw per-track audio buffers.
pub fn demux(data: &[u8]) -> Result<DemuxedMovie, String> {
    let mut video = Vec::new();
    let mut audio: BTreeMap<u8, AudioTrack> = BTreeMap::new();
    demux_with(
        data,
        |chunk| video.extend_from_slice(chunk),
        |track, ev| {
            let entry = audio.entry(track).or_insert_with(|| AudioTrack { header: None, declared_len: None, raw: Vec::new() });
            match ev {
                AudioEvent::Header(h) => entry.header = Some(h),
                AudioEvent::BodyStart(len) => entry.declared_len = Some(len),
                AudioEvent::Data(b) => entry.raw.extend_from_slice(b),
            }
        },
    )?;
    Ok(DemuxedMovie { video, audio })
}

/// Scans a PSS stream without copying video/audio payloads: counts MPEG-2 picture frames
/// (`00 00 01 00`), parses the first sequence header (`00 00 01 B3`), and tallies audio tracks.
pub fn inspect(data: &[u8]) -> Result<MovieStats, String> {
    let mut video_bytes = 0u64;
    let mut video_frames = 0u64;
    let mut video_header: Option<VideoSeqHeader> = None;
    let mut audio: BTreeMap<u8, AudioStats> = BTreeMap::new();

    // Shift register across PES packet boundaries for 4-byte MPEG-2 start codes + 4-byte seq header body.
    let mut shift = 0xFFFF_FFFFu32;
    let mut seq_buf = [0u8; 4];
    let mut seq_need = 0usize;

    demux_with(
        data,
        |chunk| {
            video_bytes += chunk.len() as u64;
            for &byte in chunk {
                if seq_need > 0 {
                    seq_buf[4 - seq_need] = byte;
                    seq_need -= 1;
                    if seq_need == 0 && video_header.is_none() {
                        let w = ((seq_buf[0] as u16) << 4) | ((seq_buf[1] as u16) >> 4);
                        let h = (((seq_buf[1] & 0x0F) as u16) << 8) | (seq_buf[2] as u16);
                        let aspect_code = seq_buf[3] >> 4;
                        let fps_code = seq_buf[3] & 0x0F;
                        video_header = Some(VideoSeqHeader { width: w, height: h, aspect_code, fps_code });
                    }
                }
                shift = (shift << 8) | (byte as u32);
                if shift == 0x0000_0100 {
                    video_frames += 1;
                } else if shift == 0x0000_01B3 && video_header.is_none() {
                    seq_need = 4;
                }
            }
        },
        |track, ev| {
            let entry = audio.entry(track).or_insert_with(|| AudioStats { header: None, declared_len: None, raw_bytes: 0 });
            match ev {
                AudioEvent::Header(h) => entry.header = Some(h),
                AudioEvent::BodyStart(len) => entry.declared_len = Some(len),
                AudioEvent::Data(b) => entry.raw_bytes += b.len() as u64,
            }
        },
    )?;

    Ok(MovieStats { video_bytes, video_frames, video_header, audio })
}

/// Deinterleaves `channels` blocks of `interleave` bytes (16-bit LE PCM) into standard interleaved samples.
pub fn deinterleave(raw: &[u8], channels: u32, interleave: u32) -> Result<Vec<i16>, String> {
    if channels == 0 || interleave == 0 || !interleave.is_multiple_of(2) {
        return Err(format!("invalid PCM interleave params: channels={channels}, interleave={interleave}"));
    }
    let ch = channels as usize;
    let inter = interleave as usize;
    if ch == 1 {
        let mut out = Vec::with_capacity(raw.len() / 2);
        for s in raw.chunks_exact(2) {
            out.push(i16::from_le_bytes([s[0], s[1]]));
        }
        return Ok(out);
    }
    let frame = ch * inter;
    let samples_per_ch = inter / 2;
    let blocks = raw.len() / frame;
    let mut out = Vec::with_capacity(blocks * samples_per_ch * ch);
    for blk in raw.chunks_exact(frame) {
        for s in 0..samples_per_ch {
            for c in 0..ch {
                let off = c * inter + s * 2;
                out.push(i16::from_le_bytes([blk[off], blk[off + 1]]));
            }
        }
    }
    Ok(out)
}

fn find_start_code(b: &[u8]) -> Option<usize> {
    let mut i = 0;
    while i + 3 <= b.len() {
        if b[i] == 0 && b[i + 1] == 0 && b[i + 2] == 1 {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack_header(stuff: u8) -> Vec<u8> {
        let mut v = vec![0x00, 0x00, 0x01, 0xBA];
        v.extend_from_slice(&[0x44, 0, 0, 0, 0, 0, 0, 0, 0, 0xF8 | (stuff & 7)]);
        v.extend(std::iter::repeat_n(0xFF, (stuff & 7) as usize));
        v
    }

    fn pes_packet(sid: u8, payload: &[u8]) -> Vec<u8> {
        let body_len = 3 + payload.len();
        let mut v = vec![0x00, 0x00, 0x01, sid];
        v.extend_from_slice(&(body_len as u16).to_be_bytes());
        v.extend_from_slice(&[0x80, 0x00, 0x00]); // flags + hdr_data_len=0
        v.extend_from_slice(payload);
        v
    }

    fn sshd_chunk(rate: u32, ch: u32, inter: u32) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(b"SShd");
        v.extend_from_slice(&24u32.to_le_bytes());
        v.extend_from_slice(&1u32.to_le_bytes()); // codec = PCM s16le
        v.extend_from_slice(&rate.to_le_bytes());
        v.extend_from_slice(&ch.to_le_bytes());
        v.extend_from_slice(&inter.to_le_bytes());
        v.extend_from_slice(&[0u8; 8]); // padding to 24 bytes
        v
    }

    #[test]
    fn parse_header_checks_lf_alignment_and_lba() {
        let mut s0 = vec![0u8; ALIGN];
        s0[..2].copy_from_slice(b"LF");
        s0[2..4].copy_from_slice(&2u16.to_le_bytes());
        s0[4..8].copy_from_slice(&1u32.to_le_bytes());
        let sz0 = 4000u32; // aligns to 4096
        let sz1 = 2048u32;
        s0[8..12].copy_from_slice(&sz0.to_le_bytes());
        s0[12..16].copy_from_slice(&0x222FAu32.to_le_bytes());
        s0[16..20].copy_from_slice(&sz1.to_le_bytes());
        s0[20..24].copy_from_slice(&0u32.to_le_bytes());
        let total = 2048 + 4096 + 2048;
        let movies = parse_header(500, total, &s0).unwrap();
        assert_eq!(movies.len(), 2);
        assert_eq!(movies[0].lba, 501);
        assert_eq!(movies[0].size, 4000);
        assert_eq!(movies[1].lba, 503);
        assert_eq!(movies[1].size, 2048);
    }

    #[test]
    fn demux_and_inspect_split_video_start_codes_and_audio_tracks() {
        // Sequence header: 720x480, aspect=2 (4:3), fps_code=4 (29.97)
        // 720 = 0x2D0, 480 = 0x1E0 -> bytes: 0x2D, 0x01, 0xE0, 0x24
        let v_part1 = [0x00, 0x00, 0x01, 0xB3, 0x2D, 0x01, 0xE0, 0x24, 0x00, 0x00];
        // Split picture start code 00 00 | 01 00 across two PES packets, plus a second frame
        let v_part2 = [0x01, 0x00, 0xAA, 0xBB, 0x00, 0x00, 0x01, 0x00, 0xCC];

        // Audio track 0: 4 bytes interleave (2 samples/ch), 2 ch -> 8-byte block
        let mut a0_pkt1 = vec![0xFF, 0xA0, 0x00, 0x00];
        a0_pkt1.extend_from_slice(&sshd_chunk(48_000, 2, 4));
        a0_pkt1.extend_from_slice(b"SSbd");
        a0_pkt1.extend_from_slice(&8u32.to_le_bytes());
        // L samples: [10, 20]
        a0_pkt1.extend_from_slice(&10i16.to_le_bytes());
        a0_pkt1.extend_from_slice(&20i16.to_le_bytes());

        // Continuation packet for track 0: R samples: [-10, -20]
        let mut a0_pkt2 = vec![0xFF, 0xA0, 0x00, 0x00];
        a0_pkt2.extend_from_slice(&(-10i16).to_le_bytes());
        a0_pkt2.extend_from_slice(&(-20i16).to_le_bytes());

        let mut pss = Vec::new();
        pss.extend_from_slice(&pack_header(2));
        pss.extend_from_slice(&pes_packet(0xE0, &v_part1));
        pss.extend_from_slice(&pes_packet(0xBD, &a0_pkt1));
        pss.extend_from_slice(&pack_header(0));
        pss.extend_from_slice(&pes_packet(0xE0, &v_part2));
        pss.extend_from_slice(&pes_packet(0xBD, &a0_pkt2));
        // Program end (0xB9): trailing bytes after it must be ignored.
        pss.extend_from_slice(&[0x00, 0x00, 0x01, 0xB9]);
        pss.extend_from_slice(&pes_packet(0xE0, &[0x00, 0x00, 0x01, 0x00]));

        let stats = inspect(&pss).unwrap();
        assert_eq!(stats.video_bytes, (v_part1.len() + v_part2.len()) as u64);
        assert_eq!(stats.video_frames, 2);
        let vh = stats.video_header.unwrap();
        assert_eq!((vh.width, vh.height, vh.aspect_code, vh.fps_code), (720, 480, 2, 4));
        assert!((vh.fps().unwrap() - 29.97002997).abs() < 1e-5);
        let a0 = &stats.audio[&0];
        assert_eq!(a0.declared_len, Some(8));
        assert_eq!(a0.raw_bytes, 8);
        assert!((a0.duration_seconds().unwrap() - 2.0 / 48_000.0).abs() < 1e-9);

        let d = demux(&pss).unwrap();
        assert_eq!(d.video.len(), v_part1.len() + v_part2.len());
        let samples = d.audio[&0].deinterleave().unwrap();
        assert_eq!(samples, vec![10, -10, 20, -20]);
    }
}
