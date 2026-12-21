//! The `MOVI` section (У8.3): replacement PS2 movies stored inside `sunpetal.data`.
//!
//! Layout (version 1, little-endian, uncompressed because AV1/VP9 and Opus streams are already compressed):
//!
//! ```text
//! Header (12 bytes):
//!   0   [u8; 4]   magic = b"MOVI"
//!   4   u32       version = 1
//!   8   u32       entry_count
//!
//! Index (entry_count entries, variable length):
//!   u16           id_len (1..=255)
//!   [u8; id_len]  id (UTF-8, unique, e.g. "movie00", "movie01")
//!   u8            video_codec (0 = Av1 IVF, 1 = Vp9 IVF)
//!   u8            audio_codec (0 = Pcm16, 1 = OggOpus, 255 = None)
//!   u8            audio_channels (0 if None, else 1 or 2)
//!   u8            reserved (0)
//!   u16           width (> 0)
//!   u16           height (> 0)
//!   u16           sar_num (> 0)
//!   u16           sar_den (> 0)
//!   u32           fps_num (> 0)
//!   u32           fps_den (> 0)
//!   u32           frame_count (> 0)
//!   u32           audio_sample_rate (0 if None, else > 0; 48000 for Opus)
//!   u64           audio_samples (PCM frames per channel; 0 if None or unknown)
//!   u64           video_offset (byte offset from start of the MOVI section)
//!   u64           video_len (bytes, > 0)
//!   u64           audio_offset (byte offset from start of the MOVI section; 0 if audio_len == 0)
//!   u64           audio_len (bytes; 0 if None)
//!
//! Payload:
//!   raw video (IVF) and audio bytes for each entry, addressed by (offset, len).
//! ```
//!
//! The index sits at the front so the runtime and `sunpetal-check` can inspect all movies and
//! read one movie on demand without loading the entire section into RAM.
use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::audio::{encode_ogg_opus_via_ffmpeg, Codec as AudioCodec};
use crate::ps2::iso::Iso;
use crate::ps2::pss;

pub const TAG: &[u8; 4] = b"MOVI";
pub const MAGIC: &[u8; 4] = b"MOVI";
pub const VERSION: u32 = 1;
const MAX_ENTRIES: usize = 1024;
const HEADER_LEN: usize = 12;
const FIXED_ENTRY_TAIL: usize = 1 + 1 + 1 + 1 + 2 + 2 + 2 + 2 + 4 + 4 + 4 + 4 + 8 + 8 + 8 + 8 + 8; // 68 bytes
const AUDIO_NONE: u8 = 255;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum VideoCodec {
    /// AV1 elementary frames wrapped in an IVF container (`DKIF` / `AV01`).
    Av1 = 0,
    /// VP9 elementary frames wrapped in an IVF container (`DKIF` / `VP90`).
    Vp9 = 1,
}

impl VideoCodec {
    pub fn from_byte(b: u8) -> Result<VideoCodec, String> {
        match b {
            0 => Ok(VideoCodec::Av1),
            1 => Ok(VideoCodec::Vp9),
            _ => Err(format!("MOVI: unknown video codec {b}")),
        }
    }

    pub fn from_name(s: &str) -> Result<VideoCodec, String> {
        match s.to_ascii_lowercase().as_str() {
            "av1" => Ok(VideoCodec::Av1),
            "vp9" => Ok(VideoCodec::Vp9),
            _ => Err(format!("MOVI: unknown video codec `{s}` (expected `av1` or `vp9`)")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            VideoCodec::Av1 => "AV1",
            VideoCodec::Vp9 => "VP9",
        }
    }

    pub fn fourcc(self) -> &'static [u8; 4] {
        match self {
            VideoCodec::Av1 => b"AV01",
            VideoCodec::Vp9 => b"VP90",
        }
    }
}

/// Optional audio track attached to a `MOVI` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioTrackMeta {
    pub codec: AudioCodec,
    pub channels: u8,
    pub sample_rate: u32,
    pub total_samples: u64,
    pub data_offset: u64,
    pub data_len: u64,
}

/// Optional audio track with its payload bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioTrack {
    pub codec: AudioCodec,
    pub channels: u8,
    pub sample_rate: u32,
    pub total_samples: u64,
    pub data: Vec<u8>,
}

/// Metadata of one movie in a `MOVI` section (without its payload bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryMeta {
    pub id: String,
    pub video_codec: VideoCodec,
    pub width: u16,
    pub height: u16,
    pub sar_num: u16,
    pub sar_den: u16,
    pub fps_num: u32,
    pub fps_den: u32,
    pub frame_count: u32,
    pub video_offset: u64,
    pub video_len: u64,
    pub audio: Option<AudioTrackMeta>,
}

impl EntryMeta {
    pub fn fps(&self) -> f64 {
        self.fps_num as f64 / self.fps_den as f64
    }

    pub fn duration_seconds(&self) -> f64 {
        self.frame_count as f64 * self.fps_den as f64 / self.fps_num as f64
    }
}

