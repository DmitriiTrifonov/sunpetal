//! Free camera from `Camera` (K-233, Э5.5, `docs/NATIVE-CAMERA.md`): offsets and turn are applied to the camera
//! object's `eye`, `up`, `target` before `MTX_LookAt` (`0x02026088`) and before map visibility (`0x0202A648`), then
//! restored so the game's own camera state does not drift between ticks. With zero offsets nothing is changed.
//! `SUNPETAL_CAM_LEGACY=1` keeps the old post-`LookAt` matrix path for A/B checks; PS2 camera (`cam ps2` / `ps2room`)
//! still writes the view after `MTX_LookAt`. On with `SUNPETAL_CAM=1` or the REPL/console `cam` command.
use crate::abi::Cpu;
use crate::nativemath::V;
use crate::services::{mem_read16, mem_read32, mem_write16, mem_write32};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::Relaxed};

const LOOKAT: u32 = 0x0200_1E1C;
const BUILD_VIEW: u32 = 0x0202_6089;
const CULL: u32 = 0x0202_A649;
const VIEW: u32 = 0x0207_1108;
/// the return address of the scene camera's call (`0x020260EA`): the other `LookAt` caller is left alone
const SCENE_CALL: std::ops::Range<u32> = 0x0202_60EA..0x0202_60F4;

/// The PS2 camera (K-235.3): place (PS2 units), pitch/yaw/roll (radians), the PS2 -> DS shift, transposed turn.
#[derive(Clone, Copy)]
struct Ps2 {
    eye: [f64; 3],
    angles: [f32; 3],
    shift: [f64; 3],
    transpose: bool,
}
static PS2: std::sync::Mutex<Option<Ps2>> = std::sync::Mutex::new(None);

/// The PS2 camera of a room that follows the hero (K-235.4; `camera.md` §8, §9): the camera area the hero is in gives the
/// path, `T` comes from the hero's place, the eye is the path at `T` (a change of path is blended over 360 frames), the
/// view looks at the hero (pitch at once, the yaw as the game's: a dead zone, `CamYaw`).
struct Follow {
    /// the record's paths (None: a room of fixed points only, the hotel's stairs) and its fixed points
    cam: Option<sunpetal_data::ps2::export::Camera>,
    points: Vec<sunpetal_data::ps2::export::CamPoint>,
    areas: Vec<sunpetal_data::ps2::export::CamArea>,
    /// the camera at a fixed point (`camera.md` §11), while the area in use is of mode 0 or 1: the point and the camera's `Current`
    point: Option<usize>,
    at_point: Option<sunpetal_data::ps2::camera::PointCam>,
    /// the last view built (eye, PS2 units over ten; angles): held while the hero is in no area (the game's mode −2)
    view: Option<([f64; 3], [f32; 3])>,
    /// the area the hero is in now, the path in use and whether it is walked backwards
    area: Option<usize>,
    path: usize,
    reverse: bool,
    /// the yaw of the game's camera (its convention) and whether the path blends its turn (`bDelay`); the blend count and the eye it blends from
    yaw: Option<sunpetal_data::ps2::camera::CamYaw>,
    delay: bool,
    switch: u32,
    old_eye: [f32; 3],
    /// the eye of the last frame (export units)
    eye: [f32; 3],
    /// a path chosen by the user stays whatever the areas say
    fixed: bool,
}
static FOLLOW: std::sync::Mutex<Option<Follow>> = std::sync::Mutex::new(None);
/// The pointer to the world (its first word the hero, whose place is at +0x18, 1/4096) and the PS2 -> DS shift.
const WORLD: u32 = 0x0206_B45C + 4;
/// the room's map's shift (`areas.toml`, set by `nativewalk::room`); A46's until then
static SHIFT: std::sync::Mutex<[f64; 3]> = std::sync::Mutex::new([16.0, -18.5996, -13.0]);

/// The PS2 -> DS shift of the room's map (DS = PS2 / 10 + shift, DS world units).
pub fn shift() -> [f64; 3] {
    *SHIFT.lock().unwrap()
}

pub fn set_shift(s: [f64; 3]) {
    *SHIFT.lock().unwrap() = s;
    if let Some(p) = PS2.lock().unwrap().as_mut() {
        p.shift = s;
    }
}

