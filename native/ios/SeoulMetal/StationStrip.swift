import UIKit

/// Horizontal list of departure stations for the selected route. Used by the
/// trip selector and, as the VoiceOver / touch alternative to tapping the
/// drawn map, by the route map page. Picking a station previews it with the
/// engine `selector` command; nothing starts until the user confirms.
final class StationStrip: UIScrollView {
    private let bridge: EngineBridge
    private let idPrefix: String
    private let stack = UIStackView()
    private var routeKey: Int?
    private var buttons: [Int: UIButton] = [:]

    private let command: String

    /// `idPrefix` + index forms each button identifier, e.g.
    /// "seoul.menu.station." or "seoul.map.station.". `command`: "selector"
    /// on the trip selector, "map_select" on the map (selects, never starts).
    init(bridge: EngineBridge, idPrefix: String, command: String = "selector") {
        self.bridge = bridge
        self.idPrefix = idPrefix
        self.command = command
        super.init(frame: .zero)
        showsHorizontalScrollIndicator = false
        translatesAutoresizingMaskIntoConstraints = false
        stack.axis = .horizontal
        stack.spacing = 6
        stack.alignment = .fill
        stack.translatesAutoresizingMaskIntoConstraints = false
        addSubview(stack)
        accessibilityLabel = "출발역 목록"
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: contentLayoutGuide.leadingAnchor),
            stack.trailingAnchor.constraint(equalTo: contentLayoutGuide.trailingAnchor),
            stack.topAnchor.constraint(equalTo: contentLayoutGuide.topAnchor),
            stack.bottomAnchor.constraint(equalTo: contentLayoutGuide.bottomAnchor),
            // No vertical scrolling: the strip is exactly as tall as its
            // tallest button, so it grows with Dynamic Type instead of
            // clipping titles (it was fixed at 46 pt). Buttons stay ≥ 44 pt.
            stack.heightAnchor.constraint(equalTo: frameLayoutGuide.heightAnchor),
            heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
        ])
        alwaysBounceVertical = false
        // Settle on the smallest height that fits (below button hugging).
        let fit = heightAnchor.constraint(equalToConstant: 0)
        fit.priority = .fittingSizeLevel
        fit.isActive = true
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// Title insets; the measured size below adds exactly these.
    private static let insets = NSDirectionalEdgeInsets(top: 10, leading: 14, bottom: 10, trailing: 14)
    /// Per-button size floors from the measured title (see applyTitleSizes).
    private var sizeConstraints: [Int: (w: NSLayoutConstraint, h: NSLayoutConstraint)] = [:]
    private var names: [Int: String] = [:]
    private var traitRegistration: (any UITraitChangeRegistration)?

    /// Title font: body style at the current Dynamic Type size.
    private var titleFont: UIFont {
        UIFont.preferredFont(forTextStyle: .body, compatibleWith: traitCollection)
    }

    private func rebuild(_ route: EngineCatalog.Route) {
        stack.arrangedSubviews.forEach { $0.removeFromSuperview() }
        buttons.removeAll()
        sizeConstraints.removeAll()
        names.removeAll()
        for stop in route.stops where stop.departure {
            var cfg = UIButton.Configuration.filled()
            cfg.title = stop.name
            cfg.baseBackgroundColor = UIColor.black.withAlphaComponent(0.45)
            cfg.baseForegroundColor = .white
            cfg.cornerStyle = .capsule
            cfg.contentInsets = Self.insets
            // A horizontally scrolling list: names stay on one line and each
            // button is as wide as its name, never wrapped or squeezed.
            cfg.titleLineBreakMode = .byClipping
            let b = UIButton(configuration: cfg)
            b.titleLabel?.numberOfLines = 1
            b.setContentCompressionResistancePriority(.required, for: .horizontal)
            b.setContentCompressionResistancePriority(.required, for: .vertical)
            b.setContentHuggingPriority(.defaultHigh, for: .horizontal)
            b.accessibilityIdentifier = idPrefix + String(stop.index)
            b.accessibilityLabel = stop.name
            b.accessibilityHint = "이 역을 출발역으로 고릅니다."
            // Floors from the measured title (font metrics + insets), so the
            // button is never narrower or shorter than its own one-line
            // name at any text size; 44 pt touch minimum on both axes.
            let w = b.widthAnchor.constraint(greaterThanOrEqualToConstant: 44)
            let h = b.heightAnchor.constraint(greaterThanOrEqualToConstant: 44)
            NSLayoutConstraint.activate([w, h])
            let index = stop.index, key = route.key
            b.addAction(UIAction { [weak self] _ in
                SeoulHaptics.shared.notch()
                guard let self else { return }
                self.bridge.command(["cmd": self.command, "route": key, "stop": index])
            }, for: .touchUpInside)
            buttons[stop.index] = b
            names[stop.index] = stop.name
            sizeConstraints[stop.index] = (w, h)
            stack.addArrangedSubview(b)
        }
        applyTitleSizes()
        if traitRegistration == nil {
            traitRegistration = registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
                self.applyTitleSizes()
            }
        }
    }

    /// Sets each title's font for the current text size and sizes its
    /// button from the measured one-line title plus insets (rounded up).
    private func applyTitleSizes() {
        let font = titleFont
        for (i, b) in buttons {
            guard let name = names[i], let c = sizeConstraints[i] else { continue }
            b.configuration?.titleTextAttributesTransformer = UIConfigurationTextAttributesTransformer { attrs in
                var a = attrs
                a.font = font
                return a
            }
            let text = (name as NSString).size(withAttributes: [.font: font])
            let pad = Self.insets
            c.w.constant = max(44, ceil(text.width) + pad.leading + pad.trailing + 2)
            c.h.constant = max(44, ceil(max(text.height, font.lineHeight)) + pad.top + pad.bottom)
        }
        setNeedsLayout()
    }

    /// Selected route key / stop from state (selector.route / selector.stop).
    func update(_ s: EngineState) {
        let sel = s.raw["selector"] as? [String: Any]
        guard let key = (sel?["route"] as? NSNumber)?.intValue,
              let route = bridge.catalog.routes.first(where: { $0.key == key }) else { return }
        if key != routeKey {
            routeKey = key
            rebuild(route)
        }
        let stop = (sel?["stop"] as? NSNumber)?.intValue
        for (i, b) in buttons {
            let selected = i == stop
            b.configuration?.baseBackgroundColor = selected ? .systemYellow : UIColor.black.withAlphaComponent(0.45)
            b.configuration?.baseForegroundColor = selected ? .black : .white
            b.accessibilityTraits = selected ? [.button, .selected] : .button
            if selected, !isTracking, !isDecelerating {
                layoutIfNeeded()
                scrollRectToVisible(b.frame.insetBy(dx: -60, dy: 0), animated: false)
            }
        }
    }
}