/// One movie entry with its encoded video (IVF) and optional audio payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub video_codec: VideoCodec,
    pub width: u16,
    pub height: u16,
    pub sar_num: u16,
    pub sar_den: u16,
    pub fps_num: u32,
    pub fps_den: u32,
    pub frame_count: u32,
    pub video: Vec<u8>,
    pub audio: Option<AudioTrack>,
}

/// Full in-memory `MOVI` section.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VideoPack {
    pub entries: Vec<Entry>,
}

/// Parsed index of a `MOVI` section (for reporting and random-access reading).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VideoIndex {
    pub entries: Vec<EntryMeta>,
}

fn decode_audio_codec_opt(b: u8) -> Result<Option<AudioCodec>, String> {
    if b == AUDIO_NONE {
        Ok(None)
    } else {
        AudioCodec::from_byte(b).map(Some).map_err(|_| format!("MOVI: unknown audio codec {b}"))
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_fields(
    id: &str,
    width: u16,
    height: u16,
    sar_num: u16,
    sar_den: u16,
    fps_num: u32,
    fps_den: u32,
    frame_count: u32,
    video_len: u64,
    audio_codec: Option<AudioCodec>,
    audio_channels: u8,
    audio_rate: u32,
    audio_samples: u64,
    audio_len: u64,
) -> Result<(), String> {
    if id.is_empty() || id.len() > 255 {
        return Err(format!("MOVI: invalid id length {}", id.len()));
    }
    if width == 0 || height == 0 {
        return Err(format!("MOVI: entry `{id}` has zero dimensions {width}x{height}"));
    }
    if sar_num == 0 || sar_den == 0 {
        return Err(format!("MOVI: entry `{id}` has zero SAR {sar_num}:{sar_den}"));
    }
    if fps_num == 0 || fps_den == 0 {
        return Err(format!("MOVI: entry `{id}` has zero FPS {fps_num}/{fps_den}"));
    }
    if frame_count == 0 {
        return Err(format!("MOVI: entry `{id}` has zero frame_count"));
    }
    if video_len == 0 {
        return Err(format!("MOVI: entry `{id}` has empty video payload"));
    }
    match audio_codec {
        None => {
            if audio_channels != 0 || audio_rate != 0 || audio_samples != 0 || audio_len != 0 {
                return Err(format!("MOVI: entry `{id}` has no audio codec but non-zero audio metadata"));
            }
        }
        Some(ac) => {
            if audio_channels != 1 && audio_channels != 2 {
                return Err(format!("MOVI: entry `{id}` has unsupported audio channels {audio_channels}"));
            }
            if audio_rate == 0 {
                return Err(format!("MOVI: entry `{id}` has zero audio_sample_rate"));
            }
            if ac == AudioCodec::OggOpus && audio_rate != 48_000 {
                return Err(format!("MOVI: OggOpus audio in `{id}` must have sample_rate 48000, got {audio_rate}"));
            }
            if audio_len == 0 {
                return Err(format!("MOVI: entry `{id}` has audio codec but empty audio payload"));
            }
            if ac == AudioCodec::Pcm16 && !audio_len.is_multiple_of(u64::from(audio_channels) * 2) {
                return Err(format!("MOVI: Pcm16 audio in `{id}` length {audio_len} is not a multiple of frame size"));
            }
        }
    }
    Ok(())
}

impl VideoPack {
    pub fn new() -> VideoPack {
        VideoPack::default()
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Encodes the `MOVI` section bytes. Validates every entry before writing.
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        if self.entries.len() > MAX_ENTRIES {
            return Err(format!("MOVI: too many entries ({})", self.entries.len()));
        }
        let mut seen = HashSet::with_capacity(self.entries.len());
        let mut index_len = HEADER_LEN;
        let mut payload_len = 0usize;
        for e in &self.entries {
            let (ac, ch, rate, samples, alen) = match &e.audio {
                Some(a) => (Some(a.codec), a.channels, a.sample_rate, a.total_samples, a.data.len() as u64),
                None => (None, 0, 0, 0, 0),
            };
            validate_fields(&e.id, e.width, e.height, e.sar_num, e.sar_den, e.fps_num, e.fps_den, e.frame_count, e.video.len() as u64, ac, ch, rate, samples, alen)?;
            if !seen.insert(e.id.as_str()) {
                return Err(format!("MOVI: duplicate id `{}`", e.id));
            }
            index_len += 2 + e.id.len() + FIXED_ENTRY_TAIL;
            payload_len = payload_len.checked_add(e.video.len()).and_then(|n| n.checked_add(e.audio.as_ref().map_or(0, |a| a.data.len()))).ok_or("MOVI: payload size overflow")?;
        }
        let mut out = Vec::with_capacity(index_len + payload_len);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&(self.entries.len() as u32).to_le_bytes());

        let mut offset = index_len as u64;
        for e in &self.entries {
            let v_off = offset;
            let v_len = e.video.len() as u64;
            offset += v_len;
            let (a_codec, a_ch, a_rate, a_samples, a_off, a_len) = match &e.audio {
                Some(a) => {
                    let off = offset;
                    let len = a.data.len() as u64;
                    offset += len;
                    (a.codec as u8, a.channels, a.sample_rate, a.total_samples, off, len)
                }
                None => (AUDIO_NONE, 0, 0, 0, 0, 0),
            };
            out.extend_from_slice(&(e.id.len() as u16).to_le_bytes());
            out.extend_from_slice(e.id.as_bytes());
            out.push(e.video_codec as u8);
            out.push(a_codec);
            out.push(a_ch);
            out.push(0); // reserved
            out.extend_from_slice(&e.width.to_le_bytes());
            out.extend_from_slice(&e.height.to_le_bytes());
            out.extend_from_slice(&e.sar_num.to_le_bytes());
            out.extend_from_slice(&e.sar_den.to_le_bytes());
            out.extend_from_slice(&e.fps_num.to_le_bytes());
            out.extend_from_slice(&e.fps_den.to_le_bytes());
            out.extend_from_slice(&e.frame_count.to_le_bytes());
            out.extend_from_slice(&a_rate.to_le_bytes());
            out.extend_from_slice(&a_samples.to_le_bytes());
            out.extend_from_slice(&v_off.to_le_bytes());
            out.extend_from_slice(&v_len.to_le_bytes());
            out.extend_from_slice(&a_off.to_le_bytes());
            out.extend_from_slice(&a_len.to_le_bytes());
        }
        for e in &self.entries {
            out.extend_from_slice(&e.video);
            if let Some(a) = &e.audio {
                out.extend_from_slice(&a.data);
            }
        }
        Ok(out)
    }

    /// Decodes a complete `MOVI` section from memory.
    pub fn decode(bytes: &[u8]) -> Result<VideoPack, String> {
        let index = VideoIndex::parse(bytes)?;
        let mut entries = Vec::with_capacity(index.entries.len());
        for m in index.entries {
            let v_start = m.video_offset as usize;
            let v_end = v_start + m.video_len as usize;
            let audio = m.audio.map(|a| {
                let a_start = a.data_offset as usize;
                let a_end = a_start + a.data_len as usize;
                AudioTrack { codec: a.codec, channels: a.channels, sample_rate: a.sample_rate, total_samples: a.total_samples, data: bytes[a_start..a_end].to_vec() }
            });
            entries.push(Entry {
                id: m.id,
                video_codec: m.video_codec,
                width: m.width,
                height: m.height,
                sar_num: m.sar_num,
                sar_den: m.sar_den,
                fps_num: m.fps_num,
                fps_den: m.fps_den,
                frame_count: m.frame_count,
                video: bytes[v_start..v_end].to_vec(),
                audio,
            });
        }
        Ok(VideoPack { entries })
    }
}

fn parse_entry_tail(id: String, tail: &[u8; FIXED_ENTRY_TAIL]) -> Result<EntryMeta, String> {
    let video_codec = VideoCodec::from_byte(tail[0])?;
    let audio_codec = decode_audio_codec_opt(tail[1])?;
    let audio_channels = tail[2];
    let reserved = tail[3];
    if reserved != 0 {
        return Err(format!("MOVI: entry `{id}` has non-zero reserved byte {reserved}"));
    }
    let width = u16::from_le_bytes(tail[4..6].try_into().unwrap());
    let height = u16::from_le_bytes(tail[6..8].try_into().unwrap());
    let sar_num = u16::from_le_bytes(tail[8..10].try_into().unwrap());
    let sar_den = u16::from_le_bytes(tail[10..12].try_into().unwrap());
    let fps_num = u32::from_le_bytes(tail[12..16].try_into().unwrap());
    let fps_den = u32::from_le_bytes(tail[16..20].try_into().unwrap());
    let frame_count = u32::from_le_bytes(tail[20..24].try_into().unwrap());
    let audio_rate = u32::from_le_bytes(tail[24..28].try_into().unwrap());
    let audio_samples = u64::from_le_bytes(tail[28..36].try_into().unwrap());
    let video_offset = u64::from_le_bytes(tail[36..44].try_into().unwrap());
    let video_len = u64::from_le_bytes(tail[44..52].try_into().unwrap());
    let audio_offset = u64::from_le_bytes(tail[52..60].try_into().unwrap());
    let audio_len = u64::from_le_bytes(tail[60..68].try_into().unwrap());

    validate_fields(&id, width, height, sar_num, sar_den, fps_num, fps_den, frame_count, video_len, audio_codec, audio_channels, audio_rate, audio_samples, audio_len)?;
    if audio_codec.is_none() && audio_offset != 0 {
        return Err(format!("MOVI: entry `{id}` has no audio but non-zero audio_offset {audio_offset}"));
    }
    let audio = audio_codec.map(|codec| AudioTrackMeta {
        codec,
        channels: audio_channels,
        sample_rate: audio_rate,
        total_samples: audio_samples,
        data_offset: audio_offset,
        data_len: audio_len,
    });
    Ok(EntryMeta { id, video_codec, width, height, sar_num, sar_den, fps_num, fps_den, frame_count, video_offset, video_len, audio })
}

fn validate_bounds(entries: &[EntryMeta], index_end: u64, section_len: u64) -> Result<(), String> {
    for e in entries {
        let v_end = e.video_offset.checked_add(e.video_len).ok_or("MOVI: video range overflow")?;
        if e.video_offset < index_end || v_end > section_len {
            return Err(format!("MOVI: entry `{}` video range {}..{} out of bounds ({}..{})", e.id, e.video_offset, v_end, index_end, section_len));
        }
        if let Some(a) = &e.audio {
            let a_end = a.data_offset.checked_add(a.data_len).ok_or("MOVI: audio range overflow")?;
            if a.data_offset < index_end || a_end > section_len {
                return Err(format!("MOVI: entry `{}` audio range {}..{} out of bounds ({}..{})", e.id, a.data_offset, a_end, index_end, section_len));
            }
        }
    }
    Ok(())
}

impl VideoIndex {
    /// Parses and validates the index of a `MOVI` section held in `bytes`.
    pub fn parse(bytes: &[u8]) -> Result<VideoIndex, String> {
        if bytes.len() < HEADER_LEN {
            return Err("MOVI: header too short".into());
        }
        if &bytes[..4] != MAGIC {
            return Err("MOVI: bad magic".into());
        }
        let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        if version != VERSION {
            return Err(format!("MOVI: unsupported version {version}"));
        }
        let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        if count > MAX_ENTRIES {
            return Err(format!("MOVI: too many entries ({count})"));
        }
        let mut pos = HEADER_LEN;
        let mut entries = Vec::with_capacity(count);
        let mut seen = HashSet::with_capacity(count);
        for _ in 0..count {
            let len_bytes = bytes.get(pos..pos + 2).ok_or("MOVI: index truncated at id_len")?;
            let id_len = u16::from_le_bytes([len_bytes[0], len_bytes[1]]) as usize;
            pos += 2;
            let id_bytes = bytes.get(pos..pos + id_len).ok_or("MOVI: index truncated at id")?;
            let id = std::str::from_utf8(id_bytes).map_err(|_| "MOVI: invalid UTF-8 in id")?.to_string();
            pos += id_len;
            let tail: &[u8; FIXED_ENTRY_TAIL] = bytes.get(pos..pos + FIXED_ENTRY_TAIL).ok_or("MOVI: index truncated at entry fields")?.try_into().unwrap();
            pos += FIXED_ENTRY_TAIL;
            if !seen.insert(id.clone()) {
                return Err(format!("MOVI: duplicate id `{id}`"));
            }
            entries.push(parse_entry_tail(id, tail)?);
        }
        validate_bounds(&entries, pos as u64, bytes.len() as u64)?;
        Ok(VideoIndex { entries })
    }

    /// Reads only the `MOVI` index from an open file at `(section_offset, section_len)`.
    pub fn read_from_reader<R: Read + Seek>(r: &mut R, section_offset: u64, section_len: u64) -> Result<VideoIndex, String> {
        if section_len < HEADER_LEN as u64 {
            return Err("MOVI: section too short".into());
        }
        r.seek(SeekFrom::Start(section_offset)).map_err(|e| e.to_string())?;
        let mut head = [0u8; HEADER_LEN];
        r.read_exact(&mut head).map_err(|e| e.to_string())?;
        if &head[..4] != MAGIC {
            return Err("MOVI: bad magic".into());
        }
        let version = u32::from_le_bytes(head[4..8].try_into().unwrap());
        if version != VERSION {
            return Err(format!("MOVI: unsupported version {version}"));
        }
        let count = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        if count > MAX_ENTRIES {
            return Err(format!("MOVI: too many entries ({count})"));
        }
        let mut entries = Vec::with_capacity(count);
        let mut seen = HashSet::with_capacity(count);
        let mut pos = HEADER_LEN as u64;
        for _ in 0..count {
            let mut len_buf = [0u8; 2];
            r.read_exact(&mut len_buf).map_err(|_| "MOVI: index truncated at id_len".to_string())?;
            let id_len = u16::from_le_bytes(len_buf) as usize;
            let mut id_buf = vec![0u8; id_len];
            r.read_exact(&mut id_buf).map_err(|_| "MOVI: index truncated at id".to_string())?;
            let id = String::from_utf8(id_buf).map_err(|_| "MOVI: invalid UTF-8 in id".to_string())?;
            let mut tail = [0u8; FIXED_ENTRY_TAIL];
            r.read_exact(&mut tail).map_err(|_| "MOVI: index truncated at entry fields".to_string())?;
            pos += 2 + id_len as u64 + FIXED_ENTRY_TAIL as u64;
            if !seen.insert(id.clone()) {
                return Err(format!("MOVI: duplicate id `{id}`"));
            }
            entries.push(parse_entry_tail(id, &tail)?);
        }
        validate_bounds(&entries, pos, section_len)?;
        Ok(VideoIndex { entries })
    }

    pub fn get(&self, id: &str) -> Option<&EntryMeta> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn total_payload_bytes(&self) -> u64 {
        self.entries.iter().map(|e| e.video_len + e.audio.as_ref().map_or(0, |a| a.data_len)).sum()
    }
}

/// Random-access reader for a `MOVI` section inside a `sunpetal.data` file.
pub struct VideoReader {
    file: File,
    section_offset: u64,
    pub index: VideoIndex,
}

impl VideoReader {
    /// Opens the first `MOVI` section of a `sunpetal.data` container without loading payloads.
    pub fn open_container(path: &Path) -> Result<Option<VideoReader>, String> {
        let mut f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut head = [0u8; 12];
        f.read_exact(&mut head).map_err(|_| "data file too short".to_string())?;
        if &head[..8] != crate::container::MAGIC {
            return Err("not a Sunpetal data file".into());
        }
        let n = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        for _ in 0..n {
            let mut s = [0u8; 20];
            f.read_exact(&mut s).map_err(|_| "section table cut short".to_string())?;
            if &s[..4] == TAG {
                let off = u64::from_le_bytes(s[4..12].try_into().unwrap());
                let len = u64::from_le_bytes(s[12..20].try_into().unwrap());
                let index = VideoIndex::read_from_reader(&mut f, off, len)?;
                return Ok(Some(VideoReader { file: f, section_offset: off, index }));
            }
        }
        Ok(None)
    }

    /// Reads the raw IVF video bytes of one movie by id.
    pub fn read_video(&mut self, id: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(meta) = self.index.get(id).cloned() else {
            return Ok(None);
        };
        self.file.seek(SeekFrom::Start(self.section_offset + meta.video_offset)).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; meta.video_len as usize];
        self.file.read_exact(&mut buf).map_err(|e| e.to_string())?;
        Ok(Some(buf))
    }

    /// Reads the raw audio payload bytes of one movie by id, if it has an audio track.
    pub fn read_audio(&mut self, id: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(meta) = self.index.get(id) else {
            return Ok(None);
        };
        let Some(a) = meta.audio.clone() else {
            return Ok(None);
        };
        self.file.seek(SeekFrom::Start(self.section_offset + a.data_offset)).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; a.data_len as usize];
        self.file.read_exact(&mut buf).map_err(|e| e.to_string())?;
        Ok(Some(buf))
    }
}

