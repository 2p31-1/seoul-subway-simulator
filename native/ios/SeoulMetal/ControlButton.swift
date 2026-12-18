import UIKit

/// Shared look for every overlay control: a dark translucent capsule that
/// stays readable over bright daytime scenery and tunnels alike.
@MainActor
enum OverlayStyle {
    /// Base touch size per idiom, multiplied by the settings control size
    /// (regular 1.0 / large 1.25 / xlarge 1.5).
    static func minSide(for traits: UITraitCollection) -> CGFloat {
        (traits.userInterfaceIdiom == .pad ? 56 : 46) * SeoulSettingsStore.shared.settings.controlSize.scale
    }

    /// A panel whose content scrolls when it is taller than the space the
    /// caller allows (e.g. 667×375 iPhone landscape with large controls).
    /// Pin `content` inside `scroll`; the caller adds the panel's position
    /// and a `lessThanOrEqual` height limit.
    static func scrollingPanel(content: UIView) -> (panel: UIVisualEffectView, scroll: UIScrollView) {
        let panel = Self.panel()
        panel.translatesAutoresizingMaskIntoConstraints = false
        let scroll = FittingScrollView()
        scroll.translatesAutoresizingMaskIntoConstraints = false
        scroll.alwaysBounceVertical = false
        scroll.showsVerticalScrollIndicator = true
        scroll.indicatorStyle = .white
        content.translatesAutoresizingMaskIntoConstraints = false
        markWrapsFreely(content)
        panel.contentView.addSubview(scroll)
        scroll.addSubview(content)
        let fit = scroll.heightAnchor.constraint(equalTo: content.heightAnchor, constant: 20)
        fit.priority = .defaultHigh
        NSLayoutConstraint.activate([
            scroll.leadingAnchor.constraint(equalTo: panel.contentView.leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: panel.contentView.trailingAnchor),
            scroll.topAnchor.constraint(equalTo: panel.contentView.topAnchor),
            scroll.bottomAnchor.constraint(equalTo: panel.contentView.bottomAnchor),
            content.leadingAnchor.constraint(equalTo: scroll.contentLayoutGuide.leadingAnchor, constant: 10),
            content.trailingAnchor.constraint(equalTo: scroll.contentLayoutGuide.trailingAnchor, constant: -10),
            content.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor, constant: 10),
            content.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor, constant: -10),
            content.widthAnchor.constraint(equalTo: scroll.frameLayoutGuide.widthAnchor, constant: -20),
            fit,
        ])
        return (panel, scroll)
    }

    /// Buttons in a scrolling panel may wrap without limit.
    static func markWrapsFreely(_ v: UIView) {
        if let b = v as? ControlButton { b.wrapsFreely = true }
        v.subviews.forEach(markWrapsFreely)
    }

    static func panel() -> UIVisualEffectView {
        let v = UIVisualEffectView(effect: UIBlurEffect(style: .systemUltraThinMaterialDark))
        v.layer.cornerRadius = 16
        v.layer.cornerCurve = .continuous
        v.clipsToBounds = true
        return v
    }
}

/// A button that can either run a closure on tap, or behave like a held key:
/// press on touch-down, release on touch-up, with the macOS repeat cadence
/// (310 ms, then every 135 ms) when `repeats` is set.
final class ControlButton: UIControl {
    /// Colour role. Each role defines foreground and background for every
    /// state (normal, pressed, on, disabled) so no caller can end up with
    /// black text on the dark capsule again (iPad 운전 시작 bug).
    /// Colours are fixed, not dynamic: the overlay is always dark over 3D.
    enum Style {
        /// White on a dark capsule; "on" turns the label `activeTint`.
        case normal
        /// Main action (운전 시작, 새 운행, 운행 재개): black on yellow.
        case primary
        /// Emergency brake: white on solid red.
        case danger
    }

    var style: Style = .normal { didSet { updateAppearance() } }

    /// Label line policy. Text always follows Dynamic Type (no size cap).
    /// Fixed on-screen controls (driving, flight, dock) cannot scroll, so
    /// they adapt instead: two lines that may shrink to fit, and at the
    /// accessibility text sizes the decorative icon is dropped so the
    /// enlarged text gets the room. Buttons inside a scrolling panel set this
    /// to true: any number of lines, no shrinking, icon kept, since the panel
    /// can grow and scroll. OverlayStyle.scrollingPanel sets it for the
    /// buttons it contains.
    var wrapsFreely = false { didSet { applyWrapping() } }

