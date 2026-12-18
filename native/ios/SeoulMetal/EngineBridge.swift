import QuartzCore
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// Route catalog from `seoul_metal_catalog_json`, used by the touch selector
/// and VoiceOver to name routes and stations without reading the Metal HUD.
///
/// Units: metres. Map coordinates are the web network map's shared world
/// projection (east +x, south +y, one origin for every route), the same
/// space as `map_data.rs` `MapCourse.stations` / `path`.
struct EngineCatalog {
    struct Stop {
        let index: Int; let code: String; let name: String; let serve: Bool
        /// Valid departure point: served and not the terminus.
        let departure: Bool
        /// English station name from the same seoul.json label row.
        var english: String = ""
        /// Web map chainage from this direction's first stop (m, increasing
        /// in travel order). Trip length = |dest.distance - origin.distance|.
        var distance: Double = 0
        /// Platform centre on the network map (projected m, y grows south).
        var mapX: Double = 0
        var mapY: Double = 0
    }
    struct Route {
        let key: Int
        let code: String
        let dir: Int
        let name: String
        let title: String
        let defaultStop: Int
        let stops: [Stop]
        /// Line colour 0xRRGGBB (web stock.ts badge colour).
        var color: UInt32 = 0x808080
        /// Rolling stock as the engine drives it, e.g. "2000호대".
        var model: String = ""
        var cars: Int = 1
        /// First to last stop of this direction (m); a full loop for K2.
        var length: Double = 0
        /// Operator, e.g. "서울교통공사" (web seoulLabel().operator).
        var operatorName: String = ""
        /// Generalised forward alignment on the network map; empty when the
        /// engine had none (draw through the stop coordinates instead).
        var mapPath: [CGPoint] = []

        /// The route family the web groups by (K1, K2, Ka, ...).
        var family: String { String(code.prefix(2)) }
        var hasMapGeometry: Bool { stops.contains { $0.mapX != 0 || $0.mapY != 0 } }
    }
    var routes: [Route] = []

    init() {}

    init?(json data: Data) {
        guard let o = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
              let list = o["routes"] as? [[String: Any]] else { return nil }
        routes = list.map(Self.route)
    }

    /// Finite number or nil (JSON null, strings, NaN, infinity).
    private static func number(_ v: Any?) -> Double? {
        guard let n = v as? NSNumber, CFGetTypeID(n) != CFBooleanGetTypeID() else { return nil }
        let d = n.doubleValue
        return d.isFinite ? d : nil
    }

    private static func route(_ r: [String: Any]) -> Route {
        var previous: (distance: Double, x: Double, y: Double)?
        var stops = (r["stops"] as? [[String: Any]] ?? []).map { s -> Stop in
            // Missing or broken values repeat the previous stop so distances
            // stay monotonic and a pin never jumps to the map origin.
            let distance = max(number(s["distance"]) ?? previous?.distance ?? 0, previous?.distance ?? 0)
            let x = number(s["map_x"]), y = number(s["map_y"])
            let (mx, my) = x != nil && y != nil ? (x!, y!) : (previous?.x ?? 0, previous?.y ?? 0)
            previous = (distance, mx, my)
            return Stop(index: (s["index"] as? NSNumber)?.intValue ?? 0,
                        code: s["code"] as? String ?? "",
                        name: s["name"] as? String ?? "",
                        serve: (s["serve"] as? NSNumber)?.boolValue ?? true,
                        departure: (s["departure"] as? NSNumber)?.boolValue ?? false,
                        english: s["english"] as? String ?? "",
                        distance: distance, mapX: mx, mapY: my)
        }
        // Older catalogs without `departure`: served and not last.
        if !stops.contains(where: { $0.departure }) {
            let count = stops.count
            stops = stops.enumerated().map { i, old in
                var s = Stop(index: old.index, code: old.code, name: old.name, serve: old.serve,
                             departure: old.serve && i < count - 1)
                s.english = old.english; s.distance = old.distance; s.mapX = old.mapX; s.mapY = old.mapY
                return s
            }
        }
        let path = (r["path"] as? [[Any]] ?? []).compactMap { p -> CGPoint? in
            guard p.count >= 2, let x = number(p[0]), let y = number(p[1]) else { return nil }
            return CGPoint(x: x, y: y)
        }
        let rgb = number(r["color"]).flatMap { $0 >= 0 && $0 <= 0xFFFFFF ? UInt32($0) : nil }
        let span = stops.last.map { $0.distance - (stops.first?.distance ?? 0) } ?? 0
        var route = Route(key: (r["key"] as? NSNumber)?.intValue ?? 0,
                          code: r["code"] as? String ?? "",
                          dir: (r["dir"] as? NSNumber)?.intValue ?? 1,
                          name: r["name"] as? String ?? "",
                          title: r["title"] as? String ?? "",
                          defaultStop: (r["default_stop"] as? NSNumber)?.intValue ?? 0,
                          stops: stops)
        route.color = rgb ?? 0x808080
        route.model = r["model"] as? String ?? ""
        route.cars = max(1, number(r["cars"]).map { Int($0) } ?? 1)
        route.length = number(r["length"]).flatMap { $0 > 0 ? $0 : nil } ?? max(0, span)
        route.operatorName = r["operator"] as? String ?? ""
        route.mapPath = path.count >= 2 ? path : []
        return route
    }
}

