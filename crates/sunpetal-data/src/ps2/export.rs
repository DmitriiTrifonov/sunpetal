//! Reader of the `sunpetal-ee` export (`out/export/v1`, K-234): the PS2 scene data the engine takes as data — cameras
//! (`cameras/<R>.json`: GPA paths, camera areas and points), collision and light (`scenes/<R>.json`: `hit`, `height`,
//! `light`, `fog`) and the DS-map ↔ PS2-scene table (`maps.tsv`). Formats: `sunpetal-ee/notes/formats/{camera,hit,light}.md`.
//! The files are not in the repository; the types are plain data, read from `serde_json::Value` (`serde_json`, already in the workspace).
use serde_json::Value;
use std::path::{Path, PathBuf};

type R<T> = Result<T, String>;

fn f(v: &Value, k: &str) -> R<f32> {
    v.get(k).and_then(Value::as_f64).map(|x| x as f32).ok_or_else(|| format!("no number `{}`", k))
}

fn u(v: &Value, k: &str) -> R<u32> {
    v.get(k).and_then(Value::as_u64).map(|x| x as u32).ok_or_else(|| format!("no integer `{}`", k))
}

fn arr<'a>(v: &'a Value, k: &str) -> R<&'a Vec<Value>> {
    v.get(k).and_then(Value::as_array).ok_or_else(|| format!("no list `{}`", k))
}

fn floats<const N: usize>(v: &Value) -> R<[f32; N]> {
    let a = v.as_array().filter(|a| a.len() >= N).ok_or_else(|| format!("a list of {} numbers", N))?;
    let mut out = [0.0; N];
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64().ok_or("a number")? as f32;
    }
    Ok(out)
}

/// A key of a camera path (`GPA_KEYDATA`).
#[derive(Clone, Debug, PartialEq)]
pub struct CamKey {
    pub frame: f32,
    pub theta: f32,
    pub pos: [f32; 3],
    /// Rotation about x and y.
    pub rot: [f32; 2],
    pub phai: f32,
    pub param_t: f32,
    /// The spline's tangents.
    pub param: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct CamPath {
    pub flag: u32,
    pub last_frame: i32,
    pub keys: Vec<CamKey>,
}

/// The camera of a 3D scene record (`GPA_HEADER`).
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    pub id: u32,
    pub flag: u32,
    pub start_path: i32,
    pub scale: f32,
    pub target: [f32; 3],
    pub paths: Vec<CamPath>,
}

/// A camera area: where the player stands decides the mode and path of the camera.
#[derive(Clone, Debug, PartialEq)]
pub struct CamArea {
    pub index: u32,
    pub mode: u32,
    pub shape: u32,
    /// 1: the shape is on (z, x), 2: (x, y), 3: (y, z) (`camera.md` §8.3); 0 when the file does not say.
    pub plane: u32,
    /// −1, 0 or 1 (the direction the path is walked).
    pub path_dir: i32,
    pub fields: Vec<f32>,
    /// the save byte's bit 0 (the area is chosen at all) and bit 1 (the camera eases to a point, `SetDelayEnabled`); from `zones.tsv`,
    /// on until it is read (`walk::apply_initial_camera`)
    pub enabled: bool,
    pub delay: bool,
}

