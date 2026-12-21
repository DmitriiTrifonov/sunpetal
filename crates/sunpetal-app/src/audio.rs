//! The sound device. The unit mixes at 32 728.5 Hz; the device wants its own rate: a ring of
//! stereo samples the machine fills each frame and the device's callback drains, resampled
//! linearly, its speed nudged to keep the ring about a tenth of a second full (the machine runs on
//! the wall clock, the device on its own).
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::opus::OggOpusDecoder;
use sunpetal_data::audio::{AudioReader, Codec, Entry};

pub const SOURCE_RATE: f64 = 32_728.5;
/// Stereo frames the ring should hold (~98 ms).
const TARGET: f64 = 3200.0;
/// Stereo frames buffered before draining starts (~31 ms, ~2 DS frames), avoiding startup underruns.
const PRIME_FRAMES: usize = 1024;

/// A cue being played over the game: where it is in its samples.
struct Voice {
    cue: Arc<crate::uisound::Cue>,
    pos: f64,
}

/// How loud the menu's blips are against the game's mix.
const CUE_GAIN: f32 = 0.7;

pub struct Ring {
    q: Mutex<VecDeque<i16>>,
    voices: Mutex<Vec<Voice>>,
    /// The volume (an f32's bits, 0.0-1.0); 0 is mute.
    volume: AtomicU32,
    /// Output frames where the ring ran dry while primed.
    underruns: AtomicU64,
    /// Whether the ring has buffered enough frames to start draining.
    primed: AtomicBool,
    /// У7.11: PS2 music mixed into the game's DS samples (inactive unless a replacement track plays).
    ult: Mutex<Ps2Mixer>,
}

impl Ring {
    pub fn new() -> Arc<Ring> {
        Arc::new(Ring {
            q: Mutex::new(VecDeque::new()),
            voices: Mutex::new(Vec::new()),
            volume: AtomicU32::new(1.0f32.to_bits()),
            underruns: AtomicU64::new(0),
            primed: AtomicBool::new(false),
            ult: Mutex::new(Ps2Mixer::new()),
        })
    }

    pub fn set_volume(&self, v: f32) {
        self.volume.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Output frames where the ring ran dry after priming.
    pub fn underruns(&self) -> u64 {
        self.underruns.load(Ordering::Relaxed)
    }

    /// Pauses draining (e.g. the menu's pause) without counting silence as an underrun; the queued
    /// audio is dropped so the resume does not replay the sound from before the pause.
    pub fn suspend(&self) {
        self.primed.store(false, Ordering::Relaxed);
        self.q.lock().unwrap().clear();
    }

    /// Discards one frame of the game's output while a skip runs (У7.14): the ring stays silent and
    /// its queue is dropped, but the PS2 mixer advances through the skipped time (fades, loops and
    /// one-shot ends land where the game is), so no music hangs after the skip.
    pub fn skip(&self, s: &[i16]) {
        {
            let mut ult = self.ult.lock().unwrap();
            if ult.is_mixing() {
                let mut mixed = s.to_vec();
                ult.mix(&mut mixed);
            }
        }
        self.primed.store(false, Ordering::Relaxed);
        self.q.lock().unwrap().clear();
    }

    /// A menu cue over the game's sound (a few at once at most: the oldest goes).
    pub fn play(&self, cue: &Arc<crate::uisound::Cue>) {
        let mut v = self.voices.lock().unwrap();
        if v.len() >= 4 {
            v.remove(0);
        }
        v.push(Voice { cue: cue.clone(), pos: 0.0 });
    }

    /// Starts a PS2 replacement track (У7.11): it is mixed over the DS samples until stopped.
    pub fn ult_start(&self, entry: Entry) -> Result<(), String> {
        self.ult.lock().unwrap().start(entry)
    }

    /// Pauses the PS2 track (fade in game frames: 0 is immediate).
    pub fn ult_pause(&self, fade: u32) {
        self.ult.lock().unwrap().pause(fade);
    }

    /// Stops the PS2 track (fade out in game frames: 0 is immediate).
    pub fn ult_stop(&self, fade: u32) {
        self.ult.lock().unwrap().stop(fade);
    }

    /// Starts a short PS2 SE voice (У7.12); it is mixed over the DS samples until it ends or stops.
    fn ult_se_start(&self, sample: Arc<SeSample>, handle: u32, spatial: Option<sunpetal_runtime::nativesound::Se3d>) {
        self.ult.lock().unwrap().play_se(sample, handle, spatial);
    }

    /// Stops the PS2 SE voices of one handle.
    fn ult_se_stop(&self, handle: u32) {
        self.ult.lock().unwrap().stop_se(handle);
    }

    /// Starts PS2 movie audio (У8.6): replaces DS audio completely until `movie_stop`.
    pub fn movie_start(&self, entry: Entry) -> Result<(), String> {
        self.ult.lock().unwrap().start_movie(entry)
    }

    /// Stops PS2 movie audio immediately (У8.6) and drops any stale buffered samples.
    pub fn movie_stop(&self) {
        self.ult.lock().unwrap().stop_movie();
        self.q.lock().unwrap().clear();
    }

    /// Whether a PS2 movie audio stream is currently replacing DS audio.
    #[cfg(test)]
    pub fn movie_active(&self) -> bool {
        self.ult.lock().unwrap().movie.is_some()
    }

    /// Interleaved stereo samples from the machine. Past half a second the oldest go (the device
    /// stopped, or the machine runs ahead of it).
    pub fn push(&self, s: &[i16]) {
        let mut ult = self.ult.lock().unwrap();
        if ult.is_mixing() {
            let mut mixed = s.to_vec();
            ult.mix(&mut mixed);
            drop(ult);
            self.push_samples(&mixed);
        } else {
            drop(ult);
            self.push_samples(s);
        }
    }

    fn push_samples(&self, s: &[i16]) {
        let mut q = self.q.lock().unwrap();
        q.extend(s.iter().copied());
        let max = (SOURCE_RATE * 0.5) as usize * 2;
        while q.len() > max {
            q.pop_front();
            q.pop_front();
        }
        if !self.primed.load(Ordering::Relaxed) && q.len() >= PRIME_FRAMES * 2 {
            self.primed.store(true, Ordering::Relaxed);
        }
    }

    /// Drains interleaved output frames at `rate` Hz across `channels` into `out`.
    pub fn drain(&self, out: &mut [f32], rate: f64, channels: usize, pos: &mut f64, last: &mut (f32, f32)) {
        let vol = f32::from_bits(self.volume.load(Ordering::Relaxed));
        let primed = self.primed.load(Ordering::Relaxed);
        let mut q = self.q.lock().unwrap();
        let mut voices = self.voices.lock().unwrap();
        let fill = (q.len() / 2) as f64;
        // too empty: slower; too full: faster
        let adjust = 1.0 + ((fill - TARGET) / TARGET).clamp(-1.0, 1.0) * 0.02;
        let step = SOURCE_RATE / rate * adjust;
        let mut missed = 0u64;
        for frame in out.chunks_mut(channels) {
            let (l, rr) = if !primed {
                (0.0, 0.0)
            } else if q.len() >= 4 {
                let f = *pos as f32 - pos.floor() as f32;
                let (a, b) = ((q[0] as f32, q[1] as f32), (q[2] as f32, q[3] as f32));
                let v = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                *pos += step;
                while *pos >= 1.0 && q.len() >= 4 {
                    q.pop_front();
                    q.pop_front();
                    *pos -= 1.0;
                }
                *last = v;
                v
            } else {
                missed += 1;
                *last
            };
            // the cues, mono into both sides, linear between samples
            let mut cue = 0.0f32;
            voices.retain_mut(|v| {
                let i = v.pos as usize;
                let Some(&a) = v.cue.pcm.get(i) else { return false };
                let b = v.cue.pcm.get(i + 1).copied().unwrap_or(a);
                cue += a as f32 + (b as f32 - a as f32) * (v.pos - i as f64) as f32;
                v.pos += v.cue.rate as f64 / rate;
                true
            });
            let cue = cue * CUE_GAIN;
            for (i, s) in frame.iter_mut().enumerate() {
                *s = vol
                    * if i == 0 {
                        (l + cue) / 32768.0
                    } else if i == 1 {
                        (rr + cue) / 32768.0
                    } else {
                        0.0
                    };
            }
        }
        if missed > 0 {
            self.underruns.fetch_add(missed, Ordering::Relaxed);
        }
    }
}

/// Frames of crossfade at a loop seam (~10 ms at 48 kHz).
const PS2_LOOP_FADE_FRAMES: u32 = 480;
/// Short fade-in when a track starts (~2 ms at 32 728.5 Hz), avoiding a click on a non-zero start.
const START_FADE_FRAMES: u32 = 64;
/// The DS frame rate; commands like `PLAYBGM -1` give their fade in these frames.
const GAME_RATE: f64 = 59.8261;

enum Source {
    Pcm16 { samples: Vec<i16>, channels: usize, pos: u64, frames: u64, sample_rate: u32 },
    Opus { decoder: Box<OggOpusDecoder>, channels: usize, pending: Vec<i16>, pending_pos: usize, eof: bool },
}

impl Source {
    fn sample_rate(&self) -> u32 {
        match self {
            Source::Pcm16 { sample_rate, .. } => *sample_rate,
            Source::Opus { .. } => crate::opus::SAMPLE_RATE,
        }
    }

