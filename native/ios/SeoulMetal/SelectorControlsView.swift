import UIKit

/// Native trip selector, laid out like the Korean Seoul web page
/// (src/seoul/main.ts, style.css): a dark navy aside with the nine line
/// circles, the regional-line menu, the vehicle card, service / departure
/// menus, both directions and the summary, then departure time, the quick
/// steppers and the sticky 운행 복귀 / 직접 운전 actions.
///
/// - Wide (iPad, ≥ 700 × 500 pt): the aside is full height on the left and
///   the interactive network map (SelectorNetworkMapView) fills the right.
/// - Compact (phones, narrow iPad windows): the same aside as a scrolling
///   panel, at the bottom in portrait and on the left in landscape; the map
///   opens through 노선도 and station search through 역 검색.
///
/// Every control previews only; the engine starts a run on 직접 운전 alone
/// (Enter, like macOS). Time entry uses an in-app digit pad.
final class SelectorControlsView: PassthroughView {
    override var occupiedViews: [UIView] {
        var v: [UIView] = [aside]
        if wide { v.append(topBar) }
        if wide, let m = networkMap, m.superview != nil { v.append(mapHost) }
        if !pad.isHidden { v.append(pad) }
        return v
    }

    private let bridge: EngineBridge
    let selection: RouteSelection

    private let routePrev = ControlButton(title: "이전 계통", symbol: "chevron.left", id: AccessibilityID.Menu.routePrev)
    private let routeNext = ControlButton(title: "다음 계통", symbol: "chevron.right", id: AccessibilityID.Menu.routeNext)
    private let direction = ControlButton(title: "방향", symbol: "arrow.left.arrow.right", id: AccessibilityID.Menu.direction, accessibilityLabel: "반대 방향")
    private let stationUp = ControlButton(title: "이전역", symbol: "chevron.up", id: AccessibilityID.Menu.stationUp)
    private let stationDown = ControlButton(title: "다음역", symbol: "chevron.down", id: AccessibilityID.Menu.stationDown)
    private let hourDown = ControlButton(title: "−1시간", symbol: nil, id: AccessibilityID.Menu.hourDown, accessibilityLabel: "한 시간 앞으로")
    private let hourUp = ControlButton(title: "+1시간", symbol: nil, id: AccessibilityID.Menu.hourUp, accessibilityLabel: "한 시간 뒤로")
    private let minuteDown = ControlButton(title: "−1분", symbol: nil, id: AccessibilityID.Menu.minuteDown, accessibilityLabel: "1분 앞으로")
    private let minuteUp = ControlButton(title: "+1분", symbol: nil, id: AccessibilityID.Menu.minuteUp, accessibilityLabel: "1분 뒤로")
    private let timeButton = ControlButton(title: "12:00", symbol: "clock", id: AccessibilityID.Menu.time, accessibilityLabel: "출발 시각 입력")
    private let follow = ControlButton(title: "따라보기", symbol: "scope", id: AccessibilityID.Menu.follow, accessibilityLabel: "시선 따라보기")
    private let map = ControlButton(title: "노선도", symbol: "map", id: AccessibilityID.Menu.map)
    private let search = ControlButton(title: "역 검색", symbol: "magnifyingglass", id: AccessibilityID.Menu.search, accessibilityLabel: "역 이름 · 역번호 검색")
    private let netmap = ControlButton(title: "지도", symbol: "map.circle", id: AccessibilityID.Menu.netmap, accessibilityLabel: "수도권 전철 지도에서 역 고르기")
    private let mute = ControlButton(title: nil, symbol: "speaker.wave.2", id: AccessibilityID.Menu.mute, accessibilityLabel: "음소거")
    private let settings = ControlButton(title: nil, symbol: "gearshape", id: AccessibilityID.Menu.settings, accessibilityLabel: "설정")
    private let close = SelectorButton(role: .secondary, title: "운행 복귀", symbol: "play.fill", id: AccessibilityID.Menu.close, accessibilityLabel: "운행 선택 닫고 운전 계속")
    private let start = SelectorButton(role: .lime, title: "직접 운전", symbol: "gauge.with.dots.needle.67percent", id: AccessibilityID.Menu.start, accessibilityLabel: "새 운행 시작")
    private lazy var strip = StationStrip(bridge: bridge, idPrefix: "seoul.menu.station.")
    private lazy var routePanel = SelectorRoutePanel(selection: selection)

