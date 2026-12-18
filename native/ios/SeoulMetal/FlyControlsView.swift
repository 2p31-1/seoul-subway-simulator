import UIKit

/// Virtual stick that holds W/A/S/D like keys, so free (9) and flight (0)
/// views move exactly as on macOS. Direction is digital per axis with a dead
/// zone; diagonal holds two keys.
final class JoystickView: UIControl {
    var onKeys: ((Set<HIDKey>) -> Void)?
    private var held: Set<HIDKey> = [] { didSet { if held != oldValue { onKeys?(held); setNeedsDisplay() } } }
    private var knob: CGPoint = .zero
    /// Pending end of a VoiceOver nudge; cancelled by a newer nudge, a touch
    /// or a forced release so an old timer never cuts a newer hold short.
    private var nudgeWork: DispatchWorkItem?
    /// Set by a forced release (emergency, overlay hidden, scene resign)
    /// while a finger is still down: that finger moves nothing until lifted.
    private var latched = false

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = false
        translatesAutoresizingMaskIntoConstraints = false
        isAccessibilityElement = true
        accessibilityIdentifier = AccessibilityID.Flight.stick
        accessibilityLabel = "이동 스틱"
        accessibilityHint = "위·아래로 쓸어 전진·후진, 동작 메뉴로 좌우 이동합니다."
        accessibilityTraits = .adjustable
        accessibilityCustomActions = [
            UIAccessibilityCustomAction(name: "왼쪽으로 이동") { [weak self] _ in self?.nudge(.a); return true },
            UIAccessibilityCustomAction(name: "오른쪽으로 이동") { [weak self] _ in self?.nudge(.d); return true },
        ]
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override var intrinsicContentSize: CGSize { CGSize(width: 150, height: 150) }

    override func draw(_ rect: CGRect) {
        let r = min(bounds.width, bounds.height) / 2
        let c = CGPoint(x: bounds.midX, y: bounds.midY)
        UIColor.black.withAlphaComponent(0.35).setFill()
        UIBezierPath(arcCenter: c, radius: r - 2, startAngle: 0, endAngle: .pi * 2, clockwise: true).fill()
        UIColor.white.withAlphaComponent(0.25).setStroke()
        let ring = UIBezierPath(arcCenter: c, radius: r - 2, startAngle: 0, endAngle: .pi * 2, clockwise: true)
        ring.lineWidth = 1.5
        ring.stroke()
        for (k, a) in [(HIDKey.w, -CGFloat.pi / 2), (.s, .pi / 2), (.a, .pi), (.d, 0)] {
            let p = CGPoint(x: c.x + cos(a) * (r - 18), y: c.y + sin(a) * (r - 18))
            (held.contains(k) ? UIColor.systemYellow : UIColor.white.withAlphaComponent(0.5)).setFill()
            UIBezierPath(arcCenter: p, radius: 4, startAngle: 0, endAngle: .pi * 2, clockwise: true).fill()
        }
        UIColor.white.withAlphaComponent(0.85).setFill()
        UIBezierPath(arcCenter: CGPoint(x: c.x + knob.x, y: c.y + knob.y), radius: r * 0.32, startAngle: 0, endAngle: .pi * 2, clockwise: true).fill()
    }

    override func beginTracking(_ t: UITouch, with e: UIEvent?) -> Bool {
        latched = false
        nudgeWork?.cancel()
        nudgeWork = nil
        track(t)
        return true
    }
    override func continueTracking(_ t: UITouch, with e: UIEvent?) -> Bool {
        guard !latched else { return false }
        track(t)
        return true
    }
    override func endTracking(_ t: UITouch?, with e: UIEvent?) { release(); latched = false }
    override func cancelTracking(with e: UIEvent?) { release(); latched = false }

    override var isEnabled: Bool { didSet { if !isEnabled { release() } } }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window == nil { release() }
    }

    private func track(_ t: UITouch) {
        let r = min(bounds.width, bounds.height) / 2
        var v = CGPoint(x: t.location(in: self).x - bounds.midX, y: t.location(in: self).y - bounds.midY)
        let len = hypot(v.x, v.y)
        let limit = r * 0.6
        if len > limit { v = CGPoint(x: v.x / len * limit, y: v.y / len * limit) }
        knob = v
        let dead = r * 0.18
        var keys: Set<HIDKey> = []
        if v.y < -dead { keys.insert(.w) }
        if v.y > dead { keys.insert(.s) }
        if v.x < -dead { keys.insert(.a) }
        if v.x > dead { keys.insert(.d) }
        held = keys
        setNeedsDisplay()
    }

    func release() {
        nudgeWork?.cancel()
        nudgeWork = nil
        if isTracking { latched = true }
        knob = .zero
        held = []
        setNeedsDisplay()
    }

    /// True when this view or any ancestor (the fly overlay) is hidden.
    private var hiddenInHierarchy: Bool {
        var v: UIView? = self
        while let cur = v { if cur.isHidden { return true }; v = cur.superview }
        return false
    }

    // VoiceOver: a short forward/back nudge.
    override func accessibilityIncrement() { nudge(.w) }
    override func accessibilityDecrement() { nudge(.s) }
    private func nudge(_ k: HIDKey) {
        guard isEnabled, window != nil, !isTracking, !hiddenInHierarchy else { return }
        nudgeWork?.cancel()
        held = [k]
        let work = DispatchWorkItem { [weak self] in
            self?.nudgeWork = nil
            self?.held = []
        }
        nudgeWork = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: work)
    }
}

