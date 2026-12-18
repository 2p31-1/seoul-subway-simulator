import UIKit

/// The route half of the web selector aside (src/seoul/main.ts `.s-lines`
/// … `#s-summary`): nine line circles, the regional-line menu, the vehicle
/// card, service and departure menus, the two directions and the summary.
/// It only previews choices through `RouteSelection`; nothing here starts a
/// run (the start button lives in SelectorControlsView).
final class SelectorRoutePanel: UIStackView {
    private let selection: RouteSelection
    private let dots: LineDotsView
    private let regional = SelectorMenuButton(id: AccessibilityID.Menu.regional, label: "수도권 전철 노선")
    private let card = VehicleCardView()
    private let service = SelectorMenuField(label: "운행 계통", id: AccessibilityID.Menu.service)
    private let departure = SelectorMenuField(label: "출발역", id: AccessibilityID.Menu.departure)
    private let directionLabel = SelectorTheme.caption("운행 방향")
    private let forward = SelectorButton(role: .choice, title: "", detail: "", id: AccessibilityID.Menu.direction(1))
    private let backward = SelectorButton(role: .choice, title: "", detail: "", id: AccessibilityID.Menu.direction(-1))
    private let summary = UILabel()
    private var shown: SelectorSnapshot?

    /// The compact (phone) card: one 57 pt row like the web ≤ 760 px layout.
    var compact = false { didSet { if compact != oldValue { card.compact = compact } } }

    init(selection: RouteSelection) {
        self.selection = selection
        dots = LineDotsView(lines: selection.lines.filter { Self.isMetro($0.code) })
        super.init(frame: .zero)
        axis = .vertical
        spacing = 14
        alignment = .fill
        translatesAutoresizingMaskIntoConstraints = false

        dots.onPick = { [weak self] code in self?.selection.chooseLine(code) }
        regional.menu = regionalMenu()

        forward.onTap = { [weak self] in self?.selection.chooseDirection(1) }
        backward.onTap = { [weak self] in self?.selection.chooseDirection(-1) }
        let pair = UIStackView([forward, backward], axis: .horizontal, spacing: 9)
        pair.distribution = .fillEqually
        let directionBox = UIStackView([directionLabel, pair], axis: .vertical, spacing: 8)

        summary.font = SelectorTheme.font(.footnote, .regular)
        summary.adjustsFontForContentSizeCategory = true
        summary.textColor = SelectorTheme.rgb(0xb7c7d9)
        summary.textAlignment = .center
        summary.numberOfLines = 0
        summary.accessibilityIdentifier = AccessibilityID.Menu.summary
        summary.setContentCompressionResistancePriority(.required, for: .vertical)

        let form = UIStackView([service, departure, directionBox], axis: .vertical, spacing: 12)
        // The UIStackView(_:axis:spacing:) helper defaults to .fillEqually;
        // these stacks size by content (.fill).
        for s in [directionBox, form] { s.distribution = .fill }
        for v in [dots, regional, card, form, summary] as [UIView] { addArrangedSubview(v) }
        setCustomSpacing(10, after: dots)
        apply(selection.state)
    }

