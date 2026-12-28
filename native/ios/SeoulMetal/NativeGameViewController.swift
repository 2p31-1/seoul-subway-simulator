import OSLog
import UIKit
import UniformTypeIdentifiers

/// The game. Launch arguments for development:
///   -NativeGameQuery 'route=K3&dir=1'   the trip to begin with
///   -NativeLinks 'https://…'            open web links there instead, in
///                                       debug builds
///   -NativeElements 1                   screen elements for interface tests
///   -NativeGameSeconds 10               from the first trip on, add memory
///                                       and timings to Documents/native.txt
///                                       that often
final class NativeGameViewController: UIViewController {
    private var game: NativeGameView!
    private var measured = false
    private var driving = false

    override func loadView() {
        let arguments = ProcessInfo.processInfo.arguments
        let at = arguments.firstIndex(of: "-NativeGameQuery").map { $0 + 1 }
        game = NativeGameView(query: at.flatMap { arguments.indices.contains($0) ? arguments[$0] : nil } ?? "")
        game.onState = { [weak self] in self?.changed($0) }
        game.onTurn = { [weak self] in self?.hold($0) }
        game.onLink = { [weak self] in self?.show($0) }
        game.onFile = { [weak self] in self?.file($0) }
        game.onFault = { [weak self] in self?.explain($0, title: "3D 장면을 불러오지 못했습니다") }
        view = game
    }

    /// Testers can send the reason: it leaves the phone only when they paste it.
    private func explain(_ fault: String, title: String) {
        let info = Bundle.main.infoDictionary
        let build = info?["CFBundleVersion"] as? String ?? "?"
        let device = UIDevice.current
        let heat = ["보통", "조금 높음", "높음", "매우 높음"]
        let level = ProcessInfo.processInfo.thermalState.rawValue
        var name = utsname()
        uname(&name)
        let model = withUnsafeBytes(of: &name.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        let text = "빌드 \(build) · \(model) · \(device.systemName) \(device.systemVersion) · 발열 \(heat.indices.contains(level) ? heat[level] : "?")\n\(fault)"
        Logger(subsystem: Bundle.main.bundleIdentifier ?? "", category: "scene").error("\(text, privacy: .private)")
        // Over the licences, but one alert at a time.
        let top = presentedViewController ?? self
        guard !(top is UIAlertController), !top.isBeingDismissed else { return }
        let ended = game.state.error != nil
        let next = ended ? "창을 닫으면 시작 화면을 다시 엽니다. " : ""
        let alert = UIAlertController(title: title,
                                      message: next + "문제 신고를 누르면 아래 내용이 복사되고 GitHub가 열립니다. 붙여 넣어 등록하면 누구나 볼 수 있습니다.\n\n" + text.prefix(900),
                                      preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "문제 신고", style: .default) { [weak self] _ in
            UIPasteboard.general.string = text
            self?.browse(Self.report)
            self?.closed(ended)
        })
        alert.addAction(UIAlertAction(title: "오류 내용 복사", style: .default) { [weak self] _ in
            UIPasteboard.general.string = text
            self?.closed(ended)
        })
        alert.addAction(UIAlertAction(title: ended ? "다시 열기" : "닫기", style: .cancel) { [weak self] _ in self?.closed(ended) })
        top.present(alert, animated: true)
    }

    /// The empty form for a problem. The engine, which fills it in, may have
    /// ended. The address is that of report.json.
    private static let report = "https://github.com/2p31-1/seoul-subway-simulator/issues/new?template=bug.yml"

    /// The engine may have ended while the alert told of something else.
    private func closed(_ ended: Bool) {
        if ended { game.reopen() } else { stopped() }
    }
    private func stopped() {
        guard let error = game.state.error else { return }
        explain(error, title: game.state.screen.isEmpty ? "화면을 열지 못했습니다" : "화면이 멈췄습니다")
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        game.becomeFirstResponder()
    }

    override func didReceiveMemoryWarning() {
        super.didReceiveMemoryWarning()
        game.lowMemory()
    }

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { driving }
    /// The lever is at one side and is pulled toward the bottom edge. The
    /// top stays free for notifications.
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { driving ? [.left, .right, .bottom] : [] }

    // MARK: The way of the screen

