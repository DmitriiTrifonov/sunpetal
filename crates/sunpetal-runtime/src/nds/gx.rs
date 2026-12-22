//! The geometry engine, in software.
//!
//! Commands come packed through GXFIFO (0x04000400: a word of up to four command bytes, then
//! their parameters) or one at a time through the command ports (0x04000440-0x040005CC: each write
//! a parameter). They run at once, in fixed point as the DS computes: the matrix stacks
//! (projection, position and direction, texture), vertices in their five forms, texture
//! coordinates and their transforms, lighting at NORMAL, polygons from triangles, quads and their
//! strips, face culling, clipping against the view volume (the far plane by POLYGON_ATTR bit 12),
//! the screen position through the viewport, BOX_TEST, POS_TEST and VEC_TEST with their results.
//!
//! SWAP_BUFFERS waits for the VBlank: the commands that follow it wait in a queue (GXSTAT shows the
//! engine busy and the FIFO filling), then the polygon and vertex lists go to the rendering engine
//! and the queue runs. The rendering engine takes its lists, the 3D registers and the texture
//! memory at line 215 (`render3d`): what it draws is shown in the next frame.
//!
//! Not done: the 1-dot polygons' depth test, the lists' limits beyond the DS's own (2 048
//! polygons, 6 144 vertices: past them a polygon is dropped, as on the DS, and DISP3DCNT's
//! overflow bit set).
use std::collections::VecDeque;

use super::render3d::{GxPoly, GxVertex, Job};
use super::Nds;

const PARAMS: [u8; 128] = {
    let mut t = [0u8; 128];
    // 0x10: MTX_MODE PUSH POP STORE RESTORE IDENTITY LOAD44 LOAD43 MULT44 MULT43 MULT33 SCALE TRANS
    let a = [1u8, 0, 1, 1, 1, 0, 16, 12, 16, 12, 9, 3, 3];
    let mut i = 0;
    while i < a.len() {
        t[0x10 + i] = a[i];
        i += 1;
    }
    // 0x20: COLOR NORMAL TEXCOORD VTX16 VTX10 XY XZ YZ DIFF POLYGON_ATTR TEXIMAGE_PARAM PLTT_BASE
    let b = [1u8, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1];
    i = 0;
    while i < b.len() {
        t[0x20 + i] = b[i];
        i += 1;
    }
    // 0x30: DIF_AMB SPE_EMI LIGHT_VECTOR LIGHT_COLOR SHININESS
    let c = [1u8, 1, 1, 1, 32];
    i = 0;
    while i < c.len() {
        t[0x30 + i] = c[i];
        i += 1;
    }
    t[0x40] = 1; // BEGIN_VTXS
    t[0x50] = 1; // SWAP_BUFFERS
    t[0x60] = 1; // VIEWPORT
    t[0x70] = 3; // BOX_TEST
    t[0x71] = 2; // POS_TEST
    t[0x72] = 1; // VEC_TEST
    t
};

fn known(cmd: u32) -> bool {
    cmd == 0 || cmd == 0x11 || cmd == 0x15 || cmd == 0x41 || (cmd < 0x80 && PARAMS[cmd as usize] != 0)
}

type Mtx = [i32; 16];

const IDENTITY: Mtx = [0x1000, 0, 0, 0, 0, 0x1000, 0, 0, 0, 0, 0x1000, 0, 0, 0, 0, 0x1000];

/// m = n x m (n given, row-major, rows of four)
fn mult44(m: &mut Mtx, n: &Mtx) {
    let t = *m;
    for r in 0..4 {
        for c in 0..4 {
            m[r * 4 + c] =
                ((n[r * 4] as i64 * t[c] as i64 + n[r * 4 + 1] as i64 * t[4 + c] as i64 + n[r * 4 + 2] as i64 * t[8 + c] as i64 + n[r * 4 + 3] as i64 * t[12 + c] as i64) >> 12)
                    as i32;
        }
    }
}

fn mult43(m: &mut Mtx, n: &[i32]) {
    let mut f = [0i32; 16];
    for r in 0..4 {
        f[r * 4] = n[r * 3];
        f[r * 4 + 1] = n[r * 3 + 1];
        f[r * 4 + 2] = n[r * 3 + 2];
        f[r * 4 + 3] = if r == 3 { 0x1000 } else { 0 };
    }
    mult44(m, &f);
}

fn mult33(m: &mut Mtx, n: &[i32]) {
    let t = *m;
    for r in 0..3 {
        for c in 0..4 {
            m[r * 4 + c] = ((n[r * 3] as i64 * t[c] as i64 + n[r * 3 + 1] as i64 * t[4 + c] as i64 + n[r * 3 + 2] as i64 * t[8 + c] as i64) >> 12) as i32;
        }
    }
}

fn scale(m: &mut Mtx, s: &[i32]) {
    for r in 0..3 {
        for c in 0..4 {
            m[r * 4 + c] = ((m[r * 4 + c] as i64 * s[r] as i64) >> 12) as i32;
        }
    }
}

fn translate(m: &mut Mtx, v: &[i32]) {
    for c in 0..4 {
        m[12 + c] = ((m[c] as i64 * v[0] as i64 + m[4 + c] as i64 * v[1] as i64 + m[8 + c] as i64 * v[2] as i64 + ((m[12 + c] as i64) << 12)) >> 12) as i32;
    }
}

/// A vertex in clip coordinates with its attributes.
#[derive(Clone, Copy, Default)]
struct V {
    p: [i32; 4],
    c: [i32; 3],
    t: [i32; 2],
    /// View-space normal in 4.12 fixed-point (`-4096..4096`) for per-pixel lighting (У6.7).
    n: [i32; 3],
}

fn clip_point(inp: &V, out: &V, comp: usize, plane: i64) -> V {
    let num = inp.p[3] as i64 - plane * inp.p[comp] as i64;
    let den = num - (out.p[3] as i64 - plane * out.p[comp] as i64);
    let lerp = |a: i32, b: i32| -> i32 {
        if den != 0 {
            (a as i64 + ((b as i64 - a as i64) * num) / den) as i32
        } else {
            a
        }
    };
    let mut m = V::default();
    for i in 0..4 {
        m.p[i] = if i == comp { 0 } else { lerp(inp.p[i], out.p[i]) };
    }
    m.p[comp] = (plane * m.p[3] as i64) as i32;
    for i in 0..3 {
        m.c[i] = lerp(inp.c[i], out.c[i]);
    }
    for i in 0..2 {
        m.t[i] = lerp(inp.t[i], out.t[i]);
    }
    for i in 0..3 {
        m.n[i] = lerp(inp.n[i], out.n[i]);
    }
    m
}

/// Sutherland-Hodgman against comp <= w (plane +1) then comp >= -w (plane -1).
fn clip_axis(v: &mut [V; 10], n: usize, comp: usize) -> usize {
    let mut tmp = [V::default(); 10];
    let mut m = 0;
    for i in 0..n {
        let (a, b) = (v[i], v[(i + 1) % n]);
        let (ain, bin) = (a.p[comp] <= a.p[3], b.p[comp] <= b.p[3]);
        if ain && m < 10 {
            tmp[m] = a;
            m += 1;
        }
        if ain != bin && m < 10 {
            tmp[m] = if ain { clip_point(&a, &b, comp, 1) } else { clip_point(&b, &a, comp, 1) };
            m += 1;
        }
    }
    let mut n = 0;
    for i in 0..m {
        let (a, b) = (tmp[i], tmp[(i + 1) % m]);
        let (ain, bin) = (a.p[comp] >= -a.p[3], b.p[comp] >= -b.p[3]);
        if ain && n < 10 {
            v[n] = a;
            n += 1;
        }
        if ain != bin && n < 10 {
            v[n] = if ain { clip_point(&a, &b, comp, -1) } else { clip_point(&b, &a, comp, -1) };
            n += 1;
        }
    }
    n
}

#[derive(Default)]
struct Lists {
    verts: Vec<GxVertex>,
    polys: Vec<GxPoly>,
    nverts_ds: u32,
    /// The batches' sources, in order: the address the batch's BEGIN_VTXS came from by DMA (0: not by DMA)
    /// the polygons it gave (`modelsrc.rs`) and the matrix-stack slot of the last MTX_RESTORE before it (the
    /// bone of a skinned part: 255 before any) and the position matrix at its first BEGIN_VTXS. A run of batches from one address and slot is one entry.
    srcs: Vec<(u32, u32, u8, Mtx)>,
    /// The stream in pieces while the scene frame's capture is on (Э4.2.2, `scene::Piece`).
    #[cfg(feature = "debug-tools")]
    segs: Vec<crate::scene::Piece>,
}

/// A polygon of `l` as text, bit for bit: everything but its place in the list, and its vertices (Э4.2.3).
#[cfg(feature = "debug-tools")]
fn poly_key(l: &Lists, i: usize) -> String {
    let p = l.polys[i];
    let v = &l.verts[p.first as usize..(p.first + p.n) as usize];
    format!("{:?}", (p.n, p.attr, p.tex, p.pal, p.translucent, p.sortkey, v))
}

struct Queued {
    cmd: u32,
    p: Vec<u32>,
    /// `Gx::dl_src` as the command came.
    src: u32,
}

/// `SUNPETAL_GX_TRACE=FILE` (+ `SUNPETAL_GX_FRAMES=a-b`, by SWAP_BUFFERS' count): one text line
/// per BEGIN_VTXS..next batch, the vertices' box in model space (1.3.12 fixed point as sent),
/// the position matrix and the texture parameter. Reads the stream, changes nothing (K-003).
#[cfg(feature = "debug-tools")]
pub(super) struct Trace {
    out: std::io::BufWriter<std::fs::File>,
    lo: u64,
    hi: u64,
    open: Option<(i32, u32, [i16; 3], [i16; 3], Mtx, u32)>,
    /// `SUNPETAL_GX_VERTS=0xTEX`: also one `V` line per vertex of the batches with this texture parameter.
    vtex: Option<u32>,
    /// `SUNPETAL_GX_VERTS=all`: the vertices of every batch.
    vall: bool,
    batch: u32,
    /// The (TEXIMAGE_PARAM, PLTT_BASE) pairs of the traced frames' batches: at SWAP_BUFFERS each
    /// gets a `K` line with its texture key (the name of its picture in a texture pack).
    used: std::collections::HashSet<(u32, u32)>,
    /// With no `SUNPETAL_GX_FRAMES`: `FILE.go` appearing starts the trace for two frames (and is deleted).
    trigger: std::path::PathBuf,
}

#[cfg(feature = "debug-tools")]
impl Trace {
    fn from_env() -> Option<Trace> {
        let path = std::env::var_os("SUNPETAL_GX_TRACE")?;
        let (lo, hi) =
            std::env::var("SUNPETAL_GX_FRAMES").ok().and_then(|v| v.split_once('-').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((u64::MAX, u64::MAX));
        let trigger = std::path::PathBuf::from(format!("{}.go", path.to_string_lossy()));
        let verts = std::env::var("SUNPETAL_GX_VERTS").ok();
        let vall = verts.as_deref() == Some("all");
        let vtex = verts.and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok());
        Some(Trace { out: std::io::BufWriter::new(std::fs::File::create(path).ok()?), lo, hi, open: None, vtex, vall, batch: 0, used: Default::default(), trigger })
    }

    /// At SWAP_BUFFERS: the trigger file asks for the next two frames.
    fn poll(&mut self, frame: u64) {
        if self.lo == u64::MAX && self.trigger.exists() {
            let _ = std::fs::remove_file(&self.trigger);
            (self.lo, self.hi) = (frame + 1, frame + 2);
        }
    }

    fn flush(&mut self, frame: u64) {
        use std::io::Write;
        if let Some((prim, n, lo, hi, m, tex)) = self.open.take() {
            let _ = writeln!(self.out, "f={frame} vb={} b={} prim={prim} n={n} min={lo:?} max={hi:?} tex={tex:#010x} pos={m:?}", super::vblanks(), self.batch);
            self.batch += 1;
        }
    }

    fn vertex(&mut self, frame: u64, v: [i16; 3], m: &Mtx, tex: u32) {
        if frame < self.lo || frame > self.hi {
            return;
        }
        if let Some(o) = &mut self.open {
            o.1 += 1;
            for i in 0..3 {
                o.2[i] = o.2[i].min(v[i]);
                o.3[i] = o.3[i].max(v[i]);
            }
        }
        let _ = m;
        if self.vall || self.vtex == Some(tex) {
            use std::io::Write;
            let _ = writeln!(self.out, "V f={frame} b={} {} {} {}", self.batch, v[0], v[1], v[2]);
        }
    }
}

/// A PS2 model that stands for a DS one (`SPM2`; `docs/ULTIMATE-IMPORT.md`, steps У4.3 and У4.4), ready to
/// draw. `SUNPETAL_ULT_MODELS` names a folder of `*.spm` or a data file with a `MODL` part. The DS model's
/// batches are known by where the game sends them from (`modelsrc.rs`): they are built as ever (the counters
/// the game reads stay the same), taken out at the start of rendering, and this model's triangles go in
/// through the clip matrix of the anchor mesh. Its polygons do not count against the DS's list limits.
/// Not done: the model's pictures (it is drawn in its vertices' colours), its motions (the rest pose).
struct Ult {
    model: String,
    size: Option<u32>,
    anchor: Option<u16>,
    only_mesh: bool,
    /// What the model is made of, whatever it is bound to: two DS models may stand on one PS2 scene (a room and
    /// its furniture), and the scene is then drawn once (`ult_once`).
    source: u64,
    /// The bones and the binding, for the parts of a bone an event moves (`nativeroom.rs`): drawn in the bone's pose of the moment.
    bones: Vec<sunpetal_data::spm2::Bone>,
    place: [f64; 12],
    unit: f64,
    /// True for PS2 character replacements (`SUNPETAL_ULT_CHARS`, У5.4): placed under DS `world_root` (`stk_pos[0]`)
    /// rather than a single anchor mesh's clip matrix, allowing multiple instances per frame.
    is_char: bool,
    /// True for PS2 equipped item replacements (`SUNPETAL_ULT_ITEMS`, У5.11): attached to the owner PS2 character's
    /// hand bone via `SETEQUIP` (`ch+0x900`) when the owner is replaced, falling back to DS clip matrix otherwise.
    is_item: bool,
    /// Precomputed rest-pose bone matrices (used by `is_char` when `SUNPETAL_ULT_ANIM` is off or motion is unpaired).
    rest_bones: Vec<[f64; 12]>,
    /// Static rest-pose GOM hair mesh attached to `head_joint` (У5.12, `SPHR` format).
    hair: Option<UltHair>,
    /// In the order of drawing (by pass).
    parts: Vec<UltPart>,
}

/// Static GOM hair mesh (`SPHR`, У5.12) drawn in the character's head bone space.
struct UltHair {
    head_joint: u16,
    tris: Vec<[[f64; 3]; 3]>,
    colors: Vec<[[u8; 3]; 3]>,
}

fn hair_enabled() -> bool {
    !matches!(std::env::var("SUNPETAL_ULT_HAIR").as_deref(), Ok("0") | Ok("false") | Ok("off"))
}

fn parse_sphr(data: &[u8]) -> Option<UltHair> {
    if data.len() < 16 || &data[0..4] != b"SPHR" {
        return None;
    }
    let head_joint = u16::from_le_bytes([data[6], data[7]]);
    let n_verts = u32::from_le_bytes([data[8], data[9], data[10], data[11]]) as usize;
    let n_tris = u32::from_le_bytes([data[12], data[13], data[14], data[15]]) as usize;
    let v_end = 16usize.checked_add(n_verts.checked_mul(24)?)?;
    let t_end = v_end.checked_add(n_tris.checked_mul(6)?)?;
    if data.len() < t_end {
        return None;
    }
    let mut pos = Vec::with_capacity(n_verts);
    let mut col = Vec::with_capacity(n_verts);
    for i in 0..n_verts {
        let o = 16 + i * 24;
        let x = f32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]) as f64;
        let y = f32::from_le_bytes([data[o + 4], data[o + 5], data[o + 6], data[o + 7]]) as f64;
        let z = f32::from_le_bytes([data[o + 8], data[o + 9], data[o + 10], data[o + 11]]) as f64;
        let r = (data[o + 20] >> 3).min(31);
        let g = (data[o + 21] >> 3).min(31);
        let b = (data[o + 22] >> 3).min(31);
        pos.push([x, y, z]);
        col.push([r, g, b]);
    }
    let mut tris = Vec::with_capacity(n_tris);
    let mut colors = Vec::with_capacity(n_tris);
    for i in 0..n_tris {
        let o = v_end + i * 6;
        let a = u16::from_le_bytes([data[o], data[o + 1]]) as usize;
        let b = u16::from_le_bytes([data[o + 2], data[o + 3]]) as usize;
        let c = u16::from_le_bytes([data[o + 4], data[o + 5]]) as usize;
        if a < n_verts && b < n_verts && c < n_verts {
            tris.push([pos[a], pos[b], pos[c]]);
            colors.push([col[a], col[b], col[c]]);
        }
    }
    Some(UltHair { head_joint, tris, colors })
}

/// A material's triangles. Its picture is in the texture pack under `key`; the polygons carry `tex` and `pal`
/// (a TEXIMAGE_PARAM of the picture's size and a PLTT_BASE no DS texture has: `ULT_PAL`), which the frame's keys
/// lead from to the picture (`texture_keys`), so both rendering engines draw it as any replaced texture.
struct UltPart {
    key: Option<super::render3d::TexKey>,
    tex: u32,
    pal: u32,
    /// The polygon alpha (1-31): 31 but for a see-through material whose vertices say less.
    alpha: u32,
    /// The bone an event moves, whose triangles these are: their places are the bone's own (not yet through the bone or the binding).
    bone: Option<u16>,
    /// Each vertex: its place in the anchor mesh's space, colour (0-31), texture coordinates (texels × 16).
    tris: Vec<[UltVertex; 3]>,
    /// For `is_char` models (У5.5): triangles in each vertex's own bone space, tagged with `(bone_idx, vertex)`.
    char_tris: Vec<[(u16, UltVertex); 3]>,
}

/// Character animation state read from DS RAM for a drawn character (У5.5/У5.10/У5.11).
#[derive(Clone, Debug)]
struct CharAnimState {
    /// DS character record address in Main RAM (`[0x0206_B460]` slot, У5.11).
    ch_addr: u32,
    code: String,
    ds_frame: f64,
    ds_num_frames: u16,
    /// Current `ROTHEAD` angles `(axis0_pitch, axis1_yaw)` in 16-bit NitroSDK angle units (`ch+0x1E48`, `ch+0x1E58`).
    head_rot_ds: (i32, i32),
    /// True while `ROTHEAD` is non-zero or interpolating (`cur != 0 || step < frames`).
    head_rot_active: bool,
}

/// DS `SETEQUIP` attachment resolved from a character's 3 equipment slots (`ch+0x900 + slot*0x714`, У5.11).
#[derive(Clone, Copy, Debug)]
struct EquipAttach {
    ch_addr: u32,
    #[cfg_attr(not(feature = "debug-tools"), allow(dead_code))]
    slot: u8,
    ds_node: u16,
    #[cfg_attr(not(feature = "debug-tools"), allow(dead_code))]
    item_id: u32,
}

/// Polygon range of a non-replaced DS equipped item to re-anchor to its owner PS2 hand bone in `ult_apply` (У5.11).
#[derive(Clone, Copy, Debug)]
struct UltEquipRun {
    start: usize,
    end: usize,
    attach: EquipAttach,
    ds_mv: Mtx,
    proj: Mtx,
}

/// Replaced batch seen during the current frame build.
struct UltSeen {
    u: usize,
    mesh: u16,
    m: Mtx,
    vec_mtx: Mtx,
    attr: u32,
    polys: usize,
    anim: Option<CharAnimState>,
    ds_bones: Option<(Mtx, Mtx, [Mtx; 21])>,
    equip: Option<EquipAttach>,
}

/// Replaced model instance queued for `ult_apply` on swap.
#[derive(Clone)]
struct UltAt {
    u: usize,
    m: Mtx,
    vec_mtx: Mtx,
    attr: u32,
    anim: Option<CharAnimState>,
    ds_bones: Option<(Mtx, Mtx, [Mtx; 21])>,
    equip: Option<EquipAttach>,
}

/// Original (pre-shift) DS equipped-item polygons for 60 fps re-anchoring on non-swap VBlanks (У5.7 + У5.11).
#[derive(Clone)]
struct UltEquipSaved {
    run: UltEquipRun,
    polys: Vec<(usize, Vec<GxVertex>, u32)>,
}

/// Saved character/item tail of `render` lists so non-swap VBlanks can re-skin at 60 fps (У5.7).
struct UltCharTail {
    base_polys: usize,
    base_verts: usize,
    at: Vec<UltAt>,
    equips: Vec<UltEquipSaved>,
    #[cfg(feature = "debug-tools")]
    shadow_centers: Vec<[f64; 4]>,
}

/// Per-equipped-item attachment diagnostic for a replaced character (KT У5.11).
#[cfg(feature = "debug-tools")]
#[derive(Clone, Debug)]
pub struct CharEquipSample {
    pub item_id: u32,
    pub slot: u8,
    pub ds_node: u16,
    pub ps2_std: Option<u16>,
    pub is_ps2_item: bool,
    pub attached: bool,
    /// 3D distance (cm) from DS item origin to PS2 hand bone before attachment.
    pub dist_before_cm: f64,
    /// 3D distance (cm) from item origin to PS2 hand bone after attachment (0.0 when attached).
    pub dist_after_cm: f64,
}

/// Screen-space bone comparison snapshot for a character drawn with `SUNPETAL_ULT_ANIM` (KT У5.5/У5.6/У5.10/У5.11/У5.13).
#[cfg(feature = "debug-tools")]
#[derive(Clone, Debug)]
pub struct CharBonesSample {
    pub model: String,
    pub path: &'static str,
    pub motion: Option<String>,
    pub ds_frame: f64,
    pub ps2_frame: f64,
    pub height_px: f64,
    /// `(name, ds_screen_xy, ps2_screen_xy)` in 256×192 top-screen pixels.
    pub joints: Vec<(&'static str, [f64; 2], [f64; 2])>,
    /// Current DS `ROTHEAD` angles `(axis0, axis1)` in 16-bit angle units (У5.10).
    pub head_rot_ds: (i32, i32),
    /// True if DS head rotation was overlaid onto the PS2 head bone this frame (У5.10).
    pub head_rot_applied: bool,
    /// 3D angular difference (degrees) between PS2 head bone and DS `Bip01_Head` (KT У5.10).
    pub head_angle_err_deg: Option<f64>,
    /// Equipped items attached to this character in the last frame (KT У5.11).
    pub equips: Vec<CharEquipSample>,
    /// Distance (cm) from the nearest DS `shadow.nsbmd` center to this character's root (KT У5.13).
    pub shadow_dist_cm: Option<f64>,
    /// Number of DS `shadow.nsbmd` instances seen in the last frame (KT У5.13).
    pub shadow_count: usize,
    /// Number of static GOM hair triangles drawn for this character (KT У5.12).
    pub hair_tris: usize,
}

/// Head rotation overlay mode selected by `SUNPETAL_ULT_HEAD_ROT` (У5.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CharHeadRotMode {
    /// Apply DS `Bip01_Head` orientation while `ROTHEAD` is active (`cur != 0 || step < frames`).
    Auto,
    /// Always overlay DS `Bip01_Head` orientation onto the PS2 head bone.
    Always,
    /// Disable DS head rotation overlay.
    Off,
}

impl CharHeadRotMode {
    fn from_env() -> Self {
        match std::env::var("SUNPETAL_ULT_HEAD_ROT").as_deref() {
            Ok("0") | Ok("false") | Ok("off") => Self::Off,
            Ok("always") => Self::Always,
            _ => Self::Auto,
        }
    }
}

/// Character pose backend selected by `SUNPETAL_ULT_ANIM_MODE` (У5.6 gate Р-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CharAnimMode {
    /// Primary Р-2 path (PS2 `GIM` when paired), falling back to DS-bone retargeting for `ds-only` motions.
    Auto,
    /// PS2 `GIM` only (rest pose for unpaired motions).
    Gim,
    /// Fallback Р-2 path: drive PS2 bones from live DS bone matrices (`retarget_ds_bones`, map У5.2).
    DsBones,
}

impl CharAnimMode {
    fn from_env() -> Self {
        match std::env::var("SUNPETAL_ULT_ANIM_MODE").as_deref() {
            Ok("gim") | Ok("GIM") => Self::Gim,
            Ok("ds-bones") | Ok("ds_bones") | Ok("ds") => Self::DsBones,
            _ => Self::Auto,
        }
    }
}

/// Per-character animation tracker for 60 fps sub-frame interpolation (У5.7) and 12-frame `Synthesis` blends (У5.8).
#[derive(Clone, Debug, Default)]
struct CharAnimTracker {
    code: String,
    last_ds_frame: f64,
    ds_step: f64,
    sub_ticks: u32,
    last_keys: Vec<sunpetal_data::ps2::pose::Key>,
    synth_from: Vec<sunpetal_data::ps2::pose::Key>,
    synth_rem: f64,
}

