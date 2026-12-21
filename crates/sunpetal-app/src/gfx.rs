//! The GPU: the two screens as separate 256x192 textures, drawn as quads wherever the layout puts
//! them, at the window's resolution (nearest or linear filtering); and the settings menu over them.
use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use winit::window::Window;

use crate::effects::Effects;
use crate::layout::Layout;
use crate::post;

/// The glow's size: 16 across, 12 rows for each screen.
const GLOW_W: usize = 16;
const GLOW_H: usize = 24;

const SHADER: &str = r#"
struct Quad {
    rect: vec4<f32>,   // x0, y0, x1, y1 in clip space
    fx: vec4<f32>,     // scanlines, grid, vignette, sharp
    color: vec4<f32>,  // saturation, contrast, brightness, gamma
    dims: vec4<f32>,   // the texture's width and height, the window's pixels per DS pixel
    uvr: vec4<f32>,    // the part of the texture shown: u0, v0, u1, v1
    sm: vec4<f32>,     // 2D smoothing: mode (0 off, 1 smooth, 2 soft), strength, texels per DS pixel
};
@group(0) @binding(0) var<uniform> q: Quad;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) loc: vec2<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    // a strip: (0,0) (1,0) (0,1) (1,1), the texture's top row at the rect's top (y0)
    let c = vec2<f32>(f32(i & 1u), f32((i >> 1u) & 1u));
    var o: Out;
    o.pos = vec4<f32>(mix(q.rect.x, q.rect.z, c.x), mix(q.rect.y, q.rect.w, c.y), 0.0, 1.0);
    o.uv = mix(q.uvr.xy, q.uvr.zw, c);
    o.loc = c;
    return o;
}

// A DS pixel's colour (the 2D layers are repeated per pixel at higher scales).
fn ds_px(i: vec2<i32>, cells: vec2<i32>, s: i32) -> vec3<f32> {
    let c = clamp(i, vec2<i32>(0), cells - vec2<i32>(1));
    return textureLoad(tex, c * s + vec2<i32>(s / 2), 0).rgb;
}

fn cr4(p: vec4<f32>, x: f32) -> f32 {
    return 0.5 * (2.0 * p.y + (p.z - p.x) * x + (2.0 * p.x - 5.0 * p.y + 4.0 * p.z - p.w) * x * x + (3.0 * p.y - p.x - 3.0 * p.z + p.w) * x * x * x);
}

fn cr_t(t: array<vec4<f32>, 4>, f: vec2<f32>) -> f32 {
    return clamp(cr4(vec4<f32>(cr4(t[0], f.x), cr4(t[1], f.x), cr4(t[2], f.x), cr4(t[3], f.x)), f.y), 0.0, 1.0);
}

