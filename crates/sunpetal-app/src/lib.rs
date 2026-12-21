//! Sunpetal: the window. A recompiled DS game's two screens on the GPU, its sound on the host's
//! device, played with the keyboard, a pad and the mouse, set up in a menu.
//!
//!     sunpetal-app ROM.nds [--out DIR] [--save FILE] [--mute] [--res N] [--menu]
//!                          [--dump-textures DIR] [--texture-pack DIR]
//!
//! Esc (or the pad's Start): the short menu; F1: the full settings menu (video, sound, keys, profiles). Hotkeys: F2 changes the layout, F8 the game's menu in the single layout while the screen follows the game (START and the lower screen, B and back), else the screen shown (or the panel of the overlay layout), F9 saves the recording alone (the last 5 seconds), F3
//! the filter, / (the key beside the right Shift), P or F10 writes the picture and its parts to `artifacts/shots` (for bug reports), F4 and F5 the 3D's internal resolution (1-8 times the DS's), F11 full screen, Tab
//! (held) runs without waiting for the clock. The keys of the DS's buttons are set in the menu
//! (default: arrows = D-pad, Z = A, X = B, S = X, A = Y, Q = L, W = R, Enter = START, Backspace =
//! SELECT). A pad: the D-pad or left stick, the face buttons as the DS's (east A, south B, north
//! X, west Y), shoulders L and R, Start (our menu, except where the game waits for it), Select (the
//! game's menu, as F8); the right stick is the stylus (its click touches); `SUNPETAL_PAD_LOG=1`
//! prints the pad's events. The menu is the short one unless `[ui] full_menu` or `--full-menu`. The mouse on the lower screen is the stylus. The
//! settings are kept in the configuration folder (`config::dir`) and saved when the menu closes
//! and at exit.
// egui deprecated `Id::new` for salted ids; the menus keep the plain string ids until the egui upgrade
#![allow(deprecated)]
mod audio;
mod config;
mod console;
mod dial;
mod effects;
mod emu;
mod fonts;
mod gcpad;
mod gfx;
mod layout;
mod layout_file;
mod locate;
#[allow(dead_code)]
mod opus;
mod pad;
mod post;
#[allow(dead_code)]
mod rec;
mod scenes;
pub mod screen_report;
mod script;
mod start;
mod theme;
mod touchpad;
mod ui;
mod uisound;
mod uitext;
mod video;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use sunpetal_runtime::nds::Config;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Fullscreen, Window, WindowId};

use config::Settings;
use emu::Shared;

/// The Android app's files folder (where `rom.nds` and `sunpetal.data` live), set by `android_main`
/// so the menu's "change the game file" can point the launcher at it.
#[cfg(target_os = "android")]
static ANDROID_FILES_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

fn bit(name: &str) -> u32 {
    sunpetal_runtime::nds::KEY_NAMES.iter().position(|n| *n == name).map(|i| 1 << i).unwrap_or(0)
}

/// The button bit a pad's button presses.
fn pad_button(b: gilrs::Button) -> u32 {
    use gilrs::Button::*;
    match b {
        East => bit("A"),
        South => bit("B"),
        North => bit("X"),
        West => bit("Y"),
        LeftTrigger | LeftTrigger2 => bit("L"),
        RightTrigger | RightTrigger2 => bit("R"),
        Start => bit("START"),
        Select => bit("SELECT"),
        DPadUp => bit("UP"),
        DPadDown => bit("DOWN"),
        DPadLeft => bit("LEFT"),
        DPadRight => bit("RIGHT"),
        _ => 0,
    }
}

/// Where the single layout is while the player is in the game's menu, opened by the button.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    /// Held on the lower screen, with the frames passed, until the menu shows something.
    Waiting(u32),
    /// The menu has shown something: held until the picture is the map again.
    Seen,
}

/// The hold after a picture that wants the lower screen (`wants`) or not, `settled` when it has
/// wanted so for the moment a change of screen takes.
/// The dialogue line over the upper screen's `r` (widened by `wide` DS pixels each side): the lines the game broke, in the
/// window's resolution, in the text area beside the portrait, centred on the band (DS pixels: x 58..243 with the portrait on
/// the left, 10..195 on the right; the band is y 144..191).
fn paint_dialogue(ctx: &egui::Context, r: layout::Rect, wide: f32, left: bool, line: &emu::Line, font: &str) {
    let (text, middle, wipe) = (&line.0, line.1, line.2);
    const PITCH: f32 = 14.0;
    const SIZE: f32 = 13.0;
    // the layout's rectangles are in the window's pixels, egui's coordinates in points
    let ppp = ctx.pixels_per_point();
    let r = layout::Rect { x: r.x / ppp, y: r.y / ppp, w: r.w / ppp, h: r.h / ppp };
    let (kx, ky) = (r.w / (256.0 + 2.0 * wide), r.h / 192.0);
    // the text starts where the game's letters do, beside the portrait; it is centred on the panel
    let (ds_x, ds_cy) = (if left { 58.0 } else { 10.0 }, middle.unwrap_or(168.0));
    let x0 = r.x + (wide + ds_x) * kx;
    let lines: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    // the lines stay in the panel's band (y 146..190) whatever the middle says: a stale or odd middle must not push the
    // last line out of the window (B-35)
    let ds_cy = text_centre(ds_cy, lines.len(), PITCH);
    let top = ds_cy - lines.len() as f32 * PITCH / 2.0;
    let mut p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("dialogue")));
    // under the red wipe the text is uncovered up to the wipe's left edge, as the game's letters are
    if let Some(edge) = wipe {
        let mut clip = p.clip_rect();
        clip.max.x = r.x + (wide + edge) * kx;
        p.set_clip_rect(clip);
    }
    let id = egui::FontId::new(SIZE * ky, fonts::dialogue_family(font));
    // the fonts put their baseline at different depths below the row's top (Nunito's ascent is taller): each line sits on
    // the baseline Rubik has, so that a change of font does not move the text up or down
    let baseline = |f: &egui::FontId| {
        ctx.fonts_mut(|fo| {
            let g = fo.layout_no_wrap("Ж".into(), f.clone(), egui::Color32::BLACK);
            g.rows.first().and_then(|r| r.row.glyphs.first().map(|gl| r.pos.y + gl.pos.y)).unwrap_or(0.0)
        })
    };
    let shift = baseline(&egui::FontId::new(SIZE * ky, fonts::dialogue_family("rubik"))) - baseline(&id);
    for (i, l) in lines.iter().enumerate() {
        let at = egui::pos2(x0, r.y + (top + i as f32 * PITCH) * ky + shift);
        p.text(at, egui::Align2::LEFT_TOP, l, id.clone(), egui::Color32::from_rgb(16, 16, 24));
    }
}

/// The middle of `n` rows of text (`pitch` DS pixels apart) kept inside the panel's band, y 146..190 (DS pixels): the
/// last row never goes below the window whatever the panel's middle says (B-35). Too many rows for the band: the usual middle.
fn text_centre(middle: f32, n: usize, pitch: f32) -> f32 {
    let half = n as f32 * pitch / 2.0;
    if 146.0 + half <= 190.0 - half {
        middle.clamp(146.0 + half, 190.0 - half)
    } else {
        168.0
    }
}

#[cfg(test)]
mod text_centre_tests {
    use super::text_centre;

    #[test]
    fn the_rows_stay_in_the_band() {
        // a middle where it should be stays; a low one (two rows) is lifted so that the last row ends in the band
        assert_eq!(text_centre(168.0, 2, 14.0), 168.0);
        assert_eq!(text_centre(183.0, 2, 14.0), 176.0);
        assert_eq!(text_centre(120.0, 1, 14.0), 153.0);
        // four rows do not fit: the usual middle
        assert_eq!(text_centre(183.0, 4, 14.0), 168.0);
    }
}

/// The F9 toast, at the bottom of the window for about 3 seconds.
fn paint_toast(ctx: &egui::Context, text: &str) {
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("toast")));
    let galley = p.layout_no_wrap(text.to_string(), egui::FontId::monospace(14.0), egui::Color32::WHITE);
    let at = egui::pos2((ctx.content_rect().width() - galley.size().x) / 2.0, ctx.content_rect().bottom() - galley.size().y - 16.0);
    let rect = egui::Rect::from_min_size(at, galley.size()).expand(8.0);
    p.rect_filled(rect, 4.0, egui::Color32::from_black_alpha(200));
    p.rect_stroke(rect, 4.0, egui::Stroke::new(1.0, egui::Color32::from_gray(90)), egui::StrokeKind::Inside);
    p.galley(at, galley, egui::Color32::WHITE);
}

/// The title and the closing hint of the stopped notice, in the interface language.
fn stopped_notice(lang: config::Lang) -> (&'static str, &'static str) {
    match lang {
        config::Lang::Ru => ("Игра остановлена", "Esc — закрыть"),
        config::Lang::En => ("The game stopped", "Esc — close"),
    }
}

/// The reason the game did not start or stopped, over the black screens in a dark panel: a title,
/// the message wrapped to the window's width, and the hint that Esc closes the app.
fn paint_stopped(ctx: &egui::Context, lang: config::Lang, message: &str) {
    let (title, hint) = stopped_notice(lang);
    let rect = ctx.content_rect();
    let pad = 16.0;
    let wrap = (rect.width() - 2.0 * pad).max(60.0);
    let title_id = egui::FontId::proportional(22.0);
    let body_id = egui::FontId::proportional(16.0);
    let hint_id = egui::FontId::proportional(14.0);
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("stopped")));
    let title_g = p.layout_no_wrap(title.to_string(), title_id.clone(), egui::Color32::WHITE);
    let body_g = p.layout(message.to_string(), body_id.clone(), egui::Color32::from_rgb(230, 230, 230), wrap);
    let hint_g = p.layout_no_wrap(hint.to_string(), hint_id, egui::Color32::from_gray(160));
    let h = 2.0 * pad + title_g.size().y + 8.0 + body_g.size().y + 12.0 + hint_g.size().y;
    let w = (wrap + 2.0 * pad).min(rect.width());
    let panel = egui::Rect::from_center_size(rect.center(), egui::vec2(w, h));
    p.rect_filled(panel, 8.0, egui::Color32::from_black_alpha(200));
    p.rect_stroke(panel, 8.0, egui::Stroke::new(1.0, egui::Color32::from_gray(90)), egui::StrokeKind::Inside);
    let mut y = panel.top() + pad;
    p.galley(egui::pos2(panel.left() + pad, y), title_g.clone(), egui::Color32::WHITE);
    y += title_g.size().y + 8.0;
    p.galley(egui::pos2(panel.left() + pad, y), body_g.clone(), egui::Color32::from_rgb(230, 230, 230));
    y += body_g.size().y + 12.0;
    p.galley(egui::pos2(panel.left() + pad, y), hint_g, egui::Color32::from_gray(160));
}

fn next_hold(hold: Option<Hold>, wants: bool, settled: bool) -> Option<Hold> {
    match hold {
        Some(Hold::Waiting(_)) if wants => Some(Hold::Seen),
        Some(Hold::Waiting(n)) if n < HOLD_FRAMES => Some(Hold::Waiting(n + 1)),
        Some(Hold::Waiting(_)) => None,
        Some(Hold::Seen) if !wants && settled => None,
        h => h,
    }
}

/// Whether START is the game's, not the app's short menu: on the title (the "Press START" box is
/// shown), or before the title has ever been seen (the logos), or on the title's menu (the two
/// keys the game confirms with START).
fn start_to_game(prompt_visible: bool, title_seen: bool, title_menu: bool) -> bool {
    prompt_visible || !title_seen || title_menu
}

/// Frames a button pressed by the app stays down, and the frames the menu may take to show.
/// Frames Edo's screen may go unseen before its hint patch is dropped (B-05; about 0.5 s at 60 frames a second).
const EDO_HOLD: u32 = 30;
/// Frames the "Press START" box may be off (it blinks and fades) while START still goes to the game (B-18).
const PROMPT_HOLD: u32 = 120;
const TAP_FRAMES: u32 = 8;
/// SELECT out of the game's menu: B presses at most (a page inside the case, the case), and frames between them.
const LEAVE_PRESSES: u8 = 3;
const LEAVE_GAP: u32 = 30;
const HOLD_FRAMES: u32 = 1800;

/// Frames both screens stay up after the dial puzzle was last seen.
const PUZZLE_FRAMES: u32 = 240;
/// Frames the picture must ask for other bars before they change.
const BAR_FRAMES: u32 = 3;

/// Frames the picture must want the other screen before the single layout moves to it.
const AUTO_FRAMES: u32 = 20;

