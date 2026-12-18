import Foundation

/// Snapshot decoded from `seoul_metal_state_json`. Every field is optional on
/// the wire: the engine omits what it cannot report and the UI falls back to
/// the defaults below.
struct EngineState: Equatable {
    enum Screen: String { case selector, driving, paused, help, map }

    /// Order matches the engine's camera index and the pause menu items 7…14.
    enum View: String, CaseIterable {
        case cab, front, chase, drone, platform, cabin, free, fly

        /// Hardware key that selects the view, matching the macOS bindings
        /// (app/navigation.rs: 5|8 drone, 6 platform, 7 saloon).
        var key: HIDKey {
            switch self {
            case .cab: .digit2
            case .front: .digit3
            case .chase: .digit4
            case .drone: .digit5
            case .platform: .digit6
            case .cabin: .digit7
            case .free: .digit9
            case .fly: .digit0
            }
        }

        var title: String {
            switch self {
            case .cab: "운전실"
            case .front: "전방"
            case .chase: "외부 추적"
            case .drone: "드론"
            case .platform: "승강장"
            case .cabin: "객실"
            case .free: "자유"
            case .fly: "비행"
            }
        }

        var symbol: String {
            switch self {
            case .cab: "steeringwheel"
            case .front: "arrow.up.forward.circle"
            case .chase: "tram.fill"
            case .drone: "airplane"
            case .platform: "figure.stand.line.dotted.figure.stand"
            case .cabin: "person.3.sequence.fill"
            case .free: "move.3d"
            case .fly: "paperplane"
            }
        }

        /// Identifier suffix agreed with the UI test contract.
        var axName: String {
            switch self {
            case .cabin: "saloon"
            case .fly: "flight"
            default: rawValue
            }
        }

        var isFlight: Bool { self == .free || self == .fly }
    }

    struct Selector: Equatable {
        var line = ""
        var direction = ""
        var station = ""
        var time = "12:00"
        var digits = ""
    }

    struct PauseMenu: Equatable {
        var items: [String] = []
        var index = 0
    }

    var screen: Screen = .selector
    var view: View = .cab
    var speedKmh: Double = 0
    var notch = "N"
    var notchIndex = 0
    var notchMin = -8
    var notchMax = 5
    var splitHandle = false
    var reverser = "F"
    var doorsOpen = false
    var doorMode = "auto"
    var tractionReady = true
    var ato = false
    var atoAvailable = false
    /// Station the train is at (engine `at_station`: name or null).
    var atStation: String?
    var selectorFollow = false
    var line = ""
    var direction = ""
    var time = ""
    var paused = false
    var muted = false
    var hud = true
    var followMouse = false
    var headlight = true
    var fogLight = false
    var flightSpeed: Double?
    var fps = false
    var selector = Selector()
    var pauseMenu = PauseMenu()
    /// Raw dictionary, kept so the UI test probe can echo engine fields that
    /// this struct does not model yet.
    var raw: [String: Any] = [:]

    /// Equal when the engine reported the same state. Compares the whole
    /// decoded dictionary, so fields read straight from `raw` (ato_ready,
    /// reverser_ready, doors_moving, map_zoom, selector stop, …) also count
    /// as a change and refresh the overlay and the test probe.
    static func == (a: EngineState, b: EngineState) -> Bool {
        (a.raw as NSDictionary).isEqual(to: b.raw)
    }

    init() {}

    init?(json data: Data) {
        guard let any = try? JSONSerialization.jsonObject(with: data),
              let o = any as? [String: Any] else { return nil }
        raw = o
        func str(_ k: String) -> String? { o[k] as? String }
        func num(_ k: String) -> Double? { (o[k] as? NSNumber)?.doubleValue }
        func bool(_ k: String) -> Bool? { (o[k] as? NSNumber)?.boolValue }
        if let s = str("screen").flatMap(Screen.init(rawValue:)) { screen = s }
        if let v = str("view") {
            view = View(rawValue: v) ?? (v == "saloon" ? .cabin : v == "flight" ? .fly : .cab)
        }
        speedKmh = num("speed_kmh") ?? 0
        notch = str("notch") ?? notch
        notchIndex = num("notch_index").map { Int($0) } ?? 0
        notchMin = num("notch_min").map { Int($0) } ?? notchMin
        notchMax = num("notch_max").map { Int($0) } ?? notchMax
        splitHandle = bool("split_handle") ?? false
        reverser = str("reverser") ?? reverser
        doorsOpen = bool("doors_open") ?? false
        doorMode = str("door_mode") ?? doorMode
        tractionReady = bool("traction_ready") ?? true
        ato = bool("ato") ?? false
        atoAvailable = bool("ato_available") ?? false
        atStation = str("at_station")
        line = str("line") ?? ""
        direction = str("direction") ?? ""
        time = str("time") ?? ""
        paused = bool("paused") ?? false
        muted = bool("muted") ?? false
        hud = bool("hud") ?? true
        followMouse = bool("follow_mouse") ?? false
        headlight = bool("headlight") ?? true
        fogLight = bool("fog_light") ?? false
        flightSpeed = num("flight_speed")
        // fps carries the measured value (or null); fps_visible is the toggle.
        fps = bool("fps_visible") ?? false
        if let s = o["selector"] as? [String: Any] {
            selector.line = s["line"] as? String ?? ""
            selector.direction = s["direction"] as? String ?? ""
            selector.station = s["station"] as? String ?? ""
            selector.time = s["time"] as? String ?? "12:00"
            selector.digits = s["digits"] as? String ?? ""
            selectorFollow = (s["follow"] as? NSNumber)?.boolValue ?? false
        }
        if let p = o["pause_menu"] as? [String: Any] {
            pauseMenu.items = p["items"] as? [String] ?? []
            pauseMenu.index = (p["index"] as? NSNumber)?.intValue ?? 0
        }
    }

