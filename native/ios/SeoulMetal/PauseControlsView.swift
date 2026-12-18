import UIKit

/// Pause menu (Esc). Each button selects the engine's own menu item by
/// moving focus with arrow keys and confirming with Enter, so behaviour is
/// identical to the keyboard path; cameras use their direct digit keys.
final class PauseControlsView: PassthroughView {
    private var mainPanel: UIView?
    override var occupiedViews: [UIView] { mainPanel.map { [$0] } ?? [] }

    /// Engine menu order (app/navigation.rs pause_action): 0 resume,
    /// 1 look around, 2 trip selector, 3 HUD, 4 map, 5 help, 6 follow, 7… cameras.
    private static let actions: [(String, String, String)] = [
        ("운행 재개", "play.fill", AccessibilityID.Pause.resume),
        ("멈춘 채 둘러보기", "binoculars", AccessibilityID.Pause.lookAround),
        ("운행 선택", "list.bullet.rectangle", AccessibilityID.Pause.menu),
        ("운전 안내 표시", "rectangle.on.rectangle", AccessibilityID.Pause.hud),
        ("노선도", "map", AccessibilityID.Pause.map),
        ("조작 도움말", "questionmark.circle", AccessibilityID.Pause.help),
        ("시선 따라보기", "scope", AccessibilityID.Pause.follow),
    ]
    private static let itemCount = actions.count + EngineState.View.allCases.count

    private let bridge: EngineBridge
    private var actionButtons: [ControlButton] = []
    private var cameraButtons: [EngineState.View: ControlButton] = [:]
    private let settings = ControlButton(title: "설정", symbol: "gearshape", id: AccessibilityID.Pause.settings)
    private let emergency = ControlButton(title: "비상", symbol: "exclamationmark.octagon.fill", id: AccessibilityID.Drive.emergency, accessibilityLabel: "비상제동")
    private var focus = 0
    var onSettings: (() -> Void)?

    init(bridge: EngineBridge) {
        self.bridge = bridge
        super.init(frame: .zero)
        accessibilityIdentifier = AccessibilityID.Pause.root
        for (i, a) in Self.actions.enumerated() {
            let b = ControlButton(title: a.0, symbol: a.1, id: a.2)
            b.onTap = { [weak self] in self?.choose(i) }
            actionButtons.append(b)
        }
        actionButtons[0].style = .primary
        for v in EngineState.View.allCases {
            let b = ControlButton(title: v.title, symbol: v.symbol, id: AccessibilityID.Pause.camera(v), accessibilityLabel: "\(v.title) 시점으로 보기")
            b.onTap = { [weak self] in self?.bridge.tap(v.key) }
            cameraButtons[v] = b
        }
        settings.onTap = { [weak self] in self?.onSettings?() }

        // Same grids as before at regular sizes (2+3+3 actions, 4+4
        // cameras); long titles or large Dynamic Type drop columns instead of
        // clipping (iPad audit "Text clipped"). Indices stay the engine's.
        let actionGrid = AdaptiveButtonRows([
            [actionButtons[0], actionButtons[1]],
            [actionButtons[2], actionButtons[4], actionButtons[5]],
            [actionButtons[3], actionButtons[6], settings],
        ], maxColumns: 3)
        let views = EngineState.View.allCases.compactMap { cameraButtons[$0] }
        let cameraGrid = AdaptiveButtonRows([Array(views.prefix(4)), Array(views.dropFirst(4))], maxColumns: 4)
        let header = UILabel()
        header.text = "일시정지"
        header.font = .scaled(.title3, weight: .bold)
        header.adjustsFontForContentSizeCategory = true
        header.numberOfLines = 0
        header.textColor = .white
        header.accessibilityTraits = .header
        // Emergency stays reachable even with the menu up.
        emergency.style = .danger
        emergency.onHold = { [weak self] d in
            guard d else { return }
            SeoulHaptics.shared.warning()
            self?.bridge.emergency()
        }
        top.addArrangedSubview(header)
        top.addArrangedSubview(emergency)
        top.axis = .horizontal
        top.spacing = 10
        top.distribution = .fill
        top.alignment = .center
        top.translatesAutoresizingMaskIntoConstraints = false
        // 96 pt is preferred; a larger title may widen it (never clipped),
        // and the header wraps first. At accessibility sizes the header gets
        // its own line above the button.
        emergency.widthAnchor.constraint(greaterThanOrEqualToConstant: 96).isActive = true
        let preferred = emergency.widthAnchor.constraint(equalToConstant: 96)
        preferred.priority = .defaultLow
        preferred.isActive = true
        header.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)
        header.setContentHuggingPriority(.defaultLow, for: .horizontal)
        applyTopAxis()
        registerForTraitChanges([UITraitPreferredContentSizeCategory.self]) { (self: Self, _: UITraitCollection) in
            self.applyTopAxis()
        }
        let rows = UIStackView([top, actionGrid, cameraGrid], axis: .vertical, spacing: 10)
        rows.distribution = .fill
        let (panel, _) = OverlayStyle.scrollingPanel(content: rows)
        addSubview(panel)
        mainPanel = panel
        let safe = safeAreaLayoutGuide
        let width = panel.widthAnchor.constraint(equalToConstant: 540)
        width.priority = .defaultHigh
        NSLayoutConstraint.activate([
            panel.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            panel.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -8),
            panel.widthAnchor.constraint(lessThanOrEqualTo: safe.widthAnchor, constant: -16),
            panel.topAnchor.constraint(greaterThanOrEqualTo: safe.topAnchor, constant: 8),
            width,
        ])
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    private let top = UIStackView()

    private func applyTopAxis() {
        let large = traitCollection.preferredContentSizeCategory.isAccessibilityCategory
        top.axis = large ? .vertical : .horizontal
        top.alignment = large ? .leading : .center
    }

    private func choose(_ item: Int) {
        if item == 0 {
            bridge.tap(.escape)
            return
        }
        let n = Self.itemCount
        let steps = ((item - focus) % n + n) % n
        for _ in 0..<steps { bridge.tap(.arrowDown) }
        focus = item
        bridge.tap(.enter)
    }

    func update(_ s: EngineState) {
        focus = s.pauseMenu.index
        // Titles stay touch-worded ("시선 따라보기", not the HUD's "마우스
        // 따라보기"); the order is the engine's pause_action order.
        actionButtons[3].isOn = s.hud
        actionButtons[6].isOn = s.followMouse
        for (v, b) in cameraButtons { b.isOn = v == s.view }
    }
}

