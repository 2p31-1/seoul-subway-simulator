// Accessibility identifiers shared by the iOS/iPadOS app and its UI tests.
//
// The app target must set exactly these strings with
// `.accessibilityIdentifier(_:)` (SwiftUI) or `accessibilityIdentifier`
// (UIKit). TESTING.md maps every macOS key and pointer action to one of them.
// If the UI changes, update this file first; the tests fail loudly rather than
// fall back to coordinates.

enum AXID {
    // Root and test-only probe.
    static let metalView = "seoul.metalView"
    /// Hidden static text exposed only with `-UITestMode 1`. Its value is
    /// `key=value;key=value`. See `AppState` for the keys.
    static let debugState = "seoul.debug.state"

    enum Menu {
        static let root = "seoul.menu"
        static let routePrev = "seoul.menu.route.prev"
        static let routeNext = "seoul.menu.route.next"
        static let direction = "seoul.menu.direction"
        static let stationUp = "seoul.menu.station.up"
        static let stationDown = "seoul.menu.station.down"
        static func station(_ index: Int) -> String { "seoul.menu.station.\(index)" }
        static let hourDown = "seoul.menu.time.hourDown"
        static let hourUp = "seoul.menu.time.hourUp"
        static let minuteDown = "seoul.menu.time.minuteDown"
        static let minuteUp = "seoul.menu.time.minuteUp"
        static let follow = "seoul.menu.follow"
        static let map = "seoul.menu.map"
        static let start = "seoul.menu.start"
        /// Label "운전 계속"; absent on the first, startup selector.
        static let close = "seoul.menu.close"
        static let mute = "seoul.menu.mute"
        /// Opens the HHMM number pad (macOS digits and Backspace).
        static let time = "seoul.menu.time"
        static func pad(_ digit: Int) -> String { "seoul.menu.pad.\(digit)" }
        static let padBackspace = "seoul.menu.pad.backspace"
        static let padDone = "seoul.menu.pad.done"
        static let settings = "seoul.menu.settings"
    }

    enum Map {
        static let root = "seoul.map"
        static let close = "seoul.map.close"
        static let zoomIn = "seoul.map.zoomIn"
        static let zoomOut = "seoul.map.zoomOut"
        static let reset = "seoul.map.reset"
        static let locate = "seoul.map.locate"
        static let confirm = "seoul.map.confirm"
        static let routePrev = "seoul.map.route.prev"
        static let routeNext = "seoul.map.route.next"
        static let stationPrev = "seoul.map.station.prev"
        static let stationNext = "seoul.map.station.next"
        static let direction = "seoul.map.direction"
        /// Tab: back to the service selector.
        static let selector = "seoul.map.selector"
        static let mute = "seoul.map.mute"
        /// Station list beside the map (departure stops only).
        static func station(_ index: Int) -> String { "seoul.map.station.\(index)" }
    }

    enum Drive {
        /// Opens the secondary control tray on compact screens. On a layout
        /// that shows every control at once the element may be absent.
        static let more = "seoul.drive.more"
        /// Phone landscape (compact height): "보조" toggle that unfolds the
        /// reverser, door mode, release and brake-step buttons. Selected when
        /// open; folds again on rotation or view change.
        static let assist = "seoul.drive.assist"
        /// What "보조" unfolds on phone landscape.
        static let assisted = [reverserForward, reverserNeutral, reverserReverse, doorMode, release, brakeStep]
        /// Narrow iPhones: opens the same drawer, whose first rows hold the
        /// eight camera buttons.
        static let viewPicker = "seoul.drive.viewPicker"
        /// Shows or hides the whole touch overlay. When hidden, a standalone
        /// emergency button remains.
        static let controlsToggle = "seoul.drive.controlsToggle"
        static let map = "seoul.drive.map"
        static let menu = "seoul.drive.menu"
        /// P: freeze and resume in place without the menu. `pause` is Esc.
        static let freeze = "seoul.drive.freeze"
        static let follow = "seoul.drive.follow"
        /// Cab only: switches eyeUp/eyeDown from fore-aft to height.
        static let eyeHeight = "seoul.drive.eyeHeight"
        /// Single handle: adjustable lever covering P…N…B8…EB. A touch moves
        /// it straight to the notch under the finger. Twin handle: power lever
        /// 0…P only.
        static let power = "seoul.drive.power"
        /// "제동 한 단" button (S) on every train; repeats while held.
        static let brake = "seoul.drive.brake"
        /// Twin handle only: adjustable brake lever 0…EB.
        static let brakeLever = "seoul.drive.brakeLever"
        static let neutral = "seoul.drive.neutral"
        static let release = "seoul.drive.release"
        static let brakeStep = "seoul.drive.brakeStep"
        static let emergency = "seoul.drive.emergency"
        static let ato = "seoul.drive.ato"
        static let reverserForward = "seoul.drive.reverser.forward"
        static let reverserNeutral = "seoul.drive.reverser.neutral"
        static let reverserReverse = "seoul.drive.reverser.reverse"
        static let doors = "seoul.drive.doors"
        static let doorMode = "seoul.drive.doorMode"
        static let headlight = "seoul.drive.headlight"
        static let foglight = "seoul.drive.foglight"
        static let lighting = "seoul.drive.lighting"
        static let mute = "seoul.drive.mute"
        static let traction = "seoul.drive.traction"
        static let hudToggle = "seoul.drive.hudToggle"
        static let fps = "seoul.drive.fps"
        static let pause = "seoul.drive.pause"
        static let help = "seoul.drive.help"
        static let settings = "seoul.drive.settings"
        static let cameraCycle = "seoul.drive.cameraCycle"
        static let cameraReset = "seoul.drive.cameraReset"
        static let eyeUp = "seoul.drive.eyeUp"
        static let eyeDown = "seoul.drive.eyeDown"
    }