impl CharAnimTracker {
    /// Advances the tracker for a new VBlank and returns the interpolated DS frame (У5.7).
    /// When `code` changes and `blend` is enabled, arms a 12-frame (30 fps) `Synthesis` blend from `last_keys` (У5.8).
    fn step(&mut self, code: &str, ds_frame: f64, ds_num_frames: u16, interp_60fps: bool, blend: bool) -> f64 {
        if self.code != code {
            if blend && !self.last_keys.is_empty() {
                self.synth_from = self.last_keys.clone();
                self.synth_rem = f64::from(sunpetal_data::ps2::pose::SYNTH_FRAMES);
            } else {
                self.synth_rem = 0.0;
            }
            self.code.clear();
            self.code.push_str(code);
            self.last_ds_frame = ds_frame;
            self.ds_step = 0.0;
            self.sub_ticks = 0;
            return ds_frame;
        }
        let diff = ds_frame - self.last_ds_frame;
        if diff.abs() > 1e-6 {
            let step = if diff > 0.0 {
                diff
            } else if ds_num_frames > 0 && diff + f64::from(ds_num_frames) > 0.0 {
                diff + f64::from(ds_num_frames)
            } else {
                0.0
            };
            if step > 0.0 && step <= 4.0 {
                self.ds_step = step;
            }
            self.last_ds_frame = ds_frame;
            self.sub_ticks = 0;
            ds_frame
        } else {
            self.sub_ticks = self.sub_ticks.saturating_add(1);
            if interp_60fps && self.sub_ticks == 1 && self.ds_step > 0.0 {
                ds_frame + 0.5 * self.ds_step
            } else {
                ds_frame
            }
        }
    }

    /// Applies `Synthesis` blend (if active) to `new_keys`, updates `last_keys`, and advances the blend counter by 0.5 (60 fps).
    fn blend_keys(&mut self, new_keys: Vec<sunpetal_data::ps2::pose::Key>) -> Vec<sunpetal_data::ps2::pose::Key> {
        let out = if self.synth_rem > 0.0 && self.synth_from.len() == new_keys.len() {
            let k = sunpetal_data::ps2::pose::synthesis_frac(&self.synth_from, &new_keys, self.synth_rem);
            self.synth_rem = (self.synth_rem - 0.5).max(0.0);
            k
        } else {
            self.synth_rem = 0.0;
            new_keys
        };
        self.last_keys = out.clone();
        out
    }
}

/// Converts DS bone matrices `stk[0..21]` from view space into character root space (`inv(root_mv) * stk[s]`)
/// in `InitKey` units (1:1 with PS2) for `pose::retarget_ds_bones` (У5.6).
fn ds_bones_relative(root_mv: &Mtx, stk: &[Mtx; 21]) -> [sunpetal_data::ps2::pose::Mat; 21] {
    let f = |x: i32| x as f64 / 4096.0;
    let c0 = [f(root_mv[0]), f(root_mv[1]), f(root_mv[2])];
    let c1 = [f(root_mv[4]), f(root_mv[5]), f(root_mv[6])];
    let c2 = [f(root_mv[8]), f(root_mv[9]), f(root_mv[10])];
    let t0 = [f(root_mv[12]), f(root_mv[13]), f(root_mv[14])];
    let s0_sq = (c0[0] * c0[0] + c0[1] * c0[1] + c0[2] * c0[2]).max(1e-12);
    let s1_sq = (c1[0] * c1[0] + c1[1] * c1[1] + c1[2] * c1[2]).max(1e-12);
    let s2_sq = (c2[0] * c2[0] + c2[1] * c2[1] + c2[2] * c2[2]).max(1e-12);
    let inv_vec = |v: [f64; 3]| -> [f64; 3] {
        [(c0[0] * v[0] + c0[1] * v[1] + c0[2] * v[2]) / s0_sq, (c1[0] * v[0] + c1[1] * v[1] + c1[2] * v[2]) / s1_sq, (c2[0] * v[0] + c2[1] * v[1] + c2[2] * v[2]) / s2_sq]
    };
    std::array::from_fn(|s| {
        let m = &stk[s];
        let r0 = inv_vec([f(m[0]), f(m[1]), f(m[2])]);
        let r1 = inv_vec([f(m[4]), f(m[5]), f(m[6])]);
        let r2 = inv_vec([f(m[8]), f(m[9]), f(m[10])]);
        let p = inv_vec([f(m[12]) - t0[0], f(m[13]) - t0[1], f(m[14]) - t0[2]]);
        [[r0[0], r1[0], r2[0], p[0]], [r0[1], r1[1], r2[1], p[1]], [r0[2], r1[2], r2[2], p[2]], [0.0, 0.0, 0.0, 1.0]]
    })
}

type UltVertex = ([f64; 3], [f32; 3], [u8; 3], [i32; 2]);

/// Converts a PS2 vertex RGB triple (0..255, 128 = 1.0, >128 = overbright) to GX vertex colour
/// fixed-point (4 bits fractional, divided by 16.0 in `submit_poly`).
/// In exact mode (У6.2, default), preserves full 8-bit precision and >1.0 overbright (128 -> 31.0, 255 -> 61.75).
/// In legacy mode (`SUNPETAL_ULT_VCOL=0`), quantizes to DS 5-bit 0..31 clamped at 1.0.
fn ult_vcol_to_gx(c: [u8; 3], exact: bool) -> [i32; 3] {
    if exact {
        c.map(|ch| ((ch as i32) * 31 * 16 + 64) / 128)
    } else {
        c.map(|ch| {
            let q = ((ch as i32 * 31 + 64) / 128).min(31);
            q << 4 | if q != 0 { 0xF } else { 0 }
        })
    }
}

/// Rotates a direction/normal vector by the 3x3 upper-left of `[f64; 12]` and normalizes it.
fn ult_dir(m: &[f64; 12], d: [f32; 3]) -> [f32; 3] {
    let x = m[0] * d[0] as f64 + m[1] * d[1] as f64 + m[2] * d[2] as f64;
    let y = m[3] * d[0] as f64 + m[4] * d[1] as f64 + m[5] * d[2] as f64;
    let z = m[6] * d[0] as f64 + m[7] * d[1] as f64 + m[8] * d[2] as f64;
    let len = (x * x + y * y + z * z).sqrt();
    if len > 1e-9 {
        [(x / len) as f32, (y / len) as f32, (z / len) as f32]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// Transforms a model-space unit normal into view space via the DS `mtx_vec` (column-major 20.12)
/// and encodes it as 4.12 fixed-point `[-4096..4096]` for `V::n` (У6.7).
fn ult_normal_view(m: &Mtx, n: [f32; 3]) -> [i32; 3] {
    let x = n[0] as f64 * m[0] as f64 + n[1] as f64 * m[4] as f64 + n[2] as f64 * m[8] as f64;
    let y = n[0] as f64 * m[1] as f64 + n[1] as f64 * m[5] as f64 + n[2] as f64 * m[9] as f64;
    let z = n[0] as f64 * m[2] as f64 + n[1] as f64 * m[6] as f64 + n[2] as f64 * m[10] as f64;
    let len = (x * x + y * y + z * z).sqrt();
    if len > 1e-9 {
        [
            (x / len * 4096.0).round().clamp(-4096.0, 4096.0) as i32,
            (y / len * 4096.0).round().clamp(-4096.0, 4096.0) as i32,
            (z / len * 4096.0).round().clamp(-4096.0, 4096.0) as i32,
        ]
    } else {
        [0, 0, 4096]
    }
}

/// Parses `SUNPETAL_ULT_LIGHT` (У6.7): 0 = off (default), 1 = per-pixel toon, 2 = per-pixel smooth.
fn ult_light_mode_from_env() -> u8 {
    match std::env::var("SUNPETAL_ULT_LIGHT").ok().as_deref().map(str::trim) {
        Some("1" | "true" | "toon" | "cel") => 1,
        Some("2" | "smooth" | "lambert") => 2,
        _ => 0,
    }
}

/// The bit of a polygon's PLTT_BASE that says its picture is a replacement model's (the rest numbers the picture).
pub(super) const ULT_PAL: u32 = 0x8000_0000;
/// The format of a PS2 picture's key in a texture pack: `128x128_200_<picture hash>_<palette hash>.png`.
pub(super) const ULT_FMT: u8 = 200;

/// All bones of `bones` that are in `roots` or descend from any bone in `roots` (У5.14: moving a vehicle body
/// also keeps its child wheels/doors/steering dynamic instead of baking them statically).
fn ult_animated_closure(bones: &[sunpetal_data::spm2::Bone], roots: &[u16]) -> Vec<u16> {
    if roots.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 0..bones.len() {
        let mut cur = Some(i);
        let mut hops = 0usize;
        while let Some(idx) = cur {
            if roots.contains(&(idx as u16)) {
                out.push(i as u16);
                break;
            }
            hops += 1;
            if hops > bones.len() {
                break;
            }
            cur = bones.get(idx).and_then(|b| b.parent).map(|p| p as usize).filter(|&p| p < bones.len() && p != idx);
        }
    }
    out
}

/// The bones' matrices in the model's space at rest (rows x, y, z of three, then the place): a bone is
/// T · Ry · Rz · Rx under its parent.
fn ult_bones(bones: &[sunpetal_data::spm2::Bone]) -> Vec<[f64; 12]> {
    ult_bones_with_poses(bones, &std::collections::HashMap::new())
}

/// World matrices of all `bones` with simultaneous pose overrides from `poses` (У5.14: composes parent + child
/// rotations across the whole hierarchy, e.g. car body -> wheels/doors/steering).
fn ult_bones_with_poses(bones: &[sunpetal_data::spm2::Bone], poses: &std::collections::HashMap<u16, [f32; 6]>) -> Vec<[f64; 12]> {
    fn local(r: &[f32; 6]) -> [f64; 12] {
        let (sx, cx) = (r[3] as f64).sin_cos();
        let (sy, cy) = (r[4] as f64).sin_cos();
        let (sz, cz) = (r[5] as f64).sin_cos();
        // Ry · Rz · Rx, row by row
        [
            cy * cz,
            -cy * sz * cx + sy * sx,
            cy * sz * sx + sy * cx,
            sz,
            cz * cx,
            -cz * sx,
            -sy * cz,
            sy * sz * cx + cy * sx,
            -sy * sz * sx + cy * cx,
            r[0] as f64,
            r[1] as f64,
            r[2] as f64,
        ]
    }
    fn mul(a: &[f64; 12], b: &[f64; 12]) -> [f64; 12] {
        let mut o = [0.0; 12];
        for r in 0..3 {
            for c in 0..3 {
                o[3 * r + c] = (0..3).map(|k| a[3 * r + k] * b[3 * k + c]).sum();
            }
            o[9 + r] = (0..3).map(|k| a[3 * r + k] * b[9 + k]).sum::<f64>() + a[9 + r];
        }
        o
    }
    fn get(bones: &[sunpetal_data::spm2::Bone], poses: &std::collections::HashMap<u16, [f32; 6]>, i: usize, cache: &mut [Option<[f64; 12]>], depth: usize) -> [f64; 12] {
        if let Some(m) = cache[i] {
            return m;
        }
        let rest = poses.get(&(i as u16)).copied().unwrap_or(bones[i].rest);
        let l = local(&rest);
        let m = match bones[i].parent {
            Some(p) if (p as usize) < bones.len() && (p as usize) != i && depth < bones.len() => mul(&get(bones, poses, p as usize, cache, depth + 1), &l),
            _ => l,
        };
        cache[i] = Some(m);
        m
    }
    let mut cache = vec![None; bones.len()];
    (0..bones.len()).map(|i| get(bones, poses, i, &mut cache, 0)).collect()
}

/// A point through a matrix of `ult_bones`' layout.
fn ult_point(m: &[f64; 12], v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| m[3 * r] * v[0] + m[3 * r + 1] * v[1] + m[3 * r + 2] * v[2] + m[9 + r])
}

/// Composes `m * place * diag(unit) * bone` into one column-major 4×4 clip matrix per bone (У5.5),
/// so every vertex of `bone` transforms with a single 4×4 multiply.
fn ult_clip_bone(m: &Mtx, place: &[f64; 12], unit: f64, bone: &[f64; 12]) -> [f64; 16] {
    let mut a = [0.0f64; 12];
    for r in 0..3 {
        for c in 0..3 {
            a[3 * r + c] = (0..3).map(|k| place[3 * r + k] * (unit * bone[3 * k + c])).sum();
        }
        a[9 + r] = (0..3).map(|k| place[3 * r + k] * (unit * bone[9 + k])).sum::<f64>() + place[9 + r];
    }
    let mut cb = [0.0f64; 16];
    for i in 0..4 {
        let (m0, m1, m2, m3) = (m[i] as f64, m[4 + i] as f64, m[8 + i] as f64, m[12 + i] as f64);
        cb[i] = a[0] * m0 + a[3] * m1 + a[6] * m2;
        cb[4 + i] = a[1] * m0 + a[4] * m1 + a[7] * m2;
        cb[8 + i] = a[2] * m0 + a[5] * m1 + a[8] * m2;
        cb[12 + i] = a[9] * m0 + a[10] * m1 + a[11] * m2 + m3;
    }
    cb
}

/// Maps DS `(ds_frame, ds_num_frames)` to a PS2 `GIM` frame in `0..=ps2_range`, respecting `end_behavior` (У5.8).
/// Static 2-frame DS idles (e.g. `M0101` vs 121-frame PS2 breathing) advance smoothly by `swaps` at 30 fps.
fn ult_char_ps2_frame(ds_frame: f64, ds_num_frames: u16, cm_ds_frames: u16, ps2_range: u32, end_behavior: u16, swaps: u64) -> f64 {
    if ps2_range == 0 {
        return 0.0;
    }
    let range = ps2_range as f64;
    let denom = if ds_num_frames > 0 { ds_num_frames } else { cm_ds_frames };
    if denom <= 2 && ps2_range > 4 {
        ((swaps as f64) * 0.5) % range
    } else if denom > 0 {
        let u = ds_frame / denom as f64;
        if end_behavior == 1 {
            (u * range).rem_euclid(range)
        } else {
            (u.clamp(0.0, 1.0)) * range
        }
    } else {
        0.0
    }
}

/// Loads the `SPCM` character motion pack when `SUNPETAL_ULT_ANIM` is set (У5.5).
/// Accepts either a direct path to `char_motions.bin` or `1`/`true` (looks beside `SUNPETAL_ULT_CHARS`).
fn load_char_motions() -> std::collections::HashMap<String, sunpetal_data::ps2::gim::CharMotion> {
    let Some(val) = std::env::var_os("SUNPETAL_ULT_ANIM").filter(|v| !v.is_empty() && v != "0" && v != "false") else {
        return Default::default();
    };
    let mut candidates = Vec::new();
    let s = val.to_string_lossy();
    if s == "1" || s == "true" {
        if let Some(chars) = std::env::var_os("SUNPETAL_ULT_CHARS") {
            for p in std::env::split_paths(&chars) {
                candidates.push(p.join("char_motions.bin"));
                if let Some(par) = p.parent() {
                    candidates.push(par.join("char_motions.bin"));
                }
            }
        }
    } else {
        candidates.push(std::path::PathBuf::from(val));
    }
    for path in candidates {
        if !path.is_file() {
            continue;
        }
        match std::fs::read(&path).map_err(|e| format!("{}: {}", path.display(), e)).and_then(|d| sunpetal_data::ps2::gim::decode_char_pack(&d)) {
            Ok(map) => {
                eprintln!("chars: {} motions loaded from {} (SUNPETAL_ULT_ANIM)", map.len(), path.display());
                return map;
            }
            Err(e) => eprintln!("chars: {}: {}", path.display(), e),
        }
    }
    Default::default()
}

impl Ult {
    /// `pictures` counts the materials with a picture, over all the models (their PLTT_BASE numbers).
    fn new(m: &sunpetal_data::spm2::Model, pictures: &mut u32, is_char: bool, is_item: bool) -> Option<Ult> {
        let b = m.bind.as_ref()?;
        let bones = ult_bones(&m.bones);
        let moved = ult_animated_closure(&m.bones, &crate::nativeroom::animated_bones(&b.model));
        // the binding's rows are the DS axes' (x, y, z of three), then the shift
        let place: [f64; 12] = std::array::from_fn(|i| b.place[i] as f64);
        let vert = |i: u32| {
            let v = &m.verts[i as usize];
            let mut p = [v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64];
            let mut n = v.nrm;
            if let Some(w) = bones.get(v.bone as usize) {
                p = ult_point(w, p);
                n = ult_dir(w, n);
            }
            let p = ult_point(&place, p.map(|x| x * m.unit as f64));
            let n = ult_dir(&place, n);
            (p, n, [v.rgba[0], v.rgba[1], v.rgba[2]], v.uv)
        };
        // a material's picture: a TEXIMAGE_PARAM of a size that holds it (direct colour, repeated unless clamped)
        let code = |n: u16| (0..7u32).find(|c| 8u32 << c >= n as u32).unwrap_or(7);
        let mats: Vec<(Option<super::render3d::TexKey>, u32, u32)> = m
            .materials
            .iter()
            .map(|mt| match mt.picture {
                Some(pic) => {
                    *pictures += 1;
                    let repeat = (mt.flags & 2 == 0) as u32 | ((mt.flags & 4 == 0) as u32) << 1;
                    let tex = 7 << 26 | code(pic.h) << 23 | code(pic.w) << 20 | repeat << 16;
                    (Some(super::render3d::TexKey { data: pic.data, pal: pic.pal, fmt: ULT_FMT, w: pic.w, h: pic.h }), tex, ULT_PAL | *pictures)
                }
                None => (None, 0, 0),
            })
            .collect();
        let mut order: Vec<&sunpetal_data::spm2::Part> = m.parts.iter().collect();
        // the solid and cut-out materials first, the see-through ones over them (a pass at a time within each)
        order.sort_by_key(|p| {
            let mt = &m.materials[p.material as usize];
            (mt.blend == 2, mt.pass)
        });
        let mut parts = Vec::with_capacity(order.len());
        for p in order {
            let (key, tex, pal) = mats[p.material as usize];
            let (w, h) = ((8u32 << ((tex >> 20) & 7)) as f32 * 16.0, (8u32 << ((tex >> 23) & 7)) as f32 * 16.0);
            let texel = |(q, n, c, uv): ([f64; 3], [f32; 3], [u8; 3], [f32; 2])| -> UltVertex {
                (q, n, c, [(uv[0] * w).round().clamp(-32768.0, 32767.0) as i32, (uv[1] * h).round().clamp(-32768.0, 32767.0) as i32])
            };
            let ix = &m.idx[p.first as usize..(p.first + p.count) as usize];
            // the bone of a triangle is its first vertex's; an event's bone keeps its triangles apart, in its own space
            let bone_of = |t: &[u32]| Some(m.verts[t[0] as usize].bone).filter(|b| moved.contains(b));
            let raw = |i: u32| -> UltVertex {
                let v = &m.verts[i as usize];
                texel(([v.pos[0] as f64, v.pos[1] as f64, v.pos[2] as f64], v.nrm, [v.rgba[0], v.rgba[1], v.rgba[2]], v.uv))
            };
            // a see-through material's vertices carry its alpha (0x80 = 1.0 on the PS2); the picture's own
            // alpha comes through the texture
            let alpha = if m.materials[p.material as usize].blend == 2 {
                let ix = &m.idx[p.first as usize..(p.first + p.count) as usize];
                let sum: u64 = ix.iter().map(|&i| m.verts[i as usize].rgba[3] as u64).sum();
                ((sum * 31 / (ix.len().max(1) as u64 * 128)) as u32).clamp(1, 31)
            } else {
                31
            };
            if is_char {
                let char_tris = ix
                    .chunks_exact(3)
                    .map(|t| [(m.verts[t[0] as usize].bone, raw(t[0])), (m.verts[t[1] as usize].bone, raw(t[1])), (m.verts[t[2] as usize].bone, raw(t[2]))])
                    .collect();
                parts.push(UltPart { key, tex, pal, alpha, bone: None, tris: Vec::new(), char_tris });
            } else {
                let tris = ix.chunks_exact(3).filter(|t| bone_of(t).is_none()).map(|t| [texel(vert(t[0])), texel(vert(t[1])), texel(vert(t[2]))]).collect();
                for &bone in &moved {
                    let own: Vec<[UltVertex; 3]> = ix.chunks_exact(3).filter(|t| bone_of(t) == Some(bone)).map(|t| [raw(t[0]), raw(t[1]), raw(t[2])]).collect();
                    if !own.is_empty() {
                        parts.push(UltPart { key, tex, pal, alpha, bone: Some(bone), tris: own, char_tris: Vec::new() });
                    }
                }
                parts.push(UltPart { key, tex, pal, alpha, bone: None, tris, char_tris: Vec::new() });
            }
        }
        // FNV-1a over the places and the triangles
        let mut source = 0xcbf2_9ce4_8422_2325u64;
        let bytes = m.verts.iter().flat_map(|v| v.pos).flat_map(f32::to_le_bytes).chain(m.idx.iter().flat_map(|i| i.to_le_bytes()));
        for x in bytes {
            source = (source ^ x as u64).wrapping_mul(0x0100_0000_01b3);
        }
        Some(Ult {
            model: b.model.clone(),
            size: b.size,
            anchor: b.mesh,
            only_mesh: b.only_mesh && b.mesh.is_some(),
            source,
            bones: m.bones.clone(),
            place,
            unit: m.unit as f64,
            is_char,
            is_item,
            rest_bones: if is_char { bones } else { Vec::new() },
            hair: None,
            parts,
        })
    }

    /// The models of `SUNPETAL_ULT_MODELS`, `SUNPETAL_ULT_CHARS` (У5.4), `SUNPETAL_ULT_ITEMS` (У5.11)
    /// and of the data files the app named (`set_model_files`).
    fn from_env() -> Vec<Ult> {
        let mut paths: Vec<std::path::PathBuf> = std::env::var_os("SUNPETAL_ULT_MODELS").filter(|v| !v.is_empty()).map(std::path::PathBuf::from).into_iter().collect();
        paths.extend(MODEL_FILES.lock().unwrap().iter().cloned());
        let mut pictures = 0;
        let mut all = Vec::new();
        // the mods' models first: the first model bound to a DS model is the one drawn
        let data: Vec<Option<&std::path::Path>> = paths.iter().map(|p| Some(p.as_path())).collect();
        match Ult::mod_models(&data) {
            Ok(models) => all.extend(models.iter().filter_map(|m| Ult::new(m, &mut pictures, false, false))),
            Err(e) => eprintln!("models: {}", e),
        }
        for path in paths {
            match Ult::read_models(&path) {
                Ok(models) => {
                    let ult: Vec<Ult> = models.iter().filter_map(|m| Ult::new(m, &mut pictures, false, false)).collect();
                    eprintln!("models: {} of {} from {} stand for DS models", ult.len(), models.len(), path.display());
                    all.extend(ult);
                }
                Err(e) => eprintln!("models: {}: {}", path.display(), e),
            }
        }
        if let Some(chars) = std::env::var_os("SUNPETAL_ULT_CHARS").filter(|v| !v.is_empty()) {
            for path in std::env::split_paths(&chars) {
                match Ult::read_models(&path) {
                    Ok(models) => {
                        let hair_dir = std::env::var_os("SUNPETAL_ULT_HAIR")
                            .filter(|v| !v.is_empty() && v != "0" && v != "false" && v != "off")
                            .map(std::path::PathBuf::from)
                            .filter(|p| p.is_dir())
                            .or_else(|| path.parent().map(|p| p.join("hair")).filter(|p| p.is_dir()));
                        let mut ult: Vec<Ult> = Vec::new();
                        let mut hair_n = 0usize;
                        for m in &models {
                            if let Some(mut u) = Ult::new(m, &mut pictures, true, false) {
                                if let Some(hd) = &hair_dir {
                                    let stem = m.name.to_uppercase();
                                    let cand = hd.join(format!("{}.hair", stem));
                                    let cand_raw = hd.join(format!("{}.hair", m.name));
                                    let hp = if cand.exists() { Some(cand) } else { cand_raw.exists().then_some(cand_raw) };
                                    if let Some(hp) = hp {
                                        if let Ok(bytes) = std::fs::read(&hp) {
                                            if let Some(h) = parse_sphr(&bytes) {
                                                hair_n += 1;
                                                u.hair = Some(h);
                                            }
                                        }
                                    }
                                }
                                ult.push(u);
                            }
                        }
                        eprintln!("chars: {} of {} from {} stand for DS characters (hair: {})", ult.len(), models.len(), path.display(), hair_n);
                        all.extend(ult);
                    }
                    Err(e) => eprintln!("chars: {}: {}", path.display(), e),
                }
            }
        }
        if let Some(items) = std::env::var_os("SUNPETAL_ULT_ITEMS").filter(|v| !v.is_empty()) {
            for path in std::env::split_paths(&items) {
                match Ult::read_models(&path) {
                    Ok(models) => {
                        let ult: Vec<Ult> = models.iter().filter_map(|m| Ult::new(m, &mut pictures, false, true)).collect();
                        eprintln!("items: {} of {} from {} stand for DS equipped items", ult.len(), models.len(), path.display());
                        all.extend(ult);
                    }
                    Err(e) => eprintln!("items: {}: {}", path.display(), e),
                }
            }
        }
        all
    }

    /// The models of the mods of `SUNPETAL_MODS` (K-141 К4.6.4.2), bound by the catalog: the id's DS model, not the
    /// file's own binding (its place is kept; a file without one is placed as it is).
    fn mod_models(data: &[Option<&std::path::Path>]) -> Result<Vec<sunpetal_data::spm2::Model>, String> {
        let Some(dirs) = std::env::var_os("SUNPETAL_MODS").filter(|v| !v.is_empty()) else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        let mut cat = None;
        for dir in std::env::split_paths(&dirs) {
            let m = sunpetal_data::modpack::read(&dir)?;
            if m.models.is_empty() {
                continue;
            }
            if cat.is_none() {
                cat = Some(super::pack2d::catalog(data)?);
            }
            for (ds, file) in sunpetal_data::modpack::models(&m, cat.as_ref().unwrap())? {
                let d = std::fs::read(&file).map_err(|e| format!("{}: {}", file.display(), e))?;
                let mut model =
                    sunpetal_data::spm2::Model::decode(&file.file_stem().unwrap_or_default().to_string_lossy(), &d).map_err(|e| format!("{}: {}", file.display(), e))?;
                match &mut model.bind {
                    Some(b) if b.model == ds => {}
                    Some(b) => (b.model, b.size) = (ds, None),
                    None => {
                        let place = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
                        model.bind = Some(sunpetal_data::spm2::Bind { model: ds, size: None, mesh: None, only_mesh: false, place });
                    }
                }
                eprintln!("models: mod {}: {} stands for {}", m.name, file.display(), model.bind.as_ref().unwrap().model);
                out.push(model);
            }
        }
        Ok(out)
    }

    /// The `SPM2` models of a folder of `*.spm` or of a data file's `MODL` part.
    fn read_models(path: &std::path::Path) -> Result<Vec<sunpetal_data::spm2::Model>, String> {
        let mut out = Vec::new();
        if path.is_dir() {
            let mut names: Vec<std::path::PathBuf> =
                std::fs::read_dir(path).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "spm")).collect();
            names.sort();
            for n in names {
                let d = std::fs::read(&n).map_err(|e| format!("{}: {}", n.display(), e))?;
                if d.starts_with(sunpetal_data::spm2::MAGIC) {
                    out.push(sunpetal_data::spm2::Model::decode(&n.file_stem().unwrap_or_default().to_string_lossy(), &d)?);
                }
            }
        } else {
            let c = sunpetal_data::container::Container::read_only(path, |t| t == sunpetal_data::models::TAG)?;
            for s in c.all(sunpetal_data::models::TAG) {
                out.extend(sunpetal_data::spm2::unpack(&s.data)?);
            }
        }
        Ok(out)
    }
}