/// Parsed 32-byte header of an IVF video container (`DKIF`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IvfHeader {
    pub fourcc: [u8; 4],
    pub width: u16,
    pub height: u16,
    pub timebase_den: u32,
    pub timebase_num: u32,
    pub frame_count: u32,
}

/// Parses a 32-byte IVF header.
pub fn parse_ivf_header(bytes: &[u8]) -> Result<IvfHeader, String> {
    if bytes.len() < 32 {
        return Err("IVF: header too short".into());
    }
    if &bytes[..4] != b"DKIF" {
        return Err("IVF: bad signature (expected DKIF)".into());
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let header_len = u16::from_le_bytes([bytes[6], bytes[7]]);
    if version != 0 || header_len != 32 {
        return Err(format!("IVF: unsupported version {version} / header_len {header_len}"));
    }
    Ok(IvfHeader {
        fourcc: bytes[8..12].try_into().unwrap(),
        width: u16::from_le_bytes([bytes[12], bytes[13]]),
        height: u16::from_le_bytes([bytes[14], bytes[15]]),
        timebase_den: u32::from_le_bytes(bytes[16..20].try_into().unwrap()),
        timebase_num: u32::from_le_bytes(bytes[20..24].try_into().unwrap()),
        frame_count: u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
    })
}

/// Iterates over `(pts, frame_bytes)` packets in an IVF stream.
pub struct IvfFrames<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> IvfFrames<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<(IvfHeader, IvfFrames<'a>), String> {
        let header = parse_ivf_header(bytes)?;
        Ok((header, IvfFrames { data: bytes, pos: 32 }))
    }
}

