//! PS2 post-effect scene gating imported from `data/ult/post_effects.tsv` (X-17/F-172, Y-86/F-310, У6.9).

use std::sync::OnceLock;

const POST_EFFECTS_TSV: &str = include_str!("../../../data/ult/post_effects.tsv");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostEffectRule {
    pub effect: String,
    pub ps2_func: String,
    pub ps2_scenes: Vec<String>,
    pub event_id: Option<u32>,
    pub kind: String,
    pub active_in_game: bool,
    pub params: String,
}

impl PostEffectRule {
    pub fn applies_to(&self, scene: &str) -> bool {
        if !self.active_in_game {
            return false;
        }
        self.ps2_scenes.iter().any(|s| s == "ALL" || s.eq_ignore_ascii_case(scene))
    }
}

pub fn parse_post_effects_tsv(text: &str) -> Vec<PostEffectRule> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if i == 0 || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 7 {
            continue;
        }
        let scenes = cols[2].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let event_id = cols[3].parse::<u32>().ok();
        out.push(PostEffectRule {
            effect: cols[0].to_string(),
            ps2_func: cols[1].to_string(),
            ps2_scenes: scenes,
            event_id,
            kind: cols[4].to_string(),
            active_in_game: cols[5] == "1",
            params: cols[6].to_string(),
        });
    }
    out
}

pub fn all() -> &'static [PostEffectRule] {
    static TABLE: OnceLock<Vec<PostEffectRule>> = OnceLock::new();
    TABLE.get_or_init(|| parse_post_effects_tsv(POST_EFFECTS_TSV))
}

pub fn is_active(effect: &str, scene: &str) -> bool {
    all().iter().find(|r| r.effect == effect).is_some_and(|r| r.applies_to(scene))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn post_effects_enable_only_in_listed_scenes() {
        assert_eq!(all().len(), 5);
        assert!(is_active("prev_frame_blend", "R01"));
        assert!(is_active("fade", "C02_01"));
        assert!(is_active("whiteFlush", "R11"));
        assert!(!is_active("whiteFlush", "R01"));
        assert!(is_active("npReverse", "R13"));
        assert!(!is_active("npReverse", "R05"));
        // Dead code in PS2 events (F-310): never active anywhere.
        assert!(!is_active("afterimage", "R05"));
        assert!(!is_active("afterimage", "R06"));
    }
}
