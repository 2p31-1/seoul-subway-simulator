import GameController
import QuartzCore
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// Hosts the engine: owns the CADisplayLink, forwards size / safe-area /
/// rotation and hardware keys, and swaps the touch overlay to match the
/// engine screen (selector, driving, pause, help, map, free/flight).
final class GameViewController: UIViewController {
    let bridge = EngineBridge()
    private let metalView = MetalView()
    private let store = SeoulSettingsStore.shared
    private var settingsBridge: SeoulMetalSettingsBridge?

    private lazy var driver = DriverControlsView(bridge: bridge)
    private lazy var fly = FlyControlsView(bridge: bridge)
    private lazy var dock = ModeDock(bridge: bridge)
    private lazy var selector = SelectorControlsView(bridge: bridge)
    private lazy var map = MapControlsView(bridge: bridge)
    private lazy var pause = PauseControlsView(bridge: bridge)
    private lazy var help = HelpControlsView(bridge: bridge)
    private let controlsToggle = ControlButton(title: nil, symbol: "hand.tap", id: "seoul.drive.controlsToggle", accessibilityLabel: "터치 조작부 표시")
    /// Emergency brake that stays on screen when the touch cluster is
    /// collapsed (hardware keyboard, HUD-free viewing).
    private let emergency = ControlButton(title: "비상", symbol: "exclamationmark.octagon.fill", id: AccessibilityID.Drive.emergency, accessibilityLabel: "비상제동")
    private let probe = UILabel()
    private let errorLabel = UILabel()

    private var link: CADisplayLink?
    private var lastPoll: CFTimeInterval = 0
    /// Settings sheet state seen at the last poll. A programmatic dismiss
    /// (the sheet's close button) does not call the presentation delegate.
    private var settingsShown = false
    private var shownScreen: EngineState.Screen?
    private var shownFlight: Bool?
    private var sceneActive = true
    #if DEBUG
    /// -UITestSpeed waiting for closed doors: target, deadline, close sent.
    private var pendingTestSpeed: (kmh: Double, deadline: CFTimeInterval, closing: Bool)?

    private func pumpTestSpeed() {
        guard var p = pendingTestSpeed else { return }
        let s = bridge.state
        if CACurrentMediaTime() > p.deadline {
            NSLog("SeoulMetal UITestSpeed: doors never closed, speed left at engine value")
            pendingTestSpeed = nil
            return
        }
        guard s.screen == .driving else { return }
        if s.doorsOpen {
            if !p.closing {
                bridge.tap(.space)
                p.closing = true
                pendingTestSpeed = p
            }
            return
        }
        if bridge.command(["cmd": "test_speed", "kmh": p.kmh]) { pendingTestSpeed = nil }
    }
    #endif

    /// UI test probe scene value: active, inactive or background.
    private var sceneState = "active"
    private var keyboardAttached = GCKeyboard.coalesced != nil
    /// Touch controls stay visible with a hardware keyboard attached; only
    /// the user's toggle collapses them.
    private var touchControlsVisible = true
    private var observers: [NSObjectProtocol] = []
    /// UI test hooks (-UITest* arguments, state probe, speed preset, reset)
    /// exist only in Debug builds; Release ignores every such argument.
    #if DEBUG
    private let uiTestMode = UserDefaults.standard.bool(forKey: "UITestMode")
    #else
    private let uiTestMode = false
    #endif

    // MARK: View lifecycle