    required init(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// K1–K9 get circles; Ka–Kp (and anything else) go in the menu.
    static func isMetro(_ code: String) -> Bool {
        code.count == 2 && code.hasPrefix("K") && ("1"..."9").contains(String(code.last!))
    }

    private func regionalMenu() -> UIMenu {
        let current = selection.state.lineCode
        let items = selection.lines.filter { !Self.isMetro($0.code) }.map { line in
            UIAction(title: line.name, image: SelectorTheme.swatch(line.color),
                     state: line.code == current ? .on : .off) { [weak self] _ in
                self?.selection.chooseLine(line.code)
            }
        }
        return UIMenu(title: "그 외 수도권 전철", options: .singleSelection, children: items)
    }

    /// Line codes the circles and the regional menu were last built from.
    private var builtLines: [String]?

    /// Builds (or rebuilds) the 9 circles and the 16-line menu from the
    /// model's current lines. The selector is created before the engine
    /// starts, so the first `lines` may be empty; every update re-checks,
    /// and the controls are rebuilt exactly when the list changes.
    private func syncLines() -> Bool {
        let lines = selection.lines
        let codes = lines.map(\.code)
        guard codes != builtLines else { return false }
        builtLines = codes
        dots.setLines(lines.filter { Self.isMetro($0.code) })
        dots.isHidden = dots.codes.isEmpty
        regional.isHidden = !lines.contains { !Self.isMetro($0.code) }
        return true
    }

    func apply(_ s: SelectorSnapshot) {
        let linesChanged = syncLines()
        guard linesChanged || s != shown else { return }
        let lineChanged = linesChanged || shown?.lineCode != s.lineCode
        shown = s
        dots.select(s.lineCode)
        let regionalLine = Self.isMetro(s.lineCode) ? nil : selection.lines.first { $0.code == s.lineCode }
        regional.show(regionalLine?.name ?? "그 외 수도권 전철", value: regionalLine?.name ?? "선택 안 함",
                      accent: regionalLine != nil)
        if lineChanged || regional.menu == nil { regional.menu = regionalMenu() }

        card.apply(s)

        service.set(value: s.services.first { $0.code == s.serviceCode }?.title ?? s.serviceCode,
                    menu: UIMenu(title: "운행 계통", options: .singleSelection, children: s.services.map { item in
            UIAction(title: item.title, state: item.code == s.serviceCode ? .on : .off) { [weak self] _ in
                self?.selection.chooseService(item.code)
            }
        }))
        // The model's label is the web option text ("610　응암 · 순환 진입"):
        // code already included; the ideographic space becomes one plain
        // space so menu items read and match as "P144 영등포".
        func text(_ d: SelectorDeparture) -> String { d.label.replacingOccurrences(of: "\u{3000}", with: " ") }
        let here = s.departures.first { $0.index == s.departureIndex }
        departure.set(value: here.map(text) ?? "",
                      menu: UIMenu(title: "출발역", options: .singleSelection, children: s.departures.map { d in
            UIAction(title: text(d), state: d.index == s.departureIndex ? .on : .off) { [weak self] _ in
                self?.selection.chooseDeparture(d.index)
            }
        }))

        for (button, v) in [(forward, 1), (backward, -1)] {
            guard let d = s.directions.first(where: { $0.dir == v }) else { button.isHidden = true; continue }
            button.isHidden = false
            let detail = d.enabled ? (d.next.isEmpty ? " " : "\(d.next) 방면") : "선택 불가"
            button.set(title: d.title, detail: detail)
            button.accessibilityLabel = "\(d.title), \(d.enabled ? (d.next.isEmpty ? "" : "\(d.next) 방면") : "선택 불가")"
            button.isEnabled = d.enabled
            button.isSelected = d.dir == s.dir
        }
        summary.text = s.summary
        summary.accessibilityLabel = s.summary
    }
}

extension SelectorTheme {
    static func caption(_ text: String) -> UILabel {
        let l = UILabel()
        l.text = text
        l.font = font(.footnote, .semibold)
        l.adjustsFontForContentSizeCategory = true
        l.textColor = muted
        l.numberOfLines = 0
        l.isAccessibilityElement = false
        return l
    }

    /// Small filled circle in the line colour for menu items: colour is
    /// never the only cue (the item title names the line).
    static func swatch(_ color: UInt32) -> UIImage {
        UIGraphicsImageRenderer(size: CGSize(width: 14, height: 14)).image { _ in
            rgb(color).setFill()
            UIBezierPath(ovalIn: CGRect(x: 1, y: 1, width: 12, height: 12)).fill()
        }.withRenderingMode(.alwaysOriginal)
    }
}

/// A labelled `select` look-alike (web `.s-form label > select`): caption
/// above a 44 pt field whose tap opens a native menu.
final class SelectorMenuField: UIStackView {
    private let field: SelectorMenuButton

