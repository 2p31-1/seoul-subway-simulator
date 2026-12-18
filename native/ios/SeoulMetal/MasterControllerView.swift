import UIKit

/// Touch master controller. One continuous drag moves through every notch,
/// with a detent haptic per step, instead of tapping W/S repeatedly.
///
/// Positions run from `maxValue` (power, e.g. P5) to `minValue` (brake, B8)
/// and, when `includesEmergency`, one extra emergency position (-9). The
/// Vertical: power at the top, brake at the bottom (위=역행, so a
/// swipe up and VoiceOver increment agree). Horizontal (portrait phone):
/// brake on the left, power on the right. `brakeAtTop` flips the vertical.
final class MasterControllerView: UIControl {
    enum Axis { case vertical, horizontal }

    var axis: Axis = .vertical { didSet { setNeedsDisplay(); invalidateIntrinsicContentSize() } }
    var brakeAtTop = false { didSet { setNeedsDisplay() } }
    /// Whether the brake end is at f = 0 (top or left) for the current axis.
    private var brakeFirst: Bool { axis == .vertical ? brakeAtTop : true }
    var minValue = -8 { didSet { clamp() } }
    var maxValue = 5 { didSet { clamp() } }
    var includesEmergency = true { didSet { clamp() } }
    /// Value currently reported by the engine; ignored while the finger is down.
    var engineValue = 0 { didSet { if !isTracking { displayed = engineValue } } }
    /// Spoken name of the handle, e.g. "마스콘" or "제동 핸들".
    var handleName = "마스콘"
    /// Called whenever the finger moves to a new notch.
    var onChange: ((Int) -> Void)?

    /// Per-lever input session (one finger from touch-down to lift, or one
    /// VoiceOver step). The host latches a power refusal here so it lasts
    /// exactly that session and never leaks to the other split lever.
    var sessionPowerRefused = false
    var sessionLastSent: Int?
    /// The engine notch this gesture believes is current: the engine notch at
    /// touch-down, then the last notch this gesture set successfully. Sent as
    /// `from`; the engine (app/host.rs) refuses when it differs from its own
    /// notch (0 under ATO), i.e. when EB or anything else moved it meanwhile.
    var sessionFrom = 0
    /// Highest notch this session may reach. From EB (and, on a split
    /// handle, from any brake) the lever catches at N: the engine refuses a
    /// direct jump to power, so the driver lifts and pulls again.
    private var sessionCeiling = Int.max
    /// Current engine notch_index (the host's latest state).
    var engineNotch: (() -> Int)?
    /// Split power handle: power is refused while the brake handle is applied.
    var blocksPowerWhileBraking = false

    private func beginSession() {
        sessionPowerRefused = false
        sessionLastSent = nil
        sessionFrom = engineNotch?() ?? engineValue
        sessionCeiling = sessionFrom <= -9 || (blocksPowerWhileBraking && sessionFrom < 0) ? 0 : Int.max
    }

    private(set) var displayed = 0 { didSet { if displayed != oldValue { setNeedsDisplay(); updateAXValue() } } }
    private var lowest: Int { includesEmergency ? min(minValue, -9) : minValue }
    private var positions: [Int] { Array(stride(from: maxValue, through: lowest, by: -1)) }

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = false
        contentMode = .redraw
        isAccessibilityElement = true
        accessibilityTraits = .adjustable
        translatesAutoresizingMaskIntoConstraints = false
        updateAXValue()
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override var intrinsicContentSize: CGSize {
        axis == .vertical ? CGSize(width: 84, height: UIView.noIntrinsicMetric)
                          : CGSize(width: UIView.noIntrinsicMetric, height: 72)
    }

    private func clamp() {
        displayed = min(max(displayed, lowest), maxValue)
        setNeedsDisplay()
        updateAXValue()
    }

    // MARK: Geometry

    private var track: CGRect {
        let inset: CGFloat = 22
        return axis == .vertical ? bounds.insetBy(dx: 0, dy: inset) : bounds.insetBy(dx: inset, dy: 0)
    }

