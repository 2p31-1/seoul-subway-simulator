use super::{Game, KeyCode, View, hud};
use KeyCode::*;
use glam::Vec3;

impl Game {
    pub(super) fn open_pause(&mut self) {
        self.reset_keys();
        self.drive.paused = true;
        self.drive.pause_menu = Some(0);
    }

    fn camera(&mut self, index: usize) {
        self.reset_keys();
        self.drive.pause_menu = None;
        self.drive.select_camera(&self.routes[self.key], index);
    }

    pub(super) fn pause_action(&mut self, action: usize) {
        match action {
            0 => {
                self.drive.pause_menu = None;
                self.drive.paused = false;
            }
            1 => self.camera(7),
            2 => self.keyboard(Tab, true, false),
            3 => self.drive.hud = !self.drive.hud,
            4 => self.keyboard(KeyG, true, false),
            5 => self.keyboard(F1, true, false),
            6 => self.drive.follow = !self.drive.follow,
            7..hud::PAUSE_COUNT => self.camera(action - 7),
            _ => unreachable!(),
        }
    }

    // Map, selector and help already consumed their keys. Handle cameras
    // before the controller, since several movement keys share a notch.
    pub(super) fn navigate(&mut self, k: KeyCode) -> bool {
        let index = match k {
            Digit2 | Numpad2 => Some(0),
            Digit3 | Numpad3 => Some(1),
            Digit4 | Numpad4 => Some(2),
            Digit5 | Numpad5 | Digit8 | Numpad8 => Some(3),
            Digit6 | Numpad6 => Some(4),
            Digit7 | Numpad7 => Some(5),
            Digit9 | Numpad9 => Some(6),
            Digit0 | Numpad0 => Some(7),
            KeyC | KeyV => Some((self.drive.camera_index() + 1) % 8),
            _ => None,
        };
        if let Some(index) = index {
            self.camera(index);
            return true;
        }
        if let Some(focus) = self.drive.pause_menu {
            match k {
                Escape | KeyP => self.pause_action(0),
                Enter | NumpadEnter | Space => self.pause_action(focus),
                ArrowUp | ArrowLeft => {
                    self.drive.pause_menu = Some((focus + hud::PAUSE_COUNT - 1) % hud::PAUSE_COUNT);
                }
                ArrowDown | ArrowRight => {
                    self.drive.pause_menu = Some((focus + 1) % hud::PAUSE_COUNT)
                }
                Tab | F1 | KeyH | KeyY | Digit1 | Numpad1 | KeyB | Slash => return false,
                _ => (),
            }
            return true;
        }
        if k == Escape {
            self.open_pause();
            return true;
        }
        if self.drive.flight_speed().is_some() && self.flight_key(k) {
            return true;
        }
        // Looking around a frozen train must not queue traction, move the
        // reverser, change the clock or alter the next automatic departure.
        self.drive.paused
            && !matches!(
                k,
                Digit1
                    | Numpad1
                    | KeyB
                    | Slash
                    | KeyP
                    | KeyH
                    | KeyY
                    | KeyM
                    | KeyT
                    | F1
                    | F3
                    | Tab
                    | ArrowLeft
                    | ArrowRight
                    | PageUp
                    | PageDown
                    | KeyR
            )
            && !(self.shift && matches!(k, ArrowUp | ArrowDown))
    }

    fn flight_key(&mut self, k: KeyCode) -> bool {
        match k {
            KeyW | KeyS | KeyA | KeyD | KeyE | KeyQ | Space | ShiftLeft | ShiftRight => {
                self.movement.insert(k);
            }
            Equal | NumpadAdd => self.drive.change_speed(1.),
            Minus | NumpadSubtract => self.drive.change_speed(-1.),
            KeyR => {
                let index = self.drive.camera_index();
                self.drive.view(View::Drone);
                self.camera(index);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn move_camera(&mut self, dt: f32) {
        let held = |key| self.movement.contains(&key);
        let axis = |a: bool, b: bool| (a as i8 - b as i8) as f32;
        let axes = Vec3::new(
            axis(held(KeyD), held(KeyA)),
            axis(
                held(Space) || held(KeyE),
                held(ShiftLeft) || held(ShiftRight) || held(KeyQ),
            ),
            axis(held(KeyW), held(KeyS)),
        );
        self.drive.fly(&self.routes[self.key], axes, dt);
    }
}
