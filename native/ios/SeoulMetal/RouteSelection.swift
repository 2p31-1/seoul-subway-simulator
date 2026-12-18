import Foundation

// Seoul route selection, ported from the PC page (src/seoul/main.ts:
// choose, selectStop, route.onchange). The web works on one stop list per
// service in the +1 direction ("web index"); the engine catalog has one
// route per service and direction ("native" key / stop). This file keeps
// the web rules on web indices and converts only at the engine boundary.

struct SelectorLine: Equatable {
    /// Two-letter line code: "K1"…"K9", "Ka"…"Kp".
    let code: String
    let name: String
    let color: UInt32
}

struct SelectorService: Equatable {
    /// Service code (web `net` key): "K1", "K1G", "K2S", "K9X", "KjD"…
    let code: String
    /// Web `routes[code][0]` with runs of spaces collapsed:
    /// "광명 셔틀 / 영등포 ↔ 광명".
    let title: String
}

struct SelectorDeparture: Equatable {
    /// Web index (stop index of the service's +1 catalog route).
    let index: Int
    let code: String
    let name: String
    /// Web option text: "610　응암 · 순환 진입".
    let label: String
}

struct SelectorDirection: Equatable {
    /// 1 or -1.
    let dir: Int
    /// "인천행", "응암순환", "내선순환".
    let title: String
    /// Next boardable stop before "방면"; empty when disabled.
    let next: String
    let enabled: Bool
}

struct SelectorSnapshot: Equatable {
    var lineCode = ""
    var serviceCode = ""
    var lineName = ""
    var operatorName = ""
    /// Web vehicle caption: "2000호대 전동차", or the 1호선 car
    /// ("312000호대 · 312025").
    var model = ""
    var cars = 0
    var color: UInt32 = 0
    /// `art/seoul/{art}.webp` key: "1", "1G-1", "2S", "2D", "9X", "a"…
    var art = ""
    var services: [SelectorService] = []
    var departures: [SelectorDeparture] = []
    var departureIndex = 0
    var departureName = ""
    /// Always [dir 1, dir -1].
    var directions: [SelectorDirection] = []
    var dir = 1
    var nextStop = ""
    /// Destination name: the terminus, or the origin on the 2호선 loop.
    var destination = ""
    var sections = 0
    var km: Double = 0
    var circular = false
    /// "12개 구간 · 23.4 km", "한 바퀴 · 43개 구간 · 49.0 km".
    var summary = ""
    /// Engine catalog key and stop for `selector` / `start` / the map.
    var targetRoute = 0
    var targetStop = 0
}

/// Pure web-rule model over the engine catalog. No engine access.
struct RouteSelectionModel {
    struct Service {
        let code: String
        let title: String
        /// +1 route: its stop order is the web index order.
        let forward: EngineCatalog.Route
        let backward: EngineCatalog.Route?
        var stops: [EngineCatalog.Stop] { forward.stops }
        /// 2호선: last stop repeats the first (web `k==='K2'`).
        var circular: Bool {
            let s = forward.stops
            guard s.count > 2, let a = s.first, let b = s.last else { return false }
            return a.code == b.code && a.name == b.name
        }
        /// 6호선 Eungam loop: the first stop appears again later; up to that
        /// second stop only +1 is valid (web `k==='K6'&&index<=6`).
        var loopEnd: Int? {
            guard !circular, let first = forward.stops.first else { return nil }
            return forward.stops.indices.dropFirst().first { forward.stops[$0].name == first.name && $0 < forward.stops.count - 1 }
        }
        func route(_ dir: Int) -> EngineCatalog.Route? { dir == 1 ? forward : backward }
    }

    static let lineOneCars = ["312025", "311047", "5111", "312014"]

    let services: [Service]
    let lines: [SelectorLine]
    private(set) var code: String
    private(set) var index: Int
    private(set) var dir = 1
    var lineOneVehicle = "312025"

    init?(catalog: EngineCatalog) {
        var order: [String] = []
        var byCode: [String: [EngineCatalog.Route]] = [:]
        for r in catalog.routes {
            if byCode[r.code] == nil { order.append(r.code) }
            byCode[r.code, default: []].append(r)
        }
        services = order.compactMap { c in
            let rs = byCode[c]!
            guard let f = rs.first(where: { $0.dir == 1 }) ?? rs.first else { return nil }
            return Service(code: c, title: Self.collapse(f.title), forward: f, backward: rs.first { $0.dir == -1 && $0.key != f.key })
        }
        guard let first = services.first(where: { $0.code == "K1" }) ?? services.first else { return nil }
        // Web: K1…K9 buttons, then the regional select (net order).
        let one: [Service] = services.filter { Self.isNumbered($0.code) }
        let two: [Service] = services.filter { Self.isRegional($0.code) }
        lines = (one + two).map { SelectorLine(code: $0.code, name: $0.forward.name, color: $0.forward.color) }
        code = first.code
        index = 0
        choose(first.code)
    }