/// A fixed camera point: place and rotation.
#[derive(Clone, Debug, PartialEq)]
pub struct CamPoint {
    pub pos: [f32; 3],
    pub rot: [f32; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneCamera {
    pub index: u32,
    pub record: u32,
    /// None: the record has no camera data (a scene without cuts).
    pub camera: Option<Camera>,
    pub areas: Vec<CamArea>,
    pub points: Vec<CamPoint>,
}

fn camera_path(p: &Value) -> R<CamPath> {
    let keys = arr(p, "keys")?
        .iter()
        .map(|k| {
            Ok(CamKey {
                frame: f(k, "frame")?,
                theta: f(k, "theta")?,
                pos: [f(k, "px")?, f(k, "py")?, f(k, "pz")?],
                rot: [f(k, "rx")?, f(k, "ry")?],
                phai: f(k, "phai")?,
                param_t: f(k, "param_t")?,
                param: [f(k, "param_a")?, f(k, "param_b")?, f(k, "param_c")?],
            })
        })
        .collect::<R<_>>()?;
    Ok(CamPath { flag: u(p, "flag")?, last_frame: p.get("lastframe").and_then(Value::as_i64).unwrap_or(0) as i32, keys })
}

/// The cameras of a scene from the text of `cameras/<R>.json`.
pub fn parse_cameras(text: &str) -> R<Vec<SceneCamera>> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    arr(&v, "scene3d")?
        .iter()
        .map(|s| {
            let camera = match s.get("camera").filter(|c| !c.is_null()) {
                None => None,
                Some(c) => {
                    // a record with no camera path (`npaths` 0) has no list
                    let paths = c.get("paths").and_then(Value::as_array).map_or(Ok(Vec::new()), |l| l.iter().map(camera_path).collect::<R<Vec<_>>>())?;
                    Some(Camera {
                        id: u(c, "id")?,
                        flag: u(c, "flag")?,
                        start_path: c.get("start_path").and_then(Value::as_i64).unwrap_or(0) as i32,
                        scale: f(c, "scale")?,
                        target: floats(c.get("target").ok_or("no target")?)?,
                        paths,
                    })
                }
            };
            let areas = arr(s, "camera_areas")?
                .iter()
                .map(|a| {
                    Ok(CamArea {
                        index: u(a, "index")?,
                        mode: u(a, "mode")?,
                        shape: u(a, "shape")?,
                        plane: a.get("plane").and_then(Value::as_u64).unwrap_or(0) as u32,
                        path_dir: a.get("path_dir").and_then(Value::as_i64).ok_or("no integer `path_dir`")? as i32,
                        // a rectangle or an ellipse: four numbers; a line: points `[u, v]`, kept flat as u0, v0, u1, v1, …
                        fields: a
                            .get("fields")
                            .and_then(Value::as_array)
                            .map(|x| x.iter().flat_map(|n| n.as_array().map_or(vec![n], |p| p.iter().collect())).filter_map(|n| n.as_f64().map(|n| n as f32)).collect())
                            .unwrap_or_default(),
                        enabled: true,
                        delay: true,
                    })
                })
                .collect::<R<_>>()?;
            let points = arr(s, "camera_points")?
                .iter()
                .map(|p| Ok(CamPoint { pos: [f(p, "x")?, f(p, "y")?, f(p, "z")?], rot: [f(p, "rx")?, f(p, "ry")?, f(p, "rz")?] }))
                .collect::<R<_>>()?;
            Ok(SceneCamera { index: u(s, "index")?, record: u(s, "record")?, camera, areas, points })
        })
        .collect()
}

/// A walking-area shape on the floor plane (x, z), `plane` 1.
#[derive(Clone, Debug, PartialEq)]
pub enum HitShape {
    Rect {
        x0: f32,
        z0: f32,
        dx: f32,
        dz: f32,
    },
    Ellipse {
        cx: f32,
        cz: f32,
        rx: f32,
        rz: f32,
    },
    /// A closed polygon.
    Polygon(Vec<[f32; 2]>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub enabled: bool,
    pub shape: HitShape,
}

/// A triangle of the floor height (x, y, z, w per corner).
#[derive(Clone, Debug, PartialEq)]
pub struct HeightTri {
    pub enabled: bool,
    pub points: Vec<[f32; 4]>,
}

/// An event zone of a Scene3D record, as far as the walk needs it: its reference point keeps the fast run away (`walk.md` §3a).
#[derive(Clone, Debug, PartialEq)]
pub struct EventZone {
    /// the save byte's bit 0 (the zone is on) and bit 1 (its reference point is on)
    pub enabled: bool,
    pub refer_enabled: bool,
    pub refer: [f32; 3],
    /// 0 the point of the record, 1 a character, 2 a model (the last two follow a joint, not read here)
    pub refer_type: u32,
    pub condition: u32,
    pub event_id: i32,
    /// the zone's shape, as a wall's (`hit.md` §2); `None` when the record has none the reader knows
    pub shape: Option<HitShape>,
}

/// The collision of one 3D scene record.
#[derive(Clone, Debug, PartialEq)]
pub struct Area3d {
    pub index: u32,
    pub record: u32,
    pub hit: Vec<Hit>,
    pub height: Vec<HeightTri>,
    pub events: Vec<EventZone>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub ambient: [f32; 3],
    pub dir: [f32; 3],
    pub color: [f32; 3],
    /// The game's `GetLightMatrix` result (columns are the direction).
    pub matrix: [[f32; 4]; 4],
    /// `default`: the scene has no light of its own.
    pub source: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fog {
    pub enabled: bool,
    pub near: f32,
    pub far: f32,
    pub power: f32,
    pub color: [u8; 3],
}

/// What `scenes/<R>.json` holds for the engine: collision per record, light and fog of the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneData {
    pub scene: String,
    pub areas: Vec<Area3d>,
    pub light: Option<Light>,
    pub fog: Option<Fog>,
}

fn shape(h: &Value) -> R<HitShape> {
    Ok(match u(h, "shape")? {
        3 => HitShape::Rect { x0: f(h, "x0")?, z0: f(h, "z0")?, dx: f(h, "dx")?, dz: f(h, "dz")? },
        2 => HitShape::Ellipse { cx: f(h, "cx")?, cz: f(h, "cz")?, rx: f(h, "rx")?, rz: f(h, "rz")? },
        1 => HitShape::Polygon(arr(h, "points")?.iter().map(floats::<2>).collect::<R<_>>()?),
        n => return Err(format!("hit shape {}", n)),
    })
}

fn hit(h: &Value) -> R<Hit> {
    Ok(Hit { enabled: u(h, "enabled")? != 0, shape: shape(h)? })
}

/// The scene data from the text of `scenes/<R>.json`.
pub fn parse_scene(text: &str) -> R<SceneData> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let areas = arr(&v, "scene3d")?
        .iter()
        .map(|a| {
            let hits = a.get("hit").and_then(Value::as_array).map_or(Ok(Vec::new()), |l| l.iter().map(hit).collect::<R<Vec<_>>>())?;
            let height = a.get("height").and_then(Value::as_array).map_or(Ok(Vec::new()), |l| {
                l.iter().map(|t| Ok(HeightTri { enabled: u(t, "enabled")? != 0, points: arr(t, "points")?.iter().map(floats::<4>).collect::<R<_>>()? })).collect::<R<Vec<_>>>()
            })?;
            let events = a.get("event").and_then(Value::as_array).map_or(Vec::new(), |l| {
                l.iter()
                    .map(|e| EventZone {
                        enabled: false,
                        refer_enabled: false,
                        refer: e.get("refer_point").and_then(Value::as_array).map_or([0.0; 3], |p| {
                            let g = |i: usize| p.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
                            [g(0), g(1), g(2)]
                        }),
                        refer_type: e.get("refer_type").and_then(Value::as_u64).unwrap_or(0) as u32,
                        condition: e.get("condition").and_then(Value::as_u64).unwrap_or(0) as u32,
                        event_id: e.get("event_id").and_then(Value::as_i64).unwrap_or(-1) as i32,
                        shape: shape(e).ok(),
                    })
                    .collect()
            });
            Ok(Area3d { index: u(a, "index")?, record: u(a, "record")?, hit: hits, height, events })
        })
        .collect::<R<_>>()?;
    let light = match v.get("light").filter(|l| !l.is_null()) {
        Some(l) => {
            let first = arr(l, "lights")?.first().ok_or("no light")?;
            let m = arr(l, "matrix")?;
            let mut matrix = [[0.0; 4]; 4];
            for (row, r) in matrix.iter_mut().zip(m) {
                *row = floats(r)?;
            }
            Some(Light {
                ambient: floats(l.get("ambient").ok_or("no ambient")?)?,
                dir: floats(first.get("dir").ok_or("no dir")?)?,
                color: floats(first.get("color").ok_or("no color")?)?,
                matrix,
                source: l.get("source").and_then(Value::as_str).unwrap_or("").to_string(),
            })
        }
        None => None,
    };
    let fog = match v.get("fog").filter(|l| !l.is_null()) {
        Some(g) => {
            let c: [f32; 3] = floats(g.get("color").ok_or("no fog color")?)?;
            Some(Fog {
                enabled: g.get("enabled").and_then(Value::as_bool).unwrap_or(false),
                near: f(g, "near")?,
                far: f(g, "far")?,
                power: f(g, "power")?,
                color: c.map(|x| x as u8),
            })
        }
        None => None,
    };
    Ok(SceneData { scene: v.get("scene").and_then(Value::as_str).unwrap_or("").to_string(), areas, light, fog })
}

/// A row of `maps.tsv`: the DS area and the PS2 scene that holds its model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapRow {
    /// The DS map number (`A16` is 16).
    pub map: u32,
    pub ds_model: String,
    pub ps2_scene: String,
    pub ps2_model: String,
    pub status: String,
    pub confidence: String,
    pub chapter: String,
    /// The primary room: its Scene3D index in `ps2_scene` (`ps2_scene3d_index`), if the area has one.
    pub primary: Option<usize>,
    /// Every room that holds the area's model (`ps2_rooms`, `R13#12;...`): scene and room index.
    pub rooms: Vec<(String, usize)>,
}

