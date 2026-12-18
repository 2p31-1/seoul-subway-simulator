import UIKit

/// Full-screen overlay that lets touches fall through to the Metal view
/// except where one of its controls sits.
class PassthroughView: UIView {
    override init(frame: CGRect) {
        super.init(frame: frame)
        translatesAutoresizingMaskIntoConstraints = false
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// Opaque blocks of controls, used to tell the engine which screen-edge
    /// bands the native UI covers (seoul_metal_set_overlay_insets).
    var occupiedViews: [UIView] { [] }
    /// Called after every layout pass of this overlay (rotation, resize,
    /// controls shown or hidden), so the host recomputes HUD insets only
    /// when geometry may have changed.
    var onLayout: (() -> Void)?

    override func layoutSubviews() {
        super.layoutSubviews()
        onLayout?()
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let hit = super.hitTest(point, with: event)
        return hit === self ? nil : hit
    }

    func pin(to v: UIView) {
        NSLayoutConstraint.activate([
            leadingAnchor.constraint(equalTo: v.leadingAnchor),
            trailingAnchor.constraint(equalTo: v.trailingAnchor),
            topAnchor.constraint(equalTo: v.topAnchor),
            bottomAnchor.constraint(equalTo: v.bottomAnchor),
        ])
    }
}

/// Driving cluster: master controller on the handed side, door / reverser /
/// ATO operations on the other. The emergency brake is always visible.
final class DriverControlsView: PassthroughView {
    private let bridge: EngineBridge
    private let lever = MasterControllerView()
    private let brakeLever = MasterControllerView()
    private let leverStack = UIStackView()

    let emergency = ControlButton(title: "비상", symbol: "exclamationmark.octagon.fill", id: AccessibilityID.Drive.emergency, accessibilityLabel: "비상제동")
    private let neutral = ControlButton(title: "N", symbol: nil, id: AccessibilityID.Drive.neutral, accessibilityLabel: "중립")
    private let brakeStepUp = ControlButton(title: "제동", symbol: "chevron.down", id: AccessibilityID.Drive.brake, accessibilityLabel: "제동 한 단")
    private let release = ControlButton(title: "완해", symbol: "minus.circle", id: AccessibilityID.Drive.release, accessibilityLabel: "제동 완해")
    private let brakeApply = ControlButton(title: "투입", symbol: "plus.circle", id: AccessibilityID.Drive.brakeStep, accessibilityLabel: "제동 투입")

    private let doors = ControlButton(title: "출입문", symbol: "door.sliding.left.hand.closed", id: AccessibilityID.Drive.doors, accessibilityLabel: "출입문 열기·닫기")
    private let doorMode = ControlButton(title: "자동문", symbol: "a.circle", id: AccessibilityID.Drive.doorMode, accessibilityLabel: "출입문 자동·수동 전환")
    private let ato = ControlButton(title: "ATO", symbol: "cpu", id: AccessibilityID.Drive.ato, accessibilityLabel: "ATO 운전")
    private let reverserButtons = [
        ControlButton(title: "전진", symbol: nil, id: AccessibilityID.Drive.reverserForward, accessibilityLabel: "역전기 전진"),
        ControlButton(title: "중립", symbol: nil, id: AccessibilityID.Drive.reverserNeutral, accessibilityLabel: "역전기 중립"),
        ControlButton(title: "후진", symbol: nil, id: AccessibilityID.Drive.reverserReverse, accessibilityLabel: "역전기 후진"),
    ]
    private lazy var reverser = UIStackView(reverserButtons, axis: .horizontal, spacing: 4)

    private let leftPanel = UIStackView()
    private let rightPanel = UIStackView()
    /// Portrait only: one dark backdrop behind the whole bottom cluster so
    /// the buttons stay legible over the bright cab instruments.
    private let backdrop = OverlayStyle.panel()
    private var backdropConstraints: [NSLayoutConstraint] = []