    private func applyWrapping() {
        let large = traitCollection.preferredContentSizeCategory.isAccessibilityCategory
        label.numberOfLines = wrapsFreely ? 0 : 2
        label.adjustsFontSizeToFitWidth = !wrapsFreely
        label.minimumScaleFactor = wrapsFreely ? 1 : (large ? 0.6 : 0.8)
        // An icon-only button (no title) always keeps its icon.
        icon.isHidden = icon.image == nil || (!wrapsFreely && large && !label.isHidden)
    }
    var onTap: (() -> Void)?
    /// Called with `true` on touch-down and `false` on release or cancel.
    var onHold: ((Bool) -> Void)?
    var repeats = false
    var isOn = false { didSet { updateAppearance(); updateTraits() } }
    var tint: UIColor = .white { didSet { updateAppearance() } }
    var activeTint: UIColor = .systemYellow { didSet { updateAppearance() } }

    private let icon = UIImageView()
    private let label = UILabel()
    private let stack = UIStackView()
    private var repeatTimer: Timer?
    private var sideConstraint: NSLayoutConstraint?
    private var settingsObserver: NSObjectProtocol?
    private var releaseObserver: NSObjectProtocol?
    private var holding = false
    private var tapCancelled = false
    private var heightConstraint: NSLayoutConstraint?