/// Free / flight view: stick on one side, climb/descend and speed on the other.
/// The emergency brake stays reachable here too (UI test contract).
final class FlyControlsView: PassthroughView {
    private let bridge: EngineBridge
    private let stick = JoystickView()
    private let up = ControlButton(title: "상승", symbol: "arrow.up.to.line", id: AccessibilityID.Flight.up)
    private let down = ControlButton(title: "하강", symbol: "arrow.down.to.line", id: AccessibilityID.Flight.down)
    private let faster = ControlButton(title: "빠르게", symbol: "hare", id: AccessibilityID.Flight.speedUp, accessibilityLabel: "이동 속도 올리기")
    private let slower = ControlButton(title: "느리게", symbol: "tortoise", id: AccessibilityID.Flight.speedDown, accessibilityLabel: "이동 속도 내리기")
    private let speedLabel = UILabel()
    let emergency = ControlButton(title: "비상", symbol: "exclamationmark.octagon.fill", id: AccessibilityID.Drive.emergency, accessibilityLabel: "비상제동")
    private var heldStick: Set<HIDKey> = []
    /// E/Q the climb buttons pressed; a release only goes out for these, so
    /// a late finger lift or VoiceOver timer after releaseAll() sends nothing.
    private var heldClimb: Set<HIDKey> = []
    private var sideConstraints: [NSLayoutConstraint] = []
    private var releaseObserver: NSObjectProtocol?
    /// 상승/하강 stack: vertical when there is height, side by side when the
    /// window is short so the column (and 비상) stays below the top bar.
    private lazy var climbRow = UIStackView([up, down], axis: .vertical, spacing: 8)
    /// 느리게/빠르게: full width, one above the other, while there is height.
    /// The 72 pt side-by-side pair with titles failed the audit's "Text
    /// clipped" check in builds 7–12 (isolation e: vertical passes), so a
    /// pair is only ever side by side as icons.
    private lazy var speedRow = UIStackView([slower, faster], axis: .vertical, spacing: 8)
    private lazy var rightColumn = UIStackView([climbRow, speedRow, emergency], axis: .vertical, spacing: 8)
    private lazy var stickTop = stick.topAnchor.constraint(greaterThanOrEqualTo: safeAreaLayoutGuide.topAnchor, constant: 70)
    private lazy var columnTop = rightColumn.topAnchor.constraint(greaterThanOrEqualTo: safeAreaLayoutGuide.topAnchor, constant: 70)
    /// Pulls the column to the smallest height its content allows. Without
    /// it the only vertical limits were inequalities and Auto Layout
    /// stretched 상승/하강 to 283 pt (build 7). At fitting-size priority it
    /// never beats a button's or the label's own content size, so no text
    /// inside the column is squeezed (a fixed 980 row height could).
    private lazy var columnHug: NSLayoutConstraint = {
        let c = rightColumn.heightAnchor.constraint(equalToConstant: 0)
        c.priority = .fittingSizeLevel
        return c
    }()

    var controlsOnLeft = false { didSet { if oldValue != controlsOnLeft { place() } } }

    override var occupiedViews: [UIView] { [stick, rightColumn] }

