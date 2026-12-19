//! The settings, kept in a TOML file in the user's configuration folder, with named profiles
//! beside it. Every field has a default, so a file from an older version, or with fields left out,
//! still loads; a file that does not parse is set aside and the defaults used.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sunpetal_runtime::nds;
use winit::keyboard::KeyCode;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Video {
    /// The 3D's internal resolution, times the DS's (1-8).
    pub res: usize,
    /// Linear filtering of the screens (else the nearest pixel).
    pub linear: bool,
    /// The layout's name (`layout::all`).
    pub layout: String,
    /// In the `single` layout: whether the lower screen is the one shown.
    pub lower: bool,
    /// In the `overlay` layout: whether the panel with the lower screen is open.
    pub panel: bool,
    /// With one screen shown (upper only): the lower screen's counter on it, in the corner.
    pub counter: bool,
    /// In the `single` layout: the screen follows the game (the lower for a menu, the upper for a
    /// scene) instead of the choice in `lower`.
    pub auto: bool,
    /// The 3D view is widened to the window's shape when the upper screen is shown alone (more of the
    /// scene at the sides, not a stretched picture).
    pub wide: bool,
    /// The widest shape (width over height) the 3D view is widened to, 0: as wide as the window (up to the engine's limit).
    pub wide_limit: f32,
    /// The bars of a window that is not the picture's shape take the colour of the picture's edge
    /// when it is all one (a logo on white), instead of the glow.
    pub bars_match: bool,
    /// How the picture fills the window: `fit`, `integer`, `fill` or `stretch` (`layout::Mode`).
    pub fit: String,
    /// The width of a pixel over its height (1: square), 0.5 to 2.
    pub pixel_aspect: f32,
    /// With one screen shown: the logos at the start, which are on both screens, one after another.
    pub logos_in_turn: bool,
    /// The dial puzzle, which is read above and worked below: `inset` (the upper screen whole, the lower a panel in
    /// its corner, as on the PS2) or `side` (both screens side by side).
    pub puzzle: String,
    /// The dialogue lines: `crisp` (the app draws them in the window's resolution), `pixel` (the game's own raster text)
    /// or `auto` (crisp from 2 window pixels to a DS pixel).
    pub dialogue_text: String,
    /// The font of the crisp dialogue text: `nunito` (default), `noto`, `rubik` or `ubuntu` (`fonts::DIALOGUE_FONTS`).
    pub dialogue_font: String,
    /// The window takes the shape of the chosen layout's picture when the layout changes (no bars at the sides).
    pub follow_shape: bool,
    pub fullscreen: bool,
    /// Behind the screens: "edge" (a lone screen's edge rows run on), "glow" (their colours, blurred) or "black".
    pub background: String,
    /// Speed figures over the picture (frame, fps, time per frame).
    pub show_stats: bool,
    /// A data file (`.spdata`) or a folder of replacement textures (empty: none); read when the game starts.
    pub texture_pack: String,
    /// A folder or a data file of 2D pictures (the case's icons and backgrounds, stage 8е); empty: the 2D part of the
    /// data file in use. The variable `SUNPETAL_PACK_2D` wins over it. Read when the game starts.
    pub pack_2d: String,
    /// The engine that draws the 3D: `software` (the reference) or `gpu` (the device; the software
    /// one takes over, with a note, if it cannot be made).
    pub renderer: String,
    /// The window's size in logical points when it was closed.
    pub window: [u32; 2],
    /// The variant drawn for each group of the 2D pack's variant pictures (`digits`: the dial's digits; `original`:
    /// the game's own sprites); a group left out draws its default. Last: a table.
    pub pack_variants: BTreeMap<String, String>,
    /// The graphics level chosen in the short menu: `standard` (the game's own pictures: no packs), `enhanced` (the
    /// packs: PS2 textures and the redrawn 2D) or `ultimate` (the same and the PS2 models, K-241: offered when the data
    /// holds models, otherwise it draws as `enhanced`). F12 swaps `standard` and `enhanced` for the session.
    pub graphics: String,
}

/// The engine a fresh setting names: the graphics card everywhere (faster in every measured setting
/// on the phone and the Mac, parity with the software engine on both, `docs/GPU-BACKEND.md` 9.6);
/// the software engine stays the reference and the fallback.
pub fn default_renderer() -> &'static str {
    "gpu"
}

