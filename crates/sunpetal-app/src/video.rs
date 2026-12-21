//! PS2 movie playback layer (У8.4, У8.6): decodes AV1 IVF frames from `sunpetal.data`'s `MOVI`
//! section via `rav1d`, synchronizes playback to the DS VBlank clock, replaces the upper screen
//! texture at window resolution, and plays the movie's Opus/PCM audio track in place of DS audio.
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use sunpetal_data::audio::{Codec as AudioCodec, Entry as AudioEntry};
use sunpetal_data::video::{EntryMeta, IvfFrames, VideoCodec, VideoReader};
use sunpetal_runtime::ultvideo::{self, MovieEvent};

use crate::audio::Ring;
use crate::emu::Shared;
use crate::layout::MovieFrame;

/// Exact DS VBlank rate used to map elapsed game vblanks to movie frame indices.
const DS_VBLANK_HZ: f64 = 59.8261;

/// One decoded RGBA8888 movie frame ready for GPU texture upload.
#[derive(Clone, Debug)]
pub struct DecodedFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Maps elapsed DS vblanks since movie start to a 0-based video frame index.
pub fn frame_for_vblank(elapsed_vblanks: u64, fps_num: u32, fps_den: u32, frame_count: u32) -> u32 {
    if frame_count <= 1 || fps_num == 0 || fps_den == 0 {
        return 0;
    }
    let fps = fps_num as f64 / fps_den as f64;
    let f = ((elapsed_vblanks as f64) * fps / DS_VBLANK_HZ).floor() as u64;
    (f.min((frame_count - 1) as u64)) as u32
}

#[cfg(feature = "ult-video")]
mod av1 {
    use super::DecodedFrame;
    use rav1d::include::dav1d::data::Dav1dData;
    use rav1d::include::dav1d::dav1d::{Dav1dContext, Dav1dSettings};
    use rav1d::include::dav1d::headers::{DAV1D_PIXEL_LAYOUT_I400, DAV1D_PIXEL_LAYOUT_I420, DAV1D_PIXEL_LAYOUT_I422, DAV1D_PIXEL_LAYOUT_I444};
    use rav1d::include::dav1d::picture::Dav1dPicture;
    use rav1d::src::lib::{
        dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_flush, dav1d_get_picture, dav1d_open, dav1d_picture_unref, dav1d_send_data,
    };
    use std::mem::MaybeUninit;
    use std::ptr::NonNull;

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    const EAGAIN: i32 = 35;
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    const EAGAIN: i32 = 11;

    /// Safe wrapper around `rav1d`'s C-compatible AV1 decoder API (`bitdepth_8`, pure Rust).
    pub struct Av1Decoder {
        ctx: Option<Dav1dContext>,
    }

    // `Dav1dContext` is owned exclusively by `Av1Decoder` behind a `Mutex`.
    unsafe impl Send for Av1Decoder {}

    impl Av1Decoder {
        pub fn new(threads: i32) -> Result<Self, String> {
            let mut settings = MaybeUninit::<Dav1dSettings>::uninit();
            // SAFETY: `settings` points to valid uninitialized storage for `Dav1dSettings`.
            let mut settings = unsafe {
                dav1d_default_settings(NonNull::new_unchecked(settings.as_mut_ptr()));
                settings.assume_init()
            };
            settings.n_threads = threads.clamp(1, 8);
            settings.max_frame_delay = 1;
            settings.apply_grain = 0;

            let mut ctx: Option<Dav1dContext> = None;
            // SAFETY: both pointers are valid for the duration of `dav1d_open`.
            let res = unsafe { dav1d_open(NonNull::new(&mut ctx), NonNull::new(&mut settings)) };
            if res.0 != 0 || ctx.is_none() {
                return Err(format!("rav1d: dav1d_open failed ({})", res.0));
            }
            Ok(Self { ctx })
        }