    init(bridge: EngineBridge) {
        self.bridge = bridge
        super.init(frame: .zero)
        stick.onKeys = { [weak self] keys in self?.applyStick(keys) }
        up.onHold = { [weak self] d in self?.climb(.e, d) }
        up.accessibilityHoldDuration = 0.4
        down.accessibilityHoldDuration = 0.4
        down.onHold = { [weak self] d in self?.climb(.q, d) }
        faster.repeats = true
        slower.repeats = true
        // A repeat timer that outlives a hide (no touch cancel) sends nothing.
        faster.onHold = { [weak self] d in if d, let self, self.acceptsInput { self.bridge.tap(.equal) } }
        slower.onHold = { [weak self] d in if d, let self, self.acceptsInput { self.bridge.tap(.minus) } }
        emergency.style = .danger
        emergency.onHold = { [weak self] d in
            guard d else { return }
            SeoulHaptics.shared.warning()
            self?.bridge.emergency()
        }
        // Dynamic Type: 13 pt at the default size, scaled like caption1.
        // No line limit and no shrink: the label wraps and takes the height
        // its scaled font needs at the column width, so nothing can clip at
        // any Dynamic Type size (builds 7 and 9 flagged "Text clipped").
        speedLabel.font = UIFontMetrics(forTextStyle: .caption1)
            .scaledFont(for: .monospacedDigitSystemFont(ofSize: 13, weight: .semibold))
        speedLabel.adjustsFontForContentSizeCategory = true
        speedLabel.numberOfLines = 0
        speedLabel.adjustsFontSizeToFitWidth = false
        speedLabel.lineBreakMode = .byWordWrapping
        speedLabel.textColor = .white
        speedLabel.textAlignment = .center
        speedLabel.setContentCompressionResistancePriority(.required, for: .vertical)
        speedLabel.setContentHuggingPriority(.required, for: .vertical)
        speedLabel.translatesAutoresizingMaskIntoConstraints = false
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.setNeedsLayout()
        }
        rightColumn.distribution = .fill
        rightColumn.alignment = .fill
        rightColumn.insertArrangedSubview(speedLabel, at: 1)
        addSubview(stick)
        addSubview(rightColumn)
        let stickPreferred = stick.widthAnchor.constraint(equalToConstant: traitCollection.userInterfaceIdiom == .pad ? 200 : 150)
        stickPreferred.priority = .defaultHigh
        let columnPreferred = rightColumn.widthAnchor.constraint(equalToConstant: 150)
        columnPreferred.priority = .defaultHigh
        NSLayoutConstraint.activate([
            // Preferred size, shrinking on narrow windows (320 pt phone,
            // 375 pt iPad Split View) so stick and column never overlap.
            stickPreferred,
            stick.widthAnchor.constraint(lessThanOrEqualTo: safeAreaLayoutGuide.widthAnchor, multiplier: 0.42),
            stick.widthAnchor.constraint(greaterThanOrEqualToConstant: 110),
            stick.heightAnchor.constraint(equalTo: stick.widthAnchor),
            stick.bottomAnchor.constraint(equalTo: safeAreaLayoutGuide.bottomAnchor, constant: -16),
            rightColumn.bottomAnchor.constraint(equalTo: safeAreaLayoutGuide.bottomAnchor, constant: -16),
            columnPreferred,
            rightColumn.widthAnchor.constraint(lessThanOrEqualTo: safeAreaLayoutGuide.widthAnchor, multiplier: 0.42),
            // Never under the top bar / controls toggle (constant set in
            // layoutSubviews from the scaled control size).
            stickTop,
            columnTop,
            columnHug,
        ])
        place()
        // Emergency brake and every bridge.releaseAllKeys(): drop the stick
        // and climb keys too, and latch a finger still on the stick.
        releaseObserver = NotificationCenter.default.addObserver(forName: .seoulReleaseHolds, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.releaseAll() }
        }
    }

    private var acceptsInput: Bool { !isHidden && window != nil }

    /// VoiceOver order: 비상 first (the overlay precedes the dock in the root
    /// order), then stick, climb, speed and the speed readout. Only what is
    /// on screen; every control stays reachable.
    override var accessibilityElements: [Any]? {
        get {
            let order: [UIView] = [emergency, stick, up, down, slower, faster, speedLabel]
            return order.filter { v in
                guard !v.isHidden, v.window != nil, !hiddenAncestor(v) else { return false }
                return v !== speedLabel || !(speedLabel.text ?? "").isEmpty
            }
        }
        set {}
    }

    private func hiddenAncestor(_ v: UIView) -> Bool {
        var p = v.superview
        while let s = p, s !== self { if s.isHidden { return true }; p = s.superview }
        return false
    }

    override var isHidden: Bool { didSet { if isHidden { releaseAll() } } }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window == nil { releaseAll() }
    }

    override func layoutSubviews() {
        let side = max(44, OverlayStyle.minSide(for: traitCollection))
        let reserve = max(46, side) + 16
        if stickTop.constant != reserve { stickTop.constant = reserve }
        if columnTop.constant != reserve { columnTop.constant = reserve }
        let safe = bounds.inset(by: safeAreaInsets)
        let available = safe.height - reserve - 16
        let width = rightColumn.bounds.width > 0 ? rightColumn.bounds.width : min(150, safe.width * 0.42)
        guard available > 0, width > 0 else { super.layoutSubviews(); return }
        // Arrangement from measured heights at full column width. Every
        // titled button is full width; a pair goes side by side (half width)
        // only as icons, keeping its VoiceOver label: first 느리게/빠르게,
        // then 상승/하강. 비상 always keeps its title.
        let key = FitKey(category: traitCollection.preferredContentSizeCategory, width: width, height: available, side: side)
        if key != fitKey {
            fitKey = key
            if foldSpeed || foldClimb {
                apply(foldSpeed: false, foldClimb: false)
                setNeedsLayout()   // measure again with every title shown
            }
        }
        if !foldSpeed && !foldClimb {
            let label = fittingHeight(speedLabel, width: width)
            let rows = [up, down, slower, faster, emergency].map { fittingHeight($0, width: width) }
            let gap: CGFloat = 8
            let labelBlock = label > 0 ? label + gap : 0
            let full = rows.reduce(0, +) + 4 * gap + labelBlock
            // A folded pair is one icon-only row at the control minimum.
            let speedFolded = rows[0] + rows[1] + side + rows[4] + 3 * gap + labelBlock
            if full > available {
                apply(foldSpeed: true, foldClimb: speedFolded > available)
                setNeedsLayout()
            }
        }
        super.layoutSubviews()
    }

    private struct FitKey: Equatable {
        var category: UIContentSizeCategory
        var width: CGFloat
        var height: CGFloat
        var side: CGFloat
    }
    private var fitKey: FitKey?
    private var foldSpeed = false
    private var foldClimb = false

    private func apply(foldSpeed fs: Bool, foldClimb fc: Bool) {
        if fs != foldSpeed {
            foldSpeed = fs
            speedRow.axis = fs ? .horizontal : .vertical
            speedRow.spacing = fs ? 6 : 8
            slower.setTitle(fs ? nil : "느리게")
            faster.setTitle(fs ? nil : "빠르게")
        }
        if fc != foldClimb {
            foldClimb = fc
            climbRow.axis = fc ? .horizontal : .vertical
            climbRow.spacing = fc ? 6 : 8
            up.setTitle(fc ? nil : "상승")
            down.setTitle(fc ? nil : "하강")
        }
    }

    /// Height a view needs at `width` with its current text and font, from
    /// its own constraints (a ControlButton's 44 pt / scaled minimum included).
    private func fittingHeight(_ v: UIView, width: CGFloat) -> CGFloat {
        if let l = v as? UILabel {
            guard !l.isHidden, let t = l.text, !t.isEmpty else { return 0 }
            return ceil(l.sizeThatFits(CGSize(width: width, height: .greatestFiniteMagnitude)).height)
        }
        return ceil(v.systemLayoutSizeFitting(CGSize(width: width, height: 0),
                                              withHorizontalFittingPriority: .required,
                                              verticalFittingPriority: .fittingSizeLevel).height)
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// Stick goes on the side opposite the master controller setting, so the
    /// dominant thumb keeps the climb/speed column it uses while driving.
    private func place() {
        NSLayoutConstraint.deactivate(sideConstraints)
        let safe = safeAreaLayoutGuide
        sideConstraints = controlsOnLeft
            ? [stick.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -20),
               rightColumn.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 16)]
            : [stick.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 20),
               rightColumn.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -16)]
        NSLayoutConstraint.activate(sideConstraints)
    }

    private func climb(_ k: HIDKey, _ pressed: Bool) {
        if pressed {
            guard acceptsInput, heldClimb.insert(k).inserted else { return }
            bridge.key(k, pressed: true)
        } else if heldClimb.remove(k) != nil {
            bridge.key(k, pressed: false)
        }
    }

    private func applyStick(_ keys: Set<HIDKey>) {
        for k in heldStick.subtracting(keys) { bridge.key(k, pressed: false) }
        for k in keys.subtracting(heldStick) { bridge.key(k, pressed: true) }
        heldStick = keys
    }

    /// Called when the overlay hides or the scene resigns so no key sticks.
    func releaseAll() {
        stick.release()
        applyStick([])
        for k in heldClimb { bridge.key(k, pressed: false) }
        heldClimb.removeAll()
        // Stop VoiceOver release timers and speed repeats too, so a quick
        // hide/show cannot resume a press nobody is making.
        for b in [up, down, faster, slower] { b.cancelPendingHold() }
    }

    func update(_ s: EngineState) {
        if let v = s.flightSpeed {
            speedLabel.text = "\(Int(v.rounded())) m/s"
            speedLabel.accessibilityLabel = "이동 속도 초속 \(Int(v.rounded()))미터"
        } else {
            speedLabel.text = nil
        }
        faster.accessibilityValue = speedLabel.text
        slower.accessibilityValue = speedLabel.text
    }
}