// Text and interface made smooth: where the 4x4 DS pixels round are (nearly) two colours with a strong
// contrast, the edge between them is rebuilt from a Catmull-Rom blend of "how much of the one colour"
// and cut with an edge about one (smooth) or 2.5 (soft) window pixels wide. Elsewhere `plain` is kept.
fn smooth2d(uv: vec2<f32>, plain: vec3<f32>) -> vec3<f32> {
    let s = max(i32(q.sm.z + 0.5), 1);
    let cells = vec2<i32>(textureDimensions(tex)) / vec2<i32>(s);
    let p = uv * vec2<f32>(cells);
    let fw = max(max(fwidth(p.x), fwidth(p.y)), 0.0001);
    let b = floor(p - vec2<f32>(0.5));
    let f = p - vec2<f32>(0.5) - b;
    let bi = vec2<i32>(b);
    var n: array<vec3<f32>, 16>;
    for (var j = 0; j < 4; j = j + 1) {
        for (var i = 0; i < 4; i = i + 1) {
            n[j * 4 + i] = ds_px(bi + vec2<i32>(i - 1, j - 1), cells, s);
        }
    }
    if (s > 1) {
        // the 3D is drawn at a finer grid than the DS pixels: leave any block that is not flat
        for (var j = 1; j < 3; j = j + 1) {
            for (var i = 1; i < 3; i = i + 1) {
                let o = clamp(bi + vec2<i32>(i - 1, j - 1), vec2<i32>(0), cells - vec2<i32>(1)) * s;
                let a = textureLoad(tex, o, 0).rgb;
                let z = textureLoad(tex, o + vec2<i32>(s - 1), 0).rgb;
                let d = max(abs(a - n[j * 4 + i]), abs(z - n[j * 4 + i]));
                if (max(d.x, max(d.y, d.z)) > 0.004) {
                    return plain;
                }
            }
        }
    }
    var lo = n[0];
    var hi = n[0];
    for (var k = 1; k < 16; k = k + 1) {
        let l = dot(n[k], vec3<f32>(0.299, 0.587, 0.114));
        if (l < dot(lo, vec3<f32>(0.299, 0.587, 0.114))) { lo = n[k]; }
        if (l > dot(hi, vec3<f32>(0.299, 0.587, 0.114))) { hi = n[k]; }
    }
    let ax = hi - lo;
    let l2 = dot(ax, ax);
    if (l2 < 0.0625) {
        return plain;
    }
    var t: array<vec4<f32>, 4>;
    var resid = 0.0;
    var mid = 0.0;
    for (var j = 0; j < 4; j = j + 1) {
        var row = vec4<f32>(0.0);
        for (var i = 0; i < 4; i = i + 1) {
            let v = n[j * 4 + i] - lo;
            let tt = clamp(dot(v, ax) / l2, 0.0, 1.0);
            let r = v - ax * tt;
            resid = max(resid, length(r));
            mid = mid + min(tt, 1.0 - tt) * 2.0 / 16.0;
            row[i] = tt;
        }
        t[j] = row;
    }
    // how text-like the neighbourhood is: one colour line, few in-between values
    let m = (1.0 - smoothstep(0.12, 0.30, resid)) * (1.0 - smoothstep(0.35, 0.55, mid));
    let w = q.sm.y * m;
    if (w <= 0.0) {
        return plain;
    }
    let tc = cr_t(t, f);
    let e = 0.5 * fw;
    let g = (abs(cr_t(t, f + vec2<f32>(e, 0.0)) - cr_t(t, f - vec2<f32>(e, 0.0))) + abs(cr_t(t, f + vec2<f32>(0.0, e)) - cr_t(t, f - vec2<f32>(0.0, e)))) / (2.0 * e);
    let edge = select(1.0, 2.5, q.sm.x > 1.5);
    let wd = max(g * fw * edge * 0.5, 0.001);
    let a = smoothstep(0.5 - wd, 0.5 + wd, tc);
    return mix(plain, mix(lo, hi, a), w);
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    let ts = q.dims.xy;
    var uv = in.uv;
    if (q.fx.w > 0.5) {
        // sharp pixels: nearest in the middle of a texel, a linear blend only over the edge
        let p = uv * ts;
        let pi = floor(p);
        let w = max(fwidth(p), vec2<f32>(0.0001));
        uv = (pi + 0.5 + clamp((p - pi - 0.5) / w, vec2<f32>(-0.5), vec2<f32>(0.5))) / ts;
    }
    if (q.dims.w > 0.5) {
        // a round patch: the circle in the rectangle only
        let r = (in.loc - vec2<f32>(0.5)) * 2.0;
        if (dot(r, r) > 1.0) {
            discard;
        }
    }
    var c = textureSample(tex, samp, uv).rgb;
    if (q.sm.x > 0.5) {
        c = smooth2d(in.uv, c);
    }
    // the DS's own pixels and lines, only where the window has room to show them
    let room = clamp(q.dims.z - 1.0, 0.0, 1.0);
    let fr = fract(in.uv * ts / (ts.y / 192.0));
    let line = 0.5 + 0.5 * cos((fr.y - 0.5) * 6.2831853);
    c = c * (1.0 - q.fx.x * room * (1.0 - line));
    let e = min(min(fr.x, 1.0 - fr.x), min(fr.y, 1.0 - fr.y));
    c = c * (1.0 - q.fx.y * room * (1.0 - smoothstep(0.0, 0.3, e)));
    let d = in.loc - vec2<f32>(0.5);
    c = c * (1.0 - q.fx.z * dot(d, d) * 2.0);
    let luma = dot(c, vec3<f32>(0.299, 0.587, 0.114));
    c = mix(vec3<f32>(luma), c, q.color.x);
    c = (c - vec3<f32>(0.5)) * q.color.y + vec3<f32>(0.5 + q.color.z);
    c = pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / q.color.w));
    return vec4<f32>(c, 1.0);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Quad {
    rect: [f32; 4],
    fx: [f32; 4],
    color: [f32; 4],
    dims: [f32; 4],
    uvr: [f32; 4],
    sm: [f32; 4],
}

/// The whole texture.
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// What a layout's patches may be at most (one set of uniforms each).
const MAX_PATCHES: usize = 4;

/// Another quad of a screen's texture (a patch: a part of it drawn elsewhere).
struct Extra {
    uniform: wgpu::Buffer,
    bind_nearest: wgpu::BindGroup,
    bind_linear: wgpu::BindGroup,
}

struct Screen {
    texture: wgpu::Texture,
    uniform: wgpu::Buffer,
    bind_nearest: wgpu::BindGroup,
    bind_linear: wgpu::BindGroup,
    extras: Vec<Extra>,
}

pub struct Gfx {
    /// The window and its egui input; `None` when the picture is drawn off screen (`Gfx::offscreen`).
    window: Option<(Arc<Window>, egui_winit::State)>,
    egui_ctx: egui::Context,
    /// Off screen: the texture drawn into instead of the window's surface, and egui's points per pixel.
    offscreen: Option<(wgpu::Texture, f32)>,
    /// Keys the pad presses for the menu (its arrows, Enter, Escape), given to egui with the next frame's input.
    pad_keys: Vec<(egui::Key, egui::Modifiers)>,
    egui_renderer: egui_wgpu::Renderer,
    bgl: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    linear_sampler: wgpu::Sampler,
    /// The screens' textures are this many times 256x192.
    scale: usize,
    surface: Option<wgpu::Surface<'static>>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    post_kit: post::Kit,
    /// Made when bloom or FXAA is first on, again when the window's size changes.
    post: Option<post::Targets>,
    screens: [Screen; 2],
    /// A small picture of the screens' colours, stretched over the window behind them.
    glow: Screen,
    glow_grid: Vec<f32>,
    /// Draw the glow behind the screens (else black).
    pub background: bool,
    /// Behind a lone screen the window's bars carry its edge rows on (the texture drawn over the whole window, its
    /// edge pixels held), instead of the glow.
    pub edge_bars: bool,
    /// A file to write the window's picture to after the next frame (F10).
    pub capture: Option<std::path::PathBuf>,
    /// Recording of the window's frames (`SUNPETAL_REC=1`); the DS frame number and a journal line of the frame to record.
    rec: Option<RecState>,
    pub rec_vblank: u64,
    pub rec_journal: String,
    /// The colour the picture's edges all have (a logo on white): the bars take it, no glow.
    pub bar_color: Option<[f32; 3]>,
    /// The widened upper screen (3D with the view opened sideways), its scale and how many pixels
    /// it has beyond the 256 on each side.
    wide_screen: Option<(Screen, usize, usize)>,
    /// The upper screen is drawn from `wide_screen` (set by `upload_wide`, cleared by `upload`).
    pub wide_e: usize,
    /// PS2 replacement movie texture (У8.4): drawn as the upper screen at native movie resolution.
    movie_screen: Option<(Screen, u32, u32)>,
    movie_active: bool,
    pub linear: bool,
    /// Pixels kept free at the bottom of the window (the touch controls' band).
    pub reserve: f32,
}