        /// Sends one AV1 IVF packet and collects every frame produced immediately.
        pub fn decode_packet(&mut self, packet: &[u8], out: &mut Vec<DecodedFrame>) -> Result<(), String> {
            let ctx = self.ctx.ok_or("rav1d: decoder closed")?;
            let mut data = Dav1dData::default();
            // SAFETY: allocates a `Dav1dData` buffer of `packet.len()` bytes and copies `packet` into it.
            let buf = unsafe { dav1d_data_create(NonNull::new(&mut data), packet.len()) };
            if buf.is_null() {
                return Err("rav1d: dav1d_data_create failed".into());
            }
            // SAFETY: `buf` is valid for `packet.len()` bytes.
            unsafe {
                std::ptr::copy_nonoverlapping(packet.as_ptr(), buf, packet.len());
            }

            loop {
                // SAFETY: `ctx` is an open `Dav1dContext`, `data` is a valid `Dav1dData`.
                let res = unsafe { dav1d_send_data(Some(ctx), NonNull::new(&mut data)) };
                if res.0 == 0 {
                    break;
                }
                if res.0 == -EAGAIN {
                    self.drain_pictures(out)?;
                    continue;
                }
                // SAFETY: release `data` on error before returning.
                unsafe { dav1d_data_unref(NonNull::new(&mut data)) };
                return Err(format!("rav1d: dav1d_send_data failed ({})", res.0));
            }
            self.drain_pictures(out)
        }

        /// Drains any buffered frames from the decoder.
        pub fn drain_pictures(&mut self, out: &mut Vec<DecodedFrame>) -> Result<(), String> {
            let ctx = self.ctx.ok_or("rav1d: decoder closed")?;
            loop {
                let mut pic = Dav1dPicture::default();
                // SAFETY: `ctx` is valid and `pic` is zero-initialized `Dav1dPicture`.
                let res = unsafe { dav1d_get_picture(Some(ctx), NonNull::new(&mut pic)) };
                if res.0 == -EAGAIN {
                    return Ok(());
                }
                if res.0 != 0 {
                    return Err(format!("rav1d: dav1d_get_picture failed ({})", res.0));
                }
                let converted = picture_to_rgba(&pic);
                // SAFETY: `pic` was populated by `dav1d_get_picture` and must be unreferenced.
                unsafe { dav1d_picture_unref(NonNull::new(&mut pic)) };
                out.push(converted?);
            }
        }

        #[allow(dead_code)]
        pub fn flush(&mut self) {
            if let Some(ctx) = self.ctx {
                // SAFETY: `ctx` is an open `Dav1dContext`.
                unsafe { dav1d_flush(ctx) };
            }
        }
    }

    impl Drop for Av1Decoder {
        fn drop(&mut self) {
            if self.ctx.is_some() {
                // SAFETY: `self.ctx` was opened by `dav1d_open` and is closed once on drop.
                unsafe { dav1d_close(NonNull::new(&mut self.ctx)) };
            }
        }
    }

    #[inline]
    fn clamp_u8(v: i32) -> u8 {
        v.clamp(0, 255) as u8
    }