impl<'a> Iterator for IvfFrames<'a> {
    type Item = Result<(u64, &'a [u8]), String>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.data.len() {
            return None;
        }
        let Some(fh) = self.data.get(self.pos..self.pos + 12) else {
            self.pos = self.data.len();
            return Some(Err("IVF: truncated frame header".into()));
        };
        let size = u32::from_le_bytes(fh[0..4].try_into().unwrap()) as usize;
        let pts = u64::from_le_bytes(fh[4..12].try_into().unwrap());
        self.pos += 12;
        let Some(payload) = self.data.get(self.pos..self.pos + size) else {
            self.pos = self.data.len();
            return Some(Err("IVF: truncated frame payload".into()));
        };
        self.pos += size;
        Some(Ok((pts, payload)))
    }
}

/// Counts frames in an IVF stream and verifies that every frame packet is intact.
pub fn count_ivf_frames(bytes: &[u8]) -> Result<(IvfHeader, u32), String> {
    let (hdr, frames) = IvfFrames::new(bytes)?;
    let mut n = 0u32;
    for f in frames {
        f?;
        n = n.checked_add(1).ok_or("IVF: frame count overflow")?;
    }
    Ok((hdr, n))
}

/// Transcoding parameters for one PS2 `MOVIE.BIN` stream (У8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TranscodeSpec {
    pub id: &'static str,
    pub width: u16,
    pub height: u16,
    pub sar_num: u16,
    pub sar_den: u16,
    pub fps_num: u32,
    pub fps_den: u32,
    /// Optional ffmpeg `-vf` filter chain (e.g. deinterlace + letterbox crop).
    pub vf: Option<&'static str>,
    /// PSS audio sub-stream index to encode (`0` = primary stereo track).
    pub audio_track: u8,
    /// Target Opus bitrate in kbit/s for the movie audio track.
    pub audio_bitrate_kbps: u32,
}