    init(label: String, id: String) {
        field = SelectorMenuButton(id: id, label: label)
        super.init(frame: .zero)
        axis = .vertical
        spacing = 8
        addArrangedSubview(SelectorTheme.caption(label))
        addArrangedSubview(field)
    }

    required init(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// `value` is shown and is the accessibility value (the current choice).
    func set(value: String, menu: UIMenu) {
        field.show(value, value: value, accent: false)
        field.menu = menu
    }
}

/// UIButton whose tap opens its menu (UIControl alone cannot carry a
/// UIMenu). Dark field look: #1c2735 fill, #374556 edge, ≥ 44 pt.
final class SelectorMenuButton: UIButton {
    private let fieldLabel: String

    init(id: String, label: String) {
        fieldLabel = label
        super.init(frame: .zero)
        translatesAutoresizingMaskIntoConstraints = false
        accessibilityIdentifier = id
        showsMenuAsPrimaryAction = true
        changesSelectionAsPrimaryAction = false
        var c = UIButton.Configuration.plain()
        c.image = UIImage(systemName: "chevron.up.chevron.down")
        c.preferredSymbolConfigurationForImage = UIImage.SymbolConfiguration(textStyle: .caption1)
        c.imagePlacement = .trailing
        c.imagePadding = 8
        c.contentInsets = NSDirectionalEdgeInsets(top: 10, leading: 12, bottom: 10, trailing: 12)
        c.titleLineBreakMode = .byWordWrapping
        c.background.backgroundColor = SelectorTheme.field
        c.background.strokeColor = SelectorTheme.fieldEdge
        c.background.strokeWidth = 1
        c.background.cornerRadius = 10
        c.baseForegroundColor = .white
        configuration = c
        contentHorizontalAlignment = .fill
        heightAnchor.constraint(greaterThanOrEqualToConstant: 44).isActive = true
        accessibilityLabel = label
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func layoutSubviews() {
        super.layoutSubviews()
        // Title left, chevron right, like a select box.
        if let t = titleLabel, let i = imageView, bounds.width > 0 {
            i.frame.origin.x = bounds.width - 12 - i.frame.width
            t.frame.origin.x = 12
            t.frame.size.width = max(0, i.frame.minX - 8 - 12)
        }
    }

    func show(_ title: String, value: String, accent: Bool) {
        guard var c = configuration else { return }
        var a = AttributedString(title)
        a.font = SelectorTheme.font(.subheadline, .semibold)
        c.attributedTitle = a
        c.baseForegroundColor = accent ? SelectorTheme.limeText : .white
        c.background.strokeColor = accent ? SelectorTheme.limeEdge : SelectorTheme.fieldEdge
        configuration = c
        accessibilityLabel = fieldLabel
        accessibilityValue = value
    }
}

/// Nine round line buttons (web `.s-lines`). Each has a ≥ 44 pt hit area;
/// when nine 44 pt targets do not fit the width they wrap onto two rows.
final class LineDotsView: UIView {
    var onPick: ((String) -> Void)?
    private var buttons: [(code: String, view: LineDot)] = []
    private var height: NSLayoutConstraint!