    /// Compact-height (phone landscape) only: secondary operations fold
    /// out of the "보조" button so the forward view keeps its height.
    private let assist = ControlButton(title: "보조", symbol: "slider.horizontal.3", id: AccessibilityID.Drive.assist, accessibilityLabel: "보조 조작 펼치기")
    private let assistPanel = OverlayStyle.panel()
    private let assistGrid = UIStackView([], axis: .vertical, spacing: 6)

    private enum Mode { case portrait, landscape, compactLandscape }
    private var mode: Mode {
        if bounds.height > bounds.width { return .portrait }
        return traitCollection.verticalSizeClass == .compact ? .compactLandscape : .landscape
    }
    private var lastMode: Mode?

    /// VoiceOver order: 비상 first, then the levers and the rest of the
    /// handed column, then operations (audit: EB within a few swipes).
    override var accessibilityElements: [Any]? {
        get {
            let order: [UIView] = [emergency, lever, brakeLever, neutral, brakeStepUp, doors, ato, assist]
                + reverserButtons + [doorMode, release, brakeApply]
            return order.filter { !$0.isHidden && $0.window != nil && !hiddenAncestor($0) }
        }
        set {}
    }

    private func hiddenAncestor(_ v: UIView) -> Bool {
        var p = v.superview
        while let s = p, s !== self { if s.isHidden { return true }; p = s.superview }
        return false
    }

    /// Any real control under the finger wins. Only a touch that would
    /// otherwise fall through to the cab is given to a lever whose end it
    /// just passes (the outer edge of B8/EB or P5): the lever's stack
    /// clips hit-testing to its own bounds, so the lever cannot do it itself.
    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        if let hit = super.hitTest(point, with: event) { return hit }
        guard !isHidden, isUserInteractionEnabled, alpha > 0.01 else { return nil }
        for l in [lever, brakeLever]
        where !l.isHidden && l.isUserInteractionEnabled && l.isEnabled && l.alpha > 0.01
            && l.window != nil && !hiddenAncestor(l) {
            if l.endZoneContains(convert(point, to: l)) { return l }
        }
        return nil
    }

    override var occupiedViews: [UIView] {
        switch mode {
        case .portrait: return [backdrop]
        case .landscape: return [leftPanel, rightPanel, leverStack]
        case .compactLandscape:
            return [leftPanel, rightPanel, leverStack] + (assistPanel.isHidden ? [] : [assistPanel])
        }
    }
    private var layoutConstraints: [NSLayoutConstraint] = []

    var controlsOnLeft = false { didSet { if controlsOnLeft != oldValue { relayout() } } }
    var brakeAtTop = false { didSet { lever.brakeAtTop = brakeAtTop; brakeLever.brakeAtTop = brakeAtTop } }

