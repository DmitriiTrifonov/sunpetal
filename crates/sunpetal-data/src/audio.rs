//! The `AUDI` section (У7.9): replacement audio tracks (PS2 music, jingles, sound effects)
//! stored inside `sunpetal.data`.
//!
//! Layout (version 1, little-endian, uncompressed because Opus payloads are already compressed):
//!
//! ```text
//! Header (12 bytes):
//!   0   [u8; 4]   magic = b"AUDI"
//!   4   u32       version = 1
//!   8   u32       entry_count
//!
//! Index (entry_count entries, variable length):
//!   u16           id_len (1..=255)
//!   [u8; id_len]  id (UTF-8, unique, e.g. "pcm0:0", "vab:00:05")
//!   u8            codec (0 = Pcm16 interleaved i16 LE, 1 = OggOpus)
//!   u8            channels (1 = mono, 2 = stereo)
//!   u16           reserved (0)
//!   u32           sample_rate (Hz, > 0; 48000 for Opus)
//!   u64           total_samples (PCM frames per channel; 0 if unknown)
//!   u64           loop_start (PCM frames per channel)
//!   u64           loop_end (PCM frames per channel; 0 = no loop, else loop_start < loop_end)
//!   f32           volume (linear gain >= 0.0; 1.0 = unity)
//!   u64           data_offset (byte offset from start of the AUDI section)
//!   u64           data_len (payload length in bytes)
//!
//! Payload:
//!   raw bytes of each entry, addressed by (data_offset, data_len).
//! ```
//!
//! The index sits at the front so the runtime can inspect all tracks and stream/read one track
//! from `sunpetal.data` on demand without loading the entire section into RAM.
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::ps2::iso::Iso;
use crate::ps2::{lf, pcm, vab};

pub const TAG: &[u8; 4] = b"AUDI";
pub const MAGIC: &[u8; 4] = b"AUDI";
pub const VERSION: u32 = 1;
const MAX_ENTRIES: usize = 65_536;
const HEADER_LEN: usize = 12;
const FIXED_ENTRY_TAIL: usize = 1 + 1 + 2 + 4 + 8 + 8 + 8 + 4 + 8 + 8; // 52 bytes

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Codec {
    /// Raw interleaved 16-bit signed little-endian PCM (short sound effects).
    Pcm16 = 0,
    /// Ogg Opus stream (music and long effects, 48 kHz output).
    OggOpus = 1,
}

impl Codec {
    pub fn from_byte(b: u8) -> Result<Codec, String> {
        match b {
            0 => Ok(Codec::Pcm16),
            1 => Ok(Codec::OggOpus),
            _ => Err(format!("AUDI: unknown codec {b}")),
        }
    }
}

/// Metadata of one audio track in an `AUDI` section (without its payload bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct EntryMeta {
    pub id: String,
    pub codec: Codec,
    pub channels: u8,
    pub sample_rate: u32,
    pub total_samples: u64,
    pub loop_start: u64,
    pub loop_end: u64,
    pub volume: f32,
    pub data_offset: u64,
    pub data_len: u64,
}

impl EntryMeta {
    pub fn loops(&self) -> bool {
        self.loop_end != 0
    }
}

/// One audio track with its encoded payload.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub codec: Codec,
    pub channels: u8,
    pub sample_rate: u32,
    pub total_samples: u64,
    pub loop_start: u64,
    pub loop_end: u64,
    pub volume: f32,
    pub data: Vec<u8>,
}

/// Full in-memory `AUDI` section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioPack {
    pub entries: Vec<Entry>,
}

/// Parsed index of an `AUDI` section (for reporting and random-access reading without loading all payloads).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioIndex {
    pub entries: Vec<EntryMeta>,
}

