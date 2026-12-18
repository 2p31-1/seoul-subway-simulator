import UIKit

/// Top bar shared by driving and the flight views: pause, one button per
/// camera view (or a compact cycle + picker on narrow iPhones), and a "more"
/// drawer with every toggle the macOS keyboard offers.
final class ModeDock: PassthroughView {
    private let bridge: EngineBridge
    var onSettings: (() -> Void)?

    /// Esc: pause menu. Kept apart from P, which freezes the run in place
    /// without a menu (macOS has both).
    private let pause = ControlButton(title: "메뉴", symbol: "line.3.horizontal", id: AccessibilityID.Drive.pause, accessibilityLabel: "일시정지 메뉴")
    private let freeze = ControlButton(title: "정지", symbol: "pause.fill", id: AccessibilityID.Drive.freeze, accessibilityLabel: "즉시 일시정지")
    private var viewButtons: [EngineState.View: ControlButton] = [:]
    private let cycle = ControlButton(title: nil, symbol: "camera.rotate", id: AccessibilityID.Drive.cameraCycle, accessibilityLabel: "다음 시점")
    private let viewPicker = ControlButton(title: "시점", symbol: "video", id: "seoul.drive.viewPicker", accessibilityLabel: "시점 선택")
    private let more = ControlButton(title: nil, symbol: "ellipsis.circle", id: AccessibilityID.Drive.more, accessibilityLabel: "더보기")
    private let bar = UIStackView()

    // Drawer
    /// Scrolls when taller than the space under the bar (phone landscape:
    /// view rows + toggles + eye row exceed 375 pt).
    private lazy var drawerParts = OverlayStyle.scrollingPanel(content: grid)
    private var drawer: UIVisualEffectView { drawerParts.panel }
    private let headlight = ControlButton(title: "전조등", symbol: "headlight.high.beam", id: AccessibilityID.Drive.headlight)
    private let foglight = ControlButton(title: "안개등", symbol: "headlight.fog", id: AccessibilityID.Drive.foglight)
    private let lighting = ControlButton(title: "주야간", symbol: "sun.and.horizon", id: AccessibilityID.Drive.lighting, accessibilityLabel: "주야간 전환")
    private let mute = ControlButton(title: "소리", symbol: "speaker.wave.2", id: AccessibilityID.Drive.mute, accessibilityLabel: "음소거")
    private let traction = ControlButton(title: "구동음", symbol: "waveform", id: AccessibilityID.Drive.traction, accessibilityLabel: "구동음 샘플")
    private let hud = ControlButton(title: "HUD", symbol: "rectangle.on.rectangle", id: AccessibilityID.Drive.hudToggle, accessibilityLabel: "운전 안내 표시")
    private let fps = ControlButton(title: "FPS", symbol: "speedometer", id: AccessibilityID.Drive.fps, accessibilityLabel: "FPS 표시")
    private let follow = ControlButton(title: "따라보기", symbol: "scope", id: AccessibilityID.Drive.follow, accessibilityLabel: "시선 따라보기")
    private let map = ControlButton(title: "노선도", symbol: "map", id: AccessibilityID.Drive.map)
    private let menu = ControlButton(title: "운행 선택", symbol: "list.bullet.rectangle", id: AccessibilityID.Drive.menu)
    private let help = ControlButton(title: "도움말", symbol: "questionmark.circle", id: AccessibilityID.Drive.help, accessibilityLabel: "조작 도움말")
    private let settings = ControlButton(title: "설정", symbol: "gearshape", id: AccessibilityID.Drive.settings)

    // Cab eye-point cluster (Page Up/Down, Shift for height, R)
    private let eyeUp = ControlButton(title: "앞", symbol: "chevron.up", id: AccessibilityID.Drive.eyeUp, accessibilityLabel: "시점 앞으로")
    private let eyeDown = ControlButton(title: "뒤", symbol: "chevron.down", id: AccessibilityID.Drive.eyeDown, accessibilityLabel: "시점 뒤로")
    private let eyeHeight = ControlButton(title: "높이", symbol: "arrow.up.and.down", id: AccessibilityID.Drive.eyeHeight, accessibilityLabel: "높이 조절 모드")
    private let reset = ControlButton(title: "초기화", symbol: "arrow.counterclockwise", id: AccessibilityID.Drive.cameraReset, accessibilityLabel: "시점 초기화")
    /// Horizontal row centred under the bar: on a 375 pt-tall phone a
    /// vertical column would run into the bottom control panels.
    private lazy var eyeStack = UIStackView([eyeUp, eyeDown, eyeHeight, reset], axis: .horizontal, spacing: 6)