    // MARK: Spoken text

    var notchSpoken: String {
        if notchIndex > 0 { return "역행 \(notchIndex)단" }
        if notchIndex == 0 { return "중립" }
        if notchIndex <= notchMin - 1 || notchIndex <= -9 { return "비상제동" }
        return "제동 \(-notchIndex)단"
    }

    var reverserSpoken: String {
        switch reverser {
        case "F": "전진"
        case "R": "후진"
        default: "중립"
        }
    }

    var speedSpoken: String { "시속 \(Int(speedKmh.rounded()))킬로미터" }

    /// One sentence for the Metal view's VoiceOver value.
    var summary: String {
        switch screen {
        case .selector:
            return "운행 선택. \(selector.line) \(selector.direction), 출발역 \(selector.station), 출발 시각 \(selector.time)"
        case .map:
            return "노선도. \(selector.line) \(selector.direction), \(selector.station)"
        case .help:
            return "조작 도움말"
        case .paused:
            return "일시정지. \(pauseMenu.items.indices.contains(pauseMenu.index) ? pauseMenu.items[pauseMenu.index] : "")"
        case .driving:
            var parts = [view.title, speedSpoken, notchSpoken]
            if let at = atStation { parts.append("\(at)역") }
            if doorsOpen { parts.append("문 열림") }
            if ato { parts.append("ATO 운전 중") }
            if paused { parts.append("일시정지") }
            return parts.joined(separator: ", ")
        }
    }

    /// Route key / stop index the probe reports: the selector's choice on
    /// the selector and map pages, the running trip otherwise.
    var probeRouteKey: Int? {
        let sel = raw["selector"] as? [String: Any]
        let key = screen == .selector || screen == .map ? sel?["route"] : raw["route_key"] ?? sel?["route"]
        return (key as? NSNumber)?.intValue
    }

    var probeStopIndex: Int? {
        let sel = raw["selector"] as? [String: Any]
        let stop = screen == .selector || screen == .map ? sel?["stop"] : raw["stop_index"] ?? sel?["stop"]
        return (stop as? NSNumber)?.intValue
    }

    /// `key=value;…` probe for UI tests (SeoulMetalUITests/SeoulUITestCase
    /// AppState). Only engine-reported values; unknown ones are left empty.
    func probe(scene: String, settingsOpen: Bool, catalog: EngineCatalog, extra: [(String, String)] = []) -> String {
        func r(_ k: String) -> String {
            // JSON null (map_zoom with the map closed, flight_speed outside
            // free/flight, doors_moving before the first frame) → empty.
            guard let v = raw[k], !(v is NSNull) else { return "" }
            if let a = v as? [Any] { return a.map { "\($0)" }.joined(separator: ",") }
            if let n = v as? NSNumber, CFGetTypeID(n) == CFBooleanGetTypeID() { return n.boolValue ? "1" : "0" }
            return "\(v)"
        }
        func f(_ b: Bool) -> String { b ? "1" : "0" }
        let route = probeRouteKey.flatMap { k in catalog.routes.first { $0.key == k } }
        let stop = probeStopIndex
        let stopName = stop.flatMap { i in route?.stops.first { $0.index == i }?.name } ?? selector.station
        // Selector and map pages edit the departure time (selector.time);
        // the trip clock (`time`) only applies once driving.
        let onSelector = screen == .selector || screen == .map
        let probeTime: String = onSelector || time.isEmpty ? selector.time : time
        let doors = (raw["doors_moving"] as? NSNumber)?.boolValue == true ? "moving" : doorsOpen ? "open" : "closed"
        let pairs: [(String, String)] = [
            ("menu", f(screen == .selector || screen == .map)),
            ("map", f(screen == .map)),
            ("pause", f(screen == .paused)),
            ("help", f(screen == .help)),
            ("settings", f(settingsOpen)),
            ("view", view.axName),
            ("notch", String(notchIndex)),
            ("speed", String(format: "%.2f", speedKmh)),
            ("dir", reverser == "F" ? "1" : reverser == "R" ? "-1" : "0"),
            ("doors", doors),
            ("doorMode", doorMode),
            // Raw engine door_phase (0 closed … 1 open). Unlike doors_moving
            // it keeps its value while paused, so tests can see a half-open
            // door hold still and then resume. Empty when the engine sends null.
            ("doorPhase", r("door_phase")),
            ("ato", f(ato)),
            ("paused", f(paused || screen == .paused)),
            ("hud", f(hud)),
            ("lights", f(headlight)),
            ("fog", f(fogLight)),
            ("night", r("night")),
            ("muted", f(muted)),
            ("traction", r("sampled_traction")),
            // Drive::traction_ready: buzzer over, doors closed, power accepted.
            ("ready", r("traction_ready")),
            // The selector page edits its own follow choice (menu_follow).
            ("follow", f(onSelector ? selectorFollow : followMouse)),
            ("flight", f(view.isFlight)),
            ("flightSpeed", flightSpeed.map { String(format: "%.1f", $0) } ?? ""),
            ("fov", r("fov")),
            ("yaw", r("yaw")),
            ("pitch", r("pitch")),
            ("eye", r("eye")),
            ("mapZoom", r("map_zoom")),
            ("route", route?.code ?? ""),
            ("dirIndex", probeRouteKey.map { String($0 & 1) } ?? ""),
            ("stop", stop.map(String.init) ?? ""),
            ("stopName", stopName),
            ("time", probeTime),
            ("fps", f(fps)),
            ("scene", scene),
            ("engineTouch", r("touch")),
        ] + extra
        return pairs.map { "\($0.0)=\($0.1)" }.joined(separator: ";")
    }
}
