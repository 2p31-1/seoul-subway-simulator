import UIKit

/// The complete web game: the page on top, its scene in Metal below.
/// Launch arguments for development:
///   -SceneWeb 0                        the earlier native screens instead
///   -SceneWebQuery 'route=K3&dir=1'    part of the web address after "?"
///   -SceneWebPose '{"route":"K3",...}' one pose of scripts/parity/poses.json
///   -SceneWebSeconds 20                print counters that long after the
///                                      first picture, then exit
///   -SceneWebLog 5                     from the first picture on, add memory
///                                      and counters to Documents/web.txt
///                                      that often
///   -SceneWebScript 'javascript'       run in the page after the first load
final class SceneWebViewController: UIViewController {
    /// The UI tests of the native screens start without the argument.
    static var requested: Bool {
        let defaults = UserDefaults.standard
        return defaults.object(forKey: "SceneWeb") == nil ? !defaults.bool(forKey: "UITestMode") : defaults.bool(forKey: "SceneWeb")
    }

    private var host: SceneWebHost!
    private var canvas: SceneMetalView!

    override func loadView() {
        let resources = Bundle.main.resourceURL ?? Bundle.main.bundleURL
        canvas = SceneMetalView(resources: resources)
        host = SceneWebHost(resources: resources, query: Self.query(), muted: AudioSession.silenced)
        let view = UIView()
        view.backgroundColor = .black
        for layer in [canvas!, host.view] {
            layer.frame = view.bounds
            layer.autoresizingMask = [.flexibleWidth, .flexibleHeight]
            view.addSubview(layer)
        }
        self.view = view
        let started = CACurrentMediaTime()
        var first = true
        host.onPacket = { [weak self] data, number, done in
            self?.canvas.packet(data, number, done: done)
            if first {
                first = false
                self?.measure(since: started, bytes: data.count)
            }
        }
        host.onLost = { [weak self] in self?.canvas.restart() }
        #if DEBUG
        if let script = Self.argument("-SceneWebScript") {
            host.onLoaded = { [weak self] in
                self?.host.onLoaded = nil
                self?.host.view.evaluateJavaScript(script + ";0")
            }
        }
        #endif
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        // Hardware keyboards drive as on the desktop.
        host.view.becomeFirstResponder()
    }

    override var prefersStatusBarHidden: Bool { true }
    override var prefersHomeIndicatorAutoHidden: Bool { true }
    /// The lever is pulled toward the bottom edge.
    override var preferredScreenEdgesDeferringSystemGestures: UIRectEdge { .all }
    override var supportedInterfaceOrientations: UIInterfaceOrientationMask { .all }

    private static func query() -> String {
        // UserDefaults would read an argument in braces as a property list.
        if let pose = argument("-SceneWebPose") {
            var parts = URLComponents()
            parts.queryItems = [URLQueryItem(name: "pose", value: pose)]
            return parts.percentEncodedQuery ?? ""
        }
        return argument("-SceneWebQuery")?.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? ""
    }

    private static func argument(_ name: String) -> String? {
        let all = ProcessInfo.processInfo.arguments
        return all.firstIndex(of: name).flatMap { all.indices.contains($0 + 1) ? all[$0 + 1] : nil }
    }

    private func measure(since started: CFTimeInterval, bytes: Int) {
        let pause = UserDefaults.standard.double(forKey: "SceneWebLog")
        if pause > 0 {
            Timer.scheduledTimer(withTimeInterval: pause, repeats: true) { [canvas] _ in
                MainActor.assumeIsolated { canvas?.status { Measurements.add($0, to: "web.txt") } }
            }
        }
        let seconds = UserDefaults.standard.double(forKey: "SceneWebSeconds")
        guard seconds > 0 else { return }
        print(String(format: "SCENE first packet %.2f s, %.1f MB", CACurrentMediaTime() - started, Double(bytes) / 1e6))
        DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { [canvas] in
            canvas?.status { status in
                print("SCENE \(seconds) s", status)
                fflush(stdout)
                exit(0)
            }
        }
    }
}
