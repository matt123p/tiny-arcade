// Native controllers use the same actions as web/controls.js.
use crate::{Arcade, Key, KeyCode};
use gilrs::{Axis, Button, Gilrs};
use glam::{Vec2, vec2};
use winit::keyboard::{NamedKey, NativeKey};

pub(crate) const STICK_DEAD_ZONE: f32 = 0.10;

// Solitaire uses logical keys so its commands follow the keyboard layout.
fn logical_key(code: KeyCode) -> Key {
    match code {
        KeyCode::Space => Key::Named(NamedKey::Space),
        KeyCode::Enter => Key::Named(NamedKey::Enter),
        KeyCode::Escape => Key::Named(NamedKey::Escape),
        KeyCode::KeyZ => Key::Character("z".into()),
        KeyCode::KeyL => Key::Character("l".into()),
        _ => Key::Unidentified(NativeKey::Unidentified),
    }
}

#[derive(Default, PartialEq, Debug)]
struct Input {
    keys: Vec<KeyCode>,
    motion: Vec2,
    click: bool,
    flag: bool,
    firing: bool,
    pointer: Option<Vec2>,
}

fn key_changes(old: &Input, next: &Input) -> impl Iterator<Item = (KeyCode, bool)> {
    // Release old actions before a new press can change the active screen.
    let released = old.keys.iter().filter(|k| !next.keys.contains(k));
    let pressed = next.keys.iter().filter(|k| !old.keys.contains(k));
    released
        .map(|&k| (k, false))
        .chain(pressed.map(|&k| (k, true)))
}