    /// The aside: header, scrolling form, sticky actions.
    private let aside = UIView()
    private let header = UIStackView()
    /// Wide: full-width top bar behind the header (web .s-top).
    private let topBar = UIView()
    private let appName = UILabel()
    private let subtitle = UILabel()
    private let scroll = FittingScrollView()
    private let content = UIStackView()
    private let actions = UIStackView()
    /// Right-hand map area on wide layouts (seoul.menu.mapHost).
    private let mapHost = UIView()
    private var networkMap: SelectorNetworkMapView?
    /// Route/stop the map last showed: any change recentres it, so a far
    /// departure picked from the menu is brought into view.
    private var mapTarget: [Int]?

    private let pad = OverlayStyle.panel()
    var onSettings: (() -> Void)?
    /// First launch: Esc/Tab cannot dismiss the selector, so no "close".
    var startup = true { didSet { if startup != oldValue { close.isHidden = startup } } }

    private var wide = false
    private var landscapeCompact = false
    /// Wide window that can afford an aside holding nine 44 pt line circles
    /// on one row (9 × 44 + 2 × 16 inset = 428 pt).
    private var roomy = false
    private var asideMin: NSLayoutConstraint!
    private var asideMax: NSLayoutConstraint!
    private var wideConstraints: [NSLayoutConstraint] = []
    private var portraitConstraints: [NSLayoutConstraint] = []
    private var landscapeConstraints: [NSLayoutConstraint] = []
    private var padWide: [NSLayoutConstraint] = []
    private var padCompact: [NSLayoutConstraint] = []
    private var configured = false

    init(bridge: EngineBridge) {
        self.bridge = bridge
        selection = RouteSelection(bridge: bridge)
        super.init(frame: .zero)
        accessibilityIdentifier = AccessibilityID.Menu.root
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.updateAppName()
        }

        let taps: [(ControlButton, HIDKey)] = [
            (routePrev, .arrowLeft), (routeNext, .arrowRight), (direction, .v),
            (follow, .y), (map, .g),
        ]
        for (b, k) in taps { b.onTap = { [weak self] in self?.bridge.tap(k) } }
        close.onTap = { [weak self] in self?.bridge.tap(.escape) }
        // Steppers: the engine repeats a held arrow / H J K L like macOS.
        let holds: [(ControlButton, HIDKey)] = [
            (stationUp, .arrowUp), (stationDown, .arrowDown),
            (hourDown, .h), (hourUp, .j), (minuteDown, .k), (minuteUp, .l),
        ]
        for (b, k) in holds {
            b.repeats = true
            b.onHold = { [weak self] d in self?.bridge.key(k, pressed: d) }
        }
        start.onTap = { [weak self] in
            guard let self, self.start.isEnabled else { return }
            SeoulHaptics.shared.notch()
            self.pad.isHidden = true
            self.padDigits = ""
            self.bridge.tap(.enter)
        }
        timeButton.onTap = { [weak self] in self?.togglePad() }
        // The engine's selector ignores M (macOS has no mute there), so the
        // button uses the same path as the settings sheet's mute switch.
        mute.onTap = { [weak self] in
            guard let self else { return }
            let next = !self.engineMuted
            SeoulSettingsStore.shared.update { $0.muted = next }
        }
        follow.accessibilityHint = "켜면 운전 중 화면을 누른 곳을 바라봅니다."
        settings.onTap = { [weak self] in self?.onSettings?() }
        search.onTap = { [weak self] in self?.openSearch() }
        netmap.onTap = { [weak self] in self?.openNetworkMap() }
        for b in [follow, mute, timeButton] { b.activeTint = SelectorTheme.limeText }

        selection.onChange = { [weak self] in self?.selectionChanged() }

        buildAside()
        buildPad()
        close.isHidden = startup
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    // MARK: Layout