    enum Camera: String, CaseIterable {
        // Same order as the macOS camera index (keys 2 3 4 8 6 7 9 0).
        case cab, front, chase, drone, platform, saloon, free, flight
        var id: String { "seoul.camera.\(rawValue)" }
        var pauseID: String { "seoul.pause.camera.\(rawValue)" }
        var flies: Bool { self == .free || self == .flight }
    }

    /// There is no separate look surface: one-finger drag on the Metal view
    /// looks around, pinch zooms, and a two-finger tap resets the view (R).
    static let look = metalView

    enum Flight {
        static let stick = "seoul.flight.stick"
        static let up = "seoul.flight.up"
        static let down = "seoul.flight.down"
        static let speedUp = "seoul.flight.speedUp"
        static let speedDown = "seoul.flight.speedDown"
    }

    enum Pause {
        static let root = "seoul.pause"
        static let resume = "seoul.pause.resume"
        static let lookAround = "seoul.pause.lookAround"
        static let menu = "seoul.pause.menu"
        static let hud = "seoul.pause.hud"
        static let map = "seoul.pause.map"
        static let help = "seoul.pause.help"
        static let follow = "seoul.pause.follow"
        static let settings = "seoul.pause.settings"
        static func item(_ index: Int) -> String { "seoul.pause.item.\(index)" }
    }

    enum Help {
        static let root = "seoul.help"
        static let close = "seoul.help.close"
    }

    /// Settings sheet (Settings.swift, SeoulSettingsAXID). Identifiers sit on
    /// the controls themselves: segmented controls (frameRate, quality,
    /// handedness, controlSize), switches (haptics, invertY, mute, lowPower,
    /// thermal, hud, resume), sliders (renderScale, lookSensitivity, volume);
    /// action rows (reset, discardSession) are cells.
    enum Settings {
        static let root = "seoul.settings"
        /// Navigation bar button that closes the sheet.
        static let done = "seoul.settings.done"
        /// Read-only static text with the system Low Power Mode state.
        static let powerStatus = "seoul.settings.powerStatus"
        static let frameRate = "seoul.settings.frameRate"
        static let quality = "seoul.settings.quality"
        static let renderScale = "seoul.settings.renderScale"
        static let status = "seoul.settings.status"
        static let thermal = "seoul.settings.thermal"
        static let lowPower = "seoul.settings.lowPower"
        static let lookSensitivity = "seoul.settings.lookSensitivity"
        static let invertY = "seoul.settings.invertY"
        static let handedness = "seoul.settings.handedness"
        static let controlSize = "seoul.settings.controlSize"
        static let haptics = "seoul.settings.haptics"
        static let volume = "seoul.settings.volume"
        static let mute = "seoul.settings.mute"
        static let hud = "seoul.settings.hud"
        static let resume = "seoul.settings.resume"
        static let discardSession = "seoul.settings.discardSession"
        static let reset = "seoul.settings.reset"
        static func option(_ id: String) -> String { "seoul.settings.option.\(id)" }
        static func choice(_ index: Int) -> String { "seoul.settings.choice.\(index)" }
        /// Visible strings of the real sheet (no identifiers on these).
        static let resetConfirm = "되돌리기"
        static let left = "왼쪽"
        static let right = "오른쪽"
    }
}
