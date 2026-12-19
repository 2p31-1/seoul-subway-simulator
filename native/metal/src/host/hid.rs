//! Keys of UIKit.
use winit::keyboard::KeyCode;

/// USB HID keyboard usage page 0x07 (UIKeyboardHIDUsage) to the physical
/// keys the desktop keyboard map uses.
pub fn hid_key(usage: u16) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO,
        KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    ];
    const DIGITS: [KeyCode; 10] = [
        Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Digit0,
    ];
    const FKEYS: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    const PAD: [KeyCode; 10] = [
        Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9, Numpad0,
    ];
    let u = usage as usize;
    Some(match usage {
        0x04..=0x1D => LETTERS[u - 0x04],
        0x1E..=0x27 => DIGITS[u - 0x1E],
        0x28 => Enter,
        0x29 => Escape,
        0x2A => Backspace,
        0x2B => Tab,
        0x2C => Space,
        0x2D => Minus,
        0x2E => Equal,
        0x2F => BracketLeft,
        0x30 => BracketRight,
        0x31 => Backslash,
        0x33 => Semicolon,
        0x34 => Quote,
        0x35 => Backquote,
        0x36 => Comma,
        0x37 => Period,
        0x38 => Slash,
        0x39 => CapsLock,
        0x3A..=0x45 => FKEYS[u - 0x3A],
        0x49 => Insert,
        0x4A => Home,
        0x4B => PageUp,
        0x4C => Delete,
        0x4D => End,
        0x4E => PageDown,
        0x4F => ArrowRight,
        0x50 => ArrowLeft,
        0x51 => ArrowDown,
        0x52 => ArrowUp,
        0x54 => NumpadDivide,
        0x55 => NumpadMultiply,
        0x56 => NumpadSubtract,
        0x57 => NumpadAdd,
        0x58 => NumpadEnter,
        0x59..=0x62 => PAD[u - 0x59],
        0x63 => NumpadDecimal,
        0xE0 => ControlLeft,
        0xE1 => ShiftLeft,
        0xE2 => AltLeft,
        0xE3 => SuperLeft,
        0xE4 => ControlRight,
        0xE5 => ShiftRight,
        0xE6 => AltRight,
        0xE7 => SuperRight,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hid_covers_the_desktop_keyboard_map() {
        assert_eq!(hid_key(0x1A), Some(KeyCode::KeyW));
        assert_eq!(hid_key(0x1D), Some(KeyCode::KeyZ));
        assert_eq!(hid_key(0x27), Some(KeyCode::Digit0));
        assert_eq!(hid_key(0x1E), Some(KeyCode::Digit1));
        assert_eq!(hid_key(0x2C), Some(KeyCode::Space));
        assert_eq!(hid_key(0x3A), Some(KeyCode::F1));
        assert_eq!(hid_key(0x3C), Some(KeyCode::F3));
        assert_eq!(hid_key(0x52), Some(KeyCode::ArrowUp));
        assert_eq!(hid_key(0x62), Some(KeyCode::Numpad0));
        assert_eq!(hid_key(0xE1), Some(KeyCode::ShiftLeft));
        assert_eq!(hid_key(0x00), None);
    }
}