/// The camera's turn about y (radians, f32 bits), what the walk is relative to (`g_cameracorrection`).
static YAW_NOW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The yaw the last PS2 view was built with (0 with the game's own camera).
pub fn yaw() -> f32 {
    f32::from_bits(YAW_NOW.load(Relaxed))
}

static ON: AtomicBool = AtomicBool::new(false);
static PS2_ON: AtomicBool = AtomicBool::new(false);
/// Whether the gamepad's right stick turns the free camera instead of moving the virtual stylus (`SUNPETAL_CAM=1` or `cam`).
static FREE_STICK: AtomicBool = AtomicBool::new(false);
static YAW: AtomicI32 = AtomicI32::new(0); // degrees * 100
static PITCH: AtomicI32 = AtomicI32::new(0);
static MOVE: [AtomicI32; 3] = [AtomicI32::new(0), AtomicI32::new(0), AtomicI32::new(0)]; // 1.19.12 units, camera axes

pub fn wanted() -> bool {
    std::env::var("SUNPETAL_CAM").is_ok_and(|v| !v.is_empty() && v != "0")
}

fn legacy() -> bool {
    std::env::var("SUNPETAL_CAM_LEGACY").is_ok_and(|v| v == "1")
}

/// Whether the right stick in the app turns the free camera (lock-free, safe on the UI thread).
pub fn free_stick_enabled() -> bool {
    FREE_STICK.load(Relaxed)
}

/// Switches right-stick free camera on (installs the hooks on the machine thread).
pub fn enable_free_stick() {
    install();
    ON.store(true, Relaxed);
    FREE_STICK.store(true, Relaxed);
}

/// Turns the free camera by `(dyaw, dpitch)` degrees from the UI thread (lock-free; requires `install` at start or via console).
pub fn nudge(dyaw: f64, dpitch: f64) {
    let y = (YAW.load(Relaxed) as f64 / 100.0 + dyaw).rem_euclid(360.0);
    let y = if y > 180.0 { y - 360.0 } else { y };
    let p = (PITCH.load(Relaxed) as f64 / 100.0 + dpitch).clamp(-80.0, 80.0);
    YAW.store((y * 100.0).round() as i32, Relaxed);
    PITCH.store((p * 100.0).round() as i32, Relaxed);
    ON.store(true, Relaxed);
}

/// Resets the free camera offsets to zero (keeps `FREE_STICK` as is unless `stick_off` is true).
pub fn clear_free(stick_off: bool) {
    YAW.store(0, Relaxed);
    PITCH.store(0, Relaxed);
    for m in &MOVE {
        m.store(0, Relaxed);
    }
    if stick_off {
        FREE_STICK.store(false, Relaxed);
    }
}

/// Sets the extra turn (degrees) and move (game units, camera axes) and switches the hook on.
pub fn set(yaw: f64, pitch: f64, mv: [f64; 3]) {
    YAW.store((yaw * 100.0) as i32, Relaxed);
    PITCH.store((pitch * 100.0) as i32, Relaxed);
    for i in 0..3 {
        MOVE[i].store((mv[i] * 4096.0) as i32, Relaxed);
    }
    install();
    ON.store(true, Relaxed);
    FREE_STICK.store(wanted() || yaw != 0.0 || pitch != 0.0 || mv != [0.0; 3], Relaxed);
}

/// Switches the PS2 camera on (`None`: off). With it on, the view after `MTX_LookAt` is built from the PS2 camera
/// instead of the game's: `shift` carries the PS2 scene into DS units, `transpose` flips the turn's convention.
pub fn set_ps2(eye: [f64; 3], pitch: f64, yaw: f64, roll: f64, shift: [f64; 3], transpose: bool) {
    *PS2.lock().unwrap() = Some(Ps2 { eye, angles: [pitch as f32, yaw as f32, roll as f32], shift, transpose });
    PS2_ON.store(true, Relaxed);
    install();
    ON.store(true, Relaxed);
}

/// The PS2 camera from an exported path: `root` is `out/export/v1`, `record` the scene's camera record (`cameras/<scene>.json`
/// index), `path` the path in it, `t` its parameter. Returns the place and turn it took (PS2 units, radians).
pub fn set_ps2_path(root: &str, scene: &str, record: usize, path: usize, t: f32) -> Result<([f32; 3], [f32; 2]), String> {
    let ex = sunpetal_data::ps2::export::Export::open(root).map_err(|e| e.to_string())?;
    let cams = ex.cameras(scene).map_err(|e| e.to_string())?;
    let cam = cams.get(record).and_then(|c| c.camera.as_ref()).ok_or("no camera in that record")?;
    let p = cam.paths.get(path).ok_or("no such path")?;
    let pos = p.position(t, cam.scale).ok_or("path without keys")?;
    let rot = p.rotation(t).ok_or("path without keys")?;
    // the export's units are the scene's tenths (`scene_scale` 0,1): the DS world is the model's units
    set_ps2([pos[0] as f64 * 0.1, pos[1] as f64 * 0.1, pos[2] as f64 * 0.1], rot[0] as f64, rot[1] as f64, 0.0, shift(), false);
    Ok((pos, rot))
}

pub fn clear_ps2() {
    *PS2.lock().unwrap() = None;
    *FOLLOW.lock().unwrap() = None;
    PS2_ON.store(false, Relaxed);
}

/// The camera runs along a path of the export after the hero (`cam ps2follow`): `T` from `CamPath::follow_t`, the turn
/// the path's own (the game's look at the subject, `camera.md` §5, is not done). A record without paths (the stairs) has
/// its fixed points only (§11). The areas a new game has on come from `zones.tsv`.
pub fn follow_ps2_path(root: &str, scene: &str, record: usize, path: Option<usize>) -> Result<(), String> {
    let ex = sunpetal_data::ps2::export::Export::open(root).map_err(|e| e.to_string())?;
    let cams = ex.cameras(scene).map_err(|e| e.to_string())?;
    let sc = cams.get(record).ok_or("no such record")?;
    let cam = sc.camera.clone();
    if cam.is_none() && sc.points.is_empty() {
        return Err("no camera in that record".into());
    }
    let paths = cam.as_ref().map_or(0, |c| c.paths.len());
    let first = path.unwrap_or(cam.as_ref().map_or(0, |c| c.start_path.max(0) as usize));
    if path.is_some() && first >= paths {
        return Err("no such path".into());
    }
    let mut areas = sc.areas.clone();
    if let Ok(z) = std::fs::read_to_string(std::path::Path::new(root).join("zones.tsv")) {
        sunpetal_data::ps2::walk::apply_initial_camera(&mut areas, &z, scene, record);
    }
    PENDING.lock().unwrap().clear();
    *FOLLOW.lock().unwrap() = Some(Follow {
        cam,
        points: sc.points.clone(),
        areas,
        point: None,
        at_point: None,
        view: None,
        area: None,
        path: first,
        reverse: false,
        yaw: None,
        delay: true,
        switch: 0,
        old_eye: [0.0; 3],
        eye: [0.0; 3],
        fixed: path.is_some(),
    });
    set_ps2([0.0; 3], 0.0, 0.0, 0.0, shift(), false);
    Ok(())
}

/// Camera area switches waiting for the camera's next frame (the walk switches them holding its own lock; the camera reads the
/// walk's state holding this one's, so they meet only here).
/// The camera's ease (`CameraMgr`, Y-66): one rate for the game (0.1 at its start, then only `SetDelayRate`), and whether it eases
/// (`SetDelayEnabled`, and entering a camera area sets it to the area's bit 1). Atomics: the walk sets them while holding its lock.
static RATE: AtomicU32 = AtomicU32::new(0x3DCC_CCCD);
static EASE: AtomicBool = AtomicBool::new(true);

/// A `SetDelayRate` / `SetDelayEnabled` of an event (`data/ult/camera_delay.tsv`).
pub fn set_delay(kind: &str, value: f32) {
    match kind {
        "rate" => RATE.store(value.to_bits(), Relaxed),
        "enabled" => EASE.store(value != 0.0, Relaxed),
        _ => {}
    }
}

/// The ease now: the rate if it eases.
pub fn delay() -> Option<f32> {
    EASE.load(Relaxed).then(|| f32::from_bits(RATE.load(Relaxed)))
}

static PENDING: std::sync::Mutex<Vec<(usize, bool)>> = std::sync::Mutex::new(Vec::new());

/// A camera area of the followed room on or off (`Set CameraAreaEnabled` of the PS2 events, the save byte's bit 0), from the next frame.
pub fn set_camera_area(zone: usize, on: bool) {
    PENDING.lock().unwrap().push((zone, on));
}

fn apply_pending(f: &mut Follow) {
    for (z, on) in PENDING.lock().unwrap().drain(..) {
        if let Some(a) = f.areas.get_mut(z) {
            a.enabled = on;
        }
    }
}

/// The camera areas of the followed room that are on (for the debugger).
pub fn camera_areas_on() -> Option<Vec<bool>> {
    FOLLOW.lock().unwrap().as_ref().map(|f| f.areas.iter().map(|a| a.enabled).collect())
}

/// One frame of the follow: the area and path, `T`, the eye and the view for the hero at `s` (export units).
fn follow_frame(f: &mut Follow, p: &mut Ps2, s: [f32; 3]) {
    apply_pending(f);
    if build_view(f, p, s) {
        f.view = Some((p.eye, p.angles));
    } else if let Some((eye, angles)) = f.view {
        (p.eye, p.angles) = (eye, angles);
    }
}

/// Builds this frame's view into `p`; false if there is none to build (the camera then holds the last one).
fn build_view(f: &mut Follow, p: &mut Ps2, s: [f32; 3]) -> bool {
    use std::f32::consts::PI;
    use sunpetal_data::ps2::camera::{point_frame, select_area, CamYaw, PointCam};
    if !f.fixed {
        let now = select_area(&f.areas, s, f.area);
        // `camera.md` §8.3: (a) the area in use while the hero is in it, (b) the record's other areas in order (`select_area`),
        // (c) the areas of the other Scene3D slots — which records the game holds there is not known yet (Y-67), none here,
        // (d) none: mode −2, the camera is left as it is (once a view was built; before it, the start path)
        if now.is_none() && f.view.is_some() {
            return false;
        }
        if let Some(i) = now {
            let a = &f.areas[i];
            let paths = f.cam.as_ref().map_or(&[][..], |c| &c.paths[..]);
            if f.area != now && a.mode == 2 && (a.index as usize) < paths.len() {
                if f.area.is_some() && (f.path != a.index as usize || f.point.is_some()) {
                    f.switch = 360;
                    f.old_eye = f.eye;
                    // `SetCurrentPath` 0x126100: the turn blends unless the old and the new path both have bit 2 (`bDelayDisabled`)
                    f.delay = !(paths.get(f.path).is_some_and(|p| p.flag & 4 != 0) && paths[a.index as usize].flag & 4 != 0);
                }
                f.path = a.index as usize;
                // `setPathDirection` keeps bit 0 of the area's `path_dir` (0x16a450): 1 (and -1) is backwards; no live frame with 1 was read back yet
                f.reverse = a.path_dir & 1 != 0;
                f.point = None;
            } else if f.area != now && a.mode <= 1 && (a.index as usize) < f.points.len() {
                // a fixed point (§11; an index out of the table, 0xFFFF, gives no point: the camera stays)
                if f.point.is_none() {
                    f.at_point = None;
                }
                f.point = Some(i);
            }
            // entering an area sets the ease by its bit 1 (`JudgeCameraArea`, Y-66)
            if f.area != now {
                EASE.store(a.delay, Relaxed);
            }
            f.area = now;
        }
    }
    if let Some(i) = f.point {
        let a = &f.areas[i];
        // the ease starts from where the camera is (the path's eye coming from a path), at once without the area's bit 1
        let prev = f.at_point.or_else(|| f.yaw.map(|y| PointCam { pos: f.eye, target: s, rot: [p.angles[0], y.yaw, 0.0] }));
        let c = point_frame(prev, a.mode, &f.points[a.index as usize], s, delay());
        f.at_point = Some(c);
        f.eye = c.pos;
        p.eye = c.pos.map(|v| v as f64 * 0.1);
        // the game's turn (`glLookAt2`'s pitch, yaw, roll) is ours as (pitch, π − yaw, −roll): the convention the paths use
        p.angles = [c.rot[0], PI - c.rot[1], -c.rot[2]];
        f.yaw = Some(CamYaw::new(c.rot[1]));
        return true;
    }
    let Some(cam) = f.cam.as_ref() else { return false };
    let path = &cam.paths[f.path];
    let Some(t) = path.follow_t(s, cam.scale, f.reverse) else { return false };
    let Some(pos) = path.position(t, cam.scale) else { return false };
    let w = f.switch as f32 / 360.0;
    f.switch = f.switch.saturating_sub(1);
    let eye = [0, 1, 2].map(|i| pos[i] * (1.0 - w) + f.old_eye[i] * w);
    f.eye = eye;
    p.eye = eye.map(|v| v as f64 * 0.1);
    let (dx, dz) = (s[0] - eye[0], s[2] - eye[2]);
    let ty = s[1] + cam.scale * 15.0;
    let pitch = (ty - eye[1]).atan2(dx.hypot(dz)).max(-1.2566371);
    // the yaw (camera.md §9.2): the path's flag bit 1 set: its own turn (`SplineRot` with bit 0, else the segment's ParamB)
    // blended 0.05/0.95; clear: a look at the hero with a dead zone of π/N; bit 4: a continuous look
    let look = (-dx).atan2(dz);
    let cy = f.yaw.get_or_insert_with(|| CamYaw::new(look));
    if path.flag & 16 != 0 {
        cy.look_smooth(look);
    } else if path.flag & 2 != 0 {
        cy.follow_path(path.turn(t).unwrap_or(0.0), f.delay);
    } else {
        // the dead zone's goal: wide with the path's bit 3, 8 while the hero runs fast (his state of the last frame), else 24 (`camera.md`, Y-52)
        let goal = if path.flag & 8 != 0 {
            10000.0
        } else if fast_run() {
            8.0
        } else {
            24.0
        };
        cy.look(look, goal);
    }
    let held = cy.yaw;
    // ours is the game's yaw turned: π - yaw (the same view)
    p.angles = [pitch, PI - held, 0.0];
    true
}

/// The pitch and yaw (radians) that turn a PS2 camera at `eye` to `target` (the same units): the view's own convention,
/// which the follow reaches through the game's yaw (`π - yaw`); kept as the check of that conversion.
#[cfg(test)]
fn look_at(eye: [f64; 3], target: [f64; 3]) -> (f32, f32) {
    let d: Vec<f64> = (0..3).map(|i| target[i] - eye[i]).collect();
    ((d[1].atan2(d[0].hypot(d[2]))) as f32, (-d[0]).atan2(-d[2]) as f32)
}

type M = [i64; 12]; // columns of 3: x axis, y axis, z axis, translation

fn rot(yaw: f64, pitch: f64) -> [[f64; 3]; 3] {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rx = [[1.0, 0.0, 0.0], [0.0, cp, -sp], [0.0, sp, cp]];
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = (0..3).map(|k| rx[i][k] * ry[k][j]).sum();
        }
    }
    r
}

