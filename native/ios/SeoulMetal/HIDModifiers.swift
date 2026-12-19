import UIKit

/// Modifier bits for `seoul_metal_app_key`.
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