/// The data files whose `MODL` part holds replacement models (the app names them before the machine starts); `SUNPETAL_ULT_MODELS` adds one.
pub(super) static MODEL_FILES: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Of the frame's replacements, the first of each source stays: the DS models that stand on one PS2 scene are
/// all hidden, and the scene is drawn once.
/// The "on air" scenes of the DS darken the whole 3D picture with a black see-through polygon over the screen,
/// and the DS rooms are lit to make up for it. A PS2 room carries its own light in the vertices, so under a
/// replacement the darkening is taken out (the picture is then the PS2's). It is known by what goes with it:
/// other see-through polygons without a picture (the bars and stripes). `SUNPETAL_ULT_DIM=keep` leaves it.
fn ult_undim(r: &mut Lists) {
    static KEEP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *KEEP.get_or_init(|| std::env::var_os("SUNPETAL_ULT_DIM").is_some_and(|v| v == "keep")) {
        return;
    }
    let plain = |p: &GxPoly| (p.tex >> 26) & 7 == 0 && (1..31).contains(&((p.attr >> 16) & 31));
    let dim = |p: &GxPoly, v: &[GxVertex]| {
        let v = &v[p.first as usize..(p.first + p.n) as usize];
        let (x0, x1) = (v.iter().map(|g| g.ix).min().unwrap_or(0), v.iter().map(|g| g.ix).max().unwrap_or(0));
        let (y0, y1) = (v.iter().map(|g| g.iy).min().unwrap_or(0), v.iter().map(|g| g.iy).max().unwrap_or(0));
        plain(p)
            && (12..=20).contains(&((p.attr >> 16) & 31))
            && x1 as i32 - x0 as i32 >= 256
            && y1 as i32 - y0 as i32 >= 192
            && v.iter().all(|g| g.r < 1.0 && g.g < 1.0 && g.b < 1.0)
    };
    let verts = &r.verts;
    if r.polys.iter().any(|p| plain(p) && !dim(p, verts)) {
        r.polys.retain(|p| !dim(p, verts));
    }
}

fn ult_once<T>(at: &mut Vec<T>, source: impl Fn(&T) -> u64) {
    let mut seen: Vec<u64> = Vec::new();
    at.retain(|c| {
        let s = source(c);
        !seen.contains(&s) && {
            seen.push(s);
            true
        }
    });
}

/// A batch whose display list was copied to GXFIFO by the CPU: where its polygons begin, its entry in the frame's
/// sources, its clip matrix and polygon attributes, and the words that followed its BEGIN_VTXS (six at most).
struct UltPend {
    start: usize,
    src_at: usize,
    m: Mtx,
    root: Mtx,
    pos: Mtx,
    proj: Mtx,
    attr: u32,
    words: Vec<u32>,
}

/// Projects a camera-space translation delta `delta_mv` (in GX 20.12 fixed point) through `proj`
/// to obtain the exact additive clip-space shift `[dx, dy, dz, dw]` (У5.11).
fn proj_delta_clip(proj: &Mtx, delta_mv: [f64; 3]) -> [i32; 4] {
    [0, 1, 2, 3].map(|i| ((proj[i] as f64 * delta_mv[0] + proj[4 + i] as f64 * delta_mv[1] + proj[8 + i] as f64 * delta_mv[2]) / 4096.0).round() as i32)
}

/// Translates an already-submitted DS polygon in clip space by `delta` and recomputes its screen
/// coordinates and `sortkey` using the same viewport/widescreen projection as `submit_poly` (У5.11).
fn shift_poly_clip(verts: &mut [GxVertex], poly: &mut GxPoly, delta: [i32; 4], viewport: [u8; 4], wide: usize) {
    let big_w = 256 + 2 * wide as i64;
    let dx = if wide > 0 { (delta[0] as i64 * 256 / big_w) as i32 } else { delta[0] };
    let (vx0, vy) = (viewport[0] as i64, viewport[1] as i64);
    let vw0 = (viewport[2] as i64 - viewport[0] as i64 + 1) & 0x1FF;
    let vw = vw0 * big_w / 256;
    let vx = vx0 + wide as i64 - (vw - vw0) / 2;
    let vh = (viewport[3] as i64 - viewport[1] as i64 + 1) & 0xFF;
    let (mut ytop, mut ybot) = (192i32, 0i32);
    let a = poly.first as usize;
    let b = (a + poly.n as usize).min(verts.len());
    for g in &mut verts[a..b] {
        g.x = g.x.wrapping_add(dx);
        g.y = g.y.wrapping_add(delta[1]);
        g.z = g.z.wrapping_add(delta[2]);
        g.w = g.w.wrapping_add(delta[3]);
        let wl = g.w as i64;
        if wl > 0 {
            g.ix = ((g.x as i64 + wl) * vw / (wl * 2) + vx) as i16;
            g.iy = ((-(g.y as i64) + wl) * vh / (wl * 2) + vy) as i16;
            g.sx = ((g.x as f64 + wl as f64) * vw as f64 / (wl as f64 * 2.0) + vx as f64) as f32;
            g.sy = ((-(g.y as f64) + wl as f64) * vh as f64 / (wl as f64 * 2.0) + vy as f64) as f32;
        } else {
            g.ix = vx as i16;
            g.iy = vy as i16;
            g.sx = vx as f32;
            g.sy = vy as f32;
        }
        ytop = ytop.min(g.iy as i32);
        ybot = ybot.max(g.iy as i32);
    }
    let (ytop, ybot) = (ytop.clamp(0, 255) as u32, ybot.clamp(0, 255) as u32);
    poly.sortkey = ybot << 8 | ytop;
}

/// Nearest horizontal screen-space distance (cm) from a DS `shadow.nsbmd` cylinder center (clip
/// space) to a character's `root_clip` origin (У5.13). Comparing in clip/screen space works
/// identically whether the game puts view in `mtx_proj` (characters) or `mtx_pos` (`shadow.nsbmd`).
#[cfg(any(feature = "debug-tools", test))]
fn nearest_shadow_cm(root_clip: &Mtx, shadows_clip: &[[f64; 4]], vp: [u8; 4], height_px: f64) -> Option<f64> {
    if height_px <= 1.0 {
        return None;
    }
    let vw = (vp[2] as i32 - vp[0] as i32 + 1) as f64;
    let vh = (vp[3] as i32 - vp[1] as i32 + 1) as f64;
    let proj = |cx: f64, cy: f64, cw: f64| -> [f64; 2] {
        let w = if cw.abs() > 1e-6 { cw } else { 1.0 };
        [vp[0] as f64 + (cx / w + 1.0) * 0.5 * vw, (191 - vp[3]) as f64 + (1.0 - cy / w) * 0.5 * vh]
    };
    let r = proj(root_clip[12] as f64, root_clip[13] as f64, root_clip[15] as f64);
    let cm_per_px = 175.0 / height_px;
    shadows_clip
        .iter()
        .map(|s| {
            let p = proj(s[0], s[1], s[3]);
            (p[0] - r[0]).abs() * cm_per_px
        })
        .min_by(f64::total_cmp)
}

/// K-111, the prototype of a model swap at the GX border (`SUNPETAL_MODEL_SWAP=FILE`, off by
/// default): the batches that use the texture `tex` are not drawn; at the first of them in a frame
/// the file's triangles take their place, moved by `e` into the first batch's model space and
/// drawn through its matrix. The file: `tex HEX`, `size N` (the texture's side), `e` and twelve
/// numbers (rows x, y, z, then the shift), then `v x y z u v r g b` for every vertex, three to a
/// triangle (already in the DS's winding).
pub(super) struct ModelSwap {
    tex: u32,
    /// With `key NAME` (a texture pack's picture name, no `.png`): the batches whose texture has
    /// this key, wherever it lies in the texture memory (`tex` is then not looked at).
    key: Option<super::render3d::TexKey>,
    /// `hide NAME` lines: pictures whose batches are only taken out (a reflection slab, say).
    hide: Vec<super::render3d::TexKey>,
    /// The first matched batch of the frame: clip matrix, polygon attributes, texture, palette.
    at: Vec<(Mtx, u32, u32, u32, usize)>,
    size: f64,
    e: [f64; 12],
    verts: Vec<[f64; 8]>,
}

impl ModelSwap {
    fn from_env() -> Option<ModelSwap> {
        let text = std::fs::read_to_string(std::env::var_os("SUNPETAL_MODEL_SWAP")?).ok()?;
        let mut sw = ModelSwap { tex: 0, key: None, hide: Vec::new(), at: Vec::new(), size: 128.0, e: [0.0; 12], verts: Vec::new() };
        for line in text.lines() {
            let mut w = line.split_whitespace();
            match w.next() {
                Some("tex") => sw.tex = u32::from_str_radix(w.next()?, 16).ok()?,
                Some("key") => sw.key = super::texpack::parse_name(&format!("{}.png", w.next()?)),
                Some("hide") => sw.hide.extend(super::texpack::parse_name(&format!("{}.png", w.next()?))),
                Some("size") => sw.size = w.next()?.parse().ok()?,
                Some("e") => {
                    for (i, x) in w.take(12).enumerate() {
                        sw.e[i] = x.parse().ok()?;
                    }
                }
                Some("v") => {
                    let n: Vec<f64> = w.filter_map(|x| x.parse().ok()).collect();
                    if n.len() == 8 {
                        sw.verts.push([n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7]]);
                    }
                }
                _ => {}
            }
        }
        (sw.verts.len() >= 3).then_some(sw)
    }
}

pub(super) struct Gx {
    swap: Option<ModelSwap>,
    swap_skip: bool,
    swap_hide_r: Vec<(usize, usize)>,
    swap_at_r: Option<(Mtx, u32, u32, u32)>,
    swap_cur: Option<usize>,
    swap_open: Option<usize>,
    swap_hide: Vec<(usize, usize)>,
    swap_cache: std::collections::HashMap<(u32, u32), u8>,
    swap_gen: u64,
    swap_count: std::collections::HashMap<u32, u32>,
    swap_mtime: Option<std::time::SystemTime>,
    ult: Vec<Ult>,
    /// Paired PS2 character motions loaded under `SUNPETAL_ULT_ANIM` (У5.5): `ds_code -> CharMotion`.
    char_motions: std::collections::HashMap<String, sunpetal_data::ps2::gim::CharMotion>,
    /// Pose backend mode (`SUNPETAL_ULT_ANIM_MODE`, У5.6).
    char_anim_mode: CharAnimMode,
    /// 60 fps sub-frame interpolation enabled (`SUNPETAL_ULT_ANIM_60FPS`, default true, У5.7).
    char_interp_60fps: bool,
    /// 12-frame `Synthesis` blend on `SETMOTION` enabled (`SUNPETAL_ULT_ANIM_BLEND`, default true, У5.8).
    char_blend: bool,
    /// Head rotation overlay mode (`SUNPETAL_ULT_HEAD_ROT`, default `Auto`, У5.10).
    char_head_rot: CharHeadRotMode,
    /// Re-anchor DS equipped items (`SETEQUIP`) to owner PS2 hand bone (`SUNPETAL_ULT_EQUIP`, default true, У5.11).
    ult_equip_on: bool,
    /// Full PS2 vertex colour range with >0x80 overbright (`SUNPETAL_ULT_VCOL`, default true, У6.2).
    ult_vcol_exact: bool,
    /// Per-pixel lighting/toon mode for replaced geometry (`SUNPETAL_ULT_LIGHT`, default 0 = off, У6.7).
    ult_light_mode: u8,
    /// Flags written onto `GxPoly::ult` while submitting replacement polygons (`ult_apply`).
    ult_poly_flags: u8,
    /// Per-character-instance animation trackers `(ult_idx, inst_idx)` for У5.7/У5.8.
    char_trackers: std::collections::HashMap<(usize, usize), CharAnimTracker>,
    /// Whether the replacements are drawn (the graphics level "ultimate"); off, the DS models stay.
    pub(super) ult_on: bool,
    files: super::modelsrc::Files,
    /// The open run of a replaced model's polygons: where it began in the list, and its entry of `ult_seen`.
    ult_open: Option<(usize, usize)>,
    ult_hide: Vec<(usize, usize)>,
    /// The replaced batches of the frame being built.
    ult_seen: Vec<UltSeen>,
    ult_hide_r: Vec<(usize, usize)>,
    ult_at_r: Vec<UltAt>,
    /// Open run of a non-replaced DS equipped item to re-anchor in `ult_apply` (У5.11).
    ult_equip_open: Option<(usize, EquipAttach, Mtx, Mtx)>,
    ult_equip: Vec<UltEquipRun>,
    ult_equip_r: Vec<UltEquipRun>,
    /// Saved character/item tail for 60 fps sub-frame re-skinning on non-swap VBlanks (У5.7).
    ult_char_tail: Option<UltCharTail>,
    /// Clip-space centers of DS `shadow.nsbmd` batches in the current/render frame (У5.13).
    #[cfg(feature = "debug-tools")]
    shadow_centers: Vec<[f64; 4]>,
    #[cfg(feature = "debug-tools")]
    shadow_centers_r: Vec<[f64; 4]>,
    #[cfg(feature = "debug-tools")]
    last_char_bones: Vec<CharBonesSample>,
    /// A replacement's polygons are going in: the DS's list limits do not hold.
    unbounded: bool,
    /// A batch that did not come by DMA, to be known by its words when it ends (`ult_pend_close`).
    ult_pend: Option<UltPend>,
    #[cfg(feature = "debug-tools")]
    trace: Option<Trace>,
    /// 0x04000320-0x0400071F, as written.
    regs: Vec<u8>,
    mtx_proj: Mtx,
    mtx_pos: Mtx,
    mtx_vec: Mtx,
    mtx_tex: Mtx,
    mtx_clip: Mtx,
    stk_proj: Mtx,
    stk_tex: Mtx,
    stk_pos: [Mtx; 32],
    /// The slot of the last MTX_RESTORE (255: none yet), for `Build::srcs`.
    last_restore: u8,
    stk_vec: [Mtx; 32],
    sp_proj: u32,
    sp_tex: u32,
    sp_pos: u32,
    clip_dirty: bool,
    mtx_mode: u32,
    /// GXSTAT's own bits: the test result (1), the stack error (15), IRQ mode (30-31).
    stat: u32,
    // vertex state
    vtx: [i16; 3],
    raw_tc: [i16; 2],
    tc: [i16; 2],
    normal: [i16; 3],
    vcolor: [u8; 3],
    attr_pending: u32,
    attr: u32,
    tex_param: u32,
    pltt_base: u32,
    /// BEGIN_VTXS's type, -1 outside.
    prim: i32,
    /// x1, y1 (top), x2, y2 (bottom), as the screen counts.
    viewport: [u8; 4],
    /// Pixels the view is widened by each side (`nds::set_wide`).
    wide: usize,
    // lighting
    light_vec: [[i32; 3]; 4],
    light_col: [[u8; 3]; 4],
    diffuse: [u8; 3],
    ambient: [u8; 3],
    specular: [u8; 3],
    emission: [u8; 3],
    shine_table_on: bool,
    shine_table: [u8; 128],
    // the lists being built, and the rendering engine's
    build: Lists,
    render: Lists,
    render_wbuf: bool,
    render_manual: bool,
    swaps: u64,
    swap_pending: bool,
    /// The address of the word a DMA is writing to GXFIFO now (0: no DMA), and that of the command being run.
    pub(super) dl_src: u32,
    cmd_src: u32,
    swap_param: u32,
    // a strip's or quad's vertices so far
    strip: [V; 4],
    nstrip: usize,
    strip_count: u32,
    // the FIFO's decoder and the queue behind a swap
    cmds: u32,
    ncmds: i32,
    cur: i32,
    need: usize,
    got: usize,
    params: [u32; 32],
    queue: VecDeque<Queued>,
    port_got: Vec<usize>,
    port_params: Vec<[u32; 32]>,
    pos_result: [i32; 4],
    vec_result: [i16; 3],
    /// Э4.2.4: the stream's pieces that came while a swap waited (they are the next frame's), the engine's state
    /// as the frame being built began and as the next will, the engine being one that rebuilds a frame, and the
    /// frames rebuilt and those that came out other than the stream's.
    #[cfg(feature = "debug-tools")]
    pend_segs: Vec<crate::scene::Piece>,
    #[cfg(feature = "debug-tools")]
    frame_start: Option<Box<Gx>>,
    #[cfg(feature = "debug-tools")]
    next_start: Option<Box<Gx>>,
    #[cfg(feature = "debug-tools")]
    replaying: bool,
    #[cfg(feature = "debug-tools")]
    scene_seen: u64,
    #[cfg(feature = "debug-tools")]
    scene_differ: u64,
    /// Э4.2.5: the batches of a frame being rebuilt; the words to tell the next one by (a Raw piece's BEGIN); the
    /// Raw piece's BEGIN whose words are being gathered (the next frame's piece list, the piece, the BEGIN).
    #[cfg(feature = "debug-tools")]
    batches: Vec<SceneBatch>,
    #[cfg(feature = "debug-tools")]
    next_words: Option<Vec<u32>>,
    #[cfg(feature = "debug-tools")]
    cap_begin: Option<(bool, usize, usize)>,
}

/// A batch of a rebuilt frame (Э4.2.5): where its BEGIN_VTXS came from by DMA (0: the code's), or the words that
/// followed it; its first polygon, the clip matrix and the polygon attributes at its start.
#[cfg(feature = "debug-tools")]
struct SceneBatch {
    src: u32,
    words: Option<Vec<u32>>,
    poly: usize,
    m: Mtx,
    root: Mtx,
    attr: u32,
}

/// Э4.2.4: what a frame's commands act on — matrices, stacks, vertex and material state, lights, the strip so far,
/// the FIFO's decoder — from `a` to `b`; the lists and everything about replacements stay.
#[cfg(feature = "debug-tools")]
fn copy_state(a: &Gx, b: &mut Gx) {
    b.regs.clone_from(&a.regs);
    (b.mtx_proj, b.mtx_pos, b.mtx_vec, b.mtx_tex, b.mtx_clip, b.clip_dirty) = (a.mtx_proj, a.mtx_pos, a.mtx_vec, a.mtx_tex, a.mtx_clip, a.clip_dirty);
    (b.stk_proj, b.stk_tex, b.stk_pos, b.stk_vec) = (a.stk_proj, a.stk_tex, a.stk_pos, a.stk_vec);
    (b.sp_proj, b.sp_tex, b.sp_pos, b.last_restore, b.mtx_mode, b.stat) = (a.sp_proj, a.sp_tex, a.sp_pos, a.last_restore, a.mtx_mode, a.stat);
    (b.vtx, b.raw_tc, b.tc, b.normal, b.vcolor) = (a.vtx, a.raw_tc, a.tc, a.normal, a.vcolor);
    (b.attr_pending, b.attr, b.tex_param, b.pltt_base, b.prim) = (a.attr_pending, a.attr, a.tex_param, a.pltt_base, a.prim);
    (b.viewport, b.wide) = (a.viewport, a.wide);
    (b.light_vec, b.light_col, b.diffuse, b.ambient, b.specular, b.emission) = (a.light_vec, a.light_col, a.diffuse, a.ambient, a.specular, a.emission);
    (b.shine_table_on, b.shine_table) = (a.shine_table_on, a.shine_table);
    (b.strip, b.nstrip, b.strip_count) = (a.strip, a.nstrip, a.strip_count);
    (b.cmds, b.ncmds, b.cur, b.need, b.got, b.params) = (a.cmds, a.ncmds, a.cur, a.need, a.got, a.params);
    b.port_got.clone_from(&a.port_got);
    b.port_params.clone_from(&a.port_params);
}

impl Gx {
    pub(super) fn set_wide(&mut self, each_side: usize) {
        self.wide = each_side;
    }

    pub(super) fn new() -> Gx {
        let mut g = Gx::bare();
        g.swap = ModelSwap::from_env();
        g.ult = Ult::from_env();
        g.char_motions = load_char_motions();
        g.char_anim_mode = CharAnimMode::from_env();
        g.char_interp_60fps = !matches!(std::env::var("SUNPETAL_ULT_ANIM_60FPS").as_deref(), Ok("0" | "false"));
        g.char_blend = !matches!(std::env::var("SUNPETAL_ULT_ANIM_BLEND").as_deref(), Ok("0" | "false"));
        g.char_head_rot = CharHeadRotMode::from_env();
        g.ult_equip_on = !matches!(std::env::var("SUNPETAL_ULT_EQUIP").as_deref(), Ok("0" | "false"));
        g.ult_vcol_exact = !matches!(std::env::var("SUNPETAL_ULT_VCOL").as_deref(), Ok("0" | "false" | "legacy"));
        g.ult_light_mode = ult_light_mode_from_env();
        #[cfg(feature = "debug-tools")]
        {
            g.trace = Trace::from_env();
        }
        g
    }

    /// A 3D engine with nothing read from the environment: no model swap, no replacements, no trace.
    fn bare() -> Gx {
        Gx {
            swap: None,
            swap_skip: false,
            swap_hide_r: Vec::new(),
            swap_at_r: None,
            swap_cur: None,
            swap_open: None,
            swap_hide: Vec::new(),
            swap_cache: Default::default(),
            swap_gen: u64::MAX,
            swap_count: Default::default(),
            swap_mtime: None,
            ult: Vec::new(),
            char_motions: Default::default(),
            char_anim_mode: CharAnimMode::Auto,
            char_interp_60fps: true,
            char_blend: true,
            char_head_rot: CharHeadRotMode::Auto,
            ult_equip_on: true,
            ult_vcol_exact: true,
            ult_light_mode: 0,
            ult_poly_flags: 0,
            char_trackers: Default::default(),
            ult_on: true,
            files: Default::default(),
            ult_open: None,
            ult_hide: Vec::new(),
            ult_seen: Vec::new(),
            ult_hide_r: Vec::new(),
            ult_at_r: Vec::new(),
            ult_equip_open: None,
            ult_equip: Vec::new(),
            ult_equip_r: Vec::new(),
            ult_char_tail: None,
            #[cfg(feature = "debug-tools")]
            shadow_centers: Vec::new(),
            #[cfg(feature = "debug-tools")]
            shadow_centers_r: Vec::new(),
            #[cfg(feature = "debug-tools")]
            last_char_bones: Vec::new(),
            unbounded: false,
            ult_pend: None,
            #[cfg(feature = "debug-tools")]
            trace: None,
            regs: vec![0; 0x400],
            mtx_proj: IDENTITY,
            mtx_pos: IDENTITY,
            mtx_vec: IDENTITY,
            mtx_tex: IDENTITY,
            mtx_clip: IDENTITY,
            stk_proj: IDENTITY,
            stk_tex: IDENTITY,
            stk_pos: [IDENTITY; 32],
            last_restore: 255,
            stk_vec: [IDENTITY; 32],
            sp_proj: 0,
            sp_tex: 0,
            sp_pos: 0,
            clip_dirty: true,
            mtx_mode: 0,
            stat: 0,
            vtx: [0; 3],
            raw_tc: [0; 2],
            tc: [0; 2],
            normal: [0; 3],
            vcolor: [0; 3],
            attr_pending: 0,
            attr: 0,
            tex_param: 0,
            pltt_base: 0,
            prim: -1,
            viewport: [0, 0, 255, 191],
            wide: 0,
            light_vec: [[0; 3]; 4],
            light_col: [[0; 3]; 4],
            diffuse: [0; 3],
            ambient: [0; 3],
            specular: [0; 3],
            emission: [0; 3],
            shine_table_on: false,
            shine_table: [0; 128],
            build: Lists::default(),
            render: Lists::default(),
            render_wbuf: false,
            render_manual: false,
            swaps: 0,
            swap_pending: false,
            dl_src: 0,
            cmd_src: 0,
            swap_param: 0,
            strip: [V::default(); 4],
            nstrip: 0,
            strip_count: 0,
            cmds: 0,
            ncmds: 0,
            cur: -1,
            need: 0,
            got: 0,
            params: [0; 32],
            queue: VecDeque::new(),
            port_got: vec![0; 0x80],
            port_params: vec![[0; 32]; 0x80],
            pos_result: [0; 4],
            vec_result: [0; 3],
            #[cfg(feature = "debug-tools")]
            pend_segs: Vec::new(),
            #[cfg(feature = "debug-tools")]
            frame_start: None,
            #[cfg(feature = "debug-tools")]
            next_start: None,
            #[cfg(feature = "debug-tools")]
            replaying: false,
            #[cfg(feature = "debug-tools")]
            scene_seen: 0,
            #[cfg(feature = "debug-tools")]
            scene_differ: 0,
            #[cfg(feature = "debug-tools")]
            batches: Vec::new(),
            #[cfg(feature = "debug-tools")]
            next_words: None,
            #[cfg(feature = "debug-tools")]
            cap_begin: None,
        }
    }