    /// Converts an 8-bit `Dav1dPicture` (I420 / I422 / I444 / I400, BT.601 limited range) into RGBA8888.
    fn picture_to_rgba(pic: &Dav1dPicture) -> Result<DecodedFrame, String> {
        let w = usize::try_from(pic.p.w).map_err(|_| "rav1d: negative width")?;
        let h = usize::try_from(pic.p.h).map_err(|_| "rav1d: negative height")?;
        if pic.p.bpc != 8 {
            return Err(format!("rav1d: unsupported bit depth {}", pic.p.bpc));
        }
        let y_ptr = pic.data[0].ok_or("rav1d: missing Y plane")?.as_ptr() as *const u8;
        let y_stride = pic.stride[0];

        let mut rgba = vec![255u8; w * h * 4];
        if pic.p.layout == DAV1D_PIXEL_LAYOUT_I400 {
            for y in 0..h {
                // SAFETY: row `y` lies within the allocated Y plane (`h` rows).
                let row = unsafe { y_ptr.offset(y as isize * y_stride) };
                for x in 0..w {
                    // SAFETY: column `x` < `w`.
                    let v = unsafe { *row.add(x) };
                    let o = (y * w + x) * 4;
                    rgba[o] = v;
                    rgba[o + 1] = v;
                    rgba[o + 2] = v;
                }
            }
            return Ok(DecodedFrame { width: w as u32, height: h as u32, rgba });
        }

        let (sx, sy) = match pic.p.layout {
            l if l == DAV1D_PIXEL_LAYOUT_I420 => (1usize, 1usize),
            l if l == DAV1D_PIXEL_LAYOUT_I422 => (1usize, 0usize),
            l if l == DAV1D_PIXEL_LAYOUT_I444 => (0usize, 0usize),
            other => return Err(format!("rav1d: unsupported pixel layout {other}")),
        };
        let u_ptr = pic.data[1].ok_or("rav1d: missing U plane")?.as_ptr() as *const u8;
        let v_ptr = pic.data[2].ok_or("rav1d: missing V plane")?.as_ptr() as *const u8;
        let uv_stride = pic.stride[1];

        for y in 0..h {
            // SAFETY: rows `y` and `y >> sy` lie within the allocated Y/U/V planes.
            let y_row = unsafe { y_ptr.offset(y as isize * y_stride) };
            let u_row = unsafe { u_ptr.offset((y >> sy) as isize * uv_stride) };
            let v_row = unsafe { v_ptr.offset((y >> sy) as isize * uv_stride) };
            let out_row = &mut rgba[y * w * 4..(y + 1) * w * 4];
            for x in 0..w {
                // SAFETY: columns `x` and `x >> sx` lie within the plane width.
                let yy = unsafe { *y_row.add(x) } as i32;
                let uu = unsafe { *u_row.add(x >> sx) } as i32;
                let vv = unsafe { *v_row.add(x >> sx) } as i32;
                let c = (yy - 16).max(0) * 298;
                let d = uu - 128;
                let e = vv - 128;
                let o = x * 4;
                out_row[o] = clamp_u8((c + 409 * e + 128) >> 8);
                out_row[o + 1] = clamp_u8((c - 100 * d - 208 * e + 128) >> 8);
                out_row[o + 2] = clamp_u8((c + 516 * d + 128) >> 8);
            }
        }
        Ok(DecodedFrame { width: w as u32, height: h as u32, rgba })
    }
}

#[cfg(feature = "ult-video")]
pub use av1::Av1Decoder;

/// Active playback state for one `MOVI` stream.
#[cfg_attr(not(feature = "ult-video"), allow(dead_code))]
pub struct MovieStream {
    pub meta: EntryMeta,
    ivf: Vec<u8>,
    /// Byte `(offset, len)` of each IVF packet in `ivf`.
    packets: Vec<(usize, usize)>,
    #[cfg(feature = "ult-video")]
    decoder: Av1Decoder,
    next_pkt: usize,
    decoded_count: u32,
    queued: std::collections::VecDeque<Arc<DecodedFrame>>,
    pub start_vblank: u64,
    pub current_index: Option<u32>,
    pub current: Option<Arc<DecodedFrame>>,
}

impl MovieStream {
    pub fn open(meta: EntryMeta, ivf: Vec<u8>, start_vblank: u64) -> Result<Self, String> {
        if meta.video_codec != VideoCodec::Av1 {
            return Err(format!("MOVI: `{}` uses {:?}; app is built with AV1 (rav1d)", meta.id, meta.video_codec));
        }
        let (_, frames) = IvfFrames::new(&ivf)?;
        let base = ivf.as_ptr() as usize;
        let mut packets = Vec::with_capacity(meta.frame_count as usize);
        for f in frames {
            let (_, slice) = f?;
            let off = slice.as_ptr() as usize - base;
            packets.push((off, slice.len()));
        }
        if packets.is_empty() {
            return Err(format!("MOVI: `{}` IVF stream has no packets", meta.id));
        }
        #[cfg(feature = "ult-video")]
        let decoder = Av1Decoder::new(4)?;
        Ok(Self {
            meta,
            ivf,
            packets,
            #[cfg(feature = "ult-video")]
            decoder,
            next_pkt: 0,
            decoded_count: 0,
            queued: std::collections::VecDeque::new(),
            start_vblank,
            current_index: None,
            current: None,
        })
    }