fn validate_fields(id: &str, codec: Codec, channels: u8, sample_rate: u32, total_samples: u64, loop_start: u64, loop_end: u64, volume: f32, data_len: u64) -> Result<(), String> {
    if id.is_empty() || id.len() > 255 {
        return Err(format!("AUDI: invalid id length {}", id.len()));
    }
    if channels != 1 && channels != 2 {
        return Err(format!("AUDI: entry `{id}` has unsupported channels {channels}"));
    }
    if sample_rate == 0 {
        return Err(format!("AUDI: entry `{id}` has zero sample_rate"));
    }
    if codec == Codec::OggOpus && sample_rate != 48_000 {
        return Err(format!("AUDI: OggOpus entry `{id}` must have sample_rate 48000, got {sample_rate}"));
    }
    if loop_end != 0 && loop_start >= loop_end {
        return Err(format!("AUDI: entry `{id}` has invalid loop {loop_start}..{loop_end}"));
    }
    if total_samples != 0 && loop_end > total_samples {
        return Err(format!("AUDI: entry `{id}` loop_end {loop_end} > total_samples {total_samples}"));
    }
    if !volume.is_finite() || volume < 0.0 {
        return Err(format!("AUDI: entry `{id}` has invalid volume {volume}"));
    }
    if codec == Codec::Pcm16 && !data_len.is_multiple_of(u64::from(channels) * 2) {
        return Err(format!("AUDI: Pcm16 entry `{id}` length {data_len} is not a multiple of frame size"));
    }
    Ok(())
}

impl AudioPack {
    pub fn new() -> AudioPack {
        AudioPack::default()
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Encodes the `AUDI` section bytes. Validates every entry before writing.
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        if self.entries.len() > MAX_ENTRIES {
            return Err(format!("AUDI: too many entries ({})", self.entries.len()));
        }
        let mut seen = HashSet::with_capacity(self.entries.len());
        let mut index_len = HEADER_LEN;
        let mut payload_len = 0usize;
        for e in &self.entries {
            validate_fields(&e.id, e.codec, e.channels, e.sample_rate, e.total_samples, e.loop_start, e.loop_end, e.volume, e.data.len() as u64)?;
            if !seen.insert(e.id.as_str()) {
                return Err(format!("AUDI: duplicate id `{}`", e.id));
            }
            index_len += 2 + e.id.len() + FIXED_ENTRY_TAIL;
            payload_len = payload_len.checked_add(e.data.len()).ok_or("AUDI: payload size overflow")?;
        }
        let mut out = Vec::with_capacity(index_len + payload_len);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&(self.entries.len() as u32).to_le_bytes());

        let mut data_offset = index_len as u64;
        for e in &self.entries {
            out.extend_from_slice(&(e.id.len() as u16).to_le_bytes());
            out.extend_from_slice(e.id.as_bytes());
            out.push(e.codec as u8);
            out.push(e.channels);
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&e.sample_rate.to_le_bytes());
            out.extend_from_slice(&e.total_samples.to_le_bytes());
            out.extend_from_slice(&e.loop_start.to_le_bytes());
            out.extend_from_slice(&e.loop_end.to_le_bytes());
            out.extend_from_slice(&e.volume.to_le_bytes());
            out.extend_from_slice(&data_offset.to_le_bytes());
            out.extend_from_slice(&(e.data.len() as u64).to_le_bytes());
            data_offset += e.data.len() as u64;
        }
        for e in &self.entries {
            out.extend_from_slice(&e.data);
        }
        Ok(out)
    }

    /// Decodes a complete `AUDI` section from memory.
    pub fn decode(bytes: &[u8]) -> Result<AudioPack, String> {
        let index = AudioIndex::parse(bytes)?;
        let mut entries = Vec::with_capacity(index.entries.len());
        for m in index.entries {
            let start = m.data_offset as usize;
            let end = start + m.data_len as usize;
            entries.push(Entry {
                id: m.id,
                codec: m.codec,
                channels: m.channels,
                sample_rate: m.sample_rate,
                total_samples: m.total_samples,
                loop_start: m.loop_start,
                loop_end: m.loop_end,
                volume: m.volume,
                data: bytes[start..end].to_vec(),
            });
        }
        Ok(AudioPack { entries })
    }
}

