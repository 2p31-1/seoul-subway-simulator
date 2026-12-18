import CoreText
import UIKit

/// accessibilityIdentifier contract for the selector's network map and its
/// station search. Mirrored by the UI owner in AccessibilityIDs.swift and
/// SeoulMetalUITests/AXID.swift; keep the strings in step.
enum SelectorMapID {
    static let root = "seoul.netmap"
    /// Adjustable element: value = selected stop, swipe up/down = next/previous departure.
    static let selection = "seoul.netmap.selection"
    /// Search opener; the phone selector shows its own button with this id when there is no map.
    static let search = "seoul.menu.search"
    static let zoomIn = "seoul.netmap.zoomIn"
    static let zoomOut = "seoul.netmap.zoomOut"
    static let locate = "seoul.netmap.locate"
    static let fit = "seoul.netmap.fit"
    static func stop(_ route: Int, _ stop: Int) -> String { "seoul.netmap.stop.\(route).\(stop)" }

    enum Search {
        static let root = "seoul.search"
        static let field = "seoul.search.field"
        static let close = "seoul.search.close"
        static let empty = "seoul.search.empty"
        /// Route code and the stop's index in that code's forward route, e.g. "seoul.search.result.K1G.1".
        static func result(_ code: String, _ stop: Int) -> String { "seoul.search.result.\(code).\(stop)" }
    }
}

/// Catalog regrouped for drawing and search: one `Course` per service code
/// (both directions of a code share a course), in catalog order. Built once
/// per catalog; nothing here changes while the map is panned.
struct SelectorNetworkMap {
    struct Station {
        let name: String
        let code: String
        let english: String
        let point: CGPoint
        /// Index in the course's forward route (what search results and map
        /// hits carry before `resolve` picks a direction).
        let index: Int
    }

    struct Course {
        let code: String
        /// Line family as on the web (`related()`): K1, K2, Ka, …
        let family: String
        let lineName: String
        let title: String
        let color: UIColor
        /// Forward alignment in map metres (y grows southward), one path per
        /// `SelectorRoadLayers` detail level.
        let paths: [CGPath]
        let bounds: CGRect
        /// Served stations in travel order of the forward route; a loop's
        /// repeated first stop is dropped.
        let stations: [Station]
        /// Catalog keys of this code's routes (one per direction).
        let keys: [Int]
    }

    let courses: [Course]
    private let courseByKey: [Int: Int]

    /// The web palette (src/seoul/map.ts) for lines 1–9; other lines use the
    /// catalog colour so both front ends read the same.
    private static let webColors: [UInt32] = [0, 0x438aff, 0x18c56a, 0xff8c36, 0x34c4f1, 0xaa83ef, 0xd98243, 0xa4b63d, 0xfc578b, 0xd6b477]

    static func color(code: String, rgb: UInt32) -> UIColor {
        let chars = Array(code)
        var value = rgb
        if chars.count >= 2, chars[0] == "K", let d = chars[1].wholeNumberValue, d > 0 { value = webColors[d] }
        return UIColor(red: CGFloat((value >> 16) & 0xff) / 255, green: CGFloat((value >> 8) & 0xff) / 255,
                       blue: CGFloat(value & 0xff) / 255, alpha: 1)
    }

    static func family(_ code: String) -> String { String(code.prefix(2)) }

    init(catalog: EngineCatalog) {
        var order: [String] = []
        var groups: [String: [EngineCatalog.Route]] = [:]
        for r in catalog.routes {
            if groups[r.code] == nil { order.append(r.code) }
            groups[r.code, default: []].append(r)
        }
        var byKey: [Int: Int] = [:]
        courses = order.enumerated().compactMap { i, code in
            let routes = groups[code] ?? []
            guard let forward = routes.first(where: { $0.dir == 1 }) ?? routes.first else { return nil }
            var seen = Set<String>()
            var stations: [Station] = []
            for (j, s) in forward.stops.enumerated() where s.serve {
                // A loop (line 2) ends where it starts: keep one marker.
                if j == forward.stops.count - 1, seen.contains(s.name) { continue }
                seen.insert(s.name)
                stations.append(Station(name: s.name, code: s.code, english: s.english,
                                        point: CGPoint(x: s.mapX, y: s.mapY), index: s.index))
            }
            let line = forward.mapPath.count > 1 ? forward.mapPath : forward.stops.map { CGPoint(x: $0.mapX, y: $0.mapY) }
            let paths: [CGPath] = SelectorRoadLayers.tolerancesForLines.map { tol in
                let pts = SelectorRoadLayers.decimate(line, tol, dropSmall: false) ?? line
                let path = CGMutablePath()
                if let first = pts.first {
                    path.move(to: first)
                    for p in pts.dropFirst() { path.addLine(to: p) }
                }
                return path
            }
            let path = paths[0]
            for r in routes { byKey[r.key] = i }
            return Course(code: code, family: Self.family(code), lineName: forward.name, title: forward.title,
                          color: Self.color(code: code, rgb: forward.color), paths: paths,
                          bounds: path.isEmpty ? .null : path.boundingBoxOfPath,
                          stations: stations, keys: routes.map(\.key))
        }
        // compactMap may have skipped nothing; indices above match `order`.
        courseByKey = byKey
    }

    func course(forRoute key: Int) -> Int? { courseByKey[key] }

    /// Route and stop to preview for a station picked on the map or in
    /// search, given by its index in the code's forward route. Prefers the
    /// current direction; where the station is not a departure in that
    /// direction (its terminus), uses the opposite direction, like the web's
    /// `choose()`. A name served twice (line 6 응암: loop entry, then toward
    /// 새절) keeps its occurrence: the n-th 응암 forward is the n-th from the
    /// end in the reversed direction. The selection model applies the final
    /// web rules (RouteSelection.chooseNative).
    static func resolve(catalog: EngineCatalog, code: String, stopIndex: Int, preferDir: Int) -> (route: Int, stop: Int)? {
        let routes = catalog.routes.filter { $0.code == code }
        guard let forward = routes.first(where: { $0.dir == 1 }) ?? routes.first,
              let stop = forward.stops.first(where: { $0.index == stopIndex }) else { return nil }
        let same = forward.stops.filter { $0.serve && $0.name == stop.name }
        let occurrence = same.firstIndex { $0.index == stopIndex } ?? 0
        let ordered = routes.sorted { ($0.dir == preferDir ? 0 : 1) < ($1.dir == preferDir ? 0 : 1) }
        for r in ordered {
            let matches = r.stops.filter { $0.serve && $0.name == stop.name }
            guard !matches.isEmpty else { continue }
            let n = r.key == forward.key || r.dir == forward.dir ? occurrence : matches.count - 1 - occurrence
            let exact = matches[min(max(n, 0), matches.count - 1)]
            if exact.departure { return (r.key, exact.index) }
        }
        // No direction departs from that occurrence (a loop's closing stop):
        // any departing occurrence, preferred direction first.
        for r in ordered {
            if let s = r.stops.first(where: { $0.name == stop.name && $0.departure }) { return (r.key, s.index) }
        }
        return nil
    }