    fn next_frame(&mut self) -> Option<(i16, i16)> {
        match self {
            Source::Pcm16 { samples, channels, pos, frames, .. } => {
                if *pos >= *frames {
                    return None;
                }
                let base = (*pos as usize) * *channels;
                let l = samples[base];
                let r = if *channels == 2 { samples[base + 1] } else { l };
                *pos += 1;
                Some((l, r))
            }
            Source::Opus { decoder, channels, pending, pending_pos, eof } => {
                if *pending_pos >= pending.len() {
                    if *eof {
                        return None;
                    }
                    pending.clear();
                    *pending_pos = 0;
                    match decoder.next_frame(pending) {
                        Ok(0) | Err(_) => {
                            *eof = true;
                            return None;
                        }
                        Ok(_) => {}
                    }
                }
                let base = *pending_pos;
                let l = pending[base];
                let r = if *channels == 2 { pending.get(base + 1).copied().unwrap_or(l) } else { l };
                *pending_pos += *channels;
                Some((l, r))
            }
        }
    }

    /// Restarts the source so that the next `next_frame` returns source frame `frame`.
    fn reset_to(&mut self, frame: u64) -> Result<(), String> {
        match self {
            Source::Pcm16 { pos, frames, .. } => {
                *pos = frame.min(*frames);
                return Ok(());
            }
            Source::Opus { decoder, pending, pending_pos, eof, .. } => {
                decoder.reset()?;
                pending.clear();
                *pending_pos = 0;
                *eof = false;
            }
        }
        let mut skipped = 0u64;
        while skipped < frame {
            if self.next_frame().is_none() {
                break;
            }
            skipped += 1;
        }
        Ok(())
    }
}

struct Ps2Stream {
    source: Source,
    sample_rate: u32,
    volume: f32,
    loop_start: u64,
    loop_end: u64,
    end_limit: u64,
    pos: u64,
    head_len: usize,
    head: Vec<(i16, i16)>,
    ended: bool,
}

impl Ps2Stream {
    fn new(entry: Entry) -> Result<Self, String> {
        let channels = entry.channels as usize;
        if channels != 1 && channels != 2 {
            return Err(format!("audio `{}`: unsupported channels {}", entry.id, entry.channels));
        }
        let source = match entry.codec {
            Codec::Pcm16 => {
                let frame_bytes = channels * 2;
                if !entry.data.len().is_multiple_of(frame_bytes) {
                    return Err(format!("audio `{}`: PCM16 length is not a multiple of a frame", entry.id));
                }
                let samples: Vec<i16> = entry.data.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
                let frames = (samples.len() / channels) as u64;
                Source::Pcm16 { samples, channels, pos: 0, frames, sample_rate: entry.sample_rate }
            }
            Codec::OggOpus => {
                let decoder = OggOpusDecoder::new(&entry.data).map_err(|e| format!("audio `{}`: {e}", entry.id))?;
                let ch = usize::from(decoder.header().channels);
                if ch != channels {
                    return Err(format!("audio `{}`: Opus channels {} != header {}", entry.id, channels, ch));
                }
                Source::Opus { decoder: Box::new(decoder), channels: ch, pending: Vec::new(), pending_pos: 0, eof: false }
            }
        };
        let loop_len = entry.loop_end.saturating_sub(entry.loop_start);
        let head_len = if entry.loop_end > entry.loop_start { (u64::from(PS2_LOOP_FADE_FRAMES)).min(loop_len / 2) as usize } else { 0 };
        Ok(Self {
            sample_rate: source.sample_rate(),
            source,
            volume: entry.volume,
            loop_start: entry.loop_start,
            loop_end: entry.loop_end,
            end_limit: if entry.loop_end == 0 { entry.total_samples } else { 0 },
            pos: 0,
            head_len,
            head: Vec::with_capacity(head_len),
            ended: false,
        })
    }

