//! Scene lighting and fog parameters imported from `data/ult/lights.tsv` (X-15, У6.4).

use std::sync::OnceLock;

const LIGHTS_TSV: &str = include_str!("../../../data/ult/lights.tsv");

#[derive(Clone, Debug, PartialEq)]
pub struct SceneLight {
    pub scene: String,
    pub scene3d_records: u32,
    pub source: String,
    pub nlights: u32,
    pub dir: [f32; 3],
    pub color: [f32; 3],
    pub ambient: [f32; 3],
    pub fog_enabled: bool,
    pub fog_color: [u8; 3],
    pub fog_near: f32,
    pub fog_far: f32,
    pub fog_power: f32,
    pub matrix_hash: String,
}

fn parse_vec3(s: &str) -> Option<[f32; 3]> {
    let mut it = s.split(',');
    Some([it.next()?.trim().parse().ok()?, it.next()?.trim().parse().ok()?, it.next()?.trim().parse().ok()?])
}

fn parse_rgb8(s: &str) -> Option<[u8; 3]> {
    let mut it = s.split(',');
    Some([it.next()?.trim().parse().ok()?, it.next()?.trim().parse().ok()?, it.next()?.trim().parse().ok()?])
}

pub fn parse_lights_tsv(text: &str) -> Vec<SceneLight> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if i == 0 || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 13 {
            continue;
        }
        let (Some(dir), Some(color), Some(ambient), Some(fog_color)) = (parse_vec3(cols[4]), parse_vec3(cols[5]), parse_vec3(cols[6]), parse_rgb8(cols[8])) else {
            continue;
        };
        out.push(SceneLight {
            scene: cols[0].to_string(),
            scene3d_records: cols[1].parse().unwrap_or(0),
            source: cols[2].to_string(),
            nlights: cols[3].parse().unwrap_or(1),
            dir,
            color,
            ambient,
            fog_enabled: cols[7] != "0",
            fog_color,
            fog_near: cols[9].parse().unwrap_or(0.0),
            fog_far: cols[10].parse().unwrap_or(0.0),
            fog_power: cols[11].parse().unwrap_or(1.0),
            matrix_hash: cols[12].to_string(),
        });
    }
    out
}

pub fn all() -> &'static [SceneLight] {
    static TABLE: OnceLock<Vec<SceneLight>> = OnceLock::new();
    TABLE.get_or_init(|| parse_lights_tsv(LIGHTS_TSV))
}

pub fn for_scene(scene: &str) -> Option<&'static SceneLight> {
    all().iter().find(|r| r.scene.eq_ignore_ascii_case(scene))
}

/// Default PS2 `CGIGMANAGER::GetLightMatrix` (0x132370) light matrix (`light.md` §1).
/// Columns 0..2 are `dir[0] = (0.5, 1.5, 1.0)` multiplied by `color[0] = (1, 1, 1)`; ambient is `(0, 0, 0)`.
pub const PS2_DEFAULT_LIGHT_MATRIX: [[f32; 4]; 4] = [[0.5, 0.5, 0.5, 0.0], [1.5, 1.5, 1.5, 0.0], [1.0, 1.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// Computes the PS2 cel-ramp intensity `max((L * normal).x, 0.0)` matching `GIGCMan`/`GIGEMan` (`light.md` §1).
pub fn ps2_cel_intensity(normal: [f32; 3], light_matrix: [[f32; 4]; 4]) -> f32 {
    let x = light_matrix[0][0] * normal[0] + light_matrix[1][0] * normal[1] + light_matrix[2][0] * normal[2];
    x.max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_20_scenes_including_chapter_1() {
        let rows = all();
        assert_eq!(rows.len(), 20);
        let r01 = for_scene("R01").expect("R01 light entry");
        assert_eq!(r01.nlights, 1);
        assert_eq!(r01.dir, [0.5, 1.5, 1.0]);
        assert_eq!(r01.color, [1.0, 1.0, 1.0]);
        assert_eq!(r01.ambient, [0.0, 0.0, 0.0]);
        assert!(!r01.fog_enabled);
        assert_eq!(r01.fog_color, [192, 192, 192]);
        assert_eq!(r01.matrix_hash, "f5e5d3af9cd1");
        assert!(for_scene("OP").is_some() && for_scene("R19").is_some());
    }

    #[test]
    fn ps2_cel_intensity_matches_get_light_matrix() {
        assert!((ps2_cel_intensity([0.0, 1.0, 0.0], PS2_DEFAULT_LIGHT_MATRIX) - 1.5).abs() < 1e-6);
        assert!((ps2_cel_intensity([1.0, 0.0, 0.0], PS2_DEFAULT_LIGHT_MATRIX) - 0.5).abs() < 1e-6);
        assert!((ps2_cel_intensity([0.0, 0.0, 1.0], PS2_DEFAULT_LIGHT_MATRIX) - 1.0).abs() < 1e-6);
        assert_eq!(ps2_cel_intensity([-1.0, -1.0, -1.0], PS2_DEFAULT_LIGHT_MATRIX), 0.0);
    }
}
