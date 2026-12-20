//! Events of a replaced room/scene object that move its bones (K-237, the falling painting; У5.14, multi-bone vehicles &
//! props like `OP#18` wheels/doors/steering): the table `data/ult/room_events.json` (`SUNPETAL_ROOM_EVENTS` names another),
//! keys come from `MOTN` (`SPM1`, multi-joint), `SUNPETAL_ULT_SCENE_ANIM` (`SPCM` `GIM0100` pack, same as У5.5), or
//! `SUNPETAL_EE_EXPORT`, and poses go to the registry `gx.rs` reads.
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use sunpetal_data::ps2::gim::Motion;
use sunpetal_data::ps2::pose;
use sunpetal_data::ps2::roomevent::{self, MultiKeys, RoomEvent};
use sunpetal_data::spm2::Bone;

/// The table, read once; empty when there is no file.
pub fn table() -> &'static [RoomEvent] {
    static T: OnceLock<Vec<RoomEvent>> = OnceLock::new();
    T.get_or_init(|| {
        let path = std::env::var_os("SUNPETAL_ROOM_EVENTS").map(std::path::PathBuf::from).unwrap_or_else(|| "data/ult/room_events.json".into());
        match std::fs::read_to_string(&path) {
            Ok(t) => roomevent::parse(&t).unwrap_or_else(|e| {
                eprintln!("room events: {}: {}", path.display(), e);
                Vec::new()
            }),
            Err(_) => Vec::new(),
        }
    })
}

/// The motions of the data files the app named (their `MOTN` part), of `SUNPETAL_ULT_MODELS` (a data file, or a folder with
/// `motions.bin`), read once (K-244, У5.14 multi-joint). A motion the export has (`SUNPETAL_EE_EXPORT`) and these do not is read from it.
#[cfg(feature = "debug-tools")]
fn packed(sha: &str) -> Option<MultiKeys> {
    static M: OnceLock<HashMap<String, MultiKeys>> = OnceLock::new();
    M.get_or_init(|| {
        let mut all = HashMap::new();
        let mut paths: Vec<std::path::PathBuf> = std::env::var_os("SUNPETAL_ULT_MODELS").map(std::path::PathBuf::from).into_iter().collect();
        paths.extend(crate::nds::model_files());
        for p in paths {
            let bytes = if p.is_dir() {
                std::fs::read(p.join("motions.bin")).ok()
            } else {
                sunpetal_data::container::Container::read_only(&p, |t| t == roomevent::TAG).ok().and_then(|c| c.get(roomevent::TAG).map(|s| s.data.clone()))
            };
            if let Some(m) = bytes.and_then(|b| roomevent::read_motions_multi(&b).map_err(|e| eprintln!("room motions: {}: {}", p.display(), e)).ok()) {
                all.extend(m);
            }
        }
        all
    })
    .get(sha)
    .cloned()
}

/// Optional `SPCM` `GIM0100` pack for full skeletal scene/vehicle animations (У5.14, same container as У5.5 `char_motions.bin`).
/// Loaded from `SUNPETAL_ULT_SCENE_ANIM`, or `scene_motions.bin` beside `SUNPETAL_ULT_MODELS`.
/// Keys may be decimal `motion_id` strings (e.g. `"42"`) or motion hashes (`e.motion`).
#[cfg(feature = "debug-tools")]
fn packed_gim(key: &str) -> Option<Motion> {
    static G: OnceLock<HashMap<String, Motion>> = OnceLock::new();
    G.get_or_init(|| {
        let mut paths: Vec<std::path::PathBuf> = std::env::var_os("SUNPETAL_ULT_SCENE_ANIM").filter(|v| !v.is_empty()).map(std::path::PathBuf::from).into_iter().collect();
        if let Some(p) = std::env::var_os("SUNPETAL_ULT_MODELS").map(std::path::PathBuf::from) {
            if p.is_dir() {
                paths.push(p.join("scene_motions.bin"));
            }
        }
        let mut all = HashMap::new();
        for path in paths {
            if !path.is_file() {
                continue;
            }
            match std::fs::read(&path).map_err(|e| format!("{}: {}", path.display(), e)).and_then(|d| sunpetal_data::ps2::gim::decode_char_pack(&d)) {
                Ok(map) => {
                    eprintln!("scene anim: {} GIM motions loaded from {}", map.len(), path.display());
                    for (k, cm) in map {
                        all.insert(k, cm.motion);
                    }
                }
                Err(e) => eprintln!("scene anim: {}: {}", path.display(), e),
            }
        }
        all
    })
    .get(key)
    .cloned()
}

