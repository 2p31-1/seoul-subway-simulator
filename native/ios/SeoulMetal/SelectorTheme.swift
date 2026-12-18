import UIKit

/// Colours and shared pieces of the web-style trip selector
/// (src/seoul/style.css: dark navy panel, lime accent).
@MainActor
enum SelectorTheme {
    static func rgb(_ v: UInt32, alpha: CGFloat = 1) -> UIColor {
        UIColor(red: CGFloat((v >> 16) & 0xff) / 255,
                green: CGFloat((v >> 8) & 0xff) / 255,
                blue: CGFloat(v & 0xff) / 255, alpha: alpha)
    }

    /// --s-bg
    static let background = rgb(0x111a26)
    /// .s-top background
    static let header = rgb(0x0c131e)
    /// --s-edge
    static let edge = rgb(0x2b3543)
    /// --s-muted
    static let muted = rgb(0xa2b0c2)
    /// select / field fill and border
    static let field = rgb(0x1c2735)
    static let fieldEdge = rgb(0x374556)
    /// #direction button
    static let choice = rgb(0x1b2634)
    static let choiceEdge = rgb(0x354355)
    /// .s-actions secondary button
    static let action = rgb(0x273749)
    /// #d9fc65 and its pressed-text tint #defc7a / border #ccf64f
    static let lime = rgb(0xd9fc65)
    static let limeText = rgb(0xdefc7a)
    static let limeEdge = rgb(0xccf64f)
    static let limeInk = rgb(0x122116)

    /// Mix of `a` (fraction `t`) and `b`, like CSS color-mix in sRGB.
    static func mix(_ a: UIColor, _ t: CGFloat, _ b: UIColor) -> UIColor {
        var (r1, g1, b1, a1): (CGFloat, CGFloat, CGFloat, CGFloat) = (0, 0, 0, 0)
        var (r2, g2, b2, a2): (CGFloat, CGFloat, CGFloat, CGFloat) = (0, 0, 0, 0)
        a.getRed(&r1, green: &g1, blue: &b1, alpha: &a1)
        b.getRed(&r2, green: &g2, blue: &b2, alpha: &a2)
        return UIColor(red: r1 * t + r2 * (1 - t), green: g1 * t + g2 * (1 - t),
                       blue: b1 * t + b2 * (1 - t), alpha: a1 * t + a2 * (1 - t))
    }

    static func font(_ style: UIFont.TextStyle, _ weight: UIFont.Weight) -> UIFont {
        UIFont.scaled(style, weight: weight)
    }

    /// `art/seoul/{code}.webp` at the app bundle root (same codes as the web
    /// `./art/seoul/`). Missing files give nil; the card then shows no image.
    private static var artCache: [String: UIImage] = [:]
    static func art(_ code: String) -> UIImage? {
        guard !code.isEmpty else { return nil }
        if let hit = artCache[code] { return hit }
        guard let url = Bundle.main.resourceURL?.appendingPathComponent("art/seoul/\(code).webp"),
              let image = UIImage(contentsOfFile: url.path) else { return nil }
        artCache[code] = image
        return image
    }
}

extension AccessibilityID.Menu {
    /// Direct line circle, e.g. "seoul.menu.line.K1".
    static func line(_ code: String) -> String { "seoul.menu.line.\(code)" }
    static let regional = "seoul.menu.regional"
    static let service = "seoul.menu.service"
    static let departure = "seoul.menu.departure"
    /// 1 or -1.
    static func direction(_ dir: Int) -> String { "seoul.menu.direction.\(dir)" }
    static let vehicle = "seoul.menu.vehicle"
    static let summary = "seoul.menu.summary"
    static let mapHost = "seoul.menu.mapHost"
    static let time = "seoul.menu.time"
    static let mute = "seoul.menu.mute"
    /// Station search: the compact panel's button, or the pill inside the
    /// wide network map (never both on screen).
    static let search = "seoul.menu.search"
    /// Compact layouts: opens the full-screen network map page.
    static let netmap = "seoul.menu.netmap"
    static let settings = "seoul.menu.settings"
}

/// Plain button with the selector's flat look (web .s-actions / #direction):
/// fixed fills per state so text never vanishes, ≥ 44 pt tall.
final class SelectorButton: UIControl {
    enum Role { case lime, secondary, choice, field }

    var role: Role { didSet { restyle() } }
    var onTap: (() -> Void)?
    override var isEnabled: Bool { didSet { restyle(); traits() } }
    override var isSelected: Bool { didSet { restyle(); traits() } }
    override var isHighlighted: Bool { didSet { restyle() } }

    let title = UILabel()
    let detail = UILabel()
    let icon = UIImageView()
    private let stack = UIStackView()