/// `MOVIE.BIN` #0 (`Move/movie00.vx`, intro): 720×480 interlaced NTSC, letterbox cropped to 720×398.
pub const MOVIE00_SPEC: TranscodeSpec = TranscodeSpec {
    id: "movie00",
    width: 720,
    height: 398,
    sar_num: 8,
    sar_den: 9,
    fps_num: 30_000,
    fps_den: 1_001,
    vf: Some("yadif,crop=720:398:2:38"),
    audio_track: 0,
    audio_bitrate_kbps: 96,
};

/// `MOVIE.BIN` #1 (`Move/movie01.vx`, R-00 finale): 640×480 progressive 30 fps, SAR 1:1.
pub const MOVIE01_SPEC: TranscodeSpec =
    TranscodeSpec { id: "movie01", width: 640, height: 480, sar_num: 1, sar_den: 1, fps_num: 30, fps_den: 1, vf: None, audio_track: 0, audio_bitrate_kbps: 96 };

pub const PS2_MOVIE_SPECS: [TranscodeSpec; 2] = [MOVIE00_SPEC, MOVIE01_SPEC];

/// Returns `true` when `ffmpeg` (or the given binary path) can be executed.
pub fn ffmpeg_available(bin: &str) -> bool {
    Command::new(bin).arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// Transcodes an elementary MPEG-2 video stream to an IVF container (AV1 or VP9) via `ffmpeg`.
pub fn transcode_mpeg2_to_ivf_via_ffmpeg(bin: &str, mpeg2: &[u8], spec: &TranscodeSpec, codec: VideoCodec) -> Result<(Vec<u8>, u32), String> {
    if mpeg2.is_empty() {
        return Err(format!("MOVI: empty MPEG-2 video input for `{}`", spec.id));
    }
    let mut cmd = Command::new(bin);
    cmd.args(["-hide_banner", "-loglevel", "error", "-f", "mpegvideo", "-i", "pipe:0"]);
    if let Some(vf) = spec.vf {
        cmd.args(["-vf", vf]);
    }
    cmd.args(["-pix_fmt", "yuv420p"]);
    match codec {
        VideoCodec::Av1 => {
            cmd.args(["-c:v", "libsvtav1", "-crf", "34", "-preset", "6"]);
        }
        VideoCodec::Vp9 => {
            cmd.args(["-c:v", "libvpx-vp9", "-crf", "38", "-b:v", "0", "-cpu-used", "4", "-row-mt", "1"]);
        }
    }
    cmd.args(["-an", "-f", "ivf", "pipe:1"]);
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("failed to launch `{bin}`: {e}"))?;

    let mut stdin = child.stdin.take().ok_or("ffmpeg stdin unavailable")?;
    let input = mpeg2.to_vec();
    let writer = std::thread::spawn(move || -> std::io::Result<()> {
        stdin.write_all(&input)?;
        stdin.flush()?;
        Ok(())
    });

    let output = child.wait_with_output().map_err(|e| format!("ffmpeg wait failed: {e}"))?;
    let write_res = writer.join().map_err(|_| "ffmpeg writer thread panicked".to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffmpeg {} failed ({}): {}", codec.name(), output.status, stderr.trim()));
    }
    write_res.map_err(|e| format!("ffmpeg stdin write failed: {e}"))?;

    let (hdr, frame_count) = count_ivf_frames(&output.stdout)?;
    if &hdr.fourcc != codec.fourcc() {
        return Err(format!("MOVI: ffmpeg produced fourcc {:?} instead of {:?} for `{}`", String::from_utf8_lossy(&hdr.fourcc), String::from_utf8_lossy(codec.fourcc()), spec.id));
    }
    if frame_count == 0 {
        return Err(format!("MOVI: ffmpeg produced 0 frames for `{}`", spec.id));
    }
    Ok((output.stdout, frame_count))
}