struct App {
    shared: Arc<Shared>,
    ring: Option<Arc<audio::Ring>>,
    ult_video: Option<Arc<video::UltVideo>>,
    window: Option<Arc<Window>>,
    gfx: Option<gfx::Gfx>,
    layouts: Vec<layout::Layout>,
    settings: Settings,
    /// What was last put into effect (the menu compares).
    applied: Settings,
    menu: ui::Menu,
    /// The debug console (K-232; `SUNPETAL_DEBUG_MENU=1`).
    console: console::Console,
    /// `--full-menu`: the full settings menu for this run, whatever the setting says.
    force_full: bool,
    /// Key code to button bit, from the settings.
    keymap: HashMap<KeyCode, u32>,
    mouse: (f32, f32),
    pen_down: bool,
    /// Alt is held: the digit row is the F row (a Mac's F keys need Fn)
    alt: bool,
    /// The finger that is the stylus.
    touch: Option<u64>,
    /// The lower screen shows the dial puzzle (from the last frame).
    dial_scene: bool,
    /// A finger turning the dial.
    dial: Option<dial::Dial>,
    /// How black the screen is for a skip (0 none, 1 all): it goes dark while one runs and back after.
    skip_fade: f32,
    /// Fingers on the on-screen controls, by id.
    pad_touches: HashMap<u64, (f32, f32)>,
    /// The buttons those fingers hold.
    touch_held: Vec<&'static str>,
    /// Why the machine stopped, kept on screen on a phone (where there is no terminal).
    stopped_msg: Option<String>,
    /// Buttons held on the keyboard and on the pad (both go to the machine).
    kb: u32,
    pad: u32,
    pads: Option<gilrs::Gilrs>,
    /// Pads the system keeps from gilrs (Switch Pro on macOS), read through GameController (K-246).
    gc_pads: Option<gcpad::GcPads>,
    /// `SUNPETAL_PAD_LOG=1`: every pad event is printed with what it was taken for.
    pad_log: bool,
    /// The right stick (x, y; up is positive), the virtual stylus it moves, and whether the stick's click holds it down.
    rstick: (f32, f32),
    stylus: pad::Stylus,
    pad_pen: bool,
    /// The left stick (both axes) and the D-pad's buttons as a menu direction; the one held repeats in the menu.
    stick_axes: [f32; 2],
    stick_dir: Option<pad::Dir>,
    dpad_dir: Option<pad::Dir>,
    nav: pad::Repeat,
    last_poll: std::time::Instant,
    win_size: (u32, u32),
    /// The picture's shape (width over height) the window was last given (`video.follow_shape`); 0: none yet.
    shape_last: f32,
    /// The lower screen has the map's counter (`layout::counter_in`, from the last picture).
    counter_seen: bool,
    /// The lower screen has the action icon (`layout::hint_in`).
    hint_seen: bool,
    /// Frames left of showing both screens for the dial puzzle (its answer's animation is on the upper one).
    puzzle_hold: u32,
    /// For this puzzle the panel would cover the LED digits: both screens side by side (`layout::led_under_panel`).
    puzzle_side: bool,
    /// The frame is Catherine's device (`layout::device_in`).
    device_seen: bool,
    /// The collection's list is on (`layout::collection_in`), and whether its card (the upper screen) is the one shown.
    coll_seen: bool,
    coll_card: std::cell::Cell<bool>,
    /// F10 asks the next frame for the window's picture (the file to write it to).
    pending_capture: std::cell::Cell<Option<PathBuf>>,
    /// The toast shown for about 3 seconds after F9 (message, when it appeared).
    toast: Option<(String, std::time::Instant)>,
    /// The buttons last sent, to find the press of A or B; and a B that closed the card, held back from the game.
    keys_before: std::cell::Cell<u32>,
    swallow_b: std::cell::Cell<bool>,
    /// The upper screen is Edo's (`layout::edo_in`).
    edo_seen: bool,
    /// Frames since Edo's screen was last seen: the flag goes off only after `EDO_HOLD` of them (B-05).
    edo_off: u32,
    /// Frames since the "Press START" box was last seen (`PROMPT_HOLD`).
    prompt_off: u32,
    /// The side of the portrait last seen (`layout::portrait_left`).
    portrait_left: bool,
    /// The title's "Press START" box (`layout::prompt_box`).
    prompt: Option<layout::Rect>,
    /// Меню титула с двумя ключами (`layout::title_menu_in`): там START — игровой, не меню приложения.
    title_menu: bool,
    /// The title's "Press START" box has been seen at least once (before that, START is the game's, not the app's menu).
    title_seen: bool,
    /// B-30: после «Продолжить» сцена остаётся `C19_01`; счётчик шагов, меню ходьбы или устройство значит, что титул пройден (плашка «Press START» сбрасывает).
    title_left: bool,
    /// Защёлка титула: поднята, пока виден «Press START» (или сцена C19_01), сброшена, когда игра
    /// прочитала другую сцену (`start::latch`). Держит START игровым на меню титула без плашки (B-18).
    on_title: bool,
    /// A page of paper over both screens is shown (`layout::paper_in`, settled), and how far it is scrolled.
    paper: bool,
    scroll: f32,
    /// How many pixels the upper screen of the last picture is wider by each side (0: not wide).
    wide_now: usize,
    /// The colour for the bars (`layout::edge_color`), from the last picture.
    bar_color: Option<[f32; 3]>,
    /// What the picture asks of the bars now and for how many frames it has (a change waits, so the
    /// bars do not flicker between a colour and the glow on a picture whose edge keeps changing).
    bar_ask: (Option<[f32; 3]>, u32),
    /// The screen the picture wants (`layout::lower_wanted`) and for how many frames it has wanted it.
    want: (bool, u32),
    auto_lower: bool,
    /// SELECT leaves the game's menu: B presses still to give, and frames to the next (a sub-page needs more than one).
    leaving: (u8, u32),
    hold: Option<Hold>,
    /// A button the app presses (bit) and the frames it has left.
    tap: (u32, u32),
    /// The restart was asked for: once the machine has stopped, the program starts again.
    restart: bool,
    /// Driven by a script with no window (`--script`): the settings are not saved.
    scripted: bool,
}

impl App {
    fn layout(&self) -> layout::Layout {
        layout::find(&self.layouts, &self.settings.video, &self.live())
    }

    fn live(&self) -> layout::Live {
        layout::Live {
            vblank: self.shared.vblank.load(Ordering::Relaxed),
            counter_seen: self.counter_seen,
            hint_seen: self.hint_seen,
            both: self.puzzle_hold > 0,
            both_side: self.puzzle_side,
            device: self.device_seen,
            collection: self.coll_seen.then(|| self.coll_card.get()),
            lower: self.auto_lower || self.hold.is_some(),
            edo: self.edo_seen,
            prompt: self.prompt,
            wide: self.wide_now as f32,
            scroll: (self.paper && self.auto_lower).then_some(self.scroll),
            movie: None,
        }
    }