/// The game's own `STAGEANIMATION` commands (the handler's entry, `docs/native-script-dispatch.csv`), counted since its script began:
/// the Nth of a scene starts the event whose `call` is N (K-245, the second clip of a shelter).
#[cfg(feature = "debug-tools")]
mod calls {
    use std::cell::Cell;
    thread_local! {
        static N: Cell<u32> = const { Cell::new(0) };
        static ON: Cell<bool> = const { Cell::new(false) };
    }
    const HANDLER: u32 = 0x0204_9439;

    pub fn install() {
        if !ON.with(|o| o.replace(true)) {
            crate::nds::debug::watch(9, HANDLER, |_| N.with(|n| n.set(n.get() + 1)));
        }
    }
    pub fn count() -> u32 {
        N.with(Cell::get)
    }
    pub fn reset() {
        N.with(|n| n.set(0));
    }
}

/// The bones of `model` some event moves: their vertices (and descendants in `gx.rs`) are kept apart, so that they can be drawn in any pose.
pub fn animated_bones(model: &str) -> Vec<u16> {
    let mut v: Vec<u16> = table().iter().filter(|e| e.model == model).flat_map(RoomEvent::target_bones).collect();
    v.sort_unstable();
    v.dedup();
    v
}

pub type Pose = [f32; 6];
type Poses = HashMap<(String, u16), Pose>;
static POSE: Mutex<Option<Poses>> = Mutex::new(None);

/// The bone's pose now (place x y z, turn x y z: what replaces its rest), if an event holds it.
pub fn pose(model: &str, bone: u16) -> Option<Pose> {
    POSE.lock().unwrap().as_ref()?.get(&(model.to_string(), bone)).copied()
}

/// All active bone poses for `model` (У5.14: allows hierarchical multi-bone composition in `gx.rs`).
pub fn model_poses(model: &str) -> HashMap<u16, Pose> {
    let guard = POSE.lock().unwrap();
    let Some(map) = guard.as_ref() else { return HashMap::new() };
    map.iter().filter(|((m, _), _)| m == model).map(|((_, b), &p)| (*b, p)).collect()
}

#[cfg(feature = "debug-tools")]
fn set_pose(model: &str, bone: u16, p: Pose) {
    POSE.lock().unwrap().get_or_insert_with(HashMap::new).insert((model.to_string(), bone), p);
}

/// Snapshot of one animated scene bone for REPL `scenebones` / У5.14 checks.
#[derive(Clone, Debug)]
pub struct SceneBoneSample {
    pub bone: u16,
    pub pos: [f32; 3],
    pub rot: [f32; 3],
}

/// Snapshot of one active/tracked room/scene animation event (У5.14).
#[derive(Clone, Debug)]
pub struct SceneEventSample {
    pub model: String,
    pub scene: Option<String>,
    pub stage: &'static str,
    pub frame: f32,
    pub bones: Vec<SceneBoneSample>,
}

/// Where an event is: not started, waiting for the game's delay, playing a frame of its motion, done (the last pose holds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    Idle,
    Waiting(u32),
    Playing(u32),
    Done,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Idle => "idle",
            Stage::Waiting(_) => "waiting",
            Stage::Playing(_) => "playing",
            Stage::Done => "done",
        }
    }
}

/// One frame of an event's stage: `inside` is whether the hero is in its zone now; `frames` the motion's length.
pub fn step(stage: Stage, inside: bool, delay: u32, frames: u32) -> Stage {
    step_ex(stage, inside, delay, frames, false)
}

/// [`step`] with optional looping (`loop_motion == true` wraps `Playing` back to 0 instead of stopping at `Done`, У5.14).
pub fn step_ex(stage: Stage, inside: bool, delay: u32, frames: u32, loop_motion: bool) -> Stage {
    if frames == 0 {
        return Stage::Idle;
    }
    match stage {
        Stage::Idle if inside => Stage::Waiting(delay),
        Stage::Waiting(0) => Stage::Playing(0),
        Stage::Waiting(n) => Stage::Waiting(n - 1),
        Stage::Playing(f) if f + 1 >= frames => {
            if loop_motion {
                Stage::Playing(0)
            } else {
                Stage::Done
            }
        }
        Stage::Playing(f) => Stage::Playing(f + 1),
        s => s,
    }
}