/// The DS view (4x3, 1.19.12, `x' = w0·x + w3·y + w6·z + w9`) of a PS2 camera. `glLookAt2`'s matrix works on row vectors
/// (`p' = p·A`), so `R[i][j] = A[j][i]`; the world is the DS one (`p_ds = p_ps2 + shift`, the same axes and units).
fn ps2_view(c: &Ps2) -> M {
    let a = sunpetal_data::ps2::camera::view_matrix([0.0; 3], c.angles[0], c.angles[1], c.angles[2] - std::f32::consts::PI);
    let r = |i: usize, j: usize| if c.transpose { a[i][j] } else { a[j][i] } as f64;
    let eye: Vec<f64> = (0..3).map(|i| c.eye[i] + c.shift[i]).collect();
    let mut out = [0i64; 12];
    for j in 0..3 {
        for i in 0..3 {
            out[3 * j + i] = (r(i, j) * 4096.0).round() as i64;
        }
    }
    for i in 0..3 {
        let t: f64 = -(0..3).map(|j| r(i, j) * eye[j]).sum::<f64>();
        out[9 + i] = (t * 4096.0).round() as i64;
    }
    out
}

/// `view' = (move, then turn about the camera) * view`: every column of the matrix is turned, the translation is moved.
pub fn adjust(m: &M, yaw: f64, pitch: f64, mv: [i64; 3]) -> M {
    let r = rot(yaw, pitch);
    let mut out = [0i64; 12];
    for col in 0..4 {
        for i in 0..3 {
            let v: f64 = (0..3).map(|k| r[i][k] * m[col * 3 + k] as f64).sum();
            out[col * 3 + i] = v.round() as i64;
        }
    }
    for i in 0..3 {
        out[9 + i] += mv[i];
    }
    out
}