    /// 0 at the brake end (top/left when `brakeAtTop`), 1 at the power end.
    private func fraction(of value: Int) -> CGFloat {
        let p = positions
        guard p.count > 1, let i = p.firstIndex(of: value) else { return 0.5 }
        let f = CGFloat(i) / CGFloat(p.count - 1) // 0 = power end
        return brakeFirst ? 1 - f : f
    }

    private func point(for value: Int) -> CGPoint {
        let t = track, f = fraction(of: value)
        return axis == .vertical ? CGPoint(x: t.midX, y: t.minY + f * t.height)
                                 : CGPoint(x: t.minX + f * t.width, y: t.midY)
    }

    private func value(at p: CGPoint) -> Int {
        let t = track
        var f = axis == .vertical ? (p.y - t.minY) / max(1, t.height) : (p.x - t.minX) / max(1, t.width)
        f = min(max(f, 0), 1)
        if brakeFirst { f = 1 - f }
        let list = positions
        let i = Int((f * CGFloat(list.count - 1)).rounded())
        return list[min(max(i, 0), list.count - 1)]
    }

    /// Touches just past either end of the travel still belong to the lever,
    /// so a thumb (or a tap) at the very end edge — EB on a brake-at-bottom
    /// lever — lands on the lever instead of falling through to the cab.
    /// Bounds are half-open, so a touch exactly on the far edge is otherwise
    /// outside. Only the track axis is extended; sideways stays exact.
    static let endSlop: CGFloat = 16
    func endZoneContains(_ p: CGPoint) -> Bool {
        let s = Self.endSlop
        let zone = axis == .vertical ? bounds.insetBy(dx: 0, dy: -s) : bounds.insetBy(dx: -s, dy: 0)
        return zone.contains(p)
    }

    // MARK: Drawing

    static func label(for v: Int) -> String {
        v > 0 ? "P\(v)" : v == 0 ? "N" : v <= -9 ? "EB" : "B\(-v)"
    }

    override func draw(_ rect: CGRect) {
        guard let ctx = UIGraphicsGetCurrentContext() else { return }
        let t = track
        let slot = axis == .vertical ? CGRect(x: t.midX - 7, y: t.minY, width: 14, height: t.height)
                                     : CGRect(x: t.minX, y: t.midY - 7, width: t.width, height: 14)
        let panel = UIBezierPath(roundedRect: bounds, cornerRadius: 18)
        UIColor.black.withAlphaComponent(0.72).setFill()
        panel.fill()
        UIColor(white: 0.08, alpha: 0.9).setFill()
        UIBezierPath(roundedRect: slot, cornerRadius: 7).fill()

        let font = UIFont.monospacedDigitSystemFont(ofSize: axis == .vertical ? 11 : 10, weight: .semibold)
        for v in positions {
            let p = point(for: v)
            let color: UIColor = v > 0 ? .systemTeal : v == 0 ? .white : v <= -9 ? .systemRed : .systemOrange
            ctx.setStrokeColor(color.withAlphaComponent(0.8).cgColor)
            ctx.setLineWidth(v == 0 ? 2.5 : 1.2)
            if axis == .vertical {
                ctx.move(to: CGPoint(x: slot.minX - 8, y: p.y)); ctx.addLine(to: CGPoint(x: slot.minX - 2, y: p.y))
            } else {
                ctx.move(to: CGPoint(x: p.x, y: slot.minY - 8)); ctx.addLine(to: CGPoint(x: p.x, y: slot.minY - 2))
            }
            ctx.strokePath()
            let text = Self.label(for: v) as NSString
            let attrs: [NSAttributedString.Key: Any] = [.font: font, .foregroundColor: color.withAlphaComponent(v == displayed ? 1 : 0.6)]
            let size = text.size(withAttributes: attrs)
            let origin = axis == .vertical ? CGPoint(x: slot.maxX + 6, y: p.y - size.height / 2)
                                           : CGPoint(x: p.x - size.width / 2, y: slot.maxY + 3)
            if axis == .vertical || v % 2 == 0 || v == 0 || v <= -9 || v == maxValue { text.draw(at: origin, withAttributes: attrs) }
        }

        let p = point(for: displayed)
        let knob = axis == .vertical ? CGRect(x: t.midX - 30, y: p.y - 13, width: 60, height: 26)
                                     : CGRect(x: p.x - 13, y: t.midY - 26, width: 26, height: 52)
        let knobColor: UIColor = displayed > 0 ? .systemTeal : displayed == 0 ? .systemGray : displayed <= -9 ? .systemRed : .systemOrange
        ctx.setShadow(offset: CGSize(width: 0, height: 2), blur: 6, color: UIColor.black.withAlphaComponent(0.6).cgColor)
        knobColor.setFill()
        UIBezierPath(roundedRect: knob, cornerRadius: 9).fill()
        ctx.setShadow(offset: .zero, blur: 0, color: nil)
        let label = Self.label(for: displayed) as NSString
        let attrs: [NSAttributedString.Key: Any] = [.font: UIFont.monospacedDigitSystemFont(ofSize: 13, weight: .heavy), .foregroundColor: UIColor.black]
        let s = label.size(withAttributes: attrs)
        if axis == .vertical { label.draw(at: CGPoint(x: knob.midX - s.width / 2, y: knob.midY - s.height / 2), withAttributes: attrs) }
    }

