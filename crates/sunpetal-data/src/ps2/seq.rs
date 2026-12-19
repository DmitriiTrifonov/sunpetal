//! PS2 PsyQ SEQ (`pQES`) parser and VAB synthesizer (`GDB.BIN` records 67..=80; У7.5).
//!
//! Format verified against `sunpetal-ee` (`notes/formats/seq.md`, `tools/seq.py`, F-177/F-178):
//! - 15-byte header: `pQES`, u32 BE version (=1), u16 BE resolution (480 PPQN), u24 BE tempo (us),
//!   u8 time-signature numerator, u8 time-signature denominator (2^den).
//! - Event stream starting at offset 0x0F: `[delta VLQ][event]`, MIDI running status including
//!   meta `0xFF` running status; `FF 51 <3 bytes>` tempo has no length byte; `FF 2F 00` ends track.
use crate::ps2::{lf, vab};
use std::collections::HashMap;

pub const SEQ_FIRST_RECORD: usize = 67;
pub const SEQ_COUNT: usize = 14;
pub const VAB_TABLE_OFFSET: usize = 0x40 + 0x9B0;
pub const DEFAULT_VAB_TABLE: [usize; SEQ_COUNT] = [0, 0, 0, 0, 0, 0, 0, 0, 15, 19, 22, 24, 20, 32];
pub const SAMPLE_RATE: u32 = vab::SAMPLE_RATE;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub version: u32,
    pub resolution: u16,
    pub tempo_us: u32,
    pub ts_num: u8,
    pub ts_den: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventKind {
    NoteOff { ch: u8, note: u8, vel: u8 },
    NoteOn { ch: u8, note: u8, vel: u8 },
    PolyAftertouch { ch: u8, note: u8, pressure: u8 },
    ControlChange { ch: u8, cc: u8, val: u8 },
    ProgramChange { ch: u8, prog: u8 },
    ChannelAftertouch { ch: u8, pressure: u8 },
    PitchBend { ch: u8, value: u16 },
    Tempo(u32),
    EndOfTrack,
    Meta { kind: u8, data: Vec<u8> },
    SysEx { status: u8, data: Vec<u8> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub delta: u32,
    pub kind: EventKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seq {
    pub header: Header,
    pub events: Vec<Event>,
    pub byte_len: usize,
}

fn read_vlq(data: &[u8], pos: &mut usize) -> Result<u32, String> {
    let mut val = 0u32;
    for _ in 0..5 {
        let &b = data.get(*pos).ok_or_else(|| format!("truncated VLQ at {:#x}", *pos))?;
        *pos += 1;
        val = (val << 7) | u32::from(b & 0x7F);
        if (b & 0x80) == 0 {
            return Ok(val);
        }
    }
    Err(format!("VLQ overflow near {:#x}", *pos))
}

fn write_vlq(out: &mut Vec<u8>, mut val: u32) {
    let mut tmp = [0u8; 5];
    let mut n = 0usize;
    tmp[n] = (val & 0x7F) as u8;
    n += 1;
    val >>= 7;
    while val != 0 {
        tmp[n] = ((val & 0x7F) as u8) | 0x80;
        n += 1;
        val >>= 7;
    }
    for i in (0..n).rev() {
        out.push(tmp[i]);
    }
}

impl Seq {
    /// Parses a `pQES` sequence record.
    pub fn parse(data: &[u8]) -> Result<Self, String> {
        if data.len() < 15 || &data[..4] != b"pQES" {
            return Err("not a pQES sequence".into());
        }
        let header = Header {
            version: u32::from_be_bytes([data[4], data[5], data[6], data[7]]),
            resolution: u16::from_be_bytes([data[8], data[9]]),
            tempo_us: ((data[10] as u32) << 16) | ((data[11] as u32) << 8) | (data[12] as u32),
            ts_num: data[13],
            ts_den: data[14],
        };
        if header.version != 1 {
            return Err(format!("unsupported SEQ version {}", header.version));
        }
        if header.resolution == 0 {
            return Err("SEQ resolution is zero".into());
        }

        let mut pos = 15usize;
        let mut status = 0u8;
        let mut events = Vec::new();
        let mut delta = read_vlq(data, &mut pos)?;

        while pos < data.len() {
            let b = data[pos];
            if b == 0xFF || (status == 0xFF && b < 0x80) {
                let meta_type = if b == 0xFF {
                    pos += 1;
                    let &t = data.get(pos).ok_or_else(|| format!("truncated meta type at {pos:#x}"))?;
                    pos += 1;
                    t
                } else {
                    pos += 1;
                    b
                };
                status = 0xFF;
                match meta_type {
                    0x2F => {
                        if pos >= data.len() {
                            return Err("truncated FF 2F end-of-track".into());
                        }
                        events.push(Event { delta, kind: EventKind::EndOfTrack });
                        return Ok(Seq { header, events, byte_len: data.len() });
                    }
                    0x51 => {
                        if pos + 3 > data.len() {
                            return Err(format!("truncated tempo meta at {pos:#x}"));
                        }
                        let tempo = ((data[pos] as u32) << 16) | ((data[pos + 1] as u32) << 8) | (data[pos + 2] as u32);
                        pos += 3;
                        events.push(Event { delta, kind: EventKind::Tempo(tempo) });
                    }
                    other => {
                        let len = read_vlq(data, &mut pos)? as usize;
                        let payload = data.get(pos..pos + len).ok_or_else(|| format!("truncated meta {other:#x} at {pos:#x}"))?.to_vec();
                        pos += len;
                        events.push(Event { delta, kind: EventKind::Meta { kind: other, data: payload } });
                    }
                }
            } else if b == 0xF0 || b == 0xF7 {
                pos += 1;
                let len = read_vlq(data, &mut pos)? as usize;
                let payload = data.get(pos..pos + len).ok_or_else(|| format!("truncated sysex at {pos:#x}"))?.to_vec();
                pos += len;
                status = 0xFF;
                events.push(Event { delta, kind: EventKind::SysEx { status: b, data: payload } });
            } else {
                if b >= 0x80 {
                    status = b;
                    pos += 1;
                } else if status == 0 || status == 0xFF {
                    return Err(format!("data byte {b:#x} without channel status at {pos:#x}"));
                }
                let ch = status & 0x0F;
                let kind = match status & 0xF0 {
                    0x80 => {
                        if pos + 2 > data.len() {
                            return Err(format!("truncated note-off at {pos:#x}"));
                        }
                        let (note, vel) = (data[pos], data[pos + 1]);
                        pos += 2;
                        EventKind::NoteOff { ch, note, vel }
                    }
                    0x90 => {
                        if pos + 2 > data.len() {
                            return Err(format!("truncated note-on at {pos:#x}"));
                        }
                        let (note, vel) = (data[pos], data[pos + 1]);
                        pos += 2;
                        EventKind::NoteOn { ch, note, vel }
                    }
                    0xA0 => {
                        if pos + 2 > data.len() {
                            return Err(format!("truncated aftertouch at {pos:#x}"));
                        }
                        let (note, pressure) = (data[pos], data[pos + 1]);
                        pos += 2;
                        EventKind::PolyAftertouch { ch, note, pressure }
                    }
                    0xB0 => {
                        if pos + 2 > data.len() {
                            return Err(format!("truncated CC at {pos:#x}"));
                        }
                        let (cc, val) = (data[pos], data[pos + 1]);
                        pos += 2;
                        EventKind::ControlChange { ch, cc, val }
                    }
                    0xC0 => {
                        let &prog = data.get(pos).ok_or_else(|| format!("truncated program-change at {pos:#x}"))?;
                        pos += 1;
                        EventKind::ProgramChange { ch, prog }
                    }
                    0xD0 => {
                        let &pressure = data.get(pos).ok_or_else(|| format!("truncated ch-aftertouch at {pos:#x}"))?;
                        pos += 1;
                        EventKind::ChannelAftertouch { ch, pressure }
                    }
                    0xE0 => {
                        if pos + 2 > data.len() {
                            return Err(format!("truncated pitch-bend at {pos:#x}"));
                        }
                        let value = u16::from(data[pos] & 0x7F) | (u16::from(data[pos + 1] & 0x7F) << 7);
                        pos += 2;
                        EventKind::PitchBend { ch, value }
                    }
                    other => return Err(format!("unexpected status {other:#x} at {pos:#x}")),
                };
                events.push(Event { delta, kind });
            }
            delta = read_vlq(data, &mut pos)?;
        }

        Err("EOF without FF 2F 00".into())
    }

    /// Total length in MIDI ticks.
    pub fn duration_ticks(&self) -> u64 {
        self.events.iter().map(|e| u64::from(e.delta)).sum()
    }

    /// Total length in seconds, honoring all tempo changes.
    pub fn duration_seconds(&self) -> f64 {
        let mut secs = 0.0f64;
        let mut tempo = f64::from(self.header.tempo_us);
        let res = f64::from(self.header.resolution.max(1));
        for e in &self.events {
            secs += f64::from(e.delta) * tempo / res / 1_000_000.0;
            if let EventKind::Tempo(t) = e.kind {
                tempo = f64::from(t);
            }
        }
        secs
    }

    /// Tempo map as `(tick, tempo_us)` pairs, starting with the header tempo at tick 0.
    pub fn tempos(&self) -> Vec<(u64, u32)> {
        let mut out = vec![(0, self.header.tempo_us)];
        let mut tick = 0u64;
        for e in &self.events {
            tick += u64::from(e.delta);
            if let EventKind::Tempo(t) = e.kind {
                out.push((tick, t));
            }
        }
        out
    }

    /// Exports the sequence as a Standard MIDI File (SMF type 1, single track).
    pub fn to_smf(&self) -> Vec<u8> {
        let mut trk = Vec::new();
        if (1..=32).contains(&self.header.ts_num) && (1..=8).contains(&self.header.ts_den) {
            write_vlq(&mut trk, 0);
            trk.extend_from_slice(&[0xFF, 0x58, 0x04, self.header.ts_num, self.header.ts_den, 24, 8]);
        }
        for e in &self.events {
            write_vlq(&mut trk, e.delta);
            match &e.kind {
                EventKind::NoteOff { ch, note, vel } => trk.extend_from_slice(&[0x80 | ch, *note, *vel]),
                EventKind::NoteOn { ch, note, vel } => trk.extend_from_slice(&[0x90 | ch, *note, *vel]),
                EventKind::PolyAftertouch { ch, note, pressure } => trk.extend_from_slice(&[0xA0 | ch, *note, *pressure]),
                EventKind::ControlChange { ch, cc, val } => trk.extend_from_slice(&[0xB0 | ch, *cc, *val]),
                EventKind::ProgramChange { ch, prog } => trk.extend_from_slice(&[0xC0 | ch, *prog]),
                EventKind::ChannelAftertouch { ch, pressure } => trk.extend_from_slice(&[0xD0 | ch, *pressure]),
                EventKind::PitchBend { ch, value } => {
                    trk.extend_from_slice(&[0xE0 | ch, (*value & 0x7F) as u8, ((*value >> 7) & 0x7F) as u8]);
                }
                EventKind::Tempo(t) => {
                    trk.extend_from_slice(&[0xFF, 0x51, 0x03, (*t >> 16) as u8, ((*t >> 8) & 0xFF) as u8, (*t & 0xFF) as u8]);
                }
                EventKind::EndOfTrack => {
                    trk.extend_from_slice(&[0xFF, 0x2F, 0x00]);
                    break;
                }
                EventKind::Meta { kind, data } => {
                    trk.extend_from_slice(&[0xFF, *kind]);
                    write_vlq(&mut trk, data.len() as u32);
                    trk.extend_from_slice(data);
                }
                EventKind::SysEx { status, data } => {
                    trk.push(*status);
                    write_vlq(&mut trk, data.len() as u32);
                    trk.extend_from_slice(data);
                }
            }
        }
        let mut out = Vec::with_capacity(14 + 8 + trk.len());
        out.extend_from_slice(b"MThd");
        out.extend_from_slice(&6u32.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes()); // format 1
        out.extend_from_slice(&1u16.to_be_bytes()); // 1 track
        out.extend_from_slice(&self.header.resolution.to_be_bytes());
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&(trk.len() as u32).to_be_bytes());
        out.extend_from_slice(&trk);
        out
    }
}

/// Reads the 14-entry `seq_id -> vab_id` table from record 0 of `GDB.BIN`.
pub fn vab_table_from_gdb(raw: &[u8]) -> Result<Vec<usize>, String> {
    let arch = lf::parse(raw)?;
    let rec0 = arch.data(raw, 0).ok_or("missing GDB#0 record")?;
    let slice = rec0.get(VAB_TABLE_OFFSET..VAB_TABLE_OFFSET + SEQ_COUNT).ok_or("GDB#0 too short for seq->vab table")?;
    Ok(slice.iter().map(|&b| usize::from(b)).collect())
}

/// Parses all 14 `pQES` sequences from `GDB.BIN` along with their `vab_id`.
pub fn parse_gdb_seqs(raw: &[u8]) -> Result<Vec<(Seq, usize)>, String> {
    let arch = lf::parse(raw)?;
    let vabs = vab_table_from_gdb(raw)?;
    let mut out = Vec::with_capacity(SEQ_COUNT);
    for (i, &vab_id) in vabs.iter().enumerate() {
        let rec = arch.data(raw, SEQ_FIRST_RECORD + i).ok_or_else(|| format!("missing GDB#{} record", SEQ_FIRST_RECORD + i))?;
        let seq = Seq::parse(rec).map_err(|e| format!("SEQ {i} (GDB#{}): {e}", SEQ_FIRST_RECORD + i))?;
        out.push((seq, vab_id));
    }
    Ok(out)
}

// --- Mini VAB synthesizer ---

#[derive(Clone, Copy)]
struct ChannelState {
    prog: u8,
    vol: u8,
    expr: u8,
    pan: u8,
    bend_semitones: f64,
    sustain: bool,
}

impl Default for ChannelState {
    fn default() -> Self {
        Self { prog: 0, vol: 127, expr: 127, pan: 64, bend_semitones: 0.0, sustain: false }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EnvStage {
    Attack,
    Decay,
    Sustain,
    Release,
    Done,
}

#[derive(Clone, Copy)]
struct Envelope {
    stage: EnvStage,
    level: f32,
    attack_inc: f32,
    decay_mul: f32,
    sustain_level: f32,
    sustain_mul: f32,
    release_mul: f32,
}

impl Envelope {
    fn from_adsr(adsr1: u16, adsr2: u16, sample_rate: u32) -> Self {
        let sr = sample_rate.max(1) as f32;
        let spu_scale = sr / 44_100.0;

        let atk_shift = u32::from((adsr1 >> 10) & 0x1F);
        let atk_step = 7u32.saturating_sub(u32::from((adsr1 >> 8) & 0x03)).max(4);
        let atk_samples = spu_sweep_samples(atk_shift, atk_step) * spu_scale;
        let attack_inc = (1.0 / atk_samples.max(1.0)).clamp(1e-6, 1.0);

        let dec_shift = u32::from((adsr1 >> 4) & 0x0F);
        let dec_samples = spu_exp_samples(dec_shift) * spu_scale;
        let decay_mul = (-6.9 / dec_samples.max(1.0)).exp();

        let sustain_level = (f32::from((adsr1 & 0x0F) + 1) / 16.0).clamp(0.0625, 1.0);

        let sus_shift = u32::from((adsr2 >> 8) & 0x1F);
        let sus_dec = ((adsr2 >> 13) & 1) != 0;
        let sustain_mul = if !sus_dec || sus_shift >= 31 {
            1.0
        } else {
            let sus_samples = spu_exp_samples(sus_shift) * spu_scale;
            (-6.9 / sus_samples.max(1.0)).exp()
        };

        let rel_shift = u32::from(adsr2 & 0x1F);
        let rel_samples = spu_exp_samples(rel_shift.min(26)) * spu_scale;
        let release_mul = (-6.9 / rel_samples.max(8.0)).exp();

        Self { stage: EnvStage::Attack, level: 0.0, attack_inc, decay_mul, sustain_level, sustain_mul, release_mul }
    }

    fn note_off(&mut self) {
        if self.stage != EnvStage::Done {
            self.stage = EnvStage::Release;
        }
    }

    #[inline]
    fn next(&mut self) -> f32 {
        match self.stage {
            EnvStage::Attack => {
                self.level += self.attack_inc;
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = EnvStage::Decay;
                }
            }
            EnvStage::Decay => {
                self.level *= self.decay_mul;
                if self.level <= self.sustain_level {
                    self.level = self.sustain_level;
                    self.stage = EnvStage::Sustain;
                }
            }
            EnvStage::Sustain => {
                self.level *= self.sustain_mul;
                if self.level < 1e-4 {
                    self.level = 0.0;
                    self.stage = EnvStage::Done;
                }
            }
            EnvStage::Release => {
                self.level *= self.release_mul;
                if self.level < 1e-4 {
                    self.level = 0.0;
                    self.stage = EnvStage::Done;
                }
            }
            EnvStage::Done => {}
        }
        self.level
    }
}

/// Approximate SPU linear sweep length in 44.1 kHz samples (0 -> 32767).
fn spu_sweep_samples(shift: u32, step: u32) -> f32 {
    if shift <= 11 {
        let rate = (step << (11 - shift)) as f32;
        32_768.0 / rate.max(1.0)
    } else {
        let cycles = 1u64.checked_shl((shift - 11).min(20)).unwrap_or(1 << 20) as f32;
        32_768.0 * cycles / (step as f32).max(1.0)
    }
}

/// Approximate SPU exponential decay/release length in 44.1 kHz samples (~-60 dB).
fn spu_exp_samples(shift: u32) -> f32 {
    // SPU hardware steps by ~8 at shift 0, halving every shift increment.
    let base = 16.0 * (1u64.checked_shl(shift.min(24)).unwrap_or(1 << 24) as f32);
    base.clamp(16.0, 44_100.0 * 30.0)
}

struct DecodedVag {
    samples: Vec<i16>,
    loop_range: Option<(usize, usize)>,
}

struct Voice {
    ch: u8,
    note: u8,
    vag_id: u16,
    pos: f64,
    base_note: f64,
    base_gain: f32,
    tone_pan: f32,
    env: Envelope,
    sustain_held: bool,
    age: u64,
}

const MAX_VOICES: usize = 64;

/// Renders a `pQES` sequence through its paired `Vab` bank into interleaved stereo PCM16
/// at `sample_rate` Hz. The output length matches `seq.duration_seconds()` to the nearest frame.
pub fn render(seq: &Seq, vab_bank: &vab::Vab, vb: &[u8], sample_rate: u32) -> Vec<i16> {
    let total_frames = (seq.duration_seconds() * f64::from(sample_rate)).round() as usize;
    if total_frames == 0 {
        return Vec::new();
    }

    // Pre-decode all VAGs referenced by used tones.
    let mut vags: HashMap<u16, DecodedVag> = HashMap::new();
    for tone in vab_bank.used_tones() {
        if let std::collections::hash_map::Entry::Vacant(e) = vags.entry(tone.vag) {
            if let Some(raw) = vab_bank.vag_bytes(vb, tone.vag) {
                let (samples, loop_range) = vab::decode_vag_loop(raw);
                if !samples.is_empty() {
                    e.insert(DecodedVag { samples, loop_range });
                }
            }
        }
    }

    let master_vol = f32::from(vab_bank.header.master_vol.min(127)) / 127.0;
    let sr_ratio = f64::from(vab::SAMPLE_RATE) / f64::from(sample_rate.max(1));
    let mut channels = [ChannelState::default(); 16];
    let mut voices: Vec<Voice> = Vec::with_capacity(MAX_VOICES);
    let mut out = vec![0i16; total_frames * 2];

    let mut cur_frame = 0usize;
    let mut time_secs = 0.0f64;
    let mut tempo = f64::from(seq.header.tempo_us);
    let res = f64::from(seq.header.resolution.max(1));
    let mut age_counter = 0u64;

    let render_span = |start: usize, end: usize, voices: &mut Vec<Voice>, channels: &[ChannelState; 16], out: &mut [i16]| {
        if start >= end {
            return;
        }
        for frame in start..end {
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            for v in voices.iter_mut() {
                if v.env.stage == EnvStage::Done {
                    continue;
                }
                let Some(vag) = vags.get(&v.vag_id) else {
                    v.env.stage = EnvStage::Done;
                    continue;
                };
                let ch = &channels[usize::from(v.ch)];
                let semi = f64::from(v.note) + ch.bend_semitones - v.base_note;
                let step = (semi / 12.0).exp2() * sr_ratio;

                let idx = v.pos as usize;
                let sample = if idx < vag.samples.len() {
                    let s0 = f32::from(vag.samples[idx]);
                    let next_idx = if idx + 1 < vag.samples.len() {
                        idx + 1
                    } else if let Some((ls, _)) = vag.loop_range {
                        ls
                    } else {
                        idx
                    };
                    let s1 = f32::from(vag.samples[next_idx]);
                    let frac = (v.pos - idx as f64) as f32;
                    (s0 + (s1 - s0) * frac) / 32_768.0
                } else {
                    v.env.stage = EnvStage::Done;
                    continue;
                };

                v.pos += step;
                if let Some((ls, le)) = vag.loop_range {
                    let loop_len = (le - ls) as f64;
                    if v.pos >= le as f64 && loop_len > 0.0 {
                        v.pos = ls as f64 + (v.pos - le as f64) % loop_len;
                    }
                } else if (v.pos as usize) >= vag.samples.len() {
                    v.env.stage = EnvStage::Done;
                }

                let env = v.env.next();
                let ch_gain = (f32::from(ch.vol) / 127.0) * (f32::from(ch.expr) / 127.0);
                let amp = sample * env * v.base_gain * ch_gain * 0.35;

                // Combine tone pan and channel pan (centered around 0.5).
                let ch_pan = f32::from(ch.pan.min(127)) / 127.0;
                let pan = (v.tone_pan + ch_pan - 0.5).clamp(0.0, 1.0);
                l += amp * (1.0 - pan).sqrt();
                r += amp * pan.sqrt();
            }
            voices.retain(|v| v.env.stage != EnvStage::Done);

            out[frame * 2] = (l * 32_767.0).clamp(-32_768.0, 32_767.0) as i16;
            out[frame * 2 + 1] = (r * 32_767.0).clamp(-32_768.0, 32_767.0) as i16;
        }
    };

    for e in &seq.events {
        time_secs += f64::from(e.delta) * tempo / res / 1_000_000.0;
        let target_frame = ((time_secs * f64::from(sample_rate)).round() as usize).min(total_frames);
        render_span(cur_frame, target_frame, &mut voices, &channels, &mut out);
        cur_frame = target_frame;

        match &e.kind {
            EventKind::Tempo(t) => tempo = f64::from(*t),
            EventKind::ProgramChange { ch, prog } => {
                channels[usize::from(*ch & 0x0F)].prog = *prog;
            }
            EventKind::ControlChange { ch, cc, val } => {
                let c = &mut channels[usize::from(*ch & 0x0F)];
                match *cc {
                    7 => c.vol = *val & 0x7F,
                    10 => c.pan = *val & 0x7F,
                    11 => c.expr = *val & 0x7F,
                    64 => {
                        let down = *val >= 64;
                        c.sustain = down;
                        if !down {
                            let ch_id = *ch & 0x0F;
                            for v in &mut voices {
                                if v.ch == ch_id && v.sustain_held {
                                    v.sustain_held = false;
                                    v.env.note_off();
                                }
                            }
                        }
                    }
                    120 => {
                        let ch_id = *ch & 0x0F;
                        voices.retain(|v| v.ch != ch_id);
                    }
                    121 => {
                        c.vol = 127;
                        c.expr = 127;
                        c.pan = 64;
                        c.bend_semitones = 0.0;
                        c.sustain = false;
                    }
                    123 => {
                        let ch_id = *ch & 0x0F;
                        for v in &mut voices {
                            if v.ch == ch_id {
                                v.sustain_held = false;
                                v.env.note_off();
                            }
                        }
                    }
                    _ => {}
                }
            }
            EventKind::PitchBend { ch, value } => {
                // Standard ±2 semitones around center 8192.
                channels[usize::from(*ch & 0x0F)].bend_semitones = (f64::from(*value) - 8192.0) / 8192.0 * 2.0;
            }
            EventKind::NoteOff { ch, note, .. } | EventKind::NoteOn { ch, note, vel: 0 } => {
                let ch_id = *ch & 0x0F;
                let sustain = channels[usize::from(ch_id)].sustain;
                for v in &mut voices {
                    if v.ch == ch_id && v.note == *note && v.env.stage != EnvStage::Release {
                        if sustain {
                            v.sustain_held = true;
                        } else {
                            v.env.note_off();
                        }
                    }
                }
            }
            EventKind::NoteOn { ch, note, vel } => {
                let ch_id = *ch & 0x0F;
                let prog_idx = usize::from(channels[usize::from(ch_id)].prog);
                let prog_attr = vab_bank.programs.get(prog_idx).filter(|p| p.tones > 0);
                let prog_vol = prog_attr.map_or(127, |p| p.vol.min(127));
                let prog_pan = prog_attr.map_or(64, |p| p.pan.min(127));
                let vel_gain = f32::from(*vel & 0x7F) / 127.0;

                for tone in vab_bank.used_tones() {
                    if usize::from(tone.program) != prog_idx {
                        continue;
                    }
                    if *note < tone.min_note || *note > tone.max_note {
                        continue;
                    }
                    if !vags.contains_key(&tone.vag) {
                        continue;
                    }
                    if voices.len() >= MAX_VOICES {
                        // Evict the oldest releasing voice, or oldest overall.
                        if let Some((drop_i, _)) = voices.iter().enumerate().min_by_key(|(_, v)| (v.env.stage != EnvStage::Release, v.age)) {
                            voices.swap_remove(drop_i);
                        }
                    }
                    let base_gain = master_vol * (f32::from(prog_vol) / 127.0) * (f32::from(tone.vol.min(127)) / 127.0) * vel_gain;
                    let tone_pan = ((f32::from(tone.pan.min(127)) + f32::from(prog_pan)) / 254.0).clamp(0.0, 1.0);
                    let base_note = f64::from(tone.center) + f64::from(tone.shift) / 128.0;
                    age_counter += 1;
                    voices.push(Voice {
                        ch: ch_id,
                        note: *note,
                        vag_id: tone.vag,
                        pos: 0.0,
                        base_note,
                        base_gain,
                        tone_pan,
                        env: Envelope::from_adsr(tone.adsr1, tone.adsr2, sample_rate),
                        sustain_held: false,
                        age: age_counter,
                    });
                }
            }
            EventKind::EndOfTrack => break,
            EventKind::PolyAftertouch { .. } | EventKind::ChannelAftertouch { .. } | EventKind::Meta { .. } | EventKind::SysEx { .. } => {}
        }
    }

    render_span(cur_frame, total_frames, &mut voices, &channels, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_seq_bytes() -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(b"pQES");
        d.extend_from_slice(&1u32.to_be_bytes()); // version 1
        d.extend_from_slice(&480u16.to_be_bytes()); // 480 PPQN
        d.extend_from_slice(&[0x07, 0xA1, 0x20]); // 500_000 us (120 BPM)
        d.push(4); // 4/4
        d.push(2);
        // Body:
        // delta 0, FF 51 07 A1 20 (500_000 us), delta 240, running meta 51 03 D0 90 (250_000 us)
        d.extend_from_slice(&[0x00, 0xFF, 0x51, 0x07, 0xA1, 0x20]);
        write_vlq(&mut d, 240);
        d.extend_from_slice(&[0x51, 0x03, 0xD0, 0x90]); // running-status meta tempo = 250_000 us
                                                        // delta 0, ProgramChange ch 0 -> 0
        d.extend_from_slice(&[0x00, 0xC0, 0x00]);
        // delta 0, NoteOn ch 0, note 60, vel 100
        d.extend_from_slice(&[0x00, 0x90, 0x3C, 0x64]);
        // delta 480 (0.25s at 250_000 us), running NoteOn note 60 vel 0 (note-off)
        write_vlq(&mut d, 480);
        d.extend_from_slice(&[0x3C, 0x00]);
        // delta 480 (0.25s), EndOfTrack
        write_vlq(&mut d, 480);
        d.extend_from_slice(&[0xFF, 0x2F, 0x00]);
        d
    }

    fn synthetic_vab_with_tone() -> (vab::Vab, Vec<u8>) {
        // 4 ADPCM blocks with non-zero alternating impulses and loop flags
        let mut vb = vec![0u8; 64];
        for b in 0..4 {
            vb[b * 16] = 0; // filter 0, shift 0 (full scale)
            vb[b * 16 + 1] = match b {
                0 => 0x04, // loop start
                3 => 0x03, // loop repeat + loop end
                _ => 0x00,
            };
            for j in 2..16 {
                vb[b * 16 + j] = if (j & 1) == 0 { 0x6A } else { 0xA6 };
            }
        }
        let mut hdr = vec![0u8; 0x820 + 16 * 0x20 + 2 + 2];
        hdr[..4].copy_from_slice(b"pBAV");
        hdr[0x04..0x06].copy_from_slice(&7u16.to_le_bytes());
        let total = (hdr.len() + vb.len()) as u32;
        hdr[0x0C..0x10].copy_from_slice(&total.to_le_bytes());
        hdr[0x12..0x14].copy_from_slice(&1u16.to_le_bytes()); // nprog = 1
        hdr[0x14..0x16].copy_from_slice(&1u16.to_le_bytes()); // ntone = 1
        hdr[0x16..0x18].copy_from_slice(&1u16.to_le_bytes()); // nvag = 1
        hdr[0x18] = 127; // master_vol
        hdr[0x19] = 64; // master_pan
                        // Program 0: 1 tone, vol 127, pan 64
        hdr[0x20] = 1;
        hdr[0x21] = 127;
        hdr[0x24] = 64;
        // Tone 0: vol 127, pan 64, center 60, min 0, max 127, fast attack + sustain + release, vag 1
        let t = 0x820;
        hdr[t + 2] = 127; // vol
        hdr[t + 3] = 64; // pan
        hdr[t + 4] = 60; // center
        hdr[t + 6] = 0; // min_note
        hdr[t + 7] = 127; // max_note
        hdr[t + 0x0E..t + 0x10].copy_from_slice(&0x00FFu16.to_le_bytes()); // fast attack, full sustain
        hdr[t + 0x10..t + 0x12].copy_from_slice(&0x1F0Au16.to_le_bytes()); // hold sustain, medium release
        hdr[t + 0x16..t + 0x18].copy_from_slice(&1u16.to_le_bytes()); // vag 1
                                                                      // VAG size table: 64 / 8 = 8
        let sz_off = 0x820 + 16 * 0x20 + 2;
        hdr[sz_off..sz_off + 2].copy_from_slice(&8u16.to_le_bytes());
        (vab::Vab::parse(&hdr, &vb).unwrap(), vb)
    }

    #[test]
    fn parse_running_status_meta_tempo_and_smf() {
        let raw = synthetic_seq_bytes();
        let seq = Seq::parse(&raw).unwrap();
        assert_eq!(seq.header.resolution, 480);
        assert_eq!(seq.duration_ticks(), 240 + 480 + 480);
        // 240 ticks @ 500ms/quarter = 0.25s; 960 ticks @ 250ms/quarter = 0.50s => 0.75s
        assert!((seq.duration_seconds() - 0.75).abs() < 1e-6, "dur={}", seq.duration_seconds());
        assert_eq!(seq.tempos(), vec![(0, 500_000), (0, 500_000), (240, 250_000)]);
        let smf = seq.to_smf();
        assert_eq!(&smf[..4], b"MThd");
        assert!(smf.windows(3).any(|w| w == [0xFF, 0x2F, 0x00]));
    }

    #[test]
    fn synthesize_seq_produces_expected_length_and_non_silent_audio() {
        let seq = Seq::parse(&synthetic_seq_bytes()).unwrap();
        let (vab_bank, vb) = synthetic_vab_with_tone();
        let pcm = render(&seq, &vab_bank, &vb, SAMPLE_RATE);
        let expected_frames = (seq.duration_seconds() * f64::from(SAMPLE_RATE)).round() as usize;
        assert_eq!(pcm.len(), expected_frames * 2);
        let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 500, "synthesized SEQ too quiet: peak={peak}");
        // First 0.25s is before NoteOn -> silent
        assert!(pcm[..1000].iter().all(|&s| s == 0));
    }
}