/// The 3D engine a setting or `--renderer` names (`software` or `gpu`, any case).
pub fn parse_renderer(name: &str) -> Option<nds::Renderer> {
    match name.to_ascii_lowercase().as_str() {
        "software" => Some(nds::Renderer::Software),
        "gpu" => Some(nds::Renderer::Gpu),
        _ => None,
    }
}

impl Default for Video {
    fn default() -> Video {
        Video {
            res: 2,
            linear: true,
            layout: "stacked".into(),
            lower: false,
            panel: false,
            counter: true,
            auto: true,
            wide: true,
            wide_limit: 0.0,
            bars_match: true,
            fit: "fit".into(),
            pixel_aspect: 1.0,
            logos_in_turn: true,
            puzzle: "side".into(),
            dialogue_text: "auto".into(),
            dialogue_font: "nunito".into(),
            follow_shape: false,
            fullscreen: false,
            background: "edge".into(),
            show_stats: false,
            texture_pack: String::new(),
            pack_2d: String::new(),
            renderer: default_renderer().into(),
            window: [512, 768],
            pack_variants: BTreeMap::new(),
            graphics: "enhanced".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Audio {
    /// 0.0-1.0.
    pub volume: f32,
    pub mute: bool,
}

impl Default for Audio {
    fn default() -> Audio {
        Audio { volume: 1.0, mute: false }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Input {
    /// The DS's button (`nds::KEY_NAMES`) to the key that presses it (a `winit` key code's name).
    pub keys: BTreeMap<String, String>,
    /// How far a stick must go to count as the D-pad (0.1-0.9).
    pub stick_threshold: f32,
    /// On-screen buttons: "auto" (on a phone), "on" or "off".
    pub touch_controls: String,
    /// A swipe turns the dial puzzle's dial (see `dial.rs`).
    pub dial_swipe: bool,
    /// Turn of the dial, in radians, for a swipe of one dial radius; negative turns the other way.
    pub dial_gain: f32,
    /// The pad's virtual stylus (the right stick): the screen's widths per second at full tilt.
    pub stylus_speed: f32,
    /// How far the right stick must go before the stylus moves (0-0.9).
    pub stylus_dead: f32,
    /// The stylus' ring goes out after this many seconds without the stick moving (0: stays).
    pub stylus_hide: f32,
}

impl Default for Input {
    fn default() -> Input {
        let k = |a: &str, b: &str| (a.to_string(), b.to_string());
        Input {
            keys: BTreeMap::from([
                k("A", "KeyZ"),
                k("B", "KeyX"),
                k("X", "KeyS"),
                k("Y", "KeyA"),
                k("L", "KeyQ"),
                k("R", "KeyW"),
                k("START", "Enter"),
                k("SELECT", "Backspace"),
                k("UP", "ArrowUp"),
                k("DOWN", "ArrowDown"),
                k("LEFT", "ArrowLeft"),
                k("RIGHT", "ArrowRight"),
            ]),
            stick_threshold: 0.5,
            touch_controls: "auto".into(),
            dial_swipe: false,
            dial_gain: 1.5,
            stylus_speed: 0.9,
            stylus_dead: 0.2,
            stylus_hide: 3.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Emulation {
    /// The machine waits while the menu is open.
    pub pause_in_menu: bool,
    /// Tab fast-forwards while held.
    pub fast_key: bool,
    /// A fast-forward button beside the menu button (a phone with the controls off).
    pub fast_button: bool,
    /// A skip button beside them: fast-forward until the picture stops changing.
    pub skip_button: bool,
    /// A click (a tap) while the logos at the start run races through them.
    pub click_skips_logos: bool,
    /// Stage 8ж.5: the GPU's 3D frame is not waited for at the end of a frame (the picture is a frame late). On by default since B-11.
    pub pipeline: bool,
}

impl Default for Emulation {
    fn default() -> Emulation {
        Emulation { pause_in_menu: true, fast_key: true, fast_button: true, skip_button: true, click_skips_logos: true, pipeline: true }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Interface {
    /// "auto" (the system's language), "en" or "ru".
    pub language: String,
    /// A font file (.ttf/.otf/.ttc) for the letters egui's own font lacks; empty: the OS's.
    pub font: String,
}

impl Default for Interface {
    fn default() -> Interface {
        Interface { language: "auto".into(), font: String::new() }
    }
}

/// The game itself.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Game {
    /// The ROM to play when none is named on the command line; empty: look in the usual folders.
    pub rom: String,
    /// The language of the translation in the data file to play with (`ru`); empty: the ROM's own
    /// text. Read when the game starts.
    pub language: String,
    /// The data file (`sunpetal.data`) the translation is taken from; empty: the texture setting's file when it is
    /// one (older configs), else none. A file without a translation is not an error: the ROM's text is played.
    pub data: String,
}

/// The languages the interface has.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    /// The language a locale name stands for (`ru_RU.UTF-8`, `ru-RU`, `en-US`...): Russian for
    /// Russian, else English.
    pub fn from_locale(locale: &str) -> Lang {
        let l = locale.trim().to_ascii_lowercase();
        if l == "ru" || l.starts_with("ru-") || l.starts_with("ru_") || l.starts_with("ru.") {
            Lang::Ru
        } else {
            Lang::En
        }
    }

    /// The language a setting names; "auto" asks the system.
    pub fn resolve(setting: &str) -> Lang {
        match setting {
            "ru" => Lang::Ru,
            "en" => Lang::En,
            "auto" => sys_locale::get_locale().map_or(Lang::En, |l| Lang::from_locale(&l)),
            // a language that has a table in ui/ (uitext.rs): English underneath
            _ => Lang::En,
        }
    }
}

/// Which menu START (and F1, Esc, the menu button) opens.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
#[derive(Default)]
pub struct Ui {
    /// The full settings menu instead of the short one (sound, screen, picture, saves). On by default
    /// where there are no buttons to reach the game's own menu (a phone).
    pub full_menu: bool,
}

/// Per-layer toggles for the "ultimate" graphics level (Р-6, У10.3).
/// Each layer is active only when `video.graphics == "ultimate"`, its section is present in the
/// data file, and its toggle here is true.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Ultimate {
    /// PS2 scene models (`MODL`).
    pub models: bool,
    /// PS2 characters and animations (`MODL` + `ANIM`, У5).
    pub chars: bool,
    /// PS2 lighting / materials (У6).
    pub light: bool,
    /// PS2 music and sound effects (`AUDI`, У7).
    pub audio: bool,
    /// PS2 movies (`MOVI`, У8).
    pub video: bool,
}

impl Default for Ultimate {
    fn default() -> Ultimate {
        Ultimate { models: true, chars: true, light: true, audio: true, video: true }
    }
}

/// Which ultimate replacement sections are available in the loaded data files / environment (У10.3).
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct UltimateCaps {
    pub models: bool,
    pub anim: bool,
    pub audio: bool,
    pub video: bool,
}

/// Section tag for PS2 movies (`MOVI`, У8.3).
pub const MOVI_TAG: &[u8; 4] = b"MOVI";

impl UltimateCaps {
    /// True if at least one ultimate section is available, making `Graphics -> Ultimate` selectable.
    pub fn any(self) -> bool {
        self.models || self.anim || self.audio || self.video
    }

    pub fn merge(self, other: Self) -> Self {
        Self { models: self.models || other.models, anim: self.anim || other.anim, audio: self.audio || other.audio, video: self.video || other.video }
    }

    pub fn from_tags(tags: &[[u8; 4]]) -> Self {
        Self {
            models: tags.contains(sunpetal_data::models::TAG),
            anim: tags.contains(sunpetal_data::anim::TAG),
            audio: tags.contains(sunpetal_data::audio::TAG),
            video: tags.contains(MOVI_TAG),
        }
    }

    /// Scans `SPDATA` containers for ultimate sections (`MODL`, `ANIM`, `AUDI`, `MOVI`).
    pub fn from_files<I, P>(paths: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: AsRef<std::path::Path>,
    {
        let mut caps = Self::default();
        for p in paths {
            let p = p.as_ref();
            if p.is_file() {
                if let Ok(tags) = sunpetal_data::container::Container::tags(p) {
                    caps = caps.merge(Self::from_tags(&tags));
                }
            }
        }
        caps
    }

    pub fn to_bits(self) -> u8 {
        (self.models as u8) | ((self.anim as u8) << 1) | ((self.audio as u8) << 2) | ((self.video as u8) << 3)
    }

    pub fn from_bits(bits: u8) -> Self {
        Self { models: bits & 1 != 0, anim: bits & 2 != 0, audio: bits & 4 != 0, video: bits & 8 != 0 }
    }

    /// Effective graphics level given the saved setting, the session F12 `originals` flag, and available sections.
    pub fn effective_level(self, graphics: &str, originals: bool) -> &'static str {
        if originals {
            "standard"
        } else if graphics == "ultimate" && self.any() {
            "ultimate"
        } else {
            "enhanced"
        }
    }

    pub fn models_active(self, graphics: &str, originals: bool, layers: &Ultimate) -> bool {
        self.effective_level(graphics, originals) == "ultimate" && self.models && layers.models
    }

    pub fn audio_active(self, graphics: &str, originals: bool, layers: &Ultimate) -> bool {
        self.effective_level(graphics, originals) == "ultimate" && self.audio && layers.audio
    }

    #[allow(dead_code)] // used by У8.6 movie player
    pub fn video_active(self, graphics: &str, originals: bool, layers: &Ultimate) -> bool {
        self.effective_level(graphics, originals) == "ultimate" && self.video && layers.video
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Default, Debug)]
#[serde(default)]
pub struct Settings {
    pub interface: Interface,
    pub ui: Ui,
    pub game: Game,
    pub video: Video,
    pub ultimate: Ultimate,
    pub audio: Audio,
    pub input: Input,
    pub emulation: Emulation,
    pub effects: crate::effects::Effects,
}

/// The keys the menu offers for a button, by the name `KeyCode`'s `Debug` gives them.
pub fn key_table() -> Vec<(String, KeyCode)> {
    use KeyCode::*;
    let all = [
        KeyA,
        KeyB,
        KeyC,
        KeyD,
        KeyE,
        KeyF,
        KeyG,
        KeyH,
        KeyI,
        KeyJ,
        KeyK,
        KeyL,
        KeyM,
        KeyN,
        KeyO,
        KeyP,
        KeyQ,
        KeyR,
        KeyS,
        KeyT,
        KeyU,
        KeyV,
        KeyW,
        KeyX,
        KeyY,
        KeyZ,
        Digit0,
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        Enter,
        Space,
        Backspace,
        ShiftLeft,
        ShiftRight,
        ControlLeft,
        ControlRight,
        AltLeft,
        AltRight,
        Comma,
        Period,
        Slash,
        Semicolon,
        Quote,
        BracketLeft,
        BracketRight,
        Backslash,
        Minus,
        Equal,
        Backquote,
        NumpadEnter,
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
    ];
    all.iter().map(|k| (format!("{:?}", k), *k)).collect()
}

/// The key a name stands for.
pub fn parse_key(name: &str) -> Option<KeyCode> {
    key_table().into_iter().find(|(n, _)| n == name).map(|(_, k)| k)
}

impl Settings {
    /// Whether the on-screen buttons are shown.
    pub fn touch_controls_on(&self) -> bool {
        match self.input.touch_controls.as_str() {
            "on" => true,
            "off" => false,
            _ => cfg!(target_os = "android"),
        }
    }

    /// Fixes the pad's stylus numbers a hand-edited file may have got wrong.
    pub fn sanitize_pad(&mut self) {
        let i = &mut self.input;
        i.stylus_speed = if i.stylus_speed.is_finite() { i.stylus_speed.clamp(0.1, 4.0) } else { 0.9 };
        i.stylus_dead = if i.stylus_dead.is_finite() { i.stylus_dead.clamp(0.0, 0.9) } else { 0.2 };
        i.stylus_hide = if i.stylus_hide.is_finite() { i.stylus_hide.clamp(0.0, 60.0) } else { 3.0 };
    }

    /// Fixes what a hand-edited file may have got wrong.
    pub fn sanitize(&mut self) {
        self.sanitize_pad();
        self.video.pixel_aspect = if self.video.pixel_aspect.is_finite() { self.video.pixel_aspect.clamp(0.5, 2.0) } else { 1.0 };
        if !matches!(self.video.fit.as_str(), "fit" | "integer" | "fill" | "stretch") {
            self.video.fit = "fit".into();
        }
        if parse_renderer(&self.video.renderer).is_none() {
            self.video.renderer = default_renderer().into();
        }
        if !matches!(self.interface.language.as_str(), "auto" | "en" | "ru") {
            self.interface.language = "auto".into();
        }
        if !crate::fonts::DIALOGUE_FONTS.contains(&self.video.dialogue_font.as_str()) {
            self.video.dialogue_font = "nunito".into();
        }
        if !matches!(self.video.dialogue_text.as_str(), "auto" | "pixel" | "crisp") {
            self.video.dialogue_text = "auto".into();
        }
        self.video.res = self.video.res.clamp(1, 8);
        if !matches!(self.video.background.as_str(), "edge" | "glow" | "black") {
            self.video.background = "edge".into();
        }
        self.video.window = [self.video.window[0].clamp(128, 16384), self.video.window[1].clamp(128, 16384)];
        if !matches!(self.input.touch_controls.as_str(), "auto" | "on" | "off") {
            self.input.touch_controls = "auto".into();
        }
        self.input.dial_gain = if self.input.dial_gain.is_finite() { self.input.dial_gain.clamp(-4.0, 4.0) } else { 1.5 };
        self.effects.sanitize();
        self.audio.volume = self.audio.volume.clamp(0.0, 1.0);
        self.input.stick_threshold = self.input.stick_threshold.clamp(0.1, 0.9);
        let defaults = Input::default().keys;
        for (button, key) in defaults {
            let ok = self.input.keys.get(&button).is_some_and(|k| parse_key(k).is_some());
            if !ok {
                self.input.keys.insert(button, key);
            }
        }
    }
}

/// The configuration folder: `~/Library/Application Support/sunpetal` on macOS, `$XDG_CONFIG_HOME/sunpetal`
/// (or `~/.config/sunpetal`) on Linux, `%APPDATA%\sunpetal` on Windows. `SUNPETAL_CONFIG` overrides it.
pub fn dir() -> PathBuf {
    if let Some(d) = std::env::var_os("SUNPETAL_CONFIG") {
        return PathBuf::from(d);
    }
    dirs::config_dir().or_else(ios_config_dir).unwrap_or_else(|| PathBuf::from(".")).join("sunpetal")
}

/// iOS: the settings live in the app container's `Library/Application Support` (the program's own folder is read-only).
#[cfg(target_os = "ios")]
fn ios_config_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library").join("Application Support"))
}

#[cfg(not(target_os = "ios"))]
fn ios_config_dir() -> Option<PathBuf> {
    None
}

fn file() -> PathBuf {
    dir().join("config.toml")
}

fn profile_file(name: &str) -> PathBuf {
    dir().join("profiles").join(format!("{}.toml", name))
}

fn read(path: &PathBuf) -> Result<Settings, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut s: Settings = toml::from_str(&text).map_err(|e| e.to_string())?;
    s.sanitize();
    Ok(s)
}

fn write(path: &PathBuf, s: &Settings) -> Result<(), String> {
    if let Some(d) = path.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

/// The saved settings, or the defaults (a file that does not parse is renamed `.bad`).
pub fn load() -> Settings {
    let path = file();
    if !path.exists() {
        return Settings::default();
    }
    match read(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: {} (set aside as .bad, the defaults are used)", path.display(), e);
            let _ = fs::rename(&path, path.with_extension("toml.bad"));
            Settings::default()
        }
    }
}

pub fn save(s: &Settings) {
    if let Err(e) = write(&file(), s) {
        eprintln!("cannot save the settings: {}", e);
    }
}

/// The profiles' names, sorted.
pub fn profiles() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    if let Ok(rd) = fs::read_dir(dir().join("profiles")) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "toml") {
                if let Some(n) = p.file_stem() {
                    v.push(n.to_string_lossy().into_owned());
                }
            }
        }
    }
    v.sort();
    v
}

/// A profile's name made safe as a file name.
pub fn clean_name(name: &str) -> String {
    name.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '_' }).collect()
}