    init(role: Role, title: String?, detail: String? = nil, symbol: String? = nil, id: String, accessibilityLabel ax: String? = nil) {
        self.role = role
        super.init(frame: .zero)
        translatesAutoresizingMaskIntoConstraints = false
        accessibilityIdentifier = id
        isAccessibilityElement = true
        accessibilityLabel = ax
        layer.cornerRadius = role == .lime || role == .secondary ? 12 : 10
        layer.cornerCurve = .continuous
        self.title.text = title
        self.title.font = SelectorTheme.font(role == .choice ? .subheadline : .callout, role == .choice || role == .field ? .semibold : .heavy)
        self.title.adjustsFontForContentSizeCategory = true
        self.title.numberOfLines = 0
        self.title.textAlignment = role == .field ? .natural : .center
        self.detail.text = detail
        self.detail.isHidden = detail == nil
        self.detail.font = SelectorTheme.font(.caption2, .regular)
        self.detail.adjustsFontForContentSizeCategory = true
        self.detail.numberOfLines = 0
        self.detail.textAlignment = .center
        self.detail.textColor = SelectorTheme.muted
        icon.image = symbol.flatMap { UIImage(systemName: $0) }
        icon.isHidden = icon.image == nil
        icon.preferredSymbolConfiguration = UIImage.SymbolConfiguration(textStyle: .callout, scale: .medium)
        icon.setContentHuggingPriority(.required, for: .horizontal)
        let line = UIStackView(arrangedSubviews: [icon, self.title])
        line.spacing = 7
        line.alignment = .center
        stack.axis = .vertical
        stack.alignment = role == .field ? .fill : .center
        stack.spacing = 4
        stack.addArrangedSubview(line)
        stack.addArrangedSubview(self.detail)
        stack.isUserInteractionEnabled = false
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(greaterThanOrEqualTo: leadingAnchor, constant: 10),
            stack.trailingAnchor.constraint(lessThanOrEqualTo: trailingAnchor, constant: -10),
            stack.centerXAnchor.constraint(equalTo: centerXAnchor).withPriority(role == .field ? .defaultLow : .required),
            stack.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 12).withPriority(role == .field ? .required : .defaultLow),
            stack.topAnchor.constraint(greaterThanOrEqualTo: topAnchor, constant: 8),
            stack.bottomAnchor.constraint(lessThanOrEqualTo: bottomAnchor, constant: -8),
            stack.centerYAnchor.constraint(equalTo: centerYAnchor),
            heightAnchor.constraint(greaterThanOrEqualToConstant: role == .lime || role == .secondary ? 50 : 44),
        ])
        addTarget(self, action: #selector(fire), for: .touchUpInside)
        restyle()
        traits()
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    @objc private func fire() { onTap?() }

    override func accessibilityActivate() -> Bool {
        guard isEnabled else { return false }
        onTap?()
        return true
    }

    func set(title t: String, detail d: String? = nil) {
        title.text = t
        detail.text = d
        detail.isHidden = d == nil
        if accessibilityLabel == nil || accessibilityLabel == lastAutoLabel {
            lastAutoLabel = [t, d].compactMap { $0 }.joined(separator: ", ")
            accessibilityLabel = lastAutoLabel
        }
    }
    private var lastAutoLabel: String?

    private func traits() {
        var t: UIAccessibilityTraits = .button
        if isSelected { t.insert(.selected) }
        if !isEnabled { t.insert(.notEnabled) }
        accessibilityTraits = t
    }

    private func restyle() {
        let fg: UIColor, bg: UIColor, edge: UIColor
        switch role {
        case .lime:
            fg = isEnabled ? SelectorTheme.limeInk : SelectorTheme.muted
            bg = isEnabled ? SelectorTheme.lime : SelectorTheme.action
            edge = .clear
        case .secondary:
            fg = isEnabled ? .white : SelectorTheme.muted
            bg = SelectorTheme.action
            edge = .clear
        case .choice:
            fg = !isEnabled ? SelectorTheme.muted.withAlphaComponent(0.6) : isSelected ? SelectorTheme.limeText : SelectorTheme.rgb(0xe2e9f0)
            bg = isSelected ? SelectorTheme.lime.withAlphaComponent(0.07) : SelectorTheme.choice
            edge = isSelected ? SelectorTheme.limeEdge : SelectorTheme.choiceEdge
        case .field:
            fg = isEnabled ? .white : SelectorTheme.muted
            bg = SelectorTheme.field
            edge = SelectorTheme.fieldEdge
        }
        title.textColor = fg
        icon.tintColor = fg
        backgroundColor = isHighlighted ? bg.withAlphaComponent(0.8) : bg
        layer.borderColor = edge.cgColor
        layer.borderWidth = edge == .clear ? 0 : 1
    }
}

extension NSLayoutConstraint {
    func withPriority(_ p: UILayoutPriority) -> NSLayoutConstraint { priority = p; return self }
}