    init(bridge: EngineBridge) {
        self.bridge = bridge
        super.init(frame: .zero)
        accessibilityIdentifier = AccessibilityID.Drive.root

        lever.accessibilityIdentifier = AccessibilityID.Drive.power
        lever.handleName = "마스콘"
        lever.onChange = { [weak self, unowned lever] v in self?.sendNotch(v, from: lever) }
        lever.engineNotch = { [weak self] in self?.engineNotchForFrom() ?? 0 }
        // The "제동 한 단" button keeps seoul.drive.brake on every vehicle;
        // the split-handle brake lever has its own identifier.
        brakeLever.accessibilityIdentifier = AccessibilityID.Drive.brakeLever
        brakeLever.handleName = "제동 핸들"
        brakeLever.maxValue = 0
        brakeLever.onChange = { [weak self, unowned brakeLever] v in self?.sendNotch(v, from: brakeLever) }
        brakeLever.engineNotch = { [weak self] in self?.engineNotchForFrom() ?? 0 }

        emergency.style = .danger
        // A lever drag must not also fire the emergency (and vice versa):
        // exclusive touch blocks the other control while one is tracking.
        // EB must work even while another finger is on the lever; the lever
        // then locks that finger (MasterControllerView.lockCurrentTouch).
        // A lever drag never fires EB because the touch stays with the lever.
        // Emergency acts on touch-down: no delay between intent and brake.
        emergency.onHold = { [weak self] down in
            guard down, let self else { return }
            SeoulHaptics.shared.warning()
            self.bridge.emergency()
            // Split handle: EB is a brake-handle position.
            if self.brakeLever.isHidden { self.lever.engineValue = -9 } else { self.brakeLever.engineValue = -9 }
            UIAccessibility.post(notification: .announcement, argument: "비상제동")
        }
        neutral.onTap = { [weak self] in self?.bridge.tap(.n) }
        // Held step keys use the engine's own notch repeat (310/135 ms).
        brakeStepUp.onHold = { [weak self] down in self?.bridge.key(.s, pressed: down) }
        release.onHold = { [weak self] down in self?.bridge.key(.comma, pressed: down) }
        brakeApply.onHold = { [weak self] down in self?.bridge.key(.period, pressed: down) }

        doors.onTap = { [weak self] in
            self?.bridge.tap(.space)
            SeoulHaptics.shared.doorChime()
        }
        doorMode.onTap = { [weak self] in self?.bridge.tap(.x) }
        // F toggles ATO; when switching on, the engine refuses with doors open
        // or the buzzer sounding, so use dispatch to learn the result.
        // ATO stays tappable so it can always be switched off and, when it
        // cannot start, says why instead of silently greying out.
        ato.onTap = { [weak self] in
            guard let self else { return }
            // dispatch only switches on (true if already on); F switches off.
            if self.bridge.state.ato {
                self.bridge.tap(.f)
            } else if !self.bridge.command(["cmd": "dispatch"]) {
                SeoulHaptics.shared.warning()
                UIAccessibility.post(notification: .announcement, argument: self.atoReason(self.bridge.state))
            }
        }
        ato.activeTint = .systemGreen

        for (i, b) in reverserButtons.enumerated() {
            let value = [1, 0, -1][i]
            b.onTap = { [weak self] in
                guard let self else { return }
                if !self.bridge.command(["cmd": "reverser", "value": value]) { SeoulHaptics.shared.warning() }
            }
        }
        emergency.heightAnchor.constraint(greaterThanOrEqualToConstant: OverlayStyle.minSide(for: traitCollection) + 8).isActive = true

        leverStack.axis = .horizontal
        leverStack.spacing = 8
        leverStack.alignment = .fill
        leverStack.translatesAutoresizingMaskIntoConstraints = false
        leverStack.addArrangedSubview(brakeLever)
        leverStack.addArrangedSubview(lever)
        brakeLever.isHidden = true

        backdrop.translatesAutoresizingMaskIntoConstraints = false
        backdrop.isUserInteractionEnabled = false
        addSubview(backdrop)
        for p in [leftPanel, rightPanel] {
            p.axis = .vertical
            p.spacing = 8
            p.alignment = .fill
            p.translatesAutoresizingMaskIntoConstraints = false
            addSubview(p)
        }
        addSubview(leverStack)

        assist.onTap = { [weak self] in self?.setAssist(open: self?.assistPanel.isHidden ?? false) }
        assistPanel.translatesAutoresizingMaskIntoConstraints = false
        assistPanel.isHidden = true
        assistPanel.contentView.addSubview(assistGrid)
        addSubview(assistPanel)
        NSLayoutConstraint.activate([
            assistGrid.leadingAnchor.constraint(equalTo: assistPanel.contentView.leadingAnchor, constant: 8),
            assistGrid.trailingAnchor.constraint(equalTo: assistPanel.contentView.trailingAnchor, constant: -8),
            assistGrid.topAnchor.constraint(equalTo: assistPanel.contentView.topAnchor, constant: 8),
            assistGrid.bottomAnchor.constraint(equalTo: assistPanel.contentView.bottomAnchor, constant: -8),
        ])
        registerForTraitChanges([UITraitVerticalSizeClass.self]) { (self: Self, _: UITraitCollection) in
            self.relayout()
        }
        relayout()
    }