/// Demuxes `MOVIE.BIN` from a PS2 ISO and transcodes its streams into a `MOVI` section via `ffmpeg`.
pub fn build_movie_pack_from_iso<R: Read + Seek>(iso: &mut Iso<R>, codec: VideoCodec, ffmpeg_bin: &str) -> Result<VideoPack, String> {
    let movies = pss::read_movies(iso)?;
    if movies.len() < PS2_MOVIE_SPECS.len() {
        return Err(format!("MOVI: MOVIE.BIN has {} streams, expected at least {}", movies.len(), PS2_MOVIE_SPECS.len()));
    }
    let mut entries = Vec::with_capacity(PS2_MOVIE_SPECS.len());
    for (i, spec) in PS2_MOVIE_SPECS.iter().enumerate() {
        let m = &movies[i];
        let raw = iso.read(m.lba, m.size)?;
        let demuxed = pss::demux(&raw)?;
        let (ivf, frame_count) = transcode_mpeg2_to_ivf_via_ffmpeg(ffmpeg_bin, &demuxed.video, spec, codec)?;
        let hdr = parse_ivf_header(&ivf)?;

        let audio = if let Some(track) = demuxed.audio.get(&spec.audio_track) {
            let ah = track.header.ok_or_else(|| format!("MOVI: `{}` audio track {} has no SShd header", spec.id, spec.audio_track))?;
            let pcm = track.deinterleave()?;
            let channels = u8::try_from(ah.channels).map_err(|_| format!("MOVI: invalid channels {}", ah.channels))?;
            let total_samples = (pcm.len() / ah.channels as usize) as u64;
            let opus = encode_ogg_opus_via_ffmpeg(&pcm, ah.sample_rate, channels, spec.audio_bitrate_kbps)?;
            Some(AudioTrack { codec: AudioCodec::OggOpus, channels, sample_rate: 48_000, total_samples, data: opus })
        } else {
            None
        };

        entries.push(Entry {
            id: spec.id.into(),
            video_codec: codec,
            width: hdr.width,
            height: hdr.height,
            sar_num: spec.sar_num,
            sar_den: spec.sar_den,
            fps_num: spec.fps_num,
            fps_den: spec.fps_den,
            frame_count,
            video: ivf,
            audio,
        });
    }
    Ok(VideoPack { entries })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::Container;

    fn make_synthetic_ivf(fourcc: &[u8; 4], w: u16, h: u16, frames: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"DKIF");
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(fourcc);
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(&30u32.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&(frames.len() as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for (i, f) in frames.iter().enumerate() {
            out.extend_from_slice(&(f.len() as u32).to_le_bytes());
            out.extend_from_slice(&(i as u64).to_le_bytes());
            out.extend_from_slice(f);
        }
        out
    }

    fn sample_pack() -> VideoPack {
        let ivf0 = make_synthetic_ivf(b"AV01", 720, 398, &[b"frame0", b"frame1"]);
        let ivf1 = make_synthetic_ivf(b"VP90", 640, 480, &[b"vp9_0"]);
        VideoPack {
            entries: vec![
                Entry {
                    id: "movie00".into(),
                    video_codec: VideoCodec::Av1,
                    width: 720,
                    height: 398,
                    sar_num: 8,
                    sar_den: 9,
                    fps_num: 30_000,
                    fps_den: 1_001,
                    frame_count: 2,
                    video: ivf0,
                    audio: Some(AudioTrack { codec: AudioCodec::OggOpus, channels: 2, sample_rate: 48_000, total_samples: 48_000, data: b"OggS_movie00".to_vec() }),
                },
                Entry {
                    id: "movie01".into(),
                    video_codec: VideoCodec::Vp9,
                    width: 640,
                    height: 480,
                    sar_num: 1,
                    sar_den: 1,
                    fps_num: 30,
                    fps_den: 1,
                    frame_count: 1,
                    video: ivf1,
                    audio: None,
                },
            ],
        }
    }

    #[test]
    fn round_trip_and_random_access_reader() {
        let pack = sample_pack();
        let bytes = pack.encode().unwrap();
        let decoded = VideoPack::decode(&bytes).unwrap();
        assert_eq!(decoded, pack);

        let dir = std::env::temp_dir().join(format!("sunpetal-movi-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("m.spdata");
        let mut c = Container::new();
        c.add(TAG, bytes);
        c.write(&path).unwrap();

        let mut reader = VideoReader::open_container(&path).unwrap().unwrap();
        assert_eq!(reader.index.entries.len(), 2);
        let m0 = reader.index.get("movie00").unwrap();
        assert_eq!(m0.video_codec, VideoCodec::Av1);
        assert_eq!(m0.width, 720);
        assert_eq!(m0.height, 398);
        assert_eq!((m0.sar_num, m0.sar_den), (8, 9));
        assert!(m0.audio.is_some());
        assert_eq!(reader.read_video("movie00").unwrap().unwrap(), pack.entries[0].video);
        assert_eq!(reader.read_audio("movie00").unwrap().unwrap(), b"OggS_movie00");
        assert_eq!(reader.read_video("movie01").unwrap().unwrap(), pack.entries[1].video);
        assert_eq!(reader.read_audio("movie01").unwrap(), None);
        assert_eq!(reader.read_video("missing").unwrap(), None);

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn ivf_parser_iterates_frames_and_rejects_truncation() {
        let ivf = make_synthetic_ivf(b"AV01", 720, 398, &[b"aaa", b"bbbbb"]);
        let (hdr, n) = count_ivf_frames(&ivf).unwrap();
        assert_eq!(&hdr.fourcc, b"AV01");
        assert_eq!((hdr.width, hdr.height, n), (720, 398, 2));

        let (_, frames) = IvfFrames::new(&ivf).unwrap();
        let collected: Vec<(u64, Vec<u8>)> = frames.map(|r| r.map(|(p, b)| (p, b.to_vec()))).collect::<Result<_, _>>().unwrap();
        assert_eq!(collected, vec![(0, b"aaa".to_vec()), (1, b"bbbbb".to_vec())]);

        assert!(count_ivf_frames(&ivf[..ivf.len() - 1]).is_err());
        assert!(parse_ivf_header(b"NOPE0000000000000000000000000000").is_err());
    }

    #[test]
    fn rejects_invalid_entries_and_corrupted_sections() {
        let mut p = sample_pack();
        p.entries[1].id = "movie00".into();
        assert!(p.encode().unwrap_err().contains("duplicate"));

        let mut p = sample_pack();
        p.entries[0].width = 0;
        assert!(p.encode().unwrap_err().contains("zero dimensions"));

        let mut p = sample_pack();
        p.entries[0].video.clear();
        assert!(p.encode().unwrap_err().contains("empty video"));

        let mut p = sample_pack();
        p.entries[0].audio.as_mut().unwrap().sample_rate = 44_100;
        assert!(p.encode().unwrap_err().contains("48000"));

        let bytes = sample_pack().encode().unwrap();
        assert!(VideoIndex::parse(&bytes[..8]).is_err());
        let mut bad_magic = bytes.clone();
        bad_magic[0] = b'X';
        assert!(VideoIndex::parse(&bad_magic).is_err());
        let mut bad_ver = bytes.clone();
        bad_ver[4] = 2;
        assert!(VideoIndex::parse(&bad_ver).is_err());
        assert!(VideoIndex::parse(&bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn missing_ffmpeg_binary_is_detected_cleanly() {
        assert!(!ffmpeg_available("sunpetal-nonexistent-ffmpeg-binary"));
        let err = transcode_mpeg2_to_ivf_via_ffmpeg("sunpetal-nonexistent-ffmpeg-binary", b"1234", &MOVIE01_SPEC, VideoCodec::Av1).unwrap_err();
        assert!(err.contains("failed to launch"), "{err}");
    }

    #[test]
    fn transcode_synthetic_mpeg2_to_av1_and_vp9_and_pack_movi() {
        if !ffmpeg_available("ffmpeg") {
            return;
        }
        // Generate 12 frames of 160x120 MPEG-2 elementary video via ffmpeg testsrc.
        let gen = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=0.4:size=160x120:rate=30",
                "-pix_fmt",
                "yuv420p",
                "-c:v",
                "mpeg2video",
                "-f",
                "mpeg2video",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(gen.status.success(), "mpeg2 testsrc failed: {}", String::from_utf8_lossy(&gen.stderr));
        assert!(!gen.stdout.is_empty());

        let spec = TranscodeSpec {
            id: "synth",
            width: 144,
            height: 96,
            sar_num: 1,
            sar_den: 1,
            fps_num: 30,
            fps_den: 1,
            vf: Some("yadif,crop=144:96:8:12"),
            audio_track: 0,
            audio_bitrate_kbps: 64,
        };
        let mut entries = Vec::new();
        for (id, codec) in [("synth_av1", VideoCodec::Av1), ("synth_vp9", VideoCodec::Vp9)] {
            let (ivf, frames) = transcode_mpeg2_to_ivf_via_ffmpeg("ffmpeg", &gen.stdout, &spec, codec).unwrap();
            let hdr = parse_ivf_header(&ivf).unwrap();
            assert_eq!(&hdr.fourcc, codec.fourcc());
            assert_eq!((hdr.width, hdr.height), (144, 96));
            assert_eq!(frames, 12);
            entries.push(Entry {
                id: id.into(),
                video_codec: codec,
                width: hdr.width,
                height: hdr.height,
                sar_num: 1,
                sar_den: 1,
                fps_num: 30,
                fps_den: 1,
                frame_count: frames,
                video: ivf,
                audio: None,
            });
        }
        let pack = VideoPack { entries };
        let encoded = pack.encode().unwrap();
        let decoded = VideoPack::decode(&encoded).unwrap();
        assert_eq!(decoded, pack);
    }
}