/// A free name for a profile typed by nobody ("profile 1", "profile 2"…): the pad has no keyboard.
pub fn next_profile_name(taken: &[String]) -> String {
    (1..).map(|n| format!("profile {n}")).find(|c| !taken.contains(c)).unwrap_or_default()
}

/// The save files lying in the config folder: what the pad can import without a file dialog.
pub fn save_files() -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = fs::read_dir(dir()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "sav" || x == "dsv")).collect();
    v.sort();
    v
}

/// Where the pad's export goes: the config folder, no dialog.
pub fn export_file() -> std::path::PathBuf {
    dir().join("sunpetal.sav")
}

pub fn save_profile(name: &str, s: &Settings) -> Result<(), String> {
    let name = clean_name(name);
    if name.is_empty() {
        return Err("empty name".into());
    }
    write(&profile_file(&name), s)
}

pub fn load_profile(name: &str) -> Result<Settings, String> {
    read(&profile_file(&clean_name(name)))
}

pub fn delete_profile(name: &str) {
    let _ = fs::remove_file(profile_file(&clean_name(name)));
}

/// Ready window shapes (stage 8в): name and width over height. The window is any shape the user
/// drags it to; these set it to a common one in one click.
pub const SHAPES: [(&str, f32); 6] = [("4:3", 4.0 / 3.0), ("16:10", 16.0 / 10.0), ("16:9", 16.0 / 9.0), ("21:9", 21.0 / 9.0), ("3:4", 3.0 / 4.0), ("9:16", 9.0 / 16.0)];