impl AudioIndex {
    /// Parses and validates the index of an `AUDI` section held in `bytes`.
    pub fn parse(bytes: &[u8]) -> Result<AudioIndex, String> {
        if bytes.len() < HEADER_LEN {
            return Err("AUDI: header too short".into());
        }
        if &bytes[..4] != MAGIC {
            return Err("AUDI: bad magic".into());
        }
        let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        if version != VERSION {
            return Err(format!("AUDI: unsupported version {version}"));
        }
        let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        if count > MAX_ENTRIES {
            return Err(format!("AUDI: too many entries ({count})"));
        }
        let mut pos = HEADER_LEN;
        let mut entries = Vec::with_capacity(count);
        let mut seen = HashSet::with_capacity(count);
        for _ in 0..count {
            let len_bytes = bytes.get(pos..pos + 2).ok_or("AUDI: index truncated at id_len")?;
            let id_len = u16::from_le_bytes([len_bytes[0], len_bytes[1]]) as usize;
            pos += 2;
            let id_bytes = bytes.get(pos..pos + id_len).ok_or("AUDI: index truncated at id")?;
            let id = std::str::from_utf8(id_bytes).map_err(|_| "AUDI: invalid UTF-8 in id")?.to_string();
            pos += id_len;
            let tail = bytes.get(pos..pos + FIXED_ENTRY_TAIL).ok_or("AUDI: index truncated at entry fields")?;
            pos += FIXED_ENTRY_TAIL;

            let codec = Codec::from_byte(tail[0])?;
            let channels = tail[1];
            let reserved = u16::from_le_bytes([tail[2], tail[3]]);
            if reserved != 0 {
                return Err(format!("AUDI: entry `{id}` has non-zero reserved field {reserved}"));
            }
            let sample_rate = u32::from_le_bytes(tail[4..8].try_into().unwrap());
            let total_samples = u64::from_le_bytes(tail[8..16].try_into().unwrap());
            let loop_start = u64::from_le_bytes(tail[16..24].try_into().unwrap());
            let loop_end = u64::from_le_bytes(tail[24..32].try_into().unwrap());
            let volume = f32::from_le_bytes(tail[32..36].try_into().unwrap());
            let data_offset = u64::from_le_bytes(tail[36..44].try_into().unwrap());
            let data_len = u64::from_le_bytes(tail[44..52].try_into().unwrap());

            validate_fields(&id, codec, channels, sample_rate, total_samples, loop_start, loop_end, volume, data_len)?;
            if !seen.insert(id.clone()) {
                return Err(format!("AUDI: duplicate id `{id}`"));
            }
            entries.push(EntryMeta { id, codec, channels, sample_rate, total_samples, loop_start, loop_end, volume, data_offset, data_len });
        }
        let total_len = bytes.len() as u64;
        let index_end = pos as u64;
        for e in &entries {
            let end = e.data_offset.checked_add(e.data_len).ok_or("AUDI: data range overflow")?;
            if e.data_offset < index_end || end > total_len {
                return Err(format!("AUDI: entry `{}` data range {}..{} out of bounds ({}..{})", e.id, e.data_offset, end, index_end, total_len));
            }
        }
        Ok(AudioIndex { entries })
    }

    /// Reads only the `AUDI` index from an open file at `(section_offset, section_len)`.
    /// Does not read payload bytes into memory.
    pub fn read_from_reader<R: Read + Seek>(r: &mut R, section_offset: u64, section_len: u64) -> Result<AudioIndex, String> {
        if section_len < HEADER_LEN as u64 {
            return Err("AUDI: section too short".into());
        }
        r.seek(SeekFrom::Start(section_offset)).map_err(|e| e.to_string())?;
        let mut head = [0u8; HEADER_LEN];
        r.read_exact(&mut head).map_err(|e| e.to_string())?;
        if &head[..4] != MAGIC {
            return Err("AUDI: bad magic".into());
        }
        let version = u32::from_le_bytes(head[4..8].try_into().unwrap());
        if version != VERSION {
            return Err(format!("AUDI: unsupported version {version}"));
        }
        let count = u32::from_le_bytes(head[8..12].try_into().unwrap()) as usize;
        if count > MAX_ENTRIES {
            return Err(format!("AUDI: too many entries ({count})"));
        }
        let mut entries = Vec::with_capacity(count);
        let mut seen = HashSet::with_capacity(count);
        let mut pos = HEADER_LEN as u64;
        for _ in 0..count {
            let mut len_buf = [0u8; 2];
            r.read_exact(&mut len_buf).map_err(|_| "AUDI: index truncated at id_len".to_string())?;
            let id_len = u16::from_le_bytes(len_buf) as usize;
            let mut id_buf = vec![0u8; id_len];
            r.read_exact(&mut id_buf).map_err(|_| "AUDI: index truncated at id".to_string())?;
            let id = String::from_utf8(id_buf).map_err(|_| "AUDI: invalid UTF-8 in id".to_string())?;
            let mut tail = [0u8; FIXED_ENTRY_TAIL];
            r.read_exact(&mut tail).map_err(|_| "AUDI: index truncated at entry fields".to_string())?;
            pos += 2 + id_len as u64 + FIXED_ENTRY_TAIL as u64;

            let codec = Codec::from_byte(tail[0])?;
            let channels = tail[1];
            let reserved = u16::from_le_bytes([tail[2], tail[3]]);
            if reserved != 0 {
                return Err(format!("AUDI: entry `{id}` has non-zero reserved field {reserved}"));
            }
            let sample_rate = u32::from_le_bytes(tail[4..8].try_into().unwrap());
            let total_samples = u64::from_le_bytes(tail[8..16].try_into().unwrap());
            let loop_start = u64::from_le_bytes(tail[16..24].try_into().unwrap());
            let loop_end = u64::from_le_bytes(tail[24..32].try_into().unwrap());
            let volume = f32::from_le_bytes(tail[32..36].try_into().unwrap());
            let data_offset = u64::from_le_bytes(tail[36..44].try_into().unwrap());
            let data_len = u64::from_le_bytes(tail[44..52].try_into().unwrap());

            validate_fields(&id, codec, channels, sample_rate, total_samples, loop_start, loop_end, volume, data_len)?;
            if !seen.insert(id.clone()) {
                return Err(format!("AUDI: duplicate id `{id}`"));
            }
            entries.push(EntryMeta { id, codec, channels, sample_rate, total_samples, loop_start, loop_end, volume, data_offset, data_len });
        }
        for e in &entries {
            let end = e.data_offset.checked_add(e.data_len).ok_or("AUDI: data range overflow")?;
            if e.data_offset < pos || end > section_len {
                return Err(format!("AUDI: entry `{}` data range {}..{} out of bounds ({}..{})", e.id, e.data_offset, end, pos, section_len));
            }
        }
        Ok(AudioIndex { entries })
    }