    /// F10: the emulation writes the picture and its parts to `artifacts/shots`; this is what the window knows, for the
    /// file beside them (commit, layout, window, widening, what the picture was taken for, settings).
    fn dump_shot(&self) {
        let v = &self.settings.video;
        let commit = std::process::Command::new("git")
            .args(["rev-parse", "--short", "HEAD"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let dirty = std::process::Command::new("git").args(["status", "--porcelain"]).output().ok().is_some_and(|o| !o.stdout.is_empty());
        let l = self.layout();
        let (ww, wh) = self.gfx.as_ref().map_or((0, 0), |g| (g.size().0 as u32, g.size().1 as u32));
        let meta = format!(
            "\"commit\":{:?},\"dirty\":{},\"layout\":{:?},\"layout_setting\":{:?},\"window\":[{},{}],\"wide_each_side\":{},\"want_wide\":{},\"auto_lower\":{},\"hold\":{},\"counter_seen\":{},\"edo_seen\":{},\"paper\":{},\"scroll\":{},\"bar_color\":{},\"fit\":{:?},\"pixel_aspect\":{},\"res\":{},\"language\":{:?},\"patches\":{}",
            commit,
            dirty,
            l.name,
            v.layout,
            ww,
            wh,
            self.wide_now,
            v.wide,
            self.auto_lower,
            self.hold.is_some(),
            self.counter_seen,
            self.edo_seen,
            self.paper,
            self.scroll,
            self.bar_color.map_or("null".to_string(), |c| format!("{:?}", c)),
            v.fit,
            v.pixel_aspect,
            v.res,
            self.settings.game.language,
            l.patches.len()
        );
        let e = &self.settings.effects;
        let window_png = format!("artifacts/shots/window_{}.png", self.shared.vblank.load(Ordering::Relaxed));
        let meta = format!(
            "{},\"window_png\":{:?},\"effects\":{{\"preset\":{:?},\"smooth_2d\":{:?},\"smooth_strength\":{},\"texture_filter\":{:?},\"outline\":{},\"shadow\":{},\"fxaa\":{},\"bloom\":{},\"sharp\":{}}},\"background\":{:?},\"texture_pack\":{:?},\"renderer\":{:?},\"msaa\":{}",
            meta, window_png, e.preset, e.smooth_2d, e.smooth_strength, e.texture_filter, e.outline, e.shadow, e.fxaa, e.bloom, e.sharp, v.background, v.texture_pack, v.renderer, e.msaa
        );
        self.pending_capture.set(Some(std::path::PathBuf::from(window_png)));
        // recording (SUNPETAL_REC=1): the last 5 seconds beside the picture
        if let Some(g) = &self.gfx {
            let dir = std::path::PathBuf::from(format!("artifacts/rec/v{}", self.shared.vblank.load(Ordering::Relaxed)));
            match g.rec_save(300, &dir, false) {
                Some(Ok(s)) => eprintln!("recording: {} frames {}..{} -> {}", s.frames, s.first_vblank, s.last_vblank, s.dir.display()),
                Some(Err(e)) => eprintln!("recording: {}", e),
                None => {}
            }
        }
        *self.shared.dump_meta.lock().unwrap() = meta;
        self.shared.dump.store(true, Ordering::Relaxed);
    }

    /// F9: save only the recording's last 5 seconds (no F10 snapshot), with the pressed frame marked.
    fn dump_rec(&mut self) {
        let Some(g) = &self.gfx else { return };
        let dir = rec::save_dir(self.shared.vblank.load(Ordering::Relaxed));
        let said = match g.rec_save(300, &dir, true) {
            None => "Запись выключена (запуск с SUNPETAL_REC=1)".to_string(),
            Some(Err(e)) => format!("Запись: {}", e),
            Some(Ok(s)) => format!("Запись сохранена: {} кадров → {}", s.frames, s.dir.display()),
        };
        eprintln!("{}", said);
        self.toast = Some((said, std::time::Instant::now()));
    }

    /// Swaps the screen shown in the single layout; from another layout, goes into it.
    fn swap_screen(&mut self) {
        if self.settings.video.layout == "single" && self.settings.video.auto {
            self.game_menu();
            return;
        }
        if self.settings.video.layout == "overlay" {
            self.settings.video.panel = !self.settings.video.panel;
        } else if self.settings.video.layout == "single" {
            // the player's own choice: from the screen now shown, and the game stops deciding
            self.settings.video.lower = if self.settings.video.auto { !self.auto_lower } else { !self.settings.video.lower };
            self.settings.video.auto = false;
        } else {
            self.settings.video.layout = "single".into();
        }
        self.pen_down = false;
        self.update_pen();
    }

    fn send_keys(&self) {
        let touch = self.touch_held.iter().fold(0, |a, n| a | bit(n));
        let mut raw = self.kb | self.pad | touch | self.tap.0;
        // a page of paper scrolled: up and down (D-pad, left stick) move it, the game does not get them
        if self.live().scroll.is_some() && !self.menu.open {
            raw &= !(bit("UP") | bit("DOWN"));
        }
        let pressed = raw & !self.keys_before.replace(raw);
        let mut keys = raw;
        // the collection on one screen: A takes the item on the list to its card (the upper screen), B closes the card
        // back to the list and is not the game's (it would leave the collection)
        if self.coll_seen && self.settings.video.auto && self.settings.video.layout == "single" {
            if pressed & bit("A") != 0 && !self.coll_card.get() {
                self.coll_card.set(true);
            } else if pressed & bit("B") != 0 && self.coll_card.get() {
                self.coll_card.set(false);
                self.swallow_b.set(true);
            }
            if self.swallow_b.get() {
                keys &= !bit("B");
                if raw & bit("B") == 0 {
                    self.swallow_b.set(false);
                }
            }
        }
        self.shared.input.lock().unwrap().keys = keys;
    }

    /// The game's menu on one screen: from the scene, START (which brings up the game's menu button on
    /// the lower screen) and the lower screen held until the menu has been used; from the menu, B
    /// (back) and the upper screen.
    fn game_menu(&mut self) {
        if self.hold.is_some() || self.auto_lower {
            self.hold = None;
            self.press("B");
        } else {
            self.hold = Some(Hold::Waiting(0));
            self.press("START");
        }
        self.pen_down = false;
        self.update_pen();
    }

    /// A button pressed for a moment, as by a finger.
    fn press(&mut self, name: &str) {
        self.tap = (bit(name), TAP_FRAMES);
        self.send_keys();
    }

    fn save(&mut self) {
        if self.scripted {
            return;
        }
        let k = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
        self.settings.video.window = [(self.win_size.0 as f64 / k) as u32, (self.win_size.1 as f64 / k) as u32];
        config::save(&self.settings);
    }

    /// Puts the settings into effect (those that changed).
    fn apply(&mut self) {
        let s = self.settings.clone();
        let a = self.applied.clone();
        if s.video.res != a.video.res {
            self.shared.scale.store(s.video.res, Ordering::Relaxed);
        }
        if s.emulation.pipeline != a.emulation.pipeline {
            self.shared.pipeline.store(s.emulation.pipeline, Ordering::Relaxed);
        }
        if s.video.renderer != a.video.renderer {
            self.shared.renderer.store((config::parse_renderer(&s.video.renderer) == Some(sunpetal_runtime::nds::Renderer::Gpu)) as u8, Ordering::Relaxed);
        }
        // another texture set chosen in the menu: swapped in before the next frame
        if s.video.texture_pack != a.video.texture_pack {
            let p = PathBuf::from(&s.video.texture_pack);
            *self.shared.pack_swap.lock().unwrap() = Some(if s.video.texture_pack.is_empty() || !p.exists() { None } else { Some(p) });
        }
        if s.effects.extras() != a.effects.extras() {
            *self.shared.extras.lock().unwrap() = s.effects.extras();
        }
        if s.video.pack_variants != a.video.pack_variants {
            apply_variants(&s.video.pack_variants);
        }
        if let Some(g) = &mut self.gfx {
            g.linear = s.video.linear;
            g.background = s.video.background == "glow";
            g.edge_bars = s.video.background == "edge";
        }
        // a window size picked in the menu (logical pixels); the saved size follows the window itself
        if s.video.window != a.video.window && !s.video.fullscreen && self.menu.open {
            if let Some(w) = &self.window {
                let _ = w.request_inner_size(LogicalSize::new(s.video.window[0], s.video.window[1]));
            }
        }
        if s.video.fullscreen != a.video.fullscreen {
            if let Some(w) = &self.window {
                w.set_fullscreen(s.video.fullscreen.then_some(Fullscreen::Borderless(None)));
            }
        }
        if let Some(r) = &self.ring {
            r.set_volume(if s.audio.mute { 0.0 } else { s.audio.volume });
        }
        if s.input != a.input {
            self.keymap = s.input.keys.iter().filter_map(|(button, key)| Some((config::parse_key(key)?, bit(button)))).collect();
        }
        self.applied = s;
    }

    fn set_title(&self) {
        if let Some(w) = &self.window {
            let lang = config::Lang::resolve(&self.settings.interface.language);
            w.set_title(&format!("Sunpetal: {}, 3D {}x", ui::layout_label(self.layout().name, lang), self.settings.video.res));
        }
    }

    /// F12: the game's own pictures instead of the packs (the 3D textures and the 2D pictures), and back.
    fn toggle_originals(&mut self) {
        let on = !self.shared.originals.load(Ordering::Relaxed);
        self.shared.originals.store(on, Ordering::Relaxed);
        let said = if on { "Оригинальная графика (F12 возвращает пакеты)" } else { "Пакеты графики вернулись" };
        self.toast = Some((said.to_string(), std::time::Instant::now()));
    }

    /// Opens or closes the menu: the short one, or with `full` (F1) the full one for this opening.
    fn toggle_menu_as(&mut self, full: bool) {
        if !self.menu.open {
            self.menu.forced_full = full;
        }
        self.menu.short = !(self.settings.ui.full_menu || self.force_full || self.menu.forced_full);
        self.menu.toggle();
        self.pen_down = false;
        self.shared.input.lock().unwrap().pen = None;
        if !self.menu.open {
            self.save();
        }
    }

    fn toggle_menu(&mut self) {
        // the game did not start or stopped: the menu stays closed, Esc or Enter closes the app
        if self.stopped_msg.is_some() && !self.menu.open {
            return;
        }
        self.toggle_menu_as(false);
    }

    /// The pad's events since the last frame: the buttons (the game's, or the menus'), the sticks.
    fn poll_pads(&mut self) {
        let mut events = Vec::new();
        if let Some(gc) = &mut self.gc_pads {
            for ev in gc.poll() {
                if self.pad_log {
                    eprintln!("pad GameController: {:?}", ev);
                }
                events.push(ev);
            }
        }
        let gc_names = self.gc_pads.as_ref().map(|g| g.names.clone()).unwrap_or_default();
        if let Some(g) = &mut self.pads {
            while let Some(ev) = g.next_event() {
                let pad = g.connected_gamepad(ev.id);
                let (name, os) = pad.map(|p| (p.name().to_string(), p.os_name().to_string())).unwrap_or_default();
                // GameController reads this pad: taking it here too would press twice
                let taken = gc_names.iter().any(|n| !n.is_empty() && *n == os);
                if self.pad_log {
                    eprintln!("pad {} [{}]{}: {:?}", usize::from(ev.id), name, if taken { " (GameController)" } else { "" }, ev.event);
                }
                use gilrs::EventType::*;
                match ev.event {
                    _ if taken => {}
                    ButtonPressed(b, _) => events.push(gcpad::Ev::Press(b)),
                    ButtonReleased(b, _) => events.push(gcpad::Ev::Release(b)),
                    AxisChanged(a, v, _) => events.push(gcpad::Ev::Axis(a, v)),
                    Disconnected => events.push(gcpad::Ev::Lost),
                    _ => {}
                }
            }
        }
        for ev in events {
            match ev {
                gcpad::Ev::Press(b) => self.pad_press(b),
                gcpad::Ev::Release(b) => self.pad_release(b),
                gcpad::Ev::Axis(a, v) => self.pad_axis(a, v),
                gcpad::Ev::Lost => self.pad_lost(),
            }
        }
        // time passes: a held direction repeats in the menu, the stylus follows the stick
        let dt = self.last_poll.elapsed().as_secs_f32().min(0.1);
        self.last_poll = std::time::Instant::now();
        if self.menu.open {
            if let Some(d) = self.nav.tick() {
                self.menu_key(pad::Act::Nav(d));
            }
        } else if self.live().scroll.is_some() {
            // paper: the D-pad scrolls at a steady pace, the stick in proportion to its tilt
            let (up, down) = (self.pad & bit("UP") != 0, self.pad & bit("DOWN") != 0);
            let tilt = self.stick_axes[1];
            let v = if tilt.abs() > self.settings.input.stick_threshold { -tilt } else { down as i32 as f32 - up as i32 as f32 };
            if v != 0.0 {
                self.scroll = (self.scroll + v * 160.0 * dt).clamp(0.0, 192.0);
            }
        }
        // the ring goes out when the stick has been let alone for a while (the mouse does it at once)
        self.stylus.rest(dt, self.pad_pen || self.pen_down, self.settings.input.stylus_hide);
        if !self.menu.open && self.rstick != (0.0, 0.0) {
            let dead = self.settings.input.stylus_dead;
            if sunpetal_runtime::nativecam::free_stick_enabled() {
                let (rx, ry) = (self.rstick.0 as f64, self.rstick.1 as f64);
                let mag = rx.hypot(ry);
                if mag > dead as f64 {
                    let scale = ((mag - dead as f64) / (1.0 - dead as f64).max(1e-3)).min(1.0) / mag;
                    sunpetal_runtime::nativecam::nudge(rx * scale * 90.0 * dt as f64, -ry * scale * 60.0 * dt as f64);
                }
            } else if let Some(g) = &self.gfx {
                let speed = self.settings.input.stylus_speed;
                let size = (g.size().0, g.size().1);
                if self.stylus.pos.is_none() {
                    self.stylus.pos = Some(self.stylus_home());
                }
                if self.stylus.step(self.rstick, dt, speed, dead, size, (size.0 / 2.0, size.1 / 2.0)) {
                    self.mouse = self.stylus.pos.unwrap_or(self.mouse);
                    self.update_pen();
                }
            }
        }
    }

    /// Where the stylus starts: the middle of the lower screen (or of the window).
    fn stylus_home(&self) -> (f32, f32) {
        let Some(g) = &self.gfx else { return (0.0, 0.0) };
        let size = (g.size().0, g.size().1);
        self.layout().fit(g.size())[1].map_or((size.0 / 2.0, size.1 / 2.0), |r| (r.x + r.w / 2.0, r.y + r.h / 2.0))
    }

    /// A key for the menu, from a pad button (`Back` closes a drop-down list first, then the menu).
    pub(crate) fn menu_key(&mut self, a: pad::Act) {
        if a == pad::Act::Back && !self.gfx.as_ref().is_some_and(|g| g.popup_open()) {
            self.toggle_menu();
            return;
        }
        if let (Some(k), Some(g)) = (pad::key_of(a), &mut self.gfx) {
            g.pad_key(k);
        }
    }

    fn pad_press(&mut self, b: gilrs::Button) {
        let act = pad::press(
            b,
            pad::Ctx {
                menu_open: self.menu.open,
                start_to_game: {
                    let scene = self.shared.scene.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
                    // B-30: «Продолжить» не читает новый файл сцены, `C19_01` остаётся; нижнее меню ходьбы значит, что титул пройден
                    let scene = if self.title_left { None } else { scene };
                    start::start_to_game(
                        scene.as_deref(),
                        start_to_game(self.prompt.is_some() || self.prompt_off < PROMPT_HOLD, self.title_seen || self.title_left, self.title_menu)
                            || (self.on_title && !self.title_left),
                    )
                },
                game_menu_up: self.auto_lower && self.puzzle_hold == 0 && !self.dial_scene,
            },
        );
        if self.pad_log {
            eprintln!("    {:?} -> {:?}", b, act);
        }
        match act {
            pad::Act::Game(bits) => {
                self.pad |= bits;
                self.send_keys();
            }
            pad::Act::GameMenu => self.press("Y"),
            pad::Act::GameBack => {
                self.press("B");
                self.leaving = (LEAVE_PRESSES - 1, LEAVE_GAP);
            }
            pad::Act::OpenMenu | pad::Act::CloseMenu => {
                // what was held goes up: the menu is not the game's
                self.pad = 0;
                self.pad_pen = false;
                self.send_keys();
                self.toggle_menu();
            }
            pad::Act::Nav(d) => {
                self.dpad_dir = Some(d);
                self.nav.hold(Some(d));
                self.menu_key(act);
            }
            pad::Act::Confirm | pad::Act::Back => self.menu_key(act),
            pad::Act::Pen => {
                if sunpetal_runtime::nativecam::free_stick_enabled() {
                    sunpetal_runtime::nativecam::clear_free(false);
                } else {
                    self.pad_pen = true;
                    // the click holds the point where the stick left it (or the middle of the lower screen)
                    if self.stylus.pos.is_none() {
                        self.stylus.pos = Some(self.stylus_home());
                    }
                    self.stylus.idle = 0.0;
                    self.mouse = self.stylus.pos.unwrap_or(self.mouse);
                    self.pen_down = true;
                    if let Some(g) = &self.gfx {
                        if self.layout().touch(g.size(), self.mouse, false).is_none() {
                            self.pen_down = false;
                        }
                    }
                    self.update_pen();
                }
            }
            pad::Act::None => {}
        }
    }

    fn pad_release(&mut self, b: gilrs::Button) {
        if self.pad_log {
            eprintln!("    {:?} released", b);
        }
        if pad::is_pen_button(b) {
            self.pad_pen = false;
            self.pen_down = false;
            self.update_pen();
            return;
        }
        self.pad &= !pad_button(b);
        self.send_keys();
        if matches!(b, gilrs::Button::DPadUp | gilrs::Button::DPadDown | gilrs::Button::DPadLeft | gilrs::Button::DPadRight) {
            self.dpad_dir = None;
            self.nav.hold(self.stick_dir);
        }
    }

    fn pad_axis(&mut self, a: gilrs::Axis, v: f32) {
        use gilrs::Axis::*;
        let threshold = self.settings.input.stick_threshold;
        if self.pad_log {
            eprintln!("    {:?} {:.2}: {}", a, v, pad::axis_use(a));
        }
        match a {
            RightStickX => self.rstick.0 = v,
            RightStickY => self.rstick.1 = v,
            LeftStickX | LeftStickY => {
                self.stick_axes[(a == LeftStickY) as usize] = v;
                // the menu takes the stick as moves; the game as the D-pad
                if self.menu.open {
                    let d = pad::stick_dir(self.stick_axes[0], self.stick_axes[1], threshold);
                    if d != self.stick_dir {
                        self.stick_dir = d;
                        if let Some(d) = d {
                            self.menu_key(pad::Act::Nav(d));
                        }
                    }
                    self.nav.hold(self.dpad_dir.or(self.stick_dir));
                    return;
                }
                self.stick_dir = None;
                let (neg, pos) = if a == LeftStickX { (bit("LEFT"), bit("RIGHT")) } else { (bit("DOWN"), bit("UP")) };
                self.pad &= !(neg | pos);
                if v < -threshold {
                    self.pad |= neg;
                } else if v > threshold {
                    self.pad |= pos;
                }
                self.send_keys();
            }
            _ => {}
        }
    }

    /// The pad went away: nothing stays pressed.
    fn pad_lost(&mut self) {
        self.pad = 0;
        self.rstick = (0.0, 0.0);
        self.stick_axes = [0.0; 2];
        self.pad_pen = false;
        self.pen_down = false;
        self.stick_dir = None;
        self.dpad_dir = None;
        self.nav.hold(None);
        self.send_keys();
        self.update_pen();
    }

    fn update_pen(&mut self) {
        let Some(g) = &self.gfx else { return };
        let pen = match self.dial {
            Some(d) if self.pen_down && !self.menu.open => Some(d.pen()),
            _ if self.pen_down && !self.menu.open => self.layout().touch(g.size(), self.mouse, true),
            _ => None,
        };
        self.shared.input.lock().unwrap().pen = pen;
    }

    fn cycle_layout(&mut self) {
        let i = self.layouts.iter().position(|l| l.name == self.settings.video.layout).unwrap_or(0);
        self.settings.video.layout = self.layouts[(i + 1) % self.layouts.len()].name.to_string();
    }

    /// One frame of the window: the picture taken from the machine, what it shows worked out, drawn (into the
    /// window, or off screen). False when the program is to end (Quit, a restart).
    fn redraw(&mut self) -> bool {
        self.poll_pads();
        self.console.pump(&self.shared);
        // the machine stopped (a failed boot, a fatal error, a panic): say so once, keep the window
        let stopped = self.shared.stopped.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        if let Some(why) = stopped {
            if self.stopped_msg.is_none() {
                eprintln!("stopped: {}", why);
                self.save();
                self.stopped_msg = Some(why);
            }
        }
        if self.tap.1 > 0 {
            self.tap.1 -= 1;
            if self.tap.1 == 0 {
                self.tap.0 = 0;
                self.send_keys();
            }
        }
        // the picture and its wide partner, taken together (the emulation writes them so)
        let (frame, wide_pair) = {
            let mut slot = self.shared.frame.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let f = slot.take();
            let w = if f.is_some() { self.shared.wide_frame.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() } else { None };
            (f, w)
        };
        if let Some((scale, rgba)) = &frame {
            self.dial_scene = dial::recognise(*scale, rgba);
            // the dial's answer plays out on the upper screen a while after the dial is gone
            let was = self.puzzle_hold;
            self.puzzle_hold = if self.dial_scene {
                PUZZLE_FRAMES
            } else if layout::counter_in(*scale, rgba) {
                0 // the map is back: the walk goes on
            } else {
                self.puzzle_hold.saturating_sub(1)
            };
            if was > 0 && self.puzzle_hold == 0 && layout::counter_in(*scale, rgba) {
                // the puzzle is done: straight to the upper screen, the lower's map is not shown after it
                self.auto_lower = false;
                self.hold = None;
                self.want = (false, AUTO_FRAMES);
            }
            // the digits' place is known once they are there; the layout then stays till the puzzle is done
            self.puzzle_side = self.puzzle_hold > 0 && (self.puzzle_side || layout::led_under_panel(*scale, rgba));
            self.device_seen = layout::device_in(*scale, rgba);
            self.counter_seen = layout::counter_in(*scale, rgba);
            self.hint_seen = layout::hint_in(*scale, rgba);
            let coll = layout::collection_in(*scale, rgba);
            if coll != self.coll_seen {
                // on the list again when the collection is entered or left
                self.coll_card.set(false);
                self.coll_seen = coll;
            }
            // a pink flash of the screen's own art can take the sign off for a few frames (the hint blinked on the
            // option screen, B-05): it goes off only when it has been missing for `EDO_HOLD` frames
            if layout::edo_in(*scale, rgba) && !layout::edo_title_in_hint(*scale, rgba) {
                self.edo_seen = true;
                self.edo_off = 0;
            } else if self.edo_seen {
                self.edo_off += 1;
                self.edo_seen = self.edo_off < EDO_HOLD;
            }
            self.prompt = layout::prompt_box(*scale, rgba);
            self.prompt_off = if self.prompt.is_some() { 0 } else { self.prompt_off.saturating_add(1) };
            self.title_seen |= self.prompt.is_some();
            self.title_left = if self.prompt.is_some() { false } else { self.title_left || self.counter_seen || self.auto_lower || self.device_seen };
            let scene = self.shared.scene.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            self.on_title = start::latch(self.on_title, self.prompt.is_some(), scene.as_deref());
            self.title_menu = layout::title_menu_in(*scale, rgba);
            if let Some(left) = layout::portrait_left(*scale, rgba) {
                self.portrait_left = left;
            }
            let paper = layout::paper_in(*scale, rgba);
            if paper && !self.paper {
                self.scroll = 0.0;
            }
            self.paper = paper;
            // the bars of the window: the picture's edge colour if that is one
            let layout = self.layout();
            let ask =
                if self.settings.video.bars_match && matches!(self.settings.video.background.as_str(), "glow" | "edge") { layout::edge_color(&layout, *scale, rgba) } else { None };
            let same = match (ask, self.bar_ask.0) {
                (Some(a), Some(b)) => (0..3).all(|c| (a[c] - b[c]).abs() < 0.04),
                (None, None) => true,
                _ => false,
            };
            self.bar_ask = if same { (self.bar_ask.0, self.bar_ask.1 + 1) } else { (ask, 0) };
            if self.bar_ask.1 >= BAR_FRAMES {
                self.bar_color = self.bar_ask.0;
            }
            // a flat edge that only changes its shade (a logo fading in or out) is followed at once: waiting for
            // it to hold leaves the old colour round a picture gone dark
            if let (Some(a), Some(_)) = (ask, self.bar_color) {
                self.bar_color = Some(a);
            }
            // a change of screen waits until the picture has held for a moment (a fade, a
            // flash between scenes would flicker it)
            if let Some(w) = layout::lower_wanted(*scale, rgba) {
                // leaving by SELECT: another B until the lower screen is the map again
                if self.leaving.0 > 0 {
                    if !w {
                        self.leaving = (0, 0);
                    } else if self.leaving.1 == 0 {
                        self.leaving = (self.leaving.0 - 1, LEAVE_GAP);
                        self.press("B");
                    } else {
                        self.leaving.1 -= 1;
                    }
                }
                self.want = if w == self.want.0 { (w, self.want.1 + 1) } else { (w, 0) };
                if self.want.1 >= AUTO_FRAMES {
                    self.auto_lower = w;
                }
                self.hold = next_hold(self.hold, w, self.want.1 >= AUTO_FRAMES);
            }
        }
        if let Some(uv) = &self.ult_video {
            uv.tick(self.shared.vblank.load(Ordering::Relaxed));
        }
        let movie_frame = self.shared.movie_frame.lock().unwrap().clone();
        if let Some(g) = &mut self.gfx {
            if let Some(mf) = &movie_frame {
                g.upload_movie(mf.width, mf.height, &mf.rgba);
            } else {
                g.clear_movie();
            }
        }
        if let (Some((scale, rgba)), Some(g)) = (frame, &mut self.gfx) {
            g.upload(scale, &rgba);
            // the 3D scene widened, when the emulation made one for this picture
            match wide_pair {
                Some((sc, e, px)) => {
                    g.upload_wide(sc, e, &px);
                    self.wide_now = e;
                }
                None => self.wide_now = 0,
            }
        }
        // the picture goes dark for a skip and comes back after it
        let target = if self.shared.skip.load(Ordering::Relaxed) { 1.0 } else { 0.0 };
        self.skip_fade += (target - self.skip_fade).clamp(-0.07, 0.07);
        let fade = self.skip_fade;
        let mut action = None;
        let mut want_shape: Option<f32> = None;
        // the F9 toast lives for about 3 seconds
        if self.toast.as_ref().is_some_and(|(_, at)| at.elapsed() >= std::time::Duration::from_secs(3)) {
            self.toast = None;
        }
        let toast = self.toast.as_ref().map(|(m, _)| m.clone());
        let mut typed: Option<String> = None;
        {
            let (cursor, pen_now) = (self.stylus.pos.filter(|_| !self.menu.open), self.pen_down);
            let App {
                gfx,
                menu,
                console,
                force_full,
                settings,
                layouts,
                touch_held,
                stopped_msg,
                shared,
                ult_video,
                counter_seen,
                hint_seen,
                puzzle_hold,
                puzzle_side,
                device_seen,
                coll_seen,
                coll_card,
                pending_capture,
                edo_seen,
                prompt,
                bar_color,
                auto_lower,
                hold,
                wide_now,
                paper,
                scroll,
                portrait_left,
                ..
            } = self;
            let live = layout::Live {
                vblank: shared.vblank.load(Ordering::Relaxed),
                counter_seen: *counter_seen,
                hint_seen: *hint_seen,
                both: *puzzle_hold > 0,
                both_side: *puzzle_side,
                device: *device_seen,
                collection: coll_seen.then(|| coll_card.get()),
                lower: *auto_lower || hold.is_some(),
                edo: *edo_seen,
                prompt: *prompt,
                wide: *wide_now as f32,
                scroll: (*paper && *auto_lower).then_some(*scroll),
                movie: *shared.movie_spec.lock().unwrap(),
            };
            if let Some(g) = gfx {
                let layout = layout::find(layouts, &settings.video, &live);
                g.bar_color = *bar_color;
                g.rec_vblank = live.vblank;
                g.rec_journal = format!("{{\"vblank\":{},\"layout\":{:?},\"window\":[{},{}],\"auto_lower\":{},\"hold\":{},\"counter\":{},\"hint\":{},\"edo\":{},\"puzzle_hold\":{},\"wide\":{},\"res\":{},{}}}", live.vblank, layout.name, g.size().0, g.size().1, live.lower, hold.is_some(), live.counter_seen, live.hint_seen, live.edo, *puzzle_hold, live.wide, settings.video.res, { let st = shared.ds_state.lock().unwrap(); if st.is_empty() { "\"ds_vblank\":null".to_string() } else { st.clone() } });
                if let Some(p) = pending_capture.take() {
                    g.capture = Some(p);
                }
                // the 3D view is widened to the window's shape when the upper screen is alone
                let base = layout::find(layouts, &settings.video, &layout::Live { wide: 0.0, ..live });
                // the layout the setting names, not what the game moves to for a moment (a puzzle, a card)
                if settings.video.follow_shape && !settings.video.fullscreen {
                    let named = layouts.iter().find(|l| l.name == settings.video.layout).unwrap_or(&base);
                    want_shape = Some(named.size.0 * named.fit.par.clamp(0.25, 4.0) / named.size.1);
                }
                let upper_alone = base.screens[0].is_some() && (base.screens[1].is_none() || base.name == "overlay");
                let want = if settings.video.wide && upper_alone {
                    layout::wide_each_side(g.size(), settings.video.pixel_aspect, layout::wide_cap(settings.video.wide_limit, sunpetal_runtime::nds::WIDE_MAX))
                } else {
                    0
                };
                shared.wide_px.store(want, Ordering::Relaxed);
                let names: Vec<&str> = layouts.iter().map(|l| l.name).collect();
                let fx = settings.effects.clone();
                let internal = (256 * settings.video.res as u32, 192 * settings.video.res as u32);
                let pad_on = settings.touch_controls_on();
                let (ww, wh) = g.window_size();
                let band = touchpad::band(ww, wh);
                g.reserve = if pad_on { band.h } else { 0.0 };
                let corner_on = cfg!(target_os = "android") && !pad_on;
                // the touch panel and the Android corner show the speed figures themselves; elsewhere they go over the picture
                let stats_on = settings.video.show_stats && !pad_on && !corner_on;
                // the dialogue line, drawn here in the window's resolution (the game's raster text is hidden)
                let vrect = layout.fit(g.size())[0];
                let crisp = match settings.video.dialogue_text.as_str() {
                    "pixel" => false,
                    "crisp" => vrect.is_some(),
                    _ => vrect.is_some_and(|r| r.h / 192.0 >= 2.0),
                };
                shared.crisp_text.store(crisp, Ordering::Relaxed);
                // the line goes with the picture it was made for (empty when that picture has the game's own letters)
                let vline = shared.dialogue_text.lock().unwrap().clone();
                let vwide = *wide_now as f32;
                let lang = config::Lang::resolve(&settings.interface.language);
                menu.short = !(settings.ui.full_menu || *force_full || menu.forced_full);
                if menu.open || console.open || pad_on || corner_on || stats_on || fade > 0.0 || vline.is_some() || cursor.is_some() || toast.is_some() || stopped_msg.is_some() {
                    let held = touch_held.clone();
                    let mut f = |ctx: &egui::Context| {
                        if fade > 0.0 {
                            // first, so that the buttons stay on top of it and can cancel the skip
                            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("skipfade")));
                            p.rect_filled(ctx.content_rect(), 0.0, egui::Color32::from_black_alpha((fade * 255.0) as u8));
                        }
                        // not over the settings menu: it is drawn above the picture, and the line would lie across its buttons (B-36)
                        if let (Some(text), Some(r), false) = (&vline, vrect, menu.open) {
                            paint_dialogue(ctx, r, vwide, *portrait_left, text, &settings.video.dialogue_font);
                        }
                        if corner_on {
                            let info = match stopped_msg {
                                Some(why) => format!("stopped: {}", why),
                                None if settings.video.show_stats => shared.status.lock().unwrap().clone(),
                                None => String::new(),
                            };
                            let fast = settings.emulation.fast_button.then(|| shared.fast.load(Ordering::Relaxed));
                            let skip = settings.emulation.skip_button.then(|| shared.skip.load(Ordering::Relaxed));
                            touchpad::paint_menu_button(ctx, ww, wh, &info, fast, skip);
                        }
                        if stats_on {
                            // one line, in the top right corner (the game's own counter is at the left)
                            let info = match stopped_msg {
                                Some(why) => format!("stopped: {}", why),
                                None => shared.status.lock().unwrap().lines().take(2).collect::<Vec<_>>().join("   "),
                            };
                            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("stats")));
                            let galley = p.layout_no_wrap(info, egui::FontId::monospace(13.0), egui::Color32::WHITE);
                            let at = ctx.content_rect().right_top() + egui::vec2(-8.0 - galley.size().x, 8.0);
                            p.rect_filled(egui::Rect::from_min_size(at, galley.size()).expand(4.0), 3.0, egui::Color32::from_black_alpha(160));
                            p.galley(at, galley, egui::Color32::WHITE);
                        }
                        if pad_on {
                            let info = match stopped_msg {
                                Some(why) => format!("stopped: {}", why),
                                None if settings.video.show_stats => shared.status.lock().unwrap().clone(),
                                None => String::new(),
                            };
                            touchpad::paint(ctx, band, &held, &info);
                        }
                        if let Some((x, y)) = cursor {
                            // the pad's stylus: a ring, filled while it touches
                            let ppp = ctx.pixels_per_point();
                            let c = egui::pos2(x / ppp, y / ppp);
                            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("stylus")));
                            if pen_now {
                                p.circle_filled(c, 7.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 170));
                            }
                            p.circle_stroke(c, 8.0, egui::Stroke::new(3.0, egui::Color32::BLACK));
                            p.circle_stroke(c, 8.0, egui::Stroke::new(1.5, egui::Color32::WHITE));
                        }
                        if menu.open {
                            menu.pack_groups = shared.pack_groups.lock().unwrap().clone();
                            menu.originals = shared.originals.load(Ordering::Relaxed);
                            menu.ultimate = shared.ultimate.load(Ordering::Relaxed);
                            let caps = config::UltimateCaps::from_bits(shared.ult_caps.load(Ordering::Relaxed));
                            menu.ult_caps = caps;
                            menu.dump_2d_new = shared.dump_2d_new.load(Ordering::Relaxed);
                            menu.dump_on_touch = shared.dump_on_touch.load(Ordering::Relaxed);
                            action = menu.show(ctx, settings, &names, internal);
                            shared.originals.store(menu.originals, Ordering::Relaxed);
                            let models_on = caps.models_active(&settings.video.graphics, menu.originals, &settings.ultimate);
                            shared.ultimate.store(models_on, Ordering::Relaxed);
                            sunpetal_runtime::ultaudio::set_enabled(caps.audio_active(&settings.video.graphics, menu.originals, &settings.ultimate));
                            if let Some(uv) = ult_video {
                                uv.set_enabled(caps.video_active(&settings.video.graphics, menu.originals, &settings.ultimate));
                            }
                            shared.dump_2d_new.store(menu.dump_2d_new, Ordering::Relaxed);
                            shared.dump_on_touch.store(menu.dump_on_touch, Ordering::Relaxed);
                        }
                        if console.open {
                            typed = console.show(ctx);
                        }
                        if let Some(msg) = &toast {
                            paint_toast(ctx, msg);
                        }
                        if let Some(msg) = stopped_msg.as_deref() {
                            paint_stopped(ctx, lang, msg);
                        }
                    };
                    g.draw(&layout, &fx, Some(&mut f));
                } else {
                    g.draw(&layout, &fx, None);
                }
            }
        }
        // the window takes the picture's shape, keeping its area (once per change of shape, so a window the player drags stays)
        match want_shape {
            Some(a) if (a - self.shape_last).abs() > 0.004 => {
                let area = self.win_size.0 as f32 * self.win_size.1 as f32;
                let w = (area * a).sqrt();
                if let Some(win) = &self.window {
                    let _ = win.request_inner_size(winit::dpi::PhysicalSize::new(w as u32, (w / a) as u32));
                }
                self.shape_last = a;
            }
            Some(_) => {}
            None => self.shape_last = 0.0,
        }
        if action == Some(ui::Action::Quit) {
            self.save();
            return false;
        }
        if let Some(line) = typed {
            match self.console.submit(&self.shared, &line) {
                Some(console::Ask::Goto(scene)) => {
                    self.console.say(&format!("restarting to play to {} …", scene));
                    self.save();
                    self.restart = true;
                    let mut args = restart_args(std::env::args_os().skip(1).collect(), &self.settings.video.texture_pack);
                    // the old --goto goes, the new one comes
                    if let Some(i) = args.iter().position(|a| a == "--goto") {
                        args.drain(i..(i + 2).min(args.len()));
                    }
                    args.push("--goto".into());
                    args.push(scene.into());
                    *self.shared.restart.lock().unwrap() = Some(args);
                    return false;
                }
                Some(console::Ask::Shot) => {
                    self.dump_shot();
                    self.console.say("shot written to artifacts/shots");
                }
                None => {}
            }
        }
        // a save to export or import: the emulation does it (paused or not); what it did comes back below
        match &action {
            Some(ui::Action::ExportSave(to)) => *self.shared.save_job.lock().unwrap() = Some(emu::SaveJob::Export(to.clone())),
            Some(ui::Action::ImportSave(from)) => *self.shared.save_job.lock().unwrap() = Some(emu::SaveJob::Import(from.clone())),
            _ => {}
        }
        let done = self.shared.save_done.lock().unwrap().take();
        match done {
            Some((false, said)) => self.menu.say(said.unwrap_or_else(|e| e)),
            // the file is in place: the game starts anew and reads it (the machine writes nothing more)
            Some((true, Ok(said))) => {
                eprintln!("{}", said);
                action = Some(ui::Action::Restart);
            }
            Some((true, Err(e))) => self.menu.say(e),
            None => {}
        }
        if action == Some(ui::Action::Restart) {
            self.save();
            self.restart = true;
            *self.shared.restart.lock().unwrap() = Some(restart_args(std::env::args_os().skip(1).collect(), &self.settings.video.texture_pack));
            return false;
        }
        if action == Some(ui::Action::PickGame) {
            self.save();
            #[cfg(target_os = "android")]
            {
                match ANDROID_FILES_DIR.get() {
                    Some(dir) => match android::ask_for_game(dir) {
                        Ok(()) => return false,
                        Err(e) => self.menu.say(e.to_string()),
                    },
                    None => self.menu.say("cannot ask for the game file: no files folder".to_string()),
                }
            }
        }
        if self.settings != self.applied {
            let layout_changed = self.settings.video.layout != self.applied.video.layout
                || self.settings.video.lower != self.applied.video.lower
                || self.settings.video.panel != self.applied.video.panel
                || self.settings.video.auto != self.applied.video.auto
                || self.settings.video.res != self.applied.video.res
                || self.settings.interface.language != self.applied.interface.language;
            self.apply();
            if layout_changed {
                self.set_title();
            }
            if !self.menu.open {
                self.save();
            }
        }
        // the machine waits while the menu is open
        let pause = self.menu.open && self.settings.emulation.pause_in_menu;
        self.shared.paused.store(pause, Ordering::Relaxed);
        if let Some(w) = &self.window {
            w.request_redraw();
        }
        true
    }
}