/// Applies the free-camera turn `(yaw, pitch)` (degrees) and camera-axis move `mv` (world units) directly to
/// `(eye, up, target)` (1.19.12) before `MTX_LookAt`: `MTX_LookAt(eye', up', target')` gives the same view as
/// `adjust(MTX_LookAt(eye, up, target), yaw, pitch, mv)`.
pub fn transform_camera(eye: V, up: V, target: V, yaw: f64, pitch: f64, mv: [f64; 3]) -> (V, V, V) {
    let to_f = |v: V| [v[0] as f64 / 4096.0, v[1] as f64 / 4096.0, v[2] as f64 / 4096.0];
    let to_v = |v: [f64; 3]| [(v[0] * 4096.0).round() as i32, (v[1] * 4096.0).round() as i32, (v[2] * 4096.0).round() as i32];
    let norm = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l < 1e-12 {
            [0.0, 0.0, 1.0]
        } else {
            [v[0] / l, v[1] / l, v[2] / l]
        }
    };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let (e, u, t) = (to_f(eye), to_f(up), to_f(target));
    let diff = [e[0] - t[0], e[1] - t[1], e[2] - t[2]];
    let dist = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt().max(16.0);
    let z = norm(diff);
    let x = norm(cross(u, z));
    let y = cross(z, x);
    let basis = [x, y, z];
    let a = rot(yaw, pitch);
    let row = |i: usize| -> [f64; 3] { std::array::from_fn(|j| (0..3).map(|k| a[i][k] * basis[k][j]).sum()) };
    let (nx, ny, nz) = (row(0), row(1), row(2));
    let ne: [f64; 3] = std::array::from_fn(|j| e[j] - (nx[j] * mv[0] + ny[j] * mv[1] + nz[j] * mv[2]));
    let nt: [f64; 3] = std::array::from_fn(|j| ne[j] - dist * nz[j]);
    (to_v(ne), to_v(ny), to_v(nt))
}