/// The PS2 scenario of a DS chapter (`C08` → `R10`) by `data/ult/scenario.toml` (`SIDtoRID`: chapters 8–10 are R10, R08, R09,
/// 14 on are one up, `R14` being absent; `sunpetal-ee` Y-59).
pub fn ps2_chapter(ds: &str) -> Option<&'static str> {
    static T: &str = include_str!("../../../../data/ult/scenario.toml");
    let val = |l: &'static str, k: &str| l.strip_prefix(k).map(|v| v.trim().trim_matches('"'));
    let mut ps2 = None;
    for l in T.lines() {
        if l.starts_with("[[scenario]]") {
            ps2 = None;
        } else if let Some(v) = val(l, "ps2 =") {
            ps2 = Some(v);
        } else if val(l, "ds =") == Some(ds) {
            return ps2;
        }
    }
    None
}

/// The room of a DS scene on a map shown by several rooms (`A19`, `A20`): `data/ult/room_by_scene.tsv` (`sunpetal-ee` Y-59,
/// by the scene's chapter, its text and the rooms with the map's model).
pub fn room_by_scene(map: u32, ds_scene: &str) -> Option<(String, usize)> {
    static T: &str = include_str!("../../../../data/ult/room_by_scene.tsv");
    let area = format!("A{:02}", map);
    T.lines().skip(1).find_map(|l| {
        let x: Vec<&str> = l.split('\t').collect();
        if x.first() != Some(&area.as_str()) || x.get(1) != Some(&ds_scene) {
            return None;
        }
        Some((x.get(5)?.to_string(), x.get(6)?.parse().ok()?))
    })
}