    /// Called when the assist panel opens, so the host closes the drawer.
    var onAssistOpen: (() -> Void)?

    /// Phone landscape pillars (left, right edges in `view`'s coordinates),
    /// or nil in other layouts.
    func pillarBands(in view: UIView) -> (left: CGFloat, right: CGFloat)? {
        guard mode == .compactLandscape, !isHidden else { return nil }
        let mid = view.bounds.midX
        var left: CGFloat = view.safeAreaLayoutGuide.layoutFrame.minX
        var right: CGFloat = view.safeAreaLayoutGuide.layoutFrame.maxX
        for v in [leftPanel, rightPanel, leverStack] where !v.isHidden {
            let f = v.convert(v.bounds, to: view)
            if f.midX < mid { left = max(left, f.maxX) } else { right = min(right, f.minX) }
        }
        return (left, right)
    }

    func closeAssist() { if !assistPanel.isHidden { setAssist(open: false) } }

    private func setAssist(open: Bool) {
        if open { onAssistOpen?() }
        assistPanel.isHidden = !open
        assist.isOn = open
        assist.accessibilityLabel = open ? "보조 조작 접기" : "보조 조작 펼치기"
        setNeedsLayout()
        if open { UIAccessibility.post(notification: .layoutChanged, argument: reverserButtons[0]) }
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func layoutSubviews() {
        super.layoutSubviews()
        if lastMode != mode { relayout() }
    }

    /// Landscape: lever column at the handed edge, operations at the other.
    /// Portrait (iPhone held upright): lever lies horizontally along the
    /// bottom so the thumb sweeps it, operations stack above.
    private func relayout() {
        let mode = self.mode
        lastMode = mode
        let portrait = mode == .portrait
        NSLayoutConstraint.deactivate(layoutConstraints)
        layoutConstraints.removeAll()
        for v in leftPanel.arrangedSubviews + rightPanel.arrangedSubviews + assistGrid.arrangedSubviews { v.removeFromSuperview() }
        leftPanel.distribution = .fill
        rightPanel.distribution = .fill
        assistPanel.isHidden = true
        assist.isOn = false
        if mode == .compactLandscape {
            NSLayoutConstraint.deactivate(backdropConstraints)
            backdropConstraints = []
            backdrop.isHidden = true
            layoutCompactLandscape()
            return
        }

        let safe = safeAreaLayoutGuide
        let edge: CGFloat = traitCollection.userInterfaceIdiom == .pad ? 24 : 12
        let leverSide = controlsOnLeft ? leftPanel : rightPanel
        let opsSide = controlsOnLeft ? rightPanel : leftPanel
        let steps = UIStackView([release, brakeApply], axis: .horizontal)
        let stopRow = UIStackView([neutral, brakeStepUp], axis: .horizontal)
        let doorRow = UIStackView([doors, doorMode], axis: .horizontal)

        NSLayoutConstraint.deactivate(backdropConstraints)
        backdropConstraints = []
        backdrop.isHidden = !portrait
        if portrait {
            backdropConstraints = [
                backdrop.leadingAnchor.constraint(equalTo: leadingAnchor),
                backdrop.trailingAnchor.constraint(equalTo: trailingAnchor),
                backdrop.bottomAnchor.constraint(equalTo: bottomAnchor),
                backdrop.topAnchor.constraint(equalTo: leftPanel.topAnchor, constant: -10),
                backdrop.topAnchor.constraint(lessThanOrEqualTo: rightPanel.topAnchor, constant: -10),
            ]
            NSLayoutConstraint.activate(backdropConstraints)
            lever.axis = .horizontal
            brakeLever.axis = .horizontal
            leverStack.axis = .vertical
            [stopRow, steps, emergency].forEach(leverSide.addArrangedSubview)
            [reverser, doorRow, ato].forEach(opsSide.addArrangedSubview)
            layoutConstraints += [
                leverStack.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: edge),
                leverStack.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -edge),
                leverStack.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
                leftPanel.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: edge),
                rightPanel.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -edge),
                leftPanel.bottomAnchor.constraint(equalTo: leverStack.topAnchor, constant: -10),
                rightPanel.bottomAnchor.constraint(equalTo: leverStack.topAnchor, constant: -10),
                leftPanel.widthAnchor.constraint(equalTo: safe.widthAnchor, multiplier: 0.44),
                rightPanel.widthAnchor.constraint(equalTo: safe.widthAnchor, multiplier: 0.44),
            ]
        } else {
            lever.axis = .vertical
            brakeLever.axis = .vertical
            leverStack.axis = .horizontal
            [stopRow, steps, emergency].forEach(leverSide.addArrangedSubview)
            [reverser, doorRow, ato].forEach(opsSide.addArrangedSubview)
            let leverHeight = leverStack.heightAnchor.constraint(equalTo: safe.heightAnchor, multiplier: 0.62)
            leverHeight.priority = .defaultHigh
            layoutConstraints += [
                leverHeight,
                leverStack.heightAnchor.constraint(lessThanOrEqualToConstant: 520),
                leverStack.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
                leftPanel.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: edge),
                rightPanel.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -edge),
                leftPanel.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
                rightPanel.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
                leftPanel.widthAnchor.constraint(equalToConstant: traitCollection.userInterfaceIdiom == .pad ? 220 : 176),
                rightPanel.widthAnchor.constraint(equalTo: leftPanel.widthAnchor),
            ]
            // Lever stands at the handed screen edge, its button column
            // just inside it; operations take the opposite edge.
            if controlsOnLeft {
                layoutConstraints.removeAll { $0.firstAnchor === leftPanel.leadingAnchor }
                layoutConstraints += [
                    leverStack.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: edge),
                    leftPanel.leadingAnchor.constraint(equalTo: leverStack.trailingAnchor, constant: 10),
                ]
            } else {
                layoutConstraints.removeAll { $0.firstAnchor === rightPanel.trailingAnchor }
                layoutConstraints += [
                    leverStack.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -edge),
                    rightPanel.trailingAnchor.constraint(equalTo: leverStack.leadingAnchor, constant: -10),
                ]
            }
        }
        NSLayoutConstraint.activate(layoutConstraints)
    }

    /// The top bar, set by the host once both views share a window. Its height
    /// follows its labels, so the phone-landscape pillars use the real frame.
    weak var topBar: UIView? { didSet { relayout() } }

    /// Phone landscape (compact height): two thin full-height pillars at the
    /// screen edges, so the engine HUD (speed, limit, notch) and the forward
    /// view keep the middle. Handed edge: lever + [비상, N, 제동]. Other edge:
    /// [출입문, ATO, 보조]; 보조 folds out reverser, door mode, 완해/투입.
    private func layoutCompactLandscape() {
        let safe = safeAreaLayoutGuide
        let edge: CGFloat = 10
        let side = OverlayStyle.minSide(for: traitCollection)
        let leverSide = controlsOnLeft ? leftPanel : rightPanel
        let opsSide = controlsOnLeft ? rightPanel : leftPanel
        lever.axis = .vertical
        brakeLever.axis = .vertical
        leverStack.axis = .horizontal
        // Thumb zone is at the bottom: 제동 on top, N as a buffer, 비상 last,
        // with a wider gap before it. Same order on either hand.
        [brakeStepUp, neutral, emergency].forEach(leverSide.addArrangedSubview)
        leverSide.setCustomSpacing(16, after: neutral)
        [doors, ato, assist].forEach(opsSide.addArrangedSubview)
        leverSide.distribution = .fillEqually
        opsSide.distribution = .fillEqually
        [reverser, UIStackView([doorMode], axis: .horizontal), UIStackView([release, brakeApply], axis: .horizontal)]
            .forEach(assistGrid.addArrangedSubview)
        // Both pillars start below the top bar row: the dock bar may reach
        // either edge (left hand, split lever, large controls) and the touch
        // toggle sits top-right. Still ≥ 55 % of the height, so they remain
        // side bands for the engine HUD.
        let pillarTop = side + 20
        let leverPreferred = leverStack.topAnchor.constraint(equalTo: safe.topAnchor, constant: pillarTop)
        leverPreferred.priority = .defaultHigh
        layoutConstraints.append(leverStack.topAnchor.constraint(greaterThanOrEqualTo: safe.topAnchor, constant: pillarTop))
        if let topBar {
            layoutConstraints.append(leverStack.topAnchor.constraint(greaterThanOrEqualTo: topBar.bottomAnchor, constant: 8))
        }
        layoutConstraints += [
            leverPreferred,
            leverStack.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
            leverStack.widthAnchor.constraint(equalToConstant: brakeLever.isHidden ? 68 : 140),
            leverSide.topAnchor.constraint(equalTo: leverStack.topAnchor),
            leverSide.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
            leverSide.widthAnchor.constraint(equalToConstant: side),
            opsSide.topAnchor.constraint(equalTo: leverStack.topAnchor),
            opsSide.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -edge),
            opsSide.widthAnchor.constraint(equalToConstant: side + 8),
            assistPanel.topAnchor.constraint(equalTo: opsSide.topAnchor),
            assistPanel.widthAnchor.constraint(equalToConstant: 3 * side + 28),
        ]
        if controlsOnLeft {
            layoutConstraints += [
                leverStack.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: edge),
                leverSide.leadingAnchor.constraint(equalTo: leverStack.trailingAnchor, constant: 8),
                opsSide.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -edge),
                assistPanel.trailingAnchor.constraint(equalTo: opsSide.leadingAnchor, constant: -8),
            ]
        } else {
            layoutConstraints += [
                leverStack.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -edge),
                leverSide.trailingAnchor.constraint(equalTo: leverStack.leadingAnchor, constant: -8),
                opsSide.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: edge),
                assistPanel.leadingAnchor.constraint(equalTo: opsSide.trailingAnchor, constant: 8),
            ]
        }
        NSLayoutConstraint.activate(layoutConstraints)
    }

    // MARK: Engine sync

    /// Lever moves are absolute. Power is refused, not queued, until the
    /// departure buzzer ends and the doors are closed (macOS rule: a rejected
    /// W/Z must be released and pressed again); the lever then springs back
    /// to the engine value when the finger lifts.
    /// Once power is refused in an input session (one finger on one lever,
    /// or one VoiceOver step), power stays refused for that session even if
    /// the train becomes ready: moving to another P notch is not a fresh
    /// input (macOS: release W/Z and press again). Braking always applies.
    private func sendNotch(_ v: Int, from lever: MasterControllerView) {
        guard v != lever.sessionLastSent else { return }
        lever.sessionLastSent = v
        let s = bridge.state
        // After a refusal every positive notch is blocked for the session,
        // whatever the current engine notch; before one, power above the
        // current notch needs traction_ready.
        if v > 0, lever.sessionPowerRefused || (v > s.notchIndex && !s.tractionReady) {
            if !lever.sessionPowerRefused { SeoulHaptics.shared.warning() }
            lever.sessionPowerRefused = true
            return
        }
        // `from` = engine notch at gesture start. False means refused (no
        // traction yet, EB/brake → power, or the notch moved under us, e.g.
        // EB): end this finger's session and never resend.
        if bridge.setNotch(v, from: lever.sessionFrom) {
            lever.sessionFrom = v // chain: next step is checked against this
        } else {
            lever.sessionPowerRefused = true
            SeoulHaptics.shared.warning()
            lever.endSessionNow()
        }
    }

    /// The notch the engine compares `from` with: its drive notch, or 0
    /// while ATO drives (host.rs: `if d.ato.is_some() { 0 } else { d.notch }`).
    private func engineNotchForFrom() -> Int {
        // Read now, not the ≤ 0.25 s old poll (engine advice).
        let s = bridge.peekState() ?? bridge.state
        return s.ato ? 0 : s.notchIndex
    }

    private func atoReason(_ s: EngineState) -> String {
        if !s.atoAvailable { return "이 계통은 ATO를 지원하지 않습니다." }
        if s.atStation == nil, s.speedKmh < 0.5 { return "ATO는 정차역에서 켤 수 있습니다." }
        if s.doorsOpen { return "ATO는 출입문을 닫은 뒤 켤 수 있습니다." }
        if (s.raw["buzzer_active"] as? NSNumber)?.boolValue == true { return "출발 부저가 끝난 뒤 ATO를 켤 수 있습니다." }
        if s.reverser != "F" { return "ATO는 역전기를 전진에 둔 뒤 켤 수 있습니다." }
        return "지금은 ATO를 켤 수 없습니다. 정차역에서 출입문을 닫고 출발 준비가 되면 다시 시도하세요."
    }

    private var lastView: EngineState.View?

    func update(_ s: EngineState) {
        // A new view starts uncovered, however it was chosen (bar, keyboard).
        if lastView != s.view {
            if lastView != nil { closeAssist() }
            lastView = s.view
        }
        lever.minValue = s.notchMin
        lever.maxValue = s.notchMax
        brakeLever.minValue = s.notchMin
        if s.splitHandle != !brakeLever.isHidden, mode == .compactLandscape {
            brakeLever.isHidden = !s.splitHandle
            relayout()
        }
        lever.blocksPowerWhileBraking = s.splitHandle
        if s.splitHandle {
            brakeLever.isHidden = false
            lever.handleName = "역행 핸들"
            lever.minValue = 0
            lever.includesEmergency = false
            lever.engineValue = max(0, s.notchIndex)
            brakeLever.engineValue = min(0, s.notchIndex)
        } else {
            brakeLever.isHidden = true
            lever.handleName = "마스콘"
            lever.includesEmergency = true
            lever.engineValue = s.notchIndex
        }
        // The engine refuses traction until the departure buzzer ends; show it.
        lever.alpha = s.tractionReady || s.notchIndex <= 0 ? 1 : 0.75
        // Levers stay live under ATO so the driver can take over directly.

        doors.isOn = s.doorsOpen
        let moving = (s.raw["doors_moving"] as? NSNumber)?.boolValue == true
        doors.accessibilityValue = moving ? (s.doorsOpen ? "열리는 중" : "닫히는 중") : (s.doorsOpen ? "열림" : "닫힘")
        doors.setSymbol(s.doorsOpen ? "door.sliding.left.hand.open" : "door.sliding.left.hand.closed")
        doors.isEnabled = s.speedKmh < 0.5
        doorMode.setTitle(s.doorMode == "manual" ? "수동문" : "자동문")
        doorMode.setSymbol(s.doorMode == "manual" ? "m.circle" : "a.circle")
        doorMode.accessibilityValue = s.doorMode == "manual" ? "수동" : "자동"
        ato.isOn = s.ato
        // ato_available: the route supports ATO. ato_ready: it can start now.
        let atoReady = s.atoAvailable && ((s.raw["ato_ready"] as? NSNumber)?.boolValue ?? false)
        ato.accessibilityValue = s.ato ? "켜짐" : atoReady ? "꺼짐" : "지금은 사용할 수 없음"
        ato.accessibilityHint = s.ato || atoReady ? nil : atoReason(s)
        ato.setTitle(s.ato || atoReady ? "ATO" : "ATO 불가")
        assist.setTitle("보조·\(s.reverserSpoken)")
        assist.accessibilityValue = "역전기 \(s.reverserSpoken)"

        let selected = s.reverser == "F" ? 0 : s.reverser == "R" ? 2 : 1
        let canShift = (s.raw["reverser_ready"] as? NSNumber)?.boolValue
            ?? (s.speedKmh < 0.5 && s.notchIndex == 0 && !s.ato)
        for (i, b) in reverserButtons.enumerated() {
            b.isOn = i == selected
            b.isEnabled = canShift || i == selected
        }
    }
}