/// The XZ yaw angle (`Camera+0x6E`, u16 full turn, 0 along +Z) that the visibility test `0x0202A1E0` uses.
pub fn camera_yaw_u16(eye: V, target: V) -> u16 {
    let dx = (target[0] as f64) - (eye[0] as f64);
    let dz = (target[2] as f64) - (eye[2] as f64);
    (dx.atan2(dz).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * 65536.0).round() as u16
}

fn free_offsets() -> Option<(f64, f64, [f64; 3])> {
    if !ON.load(Relaxed) || PS2_ON.load(Relaxed) || legacy() {
        return None;
    }
    let (y, p) = (YAW.load(Relaxed), PITCH.load(Relaxed));
    let mv = [MOVE[0].load(Relaxed), MOVE[1].load(Relaxed), MOVE[2].load(Relaxed)];
    if y == 0 && p == 0 && mv == [0, 0, 0] {
        return None;
    }
    Some((y as f64 / 100.0, p as f64 / 100.0, mv.map(|v| v as f64 / 4096.0)))
}

unsafe fn rv(c: *mut Cpu, a: u32) -> V {
    [mem_read32(c, a) as i32, mem_read32(c, a + 4) as i32, mem_read32(c, a + 8) as i32]
}

unsafe fn wv(c: *mut Cpu, a: u32, v: V) {
    for (i, x) in v.into_iter().enumerate() {
        mem_write32(c, a + 4 * i as u32, x as u32);
    }
}