/// The DS chapter of a scene, `C12_05` and `A12_03` both `C12` (an area's own scenes go with the chapter's).
fn chapter_of(ds_scene: &str) -> Option<String> {
    let n = ds_scene.get(1..3).filter(|n| n.bytes().all(|b| b.is_ascii_digit()))?;
    matches!(ds_scene.as_bytes().first(), Some(b'C' | b'A')).then(|| format!("C{}", n))
}

/// The room of a scene that `room_by_scene` does not list, by the listed scenes of the same map and chapter, if they all name one
/// (`sunpetal-ee` Y-65: a map shown in a chapter by a room that holds its model as `also`, e.g. A62 in C12 → R12#0).
pub fn room_by_chapter(map: u32, ds_scene: &str) -> Option<(String, usize)> {
    static T: &str = include_str!("../../../../data/ult/room_by_scene.tsv");
    let area = format!("A{:02}", map);
    let chapter = chapter_of(ds_scene)?;
    let mut found: Option<(String, usize)> = None;
    for l in T.lines().skip(1) {
        let x: Vec<&str> = l.split('\t').collect();
        if x.first() != Some(&area.as_str()) || x.get(1).and_then(|s| chapter_of(s)).as_deref() != Some(chapter.as_str()) {
            continue;
        }
        let r = (x.get(5)?.to_string(), x.get(6)?.parse().ok()?);
        match &found {
            Some(f) if *f != r => return None,
            _ => found = Some(r),
        }
    }
    found
}

/// The PS2 -> DS shift of a DS map's world (`data/ult/areas.toml`, the `shift` its PS2 model was aligned by: DS = PS2 + shift,
/// DS world units), `None` for a map not aligned. A46 is (16; −18,6; −13), most maps are at 0.
pub fn area_shift(map: u32) -> Option<[f64; 3]> {
    static T: &str = include_str!("../../../../data/ult/areas.toml");
    let file = format!("file = \"Model/Area/A{:02}/", map);
    let mut here = false;
    for l in T.lines() {
        if l.starts_with("[[area]]") {
            here = false;
        } else if l.starts_with(&file) {
            here = true;
        } else if let (true, Some(v)) = (here, l.strip_prefix("shift =")) {
            let n: Vec<f64> = v.trim().trim_matches(|c| c == '[' || c == ']').split(',').filter_map(|x| x.trim().parse().ok()).collect();
            return (n.len() == 3).then(|| [n[0], n[1], n[2]]);
        }
    }
    None
}

