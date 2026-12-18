import UIKit

/// Station search after the web selector's "역 검색" sheet (src/seoul
/// main.ts `#find`): matches station name, station number or English name in
/// every service and lists "line badge · name · number · service". Tapping a
/// result closes the sheet and previews that station (`onPick`); it never
/// starts a trip. Phones get a full-height sheet, iPad a popover from the
/// search button. The list sits on the keyboard layout guide so the last
/// results stay reachable above the software keyboard.
final class SelectorStationSearchController: UIViewController {
    struct Result {
        let code: String
        let lineName: String
        let title: String
        let color: UIColor
        let name: String
        let stationCode: String
        let english: String
        /// Which of two same-named stops of one service ("순환 진입", "새절 방면").
        let note: String?
        /// Index in the code's forward route (accessibility id and resolve key).
        let index: Int
    }

    private let catalog: EngineCatalog
    private let preferDir: Int
    private let onPick: (Int, Int) -> Void
    private let all: [Result]
    private var shown: [Result] = []

    private let field = UISearchTextField()
    private let closeButton = UIButton(type: .system)
    private let titleLabel = UILabel()
    private let table = UITableView(frame: .zero, style: .plain)
    private let empty = UILabel()

    private static let sheetColor = UIColor(red: 0x14 / 255, green: 0x1e / 255, blue: 0x2b / 255, alpha: 1)
    private static let muted = UIColor(red: 0x96 / 255, green: 0xa8 / 255, blue: 0xbd / 255, alpha: 1)