/// Thin, main-thread-only owner of the Rust `SeoulMetal` handle. Every UI
/// control funnels through here so a hardware key, an on-screen button and a
/// VoiceOver action reach the same engine entry point.
@MainActor
final class EngineBridge {
    private var handle: OpaquePointer?
    private(set) var catalog = EngineCatalog()
    private(set) var state = EngineState()
    private var buffer = [CChar](repeating: 0, count: 16 * 1024)
    /// Set by every input; the host re-reads state on the next frame so a mode
    /// change shows immediately instead of waiting for the periodic poll.
    private(set) var stateDirty = true
    private var heldKeys: [HIDKey: HIDModifiers] = [:]

    var isRunning: Bool { handle != nil }
    /// Raw handle for adapters that speak the C ABI directly (settings bridge).
    var engineHandle: OpaquePointer? { handle }

    /// Returns the engine's error text when creation fails.
    @discardableResult
    func start(layer: CAMetalLayer, pixelSize: CGSize, scale: CGFloat, resourceDir: URL, args: [String]) -> String? {
        precondition(Thread.isMainThread)
        guard handle == nil else { return nil }
        // --touch: engine touch HUD (no key hints, layout inside overlay insets).
        let args = args.contains("--touch") ? args : args + ["--touch"]
        let json = (try? JSONSerialization.data(withJSONObject: args)).flatMap { String(data: $0, encoding: .utf8) } ?? "[]"
        let ptr = Unmanaged.passUnretained(layer).toOpaque()
        handle = resourceDir.path.withCString { dir in
            json.withCString { a in
                seoul_metal_create(ptr, UInt32(max(1, pixelSize.width)), UInt32(max(1, pixelSize.height)), Float(scale), dir, a)
            }
        }
        guard handle != nil else { return lastError() ?? "엔진을 시작하지 못했습니다." }
        if let data = readBuffer({ h, b, c in seoul_metal_catalog_json(h, b, c) }), let c = EngineCatalog(json: data) {
            catalog = c
        }
        command(["cmd": "touch", "on": true])
        refreshState()
        return nil
    }

    func stop() {
        guard let h = handle else { return }
        seoul_metal_destroy(h)
        handle = nil
    }

    deinit {
        // The owner (GameViewController) lives and dies on the main thread.
        MainActor.assumeIsolated { stop() }
    }

    func lastError() -> String? {
        var buf = [CChar](repeating: 0, count: 1024)
        let n = seoul_metal_last_error(&buf, buf.count)
        guard n > 0, n < buf.count else { return nil }
        return String(decoding: buf.prefix(n).map { UInt8(bitPattern: $0) }, as: UTF8.self)
    }