    pub fn get(&self, id: &str) -> Option<&EntryMeta> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn counts(&self) -> (usize, usize) {
        let opus = self.entries.iter().filter(|e| e.codec == Codec::OggOpus).count();
        let pcm = self.entries.iter().filter(|e| e.codec == Codec::Pcm16).count();
        (opus, pcm)
    }

    pub fn total_payload_bytes(&self) -> u64 {
        self.entries.iter().map(|e| e.data_len).sum()
    }
}

/// Random-access reader for an `AUDI` section inside a `sunpetal.data` file.
pub struct AudioReader {
    file: File,
    section_offset: u64,
    pub index: AudioIndex,
}

impl AudioReader {
    /// Opens the first `AUDI` section of a `sunpetal.data` container without loading payloads.
    pub fn open_container(path: &Path) -> Result<Option<AudioReader>, String> {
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
                let index = AudioIndex::read_from_reader(&mut f, off, len)?;
                return Ok(Some(AudioReader { file: f, section_offset: off, index }));
            }
        }
        Ok(None)
    }

    /// Reads the raw payload bytes of one track by id.
    pub fn read_payload(&mut self, id: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(meta) = self.index.get(id).cloned() else {
            return Ok(None);
        };
        self.file.seek(SeekFrom::Start(self.section_offset + meta.data_offset)).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; meta.data_len as usize];
        self.file.read_exact(&mut buf).map_err(|e| e.to_string())?;
        Ok(Some(buf))
    }
}

/// Encodes interleaved 16-bit signed LE PCM samples to an Ogg Opus stream via `ffmpeg` (`libopus`).
pub fn encode_ogg_opus_via_ffmpeg(samples: &[i16], sample_rate: u32, channels: u8, bitrate_kbps: u32) -> Result<Vec<u8>, String> {
    if channels != 1 && channels != 2 {
        return Err(format!("AUDI: unsupported channel count {channels}"));
    }
    if sample_rate == 0 || bitrate_kbps == 0 {
        return Err("AUDI: sample_rate and bitrate_kbps must be > 0".into());
    }
    let mut child = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "s16le",
            "-ar",
            &sample_rate.to_string(),
            "-ac",
            &channels.to_string(),
            "-i",
            "pipe:0",
            "-c:a",
            "libopus",
            "-b:a",
            &format!("{bitrate_kbps}k"),
            "-vbr",
            "on",
            "-f",
            "opus",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to launch ffmpeg: {e}"))?;

    let mut stdin = child.stdin.take().ok_or("ffmpeg stdin unavailable")?;
    let mut pcm_bytes = Vec::with_capacity(samples.len() * 2);
    for &s in samples {
        pcm_bytes.extend_from_slice(&s.to_le_bytes());
    }
    let writer = std::thread::spawn(move || -> std::io::Result<()> {
        stdin.write_all(&pcm_bytes)?;
        stdin.flush()?;
        Ok(())
    });

    let output = child.wait_with_output().map_err(|e| format!("ffmpeg wait failed: {e}"))?;
    let write_res = writer.join().map_err(|_| "ffmpeg writer thread panicked".to_string())?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("ffmpeg libopus failed ({}): {}", output.status, stderr.trim()));
    }
    write_res.map_err(|e| format!("ffmpeg stdin write failed: {e}"))?;
    if !output.stdout.starts_with(b"OggS") {
        return Err("ffmpeg did not produce an Ogg Opus stream".into());
    }
    Ok(output.stdout)
}