    /// Where the stream's next piece goes: the next frame's while a swap waits (Э4.2.4).
    #[cfg(feature = "debug-tools")]
    fn segs_mut(&mut self) -> &mut Vec<crate::scene::Piece> {
        if self.swap_pending {
            &mut self.pend_segs
        } else {
            &mut self.build.segs
        }
    }

    /// Closes the open run of swapped polygons (and counts them for their matrix).
    fn swap_close(&mut self) {
        if let Some(s0) = self.swap_open.take() {
            let n = self.build.polys.len();
            if n > s0 {
                self.swap_hide.push((s0, n));
                if let (Some(sw), Some(i)) = (&mut self.swap, self.swap_cur) {
                    sw.at[i].4 += n - s0;
                }
            }
        }
        self.swap_cur = None;
    }

    /// The replacement bound to the model of file `fi`, if any (looked up once a file).
    fn ult_of(&self, files: &mut super::modelsrc::Files, fi: usize) -> Option<usize> {
        let f = &mut files.list[fi];
        *f.ult.get_or_insert_with(|| self.ult.iter().position(|u| u.model == f.model && u.size.is_none_or(|s| s == f.size)))
    }

    /// The entry of `ult_seen` for these batches (made if new).
    fn ult_seen_at(&mut self, u: usize, mesh: u16, m: Mtx, attr: u32, anim: Option<CharAnimState>, equip: Option<EquipAttach>) -> usize {
        match self.ult_seen.iter().position(|c| c.u == u && c.mesh == mesh && c.m == m) {
            Some(i) => {
                if self.ult_seen[i].anim.is_none() {
                    self.ult_seen[i].anim = anim;
                }
                if self.ult_seen[i].equip.is_none() {
                    self.ult_seen[i].equip = equip;
                }
                if self.ult[u].is_char {
                    let mut snap = [IDENTITY; 21];
                    snap.copy_from_slice(&self.stk_pos[..21]);
                    self.ult_seen[i].ds_bones = Some((self.mtx_proj, self.root_mv(), snap));
                }
                i
            }
            None => {
                let ds_bones = self.ult[u].is_char.then(|| {
                    let mut snap = [IDENTITY; 21];
                    snap.copy_from_slice(&self.stk_pos[..21]);
                    (self.mtx_proj, self.root_mv(), snap)
                });
                let vec_mtx = self.mtx_vec;
                self.ult_seen.push(UltSeen { u, mesh, m, vec_mtx, attr, polys: 0, anim, ds_bones, equip });
                self.ult_seen.len() - 1
            }
        }
    }

    /// Closes the open run of a replaced model's polygons (or an equipped DS item's polygons).
    fn ult_close(&mut self) {
        if let Some((s0, i)) = self.ult_open.take() {
            let n = self.build.polys.len();
            if n > s0 {
                self.ult_hide.push((s0, n));
                self.ult_seen[i].polys += n - s0;
            }
        }
        if let Some((s0, attach, ds_mv, proj)) = self.ult_equip_open.take() {
            let n = self.build.polys.len();
            if n > s0 {
                self.ult_equip.push(UltEquipRun { start: s0, end: n, attach, ds_mv, proj });
            }
        }
    }

    fn update_clip(&mut self) {
        if !self.clip_dirty {
            return;
        }
        self.mtx_clip = self.mtx_proj;
        let pos = self.mtx_pos;
        mult44(&mut self.mtx_clip, &pos);
        self.clip_dirty = false;
    }

    /// Model-view matrix for DS character root (`world_root` in `stk_pos[0]`, or upright `Bip01_Pelvis`
    /// in `stk_pos[2]` when a cutscene animation moves the skeleton away from `world_root` via root motion).
    fn root_mv(&self) -> Mtx {
        let s0 = self.stk_pos[0];
        let s2 = self.stk_pos[2];
        let dx = (s2[12] - s0[12]).abs();
        let dz = (s2[14] - s0[14]).abs();
        if dx < 2048 && dz < 2048 {
            s0
        } else {
            // Cutscene root motion: reconstruct upright 0.1-scale root matrix from Bip01_Pelvis (`stk_pos[2]`).
            // In 3ds Max Biped (`Bip01_Pelvis`), -row2 is character forward (+Z), +row1 is left (+X), +row0 is up (+Y).
            let scale = ((s0[0] as f64).powi(2) + (s0[1] as f64).powi(2) + (s0[2] as f64).powi(2)).sqrt();
            let scale = if scale > 10.0 { scale } else { 409.6 };
            let (fx, fz) = (-(s2[8] as f64), -(s2[10] as f64));
            let fl = (fx * fx + fz * fz).sqrt();
            let (fx, fz) = if fl > 1e-3 { (fx / fl * scale, fz / fl * scale) } else { (0.0, scale) };
            let (lx, lz) = (fz, -fx);
            let sc = scale.round() as i32;
            let ty = if (s2[13] - (s0[13] + 3686)).abs() > 2048 { s2[13] - 3686 } else { s0[13] };
            [lx.round() as i32, 0, lz.round() as i32, 0, 0, sc, 0, 0, fx.round() as i32, 0, fz.round() as i32, 0, s2[12], ty, s2[14], 0x1000]
        }
    }

    /// Clip matrix for DS character root (`mtx_proj × root_mv()`).
    fn root_clip(&self) -> Mtx {
        let mv = self.root_mv();
        let mut c = self.mtx_proj;
        mult44(&mut c, &mv);
        c
    }

    /// Applies `f` to the current matrix (or, in mode 2, both position and direction when
    /// `both_in_mode2`).
    fn on_current(&mut self, both_in_mode2: bool, f: impl Fn(&mut Mtx)) {
        match self.mtx_mode {
            0 => {
                f(&mut self.mtx_proj);
                self.clip_dirty = true;
            }
            1 => {
                f(&mut self.mtx_pos);
                self.clip_dirty = true;
            }
            2 => {
                f(&mut self.mtx_pos);
                if both_in_mode2 {
                    f(&mut self.mtx_vec);
                }
                self.clip_dirty = true;
            }
            _ => f(&mut self.mtx_tex),
        }
    }

    fn lighting(&mut self) {
        let m = self.mtx_vec;
        let nm = self.normal;
        let mut n = [0i32; 3];
        for i in 0..3 {
            n[i] = ((nm[0] as i64 * m[i] as i64 + nm[1] as i64 * m[4 + i] as i64 + nm[2] as i64 * m[8 + i] as i64) >> 12) as i32;
        }
        let mut c = [self.emission[0] as i32, self.emission[1] as i32, self.emission[2] as i32];
        for l in 0..4 {
            if self.attr & (1 << l) == 0 {
                continue;
            }
            let lv = self.light_vec[l];
            let mut dl = -(((lv[0] as i64 * n[0] as i64 + lv[1] as i64 * n[1] as i64 + lv[2] as i64 * n[2] as i64) >> 10) as i32);
            dl = dl.clamp(0, 255);
            let mut sl = -((((lv[0] >> 1) as i64 * n[0] as i64 + (lv[1] >> 1) as i64 * n[1] as i64 + ((lv[2] - 0x200) >> 1) as i64 * n[2] as i64) >> 10) as i32);
            if sl < 0 {
                sl = 0;
            } else if sl > 255 {
                sl = (0x100 - sl) & 0xFF;
            }
            sl = ((sl * sl) >> 7) - 0x100;
            if sl < 0 {
                sl = 0;
            }
            if self.shine_table_on {
                sl = self.shine_table[(sl >> 1) as usize] as i32;
            }
            for i in 0..3 {
                let lc = self.light_col[l][i] as i32;
                c[i] += (self.specular[i] as i32 * lc * sl) >> 13;
                c[i] += (self.diffuse[i] as i32 * lc * dl) >> 13;
                c[i] += (self.ambient[i] as i32 * lc) >> 5;
            }
        }
        for i in 0..3 {
            self.vcolor[i] = c[i].min(31) as u8;
        }
    }

    // ---- polygons ----------------------------------------------------------------------------
    /// Returns true if the polygon list overflowed (the caller sets DISP3DCNT's bit).
    fn submit_poly(&mut self, inp: &[V], n: usize) -> bool {
        // face culling, on the clip coordinates (melonDS's form: the normal of the triangle
        // (x, y, w) of the first three vertices, against the eye)
        let (v0, v1, v2) = (&inp[0], &inp[1], &inp[2]);
        let p = |a: i32, b: i32| (a - b) as i64;
        let mut nx = p(v0.p[1], v1.p[1]) * p(v2.p[3], v1.p[3]) - p(v0.p[3], v1.p[3]) * p(v2.p[1], v1.p[1]);
        let mut ny = p(v0.p[3], v1.p[3]) * p(v2.p[0], v1.p[0]) - p(v0.p[0], v1.p[0]) * p(v2.p[3], v1.p[3]);
        let mut nz = p(v0.p[0], v1.p[0]) * p(v2.p[1], v1.p[1]) - p(v0.p[1], v1.p[1]) * p(v2.p[0], v1.p[0]);
        let big = |x: i64| (x >> 31) ^ (x >> 63) != 0;
        while big(nx) || big(ny) || big(nz) {
            nx >>= 4;
            ny >>= 4;
            nz >>= 4;
        }
        let dot = v1.p[0] as i64 * nx + v1.p[1] as i64 * ny + v1.p[3] as i64 * nz;
        let front = dot < 0;
        let attr = self.attr;
        let drop = if front {
            attr & 0x80 == 0
        } else if dot > 0 {
            attr & 0x40 == 0
        } else {
            attr & 0xC0 == 0
        };
        if drop {
            return false;
        }
        let mut v = [V::default(); 10];
        v[..n].copy_from_slice(&inp[..n]);
        // a widened view: x is taken in a frustum that much wider, so the clipping lets the sides in
        let big_w = 256 + 2 * self.wide as i64;
        if self.wide > 0 {
            // the game's own panels and rules (flat, w the same all over, running to the screen's
            // edge) run to the edge of the wider view too; everything else keeps its place
            let flat = v[..n].iter().all(|x| x.p[3] == v[0].p[3]);
            let (left, right) = (v[..n].iter().any(|x| x.p[0] == -x.p[3]), v[..n].iter().any(|x| x.p[0] == x.p[3]));
            // only the untextured ones (a picture would be stretched), and a translucent one only when
            // it is a band across most of the screen (a panel), not a narrow strip (it would veil the sides)
            let untextured = (self.tex_param >> 26) & 7 == 0;
            let wide_enough = v[..n].iter().map(|x| x.p[0]).max() > v[..n].iter().map(|x| x.p[0] + v[0].p[3]).min();
            // ... or a strip that is not tall (the glitch bands of the title's FSR screen start at the edge, however short)
            let tall = {
                let (lo, hi) = (v[..n].iter().map(|x| x.p[1]).min().unwrap_or(0), v[..n].iter().map(|x| x.p[1]).max().unwrap_or(0));
                (hi as i64 - lo as i64) * 100 >= v[0].p[3] as i64 * 2 * 90
            };
            let stretch = flat && untextured && (left || right) && ((attr >> 16) & 31 == 31 || wide_enough || !tall);
            // a band across most of the screen goes to both edges, even if it starts a little inside
            // (the dialogue panel starts beside the portrait)
            let (min_x, max_x) = (v[..n].iter().map(|x| x.p[0]).min().unwrap_or(0), v[..n].iter().map(|x| x.p[0]).max().unwrap_or(0));
            let w0 = v[0].p[3];
            let (on_left, on_right) = (max_x as i64 * 10 <= -(w0 as i64) * 2, min_x as i64 * 10 >= w0 as i64 * 2);
            let alpha_here = (attr >> 16) & 31;
            let edge_strip = flat && untextured && !stretch && tall && (on_left != on_right) && alpha_here > 0 && alpha_here < 31;
            for x in &mut v[..n] {
                if stretch {
                    if x.p[0].abs() == x.p[3] {
                        continue;
                    }
                    if wide_enough && (x.p[0] == min_x || x.p[0] == max_x) {
                        x.p[0] = if x.p[0] == min_x { -x.p[3] } else { x.p[3] };
                        continue;
                    }
                }
                x.p[0] = (x.p[0] as i64 * 256 / big_w) as i32;
                // a strip the game lays against one edge of its picture (the flickering bars of the "on air"
                // frame, the wipe of the dialogue panel) stays against that edge of the wider view
                if edge_strip {
                    let w = x.p[3] as i64;
                    x.p[0] -= (w - w * 256 / big_w) as i32 * if on_left { 1 } else { -1 };
                }
            }
        }
        if attr & 0x1000 == 0 && v[..n].iter().any(|x| x.p[2] > x.p[3]) {
            return false; // past the far plane, and not to be drawn cut
        }
        let mut n = clip_axis(&mut v, n, 2);
        if n != 0 {
            n = clip_axis(&mut v, n, 0);
        }
        if n != 0 {
            n = clip_axis(&mut v, n, 1);
        }
        if n < 3 {
            return false;
        }
        if !self.unbounded && (self.build.polys.len() >= 2048 || self.build.nverts_ds + n as u32 > 6144) {
            return true;
        }
        let fmt = (self.tex_param >> 26) & 7;
        let alpha = (attr >> 16) & 31;
        let mut poly = GxPoly {
            first: self.build.verts.len() as u32,
            n: n as u32,
            attr,
            tex: self.tex_param,
            pal: self.pltt_base,
            translucent: (alpha > 0 && alpha < 31) || fmt == 1 || fmt == 6,
            sortkey: 0,
            ult: self.ult_poly_flags,
        };
        let (vx, vy) = (self.viewport[0] as i64, self.viewport[1] as i64);
        let vw0 = (self.viewport[2] as i64 - self.viewport[0] as i64 + 1) & 0x1FF;
        // widened: the viewport as wide again as the frustum; the picture keeps its place, with the
        // new columns each side of it
        let vw = vw0 * big_w / 256;
        let vx = vx + self.wide as i64 - (vw - vw0) / 2;
        let vh = (self.viewport[3] as i64 - self.viewport[1] as i64 + 1) & 0xFF;
        let (mut ytop, mut ybot) = (192i32, 0i32);
        for x in &v[..n] {
            let (px, py, pz, w) = (x.p[0], x.p[1], x.p[2], x.p[3]);
            let wl = w as i64;
            let mut g = GxVertex { x: px, y: py, z: pz, w, ..Default::default() };
            if wl > 0 {
                g.ix = ((px as i64 + wl) * vw / (wl * 2) + vx) as i16;
                g.iy = ((-(py as i64) + wl) * vh / (wl * 2) + vy) as i16;
                g.sx = ((px as f64 + wl as f64) * vw as f64 / (wl as f64 * 2.0) + vx as f64) as f32;
                g.sy = ((-(py as f64) + wl as f64) * vh as f64 / (wl as f64 * 2.0) + vy as f64) as f32;
            } else {
                g.ix = vx as i16;
                g.iy = vy as i16;
                g.sx = vx as f32;
                g.sy = vy as f32;
            }
            g.r = x.c[0] as f32 / 16.0;
            g.g = x.c[1] as f32 / 16.0;
            g.b = x.c[2] as f32 / 16.0;
            g.s = x.t[0] as f32 / 16.0;
            g.t = x.t[1] as f32 / 16.0;
            g.nx = x.n[0] as f32 / 4096.0;
            g.ny = x.n[1] as f32 / 4096.0;
            g.nz = x.n[2] as f32 / 4096.0;
            ytop = ytop.min(g.iy as i32);
            ybot = ybot.max(g.iy as i32);
            self.build.verts.push(g);
        }
        let (ytop, ybot) = (ytop.clamp(0, 255) as u32, ybot.clamp(0, 255) as u32);
        poly.sortkey = ybot << 8 | ytop;
        self.build.polys.push(poly);
        if self.unbounded {
            return false;
        }
        if let Some(s) = self.build.srcs.last_mut() {
            s.1 += 1;
        }
        self.build.nverts_ds += n as u32;
        false
    }
}

impl Nds {
    fn gx_submit(&mut self, v: &[V], n: usize) {
        if self.gx.submit_poly(v, n) {
            let d = self.io_reg16(9, 0x0400_0060) | 0x2000;
            self.io_set16(9, 0x0400_0060, d);
            self.once("gx", 1, || "3D: the polygon or vertex list is full (DS limits): polygons dropped".to_string());
        }
    }

    /// BEGIN_VTXS with a swapped texture: skip its vertices, and once a frame draw the file's model.
    /// Whether the batch that begins has the texture the swap is for.
    fn swap_matches(&mut self) -> u8 {
        let (tex, pal) = (self.gx.tex_param, self.gx.pltt_base);
        let Some(sw) = &self.gx.swap else { return 0 };
        let Some(want) = sw.key else { return (tex == sw.tex) as u8 };
        let wants: Vec<super::render3d::TexKey> = std::iter::once(want).chain(sw.hide.iter().copied()).collect();
        let gen = self.tex_generation();
        if self.gx.swap_gen != gen {
            self.gx.swap_cache.clear();
            self.gx.swap_gen = gen;
        }
        if let Some(&b) = self.gx.swap_cache.get(&(tex, pal)) {
            return b;
        }
        let mut r = 0;
        if wants.iter().any(|w| (tex >> 26) & 7 == w.fmt as u32 && super::texpack::dims(tex) == (w.w as usize, w.h as usize)) {
            let (tex_mem, pal_mem) = (self.vram_copy(super::video::VRAM_TEX, 0x80000), self.vram_copy(super::video::VRAM_TEXPAL, 0x18000));
            // the palette's hash is not compared: the same picture may be read through another palette
            let got = super::texpack::texture_key(&super::render3d::Mem { tex: &tex_mem, pal: &pal_mem }, tex, pal);
            r = match wants.iter().position(|w| w.data == got.data) {
                Some(0) => 1,
                Some(_) => 2,
                None => 0,
            };
        }
        self.gx.swap_cache.insert((tex, pal), r);
        r
    }

    /// Resolves the DS character record in RAM (`[0x0206_B460]`) whose `NNSG3dRenderObj.resMdl` lies inside
    /// `[bmd_base .. bmd_base + bmd_size)` and returns its active `(ch_addr, ds_code, ds_frame, ds_num_frames)` (У5.5/У5.10/У5.11).
    fn resolve_char_anim(&mut self, bmd_base: u32, bmd_size: u32) -> Option<CharAnimState> {
        let base = self.rd(9, 0x0206_B460, 4);
        if !(0x0200_0000..0x0240_0000).contains(&base) {
            return None;
        }
        let hero = self.rd(9, base, 4);
        let bmd_end = bmd_base.saturating_add(bmd_size);
        for slot in 0..17u32 {
            let ch = if slot == 0 { hero } else { base.wrapping_add(4 + (slot - 1) * 0x1E80) };
            if !(0x0200_0000..0x0240_0000).contains(&ch) || (self.rd(9, ch + 0x58, 4) & 1) == 0 {
                continue;
            }
            let ctrl = ch + 0x168;
            let res_mdl = self.rd(9, ctrl + 0x50, 4);
            if res_mdl < bmd_base || res_mdl >= bmd_end {
                continue;
            }
            let cur_slot = self.rd(9, ctrl + 0x34, 4);
            let anm = self.rd(9, ctrl + 0xAC, 4);
            let (code, ds_frame, ds_num_frames) = if (0x0200_0000..0x0240_0000).contains(&anm) && cur_slot < 64 {
                let c = self.rd(9, ch + 0x60 + 4 * cur_slot, 4);
                if c > 0 && c < 10000 {
                    let frame_fx = self.rd(9, anm, 4);
                    let res_anm = self.rd(9, anm + 8, 4);
                    let nf = if (0x0200_0000..0x0240_0000).contains(&res_anm) { self.rd(9, res_anm + 4, 2) as u16 } else { 0 };
                    (format!("M{:04}", c), frame_fx as f64 / 4096.0, nf)
                } else {
                    (String::new(), 0.0, 0)
                }
            } else {
                (String::new(), 0.0, 0)
            };
            let h0_step = self.rd(9, ch + 0x1E44, 4) as i32;
            let h0_cur = self.rd(9, ch + 0x1E48, 4) as i32;
            let h0_len = self.rd(9, ch + 0x1E4C, 4) as i32;
            let h1_step = self.rd(9, ch + 0x1E54, 4) as i32;
            let h1_cur = self.rd(9, ch + 0x1E58, 4) as i32;
            let h1_len = self.rd(9, ch + 0x1E5C, 4) as i32;
            let head_rot_active = h0_cur != 0 || h1_cur != 0 || h0_step < h0_len || h1_step < h1_len;
            return Some(CharAnimState { ch_addr: ch, code, ds_frame, ds_num_frames, head_rot_ds: (h0_cur, h1_cur), head_rot_active });
        }
        None
    }

    /// Resolves whether a BMD0 file `[bmd_base .. bmd_base + bmd_size)` is currently equipped in one of
    /// the 3 `SETEQUIP` slots (`ch + 0x900 + slot*0x714`, `fn_020290d4`) of an active DS character (У5.11).
    fn resolve_item_attach(&mut self, bmd_base: u32, bmd_size: u32) -> Option<EquipAttach> {
        let base = self.rd(9, 0x0206_B460, 4);
        if !(0x0200_0000..0x0240_0000).contains(&base) {
            return None;
        }
        let hero = self.rd(9, base, 4);
        let bmd_end = bmd_base.saturating_add(bmd_size);
        for ch_slot in 0..17u32 {
            let ch = if ch_slot == 0 { hero } else { base.wrapping_add(4 + (ch_slot - 1) * 0x1E80) };
            if !(0x0200_0000..0x0240_0000).contains(&ch) || (self.rd(9, ch + 0x58, 4) & 1) == 0 {
                continue;
            }
            for eq in 0..3u32 {
                let off = eq * 0x714;
                let res_mdl = self.rd(9, ch + 0x9A8 + off, 4);
                if res_mdl >= bmd_base && res_mdl < bmd_end {
                    let ds_node = self.rd(9, ch + 0x900 + off, 4) as u16;
                    let item_id = self.rd(9, ch + 0x904 + off, 4);
                    return Some(EquipAttach { ch_addr: ch, slot: eq as u8, ds_node, item_id });
                }
            }
        }
        None
    }

