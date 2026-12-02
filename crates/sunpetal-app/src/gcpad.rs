//! Pads macOS and iOS keep to themselves (K-246): gilrs sees a Switch Pro Controller on Bluetooth and its mapping,
//! but gets no events (the system's GameController has the device). Here GameController is polled once a frame and
//! the change since the last frame is given as gilrs buttons and axes, so `pad.rs` and the menus take it as they are.
//! A pad GameController reads is dropped from gilrs by name (`os_name` == `vendorName`), or it would press twice.

use gilrs::{Axis, Button};

/// The buttons in a fixed order: bit `i` of `State::buttons` is `BUTTONS[i]`.
pub const BUTTONS: [Button; 17] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::LeftTrigger2,
    Button::RightTrigger2,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
    Button::Start,
    Button::Select,
    Button::Mode,
    Button::LeftThumb,
    Button::RightThumb,
];

/// The face buttons for GameController's buttonA, B, X, Y. It names them by place on most pads (A bottom, as gilrs's
/// South), but by label on Nintendo's (the Switch Pro's A is the right one, B the bottom one): checked on a live
/// Switch Pro, 2026-11-26 — B (bottom) came as buttonB and advanced the text.
#[cfg(any(target_os = "macos", target_os = "ios", test))]
pub fn faces(category: &str) -> [Button; 4] {
    let nintendo = ["Switch", "Joy-Con", "Nintendo"].iter().any(|n| category.contains(n));
    if nintendo {
        [Button::East, Button::South, Button::North, Button::West]
    } else {
        [Button::South, Button::East, Button::West, Button::North]
    }
}

/// The sticks in the order of `State::axes`; up is positive, as in gilrs.
pub const AXES: [Axis; 4] = [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY];

/// The pads' state at one poll (all GameController pads together).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub buttons: u32,
    pub axes: [f32; 4],
}

/// What changed between two polls, as the gilrs events `poll_pads` takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Press(Button),
    Release(Button),
    Axis(Axis, f32),
    /// The last pad went away.
    Lost,
}

/// The events from `prev` to `next` (`None`: no pad).
pub fn diff(prev: Option<State>, next: Option<State>) -> Vec<Ev> {
    let mut out = Vec::new();
    let Some(n) = next else {
        if prev.is_some() {
            out.push(Ev::Lost);
        }
        return out;
    };
    let p = prev.unwrap_or_default();
    for (i, b) in BUTTONS.iter().enumerate() {
        let (was, is) = (p.buttons >> i & 1 != 0, n.buttons >> i & 1 != 0);
        if is && !was {
            out.push(Ev::Press(*b));
        } else if was && !is {
            out.push(Ev::Release(*b));
        }
    }
    for (i, a) in AXES.iter().enumerate() {
        if (n.axes[i] - p.axes[i]).abs() > 1e-3 {
            out.push(Ev::Axis(*a, n.axes[i]));
        }
    }
    out
}

/// GameController polled each frame.
#[derive(Default)]
pub struct GcPads {
    last: Option<State>,
    /// The `vendorName`s of the pads read here: gilrs events from pads of these names are dropped.
    pub names: Vec<String>,
}

impl GcPads {
    /// The events since the last poll.
    pub fn poll(&mut self) -> Vec<Ev> {
        let (next, names) = read();
        if names != self.names {
            eprintln!("pads by GameController: {:?}", names);
            self.names = names;
        }
        let out = diff(self.last, next);
        self.last = next;
        out
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn read() -> (Option<State>, Vec<String>) {
    use objc2_game_controller::{GCController, GCControllerButtonInput, GCDevice, GCSystemGestureState};
    let mut st: Option<State> = None;
    let mut names = Vec::new();
    // SAFETY: GameController's class methods and getters, called on the main thread (the event loop's).
    unsafe {
        for c in GCController::controllers().iter() {
            let Some(g) = c.extendedGamepad() else { continue };
            let face = faces(&c.productCategory().to_string());
            // + and − are system gesture buttons: by default the system takes a press and the app never sees it
            // (live Switch Pro, 2026-11-26: + did not open the menu)
            g.buttonMenu().setPreferredSystemGestureState(GCSystemGestureState::Disabled);
            if let Some(b) = g.buttonOptions() {
                b.setPreferredSystemGestureState(GCSystemGestureState::Disabled);
            }
            names.push(c.vendorName().map(|s| s.to_string()).unwrap_or_default());
            let on = |b: Option<objc2::rc::Retained<GCControllerButtonInput>>| b.is_some_and(|b| b.isPressed());
            let (dpad, ls, rs) = (g.dpad(), g.leftThumbstick(), g.rightThumbstick());
            let pressed = [
                false,
                false,
                false,
                false,
                on(Some(g.leftShoulder())),
                on(Some(g.rightShoulder())),
                on(Some(g.leftTrigger())),
                on(Some(g.rightTrigger())),
                on(Some(dpad.up())),
                on(Some(dpad.down())),
                on(Some(dpad.left())),
                on(Some(dpad.right())),
                on(Some(g.buttonMenu())),
                on(g.buttonOptions()),
                on(g.buttonHome()),
                on(g.leftThumbstickButton()),
                on(g.rightThumbstickButton()),
            ];
            let axes = [ls.xAxis().value(), ls.yAxis().value(), rs.xAxis().value(), rs.yAxis().value()];
            let s = st.get_or_insert_with(State::default);
            for (i, p) in pressed.iter().enumerate() {
                s.buttons |= (*p as u32) << i;
            }
            for (b, p) in face.iter().zip([g.buttonA(), g.buttonB(), g.buttonX(), g.buttonY()]) {
                let i = BUTTONS.iter().position(|x| x == b).unwrap_or(0);
                s.buttons |= (p.isPressed() as u32) << i;
            }
            // several pads: the stick tilted furthest wins
            for i in 0..4 {
                if axes[i].abs() > s.axes[i].abs() {
                    s.axes[i] = axes[i];
                }
            }
        }
    }
    (st, names)
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
fn read() -> (Option<State>, Vec<String>) {
    (None, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_and_a_release_are_one_event_each() {
        let a = State { buttons: 1 << 1, axes: [0.0; 4] };
        assert_eq!(diff(None, Some(a)), vec![Ev::Press(Button::East)]);
        assert_eq!(diff(Some(a), Some(a)), vec![]);
        assert_eq!(diff(Some(a), Some(State::default())), vec![Ev::Release(Button::East)]);
    }

    #[test]
    fn a_stick_moves_and_a_lost_pad_says_so() {
        let s = State { buttons: 0, axes: [0.0, 0.8, 0.0, 0.0] };
        assert_eq!(diff(Some(State::default()), Some(s)), vec![Ev::Axis(Axis::LeftStickY, 0.8)]);
        assert_eq!(diff(Some(s), None), vec![Ev::Lost]);
        assert_eq!(diff(None, None), vec![]);
    }

    #[test]
    fn nintendo_pads_are_named_by_label_the_rest_by_place() {
        // DS A is the right face button (East) on every pad
        assert_eq!(faces("Switch Pro Controller")[0], Button::East);
        assert_eq!(faces("Nintendo Switch Joy-Con (L/R)")[1], Button::South);
        assert_eq!(faces("DualSense"), [Button::South, Button::East, Button::West, Button::North]);
    }
}