fn bindings(mode: &str, stick: Vec2, pressed: impl Fn(Button) -> bool) -> Input {
    use Button::*;
    use KeyCode::*;
    let mut input = Input::default();
    if mode != "siege" && stick.length() > STICK_DEAD_ZONE {
        if mode == "cards" {
            input.motion = stick;
        } else {
            let threshold = if matches!(
                mode,
                "launcher"
                    | "golf-menu"
                    | "about"
                    | "scores"
                    | "flux"
                    | "bloom"
                    | "reef"
                    | "coil"
                    | "crossing"
                    | "paused"
                    | "board-paused"
            ) {
                1.
            } else {
                0.45
            };
            if stick.x.abs() >= stick.y.abs() * threshold {
                input
                    .keys
                    .push(if stick.x < 0. { ArrowLeft } else { ArrowRight });
            }
            if stick.y.abs() > stick.x.abs() * threshold {
                input
                    .keys
                    .push(if stick.y < 0. { ArrowUp } else { ArrowDown });
            }
        }
    }
    let (main, secondary) = match mode {
        "launcher" => (Enter, Some(ContextMenu)),
        "about" => (ArrowRight, Some(Tab)),
        "resume" | "race" | "paused" | "board-paused" | "scores" => (Enter, None),
        "cards" => (Space, Some(Space)),
        "volt" => (Space, Some(KeyZ)),
        "golf" => (Space, Some(KeyX)),
        "bloom" => (Space, Some(KeyX)),
        "reef" => (Space, Some(KeyF)),
        _ => (Space, None),
    };
    if mode == "bloom" && pressed(LeftTrigger) {
        input.keys.push(KeyD);
    }
    if mode == "pinball" {
        if pressed(LeftTrigger) || pressed(LeftTrigger2) || pressed(West) {
            input.keys.push(ShiftLeft);
        }
        if pressed(RightTrigger) || pressed(RightTrigger2) || pressed(North) {
            input.keys.push(ShiftRight);
        }
    }
    if pressed(South) || (mode != "pinball" && (pressed(RightTrigger) || pressed(RightTrigger2))) {
        if mode == "cards" {
            input.click = true;
        } else if !input.keys.contains(&main) {
            input.keys.push(main);
        }
    }
    if let Some(key) = secondary
        && (pressed(West) || (mode != "bloom" && pressed(LeftTrigger)) || pressed(LeftTrigger2))
        && !input.keys.contains(&key)
    {
        input.keys.push(key);
    }
    if pressed(North) {
        match mode {
            "about" => input.keys.push(KeyP),
            "golf" => input.keys.push(KeyY),
            "volt" | "siege" | "siege-steer" => input.keys.push(KeyC),
            "bloom" | "cards" => input.keys.push(KeyZ),
            _ => {}
        }
    }
    if pressed(Button::Select)
        && matches!(
            mode,
            "shooter"
                | "climb"
                | "crossing"
                | "prism"
                | "pinball"
                | "tables"
                | "volt"
                | "siege"
                | "siege-steer"
                | "flight"
                | "bloom"
                | "flux"
                | "marble"
                | "coil"
                | "cards"
        )
    {
        input.keys.push(KeyL);
    }
    if pressed(East) || pressed(Start) {
        let key = if !pressed(East) && matches!(mode, "paused" | "board-paused") {
            KeyP
        } else if !pressed(East) && mode == "launcher" {
            Enter
        } else {
            Escape
        };
        if !input.keys.contains(&key) {
            input.keys.push(key);
        }
    }
    input
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
fn hand_bindings(mode: &str, h: crate::vr::Hands, stick_mode: &mut bool, old: &Input) -> Input {
    use Button::*;
    let pointable = (h.over_control && !matches!(mode, "golf" | "siege" | "siege-steer"))
        || mode == "golf-menu"
        || matches!(
            mode,
            "launcher"
                | "tables"
                | "garage"
                | "race"
                | "resume"
                | "about"
                | "paused"
                | "board-paused"
                | "scores"
                | "cards"
                | "bloom"
                | "reef"
        );
    // Let the stick navigate without the resting hand stealing selection.
    if h.stick.length() > STICK_DEAD_ZONE {
        *stick_mode = true;
    } else if h.pointer.is_none() || h.trigger {
        *stick_mode = false;
    }
    // Capture the trigger until release. Sweeping a firing hand over
    // Home must never exit a game, nor should clicking Start fire a shot.
    let firing = h.trigger && (old.firing || (!pointable && !old.click));
    let pointer = h
        .pointer
        .filter(|_| pointable && (!*stick_mode || h.over_control) && !firing);
    let flag = mode == "reef" && pointer.is_some() && !h.over_control && h.secondary;
    let mut input = bindings(mode, h.stick, |button| match button {
        South => h.primary || (firing && mode != "pinball"),
        RightTrigger => mode == "pinball" && firing,
        West => h.secondary && !(mode == "reef" && pointer.is_some()),
        North => h.extra,
        East => h.back,
        Button::Select => h.scores,
        _ => false,
    });
    if mode == "siege" {
        tracks(&mut input, h.stick, h.right_stick);
    }
    input.pointer = pointer;
    input.flag = flag;
    input.firing = firing;
    // A drag can cross the board edge. Keep the last valid position until
    // release rather than clicking again when the ray comes back.
    if h.trigger && (pointer.is_some() || old.click) {
        input.click = true;
    }
    if mode == "demo" && h.active() {
        input.keys = vec![KeyCode::Enter];
    }
    input
}

fn gamepad_bindings(
    mode: &str,
    left: Vec2,
    right: Vec2,
    cursor: bool,
    pressed: impl Fn(Button) -> bool,
) -> Input {
    if mode == "launcher"
        && left.length() <= STICK_DEAD_ZONE
        && (cursor || right.length() > STICK_DEAD_ZONE)
    {
        let select = |b| {
            matches!(
                b,
                Button::South | Button::RightTrigger | Button::RightTrigger2
            )
        };
        let mut input = bindings(mode, left, |b| !select(b) && pressed(b));
        input.click = pressed(Button::South)
            || pressed(Button::RightTrigger)
            || pressed(Button::RightTrigger2);
        if right.length() > STICK_DEAD_ZONE {
            input.motion = right;
        }
        return input;
    }
    let mut input = bindings(mode, left, pressed);
    if mode == "siege" {
        tracks(&mut input, left, right);
    }
    input
}
fn tracks(input: &mut Input, left: Vec2, right: Vec2) {
    use KeyCode::*;
    for (axis, up, down) in [(left.y, KeyW, KeyS), (right.y, KeyI, KeyK)] {
        if axis.abs() > STICK_DEAD_ZONE {
            input.keys.push(if axis < 0. { up } else { down });
        }
    }
}

pub struct Controller {
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    stick_mode: bool,
    devices: Option<Gilrs>,
    mode: &'static str,
    held: Input,
    wait_for_release: bool,
    pub connected: bool,
    pub cursor: bool,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            stick_mode: false,
            devices: Gilrs::new().ok(),
            mode: "",
            held: Input::default(),
            wait_for_release: false,
            connected: false,
            cursor: false,
        }
    }

    fn rally_devices(&self) -> crate::racing::Devices {
        use Button::*;
        let mut result = crate::racing::Devices::default();
        let Some(devices) = &self.devices else {
            return result;
        };
        for (slot, (id, pad)) in result.pads.iter_mut().zip(devices.gamepads()) {
            let mut buttons = 0;
            for (i, b) in [
                South,
                East,
                West,
                North,
                LeftTrigger,
                RightTrigger,
                LeftTrigger2,
                RightTrigger2,
                Button::Select,
                Start,
                LeftThumb,
                RightThumb,
                DPadUp,
                DPadDown,
                DPadLeft,
                DPadRight,
            ]
            .into_iter()
            .enumerate()
            {
                if pad.is_pressed(b) {
                    buttons |= 1 << i;
                }
            }
            if buttons == 0
                && pad.button_code(South).is_none()
                && pad.state().buttons().any(|(_, b)| b.is_pressed())
            {
                buttons = 1;
            }
            let x = pad.value(Axis::LeftStickX);
            let y = pad.value(Axis::LeftStickY);
            *slot = Some(crate::racing::Pad {
                id: id.into(),
                stick: vec2(x, -y),
                buttons,
            });
        }
        result
    }

    fn read(&mut self, mode: &'static str, focus: bool, hands: Input, hands_active: bool) -> Input {
        if !focus || (mode != self.mode && !self.mode.is_empty()) {
            self.wait_for_release = true;
            self.cursor = false;
        }
        self.mode = mode;
        if hands_active && self.wait_for_release {
            return Input::default();
        }
        let Some(devices) = &mut self.devices else {
            self.wait_for_release = !focus;
            return if focus { hands } else { Input::default() };
        };
        while devices.next_event().is_some() {}
        devices.inc();
        if matches!(mode, "garage" | "driving" | "resume") {
            self.connected = devices.gamepads().next().is_some();
            self.wait_for_release = !focus;
            return if focus { hands } else { Input::default() };
        }
        self.connected = false;
        for (_, pad) in devices.gamepads() {
            self.connected = true;
            let pressed = |b| pad.is_pressed(b);
            let mut stick = vec2(pad.value(Axis::LeftStickX), -pad.value(Axis::LeftStickY));
            use Button::*;
            if pressed(DPadLeft) || pressed(DPadRight) {
                stick.x = if pressed(DPadRight) { 1. } else { -1. };
            }
            if pressed(DPadUp) || pressed(DPadDown) {
                stick.y = if pressed(DPadDown) { 1. } else { -1. };
            }
            let right = if matches!(mode, "launcher" | "siege") {
                vec2(pad.value(Axis::RightStickX), -pad.value(Axis::RightStickY))
            } else {
                Vec2::ZERO
            };
            if right.length() <= STICK_DEAD_ZONE
                && stick.length() <= STICK_DEAD_ZONE
                && !pad.state().buttons().any(|(_, b)| b.is_pressed())
            {
                continue;
            }
            if self.wait_for_release {
                return Input::default();
            }
            if mode == "demo" {
                return Input {
                    keys: vec![KeyCode::Enter],
                    ..Input::default()
                };
            }
            // Unmapped joystick triggers may only have a raw button code.
            if mode == "launcher" && stick.length() > STICK_DEAD_ZONE {
                self.cursor = false;
            }
            return gamepad_bindings(mode, stick, right, self.cursor, |b| {
                pressed(b)
                    || (b == South
                        && mode != "pinball"
                        && pad.button_code(South).is_none()
                        && pad.state().buttons().any(|(_, b)| b.is_pressed()))
            });
        }
        self.wait_for_release = !focus;
        if !self.connected {
            self.cursor = false;
        }
        if focus { hands } else { Input::default() }
    }
}