    /// BEGIN_VTXS: is the batch a replaced model's?
    fn ult_begin(&mut self) {
        if self.gx.ult.is_empty() {
            return;
        }
        // Э4.2.5: the frame rebuilt from the scene's stream tells its batches itself (`scene_ult`)
        #[cfg(feature = "debug-tools")]
        if crate::scene::render_mode() == crate::scene::RenderMode::On {
            return;
        }
        self.ult_pend_close();
        self.gx.ult_close();
        let (src, now) = (self.gx.cmd_src, self.gx.swaps);
        if src == 0 {
            // not by DMA: known, if at all, by the words that follow
            let g = &mut self.gx;
            if !g.swap_pending && !g.build.srcs.is_empty() {
                g.update_clip();
                let root = g.root_clip();
                g.ult_pend = Some(UltPend {
                    start: g.build.polys.len(),
                    src_at: g.build.srcs.len() - 1,
                    m: g.mtx_clip,
                    root,
                    pos: g.mtx_pos,
                    proj: g.mtx_proj,
                    attr: g.attr_pending,
                    words: Vec::new(),
                });
            }
            return;
        }
        let mut files = std::mem::take(&mut self.gx.files);
        let hit = self.model_of(&mut files, src, now);
        let mut is_shadow = false;
        let mut bmd = (0u32, 0u32);
        let found = hit.and_then(|(fi, mesh)| {
            bmd = (files.list[fi].base, files.list[fi].size);
            is_shadow = files.list[fi].model.eq_ignore_ascii_case("shadow");
            self.gx.ult_of(&mut files, fi).map(|u| (u, mesh))
        });
        self.gx.files = files;
        #[cfg(feature = "debug-tools")]
        if is_shadow {
            self.gx.update_clip();
            let c = self.gx.mtx_clip;
            self.gx.shadow_centers.push([c[12] as f64, c[13] as f64, c[14] as f64, c[15] as f64]);
        }
        #[cfg(not(feature = "debug-tools"))]
        let _ = is_shadow;
        let Some((u, mesh)) = found else {
            if hit.is_some() && self.gx.ult_equip_on && self.gx.ult.iter().any(|u| u.is_char) {
                if let Some(attach) = self.resolve_item_attach(bmd.0, bmd.1) {
                    let g = &mut self.gx;
                    g.ult_equip_open = Some((g.build.polys.len(), attach, g.mtx_pos, g.mtx_proj));
                }
            }
            return;
        };
        let (is_char, is_item) = (self.gx.ult[u].is_char, self.gx.ult[u].is_item);
        let anim = if is_char { self.resolve_char_anim(bmd.0, bmd.1) } else { None };
        let equip = if is_item { self.resolve_item_attach(bmd.0, bmd.1) } else { None };
        let g = &mut self.gx;
        if g.ult[u].only_mesh && g.ult[u].anchor != Some(mesh) {
            return;
        }
        g.update_clip();
        let (m, key_mesh, attr) = if is_char {
            (g.root_clip(), 0, g.attr_pending)
        } else if is_item {
            (g.mtx_clip, 0, g.attr_pending)
        } else {
            (g.mtx_clip, mesh, g.attr_pending)
        };
        let i = g.ult_seen_at(u, key_mesh, m, attr, anim, equip);
        g.ult_open = Some((g.build.polys.len(), i));
    }

    /// The batch that came by the CPU's copy has ended: whose it is, by its words.
    fn ult_pend_close(&mut self) {
        let Some(p) = self.gx.ult_pend.take() else { return };
        let n = self.gx.build.polys.len();
        if n <= p.start {
            return;
        }
        let now = self.gx.swaps;
        let mut files = std::mem::take(&mut self.gx.files);
        let hit = self.model_by_words(&mut files, &p.words, now);
        let mut is_shadow = false;
        let mut bmd = (0u32, 0u32);
        let found = hit.and_then(|(fi, mesh)| {
            bmd = (files.list[fi].base, files.list[fi].size);
            is_shadow = files.list[fi].model.eq_ignore_ascii_case("shadow");
            self.gx.ult_of(&mut files, fi).map(|u| (u, mesh))
        });
        if let Some((fi, mesh)) = hit {
            // the frame's sources name the mesh's list from now on (`batches`)
            if let Some(s) = self.gx.build.srcs.get_mut(p.src_at) {
                s.0 = files.mesh_list(fi, mesh);
            }
        }
        self.gx.files = files;
        #[cfg(feature = "debug-tools")]
        if is_shadow {
            let mut c = p.proj;
            mult44(&mut c, &p.pos);
            self.gx.shadow_centers.push([c[12] as f64, c[13] as f64, c[14] as f64, c[15] as f64]);
        }
        #[cfg(not(feature = "debug-tools"))]
        let _ = is_shadow;
        let Some((u, mesh)) = found else {
            if hit.is_some() && self.gx.ult_equip_on && self.gx.ult.iter().any(|u| u.is_char) {
                if let Some(attach) = self.resolve_item_attach(bmd.0, bmd.1) {
                    self.gx.ult_equip.push(UltEquipRun { start: p.start, end: n, attach, ds_mv: p.pos, proj: p.proj });
                }
            }
            return;
        };
        let (is_char, is_item) = (self.gx.ult[u].is_char, self.gx.ult[u].is_item);
        let anim = if is_char { self.resolve_char_anim(bmd.0, bmd.1) } else { None };
        let equip = if is_item { self.resolve_item_attach(bmd.0, bmd.1) } else { None };
        let g = &mut self.gx;
        if g.ult[u].only_mesh && g.ult[u].anchor != Some(mesh) {
            return;
        }
        let (m, key_mesh) = if is_char {
            (p.root, 0)
        } else if is_item {
            (p.m, 0)
        } else {
            (p.m, mesh)
        };
        let i = g.ult_seen_at(u, key_mesh, m, p.attr, anim, equip);
        g.ult_seen[i].polys += n - p.start;
        g.ult_hide.push((p.start, n));
    }

    /// The VBlank of a swap: the frame's replaced batches go with its lists.
    fn ult_swap(&mut self) {
        self.ult_pend_close();
        // the game's own pictures (F12, "Standard DS"): the texture pack is set aside, and a replacement model without its
        // pictures would be drawn in the vertices' colours alone, white; the DS model stays (B-37)
        let originals = self.stash.is_some();
        let g = &mut self.gx;
        let originals = originals || !g.ult_on;
        g.ult_close();
        g.ult_char_tail = None;
        g.ult_hide_r = std::mem::take(&mut g.ult_hide);
        g.ult_equip_r = if originals {
            g.ult_equip.clear();
            Vec::new()
        } else {
            std::mem::take(&mut g.ult_equip)
        };
        #[cfg(feature = "debug-tools")]
        {
            g.shadow_centers_r = std::mem::take(&mut g.shadow_centers);
        }
        g.ult_at_r.clear();
        let mut area_at: Vec<UltAt> = Vec::new();
        for u in 0..g.ult.len() {
            if originals {
                break;
            }
            if g.ult[u].is_char || g.ult[u].is_item {
                // characters and equipped items: every distinct instance seen in the frame is drawn
                for c in g.ult_seen.iter().filter(|c| c.u == u) {
                    g.ult_at_r.push(UltAt { u, m: c.m, vec_mtx: c.vec_mtx, attr: c.attr, anim: c.anim.clone(), ds_bones: c.ds_bones, equip: c.equip });
                }
                continue;
            }
            // the anchor mesh's matrix (of its batches, the one with most polygons); with no anchor named, the mesh with most
            let anchor = g.ult[u].anchor;
            // (a named anchor's matrix holds even when all its polygons were clipped away)
            let best = g.ult_seen.iter().filter(|c| c.u == u && anchor.map_or(c.polys > 0, |a| a == c.mesh)).max_by_key(|c| c.polys);
            if let Some(c) = best {
                area_at.push(UltAt { u, m: c.m, vec_mtx: c.vec_mtx, attr: c.attr, anim: None, ds_bones: None, equip: None });
            }
        }
        let Gx { ult, ult_at_r, .. } = &mut *g;
        ult_once(&mut area_at, |c| ult[c.u].source);
        ult_at_r.extend(area_at);
        g.ult_seen.clear();
    }

    /// At the start of rendering: the replaced models' polygons out, the replacements in.
    fn ult_apply(&mut self, draw: bool) {
        crate::ultface::tick_blink();
        if !draw {
            return; // kept: the game may not swap before the frame that is drawn
        }
        let g = &mut self.gx;
        let hide = std::mem::take(&mut g.ult_hide_r);
        let mut at = std::mem::take(&mut g.ult_at_r);
        let ult_equip = std::mem::take(&mut g.ult_equip_r);
        #[cfg(feature = "debug-tools")]
        let mut shadow_centers = std::mem::take(&mut g.shadow_centers_r);
        #[cfg(feature = "debug-tools")]
        g.last_char_bones.clear();
        let mut saved_equips: Vec<UltEquipSaved> = Vec::new();
        let is_subframe = hide.is_empty() || at.is_empty();
        if is_subframe {
            let Some(tail) = g.ult_char_tail.take() else { return };
            g.render.polys.truncate(tail.base_polys);
            g.render.verts.truncate(tail.base_verts);
            for eq in &tail.equips {
                for (ni, orig_verts, orig_sk) in &eq.polys {
                    if let Some(poly) = g.render.polys.get_mut(*ni) {
                        let first = poly.first as usize;
                        let n = orig_verts.len();
                        if first + n <= g.render.verts.len() {
                            g.render.verts[first..first + n].copy_from_slice(orig_verts);
                        }
                        poly.sortkey = *orig_sk;
                    }
                }
            }
            at = tail.at.clone();
            saved_equips = tail.equips.clone();
            #[cfg(feature = "debug-tools")]
            {
                shadow_centers = tail.shadow_centers.clone();
            }
            g.ult_char_tail = Some(tail);
        } else {
            let mut remap = if ult_equip.is_empty() { Vec::new() } else { vec![None; g.render.polys.len()] };
            let mut old_i = 0usize;
            let mut new_i = 0usize;
            g.render.polys.retain(|_| {
                let keep = !hide.iter().any(|&(a, b)| old_i >= a && old_i < b);
                if keep {
                    if !remap.is_empty() {
                        remap[old_i] = Some(new_i);
                    }
                    new_i += 1;
                }
                old_i += 1;
                keep
            });
            for run in ult_equip {
                let mut polys = Vec::new();
                for old_idx in run.start..run.end {
                    if let Some(ni) = remap.get(old_idx).copied().flatten() {
                        if let Some(poly) = g.render.polys.get(ni) {
                            let first = poly.first as usize;
                            let n = poly.n as usize;
                            if first + n <= g.render.verts.len() {
                                polys.push((ni, g.render.verts[first..first + n].to_vec(), poly.sortkey));
                            }
                        }
                    }
                }
                saved_equips.push(UltEquipSaved { run, polys });
            }
            if at.iter().any(|a| !g.ult[a.u].is_char && !g.ult[a.u].is_item) {
                ult_undim(&mut g.render);
            }
            // Order: areas (0), then characters (1), then equipped items (2) so characters/items
            // form a clean tail that can be re-skinned on non-swap 60 fps VBlanks (У5.7 + У5.11).
            at.sort_by_key(|a| {
                if g.ult[a.u].is_char {
                    1u8
                } else if g.ult[a.u].is_item {
                    2u8
                } else {
                    0u8
                }
            });
        }
        let saved = (g.attr, g.tex_param, g.pltt_base);
        let swaps = g.swaps;
        let vp = g.viewport;
        let wide = g.wide;
        std::mem::swap(&mut g.render, &mut g.build);
        g.unbounded = true;
        let vcol_exact = g.ult_vcol_exact;
        let light_on = g.ult_light_mode != 0;
        g.ult_poly_flags = (if vcol_exact { super::render3d::ULT_POLY_VCOL } else { 0 }) | (if light_on { super::render3d::ULT_POLY_LIGHT } else { 0 });
        let pack = self.texpack.pack.clone();
        let mut char_inst_counts: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        struct DrawnChar {
            u: usize,
            root_mv: Mtx,
            mats: Vec<sunpetal_data::ps2::pose::Mat>,
            clip_bones: Vec<[f64; 16]>,
            #[cfg(feature = "debug-tools")]
            sample_idx: Option<usize>,
        }
        let mut drawn_chars: std::collections::HashMap<u32, DrawnChar> = std::collections::HashMap::new();
        let mut tail_marked = is_subframe;
        let has_chars = !is_subframe && at.iter().any(|a| self.gx.ult[a.u].is_char);
        let mut char_tail_at: Vec<UltAt> = Vec::new();
        let mut char_tail_base = (0usize, 0usize);
        for inst in at {
            let (u, m, attr) = (inst.u, inst.m, inst.attr);
            let is_ci = self.gx.ult[u].is_char || self.gx.ult[u].is_item;
            if has_chars && is_ci {
                if !tail_marked {
                    char_tail_base = (self.gx.build.polys.len(), self.gx.build.verts.len());
                    tail_marked = true;
                }
                char_tail_at.push(inst.clone());
            }
            // opaque, both faces (the model may wind either way), the picture times the vertex colour
            self.gx.attr = (attr | 0xC0) & !(0x1F << 16 | 3 << 4) | 31 << 16;
            if self.gx.ult[u].is_char {
                let inst_idx = {
                    let e = char_inst_counts.entry(u).or_insert(0);
                    let id = *e;
                    *e += 1;
                    id
                };
                let mode = self.gx.char_anim_mode;
                let interp_60 = self.gx.char_interp_60fps;
                let blend = self.gx.char_blend;
                let head_rot_mode = self.gx.char_head_rot;
                let ds_rel = inst.ds_bones.map(|(_, root_mv, ds_stk)| ds_bones_relative(&root_mv, &ds_stk));
                let (mut mats, used_path, used_mot, ds_fr, ps2_fr) = {
                    let try_gim = (mode != CharAnimMode::DsBones)
                        .then(|| {
                            let st = inst.anim.as_ref().filter(|s| !s.code.is_empty())?;
                            let cm = self.gx.char_motions.get(&st.code)?;
                            let tracker = self.gx.char_trackers.entry((u, inst_idx)).or_default();
                            let eff_ds = tracker.step(&st.code, st.ds_frame, st.ds_num_frames, interp_60, blend);
                            let eb = sunpetal_data::ps2::pose::end_behavior(&cm.motion);
                            let add_rot = (sunpetal_data::ps2::pose::start_behavior(&cm.motion) & 2) != 0;
                            let pfr = ult_char_ps2_frame(eff_ds, st.ds_num_frames, cm.ds_frames, cm.motion.range, eb, swaps);
                            let joints = sunpetal_data::ps2::pose::joints_from_spm2(&self.gx.ult[u].bones);
                            let raw_keys = sunpetal_data::ps2::pose::sample_ex(&joints, &cm.motion, pfr, true, add_rot);
                            let keys = tracker.blend_keys(raw_keys);
                            let mats = sunpetal_data::ps2::pose::world_spm2(&self.gx.ult[u].bones, &keys);
                            Some((mats, "gim", Some(st.code.clone()), eff_ds, pfr))
                        })
                        .flatten();
                    let try_ds = (try_gim.is_none() && mode != CharAnimMode::Gim)
                        .then(|| {
                            let rel = ds_rel.as_ref()?;
                            let mats = sunpetal_data::ps2::pose::retarget_ds_bones(&self.gx.ult[u].bones, rel)?;
                            let (mot, dfr) = inst.anim.as_ref().map_or((None, 0.0), |st| ((!st.code.is_empty()).then(|| st.code.clone()), st.ds_frame));
                            Some((mats, "ds-bones", mot, dfr, 0.0))
                        })
                        .flatten();
                    if let Some(res) = try_gim.or(try_ds) {
                        res
                    } else {
                        let rest_mats: Vec<sunpetal_data::ps2::pose::Mat> = self.gx.ult[u]
                            .rest_bones
                            .iter()
                            .map(|b| [[b[0], b[1], b[2], b[9]], [b[3], b[4], b[5], b[10]], [b[6], b[7], b[8], b[11]], [0.0, 0.0, 0.0, 1.0]])
                            .collect();
                        (rest_mats, "rest", None, 0.0, 0.0)
                    }
                };
                let head_rot_ds = inst.anim.as_ref().map_or((0, 0), |st| st.head_rot_ds);
                let want_head = match head_rot_mode {
                    CharHeadRotMode::Off => false,
                    CharHeadRotMode::Always => true,
                    CharHeadRotMode::Auto => inst.anim.as_ref().is_some_and(|st| st.head_rot_active),
                };
                let head_rot_applied =
                    if want_head { ds_rel.as_ref().is_some_and(|rel| sunpetal_data::ps2::pose::apply_ds_head_rot(&self.gx.ult[u].bones, &mut mats, &rel[8])) } else { false };
                let clip_bones: Vec<[f64; 16]> = {
                    let ult = &self.gx.ult[u];
                    mats.iter()
                        .map(|w| {
                            let b = [w[0][0], w[0][1], w[0][2], w[1][0], w[1][1], w[1][2], w[2][0], w[2][1], w[2][2], w[0][3], w[1][3], w[2][3]];
                            ult_clip_bone(&m, &ult.place, ult.unit, &b)
                        })
                        .collect()
                };
                #[cfg(feature = "debug-tools")]
                let mut sample_idx = None;
                #[cfg(feature = "debug-tools")]
                if let Some((ds_proj, _root_mv, ds_stk)) = inst.ds_bones {
                    let project = |cx: f64, cy: f64, cw: f64| -> [f64; 2] {
                        let w = if cw.abs() > 1e-6 { cw } else { 1.0 };
                        let vw = (vp[2] as i32 - vp[0] as i32 + 1) as f64;
                        let vh = (vp[3] as i32 - vp[1] as i32 + 1) as f64;
                        [vp[0] as f64 + (cx / w + 1.0) * 0.5 * vw, (191 - vp[3]) as f64 + (1.0 - cy / w) * 0.5 * vh]
                    };
                    let ds_pt = |slot: usize| -> [f64; 2] {
                        let mut cm = ds_proj;
                        mult44(&mut cm, &ds_stk[slot]);
                        project(cm[12] as f64, cm[13] as f64, cm[15] as f64)
                    };
                    let ds_root = ds_pt(0);
                    let ds_head = ds_pt(8);
                    let height_px = (ds_head[0] - ds_root[0]).hypot(ds_head[1] - ds_root[1]) * (17.5 / 15.4243);
                    const CHECK: [(&str, usize, u16); 5] = [("head", 8, 2), ("l_hand", 12, 9), ("r_hand", 16, 5), ("l_foot", 6, 16), ("r_foot", 19, 13)];
                    let mut joints = Vec::with_capacity(CHECK.len());
                    for (name, ds_slot, ps2_std) in CHECK {
                        if let Some(bi) = self.gx.ult[u].bones.iter().position(|b| b.standard == Some(ps2_std)) {
                            let cb = &clip_bones[bi];
                            joints.push((name, ds_pt(ds_slot), project(cb[12], cb[13], cb[15])));
                        }
                    }
                    let head_angle_err_deg = ds_rel.as_ref().and_then(|rel| sunpetal_data::ps2::pose::head_angle_diff_deg(&self.gx.ult[u].bones, &mats, &rel[8]));
                    let shadow_dist_cm = nearest_shadow_cm(&m, &shadow_centers, vp, height_px);
                    sample_idx = Some(self.gx.last_char_bones.len());
                    self.gx.last_char_bones.push(CharBonesSample {
                        model: self.gx.ult[u].model.clone(),
                        path: used_path,
                        motion: used_mot,
                        ds_frame: ds_fr,
                        ps2_frame: ps2_fr,
                        height_px,
                        joints,
                        head_rot_ds,
                        head_rot_applied,
                        head_angle_err_deg,
                        equips: Vec::new(),
                        shadow_dist_cm,
                        shadow_count: shadow_centers.len(),
                        hair_tris: 0,
                    });
                }
                #[cfg(not(feature = "debug-tools"))]
                let _ = (used_path, used_mot, ds_fr, ps2_fr, head_rot_ds, head_rot_applied);
                let place = self.gx.ult[u].place;
                let bone_rot: Vec<[f64; 12]> = mats.iter().map(|w| [w[0][0], w[0][1], w[0][2], w[1][0], w[1][1], w[1][2], w[2][0], w[2][1], w[2][2], 0.0, 0.0, 0.0]).collect();
                let parts = std::mem::take(&mut self.gx.ult[u].parts);
                for part in &parts {
                    self.gx.attr = self.gx.attr & !(0x1F << 16) | part.alpha << 16;
                    let has = part.key.is_some_and(|k| pack.get(&k).is_some());
                    (self.gx.tex_param, self.gx.pltt_base) = if has { (part.tex, part.pal) } else { (0, 0) };
                    for t in &part.char_tris {
                        let v = t.map(|(bone, (q, nrm, c, uv))| {
                            let bi = (bone as usize).min(clip_bones.len().saturating_sub(1));
                            let cb = &clip_bones[bi];
                            let mut nv = V::default();
                            for i in 0..4 {
                                nv.p[i] = (q[0] * cb[i] + q[1] * cb[4 + i] + q[2] * cb[8 + i] + cb[12 + i]).round() as i32;
                            }
                            nv.c = ult_vcol_to_gx(c, vcol_exact);
                            nv.t = uv;
                            if light_on {
                                let nm = ult_dir(&place, ult_dir(&bone_rot[bi], nrm));
                                nv.n = ult_normal_view(&inst.vec_mtx, nm);
                            }
                            nv
                        });
                        self.gx_submit(&v, 3);
                    }
                }
                self.gx.ult[u].parts = parts;
                if hair_enabled() {
                    if let Some(hair) = self.gx.ult[u].hair.take() {
                        let bi = (hair.head_joint as usize).min(clip_bones.len().saturating_sub(1));
                        let cb = &clip_bones[bi];
                        let n_tris = hair.tris.len();
                        self.gx.attr = self.gx.attr & !(0x1F << 16) | (31 << 16);
                        (self.gx.tex_param, self.gx.pltt_base) = (0, 0);
                        for (tri, col) in hair.tris.iter().zip(hair.colors.iter()) {
                            let mut v = [V::default(); 3];
                            for k in 0..3 {
                                let q = tri[k];
                                for i in 0..4 {
                                    v[k].p[i] = (q[0] * cb[i] + q[1] * cb[4 + i] + q[2] * cb[8 + i] + cb[12 + i]).round() as i32;
                                }
                                v[k].c = [col[k][0] as i32, col[k][1] as i32, col[k][2] as i32];
                            }
                            self.gx_submit(&v, 3);
                        }
                        #[cfg(feature = "debug-tools")]
                        if let Some(si) = sample_idx {
                            self.gx.last_char_bones[si].hair_tris = n_tris;
                        }
                        #[cfg(not(feature = "debug-tools"))]
                        let _ = n_tris;
                        self.gx.ult[u].hair = Some(hair);
                    }
                }
                if let (Some(st), Some((_, root_mv, _))) = (inst.anim.as_ref(), inst.ds_bones) {
                    drawn_chars.insert(
                        st.ch_addr,
                        DrawnChar {
                            u,
                            root_mv,
                            mats,
                            clip_bones,
                            #[cfg(feature = "debug-tools")]
                            sample_idx,
                        },
                    );
                }
                continue;
            }
            if self.gx.ult[u].is_item {
                let bone_cb = inst.equip.and_then(|eq| {
                    let owner = drawn_chars.get(&eq.ch_addr)?;
                    let bi = sunpetal_data::ps2::pose::attach_bone_index(&self.gx.ult[owner.u].bones, eq.ds_node as usize)?;
                    #[cfg(feature = "debug-tools")]
                    if let Some(si) = owner.sample_idx {
                        let equips = &mut self.gx.last_char_bones[si].equips;
                        if !equips.iter().any(|e| e.slot == eq.slot && e.item_id == eq.item_id) {
                            equips.push(CharEquipSample {
                                item_id: eq.item_id,
                                slot: eq.slot,
                                ds_node: eq.ds_node,
                                ps2_std: sunpetal_data::ps2::pose::ds_node_to_ps2_std(eq.ds_node as usize),
                                is_ps2_item: true,
                                attached: true,
                                dist_before_cm: 0.0,
                                dist_after_cm: 0.0,
                            });
                        }
                    }
                    Some(owner.clip_bones[bi])
                });
                let parts = std::mem::take(&mut self.gx.ult[u].parts);
                for part in &parts {
                    self.gx.attr = self.gx.attr & !(0x1F << 16) | part.alpha << 16;
                    let has = part.key.is_some_and(|k| pack.get(&k).is_some());
                    (self.gx.tex_param, self.gx.pltt_base) = if has { (part.tex, part.pal) } else { (0, 0) };
                    for t in &part.tris {
                        let v = t.map(|(q, nrm, c, uv)| {
                            let mut nv = V::default();
                            if let Some(cb) = bone_cb {
                                for i in 0..4 {
                                    nv.p[i] = (q[0] * cb[i] + q[1] * cb[4 + i] + q[2] * cb[8 + i] + cb[12 + i]).round() as i32;
                                }
                            } else {
                                for i in 0..4 {
                                    nv.p[i] = (q[0] * m[i] as f64 + q[1] * m[4 + i] as f64 + q[2] * m[8 + i] as f64 + m[12 + i] as f64).round() as i32;
                                }
                            }
                            nv.c = ult_vcol_to_gx(c, vcol_exact);
                            nv.t = uv;
                            if light_on {
                                nv.n = ult_normal_view(&inst.vec_mtx, nrm);
                            }
                            nv
                        });
                        self.gx_submit(&v, 3);
                    }
                }
                self.gx.ult[u].parts = parts;
                continue;
            }
            let parts = std::mem::take(&mut self.gx.ult[u].parts);
            let scene_world = if parts.iter().any(|p| p.bone.is_some()) {
                let u_ref = &self.gx.ult[u];
                let poses = crate::nativeroom::model_poses(&u_ref.model);
                Some((ult_bones_with_poses(&u_ref.bones, &poses), u_ref.place, u_ref.unit))
            } else {
                None
            };
            for part in &parts {
                self.gx.attr = self.gx.attr & !(0x1F << 16) | part.alpha << 16;
                // a picture the pack does not have: the vertices' colours alone
                let has = part.key.is_some_and(|k| pack.get(&k).is_some());
                (self.gx.tex_param, self.gx.pltt_base) = if has { (part.tex, part.pal) } else { (0, 0) };
                // an event's bone (or descendant of one): composed world matrix from all active poses (У5.14)
                let moved = part.bone.and_then(|b| scene_world.as_ref().and_then(|(ws, place, unit)| ws.get(b as usize).map(|w| (*w, *place, *unit))));
                for t in &part.tris {
                    let v = t.map(|(q, nrm, c, uv)| {
                        let (q, nrm) = match &moved {
                            Some((w, place, unit)) => (ult_point(place, ult_point(w, q).map(|x| x * unit)), ult_dir(place, ult_dir(w, nrm))),
                            None => (q, nrm),
                        };
                        let mut nv = V::default();
                        for i in 0..4 {
                            nv.p[i] = (q[0] * m[i] as f64 + q[1] * m[4 + i] as f64 + q[2] * m[8 + i] as f64 + m[12 + i] as f64).round() as i32;
                        }
                        nv.c = ult_vcol_to_gx(c, vcol_exact);
                        nv.t = uv;
                        if light_on {
                            nv.n = ult_normal_view(&inst.vec_mtx, nrm);
                        }
                        nv
                    });
                    self.gx_submit(&v, 3);
                }
            }
            self.gx.ult[u].parts = parts;
        }
        // Re-anchor non-replaced DS equipped items (`SETEQUIP`) onto their owner PS2 character's hand bone (У5.11).
        for eq in &saved_equips {
            let run = eq.run;
            let Some(owner) = drawn_chars.get(&run.attach.ch_addr) else { continue };
            let Some(bi) = sunpetal_data::ps2::pose::attach_bone_index(&self.gx.ult[owner.u].bones, run.attach.ds_node as usize) else { continue };
            let w = &owner.mats[bi];
            let b = [w[0][0], w[0][1], w[0][2], w[1][0], w[1][1], w[1][2], w[2][0], w[2][1], w[2][2], w[0][3], w[1][3], w[2][3]];
            let owner_ult = &self.gx.ult[owner.u];
            let ps2_hand_mv = ult_clip_bone(&owner.root_mv, &owner_ult.place, owner_ult.unit, &b);
            let delta_mv = [ps2_hand_mv[12] - run.ds_mv[12] as f64, ps2_hand_mv[13] - run.ds_mv[13] as f64, ps2_hand_mv[14] - run.ds_mv[14] as f64];
            let delta_clip = proj_delta_clip(&run.proj, delta_mv);
            for (ni, _, _) in &eq.polys {
                let g = &mut self.gx;
                if let Some(poly) = g.build.polys.get_mut(*ni) {
                    shift_poly_clip(&mut g.build.verts, poly, delta_clip, vp, wide);
                }
            }
            #[cfg(feature = "debug-tools")]
            if let Some(si) = owner.sample_idx {
                let dist_before_cm = (delta_mv[0].powi(2) + delta_mv[1].powi(2) + delta_mv[2].powi(2)).sqrt() / 4096.0 * 100.0;
                let equips = &mut self.gx.last_char_bones[si].equips;
                if !equips.iter().any(|e| e.slot == run.attach.slot && e.item_id == run.attach.item_id) {
                    equips.push(CharEquipSample {
                        item_id: run.attach.item_id,
                        slot: run.attach.slot,
                        ds_node: run.attach.ds_node,
                        ps2_std: sunpetal_data::ps2::pose::ds_node_to_ps2_std(run.attach.ds_node as usize),
                        is_ps2_item: false,
                        attached: true,
                        dist_before_cm,
                        dist_after_cm: 0.0,
                    });
                }
            }
        }
        if has_chars && tail_marked {
            self.gx.ult_char_tail = Some(UltCharTail {
                base_polys: char_tail_base.0,
                base_verts: char_tail_base.1,
                at: char_tail_at,
                equips: saved_equips,
                #[cfg(feature = "debug-tools")]
                shadow_centers,
            });
        }
        let g = &mut self.gx;
        g.unbounded = false;
        g.ult_poly_flags = 0;
        std::mem::swap(&mut g.render, &mut g.build);
        (g.attr, g.tex_param, g.pltt_base) = saved;
    }