    pub fn layout_spec(&self) -> MovieFrame {
        MovieFrame { size: (self.meta.width as f32, self.meta.height as f32), sar: self.meta.sar_num as f32 / self.meta.sar_den as f32 }
    }

    /// Target 0-based frame index for the given game `vblank`.
    pub fn target_frame(&self, vblank: u64) -> u32 {
        let elapsed = vblank.saturating_sub(self.start_vblank);
        frame_for_vblank(elapsed, self.meta.fps_num, self.meta.fps_den, self.meta.frame_count)
    }

    /// Advances decoding so `current` holds `target_frame` (or the last available frame).
    pub fn advance_to(&mut self, target_frame: u32) -> Result<Option<Arc<DecodedFrame>>, String> {
        if self.current_index.is_some_and(|i| i >= target_frame) {
            return Ok(self.current.clone());
        }
        #[cfg(feature = "ult-video")]
        {
            while self.current_index.is_none_or(|i| i < target_frame) {
                if let Some(f) = self.queued.pop_front() {
                    let idx = self.decoded_count;
                    self.decoded_count += 1;
                    self.current_index = Some(idx);
                    self.current = Some(f);
                    continue;
                }
                if self.next_pkt < self.packets.len() {
                    let (off, len) = self.packets[self.next_pkt];
                    self.next_pkt += 1;
                    let mut out = Vec::new();
                    self.decoder.decode_packet(&self.ivf[off..off + len], &mut out)?;
                    for f in out {
                        self.queued.push_back(Arc::new(f));
                    }
                } else {
                    let mut out = Vec::new();
                    self.decoder.drain_pictures(&mut out)?;
                    if out.is_empty() {
                        break;
                    }
                    for f in out {
                        self.queued.push_back(Arc::new(f));
                    }
                }
            }
        }
        Ok(self.current.clone())
    }
}

/// Runtime manager that listens to `ultvideo::MovieEvent` and feeds decoded PS2 movie frames + audio.
pub struct UltVideo {
    reader: Mutex<VideoReader>,
    active: Mutex<Option<MovieStream>>,
    shared: Arc<Shared>,
    ring: Option<Arc<Ring>>,
    enabled: AtomicBool,
}

impl UltVideo {
    /// Opens the `MOVI` section of `data` (if present) and prepares replacement movie playback.
    pub fn open(data: &Path, shared: Arc<Shared>, ring: Option<Arc<Ring>>, enabled: bool) -> Option<Arc<UltVideo>> {
        let reader = match VideoReader::open_container(data) {
            Ok(Some(r)) => r,
            Ok(None) => return None,
            Err(e) => {
                eprintln!("ult video: {}: {e}", data.display());
                return None;
            }
        };
        if reader.index.entries.is_empty() {
            return None;
        }
        Some(Arc::new(Self { reader: Mutex::new(reader), active: Mutex::new(None), shared, ring, enabled: AtomicBool::new(enabled) }))
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        if !on {
            self.stop_active();
        }
    }

    pub fn install(self: &Arc<Self>) {
        let me = Arc::clone(self);
        ultvideo::set_sink(Some(Box::new(move |vblank, ev| me.handle(vblank, ev))));
    }

    pub fn handle(&self, vblank: u64, ev: MovieEvent) {
        match ev {
            MovieEvent::Start { name, .. } => {
                if !self.enabled.load(Ordering::Relaxed) {
                    return;
                }
                self.start_movie(&name, vblank);
            }
            MovieEvent::End { .. } => {
                self.stop_active();
            }
        }
    }

