//! Pure-Rust Ogg Opus decoder for `AUDI` replacement tracks (У7.10, `docs/ULTIMATE-IMPORT.md`).
//!
//! Parses RFC 3533 Ogg page framing and RFC 7845 `OpusHead`/`OpusTags` headers, then decodes
//! Opus packets at 48 kHz using `opus-decoder` (pure Rust, MIT OR Apache-2.0, zero C dependencies).
use opus_decoder::OpusDecoder;

/// Opus native output sample rate (RFC 7845).
pub const SAMPLE_RATE: u32 = 48_000;
/// Maximum Opus frame duration is 120 ms = 5760 samples per channel at 48 kHz.
const MAX_FRAME_SAMPLES: usize = 5760;

/// Parsed `OpusHead` metadata (RFC 7845 §5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpusHeader {
    pub channels: u8,
    pub pre_skip: u16,
    pub output_gain_q8: i16,
}

/// Streaming Ogg packet reader over an owned in-memory byte buffer (RFC 3533).
struct OggPackets {
    data: Vec<u8>,
    pos: usize,
    body_start: usize,
    body_end: usize,
    body_pos: usize,
    seg_start: usize,
    seg_end: usize,
    seg_idx: usize,
    pending: Vec<u8>,
}

impl OggPackets {
    fn new(data: Vec<u8>) -> Self {
        Self { data, pos: 0, body_start: 0, body_end: 0, body_pos: 0, seg_start: 0, seg_end: 0, seg_idx: 0, pending: Vec::new() }
    }

    fn reset(&mut self) {
        self.pos = 0;
        self.body_start = 0;
        self.body_end = 0;
        self.body_pos = 0;
        self.seg_start = 0;
        self.seg_end = 0;
        self.seg_idx = 0;
        self.pending.clear();
    }

    fn next_page(&mut self) -> Result<bool, String> {
        if self.pos >= self.data.len() {
            return Ok(false);
        }
        let h = self.data.get(self.pos..self.pos + 27).ok_or("ogg: truncated page header")?;
        if &h[..4] != b"OggS" {
            return Err("ogg: missing OggS capture pattern".into());
        }
        if h[4] != 0 {
            return Err(format!("ogg: unsupported stream structure version {}", h[4]));
        }
        let n_seg = h[26] as usize;
        let seg_start = self.pos + 27;
        let seg_end = seg_start + n_seg;
        let segments = self.data.get(seg_start..seg_end).ok_or("ogg: truncated segment table")?;
        let body_len: usize = segments.iter().map(|&b| b as usize).sum();
        let body_start = seg_end;
        let body_end = body_start + body_len;
        self.data.get(body_start..body_end).ok_or("ogg: truncated page body")?;

        self.pos = body_end;
        self.body_start = body_start;
        self.body_end = body_end;
        self.body_pos = 0;
        self.seg_start = seg_start;
        self.seg_end = seg_end;
        self.seg_idx = 0;
        Ok(true)
    }

    /// Reads the next complete Ogg packet, reassembling segments across page boundaries.
    fn next_packet(&mut self) -> Result<Option<Vec<u8>>, String> {
        self.pending.clear();
        loop {
            while self.seg_idx >= self.seg_end - self.seg_start {
                if !self.next_page()? {
                    return if self.pending.is_empty() { Ok(None) } else { Err("ogg: truncated packet at EOF".into()) };
                }
            }
            let lacing = self.data[self.seg_start + self.seg_idx] as usize;
            self.seg_idx += 1;
            let seg_start = self.body_start + self.body_pos;
            let seg_end = seg_start + lacing;
            if seg_end > self.body_end {
                return Err("ogg: segment past page body".into());
            }
            self.body_pos += lacing;
            self.pending.extend_from_slice(&self.data[seg_start..seg_end]);
            if lacing < 255 {
                return Ok(Some(std::mem::take(&mut self.pending)));
            }
        }
    }
}