    init(lines: [SelectorLine]) {
        super.init(frame: .zero)
        translatesAutoresizingMaskIntoConstraints = false
        height = heightAnchor.constraint(equalToConstant: 48)
        height.isActive = true
        accessibilityContainerType = .semanticGroup
        accessibilityLabel = "1~9호선"
        setLines(lines)
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// Codes of the current circles; the panel rebuilds when they differ
    /// (the view may be built before the engine catalog is loaded).
    private(set) var codes: [String] = []

    func setLines(_ lines: [SelectorLine]) {
        let next = lines.map(\.code)
        guard next != codes else { return }
        buttons.forEach { $0.view.removeFromSuperview() }
        buttons.removeAll()
        codes = next
        for line in lines {
            let dot = LineDot(line: line)
            dot.addAction(UIAction { [weak self] _ in
                SeoulHaptics.shared.notch()
                self?.onPick?(line.code)
            }, for: .touchUpInside)
            addSubview(dot)
            buttons.append((line.code, dot))
        }
        setNeedsLayout()
    }

    func select(_ code: String) {
        for b in buttons { b.view.isSelected = b.code == code }
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        let n = buttons.count
        guard n > 0, bounds.width > 0 else { return }
        // 44 pt cells (touch minimum): nine fit on one row from 396 pt,
        // which the wide aside guarantees on landscape iPads.
        let target: CGFloat = 44
        let perRow = bounds.width >= CGFloat(n) * target ? n : (n + 1) / 2
        let rows = (n + perRow - 1) / perRow
        let cell = bounds.width / CGFloat(perRow)
        let side = min(cell, target)
        // Visible circle ~9 % of the panel like the web, inside the 44 pt cell.
        let disc = min(side - 6, max(32, bounds.width * 0.09))
        for (i, b) in buttons.enumerated() {
            let r = i / perRow, c = i % perRow
            let rowCount = r == rows - 1 ? n - r * perRow : perRow
            let rowCell = bounds.width / CGFloat(perRow)
            let inset = (bounds.width - rowCell * CGFloat(rowCount)) / 2
            b.view.frame = CGRect(x: inset + CGFloat(c) * rowCell + (rowCell - side) / 2,
                                  y: CGFloat(r) * (side + 4), width: side, height: side)
            b.view.disc = disc
        }
        let h = CGFloat(rows) * side + CGFloat(rows - 1) * 4
        if abs(height.constant - h) > 0.5 { height.constant = h }
    }
}

/// One line circle: number in white on the line colour, white ring when
/// chosen (web `aria-pressed=true` outline).
final class LineDot: UIControl {
    private let ring = CAShapeLayer()
    private let fill = CAShapeLayer()
    private let label = UILabel()
    var disc: CGFloat = 36 { didSet { if disc != oldValue { setNeedsLayout() } } }

    init(line: SelectorLine) {
        super.init(frame: .zero)
        accessibilityIdentifier = AccessibilityID.Menu.line(line.code)
        isAccessibilityElement = true
        accessibilityLabel = line.name
        accessibilityTraits = .button
        fill.fillColor = SelectorTheme.rgb(line.color).cgColor
        fill.strokeColor = UIColor.white.withAlphaComponent(0.19).cgColor
        fill.lineWidth = 1
        ring.fillColor = UIColor.clear.cgColor
        ring.strokeColor = UIColor.white.cgColor
        ring.lineWidth = 2
        ring.isHidden = true
        layer.addSublayer(ring)
        layer.addSublayer(fill)
        label.text = String(line.code.dropFirst())
        label.font = Self.digits(15)
        label.adjustsFontForContentSizeCategory = true
        label.textColor = .white
        label.textAlignment = .center
        addSubview(label)
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override var isSelected: Bool {
        didSet {
            ring.isHidden = !isSelected
            accessibilityTraits = isSelected ? [.button, .selected] : .button
        }
    }
    override var isHighlighted: Bool { didSet { alpha = isHighlighted ? 0.75 : 1 } }

    override func layoutSubviews() {
        super.layoutSubviews()
        let c = CGPoint(x: bounds.midX, y: bounds.midY)
        let d = min(disc, min(bounds.width, bounds.height) - 6)
        fill.path = UIBezierPath(ovalIn: CGRect(x: c.x - d / 2, y: c.y - d / 2, width: d, height: d)).cgPath
        let o = d / 2 + 4
        ring.path = UIBezierPath(ovalIn: CGRect(x: c.x - o, y: c.y - o, width: o * 2, height: o * 2)).cgPath
        label.frame = bounds
        label.font = Self.digits(max(13, d * 0.42))
    }

    /// Large-title metrics grow the least (about 1.8 times at the largest
    /// setting), so a single digit still fits the disc without a size cap.
    private static func digits(_ size: CGFloat) -> UIFont {
        UIFontMetrics(forTextStyle: .largeTitle).scaledFont(for: .systemFont(ofSize: size, weight: .heavy))
    }
}

/// Vehicle card (web `#s-vehicle`): line name and operator, the train art
/// over a tinted gradient, then model and car count.
final class VehicleCardView: UIView {
    private let gradient = CAGradientLayer()
    private let name = UILabel()
    private let operatorLabel = UILabel()
    private let image = UIImageView()
    private let model = UILabel()
    private let cars = UILabel()
    private let wide = UIStackView()
    private var imageHeight: NSLayoutConstraint!
    private var wideConstraints: [NSLayoutConstraint] = []
    private var compactConstraints: [NSLayoutConstraint] = []

