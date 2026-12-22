//! Character face expression (`SETFACE2` ↔ `FaceDisp`) and eye-blink (`WINK` ↔ `WCharaBlinkTextureHeader`)
//! state tracker driven by `data/ult/faces.toml` (docs/ULTIMATE-IMPORT.md, У5.9).
//!
//! Follows the Y-85/F-309 rules:
//! - DS `expr == 0` -> PS2 `left` (fallback `center` / `right`)
//! - DS `expr != 0` -> PS2 `right` (fallback `center` / `left`)
//! - DS `id == -1` or `side == 2` -> `FaceHideChara` (clears active face expression)
//! - DS `id < -1` -> character `-id` with hidden nameplate
//! - Eye blink: `WINK(id, 0)` open (reset `mBlinkCounter = 182`), `1` closed (`full`), `2` auto (~3 s @ 60 Hz).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const FACES_TOML: &str = include_str!("../../../data/ult/faces.toml");

/// `CGIGMANAGER.mBlinkCounter` reset value on PS2 (~3 s at 60 Hz).
pub const BLINK_COUNTER_RESET: u16 = 182;

/// One row from `data/ult/faces.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceEntry {
    pub ds_id: u32,
    pub ps2_name_id: u32,
    pub expr0_dir: String,
    pub expr0_sha: String,
    pub expr1_dir: String,
    pub expr1_sha: String,
    pub blink_half_sha: String,
    pub blink_full_sha: String,
}

impl FaceEntry {
    pub fn has_blink(&self) -> bool {
        !self.blink_half_sha.is_empty() || !self.blink_full_sha.is_empty()
    }

    pub fn for_expr(&self, expr: u32) -> (&str, &str) {
        if expr == 0 {
            (&self.expr0_dir, &self.expr0_sha)
        } else {
            (&self.expr1_dir, &self.expr1_sha)
        }
    }
}

/// Live expression/blink state for one character (`ds_id`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharFaceState {
    pub ds_id: u32,
    pub expr: Option<u8>,
    pub face_dir: String,
    pub face_sha: String,
    /// `0` open, `1` closed, `2` auto (default).
    pub blink_mode: u8,
    pub blink_counter: u16,
    /// `0` open, `1` half, `2` full.
    pub blink_state: u8,
    pub setface2_tags: u64,
    pub face_changes: u64,
    pub wink_tags: u64,
}