    // MARK: Lifecycle

    func resize(pixelSize: CGSize, scale: CGFloat, insets: UIEdgeInsets) {
        guard let h = handle else { return }
        seoul_metal_resize(h, UInt32(max(1, pixelSize.width.rounded())), UInt32(max(1, pixelSize.height.rounded())), Float(scale),
                           Float(insets.top), Float(insets.left), Float(insets.bottom), Float(insets.right))
    }

    @discardableResult
    func frame(timestamp: CFTimeInterval) -> UInt32 {
        guard let h = handle else { return UInt32(SEOUL_METAL_FRAME_SKIPPED) }
        return seoul_metal_frame(h, timestamp)
    }

    func setActive(_ active: Bool) {
        guard let h = handle else { return }
        if !active { heldKeys.removeAll() }
        seoul_metal_set_active(h, active)
        stateDirty = true
    }

    func memoryWarning(critical: Bool = false) {
        guard let h = handle else { return }
        seoul_metal_memory_warning(h, critical ? 2 : 1)
    }

    var recommendedRenderScale: CGFloat {
        guard let h = handle else { return 1 }
        let s = CGFloat(seoul_metal_recommended_render_scale(h))
        return s > 0 ? s : 1
    }

    // MARK: Input

    func key(_ k: HIDKey, pressed: Bool, modifiers: HIDModifiers = []) {
        keyRaw(k.rawValue, pressed: pressed, modifiers: modifiers)
        if pressed { heldKeys[k] = modifiers } else { heldKeys[k] = nil }
    }

    func keyRaw(_ usage: UInt16, pressed: Bool, modifiers: HIDModifiers) {
        guard let h = handle else { return }
        seoul_metal_key(h, usage, pressed, modifiers.rawValue)
        stateDirty = true
    }

    /// Press and release, the way a quick key tap arrives on macOS.
    func tap(_ k: HIDKey, modifiers: HIDModifiers = []) {
        key(k, pressed: true, modifiers: modifiers)
        key(k, pressed: false, modifiers: modifiers)
    }

    /// Releases every key a button still holds, e.g. when a touch is cancelled
    /// by a system gesture or the scene resigns active.
    /// Drops every hold: on-screen held keys (key-up), the engine's own held
    /// keys and notch repeat (cmd release), and any finger on a control or
    /// lever (notification). Used for EB, camera change, sheets, inactive.
    func releaseAllKeys() {
        for (k, m) in heldKeys { keyRaw(k.rawValue, pressed: false, modifiers: m) }
        heldKeys.removeAll()
        if handle != nil { command(["cmd": "release"]) }
        NotificationCenter.default.post(name: .seoulReleaseHolds, object: nil)
    }

    /// Emergency brake from any overlay: drops every hold first so no
    /// repeating notch key can follow the brake.
    func emergency() {
        releaseAllKeys()
        setNotch(-9) // no `from`: EB always applies
    }

    func pointer(_ phase: UInt32, _ p: CGPoint) {
        guard let h = handle else { return }
        seoul_metal_pointer(h, phase, Float(p.x), Float(p.y))
        stateDirty = true
    }

    func look(dx: CGFloat, dy: CGFloat) {
        guard let h = handle else { return }
        seoul_metal_look(h, Float(dx), Float(dy))
    }

    func zoom(lines: CGFloat) {
        guard let h = handle, lines != 0 else { return }
        seoul_metal_zoom(h, Float(lines))
        stateDirty = true
    }

    /// Structured command; returns false if the engine rejected it (e.g. a
    /// reverser change while moving) so the caller can play a warning haptic.
    @discardableResult
    func command(_ body: [String: Any]) -> Bool {
        guard let h = handle,
              let data = try? JSONSerialization.data(withJSONObject: body),
              let s = String(data: data, encoding: .utf8) else { return false }
        stateDirty = true
        return s.withCString { seoul_metal_command(h, $0) }
    }