/// Swaps `(eye, target, up, +0x6E)` of `Camera` at `obj` to the free-camera pose while running `f`, then restores them.
unsafe fn with_free_camera(c: *mut Cpu, obj: u32, yaw: f64, pitch: f64, mv: [f64; 3], f: impl FnOnce(*mut Cpu)) {
    let (eye, tgt, up) = (rv(c, obj + 0x14), rv(c, obj + 0x20), rv(c, obj + 0x2C));
    let yaw6e = mem_read16(c, obj + 0x6E);
    let (ne, nu, nt) = transform_camera(eye, up, tgt, yaw, pitch, mv);
    wv(c, obj + 0x14, ne);
    wv(c, obj + 0x20, nt);
    wv(c, obj + 0x2C, nu);
    mem_write16(c, obj + 0x6E, camera_yaw_u16(ne, nt) as u32);
    f(c);
    wv(c, obj + 0x14, eye);
    wv(c, obj + 0x20, tgt);
    wv(c, obj + 0x2C, up);
    mem_write16(c, obj + 0x6E, yaw6e);
}

/// `0x02026088(cam)`: builds the view from the free camera's `eye/up/target` before `MTX_LookAt`.
unsafe extern "C" fn build_view_hook(c: *mut Cpu) {
    let Some((yaw, pitch, mv)) = free_offsets() else {
        crate::services::call_original(c, BUILD_VIEW);
        return;
    };
    let obj = (*c).r[0];
    if obj == 0 {
        crate::services::call_original(c, BUILD_VIEW);
        return;
    }
    with_free_camera(c, obj, yaw, pitch, mv, |c| crate::services::call_original(c, BUILD_VIEW));
}

/// `0x0202A648(map)`: runs `body` while the map's camera object holds the free-camera `eye` and yaw (`+0x6E`).
pub(crate) unsafe fn with_cull_camera<F: FnOnce(*mut Cpu)>(c: *mut Cpu, body: F) {
    let Some((yaw, pitch, mv)) = free_offsets() else {
        body(c);
        return;
    };
    let mgr = (*c).r[0];
    let obj = if mgr != 0 { mem_read32(c, mgr + 0xF30) } else { 0 };
    if obj == 0 {
        body(c);
        return;
    }
    with_free_camera(c, obj, yaw, pitch, mv, body);
}