/// The window (logical size) of the shape `ratio` that keeps the area of `cur`, in whole pixels,
/// neither side under 240 nor over 8192.
pub fn window_of_shape(cur: [u32; 2], ratio: f32) -> [u32; 2] {
    let area = (cur[0].max(1) as f32) * (cur[1].max(1) as f32);
    let ratio = ratio.clamp(0.25, 4.0);
    let w = (area * ratio).sqrt();
    let h = w / ratio;
    [(w.round() as u32).clamp(240, 8192), (h.round() as u32).clamp(240, 8192)]
}

/// The size one screen is drawn at inside: the DS's 256 x 192 times `res` (1-8), whatever the
/// window is. The window only scales it.
#[allow(dead_code)] // kept for the tests and the sizes the overlay layouts ask
pub fn internal_size(res: usize) -> (usize, usize) {
    let k = res.clamp(1, 8);
    (256 * k, 192 * k)
}

/// The shape (name) closest to a window of `size`, when within 2 % of it.
pub fn shape_name(size: [u32; 2]) -> Option<&'static str> {
    let r = size[0] as f32 / size[1].max(1) as f32;
    SHAPES.iter().find(|(_, q)| (r / q - 1.0).abs() < 0.02).map(|(n, _)| *n)
}

#[cfg(test)]
mod tests {
    /// The graphics level is `enhanced` unless the settings file says otherwise, and it survives the file.
    #[test]
    fn the_graphics_level_defaults_to_enhanced_and_is_kept() {
        assert_eq!(Settings::default().video.graphics, "enhanced");
        let mut s = Settings::default();
        s.video.graphics = "standard".into();
        let back: Settings = toml::from_str(&toml::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.video.graphics, "standard");
        let old: Settings = toml::from_str("[video]\nres = 2\n").unwrap();
        assert_eq!(old.video.graphics, "enhanced");
    }