    /// auto, landscape or portrait. The engine keeps it with the settings.
    /// This copy is for the launch, before the engine has read them.
    private var way = UserDefaults.standard.string(forKey: "ScreenWay") ?? "auto"
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask {
        switch way {
        case "landscape": .landscape
        case "portrait": traitCollection.userInterfaceIdiom == .pad ? [.portrait, .portraitUpsideDown] : .portrait
        default: .all
        }
    }
    private func hold(_ way: String) {
        guard way != self.way else { return }
        self.way = way
        UserDefaults.standard.set(way, forKey: "ScreenWay")
        setNeedsUpdateOfSupportedInterfaceOrientations()
        lockIfTurned()
        guard way != "auto" else { return }
        // An iPad where apps have windows refuses. There the screen is locked
        // as soon as the player has turned it.
        view.window?.windowScene?.requestGeometryUpdate(.iOS(interfaceOrientations: supportedInterfaceOrientations)) { _ in }
    }
    /// An iPad does not heed `supportedInterfaceOrientations` of an app whose
    /// windows can have any size, but this. The system lets go of the lock
    /// while the app is in a smaller window or away.
    @available(iOS 26.0, *)
    override var prefersInterfaceOrientationLocked: Bool {
        // An iPhone keeps to the orientations above and may still turn from one side to the other.
        guard traitCollection.userInterfaceIdiom == .pad, way != "auto", let now = view.window?.windowScene?.effectiveGeometry.interfaceOrientation, now != .unknown else { return false }
        return supportedInterfaceOrientations.contains(UIInterfaceOrientationMask(rawValue: 1 << UInt(now.rawValue)))
    }
    private func lockIfTurned() {
        if #available(iOS 26.0, *) { setNeedsUpdateOfPrefersInterfaceOrientationLocked() }
    }
    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        lockIfTurned()
    }

    /// The app is on screen.
    func setForeground(_ on: Bool) {
        game.setActive(on)
        if on { lockIfTurned() }
    }
    /// No call or alarm has taken the sound away.
    func setAudible(_ on: Bool) { game.setAudible(on) }

    private func browse(_ link: String) {
        var link = link
        // The report of a problem ends with the state of the sound, of which
        // the session is a part that the engine does not know.
        if link.contains("template=bug.yml"), link.contains("&body="),
           let session = "- \(AudioSession.shared.describe())\n".addingPercentEncoding(withAllowedCharacters: .alphanumerics) {
            link += session
        }
        #if DEBUG
        // Interface tests go to another address than that of the project.
        if let other = UserDefaults.standard.string(forKey: "NativeLinks"), let query = link.firstIndex(of: "?") {
            NSLog("SeoulMetal link: %@", link)
            link = other + link[query...]
        }
        #endif
        guard let url = URL(string: link) else { return unopened() }
        UIApplication.shared.open(url) { [weak self] opened in
            if !opened { self?.unopened() }
        }
    }
    private func unopened() {
        guard presentedViewController == nil else { return }
        let alert = UIAlertController(title: "브라우저를 열지 못했습니다", message: nil, preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "닫기", style: .cancel))
        present(alert, animated: true)
    }

    private func show(_ link: String) {
        if link.hasPrefix("https://") {
            browse(link)
            return
        }
        guard let folder = Bundle.main.resourceURL,
              let content = try? String(contentsOf: folder.appendingPathComponent(link), encoding: .utf8) else { return }
        let page = UIViewController(), text = UITextView()
        text.text = content
        text.isEditable = false
        text.font = .preferredFont(forTextStyle: .footnote)
        text.adjustsFontForContentSizeCategory = true
        text.textContainerInset = UIEdgeInsets(top: 12, left: 12, bottom: 12, right: 12)
        page.view = text
        page.title = "출처와 라이선스"
        page.navigationItem.rightBarButtonItem = UIBarButtonItem(
            systemItem: .done, primaryAction: UIAction { [weak self] _ in self?.dismiss(animated: true) })
        present(UINavigationController(rootViewController: page), animated: true)
    }

    // MARK: Presets of names and marks

    /// Presets of this app, however the file came here.
    private static let preset = UTType("org.seoulsubwaysimulator.railmarks") ?? .json
    /// Not more than the engine reads.
    private static let largest = 24 << 20

    private func file(_ what: String) {
        let next: UIViewController
        if what == "picture" || what == "preset" {
            let picker = UIDocumentPickerViewController(forOpeningContentTypes: [what == "picture" ? .png : Self.preset], asCopy: true)
            picker.delegate = self
            next = picker
        } else {
            let share = UIActivityViewController(activityItems: [URL(fileURLWithPath: what)], applicationActivities: nil)
            share.popoverPresentationController?.sourceView = view
            share.popoverPresentationController?.sourceRect = CGRect(x: view.bounds.midX, y: view.bounds.midY, width: 1, height: 1)
            next = share
        }
        guard presentedViewController == nil else { return }
        present(next, animated: true)
    }
    /// From AirDrop, Files or another app.
    func open(_ url: URL) {
        guard url.isFileURL else { return }
        take(url, asked: false)
    }
    /// The engine reads a copy with a name of ours: the file itself may be
    /// gone or closed to it by then.
    private func take(_ url: URL, asked: Bool) {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        let files = FileManager.default
        let copy = files.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let size = (try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize) ?? 0
        // Without a copy the engine says that it cannot read the file.
        if size <= Self.largest { try? files.copyItem(at: url, to: copy) }
        game.give(copy, asked: asked)
        // The system leaves its own copy of what was sent here.
        if url.deletingLastPathComponent().lastPathComponent == "Inbox" { try? files.removeItem(at: url) }
        Timer.scheduledTimer(withTimeInterval: 60, repeats: false) { _ in try? FileManager.default.removeItem(at: copy) }
    }

    private func changed(_ state: NativeGameView.State) {
        // Nobody touches the screen on a long run.
        let driving = state.screen == "trip" && state.stage == "on"
        UIApplication.shared.isIdleTimerDisabled = driving
        if driving, !self.driving { AudioSession.shared.resume() }
        if driving != self.driving {
            self.driving = driving
            setNeedsUpdateOfScreenEdgesDeferringSystemGestures()
            setNeedsUpdateOfHomeIndicatorAutoHidden()
        }
        stopped()
        let seconds = UserDefaults.standard.double(forKey: "NativeGameSeconds")
        if seconds > 0, !measured, driving {
            measured = true
            Timer.scheduledTimer(withTimeInterval: seconds, repeats: true) { [weak self] _ in
                MainActor.assumeIsolated { self.map { Measurements.add($0.game.report(), to: "native.txt") } }
            }
        }
    }
}

extension NativeGameViewController: UIDocumentPickerDelegate {
    func documentPicker(_: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        if let url = urls.first { take(url, asked: true) }
    }
}