    fn swap_begin(&mut self) {
        let g = &mut self.gx;
        g.swap_skip = false;
        if g.swaps.is_multiple_of(30) {
            if let Some(path) = std::env::var_os("SUNPETAL_MODEL_SWAP") {
                let mt = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
                if mt.is_some() && mt != g.swap_mtime {
                    g.swap_mtime = mt;
                    if let Some(n) = ModelSwap::from_env() {
                        eprintln!("swap: reloaded, {} vertices", n.verts.len());
                        g.swap = Some(n);
                    }
                }
            }
        }
        let g = &mut self.gx;
        g.swap_close();
        let hit = self.swap_matches();
        let g = &mut self.gx;
        if g.swap.is_none() || hit == 0 {
            return;
        }
        // the batch is built as the game sends it (the counters it reads stay the same); its
        // polygons are taken out at the start of rendering, and the file's model goes in
        g.swap_open = Some(g.build.polys.len());
        if hit == 2 {
            return;
        }
        g.update_clip();
        let (m, attr, tex, pal) = (g.mtx_clip, g.attr_pending, g.tex_param, g.pltt_base);
        if let Some(sw) = &mut g.swap {
            // the part of the model with most polygons, by the clip matrix, is what the swap is drawn through
            let i = match sw.at.iter().position(|c| c.0 == m) {
                Some(i) => i,
                None => {
                    sw.at.push((m, attr, tex, pal, 0));
                    sw.at.len() - 1
                }
            };
            g.swap_cur = Some(i);
        }
    }

    /// At the start of rendering: the polygons of the swapped batches out, the model in.
    fn swap_apply(&mut self, draw: bool) {
        let g = &mut self.gx;
        let hide = std::mem::take(&mut g.swap_hide_r);
        let at = g.swap_at_r.take();
        let Some(sw) = &mut g.swap else { return };
        let Some((m, attr, tex, pal)) = at else { return };
        if hide.is_empty() || !draw {
            return;
        }
        let (e, size) = (sw.e, sw.size);
        let mut i = 0;
        g.render.polys.retain(|_| {
            i += 1;
            !hide.iter().any(|&(a, b)| i > a && i - 1 < b)
        });
        let mut out = Vec::with_capacity(sw.verts.len());
        for v in &sw.verts {
            let mut q = [0f64; 3];
            for (i, qi) in q.iter_mut().enumerate() {
                *qi = v[0] * e[i] + v[1] * e[3 + i] + v[2] * e[6 + i] + e[9 + i];
            }
            let mut nv = V::default();
            for i in 0..4 {
                nv.p[i] = (q[0] * m[i] as f64 + q[1] * m[4 + i] as f64 + q[2] * m[8 + i] as f64 + m[12 + i] as f64).round() as i32;
            }
            for k in 0..3 {
                let c = ((v[5 + k] * 31.0 / 128.0).round() as i32).clamp(0, 31);
                nv.c[k] = c << 4 | if c != 0 { 0xF } else { 0 };
            }
            nv.t = [(v[3] * size * 16.0).round() as i32, (v[4] * size * 16.0).round() as i32];
            out.push(nv);
        }
        let saved = (g.attr, g.tex_param, g.pltt_base);
        // both faces: the file's model may wind either way; into the frame's list, not the one being built
        (g.attr, g.tex_param, g.pltt_base) = (attr | 0xC0, tex, pal);
        std::mem::swap(&mut g.render, &mut g.build);
        for t in out.as_chunks::<3>().0 {
            self.gx_submit(t, 3);
        }
        std::mem::swap(&mut self.gx.render, &mut self.gx.build);
        (self.gx.attr, self.gx.tex_param, self.gx.pltt_base) = saved;
    }

    fn gx_add_vertex(&mut self) {
        let g = &mut self.gx;
        if g.swap.is_some() && g.prim >= 0 {
            *g.swap_count.entry(g.tex_param).or_insert(0) += 1;
        }
        if g.prim < 0 || g.swap_skip {
            return;
        }
        if g.tex_param >> 30 == 3 {
            // texture coordinates from the vertex
            let m = g.mtx_tex;
            for i in 0..2 {
                g.tc[i] = ((g.vtx[0] as i64 * m[i] as i64 + g.vtx[1] as i64 * m[4 + i] as i64 + g.vtx[2] as i64 * m[8 + i] as i64 + ((g.raw_tc[i] as i64) << 24)) >> 24) as i16;
            }
        }
        #[cfg(feature = "debug-tools")]
        {
            let (frame, v, tex, pos) = (g.swaps, g.vtx, g.tex_param, g.mtx_pos);
            if let Some(t) = &mut g.trace {
                t.vertex(frame, v, &pos, tex);
            }
        }
        g.update_clip();
        let m = g.mtx_clip;
        let mut nv = V::default();
        for i in 0..4 {
            nv.p[i] = ((g.vtx[0] as i64 * m[i] as i64 + g.vtx[1] as i64 * m[4 + i] as i64 + g.vtx[2] as i64 * m[8 + i] as i64 + 0x1000 * m[12 + i] as i64) >> 12) as i32;
        }
        for i in 0..3 {
            let c = g.vcolor[i] as i32;
            nv.c[i] = c << 4 | if c != 0 { 0xF } else { 0 }; // 9 bits, as the DS keeps them
        }
        nv.t = [g.tc[0] as i32, g.tc[1] as i32];
        g.strip_count += 1;
        let strip = &mut g.strip;
        match g.prim {
            0 => {
                // triangles
                strip[g.nstrip] = nv;
                g.nstrip += 1;
                if g.nstrip == 3 {
                    let s = *strip;
                    g.nstrip = 0;
                    self.gx_submit(&s, 3);
                }
            }
            1 => {
                // quads
                strip[g.nstrip] = nv;
                g.nstrip += 1;
                if g.nstrip == 4 {
                    let s = *strip;
                    g.nstrip = 0;
                    self.gx_submit(&s, 4);
                }
            }
            2 => {
                // triangle strip: every other one turned round
                if g.nstrip < 2 {
                    strip[g.nstrip] = nv;
                    g.nstrip += 1;
                    return;
                }
                strip[2] = nv;
                let odd = g.strip_count & 1 != 0;
                let t = if odd { [strip[0], strip[1], strip[2]] } else { [strip[1], strip[0], strip[2]] };
                strip[0] = strip[1];
                strip[1] = strip[2];
                self.gx_submit(&t, 3);
            }
            3 => {
                // quad strip: 0 1 3 2, then on in pairs
                if g.nstrip < 3 {
                    strip[g.nstrip] = nv;
                    g.nstrip += 1;
                    return;
                }
                strip[3] = nv;
                let q = [strip[0], strip[1], strip[3], strip[2]];
                strip[0] = strip[2];
                strip[1] = strip[3];
                g.nstrip = 2;
                self.gx_submit(&q, 4);
            }
            _ => {}
        }
    }

