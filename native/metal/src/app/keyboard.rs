//! The keyboard and the input method as a browser hands them to the page.
//! The window and the replays share it.
use crate::{
    audio::apple::{Id, NsString, class, msg, string},
    sim::native::Native,
};
use seoul_play::Held;
use seoul_ui::{
    edit::{Edit, Go, Reach},
    interface::Event,
};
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
        Minus, Equal, Comma, Period, Slash, Semicolon, Quote, BracketLeft, BracketRight, Backslash,
        ShiftLeft, ShiftRight, F3, Space, Escape, Tab, Enter, NumpadEnter, Backspace, Delete,
    ]
};

/// The letter of a key on the keyboard of the replays.
fn written(name: &str, shift: bool) -> Option<char> {
    const SIGNS: [(&str, [char; 2]); 21] = [
        ("Digit1", ['1', '!']),
        ("Digit2", ['2', '@']),
        ("Digit3", ['3', '#']),
        ("Digit4", ['4', '$']),
        ("Digit5", ['5', '%']),
        ("Digit6", ['6', '^']),
        ("Digit7", ['7', '&']),
        ("Digit8", ['8', '*']),
        ("Digit9", ['9', '(']),
        ("Digit0", ['0', ')']),
        ("Minus", ['-', '_']),
        ("Equal", ['=', '+']),
        ("Comma", [',', '<']),
        ("Period", ['.', '>']),
        ("Slash", ['/', '?']),
        ("Semicolon", [';', ':']),
        ("Quote", ['\'', '"']),
        ("BracketLeft", ['[', '{']),
        ("BracketRight", [']', '}']),
        ("Backslash", ['\\', '|']),
        ("Space", [' ', ' ']),
    ];
    match name.strip_prefix("Key") {
        Some(one) => one.chars().next().map(|c| if shift { c } else { c.to_ascii_lowercase() }),
        None => SIGNS.iter().find(|s| s.0 == name).map(|s| s.1[usize::from(shift)]),
    }
}