    init(title: String?, symbol: String?, id: String, accessibilityLabel ax: String? = nil) {
        super.init(frame: .zero)
        accessibilityIdentifier = id
        isAccessibilityElement = true
        accessibilityLabel = ax ?? title
        accessibilityTraits = .button
        layer.cornerRadius = 12
        layer.cornerCurve = .continuous
        layer.borderWidth = 1
        layer.borderColor = UIColor.white.withAlphaComponent(0.18).cgColor

        icon.contentMode = .scaleAspectFit
        icon.preferredSymbolConfiguration = UIImage.SymbolConfiguration(textStyle: .headline, scale: .medium)
        if let symbol { icon.image = UIImage(systemName: symbol) }
        label.text = title
        label.font = .scaled(.caption1, weight: .semibold)
        label.adjustsFontForContentSizeCategory = true
        label.textAlignment = .center
        label.lineBreakMode = .byWordWrapping
        label.isHidden = title == nil
        applyWrapping()
        stack.axis = .vertical
        stack.alignment = .center
        stack.spacing = 2
        stack.isUserInteractionEnabled = false
        stack.addArrangedSubview(icon)
        stack.addArrangedSubview(label)
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        translatesAutoresizingMaskIntoConstraints = false
        // The scaled size is preferred, not required: on a narrow screen a
        // full row may squeeze it, but never below the 44 pt touch minimum.
        let side = widthAnchor.constraint(greaterThanOrEqualToConstant: 46)
        side.priority = .init(990)
        sideConstraint = side
        // Height follows the same scaled minimum (never below 44 pt).
        let heightSide = heightAnchor.constraint(greaterThanOrEqualToConstant: 44)
        heightSide.priority = .init(990)
        heightConstraint = heightSide
        NSLayoutConstraint.activate([
            stack.centerXAnchor.constraint(equalTo: centerXAnchor),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
            stack.leadingAnchor.constraint(greaterThanOrEqualTo: leadingAnchor, constant: 6),
            stack.topAnchor.constraint(greaterThanOrEqualTo: topAnchor, constant: 4),
            side,
            widthAnchor.constraint(greaterThanOrEqualToConstant: 44),
            heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
            heightSide,
        ])
        addTarget(self, action: #selector(down), for: .touchDown)
        addTarget(self, action: #selector(up), for: [.touchUpInside])
        addTarget(self, action: #selector(cancel), for: [.touchUpOutside, .touchCancel])
        updateAppearance()
        applyMinSide()
        registerForTraitChanges([UITraitUserInterfaceIdiom.self]) { (self: Self, _: UITraitCollection) in
            self.applyMinSide()
        }
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.applyWrapping()
        }
        releaseObserver = NotificationCenter.default.addObserver(forName: .seoulReleaseHolds, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.cancelPendingHold() }
        }
        settingsObserver = NotificationCenter.default.addObserver(forName: .seoulSettingsDidChange, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                self.applyMinSide()
            }
        }
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    private func applyMinSide() {
        let side = OverlayStyle.minSide(for: traitCollection)
        sideConstraint?.constant = side
        heightConstraint?.constant = max(44, side)
    }

    func setTitle(_ title: String?) {
        label.text = title
        label.isHidden = title == nil
        applyWrapping()
    }

    func setSymbol(_ symbol: String) {
        icon.image = UIImage(systemName: symbol)
        applyWrapping()
    }


    override var isEnabled: Bool { didSet { updateAppearance(); updateTraits() } }
    override var isHighlighted: Bool { didSet { updateAppearance() } }

    private func updateTraits() {
        var t: UIAccessibilityTraits = .button
        if !isEnabled { t.insert(.notEnabled) }
        if isOn { t.insert(.selected) }
        accessibilityTraits = t
    }

    // Contrast (WCAG, worst case over a white sky): normal white on the
    // 0.72 black capsule ≈ 9:1; primary black on yellow ≈ 14:1; danger white
    // on red ≈ 5.6:1; disabled light grey on dark ≥ 5:1, never transparent.
    private static let yellow = UIColor(red: 1.0, green: 0.84, blue: 0.04, alpha: 1)
    private static let yellowPressed = UIColor(red: 0.85, green: 0.70, blue: 0.0, alpha: 1)
    private static let red = UIColor(red: 0.78, green: 0.16, blue: 0.16, alpha: 1)
    private static let redPressed = UIColor(red: 0.60, green: 0.10, blue: 0.10, alpha: 1)
    private static let disabledText = UIColor(red: 0.78, green: 0.78, blue: 0.80, alpha: 1)
    private static let disabledFill = UIColor(white: 0.22, alpha: 0.92)

    private func updateAppearance() {
        let fg: UIColor
        let bg: UIColor
        var border = UIColor.white.withAlphaComponent(0.22)
        switch (style, isEnabled) {
        case (_, false):
            fg = Self.disabledText
            bg = Self.disabledFill
            border = UIColor.white.withAlphaComponent(0.12)
        case (.primary, true):
            fg = .black
            bg = isHighlighted ? Self.yellowPressed : Self.yellow
            border = UIColor.black.withAlphaComponent(0.25)
        case (.danger, true):
            fg = .white
            bg = isHighlighted ? Self.redPressed : Self.red
            border = UIColor.white.withAlphaComponent(0.55)
        case (.normal, true):
            fg = isOn ? activeTint : tint
            bg = UIColor.black.withAlphaComponent(isHighlighted ? 0.85 : 0.72)
            if isOn { border = activeTint.withAlphaComponent(0.85) }
        }
        icon.tintColor = fg
        label.textColor = fg
        backgroundColor = bg
        layer.borderColor = border.cgColor
        layer.borderWidth = isOn && style == .normal ? 2 : 1
        alpha = 1
    }

    @objc private func down() {
        tapCancelled = false
        axRelease?.cancel()
        axRelease = nil
        if holding { onHold?(false) }
        holding = true
        onHold?(true)
        guard repeats, onHold != nil else { return }
        repeatTimer?.invalidate()
        repeatTimer = Timer.scheduledTimer(withTimeInterval: 0.310, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated {
                self?.repeatTimer = Timer.scheduledTimer(withTimeInterval: 0.135, repeats: true) { [weak self] _ in
                    MainActor.assumeIsolated { self?.onHold?(true) }
                }
            }
        }
    }

    /// How far outside its bounds a finger may drift before a held button
    /// lets go (UIKit's own drag-exit margin is about 70 pt, far too loose
    /// for a repeating brake step).
    private static let holdSlop: CGFloat = 16

    // A hold button (onHold set) ends its press as soon as the finger slides
    // off: no further repeats, no key left down, and no tap when the finger
    // lifts elsewhere or comes back. Tap-only buttons keep the standard
    // UIKit behaviour.
    override func continueTracking(_ touch: UITouch, with event: UIEvent?) -> Bool {
        let keep = super.continueTracking(touch, with: event)
        if onHold != nil, holding || repeatTimer != nil,
           !bounds.insetBy(dx: -Self.holdSlop, dy: -Self.holdSlop).contains(touch.location(in: self)) {
            tapCancelled = true
            releaseHold()
        }
        return keep
    }

    @objc private func up() {
        stopRepeat()
        if holding { onHold?(false) }
        holding = false
        if tapCancelled { tapCancelled = false; return }
        onTap?()
    }

    @objc private func cancel() {
        stopRepeat()
        if holding { onHold?(false) }
        holding = false
    }

    /// Ends the current press now (touch, VoiceOver or repeat): cancels the
    /// pending VoiceOver release and the repeat timer and, if the key was
    /// down, sends onHold(false) once. A finger still on the button sends
    /// nothing more when it lifts (no late tap after EB, camera change,
    /// sheet or hide). Safe to call repeatedly.
    func cancelPendingHold() {
        if isTracking { tapCancelled = true }
        releaseHold()
    }

    private func releaseHold() {
        axRelease?.cancel()
        axRelease = nil
        stopRepeat()
        guard holding else { return }
        holding = false
        onHold?(false)
    }

    private func stopRepeat() {
        repeatTimer?.invalidate()
        repeatTimer = nil
    }

    /// VoiceOver activation of a hold button: keep the key down this long so
    /// it has an effect (climb/descend would move 0 m in one frame).
    var accessibilityHoldDuration: TimeInterval?
    /// Pending VoiceOver release; cancelled by a new activation, a touch or
    /// releaseHold so a stale timer never cuts a newer press short.
    private var axRelease: DispatchWorkItem?

    override func accessibilityActivate() -> Bool {
        guard isEnabled else { return false }
        if let d = accessibilityHoldDuration {
            axRelease?.cancel()
            if !holding { holding = true; onHold?(true) }
            let work = DispatchWorkItem { [weak self] in
                guard let self, self.holding else { return }
                self.axRelease = nil
                self.holding = false
                self.onHold?(false)
            }
            axRelease = work
            DispatchQueue.main.asyncAfter(deadline: .now() + d, execute: work)
        } else {
            onHold?(true)
            onHold?(false)
        }
        onTap?()
        return true
    }

    // Hiding, removing or leaving the window ends any hold: no repeat timer
    // or VoiceOver release may outlive the visible button. (A hidden
    // ancestor is not observable here; owners call cancelPendingHold() for that.)
    override var isHidden: Bool { didSet { if isHidden { cancelPendingHold() } } }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window == nil { cancelPendingHold() }
    }

