import Foundation

/// accessibilityIdentifier contract shared with SeoulMetalUITests/AXID.swift.
/// Keep every string here in step with that file; tests address controls
/// only by these identifiers.
enum AccessibilityID {
    static let metalView = "seoul.metalView"
    static let debugState = "seoul.debug.state"
    static let look = "seoul.look"

    enum Menu {
        static let root = "seoul.menu"
        static let routePrev = "seoul.menu.route.prev"
        static let routeNext = "seoul.menu.route.next"
        static let direction = "seoul.menu.direction"
        static func station(_ i: Int) -> String { "seoul.menu.station.\(i)" }
        static let stationUp = "seoul.menu.station.up"
        static let stationDown = "seoul.menu.station.down"
        static let hourDown = "seoul.menu.time.hourDown"
        static let hourUp = "seoul.menu.time.hourUp"
        static let minuteDown = "seoul.menu.time.minuteDown"
        static let minuteUp = "seoul.menu.time.minuteUp"
        static let follow = "seoul.menu.follow"
        static let map = "seoul.menu.map"
        static let start = "seoul.menu.start"
        static let close = "seoul.menu.close"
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
    }

    enum Drive {
        static let root = "seoul.drive"
        static let power = "seoul.drive.power"
        static let brake = "seoul.drive.brake"
        static let neutral = "seoul.drive.neutral"
        static let release = "seoul.drive.release"
        static let brakeStep = "seoul.drive.brakeStep"
        /// Split handle only: the separate brake lever (adjustable).
        static let brakeLever = "seoul.drive.brakeLever"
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
        /// P: freeze / resume without the menu.
        static let freeze = "seoul.drive.freeze"
        static let help = "seoul.drive.help"
        static let settings = "seoul.drive.settings"
        static let map = "seoul.drive.map"
        static let menu = "seoul.drive.menu"
        static let more = "seoul.drive.more"
        static let follow = "seoul.drive.follow"
        static let cameraCycle = "seoul.drive.cameraCycle"
        static let cameraReset = "seoul.drive.cameraReset"
        static let eyeUp = "seoul.drive.eyeUp"
        static let eyeDown = "seoul.drive.eyeDown"
        static let eyeHeight = "seoul.drive.eyeHeight"
        /// Phone landscape: folds out reverser, door mode, 완해/투입.
        static let assist = "seoul.drive.assist"
    }

    static func camera(_ v: EngineState.View) -> String { "seoul.camera.\(v.axName)" }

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
        static func camera(_ v: EngineState.View) -> String { "seoul.pause.camera.\(v.axName)" }
        static func item(_ i: Int) -> String { "seoul.pause.item.\(i)" }
    }

    enum Help {
        static let root = "seoul.help"
        static let close = "seoul.help.close"
    }
}