    /// Ultimate layer toggles default to true, survive TOML round-trip, and old configs load cleanly.
    #[test]
    fn ultimate_layers_default_to_true_and_round_trip() {
        let mut s = Settings::default();
        assert!(s.ultimate.models && s.ultimate.chars && s.ultimate.light && s.ultimate.audio && s.ultimate.video);
        s.video.graphics = "ultimate".into();
        s.ultimate.audio = false;
        s.ultimate.video = false;
        let back: Settings = toml::from_str(&toml::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.video.graphics, "ultimate");
        assert!(back.ultimate.models);
        assert!(!back.ultimate.audio);
        assert!(!back.ultimate.video);
        let old: Settings = toml::from_str("[video]\ngraphics = \"ultimate\"\n").unwrap();
        assert!(old.ultimate.models && old.ultimate.audio && old.ultimate.video);
    }

    /// `UltimateCaps` detects `MODL`/`ANIM`/`AUDI`/`MOVI` in SPDATA containers and gates layers cleanly.
    #[test]
    fn ultimate_caps_detect_sections_and_gate_layers() {
        fn mk_spdata(name: &str, tags: &[&[u8; 4]]) -> PathBuf {
            let mut b = b"SPDATA\0\x01".to_vec();
            b.extend((tags.len() as u32).to_le_bytes());
            for t in tags {
                b.extend(*t);
                b.extend([0u8; 16]);
            }
            let p = std::env::temp_dir().join(format!("sunpetal-cfg-{}-{}.data", std::process::id(), name));
            fs::write(&p, b).unwrap();
            p
        }
        let plain = mk_spdata("plain", &[b"META", b"TEXS"]);
        let with_audio = mk_spdata("audio", &[b"META", b"AUDI"]);
        let with_models_mov = mk_spdata("modmov", &[b"MODL", b"ANIM", b"MOVI"]);

        let c0 = UltimateCaps::from_files([&plain]);
        assert!(!c0.any());
        assert_eq!(c0.effective_level("ultimate", false), "enhanced");

        let c1 = UltimateCaps::from_files([&with_audio]);
        assert!(c1.any() && c1.audio && !c1.models && !c1.anim && !c1.video);
        assert_eq!(c1.effective_level("ultimate", false), "ultimate");
        assert_eq!(c1.effective_level("ultimate", true), "standard");

        let c2 = UltimateCaps::from_files([&with_audio, &with_models_mov]);
        assert_eq!(UltimateCaps::from_bits(c2.to_bits()), c2);
        assert!(c2.models && c2.anim && c2.audio && c2.video);

        let mut layers = Ultimate::default();
        assert!(c2.models_active("ultimate", false, &layers));
        assert!(c2.audio_active("ultimate", false, &layers));
        assert!(c2.video_active("ultimate", false, &layers));
        layers.audio = false;
        assert!(!c2.audio_active("ultimate", false, &layers));
        assert!(!c2.models_active("enhanced", false, &layers));
        assert!(!c2.models_active("ultimate", true, &layers));

        let _ = (fs::remove_file(plain), fs::remove_file(with_audio), fs::remove_file(with_models_mov));
    }