/// Unique PS2 BGM track identifiers (`"pcm0:21"`, etc.) parsed from `data/ult/audio_map.tsv`.
pub fn parse_audio_map_tracks(tsv: &str) -> Result<Vec<String>, String> {
    let mut seen = BTreeSet::new();
    for (idx, raw) in tsv.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 2 {
            return Err(format!("audio_map.tsv line {}: expected 2 columns", idx + 1));
        }
        seen.insert(cols[1].trim().to_string());
    }
    Ok(seen.into_iter().collect())
}

/// One PS2 SE tone reference parsed from `data/ult/se_map.tsv`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeMapTone {
    pub ps2_se: i32,
    pub vab_bank: usize,
    pub prog: usize,
    pub note: u8,
}

/// Unique PS2 SE tones (`ps2_se` deduplicated) parsed from `data/ult/se_map.tsv`.
pub fn parse_se_map_tones(tsv: &str) -> Result<Vec<SeMapTone>, String> {
    let mut by_se: BTreeMap<i32, SeMapTone> = BTreeMap::new();
    for (idx, raw) in tsv.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 5 {
            return Err(format!("se_map.tsv line {}: expected >= 5 columns", idx + 1));
        }
        let ps2_se: i32 = cols[1].parse().map_err(|_| format!("se_map.tsv line {}: bad ps2_se", idx + 1))?;
        let vab_bank: usize = cols[2].parse().map_err(|_| format!("se_map.tsv line {}: bad vab_bank", idx + 1))?;
        let prog: usize = cols[3].parse().map_err(|_| format!("se_map.tsv line {}: bad prog", idx + 1))?;
        let note: u8 = cols[4].parse().map_err(|_| format!("se_map.tsv line {}: bad note", idx + 1))?;
        by_se.entry(ps2_se).or_insert(SeMapTone { ps2_se, vab_bank, prog, note });
    }
    Ok(by_se.into_values().collect())
}

