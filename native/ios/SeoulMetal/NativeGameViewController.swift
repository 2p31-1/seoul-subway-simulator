import UIKit

/// The game without a web view. Not the default yet: see
/// docs/metal-parity/ios-scene.md. Launch arguments:
///   -NativeGame 1                       this screen instead of the web page
///   -NativeGameQuery 'route=K3&dir=1'   part of the web address after "?"
///   -NativeElements 1                   page elements for interface tests
///   -NativeGameSeconds 20               print timings that long after the
///                                       first trip began, then exit
final class NativeGameViewController: UIViewController {
    static var requested: Bool { UserDefaults.standard.bool(forKey: "NativeGame") }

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
        if seconds > 0, !measured, state.stage == "on" {
            measured = true
            DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { [game] in
                print("NATIVE \(seconds) s", game?.report() ?? "")
                fflush(stdout)
                exit(0)
            }
        }
    }
}