    private func buildAside() {
        aside.translatesAutoresizingMaskIntoConstraints = false
        aside.backgroundColor = SelectorTheme.background
        aside.layer.cornerCurve = .continuous
        aside.clipsToBounds = true
        aside.layer.borderColor = SelectorTheme.edge.cgColor
        aside.layer.borderWidth = 1
        addSubview(aside)

        mapHost.translatesAutoresizingMaskIntoConstraints = false
        mapHost.accessibilityIdentifier = AccessibilityID.Menu.mapHost
        mapHost.isHidden = true
        mapHost.backgroundColor = SelectorTheme.rgb(0x0e1621)
        addSubview(mapHost)

        // Header (web .s-top): lime tile, title, mute, settings.
        let tile = UIImageView(image: UIImage(systemName: "tram.fill"))
        tile.contentMode = .center
        tile.tintColor = SelectorTheme.rgb(0x182612)
        tile.backgroundColor = SelectorTheme.lime
        tile.layer.cornerRadius = 11
        tile.layer.cornerCurve = .continuous
        tile.translatesAutoresizingMaskIntoConstraints = false
        tile.widthAnchor.constraint(equalToConstant: 36).isActive = true
        tile.heightAnchor.constraint(equalToConstant: 36).isActive = true
        tile.isAccessibilityElement = false
        let name = appName
        name.text = "서울 지하철 시뮬레이터"
        name.font = SelectorTheme.font(.headline, .heavy)
        name.adjustsFontForContentSizeCategory = true
        name.textColor = .white
        name.numberOfLines = 0
        name.accessibilityTraits = .header
        subtitle.text = "SEOUL SUBWAY SIMULATOR"
        subtitle.font = .scaled(size: 9, weight: .semibold, maximum: 14)
        subtitle.adjustsFontForContentSizeCategory = true
        subtitle.textColor = SelectorTheme.rgb(0x93a6ba)
        subtitle.isAccessibilityElement = false
        let titles = UIStackView([name, subtitle], axis: .vertical, spacing: 2)
        titles.distribution = .fill
        titles.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        // ControlButton has no intrinsic size, so hugging cannot keep it
        // small: mute and settings are square (≥ 44 pt from ControlButton)
        // and a flexible spacer takes the rest of the bar.
        for b in [mute, settings] {
            b.widthAnchor.constraint(equalTo: b.heightAnchor).isActive = true
        }
        let spacer = UIView()
        spacer.setContentHuggingPriority(UILayoutPriority(1), for: .horizontal)
        spacer.setContentCompressionResistancePriority(UILayoutPriority(1), for: .horizontal)
        spacer.isAccessibilityElement = false
        header.addArrangedSubview(tile)
        header.addArrangedSubview(titles)
        header.addArrangedSubview(spacer)
        header.addArrangedSubview(mute)
        header.addArrangedSubview(settings)
        header.axis = .horizontal
        header.spacing = 10
        header.alignment = .center
        header.translatesAutoresizingMaskIntoConstraints = false
        topBar.translatesAutoresizingMaskIntoConstraints = false
        topBar.backgroundColor = SelectorTheme.header
        let topEdge = UIView()
        topEdge.backgroundColor = SelectorTheme.edge
        topEdge.translatesAutoresizingMaskIntoConstraints = false
        topBar.addSubview(topEdge)
        NSLayoutConstraint.activate([
            topEdge.leadingAnchor.constraint(equalTo: topBar.leadingAnchor),
            topEdge.trailingAnchor.constraint(equalTo: topBar.trailingAnchor),
            topEdge.bottomAnchor.constraint(equalTo: topBar.bottomAnchor),
            topEdge.heightAnchor.constraint(equalToConstant: 1),
        ])
        topBar.isHidden = true
        addSubview(topBar)
        // The header lives in this view so it can sit in the wide top bar or
        // at the top of the compact panel.
        addSubview(header)

        // Scrolling form.
        let timeRows = AdaptiveButtonRows([[hourDown, hourUp], [timeButton], [minuteDown, minuteUp]])
        let quick = AdaptiveButtonRows([[routePrev, direction, routeNext], [stationUp, stationDown]], maxColumns: 3)
        let tools = AdaptiveButtonRows([[search], [netmap], [map], [follow]], maxColumns: 4)
        let departTime = UIStackView([SelectorTheme.caption("출발 시각"), timeRows], axis: .vertical, spacing: 8)
        let quickBox = UIStackView([SelectorTheme.caption("빠른 조정"), quick], axis: .vertical, spacing: 8)
        // The UIStackView(_:axis:spacing:) helper defaults to .fillEqually;
        // these stacks size by content (.fill).
        for s in [departTime, quickBox] { s.distribution = .fill }
        for v in [routePanel, departTime, quickBox, tools] as [UIView] { content.addArrangedSubview(v) }
        content.axis = .vertical
        content.spacing = 16
        content.alignment = .fill
        content.translatesAutoresizingMaskIntoConstraints = false
        OverlayStyle.markWrapsFreely(timeRows)
        OverlayStyle.markWrapsFreely(quick)
        OverlayStyle.markWrapsFreely(tools)
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.alwaysBounceVertical = false
        scroll.indicatorStyle = .white
        scroll.keyboardDismissMode = .interactive
        scroll.addSubview(content)
        aside.addSubview(scroll)

        // Sticky footer (web .s-actions): the departure-station strip and
        // 운행 복귀 / 직접 운전 are never scrolled away, so a real station
        // button and the start are reachable at once on every layout.
        let buttons = UIStackView([close, start], axis: .horizontal, spacing: 9)
        buttons.distribution = .fillEqually
        actions.addArrangedSubview(strip)
        actions.addArrangedSubview(buttons)
        actions.axis = .vertical
        actions.spacing = 8
        actions.alignment = .fill
        actions.translatesAutoresizingMaskIntoConstraints = false
        let rule = UIView()
        rule.backgroundColor = SelectorTheme.edge
        rule.translatesAutoresizingMaskIntoConstraints = false
        aside.addSubview(rule)
        aside.addSubview(actions)

        // Below every label's compression resistance and hugging (250/750):
        // the scroll view follows its content when there is room (compact
        // sheet), but a full-height aside never stretches or squeezes the
        // form to match it (iPad build squashed the vehicle card and
        // stretched the menu fields while this was .defaultHigh).
        let fit = scroll.heightAnchor.constraint(equalTo: content.heightAnchor, constant: 4)
        fit.priority = UILayoutPriority(249)
        let safe = safeAreaLayoutGuide
        // Content columns follow the aside but stay inside the safe area.
        // The scroll view runs edge to edge (pad 0) and its content insets
        // itself 16 pt, so its safe-area floor is the safe edge itself: a
        // +8 floor contradicted the 0 pt pin on iPad (safe inset 0), which
        // then broke and let the form shrink to a 168 pt column.
        func columns(_ v: UIView, _ pad: CGFloat, safeGap: CGFloat = 8) -> [NSLayoutConstraint] {
            [v.leadingAnchor.constraint(greaterThanOrEqualTo: aside.leadingAnchor, constant: pad),
             v.leadingAnchor.constraint(greaterThanOrEqualTo: safe.leadingAnchor, constant: safeGap),
             v.leadingAnchor.constraint(equalTo: aside.leadingAnchor, constant: pad)
                .withPriority(safeGap == 0 ? .required : UILayoutPriority(999)),
             v.trailingAnchor.constraint(equalTo: aside.trailingAnchor, constant: -pad),
             v.trailingAnchor.constraint(lessThanOrEqualTo: safe.trailingAnchor, constant: -safeGap)]
        }
        let headerInAside = columns(header, 16) + [
            header.topAnchor.constraint(equalTo: aside.topAnchor, constant: 12).withPriority(.defaultHigh),
            header.topAnchor.constraint(greaterThanOrEqualTo: aside.topAnchor, constant: 12),
            header.topAnchor.constraint(greaterThanOrEqualTo: safe.topAnchor, constant: 8),
            scroll.topAnchor.constraint(equalTo: header.bottomAnchor, constant: 10),
        ]
        let headerInBar = [
            topBar.leadingAnchor.constraint(equalTo: leadingAnchor),
            topBar.trailingAnchor.constraint(equalTo: trailingAnchor),
            topBar.topAnchor.constraint(equalTo: topAnchor),
            header.topAnchor.constraint(equalTo: safe.topAnchor, constant: 10),
            topBar.bottomAnchor.constraint(equalTo: header.bottomAnchor, constant: 10),
            header.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 24),
            header.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -20),
            scroll.topAnchor.constraint(equalTo: aside.topAnchor, constant: 14),
        ]
        NSLayoutConstraint.activate(columns(scroll, 0, safeGap: 0) + columns(actions, 16) + [
            content.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 16),
            content.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -16),
            content.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor, constant: 4),
            content.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor),
            content.widthAnchor.constraint(equalTo: scroll.frameLayoutGuide.widthAnchor, constant: -32),
            fit,
            rule.leadingAnchor.constraint(equalTo: aside.leadingAnchor),
            rule.trailingAnchor.constraint(equalTo: aside.trailingAnchor),
            rule.heightAnchor.constraint(equalToConstant: 1),
            rule.topAnchor.constraint(equalTo: scroll.bottomAnchor),
            actions.topAnchor.constraint(equalTo: rule.bottomAnchor, constant: 9),
            actions.bottomAnchor.constraint(equalTo: aside.bottomAnchor, constant: -10).withPriority(.defaultHigh),
            actions.bottomAnchor.constraint(lessThanOrEqualTo: aside.bottomAnchor, constant: -10),
            actions.bottomAnchor.constraint(lessThanOrEqualTo: safe.bottomAnchor, constant: -8),
        ])

        // Wide: full-height navy aside at the leading edge, map to its right.
        asideMin = aside.widthAnchor.constraint(greaterThanOrEqualToConstant: 352)
        asideMax = aside.widthAnchor.constraint(lessThanOrEqualToConstant: 422)
        let asideWidth = aside.widthAnchor.constraint(equalTo: widthAnchor, multiplier: 0.29)
        asideWidth.priority = .defaultHigh
        wideConstraints = headerInBar + [
            aside.leadingAnchor.constraint(equalTo: leadingAnchor),
            aside.topAnchor.constraint(equalTo: topBar.bottomAnchor),
            aside.bottomAnchor.constraint(equalTo: bottomAnchor),
            asideWidth,
            asideMin,
            asideMax,
            mapHost.leadingAnchor.constraint(equalTo: aside.trailingAnchor),
            mapHost.trailingAnchor.constraint(equalTo: trailingAnchor),
            mapHost.topAnchor.constraint(equalTo: topBar.bottomAnchor),
            mapHost.bottomAnchor.constraint(equalTo: bottomAnchor),
        ]
        // Phone portrait: bottom sheet, at most 70 % of the safe height so
        // the preview above stays visible; the form scrolls inside.
        // Centred and capped at 600 pt: on 617–699 pt widths the cap wins
        // over the edge-to-edge width (no conflicting required pins).
        let portraitFill = aside.widthAnchor.constraint(equalTo: safe.widthAnchor, constant: -16)
        portraitFill.priority = .defaultHigh
        portraitConstraints = headerInAside + [
            aside.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            aside.leadingAnchor.constraint(greaterThanOrEqualTo: safe.leadingAnchor, constant: 8),
            aside.trailingAnchor.constraint(lessThanOrEqualTo: safe.trailingAnchor, constant: -8),
            portraitFill,
            aside.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -8),
            aside.topAnchor.constraint(greaterThanOrEqualTo: safe.topAnchor, constant: 8),
            aside.heightAnchor.constraint(lessThanOrEqualTo: safe.heightAnchor, multiplier: 0.7),
            aside.widthAnchor.constraint(lessThanOrEqualToConstant: 600),
        ]
        // Phone landscape (web ≤ 540 px tall): full-height panel on the left.
        let landscapeWidth = aside.widthAnchor.constraint(equalTo: safe.widthAnchor, multiplier: 0.53)
        landscapeWidth.priority = .defaultHigh
        landscapeConstraints = headerInAside + [
            aside.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 8),
            aside.topAnchor.constraint(equalTo: safe.topAnchor, constant: 8),
            aside.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -8),
            landscapeWidth,
            aside.widthAnchor.constraint(lessThanOrEqualToConstant: 380),
            aside.widthAnchor.constraint(greaterThanOrEqualToConstant: 300),
        ]
    }

    override func layoutSubviews() {
        let size = bounds.size
        if size.width > 0 {
            let isWide = size.width >= 700 && size.height >= 500
            let isLandscape = !isWide && size.width > size.height
            // Web clamp(352px, 29vw, 422px), raised to 436 pt on windows of
            // 1000 pt and wider (landscape iPads) so the nine circles stay on
            // one row; narrower windows keep 352–422 and may wrap to two.
            let isRoomy = isWide && size.width >= 1000
            if isRoomy != roomy || !configured {
                roomy = isRoomy
                asideMin.constant = isRoomy ? 436 : 352
                asideMax.constant = isRoomy ? 436 : 422
            }
            if !configured || isWide != wide || isLandscape != landscapeCompact {
                configured = true
                wide = isWide
                landscapeCompact = isLandscape
                applyLayout()
            }
        }
        super.layoutSubviews()
    }

    /// The compact header does not scroll: at the accessibility text sizes
    /// the app name alone would fill the panel and hide the route form.
    private func updateAppName() {
        appName.isHidden = !wide && traitCollection.preferredContentSizeCategory.isAccessibilityCategory
    }

    private func applyLayout() {
        NSLayoutConstraint.deactivate(wideConstraints + portraitConstraints + landscapeConstraints + padWide + padCompact)
        NSLayoutConstraint.activate(wide ? wideConstraints : landscapeCompact ? landscapeConstraints : portraitConstraints)
        NSLayoutConstraint.activate(wide ? padWide : padCompact)
        aside.layer.cornerRadius = wide ? 0 : 16
        aside.layer.borderWidth = wide ? 0 : 1
        aside.layer.shadowOpacity = 0
        // Web: the aside's right edge and shadow.
        aside.backgroundColor = wide ? SelectorTheme.background : SelectorTheme.background.withAlphaComponent(0.97)
        subtitle.isHidden = !wide
        updateAppName()
        routePanel.compact = !wide
        mapHost.isHidden = !wide
        topBar.isHidden = !wide
        // The wide map owns its search pill (same ID); compact layouts get
        // explicit search and map buttons instead.
        search.isHidden = wide
        netmap.isHidden = wide
        if wide { installMap() }
        setNeedsLayout()
    }

    // MARK: Network map (wide) and station search

    private func installMap() {
        guard networkMap == nil, !bridge.catalog.routes.isEmpty else { return }
        let m = SelectorNetworkMapView(catalog: bridge.catalog)
        m.translatesAutoresizingMaskIntoConstraints = false
        m.onPick = { [weak self] key, stop in self?.selection.chooseNative(routeKey: key, stop: stop) }
        mapHost.addSubview(m)
        NSLayoutConstraint.activate([
            m.leadingAnchor.constraint(equalTo: mapHost.leadingAnchor),
            m.trailingAnchor.constraint(equalTo: mapHost.trailingAnchor),
            m.topAnchor.constraint(equalTo: mapHost.topAnchor),
            m.bottomAnchor.constraint(equalTo: mapHost.bottomAnchor),
        ])
        networkMap = m
        mapTarget = nil
        syncMap()
    }

    private func syncMap() {
        guard let m = networkMap, wide else { return }
        let s = selection.state
        let target = [s.targetRoute, s.targetStop]
        let recenter = mapTarget != target
        mapTarget = target
        m.select(routeKey: s.targetRoute, stop: s.targetStop, recenter: recenter)
    }

    private func openSearch() {
        guard !bridge.catalog.routes.isEmpty, let host = hostController else { return }
        SelectorStationSearchController.present(from: host, anchor: search, catalog: bridge.catalog,
                                                preferDir: selection.state.dir) { [weak self] key, stop in
            self?.selection.chooseNative(routeKey: key, stop: stop)
        }
    }

    /// Full-screen web-style map page for compact layouts (closes with
    /// 완료/Esc; picking previews only).
    private func openNetworkMap() {
        guard !bridge.catalog.routes.isEmpty, let host = hostController else { return }
        let s = selection.state
        let page = SelectorNetworkMapController(catalog: bridge.catalog, routeKey: s.targetRoute, stop: s.targetStop) { [weak self] key, stop in
            self?.selection.chooseNative(routeKey: key, stop: stop)
        }
        host.present(page, animated: true)
    }

    private var hostController: UIViewController? {
        var r: UIResponder? = self
        while let next = r?.next {
            if let vc = next as? UIViewController { return vc.presentedViewController == nil ? vc : nil }
            r = next
        }
        return nil
    }

    private func selectionChanged() {
        routePanel.apply(selection.state)
        syncMap()
    }

    private var padAnchor: NSLayoutConstraint?
    private var engineMuted = false
    /// Digits typed on the pad, sent to the engine on 완료. The engine commits
    /// HHMM as soon as the fourth digit arrives, so sending each digit at once
    /// would make ⌫ useless after a full entry.
    private var padDigits = ""
    private var lastEngineTime = "12:00"
    private var engineDigitsEmpty = true
    /// Last selector route/stop given to the strip: it scrolls to the
    /// chosen station on every update, so it is fed only on a change.
    private var stripKey: [Int?]?

    // MARK: Digit pad (four digits HHMM, parsed by the engine like macOS)

    private func buildPad() {
        var rows: [UIStackView] = []
        let layout: [[Int?]] = [[1, 2, 3], [4, 5, 6], [7, 8, 9], [nil, 0, -1]]
        for line in layout {
            let buttons: [UIView] = line.map { n in
                guard let n else {
                    let done = ControlButton(title: "완료", symbol: nil, id: "seoul.menu.pad.done")
                    done.onTap = { [weak self] in self?.commitPad() }
                    return done
                }
                if n < 0 {
                    let b = ControlButton(title: nil, symbol: "delete.left", id: "seoul.menu.pad.backspace", accessibilityLabel: "지우기")
                    b.onTap = { [weak self] in
                        guard let self, !self.padDigits.isEmpty else { return }
                        self.padDigits.removeLast()
                        self.showTime()
                    }
                    return b
                }
                let b = ControlButton(title: "\(n)", symbol: nil, id: "seoul.menu.pad.\(n)")
                b.onTap = { [weak self] in
                    SeoulHaptics.shared.notch()
                    guard let self, Self.accepts(n, after: self.padDigits) else { return }
                    self.padDigits.append(String(n))
                    self.showTime()
                }
                return b
            }
            rows.append(UIStackView(buttons, axis: .horizontal, spacing: 6))
        }
        let grid = UIStackView(rows, axis: .vertical, spacing: 6)
        pad.contentView.addSubview(grid)
        pad.translatesAutoresizingMaskIntoConstraints = false
        pad.isHidden = true
        pad.accessibilityIdentifier = "seoul.menu.pad"
        addSubview(pad)
        let safe = safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            grid.leadingAnchor.constraint(equalTo: pad.contentView.leadingAnchor, constant: 10),
            grid.trailingAnchor.constraint(equalTo: pad.contentView.trailingAnchor, constant: -10),
            grid.topAnchor.constraint(equalTo: pad.contentView.topAnchor, constant: 10),
            grid.bottomAnchor.constraint(equalTo: pad.contentView.bottomAnchor, constant: -10),
            pad.widthAnchor.constraint(equalToConstant: 240),
            pad.topAnchor.constraint(greaterThanOrEqualTo: safe.topAnchor, constant: 8),
            pad.bottomAnchor.constraint(lessThanOrEqualTo: safe.bottomAnchor, constant: -8),
        ])
        // Wide: beside the aside, level with the clock, over the map.
        let level = pad.centerYAnchor.constraint(equalTo: timeButton.centerYAnchor)
        level.priority = .defaultHigh
        padWide = [pad.leadingAnchor.constraint(equalTo: aside.trailingAnchor, constant: 12), level]
        // Compact: above a portrait sheet, else floating at the trailing edge
        // (landscape phones have no room above the panel).
        let above = pad.bottomAnchor.constraint(equalTo: aside.topAnchor, constant: -8)
        above.priority = .defaultHigh
        padCompact = [pad.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -8), above]
        padAnchor = above
    }

    /// The engine's HHMM rule (app.rs selector digits): first ≤ 2, second
    /// ≤ 3 after 2, third ≤ 5. Refusing here keeps every 4-digit entry valid.
    static func accepts(_ n: Int, after digits: String) -> Bool {
        let max: Int
        switch digits.count {
        case 0: max = 2
        case 1: max = digits == "2" ? 3 : 9
        case 2: max = 5
        case 3: max = 9
        default: return false
        }
        return n <= max
    }

    /// Sends a complete HHMM entry. The engine may hold a partial entry from a
    /// hardware keyboard, and any digit it refuses would stay behind and lock
    /// 직접 운전, so its buffer is cleared first and only a complete, valid
    /// entry is sent (which the engine commits and clears itself).
    private func commitPad() {
        for _ in 0..<4 { bridge.tap(.backspace) }
        if padDigits.count == 4,
           zip(padDigits.indices, padDigits).allSatisfy({ i, c in
               Int(String(c)).map { Self.accepts($0, after: String(padDigits[..<i])) } ?? false
           }) {
            for c in padDigits { if let n = Int(String(c)) { bridge.tap(HIDKey.digit(n)) } }
        }
        padDigits = ""
        pad.isHidden = true
        timeButton.isOn = false
        showTime()
    }

    private func showTime() {
        timeButton.setTitle(padDigits.isEmpty ? lastEngineTime : padDigits.padding(toLength: 4, withPad: "_", startingAt: 0))
        timeButton.accessibilityValue = padDigits.isEmpty ? lastEngineTime : "입력 중 \(padDigits)"
        // A partial time entry (pad or hardware keyboard) blocks the start.
        start.isEnabled = engineDigitsEmpty && padDigits.isEmpty
    }

    private func togglePad() {
        if !pad.isHidden { padDigits = ""; showTime() }
        pad.isHidden.toggle()
        timeButton.isOn = !pad.isHidden
        onLayout?()
        if !pad.isHidden { UIAccessibility.post(notification: .layoutChanged, argument: pad) }
    }

    func update(_ s: EngineState) {
        let sel = s.selector
        engineDigitsEmpty = sel.digits.isEmpty
        lastEngineTime = sel.digits.isEmpty ? sel.time : sel.digits.padding(toLength: 4, withPad: "_", startingAt: 0)
        showTime()
        follow.isOn = s.selectorFollow // menu choice (selector.follow), applied on start
        engineMuted = s.muted
        mute.isOn = s.muted
        mute.setSymbol(s.muted ? "speaker.slash" : "speaker.wave.2")
        // Catalog size too: a strip fed before the catalog loaded is empty.
        let key = [s.probeRouteKey, s.probeStopIndex, bridge.catalog.routes.count]
        if key != stripKey {
            stripKey = key
            strip.update(s)
        }
        // Hardware keys and the quick steppers move the engine selector;
        // the model follows (calls onChange when something moved).
        selection.sync(from: s)
        routePanel.apply(selection.state)
        if wide, networkMap == nil { installMap() } else { syncMap() }
    }
}