unsafe extern "C" fn cull_hook(c: *mut Cpu) {
    with_cull_camera(c, |c| crate::services::call_original(c, CULL));
}

/// Whether the hook is in (`install`): a native `MTX_LookAt` (`nativemath`) runs it itself, the after-hook of a
/// replaced function does not fire.
pub(crate) static HOOKED: AtomicBool = AtomicBool::new(false);

pub(crate) unsafe extern "C" fn after(c: *mut Cpu) {
    let lr = (*c).pc & !1;
    if !ON.load(Relaxed) || !SCENE_CALL.contains(&lr) {
        return;
    }
    let mut ps2 = *PS2.lock().unwrap();
    if let (Some(p), Some(f)) = (ps2.as_mut(), FOLLOW.lock().unwrap().as_mut()) {
        let hero = mem_read32(c, WORLD);
        let hero = if hero != 0 { mem_read32(c, hero) } else { 0 };
        if hero != 0 {
            // the hero in the export's units: the DS world less the shift, tenths of it
            let at = |o: u32| (mem_read32(c, hero + o) as i32) as f64 / 4096.0;
            let sh = shift();
            let s = [((at(0x18) - sh[0]) * 10.0) as f32, ((at(0x1C) - sh[1]) * 10.0) as f32, ((at(0x20) - sh[2]) * 10.0) as f32];
            follow_frame(f, p, s);
        }
    }
    // the walk is relative to the game's `g_cameracorrection`: the yaw in the game's convention (ours is its π - yaw)
    YAW_NOW.store(ps2.map_or(0.0, |p| std::f32::consts::PI - p.angles[1]).to_bits(), Relaxed);
    if let Some(p) = ps2 {
        for (i, v) in ps2_view(&p).iter().enumerate() {
            mem_write32(c, VIEW + 4 * i as u32, *v as i32 as u32);
        }
        return;
    }
    if !legacy() {
        return;
    }
    let mut m: M = [0; 12];
    for (i, v) in m.iter_mut().enumerate() {
        *v = mem_read32(c, VIEW + 4 * i as u32) as i32 as i64;
    }
    let mv = [MOVE[0].load(Relaxed) as i64, MOVE[1].load(Relaxed) as i64, MOVE[2].load(Relaxed) as i64];
    let o = adjust(&m, YAW.load(Relaxed) as f64 / 100.0, PITCH.load(Relaxed) as f64 / 100.0, mv);
    for (i, v) in o.iter().enumerate() {
        mem_write32(c, VIEW + 4 * i as u32, *v as i32 as u32);
    }
}

pub fn install() {
    if wanted() {
        FREE_STICK.store(true, Relaxed);
    }
    if HOOKED.swap(true, Relaxed) {
        return;
    }
    crate::machine(|m| {
        m.override_fn(9, BUILD_VIEW, build_view_hook);
        m.override_fn(9, CULL, cull_hook);
        m.after_fn(9, LOOKAT, after);
    });
}