    var compact = false { didSet { relayout() } }

    init() {
        super.init(frame: .zero)
        translatesAutoresizingMaskIntoConstraints = false
        accessibilityIdentifier = AccessibilityID.Menu.vehicle
        isAccessibilityElement = true
        layer.cornerRadius = 18
        layer.cornerCurve = .continuous
        layer.borderWidth = 1
        layer.borderColor = UIColor.white.withAlphaComponent(0.14).cgColor
        clipsToBounds = true
        gradient.startPoint = CGPoint(x: 0, y: 0)
        gradient.endPoint = CGPoint(x: 1, y: 1)
        layer.addSublayer(gradient)

        name.font = SelectorTheme.font(.title2, .heavy)
        operatorLabel.font = SelectorTheme.font(.caption1, .regular)
        model.font = SelectorTheme.font(.subheadline, .bold)
        cars.font = SelectorTheme.font(.caption1, .regular)
        for l in [name, operatorLabel, model, cars] {
            l.adjustsFontForContentSizeCategory = true
            l.textColor = l === name || l === model ? .white : SelectorTheme.rgb(0xe4edf7)
            l.numberOfLines = 0
        }
        operatorLabel.textAlignment = .right
        // Never squeezed: the card grows to fit its text (iPad build cut
        // the line name and model in half and hid operator / car count).
        for l in [name, operatorLabel, model, cars] {
            l.setContentCompressionResistancePriority(.required, for: .vertical)
            l.setContentHuggingPriority(.required, for: .vertical)
        }
        // Name and model take what they need; operator and car count keep
        // their one-line width beside them.
        for l in [operatorLabel, cars] {
            l.numberOfLines = 1
            l.setContentCompressionResistancePriority(.required, for: .horizontal)
            l.setContentHuggingPriority(.defaultHigh, for: .horizontal)
        }
        for l in [name, model] {
            l.setContentCompressionResistancePriority(.defaultHigh, for: .horizontal)
            l.setContentHuggingPriority(.defaultLow, for: .horizontal)
        }
        cars.textAlignment = .right
        image.contentMode = .scaleAspectFit
        image.layer.shadowColor = SelectorTheme.rgb(0x071329).cgColor
        image.layer.shadowOpacity = 0.5
        image.layer.shadowRadius = 8
        image.layer.shadowOffset = CGSize(width: 0, height: 11)

        let top = UIStackView([name, operatorLabel], axis: .horizontal, spacing: 8)
        top.alignment = .firstBaseline
        let bottom = UIStackView([model, cars], axis: .horizontal, spacing: 8)
        // .fill, not the helper's .fillEqually: equal halves plus the
        // operator / car-count widths pinned the card (and the whole form,
        // which fills the aside) to a ~169 pt column on iPad.
        top.distribution = .fill
        bottom.distribution = .fill
        bottom.alignment = .firstBaseline
        for v in [top, image, bottom] as [UIView] {
            v.translatesAutoresizingMaskIntoConstraints = false
            addSubview(v)
        }
        imageHeight = image.heightAnchor.constraint(equalToConstant: 130)
        wideConstraints = [
            top.topAnchor.constraint(equalTo: topAnchor, constant: 15),
            top.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 18),
            top.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -18),
            image.topAnchor.constraint(equalTo: top.bottomAnchor, constant: 2),
            image.leadingAnchor.constraint(equalTo: leadingAnchor, constant: -8),
            image.trailingAnchor.constraint(equalTo: trailingAnchor, constant: 8),
            imageHeight,
            bottom.topAnchor.constraint(equalTo: image.bottomAnchor, constant: 4),
            bottom.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 18),
            bottom.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -18),
            bottom.bottomAnchor.constraint(equalTo: bottomAnchor, constant: -14),
        ]
        // Phone: name | image | model + cars in one row.
        compactConstraints = [
            heightAnchor.constraint(greaterThanOrEqualToConstant: 57),
            top.leadingAnchor.constraint(equalTo: leadingAnchor, constant: 10),
            top.centerYAnchor.constraint(equalTo: centerYAnchor),
            top.topAnchor.constraint(greaterThanOrEqualTo: topAnchor, constant: 6),
            image.leadingAnchor.constraint(equalTo: top.trailingAnchor, constant: 6),
            image.widthAnchor.constraint(equalTo: widthAnchor, multiplier: 0.34),
            image.heightAnchor.constraint(equalToConstant: 55),
            image.centerYAnchor.constraint(equalTo: centerYAnchor),
            bottom.leadingAnchor.constraint(greaterThanOrEqualTo: image.trailingAnchor, constant: 6),
            bottom.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -10),
            bottom.centerYAnchor.constraint(equalTo: centerYAnchor),
            bottom.topAnchor.constraint(greaterThanOrEqualTo: topAnchor, constant: 6),
            bottom.bottomAnchor.constraint(lessThanOrEqualTo: bottomAnchor, constant: -6),
            top.bottomAnchor.constraint(lessThanOrEqualTo: bottomAnchor, constant: -6),
        ]
        self.top = top
        self.bottom = bottom
        relayout()
    }