    /// The internal size follows `res` alone; the window scales it without bending a pixel (the
    /// screen keeps 4:3 at every `res` and window), and `res` is held to 1-8.
    #[test]
    fn internal_size_is_the_res_alone_and_the_window_does_not_bend_the_pixel() {
        use crate::layout::{single, Mode};
        assert_eq!(internal_size(0), (256, 192));
        assert_eq!(internal_size(3), (768, 576));
        assert_eq!(internal_size(99), (2048, 1536));
        let l = single(false);
        for res in 1..=8 {
            let (w, h) = internal_size(res);
            for win in [(1920.0, 1080.0), (800.0, 800.0), (360.0, 800.0), (3840.0, 2160.0)] {
                let r = l.fit(win)[0].unwrap();
                assert!((r.w / r.h - 4.0 / 3.0).abs() < 1e-3, "{:?}", r);
                // a pixel of the internal picture is square on the window
                assert!(((r.w / w as f32) / (r.h / h as f32) - 1.0).abs() < 1e-3);
            }
        }
        // integer mode: a whole number of the DS's pixels when there is room
        let mut li = single(false);
        li.fit.mode = Mode::Integer;
        let r = li.fit((1920.0, 1080.0))[0].unwrap();
        assert_eq!(r.h, 960.0); // 5 x 192
    }