    fn next_frame(&mut self) -> Option<(i16, i16)> {
        if self.ended {
            return None;
        }
        if self.loop_end > self.loop_start {
            if self.pos >= self.loop_end {
                let target = self.loop_start + self.head_len as u64;
                if self.source.reset_to(target).is_err() {
                    self.ended = true;
                    return None;
                }
                self.pos = target;
            }
            let Some(raw) = self.source.next_frame() else {
                self.ended = true;
                return None;
            };
            let frame = if self.head_len > 0 && self.head.len() == self.head_len && self.pos >= self.loop_end - self.head_len as u64 {
                let idx = (self.pos - (self.loop_end - self.head_len as u64)) as usize;
                let h = self.head[idx.min(self.head.len() - 1)];
                let t = (idx + 1) as f32 / self.head_len as f32;
                let mix = |a: i16, b: i16| (a as f32 * (1.0 - t) + b as f32 * t).round().clamp(-32768.0, 32767.0) as i16;
                (mix(raw.0, h.0), mix(raw.1, h.1))
            } else {
                if self.pos >= self.loop_start && self.head.len() < self.head_len {
                    self.head.push(raw);
                }
                raw
            };
            self.pos += 1;
            Some(frame)
        } else {
            if self.end_limit > 0 && self.pos >= self.end_limit {
                self.ended = true;
                return None;
            }
            let Some(raw) = self.source.next_frame() else {
                self.ended = true;
                return None;
            };
            self.pos += 1;
            Some(raw)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Transport {
    Stopped,
    Playing,
    Paused,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AfterFade {
    Stop,
    Pause,
}

/// Decoded short PS2 sound effect (У7.12): PCM16 frames from the `AUDI` section, cached in memory
/// so a `PLAYSE` starts within the same game frame with no file I/O on the event thread.
struct SeSample {
    samples: Vec<i16>,
    channels: usize,
    sample_rate: u32,
    volume: f32,
}

impl SeSample {
    fn decode(id: &str, channels: usize, sample_rate: u32, volume: f32, data: &[u8]) -> Result<Self, String> {
        if channels != 1 && channels != 2 {
            return Err(format!("audio `{id}`: unsupported channels {channels}"));
        }
        let frame_bytes = channels * 2;
        if !data.len().is_multiple_of(frame_bytes) {
            return Err(format!("audio `{id}`: PCM16 length is not a multiple of a frame"));
        }
        let samples: Vec<i16> = data.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        Ok(Self { samples, channels, sample_rate, volume })
    }

    fn frames(&self) -> usize {
        self.samples.len() / self.channels
    }

    fn frame(&self, i: usize) -> (f32, f32) {
        let base = i * self.channels;
        let l = f32::from(self.samples[base]);
        let r = if self.channels == 2 { f32::from(self.samples[base + 1]) } else { l };
        (l, r)
    }
}

/// One short SE voice over the DS output (У7.12): linear resampling from the sample rate to
/// [`SOURCE_RATE`], 2 ms fade-in against a click, spatial volume and pan from the event.
struct SeVoice {
    sample: Arc<SeSample>,
    handle: u32,
    pos: f64,
    step: f64,
    gain_l: f32,
    gain_r: f32,
    fade_in: u32,
    fade_total: u32,
}

impl SeVoice {
    fn new(sample: Arc<SeSample>, handle: u32, spatial: Option<sunpetal_runtime::nativesound::Se3d>) -> Self {
        let (vol, pan) = match spatial {
            Some(s) => (f32::from(s.volume) / 127.0, f32::from(s.pan) / 127.0),
            None => (1.0, 0.0),
        };
        let vol = vol.clamp(0.0, 1.0) * sample.volume;
        let pan = pan.clamp(-1.0, 1.0);
        let gain_l = vol * if pan > 0.0 { 1.0 - pan } else { 1.0 };
        let gain_r = vol * if pan < 0.0 { 1.0 + pan } else { 1.0 };
        let fade_total = START_FADE_FRAMES.min(sample.frames() as u32);
        Self { step: f64::from(sample.sample_rate) / SOURCE_RATE, sample, handle, pos: 0.0, gain_l, gain_r, fade_in: fade_total, fade_total }
    }

    fn next(&mut self) -> Option<(f32, f32)> {
        let frames = self.sample.frames();
        let i = self.pos.floor() as usize;
        if i >= frames {
            return None;
        }
        let frac = (self.pos - i as f64) as f32;
        let (al, ar) = self.sample.frame(i);
        let (bl, br) = if i + 1 < frames { self.sample.frame(i + 1) } else { (al, ar) };
        let l = al + (bl - al) * frac;
        let r = ar + (br - ar) * frac;
        self.pos += self.step;
        let fade = if self.fade_total > 0 {
            let g = 1.0 - (self.fade_in.saturating_sub(1)) as f32 / self.fade_total as f32;
            self.fade_in = self.fade_in.saturating_sub(1);
            g
        } else {
            1.0
        };
        Some((l * fade * self.gain_l, r * fade * self.gain_r))
    }
}

/// Mixer of PS2 replacement audio over the game's DS output: one looping music stream (У7.11)
/// and short one-shot SE voices (У7.12).
pub struct Ps2Mixer {
    stream: Option<Ps2Stream>,
    state: Transport,
    gain: f32,
    fade_from: f32,
    fade_to: f32,
    fade_left: u32,
    fade_total: u32,
    after: Option<AfterFade>,
    step: f64,
    frac: f64,
    cur: Option<[f32; 2]>,
    next: Option<[f32; 2]>,
    source_done: bool,
    volume: f32,
    se: Vec<SeVoice>,
    movie: Option<MovieAudio>,
}

struct MovieAudio {
    stream: Ps2Stream,
    step: f64,
    frac: f64,
    cur: Option<[f32; 2]>,
    next: Option<[f32; 2]>,
    done: bool,
    volume: f32,
}

impl MovieAudio {
    fn new(entry: Entry) -> Result<Self, String> {
        let stream = Ps2Stream::new(entry)?;
        let step = f64::from(stream.sample_rate) / SOURCE_RATE;
        let volume = stream.volume;
        Ok(Self { stream, step, frac: 0.0, cur: None, next: None, done: false, volume })
    }

    fn pull(&mut self) -> [f32; 2] {
        let to_f32 = |(l, r): (i16, i16)| [f32::from(l), f32::from(r)];
        if self.cur.is_none() && !self.done {
            self.cur = self.stream.next_frame().map(to_f32);
            self.next = self.stream.next_frame().map(to_f32);
            if self.cur.is_none() {
                self.done = true;
            }
        }
        let Some(a) = self.cur else {
            return [0.0, 0.0];
        };
        let b = self.next.unwrap_or(a);
        let t = self.frac as f32;
        let out = [(a[0] + (b[0] - a[0]) * t) * self.volume, (a[1] + (b[1] - a[1]) * t) * self.volume];
        self.frac += self.step;
        let adv = self.frac.floor() as usize;
        if adv > 0 {
            self.frac -= adv as f64;
            for _ in 0..adv {
                self.cur = self.next;
                self.next = if self.done { None } else { self.stream.next_frame().map(to_f32) };
                if self.next.is_none() {
                    self.done = true;
                }
            }
        }
        out
    }
}

impl Ps2Mixer {
    fn new() -> Self {
        Self {
            stream: None,
            state: Transport::Stopped,
            gain: 0.0,
            fade_from: 0.0,
            fade_to: 0.0,
            fade_left: 0,
            fade_total: 0,
            after: None,
            step: 1.0,
            frac: 0.0,
            cur: None,
            next: None,
            source_done: false,
            volume: 1.0,
            se: Vec::new(),
            movie: None,
        }
    }

    fn is_mixing(&self) -> bool {
        self.movie.is_some() || self.state == Transport::Playing || !self.se.is_empty()
    }

    pub fn start_movie(&mut self, entry: Entry) -> Result<(), String> {
        self.movie = Some(MovieAudio::new(entry)?);
        Ok(())
    }

    pub fn stop_movie(&mut self) {
        self.movie = None;
    }

    /// Starts a short SE voice (У7.12); at most 16 at once, the oldest goes first.
    fn play_se(&mut self, sample: Arc<SeSample>, handle: u32, spatial: Option<sunpetal_runtime::nativesound::Se3d>) {
        if self.se.len() >= 16 {
            self.se.remove(0);
        }
        self.se.push(SeVoice::new(sample, handle, spatial));
    }

    /// Stops the SE voices of one handle (0 stops none: replaced short SEs are one-shot anyway).
    fn stop_se(&mut self, handle: u32) {
        self.se.retain(|v| v.handle != handle);
    }

    #[cfg(test)]
    fn has_se(&self) -> bool {
        !self.se.is_empty()
    }

    pub fn start(&mut self, entry: Entry) -> Result<(), String> {
        let stream = Ps2Stream::new(entry)?;
        self.step = f64::from(stream.sample_rate) / SOURCE_RATE;
        self.volume = stream.volume;
        self.stream = Some(stream);
        self.state = Transport::Playing;
        self.frac = 0.0;
        self.cur = None;
        self.next = None;
        self.source_done = false;
        self.gain = 0.0;
        self.fade_from = 0.0;
        self.fade_to = 1.0;
        self.fade_total = START_FADE_FRAMES;
        self.fade_left = START_FADE_FRAMES;
        self.after = None;
        Ok(())
    }

    fn fade_frames(&self, vblanks: u32) -> u32 {
        (f64::from(vblanks) * SOURCE_RATE / GAME_RATE).round().max(1.0) as u32
    }

    pub fn pause(&mut self, fade: u32) {
        if self.state != Transport::Playing {
            return;
        }
        if fade == 0 {
            self.state = Transport::Paused;
            self.gain = 0.0;
            self.fade_left = 0;
            self.after = None;
            return;
        }
        let n = self.fade_frames(fade);
        self.fade_from = self.gain;
        self.fade_to = 0.0;
        self.fade_total = n;
        self.fade_left = n;
        self.after = Some(AfterFade::Pause);
    }

    pub fn stop(&mut self, fade: u32) {
        if self.state == Transport::Stopped {
            return;
        }
        if self.state == Transport::Paused || fade == 0 {
            self.state = Transport::Stopped;
            self.stream = None;
            self.gain = 0.0;
            self.fade_left = 0;
            self.after = None;
            self.cur = None;
            self.next = None;
            self.source_done = false;
            return;
        }
        let n = self.fade_frames(fade);
        self.fade_from = self.gain;
        self.fade_to = 0.0;
        self.fade_total = n;
        self.fade_left = n;
        self.after = Some(AfterFade::Stop);
    }

    fn step_fade(&mut self) {
        if self.fade_left == 0 {
            return;
        }
        self.fade_left -= 1;
        if self.fade_left == 0 {
            self.gain = self.fade_to;
            match self.after.take() {
                Some(AfterFade::Stop) => {
                    self.state = Transport::Stopped;
                    self.stream = None;
                    self.cur = None;
                    self.next = None;
                    self.source_done = false;
                }
                Some(AfterFade::Pause) => self.state = Transport::Paused,
                None => {}
            }
        } else {
            let done = (self.fade_total - self.fade_left) as f32 / self.fade_total as f32;
            self.gain = self.fade_from + (self.fade_to - self.fade_from) * done;
        }
    }

    fn next_source(&mut self) -> Option<[f32; 2]> {
        self.stream.as_mut()?.next_frame().map(|(l, r)| [f32::from(l), f32::from(r)])
    }

    fn pull_resampled(&mut self) -> Option<[f32; 2]> {
        if self.cur.is_none() {
            self.cur = self.next_source();
            if self.cur.is_none() {
                self.source_done = true;
                return None;
            }
        }
        if self.next.is_none() && !self.source_done {
            self.next = self.next_source();
            if self.next.is_none() {
                self.source_done = true;
            }
        }
        let cur = self.cur?;
        let next = self.next.unwrap_or(cur);
        let a = self.frac as f32;
        let out = [cur[0] + (next[0] - cur[0]) * a, cur[1] + (next[1] - cur[1]) * a];
        self.frac += self.step;
        while self.frac >= 1.0 {
            self.frac -= 1.0;
            match self.next.take() {
                Some(n) => self.cur = Some(n),
                None => {
                    self.cur = None;
                    self.source_done = true;
                    break;
                }
            }
            if !self.source_done {
                self.next = self.next_source();
                if self.next.is_none() {
                    self.source_done = true;
                }
            }
        }
        Some(out)
    }

    /// Mixes the active PS2 stream and SE voices into interleaved stereo DS samples (in place).
    /// When a PS2 movie audio track is active (У8.6), it completely replaces the DS samples.
    pub fn mix(&mut self, ds: &mut [i16]) {
        if let Some(m) = &mut self.movie {
            for frame in ds.chunks_exact_mut(2) {
                let s = m.pull();
                frame[0] = s[0].clamp(-32768.0, 32767.0) as i16;
                frame[1] = s[1].clamp(-32768.0, 32767.0) as i16;
            }
            return;
        }
        if !self.is_mixing() {
            return;
        }
        let vol = self.volume;
        for frame in ds.chunks_exact_mut(2) {
            let mut l = f32::from(frame[0]);
            let mut r = f32::from(frame[1]);
            if self.state == Transport::Playing {
                let g = self.gain;
                if g > 0.0 {
                    if let Some(s) = self.pull_resampled() {
                        l += s[0] * g * vol;
                        r += s[1] * g * vol;
                    }
                }
                self.step_fade();
            }
            if !self.se.is_empty() {
                let mut sl = 0.0f32;
                let mut sr = 0.0f32;
                self.se.retain_mut(|v| match v.next() {
                    Some((a, b)) => {
                        sl += a;
                        sr += b;
                        true
                    }
                    None => false,
                });
                l += sl;
                r += sr;
            }
            frame[0] = l.clamp(-32768.0, 32767.0) as i16;
            frame[1] = r.clamp(-32768.0, 32767.0) as i16;
        }
        if self.state == Transport::Playing && self.source_done && self.cur.is_none() {
            // a one-shot track (no loop) ended: the mixer goes quiet until the next BgmStart
            self.state = Transport::Stopped;
            self.stream = None;
            self.gain = 0.0;
        }
    }
}

/// Table of DS BGM ids with PS2 replacement tracks (`data/ult/audio_map.tsv`).
fn audio_map() -> Vec<(i32, String)> {
    const TABLE: &str = include_str!("../../../data/ult/audio_map.tsv");
    let mut out = Vec::new();
    for line in TABLE.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let Some(ds) = cols.next().and_then(|v| v.parse::<i32>().ok()) else { continue };
        let Some(track) = cols.next() else { continue };
        out.push((ds, track.to_string()));
    }
    out
}

/// Table of DS SE ids with PS2 samples (`data/ult/se_map.tsv`): DS id -> `AUDI` entry `se:<ps2_se>`.
fn se_map() -> Vec<(i32, String)> {
    const TABLE: &str = include_str!("../../../data/ult/se_map.tsv");
    let mut out = Vec::new();
    for line in TABLE.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut cols = line.split('\t');
        let Some(ds) = cols.next().and_then(|v| v.parse::<i32>().ok()) else { continue };
        let Some(ps2) = cols.next().and_then(|v| v.parse::<i32>().ok()) else { continue };
        out.push((ds, format!("se:{ps2}")));
    }
    out
}

/// У7.11–У7.12: connects the runtime's BGM/SE commands to the PS2 `AUDI` tracks in `sunpetal.data`.
/// Replaced DS BGM/SE ids are registered with the runtime (their DS start is skipped there), and
/// the app's mixer receives `BgmStart`/`BgmPause`/`BgmStop`/`SePlay`/`SeStop` through the
/// `SoundEvent` seam.
pub struct UltAudio {
    ring: Arc<Ring>,
    reader: Mutex<AudioReader>,
    tracks: HashMap<i32, String>,
    se_samples: HashMap<i32, Arc<SeSample>>,
}

impl UltAudio {
    pub fn open(data: &Path, ring: Arc<Ring>) -> Option<Arc<UltAudio>> {
        let mut reader = match AudioReader::open_container(data) {
            Ok(Some(r)) => r,
            Ok(None) => {
                eprintln!("ult audio: {} has no AUDI section, DS sound remains", data.display());
                return None;
            }
            Err(e) => {
                eprintln!("ult audio: {}: {}", data.display(), e);
                return None;
            }
        };
        let mut tracks = HashMap::new();
        for (ds, track) in audio_map() {
            if reader.index.get(&track).is_some() {
                tracks.insert(ds, track);
            }
        }
        let mut se_samples = HashMap::new();
        let mut cached: HashMap<String, Option<Arc<SeSample>>> = HashMap::new();
        for (ds, track) in se_map() {
            let sample = cached
                .entry(track.clone())
                .or_insert_with(|| {
                    let meta = reader.index.get(&track).cloned()?;
                    if meta.codec != Codec::Pcm16 {
                        eprintln!("ult audio: SE `{track}` is not PCM16, skipped");
                        return None;
                    }
                    let payload = match reader.read_payload(&track) {
                        Ok(Some(d)) => d,
                        Ok(None) => return None,
                        Err(e) => {
                            eprintln!("ult audio: SE `{track}`: {e}");
                            return None;
                        }
                    };
                    match SeSample::decode(&track, usize::from(meta.channels), meta.sample_rate, meta.volume, &payload) {
                        Ok(s) if s.frames() > 0 => Some(Arc::new(s)),
                        Ok(_) => None,
                        Err(e) => {
                            eprintln!("ult audio: {e}");
                            None
                        }
                    }
                })
                .clone();
            if let Some(sample) = sample {
                se_samples.insert(ds, sample);
            }
        }
        if tracks.is_empty() && se_samples.is_empty() {
            eprintln!("ult audio: no mapped tracks in AUDI ({} entries), DS sound remains", reader.index.entries.len());
            return None;
        }
        let ids: Vec<i32> = tracks.keys().copied().collect();
        sunpetal_runtime::ultaudio::set_replaced_bgm(ids);
        let se_ids: Vec<i32> = se_samples.keys().copied().collect();
        sunpetal_runtime::ultaudio::set_replaced_se(se_ids);
        eprintln!("ult audio: {} BGM ids, {} SE ids replaced from {} entries", tracks.len(), se_samples.len(), reader.index.entries.len());
        Some(Arc::new(UltAudio { ring, reader: Mutex::new(reader), tracks, se_samples }))
    }

    pub fn install(self: &Arc<Self>) {
        let me = self.clone();
        sunpetal_runtime::nativesound::set_sink(Some(Box::new(move |vb, ev| me.handle(vb, ev))));
    }

    fn handle(&self, _vb: u64, ev: sunpetal_runtime::nativesound::SoundEvent) {
        use sunpetal_runtime::nativesound::SoundEvent;
        if !sunpetal_runtime::ultaudio::enabled() {
            if matches!(ev, SoundEvent::BgmStart { .. } | SoundEvent::BgmStop { .. }) {
                self.ring.ult_stop(0);
            }
            return;
        }
        match ev {
            SoundEvent::BgmStart { bgm_id, .. } => self.play(bgm_id),
            SoundEvent::BgmPause { fade, .. } => self.ring.ult_pause(fade),
            SoundEvent::BgmStop { fade, .. } => self.ring.ult_stop(fade),
            SoundEvent::SePlay { se_id, handle, spatial, .. } => self.play_se(se_id, handle, spatial),
            SoundEvent::SeStop { handle, .. } => self.ring.ult_se_stop(handle),
        }
    }

    fn play_se(&self, se_id: i32, handle: u32, spatial: Option<sunpetal_runtime::nativesound::Se3d>) {
        if let Some(sample) = self.se_samples.get(&se_id).cloned() {
            self.ring.ult_se_start(sample, handle, spatial);
        }
    }

    fn play(&self, bgm_id: i32) {
        let Some(track_id) = self.tracks.get(&bgm_id).cloned() else {
            self.ring.ult_stop(0);
            return;
        };
        let meta = self.reader.lock().unwrap().index.get(&track_id).cloned();
        let payload = self.reader.lock().unwrap().read_payload(&track_id);
        let (Some(meta), Ok(Some(data))) = (meta, payload) else {
            eprintln!("ult audio: track `{}` cannot be read", track_id);
            self.ring.ult_stop(0);
            return;
        };
        let entry = Entry {
            id: track_id,
            codec: meta.codec,
            channels: meta.channels,
            sample_rate: meta.sample_rate,
            total_samples: meta.total_samples,
            loop_start: meta.loop_start,
            loop_end: meta.loop_end,
            volume: meta.volume,
            data,
        };
        if let Err(e) = self.ring.ult_start(entry) {
            eprintln!("ult audio: {}", e);
        }
    }
}

/// Opens the default output device. The stream must be kept alive.
pub fn open() -> Result<(Arc<Ring>, cpal::Stream), String> {
    let host = cpal::default_host();
    let dev = host.default_output_device().ok_or("no sound device")?;
    let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
    let rate = cfg.sample_rate() as f64;
    let channels = cfg.channels() as usize;
    let ring = Ring::new();
    let r = ring.clone();
    let mut pos = 0.0f64;
    let mut last = (0.0f32, 0.0f32);
    let err = |e| eprintln!("sound: {}", e);
    let stream = dev
        .build_output_stream(
            cfg.config(),
            move |out: &mut [f32], _| {
                r.drain(out, rate, channels, &mut pos, &mut last);
            },
            err,
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((ring, stream))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_counts_underruns_only_when_primed_and_dry() {
        let ring = Ring::new();
        let mut pos = 0.0;
        let mut last = (0.0, 0.0);
        let mut out = vec![0.0f32; 480 * 2];
        // Before priming: silence, no underrun
        ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        assert_eq!(ring.underruns(), 0);
        // Push 2 frames (~1094 stereo frames) -> primed
        let samples = vec![1000i16; 1100 * 2];
        ring.push(&samples);
        ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        assert_eq!(ring.underruns(), 0);
        // Drain until empty -> underruns increment
        for _ in 0..6 {
            ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        }
        assert!(ring.underruns() > 0);
        // After suspend: no further underruns
        let before = ring.underruns();
        ring.suspend();
        ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        assert_eq!(ring.underruns(), before);
    }

    fn pcm_entry(id: &str, sample_rate: u32, channels: u8, samples: &[i16], loop_start: u64, loop_end: u64) -> Entry {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let frames = (samples.len() / usize::from(channels)) as u64;
        Entry { id: id.to_string(), codec: Codec::Pcm16, channels, sample_rate, total_samples: frames, loop_start, loop_end, volume: 1.0, data }
    }

    #[test]
    fn ps2_stream_crossfades_at_the_loop_seam_without_a_jump() {
        let frames = 1000u64;
        let mut samples = Vec::new();
        for i in 0..frames {
            samples.push(i as i16);
            samples.push(-(i as i16));
        }
        let entry = pcm_entry("test:ramp", 48_000, 2, &samples, 0, frames);
        let mut stream = Ps2Stream::new(entry).unwrap();
        let got: Vec<(i16, i16)> = (0..2500).map(|_| stream.next_frame().unwrap()).collect();
        // first wrap: the last 480 frames crossfade into the head; the seam lands on head[479] -> source[480]
        assert_eq!(got[999], (479, -479));
        assert_eq!(got[1000], (480, -480));
        assert!(got[999].0.abs_diff(got[1000].0) <= 1, "click at the loop seam: {:?} -> {:?}", got[999], got[1000]);
        // the second wrap behaves the same
        assert_eq!(got[1519], (479, -479));
        assert_eq!(got[1520], (480, -480));
        // inside the crossfade the signal stays smooth (no steps larger than a couple of units)
        for w in got[520..1000].windows(2) {
            assert!(w[0].0.abs_diff(w[1].0) <= 3, "jump inside loop crossfade: {:?} -> {:?}", w[0], w[1]);
        }
    }

    #[test]
    fn ps2_mixer_mixes_over_ds_and_fades_pause_stop() {
        // a looped constant tone so the stream never ends
        let samples: Vec<i16> = std::iter::repeat_n([10_000i16, -10_000i16], 2000).flatten().collect();
        let tone = || pcm_entry("test:tone", SOURCE_RATE.round() as u32, 2, &samples, 0, 2000);
        let mut mixer = Ps2Mixer::new();
        mixer.start(tone()).unwrap();
        let mut buf = vec![0i16; 2 * 400];
        mixer.mix(&mut buf);
        // the short start fade-in has ended; the tone is audible
        assert!(buf[2 * 300] > 9_000 && buf[2 * 300 + 1] < -9_000, "tone missing: {:?}", &buf[2 * 300..2 * 300 + 2]);
        // DS samples pass through and the PS2 stream is added to them
        let mut with_ds = vec![0i16; 2 * 200];
        for f in with_ds.chunks_exact_mut(2) {
            f[0] = 500;
            f[1] = -500;
        }
        mixer.mix(&mut with_ds);
        assert!(with_ds[2 * 150] > 10_000 && with_ds[2 * 150] <= 10_500, "DS + PS2 mix wrong: {}", with_ds[2 * 150]);

        // pause(0) stops the stream immediately: output is only the DS samples
        mixer.pause(0);
        let mut paused = vec![0i16; 2 * 400];
        mixer.mix(&mut paused);
        assert!(paused.iter().all(|&s| s == 0), "paused stream still audible");
        assert!(!mixer.is_mixing());

        // pause(fade) fades out over the game's fade frames and then holds silence
        mixer.start(tone()).unwrap();
        let mut warm = vec![0i16; 2 * 200];
        mixer.mix(&mut warm);
        mixer.pause(15);
        let fade_len = mixer.fade_frames(15) as usize;
        let mut fade = vec![0i16; 2 * (fade_len + 200)];
        mixer.mix(&mut fade);
        let early = i32::from(fade[2 * 10]).abs();
        let mid = i32::from(fade[2 * (fade_len / 2)]).abs();
        assert!(mid < early, "pause fade did not decrease: early {} mid {}", early, mid);
        assert!(fade[2 * (fade_len + 100)..].iter().all(|&s| s == 0), "sound after pause fade ended");
        assert!(fade[..2 * fade_len].iter().any(|&s| s != 0));
        assert!(!mixer.is_mixing());

        // stop(fade) fades to zero and drops the stream; stop(0) is immediate
        mixer.start(tone()).unwrap();
        let mut warm = vec![0i16; 2 * 200];
        mixer.mix(&mut warm);
        mixer.stop(15);
        let stop_len = mixer.fade_frames(15) as usize;
        let mut fade = vec![0i16; 2 * (stop_len + 50)];
        mixer.mix(&mut fade);
        assert!(fade[..2 * stop_len].iter().any(|&s| s != 0));
        assert!(fade[2 * stop_len..].iter().all(|&s| s == 0));
        assert_eq!(mixer.state, Transport::Stopped);
        assert!(mixer.stream.is_none());

        mixer.start(tone()).unwrap();
        let mut warm = vec![0i16; 2 * 200];
        mixer.mix(&mut warm);
        mixer.stop(0);
        let mut after = vec![0i16; 2 * 200];
        mixer.mix(&mut after);
        assert!(after.iter().all(|&s| s == 0));
    }

    #[test]
    fn skip_advances_ps2_fades_and_pause_drops_stale_audio() {
        let ring = Ring::new();
        let samples: Vec<i16> = std::iter::repeat_n([8_000i16, -8_000i16], 4000).flatten().collect();
        let frame_frames = (SOURCE_RATE / GAME_RATE).ceil() as usize;
        let frame = vec![0i16; frame_frames * 2];
        // a BGM stop with a fade that happens during a skip must finish inside the skip (no hanging music)
        ring.ult_start(pcm_entry("test:bgm", SOURCE_RATE.round() as u32, 2, &samples, 0, 4000)).unwrap();
        assert!(ring.ult.lock().unwrap().is_mixing());
        ring.ult_stop(15);
        for _ in 0..20 {
            ring.skip(&frame);
        }
        assert_eq!(ring.ult.lock().unwrap().state, Transport::Stopped, "BGM fade did not finish during the skip");
        assert!(!ring.ult.lock().unwrap().is_mixing());
        assert!(ring.q.lock().unwrap().is_empty(), "skipped audio stayed in the ring");
        assert!(!ring.primed.load(Ordering::Relaxed));
        ring.push(&frame);
        assert!(ring.q.lock().unwrap().iter().all(|&s| s == 0), "stopped music hung after the skip");
        // a BGM that keeps playing is restored after the skip (the next frame is mixed again)
        ring.ult_start(pcm_entry("test:bgm2", SOURCE_RATE.round() as u32, 2, &samples, 0, 4000)).unwrap();
        ring.skip(&frame);
        assert!(ring.q.lock().unwrap().is_empty());
        ring.push(&frame);
        assert!(ring.q.lock().unwrap().iter().any(|&s| s != 0), "PS2 music was not restored after the skip");
        // the menu pause drops queued audio and resumes the same PS2 stream afterwards
        ring.push(&vec![1234i16; 2000]);
        ring.suspend();
        assert!(ring.q.lock().unwrap().is_empty(), "queued audio survived the pause");
        assert!(!ring.primed.load(Ordering::Relaxed));
        assert!(ring.ult.lock().unwrap().is_mixing());
        let mut out = vec![0.0f32; 480 * 2];
        let mut pos = 0.0;
        let mut last = (0.0, 0.0);
        ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        assert!(out.iter().all(|&s| s == 0.0), "audio is audible while paused");
    }

    #[test]
    fn ring_plays_ps2_bgm_while_ds_bgm_samples_are_silent() {
        let ring = Ring::new();
        let samples: Vec<i16> = std::iter::repeat_n([8_000i16, -8_000i16], 4000).flatten().collect();
        ring.ult_start(pcm_entry("test:bgm", SOURCE_RATE.round() as u32, 2, &samples, 0, 4000)).unwrap();
        // DS BGM channels are muted by the runtime: the machine pushes zeros for them
        let zeros = vec![0i16; 1100 * 2];
        ring.push(&zeros);
        let mut out = vec![0.0f32; 480 * 2];
        let mut pos = 0.0;
        let mut last = (0.0, 0.0);
        ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        assert!(out.iter().any(|&s| s.abs() > 0.05), "PS2 stream is silent in the ring output");
        ring.ult_stop(0);
    }

    #[test]
    fn ps2_mixer_mixes_short_effects_with_volume_and_pan() {
        let sample = Arc::new(SeSample { samples: std::iter::repeat_n(8_000i16, 4000).collect(), channels: 1, sample_rate: 44_100, volume: 1.0 });
        let mut mixer = Ps2Mixer::new();
        let idle = vec![0i16; 2 * 400];
        // an SE alone makes the mixer active and is audible; a silent spatial volume is not
        mixer.play_se(sample.clone(), 1, Some(sunpetal_runtime::nativesound::Se3d { volume: 0, pan: 0, dist: 0 }));
        let mut silent = idle.clone();
        mixer.mix(&mut silent);
        assert!(silent.iter().all(|&s| s == 0), "volume 0 SE is audible");
        mixer.stop_se(1);
        assert!(!mixer.is_mixing());
        // pan right (127): left is silent, right is audible
        mixer.play_se(sample.clone(), 2, Some(sunpetal_runtime::nativesound::Se3d { volume: 127, pan: 127, dist: 0 }));
        let mut panned = idle.clone();
        mixer.mix(&mut panned);
        assert!(panned.chunks_exact(2).any(|f| f[1].abs() > 100), "right-panned SE missing");
        assert!(panned.chunks_exact(2).all(|f| f[0] == 0), "right-panned SE leaks left");
        mixer.stop_se(2);
        // a one-shot voice ends by itself
        mixer.play_se(Arc::new(SeSample { samples: vec![4_000i16; 100], channels: 1, sample_rate: SOURCE_RATE.round() as u32, volume: 1.0 }), 3, None);
        let mut buf = vec![0i16; 2 * 100];
        mixer.mix(&mut buf);
        assert!(buf.iter().any(|&s| s != 0));
        let mut after = vec![0i16; 2 * 100];
        mixer.mix(&mut after);
        assert!(after.iter().all(|&s| s == 0));
        assert!(!mixer.is_mixing());
    }

    #[test]
    fn ult_audio_plays_the_mapped_track_and_pauses_on_bgm_pause() {
        use sunpetal_data::audio::{AudioPack, Entry as AudioEntry};
        use sunpetal_data::container::Container;
        use sunpetal_runtime::nativesound::{SeKind, SoundEvent};

        let frames = 4000usize;
        let mut data = Vec::with_capacity(frames * 4);
        for _ in 0..frames {
            data.extend_from_slice(&8_000i16.to_le_bytes());
            data.extend_from_slice(&(-8_000i16).to_le_bytes());
        }
        let se_frames = 4000usize;
        let mut se_data = Vec::with_capacity(se_frames * 2);
        for _ in 0..se_frames {
            se_data.extend_from_slice(&8_000i16.to_le_bytes());
        }
        let pack = AudioPack {
            entries: vec![
                AudioEntry {
                    id: "pcm0:29".into(),
                    codec: Codec::Pcm16,
                    channels: 2,
                    sample_rate: SOURCE_RATE.round() as u32,
                    total_samples: frames as u64,
                    loop_start: 0,
                    loop_end: frames as u64,
                    volume: 1.0,
                    data,
                },
                AudioEntry {
                    id: "se:135".into(),
                    codec: Codec::Pcm16,
                    channels: 1,
                    sample_rate: 44_100,
                    total_samples: se_frames as u64,
                    loop_start: 0,
                    loop_end: 0,
                    volume: 1.0,
                    data: se_data,
                },
            ],
        };
        let mut container = Container::new();
        container.add(sunpetal_data::audio::TAG, pack.encode().unwrap());
        let path = std::env::temp_dir().join(format!("sunpetal-ult-audio-{}.data", std::process::id()));
        std::fs::write(&path, container.to_bytes().unwrap()).unwrap();
        let ring = Ring::new();
        sunpetal_runtime::ultaudio::set_enabled(true);
        let ult = UltAudio::open(&path, ring.clone()).expect("AUDI data opens");
        // DS BGM id 64 is mapped to pcm0:29 in data/ult/audio_map.tsv
        ult.handle(0, SoundEvent::BgmStart { bgm_id: 64, sdat_id: 0, is_strm: false, slot: 0 });
        assert!(ring.ult.lock().unwrap().is_mixing());
        let zeros = vec![0i16; 1100 * 2];
        ring.push(&zeros);
        let mut out = vec![0.0f32; 480 * 2];
        let mut pos = 0.0;
        let mut last = (0.0, 0.0);
        ring.drain(&mut out, 48_000.0, 2, &mut pos, &mut last);
        assert!(out.iter().any(|&s| s.abs() > 0.05), "mapped PS2 track is silent");
        ult.handle(0, SoundEvent::BgmPause { bgm_id: 64, fade: 0 });
        assert!(!ring.ult.lock().unwrap().is_mixing(), "BGM_PAUSE did not pause the PS2 stream");
        // an unmapped id stops the PS2 stream and leaves the DS music to play
        ult.handle(0, SoundEvent::BgmStart { bgm_id: 64, sdat_id: 0, is_strm: false, slot: 0 });
        ult.handle(0, SoundEvent::BgmStart { bgm_id: 1234, sdat_id: 0, is_strm: false, slot: 0 });
        assert_eq!(ring.ult.lock().unwrap().state, Transport::Stopped);
        // У7.12: DS SE 61 maps to se:135 (data/ult/se_map.tsv); it must sound in the same game
        // frame as the SePlay event (delay 0 frames <= 1 frame against DS).
        assert!(sunpetal_runtime::ultaudio::replaced_se(61));
        let frame_frames = (SOURCE_RATE / GAME_RATE).ceil() as usize;
        let frame = vec![0i16; frame_frames * 2];
        ult.handle(0, SoundEvent::SePlay { se_id: 61, sdat_id: 232, kind: SeKind::Se, handle: 0x1234, spatial: None });
        assert!(ring.ult.lock().unwrap().is_mixing(), "SePlay did not start a PS2 SE voice");
        ring.push(&frame);
        {
            let q = ring.q.lock().unwrap();
            assert!(q.len() >= frame.len());
            assert!(q.iter().rev().take(frame.len()).any(|&s| s.abs() > 100), "PS2 SE is not audible in the first frame after SePlay");
        }
        ult.handle(0, SoundEvent::SeStop { handle: 0x1234, fade: 0 });
        assert!(!ring.ult.lock().unwrap().has_se(), "SeStop did not stop the PS2 SE voice");
        ring.push(&frame);
        {
            let q = ring.q.lock().unwrap();
            assert!(q.len() >= frame.len());
            assert!(q.iter().rev().take(frame.len()).all(|&s| s == 0), "stopped PS2 SE is still audible");
        }
        sunpetal_runtime::ultaudio::set_replaced_bgm([]);
        sunpetal_runtime::ultaudio::set_replaced_se([]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn opus_track_loops_after_decoder_reset() {
        use std::process::{Command, Stdio};
        use sunpetal_data::audio::encode_ogg_opus_via_ffmpeg;
        if Command::new("ffmpeg").arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_err() {
            return;
        }
        let frames = 9_600usize; // 0.2 s at 48 kHz
        let mut pcm = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let s = ((i as f32 * 440.0 * std::f32::consts::TAU / 48_000.0).sin() * 12_000.0) as i16;
            pcm.push(s);
            pcm.push(-s);
        }
        let data = encode_ogg_opus_via_ffmpeg(&pcm, 48_000, 2, 80).unwrap();
        let entry = Entry {
            id: "test:opus".into(),
            codec: Codec::OggOpus,
            channels: 2,
            sample_rate: 48_000,
            total_samples: frames as u64,
            loop_start: 0,
            loop_end: frames as u64,
            volume: 1.0,
            data,
        };
        let mut stream = Ps2Stream::new(entry).unwrap();
        let mut loud = 0usize;
        let got: Vec<(i16, i16)> = (0..(frames + 2000)).map(|_| stream.next_frame().unwrap()).collect();
        for &(l, _) in &got[frames..] {
            if l.abs() > 1000 {
                loud += 1;
            }
        }
        assert!(loud > 100, "Opus stream is silent after looping ({} loud frames)", loud);
    }
}