/// The hero runs fast (his move state of the last frame is 3): only the PS2 walk knows it.
fn fast_run() -> bool {
    #[cfg(feature = "debug-tools")]
    {
        crate::nativewalk::move_state() == Some(3)
    }
    #[cfg(not(feature = "debug-tools"))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ps2_view_is_a_rigid_turn_at_the_eye() {
        let c = Ps2 { eye: [-17.4, 20.2, 9.0], angles: [0.1, -std::f32::consts::PI, 0.0], shift: [16.0, -18.6, -13.0], transpose: false };
        let m = ps2_view(&c);
        // the eye maps to the origin: R·eye + t = 0
        let e = [-1.4f64, 1.6, -4.0];
        for i in 0..3 {
            let v: f64 = (0..3).map(|j| m[3 * j + i] as f64 / 4096.0 * e[j]).sum::<f64>() + m[9 + i] as f64 / 4096.0;
            assert!(v.abs() < 0.01, "{v}");
        }
    }

    #[test]
    fn look_at_points_the_view_at_the_target() {
        let eye = [-17.4, 20.2, 9.0];
        let tgt = [-10.0, 18.0, 15.0];
        let (pitch, yaw) = look_at(eye, tgt);
        let m = ps2_view(&Ps2 { eye, angles: [pitch, yaw, 0.0], shift: [0.0; 3], transpose: false });
        let d: Vec<f64> = (0..3).map(|i| tgt[i] - eye[i]).collect();
        let n = d.iter().map(|v| v * v).sum::<f64>().sqrt();
        let dot: f64 = (0..3).map(|j| -(m[3 * j + 2] as f64) / 4096.0 * d[j] / n).sum();
        assert!(dot > 0.999, "{dot}");
    }

    #[test]
    fn out_of_every_area_the_camera_holds_its_last_view() {
        use sunpetal_data::ps2::export::{CamArea, CamPoint};
        // one area of mode 0 (stand at the point, look at the hero): a rectangle on (z, x) from 0 to 10
        let area = CamArea { index: 0, mode: 0, shape: 3, plane: 1, path_dir: 0, fields: vec![0.0, 0.0, 10.0, 10.0], enabled: true, delay: false };
        let mut f = Follow {
            cam: None,
            points: vec![CamPoint { pos: [0.0, 50.0, -40.0], rot: [0.0; 3] }],
            areas: vec![area],
            point: None,
            at_point: None,
            view: None,
            area: None,
            path: 0,
            reverse: false,
            yaw: None,
            delay: true,
            switch: 0,
            old_eye: [0.0; 3],
            eye: [0.0; 3],
            fixed: false,
        };
        let mut p = Ps2 { eye: [0.0; 3], angles: [0.0; 3], shift: [0.0; 3], transpose: false };
        // no area and no view yet: nothing is built
        follow_frame(&mut f, &mut p, [50.0, 0.0, 50.0]);
        assert_eq!((p.eye, f.view), ([0.0; 3], None));
        follow_frame(&mut f, &mut p, [5.0, 0.0, 5.0]);
        let inside = (p.eye, p.angles);
        assert_eq!(inside.0, [0.0, 5.0, -4.0]);
        // out of the area (mode −2): the same view however the hero moves, though a look at him would turn
        for at in [[30.0, 0.0, 5.0], [-30.0, 0.0, 20.0]] {
            let mut q = Ps2 { eye: [0.0; 3], angles: [0.0; 3], shift: [0.0; 3], transpose: false };
            follow_frame(&mut f, &mut q, at);
            assert_eq!((q.eye, q.angles), inside);
        }
        // back in: the look follows again
        let mut q = p;
        follow_frame(&mut f, &mut q, [9.0, 0.0, 1.0]);
        assert_ne!(q.angles, inside.1);
    }

    #[test]
    fn zero_offsets_leave_the_matrix() {
        let m: M = [4096, 0, 0, 0, 4096, 0, 0, 0, 4096, 100, -200, 300];
        assert_eq!(adjust(&m, 0.0, 0.0, [0; 3]), m);
    }

    #[test]
    fn a_quarter_turn_carries_the_axes_and_the_translation() {
        let m: M = [4096, 0, 0, 0, 4096, 0, 0, 0, 4096, 100, 0, 0];
        let o = adjust(&m, 90.0, 0.0, [0, 0, 5]);
        // x axis -> (0,0,-1); translation (100,0,0) -> (0,0,-100) then +5
        assert_eq!(&o[0..3], &[0, 0, -4096]);
        assert_eq!(&o[9..12], &[0, 0, -95]);
    }

    #[test]
    fn transforming_eye_and_target_before_look_at_matches_adjust() {
        use crate::nativemath::{look_at as mtx_look_at, normalize_host};
        // C02_01 room camera (docs/NATIVE-CAMERA.md §Э5.1)
        let eye = [-4915, 6554, -15225];
        let up = [0, 4096, 0];
        let tgt = [4218, 7121, -9134];
        let base = mtx_look_at(eye, up, tgt, normalize_host);
        let base64: M = std::array::from_fn(|i| base[i] as i64);
        for (yaw, pitch, mv) in [(25.0, 0.0, [0.0, 0.0, 0.0]), (0.0, 12.0, [0.0, 0.0, -2.0]), (-35.0, -15.0, [1.5, -0.5, 2.0])] {
            let mv_fx = mv.map(|v: f64| (v * 4096.0).round() as i64);
            let old = adjust(&base64, yaw, pitch, mv_fx);
            let (ne, nu, nt) = transform_camera(eye, up, tgt, yaw, pitch, mv);
            let new = mtx_look_at(ne, nu, nt, normalize_host);
            for i in 0..12 {
                let d = (old[i] - new[i] as i64).abs();
                let lim = if i < 9 { 3 } else { 12 }; // 1.19.12: <0.0008 on axes, <0.003 world units on translation
                assert!(d <= lim, "yaw={yaw} pitch={pitch} mv={mv:?} col {i}: old={} new={} (diff {d})", old[i], new[i]);
            }
        }
    }
}