    private var compact = false

    /// The top row of buttons, for siblings that must stay below it.
    var barView: UIView { bar }

    override var occupiedViews: [UIView] {
        var v: [UIView] = [bar]
        if !eyeStack.isHidden && eyeInDrawer != true { v.append(eyeStack) }
        if !drawer.isHidden { v.append(drawer) }
        return v
    }
    private let viewRowA = UIStackView([], axis: .horizontal, spacing: 6)
    private let viewRowB = UIStackView([], axis: .horizontal, spacing: 6)
    private lazy var viewGrid = UIStackView([viewRowA, viewRowB], axis: .vertical, spacing: 6)

    init(bridge: EngineBridge) {
        self.bridge = bridge
        super.init(frame: .zero)

        pause.onTap = { [weak self] in self?.bridge.tap(.escape) }
        freeze.onTap = { [weak self] in self?.bridge.tap(.p) }
        for v in EngineState.View.allCases {
            let b = ControlButton(title: v.title, symbol: v.symbol, id: AccessibilityID.camera(v), accessibilityLabel: "\(v.title) 시점")
            b.onTap = { [weak self] in self?.select(v) }
            viewButtons[v] = b
        }
        cycle.onTap = { [weak self] in self?.bridge.tap(.c) }
        // Narrow screens: the picker opens the drawer, whose first rows then
        // hold the eight view buttons.
        viewPicker.onTap = { [weak self] in self?.toggleDrawer() }
        more.onTap = { [weak self] in self?.toggleDrawer() }
        follow.accessibilityHint = "켜면 운전 중 화면을 누른 곳을 바라봅니다."

        bar.axis = .horizontal
        bar.spacing = 6
        bar.alignment = .fill
        bar.translatesAutoresizingMaskIntoConstraints = false
        addSubview(bar)

        let keys: [(ControlButton, HIDKey)] = [
            (headlight, .u), (foglight, .o), (lighting, .l), (mute, .m), (traction, .t),
            (hud, .h), (fps, .f3), (follow, .y), (map, .g), (menu, .tab), (help, .f1),
        ]
        for (b, k) in keys { b.onTap = { [weak self] in self?.bridge.tap(k); self?.closeDrawerIfNavigating(k) } }
        settings.onTap = { [weak self] in self?.setDrawer(open: false); self?.onSettings?() }
        viewGrid.isHidden = true
        grid = UIStackView([
            viewGrid,
            UIStackView([headlight, foglight, lighting, mute], axis: .horizontal, spacing: 6),
            UIStackView([traction, hud, fps, follow], axis: .horizontal, spacing: 6),
            UIStackView([map, menu, help, settings], axis: .horizontal, spacing: 6),
        ], axis: .vertical, spacing: 6)
        // The view grid is two rows tall: equal heights would stretch every
        // toggle row to match it.
        grid.distribution = .fill
        drawer.isHidden = true
        drawer.accessibilityViewIsModal = false
        addSubview(drawer)

        eyeUp.repeats = true
        eyeDown.repeats = true
        eyeUp.onHold = { [weak self] d in self?.eyeKey(.pageUp, d) }
        eyeDown.onHold = { [weak self] d in self?.eyeKey(.pageDown, d) }
        eyeHeight.onTap = { [weak self] in self?.eyeHeight.isOn.toggle() }
        reset.onTap = { [weak self] in self?.bridge.tap(.r) }

        let safe = safeAreaLayoutGuide
        drawerLeading = drawer.leadingAnchor.constraint(greaterThanOrEqualTo: safe.leadingAnchor, constant: 8)
        drawerTrailing = drawer.trailingAnchor.constraint(lessThanOrEqualTo: safe.trailingAnchor, constant: -8)
        let centered = bar.centerXAnchor.constraint(equalTo: safe.centerXAnchor)
        centered.priority = .defaultHigh
        NSLayoutConstraint.activate([
            bar.topAnchor.constraint(equalTo: safe.topAnchor, constant: 8),
            centered,
            bar.leadingAnchor.constraint(greaterThanOrEqualTo: safe.leadingAnchor, constant: 8),
            bar.trailingAnchor.constraint(lessThanOrEqualTo: safe.trailingAnchor, constant: -8),
            bar.heightAnchor.constraint(greaterThanOrEqualToConstant: 46),
            drawer.topAnchor.constraint(equalTo: bar.bottomAnchor, constant: 8),
            drawer.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            drawer.widthAnchor.constraint(lessThanOrEqualTo: safe.widthAnchor, constant: -16),
            drawerLeading, drawerTrailing,
            drawer.bottomAnchor.constraint(lessThanOrEqualTo: safe.bottomAnchor, constant: -8),
            grid.widthAnchor.constraint(lessThanOrEqualToConstant: 420),
        ])
        rebuildBar()
        placeEyeRow()
        updateDrawerBounds()
        registerForTraitChanges([UITraitVerticalSizeClass.self, UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.placeEyeRow()
            self.updateDrawerBounds()
            self.setNeedsLayout() // compact bar for accessibility text sizes
        }
    }

    private var grid = UIStackView()
    private var eyeView: EngineState.View?
    /// Phone landscape: the driving pillars' extents (left, right) in this
    /// view's coordinates, supplied by the host from the real frames.
    var pillarBands: (() -> (left: CGFloat, right: CGFloat)?)?
    private var drawerLeading = NSLayoutConstraint()
    private var drawerTrailing = NSLayoutConstraint()

    /// Phone landscape: keep the drawer between the driving pillars so the
    /// emergency brake stays reachable with the drawer open. Bands follow
    /// DriverControlsView.layoutCompactLandscape (lever 68 + gaps + column).
    private func updateDrawerBounds() {
        // Real pillar frames (split lever, control size and handedness all
        // included); the drawer sits between them so 비상 stays reachable.
        let safe = safeAreaLayoutGuide.layoutFrame
        var lead: CGFloat = 8, trail: CGFloat = 8
        if let b = pillarBands?() {
            lead = max(8, b.left - safe.minX + 8)
            trail = max(8, safe.maxX - b.right + 8)
        }
        if drawerLeading.constant != lead { drawerLeading.constant = lead }
        if drawerTrailing.constant != -trail { drawerTrailing.constant = -trail }
    }
    private var eyeInDrawer: Bool?

    /// Phone landscape (compact height): the cab eye-point row lives in the
    /// drawer, so the top band stays one bar high and the forward view keeps
    /// its height. Elsewhere it floats centred under the bar.
    private func placeEyeRow() {
        let inDrawer = traitCollection.verticalSizeClass == .compact
        guard inDrawer != eyeInDrawer else { return }
        eyeInDrawer = inDrawer
        eyeStack.removeFromSuperview()
        if inDrawer {
            grid.addArrangedSubview(eyeStack)
        } else {
            addSubview(eyeStack)
            NSLayoutConstraint.activate([
                eyeStack.topAnchor.constraint(equalTo: bar.bottomAnchor, constant: 8),
                eyeStack.centerXAnchor.constraint(equalTo: safeAreaLayoutGuide.centerXAnchor),
            ])
        }
        setNeedsLayout()
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    var controlsOnLeft = false { didSet { updateDrawerBounds() } }

    /// Keeps the bar left of a sibling control (the touch-controls toggle),
    /// using its real frame, so large Dynamic Type sizes cannot overlap them.
    func keepBar(before other: UIView) {
        bar.trailingAnchor.constraint(lessThanOrEqualTo: other.leadingAnchor, constant: -8).isActive = true
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        updateDrawerBounds() // control size may have changed
        // Collapse the eight view buttons when the full bar (pause, 8 views,
        // cycle, more) would not fit at the current control size.
        // +1 slot for the touch-controls toggle beside the bar.
        let need = 13 * (OverlayStyle.minSide(for: traitCollection) + 6) + 40
        // Accessibility text sizes widen every button: use the compact bar.
        let c = safeAreaLayoutGuide.layoutFrame.width < need
            || traitCollection.preferredContentSizeCategory.isAccessibilityCategory
        if c != compact {
            compact = c
            rebuildBar()
        }
    }

    private func rebuildBar() {
        bar.arrangedSubviews.forEach { $0.removeFromSuperview() }
        (viewRowA.arrangedSubviews + viewRowB.arrangedSubviews).forEach { $0.removeFromSuperview() }
        bar.addArrangedSubview(pause)
        bar.addArrangedSubview(freeze)
        viewGrid.isHidden = !compact
        if compact {
            bar.addArrangedSubview(viewPicker)
            for (i, v) in EngineState.View.allCases.enumerated() {
                if let b = viewButtons[v] { (i < 4 ? viewRowA : viewRowB).addArrangedSubview(b) }
            }
        } else {
            for v in EngineState.View.allCases { if let b = viewButtons[v] { bar.addArrangedSubview(b) } }
        }
        // Primary controls (pause, cycle) never hide inside the drawer.
        bar.addArrangedSubview(cycle)
        bar.addArrangedSubview(more)
    }

    private func select(_ v: EngineState.View) {
        SeoulHaptics.shared.notch()
        bridge.releaseAllKeys()
        if compact { setDrawer(open: false) }
        bridge.tap(v.key)
    }

    private func eyeKey(_ k: HIDKey, _ down: Bool) {
        bridge.key(k, pressed: down, modifiers: eyeHeight.isOn ? .shift : [])
    }

    private func toggleDrawer() { setDrawer(open: drawer.isHidden) }

    /// Called when the drawer opens, so the host folds the assist panel
    /// (the two never stack on a small screen).
    var onDrawerOpen: (() -> Void)?

    func setDrawer(open: Bool) {
        if open && drawer.isHidden { onDrawerOpen?() }
        drawer.isHidden = !open
        if open { drawerParts.scroll.setContentOffset(.zero, animated: false) }
        setNeedsLayout()
        more.isOn = open
        if open { UIAccessibility.post(notification: .layoutChanged, argument: headlight) }
    }

    private func closeDrawerIfNavigating(_ k: HIDKey) {
        if [.g, .tab, .f1].contains(k) { setDrawer(open: false) }
    }

    func update(_ s: EngineState) {
        for (v, b) in viewButtons { b.isOn = v == s.view }
        viewPicker.isOn = !drawer.isHidden && compact
        viewPicker.setTitle(s.view.title)
        viewPicker.setSymbol(s.view.symbol)
        viewPicker.accessibilityValue = s.view.title
        headlight.isOn = s.headlight
        foglight.isOn = s.fogLight
        mute.isOn = s.muted
        mute.setSymbol(s.muted ? "speaker.slash" : "speaker.wave.2")
        hud.isOn = s.hud
        fps.isOn = s.fps
        follow.isOn = s.followMouse
        traction.isOn = (s.raw["sampled_traction"] as? NSNumber)?.boolValue ?? false
        // R (reset, also "back near the train" in free/flight) is needed in
        // every view; Page Up/Down (+Shift height) moves the eye in every
        // non-flight view, as on macOS.
        // Engine (sim.rs move_eye): in the cab Page Up/Down moves the seat
        // and Shift switches to height; elsewhere it only changes height.
        let flight = s.view.isFlight
        let cab = s.view == .cab
        if eyeView != s.view || eyeStack.isHidden {
            eyeView = s.view
            eyeStack.isHidden = false
            [eyeUp, eyeDown].forEach { $0.isHidden = flight }
            eyeHeight.isHidden = flight || !cab
            if !cab { eyeHeight.isOn = false }
            eyeUp.setTitle(cab ? "앞" : "높이 +")
            eyeDown.setTitle(cab ? "뒤" : "높이 −")
            eyeUp.accessibilityLabel = cab ? "시점 앞으로" : "시점 높이 올리기"
            eyeDown.accessibilityLabel = cab ? "시점 뒤로" : "시점 높이 내리기"
            setNeedsLayout()
        }
        freeze.isOn = s.paused
        freeze.setSymbol(s.paused ? "play.fill" : "pause.fill")
        freeze.setTitle(s.paused ? "재개" : "정지")
        freeze.accessibilityLabel = s.paused ? "운행 재개" : "즉시 일시정지"
    }
}