    /// Search label suffix for a name served twice by one service, as the
    /// web's station list words line 6 응암: "순환 진입" / "새절 방면".
    static func occurrenceNote(course: Course, station: Int) -> String? {
        let s = course.stations[station]
        let same = course.stations.indices.filter { course.stations[$0].name == s.name }
        guard same.count > 1 else { return nil }
        if same.first == station, course.code.hasPrefix("K6") { return "순환 진입" }
        let next = course.stations.indices.first { $0 > station && course.stations[$0].name != s.name }
        return next.map { "\(course.stations[$0].name) 방면" } ?? "종착"
    }
}

/// Map colours from the web stylesheet, shared by the view and its painter.
private enum Palette {
    static let background = UIColor(red: 0x10 / 255, green: 0x1b / 255, blue: 0x28 / 255, alpha: 1)
    static let casing = UIColor(red: 0x0b / 255, green: 0x16 / 255, blue: 0x23 / 255, alpha: 1)
    static let markerFill = UIColor(red: 0x17 / 255, green: 0x22 / 255, blue: 0x32 / 255, alpha: 1)
    static let halo = UIColor(red: 0x11 / 255, green: 0x1d / 255, blue: 0x29 / 255, alpha: 1)
    static let calloutText = UIColor(red: 0x14 / 255, green: 0x21 / 255, blue: 0x36 / 255, alpha: 1)
}

/// Dark route map for the trip selector, after the web `.s-map` (src/seoul
/// map.ts): every service on its real stop coordinates, the selected service
/// emphasised, station names placed around occupied space, a departure pin
/// with its callout. Tap a station to preview it (`onPick`); nothing starts
/// from here. Drawn with Core Graphics only when something changes (gesture,
/// selection, size), never per display frame.
final class SelectorNetworkMapView: UIView {
    var catalog: EngineCatalog {
        didSet { model = SelectorNetworkMap(catalog: catalog); stopElementsRoute = nil; invalidate() }
    }
    /// (routeKey, stopIndex) to preview. The host sends the selector command.
    var onPick: ((Int, Int) -> Void)?
    /// Search button; when nil the map presents `SelectorStationSearchController` itself.
    var onSearch: (() -> Void)?
    /// Bands covered by the host's own panels; controls and fitting stay inside.
    var chromeInsets: UIEdgeInsets = .zero {
        didSet { guard chromeInsets != oldValue else { return }; setNeedsUpdateConstraints(); invalidate() }
    }

    private var model: SelectorNetworkMap
    private var routeKey: Int?
    private var stopIndex: Int?
    private var mapCenter = CGPoint(x: 900, y: 2850)
    private var zoom: CGFloat = 0.049
    private var pendingRecenter = false

    struct Hit { let course: Int; let station: Int; let point: CGPoint }
    private var hits: [Hit] = []

    private let searchButton = UIButton(type: .system)
    private let zoomStack = UIStackView()
    private let zoomInButton = UIButton(type: .system)
    private let zoomOutButton = UIButton(type: .system)
    private let locateButton = UIButton(type: .system)
    private let fitButton = UIButton(type: .system)
    private let attribution = UILabel()
    private lazy var selectionElement: SelectionElement = {
        let e = SelectionElement(accessibilityContainer: self)
        e.map = self
        return e
    }()

    private static let chrome = UIColor(red: 0x10 / 255, green: 0x19 / 255, blue: 0x25 / 255, alpha: 0.96)