    override func removeFromSuperview() {
        cancelPendingHold()
        super.removeFromSuperview()
    }
}

/// Scrolls only when its content is taller than its frame. When everything
/// fits, scrolling is off and the offset stays at zero, so a fully visible
/// panel is never scrolled by XCUITest or VoiceOver (a suspected, not yet
/// confirmed, contributor to the iPad tap offset).
final class FittingScrollView: UIScrollView {
    override init(frame: CGRect) {
        super.init(frame: frame)
        contentInsetAdjustmentBehavior = .never
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func layoutSubviews() {
        super.layoutSubviews()
        let overflow = contentSize.height > bounds.height + 0.5
        if isScrollEnabled != overflow { isScrollEnabled = overflow }
        if !overflow && contentOffset != .zero { contentOffset = .zero }
    }
}

extension Notification.Name {
    /// Posted by EngineBridge.releaseAllKeys(): every held button lets go.
    static let seoulReleaseHolds = Notification.Name("SeoulReleaseHolds")
}

extension UIFont {
    /// A weighted text-style font that still follows Dynamic Type: a font
    /// rebuilt from a descriptor loses the text-style link, so it is scaled
    /// through UIFontMetrics (works with adjustsFontForContentSizeCategory).
    static func scaled(_ style: UIFont.TextStyle, weight: UIFont.Weight) -> UIFont {
        let base = UIFont.preferredFont(forTextStyle: style, compatibleWith: UITraitCollection(preferredContentSizeCategory: .large))
        return UIFontMetrics(forTextStyle: style).scaledFont(for: .systemFont(ofSize: base.pointSize, weight: weight))
    }

    /// Small decorative text with a fixed design size that still grows with
    /// Dynamic Type, up to `maximum` points where the layout has no more room.
    static func scaled(size: CGFloat, weight: UIFont.Weight = .regular, maximum: CGFloat) -> UIFont {
        UIFontMetrics(forTextStyle: .caption2).scaledFont(for: .systemFont(ofSize: size, weight: weight), maximumPointSize: maximum)
    }
}

extension UIStackView {
    convenience init(_ views: [UIView], axis: NSLayoutConstraint.Axis, spacing: CGFloat = 8) {
        self.init(arrangedSubviews: views)
        self.axis = axis
        self.spacing = spacing
        alignment = .fill
        distribution = .fillEqually
        translatesAutoresizingMaskIntoConstraints = false
    }
}