    // ---- the tests ---------------------------------------------------------------------------
    fn gx_box_test(&mut self, p: &[u32]) {
        let (x, y, z) = (p[0] as i16 as i32, (p[0] >> 16) as i16 as i32, p[1] as i16 as i32);
        let (w, h, d) = ((p[1] >> 16) as i16 as i32, p[2] as i16 as i32, (p[2] >> 16) as i16 as i32);
        let g = &mut self.gx;
        g.update_clip();
        let m = g.mtx_clip;
        let mut c = [V::default(); 8];
        for (i, ci) in c.iter_mut().enumerate() {
            let px = x + if i & 1 != 0 { w } else { 0 };
            let py = y + if i & 2 != 0 { h } else { 0 };
            let pz = z + if i & 4 != 0 { d } else { 0 };
            for k in 0..4 {
                ci.p[k] = ((px as i64 * m[k] as i64 + py as i64 * m[4 + k] as i64 + pz as i64 * m[8 + k] as i64 + 0x1000 * m[12 + k] as i64) >> 12) as i32;
            }
        }
        const FACES: [[usize; 4]; 6] = [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]];
        let mut inside = false;
        for f in FACES.iter() {
            if inside {
                break;
            }
            let mut v = [V::default(); 10];
            for k in 0..4 {
                v[k] = c[f[k]];
            }
            let mut n = clip_axis(&mut v, 4, 2);
            if n != 0 {
                n = clip_axis(&mut v, n, 0);
            }
            if n != 0 {
                n = clip_axis(&mut v, n, 1);
            }
            inside = n > 0;
        }
        g.stat = (g.stat & !2) | if inside { 2 } else { 0 };
    }

    // ---- the commands ------------------------------------------------------------------------
    fn gx_exec(&mut self, cmd: u32, p: &[u32]) {
        match cmd {
            0x00 => {}
            0x10 => self.gx.mtx_mode = p[0] & 3,
            0x11 => {
                // MTX_PUSH
                let g = &mut self.gx;
                if g.mtx_mode == 0 {
                    if g.sp_proj != 0 {
                        g.stat |= 0x8000;
                    }
                    g.stk_proj = g.mtx_proj;
                    g.sp_proj = 1;
                } else if g.mtx_mode == 3 {
                    if g.sp_tex != 0 {
                        g.stat |= 0x8000;
                    }
                    g.stk_tex = g.mtx_tex;
                    g.sp_tex = 1;
                } else {
                    if g.sp_pos > 30 {
                        g.stat |= 0x8000;
                    }
                    let i = (g.sp_pos & 31) as usize;
                    g.stk_pos[i] = g.mtx_pos;
                    g.stk_vec[i] = g.mtx_vec;
                    g.sp_pos = (g.sp_pos + 1) & 0x3F;
                }
            }
            0x12 => {
                // MTX_POP
                let g = &mut self.gx;
                if g.mtx_mode == 0 {
                    if g.sp_proj == 0 {
                        g.stat |= 0x8000;
                    }
                    g.sp_proj = 0;
                    g.mtx_proj = g.stk_proj;
                    g.clip_dirty = true;
                } else if g.mtx_mode == 3 {
                    if g.sp_tex == 0 {
                        g.stat |= 0x8000;
                    }
                    g.sp_tex = 0;
                    g.mtx_tex = g.stk_tex;
                } else {
                    let off = ((p[0] << 26) as i32) >> 26;
                    g.sp_pos = (g.sp_pos as i32 - off) as u32 & 0x3F;
                    if g.sp_pos > 30 {
                        g.stat |= 0x8000;
                    }
                    let i = (g.sp_pos & 31) as usize;
                    g.mtx_pos = g.stk_pos[i];
                    g.mtx_vec = g.stk_vec[i];
                    g.clip_dirty = true;
                }
            }
            0x13 => {
                // MTX_STORE
                let g = &mut self.gx;
                if g.mtx_mode == 0 {
                    g.stk_proj = g.mtx_proj;
                } else if g.mtx_mode == 3 {
                    g.stk_tex = g.mtx_tex;
                } else {
                    let a = (p[0] & 31) as usize;
                    if a == 31 {
                        g.stat |= 0x8000;
                    }
                    g.stk_pos[a] = g.mtx_pos;
                    g.stk_vec[a] = g.mtx_vec;
                }
            }
            0x14 => {
                // MTX_RESTORE
                let g = &mut self.gx;
                if g.mtx_mode == 0 {
                    g.mtx_proj = g.stk_proj;
                    g.clip_dirty = true;
                } else if g.mtx_mode == 3 {
                    g.mtx_tex = g.stk_tex;
                } else {
                    let a = (p[0] & 31) as usize;
                    if a == 31 {
                        g.stat |= 0x8000;
                    }
                    g.mtx_pos = g.stk_pos[a];
                    g.mtx_vec = g.stk_vec[a];
                    g.last_restore = a as u8;
                    g.clip_dirty = true;
                }
            }
            0x15 => self.gx.on_current(true, |m| *m = IDENTITY),
            0x16 => {
                let q: Vec<i32> = p[..16].iter().map(|x| *x as i32).collect();
                self.gx.on_current(true, |m| m.copy_from_slice(&q));
            }
            0x17 => {
                let q: Vec<i32> = p[..12].iter().map(|x| *x as i32).collect();
                self.gx.on_current(true, |m| {
                    for r in 0..4 {
                        for c in 0..3 {
                            m[r * 4 + c] = q[r * 3 + c];
                        }
                        m[r * 4 + 3] = if r == 3 { 0x1000 } else { 0 };
                    }
                });
            }
            0x18 => {
                let mut n: Mtx = [0; 16];
                for i in 0..16 {
                    n[i] = p[i] as i32;
                }
                self.gx.on_current(true, |m| mult44(m, &n));
            }
            0x19 => {
                let q: Vec<i32> = p[..12].iter().map(|x| *x as i32).collect();
                self.gx.on_current(true, |m| mult43(m, &q));
            }
            0x1A => {
                let q: Vec<i32> = p[..9].iter().map(|x| *x as i32).collect();
                self.gx.on_current(true, |m| mult33(m, &q));
            }
            0x1B => {
                let q: Vec<i32> = p[..3].iter().map(|x| *x as i32).collect();
                self.gx.on_current(false, |m| scale(m, &q));
            }
            0x1C => {
                let q: Vec<i32> = p[..3].iter().map(|x| *x as i32).collect();
                self.gx.on_current(true, |m| translate(m, &q));
            }
            0x20 => {
                let g = &mut self.gx;
                g.vcolor = [(p[0] & 31) as u8, ((p[0] >> 5) & 31) as u8, ((p[0] >> 10) & 31) as u8];
            }
            0x21 => {
                // NORMAL
                let g = &mut self.gx;
                for i in 0..3 {
                    g.normal[i] = (((p[0] >> (10 * i) << 22) as i32) >> 22) as i16;
                }
                if g.tex_param >> 30 == 2 {
                    let m = g.mtx_tex;
                    for i in 0..2 {
                        g.tc[i] = ((((g.normal[0] as i64) << 3) * m[i] as i64
                            + ((g.normal[1] as i64) << 3) * m[4 + i] as i64
                            + ((g.normal[2] as i64) << 3) * m[8 + i] as i64
                            + ((g.raw_tc[i] as i64) << 24))
                            >> 24) as i16;
                    }
                }
                g.lighting();
            }
            0x22 => {
                // TEXCOORD
                let g = &mut self.gx;
                g.raw_tc = [p[0] as i16, (p[0] >> 16) as i16];
                if g.tex_param >> 30 == 1 {
                    let m = g.mtx_tex;
                    for i in 0..2 {
                        g.tc[i] = ((g.raw_tc[0] as i64 * m[i] as i64 + g.raw_tc[1] as i64 * m[4 + i] as i64 + m[8 + i] as i64 + m[12 + i] as i64) >> 12) as i16;
                    }
                } else {
                    g.tc = g.raw_tc;
                }
            }
            0x23 => {
                self.gx.vtx = [p[0] as i16, (p[0] >> 16) as i16, p[1] as i16];
                self.gx_add_vertex();
            }
            0x24 => {
                for i in 0..3 {
                    self.gx.vtx[i] = ((((p[0] >> (10 * i)) & 0x3FF) << 6) as u16) as i16;
                }
                self.gx_add_vertex();
            }
            0x25 => {
                self.gx.vtx[0] = p[0] as i16;
                self.gx.vtx[1] = (p[0] >> 16) as i16;
                self.gx_add_vertex();
            }
            0x26 => {
                self.gx.vtx[0] = p[0] as i16;
                self.gx.vtx[2] = (p[0] >> 16) as i16;
                self.gx_add_vertex();
            }
            0x27 => {
                self.gx.vtx[1] = p[0] as i16;
                self.gx.vtx[2] = (p[0] >> 16) as i16;
                self.gx_add_vertex();
            }
            0x28 => {
                for i in 0..3 {
                    let d = ((p[0] >> (10 * i) << 22) as i32) >> 22;
                    self.gx.vtx[i] = (self.gx.vtx[i] as i32 + d) as i16;
                }
                self.gx_add_vertex();
            }
            0x29 => self.gx.attr_pending = p[0],
            0x2A => self.gx.tex_param = p[0],
            0x2B => self.gx.pltt_base = p[0] & 0x1FFF,
            0x30 => {
                let g = &mut self.gx;
                g.diffuse = [(p[0] & 31) as u8, ((p[0] >> 5) & 31) as u8, ((p[0] >> 10) & 31) as u8];
                g.ambient = [((p[0] >> 16) & 31) as u8, ((p[0] >> 21) & 31) as u8, ((p[0] >> 26) & 31) as u8];
                if p[0] & 0x8000 != 0 {
                    g.vcolor = g.diffuse;
                }
            }
            0x31 => {
                let g = &mut self.gx;
                g.specular = [(p[0] & 31) as u8, ((p[0] >> 5) & 31) as u8, ((p[0] >> 10) & 31) as u8];
                g.emission = [((p[0] >> 16) & 31) as u8, ((p[0] >> 21) & 31) as u8, ((p[0] >> 26) & 31) as u8];
                g.shine_table_on = p[0] & 0x8000 != 0;
            }
            0x32 => {
                // LIGHT_VECTOR
                let g = &mut self.gx;
                let l = (p[0] >> 30) as usize;
                let mut d = [0i32; 3];
                for i in 0..3 {
                    d[i] = ((p[0] >> (10 * i) << 22) as i32) >> 22;
                }
                let m = g.mtx_vec;
                for i in 0..3 {
                    g.light_vec[l][i] = ((d[0] as i64 * m[i] as i64 + d[1] as i64 * m[4 + i] as i64 + d[2] as i64 * m[8 + i] as i64) >> 12) as i32;
                }
            }
            0x33 => {
                let g = &mut self.gx;
                let l = (p[0] >> 30) as usize;
                g.light_col[l] = [(p[0] & 31) as u8, ((p[0] >> 5) & 31) as u8, ((p[0] >> 10) & 31) as u8];
            }
            0x34 => {
                for i in 0..32 {
                    for k in 0..4 {
                        self.gx.shine_table[i * 4 + k] = (p[i] >> (8 * k)) as u8;
                    }
                }
            }
            0x40 => {
                // BEGIN_VTXS
                let g = &mut self.gx;
                if g.build.srcs.last().map(|s| (s.0, s.2)) != Some((g.cmd_src, g.last_restore)) {
                    g.build.srcs.push((g.cmd_src, 0, g.last_restore, g.mtx_pos));
                }
                #[cfg(feature = "debug-tools")]
                {
                    let (frame, pos, tex, pal) = (g.swaps, g.mtx_pos, g.tex_param, g.pltt_base);
                    if let Some(t) = &mut g.trace {
                        t.flush(frame);
                        if frame >= t.lo && frame <= t.hi {
                            t.used.insert((tex, pal));
                            t.open = Some(((p[0] & 3) as i32, 0, [i16::MAX; 3], [i16::MIN; 3], pos, tex));
                        }
                    }
                }
                g.prim = (p[0] & 3) as i32;
                g.attr = g.attr_pending;
                g.nstrip = 0;
                g.strip_count = 0;
                self.swap_begin();
                self.ult_begin();
                #[cfg(feature = "debug-tools")]
                if self.gx.replaying {
                    let g = &mut self.gx;
                    g.update_clip();
                    let root = g.root_clip();
                    let b = SceneBatch { src: g.cmd_src, words: g.next_words.take(), poly: g.build.polys.len(), m: g.mtx_clip, root, attr: g.attr_pending };
                    g.batches.push(b);
                }
            }
            0x41 => {} // END_VTXS: nothing on the DS either
            0x50 => {
                // SWAP_BUFFERS: at the VBlank
                #[cfg(feature = "debug-tools")]
                {
                    let frame = self.gx.swaps;
                    let mut used = Vec::new();
                    if let Some(t) = &mut self.gx.trace {
                        t.flush(frame);
                        t.poll(frame);
                        used = std::mem::take(&mut t.used).into_iter().collect();
                    }
                    if !used.is_empty() {
                        let (tex_mem, pal_mem) = (self.vram_copy(super::video::VRAM_TEX, 0x80000), self.vram_copy(super::video::VRAM_TEXPAL, 0x18000));
                        let m = super::render3d::Mem { tex: &tex_mem, pal: &pal_mem };
                        used.sort();
                        if let Some(t) = &mut self.gx.trace {
                            use std::io::Write;
                            for (tex, pal) in used {
                                if (tex >> 26) & 7 == 0 {
                                    continue;
                                }
                                let key = super::texpack::file_name(&super::texpack::texture_key(&m, tex, pal));
                                let _ = writeln!(t.out, "K f={frame} tex={tex:#010x} pal={pal:#x} key={}", key.trim_end_matches(".png"));
                            }
                        }
                    }
                }
                #[cfg(feature = "debug-tools")]
                if !self.gx.replaying && crate::scene::render_mode() != crate::scene::RenderMode::Off {
                    let mut s = Box::new(Gx::bare());
                    copy_state(&self.gx, &mut s);
                    self.gx.next_start = Some(s);
                }
                self.gx.swap_pending = true;
                self.gx.swap_param = p[0];
            }
            0x60 => {
                // VIEWPORT (y counted from the bottom)
                let (x1, y1, x2, y2) = (p[0] as u8, (p[0] >> 8) as u8, (p[0] >> 16) as u8, (p[0] >> 24) as u8);
                self.gx.viewport = [x1, 191u8.wrapping_sub(y2), x2, 191u8.wrapping_sub(y1)];
            }
            0x70 => self.gx_box_test(p),
            0x71 => {
                // POS_TEST
                let g = &mut self.gx;
                g.vtx = [p[0] as i16, (p[0] >> 16) as i16, p[1] as i16];
                g.update_clip();
                let m = g.mtx_clip;
                for i in 0..4 {
                    g.pos_result[i] =
                        ((g.vtx[0] as i64 * m[i] as i64 + g.vtx[1] as i64 * m[4 + i] as i64 + g.vtx[2] as i64 * m[8 + i] as i64 + 0x1000 * m[12 + i] as i64) >> 12) as i32;
                }
            }
            0x72 => {
                // VEC_TEST
                let g = &mut self.gx;
                let mut n = [0i32; 3];
                for i in 0..3 {
                    n[i] = ((p[0] >> (10 * i) << 22) as i32) >> 22;
                }
                let m = g.mtx_vec;
                for i in 0..3 {
                    let r = ((n[0] as i64 * m[i] as i64 + n[1] as i64 * m[4 + i] as i64 + n[2] as i64 * m[8 + i] as i64) >> 9) as i32;
                    g.vec_result[i] = (if r & 0x1000 != 0 { r | 0xF000 } else { r & 0x0FFF }) as i16;
                }
            }
            _ => self.once("gx cmd", cmd, || format!("3D: command {:02X} not known", cmd)),
        }
    }

    /// A whole command: now, or behind a swap.
    /// The scene frame's state at a display list's first word (Э4.2.2).
    #[cfg(feature = "debug-tools")]
    fn batch_state(&self) -> crate::scene::BatchState {
        let g = &self.gx;
        crate::scene::BatchState {
            mtx_mode: g.mtx_mode,
            proj: g.mtx_proj,
            pos: g.mtx_pos,
            vec: g.mtx_vec,
            tex: g.mtx_tex,
            stk_pos: g.stk_pos.to_vec(),
            stk_vec: g.stk_vec.to_vec(),
            sp_pos: g.sp_pos,
            attr: g.attr_pending,
            tex_param: g.tex_param,
            pltt_base: g.pltt_base,
            material: [g.diffuse, g.ambient, g.specular, g.emission],
            color: g.vcolor,
            light_vec: g.light_vec,
            light_col: g.light_col,
            shine_table_on: g.shine_table_on,
            vtx: g.vtx,
            normal: g.normal,
            raw_tc: g.raw_tc,
            tc: g.tc,
        }
    }

    /// Э4.2.4 (`SUNPETAL_SCENE_RENDER`): the frame built so far, built again from its stream — the engine's state as
    /// the frame began, then the pieces in order (a list's words, the code's commands as they are) — in a blank
    /// engine. `1`: the frame's lists are the rebuilt ones; `check`: only compared, the differences counted.
    #[cfg(feature = "debug-tools")]
    fn scene_render(&mut self) {
        use crate::scene::{Piece, RenderMode};
        let mode = crate::scene::render_mode();
        if mode == RenderMode::Off {
            return;
        }
        let Some(start) = self.gx.frame_start.take() else { return };
        let segs = std::mem::take(&mut self.gx.build.segs);
        let mut g = Gx::bare();
        copy_state(&start, &mut g);
        g.replaying = true;
        let running = std::mem::replace(&mut self.gx, g);
        for p in &segs {
            match p {
                Piece::Raw { cmds, begins, .. } => {
                    let mut k = 0;
                    for (c, ps) in cmds {
                        if *c == 0x50 {
                            continue; // the swap: the frame's end, not part of it
                        }
                        if *c == 0x40 {
                            self.gx.next_words = begins.get(k).cloned();
                            k += 1;
                        }
                        let mut a = [0u32; 32];
                        a[..ps.len()].copy_from_slice(ps);
                        self.gx.cmd_src = 0;
                        self.gx_exec(*c as u32, &a);
                    }
                }
                Piece::List { start, data, .. } => {
                    self.gx.next_words = None;
                    for (i, &w) in data.iter().enumerate() {
                        self.gx.dl_src = start + 4 * i as u32;
                        self.gx_fifo_word(w);
                    }
                    self.gx.dl_src = 0;
                }
            }
        }
        let built = std::mem::take(&mut self.gx.build);
        let batches = std::mem::take(&mut self.gx.batches);
        self.gx = running;
        let g = &mut self.gx;
        g.build.segs = segs;
        g.scene_seen += 1;
        if built.polys != g.build.polys || built.verts != g.build.verts || built.nverts_ds != g.build.nverts_ds {
            g.scene_differ += 1;
            if g.scene_differ <= 10 {
                eprintln!(
                    "scene render: frame {} differs: polygons {} (stream {}), vertices {} (stream {})",
                    g.swaps,
                    built.polys.len(),
                    g.build.polys.len(),
                    built.verts.len(),
                    g.build.verts.len()
                );
            }
        }
        if g.scene_seen.is_multiple_of(5000) {
            eprintln!("scene render: {} frames, {} differ", g.scene_seen, g.scene_differ);
        }
        if mode == RenderMode::On {
            (g.build.verts, g.build.polys, g.build.nverts_ds) = (built.verts, built.polys, built.nverts_ds);
            self.scene_ult(&batches);
        }
    }

    /// Э4.2.5: the replaced models' batches of the rebuilt frame, told by the scene's pieces — a list from a file by
    /// its address, a short list the code copied by its words — and not as the stream goes (`ult_begin`): the
    /// polygons to take out and the matrices the replacements are drawn through (`ult_swap`, `ult_apply`).
    #[cfg(feature = "debug-tools")]
    fn scene_ult(&mut self, batches: &[SceneBatch]) {
        if self.gx.ult.is_empty() {
            return;
        }
        let (now, total) = (self.gx.swaps, self.gx.build.polys.len());
        let mut files = std::mem::take(&mut self.gx.files);
        for (i, b) in batches.iter().enumerate() {
            let end = batches.get(i + 1).map_or(total, |n| n.poly);
            let hit = match (&b.words, b.src) {
                (_, src) if src != 0 => self.model_of(&mut files, src, now),
                (Some(w), _) if end > b.poly => self.model_by_words(&mut files, w, now),
                _ => None,
            };
            let Some((u, mesh, (bmd_base, bmd_size))) = hit.and_then(|(fi, mesh)| {
                let bmd = (files.list[fi].base, files.list[fi].size);
                self.gx.ult_of(&mut files, fi).map(|u| (u, mesh, bmd))
            }) else {
                continue;
            };
            let (is_char, is_item) = (self.gx.ult[u].is_char, self.gx.ult[u].is_item);
            let anim = if is_char { self.resolve_char_anim(bmd_base, bmd_size) } else { None };
            let equip = if is_item { self.resolve_item_attach(bmd_base, bmd_size) } else { None };
            let g = &mut self.gx;
            if g.ult[u].only_mesh && g.ult[u].anchor != Some(mesh) {
                continue;
            }
            let (m, key_mesh) = if is_char {
                (b.root, 0)
            } else if is_item {
                (b.m, 0)
            } else {
                (b.m, mesh)
            };
            let k = g.ult_seen_at(u, key_mesh, m, b.attr, anim, equip);
            if end > b.poly {
                g.ult_hide.push((b.poly, end));
                g.ult_seen[k].polys += end - b.poly;
            }
        }
        self.gx.files = files;
    }

    /// Э4.2.3: the polygons `words` give alone, sent to a blank 3D engine set to `s` (the rest of the engine's
    /// setup — view, registers, shine table — is the running one's). Each as `poly_key` gives it.
    #[cfg(feature = "debug-tools")]
    fn replay_list(&mut self, words: &[u32], s: &crate::scene::BatchState) -> Vec<String> {
        let mut g = Gx::bare();
        g.wide = self.gx.wide;
        g.viewport = self.gx.viewport;
        g.regs = self.gx.regs.clone();
        g.shine_table = self.gx.shine_table;
        g.mtx_mode = s.mtx_mode;
        (g.mtx_proj, g.mtx_pos, g.mtx_vec, g.mtx_tex) = (s.proj, s.pos, s.vec, s.tex);
        g.stk_pos.copy_from_slice(&s.stk_pos);
        g.stk_vec.copy_from_slice(&s.stk_vec);
        g.sp_pos = s.sp_pos;
        (g.attr_pending, g.tex_param, g.pltt_base) = (s.attr, s.tex_param, s.pltt_base);
        [g.diffuse, g.ambient, g.specular, g.emission] = s.material;
        g.vcolor = s.color;
        (g.light_vec, g.light_col, g.shine_table_on) = (s.light_vec, s.light_col, s.shine_table_on);
        (g.vtx, g.normal, g.raw_tc, g.tc) = (s.vtx, s.normal, s.raw_tc, s.tc);
        let running = std::mem::replace(&mut self.gx, g);
        for &w in words {
            self.gx_fifo_word(w);
        }
        let out = (0..self.gx.build.polys.len()).map(|i| poly_key(&self.gx.build, i)).collect();
        self.gx = running;
        out
    }

    /// Э4.2.3: every list of the rendered frame's stream replayed alone, against the polygons it gave in the stream.
    #[cfg(feature = "debug-tools")]
    pub(crate) fn replay_frame(&mut self) -> crate::scene::Replay {
        use crate::scene::Piece;
        let segs = self.gx.render.segs.clone();
        let total = self.gx.render.polys.len();
        let ends: Vec<usize> = segs.iter().skip(1).map(|p| p.polys() as usize).chain([total]).collect();
        let mut r = crate::scene::Replay { polys: total, ..Default::default() };
        for (p, end) in segs.iter().zip(ends) {
            let Piece::List { start, words, state, polys, .. } = p else { continue };
            let want: Vec<String> = (*polys as usize..end.min(total)).map(|i| poly_key(&self.gx.render, i)).collect();
            let list: Vec<u32> = (0..*words).map(|i| self.rd(9, start + 4 * i, 4)).collect();
            let got = self.replay_list(&list, state);
            r.lists += 1;
            r.list_polys += want.len();
            if got == want {
                r.same += 1;
                r.same_polys += want.len();
            } else {
                let at = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
                r.differ.push((*start, want.len(), got.len(), at));
            }
        }
        r
    }

    fn gx_command(&mut self, cmd: u32, p: &[u32]) {
        #[cfg(feature = "debug-tools")]
        if self.gx.dl_src == 0 && !self.gx.replaying && crate::scene::capturing() {
            let n = if cmd < 0x80 { PARAMS[cmd as usize] as usize } else { 0 };
            let polys = if self.gx.swap_pending { 0 } else { self.gx.build.polys.len() as u32 };
            let segs = self.gx.segs_mut();
            if !matches!(segs.last(), Some(crate::scene::Piece::Raw { .. })) {
                segs.push(crate::scene::Piece::Raw { cmds: Vec::new(), polys, begins: Vec::new() });
            }
            let at = segs.len() - 1;
            if let Some(crate::scene::Piece::Raw { cmds, begins, .. }) = segs.last_mut() {
                cmds.push((cmd as u8, p[..n].to_vec()));
                if cmd == 0x40 {
                    begins.push(Vec::new());
                    let b = begins.len() - 1;
                    self.gx.cap_begin = Some((self.gx.swap_pending, at, b));
                }
            }
        } else if cmd == 0x40 {
            self.gx.cap_begin = None;
        }
        if self.gx.swap_pending {
            let n = if cmd < 0x80 { PARAMS[cmd as usize] as usize } else { 0 };
            self.gx.queue.push_back(Queued { cmd, p: p[..n].to_vec(), src: self.gx.dl_src });
            return;
        }
        self.gx.cmd_src = self.gx.dl_src;
        self.gx_exec(cmd, p);
    }

    fn gx_fifo_word(&mut self, v: u32) {
        #[cfg(feature = "debug-tools")]
        if let Some((pend, at, b)) = self.gx.cap_begin {
            let segs = if pend { &mut self.gx.pend_segs } else { &mut self.gx.build.segs };
            if let Some(crate::scene::Piece::Raw { begins, .. }) = segs.get_mut(at) {
                if begins[b].len() < 6 {
                    begins[b].push(v);
                }
            }
        }
        #[cfg(feature = "debug-tools")]
        if self.gx.dl_src != 0 && !self.gx.replaying && crate::scene::capturing() {
            let src = self.gx.dl_src;
            match self.gx.segs_mut().last_mut() {
                Some(crate::scene::Piece::List { start, words, data, .. }) if *start + 4 * *words == src => {
                    *words += 1;
                    data.push(v);
                }
                _ => {
                    let state = Box::new(self.batch_state());
                    let polys = if self.gx.swap_pending { 0 } else { self.gx.build.polys.len() as u32 };
                    self.gx.segs_mut().push(crate::scene::Piece::List { start: src, words: 1, model: None, state, polys, data: vec![v] });
                }
            }
        }
        if let Some(p) = &mut self.gx.ult_pend {
            if p.words.len() < 6 {
                p.words.push(v);
            }
        }
        if self.gx.cur >= 0 {
            // a parameter of the command being gathered
            let g = &mut self.gx;
            g.params[g.got] = v;
            g.got += 1;
            if g.got < g.need {
                return;
            }
            let (cmd, params) = (g.cur as u32, g.params);
            g.cur = -1;
            self.gx_command(cmd, &params);
        } else {
            self.gx.cmds = v;
            self.gx.ncmds = 4;
        }
        // the packed commands that need no parameters run now; the next one with parameters waits
        while self.gx.ncmds > 0 {
            let c = self.gx.cmds & 0xFF;
            self.gx.cmds >>= 8;
            self.gx.ncmds -= 1;
            if !known(c) {
                self.once("gx cmd", c, || format!("3D: packed command {:02X} not known", c));
            }
            let need = if c < 0x80 { PARAMS[c as usize] as usize } else { 0 };
            if need == 0 {
                if c != 0 {
                    let params = self.gx.params;
                    self.gx_command(c, &params);
                }
                if self.gx.cmds == 0 {
                    self.gx.ncmds = 0; // only NOPs left in the word
                }
                continue;
            }
            self.gx.cur = c as i32;
            self.gx.need = need;
            self.gx.got = 0;
            return;
        }
    }

    fn gx_port_write(&mut self, cmd: u32, v: u32) {
        let need = PARAMS[cmd as usize & 0x7F] as usize;
        let c = cmd as usize & 0x7F;
        if need == 0 {
            let p = self.gx.port_params[c];
            return self.gx_command(cmd, &p);
        }
        let g = &mut self.gx;
        g.port_params[c][g.port_got[c]] = v;
        g.port_got[c] += 1;
        if g.port_got[c] < need {
            return;
        }
        g.port_got[c] = 0;
        let p = g.port_params[c];
        self.gx_command(cmd, &p);
    }

    // ---- the registers -----------------------------------------------------------------------
    fn gxstat(&self) -> u32 {
        let g = &self.gx;
        let mut v = g.stat & 0xC000_8002;
        v |= (g.sp_pos & 31) << 8 | (g.sp_proj & 1) << 13;
        let n = g.queue.len().min(256) as u32;
        v |= n << 16;
        if n < 128 {
            v |= 1 << 25;
        }
        if n == 0 {
            v |= 1 << 26;
        }
        if g.swap_pending {
            v |= 1 << 27;
        }
        v
    }

    fn gx_fifo_irq(&mut self) {
        let (m, n) = (self.gx.stat >> 30, self.gx.queue.len());
        if (m == 1 && n < 128) || (m == 2 && n == 0) {
            self.irq_raise(9, 21);
        }
    }

    pub(super) fn gx_write(&mut self, a: u32, v: u32, size: usize) {
        let off = a - 0x0400_0320;
        if (0x0400_0400..0x0400_0440).contains(&a) {
            if size != 4 {
                self.once("gx", 2, || format!("3D: a {}-byte write to GXFIFO", size));
            }
            return self.gx_fifo_word(v);
        }
        if (0x0400_0440..0x0400_0600).contains(&a) {
            if size != 4 {
                self.once("gx", 3, || format!("3D: a {}-byte write to a command port", size));
            }
            return self.gx_port_write((a - 0x0400_0400) >> 2, v);
        }
        if a == 0x0400_0600 || a == 0x0400_0602 {
            // GXSTAT: the FIFO interrupt's mode, the error bit acknowledged
            let w = if a == 0x0400_0602 && size == 2 { v << 16 } else { v };
            if size == 4 || a == 0x0400_0602 {
                self.gx.stat = (self.gx.stat & !0xC000_0000) | (w & 0xC000_0000);
            }
            if (size == 4 || a == 0x0400_0600) && w & 0x8000 != 0 {
                self.gx.stat &= !0x8000;
                self.gx.sp_proj = 0;
                self.gx.sp_tex = 0;
            }
            return self.gx_fifo_irq();
        }
        let o = off as usize;
        if o + size <= self.gx.regs.len() {
            for i in 0..size {
                self.gx.regs[o + i] = (v >> (8 * i)) as u8;
            }
        }
    }

    pub(super) fn gx_read(&mut self, a: u32, _size: usize) -> u32 {
        let off = a & !3;
        let g = &mut self.gx;
        if off == 0x0400_0600 {
            return self.gxstat();
        }
        if off == 0x0400_0604 {
            return g.build.polys.len() as u32 | g.build.nverts_ds << 16;
        }
        if (0x0400_0620..0x0400_0630).contains(&off) {
            return g.pos_result[((off - 0x0400_0620) >> 2) as usize] as u32;
        }
        if (0x0400_0630..0x0400_0636).contains(&off) {
            let i = ((off - 0x0400_0630) >> 1) as usize;
            return g.vec_result[i] as u16 as u32 | if i < 2 { (g.vec_result[i + 1] as u16 as u32) << 16 } else { 0 };
        }
        if (0x0400_0640..0x0400_0680).contains(&off) {
            #[cfg(feature = "debug-tools")]
            super::debug::note_clip_read();
            g.update_clip();
            return g.mtx_clip[((off - 0x0400_0640) >> 2) as usize] as u32;
        }
        if (0x0400_0680..0x0400_06A4).contains(&off) {
            let i = ((off - 0x0400_0680) >> 2) as usize;
            return g.mtx_vec[(i / 3) * 4 + i % 3] as u32;
        }
        let o = (off - 0x0400_0320) as usize;
        if o + 4 <= g.regs.len() {
            return u32::from_le_bytes([g.regs[o], g.regs[o + 1], g.regs[o + 2], g.regs[o + 3]]);
        }
        0
    }

    // ---- the swap, and the rendering engine's job ----------------------------------------------
    /// At the VBlank: a SWAP_BUFFERS waiting sends the lists to the rendering engine and the
    /// queue behind it runs.
    pub(super) fn gx_vblank(&mut self) {
        // the room events count VBlanks, not swaps: the game swaps at its own pace (K-237)
        // the PS2 room by the DS map and the zones a DS scene switches go with or without the swapped models
        #[cfg(feature = "debug-tools")]
        crate::nativewalk::auto_tick();
        #[cfg(feature = "debug-tools")]
        let ult = &self.gx.ult;
        #[cfg(feature = "debug-tools")]
        if !ult.is_empty() {
            crate::nativeroom::frame(|model| ult.iter().find(|u| u.model == model).map(|u| u.bones.as_slice()));
        }
        if !self.gx.swap_pending {
            return;
        }
        let g = &mut self.gx;
        g.swap_pending = false;
        #[cfg(feature = "debug-tools")]
        self.scene_render();
        // the swapped batches of the frame that goes to the rendering engine
        self.ult_swap();
        let g = &mut self.gx;
        g.swap_close();
        g.swap_hide_r = std::mem::take(&mut g.swap_hide);
        g.swap_at_r = g.swap.as_mut().and_then(|sw| {
            let best = sw.at.iter().max_by_key(|c| c.4).map(|c| (c.0, c.1, c.2, c.3));
            sw.at.clear();
            best
        });
        std::mem::swap(&mut g.render, &mut g.build);
        g.build = Lists::default();
        #[cfg(feature = "debug-tools")]
        {
            g.build.segs = std::mem::take(&mut g.pend_segs);
            g.frame_start = g.next_start.take();
            g.cap_begin = None;
        }
        g.render_manual = g.swap_param & 1 != 0;
        g.render_wbuf = g.swap_param & 2 != 0;
        g.swaps += 1;
        while !self.gx.queue.is_empty() && !self.gx.swap_pending {
            let q = self.gx.queue.pop_front().unwrap();
            self.gx.cmd_src = q.src;
            self.gx_exec(q.cmd, &q.p);
        }
        self.gx_fifo_irq();
    }

    pub(super) fn gx_line(&mut self) {
        self.gx_fifo_irq();
    }

    fn gx_r16(&self, a: u32) -> u16 {
        let o = (a - 0x0400_0320) as usize;
        u16::from_le_bytes([self.gx.regs[o], self.gx.regs[o + 1]])
    }

    /// The rendering engine starts a frame: its job is taken (lists, 3D registers, texture
    /// memory) and drawn, to be shown in the next frame.
    pub(super) fn gx_render_start(&mut self) {
        let t = std::time::Instant::now();
        self.ult_apply(self.gpu.on);
        self.swap_apply(self.gpu.on);
        let t = super::note_hw(0, t);
        if !self.gpu.on {
            return; // a headless run with no picture of the next frame
        }
        let g = &self.gx;
        let mut polys: Vec<GxPoly> = g.render.polys.iter().filter(|p| !p.translucent).copied().collect();
        let nopaque = polys.len();
        polys.extend(g.render.polys.iter().filter(|p| p.translucent).copied());
        // the order of drawing: opaque polygons, then translucent ones; each sorted by y unless
        // SWAP_BUFFERS asked for the translucent ones in their own order
        polys[..nopaque].sort_by_key(|p| p.sortkey);
        if !g.render_manual {
            polys[nopaque..].sort_by_key(|p| p.sortkey);
        }
        let mut fog_table = [0u8; 32];
        fog_table.copy_from_slice(&g.regs[0x360 - 0x320..0x380 - 0x320]);
        let mut toon = [0u16; 32];
        for (i, t) in toon.iter_mut().enumerate() {
            *t = self.gx_r16(0x0400_0380 + 2 * i as u32);
        }
        let mut edge = [0u16; 8];
        for (i, e) in edge.iter_mut().enumerate() {
            *e = self.gx_r16(0x0400_0330 + 2 * i as u32);
        }
        let t = super::note_hw(3, t);
        let (tex_mem, texpal_mem) = (self.vram_copy(super::video::VRAM_TEX, 0x80000), self.vram_copy(super::video::VRAM_TEXPAL, 0x18000));
        let t = super::note_hw(1, t);
        let texture_on = self.io_reg16(9, 0x0400_0060) & 1 != 0;
        let keys = self.texture_keys(&polys, &super::render3d::Mem { tex: &tex_mem, pal: &texpal_mem }, texture_on);
        let t = super::note_hw(2, t);
        let g = &self.gx;
        let reg32 = |o: usize| u32::from_le_bytes([g.regs[o], g.regs[o + 1], g.regs[o + 2], g.regs[o + 3]]);
        let ult_light = if g.ult_light_mode != 0 {
            let lv = g.light_vec[0];
            let lc = g.light_col[0];
            let (lvx, lvy, lvz) = (-(lv[0] as f32), -(lv[1] as f32), -(lv[2] as f32));
            let len = (lvx * lvx + lvy * lvy + lvz * lvz).sqrt();
            if len > 1e-4 && (lc[0] != 0 || lc[1] != 0 || lc[2] != 0) {
                super::render3d::UltLight {
                    mode: g.ult_light_mode,
                    dir: [lvx / len, lvy / len, lvz / len],
                    col: [lc[0] as f32 / 31.0, lc[1] as f32 / 31.0, lc[2] as f32 / 31.0],
                    ambient: [(g.ambient[0] as f32 / 31.0).max(0.35), (g.ambient[1] as f32 / 31.0).max(0.35), (g.ambient[2] as f32 / 31.0).max(0.35)],
                }
            } else {
                let dl = (0.35f32 * 0.35 + 0.70 * 0.70 + 0.62 * 0.62).sqrt();
                super::render3d::UltLight { mode: g.ult_light_mode, dir: [0.35 / dl, 0.70 / dl, 0.62 / dl], col: [0.65, 0.65, 0.65], ambient: [0.55, 0.55, 0.55] }
            }
        } else {
            super::render3d::UltLight::default()
        };
        let job = Job {
            verts: g.render.verts.clone(),
            polys,
            wbuffer: g.render_wbuf,
            disp3dcnt: self.io_reg16(9, 0x0400_0060),
            width: 256 + 2 * g.wide,
            clear_color: reg32(0x350 - 0x320),
            clear_depth: self.gx_r16(0x0400_0354) & 0x7FFF,
            clrimage_offset: self.gx_r16(0x0400_0356),
            alpha_ref: g.regs[0x340 - 0x320] & 31,
            extras: self.extras,
            edge,
            fog_color: reg32(0x358 - 0x320),
            fog_offset: self.gx_r16(0x0400_035C),
            fog_table,
            toon,
            tex: tex_mem,
            texpal: texpal_mem,
            keys,
            pack: self.texpack.pack.clone(),
            ult_light,
        };
        if std::env::var_os("SUNPETAL_3D_DEBUG").is_some() {
            eprintln!("3D frame: {} polys, wbuf {}, disp3dcnt {:04X}, clear {:08X}", job.polys.len(), job.wbuffer, job.disp3dcnt, job.clear_color);
            for p in job.polys.iter().take(std::env::var("SUNPETAL_3D_DEBUG").ok().and_then(|v| v.parse().ok()).unwrap_or(6)) {
                eprintln!("  poly attr {:08X} tex {:08X} n {}", p.attr, p.tex, p.n);
                for v in &job.verts[p.first as usize..(p.first + p.n) as usize] {
                    eprintln!("    clip {} {} {} {}  scr {:.1} {:.1}  rgb {:.1} {:.1} {:.1}  st {:.1} {:.1}", v.x, v.y, v.z, v.w, v.sx, v.sy, v.r, v.g, v.b, v.s, v.t);
                }
            }
        }
        let t = super::note_hw(3, t);
        self.settle_3d();
        let t = super::note_hw(4, t);
        let scale = self.scale;
        let mut drawing = None;
        let mut early = None;
        match self.renderer {
            #[cfg(feature = "gpu")]
            super::Renderer::Gpu if !job.polys.is_empty() => match super::render3d_gpu::begin(&job, scale) {
                Ok(d) => drawing = Some(d),
                Err(e) => self.gpu_failed(&e),
            },
            _ => {}
        }
        if drawing.is_none() {
            early = Some(super::render3d::render(&job, scale));
        }
        self.pending3d = Some(Pending3d { job, scale, vblank: self.vblanks, drawing, early });
        super::note_hw(5, t);
    }

    /// The GPU's failure told once per distinct message; the software engine takes over.
    #[cfg(feature = "gpu")]
    fn gpu_failed(&mut self, e: &str) {
        let mut h = 0u32;
        for b in e.bytes() {
            h = h.wrapping_mul(31).wrapping_add(b as u32);
        }
        self.once("3d-gpu", h, || format!("GPU renderer failed: {e}; the software one takes over"));
    }

    /// Finishes the frame the rendering engine started (`gx_render_start`): the GPU's picture is waited
    /// for and read, a failed one is drawn again by the software engine. `run_frame` calls it before it
    /// returns, so outside the emulation `frame3d` is always the last frame's (этап 9.2).
    /// A GPU drawing is in flight (not yet read).
    pub(super) fn pending_in_flight(&self) -> bool {
        self.pending3d.as_ref().is_some_and(|p| p.drawing.is_some())
    }

    pub(super) fn settle_3d(&mut self) {
        let Some(p) = self.pending3d.take() else { return };
        let Pending3d { job, scale, vblank, drawing, early } = p;
        let mut result = early;
        #[cfg(feature = "gpu")]
        if let Some(d) = drawing {
            result = Some(match super::render3d_gpu::end(d) {
                Ok(v) => v,
                Err(e) => {
                    self.gpu_failed(&e);
                    super::render3d::render(&job, scale)
                }
            });
        }
        #[cfg(not(feature = "gpu"))]
        let _ = drawing;
        let (px, notes) = result.expect("a frame is either drawn or given to the GPU");
        super::jobdump::maybe_dump(&job, scale, vblank, &px, notes);
        self.frame3d_wide = (job.width - 256) / 2;
        self.frame3d_scale = scale;
        self.frame3d = std::sync::Arc::new(px);
        for (s, text) in super::render3d::NOTE.iter().enumerate() {
            if notes >> s & 1 != 0 {
                self.once("3d", s as u32, || text.to_string());
            }
        }
    }
}