impl ApplicationHandler for App {
    /// The app is no longer shown (on Android the window's surface goes with it): the picture's
    /// resources are let go, the machine waits; `resumed` makes them again.
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.save();
        self.gfx = None;
        self.window = None;
        self.touch = None;
        self.pen_down = false;
        self.dial = None;
        self.pad_touches.clear();
        self.touch_held.clear();
        self.send_keys();
        self.shared.paused.store(true, Ordering::Relaxed);
    }

    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let [w, h] = self.settings.video.window;
        let attrs = Window::default_attributes().with_title("Sunpetal").with_inner_size(LogicalSize::new(w, h));
        let window = Arc::new(el.create_window(attrs).expect("a window"));
        match gfx::Gfx::new(window.clone()) {
            Ok(g) => self.gfx = Some(g),
            Err(e) => {
                eprintln!("{}", e);
                el.exit();
                return;
            }
        }
        self.win_size = (window.inner_size().width, window.inner_size().height);
        self.window = Some(window);
        self.shared.paused.store(self.menu.open && self.settings.emulation.pause_in_menu, Ordering::Relaxed);
        // everything that is not the first draw's business: the settings, in effect
        self.applied = Settings { video: config::Video { res: 0, fullscreen: !self.settings.video.fullscreen, ..self.settings.video.clone() }, ..self.settings.clone() };
        self.applied.input.keys.clear();
        self.apply();
        self.set_title();
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, ev: WindowEvent) {
        // the key a button is being set to: the next press, whatever it is (Esc cancels)
        if let WindowEvent::KeyboardInput { event, .. } = &ev {
            if event.state == ElementState::Pressed && !event.repeat {
                if let (Some(button), PhysicalKey::Code(code)) = (self.menu.rebinding.clone(), event.physical_key) {
                    self.menu.rebinding = None;
                    if code != KeyCode::Escape {
                        // a key belongs to one button
                        let name = format!("{:?}", code);
                        self.settings.input.keys.retain(|_, k| *k != name);
                        self.settings.input.keys.insert(button, name);
                        let defaults = config::Input::default().keys;
                        for (b, k) in defaults {
                            self.settings.input.keys.entry(b).or_insert(k);
                        }
                    }
                    return;
                }
            }
        }
        // the menu sees the events while it is open
        // the debug console: the backquote opens and closes it
        if let WindowEvent::KeyboardInput { event, .. } = &ev {
            if event.state == ElementState::Pressed && !event.repeat && event.physical_key == PhysicalKey::Code(KeyCode::Backquote) && self.console.enabled {
                self.console.toggle();
                return;
            }
        }
        let ui_open = self.menu.open || self.console.open;
        let mut consumed = false;
        if ui_open {
            if let Some(g) = &mut self.gfx {
                consumed = g.ui_event(&ev);
            }
        }
        match ev {
            WindowEvent::CloseRequested => {
                self.save();
                el.exit();
            }
            WindowEvent::Resized(s) => {
                if let Some(g) = &mut self.gfx {
                    g.resize(s.width, s.height);
                }
                if !self.settings.video.fullscreen && s.width > 0 && s.height > 0 {
                    self.win_size = (s.width, s.height);
                }
            }
            WindowEvent::ModifiersChanged(m) => self.alt = m.state().alt_key(),
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else { return };
                let code = if self.alt { alt_f_key(code) } else { code };
                let down = event.state == ElementState::Pressed;
                // the game did not start or stopped: Esc or Enter closes, nothing else goes to the game or the menu
                if self.stopped_msg.is_some() {
                    if down && !event.repeat && matches!(code, KeyCode::Escape | KeyCode::Enter) {
                        self.save();
                        el.exit();
                    }
                    return;
                }
                // a page of paper scrolled over both screens: up and down move it, the game does not get them
                if self.live().scroll.is_some() && !self.menu.open && matches!(code, KeyCode::ArrowUp | KeyCode::ArrowDown) {
                    if down {
                        let d = if code == KeyCode::ArrowUp { -24.0 } else { 24.0 };
                        self.scroll = (self.scroll + d).clamp(0.0, 192.0);
                    }
                    return;
                }
                // buttons are released whatever the menu is doing; pressed only in the game
                if let Some(&b) = self.keymap.get(&code) {
                    if !down {
                        self.kb &= !b;
                        self.send_keys();
                    } else if !ui_open {
                        self.kb |= b;
                        self.send_keys();
                    }
                    if !ui_open || !down {
                        return;
                    }
                }
                if consumed {
                    return;
                }
                if !down || event.repeat {
                    if code == KeyCode::Tab {
                        self.shared.fast.store(false, Ordering::Relaxed);
                    }
                    return;
                }
                match code {
                    KeyCode::F1 => self.toggle_menu_as(true),
                    KeyCode::Escape => self.toggle_menu_as(false),
                    KeyCode::Tab if self.settings.emulation.fast_key => self.shared.fast.store(true, Ordering::Relaxed),
                    KeyCode::F2 => self.cycle_layout(),
                    KeyCode::F8 => self.swap_screen(),
                    KeyCode::F3 => self.settings.video.linear = !self.settings.video.linear,
                    KeyCode::F10 | KeyCode::KeyP | KeyCode::Slash => self.dump_shot(),
                    KeyCode::F9 => self.dump_rec(),
                    KeyCode::F7 => {
                        self.shared.toggle_skip();
                    }
                    KeyCode::F6 => self.settings.effects = self.settings.effects.next_preset(),
                    KeyCode::F4 => self.settings.video.res = self.settings.video.res.saturating_sub(1).max(1),
                    KeyCode::F5 => self.settings.video.res = (self.settings.video.res + 1).min(8),
                    KeyCode::PageUp => self.scroll = (self.scroll - 96.0).max(0.0),
                    KeyCode::PageDown => self.scroll = (self.scroll + 96.0).min(192.0),
                    KeyCode::F11 => self.settings.video.fullscreen = !self.settings.video.fullscreen,
                    KeyCode::F12 => self.toggle_originals(),
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => y * 24.0,
                    winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32 / 3.0,
                };
                self.scroll = (self.scroll - d).clamp(0.0, 192.0);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = (position.x as f32, position.y as f32);
                // the mouse is in charge again: the pad's stylus point goes
                self.stylus.pos = None;
                self.update_pen();
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } if !consumed => {
                self.pen_down = state == ElementState::Pressed;
                if self.pen_down && !self.menu.open && self.settings.emulation.click_skips_logos {
                    self.shared.logo_click.store(true, Ordering::Relaxed);
                }
                // a press must land on the screen; a drag may leave it
                if self.pen_down && !self.menu.open {
                    if let Some(g) = &self.gfx {
                        if self.layout().touch(g.size(), self.mouse, false).is_none() {
                            self.pen_down = false;
                        }
                    }
                }
                self.update_pen();
            }
            WindowEvent::Touch(t) => {
                use winit::event::TouchPhase::*;
                let p = (t.location.x as f32, t.location.y as f32);
                if t.phase == Started && !consumed && !self.menu.open && self.settings.emulation.click_skips_logos {
                    self.shared.logo_click.store(true, Ordering::Relaxed);
                }
                let band = self.gfx.as_ref().filter(|_| self.settings.touch_controls_on()).map(|g| {
                    let (w, h) = g.window_size();
                    touchpad::band(w, h)
                });
                let corner = self.gfx.as_ref().filter(|_| cfg!(target_os = "android") && !self.settings.touch_controls_on()).map(|g| g.window_size());
                match t.phase {
                    Started if !self.menu.open && !consumed && corner.is_some_and(|(w, h)| touchpad::on_menu_button(w, h, p)) => {
                        self.toggle_menu();
                    }
                    Started if !self.menu.open && !consumed && corner.is_some_and(|(w, h)| touchpad::on_swap_button(w, h, p)) => {
                        self.swap_screen();
                    }
                    Started if !self.menu.open && !consumed && self.settings.emulation.skip_button && corner.is_some_and(|(w, h)| touchpad::on_skip_button(w, h, p)) => {
                        // a tap starts a skip, another cancels it
                        self.shared.toggle_skip();
                    }
                    Started if !self.menu.open && !consumed && self.settings.emulation.fast_button && corner.is_some_and(|(w, h)| touchpad::on_fast_button(w, h, p)) => {
                        let on = !self.shared.fast.load(Ordering::Relaxed);
                        self.shared.fast.store(on, Ordering::Relaxed);
                    }
                    Started if !self.menu.open && !consumed => {
                        let on_screen = self.gfx.as_ref().is_some_and(|g| self.layout().touch(g.size(), p, false).is_some());
                        if on_screen && self.touch.is_none() {
                            self.touch = Some(t.id);
                            self.pen_down = true;
                            self.mouse = p;
                            self.dial = None;
                            if self.settings.input.dial_swipe && self.dial_scene {
                                let at = self.gfx.as_ref().and_then(|g| self.layout().touch(g.size(), p, false));
                                self.dial = at.and_then(|(x, y)| dial::Dial::grab((x as f32, y as f32)));
                            }
                        } else if let Some(b) = band {
                            if touchpad::on_menu(b, p) {
                                self.toggle_menu();
                            } else if touchpad::on_screen_button(b, p) {
                                self.swap_screen();
                            } else {
                                self.pad_touches.insert(t.id, p);
                            }
                        }
                    }
                    Moved => {
                        if self.touch == Some(t.id) {
                            self.mouse = p;
                            if self.dial.is_some() {
                                let at = self.gfx.as_ref().and_then(|g| self.layout().touch(g.size(), p, true));
                                let gain = self.settings.input.dial_gain;
                                if let (Some((x, _)), Some(d)) = (at, self.dial.as_mut()) {
                                    d.moved(x as f32, gain);
                                }
                            }
                        } else if let Some(q) = self.pad_touches.get_mut(&t.id) {
                            *q = p;
                        }
                    }
                    Ended | Cancelled => {
                        if self.touch == Some(t.id) {
                            self.touch = None;
                            self.pen_down = false;
                            self.dial = None;
                        }
                        self.pad_touches.remove(&t.id);
                    }
                    _ => {}
                }
                self.touch_held = match band {
                    Some(b) if !self.pad_touches.is_empty() => touchpad::pressed(b, &self.pad_touches.values().copied().collect::<Vec<_>>()),
                    _ => Vec::new(),
                };
                self.send_keys();
                self.update_pen();
            }
            WindowEvent::RedrawRequested if !self.redraw() => {
                el.exit();
            }
            _ => {}
        }
    }
}