    static func collapse(_ s: String) -> String {
        s.split(separator: " ", omittingEmptySubsequences: true).joined(separator: " ")
    }

    static func isNumbered(_ c: String) -> Bool {
        let u = Array(c.unicodeScalars)
        return u.count == 2 && u[0] == "K" && ("1"..."9").contains(u[1])
    }

    static func isRegional(_ c: String) -> Bool {
        let u = Array(c.unicodeScalars)
        return u.count == 2 && u[0] == "K" && ("a"..."p").contains(u[1])
    }

    /// Web `k[1]`: services of one line share it ("Kc", "KcS", "KcN"…).
    static func group(_ c: String) -> Character? { c.dropFirst().first }

    var service: Service { services.first { $0.code == code }! }
    func lookup(_ c: String) -> Service? { services.first { $0.code == c } }

    /// Web `boardable` (9호선 급행 통과역): the engine's `serve` flag.
    func boardable(_ s: Service, _ j: Int) -> Bool { s.stops.indices.contains(j) && s.stops[j].serve }

    private func valid(_ s: Service, _ index: Int, _ v: Int) -> Bool {
        if s.circular { return true }
        if let end = s.loopEnd, index <= end { return v == 1 }
        return index + v >= 0 && index + v < s.stops.count
    }

    // MARK: Web entry points

    /// Web `choose(k, i = home, d = 1)`.
    mutating func choose(_ k: String, _ i: Int? = nil, _ d: Int = 1) {
        guard let s = lookup(k) else { return }
        let n = s.stops.count
        guard n > 1 else { return }
        var at = i ?? home(s)
        if s.circular { at = ((at % (n - 1)) + (n - 1)) % (n - 1) }
        guard boardable(s, at) else { return }
        code = k
        index = at
        dir = d == -1 ? -1 : 1
        if !valid(s, index, dir) { dir = -dir }
    }

    /// Web `net[k].home`: first stop named `routes[k][1]`. The catalog's
    /// default_stop of the +1 route is that stop (never the terminus).
    func home(_ s: Service) -> Int { s.forward.defaultStop }

    /// Line button / regional select: web `choose(k)`.
    mutating func chooseLine(_ line: String) {
        if lookup(line) != nil { choose(line) }
        else if let s = services.first(where: { Self.group($0.code) == Self.group(line) }) { choose(s.code) }
    }

    /// Web `route.onchange`: keep the stop by name when the new service
    /// boards there, keep the direction; else the service default.
    mutating func chooseService(_ k: String) {
        guard let s = lookup(k) else { return }
        let name = service.stops[index].name
        if let j = s.stops.indices.first(where: { s.stops[$0].name == name && boardable(s, $0) }) {
            choose(k, j, dir)
        } else {
            choose(k)
        }
    }

    /// Web `station.onchange`.
    mutating func chooseDeparture(_ i: Int) {
        guard departures(service).contains(where: { $0.index == i }) else { return }
        choose(code, i, dir)
    }

    /// Web direction buttons: disabled ones do nothing.
    mutating func chooseDirection(_ v: Int) {
        guard v == 1 || v == -1, valid(service, index, v) else { return }
        choose(code, index, v)
    }

    /// Web `selectStop(k, i)`: keep the direction within a line, else 1.
    mutating func chooseStop(service k: String, stopIndex i: Int) {
        choose(k, i, Self.group(k) == Self.group(code) ? dir : 1)
    }

    /// Map / search pick in catalog terms (`onPick(routeKey:stop:)`).
    mutating func chooseNative(routeKey: Int, stop: Int) {
        guard let (k, i, _) = webStop(routeKey: routeKey, stop: stop) else { return }
        chooseStop(service: k, stopIndex: i)
    }

    /// Engine selector moved (hardware keys, prev/next buttons). Takes the
    /// engine's route direction, then applies the web terminus rule.
    /// Returns false for keys/stops it cannot place.
    @discardableResult
    mutating func adopt(routeKey: Int, stop: Int) -> Bool {
        guard let (k, i, d) = webStop(routeKey: routeKey, stop: stop) else { return false }
        choose(k, i, d)
        return code == k && index == (lookup(k)!.circular ? i % (lookup(k)!.stops.count - 1) : i)
    }

