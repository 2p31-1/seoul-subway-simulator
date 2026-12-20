import OSLog
import UIKit

/// The game, without a web view and without JavaScript. Launch arguments for
/// development:
///   -SceneWeb 1                         the earlier screen, a web page over
///                                       Metal (SceneWebViewController).
///                                       Debug builds only, like the next
///   -NativeGame web                     this screen with the web code in
///                                       JavaScriptCore, to compare with.
///                                       Build with SEOUL_RUST_FEATURES=web-oracle
///   -NativeGameQuery 'route=K3&dir=1'   part of the web address after "?"
///   -NativeElements 1                   page elements for interface tests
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
        game.onLink = { [weak self] in self?.show($0) }
        game.onFault = { [weak self] in self?.explain($0) }
        view = game
    }

    /// Testers can send the reason: nothing else of it leaves the phone.
    private func explain(_ fault: String) {
        let info = Bundle.main.infoDictionary
        let build = info?["CFBundleVersion"] as? String ?? "?"
        let device = UIDevice.current
        let heat = ["보통", "조금 높음", "높음", "매우 높음"]
        let level = ProcessInfo.processInfo.thermalState.rawValue
        var name = utsname()
        uname(&name)
        let model = withUnsafeBytes(of: &name.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        let text = "빌드 \(build) · \(model) · \(device.systemName) \(device.systemVersion) · 발열 \(heat.indices.contains(level) ? heat[level] : "?")\n\(fault)"
        Logger(subsystem: Bundle.main.bundleIdentifier ?? "", category: "scene").error("\(text, privacy: .public)")
        guard presentedViewController == nil else { return }
        let alert = UIAlertController(title: "3D 장면을 불러오지 못했습니다",
                                      message: "아래 내용을 복사해 보내 주시면 원인을 찾는 데 도움이 됩니다.\n\n" + text.prefix(900),
                                      preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "오류 내용 복사", style: .default) { _ in UIPasteboard.general.string = text })
        alert.addAction(UIAlertAction(title: "닫기", style: .cancel))
        present(alert, animated: true)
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
    func setForeground(_ on: Bool) { game.setActive(on) }
    /// No call or alarm has taken the sound away.
    func setAudible(_ on: Bool) { game.setAudible(on) }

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
                MainActor.assumeIsolated { self.map { Measurements.add($0.game.report(), to: "native.txt") } }
            }
        }
    }
}