/// What the application starts with.
pub struct Options {
    pub rom: PathBuf,
    pub out: Option<PathBuf>,
    pub save: Option<PathBuf>,
    pub mute: bool,
    pub res: Option<usize>,
    pub menu: bool,
    /// The full settings menu for this run (`--full-menu`), over the setting `[ui] full_menu`.
    pub full_menu: bool,
    pub dump: Option<PathBuf>,
    pub pack: Option<PathBuf>,
    /// The data file for the translation for this run (`--data FILE`), over the setting `[game] data`.
    pub data: Option<PathBuf>,
    /// The game language for this run (`--lang ru`; `--lang none`: the ROM's own text), over the setting.
    pub lang: Option<String>,
    /// The widened 3D view for this run (`--wide on|off`), over the setting.
    pub wide: Option<bool>,
    /// The 3D engine for this run (`--renderer software|gpu`), over the setting.
    pub renderer: Option<String>,
    /// `--pipeline`: do not wait for the GPU's 3D frame (stage 8ж.5).
    pub pipeline: bool,
    /// `--goto Cnn_yy` (with `--script`): the machine plays to that scene through the menu of requests first.
    pub goto: Option<String>,
    /// Why the game cannot start (a missing or wrong ROM, a damaged data file): the window shows it
    /// instead of the game, and the machine is not started. None: start as usual.
    pub error: Option<String>,
}