/// Builds an `AUDI` section from a PS2 ISO using `audio_map.tsv` (BGM PCM -> Ogg Opus) and
/// `se_map.tsv` (SE VAB -> Pcm16). If `include_bgm` is false (e.g. `ffmpeg` missing), only SE
/// tracks are packed.
pub fn build_audio_pack_from_iso<R: Read + Seek>(iso: &mut Iso<R>, audio_map_tsv: &str, se_map_tsv: &str, include_bgm: bool, bgm_bitrate_kbps: u32) -> Result<AudioPack, String> {
    let mut entries = Vec::new();
    if include_bgm {
        let tracks = parse_audio_map_tracks(audio_map_tsv)?;
        let mut pcm_tables: [Option<Vec<pcm::Track>>; 3] = [None, None, None];
        for track_id in tracks {
            let Some((bank_str, idx_str)) = track_id.split_once(':') else {
                continue;
            };
            let bank: usize = match bank_str {
                "pcm0" => 0,
                "pcm1" => 1,
                "pcm2" => 2,
                _ => continue,
            };
            let idx: usize = idx_str.parse().map_err(|_| format!("AUDI: bad track index in `{track_id}`"))?;
            if pcm_tables[bank].is_none() {
                let path = format!("DATA/PCM{bank}.BIN");
                pcm_tables[bank] = Some(pcm::read_tracks(iso, &path)?);
            }
            let table = pcm_tables[bank].as_ref().unwrap();
            let t = table.get(idx).ok_or_else(|| format!("AUDI: track `{track_id}` out of range ({})", table.len()))?;
            let raw = iso.read(t.lba, t.size)?;
            let samples = pcm::deinterleave_adma(&raw);
            let total_samples = (samples.len() / 2) as u64;
            let opus = encode_ogg_opus_via_ffmpeg(&samples, pcm::SAMPLE_RATE, 2, bgm_bitrate_kbps)?;
            entries.push(Entry {
                id: track_id,
                codec: Codec::OggOpus,
                channels: 2,
                sample_rate: 48_000,
                total_samples,
                loop_start: 0,
                loop_end: total_samples,
                volume: 1.0,
                data: opus,
            });
        }
    }

    let se_tones = parse_se_map_tones(se_map_tsv)?;
    if !se_tones.is_empty() {
        let (_, gdb_entry) = iso.files()?.into_iter().find(|(p, _)| p.to_ascii_uppercase().ends_with("GDB.BIN")).ok_or("AUDI: GDB.BIN not found on ISO")?;
        let gdb_raw = iso.read(gdb_entry.lba, gdb_entry.size)?;
        let arch = lf::parse(&gdb_raw)?;
        let banks = vab::parse_lf_banks(&gdb_raw)?;
        for t in se_tones {
            let (vab_bank, _, vb_idx) = banks.get(t.vab_bank).ok_or_else(|| format!("AUDI: VAB bank {} out of range", t.vab_bank))?;
            let vb = arch.data(&gdb_raw, *vb_idx).ok_or_else(|| format!("AUDI: GDB record {} out of range", *vb_idx))?;
            let tone = vab_bank
                .used_tones()
                .find(|x| x.index / 16 == t.prog && x.min_note <= t.note && t.note <= x.max_note)
                .ok_or_else(|| format!("AUDI: se {} has no tone in bank {} prog {} note {}", t.ps2_se, t.vab_bank, t.prog, t.note))?;
            let vag = vab_bank.vag_bytes(vb, tone.vag).ok_or_else(|| format!("AUDI: se {} VAG {} out of range", t.ps2_se, tone.vag))?;
            let samples = vab::decode_vag(vag);
            let mut data = Vec::with_capacity(samples.len() * 2);
            for s in &samples {
                data.extend_from_slice(&s.to_le_bytes());
            }
            entries.push(Entry {
                id: format!("se:{}", t.ps2_se),
                codec: Codec::Pcm16,
                channels: 1,
                sample_rate: vab::SAMPLE_RATE,
                total_samples: samples.len() as u64,
                loop_start: 0,
                loop_end: 0,
                volume: 1.0,
                data,
            });
        }
    }
    Ok(AudioPack { entries })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::Container;
    use std::fs;

    fn sample_pack() -> AudioPack {
        AudioPack {
            entries: vec![
                Entry {
                    id: "pcm0:0".into(),
                    codec: Codec::OggOpus,
                    channels: 2,
                    sample_rate: 48_000,
                    total_samples: 48_000 * 120,
                    loop_start: 48_000 * 5,
                    loop_end: 48_000 * 115,
                    volume: 0.9,
                    data: b"OggS\x00\x02fake-opus-payload".to_vec(),
                },
                Entry {
                    id: "vab:00:03".into(),
                    codec: Codec::Pcm16,
                    channels: 1,
                    sample_rate: 22_050,
                    total_samples: 4,
                    loop_start: 0,
                    loop_end: 0,
                    volume: 1.0,
                    data: vec![0, 0, 1, 0, 2, 0, 3, 0],
                },
            ],
        }
    }

    #[test]
    fn round_trip_encode_decode_and_container_random_access() {
        let pack = sample_pack();
        let bytes = pack.encode().unwrap();
        let decoded = AudioPack::decode(&bytes).unwrap();
        assert_eq!(decoded, pack);

        let mut c = Container::new();
        c.add(TAG, bytes);
        c.set_rom(*b"YHNP", 0x1122_3344);
        let dir = std::env::temp_dir().join(format!("sunpetal-audi-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.spdata");
        c.write(&path).unwrap();

        let mut reader = AudioReader::open_container(&path).unwrap().expect("AUDI section present");
        assert_eq!(reader.index.counts(), (1, 1));
        assert!(reader.index.get("pcm0:0").unwrap().loops());
        assert!(!reader.index.get("vab:00:03").unwrap().loops());
        assert_eq!(reader.read_payload("pcm0:0").unwrap().unwrap(), pack.entries[0].data);
        assert_eq!(reader.read_payload("vab:00:03").unwrap().unwrap(), pack.entries[1].data);
        assert_eq!(reader.read_payload("missing").unwrap(), None);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_malformed_entries_and_corrupted_bytes() {
        // empty id
        let mut bad = sample_pack();
        bad.entries[0].id.clear();
        assert!(bad.encode().is_err());

        // duplicate id
        let mut bad = sample_pack();
        bad.entries[1].id = bad.entries[0].id.clone();
        assert!(bad.encode().is_err());

        // invalid loop range
        let mut bad = sample_pack();
        bad.entries[0].loop_start = 100;
        bad.entries[0].loop_end = 100;
        assert!(bad.encode().is_err());

        // loop_end past total_samples
        let mut bad = sample_pack();
        bad.entries[0].loop_end = bad.entries[0].total_samples + 1;
        assert!(bad.encode().is_err());

        // opus wrong sample rate
        let mut bad = sample_pack();
        bad.entries[0].sample_rate = 44_100;
        assert!(bad.encode().is_err());

        // negative / NaN volume
        let mut bad = sample_pack();
        bad.entries[0].volume = -0.1;
        assert!(bad.encode().is_err());
        bad.entries[0].volume = f32::NAN;
        assert!(bad.encode().is_err());

        // Pcm16 misaligned payload
        let mut bad = sample_pack();
        bad.entries[1].data.push(0);
        assert!(bad.encode().is_err());

        // truncated bytes
        let good = sample_pack().encode().unwrap();
        assert!(AudioPack::decode(&good[..8]).is_err());
        assert!(AudioPack::decode(&good[..good.len() - 1]).is_err());

        // bad magic & bad version
        let mut wrong_magic = good.clone();
        wrong_magic[0] = b'X';
        assert!(AudioPack::decode(&wrong_magic).is_err());
        let mut wrong_ver = good.clone();
        wrong_ver[4] = 99;
        assert!(AudioPack::decode(&wrong_ver).is_err());
    }

    #[test]
    fn ffmpeg_encodes_synthetic_pcm_to_ogg_opus_and_packs_into_audi() {
        if Command::new("ffmpeg").arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_err() {
            return;
        }
        // 1 second of 440 Hz stereo sine wave at 48 kHz
        let mut pcm = Vec::with_capacity(48_000 * 2);
        for i in 0..48_000usize {
            let t = i as f32 / 48_000.0;
            let s = ((t * 440.0 * std::f32::consts::TAU).sin() * 16_000.0) as i16;
            pcm.push(s);
            pcm.push(-s);
        }
        let opus = encode_ogg_opus_via_ffmpeg(&pcm, 48_000, 2, 80).unwrap();
        assert!(opus.starts_with(b"OggS"));
        assert!(opus.windows(8).any(|w| w == b"OpusHead"));
        // 1 second at 80 kbps should be roughly 5-15 KB (vs 192 KB raw PCM)
        assert!(opus.len() < 20_000, "unexpectedly large opus: {} bytes", opus.len());

        let pack = AudioPack {
            entries: vec![Entry {
                id: "test:sine".into(),
                codec: Codec::OggOpus,
                channels: 2,
                sample_rate: 48_000,
                total_samples: 48_000,
                loop_start: 0,
                loop_end: 48_000,
                volume: 1.0,
                data: opus.clone(),
            }],
        };
        let encoded = pack.encode().unwrap();
        let decoded = AudioPack::decode(&encoded).unwrap();
        assert_eq!(decoded.get("test:sine").unwrap().data, opus);
    }

    #[test]
    fn parses_repo_audio_and_se_maps() {
        let bgm = parse_audio_map_tracks(include_str!("../../../data/ult/audio_map.tsv")).unwrap();
        assert!(bgm.len() >= 30, "expected >= 30 unique BGM tracks, got {}", bgm.len());
        assert!(bgm.iter().all(|t| t.starts_with("pcm0:") || t.starts_with("pcm1:") || t.starts_with("pcm2:")));

        let se = parse_se_map_tones(include_str!("../../../data/ult/se_map.tsv")).unwrap();
        assert_eq!(se.len(), 16);
        assert!(se.iter().any(|t| t.ps2_se == 135 && t.vab_bank == 0 && t.prog == 41));
    }
}