/// A 3D frame the rendering engine has started and `settle_3d` has not yet finished: its job (for the
/// software engine to redraw it if the GPU fails), and either the GPU's drawing in flight or a picture
/// already made.
pub(super) struct Pending3d {
    job: super::render3d::Job,
    scale: usize,
    vblank: u64,
    #[cfg(feature = "gpu")]
    drawing: Option<super::render3d_gpu::Drawing>,
    #[cfg(not(feature = "gpu"))]
    drawing: Option<()>,
    early: Option<(Vec<u32>, u32)>,
}

/// Draws a frame with the GPU engine (`gpu`), except one with no polygons (the logos, a menu: only
/// the clear plane and the fog), which the software engine draws for next to nothing while the
/// GPU pays its fixed cost (≈ 0.7 ms: the frame's resources and the wait); the two agree word for
/// word on such frames (the parity dumps `logos_empty_*`). If the GPU fails (no device, a device error) the
/// software engine draws it instead and the failure comes back as text, for a note. The device is
/// made once and its failure is kept, so a machine with none pays only for the check each frame.
#[cfg(all(test, feature = "gpu"))]
fn gpu_or_software(job: &super::render3d::Job, scale: usize, gpu: impl FnOnce() -> Result<(Vec<u32>, u32), String>) -> ((Vec<u32>, u32), Option<String>) {
    if job.polys.is_empty() {
        return (super::render3d::render(job, scale), None);
    }
    match gpu() {
        Ok(v) => (v, None),
        Err(e) => (super::render3d::render(job, scale), Some(e)),
    }
}

#[cfg(test)]
mod ult_tests {
    #[test]
    fn see_through_materials_come_last_with_their_vertex_alpha() {
        use sunpetal_data::spm2::{Material, Model, Part, Vertex};
        let v = |a: u8| Vertex { pos: [0.0; 3], nrm: [0.0; 3], rgba: [128, 128, 128, a], uv: [0.0; 2], bone: 0 };
        let mat = |pass, blend| Material { picture: None, pass, blend, flags: 0 };
        // material 0 is see-through in pass 0, 1 is solid in pass 1, 2 has no state known (255)
        let m = Model {
            name: "t".into(),
            unit: 1.0,
            bind: Some(sunpetal_data::spm2::Bind { model: "x".into(), size: None, mesh: None, only_mesh: false, place: [1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.] }),
            bones: vec![],
            materials: vec![mat(0, 2), mat(1, 0), mat(1, 255)],
            verts: vec![v(64), v(64), v(64), v(128), v(128), v(128)],
            parts: vec![Part { material: 0, first: 0, count: 3 }, Part { material: 1, first: 3, count: 3 }, Part { material: 2, first: 3, count: 3 }],
            idx: vec![0, 1, 2, 3, 4, 5],
        };
        let u = super::Ult::new(&m, &mut 0, false, false).unwrap();
        let alphas: Vec<u32> = u.parts.iter().map(|p| p.alpha).collect();
        assert_eq!(alphas, vec![31, 31, 15], "solid and unknown first (pass order), the half-alpha one last");
    }

    #[test]
    fn root_clip_uses_world_root_and_falls_back_to_bip01_root_motion() {
        let mut g = super::Gx::bare();
        g.mtx_proj = super::IDENTITY;
        // Normal standing: world_root (stk0) and Bip01_Pelvis (stk2) share XZ
        g.stk_pos[0] = [410, 0, 0, 0, 0, 410, 0, 0, 0, 0, 410, 0, 4218, 0, -9104, 4096];
        g.stk_pos[2] = [0, 410, 0, 0, 410, 0, 0, 0, 0, 0, -410, 0, 4218, 3845, -9104, 4096];
        assert_eq!(g.root_clip(), g.stk_pos[0]);

        // Cutscene root motion: world_root at origin, Bip01_Pelvis walked to (61289, 3835, -3715) facing +Z
        g.stk_pos[0] = [410, 0, 0, 0, 0, 410, 0, 0, 0, 0, 410, 0, 0, 0, 0, 4096];
        g.stk_pos[2] = [0, 1640, 0, 0, 1640, 0, 0, 0, 0, 0, -1640, 0, 61289, 3835, -3715, 4096];
        let rc = g.root_clip();
        assert_eq!([rc[12], rc[13], rc[14]], [61289, 0, -3715], "root motion XZ comes from Bip01_Pelvis, floor Y kept");
        assert_eq!([rc[0], rc[5], rc[10]], [410, 410, 410], "basis normalized to world_root 0.1 scale facing +Z");
    }

    #[test]
    fn ult_clip_bone_matches_stepwise_transform() {
        let m: super::Mtx = [410, 12, -5, 0, -8, 420, 7, 0, 15, -3, 390, 0, 1200, -800, 3400, 4096];
        let place = [0.5, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.5, 1.0, -2.0, 3.0];
        let unit = 2.0;
        let bone = [0.0, 0.0, 1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 1.5, 8.5, -0.5];
        let q = [0.3, -0.7, 1.2];
        let p_step = super::ult_point(&place, super::ult_point(&bone, q).map(|x| x * unit));
        let want: [i32; 4] = std::array::from_fn(|i| (p_step[0] * m[i] as f64 + p_step[1] * m[4 + i] as f64 + p_step[2] * m[8 + i] as f64 + m[12 + i] as f64).round() as i32);
        let cb = super::ult_clip_bone(&m, &place, unit, &bone);
        let got: [i32; 4] = std::array::from_fn(|i| (q[0] * cb[i] + q[1] * cb[4 + i] + q[2] * cb[8 + i] + cb[12 + i]).round() as i32);
        assert_eq!(got, want);
    }

    #[test]
    fn ult_char_ps2_frame_maps_walk_and_idle() {
        // M0102 walk: 30 DS frames -> 60 PS2 frames
        assert!((super::ult_char_ps2_frame(0.0, 30, 30, 60, 0, 0) - 0.0).abs() < 1e-9);
        assert!((super::ult_char_ps2_frame(15.0, 30, 30, 60, 0, 0) - 30.0).abs() < 1e-9);
        assert!((super::ult_char_ps2_frame(30.0, 30, 30, 60, 0, 0) - 60.0).abs() < 1e-9);
        // Loop end_behavior=1 wraps smoothly past the end
        assert!((super::ult_char_ps2_frame(30.5, 30, 30, 60, 1, 0) - 1.0).abs() < 1e-9);
        // M0101 idle: 2 DS frames -> 121 PS2 frames advances smoothly at 30 fps from swaps
        assert!((super::ult_char_ps2_frame(2.0, 2, 2, 120, 1, 40) - 20.0).abs() < 1e-9);
        assert!((super::ult_char_ps2_frame(2.0, 2, 2, 120, 1, 260) - 10.0).abs() < 1e-9);
    }

    #[test]
    fn ds_bones_relative_recovers_root_space_coordinates() {
        let root_mv: super::Mtx = [410, 0, 0, 0, 0, 410, 0, 0, 0, 0, 410, 0, 4096, 0, -8192, 4096];
        let mut stk = [super::IDENTITY; 21];
        stk[0] = root_mv;
        // Pelvis at local (0, 9.0, 0) under 0.1-scale root_mv -> view offset (0, 0.9, 0) ≈ (0, 3690, 0)
        stk[2] = [0, 410, 0, 0, 410, 0, 0, 0, 0, 0, -410, 0, 4096, 3690, -8192, 4096];
        let rel = super::ds_bones_relative(&root_mv, &stk);
        assert!((rel[2][0][3] - 0.0).abs() < 1e-6);
        assert!((rel[2][1][3] - 9.0).abs() < 1e-6);
        assert!((rel[2][2][3] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn animated_bone_closure_includes_descendants() {
        let mk = |parent: Option<u16>| sunpetal_data::spm2::Bone { parent, standard: None, ds: None, rest: [0.0; 6] };
        // 0 = room, 1 = car body, 2 = wheel FL (child of 1), 3 = rim (child of 2), 4 = unrelated lamp (child of 0)
        let bones = vec![mk(None), mk(Some(0)), mk(Some(1)), mk(Some(2)), mk(Some(0))];
        assert_eq!(super::ult_animated_closure(&bones, &[1]), vec![1, 2, 3]);
        assert_eq!(super::ult_animated_closure(&bones, &[2]), vec![2, 3]);
        assert!(super::ult_animated_closure(&bones, &[]).is_empty());
    }

    #[test]
    fn ult_bones_with_poses_composes_parent_and_child_rotations() {
        let mk = |parent: Option<u16>, rest: [f32; 6]| sunpetal_data::spm2::Bone { parent, standard: None, ds: None, rest };
        // Body at origin, wheel at local (0, 0, 10)
        let bones = vec![mk(None, [0.0; 6]), mk(Some(0), [0.0, 0.0, 10.0, 0.0, 0.0, 0.0])];
        let mut poses = std::collections::HashMap::new();
        // Body translates +50 along Z; wheel rotates +pi/2 around X
        poses.insert(0u16, [0.0, 0.0, 50.0, 0.0, 0.0, 0.0]);
        poses.insert(1u16, [0.0, 0.0, 10.0, std::f32::consts::FRAC_PI_2, 0.0, 0.0]);
        let mats = super::ult_bones_with_poses(&bones, &poses);
        // Wheel origin = (0, 0, 60); point (0, 1, 0) on wheel rotates around X by +pi/2 -> (0, 0, 1) -> world (0, 0, 61)
        let pt = super::ult_point(&mats[1], [0.0, 1.0, 0.0]);
        assert!(pt[0].abs() < 1e-6);
        assert!(pt[1].abs() < 1e-6);
        assert!((pt[2] - 61.0).abs() < 1e-5);
    }

    #[test]
    fn char_anim_tracker_interpolates_60fps_without_velocity_spikes() {
        // Simulated 30 fps DS animation (ds_frame increments by 1 every 2 VBlanks): 0,0, 1,1, 2,2, ..., 10,10
        let ds_seq: Vec<f64> = (0..20).map(|v| (v / 2) as f64).collect();
        let mut tr_on = super::CharAnimTracker::default();
        let mut tr_off = super::CharAnimTracker::default();
        let f_on: Vec<f64> = ds_seq.iter().map(|&f| tr_on.step("M0102", f, 30, true, true)).collect();
        let f_off: Vec<f64> = ds_seq.iter().map(|&f| tr_off.step("M0102", f, 30, false, true)).collect();
        // After warm-up (index >= 2), 60 fps interpolated frames have zero second difference (constant velocity 0.5/VBlank),
        // whereas uninterpolated 30 fps has alternating +1 / -1 second differences every VBlank.
        let max_d2 = |xs: &[f64]| xs.windows(3).map(|w| ((w[2] - w[1]) - (w[1] - w[0])).abs()).fold(0.0f64, f64::max);
        assert!(max_d2(&f_on[2..]) < 1e-9, "60 fps interp must eliminate step spikes: {f_on:?}");
        assert!(max_d2(&f_off[2..]) > 0.9, "uninterpolated 30 fps has 1.0 frame spikes");
    }

    #[test]
    fn char_anim_tracker_blends_motion_switch_over_12_frames() {
        let mut tr = super::CharAnimTracker::default();
        let pose_a = vec![[0.0, 9.0, 0.0, 0.0, 0.0, 0.0]; 2];
        let pose_b = vec![[0.0, 9.0, 0.0, 1.2, 0.0, 0.0]; 2];
        // Playing M0101 at pose_a
        tr.step("M0101", 0.0, 2, true, true);
        let k0 = tr.blend_keys(pose_a.clone());
        assert_eq!(k0, pose_a);
        // Switch SETMOTION -> M0102 at pose_b: over 24 VBlanks (12 frames at 30 fps), max per-VBlank jump is 1.2 / 24 = 0.05 rad
        let mut prev = k0;
        let mut max_step = 0.0f64;
        for v in 0..26 {
            tr.step("M0102", (v / 2) as f64, 30, true, true);
            let cur = tr.blend_keys(pose_b.clone());
            max_step = max_step.max((cur[0][3] - prev[0][3]).abs());
            prev = cur;
        }
        assert!(max_step <= 0.055, "motion switch must blend smoothly without discontinuity, max_step={max_step}");
        assert!((prev[0][3] - 1.2).abs() < 1e-9, "blend must converge to target pose");
    }

    #[test]
    fn ds_bones_relative_and_head_overlay_track_rothead_within_2_deg() {
        let mut root_mv = super::IDENTITY;
        root_mv[0] = 410; // ~0.1 scale (world_root)
        root_mv[5] = 410;
        root_mv[10] = 410;
        root_mv[12] = 4096 * 3;
        let mut stk = [root_mv; 21];
        // DS Bip01_Head (slot 8) rotated by yaw +40 deg around Y in root space, scaled by 0.1.
        let (s, c) = 40.0f64.to_radians().sin_cos();
        let s4 = |v: f64| (v * 410.0).round() as i32;
        // Biped rest columns [0,1,0], [1,0,0], [0,0,-1] rotated by Ry(40°):
        // col0 = [0, 1, 0], col1 = [c, 0, -s], col2 = [-s, 0, -c]
        stk[8] = [s4(0.0), s4(1.0), s4(0.0), 0, s4(c), s4(0.0), s4(-s), 0, s4(-s), s4(0.0), s4(-c), 0, root_mv[12], root_mv[13] + s4(15.0), root_mv[14], 4096];
        let rel = super::ds_bones_relative(&root_mv, &stk);
        let b = |parent: Option<u16>, standard: Option<u16>, pos: [f32; 3]| sunpetal_data::spm2::Bone { parent, standard, ds: None, rest: [pos[0], pos[1], pos[2], 0.0, 0.0, 0.0] };
        let bones = [b(None, Some(0), [0.0, 9.0, 0.0]), b(Some(0), Some(1), [0.0, 2.0, 0.0]), b(Some(1), Some(2), [0.0, 4.0, 0.0])];
        let rest_k: Vec<sunpetal_data::ps2::pose::Key> = bones.iter().map(|x| x.rest.map(f64::from)).collect();
        let mut mats = sunpetal_data::ps2::pose::world_spm2(&bones, &rest_k);
        let err_before = sunpetal_data::ps2::pose::head_angle_diff_deg(&bones, &mats, &rel[8]).unwrap();
        assert!((err_before - 40.0).abs() < 0.5, "expected ~40 deg before overlay, got {err_before}");
        assert!(sunpetal_data::ps2::pose::apply_ds_head_rot(&bones, &mut mats, &rel[8]));
        let err_after = sunpetal_data::ps2::pose::head_angle_diff_deg(&bones, &mats, &rel[8]).unwrap();
        assert!(err_after < 0.1, "expected < 0.1 deg after overlay (KT <= 2 deg), got {err_after}");
    }

    #[test]
    fn equip_reanchor_shifts_ds_item_to_ps2_hand_with_constant_distance() {
        // Projection matrix (simple perspective: x' = 2x, y' = 2y, z' = z, w' = -z)
        let mut proj = [0i32; 16];
        proj[0] = 8192;
        proj[5] = 8192;
        proj[10] = 4096;
        proj[11] = -4096;
        proj[14] = -4096;

        // DS item drawn at DS hand position (1.0, 2.0, -5.0) in camera space (20.12 fixed point).
        let ds_hand = [4096.0, 8192.0, -20480.0];
        // PS2 hand is offset by (+0.15, -0.05, +0.10) DS units (+15, -5, +10 cm).
        let ps2_hand = [ds_hand[0] + 614.4, ds_hand[1] - 204.8, ds_hand[2] + 409.6];
        let delta_mv = [ps2_hand[0] - ds_hand[0], ps2_hand[1] - ds_hand[1], ps2_hand[2] - ds_hand[2]];
        let delta_clip = super::proj_delta_clip(&proj, delta_mv);

        // Build a single vertex at local offset (0.2, -0.1, 0.0) from DS hand.
        let v_ds_mv = [ds_hand[0] + 819.2, ds_hand[1] - 409.6, ds_hand[2]];
        let v_ps2_mv = [ps2_hand[0] + 819.2, ps2_hand[1] - 409.6, ps2_hand[2]];
        let clip = |mv: [f64; 3]| -> [i32; 4] {
            [0, 1, 2, 3].map(|i| ((proj[i] as f64 * mv[0] + proj[4 + i] as f64 * mv[1] + proj[8 + i] as f64 * mv[2]) / 4096.0 + proj[12 + i] as f64).round() as i32)
        };
        let c_ds = clip(v_ds_mv);
        let c_want = clip(v_ps2_mv);

        let mut verts = vec![super::GxVertex { x: c_ds[0], y: c_ds[1], z: c_ds[2], w: c_ds[3], ..Default::default() }];
        let mut poly = super::GxPoly { first: 0, n: 1, attr: 0, tex: 0, pal: 0, translucent: false, sortkey: 0, ult: 0 };
        super::shift_poly_clip(&mut verts, &mut poly, delta_clip, [0, 0, 255, 191], 0);
        assert!((verts[0].x - c_want[0]).abs() <= 1, "x mismatch: got {} want {}", verts[0].x, c_want[0]);
        assert!((verts[0].y - c_want[1]).abs() <= 1, "y mismatch: got {} want {}", verts[0].y, c_want[1]);
        assert!((verts[0].z - c_want[2]).abs() <= 1, "z mismatch: got {} want {}", verts[0].z, c_want[2]);
        assert!((verts[0].w - c_want[3]).abs() <= 1, "w mismatch: got {} want {}", verts[0].w, c_want[3]);
    }

    #[test]
    fn nearest_shadow_cm_measures_shadow_under_character_root() {
        let mut root_clip = super::IDENTITY;
        root_clip[12] = 0; // screen x = 128.0 px (vp = 0..255)
        root_clip[13] = 0;
        root_clip[15] = 4096;
        // height_px = 100.0 => 1.75 cm/px. 1.714 px offset => ~3.0 cm.
        let dx_ndc = (3.0 / 175.0 * 100.0) / 128.0; // in [-1, 1]
        let shadows = [[dx_ndc * 4096.0, 1000.0, 0.0, 4096.0], [4096.0 * 0.5, 0.0, 0.0, 4096.0]];
        let d = super::nearest_shadow_cm(&root_clip, &shadows, [0, 0, 255, 191], 100.0).unwrap();
        assert!((d - 3.0).abs() < 0.05, "expected ~3.0 cm, got {d}");
        assert!(d <= 5.0, "KT У5.13 requires shadow within +-5 cm");
        assert!(super::nearest_shadow_cm(&root_clip, &[], [0, 0, 255, 191], 100.0).is_none());
    }

    #[test]
    fn two_ds_models_on_one_ps2_scene_draw_it_once() {
        // replacements 0 and 2 are made of the same PS2 model, 1 of another
        let source = [7u64, 9, 7];
        let mut at = vec![(0usize, 'a'), (1, 'b'), (2, 'c')];
        super::ult_once(&mut at, |c| source[c.0]);
        assert_eq!(at, [(0, 'a'), (1, 'b')], "the first of each source, in the frame's order");
        let mut none: Vec<(usize, char)> = Vec::new();
        super::ult_once(&mut none, |c| source[c.0]);
        assert!(none.is_empty());
    }
}

#[cfg(all(test, feature = "gpu"))]
mod gpu_fallback_tests {
    use super::super::render3d::{self, GxPoly, GxVertex, Job};
    use super::*;

    /// A job with one (degenerate, one-vertex) polygon: not an empty frame, nothing drawn by it.
    fn one_polygon() -> Job {
        let mut job = render3d::tests::empty_job();
        job.verts.push(GxVertex { x: 0, y: 0, z: 0, w: 0x1000, sx: 0.0, sy: 0.0, ix: 0, iy: 0, r: 0.0, g: 0.0, b: 0.0, s: 0.0, t: 0.0, nx: 0.0, ny: 0.0, nz: 0.0 });
        job.polys.push(GxPoly { first: 0, n: 1, attr: 31 << 16, tex: 0, pal: 0, translucent: false, sortkey: 0, ult: 0 });
        job
    }

    #[test]
    fn a_failing_gpu_engine_leaves_the_software_picture_and_a_note() {
        let job = one_polygon();
        let want = render3d::render(&job, 1);
        let (got, failed) = gpu_or_software(&job, 1, || Err("no GPU adapter".to_string()));
        assert_eq!(failed.as_deref(), Some("no GPU adapter"));
        assert_eq!(got, want);
        let (got, failed) = gpu_or_software(&job, 1, || Ok((vec![7; 4], 0)));
        assert!(failed.is_none());
        assert_eq!(got.0, vec![7; 4], "a working engine's picture is used as it is");
    }

    #[test]
    fn a_frame_with_no_polygons_is_the_software_engines_and_never_asks_the_gpu() {
        let job = render3d::tests::empty_job();
        let want = render3d::render(&job, 1);
        let (got, failed) = gpu_or_software(&job, 1, || panic!("the GPU draws a frame with no polygons"));
        assert_eq!((got, failed), (want, None));
    }
}

impl Nds {
    /// The key of a replacement model's picture, by the PLTT_BASE its polygons carry (`ULT_PAL`).
    pub(super) fn ult_key(&self, tex: u32, pal: u32) -> Option<super::render3d::TexKey> {
        self.gx.ult.iter().flat_map(|u| &u.parts).find(|p| p.pal == pal && p.tex == tex).and_then(|p| p.key)
    }

    /// The rendered frame's stream (Э4.2.2), its lists named by the model file they come from.
    #[cfg(feature = "debug-tools")]
    pub(crate) fn frame_stream(&mut self) -> Vec<crate::scene::Piece> {
        let mut segs = self.gx.render.segs.clone();
        let starts: Vec<u32> = segs.iter().filter_map(|p| if let crate::scene::Piece::List { start, .. } = p { Some(*start) } else { None }).collect();
        let mut at = self.models_at(&starts).into_iter();
        for p in &mut segs {
            if let crate::scene::Piece::List { model, .. } = p {
                *model = at.next().flatten().map(|m| (m.model, m.mesh_name));
            }
        }
        segs
    }

    /// The frame being drawn: each run of batches' model and mesh (`None`: not out of a model file) and its polygons.
    pub(crate) fn frame_models(&mut self) -> Vec<(Option<super::modelsrc::ModelAt>, u32, u8, [i32; 16])> {
        let srcs = self.gx.render.srcs.clone();
        let at = self.models_at(&srcs.iter().map(|s| s.0).collect::<Vec<_>>());
        at.into_iter().zip(srcs).map(|(m, s)| (m, s.1, s.2, s.3)).collect()
    }

    /// Screen-space bone comparison snapshot for characters drawn in the last frame (KT У5.5).
    #[cfg(feature = "debug-tools")]
    pub(crate) fn char_bones(&self) -> Vec<CharBonesSample> {
        self.gx.last_char_bones.clone()
    }
}