#[derive(Default)]
pub(super) struct Keyboard {
    pub modifiers: ModifiersState,
    /// The input method holds an unfinished syllable and owns the keys.
    composing: bool,
}
/// A key which marks text or works on what is marked, with the change which
/// it makes in the field. Copying makes none.
fn marking(code: KeyCode, m: ModifiersState) -> Option<Option<Edit>> {
    let (shift, option, command) = (m.shift_key(), m.alt_key(), m.super_key());
    let reach = match () {
        () if command => Reach::End,
        () if option => Reach::Word,
        () => Reach::Letter,
    };
    let (back, reach, act) = match code {
        KeyCode::KeyA if command => return Some(Some(Edit::All)),
        KeyCode::KeyC if command => return Some(None),
        KeyCode::KeyX if command => return Some(Some(Edit::Cut)),
        KeyCode::ArrowLeft | KeyCode::ArrowRight if shift || option || command => {
            (code == KeyCode::ArrowLeft, reach, if shift { Go::Extend } else { Go::Move })
        }
        KeyCode::Home | KeyCode::End if shift => (code == KeyCode::Home, Reach::End, Go::Extend),
        KeyCode::Backspace if option || command => (true, reach, Go::Erase),
        KeyCode::Delete if option => (false, reach, Go::Erase),
        _ => return None,
    };
    Some(Some(Edit::Go(back, reach, act)))
}
fn copy(text: &str) {
    // SAFETY: the shared pasteboard lives as long as the process.
    crate::audio::apple::pool(|| unsafe { write_to(shared(), text) });
}
/// The text which was copied last, on one line.
fn clipboard() -> String {
    // SAFETY: as above.
    crate::audio::apple::pool(|| unsafe { read_from(shared()) })
}
fn shared() -> Id {
    // SAFETY: a class method without arguments.
    unsafe { msg!(class("NSPasteboard\0"), "generalPasteboard"; Id) }
}
/// # Safety
/// `board` is a pasteboard or null, and a pool is open.
unsafe fn write_to(board: Id, text: &str) {
    if let (false, Some(kind), Some(text)) = (board.is_null(), NsString::new(PLAIN), NsString::new(text)) {
        // SAFETY: the pasteboard copies the text.
        unsafe {
            msg!(board, "clearContents"; isize);
            msg!(board, "setString:forType:", text.0 => Id, kind.0 => Id; bool);
        }
    }
}
/// # Safety
/// As for `write_to`.
unsafe fn read_from(board: Id) -> String {
    let (false, Some(kind)) = (board.is_null(), NsString::new(PLAIN)) else { return String::new() };
    // SAFETY: the text which is returned lives as long as the pool.
    let text = unsafe { string(msg!(board, "stringForType:", kind.0 => Id; Id)) };
    text.lines().collect()
}
const PLAIN: &str = "public.utf8-plain-text";
impl Keyboard {
    pub fn press(&self, game: &mut Native, code: KeyCode, down: bool, repeat: bool, text: Option<&str>) {
        if down && self.composing {
            return;
        }
        let m = self.modifiers;
        let command = m.super_key() || m.alt_key();
        if down && code == KeyCode::KeyV && m.super_key() && game.session.ui.typing().is_some() {
            game.event(Event::Text(clipboard()));
            return;
        }
        if down && game.session.ui.typing().is_some() && let Some(edit) = marking(code, m) {
            if matches!(code, KeyCode::KeyC | KeyCode::KeyX)
                && let Some(text) = game.session.ui.marked()
            {
                copy(&text);
            }
            if let Some(edit) = edit {
                game.event(Event::Edit(edit));
            }
            return;
        }
        let sheet = game.session.ui.takes_keys();
        let how = Held { repeat, shift: m.shift_key(), control: m.control_key(), command, system: m.super_key() };
        let used = game.press(&format!("{code:?}"), down, how);
        // The control with a list takes a letter also when it does something
        // else, as M does.
        let takes = sheet && !used || game.session.ui.looks_up() && !m.alt_key();
        let typed = text.filter(|t| down && takes && !m.super_key() && !m.control_key() && !t.chars().any(char::is_control));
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
        let text = written(name, self.modifiers.shift_key()).map(String::from);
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
    /// On a pasteboard of its own, so that the user's stays as it is.
    #[test]
    fn text_is_copied_and_read_again() {
        use crate::audio::apple::{Id, class, msg, pool};
        // SAFETY: the pasteboard lives until it is released here.
        let text = pool(|| unsafe {
            let board = msg!(class("NSPasteboard\0"), "pasteboardWithUniqueName"; Id);
            super::write_to(board, "서울역 133");
            let text = super::read_from(board);
            msg!(board, "releaseGlobally"; ());
            text
        });
        assert_eq!(text, "서울역 133");
    }
    #[test]
    fn keys_mark_text_as_on_a_mac() {
        use super::{Edit, Go, KeyCode as K, ModifiersState as M, Reach, marking};
        let go = |back, reach, act| Some(Some(Edit::Go(back, reach, act)));
        for (code, with, change) in [
            (K::KeyA, M::SUPER, Some(Some(Edit::All))),
            (K::KeyC, M::SUPER, Some(None)),
            (K::KeyX, M::SUPER, Some(Some(Edit::Cut))),
            (K::KeyC, M::empty(), None),
            (K::ArrowLeft, M::empty(), None),
            (K::ArrowLeft, M::SHIFT, go(true, Reach::Letter, Go::Extend)),
            (K::ArrowRight, M::ALT, go(false, Reach::Word, Go::Move)),
            (K::ArrowRight, M::SHIFT | M::ALT, go(false, Reach::Word, Go::Extend)),
            (K::ArrowLeft, M::SUPER, go(true, Reach::End, Go::Move)),
            (K::Backspace, M::ALT, go(true, Reach::Word, Go::Erase)),
            (K::Backspace, M::SUPER, go(true, Reach::End, Go::Erase)),
            (K::Backspace, M::empty(), None),
        ] {
            assert_eq!(marking(code, with), change, "{code:?} {with:?}");
        }
    }
    /// The call is sound. What was copied is the user's.
    #[test]
    fn the_clipboard_can_be_read() {
        assert!(!super::clipboard().contains('\n'));
    }
}