fn parse_opus_head(pkt: &[u8]) -> Result<OpusHeader, String> {
    if pkt.len() < 19 || &pkt[..8] != b"OpusHead" {
        return Err("opus: missing OpusHead header".into());
    }
    let version = pkt[8];
    if version >> 4 != 0 {
        return Err(format!("opus: unsupported OpusHead version {version}"));
    }
    let channels = pkt[9];
    if channels != 1 && channels != 2 {
        return Err(format!("opus: unsupported channel count {channels}"));
    }
    let pre_skip = u16::from_le_bytes([pkt[10], pkt[11]]);
    let output_gain_q8 = i16::from_le_bytes([pkt[16], pkt[17]]);
    let mapping_family = pkt[18];
    if mapping_family != 0 {
        return Err(format!("opus: unsupported channel mapping family {mapping_family}"));
    }
    Ok(OpusHeader { channels, pre_skip, output_gain_q8 })
}

/// Streaming Ogg Opus decoder over an owned in-memory Ogg Opus byte stream.
pub struct OggOpusDecoder {
    packets: OggPackets,
    header: OpusHeader,
    decoder: OpusDecoder,
    skip_remaining: usize,
    gain_scale: f32,
    scratch: Vec<i16>,
}

impl OggOpusDecoder {
    pub fn new(bytes: &[u8]) -> Result<Self, String> {
        let mut packets = OggPackets::new(bytes.to_vec());
        let head_pkt = packets.next_packet()?.ok_or("opus: empty Ogg stream")?;
        let header = parse_opus_head(&head_pkt)?;
        let tags_pkt = packets.next_packet()?.ok_or("opus: missing OpusTags header")?;
        if tags_pkt.len() < 8 || &tags_pkt[..8] != b"OpusTags" {
            return Err("opus: expected OpusTags packet".into());
        }
        let decoder = OpusDecoder::new(SAMPLE_RATE, usize::from(header.channels)).map_err(|e| format!("opus init: {e:?}"))?;
        let gain_scale = if header.output_gain_q8 == 0 { 1.0 } else { 10.0_f32.powf(f32::from(header.output_gain_q8) / (256.0 * 20.0)) };
        let scratch = vec![0i16; MAX_FRAME_SAMPLES * usize::from(header.channels)];
        packets.reset();
        let mut dec = Self { packets, header, decoder, skip_remaining: usize::from(header.pre_skip), gain_scale, scratch };
        dec.skip_headers()?;
        Ok(dec)
    }

    fn skip_headers(&mut self) -> Result<(), String> {
        let head_pkt = self.packets.next_packet()?.ok_or("opus: empty Ogg stream")?;
        let _ = parse_opus_head(&head_pkt)?;
        let tags_pkt = self.packets.next_packet()?.ok_or("opus: missing OpusTags header")?;
        if tags_pkt.len() < 8 || &tags_pkt[..8] != b"OpusTags" {
            return Err("opus: expected OpusTags packet".into());
        }
        Ok(())
    }

    /// Rewinds the stream to the beginning (for seamless looping).
    pub fn reset(&mut self) -> Result<(), String> {
        self.packets.reset();
        self.decoder = OpusDecoder::new(SAMPLE_RATE, usize::from(self.header.channels)).map_err(|e| format!("opus init: {e:?}"))?;
        self.skip_remaining = usize::from(self.header.pre_skip);
        self.skip_headers()
    }

    pub fn header(&self) -> OpusHeader {
        self.header
    }