/// The index of a patch's uniform, for the drawing pass.
struct Extra2(usize);

fn make_screen(device: &wgpu::Device, bgl: &wgpu::BindGroupLayout, nearest: &wgpu::Sampler, linear: &wgpu::Sampler, scale: usize, label: &str) -> Screen {
    make_texture(device, bgl, nearest, linear, 256 * scale as u32, 192 * scale as u32, label)
}

fn make_texture(device: &wgpu::Device, bgl: &wgpu::BindGroupLayout, nearest: &wgpu::Sampler, linear: &wgpu::Sampler, width: u32, height: u32, label: &str) -> Screen {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let buffer = || {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<Quad>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    let bind = |uniform: &wgpu::Buffer, s: &wgpu::Sampler| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(s) },
            ],
        })
    };
    let uniform = buffer();
    let extras = (0..MAX_PATCHES + 1)
        .map(|_| {
            let u = buffer();
            Extra { bind_nearest: bind(&u, nearest), bind_linear: bind(&u, linear), uniform: u }
        })
        .collect();
    Screen { bind_nearest: bind(&uniform, nearest), bind_linear: bind(&uniform, linear), texture, uniform, extras }
}

/// A window frame being copied to a buffer by the GPU.
struct Flight {
    buf: wgpu::Buffer,
    size: (u32, u32),
    row: u32,
    bgra: bool,
    vblank: u64,
    journal: String,
    ready: Arc<std::sync::atomic::AtomicBool>,
}

/// Recording without stalling the GPU: the copy of frame N is read when it is done, a few frames later.
struct RecState {
    rec: crate::rec::Recorder,
    flying: std::collections::VecDeque<Flight>,
    pool: Vec<wgpu::Buffer>,
    last: Option<u64>,
}

impl RecState {
    const MAX_FLYING: usize = 3;

    fn new() -> RecState {
        RecState {
            rec: {
                let mut cfg = crate::rec::RecConfig::default();
                if let Some(k) = std::env::var("SUNPETAL_REC_SHRINK").ok().and_then(|v| v.parse::<u32>().ok()) {
                    cfg.shrink = k.clamp(1, 8);
                }
                crate::rec::Recorder::new(cfg)
            },
            flying: Default::default(),
            pool: Vec::new(),
            last: None,
        }
    }

    /// Adds the copy of the window's texture to the frame's commands (once per DS frame, not when the queue is full).
    fn begin(
        &mut self,
        device: &wgpu::Device,
        enc: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
        size: (u32, u32),
        bgra: bool,
        vblank: u64,
        journal: &str,
    ) -> Option<Flight> {
        if self.flying.len() >= Self::MAX_FLYING || self.last.is_some_and(|l| vblank <= l) {
            return None;
        }
        let (w, h) = size;
        let row = (w * 4).div_ceil(256) * 256;
        let bytes = (row * h) as u64;
        let buf = match self.pool.iter().position(|b| b.size() == bytes) {
            Some(i) => self.pool.swap_remove(i),
            None => device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("rec"),
                size: bytes,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
        };
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        self.last = Some(vblank);
        Some(Flight { buf, size, row, bgra, vblank, journal: journal.to_string(), ready: Arc::new(std::sync::atomic::AtomicBool::new(false)) })
    }

    /// Hands the finished copies, in order, to the recorder.
    fn drain(&mut self) {
        while self.flying.front().is_some_and(|f| f.ready.load(std::sync::atomic::Ordering::Acquire)) {
            let f = self.flying.pop_front().unwrap();
            let (w, h) = f.size;
            let mut data = Vec::with_capacity((w * h * 4) as usize);
            let ok = if let Ok(view) = f.buf.slice(..).get_mapped_range() {
                for y in 0..h as usize {
                    data.extend_from_slice(&view[y * f.row as usize..y * f.row as usize + w as usize * 4]);
                }
                true
            } else {
                false
            };
            f.buf.unmap();
            if !ok {
                continue;
            }
            let pixels = if f.bgra { crate::rec::Pixels::Bgra } else { crate::rec::Pixels::Rgba };
            self.rec.push(crate::rec::RawFrame { vblank: f.vblank, width: w, height: h, pixels, data, journal: f.journal });
            if self.pool.len() < 4 {
                self.pool.push(f.buf);
            }
        }
    }
}