impl MapRow {
    /// The room of this area for the DS scene `ds_scene` (`C13_12`): the scene's own room on a list map (`room_by_scene`), else the
    /// one room the listed scenes of its chapter on this map name (`room_by_chapter`), else the
    /// candidate of that scene's chapter (`ps2_chapter`), else the primary one (`Y-38`'s rule).
    pub fn room_for(&self, ds_scene: Option<&str>) -> Option<(String, usize)> {
        if let Some(r) = ds_scene.and_then(|s| room_by_scene(self.map, s).or_else(|| room_by_chapter(self.map, s))) {
            return Some(r);
        }
        let chapter = ds_scene.and_then(|s| s.get(..3)).and_then(ps2_chapter);
        if let Some(r) = chapter.and_then(|p| self.rooms.iter().find(|(s, _)| s == p)) {
            return Some(r.clone());
        }
        match (self.ps2_scene.as_str(), self.primary) {
            ("", _) | (_, None) => None,
            (s, Some(i)) => Some((s.to_string(), i)),
        }
    }
}

pub fn parse_maps(text: &str) -> R<Vec<MapRow>> {
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().ok_or("empty maps.tsv")?.split('\t').collect();
    let col = |n: &str| head.iter().position(|h| *h == n).ok_or_else(|| format!("maps.tsv has no column {}", n));
    let (a, m, s, p, st, c, ch) = (col("ds_area")?, col("ds_model")?, col("ps2_scene")?, col("ps2_model")?, col("status")?, col("confidence")?, col("chapter")?);
    let (idx, rooms) = (head.iter().position(|h| *h == "ps2_scene3d_index"), head.iter().position(|h| *h == "ps2_rooms"));
    lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let x: Vec<&str> = l.split('\t').collect();
            let get = |i: usize| x.get(i).map(|s| s.to_string()).ok_or_else(|| format!("short row: {}", l));
            let map = get(a)?.strip_prefix('A').and_then(|n| n.parse().ok()).ok_or_else(|| format!("ds_area in {}", l))?;
            let primary = idx.and_then(|i| x.get(i)).and_then(|v| v.parse().ok());
            let rooms = rooms
                .and_then(|i| x.get(i))
                .map(|v| v.split(';').filter_map(|r| r.split_once('#').and_then(|(s, i)| Some((s.to_string(), i.parse().ok()?)))).collect())
                .unwrap_or_default();
            Ok(MapRow { map, ds_model: get(m)?, ps2_scene: get(s)?, ps2_model: get(p)?, status: get(st)?, confidence: get(c)?, chapter: get(ch)?, primary, rooms })
        })
        .collect()
}

/// The export folder (`out/export/v1`).
pub struct Export {
    root: PathBuf,
}

impl Export {
    pub fn open(root: impl Into<PathBuf>) -> R<Export> {
        let root = root.into();
        if root.join("manifest.json").is_file() {
            Ok(Export { root })
        } else {
            Err(format!("{}: no manifest.json, not an export", root.display()))
        }
    }

    fn read(&self, rel: &str) -> R<String> {
        std::fs::read_to_string(self.root.join(rel)).map_err(|e| format!("{}: {}", rel, e))
    }

    pub fn cameras(&self, scene: &str) -> R<Vec<SceneCamera>> {
        parse_cameras(&self.read(&format!("cameras/{}.json", scene))?)
    }

    pub fn scene(&self, scene: &str) -> R<SceneData> {
        parse_scene(&self.read(&format!("scenes/{}.json", scene))?)
    }