    /// Decodes the next Opus packet and appends interleaved 48 kHz `i16` samples to `out`.
    /// Returns the number of PCM frames per channel appended (0 on EOF).
    pub fn next_frame(&mut self, out: &mut Vec<i16>) -> Result<usize, String> {
        let ch = usize::from(self.header.channels);
        loop {
            let Some(pkt) = self.packets.next_packet()? else {
                return Ok(0);
            };
            if pkt.is_empty() {
                continue;
            }
            let decoded_frames = self.decoder.decode(&pkt, &mut self.scratch, false).map_err(|e| format!("opus decode: {e:?}"))?;
            let skip = self.skip_remaining.min(decoded_frames);
            self.skip_remaining -= skip;
            let keep = decoded_frames - skip;
            if keep == 0 {
                continue;
            }
            let slice = &self.scratch[skip * ch..decoded_frames * ch];
            if (self.gain_scale - 1.0).abs() < 1e-6 {
                out.extend_from_slice(slice);
            } else {
                let g = self.gain_scale;
                out.extend(slice.iter().map(|&s| (f32::from(s) * g).clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16));
            }
            return Ok(keep);
        }
    }

    /// Decodes an entire Ogg Opus stream into 48 kHz interleaved `i16` samples.
    pub fn decode_all(bytes: &[u8]) -> Result<(OpusHeader, Vec<i16>), String> {
        let mut dec = OggOpusDecoder::new(bytes)?;
        let header = dec.header();
        let mut out = Vec::new();
        while dec.next_frame(&mut out)? > 0 {}
        Ok((header, out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};
    use sunpetal_data::audio::{encode_ogg_opus_via_ffmpeg, AudioPack, Codec, Entry};

    #[test]
    fn rejects_invalid_ogg_opus_streams() {
        assert!(OggOpusDecoder::new(b"").is_err());
        assert!(OggOpusDecoder::new(b"not ogg data at all").is_err());
        assert!(OggOpusDecoder::new(b"OggS\x00").is_err());
    }

    #[test]
    fn decodes_ffmpeg_ogg_opus_from_audi_section() {
        if Command::new("ffmpeg").arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_err() {
            return;
        }
        // 1 second of 440 Hz anti-phase stereo sine wave at 48 kHz
        let frames = 48_000usize;
        let mut pcm = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let t = i as f32 / SAMPLE_RATE as f32;
            let s = ((t * 440.0 * std::f32::consts::TAU).sin() * 16_000.0) as i16;
            pcm.push(s);
            pcm.push(-s);
        }
        let opus_bytes = encode_ogg_opus_via_ffmpeg(&pcm, SAMPLE_RATE, 2, 80).unwrap();

        // Round-trip through the AUDI section container format
        let pack = AudioPack {
            entries: vec![Entry {
                id: "test:sine".into(),
                codec: Codec::OggOpus,
                channels: 2,
                sample_rate: SAMPLE_RATE,
                total_samples: frames as u64,
                loop_start: 0,
                loop_end: frames as u64,
                volume: 1.0,
                data: opus_bytes,
            }],
        };
        let encoded = pack.encode().unwrap();
        let decoded_pack = AudioPack::decode(&encoded).unwrap();
        let entry = decoded_pack.get("test:sine").unwrap();

        let (header, decoded) = OggOpusDecoder::decode_all(&entry.data).unwrap();
        assert_eq!(header.channels, 2);
        let decoded_frames = decoded.len() / 2;
        assert!(decoded_frames >= frames && decoded_frames <= frames + 960, "unexpected decoded frame count: {decoded_frames} (expected ~{frames})");

        // Verify strong stereo signal and anti-phase (L ≈ -R) in the middle 0.5 s
        let mid_start = 12_000;
        let mid_end = 36_000;
        let mut sum_ll = 0.0f64;
        let mut sum_rr = 0.0f64;
        let mut sum_lr = 0.0f64;
        for i in mid_start..mid_end {
            let l = f64::from(decoded[i * 2]);
            let r = f64::from(decoded[i * 2 + 1]);
            sum_ll += l * l;
            sum_rr += r * r;
            sum_lr += l * r;
        }
        let rms_l = (sum_ll / (mid_end - mid_start) as f64).sqrt();
        let corr = sum_lr / (sum_ll.sqrt() * sum_rr.sqrt());
        assert!(rms_l > 8_000.0, "decoded signal too quiet: rms_l={rms_l}");
        assert!(corr < -0.95, "expected anti-phase stereo correlation < -0.95, got {corr}");
    }
}