impl Gfx {
    /// Saves the last `frames` DS frames of the recording to `dir`; `None` when not recording.
    /// With `mark`, the last saved frame's journal line gets `"mark":true`.
    pub fn rec_save(&self, frames: u64, dir: &std::path::Path, mark: bool) -> Option<std::io::Result<crate::rec::Saved>> {
        self.rec.as_ref().map(|st| st.rec.save_last(frames, dir, mark))
    }

    pub fn new(window: Arc<Window>) -> Result<Gfx, String> {
        let size = window.inner_size();
        let w = window.clone();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window).map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() }))
            .map_err(|e| format!("no GPU: {}", e))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).map_err(|e| e.to_string())?;
        let caps = surface.get_capabilities(&adapter);
        // the picture's colours are already what the screen shows: a format that does not convert
        let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            // COPY_SRC where the surface allows it: F10 writes the window's picture
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | (caps.usages & wgpu::TextureUsages::COPY_SRC),
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            // SUNPETAL_PRESENT=immediate|fifo and SUNPETAL_LATENCY=1..3: a way to test the windowed fps (B-11)
            present_mode: match std::env::var("SUNPETAL_PRESENT").as_deref() {
                Ok("immediate") => wgpu::PresentMode::AutoNoVsync,
                Ok("fifo") => wgpu::PresentMode::Fifo,
                _ => wgpu::PresentMode::AutoVsync,
            },
            desired_maximum_frame_latency: std::env::var("SUNPETAL_LATENCY").ok().and_then(|v| v.parse().ok()).filter(|n| (1..=3).contains(n)).unwrap_or(2),
            alpha_mode: caps.alpha_modes[0],
            color_space: wgpu::SurfaceColorSpace::Auto,
            view_formats: vec![],
        };
        surface.configure(&device, &config);
        let egui_ctx = egui::Context::default();
        let egui_state =
            egui_winit::State::new(egui_ctx.clone(), egui::ViewportId::ROOT, &*w, Some(w.scale_factor() as f32), None, Some(device.limits().max_texture_dimension_2d as usize));
        Ok(Self::build(device, queue, config, egui_ctx, Some((w, egui_state)), Some(surface), None))
    }

    /// The picture drawn into a texture of `w` by `h` (no window, no surface): what the window would show, for
    /// `capture` to write. `ppp` is egui's pixels per point (the window's scale factor: 2 on a Retina screen).
    pub fn offscreen(w: u32, h: u32, ppp: f32) -> Result<Gfx, String> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).map_err(|e| format!("no GPU: {}", e))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).map_err(|e| e.to_string())?;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: w.max(1),
            height: h.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Opaque,
            color_space: wgpu::SurfaceColorSpace::Auto,
            view_formats: vec![],
        };
        let tex = Self::target_texture(&device, &config);
        Ok(Self::build(device, queue, config, egui::Context::default(), None, None, Some((tex, ppp.max(0.25)))))
    }

    fn target_texture(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d { width: config.width, height: config.height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: config.usage,
            view_formats: &[],
        })
    }

    fn build(
        device: wgpu::Device,
        queue: wgpu::Queue,
        config: wgpu::SurfaceConfiguration,
        egui_ctx: egui::Context,
        window: Option<(Arc<Window>, egui_winit::State)>,
        surface: Option<wgpu::Surface<'static>>,
        offscreen: Option<(wgpu::Texture, f32)>,
    ) -> Gfx {
        let format = config.format;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("screens"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let entries = |_: ()| {
            [
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ]
        };
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries(()) });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&bgl)], immediate_size: 0 });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("screens"),
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(format.into())] }),
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let sampler = |f: wgpu::FilterMode| device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: f, min_filter: f, ..Default::default() });
        let (nearest, linear) = (sampler(wgpu::FilterMode::Nearest), sampler(wgpu::FilterMode::Linear));
        let screens = [make_screen(&device, &bgl, &nearest, &linear, 1, "upper"), make_screen(&device, &bgl, &nearest, &linear, 1, "lower")];
        let glow = make_texture(&device, &bgl, &nearest, &linear, GLOW_W as u32, GLOW_H as u32, "glow");
        egui_ctx.set_fonts(crate::fonts::definitions(None));
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, egui_wgpu::RendererOptions::default());
        let post_kit = post::Kit::new(&device, format);
        Gfx {
            window,
            egui_ctx,
            offscreen,
            pad_keys: Vec::new(),
            egui_renderer,
            bgl,
            nearest,
            linear_sampler: linear,
            scale: 1,
            surface,
            device,
            queue,
            config,
            pipeline,
            post_kit,
            post: None,
            screens,
            glow,
            glow_grid: vec![0.0; GLOW_W * GLOW_H * 3],
            background: true,
            edge_bars: false,
            capture: None,
            rec: std::env::var_os("SUNPETAL_REC").map(|_| RecState::new()),
            rec_vblank: 0,
            rec_journal: String::new(),
            bar_color: None,
            wide_screen: None,
            wide_e: 0,
            movie_screen: None,
            movie_active: false,
            linear: true,
            reserve: 0.0,
        }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        if let Some(s) = &self.surface {
            s.configure(&self.device, &self.config);
        }
        if let Some((t, _)) = &mut self.offscreen {
            *t = Self::target_texture(&self.device, &self.config);
        }
    }

    /// The window's size in pixels.
    pub fn window_size(&self) -> (f32, f32) {
        (self.config.width as f32, self.config.height as f32)
    }

    /// The size of the part of the window the screens are fitted into.
    pub fn size(&self) -> (f32, f32) {
        (self.config.width as f32, (self.config.height as f32 - self.reserve).max(1.0))
    }

    /// Uploads a picture at `scale` (both screens, RGBA, the upper first); the textures are made
    /// again when the scale changes.
    pub fn upload(&mut self, scale: usize, rgba: &[u8]) {
        self.wide_e = 0;
        if scale != self.scale {
            self.scale = scale;
            self.screens = [
                make_screen(&self.device, &self.bgl, &self.nearest, &self.linear_sampler, scale, "upper"),
                make_screen(&self.device, &self.bgl, &self.nearest, &self.linear_sampler, scale, "lower"),
            ];
        }
        let (w, h) = (256 * scale as u32, 192 * scale as u32);
        let n = (w * h * 4) as usize;
        self.update_glow(scale, rgba);
        for (s, data) in self.screens.iter().zip(rgba.chunks_exact(n)) {
            self.queue.write_texture(
                s.texture.as_image_copy(),
                data,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
        }
    }

    /// Uploads the widened upper screen (`(256 + 2 * e) * scale` by `192 * scale`, RGBA); the upper
    /// screen is drawn from it until the next `upload`.
    pub fn upload_wide(&mut self, scale: usize, e: usize, rgba: &[u8]) {
        let (w, h) = ((256 + 2 * e as u32) * scale as u32, 192 * scale as u32);
        if rgba.len() < (w * h * 4) as usize {
            return;
        }
        if self.wide_screen.as_ref().is_none_or(|(_, s, ee)| (*s, *ee) != (scale, e)) {
            let s = make_texture(&self.device, &self.bgl, &self.nearest, &self.linear_sampler, w, h, "upper wide");
            self.wide_screen = Some((s, scale, e));
        }
        if let Some((s, _, _)) = &self.wide_screen {
            self.queue.write_texture(
                s.texture.as_image_copy(),
                &rgba[..(w * h * 4) as usize],
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            self.wide_e = e;
        }
    }

    /// Uploads a decoded PS2 movie frame (У8.4) to the upper screen texture at window resolution.
    pub fn upload_movie(&mut self, w: u32, h: u32, rgba: &[u8]) {
        if w == 0 || h == 0 || rgba.len() < (w * h * 4) as usize {
            return;
        }
        if self.movie_screen.as_ref().is_none_or(|(_, mw, mh)| (*mw, *mh) != (w, h)) {
            let s = make_texture(&self.device, &self.bgl, &self.nearest, &self.linear_sampler, w, h, "movie");
            self.movie_screen = Some((s, w, h));
        }
        if let Some((s, _, _)) = &self.movie_screen {
            self.queue.write_texture(
                s.texture.as_image_copy(),
                &rgba[..(w * h * 4) as usize],
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            self.movie_active = true;
        }
    }

    /// Clears the active PS2 movie texture so the DS upper screen is drawn again.
    pub fn clear_movie(&mut self) {
        self.movie_active = false;
    }

    /// The glow's colours: each cell the average of a block of the picture (sampled), moved towards
    /// the new value a step at a time so a flash does not flicker the background.
    fn update_glow(&mut self, scale: usize, rgba: &[u8]) {
        let (w, h) = (256 * scale, 192 * scale);
        let screen = w * h * 4;
        if rgba.len() < 2 * screen {
            return;
        }
        let (bw, bh) = (w / GLOW_W, h / (GLOW_H / 2));
        let step = (bw / 4).max(1);
        for cy in 0..GLOW_H {
            let (s, row) = (cy / (GLOW_H / 2), cy % (GLOW_H / 2));
            for cx in 0..GLOW_W {
                let mut acc = [0u32; 3];
                let mut cnt = 0u32;
                for y in (row * bh..(row + 1) * bh).step_by(step) {
                    for x in (cx * bw..(cx + 1) * bw).step_by(step) {
                        let o = s * screen + (y * w + x) * 4;
                        acc[0] += rgba[o] as u32;
                        acc[1] += rgba[o + 1] as u32;
                        acc[2] += rgba[o + 2] as u32;
                        cnt += 1;
                    }
                }
                for c in 0..3 {
                    let v = acc[c] as f32 / cnt.max(1) as f32;
                    let slot = &mut self.glow_grid[(cy * GLOW_W + cx) * 3 + c];
                    // a cut (a logo after a logo, a scene after a fade) takes the new colour at once; a flash eases in
                    *slot = if (v - *slot).abs() > 48.0 { v } else { *slot + (v - *slot) * 0.12 };
                }
            }
        }
        let mut bytes = Vec::with_capacity(GLOW_W * GLOW_H * 4);
        for p in self.glow_grid.as_chunks::<3>().0 {
            bytes.extend_from_slice(&[p[0] as u8, p[1] as u8, p[2] as u8, 255]);
        }
        self.queue.write_texture(
            self.glow.texture.as_image_copy(),
            &bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(GLOW_W as u32 * 4), rows_per_image: Some(GLOW_H as u32) },
            wgpu::Extent3d { width: GLOW_W as u32, height: GLOW_H as u32, depth_or_array_layers: 1 },
        );
    }

    /// A window event for the menu. True if the menu used it (the game should not).
    pub fn ui_event(&mut self, ev: &winit::event::WindowEvent) -> bool {
        match &mut self.window {
            Some((w, st)) => st.on_window_event(w, ev).consumed,
            None => false,
        }
    }

    /// A key for the menu, from the pad. An arrow with nothing focused yet is a Tab: it focuses the first widget.
    pub fn pad_key(&mut self, key: egui::Key) {
        let nothing = self.egui_ctx.memory(|m| m.focused().is_none());
        // up and down walk the focus in the tab order (a slider takes the vertical arrows too, and the pad
        // could not leave it; a text field takes them for its cursor); left and right stay arrows: they move a slider
        let in_text = self.egui_ctx.text_edit_focused();
        self.pad_keys.push(match key {
            egui::Key::ArrowUp => (egui::Key::Tab, egui::Modifiers::SHIFT),
            egui::Key::ArrowDown => (egui::Key::Tab, egui::Modifiers::NONE),
            egui::Key::ArrowLeft if in_text => (egui::Key::Tab, egui::Modifiers::SHIFT),
            egui::Key::ArrowRight if in_text => (egui::Key::Tab, egui::Modifiers::NONE),
            egui::Key::ArrowLeft | egui::Key::ArrowRight if nothing => (egui::Key::Tab, egui::Modifiers::NONE),
            k => (k, egui::Modifiers::NONE),
        });
    }

    /// A popup (a drop-down list) is open in the menu: the pad's B closes it before the menu.
    pub fn popup_open(&self) -> bool {
        self.egui_ctx.any_popup_open()
    }

    /// Draws the screens, then, with `menu`, the menu over them.
    pub fn draw(&mut self, layout: &Layout, fx: &Effects, menu: Option<&mut dyn FnMut(&egui::Context)>) {
        use wgpu::CurrentSurfaceTexture as T;
        // the window's surface, or the texture drawn off screen
        let frame = match &self.surface {
            Some(surface) => match surface.get_current_texture() {
                T::Success(f) | T::Suboptimal(f) => Some(f),
                T::Outdated | T::Lost => {
                    surface.configure(&self.device, &self.config);
                    return;
                }
                _ => {
                    // the window cannot be shown (hidden, covered, the screen locked): the uploads of this frame
                    // are still queued, and without a submit they pile up (B-06, gigabytes in a minute)
                    self.queue.submit(std::iter::empty());
                    return;
                }
            },
            None => None,
        };
        let Some(texture) = frame.as_ref().map(|f| f.texture.clone()).or_else(|| self.offscreen.as_ref().map(|(t, _)| t.clone())) else { return };
        let (w, h) = self.window_size();
        let rects = layout.fit(self.size());
        let smooth = [fx.smooth_mode(), fx.smooth_strength, self.scale as f32, 0.0];
        let movie = self.movie_screen.as_ref().filter(|_| self.movie_active);
        let wide = self.wide_screen.as_ref().filter(|_| self.wide_e > 0 && movie.is_none());
        let pick = |i: usize| -> &Screen {
            if i == 0 {
                movie.map(|m| &m.0).or_else(|| wide.map(|w| &w.0)).unwrap_or(&self.screens[0])
            } else {
                &self.screens[1]
            }
        };
        let upper_w = 256.0 + 2.0 * if wide.is_some() { self.wide_e as f32 } else { 0.0 };
        for (i, r) in rects.iter().enumerate() {
            let s = pick(i);
            let cols = if i == 0 { upper_w } else { 256.0 };
            if let Some(r) = r {
                let q = if i == 0 {
                    if let Some((_, mw, mh)) = movie {
                        Quad {
                            rect: [r.x / w * 2.0 - 1.0, 1.0 - r.y / h * 2.0, (r.x + r.w) / w * 2.0 - 1.0, 1.0 - (r.y + r.h) / h * 2.0],
                            fx: [0.0, 0.0, 0.0, 0.0],
                            color: [fx.saturation, fx.contrast, fx.brightness, fx.gamma],
                            dims: [*mw as f32, *mh as f32, 1.0, 0.0],
                            uvr: WHOLE,
                            sm: [0.0; 4],
                        }
                    } else {
                        Quad {
                            rect: [r.x / w * 2.0 - 1.0, 1.0 - r.y / h * 2.0, (r.x + r.w) / w * 2.0 - 1.0, 1.0 - (r.y + r.h) / h * 2.0],
                            fx: [fx.scanlines, fx.grid, fx.vignette, if fx.sharp { 1.0 } else { 0.0 }],
                            color: [fx.saturation, fx.contrast, fx.brightness, fx.gamma],
                            dims: [cols * self.scale as f32, 192.0 * self.scale as f32, r.w / cols, 0.0],
                            uvr: WHOLE,
                            sm: smooth,
                        }
                    }
                } else {
                    Quad {
                        rect: [r.x / w * 2.0 - 1.0, 1.0 - r.y / h * 2.0, (r.x + r.w) / w * 2.0 - 1.0, 1.0 - (r.y + r.h) / h * 2.0],
                        fx: [fx.scanlines, fx.grid, fx.vignette, if fx.sharp { 1.0 } else { 0.0 }],
                        color: [fx.saturation, fx.contrast, fx.brightness, fx.gamma],
                        dims: [cols * self.scale as f32, 192.0 * self.scale as f32, r.w / cols, 0.0],
                        uvr: WHOLE,
                        sm: smooth,
                    }
                };
                self.queue.write_buffer(&s.uniform, 0, bytemuck::bytes_of(&q));
            }
        }
        // the patches: a part of a screen drawn over the layout, one uniform each
        let patches: Vec<(usize, Extra2)> = layout
            .patches
            .iter()
            .take(MAX_PATCHES)
            .enumerate()
            .map(|(i, p)| {
                let d = layout.fit_rect(self.size(), p.dst);
                let q = Quad {
                    rect: [d.x / w * 2.0 - 1.0, 1.0 - d.y / h * 2.0, (d.x + d.w) / w * 2.0 - 1.0, 1.0 - (d.y + d.h) / h * 2.0],
                    fx: [0.0, 0.0, 0.0, if fx.sharp { 1.0 } else { 0.0 }],
                    color: [fx.saturation, fx.contrast, fx.brightness, fx.gamma],
                    dims: [256.0 * self.scale as f32, 192.0 * self.scale as f32, 0.0, if p.round { 1.0 } else { 0.0 }],
                    uvr: [p.src.x / 256.0, p.src.y / 192.0, (p.src.x + p.src.w) / 256.0, (p.src.y + p.src.h) / 192.0],
                    sm: smooth,
                };
                self.queue.write_buffer(&self.screens[p.screen].extras[i].uniform, 0, bytemuck::bytes_of(&q));
                (p.screen, Extra2(i))
            })
            .collect();
        // a lone screen with bars about it: its own picture over the whole window, the edge pixels held
        let lone = match (&rects[0], &rects[1]) {
            (Some(r), None) => Some((0, *r)),
            (None, Some(r)) => Some((1, *r)),
            _ => None,
        };
        let edge = lone.filter(|(_, r)| self.edge_bars && self.bar_color.is_none() && (r.w < w - 0.5 || r.h < h - 0.5));
        if let Some((i, r)) = edge {
            let cols = if i == 0 { upper_w } else { 256.0 };
            let q = Quad {
                rect: [-1.0, 1.0, 1.0, -1.0],
                fx: [0.0, 0.0, 0.0, if fx.sharp { 1.0 } else { 0.0 }],
                color: [fx.saturation, fx.contrast, fx.brightness, fx.gamma],
                dims: [cols * self.scale as f32, 192.0 * self.scale as f32, 0.0, 0.0],
                uvr: [-r.x / r.w, -r.y / r.h, (w - r.x) / r.w, (h - r.y) / r.h],
                sm: [0.0; 4],
            };
            self.queue.write_buffer(&pick(i).extras[MAX_PATCHES].uniform, 0, bytemuck::bytes_of(&q));
        }
        // (two screens, or none lone: the glow, as in the glow mode)
        if (self.background || self.edge_bars) && self.bar_color.is_none() && edge.is_none() {
            // the whole window, dimmed, no screen effects
            let q = Quad {
                rect: [-1.0, 1.0, 1.0, -1.0],
                fx: [0.0, 0.0, 0.55, 0.0],
                color: [1.1, 0.9, -0.2, 1.0],
                dims: [GLOW_W as f32, GLOW_H as f32, 0.0, 0.0],
                uvr: WHOLE,
                sm: [0.0; 4],
            };
            self.queue.write_buffer(&self.glow.uniform, 0, bytemuck::bytes_of(&q));
        }
        let view = texture.create_view(&Default::default());
        let use_post = fx.bloom > 0.0 || fx.fxaa;
        if !use_post {
            self.post = None;
        } else if self.post.as_ref().is_none_or(|p| p.size != (self.config.width, self.config.height)) {
            self.post = Some(post::Targets::new(&self.device, &self.post_kit, self.config.format, self.config.width, self.config.height));
        }
        let target = match &self.post {
            Some(p) => &p.scene,
            None => &view,
        };
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.bar_color.map_or(wgpu::Color::BLACK, |c| wgpu::Color { r: c[0] as f64, g: c[1] as f64, b: c[2] as f64, a: 1.0 })),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            if let Some((i, _)) = edge {
                let e = &pick(i).extras[MAX_PATCHES];
                pass.set_bind_group(0, if self.linear { &e.bind_linear } else { &e.bind_nearest }, &[]);
                pass.draw(0..4, 0..1);
            } else if (self.background || self.edge_bars) && self.bar_color.is_none() {
                pass.set_bind_group(0, &self.glow.bind_linear, &[]);
                pass.draw(0..4, 0..1);
            }
            for (i, r) in rects.iter().enumerate() {
                if r.is_some() {
                    let s = pick(i);
                    pass.set_bind_group(0, if self.linear { &s.bind_linear } else { &s.bind_nearest }, &[]);
                    pass.draw(0..4, 0..1);
                }
            }
            for (s, Extra2(i)) in &patches {
                let e = &self.screens[*s].extras[*i];
                pass.set_bind_group(0, if self.linear { &e.bind_linear } else { &e.bind_nearest }, &[]);
                pass.draw(0..4, 0..1);
            }
        }
        if let Some(p) = &self.post {
            p.run(&self.post_kit, &self.queue, &mut enc, &view, fx.bloom, fx.fxaa);
        }
        let mut buffers = Vec::new();
        let mut freed = Vec::new();
        if let Some(menu) = menu {
            let mut raw = match (&mut self.window, &self.offscreen) {
                (Some((w, st)), _) => st.take_egui_input(w),
                // off screen: the whole texture is the screen, at the scale asked for
                (None, Some((_, ppp))) => {
                    let mut raw = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(self.config.width as f32 / ppp, self.config.height as f32 / ppp))),
                        ..Default::default()
                    };
                    raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(*ppp);
                    raw
                }
                (None, None) => egui::RawInput::default(),
            };
            for (key, modifiers) in self.pad_keys.drain(..) {
                for pressed in [true, false] {
                    raw.events.push(egui::Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers });
                }
            }
            // the pad drives the menu in a window that never got a click: egui would take it for unfocused, and every
            // widget would lose its keyboard focus (`Response::has_focus` is false then); the menu is in front when shown
            raw.focused = true;
            // a drop-down list in focus (`ui::Spin`) owns left and right: egui's own focus walk must not see them
            // (its filter needs two frames of focus first, and the arrow would walk off to the next widget)
            let spin = self.egui_ctx.data(|d| d.get_temp::<u64>(egui::Id::new(crate::ui::SPIN_FOCUS)));
            if spin.is_some() && spin == self.egui_ctx.memory(|m| m.focused()).map(|i| i.value()) {
                let mut step = 0;
                raw.events.retain(|e| match e {
                    egui::Event::Key { key: k @ (egui::Key::ArrowLeft | egui::Key::ArrowRight), pressed: true, modifiers, .. } if !modifiers.any() => {
                        step += if *k == egui::Key::ArrowRight { 1 } else { -1 };
                        false
                    }
                    _ => true,
                });
                if step != 0 {
                    self.egui_ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::ui::SPIN_STEP), step));
                }
            }
            let out = self.egui_ctx.run_pass(raw, |ctx| menu(ctx));
            if let Some((w, st)) = &mut self.window {
                st.handle_platform_output(w, out.platform_output);
            }
            let jobs = self.egui_ctx.tessellate(out.shapes, out.pixels_per_point);
            for (id, deltas) in &out.textures_delta.set {
                for delta in deltas {
                    self.egui_renderer.update_texture(&self.device, &self.queue, *id, delta);
                }
            }
            let sd = egui_wgpu::ScreenDescriptor { size_in_pixels: [self.config.width, self.config.height], pixels_per_point: out.pixels_per_point };
            buffers = self.egui_renderer.update_buffers(&self.device, &self.queue, &mut enc, &jobs, &sd);
            {
                let mut pass = enc
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("menu"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    })
                    .forget_lifetime();
                self.egui_renderer.render(&mut pass, &jobs, &sd);
            }
            freed = out.textures_delta.free.iter().copied().collect();
        }
        // the window's picture (what the menu and the effects made of it) read back, for F10
        let grab = self.capture.take().filter(|_| self.config.usage.contains(wgpu::TextureUsages::COPY_SRC)).map(|path| {
            let (w, h) = (self.config.width, self.config.height);
            let row = (w * 4).div_ceil(256) * 256;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("capture"),
                size: (row * h) as u64,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            (path, buf, w, h, row)
        });
        let rec_flight = match self.rec.as_mut() {
            Some(st) if self.config.usage.contains(wgpu::TextureUsages::COPY_SRC) => {
                let bgra = matches!(self.config.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
                st.begin(&self.device, &mut enc, &texture, (self.config.width, self.config.height), bgra, self.rec_vblank, &self.rec_journal)
            }
            _ => None,
        };
        buffers.push(enc.finish());
        self.queue.submit(buffers);
        if let Some(st) = self.rec.as_mut() {
            if let Some(fl) = rec_flight {
                let ready = Arc::clone(&fl.ready);
                fl.buf.slice(..).map_async(wgpu::MapMode::Read, move |r| ready.store(r.is_ok(), std::sync::atomic::Ordering::Release));
                st.flying.push_back(fl);
            }
            // no waiting: a frame whose copy has finished is taken, the rest next time
            let _ = self.device.poll(wgpu::PollType::Poll);
            st.drain();
        }
        if let Some((path, buf, w, h, row)) = grab {
            let swap = matches!(self.config.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
            let slice = buf.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| {});
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
            let rgb = slice.get_mapped_range().ok().map(|data| {
                let mut rgb = Vec::with_capacity((w * h * 3) as usize);
                for y in 0..h as usize {
                    for px in data[y * row as usize..y * row as usize + w as usize * 4].as_chunks::<4>().0 {
                        rgb.extend(if swap { [px[2], px[1], px[0]] } else { [px[0], px[1], px[2]] });
                    }
                }
                rgb
            });
            buf.unmap();
            if let Some(d) = path.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let written = rgb.ok_or("the buffer could not be read".to_string()).and_then(|rgb| {
                let f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
                let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
                enc.set_color(png::ColorType::Rgb);
                enc.set_depth(png::BitDepth::Eight);
                enc.write_header().map_err(|e| e.to_string())?.write_image_data(&rgb).map_err(|e| e.to_string())
            });
            if let Err(e) = written {
                eprintln!("window picture {}: {}", path.display(), e);
            }
        }
        for id in &freed {
            self.egui_renderer.free_texture(id);
        }
        if let Some(f) = frame {
            self.queue.present(f);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_screen_shader_is_valid_wgsl() {
        let m = naga::front::wgsl::parse_str(super::SHADER).expect("parse");
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&m).expect("validate");
    }
}