    pub fn maps(&self) -> R<Vec<MapRow>> {
        parse_maps(&self.read("maps.tsv")?)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAMERAS: &str = r#"{"scene":"R01","scene3d":[{"index":0,"record":1,"errors":[],
      "camera":{"id":0,"flag":256,"start_path":1,"scale":1.0,"target":[0,0,0],
        "paths":[{"flag":1,"lastframe":30,"nkeys":2,"keys":[
          {"frame":0,"theta":0,"px":-172,"py":202,"pz":144,"rx":0,"ry":-3.14,"phai":0,"param_t":0,"param_a":0,"param_b":0,"param_c":0},
          {"frame":30,"theta":0,"px":-181,"py":203,"pz":90,"rx":0,"ry":-3.0,"phai":0,"param_t":1,"param_a":0,"param_b":0,"param_c":0}]}]},
      "camera_areas":[{"index":1,"mode":2,"npoints":0,"path_dir":0,"shape":3,"fields":[117.5,-188.5,113.5,81.5]}],
      "camera_points":[{"x":-163.25,"y":186.5,"z":145.5,"rx":0.25,"ry":0.96,"rz":0}]}]}"#;

    const SCENE: &str = r#"{"scene":"R01","scene3d":[{"index":0,"record":1,
      "hit":[{"enabled":0,"shape":3,"x0":-221.5,"z0":200.5,"dx":123.0,"dz":29.5},
             {"enabled":1,"shape":2,"cx":-116.5,"cz":86.5,"rx":11.0,"rz":12.0},
             {"enabled":0,"shape":1,"points":[[-222.5,-174.0],[-174.5,-172.5],[-221.5,-131.5]]}],
      "height":[{"enabled":0,"points":[[-70.5,186,265.5,1],[-274.5,186,263.5,1],[-180.5,186,141.5,1]]}]}],
      "light":{"ambient":[0,0,0],"source":"default","lights":[{"dir":[0.5,1.5,1.0],"color":[1,1,1]}],
        "matrix":[[0.5,0.5,0.5,0],[1.5,1.5,1.5,0],[1,1,1,0],[0,0,0,1]]},
      "fog":{"enabled":false,"near":2500,"far":10000,"power":1,"color":[192,192,192]}}"#;

    #[test]
    fn a_scene_camera_reads() {
        let c = parse_cameras(CAMERAS).unwrap();
        assert_eq!(c.len(), 1);
        let cam = c[0].camera.as_ref().unwrap();
        assert_eq!((cam.flag, cam.paths.len(), cam.paths[0].keys.len(), cam.paths[0].last_frame), (256, 1, 2, 30));
        assert_eq!(cam.paths[0].keys[1].pos, [-181.0, 203.0, 90.0]);
        assert_eq!((c[0].areas[0].mode, c[0].areas[0].fields.len(), c[0].points[0].pos), (2, 4, [-163.25, 186.5, 145.5]));
    }

    #[test]
    fn collision_light_and_fog_read() {
        let s = parse_scene(SCENE).unwrap();
        let a = &s.areas[0];
        assert!(matches!(a.hit[0].shape, HitShape::Rect { dx, .. } if dx == 123.0));
        assert!(a.hit[1].enabled && matches!(a.hit[1].shape, HitShape::Ellipse { rx, .. } if rx == 11.0));
        assert!(matches!(&a.hit[2].shape, HitShape::Polygon(p) if p.len() == 3));
        assert_eq!(a.height[0].points[2], [-180.5, 186.0, 141.5, 1.0]);
        let l = s.light.unwrap();
        assert_eq!((l.dir, l.source.as_str(), l.matrix[1][0]), ([0.5, 1.5, 1.0], "default", 1.5));
        let g = s.fog.unwrap();
        assert_eq!((g.enabled, g.near, g.far, g.color), (false, 2500.0, 10000.0, [192; 3]));
    }

    #[test]
    fn a_bad_shape_is_an_error() {
        assert!(parse_scene(r#"{"scene3d":[{"index":0,"record":1,"hit":[{"enabled":0,"shape":9}]}]}"#).is_err());
    }

    #[test]
    fn the_map_table_reads() {
        let t = "ds_area\tds_model\tps2_scene\tps2_model\tstatus\tconfidence\tchapter\nA16\tno16_hatake\tR15\tf13a780221\tswap\tmedium\tC14\n";
        let m = parse_maps(t).unwrap();
        assert_eq!((m[0].map, m[0].ps2_scene.as_str(), m[0].confidence.as_str()), (16, "R15", "medium"));
        assert!(parse_maps("a\tb\n").is_err());
    }

    #[test]
    fn a_room_follows_the_ds_chapter_and_falls_back_to_the_primary() {
        let t = "ds_area\tds_model\tps2_scene\tps2_scene3d_index\tps2_model\tstatus\tconfidence\tchapter\tps2_rooms\n\
                 A45\tm\tR00\t1\tx\tswap\tlist\t\tR00#1;R07#2;R15#5\nA23\tm\t\t\tx\tnone\tlow\t\t\n";
        let m = parse_maps(t).unwrap();
        assert_eq!(m[0].room_for(Some("C07_33")), Some(("R07".into(), 2)));
        // chapter 14 is PS2 R15; chapter 3 has no candidate: the primary
        assert_eq!(m[0].room_for(Some("C14_06")), Some(("R15".into(), 5)));
        assert_eq!(m[0].room_for(Some("C03_01")), Some(("R00".into(), 1)));
        assert_eq!(m[0].room_for(None), Some(("R00".into(), 1)));
        assert_eq!(m[1].room_for(Some("C07_33")), None);
    }

    #[test]
    fn chapters_8_to_10_are_the_scenarios_order_and_a_list_map_takes_the_scenes_room() {
        assert_eq!((ps2_chapter("C00"), ps2_chapter("C07"), ps2_chapter("C08")), (Some("OP"), Some("R07"), Some("R10")));
        assert_eq!((ps2_chapter("C09"), ps2_chapter("C10"), ps2_chapter("C14")), (Some("R08"), Some("R09"), Some("R15")));
        assert_eq!(ps2_chapter("C19"), None);
        let t = "ds_area\tds_model\tps2_scene\tps2_scene3d_index\tps2_model\tstatus\tconfidence\tchapter\tps2_rooms\n\
                 A45\tm\tR00\t1\tx\tswap\tlist\t\tR00#1;R10#3;R08#4\nA19\tm\tR00\t0\tx\tswap\tlist\t\tR00#0\n";
        let m = parse_maps(t).unwrap();
        assert_eq!(m[0].room_for(Some("C08_02")), Some(("R10".into(), 3)));
        assert_eq!(m[0].room_for(Some("C09_02")), Some(("R08".into(), 4)));
        // a list map: the table's room of the scene, whatever the row's candidates
        assert_eq!(m[1].room_for(Some("C08_02")), Some(("R10".into(), 5)));
        // Y-65: the lighthouse A62 is R12#0 in chapter 12 and R15#17 in 14, also for a scene the table does not list
        assert_eq!(room_by_chapter(62, "C12_05"), Some(("R12".into(), 0)));
        assert_eq!((room_by_scene(62, "C12_05"), room_by_chapter(62, "A14_07")), (None, Some(("R15".into(), 17))));
        assert_eq!(room_by_chapter(62, "C11_01"), None);
        assert_eq!(room_by_scene(19, "C19_01"), None);
        assert!(room_by_scene(20, "C08_02").is_none());
    }

    #[test]
    fn each_map_has_its_own_shift() {
        let a46 = area_shift(46).unwrap();
        assert!((a46[0] - 16.0).abs() < 0.01 && (a46[1] + 18.6).abs() < 0.01 && (a46[2] + 13.0).abs() < 0.01, "{:?}", a46);
        assert!(area_shift(19).unwrap().iter().all(|v| v.abs() < 0.01));
        assert_eq!(area_shift(99), None);
    }

    /// With the real export (`SUNPETAL_EE_EXPORT=…/out/export/v1`): every scene reads, and the numbers of the notes hold.
    #[test]
    fn the_real_export_reads() {
        let Some(root) = std::env::var_os("SUNPETAL_EE_EXPORT") else { return };
        let e = Export::open(root).unwrap();
        let maps = e.maps().unwrap();
        assert!(maps.iter().any(|m| m.map == 85 && m.ps2_scene == "OP"));
        let (mut rect, mut ell, mut poly, mut tri) = (0, 0, 0, 0);
        for scene in std::fs::read_dir(e.root().join("scenes")).unwrap().filter_map(|x| x.ok()).filter_map(|x| x.path().file_stem().map(|s| s.to_string_lossy().into_owned())) {
            let s = e.scene(&scene).unwrap();
            e.cameras(&scene).unwrap();
            for a in &s.areas {
                tri += a.height.len();
                for h in &a.hit {
                    match h.shape {
                        HitShape::Rect { .. } => rect += 1,
                        HitShape::Ellipse { .. } => ell += 1,
                        HitShape::Polygon(_) => poly += 1,
                    }
                }
            }
        }
        // `notes/formats/hit.md`: rect 4933, ellipse 1970, line 3477, height triangles 10207
        assert_eq!((rect, ell, poly, tri), (4933, 1970, 3477, 10207));
    }
}