    init(catalog: EngineCatalog) {
        self.catalog = catalog
        model = SelectorNetworkMap(catalog: catalog)
        super.init(frame: .zero)
        backgroundColor = Palette.background
        canvas.contentsGravity = .resize
        canvas.isOpaque = true
        canvas.backgroundColor = Palette.background.cgColor
        layer.insertSublayer(canvas, at: 0)
        clipsToBounds = true
        accessibilityIdentifier = SelectorMapID.root
        accessibilityLabel = "수도권 전철 지도"
        buildChrome()
        buildGestures()
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    // MARK: Public

    /// Mirrors the engine selection. Cheap when nothing changed, so the host
    /// may call it on every state update.
    func select(routeKey key: Int, stop: Int, recenter: Bool = true) {
        guard key != routeKey || stop != stopIndex else { return }
        routeKey = key
        stopIndex = stop
        if recenter { recenterOnSelection() }
        invalidate()
        UIAccessibility.post(notification: .layoutChanged, argument: nil)
    }

    func zoom(by factor: CGFloat) { scale(factor, around: focus) }

    /// Back to the selected departure station.
    func locate() {
        recenterOnSelection()
        invalidate()
    }

    /// Whole selected service in view.
    func fit() {
        guard let c = selectedCourse.map({ model.courses[$0] }) else { return }
        let xs = c.stations.map(\.point.x), ys = c.stations.map(\.point.y)
        guard let minX = xs.min(), let maxX = xs.max(), let minY = ys.min(), let maxY = ys.max() else { return }
        let area = usableRect
        let w = max(maxX - minX, 1), h = max(maxY - minY, 1)
        mapCenter = CGPoint(x: minX + w / 2, y: minY + h / 2)
        zoom = min(0.18, area.width * 0.8 / w, area.height * 0.72 / h)
        zoom = Self.clampZoom(zoom)
        invalidate()
    }

    // MARK: Geometry

    private static func clampZoom(_ z: CGFloat) -> CGFloat { min(max(z, 0.002), 0.38) }

    /// Area not covered by the safe area, host panels or the search pill.
    private var usableRect: CGRect {
        let i = UIEdgeInsets(top: max(safeAreaInsets.top, chromeInsets.top), left: max(safeAreaInsets.left, chromeInsets.left),
                             bottom: max(safeAreaInsets.bottom, chromeInsets.bottom), right: max(safeAreaInsets.right, chromeInsets.right))
        let r = bounds.inset(by: i)
        return r.width > 40 && r.height > 40 ? r : bounds
    }

    private var focus: CGPoint { CGPoint(x: usableRect.midX, y: usableRect.midY) }

    private func screen(_ p: CGPoint) -> CGPoint {
        let f = focus
        return CGPoint(x: (p.x - mapCenter.x) * zoom + f.x, y: (p.y - mapCenter.y) * zoom + f.y)
    }

    private func scale(_ factor: CGFloat, around p: CGPoint) {
        let next = Self.clampZoom(zoom * factor)
        let f = focus
        let shift = 1 / zoom - 1 / next
        mapCenter.x += (p.x - f.x) * shift
        mapCenter.y += (p.y - f.y) * shift
        zoom = next
        invalidate()
    }

    private var selectedCourse: Int? { routeKey.flatMap { model.course(forRoute: $0) } }

    private var selectedRoute: EngineCatalog.Route? {
        guard let key = routeKey else { return nil }
        return catalog.routes.first { $0.key == key }
    }

    private var selectedStop: EngineCatalog.Stop? {
        guard let r = selectedRoute, let i = stopIndex else { return nil }
        return r.stops.first { $0.index == i }
    }

    private func recenterOnSelection() {
        guard let s = selectedStop else { pendingRecenter = true; return }
        guard bounds.width > 0 else { pendingRecenter = true; return }
        pendingRecenter = false
        mapCenter = CGPoint(x: s.mapX, y: s.mapY)
        zoom = min(max(zoom, 0.042), 0.092)
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        if pendingRecenter { recenterOnSelection() }
        if bounds.size != renderedSize { dirty = true }
        if dirty, !gestureActive { render() }
    }

    // MARK: Cached rendering

    /// Rendered image of the map, `margin` larger than the view on each side
    /// so a pan shows drawn map at the edges until the redraw on release.
    private let canvas = CALayer()
    private static let margin: CGFloat = 120
    private var dirty = true
    private var renderedSize: CGSize = .zero
    private var rendered: (center: CGPoint, zoom: CGFloat, focus: CGPoint)?

    /// Marks the map for one redraw on the next layout pass (coalesced).
    private func invalidate() {
        dirty = true
        setNeedsLayout()
    }

    private let painter = SelectorMapPainter()
    /// Latest requested render; older results arriving late are dropped.
    private var generation = 0
    private var rendering = false

    /// Captures the camera and selection and draws on the painter's queue;
    /// the image is installed on the main thread and placed for the camera
    /// of that moment, so a gesture that began meanwhile stays smooth.
    private func render() {
        dirty = false
        renderedSize = bounds.size
        guard bounds.width > 0, bounds.height > 0 else { return }
        if SelectorRoadLayers.shared == nil { SelectorRoadLayers.load { [weak self] in self?.invalidate() } }
        let stop = selectedStop
        let job = SelectorMapPainter.Job(
            model: model, roads: SelectorRoadLayers.shared, center: mapCenter, zoom: zoom, focus: focus,
            bounds: bounds, margin: Self.margin, scale: traitCollection.displayScale > 0 ? traitCollection.displayScale : 2,
            controls: [searchButton.frame, zoomStack.frame, attribution.frame].filter { !$0.isEmpty },
            selected: selectedCourse, stopIndex: stopIndex,
            pin: stop.map { CGPoint(x: $0.mapX, y: $0.mapY) },
            label: stop.map { "\($0.code)  \($0.name)" } ?? "")
        generation += 1
        let token = generation
        rendering = true
        let painter = self.painter
        painter.queue.async { [weak self] in
            let out = painter.paint(job)
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    guard let self, token == self.generation else { return }
                    self.rendering = false
                    self.install(out.image, hits: out.hits, job: job)
                }
            }
        }
    }

    /// Test and snapshot hook: true while a requested redraw is still on
    /// the painter's queue.
    var isRendering: Bool { rendering || dirty }

    private func install(_ image: CGImage?, hits newHits: [Hit], job: SelectorMapPainter.Job) {
        let m = job.margin
        let extent = job.bounds.insetBy(dx: -m, dy: -m)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        canvas.contents = image
        canvas.contentsScale = job.scale
        canvas.transform = CATransform3DIdentity
        canvas.bounds = CGRect(origin: .zero, size: extent.size)
        canvas.anchorPoint = CGPoint(x: (job.focus.x + m) / extent.width, y: (job.focus.y + m) / extent.height)
        canvas.position = job.focus
        CATransaction.commit()
        rendered = (job.center, job.zoom, job.focus)
        hits = newHits
        // The camera may have moved while drawing (a pan started).
        if job.center != mapCenter || job.zoom != zoom { liveTransform() }
        if dirty { setNeedsLayout() }
    }

    /// Places the last image where the current camera would draw it:
    /// q' = f + s·(q − f) + (c₀ − c)·z with s = z / z₀, about the anchor f.
    private func liveTransform() {
        guard let r = rendered else { invalidate(); return }
        let s = zoom / r.zoom
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        canvas.position = CGPoint(x: r.focus.x + (r.center.x - mapCenter.x) * zoom,
                                  y: r.focus.y + (r.center.y - mapCenter.y) * zoom)
        canvas.transform = CATransform3DMakeScale(s, s, 1)
        CATransaction.commit()
    }

    override func safeAreaInsetsDidChange() {
        super.safeAreaInsetsDidChange()
        invalidate()
    }

    // MARK: Chrome (search pill, zoom column)

    private func styleChrome(_ v: UIView) {
        v.backgroundColor = Self.chrome
        v.layer.cornerRadius = 12
        v.layer.cornerCurve = .continuous
        v.layer.borderWidth = 1
        v.layer.borderColor = UIColor.white.withAlphaComponent(0.16).cgColor
        v.layer.shadowColor = UIColor.black.cgColor
        v.layer.shadowOpacity = 0.3
        v.layer.shadowRadius = 9
        v.layer.shadowOffset = CGSize(width: 0, height: 4)
    }

    private func buildChrome() {
        var cfg = UIButton.Configuration.plain()
        cfg.image = UIImage(systemName: "magnifyingglass")
        cfg.imagePadding = 10
        cfg.title = "역 이름 · 역번호 검색"
        cfg.baseForegroundColor = UIColor(red: 0xd0 / 255, green: 0xdb / 255, blue: 0xe9 / 255, alpha: 1)
        cfg.contentInsets = NSDirectionalEdgeInsets(top: 12, leading: 16, bottom: 12, trailing: 18)
        cfg.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { a in
            var a = a; a.font = UIFont.preferredFont(forTextStyle: .subheadline); return a
        }
        searchButton.configuration = cfg
        searchButton.accessibilityIdentifier = SelectorMapID.search
        searchButton.accessibilityLabel = "역 검색"
        searchButton.accessibilityHint = "역 이름, 역번호, 영문 역명으로 출발역을 찾습니다."
        searchButton.addAction(UIAction { [weak self] _ in self?.openSearch() }, for: .touchUpInside)
        styleChrome(searchButton)
        searchButton.translatesAutoresizingMaskIntoConstraints = false
        addSubview(searchButton)

        let items: [(UIButton, String, String, String, () -> Void)] = [
            (zoomInButton, "plus", "확대", SelectorMapID.zoomIn, { [weak self] in self?.zoom(by: 1.5) }),
            (zoomOutButton, "minus", "축소", SelectorMapID.zoomOut, { [weak self] in self?.zoom(by: 1 / 1.5) }),
            (locateButton, "location.viewfinder", "출발역으로 이동", SelectorMapID.locate, { [weak self] in self?.locate() }),
            (fitButton, "viewfinder", "선택 노선 전체 보기", SelectorMapID.fit, { [weak self] in self?.fit() }),
        ]
        zoomStack.axis = .vertical
        zoomStack.spacing = 1
        zoomStack.backgroundColor = UIColor.white.withAlphaComponent(0.1)
        zoomStack.translatesAutoresizingMaskIntoConstraints = false
        zoomStack.layer.cornerRadius = 12
        zoomStack.layer.cornerCurve = .continuous
        zoomStack.layer.borderWidth = 1
        zoomStack.layer.borderColor = UIColor.white.withAlphaComponent(0.16).cgColor
        zoomStack.clipsToBounds = true
        for (b, symbol, label, id, action) in items {
            var c = UIButton.Configuration.plain()
            c.image = UIImage(systemName: symbol, withConfiguration: UIImage.SymbolConfiguration(pointSize: 16, weight: .semibold))
            c.baseForegroundColor = .white
            b.configuration = c
            b.backgroundColor = UIColor(red: 0x19 / 255, green: 0x25 / 255, blue: 0x35 / 255, alpha: 1)
            b.accessibilityLabel = label
            b.accessibilityIdentifier = id
            b.largeContentTitle = label
            b.showsLargeContentViewer = true
            b.addInteraction(UILargeContentViewerInteraction())
            b.pointerStyleProvider = { _, effect, _ in UIPointerStyle(effect: effect) }
            b.addAction(UIAction { _ in action() }, for: .touchUpInside)
            NSLayoutConstraint.activate([b.widthAnchor.constraint(equalToConstant: 44), b.heightAnchor.constraint(equalToConstant: 44)])
            zoomStack.addArrangedSubview(b)
        }
        addSubview(zoomStack)

        attribution.text = "© OpenStreetMap contributors"
        attribution.font = .scaled(size: 10, maximum: 15)
        attribution.adjustsFontForContentSizeCategory = true
        attribution.textColor = UIColor(red: 0x9d / 255, green: 0xb0 / 255, blue: 0xc3 / 255, alpha: 1)
        attribution.backgroundColor = UIColor(red: 0x0e / 255, green: 0x18 / 255, blue: 0x25 / 255, alpha: 0.85)
        attribution.translatesAutoresizingMaskIntoConstraints = false
        attribution.isAccessibilityElement = false
        addSubview(attribution)

        addLayoutGuide(chromeGuide)
        let top = chromeGuide.topAnchor.constraint(equalTo: safeAreaLayoutGuide.topAnchor)
        let left = chromeGuide.leadingAnchor.constraint(equalTo: safeAreaLayoutGuide.leadingAnchor)
        let bottom = chromeGuide.bottomAnchor.constraint(equalTo: safeAreaLayoutGuide.bottomAnchor)
        let right = chromeGuide.trailingAnchor.constraint(equalTo: safeAreaLayoutGuide.trailingAnchor)
        guideConstraints = [top, left, bottom, right]
        NSLayoutConstraint.activate(guideConstraints + [
            searchButton.topAnchor.constraint(equalTo: chromeGuide.topAnchor, constant: 16),
            searchButton.leadingAnchor.constraint(equalTo: chromeGuide.leadingAnchor, constant: 16),
            searchButton.trailingAnchor.constraint(lessThanOrEqualTo: zoomStack.leadingAnchor, constant: -12),
            searchButton.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
            zoomStack.trailingAnchor.constraint(equalTo: chromeGuide.trailingAnchor, constant: -16),
            zoomStack.bottomAnchor.constraint(equalTo: chromeGuide.bottomAnchor, constant: -28),
            zoomStack.topAnchor.constraint(greaterThanOrEqualTo: chromeGuide.topAnchor, constant: 8),
            attribution.trailingAnchor.constraint(equalTo: trailingAnchor),
            attribution.bottomAnchor.constraint(equalTo: chromeGuide.bottomAnchor),
        ])
    }

    private let chromeGuide = UILayoutGuide()
    private var guideConstraints: [NSLayoutConstraint] = []

    override func updateConstraints() {
        if guideConstraints.count == 4 {
            guideConstraints[0].constant = chromeInsets.top
            guideConstraints[1].constant = chromeInsets.left
            guideConstraints[2].constant = -chromeInsets.bottom
            guideConstraints[3].constant = -chromeInsets.right
        }
        super.updateConstraints()
    }

    private func openSearch() {
        SeoulHaptics.shared.notch()
        if let onSearch { onSearch(); return }
        guard let host = nearestViewController else { return }
        let dir = selectedRoute?.dir ?? 1
        SelectorStationSearchController.present(from: host, anchor: searchButton, catalog: catalog, preferDir: dir) { [weak self] k, i in
            self?.pick(route: k, stop: i, recenter: true)
        }
    }

    private var nearestViewController: UIViewController? {
        var r: UIResponder? = self
        while let next = r?.next {
            if let vc = next as? UIViewController { return vc }
            r = next
        }
        return nil
    }

    /// Previews a station: moves the pin at once (the engine state follows)
    /// and tells the host. Never starts a trip.
    private func pick(route key: Int, stop: Int, recenter: Bool) {
        SeoulHaptics.shared.notch()
        routeKey = key
        stopIndex = stop
        if recenter { recenterOnSelection() }
        invalidate()
        onPick?(key, stop)
        UIAccessibility.post(notification: .announcement, argument: selectionText)
    }

    fileprivate var selectionText: String {
        guard let r = selectedRoute, let s = selectedStop else { return "선택 없음" }
        return "\(r.name) \(r.title), \(s.name) \(s.code) 출발"
    }

    // MARK: Gestures

    private let panGesture = UIPanGestureRecognizer()
    private let pinchGesture = UIPinchGestureRecognizer()
    private let tapGesture = UITapGestureRecognizer()
    private let doubleTapGesture = UITapGestureRecognizer()

    private func buildGestures() {
        panGesture.addTarget(self, action: #selector(handlePan(_:)))
        panGesture.maximumNumberOfTouches = 2
        panGesture.allowedScrollTypesMask = .continuous
        pinchGesture.addTarget(self, action: #selector(handlePinch(_:)))
        tapGesture.addTarget(self, action: #selector(handleTap(_:)))
        doubleTapGesture.addTarget(self, action: #selector(handleDoubleTap(_:)))
        doubleTapGesture.numberOfTapsRequired = 2
        // A single tap picks without waiting for a possible double tap only
        // when it lands on a station; the double tap zooms elsewhere.
        tapGesture.require(toFail: doubleTapGesture)
        panGesture.delegate = self
        pinchGesture.delegate = self
        [panGesture, pinchGesture, tapGesture, doubleTapGesture].forEach(addGestureRecognizer)
    }

    override func gestureRecognizerShouldBegin(_ g: UIGestureRecognizer) -> Bool {
        // A double tap on a station is two picks, not a zoom.
        if g === doubleTapGesture { return nearestHit(to: g.location(in: self)) == nil }
        return super.gestureRecognizerShouldBegin(g)
    }

    @objc private func handlePan(_ g: UIPanGestureRecognizer) {
        let t = g.translation(in: self)
        guard t != .zero else { return }
        mapCenter.x -= t.x / zoom
        mapCenter.y -= t.y / zoom
        g.setTranslation(.zero, in: self)
        followGesture(g)
    }

    @objc private func handlePinch(_ g: UIPinchGestureRecognizer) {
        if g.state == .changed || g.state == .began { zoomLive(g.scale, around: g.location(in: self)) }
        g.scale = 1
        followGesture(g)
    }

    /// Pinch steps move the cached image only; the full redraw follows at the end.
    private func zoomLive(_ factor: CGFloat, around p: CGPoint) {
        let next = Self.clampZoom(zoom * factor)
        let f = focus
        let shift = 1 / zoom - 1 / next
        mapCenter.x += (p.x - f.x) * shift
        mapCenter.y += (p.y - f.y) * shift
        zoom = next
    }

    /// While a finger is down the last rendered image is moved and scaled by
    /// the layer transform (no drawing); the map is redrawn once on release.
    private func followGesture(_ g: UIGestureRecognizer) {
        switch g.state {
        case .began, .changed:
            liveTransform()
        default:
            invalidate()
        }
    }

    private var gestureActive: Bool {
        [panGesture, pinchGesture].contains { $0.state == .began || $0.state == .changed }
    }

    @objc private func handleDoubleTap(_ g: UITapGestureRecognizer) {
        scale(1.8, around: g.location(in: self))
    }

    @objc private func handleTap(_ g: UITapGestureRecognizer) {
        guard let hit = nearestHit(to: g.location(in: self)) else { return }
        pickHit(hit)
    }

    /// Where a point of the installed image is on screen now.
    private func currentPoint(_ q: CGPoint) -> CGPoint {
        guard let r = rendered else { return q }
        let s = zoom / r.zoom
        return CGPoint(x: r.focus.x + (r.center.x - mapCenter.x) * zoom + s * (q.x - r.focus.x),
                       y: r.focus.y + (r.center.y - mapCenter.y) * zoom + s * (q.y - r.focus.y))
    }

    private func nearestHit(to p: CGPoint) -> Hit? {
        var best: Hit?
        var min: CGFloat = 23
        for h in hits {
            let q = currentPoint(h.point)
            let d = hypot(q.x - p.x, q.y - p.y)
            if d < min { min = d; best = h }
        }
        return best
    }

    private func pickHit(_ hit: Hit) {
        let course = model.courses[hit.course]
        let station = course.stations[hit.station]
        // Keep the direction within the same line family, as the web does.
        let current = selectedRoute
        let dir = current.map { SelectorNetworkMap.family($0.code) == course.family ? $0.dir : 1 } ?? 1
        guard let r = SelectorNetworkMap.resolve(catalog: catalog, code: course.code, stopIndex: station.index, preferDir: dir) else { return }
        pick(route: r.route, stop: r.stop, recenter: false)
    }

    // MARK: Accessibility

    /// Search, the adjustable selection, the selected service's departures,
    /// then the zoom column. Every element has a small frame of its own: an
    /// element spanning the map would win accessibility hit-testing over the
    /// buttons drawn on top (XCUITest then reports them as not hittable),
    /// and stops under a button are left out for the same reason (they stay
    /// reachable with the adjustable selection). Elements are reused between
    /// queries; their frames follow the camera.
    override var accessibilityElements: [Any]? {
        get {
            var out: [Any] = [searchButton, selectionElement]
            if let r = selectedRoute {
                if stopElementsRoute != r.key {
                    stopElementsRoute = r.key
                    stopElements = r.stops.filter(\.departure).map { s in
                        let e = StopElement(accessibilityContainer: self)
                        e.map = self
                        e.route = r.key
                        e.stop = s.index
                        e.point = CGPoint(x: s.mapX, y: s.mapY)
                        e.accessibilityLabel = "\(s.name) \(s.code)"
                        e.accessibilityIdentifier = SelectorMapID.stop(r.key, s.index)
                        e.accessibilityHint = "이 역을 출발역으로 고릅니다."
                        return e
                    }
                }
                for e in stopElements where e.stop != stopIndex {
                    let f = accessibilityFrame(around: e.point)
                    guard bounds.contains(f), !chromeFrames.contains(where: { $0.intersects(f) }) else { continue }
                    e.accessibilityTraits = .button
                    out.append(e)
                }
            }
            return out + zoomStack.arrangedSubviews
        }
        set {}
    }

    private var stopElementsRoute: Int?
    private var stopElements: [StopElement] = []

    private var chromeFrames: [CGRect] { [searchButton.frame, zoomStack.frame].filter { !$0.isEmpty } }

    /// 44 pt square around a map point (container space), current camera.
    fileprivate func accessibilityFrame(around world: CGPoint) -> CGRect {
        let p = screen(world)
        return CGRect(x: p.x - 22, y: p.y - 22, width: 44, height: 44)
    }

    /// The adjustable element sits on the departure pin; off screen or under
    /// a button it moves to the free middle of the map.
    fileprivate var selectionFrame: CGRect {
        let free = usableRect
        let fallback = CGRect(x: free.midX - 22, y: free.midY - 22, width: 44, height: 44)
        guard let s = selectedStop else { return fallback }
        let f = accessibilityFrame(around: CGPoint(x: s.mapX, y: s.mapY))
        return bounds.contains(f) && !chromeFrames.contains(where: { $0.intersects(f) }) ? f : fallback
    }

    fileprivate func step(_ delta: Int) {
        guard let r = selectedRoute else { return }
        let deps = r.stops.filter(\.departure)
        guard !deps.isEmpty else { return }
        let at = deps.firstIndex { $0.index == stopIndex } ?? 0
        let next = min(max(at + delta, 0), deps.count - 1)
        guard next != at else { return }
        pick(route: r.key, stop: deps[next].index, recenter: true)
    }

    fileprivate func activate(route: Int, stop: Int) { pick(route: route, stop: stop, recenter: false) }

    private final class SelectionElement: UIAccessibilityElement {
        weak var map: SelectorNetworkMapView?
        override var accessibilityIdentifier: String? { get { SelectorMapID.selection } set {} }
        override var accessibilityLabel: String? { get { "노선도 출발역" } set {} }
        override var accessibilityValue: String? { get { map?.selectionText } set {} }
        override var accessibilityHint: String? { get { "위아래로 쓸어 출발역을 바꿉니다." } set {} }
        override var accessibilityTraits: UIAccessibilityTraits { get { .adjustable } set {} }
        override var accessibilityFrameInContainerSpace: CGRect {
            get { map?.selectionFrame ?? .zero } set {}
        }
        override func accessibilityIncrement() { map?.step(1) }
        override func accessibilityDecrement() { map?.step(-1) }
    }

    private final class StopElement: UIAccessibilityElement {
        weak var map: SelectorNetworkMapView?
        var route = 0, stop = 0
        var point = CGPoint.zero
        override var accessibilityFrameInContainerSpace: CGRect {
            get { map?.accessibilityFrame(around: point) ?? .zero } set {}
        }
        override func accessibilityActivate() -> Bool { map?.activate(route: route, stop: stop); return true }
    }
}

extension SelectorNetworkMapView: UIGestureRecognizerDelegate {
    func gestureRecognizer(_ g: UIGestureRecognizer, shouldRecognizeSimultaneouslyWith other: UIGestureRecognizer) -> Bool {
        (g === panGesture && other === pinchGesture) || (g === pinchGesture && other === panGesture)
    }

    func gestureRecognizer(_ g: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
        // Buttons over the map keep their own touches.
        !(touch.view is UIControl)
    }
}

/// Full-screen map for compact widths (phones), opened from the selector:
/// the same map with a 완료 button. Picking only previews; 완료 or a swipe
/// down returns to the selector, where the trip is started.
final class SelectorNetworkMapController: UIViewController {
    let map: SelectorNetworkMapView
    private let done = UIButton(type: .system)

    init(catalog: EngineCatalog, routeKey: Int?, stop: Int?, onPick: @escaping (Int, Int) -> Void) {
        map = SelectorNetworkMapView(catalog: catalog)
        super.init(nibName: nil, bundle: nil)
        map.onPick = onPick
        if let routeKey, let stop { map.select(routeKey: routeKey, stop: stop, recenter: true) }
        modalPresentationStyle = .fullScreen
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    static let doneID = "seoul.netmap.done"

    override func viewDidLoad() {
        super.viewDidLoad()
        view.accessibilityIdentifier = "seoul.netmap.page"
        map.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(map)
        var cfg = UIButton.Configuration.filled()
        cfg.title = "완료"
        cfg.baseBackgroundColor = UIColor(red: 0xd9 / 255, green: 0xfc / 255, blue: 0x65 / 255, alpha: 1)
        cfg.baseForegroundColor = .black
        cfg.cornerStyle = .large
        cfg.contentInsets = NSDirectionalEdgeInsets(top: 11, leading: 18, bottom: 11, trailing: 18)
        done.configuration = cfg
        done.accessibilityIdentifier = Self.doneID
        done.accessibilityLabel = "노선도 닫고 운행 선택으로"
        done.translatesAutoresizingMaskIntoConstraints = false
        done.addAction(UIAction { [weak self] _ in self?.dismiss(animated: true) }, for: .touchUpInside)
        view.addSubview(done)
        NSLayoutConstraint.activate([
            map.topAnchor.constraint(equalTo: view.topAnchor),
            map.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            map.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            map.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            done.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 16),
            done.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor, constant: -16),
            done.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
        ])
    }

    override var keyCommands: [UIKeyCommand]? {
        [UIKeyCommand(title: "닫기", action: #selector(close), input: UIKeyCommand.inputEscape)]
    }

    override var prefersHomeIndicatorAutoHidden: Bool { true }

    @objc private func close() { dismiss(animated: true) }
    override func accessibilityPerformEscape() -> Bool { dismiss(animated: true); return true }
}

/// Background of the web map (public/data/seoul-map.json, bundled as
/// data/seoul-map.json): minor roads, major roads, waterways and the Han,
/// drawn under the lines with the web's widths and colours. Parsed once off
/// the main thread; each layer is binned into square tiles so a zoomed-in
/// map strokes only the tiles on screen. Immutable after loading.
final class SelectorRoadLayers: @unchecked Sendable {
    private struct Tile { let bounds: CGRect; let path: CGPath }
    /// layers[layer][level]: tiles at each detail level (see `tolerances`).
    private let layers: [[[Tile]]]

    /// Vertex spacing (map metres) of each detail level. A level is used
    /// while its spacing stays under `maxGap` points on screen, so the
    /// network overview strokes a fraction of the vertices.
    private static let tolerances: [CGFloat] = [0, 12, 40, 160, 640]
    private static let maxGap: CGFloat = 0.8

    static var tolerancesForLines: [CGFloat] { tolerances }

    static func level(zoom z: CGFloat) -> Int {
        tolerances.lastIndex { $0 * z <= maxGap } ?? 0
    }

    @MainActor static private(set) var shared: SelectorRoadLayers?
    @MainActor private static var waiting: [() -> Void] = []
    @MainActor private static var started = false

    /// Web colours (#1b2a39, #223343, #1d405e, #1b435f) and widths in points:
    /// fixed for roads, scaled with the map for waterways and the river.
    private static let colors: [CGColor] = [0x1b2a39, 0x223343, 0x1d405e, 0x1b435f].map { v in
        UIColor(red: CGFloat((v >> 16) & 0xff) / 255, green: CGFloat((v >> 8) & 0xff) / 255, blue: CGFloat(v & 0xff) / 255, alpha: 1).cgColor
    }
    private static func width(layer: Int, zoom z: CGFloat) -> CGFloat {
        switch layer {
        case 0: return 0.8
        case 1: return 1.55
        case 2: return max(2, z * 68)
        default: return max(4, z * 810)
        }
    }

    /// Tile side in map metres.
    private static let tile: CGFloat = 4000

    private init(layers: [[[Tile]]]) { self.layers = layers }

    /// Starts loading once; `done` runs on the main thread when it finishes
    /// (also when the file is missing, in which case `shared` stays nil and
    /// the map simply has no background).
    @MainActor static func load(_ done: @escaping () -> Void) {
        waiting.append(done)
        guard !started else { return }
        started = true
        let url = Bundle.main.url(forResource: "seoul-map", withExtension: "json", subdirectory: "data")
        DispatchQueue.global(qos: .utility).async {
            let parsed = url.flatMap { try? Data(contentsOf: $0, options: .mappedIfSafe) }.flatMap(Self.parse)
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    shared = parsed
                    let callbacks = waiting
                    waiting = []
                    callbacks.forEach { $0() }
                }
            }
        }
    }

    private static func parse(_ data: Data) -> SelectorRoadLayers? {
        guard let raw = try? JSONSerialization.jsonObject(with: data) as? [[[[NSNumber]]]] else { return nil }
        let layers: [[[Tile]]] = raw.enumerated().map { layer, lines in
            let polylines = lines.map { line in
                line.compactMap { p -> CGPoint? in
                    p.count >= 2 ? CGPoint(x: p[0].doubleValue, y: p[1].doubleValue) : nil
                }
            }
            return tolerances.map { tol in tiles(polylines.compactMap { decimate($0, tol, dropSmall: layer < 2) }) }
        }
        return layers.count == 4 ? SelectorRoadLayers(layers: layers) : nil
    }

    /// Drops vertices closer than `tol` to the last kept one (ends kept);
    /// with `dropSmall`, a road shorter than `tol` overall disappears.
    static func decimate(_ pts: [CGPoint], _ tol: CGFloat, dropSmall: Bool) -> [CGPoint]? {
        guard pts.count > 1 else { return nil }
        guard tol > 0 else { return pts }
        var out = [pts[0]]
        for p in pts.dropFirst().dropLast() where hypot(p.x - out[out.count - 1].x, p.y - out[out.count - 1].y) >= tol {
            out.append(p)
        }
        out.append(pts[pts.count - 1])
        if dropSmall {
            let xs = pts.map(\.x), ys = pts.map(\.y)
            if (xs.max()! - xs.min()!) < tol && (ys.max()! - ys.min()!) < tol { return nil }
        }
        return out
    }

    private static func tiles(_ polylines: [[CGPoint]]) -> [Tile] {
        var bins: [Int64: CGMutablePath] = [:]
        for pts in polylines {
            // A polyline goes to the tile of its first point; tiles are
            // culled with their path's real bounds, so a long line that
            // leaves its tile is still drawn when any of it is visible.
            let key = Int64(floor(pts[0].x / tile)) << 32 ^ Int64(floor(pts[0].y / tile)) & 0xffff_ffff
            let path = bins[key] ?? CGMutablePath()
            path.move(to: pts[0])
            for p in pts.dropFirst() { path.addLine(to: p) }
            bins[key] = path
        }
        return bins.values.map { Tile(bounds: $0.boundingBoxOfPath, path: $0.copy() ?? $0) }
    }

    /// Strokes the visible tiles; `ctx` is already in map metres.
    func draw(in ctx: CGContext, world: CGRect, zoom z: CGFloat) {
        let level = Self.level(zoom: z)
        for (i, levels) in layers.enumerated() {
            let tiles = levels[min(level, levels.count - 1)]
            ctx.setStrokeColor(Self.colors[min(i, 3)])
            // Thin roads: bevel joins and butt caps stroke ~3× faster and
            // look the same at under 2 pt; waterways and the Han stay round.
            ctx.setLineJoin(i < 2 ? .bevel : .round)
            ctx.setLineCap(i < 2 ? .butt : .round)
            let width = Self.width(layer: i, zoom: z) / z
            ctx.setLineWidth(width)
            let view = world.insetBy(dx: -width, dy: -width)
            for t in tiles where t.bounds.intersects(view) {
                ctx.addPath(t.path)
            }
            ctx.strokePath()
        }
    }
}

/// Draws the map off the main thread. Every input is captured in a `Job`
/// on the main thread; the painter is used only on its serial queue, where
/// it keeps the laid-out station names between redraws.
private final class SelectorMapPainter: @unchecked Sendable {
    struct Job: @unchecked Sendable {
        let model: SelectorNetworkMap
        let roads: SelectorRoadLayers?
        let center: CGPoint
        let zoom: CGFloat
        let focus: CGPoint
        let bounds: CGRect
        let margin: CGFloat
        let scale: CGFloat
        let controls: [CGRect]
        let selected: Int?
        let stopIndex: Int?
        /// Departure pin in map metres and its callout ("135  용산").
        let pin: CGPoint?
        let label: String
    }
    typealias Hit = SelectorNetworkMapView.Hit

    let queue = DispatchQueue(label: "seoul.netmap.render", qos: .userInitiated)

    func paint(_ job: Job) -> (image: CGImage?, hits: [Hit]) {
        let m = job.margin
        let extent = job.bounds.insetBy(dx: -m, dy: -m)
        let format = UIGraphicsImageRendererFormat.preferred()
        format.scale = job.scale
        format.opaque = true
        var hits: [Hit] = []
        let image = UIGraphicsImageRenderer(size: extent.size, format: format).image { c in
            c.cgContext.translateBy(x: m, y: m)
            hits = drawMap(job, in: c.cgContext, extent: extent)
        }
        return (image.cgImage, hits)
    }

    
    /// Draws the map in view coordinates; `extent` (the view plus the cache
    /// margin) bounds markers and names, the view itself the callout.
    /// Returns the station markers drawn (tap targets).
    private func drawMap(_ job: Job, in ctx: CGContext, extent: CGRect) -> [Hit] {
        let bounds = job.bounds, w = bounds.width, h = bounds.height, z = job.zoom
        let model = job.model, mapCenter = job.center, stopIndex = job.stopIndex
        ctx.setFillColor(Palette.background.cgColor)
        ctx.fill(extent)

        let sel = job.selected
        let selFamily = sel.map { model.courses[$0].family }
        func related(_ i: Int) -> Bool { selFamily != nil && model.courses[i].family == selFamily }

        // Draw order: unrelated, then the selected family, then the selection.
        var order = model.courses.indices.filter { $0 != sel && model.courses[$0].code != "K9X" }
        order.sort { (related($0) ? 1 : 0) < (related($1) ? 1 : 0) }
        if let sel { order.append(sel) }

        let f = job.focus
        func screen(_ p: CGPoint) -> CGPoint { CGPoint(x: (p.x - mapCenter.x) * z + f.x, y: (p.y - mapCenter.y) * z + f.y) }
        ctx.saveGState()
        ctx.translateBy(x: f.x - mapCenter.x * z, y: f.y - mapCenter.y * z)
        ctx.scaleBy(x: z, y: z)
        ctx.setLineJoin(.round)
        ctx.setLineCap(.round)
        let world = CGRect(x: mapCenter.x + (extent.minX - f.x) / z, y: mapCenter.y + (extent.minY - f.y) / z,
                           width: extent.width / z, height: extent.height / z).insetBy(dx: -40 / z, dy: -40 / z)
        job.roads?.draw(in: ctx, world: world, zoom: z)
        let lod = SelectorRoadLayers.level(zoom: z)
        for i in order {
            let c = model.courses[i]
            guard c.bounds.isNull || c.bounds.intersects(world) else { continue }
            let active = i == sel
            let path = c.paths[min(lod, c.paths.count - 1)]
            ctx.addPath(path)
            ctx.setStrokeColor(Palette.casing.cgColor)
            ctx.setLineWidth((active ? 9 : 5) / z)
            ctx.strokePath()
            ctx.addPath(path)
            ctx.setStrokeColor(c.color.withAlphaComponent(active ? 1 : related(i) ? 0.86 : 0.67).cgColor)
            ctx.setLineWidth((active ? 5.4 : related(i) ? 3.5 : 2.65) / z)
            ctx.strokePath()
        }
        ctx.restoreGState()

        // Station markers (merged by name where they overlap).
        let controls = job.controls
        var occupied = controls
        var newHits: [Hit] = []
        var names: [String: [CGPoint]] = [:]
        let pin = job.pin.map(screen)
        if let pin { occupied.append(CGRect(x: pin.x - 13, y: pin.y - 13, width: 26, height: 26)) }
        for i in order.reversed() {
            let c = model.courses[i]
            for (j, s) in c.stations.enumerated() {
                let p = screen(s.point)
                if !extent.contains(p) { continue }
                if !related(i) && z < 0.016 && j % 5 != 0 { continue }
                var nearby = names[s.name] ?? []
                if nearby.contains(where: { hypot($0.x - p.x, $0.y - p.y) < 10 }) { continue }
                nearby.append(p); names[s.name] = nearby
                newHits.append(Hit(course: i, station: j, point: p))
                if related(i) { occupied.append(CGRect(x: p.x - 6, y: p.y - 6, width: 12, height: 12)) }
            }
        }

        // Callout placement: the side with the fewest markers and controls.
        let label = job.label
        let callout = text(label, Self.calloutFont)
        let calloutWidth = callout.width + 32
        var box = CGRect.zero, arrow = CGPoint(x: 0, y: -1)
        if let pin, !label.isEmpty {
            var best = CGFloat.infinity
            for (u, v) in [(0.0, -1.0), (0.0, 1.0), (1.0, 0.0), (-1.0, 0.0)] as [(CGFloat, CGFloat)] {
                let r = CGRect(x: pin.x - calloutWidth / 2 + u * (calloutWidth / 2 + 26), y: pin.y - 18 + v * 44, width: calloutWidth, height: 36)
                var score: CGFloat = r.minX < 0 || r.minY < 0 || r.maxX > w || r.maxY > h ? 1000 : 0
                if controls.contains(where: { $0.intersects(r) }) { score += 500 }
                for hit in newHits where r.insetBy(dx: -7, dy: -7).contains(hit.point) { score += related(hit.course) ? 10 : 1 }
                if score < best { best = score; box = r; arrow = CGPoint(x: u, y: v) }
                if score == 0 { break }
            }
            occupied.append(box)
        }

        for hit in newHits {
            let c = model.courses[hit.course]
            let active = hit.course == sel, branch = related(hit.course)
            let p = hit.point
            let r: CGFloat = active ? 4.8 : branch ? 3.8 : 2.8
            let dot = CGRect(x: p.x - r, y: p.y - r, width: r * 2, height: r * 2)
            ctx.setFillColor((active ? UIColor.white : Palette.markerFill).cgColor)
            ctx.fillEllipse(in: dot)
            ctx.setStrokeColor(c.color.cgColor)
            ctx.setLineWidth(active ? 2.3 : 1.5)
            ctx.strokeEllipse(in: dot)
            let station = c.stations[hit.station]
            if active && station.index == stopIndex { continue }
            if z < 0.021 && !branch { continue }
            let name = text(station.name, active ? Self.activeFont : branch ? Self.branchFont : Self.otherFont)
            let size = CGSize(width: name.width, height: 19)
            var places = [CGPoint(x: p.x + 9, y: p.y - 9), CGPoint(x: p.x - 9 - size.width, y: p.y - 9)]
            if branch { places += [CGPoint(x: p.x - size.width / 2, y: p.y + 9), CGPoint(x: p.x - size.width / 2, y: p.y - 28)] }
            for o in places {
                let r = CGRect(x: o.x, y: o.y, width: size.width, height: 19)
                // Inside the view, or wholly in the cache margin: never cut by the view edge.
                if !extent.insetBy(dx: 2, dy: 0).contains(r) || r.intersects(bounds) && !bounds.insetBy(dx: 2, dy: 0).contains(r) { continue }
                if occupied.contains(where: { $0.insetBy(dx: -3, dy: 0).intersects(r) }) { continue }
                occupied.append(r)
                let color = active ? UIColor.white : branch ? UIColor(red: 0xe3 / 255, green: 0xec / 255, blue: 0xfa / 255, alpha: 1)
                    : UIColor(red: 0xb5 / 255, green: 0xc6 / 255, blue: 0xd5 / 255, alpha: 1)
                draw(name.line, baseline: CGPoint(x: o.x, y: o.y + 14), in: ctx, color: color, halo: Palette.halo)
                break
            }
        }

        if let pin, let c = sel.map({ model.courses[$0] }) {
            let disc = CGRect(x: pin.x - 11, y: pin.y - 11, width: 22, height: 22)
            ctx.setFillColor(c.color.cgColor)
            ctx.fillEllipse(in: disc)
            ctx.setStrokeColor(UIColor.white.cgColor)
            ctx.setLineWidth(3)
            ctx.strokeEllipse(in: disc)
            if !label.isEmpty {
                UIColor.white.setFill()
                UIBezierPath(roundedRect: box, cornerRadius: 10).fill()
                let dx = arrow.x, dy = arrow.y
                let tri = UIBezierPath()
                tri.move(to: CGPoint(x: pin.x + 27 * dx - 7 * dy, y: pin.y + 27 * dy + 7 * dx))
                tri.addLine(to: CGPoint(x: pin.x + 19 * dx, y: pin.y + 19 * dy))
                tri.addLine(to: CGPoint(x: pin.x + 27 * dx + 7 * dy, y: pin.y + 27 * dy - 7 * dx))
                tri.close()
                tri.fill()
                draw(callout.line, baseline: CGPoint(x: box.minX + 16, y: box.minY + 23), in: ctx, color: Palette.calloutText, halo: nil)
            }
        }
        return newHits
    }

    // Station names repeat on every redraw: their laid-out lines are kept.
    private static let activeFont = UIFont.systemFont(ofSize: 13, weight: .bold)
    private static let branchFont = UIFont.systemFont(ofSize: 12, weight: .bold)
    private static let otherFont = UIFont.systemFont(ofSize: 12, weight: .regular)
    private static let calloutFont = UIFont.systemFont(ofSize: 15, weight: .bold)
    private var textCache: [String: (line: CTLine, width: CGFloat)] = [:]

    private func text(_ string: String, _ font: UIFont) -> (line: CTLine, width: CGFloat) {
        let key = "\(font.pointSize)\(font.fontName)\u{1}\(string)"
        if let hit = textCache[key] { return hit }
        let attributed = NSAttributedString(string: string, attributes: [
            .font: font,
            NSAttributedString.Key(kCTForegroundColorFromContextAttributeName as String): true,
        ])
        let line = CTLineCreateWithAttributedString(attributed)
        let entry = (line, CGFloat(CTLineGetTypographicBounds(line, nil, nil, nil)))
        textCache[key] = entry
        return entry
    }

    /// Draws a laid-out line at its baseline (the web's fillText y), with the
    /// web's 3 pt dark halo (strokeText) under it when `halo` is given.
    private func draw(_ line: CTLine, baseline p: CGPoint, in ctx: CGContext, color: UIColor, halo: UIColor?) {
        ctx.saveGState()
        ctx.textMatrix = CGAffineTransform(scaleX: 1, y: -1)
        if let halo {
            ctx.setTextDrawingMode(.stroke)
            ctx.setLineWidth(3)
            ctx.setLineJoin(.round)
            ctx.setStrokeColor(halo.cgColor)
            ctx.textPosition = p
            CTLineDraw(line, ctx)
        }
        ctx.setTextDrawingMode(.fill)
        ctx.setFillColor(color.cgColor)
        ctx.textPosition = p
        CTLineDraw(line, ctx)
        ctx.restoreGState()
    }

}