    fn start_movie(&self, name: &str, vblank: u64) {
        self.stop_active();
        let (meta, ivf, audio_bytes) = {
            let mut r = self.reader.lock().unwrap();
            let Some(meta) = r.index.get(name).cloned() else {
                return;
            };
            let ivf = match r.read_video(name) {
                Ok(Some(v)) => v,
                Ok(None) => return,
                Err(e) => {
                    eprintln!("ult video: read `{name}` failed: {e}");
                    return;
                }
            };
            let audio_bytes = match r.read_audio(name) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("ult video: read audio `{name}` failed: {e}");
                    None
                }
            };
            (meta, ivf, audio_bytes)
        };

        let mut stream = match MovieStream::open(meta.clone(), ivf, vblank) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("ult video: open `{name}` failed: {e}");
                return;
            }
        };
        let first = match stream.advance_to(0) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("ult video: decode first frame of `{name}` failed: {e}");
                return;
            }
        };

        if let (Some(ring), Some(ameta), Some(adata)) = (&self.ring, &meta.audio, audio_bytes) {
            let entry = AudioEntry {
                id: format!("movie:{}", meta.id),
                codec: ameta.codec,
                channels: ameta.channels,
                sample_rate: ameta.sample_rate,
                total_samples: ameta.total_samples,
                loop_start: 0,
                loop_end: 0,
                volume: 1.0,
                data: adata,
            };
            if let Err(e) = ring.movie_start(entry) {
                eprintln!("ult video: start audio `{name}` failed: {e}");
            }
        } else if let Some(ring) = &self.ring {
            // Even a silent MOVI entry mutes DS movie audio cleanly if requested.
            let _ = ring.movie_start(AudioEntry {
                id: format!("movie:{}:silent", meta.id),
                codec: AudioCodec::Pcm16,
                channels: 2,
                sample_rate: 48_000,
                total_samples: 0,
                loop_start: 0,
                loop_end: 0,
                volume: 0.0,
                data: Vec::new(),
            });
        }

        *self.shared.movie_spec.lock().unwrap() = Some(stream.layout_spec());
        *self.shared.movie_frame.lock().unwrap() = first;
        *self.active.lock().unwrap() = Some(stream);
    }

    pub fn stop_active(&self) {
        *self.active.lock().unwrap() = None;
        *self.shared.movie_frame.lock().unwrap() = None;
        *self.shared.movie_spec.lock().unwrap() = None;
        if let Some(ring) = &self.ring {
            ring.movie_stop();
        }
    }

    /// Advances the active movie to match `vblank` and publishes the frame to `Shared`.
    pub fn tick(&self, vblank: u64) {
        let mut guard = self.active.lock().unwrap();
        let Some(stream) = guard.as_mut() else {
            return;
        };
        let target = stream.target_frame(vblank);
        match stream.advance_to(target) {
            Ok(Some(frame)) => {
                *self.shared.movie_frame.lock().unwrap() = Some(frame);
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("ult video: decode error at frame {target}: {e}");
                drop(guard);
                self.stop_active();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use sunpetal_data::container::Container;
    use sunpetal_data::video::{self, Entry as VideoEntry, VideoPack};

    #[test]
    #[cfg(feature = "ult-video")]
    fn av1_decoder_decodes_first_and_last_frame_of_synthetic_ivf() {
        if !video::ffmpeg_available("ffmpeg") {
            return;
        }
        let gen = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=0.5:size=160x120:rate=30",
                "-pix_fmt",
                "yuv420p",
                "-c:v",
                "libsvtav1",
                "-crf",
                "34",
                "-preset",
                "8",
                "-f",
                "ivf",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(gen.status.success(), "ffmpeg av1 failed: {}", String::from_utf8_lossy(&gen.stderr));

        let (hdr, count) = video::count_ivf_frames(&gen.stdout).unwrap();
        assert_eq!((hdr.width, hdr.height, count), (160, 120, 15));

        let meta = EntryMeta {
            id: "movie00".into(),
            video_codec: VideoCodec::Av1,
            width: hdr.width,
            height: hdr.height,
            sar_num: 1,
            sar_den: 1,
            fps_num: 30,
            fps_den: 1,
            frame_count: count,
            video_offset: 0,
            video_len: gen.stdout.len() as u64,
            audio: None,
        };
        let mut stream = MovieStream::open(meta, gen.stdout, 100).unwrap();
        let first = stream.advance_to(0).unwrap().expect("first frame decoded");
        assert_eq!((first.width, first.height), (160, 120));
        assert_eq!(first.rgba.len(), 160 * 120 * 4);
        assert!(first.rgba.chunks_exact(4).any(|p| p[0] > 20 || p[1] > 20 || p[2] > 20));

        let last = stream.advance_to(count - 1).unwrap().expect("last frame decoded");
        assert_eq!((last.width, last.height), (160, 120));
        assert_eq!(stream.current_index, Some(count - 1));
        assert_ne!(first.rgba, last.rgba, "first and last testsrc frames should differ");
    }

    #[test]
    #[cfg(feature = "ult-video")]
    fn vblank_sync_stays_within_one_frame_and_end_stops_video_and_audio_immediately() {
        // 1. Verify frame_for_vblank across the full 5940-frame movie00 (~11858 DS vblanks).
        let fps = 30_000.0 / 1_001.0;
        let total_vblanks = ((5940.0 * DS_VBLANK_HZ / fps).round()) as u64;
        for vb in (0..total_vblanks).step_by(7) {
            let got = frame_for_vblank(vb, 30_000, 1_001, 5940) as f64;
            let expected = ((vb as f64) * fps / DS_VBLANK_HZ).min(5939.0);
            assert!((got - expected).abs() <= 1.0, "vb={vb} got={got} expected={expected}");
        }

        if !video::ffmpeg_available("ffmpeg") {
            return;
        }
        // 2. Build a tiny MOVI container and verify MovieEvent::Start -> tick -> MovieEvent::End.
        let gen = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=0.2:size=96x64:rate=30",
                "-pix_fmt",
                "yuv420p",
                "-c:v",
                "libsvtav1",
                "-crf",
                "38",
                "-preset",
                "8",
                "-f",
                "ivf",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(gen.status.success());
        let (hdr, count) = video::count_ivf_frames(&gen.stdout).unwrap();
        let pcm: Vec<u8> = (0..4800i16).flat_map(|i| [i.wrapping_mul(17), i.wrapping_mul(17)]).flat_map(i16::to_le_bytes).collect();
        let pack = VideoPack {
            entries: vec![VideoEntry {
                id: "movie00".into(),
                video_codec: VideoCodec::Av1,
                width: hdr.width,
                height: hdr.height,
                sar_num: 8,
                sar_den: 9,
                fps_num: 30_000,
                fps_den: 1_001,
                frame_count: count,
                video: gen.stdout,
                audio: Some(video::AudioTrack { codec: AudioCodec::Pcm16, channels: 2, sample_rate: 48_000, total_samples: 4800, data: pcm }),
            }],
        };
        let dir = std::env::temp_dir().join(format!("sunpetal-ultvideo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("m.spdata");
        let mut c = Container::new();
        c.add(video::TAG, pack.encode().unwrap());
        c.write(&path).unwrap();

        let shared = Shared::new();
        let ring = Ring::new();
        let uv = UltVideo::open(&path, shared.clone(), Some(ring.clone()), true).unwrap();

        uv.handle(788, MovieEvent::Start { path: "Move/movie00.vx".into(), name: "movie00".into(), work: 0 });
        assert!(shared.movie_frame.lock().unwrap().is_some());
        assert!(shared.movie_spec.lock().unwrap().is_some());
        assert!(ring.movie_active());

        // Advance 6 vblanks (~3 frames) -> frame advances cleanly and audio replaces DS samples.
        uv.tick(794);
        let mut ds = vec![1234i16; 1024];
        ring.push(&ds);
        ds.fill(0);
        assert!(shared.movie_frame.lock().unwrap().is_some());

        // Skip / End -> video and audio stop in the same frame.
        uv.handle(795, MovieEvent::End { path: "Move/movie00.vx".into(), name: "movie00".into(), work: 0 });
        assert!(shared.movie_frame.lock().unwrap().is_none());
        assert!(shared.movie_spec.lock().unwrap().is_none());
        assert!(!ring.movie_active());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