/// Help page (F1). The engine draws the keyboard reference; this adds a
/// close button and a short touch guide for VoiceOver and touch users.
final class HelpControlsView: PassthroughView {
    private var helpPanel: UIView?
    override var occupiedViews: [UIView] { helpPanel.map { [$0] } ?? [] }

    private let bridge: EngineBridge

    static let touchGuide = """
    화면 끌기: 시선 회전 · 두 손가락 오므리기: 시야각(자유·비행에서는 이동 속도)
    두 손가락 탭: 시점 초기화 · 마스콘: 위로 밀면 역행, 아래로 내리면 제동
    출입문: 정차 중 '출입문'으로 열기·닫기, '자동문/수동문'으로 방식 전환 · 출발 부저가 끝난 뒤 역행
    비상 버튼은 누르는 즉시 비상제동 · 하드웨어 키보드를 연결하면 Mac 단축키를 그대로 사용
    """

    init(bridge: EngineBridge) {
        self.bridge = bridge
        super.init(frame: .zero)
        accessibilityIdentifier = AccessibilityID.Help.root
        let close = ControlButton(title: "닫기", symbol: "xmark", id: AccessibilityID.Help.close, accessibilityLabel: "도움말 닫기")
        close.onTap = { [weak self] in self?.bridge.tap(.escape) }
        let label = UILabel()
        label.text = Self.touchGuide
        label.numberOfLines = 0
        label.textColor = .white
        label.font = .preferredFont(forTextStyle: .footnote)
        label.adjustsFontForContentSizeCategory = true
        let panel = OverlayStyle.panel()
        panel.translatesAutoresizingMaskIntoConstraints = false
        helpPanel = panel
        let row = UIStackView([label, close], axis: .horizontal, spacing: 10)
        row.distribution = .fill
        row.alignment = .center
        panel.contentView.addSubview(row)
        addSubview(panel)
        let safe = safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            panel.bottomAnchor.constraint(equalTo: safe.bottomAnchor, constant: -10),
            panel.centerXAnchor.constraint(equalTo: safe.centerXAnchor),
            panel.widthAnchor.constraint(lessThanOrEqualTo: safe.widthAnchor, constant: -16),
            row.leadingAnchor.constraint(equalTo: panel.contentView.leadingAnchor, constant: 12),
            row.trailingAnchor.constraint(equalTo: panel.contentView.trailingAnchor, constant: -12),
            row.topAnchor.constraint(equalTo: panel.contentView.topAnchor, constant: 8),
            row.bottomAnchor.constraint(equalTo: panel.contentView.bottomAnchor, constant: -8),
            close.widthAnchor.constraint(equalToConstant: 88),
        ])
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }
}