impl CharFaceState {
    fn new(ds_id: u32) -> Self {
        Self {
            ds_id,
            expr: None,
            face_dir: "none".to_string(),
            face_sha: String::new(),
            blink_mode: 2,
            blink_counter: BLINK_COUNTER_RESET,
            blink_state: 0,
            setface2_tags: 0,
            face_changes: 0,
            wink_tags: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FacesSnapshot {
    pub enabled: bool,
    pub table_len: usize,
    pub with_blink: usize,
    pub total_setface2_tags: u64,
    pub total_face_changes: u64,
    pub total_wink_tags: u64,
    pub chars: Vec<CharFaceState>,
}

struct FaceTracker {
    table: HashMap<u32, FaceEntry>,
    with_blink: usize,
    states: HashMap<u32, CharFaceState>,
    total_setface2_tags: u64,
    total_face_changes: u64,
    total_wink_tags: u64,
    last_active_id: Option<u32>,
}

impl FaceTracker {
    fn from_toml(text: &str) -> Self {
        let table = parse_faces_toml(text);
        let with_blink = table.values().filter(|e| e.has_blink()).count();
        Self { table, with_blink, states: HashMap::new(), total_setface2_tags: 0, total_face_changes: 0, total_wink_tags: 0, last_active_id: None }
    }

    fn reset(&mut self) {
        self.states.clear();
        self.total_setface2_tags = 0;
        self.total_face_changes = 0;
        self.total_wink_tags = 0;
        self.last_active_id = None;
    }

    fn on_setface2(&mut self, id: i32, expr: u32, side: u32) {
        self.total_setface2_tags += 1;
        if id == -1 || side == 2 {
            // Explicit FaceHideChara (clears current portrait/face).
            let target = self.last_active_id.unwrap_or(1);
            let st = self.states.entry(target).or_insert_with(|| CharFaceState::new(target));
            st.expr = None;
            st.face_dir = "none".to_string();
            st.face_sha.clear();
            st.setface2_tags += 1;
            st.face_changes += 1;
            self.total_face_changes += 1;
            return;
        }
        let ds_id = if id < -1 { id.wrapping_neg() as u32 } else { id as u32 };
        let (dir, sha) = self
            .table
            .get(&ds_id)
            .map(|e| {
                let (d, s) = e.for_expr(expr);
                (d.to_string(), s.to_string())
            })
            .unwrap_or_else(|| (if expr == 0 { "left" } else { "right" }.to_string(), String::new()));
        let st = self.states.entry(ds_id).or_insert_with(|| CharFaceState::new(ds_id));
        st.expr = Some(if expr == 0 { 0 } else { 1 });
        st.face_dir = dir;
        st.face_sha = sha;
        st.setface2_tags += 1;
        st.face_changes += 1;
        self.total_face_changes += 1;
        self.last_active_id = Some(ds_id);
    }

    fn on_wink(&mut self, id: u32, mode: u32) {
        let st = self.states.entry(id).or_insert_with(|| CharFaceState::new(id));
        st.wink_tags += 1;
        self.total_wink_tags += 1;
        match mode {
            0 => {
                st.blink_mode = 0;
                st.blink_state = 0;
                st.blink_counter = BLINK_COUNTER_RESET;
            }
            1 => {
                st.blink_mode = 1;
                st.blink_state = 2;
            }
            _ => {
                st.blink_mode = 2;
                st.blink_counter = BLINK_COUNTER_RESET;
            }
        }
    }

    fn tick_blink(&mut self) {
        for st in self.states.values_mut() {
            if st.blink_mode != 2 {
                continue;
            }
            if st.blink_counter == 0 {
                st.blink_counter = BLINK_COUNTER_RESET;
                st.blink_state = 0;
            } else {
                st.blink_counter -= 1;
                st.blink_state = match st.blink_counter {
                    1..=4 => 2,
                    5..=8 => 1,
                    _ => 0,
                };
            }
        }
    }

    fn snapshot(&self) -> FacesSnapshot {
        let mut chars: Vec<CharFaceState> = self.states.values().cloned().collect();
        chars.sort_by_key(|c| c.ds_id);
        FacesSnapshot {
            enabled: enabled(),
            table_len: self.table.len(),
            with_blink: self.with_blink,
            total_setface2_tags: self.total_setface2_tags,
            total_face_changes: self.total_face_changes,
            total_wink_tags: self.total_wink_tags,
            chars,
        }
    }
}

fn parse_quoted(line: &str) -> Option<String> {
    let (_, rhs) = line.split_once('=')?;
    let rhs = rhs.trim();
    let s = rhs.strip_prefix('"')?.strip_suffix('"')?;
    Some(s.to_string())
}

fn parse_u32(line: &str) -> Option<u32> {
    let (_, rhs) = line.split_once('=')?;
    rhs.trim().parse().ok()
}

pub fn parse_faces_toml(text: &str) -> HashMap<u32, FaceEntry> {
    let mut out = HashMap::new();
    let mut cur: Option<FaceEntry> = None;
    let flush = |cur: &mut Option<FaceEntry>, out: &mut HashMap<u32, FaceEntry>| {
        if let Some(e) = cur.take() {
            if e.ds_id > 0 {
                out.insert(e.ds_id, e);
            }
        }
    };
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[face]]" {
            flush(&mut cur, &mut out);
            cur = Some(FaceEntry {
                ds_id: 0,
                ps2_name_id: 0,
                expr0_dir: String::new(),
                expr0_sha: String::new(),
                expr1_dir: String::new(),
                expr1_sha: String::new(),
                blink_half_sha: String::new(),
                blink_full_sha: String::new(),
            });
            continue;
        }
        if line.starts_with('[') {
            flush(&mut cur, &mut out);
            continue;
        }
        let Some(e) = cur.as_mut() else { continue };
        if line.starts_with("ds_id ") || line.starts_with("ds_id=") {
            if let Some(v) = parse_u32(line) {
                e.ds_id = v;
            }
        } else if line.starts_with("ps2_name_id ") || line.starts_with("ps2_name_id=") {
            if let Some(v) = parse_u32(line) {
                e.ps2_name_id = v;
            }
        } else if line.starts_with("expr0_dir ") || line.starts_with("expr0_dir=") {
            if let Some(v) = parse_quoted(line) {
                e.expr0_dir = v;
            }
        } else if line.starts_with("expr0_sha ") || line.starts_with("expr0_sha=") {
            if let Some(v) = parse_quoted(line) {
                e.expr0_sha = v;
            }
        } else if line.starts_with("expr1_dir ") || line.starts_with("expr1_dir=") {
            if let Some(v) = parse_quoted(line) {
                e.expr1_dir = v;
            }
        } else if line.starts_with("expr1_sha ") || line.starts_with("expr1_sha=") {
            if let Some(v) = parse_quoted(line) {
                e.expr1_sha = v;
            }
        } else if line.starts_with("blink_half_sha ") || line.starts_with("blink_half_sha=") {
            if let Some(v) = parse_quoted(line) {
                e.blink_half_sha = v;
            }
        } else if line.starts_with("blink_full_sha ") || line.starts_with("blink_full_sha=") {
            if let Some(v) = parse_quoted(line) {
                e.blink_full_sha = v;
            }
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn tracker() -> &'static Mutex<FaceTracker> {
    static T: OnceLock<Mutex<FaceTracker>> = OnceLock::new();
    T.get_or_init(|| Mutex::new(FaceTracker::from_toml(FACES_TOML)))
}

/// Enabled when `SUNPETAL_ULT_FACES` is `1`/`true`/`on`, or automatically when `SUNPETAL_ULT_CHARS` is set
/// (unless explicitly turned off with `0`/`false`/`off`).
pub fn enabled() -> bool {
    match std::env::var("SUNPETAL_ULT_FACES").as_deref() {
        Ok("0") | Ok("false") | Ok("off") => false,
        Ok("1") | Ok("true") | Ok("on") => true,
        _ => std::env::var_os("SUNPETAL_ULT_CHARS").is_some_and(|v| !v.is_empty()),
    }
}

pub fn on_setface2(id: i32, expr: u32, side: u32) {
    if !enabled() {
        return;
    }
    if let Ok(mut t) = tracker().lock() {
        t.on_setface2(id, expr, side);
    }
}

pub fn on_wink(id: u32, mode: u32) {
    if !enabled() {
        return;
    }
    if let Ok(mut t) = tracker().lock() {
        t.on_wink(id, mode);
    }
}

pub fn tick_blink() {
    if !enabled() {
        return;
    }
    if let Ok(mut t) = tracker().lock() {
        t.tick_blink();
    }
}

pub fn reset() {
    if let Ok(mut t) = tracker().lock() {
        t.reset();
    }
}

pub fn snapshot() -> FacesSnapshot {
    tracker().lock().map(|t| t.snapshot()).unwrap_or_else(|_| FacesSnapshot {
        enabled: false,
        table_len: 0,
        with_blink: 0,
        total_setface2_tags: 0,
        total_face_changes: 0,
        total_wink_tags: 0,
        chars: Vec::new(),
    })
}

pub fn state_for(ds_id: u32) -> Option<CharFaceState> {
    if !enabled() {
        return None;
    }
    tracker().lock().ok().and_then(|t| t.states.get(&ds_id).cloned())
}

/// Install read-only ARM watches on `SETFACE2` (`0x0204_9179`) and `WINK` (`0x0204_A4FD`) when the corresponding
/// native handler is not installed (so `charfaces` works identically with ARM and `SUNPETAL_NATIVE=1`).
#[cfg(feature = "debug-tools")]
pub fn install_arm_watches() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if !enabled() || INSTALLED.swap(true, Ordering::Relaxed) {
        return;
    }
    const CMD_PTR_ADDR: u32 = 0x0207_596C + 0x1C;
    const SETFACE2_ADDR: u32 = 0x0204_9179;
    const WINK_ADDR: u32 = 0x0204_A4FD;
    if !crate::nativefx::wanted() {
        crate::nds::debug::watch(9, SETFACE2_ADDR, |c| {
            let cp = c as *const _ as *mut _;
            let cmd = unsafe { crate::services::mem_read32(cp, CMD_PTR_ADDR) };
            if cmd == 0 {
                return;
            }
            let id = unsafe { crate::services::mem_read32(cp, cmd + 8) } as i32;
            let expr = unsafe { crate::services::mem_read32(cp, cmd + 0xC) };
            let side = unsafe { crate::services::mem_read32(cp, cmd + 0x10) };
            on_setface2(id, expr, side);
        });
    }
    if !crate::nativechar::wanted() {
        crate::nds::debug::watch(9, WINK_ADDR, |c| {
            let cp = c as *const _ as *mut _;
            let cmd = unsafe { crate::services::mem_read32(cp, CMD_PTR_ADDR) };
            if cmd == 0 {
                return;
            }
            let id = unsafe { crate::services::mem_read32(cp, cmd + 8) };
            let mode = unsafe { crate::services::mem_read32(cp, cmd + 0xC) };
            on_wink(id, mode);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_embedded_faces_toml() {
        let t = parse_faces_toml(FACES_TOML);
        assert_eq!(t.len(), 41);
        assert_eq!(t.values().filter(|e| e.has_blink()).count(), 17);
        let c1 = &t[&1];
        assert_eq!(c1.ps2_name_id, 0);
        assert_eq!(c1.expr0_dir, "left");
        assert!(c1.expr0_sha.starts_with("64eaa7f4"));
        assert_eq!(c1.expr1_dir, "right");
        assert!(c1.expr1_sha.starts_with("d02fc918"));
        assert!(c1.blink_half_sha.starts_with("6b38585a"));
        assert!(c1.blink_full_sha.starts_with("1158e1a1"));
    }

    #[test]
    fn tracks_setface2_hide_and_blink_cycle() {
        let mut tr = FaceTracker::from_toml(FACES_TOML);
        tr.on_setface2(1, 0, 0);
        assert_eq!(tr.states[&1].face_dir, "left");
        assert!(tr.states[&1].face_sha.starts_with("64eaa7f4"));
        tr.on_setface2(1, 1, 0);
        assert_eq!(tr.states[&1].face_dir, "right");
        assert!(tr.states[&1].face_sha.starts_with("d02fc918"));
        tr.on_setface2(-1, 0, 2);
        assert_eq!(tr.states[&1].expr, None);
        assert_eq!(tr.total_setface2_tags, 3);
        assert_eq!(tr.total_face_changes, 3);

        tr.on_wink(1, 1);
        assert_eq!(tr.states[&1].blink_state, 2);
        tr.on_wink(1, 0);
        assert_eq!(tr.states[&1].blink_state, 0);
        tr.on_wink(1, 2);
        let mut saw_half = false;
        let mut saw_full = false;
        for _ in 0..BLINK_COUNTER_RESET + 2 {
            tr.tick_blink();
            match tr.states[&1].blink_state {
                1 => saw_half = true,
                2 => saw_full = true,
                _ => {}
            }
        }
        assert!(saw_half && saw_full);
    }
}