    override func loadView() {
        let root = UIView()
        root.backgroundColor = .black
        view = root
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        metalView.translatesAutoresizingMaskIntoConstraints = false
        metalView.bridge = bridge
        metalView.onTwoFingerTap = { [weak self] in
            guard let self, self.bridge.state.screen == .driving else { return }
            self.bridge.tap(.r)
        }
        view.addSubview(metalView)
        NSLayoutConstraint.activate([
            metalView.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            metalView.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            metalView.topAnchor.constraint(equalTo: view.topAnchor),
            metalView.bottomAnchor.constraint(equalTo: view.bottomAnchor),
        ])

        for o in [driver, fly, dock, selector, map, pause, help] as [PassthroughView] {
            view.addSubview(o)
            o.pin(to: view)
            o.isHidden = true
            o.onLayout = { [weak self] in self?.overlayInsetsDirty = true }
        }
        // Pillar geometry (split lever, size, hand) feeds the drawer bounds.
        driver.onLayout = { [weak self] in
            self?.overlayInsetsDirty = true
            self?.dock.setNeedsLayout()
        }
        // Drawer and assist panel never open together.
        dock.onDrawerOpen = { [weak self] in self?.driver.closeAssist() }
        dock.pillarBands = { [weak self] in
            guard let self else { return nil }
            return self.driver.pillarBands(in: self.dock)
        }
        driver.onAssistOpen = { [weak self] in self?.dock.setDrawer(open: false) }
        let openSettings: () -> Void = { [weak self] in self?.presentSettings() }
        dock.onSettings = openSettings
        selector.onSettings = openSettings
        pause.onSettings = openSettings

        controlsToggle.onTap = { [weak self] in
            guard let self else { return }
            self.touchControlsVisible.toggle()
            self.applyOverlay(force: true)
        }
        view.addSubview(controlsToggle)
        dock.keepBar(before: controlsToggle)
        driver.topBar = dock.barView
        emergency.style = .danger
        emergency.isHidden = true
        emergency.onHold = { [weak self] down in
            guard down, let self else { return }
            SeoulHaptics.shared.warning()
            self.bridge.emergency()
        }
        view.addSubview(emergency)
        NSLayoutConstraint.activate([
            emergency.bottomAnchor.constraint(equalTo: view.safeAreaLayoutGuide.bottomAnchor, constant: -12),
            emergency.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor, constant: -12),
            emergency.widthAnchor.constraint(equalToConstant: 72),
            emergency.heightAnchor.constraint(equalToConstant: 60),
            controlsToggle.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor, constant: 8),
            controlsToggle.trailingAnchor.constraint(equalTo: view.safeAreaLayoutGuide.trailingAnchor, constant: -8),
        ])

        // UI test probe: present in the accessibility tree but invisible.
        probe.accessibilityIdentifier = AccessibilityID.debugState
        probe.alpha = 0.01
        probe.font = .systemFont(ofSize: 1)
        probe.isHidden = !uiTestMode
        probe.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(probe)
        NSLayoutConstraint.activate([
            probe.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            probe.topAnchor.constraint(equalTo: view.topAnchor),
            probe.widthAnchor.constraint(equalToConstant: 2),
            probe.heightAnchor.constraint(equalToConstant: 2),
        ])

        errorLabel.textColor = .white
        errorLabel.numberOfLines = 0
        errorLabel.textAlignment = .center
        errorLabel.font = .preferredFont(forTextStyle: .body)
        errorLabel.adjustsFontForContentSizeCategory = true
        errorLabel.isHidden = true
        errorLabel.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(errorLabel)
        NSLayoutConstraint.activate([
            errorLabel.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            errorLabel.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            errorLabel.widthAnchor.constraint(lessThanOrEqualTo: view.safeAreaLayoutGuide.widthAnchor, constant: -40),
        ])

        let nc = NotificationCenter.default
        observers.append(nc.addObserver(forName: .seoulSettingsDidChange, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.settingsChanged() }
        })
        observers.append(nc.addObserver(forName: .GCKeyboardDidConnect, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.keyboardChanged(attached: true) }
        })
        observers.append(nc.addObserver(forName: .GCKeyboardDidDisconnect, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.keyboardChanged(attached: false) }
        })
        applyPreferences()
        registerForTraitChanges([UITraitDisplayScale.self, UITraitHorizontalSizeClass.self, UITraitVerticalSizeClass.self]) { (self: Self, _: UITraitCollection) in
            if let screen = self.view.window?.windowScene?.screen { self.store.updateScreen(screen) }
            self.pushSize()
        }
        // Text size changes resize every overlay control: re-settle the
        // layout and re-send the engine HUD insets on the next frame.
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.overlayInsetsDirty = true
            self.needsOverlayLayout = true
            self.view.setNeedsLayout()
        }
    }

    deinit {
        observers.forEach(NotificationCenter.default.removeObserver)
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        becomeFirstResponder()
        if let screen = view.window?.windowScene?.screen { store.updateScreen(screen) }
        startEngineIfNeeded()
        startDisplayLink()
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        overlayInsetsDirty = true
        pushSize()
    }

    override func viewSafeAreaInsetsDidChange() {
        super.viewSafeAreaInsetsDidChange()
        pushSize()
    }

    /// Turning the phone from one landscape to the other keeps the size, so
    /// viewWillTransition is not called.
    func interfaceOrientationDidChange() { driver.closeAssist() }

    override func viewWillTransition(to size: CGSize, with coordinator: UIViewControllerTransitionCoordinator) {
        super.viewWillTransition(to: size, with: coordinator)
        coordinator.animate(alongsideTransition: nil) { [weak self] _ in self?.pushSize() }
    }


    override func didReceiveMemoryWarning() {
        super.didReceiveMemoryWarning()
        bridge.memoryWarning()
    }

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    /// While driving, an edge swipe should not leave the app on the first try.
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge {
        bridge.state.screen == .driving ? .all : []
    }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .all }
    override var canBecomeFirstResponder: Bool { true }

    // MARK: Engine

    private func launchArguments() -> [String] {
        var args: [String] = []
        #if DEBUG
        let d = UserDefaults.standard
        if uiTestMode, d.string(forKey: "UITestStart") != "menu", let route = d.string(forKey: "UITestRoute") {
            args += ["--route", route]
            if let station = d.string(forKey: "UITestStation") { args += ["--station", station] }
            if let dir = d.string(forKey: "UITestDirection") { args += ["--direction", dir == "1" ? "-1" : "1"] }
            if let time = d.string(forKey: "UITestTime") { args += ["--time", time] }
        }
        #endif
        return args
    }

    private func startEngineIfNeeded() {
        guard !bridge.isRunning, metalView.bounds.width > 0 else { return }
        let target = store.renderTarget(bounds: metalView.bounds.size, contentsScale: metalView.metalLayer.contentsScale)
        #if DEBUG
        if uiTestMode, UserDefaults.standard.bool(forKey: "UITestReset") {
            store.resetToDefaults()
            store.discardSavedSession()
        }
        #endif
        let args = launchArguments()
        if let error = bridge.start(layer: metalView.metalLayer,
                                    pixelSize: CGSize(width: Int(target.width), height: Int(target.height)),
                                    scale: CGFloat(target.scaleFactor),
                                    resourceDir: Bundle.main.resourceURL ?? Bundle.main.bundleURL,
                                    args: args) {
            errorLabel.text = "엔진을 시작하지 못했습니다.\n\(error)"
            errorLabel.isHidden = false
            return
        }
        if let h = bridge.engineHandle {
            let b = SeoulMetalSettingsBridge(engine: h)
            settingsBridge = b
            store.bridge = b
            if args.isEmpty && !uiTestMode { _ = store.restoreSessionIfEnabled() }
        }
        #if DEBUG
        if uiTestMode {
            // Engine applies it only while driving with doors closed; the
            // tick loop closes the doors first and retries (pumpTestSpeed).
            if let kmh = UserDefaults.standard.string(forKey: "UITestSpeed"), let v = Double(kmh) {
                pendingTestSpeed = (v, CACurrentMediaTime() + 15, false)
            }
            if let name = UserDefaults.standard.string(forKey: "UITestView"),
               let v = EngineState.View.allCases.first(where: { $0.axName == name || $0.rawValue == name }) {
                bridge.tap(v.key)
            }
        }
        #endif
        SeoulHaptics.shared.prepare()
        pushSize()
        bridge.refreshState()
        applyOverlay(force: true)
    }

    private func pushSize() {
        guard bridge.isRunning, metalView.bounds.width > 0 else { return }
        let t = store.renderTarget(bounds: metalView.bounds.size, contentsScale: metalView.metalLayer.contentsScale)
        bridge.resize(pixelSize: CGSize(width: Int(t.width), height: Int(t.height)),
                      scale: CGFloat(t.scaleFactor), insets: view.safeAreaInsets)
    }

    private func startDisplayLink() {
        guard link == nil else { return }
        let l = CADisplayLink(target: DisplayLinkProxy(self), selector: #selector(DisplayLinkProxy.tick(_:)))
        store.applyFrameRate(to: l)
        l.add(to: .main, forMode: .common)
        link = l
    }

    fileprivate func tick(_ link: CADisplayLink) {
        guard sceneActive, bridge.isRunning else { return }
        let result = bridge.frame(timestamp: link.targetTimestamp)
        if result == UInt32(SEOUL_METAL_FRAME_ERROR), let e = bridge.lastError() {
            NSLog("SeoulMetal frame error: %@", e)
        }
        if overlayInsetsDirty {
            overlayInsetsDirty = false
            pushOverlayInsets()
        }
        // Inputs mark state dirty so mode changes show on the very next frame;
        // otherwise poll four times a second for speed, distance and clock.
        let now = link.timestamp
        if bridge.stateDirty || now - lastPoll >= 0.25 {
            lastPoll = now
            let previous = bridge.state
            #if DEBUG
            pumpTestSpeed()
            #endif
            let sheet = presentedViewController != nil
            if sheet != settingsShown {
                settingsShown = sheet
                if !sheet { becomeFirstResponder() }
                updateProbe()
            }
            if bridge.refreshState() {
                // Lets the settings screen mirror M / H key toggles at once.
                store.applyEngineState(bridge.state.raw)
                stateChanged(from: previous)
            }
        }
    }

    // MARK: HUD insets

    /// Tells the engine which edge bands the visible native controls cover,
    /// so its HUD (route card, clock, speed, notch) is laid out beside them
    /// instead of underneath. Recomputed on the tick after any overlay or
    /// root layout pass, overlay show/hide, drawer or eye-row toggle
    /// (`overlayInsetsDirty`); sent only on change. The map page keeps the
    /// full view (engine picking).
    private func pushOverlayInsets() {
        guard bridge.isRunning else { return }
        var views: [UIView] = []
        for o in [driver, fly, dock, selector, map, pause, help] as [PassthroughView] where !o.isHidden {
            views += o.occupiedViews.filter { !$0.isHidden && $0.window != nil }
        }
        for v in [controlsToggle, emergency] as [UIView] where !v.isHidden { views.append(v) }
        let insets = Self.edgeBands(of: views, in: view)
        if insets != overlayInsets {
            overlayInsets = insets
            bridge.setOverlayInsets(insets)
            updateProbe()
        }
    }

    /// Last insets sent to the engine (also reported by the UI test probe).
    private var overlayInsets = UIEdgeInsets.zero
    /// Set by any overlay layout pass, root layout, safe-area change or
    /// overlay show/hide; consumed once on the next display-link tick (after
    /// layout has settled). No extra wakeups: the link is already running.
    private var overlayInsetsDirty = true

    /// Classifies each block by the edge it hangs from. Blocks are taken top
    /// to bottom so a row directly under the top bar extends the top band.
    static func edgeBands(of views: [UIView], in root: UIView) -> UIEdgeInsets {
        let b = root.bounds, safe = root.safeAreaInsets
        guard b.width > 0, b.height > 0 else { return .zero }
        var out = UIEdgeInsets.zero
        let frames = views.map { $0.convert($0.bounds, to: root) }.filter { !$0.isEmpty }.sorted { $0.minY < $1.minY }
        let usable = b.height - safe.top - safe.bottom
        for f in frames {
            // Top: hangs from the top edge and stays in the upper half.
            let topBand = max(safe.top, out.top)
            if f.minY <= topBand + 14 && f.maxY <= b.midY {
                out.top = max(out.top, f.maxY)
                continue
            }
            // Pillar: tall *and* narrow (phone-landscape lever, flight
            // column). A wide panel that grew tall (phone menu, map, pause,
            // large controls) is not a pillar and stays a bottom band.
            let pillar = f.height >= usable * 0.55 && f.width <= b.width * 0.25
            let touchesBottom = f.maxY >= b.maxY - safe.bottom - 28
            if pillar && f.midX < b.midX {
                out.left = max(out.left, f.maxX)
            } else if pillar {
                out.right = max(out.right, b.maxX - f.minX)
            } else if touchesBottom || f.midY >= b.midY {
                out.bottom = max(out.bottom, b.maxY - f.minY)
            } else if f.midX < b.midX {
                out.left = max(out.left, f.maxX)
            } else {
                out.right = max(out.right, b.maxX - f.minX)
            }
        }
        // 8 pt breathing room between native controls and HUD text.
        func pad(_ v: CGFloat) -> CGFloat { v > 0 ? (v + 8).rounded(.up) : 0 }
        return UIEdgeInsets(top: pad(out.top), left: pad(out.left), bottom: pad(out.bottom), right: pad(out.right))
    }

    // MARK: Scene lifecycle (called by SceneDelegate)

    func setSceneActive(_ active: Bool) {
        sceneActive = active
        if !active {
            fly.releaseAll()
            metalView.cancelPointer()
            bridge.releaseAllKeys()
        }
        bridge.setActive(active)
        link?.isPaused = !active
        updateProbe()
    }

    func setSceneState(_ value: String) {
        sceneState = value
        updateProbe()
    }

    func sceneDidEnterBackground() {
        sceneState = "background"
        _ = store.saveSession()
    }

    // MARK: Settings

    private func presentSettings() {
        guard presentedViewController == nil else { return }
        // Freeze the run behind the sheet: open the engine's pause menu.
        // Freeze the run behind the sheet (pause menu) and drop every hold.
        if bridge.state.screen == .driving && !bridge.state.paused { bridge.tap(.escape) }
        bridge.releaseForModal()
        dock.setDrawer(open: false)
        fly.releaseAll()
        bridge.releaseAllKeys()
        let nav = SeoulSettingsViewController.makeNavigation()
        nav.presentationController?.delegate = self
        present(nav, animated: true) { [weak self] in self?.updateProbe() }
    }

    private func settingsChanged() {
        applyPreferences()
        if let l = link { store.applyFrameRate(to: l) }
        pushSize()
        // App-side settings (frame rate, layout, sensitivity…) do not change
        // the engine state, so the probe must be refreshed here.
        updateProbe()
    }

    private func applyPreferences() {
        let s = store.settings
        let left = s.controlsSide == .left
        driver.controlsOnLeft = left
        dock.controlsOnLeft = left
        fly.controlsOnLeft = left
        metalView.sensitivity = CGFloat(s.touchSensitivity)
        metalView.invertY = s.invertY
    }

    private func keyboardChanged(attached: Bool) {
        guard attached != keyboardAttached else { return }
        keyboardAttached = attached
        applyOverlay(force: true)
        UIAccessibility.post(notification: .announcement,
                             argument: attached ? "키보드 연결됨. Mac 단축키도 함께 사용할 수 있습니다." : "키보드 연결 해제됨.")
    }

    // MARK: Overlay

    private func stateChanged(from old: EngineState) {
        let s = bridge.state
        applyOverlay(force: false)
        if s.screen != old.screen {
            setNeedsUpdateOfScreenEdgesDeferringSystemGestures()
            UIAccessibility.post(notification: .screenChanged, argument: nil)
        } else if s.view != old.view {
            UIAccessibility.post(notification: .announcement, argument: "\(s.view.title) 시점")
        }
        // Arrival is a state transition worth one announcement.
        if s.screen == .driving, let at = s.atStation, at != old.atStation {
            UIAccessibility.post(notification: .announcement, argument: "\(at)역")
        }
        if s.doorsOpen != old.doorsOpen, s.screen == .driving {
            UIAccessibility.post(notification: .announcement, argument: s.doorsOpen ? "출입문 열림" : "출입문 닫힘")
        }
    }

    private func applyOverlay(force: Bool) {
        let s = bridge.state
        let flight = s.view.isFlight
        if force || s.screen != shownScreen || flight != shownFlight {
            shownScreen = s.screen
            shownFlight = flight
            let driving = s.screen == .driving
            let touch = touchControlsVisible
            selector.isHidden = s.screen != .selector
            map.isHidden = s.screen != .map
            pause.isHidden = s.screen != .paused
            help.isHidden = s.screen != .help
            // The dock (menu, pause, views) stays even with touch controls
            // collapsed or the engine HUD hidden; only the cluster hides.
            dock.isHidden = !driving
            driver.isHidden = !driving || flight || !touch
            // Flight controls also serve "look around" while paused.
            fly.isHidden = !(driving && flight) || !touch
            if fly.isHidden { fly.releaseAll() }
            emergency.isHidden = !driving || touch
            controlsToggle.isHidden = !driving
            overlayInsetsDirty = true
            controlsToggle.isOn = touch
            metalView.relativeLook = flight && driving
            if s.screen != .driving { dock.setDrawer(open: false) }
            needsOverlayLayout = true
            // VoiceOver order at the root: the active control layer first
            // (its own order puts 비상 first), then the dock, then the scene.
            let layers: [UIView] = [errorLabel, emergency, pause, selector, map, help, driver, fly, dock, controlsToggle, metalView, probe]
            view.accessibilityElements = layers.filter { !$0.isHidden }
        }
        switch s.screen {
        case .selector: selector.update(s); selector.startup = s.raw["startup"] as? Bool ?? (s.line.isEmpty)
        case .map: map.update(s)
        case .paused: pause.update(s)
        case .help: break
        case .driving:
            dock.update(s)
            if flight { fly.update(s) } else { driver.update(s) }
        }
        // Only a driving look-drag (not follow aim, not map/menu) is scaled
        // and inverted; flight views use relative look, also scaled.
        metalView.rawPointer = s.screen != .driving || s.followMouse
        metalView.mapZoom = s.screen == .map
        metalView.accessibilityValue = s.summary
        if needsOverlayLayout {
            needsOverlayLayout = false
            settleOverlayLayout()
        }
        updateProbe()
    }

    /// Set when overlays were shown or hidden this pass.
    private var needsOverlayLayout = false

    /// Overlays are hidden at launch and switched from the display-link tick,
    /// outside any layout pass. Suspected (not yet confirmed) cause of the
    /// iPad tap offset: a newly shown subtree may keep stale frames, and so
    /// stale accessibility frames, until the window is laid out again. Lay
    /// out now and post layoutChanged; the DEBUG log below compares window
    /// and accessibility frames to confirm or rule this out.
    private func settleOverlayLayout() {
        view.setNeedsLayout()
        view.layoutIfNeeded()
        UIAccessibility.post(notification: .layoutChanged, argument: nil)
        #if DEBUG
        if uiTestMode { logControlFrames() }
        #endif
    }

    #if DEBUG
    /// UI-test diagnostics: each visible button's window frame next to its
    /// accessibility frame (screen space). A mismatch points at stale layout
    /// or a coordinate-space problem rather than at the test.
    private func logControlFrames() {
        func walk(_ v: UIView) {
            guard !v.isHidden, v.alpha > 0.01 else { return }
            if let b = v as? ControlButton, let id = b.accessibilityIdentifier {
                let w = b.convert(b.bounds, to: nil)
                NSLog("SeoulMetal AX %@ window=%@ ax=%@", id, NSCoder.string(for: w), NSCoder.string(for: b.accessibilityFrame))
            }
            v.subviews.forEach(walk)
        }
        walk(view)
    }
    #endif

    private func updateProbe() {
        #if DEBUG
        guard uiTestMode else { return }
        let scene = sceneState
        let i = view.safeAreaInsets
        let fmt = { (v: CGFloat) in String(format: "%.0f", v) }
        let st = store.settings
        let extra: [(String, String)] = [
            ("safeArea", [i.top, i.left, i.bottom, i.right].map(fmt).joined(separator: ",")),
            ("overlayInsets", [overlayInsets.top, overlayInsets.left, overlayInsets.bottom, overlayInsets.right].map(fmt).joined(separator: ",")),
            ("maxFrameRate", String(view.window?.windowScene?.screen.maximumFramesPerSecond ?? 0)),
            ("quality", st.preset.rawValue),
            ("frameRate", st.frameRate.rawValue),
            ("renderScale", String(format: "%.2f", store.effective.renderScale)),
            ("haptics", st.hapticsEnabled ? "1" : "0"),
            ("hapticsSupported", SeoulHaptics.isSupported ? "1" : "0"),
            ("handedness", st.controlsSide.rawValue),
            ("lookSensitivity", String(format: "%.2f", st.touchSensitivity)),
            ("controlSize", st.controlSize.rawValue),
            ("invertY", st.invertY ? "1" : "0"),
            ("lowPower", st.followLowPowerMode ? "1" : "0"),
            ("systemLowPower", ProcessInfo.processInfo.isLowPowerModeEnabled ? "1" : "0"),
            ("touch", touchControlsVisible ? "1" : "0"),
            ("keyboard", keyboardAttached ? "1" : "0"),
        ]
        probe.text = bridge.state.probe(scene: scene, settingsOpen: presentedViewController != nil,
                                        catalog: bridge.catalog, extra: extra)
        probe.accessibilityValue = probe.text
        probe.accessibilityLabel = probe.text
        #endif
    }

    // MARK: Hardware keyboard — every macOS shortcut, unchanged

    private func forward(_ presses: Set<UIPress>, pressed: Bool) -> Set<UIPress> {
        var unhandled = Set<UIPress>()
        for p in presses {
            guard let key = p.key, bridge.isRunning, presentedViewController == nil,
                  !key.modifierFlags.contains(.command) else {
                unhandled.insert(p)
                continue
            }
            let usage = UInt16(key.keyCode.rawValue)
            // Esc goes through the priority key command below; a press that
            // also arrives here is sent only if that command did not just
            // run (and only once, as a tap, on key down).
            if usage == HIDKey.escape.rawValue {
                if pressed { sendEscape() } else { lastEscape = -1 }
                continue
            }
            // Hardware emergency (1, keypad 1, B, /) while driving: release
            // every touch hold and lock a finger still on the lever first,
            // exactly like the on-screen 비상.
            if pressed, bridge.state.screen == .driving,
               [HIDKey.digit1.rawValue, 0x59, HIDKey.b.rawValue, HIDKey.slash.rawValue].contains(usage) {
                bridge.releaseAllKeys()
            }
            bridge.keyRaw(usage, pressed: pressed, modifiers: HIDModifiers(key.modifierFlags))
        }
        return unhandled
    }

    /// Hardware Esc. UIKit may consume a bare Esc for its own keyboard
    /// behaviour before pressesBegan reaches this controller, so Esc is also
    /// claimed as a key command with priority over system behaviour. Offered
    /// only while this controller owns the screen: with the settings sheet
    /// (or any presentation) up, there is no command and the sheet keeps the
    /// system Esc (dismiss / cancel).
    private lazy var escapeCommand: UIKeyCommand = {
        let c = UIKeyCommand(input: UIKeyCommand.inputEscape, modifierFlags: [], action: #selector(escapePressed))
        c.wantsPriorityOverSystemBehavior = true
        return c
    }()

    private var ownsEscape: Bool { bridge.isRunning && presentedViewController == nil }

    override var keyCommands: [UIKeyCommand]? {
        ownsEscape ? [escapeCommand] : nil
    }

    override func canPerformAction(_ action: Selector, withSender sender: Any?) -> Bool {
        if action == #selector(escapePressed) { return ownsEscape }
        return super.canPerformAction(action, withSender: sender)
    }

    @objc private func escapePressed() { sendEscape() }

    /// One physical Esc press = one engine Esc tap. The key command and
    /// pressesBegan can both see the same press (same instant), so an Esc
    /// within the window of the previous one is dropped. The window slides,
    /// so the fast auto-repeat of a held Esc stays suppressed; only the
    /// first repeat after the system's initial repeat delay can pass. Kept
    /// short so a deliberate second press (resume right after pausing)
    /// always counts; a key-up seen in pressesEnded also clears it.
    private var lastEscape: CFTimeInterval = -1
    private static let escapeDedupWindow: CFTimeInterval = 0.2

    private func sendEscape() {
        guard ownsEscape else { return }
        let now = CACurrentMediaTime()
        let duplicate = lastEscape >= 0 && now - lastEscape < Self.escapeDedupWindow
        lastEscape = now
        if !duplicate { bridge.tap(.escape) }
    }

    override func pressesBegan(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        let rest = forward(presses, pressed: true)
        if !rest.isEmpty { super.pressesBegan(rest, with: event) }
    }

    override func pressesEnded(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        let rest = forward(presses, pressed: false)
        if !rest.isEmpty { super.pressesEnded(rest, with: event) }
    }

    override func pressesCancelled(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        let rest = forward(presses, pressed: false)
        if !rest.isEmpty { super.pressesCancelled(rest, with: event) }
    }
}

extension GameViewController: UIAdaptivePresentationControllerDelegate {
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        becomeFirstResponder()
        updateProbe()
    }
}

/// CADisplayLink retains its target; the proxy breaks the cycle.
@MainActor
private final class DisplayLinkProxy: NSObject {
    weak var owner: GameViewController?
    init(_ owner: GameViewController) { self.owner = owner }
    @objc func tick(_ link: CADisplayLink) {
        guard let owner else { link.invalidate(); return }
        owner.tick(link)
    }
}