    // MARK: Native ↔ web index

    /// Catalog (key, stop) → (service, web index, dir).
    func webStop(routeKey: Int, stop: Int) -> (String, Int, Int)? {
        guard let s = services.first(where: { $0.forward.key == routeKey || $0.backward?.key == routeKey }),
              let r = s.forward.key == routeKey ? s.forward : s.backward,
              r.stops.indices.contains(stop) else { return nil }
        let n = s.stops.count
        if r.key == s.forward.key { return (s.code, stop, 1) }
        let st = r.stops[stop]
        if s.circular { return (s.code, (n - 1 - stop) % (n - 1), -1) }
        let mirror = n - 1 - stop
        if s.stops.indices.contains(mirror), s.stops[mirror].name == st.name { return (s.code, mirror, -1) }
        // 6호선: the -1 route runs the loop after 응암; place by name.
        guard let j = s.stops.indices.first(where: { s.stops[$0].name == st.name && s.stops[$0].code == st.code }) else { return nil }
        return (s.code, j, -1)
    }

    /// Web (service, index, dir) → catalog (key, stop).
    func target(_ s: Service, _ i: Int, _ d: Int) -> (route: Int, stop: Int) {
        guard d == -1, let b = s.backward else { return (s.forward.key, i) }
        let n = s.stops.count
        if s.circular { return (b.key, (n - 1 - i) % (n - 1)) }
        let mirror = b.stops.count - 1 - i
        let name = s.stops[i].name
        if b.stops.indices.contains(mirror), b.stops[mirror].name == name { return (b.key, mirror) }
        let j = b.stops.indices.first { b.stops[$0].name == name && b.stops[$0].serve && $0 + 1 < b.stops.count } ?? b.defaultStop
        return (b.key, j)
    }

    var target: (route: Int, stop: Int) { target(service, index, dir) }

    // MARK: Snapshot

    func departures(_ s: Service) -> [SelectorDeparture] {
        let n = s.stops.count
        let loop = s.loopEnd
        return s.stops.indices.compactMap { j in
            let st = s.stops[j]
            if !st.serve || s.circular && j == n - 1 { return nil }
            var label = st.code + "\u{3000}" + st.name
            if let end = loop, st.name == s.stops[0].name {
                label += j == 0 ? " · 순환 진입" : " · " + (s.stops.indices.contains(end + 1) ? s.stops[end + 1].name : "") + " 방면"
            }
            return SelectorDeparture(index: j, code: st.code, name: st.name, label: label)
        }
    }

    private func next(_ s: Service, _ v: Int) -> String {
        let n = s.stops.count
        let list = s.circular ? Array(s.stops.prefix(n - 1)) + Array(s.stops.prefix(n - 1)) : s.stops
        var j = (s.circular && v == -1 ? index + n - 1 : index) + v
        while list.indices.contains(j) {
            if list[j].serve { return list[j].name }
            j += v
        }
        return ""
    }

    /// Web art key without a booking (src/seoul/main.ts showBooking).
    var art: String {
        if code.hasPrefix("K1") {
            let car = lineOneVehicle == "312025" ? "1" : lineOneVehicle
            return code == "K1G" ? "1G-" + car : car
        }
        if code == "K9X" { return "9X" }
        if code == "K2S" || code == "K2D" { return String(code.dropFirst()) }
        return Self.group(code).map(String.init) ?? ""
    }

    var vehicleTitle: String {
        if code.hasPrefix("K1") {
            let v = lineOneVehicle
            return (v == "5111" ? "5000" : String(v.prefix(3)) + "000") + "호대 · " + v
        }
        return service.forward.model + " 전동차"
    }