/// `step` with the story: `story` is the chapter's step against the event's (`None` if the event has none). Before its
/// step the object is at rest (a new game takes it back); past it the event has been (a loaded save finds it done).
pub fn step_in_story(story: Option<std::cmp::Ordering>, stage: Stage, inside: bool, delay: u32, frames: u32) -> Stage {
    step_in_story_ex(story, stage, inside, delay, frames, false)
}

/// [`step_in_story`] with optional looping (`loop_motion`, У5.14).
pub fn step_in_story_ex(story: Option<std::cmp::Ordering>, stage: Stage, inside: bool, delay: u32, frames: u32, loop_motion: bool) -> Stage {
    use std::cmp::Ordering::*;
    match (story, stage) {
        (Some(Less), _) => Stage::Idle,
        // a save loaded past the step finds it done; an event already waiting or playing goes on (the script moves the
        // step on while the painting is still falling)
        (Some(Greater), Stage::Idle) => Stage::Done,
        (Some(Greater), st) => step_ex(st, false, delay, frames, loop_motion),
        (_, st) => step_ex(st, inside, delay, frames, loop_motion),
    }
}

/// Evaluates local bone poses for a multi-joint `SPM1` key track at fractional `frame` (У5.14).
/// Joint `j` drives `target_bones[j]` (falling back to joint 0 if `keys.len() == 1`).
pub fn eval_multi_keys_poses(bones: &[Bone], target_bones: &[u16], keys: &MultiKeys, frame: f32, loop_motion: bool, hidden: bool) -> Vec<(u16, Pose)> {
    let down = if hidden { -1.0e6 } else { 0.0 };
    let mut out = Vec::with_capacity(target_bones.len());
    for (j, &bone) in target_bones.iter().enumerate() {
        let Some(b) = bones.get(bone as usize) else { continue };
        let Some(track) = keys.get(j).or_else(|| keys.first()) else { continue };
        if track.is_empty() {
            continue;
        }
        let (p, r) = roomevent::sample_key_linear(track, frame, loop_motion);
        out.push((bone, [b.rest[0] + p[0], b.rest[1] + p[1] + down, b.rest[2] + p[2], r[0], r[1], r[2]]));
    }
    out
}

/// Evaluates local bone poses for a `GIM0100` `Motion` on a scene `SPM2` skeleton using the same `pose::sample`
/// mechanism as У5.5 (`chara = false`, У5.14).
pub fn eval_gim_scene_poses(bones: &[Bone], motion: &Motion, frame: f64, hidden: bool) -> Vec<(u16, Pose)> {
    let joints = pose::joints_from_spm2(bones);
    let keys = pose::sample(&joints, motion, frame, false);
    let down = if hidden { -1.0e6 } else { 0.0 };
    bones
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let s = b.standard.map_or(-1, |s| s as i16);
            let k = if s >= 0 && (s as usize) < motion.stp_table.len() { motion.stp_table[s as usize] } else { 0xFF };
            if k == 0xFF || motion.joints.get(k as usize).and_then(|x| x.as_ref()).is_none() {
                return None;
            }
            let key = keys[i];
            Some((i as u16, [key[0] as f32, key[1] as f32 + down, key[2] as f32, key[3] as f32, key[4] as f32, key[5] as f32]))
        })
        .collect()
}

/// Per event: its stage and its motion's keys (read at the first frame; none if the export is missing).
#[cfg(feature = "debug-tools")]
struct State {
    stage: Stage,
    keys: Option<MultiKeys>,
    gim: Option<Motion>,
    read: bool,
    /// Whether a script was running at the last frame (an event starts on the edge).
    was_running: bool,
    /// Frames since the motion started (0 while at rest), for `hide_after`.
    age: u32,
    /// Fractional motion frame (advances by `event.rate` per VBlank while playing).
    motion_frame: f32,
}

#[cfg(feature = "debug-tools")]
static STATES: Mutex<Vec<State>> = Mutex::new(Vec::new());