    /// False when the engine refuses (power before traction_ready); the
    /// engine also clears any repeat so nothing is applied later.
    @discardableResult
    func setNotch(_ value: Int, from: Int? = nil) -> Bool {
        var body: [String: Any] = ["cmd": "notch", "value": value]
        if let from { body["from"] = from }
        return command(body)
    }

    /// Before a sheet / modal: same as releaseAllKeys (includes cmd release).
    func releaseForModal() { releaseAllKeys() }
    func setView(_ v: EngineState.View) { command(["cmd": "view", "view": v.rawValue]) }

    private var lastOverlayInsets: UIEdgeInsets?

    /// Screen-edge bands (pt) the native controls cover; the engine lays its
    /// HUD out inside max(safe area, these). Sent only when changed.
    func setOverlayInsets(_ i: UIEdgeInsets) {
        guard let h = handle, i != lastOverlayInsets else { return }
        lastOverlayInsets = i
        seoul_metal_set_overlay_insets(h, Float(i.top), Float(i.left), Float(i.bottom), Float(i.right))
    }

    func setHUDVisible(_ visible: Bool) {
        guard let h = handle else { return }
        seoul_metal_set_hud_visible(h, visible)
        stateDirty = true
    }

    func setAudio(volume: Float, muted: Bool) {
        guard let h = handle else { return }
        seoul_metal_set_audio(h, volume, muted)
    }

    // MARK: Render options passthrough (used by the settings screen)

    var capabilities: UInt32 { handle.map { seoul_metal_capabilities($0) } ?? 0 }

    func renderOptionsJSON() -> Data? { readBuffer { h, b, c in seoul_metal_render_options_json(h, b, c) } }

    @discardableResult
    func setRenderOption(_ id: String, _ value: Int32) -> Int32 {
        guard let h = handle else { return -1 }
        return id.withCString { seoul_metal_set_render_option(h, $0, value) }
    }

    func sessionSnapshot() -> Data? {
        guard let h = handle else { return nil }
        let n = seoul_metal_session_snapshot(h, nil, 0)
        guard n > 0 else { return nil }
        var bytes = [UInt8](repeating: 0, count: n + 1)
        let written = seoul_metal_session_snapshot(h, &bytes, bytes.count)
        guard written < bytes.count else { return nil }
        return Data(bytes.prefix(written))
    }

    @discardableResult
    func sessionRestore(_ data: Data) -> Bool {
        guard let h = handle else { return false }
        return data.withUnsafeBytes { raw in
            seoul_metal_session_restore(h, raw.bindMemory(to: UInt8.self).baseAddress, raw.count)
        }
    }

    // MARK: State

    /// Fresh engine state without replacing `state` (so the host still sees
    /// the transition on its next poll). Used at lever touch-down for `from`.
    func peekState() -> EngineState? {
        readBuffer({ h, b, c in seoul_metal_state_json(h, b, c) }).flatMap(EngineState.init(json:))
    }

    /// Re-reads the engine state. Returns true when anything visible changed.
    @discardableResult
    func refreshState() -> Bool {
        stateDirty = false
        guard let data = readBuffer({ h, b, c in seoul_metal_state_json(h, b, c) }),
              let s = EngineState(json: data) else { return false }
        let changed = s != state
        state = s
        return changed
    }

    private func readBuffer(_ read: (OpaquePointer, UnsafeMutablePointer<CChar>, Int) -> Int) -> Data? {
        guard let h = handle else { return nil }
        for _ in 0..<3 {
            let cap = buffer.count
            let n = buffer.withUnsafeMutableBufferPointer { read(h, $0.baseAddress!, cap) }
            if n < cap {
                return buffer.withUnsafeBufferPointer { Data(bytes: $0.baseAddress!, count: n) }
            }
            buffer = [CChar](repeating: 0, count: n + 1)
        }
        return nil
    }
}