    use super::*;

    #[test]
    fn shapes_keep_the_area_and_are_found_again() {
        for (name, r) in SHAPES {
            let w = window_of_shape([512, 768], r);
            let got = w[0] as f32 / w[1] as f32;
            assert!((got / r - 1.0).abs() < 0.01, "{}: {:?}", name, w);
            let area = (w[0] * w[1]) as f32 / (512.0 * 768.0);
            assert!((area - 1.0).abs() < 0.02, "{}: area {}", name, area);
            assert_eq!(shape_name(w), Some(name));
        }
        assert_eq!(shape_name([1000, 1000]), None);
        assert_eq!(window_of_shape([10, 10], 4.0), [240, 240]);
    }

    #[test]
    fn defaults_round_trip_through_toml() {
        let s = Settings::default();
        let text = toml::to_string_pretty(&s).unwrap();
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn the_renderer_setting_defaults_per_platform_and_parses() {
        let s: Settings = toml::from_str("[video]\nres = 4\n").unwrap();
        assert_eq!(s.video.renderer, default_renderer());
        assert_eq!(parse_renderer("gpu"), Some(nds::Renderer::Gpu));
        assert_eq!(parse_renderer("software"), Some(nds::Renderer::Software));
        assert_eq!(parse_renderer("GPU"), Some(nds::Renderer::Gpu));
        assert_eq!(parse_renderer("vulkan"), None);
        let s: Settings = toml::from_str("[video]\nrenderer = \"gpu\"\n").unwrap();
        assert_eq!(s.video.renderer, "gpu");
    }

    #[test]
    fn a_file_with_fields_left_out_gets_the_defaults() {
        let s: Settings = toml::from_str("[video]\nres = 4\n").unwrap();
        assert_eq!(s.video.res, 4);
        assert!(s.video.linear);
        assert_eq!(s.input.keys["A"], "KeyZ");
    }

    #[test]
    fn sanitize_clamps_and_restores_bad_keys() {
        let mut s: Settings = toml::from_str("[video]\nres = 99\n[audio]\nvolume = 7.0\n[input.keys]\nA = \"NoSuchKey\"\n").unwrap();
        s.sanitize();
        assert_eq!(s.video.res, 8);
        assert_eq!(s.video.renderer, default_renderer());
        assert_eq!(s.audio.volume, 1.0);
        assert_eq!(s.input.keys["A"], "KeyZ");
        assert_eq!(parse_key(&s.input.keys["START"]), Some(KeyCode::Enter));
    }

    #[test]
    fn every_default_key_is_in_the_table() {
        for k in Input::default().keys.values() {
            assert!(parse_key(k).is_some(), "{}", k);
        }
    }

    #[test]
    fn the_language_follows_the_locale() {
        assert_eq!(Lang::from_locale("ru_RU.UTF-8"), Lang::Ru);
        assert_eq!(Lang::from_locale("ru-RU"), Lang::Ru);
        assert_eq!(Lang::from_locale("RU"), Lang::Ru);
        assert_eq!(Lang::from_locale("en-US"), Lang::En);
        assert_eq!(Lang::from_locale("uk-UA"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
        assert_eq!(Lang::resolve("ru"), Lang::Ru);
        assert_eq!(Lang::resolve("en"), Lang::En);
    }

    #[test]
    fn a_bad_language_falls_back_to_auto() {
        let mut s: Settings = toml::from_str("[interface]\nlanguage = \"xx\"\n").unwrap();
        s.sanitize();
        assert_eq!(s.interface.language, "auto");
    }

    #[test]
    fn a_free_profile_name_skips_the_taken_ones() {
        assert_eq!(next_profile_name(&[]), "profile 1");
        assert_eq!(next_profile_name(&["profile 1".into(), "profile 3".into()]), "profile 2");
    }

    #[test]
    fn profile_names_are_made_safe() {
        assert_eq!(clean_name("  ../x/y "), "___x_y");
    }
}

#[cfg(test)]
mod ui_flag_tests {
    use super::*;

    #[test]
    fn the_full_menu_is_on_where_there_are_no_buttons() {
        let phone = cfg!(any(target_os = "android", target_os = "ios"));
        assert_eq!(Settings::default().ui.full_menu, phone);
    }

    #[test]
    fn the_flag_is_read_from_ui_and_written_back() {
        let s: Settings = toml::from_str("[ui]\nfull_menu = true\n").unwrap();
        assert!(s.ui.full_menu);
        let s: Settings = toml::from_str("[ui]\nfull_menu = false\n").unwrap();
        assert!(!s.ui.full_menu);
        let mut s = Settings::default();
        s.ui.full_menu = !s.ui.full_menu;
        let text = toml::to_string_pretty(&s).unwrap();
        assert!(text.contains("[ui]") && text.contains("full_menu"));
        let back: Settings = toml::from_str(&text).unwrap();
        assert_eq!(back.ui, s.ui);
        // an old file with no [ui] gets the platform's default
        let old: Settings = toml::from_str("[audio]\nvolume = 0.5\n").unwrap();
        assert_eq!(old.ui, Ui::default());
    }

    #[test]
    fn the_stylus_numbers_of_a_hand_edited_file_are_held() {
        let mut s: Settings = toml::from_str("[input]\nstylus_speed = 99.0\nstylus_dead = -3.0\n").unwrap();
        s.sanitize();
        assert_eq!(s.input.stylus_speed, 4.0);
        assert_eq!(s.input.stylus_dead, 0.0);
        let d = Input::default();
        assert!(d.stylus_speed > 0.0 && d.stylus_dead < 0.9);
    }
}
