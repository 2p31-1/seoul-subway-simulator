import UIKit

/// The game without a web view. Not the default yet: see
/// docs/metal-parity/ios-scene.md. Launch arguments:
///   -NativeGame 1                       this screen instead of the web page
///   -NativeGame web                     the same with the web code in
///                                       JavaScriptCore, to compare with.
///                                       Build with SEOUL_RUST_FEATURES=web-oracle
///   -NativeGameQuery 'route=K3&dir=1'   part of the web address after "?"
///   -NativeElements 1                   page elements for interface tests
///   -NativeGameSeconds 10               from the first trip on, add memory
///                                       and timings to Documents/native.txt
///                                       that often
final class NativeGameViewController: UIViewController {
    static var requested: Bool {
        let value = UserDefaults.standard.string(forKey: "NativeGame")
        return value == "web" || UserDefaults.standard.bool(forKey: "NativeGame")
    }

    private var game: NativeGameView!
    private var foreground = true
    private var audible = true
    private var measured = false
    private var driving = false

    override func loadView() {
        let arguments = ProcessInfo.processInfo.arguments
        let at = arguments.firstIndex(of: "-NativeGameQuery").map { $0 + 1 }
        game = NativeGameView(query: at.flatMap { arguments.indices.contains($0) ? arguments[$0] : nil } ?? "")
        game.onState = { [weak self] in self?.changed($0) }
        game.onLink = { [weak self] in self?.show($0) }
        view = game
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        game.becomeFirstResponder()
    }

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { driving }
    /// The lever is at one side and is pulled toward the bottom edge. The
    /// top stays free for notifications.
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { driving ? [.left, .right, .bottom] : [] }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .all }

    /// The app is on screen.
    func setForeground(_ on: Bool) { foreground = on; apply() }
    /// No call or alarm has taken the sound away.
    func setAudible(_ on: Bool) { audible = on; apply() }
    private func apply() { game.setActive(foreground && audible) }

    private func show(_ link: String) {
        if let url = URL(string: link), url.scheme == "https" {
            UIApplication.shared.open(url)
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

    private func changed(_ state: NativeGameView.State) {
        // Nobody touches the screen on a long run.
        let driving = state.screen == "trip" && state.stage == "on"
        UIApplication.shared.isIdleTimerDisabled = driving
        if driving != self.driving {
            self.driving = driving
            setNeedsUpdateOfScreenEdgesDeferringSystemGestures()
            setNeedsUpdateOfHomeIndicatorAutoHidden()
        }
        if let error = state.error, presentedViewController == nil {
            let alert = UIAlertController(title: "화면을 열지 못했습니다", message: error, preferredStyle: .alert)
            alert.addAction(UIAlertAction(title: "확인", style: .default))
            present(alert, animated: true)
        }
        let seconds = UserDefaults.standard.double(forKey: "NativeGameSeconds")
        if seconds > 0, !measured, driving {
            measured = true
            Timer.scheduledTimer(withTimeInterval: seconds, repeats: true) { [weak self] _ in
                MainActor.assumeIsolated { self?.measure() }
            }
        }
    }

    /// One line per call in Documents/native.txt: megabytes, then timings.
    private func measure() {
        guard let folder = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first else { return }
        let file = folder.appendingPathComponent("native.txt")
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
        let size = Int(count)
        _ = withUnsafeMutablePointer(to: &info) {
            $0.withMemoryRebound(to: integer_t.self, capacity: size) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        let old = (try? String(contentsOf: file, encoding: .utf8)) ?? ""
        let line = "\(info.phys_footprint >> 20) \(info.ledger_phys_footprint_peak >> 20) \(game.report())\n"
        try? (old + line).write(to: file, atomically: true, encoding: .utf8)
    }
}