    // MARK: Tracking

    /// Set when an emergency (or any hold release) cuts in while a finger is
    /// on the lever: that finger can no longer move the lever, so it cannot
    /// undo the emergency. Only a new, deliberate touch is accepted.
    private var lockedTouch: UITouch?
    private var releaseObserver: NSObjectProtocol?
    private var trackingTouch: UITouch?

    override func didMoveToWindow() {
        super.didMoveToWindow()
        guard releaseObserver == nil else { return }
        releaseObserver = NotificationCenter.default.addObserver(forName: .seoulReleaseHolds, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.lockCurrentTouch() }
        }
    }

    /// Ends the current finger's session: the engine refused it (EB in
    /// between, or a stale `from`), so this finger must not resend.
    func endSessionNow() { lockCurrentTouch() }

    private func lockCurrentTouch() {
        guard isTracking, let t = trackingTouch else { return }
        lockedTouch = t
        displayed = engineValue
        sendActions(for: .editingDidEnd)
    }

    override func beginTracking(_ touch: UITouch, with event: UIEvent?) -> Bool {
        beginSession()
        trackingTouch = touch
        lockedTouch = nil
        move(to: value(at: touch.location(in: self)))
        return true
    }

    override func continueTracking(_ touch: UITouch, with event: UIEvent?) -> Bool {
        // A locked finger ends its tracking here; nothing more is sent.
        if touch === lockedTouch { return false }
        move(to: value(at: touch.location(in: self)))
        return true
    }

    override func endTracking(_ touch: UITouch?, with event: UIEvent?) {
        trackingTouch = nil
        lockedTouch = nil
        displayed = engineValue
        sendActions(for: .editingDidEnd)
    }

    override func cancelTracking(with event: UIEvent?) {
        trackingTouch = nil
        lockedTouch = nil
        displayed = engineValue
        sendActions(for: .editingDidEnd)
    }

    private func move(to target: Int) {
        let v = min(target, sessionCeiling)
        guard v != displayed else { return }
        displayed = v
        if v <= -9 { SeoulHaptics.shared.warning() } else { SeoulHaptics.shared.notch() }
        onChange?(v)
        sendActions(for: .valueChanged)
    }

    // MARK: VoiceOver — swipe up/down moves one notch toward power/brake.

    // Each VoiceOver step is a complete, fresh input (press and release), so
    // a refusal latch from the previous step must not carry over.
    override func accessibilityIncrement() {
        beginSession()
        if displayed < maxValue { move(to: displayed + 1) }
        sendActions(for: .editingDidEnd)
        displayed = engineValue
    }
    override func accessibilityDecrement() {
        beginSession()
        if displayed > lowest { move(to: displayed - 1) }
        sendActions(for: .editingDidEnd)
        displayed = engineValue
    }

    private func updateAXValue() {
        accessibilityLabel = handleName
        let v = displayed
        accessibilityValue = v > 0 ? "역행 \(v)단" : v == 0 ? "중립" : v <= -9 ? "비상제동" : "제동 \(-v)단"
        accessibilityHint = "위로 쓸어 역행 쪽, 아래로 쓸어 제동 쪽으로 한 단씩 이동합니다."
    }
}