/// Runs the game in a window until it closes.
/// Alt+digit row is the F row: 1…9 are F1…F9, 0 is F10, - is F11, = is F12.
fn alt_f_key(code: KeyCode) -> KeyCode {
    use KeyCode::*;
    match code {
        Digit1 => F1,
        Digit2 => F2,
        Digit3 => F3,
        Digit4 => F4,
        Digit5 => F5,
        Digit6 => F6,
        Digit7 => F7,
        Digit8 => F8,
        Digit9 => F9,
        Digit0 => F10,
        Minus => F11,
        Equal => F12,
        c => c,
    }
}

pub fn run(o: Options, el: EventLoop<()>) {
    let (mut app, shared, _stream) = prepare(o, false);
    el.set_control_flow(ControlFlow::Poll);
    el.run_app(&mut app).expect("the event loop");
    stop_machine(&shared);
}

/// The window is closed (or the script done): stop the machine (its thread saves the backup memory and exits).
fn stop_machine(shared: &Shared) {
    shared.quit.store(true, Ordering::Relaxed);
    if !shared.machine_started.load(Ordering::Relaxed) {
        return;
    }
    for _ in 0..100 {
        if shared.stopped.lock().unwrap().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let why = shared.stopped.lock().unwrap().clone();
    if let Some(why) = why {
        eprintln!("stopped: {}", why);
    }
}

/// The settings read and put over by the options, the machine started, the app made (no window yet). `scripted`:
/// no sound, no pads, the settings never saved.
/// The pictures' pack of a folder of PS2 models (`…/models` → `…/pack`, as `tools/ult/build_areas.py` lays them out), when
/// it is there and not among `packs` already.
fn ult_pictures(models: &std::path::Path, packs: &[PathBuf]) -> Option<PathBuf> {
    if !models.is_dir() {
        return None;
    }
    let pack = models.parent()?.join("pack");
    let same = |p: &PathBuf| p == &pack || p.canonicalize().ok().zip(pack.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    (pack.is_dir() && !packs.iter().any(same)).then_some(pack)
}

fn prepare(o: Options, scripted: bool) -> (App, Arc<Shared>, Option<cpal::Stream>) {
    // K-247: the native modules are the app's default (parity with ARM 19 scenes × 30 000 frames, 0 differences);
    // SUNPETAL_NATIVE=0 takes the game back to its ARM code
    sunpetal_runtime::nativeflag::set_default(true);
    eprintln!("native modules: {}", if sunpetal_runtime::nativeflag::all() { "on" } else { "off (SUNPETAL_NATIVE=0)" });
    let mut error = o.error;
    let rom = o.rom;
    let mut settings = config::load();
    if let Some(r) = o.res {
        settings.video.res = r.clamp(1, 8);
    }
    if let Some(w) = o.wide {
        settings.video.wide = w;
    }
    if let Some(r) = o.renderer {
        settings.video.renderer = r;
        settings.sanitize(); // an unknown name becomes `software`
    }
    if o.pipeline {
        settings.emulation.pipeline = true;
    }
    if let Some(l) = o.lang {
        settings.game.language = if l == "none" { String::new() } else { l };
    }
    // the debug menu records the session's input from its start, so that a bookmark (console `bookmark NAME`) can replay it (K-221)
    if std::env::var("SUNPETAL_DEBUG_MENU").is_ok_and(|v| !v.is_empty() && v != "0") && std::env::var_os("SUNPETAL_INPUT_REC").is_none() {
        let dir = PathBuf::from("artifacts/bookmarks/.session");
        if std::fs::create_dir_all(&dir).is_ok() {
            std::env::set_var("SUNPETAL_INPUT_REC", dir.join("input.txt"));
        }
    }
    let mut cfg = Config::new(&rom);
    // saves go beside the ROM; with no ROM file, beside the data file
    let beside = if rom.as_os_str().is_empty() { o.pack.as_deref() } else { Some(rom.as_path()) };
    cfg.out = o.out.unwrap_or_else(|| beside.and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_default());
    cfg.save = o.save;
    cfg.dump_textures = o.dump;
    // 2D pictures (8е.3): a folder or a data file by the variable, else the 2D part of the data file in use (below)
    // (the variable wins over the setting `video.pack_2d`)
    cfg.pack_2d = std::env::var_os("SUNPETAL_PACK_2D").map(PathBuf::from).filter(|p| p.exists()).or_else(|| {
        let p = PathBuf::from(&settings.video.pack_2d);
        if settings.video.pack_2d.is_empty() {
            None
        } else if p.exists() {
            Some(p)
        } else {
            eprintln!("2D pack {}: no such folder or file, ignored", p.display());
            None
        }
    });
    cfg.texture_pack = o.pack.or_else(|| {
        let p = PathBuf::from(&settings.video.texture_pack);
        if settings.video.texture_pack.is_empty() {
            let found = locate::find_data(&locate::search_dirs());
            if let Some(f) = &found {
                eprintln!("data file: {}", f.display());
            }
            found
        } else if p.exists() {
            Some(p)
        } else {
            eprintln!("texture pack {}: no such folder or file, ignored", p.display());
            None
        }
    });
    // a data file is checked whole before the game starts from it: a damaged one is no game, and
    // beside a ROM it is only left out
    if error.is_none() {
        if let Some(p) = cfg.texture_pack.clone().filter(|p| p.is_file()) {
            // damaged, or made from another ROM than the one beside it (a ROM kept inside the file is
            // checked against its `META` when the game boots, and the window says so)
            let checked = locate::check_data(&p).and_then(|_| if rom.as_os_str().is_empty() { Ok(()) } else { locate::check_pair(&p, &rom) });
            if let Err(e) = checked {
                if rom.as_os_str().is_empty() {
                    // scripts and CI read the exit code: keep the message box and the exit for them
                    if scripted {
                        locate::tell(&e);
                        std::process::exit(2);
                    }
                    error = Some(e);
                    cfg.texture_pack = None;
                } else {
                    locate::tell(&format!("{}\n\nThe game starts from the ROM without the data file.", e));
                    cfg.texture_pack = None;
                }
            }
        }
    }
    if cfg.pack_2d.is_none() {
        cfg.pack_2d = cfg.texture_pack.clone().filter(|p| p.is_file() && sunpetal_data::container::Container::tags(p).is_ok_and(|t| t.contains(sunpetal_data::pack2d::TAG)));
    }
    // the pack in use is the texture setting (the menu's list of sets starts from its folder)
    if let Some(p) = cfg.texture_pack.as_ref().filter(|p| p.is_file()) {
        settings.video.texture_pack = p.display().to_string();
    }
    // the translation's file: `--data`, then `[game] data`, then (older configs) the texture setting's file; the
    // texture setting is only the pictures
    let named_data = o.data.clone().or_else(|| Some(PathBuf::from(&settings.game.data)).filter(|p| !p.as_os_str().is_empty()));
    if let Some(d) = &named_data {
        if !d.is_file() {
            eprintln!("data file {}: no such file, ignored", d.display());
        }
    }
    if let Some(d) = named_data.filter(|d| d.is_file()) {
        cfg.data = Some(d);
    } else if cfg.texture_pack.as_ref().is_some_and(|p| p.is_file()) {
        cfg.data = cfg.texture_pack.clone();
    }
    if cfg.data.is_some() && !settings.game.language.is_empty() {
        cfg.language = Some(settings.game.language.clone());
    }
    if rom.as_os_str().is_empty() {
        cfg.data = cfg.texture_pack.clone();
    } else if cfg.data.is_none() && !settings.game.language.is_empty() {
        eprintln!(
            "the game language `{}` is set, but there is no data file to take it from (`--data`, `[game] data`, or the texture setting); the ROM's own text is used",
            settings.game.language
        );
    }
    // SUNPETAL_EXTRA_PACK: more packs (`:`-joined paths) laid over the texture pack, e.g. the PS2 replacement pictures
    // over the translation's data file; the later ones win
    if let Some(extra) = std::env::var_os("SUNPETAL_EXTRA_PACK").filter(|e| !e.is_empty()) {
        let mut all: Vec<PathBuf> = cfg.texture_pack.iter().cloned().collect();
        all.extend(std::env::split_paths(&extra));
        match std::env::join_paths(all) {
            Ok(j) => cfg.texture_pack = Some(PathBuf::from(j)),
            Err(e) => eprintln!("SUNPETAL_EXTRA_PACK: {}", e),
        }
    }
    // K-249: SUNPETAL_ULT_MODELS / SUNPETAL_ULT_CHARS alone gave the PS2 models without their pictures (they are in the
    // `pack` folder beside the models' folder, `tools/ult/build_areas.py` / `build_chars.py`): laid over automatically
    for var in ["SUNPETAL_ULT_MODELS", "SUNPETAL_ULT_CHARS"] {
        if let Some(models) = std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from) {
            let packs: Vec<PathBuf> = cfg.texture_pack.iter().flat_map(|p| std::env::split_paths(p).collect::<Vec<_>>()).collect();
            match ult_pictures(&models, &packs) {
                Some(pack) => {
                    eprintln!("PS2 models' pictures ({var}): {}", pack.display());
                    let all: Vec<PathBuf> = packs.into_iter().chain(std::iter::once(pack)).collect();
                    if let Ok(j) = std::env::join_paths(all) {
                        cfg.texture_pack = Some(PathBuf::from(j));
                    }
                }
                None if models.is_dir() && models.parent().is_none_or(|d| !d.join("pack").is_dir()) && std::env::var_os("SUNPETAL_EXTRA_PACK").is_none() => {
                    eprintln!("{var} {}: no `pack` folder beside it, the PS2 models go without pictures (SUNPETAL_EXTRA_PACK names them)", models.display())
                }
                None => {}
            }
        }
    }
    // the PS2 ultimate sections: MODL / ANIM / AUDI / MOVI in the data file and texture pack, plus env flags (K-241, У10.3)
    let all_data_files: Vec<PathBuf> = cfg.texture_pack.iter().flat_map(|p| std::env::split_paths(p)).chain(cfg.data.iter().cloned()).collect();
    let mut ult_caps = config::UltimateCaps::from_files(&all_data_files);
    if std::env::var_os("SUNPETAL_ULT_MODELS").is_some_and(|v| !v.is_empty()) {
        ult_caps.models = true;
    }
    if sunpetal_runtime::ultaudio::env_enabled() {
        ult_caps.audio = true;
    }
    if sunpetal_runtime::ultvideo::enabled() {
        ult_caps.video = true;
    }
    let mut model_files: Vec<PathBuf> = all_data_files;
    model_files.retain(|p| p.is_file() && sunpetal_data::container::Container::tags(p).is_ok_and(|t| t.contains(sunpetal_data::models::TAG)));
    model_files.dedup();
    sunpetal_runtime::nds::set_model_files(model_files);
    let shared = Shared::new();
    let start_originals = settings.video.graphics == "standard";
    shared.ult_caps.store(ult_caps.to_bits(), Ordering::Relaxed);
    shared.ultimate.store(ult_caps.models_active(&settings.video.graphics, start_originals, &settings.ultimate), Ordering::Relaxed);
    sunpetal_runtime::ultaudio::set_enabled(ult_caps.audio_active(&settings.video.graphics, start_originals, &settings.ultimate));
    shared.scale.store(settings.video.res, Ordering::Relaxed);
    shared.renderer.store((config::parse_renderer(&settings.video.renderer) == Some(sunpetal_runtime::nds::Renderer::Gpu)) as u8, Ordering::Relaxed);
    shared.pipeline.store(settings.emulation.pipeline, Ordering::Relaxed);
    *shared.extras.lock().unwrap() = settings.effects.extras();
    apply_variants(&settings.video.pack_variants);
    shared.originals.store(start_originals, Ordering::Relaxed);
    // the stream must outlive the machine's use of the ring
    let (ring, stream) = if o.mute || scripted {
        (None, None)
    } else {
        match audio::open() {
            Ok((r, s)) => (Some(r), Some(s)),
            Err(e) => {
                eprintln!("no sound: {}", e);
                (None, None)
            }
        }
    };
    // У7.11 / У10.3: PS2 music tracks from the data file's AUDI section replace the DS BGM when enabled
    let ult_audio = match (&ring, ult_caps.audio || sunpetal_runtime::ultaudio::enabled()) {
        (Some(r), true) => cfg.data.as_deref().and_then(|d| audio::UltAudio::open(d, r.clone())),
        _ => None,
    };
    if let Some(u) = &ult_audio {
        u.install();
    }
    // У8.4 / У8.6: PS2 movies from the data file's MOVI section replace DS movies when enabled
    let video_on = ult_caps.video_active(&settings.video.graphics, start_originals, &settings.ultimate) || sunpetal_runtime::ultvideo::enabled();
    let ult_video = if ult_caps.video || sunpetal_runtime::ultvideo::enabled() {
        cfg.data.as_deref().and_then(|d| video::UltVideo::open(d, shared.clone(), ring.clone(), video_on))
    } else {
        None
    };
    if let Some(uv) = &ult_video {
        uv.install();
    }
    *shared.goto.lock().unwrap() = o.goto.clone();
    if error.is_none() {
        emu::spawn(cfg, shared.clone(), ring.clone());
    }
    // the menu's blips from the user's ROM (no ROM file: silent)
    let menu_sound = ring.clone().zip(Some(&rom).filter(|r| !r.as_os_str().is_empty()).and_then(|r| uisound::load(r)));
    let mut app = App {
        shared: shared.clone(),
        ring,
        ult_video,
        window: None,
        gfx: None,
        layouts: {
            // the player's layout files go after the built-in ones; a broken file is named and left out
            let mut all = layout::all();
            let (mine, bad) = layout_file::load_dir(&config::dir().join("layouts"));
            for b in bad {
                eprintln!("layout file: {}", b);
            }
            for l in mine {
                if !all.iter().any(|a| a.name == l.name) {
                    all.push(l);
                }
            }
            all
        },
        applied: settings.clone(),
        settings,
        force_full: o.full_menu,
        menu: {
            let mut m = ui::Menu::new();
            m.open = o.menu;
            m
        },
        keymap: HashMap::new(),
        mouse: (0.0, 0.0),
        pen_down: false,
        alt: false,
        touch: None,
        dial_scene: false,
        dial: None,
        skip_fade: 0.0,
        pad_touches: HashMap::new(),
        touch_held: Vec::new(),
        stopped_msg: error,
        kb: 0,
        pad: 0,
        pads: if scripted { None } else { gilrs::Gilrs::new().map_err(|e| eprintln!("no pads: {}", e)).ok() },
        gc_pads: if scripted || cfg!(not(any(target_os = "macos", target_os = "ios"))) { None } else { Some(gcpad::GcPads::default()) },
        pad_log: std::env::var_os("SUNPETAL_PAD_LOG").is_some_and(|v| v != "0"),
        rstick: (0.0, 0.0),
        stylus: pad::Stylus::default(),
        pad_pen: false,
        stick_axes: [0.0; 2],
        stick_dir: None,
        dpad_dir: None,
        nav: pad::Repeat::default(),
        last_poll: std::time::Instant::now(),
        win_size: (512, 768),
        shape_last: 0.0,
        counter_seen: false,
        hint_seen: false,
        puzzle_hold: 0,
        puzzle_side: false,
        device_seen: false,
        coll_seen: false,
        coll_card: std::cell::Cell::new(false),
        pending_capture: std::cell::Cell::new(None),
        toast: None,
        keys_before: std::cell::Cell::new(0),
        swallow_b: std::cell::Cell::new(false),
        edo_seen: false,
        edo_off: 0,
        prompt_off: u32::MAX,
        portrait_left: true,
        paper: false,
        bar_ask: (None, 0),
        scroll: 0.0,
        prompt: None,
        title_menu: false,
        // `--goto` plays past the logos and the title by itself: the title is behind, START is the app's (K-246:
        // with --goto C02_01 START went to the game for good, the short menu never opened)
        title_seen: o.goto.is_some(),
        title_left: false,
        on_title: false,
        wide_now: 0,
        bar_color: None,
        want: (false, 0),
        auto_lower: false,
        leaving: (0, 0),
        hold: None,
        tap: (0, 0),
        restart: false,
        scripted,
        console: console::Console::default(),
    };
    app.menu.sound = menu_sound;
    (app, shared, stream)
}

/// The command line of the restarted program: the same, except that what the settings now hold wins over the
/// options that override them (the texture pack the menu may have changed, the width, the resolution, the language).
fn restart_args(mut args: Vec<std::ffi::OsString>, pack: &str) -> Vec<std::ffi::OsString> {
    let mut out = Vec::new();
    while !args.is_empty() {
        let a = args.remove(0);
        if matches!(a.to_str(), Some("--texture-pack" | "--wide" | "--res" | "--lang" | "--renderer")) {
            if !args.is_empty() {
                args.remove(0);
            }
            continue;
        }
        out.push(a);
    }
    if !pack.is_empty() {
        out.push("--texture-pack".into());
        out.push(pack.into());
    }
    out
}

#[cfg(test)]
mod save_command_tests {
    use super::{save_command, Options};
    use std::fs;
    use std::path::PathBuf;

    fn options() -> Options {
        Options {
            rom: PathBuf::new(),
            out: None,
            save: None,
            mute: false,
            res: None,
            menu: false,
            full_menu: false,
            dump: None,
            pack: None,
            data: None,
            lang: None,
            wide: None,
            renderer: None,
            pipeline: false,
            goto: None,
            error: None,
        }
    }

    #[test]
    fn the_save_goes_out_and_comes_back_with_no_window() {
        let dir = std::env::temp_dir().join(format!("sunpetal-savecmd-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // the save beside the ROM, named by it
        let rom = dir.join("game.nds");
        let mut bytes = vec![0xFF; 65536];
        bytes[..5].copy_from_slice(&[9, 8, 7, 6, 5]);
        fs::write(dir.join("game.sav"), &bytes).unwrap();
        let o = options();
        let copy = dir.join("copy.sav");
        assert_eq!(save_command(Some(&copy), None, &o, Some(&rom)), 0);
        assert_eq!(fs::read(&copy).unwrap(), bytes);
        // another save comes in, the first is kept
        let mut other = bytes.clone();
        other[0] = 1;
        fs::write(dir.join("other.sav"), &other).unwrap();
        assert_eq!(save_command(None, Some(&dir.join("other.sav")), &o, Some(&rom)), 0);
        assert_eq!(fs::read(dir.join("game.sav")).unwrap(), other);
        let kept: Vec<_> = fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("game.sav.bak-")).collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(fs::read(kept[0].path()).unwrap(), bytes);
        // a wrong file, a missing save and a missing game are refused (the save stays)
        fs::write(dir.join("bad.sav"), [1u8; 100]).unwrap();
        assert_eq!(save_command(None, Some(&dir.join("bad.sav")), &o, Some(&rom)), 1);
        assert_eq!(fs::read(dir.join("game.sav")).unwrap(), other);
        assert_eq!(save_command(Some(&copy), None, &o, Some(&dir.join("none.nds"))), 1);
        assert_eq!(save_command(Some(&copy), None, &o, None), 2);
        // --save names the file and --out the folder
        let o = Options { save: Some(dir.join("named.sav")), ..options() };
        assert_eq!(save_command(None, Some(&copy), &o, Some(&rom)), 0);
        assert_eq!(fs::read(dir.join("named.sav")).unwrap(), bytes);
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod restart_tests {
    use super::restart_args;
    use std::ffi::OsString;

    fn os(v: &[&str]) -> Vec<OsString> {
        v.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_restart_keeps_the_line_but_the_settings_win_over_the_overrides() {
        let line = os(&["rom.nds", "--out", "dir", "--texture-pack", "old.data", "--wide", "on", "--mute", "--lang", "ru"]);
        assert_eq!(restart_args(line.clone(), "new.data"), os(&["rom.nds", "--out", "dir", "--mute", "--texture-pack", "new.data"]));
        assert_eq!(restart_args(line, ""), os(&["rom.nds", "--out", "dir", "--mute"]));
    }
}

/// The save file of a run, as the machine names it: `--save`, else `<out>/<name of the ROM or data file>.sav`
/// (the folder `--out`, else the one beside the ROM, or beside the data file when there is no ROM).
fn save_file_of(o: &Options, source: &std::path::Path) -> PathBuf {
    let out = o.out.clone().or_else(|| source.parent().map(|p| p.to_path_buf())).unwrap_or_default();
    sunpetal_runtime::savefile::default_path(o.save.as_deref(), &out, source)
}

/// `--export-save` / `--import-save`: the save file copied out, or a copy put in (the old one kept beside it
/// as `.bak-STAMP`). With no window and no machine: the game must not be running, which would write its own
/// memory over an import. The exit code of the program.
fn save_command(export: Option<&std::path::Path>, import: Option<&std::path::Path>, o: &Options, source: Option<&std::path::Path>) -> i32 {
    let Some(source) = source else {
        eprintln!("no game to name the save by: give the ROM (sunpetal-app ROM.nds --export-save FILE) or --save FILE");
        return 2;
    };
    let path = save_file_of(o, source);
    if let Some(to) = export {
        let said = std::fs::read(&path).map_err(|e| format!("no save to export at {}: {}", path.display(), e)).and_then(|bytes| sunpetal_runtime::savefile::export(&bytes, to));
        match said {
            Ok(s) => println!("{}", s),
            Err(e) => {
                eprintln!("{}", e);
                return 1;
            }
        }
    }
    if let Some(from) = import {
        if let Some(pid) = sunpetal_runtime::savefile::running(&path) {
            eprintln!(
                "a game (process {}) is running on {}: close it first, or it writes its own memory over the import (a lock left by a crash: delete {})",
                pid,
                path.display(),
                sunpetal_runtime::savefile::lock_path(&path).display()
            );
            return 1;
        }
        match sunpetal_runtime::savefile::import(from, &path) {
            Ok(s) => println!("{}", s),
            Err(e) => {
                eprintln!("{}", e);
                return 1;
            }
        }
    }
    0
}

/// The command-line program.
pub fn desktop_main() {
    let mut args = std::env::args().skip(1);
    let mut rom: Option<PathBuf> = None;
    let mut o = Options {
        rom: PathBuf::new(),
        out: None,
        save: None,
        mute: false,
        res: None,
        menu: false,
        full_menu: false,
        dump: None,
        pack: None,
        data: None,
        lang: None,
        wide: None,
        renderer: None,
        pipeline: false,
        goto: None,
        error: None,
    };
    // the save file out to a copy, or a copy in (`--export-save FILE`, `--import-save FILE`): done with no window
    let (mut export_save, mut import_save): (Option<PathBuf>, Option<PathBuf>) = (None, None);
    // `--script FILE|-`: no window, the commands drive the app and take its pictures (script.rs)
    let mut script: Option<String> = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--export-save" => export_save = args.next().map(PathBuf::from),
            "--import-save" => import_save = args.next().map(PathBuf::from),
            "--script" => script = args.next(),
            "--goto" => o.goto = args.next(),
            "--out" => o.out = args.next().map(PathBuf::from),
            "--save" => o.save = args.next().map(PathBuf::from),
            "--res" => o.res = args.next().and_then(|v| v.parse().ok()),
            "--mute" => o.mute = true,
            // the speed figures and the skip's marks on the terminal each two seconds (as SUNPETAL_STATS=1)
            "--stats" => std::env::set_var("SUNPETAL_STATS", "1"),
            "--menu" => o.menu = true,
            "--full-menu" => o.full_menu = true,
            "--dump-ui-strings" => {
                print!("{}", uitext::dump());
                std::process::exit(0);
            }
            "--dump-textures" => o.dump = args.next().map(PathBuf::from),
            "--texture-pack" => o.pack = args.next().map(PathBuf::from),
            "--data" => o.data = args.next().map(PathBuf::from),
            "--lang" => o.lang = args.next(),
            "--wide" => o.wide = args.next().map(|v| !matches!(v.as_str(), "off" | "0" | "no")),
            "--pipeline" => o.pipeline = true,
            "--renderer" => match args.next() {
                Some(v) if config::parse_renderer(&v).is_some() => o.renderer = Some(v),
                v => {
                    eprintln!("unknown renderer {} (software or gpu)", v.unwrap_or_default());
                    std::process::exit(2);
                }
            },
            _ if rom.is_none() => rom = Some(PathBuf::from(a)),
            _ => {
                eprintln!("unknown argument {}", a);
                std::process::exit(2);
            }
        }
    }
    // no ROM named: the one in the settings, then one found in the usual folders
    let dirs = locate::search_dirs();
    let rom = rom.or_else(|| Some(PathBuf::from(config::load().game.rom)).filter(|p| !p.as_os_str().is_empty())).or_else(|| locate::find_rom(&dirs));
    if export_save.is_some() || import_save.is_some() {
        let named_data = o.pack.clone().or_else(|| Some(PathBuf::from(config::load().video.texture_pack)).filter(|p| !p.as_os_str().is_empty()));
        let data = named_data.or_else(|| locate::find_data(&dirs)).filter(|p| sunpetal_data::dsrom::has_rom(p));
        std::process::exit(save_command(export_save.as_deref(), import_save.as_deref(), &o, rom.as_deref().or(data.as_deref())));
    }
    let rom = match rom {
        Some(rom) => {
            let checked = if !rom.is_file() { Some(format!("{}: not a file (the ROM's path: sunpetal-app ROM.nds)", rom.display())) } else { locate::check_rom(&rom).err() };
            match checked {
                // scripts and CI read the exit code; a window shows the reason instead
                Some(e) if script.is_some() => {
                    eprintln!("{}", e);
                    std::process::exit(2);
                }
                Some(e) => {
                    o.error = Some(e);
                    rom
                }
                None => rom,
            }
        }
        // no ROM file: the image kept in the data file (the one named, the settings', or one found)
        None => {
            let named = o.pack.clone().or_else(|| Some(PathBuf::from(config::load().video.texture_pack)).filter(|p| !p.as_os_str().is_empty()));
            match named.or_else(|| locate::find_data(&dirs)).filter(|p| sunpetal_data::dsrom::has_rom(p)) {
                Some(data) => {
                    o.pack = Some(data);
                    PathBuf::new()
                }
                None => {
                    // desktop: ask the player for the game (a ROM or a data file) and remember it
                    #[cfg(not(any(target_os = "android", target_os = "ios")))]
                    if let Some((picked, path)) = pick_game() {
                        let mut s = config::load();
                        match picked {
                            locate::Picked::Rom => s.game.rom = path.display().to_string(),
                            locate::Picked::Data => {
                                s.video.texture_pack = path.display().to_string();
                                // a translation in the file that is the system's language is the game's, unless one is set
                                if s.game.language.is_empty() {
                                    if let Some(l) = sys_locale::get_locale().and_then(|loc| locate::language_for(&path, &loc)) {
                                        s.game.language = l;
                                    }
                                }
                            }
                        }
                        config::save(&s);
                        match picked {
                            locate::Picked::Rom => {
                                o.rom = path;
                                run(o, EventLoop::new().expect("an event loop"));
                            }
                            locate::Picked::Data => {
                                o.pack = Some(path);
                                o.rom = PathBuf::new();
                                run(o, EventLoop::new().expect("an event loop"));
                            }
                        }
                        return;
                    }
                    eprintln!("usage: sunpetal-app [ROM.nds] [--out DIR] [--save FILE] [--export-save FILE] [--import-save FILE] [--mute] [--res N] [--menu] [--texture-pack FILE] [--data FILE] [--lang ru|none] [--renderer software|gpu] [--pipeline]");
                    eprintln!("{}", locate::no_game(&dirs));
                    std::process::exit(2);
                }
            }
        }
    };
    o.rom = rom;
    if let Some(from) = script {
        std::process::exit(run_script(o, &from));
    }
    run(o, EventLoop::new().expect("an event loop"));
}

/// `--script`: the save is a copy (the player's own, or `--save`'s), so the game the player may have open keeps its
/// file; the settings are read but not written.
fn run_script(mut o: Options, from: &str) -> i32 {
    let source = if o.rom.as_os_str().is_empty() { o.pack.clone().unwrap_or_default() } else { o.rom.clone() };
    let save = save_file_of(&o, &source);
    let copy = std::env::temp_dir().join(format!("sunpetal-script-{}.sav", std::process::id()));
    if save.is_file() {
        if let Err(e) = std::fs::copy(&save, &copy) {
            eprintln!("the save {}: {}", save.display(), e);
            return 1;
        }
    }
    o.save = Some(copy.clone());
    o.mute = true;
    let code = if from == "-" {
        script::run(o, std::io::stdin().lock())
    } else {
        match std::fs::File::open(from) {
            Ok(f) => script::run(o, std::io::BufReader::new(f)),
            Err(e) => {
                eprintln!("{}: {}", from, e);
                1
            }
        }
    };
    let _ = std::fs::remove_file(&copy);
    code
}

/// No game to play: the file dialog asks for a ROM or a data file until a good one is picked (the
/// message says why a bad one is not) or the player cancels. The one picked is checked as the
/// start checks it.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn pick_game() -> Option<(locate::Picked, PathBuf)> {
    loop {
        let path = rfd::FileDialog::new().set_title("Sunpetal: pick the game's ROM (.nds) or sunpetal.data").pick_file()?;
        match locate::classify(&path) {
            Ok(p) => return Some((p, path)),
            Err(e) => {
                rfd::MessageDialog::new().set_title("Sunpetal").set_description(e).set_level(rfd::MessageLevel::Error).show();
            }
        }
    }
}

/// The Android entry point: the ROM is `rom.nds` in the app's folder on shared storage
/// (`Android/data/org.sunpetal.app/files`, where `adb push` and file managers reach), the saves
/// beside it; the settings are in the app's private folder.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    android::redirect_stderr();
    // the screen stays on while the game runs: a scene to watch needs no touch, and the system's timeout
    // (30 s on the phone) would lock the phone under it
    app.set_window_flags(winit::platform::android::activity::WindowManagerFlags::KEEP_SCREEN_ON, winit::platform::android::activity::WindowManagerFlags::empty());
    let private = app.internal_data_path().unwrap_or_else(|| PathBuf::from("/data/local/tmp"));
    let dir = app.external_data_path().unwrap_or_else(|| private.clone());
    std::env::set_var("SUNPETAL_CONFIG", private.join("config"));
    eprintln!("sunpetal: files folder {}", dir.display());
    let _ = ANDROID_FILES_DIR.set(dir.clone());
    let el = EventLoop::builder().with_android_app(app).build().expect("an event loop");
    // the game in the app's folder: a data file that holds the ROM, else `rom.nds` or another
    // supported ROM (locate::find_game); the reason of a failed start goes to the window
    let dirs = [dir.clone()];
    let (rom, pack, error) = match locate::find_game(&dirs) {
        Ok((rom, pack)) => (rom, pack, None),
        Err(e) => (PathBuf::new(), None, Some(e)),
    };
    // once, the first time a data file starts the game: its translation in the system's language
    // is the game's language (as the desktop's file dialog does); the menu changes it after
    if let Some(data) = &pack {
        let marker = private.join("config").join("language-chosen");
        if !marker.exists() {
            let mut s = config::load();
            if s.game.language.is_empty() {
                if let Some(l) = sys_locale::get_locale().and_then(|loc| locate::language_for(data, &loc)) {
                    s.game.language = l;
                    config::save(&s);
                }
            }
            let _ = std::fs::create_dir_all(marker.parent().unwrap());
            let _ = std::fs::write(&marker, b"");
        }
    }
    run(
        Options {
            rom,
            out: Some(dir),
            save: None,
            mute: false,
            res: None, // the saved resolution (2x at first), not forced: the slider keeps its place across launches
            menu: false,
            full_menu: false,
            goto: None,
            dump: None,
            pack,
            data: None,
            lang: None,
            wide: None,
            renderer: None,
            pipeline: false,
            error,
        },
        el,
    );
}

#[cfg(target_os = "android")]
mod android;

#[cfg(test)]
mod hold_tests {
    use super::*;

    #[test]
    fn the_menu_is_held_until_it_has_been_used_and_the_map_is_back() {
        let mut h = Some(Hold::Waiting(0));
        // the game's menu button on the map: still the map, held
        for _ in 0..100 {
            h = next_hold(h, false, true);
        }
        assert_eq!(h, Some(Hold::Waiting(100)));
        // the menu shows something: seen; a moment of map in between does not let go
        h = next_hold(h, true, false);
        assert_eq!(h, Some(Hold::Seen));
        h = next_hold(h, false, false);
        assert_eq!(h, Some(Hold::Seen));
        // the map for good: let go
        assert_eq!(next_hold(h, false, true), None);
    }

    #[test]
    fn a_menu_never_opened_is_let_go_after_a_while() {
        let mut h = Some(Hold::Waiting(0));
        for _ in 0..HOLD_FRAMES + 1 {
            h = next_hold(h, false, true);
        }
        assert_eq!(h, None);
        assert_eq!(next_hold(None, true, true), None);
    }
}

#[cfg(test)]
mod ult_pictures_tests {
    use super::ult_pictures;

    #[test]
    fn the_pack_beside_the_models_is_added_once() {
        let root = std::env::temp_dir().join(format!("sunpetal-ultpics-{}", std::process::id()));
        let (models, pack) = (root.join("models"), root.join("pack"));
        std::fs::create_dir_all(&models).unwrap();
        // no pack beside: nothing
        assert_eq!(ult_pictures(&models, &[]), None);
        std::fs::create_dir_all(&pack).unwrap();
        assert_eq!(ult_pictures(&models, &[]), Some(pack.clone()));
        // named already (SUNPETAL_EXTRA_PACK): not twice
        assert_eq!(ult_pictures(&models, std::slice::from_ref(&pack)), None);
        // a data file is not a folder of models
        assert_eq!(ult_pictures(&root.join("x.data"), &[]), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(test)]
mod start_tests {
    use super::start_to_game;

    #[test]
    fn start_is_the_games_until_the_title_has_been_and_gone() {
        // the logos, before the title has been seen: START is the game's
        assert!(start_to_game(false, false, false));
        // on the title (the "Press START" box): the game's
        assert!(start_to_game(true, false, false));
        // after the title, in the game: the app's short menu
        assert!(!start_to_game(false, true, false));
        // the title again: the game's
        assert!(start_to_game(true, true, false));
        // the title's menu (the two keys): the game's, even though the title has been seen
        assert!(start_to_game(false, true, true));
    }
}

#[cfg(test)]
mod stopped_tests {
    use super::stopped_notice;
    use crate::config::Lang;

    #[test]
    fn the_stopped_notice_follows_the_language() {
        assert_eq!(stopped_notice(Lang::Ru), ("Игра остановлена", "Esc — закрыть"));
        assert_eq!(stopped_notice(Lang::En), ("The game stopped", "Esc — close"));
    }
}

/// The 2D pack's variant pictures chosen in the settings, for the runtime (its choice is the process's, any thread).
pub(crate) fn apply_variants(v: &std::collections::BTreeMap<String, String>) {
    for (group, variant) in v {
        sunpetal_runtime::nds::set_pack_2d_variant(group, variant);
    }
}

#[cfg(test)]
mod alt_f_tests {
    use super::*;

    #[test]
    fn the_digit_row_with_alt_is_the_f_row() {
        assert_eq!(alt_f_key(KeyCode::Digit7), KeyCode::F7);
        assert_eq!(alt_f_key(KeyCode::Digit0), KeyCode::F10);
        assert_eq!(alt_f_key(KeyCode::Equal), KeyCode::F12);
        assert_eq!(alt_f_key(KeyCode::KeyA), KeyCode::KeyA);
    }
}