    func snapshot() -> SelectorSnapshot {
        let s = service, f = s.forward, n = s.stops.count
        var o = SelectorSnapshot()
        o.lineCode = String(code.prefix(2))
        o.serviceCode = code
        o.lineName = f.name
        o.operatorName = f.operatorName
        o.model = vehicleTitle
        o.cars = f.cars
        o.color = f.color
        o.art = art
        o.services = services.filter { Self.group($0.code) == Self.group(code) }.map { SelectorService(code: $0.code, title: $0.title) }
        o.departures = departures(s)
        o.departureIndex = index
        o.departureName = s.stops[index].name
        o.directions = [1, -1].map { v in
            let ok = valid(s, index, v)
            let title = s.circular ? (v == 1 ? "내선순환" : "외선순환")
                : s.stops[v == 1 ? n - 1 : 0].name + (s.loopEnd != nil && v == -1 ? "순환" : "행")
            return SelectorDirection(dir: v, title: title, next: ok ? next(s, v) : "", enabled: ok)
        }
        o.dir = dir
        o.nextStop = next(s, dir)
        o.circular = s.circular
        let origin = s.stops[index], dest = s.circular ? origin : s.stops[dir == 1 ? n - 1 : 0]
        o.destination = dest.name
        o.sections = s.circular ? n - 1 : s.stops.indices.filter { ($0 - index) * dir > 0 && s.stops[$0].serve }.count
        o.km = (s.circular ? f.length : abs(dest.distance - origin.distance)) / 1000
        o.summary = (s.circular ? "한 바퀴 · " : "") + "\(o.sections)개 구간 · " + String(format: "%.1f km", o.km)
        let t = target
        o.targetRoute = t.route
        o.targetStop = t.stop
        return o
    }
}

/// Owner used by the selector UI: applies every choice to the engine's
/// selector (never starts a run) and follows the engine when its own keys
/// move the selection.
@MainActor
final class RouteSelection {
    private let bridge: EngineBridge
    private var model: RouteSelectionModel?
    /// Last selection sent to the engine; ignores older state echoes.
    private var pending: (route: Int, stop: Int)?

    var onChange: (() -> Void)?
    private(set) var state = SelectorSnapshot()
    var lines: [SelectorLine] { model?.lines ?? [] }

    var lineOneVehicle: String {
        get { model?.lineOneVehicle ?? "312025" }
        set { update { $0.lineOneVehicle = newValue } }
    }

    init(bridge: EngineBridge) {
        self.bridge = bridge
        sync(from: bridge.state)
    }

    func chooseLine(_ code: String) { update { $0.chooseLine(code) } }
    func chooseService(_ code: String) { update { $0.chooseService(code) } }
    func chooseDeparture(_ stopIndex: Int) { update { $0.chooseDeparture(stopIndex) } }
    func chooseDirection(_ dir: Int) { update { $0.chooseDirection(dir) } }
    func chooseStop(service: String, stopIndex: Int) { update { $0.chooseStop(service: service, stopIndex: stopIndex) } }
    func chooseNative(routeKey: Int, stop: Int) { update { $0.chooseNative(routeKey: routeKey, stop: stop) } }

    /// Call after every state refresh. On the selector and map pages the
    /// engine's selection wins unless it is an echo of an older one.
    func sync(from s: EngineState) {
        if model == nil, !bridge.catalog.routes.isEmpty {
            model = RouteSelectionModel(catalog: bridge.catalog)
        }
        guard var m = model else { return }
        defer { publish() }
        guard s.screen == .selector || s.screen == .map,
              let sel = s.raw["selector"] as? [String: Any],
              let r = (sel["route"] as? NSNumber)?.intValue,
              let st = (sel["stop"] as? NSNumber)?.intValue else { return }
        if let p = pending {
            if p == (r, st) { pending = nil }
            // Stale snapshot taken before our command: re-read once.
            else if let fresh = bridge.peekState(), let fs = fresh.raw["selector"] as? [String: Any],
                    (fs["route"] as? NSNumber)?.intValue == p.route, (fs["stop"] as? NSNumber)?.intValue == p.stop {
                return
            } else { pending = nil }
        }
        let t = m.target
        guard t != (r, st) else { return }
        m.adopt(routeKey: r, stop: st)
        model = m
        // The web rule may move the choice (terminus, loop): tell the engine.
        if m.target != (r, st) { push(screen: s.screen) }
    }

    private func update(_ change: (inout RouteSelectionModel) -> Void) {
        if model == nil, !bridge.catalog.routes.isEmpty {
            model = RouteSelectionModel(catalog: bridge.catalog)
        }
        guard var m = model else { return }
        change(&m)
        model = m
        push(screen: bridge.state.screen)
        publish()
    }

    /// `selector` only on the selector page: elsewhere the engine would
    /// open the menu (driving) or refuse (map, which has map_select).
    private func push(screen: EngineState.Screen) {
        guard let t = model?.target, screen == .selector else { return }
        if bridge.command(["cmd": "selector", "route": t.route, "stop": t.stop]) { pending = t }
    }

    private func publish() {
        guard let m = model else { return }
        let next = m.snapshot()
        guard next != state else { return }
        state = next
        onChange?()
    }
}