/// Rows of equal-width overlay buttons that drop columns instead of
/// squeezing: the column count is the largest (≤ maxColumns) at which
/// every visible button gets at least its one-line title or icon width plus
/// the ControlButton insets, and never less than the touch minimum
/// (OverlayStyle.minSide, ≥ 44 pt). With long titles or large Dynamic Type
/// the buttons move to more, shorter rows rather than wrapping or clipping;
/// one column is the floor, where a title may still wrap freely.
///
/// `groups` keep related buttons together (e.g. −1시간/+1시간): a group that
/// fits the column count is never split across rows; a larger one flows
/// button by button. The buttons themselves (identifiers, actions, order)
/// are untouched; only their row stacks change, and only when the column
/// count or the set of visible buttons changes.
final class AdaptiveButtonRows: UIStackView {
    private let groups: [[UIView]]
    private let gap: CGFloat
    /// Columns at full width (nil: every visible button on one row).
    private let maxColumns: Int?
    /// Visible-button mask and column count of the current rows.
    private var builtKey: (columns: Int, visible: [Bool])?
    private var settingsObserver: NSObjectProtocol?

    init(_ groups: [[UIView]], maxColumns: Int? = nil, spacing: CGFloat = 6) {
        self.groups = groups
        self.gap = spacing
        self.maxColumns = maxColumns
        super.init(frame: .zero)
        axis = .vertical
        self.spacing = spacing
        alignment = .fill
        distribution = .fill
        translatesAutoresizingMaskIntoConstraints = false
        // Start as wide as the groups allow (the layout before any width).
        rebuild(columns: maxColumns ?? groups.joined().count)
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self, UITraitUserInterfaceIdiom.self]) { (self: Self, _: UITraitCollection) in
            self.setNeedsLayout()
        }
        // Control size (regular/large/xlarge) changes the minimum side.
        settingsObserver = NotificationCenter.default.addObserver(forName: .seoulSettingsDidChange, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.setNeedsLayout() }
        }
    }

    required init(coder: NSCoder) { fatalError("init(coder:) is not used") }

    private var items: [UIView] { groups.flatMap { $0 } }

    override func layoutSubviews() {
        let width = bounds.width
        if width > 0 {
            let visible = items.map { !$0.isHidden }
            let columns = Self.columns(for: items.filter { !$0.isHidden }, width: width, gap: gap,
                                       minSide: OverlayStyle.minSide(for: traitCollection),
                                       limit: min(maxColumns ?? .max, visible.filter { $0 }.count))
            if builtKey?.columns != columns || builtKey?.visible != visible {
                rebuild(columns: columns)
                // The height changed: let the panel and scroll view follow.
                superview?.setNeedsLayout()
            }
        }
        super.layoutSubviews()
    }

    static func columns(for visible: [UIView], width: CGFloat, gap: CGFloat, minSide: CGFloat, limit: Int) -> Int {
        let need = max(44, minSide, visible.map(fittingWidth).max() ?? 0)
        var n = max(1, limit)
        while n > 1, (width - gap * CGFloat(n - 1)) / CGFloat(n) < need { n -= 1 }
        return n
    }

    /// Width a button needs to show its title on one line (each explicit
    /// line break kept) and its icon: ControlButton insets its content 6 pt
    /// on each side; 2 pt more absorbs rounding and the 2 pt "on" border.
    static func fittingWidth(_ view: UIView) -> CGFloat {
        var widest: CGFloat = 0
        func visit(_ v: UIView) {
            guard !v.isHidden else { return }
            if let label = v as? UILabel, let text = label.text, let font = label.font {
                for line in text.split(whereSeparator: \.isNewline) {
                    let w = (String(line) as NSString).size(withAttributes: [.font: font]).width
                    widest = max(widest, ceil(w))
                }
            } else if let image = v as? UIImageView, image.image != nil {
                widest = max(widest, ceil(image.intrinsicContentSize.width))
            }
            v.subviews.forEach(visit)
        }
        visit(view)
        return widest + 12 + 2
    }

    private func rebuild(columns: Int) {
        let columns = max(1, columns)
        // Flow the groups into rows; hidden buttons ride along without
        // taking a column (UIStackView skips them in fillEqually).
        var rowsOut: [[UIView]] = [[]]
        var used = 0
        func place(_ v: UIView) {
            if !v.isHidden && used == columns { rowsOut.append([]); used = 0 }
            rowsOut[rowsOut.count - 1].append(v)
            if !v.isHidden { used += 1 }
        }
        for group in groups {
            let count = group.filter { !$0.isHidden }.count
            if count <= columns, used > 0, used + count > columns {
                rowsOut.append([]); used = 0
            }
            group.forEach(place)
        }
        // Reuse row stacks so a rebuild only re-parents buttons when needed.
        let old = arrangedSubviews.compactMap { $0 as? UIStackView }
        for (i, row) in rowsOut.enumerated() {
            let stack: UIStackView
            if i < old.count {
                stack = old[i]
            } else {
                stack = UIStackView([], axis: .horizontal, spacing: gap)
                addArrangedSubview(stack)
            }
            if stack.arrangedSubviews != row {
                stack.arrangedSubviews.forEach { stack.removeArrangedSubview($0) }
                row.forEach { stack.addArrangedSubview($0) }
            }
            stack.isHidden = row.allSatisfy(\.isHidden)
        }
        for stack in old.dropFirst(rowsOut.count) {
            removeArrangedSubview(stack)
            stack.removeFromSuperview()
        }
        builtKey = (columns, items.map { !$0.isHidden })
    }
}