impl Arcade {
    pub fn poll_controller(&mut self, dt: f32) {
        let mode = self.layout();
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        if mode == "golf"
            && self.focus
            && self.transition.is_none()
            && let Some(vr) = &self.vr
        {
            self.golf.teleport(vr.hands.teleport, vr.hands.destination);
        }
        #[cfg(any(target_os = "windows", target_os = "linux"))]
        let (hands, active) = self.vr.as_ref().map_or_else(Default::default, |vr| {
            let h = vr.hands;
            (
                hand_bindings(
                    mode,
                    h,
                    &mut self.controller.stick_mode,
                    &self.controller.held,
                ),
                h.active() || (mode == "siege" && h.right_stick.y.abs() > STICK_DEAD_ZONE),
            )
        });
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        let (hands, active) = (Input::default(), false);
        let same_mode = self.controller.mode == mode;
        let next = self.controller.read(mode, self.focus, hands, active);
        if matches!(mode, "garage" | "driving" | "resume")
            && self.focus
            && self.transition.is_none()
            && self.rally.devices(self.controller.rally_devices())
        {
            self.switch(crate::Screen::Launcher);
        }
        if matches!(mode, "launcher" | "demo") && !next.keys.is_empty() && self.wake_launcher() {
            self.controller.wait_for_release = true;
            return;
        }
        let old = std::mem::take(&mut self.controller.held);
        if mode == "launcher"
            && (next.motion != Vec2::ZERO
                || next.click
                || next.pointer.is_some_and(|p| p.distance(self.mouse) > 3.))
        {
            self.wake_launcher();
        }
        if let Some(p) = next.pointer {
            self.controller.cursor = false;
            self.pointer(p);
        } else if next.motion != Vec2::ZERO || (mode == "cards" && next.click) {
            if !self.controller.cursor
                && (!self.mouse.cmpge(Vec2::ZERO).all()
                    || !self.mouse.cmple(vec2(1200., 800.)).all())
            {
                self.pointer(vec2(600., 400.));
            }
            self.controller.cursor = true;
            let p = (self.mouse + next.motion * 780. * dt.min(0.05))
                .clamp(Vec2::ZERO, vec2(1200., 800.));
            self.pointer(p);
            self.window.request_redraw();
        }
        if old.pointer.is_some()
            && next.pointer.is_none()
            && (mode == "launcher" || (!next.click && !old.click))
            && next.motion == Vec2::ZERO
            && !self.controller.cursor
        {
            // Clear the old hover when the controller leaves a floating surface.
            self.pointer(vec2(1500., -500.));
        }
        if next.flag && !old.flag && !next.click {
            self.mouse(true, true);
        }
        if next.click != old.click && (next.click || same_mode) {
            self.mouse(next.click, false);
            if self.layout() != mode {
                self.controller.held = next;
                return;
            }
        }
        for (code, down) in key_changes(&old, &next) {
            self.key(code, logical_key(code), down);
            if self.layout() != mode {
                break;
            }
        }
        self.controller.held = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Button::*;
    use KeyCode::*;

    #[test]
    fn gamepad_actions_press_once_and_release_on_neutral() {
        let idle = Input::default();
        for (mode, button, key) in [
            ("launcher", South, Enter),
            ("cards", West, Space),
            ("bloom", West, KeyX),
            ("bloom", LeftTrigger, KeyD),
            ("marble", South, Space),
            ("shooter", RightTrigger2, Space),
            ("climb", South, Space),
            ("crossing", South, Space),
            ("volt", LeftTrigger2, KeyZ),
            ("prism", South, Space),
            ("flight", RightTrigger2, Space), // Comet Quarry and Ember Ferry
            ("coil", South, Space),
            ("reef", West, KeyF),
            ("golf", LeftTrigger2, KeyX),
            ("race", South, Enter),
            ("siege", RightTrigger2, Space),
            ("siege-steer", RightTrigger2, Space),
        ] {
            let sample = |stick| gamepad_bindings(mode, stick, Vec2::ZERO, false, |b| b == button);
            let held = sample(Vec2::ZERO);
            assert!(key_changes(&idle, &held).eq([(key, true)]), "{mode}");
            assert!(key_changes(&held, &held).next().is_none(), "{mode}");
            assert!(key_changes(&held, &idle).eq([(key, false)]), "{mode}");
            if mode != "cards" {
                let moving = sample(-Vec2::Y);
                let up = if mode == "siege" { KeyW } else { ArrowUp };
                assert!(key_changes(&held, &moving).eq([(up, true)]), "{mode}");
                assert!(key_changes(&moving, &held).eq([(up, false)]), "{mode}");
            }
        }
    }

    #[test]
    fn pinball_gamepad_presses_holds_and_releases_each_control() {
        let mut held = Input::default();
        let mut poll = |buttons: &[Button]| {
            let next = gamepad_bindings("pinball", Vec2::ZERO, Vec2::ZERO, false, |b| {
                buttons.contains(&b)
            });
            let changes = key_changes(&held, &next).collect::<Vec<_>>();
            held = next;
            changes
        };
        assert_eq!(poll(&[South]), [(Space, true)]);
        assert_eq!(poll(&[]), [(Space, false)]);
        for (left, right) in [
            (LeftTrigger2, RightTrigger2),
            (LeftTrigger, RightTrigger),
            (West, North),
        ] {
            assert_eq!(poll(&[left]), [(ShiftLeft, true)]);
            assert!(poll(&[left]).is_empty());
            assert_eq!(poll(&[left, right]), [(ShiftRight, true)]);
            assert_eq!(poll(&[right]), [(ShiftLeft, false)]);
            assert_eq!(poll(&[left]), [(ShiftRight, false), (ShiftLeft, true)]);
            assert_eq!(poll(&[]), [(ShiftLeft, false)]);
            assert!(poll(&[]).is_empty());
        }
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[test]
    fn siege_trigger_fires_while_sticks_pivot() {
        let steering = gamepad_bindings("siege-steer", vec2(-0.9, -0.9), Vec2::Y, false, |b| {
            b == RightTrigger2
        });
        assert_eq!(steering.keys, [ArrowLeft, ArrowUp, Space]);
        for layout in ["siege", "siege-steer"] {
            assert_eq!(bindings(layout, Vec2::ZERO, |b| b == North).keys, [KeyC]);
        }
        let hands = crate::vr::Hands {
            stick: -Vec2::Y,
            right_stick: Vec2::Y,
            trigger: true,
            over_control: true,
            ..Default::default()
        };
        let vr = hand_bindings("siege", hands, &mut false, &Input::default());
        assert_eq!(vr.keys, [Space, KeyW, KeyK]);
        assert!(!vr.click);
        let pad = gamepad_bindings("siege", Vec2::Y, -Vec2::Y, false, |b| b == RightTrigger2);
        assert_eq!(pad.keys, [Space, KeyS, KeyI]);
    }
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[test]
    fn pinball_uses_independent_triggers() {
        let buttons = bindings("pinball", Vec2::ZERO, |b| {
            matches!(b, LeftTrigger2 | RightTrigger2)
        });
        assert_eq!(buttons.keys, [ShiftLeft, ShiftRight]);
        for (trigger, secondary) in [(true, false), (false, true), (true, true)] {
            let h = crate::vr::Hands {
                pointer: Some(vec2(600., 400.)),
                trigger,
                secondary,
                ..Default::default()
            };
            let input = hand_bindings("pinball", h, &mut false, &Input::default());
            assert_eq!(input.keys.contains(&ShiftLeft), secondary);
            assert_eq!(input.keys.contains(&ShiftRight), trigger);
            assert!(!input.click && !input.keys.contains(&Space));
        }
    }
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[test]
    fn hands_switch_between_pointing_and_game_actions() {
        use crate::vr::Hands;
        let mut stick_mode = false;
        let h = Hands {
            trigger: true,
            pointer: Some(vec2(400., 300.)),
            ..Default::default()
        };
        let idle = Input::default();
        for mode in ["launcher", "cards", "reef", "paused", "about", "scores"] {
            let input = hand_bindings(mode, h, &mut stick_mode, &idle);
            assert_eq!(input.pointer, h.pointer);
            assert!(input.click && input.keys.is_empty());
        }
        for mode in ["volt", "shooter", "climb", "coil", "flight", "prism"] {
            let input = hand_bindings(mode, h, &mut stick_mode, &idle);
            assert_eq!(input.keys, [Space]);
            assert!(!input.click && input.pointer.is_none());
        }
        let home = Hands {
            over_control: true,
            pointer: Some(vec2(36., 48.)),
            ..h
        };
        for mode in ["volt", "shooter", "climb", "coil", "flight", "prism"] {
            let pressed = hand_bindings(mode, home, &mut stick_mode, &idle);
            assert!(pressed.click && pressed.keys.is_empty());
            assert!(
                hand_bindings(mode, h, &mut stick_mode, &pressed)
                    .keys
                    .is_empty()
            );
            let firing = hand_bindings(mode, h, &mut stick_mode, &idle);
            let swept = hand_bindings(mode, home, &mut stick_mode, &firing);
            assert!(!swept.click && swept.keys == [Space]);
        }
        let flag = hand_bindings(
            "reef",
            Hands {
                trigger: false,
                secondary: true,
                ..h
            },
            &mut stick_mode,
            &idle,
        );
        assert!(flag.flag && flag.keys.is_empty());
        let drag = hand_bindings("cards", h, &mut stick_mode, &idle);
        let missed = Hands { pointer: None, ..h };
        assert!(hand_bindings("cards", missed, &mut stick_mode, &drag).click);
        assert!(!hand_bindings("cards", missed, &mut stick_mode, &idle).click);
        assert_eq!(
            hand_bindings("demo", h, &mut stick_mode, &idle).keys,
            [Enter]
        );
        let stick = Hands {
            trigger: false,
            stick: Vec2::X,
            ..h
        };
        assert_eq!(
            hand_bindings("launcher", stick, &mut stick_mode, &idle).keys,
            [ArrowRight]
        );
        let hover = Hands {
            trigger: false,
            ..h
        };
        assert_eq!(
            hand_bindings("launcher", hover, &mut stick_mode, &idle).pointer,
            None
        );
        assert_eq!(
            hand_bindings("launcher", h, &mut stick_mode, &idle).pointer,
            h.pointer
        );
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    #[test]
    fn held_trigger_cannot_carry_into_a_new_game() {
        let mut pad = Controller {
            devices: None,
            mode: "launcher",
            stick_mode: false,
            held: Input::default(),
            wait_for_release: false,
            connected: false,
            cursor: false,
        };
        let fire = || bindings("shooter", Vec2::ZERO, |b| b == South);
        assert_eq!(pad.read("shooter", true, fire(), true), Input::default());
        assert_eq!(pad.read("shooter", true, fire(), true), Input::default());
        pad.read("shooter", true, Input::default(), false);
        assert_eq!(pad.read("shooter", true, fire(), true).keys, [Space]);
        assert_eq!(pad.read("shooter", false, fire(), true), Input::default());
    }

    #[test]
    fn launcher_right_stick_moves_and_clicks_without_sending_enter() {
        let aim = gamepad_bindings("launcher", Vec2::ZERO, Vec2::X, false, |_| false);
        assert_eq!(aim.motion, Vec2::X);
        assert!(aim.keys.is_empty());
        for button in [South, RightTrigger2] {
            let press = gamepad_bindings("launcher", Vec2::ZERO, Vec2::ZERO, true, |b| b == button);
            assert!(press.click && press.keys.is_empty());
        }
        let nav = gamepad_bindings("launcher", Vec2::X, Vec2::ZERO, true, |_| false);
        assert_eq!(nav.keys, [ArrowRight]);
    }

    #[test]
    fn controller_actions_follow_the_game_and_pause_menu() {
        let action = |mode, button| bindings(mode, Vec2::ZERO, |b| b == button).keys;
        assert_eq!(action("launcher", South), [Enter]);
        assert_eq!(action("launcher", West), [ContextMenu]);
        assert_eq!(
            logical_key(action("cards", West)[0]),
            Key::Named(NamedKey::Space)
        );
        assert_eq!(
            logical_key(action("cards", Start)[0]),
            Key::Named(NamedKey::Escape)
        );
        assert_eq!(action("board-paused", Start), [KeyP]);
        for mode in ["paused", "board-paused"] {
            assert_eq!(action(mode, South), [Enter]);
            assert_eq!(bindings(mode, vec2(0.7, 0.8), |_| false).keys, [ArrowDown]);
        }
        assert_eq!(action("volt", South), [Space]);
        assert_eq!(action("volt", West), [KeyZ]);
        assert_eq!(action("volt", North), [KeyC]);
        assert_eq!(action("about", North), [KeyP]);
        assert_eq!(action("volt", Start), [Escape]);
        assert_eq!(action("paused", Start), [KeyP]);
        assert_eq!(action("reef", West), [KeyF]);
    }

    #[test]
    fn stick_can_steer_diagonally_navigate_menus_or_drag_cards() {
        let stick = vec2(0.9, -0.7);
        assert_eq!(
            bindings("volt", stick, |_| false).keys,
            [ArrowRight, ArrowUp]
        );
        assert_eq!(bindings("launcher", stick, |_| false).keys, [ArrowRight]);
        assert_eq!(bindings("volt", stick * 0.05, |_| false), Input::default());
        assert_eq!(
            bindings("launcher", Vec2::X * 0.11, |_| false).keys,
            [ArrowRight]
        );
        let cards = bindings("cards", stick, |b| b == South);
        assert!(cards.click && cards.keys.is_empty());
        assert_eq!(cards.motion, stick);
    }
}