    private var top: UIStackView!
    private var bottom: UIStackView!

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    private func relayout() {
        NSLayoutConstraint.deactivate(compact ? wideConstraints : compactConstraints)
        NSLayoutConstraint.activate(compact ? compactConstraints : wideConstraints)
        operatorLabel.isHidden = compact
        top.axis = compact ? .vertical : .horizontal
        bottom.axis = compact ? .vertical : .horizontal
        bottom.alignment = compact ? .trailing : .firstBaseline
        name.font = SelectorTheme.font(compact ? .subheadline : .title2, .heavy)
        layer.cornerRadius = compact ? 12 : 18
    }

    override func layoutSubviews() {
        super.layoutSubviews()
        gradient.frame = bounds
        // Web: clamp(95px, 18vh, 177px), smaller on short screens.
        if !compact, let h = window?.bounds.height {
            imageHeight.constant = min(177, max(80, h * (h < 905 ? 0.13 : 0.18)))
        }
    }

    func apply(_ s: SelectorSnapshot) {
        let tint = SelectorTheme.rgb(s.color)
        gradient.colors = [SelectorTheme.mix(tint, 0.9, SelectorTheme.rgb(0x15263f)).cgColor,
                           SelectorTheme.rgb(0x142335).cgColor]
        gradient.locations = [0, 0.95]
        name.text = s.lineName
        operatorLabel.text = s.operatorName
        // The model already gives the web caption ("2000호대 전동차").
        model.text = s.model
        cars.text = s.cars > 0 ? "\(s.cars)량 편성" : ""
        image.image = SelectorTheme.art(s.art)
        image.isHidden = image.image == nil && compact
        accessibilityLabel = [s.lineName, s.operatorName, model.text ?? "", cars.text ?? ""]
            .filter { !$0.isEmpty }.joined(separator: ", ")
    }
}
