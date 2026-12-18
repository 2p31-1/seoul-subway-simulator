import UIKit

/// USB HID usage codes (keyboard page 0x07). The values are identical to
/// `UIKeyboardHIDUsage`, so a hardware key and an on-screen button travel the
/// same path into `seoul_metal_key` and reach the exact macOS handler.
enum HIDKey: UInt16 {
    case a = 0x04, b = 0x05, c = 0x06, d = 0x07, e = 0x08, f = 0x09, g = 0x0A
    case h = 0x0B, j = 0x0D, k = 0x0E, l = 0x0F, m = 0x10, n = 0x11, o = 0x12
    case p = 0x13, q = 0x14, r = 0x15, s = 0x16, t = 0x17, u = 0x18, v = 0x19
    case w = 0x1A, x = 0x1B, y = 0x1C, z = 0x1D
    case digit1 = 0x1E, digit2 = 0x1F, digit3 = 0x20, digit4 = 0x21, digit5 = 0x22
    case digit6 = 0x23, digit7 = 0x24, digit8 = 0x25, digit9 = 0x26, digit0 = 0x27
    case enter = 0x28, escape = 0x29, backspace = 0x2A, tab = 0x2B, space = 0x2C
    case minus = 0x2D, equal = 0x2E, bracketLeft = 0x2F, bracketRight = 0x30
    case backslash = 0x31, comma = 0x36, period = 0x37, slash = 0x38
    case f1 = 0x3A, f3 = 0x3C
    case pageUp = 0x4B, pageDown = 0x4E
    case arrowRight = 0x4F, arrowLeft = 0x50, arrowDown = 0x51, arrowUp = 0x52
    case shiftLeft = 0xE1

    static func digit(_ n: Int) -> HIDKey {
        n == 0 ? .digit0 : HIDKey(rawValue: 0x1E + UInt16(n - 1))!
    }
}

/// Modifier bits for `seoul_metal_key`. Only shift is read by the engine today.
struct HIDModifiers: OptionSet {
    let rawValue: UInt32
    static let shift = HIDModifiers(rawValue: 1 << 0)
    static let control = HIDModifiers(rawValue: 1 << 1)
    static let alternate = HIDModifiers(rawValue: 1 << 2)
    static let command = HIDModifiers(rawValue: 1 << 3)

    init(rawValue: UInt32) { self.rawValue = rawValue }

    init(_ flags: UIKeyModifierFlags) {
        var m: HIDModifiers = []
        if flags.contains(.shift) { m.insert(.shift) }
        if flags.contains(.control) { m.insert(.control) }
        if flags.contains(.alternate) { m.insert(.alternate) }
        if flags.contains(.command) { m.insert(.command) }
        self = m
    }
}
