//! The sound device. The unit mixes at 32 728.5 Hz; the device wants its own rate: a ring of
//! stereo samples the machine fills each frame and the device's callback drains, resampled
//! linearly, its speed nudged to keep the ring about a tenth of a second full (the machine runs on
//! the wall clock, the device on its own).
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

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
}

impl Ring {
    pub fn new() -> Arc<Ring> {
        Arc::new(Ring {
            q: Mutex::new(VecDeque::new()),
            voices: Mutex::new(Vec::new()),
            volume: AtomicU32::new(1.0f32.to_bits()),
            underruns: AtomicU64::new(0),
            primed: AtomicBool::new(false),
        })
    }

    pub fn set_volume(&self, v: f32) {
        self.volume.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Output frames where the ring ran dry after priming.
    pub fn underruns(&self) -> u64 {
        self.underruns.load(Ordering::Relaxed)
    }

    /// Pauses draining (e.g. menu pause or cutscene skip) without counting silence as an underrun.
    pub fn suspend(&self) {
        self.primed.store(false, Ordering::Relaxed);
    }

    /// A menu cue over the game's sound (a few at once at most: the oldest goes).
    pub fn play(&self, cue: &Arc<crate::uisound::Cue>) {
        let mut v = self.voices.lock().unwrap();
        if v.len() >= 4 {
            v.remove(0);
        }
        v.push(Voice { cue: cue.clone(), pos: 0.0 });
    }

    /// Interleaved stereo samples from the machine. Past half a second the oldest go (the device
    /// stopped, or the machine runs ahead of it).
    pub fn push(&self, s: &[i16]) {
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
}
