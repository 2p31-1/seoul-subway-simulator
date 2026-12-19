//! The keyboard and the input method as a browser hands them to the page.
//! The window and the replays share it.
use crate::sim::native::Native;
use seoul_play::Held;
use seoul_ui::interface::Event;
use winit::{
    event::Ime,
    keyboard::{KeyCode, ModifiersState},
};

/// The keys a replay can press.
#[rustfmt::skip]
const CODES: &[KeyCode] = {
    use KeyCode::*;
    &[
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM,
        KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9,
        ArrowUp, ArrowDown, ArrowLeft, ArrowRight, PageUp, PageDown, Home, End,
        Minus, Equal, Comma, Period, Slash, BracketLeft, BracketRight, Backslash,
        ShiftLeft, ShiftRight, F3, Space, Escape, Tab, Enter, NumpadEnter, Backspace, Delete,
    ]
};

#[derive(Default)]
pub(super) struct Keyboard {
    pub modifiers: ModifiersState,
    /// The input method holds an unfinished syllable and owns the keys.
    composing: bool,
}
/// The text which was copied last, on one line.
fn clipboard() -> String {
    use crate::audio::apple::{Id, NsString, class, msg, pool, string};
    let Some(kind) = NsString::new("public.utf8-plain-text") else { return String::new() };
    // SAFETY: the shared pasteboard lives as long as the process, and the
    // text it returns as long as the pool.
    let text = pool(|| unsafe {
        let board = msg!(class("NSPasteboard\0"), "generalPasteboard"; Id);
        if board.is_null() { String::new() } else { string(msg!(board, "stringForType:", kind.0 => Id; Id)) }
    });
    text.lines().collect()
}
impl Keyboard {
    pub fn press(&self, game: &mut Native, code: KeyCode, down: bool, repeat: bool, text: Option<&str>) {
        if down && self.composing {
            return;
        }
        let m = self.modifiers;
        let command = m.super_key() || m.control_key() || m.alt_key();
        if down && code == KeyCode::KeyV && m.super_key() && game.session.ui.typing().is_some() {
            game.event(Event::Text(clipboard()));
            return;
        }
        let sheet = game.session.ui.takes_keys();
        let used = game.press(&format!("{code:?}"), down, Held { repeat, shift: m.shift_key(), command, system: m.super_key() });
        let typed = text.filter(|t| down && sheet && !used && !m.super_key() && !m.control_key() && !t.chars().any(char::is_control));
        if let Some(text) = typed {
            game.event(Event::Text(text.into()));
        }
    }
    pub fn compose(&mut self, game: &mut Native, ime: Ime) {
        match ime {
            Ime::Enabled => (),
            // Without a word about the syllable, which must not go on owning
            // the keys of the trip.
            Ime::Disabled => self.composing = false,
            Ime::Preedit(text, _) => {
                self.composing = !text.is_empty();
                game.event(Event::Compose(text));
            }
            Ime::Commit(text) => {
                self.composing = false;
                game.event(Event::Compose(String::new()));
                game.event(Event::Text(text));
            }
        }
    }
    /// For replays: `KeyA`, `Tab shift`, `KeyM super`, `KeyW repeat`.
    pub fn read(&mut self, game: &mut Native, words: &str, down: bool) -> Result<(), String> {
        let mut words = words.split_whitespace();
        let name = words.next().unwrap_or_default();
        let how: Vec<&str> = words.collect();
        let flag = |word, flag| if how.contains(&word) { flag } else { ModifiersState::empty() };
        self.modifiers = flag("shift", ModifiersState::SHIFT)
            | flag("super", ModifiersState::SUPER)
            | flag("control", ModifiersState::CONTROL)
            | flag("alt", ModifiersState::ALT);
        let code = CODES.iter().copied().find(|c| format!("{c:?}") == name).ok_or_else(|| format!("키 없음: {name}"))?;
        let text = match (name.strip_prefix("Key").or(name.strip_prefix("Digit")), name) {
            (Some(one), _) => Some(if self.modifiers.shift_key() { one.into() } else { one.to_lowercase() }),
            (_, "Space") => Some(" ".into()),
            _ => None,
        };
        self.press(game, code, down, how.contains(&"repeat"), text.as_deref());
        self.modifiers = ModifiersState::empty();
        Ok(())
    }
    /// A field is in use now, or no longer.
    pub fn settle(&mut self) {
        self.composing = false;
    }
}

#[cfg(test)]
mod tests {
    /// The call is sound. What was copied is the user's.
    #[test]
    fn the_clipboard_can_be_read() {
        assert!(!super::clipboard().contains('\n'));
    }
}