/// Returns current state and bone poses of all events in `table()` (for REPL `scenebones` / У5.14 checks).
#[cfg(feature = "debug-tools")]
pub fn scene_samples() -> Vec<SceneEventSample> {
    let t = table();
    let states = STATES.lock().unwrap();
    let pose_guard = POSE.lock().unwrap();
    let mut out = Vec::new();
    for (i, e) in t.iter().enumerate() {
        let (stage, frame) = match states.get(i) {
            Some(s) => (s.stage.name(), s.motion_frame),
            None => ("idle", 0.0),
        };
        let mut bones = Vec::new();
        if let Some(map) = pose_guard.as_ref() {
            for b in e.target_bones() {
                if let Some(p) = map.get(&(e.model.clone(), b)) {
                    bones.push(SceneBoneSample { bone: b, pos: [p[0], p[1], p[2]], rot: [p[3], p[4], p[5]] });
                }
            }
        }
        if stage != "idle" || !bones.is_empty() {
            out.push(SceneEventSample { model: e.model.clone(), scene: e.scene.clone(), stage, frame, bones });
        }
    }
    out
}

/// One frame of the room/scene events, from the live game: the hero's map and place, the stages, the poses.
/// `bones_of(model)` returns the `SPM2` skeleton of the replacement model.
#[cfg(feature = "debug-tools")]
pub fn frame<'a>(bones_of: impl Fn(&str) -> Option<&'a [Bone]>) {
    let t = table();
    if t.is_empty() {
        return;
    }
    let (Some(map), Some(pos)) = (crate::session::hero_map(), crate::session::hero_pos()) else { return };
    // the scene the game read last: the one whose script has just started, at a script's start
    let scene = crate::nds::script_scene();
    calls::install();
    let mut states = STATES.lock().unwrap();
    while states.len() < t.len() {
        states.push(State { stage: Stage::Idle, keys: None, gim: None, read: false, was_running: false, age: 0, motion_frame: 0.0 });
    }
    // the DS place in 1/4096 units is the PS2's scene units over ten (this room's shift is none, K-237)
    let (x, z) = (pos[0] as f32 / 4096.0 * 10.0, pos[2] as f32 / 4096.0 * 10.0);
    // the count of the scene's commands starts again with each script
    static LAST: Mutex<(Option<String>, u32)> = Mutex::new((None, 0));
    let (before, now) = {
        let mut last = LAST.lock().unwrap();
        if last.0 != scene {
            last.0 = scene.clone();
            calls::reset();
            last.1 = 0;
        }
        let (before, now) = (last.1, calls::count());
        last.1 = now;
        (before, now)
    };
    for (e, s) in t.iter().zip(states.iter_mut()) {
        if !s.read {
            s.read = true;
            if let Some(mid) = e.motion_id {
                s.gim = packed_gim(&mid.to_string());
            }
            if s.gim.is_none() && !e.motion.is_empty() {
                s.gim = packed_gim(&e.motion);
            }
            if !e.motion.is_empty() {
                s.keys = packed(&e.motion);
                if s.keys.is_none() {
                    if let Some(root) = std::env::var_os("SUNPETAL_EE_EXPORT") {
                        let path = std::path::Path::new(&root).join("motions").join(format!("{}.json", e.motion));
                        s.keys = std::fs::read_to_string(path).ok().and_then(|t| roomevent::motion_keys_multi(&t).ok());
                    }
                }
            }
        }
        let motion_len = if let Some(m) = s.gim.as_ref() {
            m.range.max(1)
        } else if let Some(keys) = s.keys.as_ref().and_then(|k| k.first()).filter(|k| !k.is_empty()) {
            keys.len() as u32
        } else {
            continue;
        };
        let vblank_len = ((motion_len as f32) / e.rate).ceil().max(1.0) as u32;
        // a running script holds -1 or a wait's count (a few hundred at most); idle is -2 (`nds::script_idle`)
        let running = crate::nds::script_mark().is_some_and(|w| w == u32::MAX || w <= 0x1000);
        let started = running && !s.was_running;
        s.was_running = running;
        // a named scene decides alone: the script is the DS game's own trigger, and the zone and the map are the PS2's (the room
        // may stand shifted from the DS one, the door of A45 does by some 180 units); the model is drawn only where it stands
        let inside = match (&e.scene, e.on_script) {
            (Some(s), true) if e.call > 1 => scene.as_ref() == Some(s) && before < e.call && e.call <= now,
            (Some(s), true) => started && scene.as_ref() == Some(s),
            (None, true) => started && map == e.map && e.holds_within(x, z, 6.0),
            _ => map == e.map && e.holds(x, z),
        };
        // the story decides first: before the event's step it is not played (a new game takes the object back), past it it has been
        let story = e.step.and_then(|n| crate::session::story_value(0).map(|v| v.cmp(&n)));
        let loop_motion = e.loop_motion || s.gim.as_ref().is_some_and(|m| pose::end_behavior(m) == 1);
        s.stage = step_in_story_ex(story, s.stage, inside, e.delay, vblank_len, loop_motion);
        s.age = match s.stage {
            Stage::Playing(_) | Stage::Done => s.age.saturating_add(1),
            _ => 0,
        };
        let hidden = e.hide_after.is_some_and(|h| s.age > h);
        let at = match s.stage {
            Stage::Playing(f) => Some(f as f32 * e.rate),
            Stage::Done => Some((motion_len - 1) as f32),
            _ => None,
        };
        if let (Some(f), Some(bones)) = (at, bones_of(&e.model)) {
            s.motion_frame = f;
            let poses = if let Some(m) = s.gim.as_ref() {
                eval_gim_scene_poses(bones, m, f64::from(f), hidden)
            } else if let Some(keys) = s.keys.as_ref() {
                let targets = e.target_bones();
                eval_multi_keys_poses(bones, &targets, keys, f, loop_motion, hidden)
            } else {
                Vec::new()
            };
            for (bone, p) in poses {
                set_pose(&e.model, bone, p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sunpetal_data::ps2::gim::{Joint as GimJoint, Key as GimKey, Motion};

    fn test_car_bones() -> Vec<Bone> {
        // Synthetic vehicle skeleton like OP#18: bone 0 = body, bones 1..=4 = wheels, bone 5 = steering wheel.
        let mk = |parent: Option<u16>, std: u16, pos: [f32; 3]| Bone { parent, standard: Some(std), ds: None, rest: [pos[0], pos[1], pos[2], 0.0, 0.0, 0.0] };
        vec![
            mk(None, 0, [0.0, 0.0, 0.0]),
            mk(Some(0), 1, [-10.0, 4.0, 15.0]),
            mk(Some(0), 2, [10.0, 4.0, 15.0]),
            mk(Some(0), 3, [-10.0, 4.0, -15.0]),
            mk(Some(0), 4, [10.0, 4.0, -15.0]),
            mk(Some(0), 5, [-4.0, 10.0, 5.0]),
        ]
    }

    #[test]
    fn an_event_waits_plays_every_frame_and_holds() {
        let mut s = Stage::Idle;
        for _ in 0..5 {
            s = step(s, false, 2, 3);
        }
        assert_eq!(s, Stage::Idle);
        s = step(s, true, 2, 3);
        assert_eq!(s, Stage::Waiting(2));
        // the hero leaves: it goes on
        let mut seen = vec![];
        for _ in 0..7 {
            s = step(s, false, 2, 3);
            seen.push(s);
        }
        assert_eq!(seen, [Stage::Waiting(1), Stage::Waiting(0), Stage::Playing(0), Stage::Playing(1), Stage::Playing(2), Stage::Done, Stage::Done]);
    }

    #[test]
    fn the_story_step_decides_before_the_zone() {
        use std::cmp::Ordering::*;
        // before the step: at rest, even inside the zone; past it: done at once, a save loaded after the event
        assert_eq!(step_in_story(Some(Less), Stage::Done, true, 5, 9), Stage::Idle);
        assert_eq!(step_in_story(Some(Greater), Stage::Idle, false, 5, 9), Stage::Done);
        // at the step: the zone starts it; the script moving the step on does not stop a running event
        assert_eq!(step_in_story(Some(Equal), Stage::Idle, true, 5, 9), Stage::Waiting(5));
        assert_eq!(step_in_story(Some(Greater), Stage::Playing(3), true, 5, 9), Stage::Playing(4));
        assert_eq!(step_in_story(Some(Greater), Stage::Waiting(3), true, 5, 9), Stage::Waiting(2));
        assert_eq!(step_in_story(None, Stage::Idle, true, 5, 9), Stage::Waiting(5));
    }

    #[test]
    fn looping_motion_wraps_around_and_advances_wheel_angle() {
        let bones = test_car_bones();
        // Body translates along Z; wheel 1..4 rotate around X; steering wheel rotates around Z.
        let body_keys: roomevent::Keys = (0..4).map(|f| ([0.0, 0.0, f as f32 * 5.0], [0.0, 0.0, 0.0])).collect();
        let wheel_keys: roomevent::Keys = (0..4).map(|f| ([0.0, 0.0, 0.0], [f as f32 * 0.4, 0.0, 0.0])).collect();
        let steer_keys: roomevent::Keys = (0..4).map(|f| ([0.0, 0.0, 0.0], [0.0, 0.0, f as f32 * 0.1])).collect();
        let multi: MultiKeys = vec![body_keys, wheel_keys.clone(), wheel_keys.clone(), wheel_keys.clone(), wheel_keys, steer_keys];
        let targets = [0u16, 1, 2, 3, 4, 5];

        let mut s = Stage::Idle;
        s = step_ex(s, true, 0, 4, true);
        assert_eq!(s, Stage::Waiting(0));
        let mut wheel_angles = Vec::new();
        for _ in 0..6 {
            s = step_ex(s, false, 0, 4, true);
            let Stage::Playing(f) = s else { panic!("expected Playing, got {:?}", s) };
            let poses = eval_multi_keys_poses(&bones, &targets, &multi, f as f32, true, false);
            assert_eq!(poses.len(), 6);
            wheel_angles.push(poses[1].1[3]);
        }
        // Frames 0, 1, 2, 3 -> angles 0.0, 0.4, 0.8, 1.2; then loops back to 0.0, 0.4.
        assert!((wheel_angles[0] - 0.0).abs() < 1e-6);
        assert!(wheel_angles[1] > wheel_angles[0]);
        assert!(wheel_angles[2] > wheel_angles[1]);
        assert!(wheel_angles[3] > wheel_angles[2]);
        assert!((wheel_angles[4] - 0.0).abs() < 1e-6);
        assert!((wheel_angles[5] - 0.4).abs() < 1e-6);
    }

    #[test]
    fn gim_scene_motion_samples_wheel_rotation_and_world_hierarchy() {
        let bones = test_car_bones();
        let mut stp_table = vec![0xFFu8; 6];
        stp_table[0] = 0; // body
        stp_table[1] = 1; // front-left wheel
        let motion = Motion {
            bone_type: 0,
            flags: 1 << 4, // EndBehavior = 1 (loop)
            range: 10,
            stp_table,
            joints: vec![
                Some(GimJoint {
                    flag: 0x20,
                    child: 0,
                    next: 0,
                    keys: vec![
                        GimKey { frame: 0, flag: 0, pos: Some([0.0, 0.0, 0.0]), rot: [0.0, 0.0, 0.0] },
                        GimKey { frame: 10, flag: 0, pos: Some([0.0, 0.0, 100.0]), rot: [0.0, 0.0, 0.0] },
                    ],
                }),
                Some(GimJoint {
                    flag: 1, // rotation-only
                    child: 0,
                    next: 0,
                    keys: vec![
                        GimKey { frame: 0, flag: 0, pos: None, rot: [0.0, 0.0, 0.0] },
                        GimKey { frame: 5, flag: 0, pos: None, rot: [1.0, 0.0, 0.0] },
                        GimKey { frame: 10, flag: 0, pos: None, rot: [2.0, 0.0, 0.0] },
                    ],
                }),
            ],
        };
        assert_eq!(pose::end_behavior(&motion), 1);
        let p0 = eval_gim_scene_poses(&bones, &motion, 0.0, false);
        let p3 = eval_gim_scene_poses(&bones, &motion, 3.0, false);
        let p6 = eval_gim_scene_poses(&bones, &motion, 6.0, false);
        let rot_x = |v: &[(u16, Pose)], b: u16| v.iter().find(|(id, _)| *id == b).unwrap().1[3];
        assert!(rot_x(&p3, 1) > rot_x(&p0, 1));
        assert!(rot_x(&p6, 1) > rot_x(&p3, 1));
        // World matrix via `pose_spm2` composes body Z translation with wheel local offset and rotation.
        let wm = pose::pose_spm2(&bones, &motion, 5.0, false);
        assert!((wm[1][2][3] - (50.0 + 15.0)).abs() < 1e-4);
    }
}