    init(catalog: EngineCatalog, preferDir: Int = 1, onPick: @escaping (Int, Int) -> Void) {
        self.catalog = catalog
        self.preferDir = preferDir
        self.onPick = onPick
        all = SelectorNetworkMap(catalog: catalog).courses.flatMap { c in
            c.stations.indices.map { j in
                let s = c.stations[j]
                return Result(code: c.code, lineName: c.lineName, title: c.title, color: c.color,
                              name: s.name, stationCode: s.code, english: s.english,
                              note: SelectorNetworkMap.occurrenceNote(course: c, station: j), index: s.index)
            }
        }
        super.init(nibName: nil, bundle: nil)
        overrideUserInterfaceStyle = .dark
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    /// Presents the search: a large sheet on compact widths, a popover from
    /// `anchor` on iPad (falls back to a form sheet without an anchor).
    @MainActor
    static func present(from host: UIViewController, anchor: UIView?, catalog: EngineCatalog, preferDir: Int = 1,
                        onPick: @escaping (Int, Int) -> Void) {
        let top = host.presentedViewController == nil ? host : host.topPresented
        guard !(top is SelectorStationSearchController) else { return }
        let vc = SelectorStationSearchController(catalog: catalog, preferDir: preferDir, onPick: onPick)
        if top.traitCollection.horizontalSizeClass == .regular, let anchor {
            vc.modalPresentationStyle = .popover
            vc.preferredContentSize = CGSize(width: 440, height: 560)
            if let pop = vc.popoverPresentationController {
                pop.sourceView = anchor
                pop.sourceRect = anchor.bounds
                pop.permittedArrowDirections = [.up, .left, .right]
                pop.backgroundColor = sheetColor
            }
        } else {
            vc.modalPresentationStyle = .pageSheet
            if let sheet = vc.sheetPresentationController {
                // The keyboard is up at once, so only the full height is useful
                // (a medium detent leaves no rows on a landscape phone).
                sheet.detents = [.large()]
                sheet.prefersGrabberVisible = true
                sheet.preferredCornerRadius = 20
            }
        }
        top.present(vc, animated: true)
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = Self.sheetColor
        view.accessibilityIdentifier = SelectorMapID.Search.root
        view.accessibilityViewIsModal = true

        titleLabel.text = "역 검색"
        titleLabel.font = .preferredFont(forTextStyle: .title3).withWeight(.bold)
        titleLabel.adjustsFontForContentSizeCategory = true
        titleLabel.textColor = .white
        titleLabel.accessibilityTraits = .header

        var close = UIButton.Configuration.plain()
        close.image = UIImage(systemName: "xmark", withConfiguration: UIImage.SymbolConfiguration(pointSize: 17, weight: .semibold))
        close.baseForegroundColor = .white
        closeButton.configuration = close
        closeButton.accessibilityIdentifier = SelectorMapID.Search.close
        closeButton.accessibilityLabel = "닫기"
        closeButton.addAction(UIAction { [weak self] _ in self?.dismiss(animated: true) }, for: .touchUpInside)

        field.placeholder = "서울역, 133, Seoul"
        field.accessibilityIdentifier = SelectorMapID.Search.field
        field.accessibilityLabel = "역 이름, 역번호 또는 영문 역명"
        field.font = .preferredFont(forTextStyle: .body) // ≥ 16 pt: no zoom-style jumps
        field.adjustsFontForContentSizeCategory = true
        field.textColor = .white
        field.backgroundColor = UIColor(red: 0x1c / 255, green: 0x27 / 255, blue: 0x35 / 255, alpha: 1)
        field.autocorrectionType = .no
        field.autocapitalizationType = .none
        field.spellCheckingType = .no
        field.returnKeyType = .search
        field.enablesReturnKeyAutomatically = false
        field.clearButtonMode = .whileEditing
        field.delegate = self
        field.addAction(UIAction { [weak self] _ in self?.filter() }, for: .editingChanged)

        table.backgroundColor = .clear
        table.separatorColor = UIColor.white.withAlphaComponent(0.09)
        table.separatorInset = UIEdgeInsets(top: 0, left: 4, bottom: 0, right: 4)
        table.keyboardDismissMode = .interactive
        table.rowHeight = UITableView.automaticDimension
        table.estimatedRowHeight = 52
        table.dataSource = self
        table.delegate = self
        table.register(ResultCell.self, forCellReuseIdentifier: ResultCell.reuse)
        table.accessibilityIdentifier = "seoul.search.results"

        empty.text = "검색 결과가 없습니다."
        empty.textColor = Self.muted
        empty.font = .preferredFont(forTextStyle: .body)
        empty.adjustsFontForContentSizeCategory = true
        empty.textAlignment = .center
        empty.accessibilityIdentifier = SelectorMapID.Search.empty
        empty.isHidden = true

        for v in [titleLabel, closeButton, field, table, empty] as [UIView] {
            v.translatesAutoresizingMaskIntoConstraints = false
            view.addSubview(v)
        }
        let safe = view.safeAreaLayoutGuide
        // Never below the keyboard, and never below the safe area without it.
        view.keyboardLayoutGuide.followsUndockedKeyboard = true
        NSLayoutConstraint.activate([
            closeButton.topAnchor.constraint(equalTo: safe.topAnchor, constant: 8),
            closeButton.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -8),
            closeButton.widthAnchor.constraint(greaterThanOrEqualToConstant: 44),
            closeButton.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
            titleLabel.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 20),
            titleLabel.centerYAnchor.constraint(equalTo: closeButton.centerYAnchor),
            titleLabel.trailingAnchor.constraint(lessThanOrEqualTo: closeButton.leadingAnchor, constant: -8),
            field.topAnchor.constraint(equalTo: closeButton.bottomAnchor, constant: 8),
            field.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 16),
            field.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -16),
            field.heightAnchor.constraint(greaterThanOrEqualToConstant: 44),
            table.topAnchor.constraint(equalTo: field.bottomAnchor, constant: 8),
            table.leadingAnchor.constraint(equalTo: safe.leadingAnchor, constant: 12),
            table.trailingAnchor.constraint(equalTo: safe.trailingAnchor, constant: -12),
            table.bottomAnchor.constraint(equalTo: view.keyboardLayoutGuide.topAnchor),
            table.bottomAnchor.constraint(lessThanOrEqualTo: safe.bottomAnchor),
            empty.topAnchor.constraint(equalTo: field.bottomAnchor, constant: 28),
            empty.leadingAnchor.constraint(equalTo: table.leadingAnchor),
            empty.trailingAnchor.constraint(equalTo: table.trailingAnchor),
        ])
        filter()
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        // Like the web's autofocus; with VoiceOver the title is read first.
        if !UIAccessibility.isVoiceOverRunning { field.becomeFirstResponder() }
    }

    override func viewWillDisappear(_ animated: Bool) {
        super.viewWillDisappear(animated)
        field.resignFirstResponder()
    }

    override var keyCommands: [UIKeyCommand]? {
        let esc = UIKeyCommand(title: "닫기", action: #selector(closeFromKey), input: UIKeyCommand.inputEscape)
        esc.wantsPriorityOverSystemBehavior = true
        return [esc]
    }

    @objc private func closeFromKey() { dismiss(animated: true) }
    override func accessibilityPerformEscape() -> Bool { dismiss(animated: true); return true }

    // MARK: Filtering

    /// Same fields as the web (name, English name, station number), case
    /// and width insensitive; spaces in the query are ignored for Korean
    /// names typed with or without them.
    static func matches(_ r: Result, query q: String) -> Bool {
        if q.isEmpty { return true }
        let options: String.CompareOptions = [.caseInsensitive, .diacriticInsensitive, .widthInsensitive]
        let compact = q.replacingOccurrences(of: " ", with: "")
        for t in [r.name, r.english, r.stationCode] {
            if t.range(of: q, options: options) != nil { return true }
            if !compact.isEmpty, t.replacingOccurrences(of: " ", with: "").range(of: compact, options: options) != nil { return true }
        }
        return false
    }

    private func filter() {
        let q = (field.text ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        shown = all.filter { Self.matches($0, query: q) }
        empty.isHidden = !shown.isEmpty
        table.reloadData()
        if !shown.isEmpty { table.scrollToRow(at: IndexPath(row: 0, section: 0), at: .top, animated: false) }
        UIAccessibility.post(notification: .announcement, argument: shown.isEmpty ? "검색 결과가 없습니다." : "결과 \(shown.count)개")
    }

    private func choose(_ r: Result) {
        guard let picked = SelectorNetworkMap.resolve(catalog: catalog, code: r.code, stopIndex: r.index, preferDir: preferDir) else { return }
        SeoulHaptics.shared.notch()
        let onPick = self.onPick
        field.resignFirstResponder()
        // Preview only after the sheet is gone, so the selector's own focus
        // and layout settle on the new station.
        dismiss(animated: true) { onPick(picked.route, picked.stop) }
    }
}

extension SelectorStationSearchController: UITableViewDataSource, UITableViewDelegate, UITextFieldDelegate {
    func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int { shown.count }

    func tableView(_ tableView: UITableView, cellForRowAt indexPath: IndexPath) -> UITableViewCell {
        let cell = tableView.dequeueReusableCell(withIdentifier: ResultCell.reuse, for: indexPath) as! ResultCell
        cell.show(shown[indexPath.row])
        return cell
    }

    func tableView(_ tableView: UITableView, didSelectRowAt indexPath: IndexPath) {
        tableView.deselectRow(at: indexPath, animated: true)
        choose(shown[indexPath.row])
    }

    /// Return only hides the keyboard: a station is chosen by tapping it.
    func textFieldShouldReturn(_ textField: UITextField) -> Bool {
        textField.resignFirstResponder()
        return false
    }
}

private final class ResultCell: UITableViewCell {
    static let reuse = "result"
    private let badge = UILabel()
    private let name = UILabel()
    private let detail = UILabel()

    override init(style: UITableViewCell.CellStyle, reuseIdentifier: String?) {
        super.init(style: style, reuseIdentifier: reuseIdentifier)
        backgroundColor = .clear
        let selected = UIView()
        selected.backgroundColor = UIColor.white.withAlphaComponent(0.06)
        selectedBackgroundView = selected

        badge.font = .scaled(size: 12, weight: .bold, maximum: 18)
        badge.adjustsFontForContentSizeCategory = true
        badge.textColor = .white
        badge.textAlignment = .center
        badge.adjustsFontSizeToFitWidth = true
        badge.minimumScaleFactor = 0.6
        badge.layer.cornerRadius = 15
        badge.layer.masksToBounds = true
        name.font = .preferredFont(forTextStyle: .body)
        name.adjustsFontForContentSizeCategory = true
        name.textColor = .white
        name.numberOfLines = 0
        detail.font = .preferredFont(forTextStyle: .footnote)
        detail.adjustsFontForContentSizeCategory = true
        detail.textColor = UIColor(red: 0x96 / 255, green: 0xa8 / 255, blue: 0xbd / 255, alpha: 1)
        detail.numberOfLines = 0

        // Badge, then name over "number · service" (the web's mobile grid).
        let text = UIStackView(arrangedSubviews: [name, detail])
        text.axis = .vertical
        text.spacing = 2
        for v in [badge, text] as [UIView] {
            v.translatesAutoresizingMaskIntoConstraints = false
            contentView.addSubview(v)
        }
        NSLayoutConstraint.activate([
            badge.leadingAnchor.constraint(equalTo: contentView.leadingAnchor, constant: 4),
            badge.centerYAnchor.constraint(equalTo: contentView.centerYAnchor),
            badge.widthAnchor.constraint(equalToConstant: 30),
            badge.heightAnchor.constraint(equalToConstant: 30),
            text.leadingAnchor.constraint(equalTo: badge.trailingAnchor, constant: 10),
            text.trailingAnchor.constraint(equalTo: contentView.trailingAnchor, constant: -4),
            text.topAnchor.constraint(equalTo: contentView.topAnchor, constant: 10),
            text.bottomAnchor.constraint(equalTo: contentView.bottomAnchor, constant: -10),
            contentView.heightAnchor.constraint(greaterThanOrEqualToConstant: 48),
        ])
        isAccessibilityElement = true
        accessibilityTraits = .button
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    func show(_ r: SelectorStationSearchController.Result) {
        badge.text = String(r.lineName.prefix(2))
        badge.backgroundColor = r.color
        let shown = r.note.map { "\(r.name) · \($0)" } ?? r.name
        name.text = shown
        detail.text = "\(r.stationCode) · \(r.title)"
        accessibilityIdentifier = SelectorMapID.Search.result(r.code, r.index)
        accessibilityLabel = "\(r.lineName) \(shown) \(r.stationCode) · \(r.title)"
        accessibilityHint = "이 역을 출발역으로 고릅니다."
    }
}

private extension UIFont {
    func withWeight(_ weight: UIFont.Weight) -> UIFont {
        let d = fontDescriptor.addingAttributes([.traits: [UIFontDescriptor.TraitKey.weight: weight]])
        return UIFont(descriptor: d, size: 0)
    }
}

private extension UIViewController {
    /// Top of the presentation chain (search over a full-screen map page).
    var topPresented: UIViewController {
        var vc: UIViewController = self
        while let next = vc.presentedViewController, !next.isBeingDismissed { vc = next }
        return vc
    }
}
