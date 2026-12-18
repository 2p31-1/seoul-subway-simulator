import UIKit

/// Route map page. Pan and pinch on the map reach the engine as pointer drag
/// and wheel. The three exits stay distinct, as on macOS:
/// - 닫기 (G / Esc): back to where the map was opened from (driving or the
///   selector), the running trip untouched;
/// - 운행 선택으로 (Tab): to the trip selector;
/// - 새 운행 시작 (Enter): starts the selected trip.
/// A station list stands in for tapping the drawn map (VoiceOver, small
/// screens).
final class MapControlsView: PassthroughView {
    private var mainPanel: UIView?
    override var occupiedViews: [UIView] { mainPanel.map { [$0] } ?? [] }

    private let bridge: EngineBridge
    private let close = ControlButton(title: "닫기", symbol: "xmark", id: AccessibilityID.Map.close, accessibilityLabel: "노선도 닫기")
    private let toSelector = ControlButton(title: "운행 선택", symbol: "list.bullet.rectangle", id: "seoul.map.selector", accessibilityLabel: "운행 선택으로")
    private let mute = ControlButton(title: nil, symbol: "speaker.wave.2", id: "seoul.map.mute", accessibilityLabel: "음소거")
    private let reset = ControlButton(title: "전체", symbol: "arrow.up.left.and.arrow.down.right", id: AccessibilityID.Map.reset, accessibilityLabel: "전체 보기")
    private let zoomOut = ControlButton(title: nil, symbol: "minus.magnifyingglass", id: AccessibilityID.Map.zoomOut, accessibilityLabel: "축소")
    private let zoomIn = ControlButton(title: nil, symbol: "plus.magnifyingglass", id: AccessibilityID.Map.zoomIn, accessibilityLabel: "확대")
    private let locate = ControlButton(title: "선택역", symbol: "scope", id: AccessibilityID.Map.locate, accessibilityLabel: "선택역으로 이동")
    private let routePrev = ControlButton(title: "계통", symbol: "chevron.left", id: AccessibilityID.Map.routePrev, accessibilityLabel: "이전 계통")
    private let routeNext = ControlButton(title: "계통", symbol: "chevron.right", id: AccessibilityID.Map.routeNext, accessibilityLabel: "다음 계통")
    private let direction = ControlButton(title: "방향", symbol: "arrow.left.arrow.right", id: AccessibilityID.Map.direction, accessibilityLabel: "반대 방향")
    private let stationPrev = ControlButton(title: "이전역", symbol: "chevron.up", id: AccessibilityID.Map.stationPrev)
    private let stationNext = ControlButton(title: "다음역", symbol: "chevron.down", id: AccessibilityID.Map.stationNext)
    private let confirm = ControlButton(title: "새 운행", symbol: "play.fill", id: AccessibilityID.Map.confirm, accessibilityLabel: "선택한 역에서 새 운행 시작")
    private let caption = UILabel()
    private lazy var strip = StationStrip(bridge: bridge, idPrefix: "seoul.map.station.", command: "map_select")

    init(bridge: EngineBridge) {
        self.bridge = bridge
        super.init(frame: .zero)
        accessibilityIdentifier = AccessibilityID.Map.root
        let taps: [(ControlButton, HIDKey)] = [
            (toSelector, .tab), (mute, .m), (reset, .digit0), (locate, .r), (direction, .v),
        ]
        for (b, k) in taps { b.onTap = { [weak self] in self?.bridge.tap(k) } }
        // Explicit map commands: close back to where the map came from,
        // or start the selected trip.
        close.onTap = { [weak self] in self?.bridge.command(["cmd": "map", "open": false]) }
        confirm.onTap = { [weak self] in self?.bridge.command(["cmd": "map_confirm"]) }
        let holds: [(ControlButton, HIDKey)] = [
            (zoomOut, .minus), (zoomIn, .equal), (routePrev, .arrowLeft), (routeNext, .arrowRight),
            (stationPrev, .arrowUp), (stationNext, .arrowDown),
        ]
        for (b, k) in holds {
            b.repeats = true
            b.onHold = { [weak self] d in self?.bridge.key(k, pressed: d) }
        }
        confirm.style = .primary

        caption.textColor = .white
        caption.font = .preferredFont(forTextStyle: .subheadline)
        caption.adjustsFontForContentSizeCategory = true
        caption.numberOfLines = 0
        caption.accessibilityTraits = .header

        let rows = UIStackView([
            caption,
            strip,
            // At most five per row so a 320 pt-wide portrait phone keeps 44 pt.
            UIStackView([close, toSelector, mute, confirm], axis: .horizontal, spacing: 6),
            UIStackView([reset, zoomOut, zoomIn, locate], axis: .horizontal, spacing: 6),
            UIStackView([routePrev, routeNext, direction, stationPrev, stationNext], axis: .horizontal, spacing: 6),
        ], axis: .vertical, spacing: 6)
        rows.distribution = .fill
        let (panel, _) = OverlayStyle.scrollingPanel(content: rows)
        addSubview(panel)
        mainPanel = panel
        let safe = safeAreaLayoutGuide
        let wide = panel.widthAnchor.constraint(equalToConstant: 680)
        wide.priority = .defaultHigh
        // The map needs its area, so the panel takes at most half the height
        // and scrolls beyond that.
        NSLayoutConstraint.activate([
            panel.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -8),
            panel.heightAnchor.constraint(lessThanOrEqualTo: safe.heightAnchor, multiplier: 0.55),
            panel.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            panel.widthAnchor.constraint(lessThanOrEqualTo: safe.widthAnchor, constant: -16),
            wide,
        ])
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    func update(_ s: EngineState) {
        let sel = s.selector
        caption.text = [sel.line, sel.direction, sel.station].filter { !$0.isEmpty }.joined(separator: " · ")
        caption.accessibilityLabel = "노선도. \(caption.text ?? "")"
        mute.isOn = s.muted
        mute.setSymbol(s.muted ? "speaker.slash" : "speaker.wave.2")
        strip.update(s)
    }
}
