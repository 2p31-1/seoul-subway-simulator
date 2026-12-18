#if DEBUG
import QuartzCore
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// Full-screen web scene for development, in place of the game:
///   -SceneWeb 1 [-SceneWebPose '{"route":"K3","station":"옥수"}'] [-SceneWebSeconds 20]
/// The pose has the fields of scripts/parity/poses.json. With a number of
/// seconds the counters are printed after that time and the app exits.
final class SceneWebViewController: UIViewController {
    static var requested: Bool { UserDefaults.standard.bool(forKey: "SceneWeb") }

    private final class LayerView: UIView {
        override class var layerClass: AnyClass { CAMetalLayer.self }
    }

    private let canvas = LayerView()
    private let label = UILabel()
    private var feed: SceneFeed?
    private var scene: OpaquePointer?
    private var link: CADisplayLink?
    private var started: CFTimeInterval = 0
    private var readyAt: CFTimeInterval?
    private var pose = ""

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        canvas.frame = view.bounds
        canvas.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(canvas)
        label.textColor = .white
        label.font = .preferredFont(forTextStyle: .body)
        label.numberOfLines = 0
        label.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(label)
        NSLayoutConstraint.activate([
            label.centerXAnchor.constraint(equalTo: view.centerXAnchor),
            label.centerYAnchor.constraint(equalTo: view.centerYAnchor),
            label.widthAnchor.constraint(lessThanOrEqualTo: view.widthAnchor, multiplier: 0.8),
        ])
    }

    override var prefersStatusBarHidden: Bool { true }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        guard scene == nil, let layer = canvas.layer as? CAMetalLayer, let resources = Bundle.main.resourceURL else { return }
        canvas.contentScaleFactor = view.window?.screen.scale ?? 2
        let size = pixels
        // UserDefaults would read an argument in braces as a property list.
        let arguments = ProcessInfo.processInfo.arguments
        let given = arguments.firstIndex(of: "-SceneWebPose").flatMap { arguments.indices.contains($0 + 1) ? arguments[$0 + 1] : nil }
            ?? #"{"route":"K3","station":"옥수"}"#
        guard var pose = (try? JSONSerialization.jsonObject(with: Data(given.utf8))) as? [String: Any] else {
            label.text = "포즈 JSON을 읽지 못했습니다."
            return
        }
        // The scene sets its aspect ratio from this.
        if pose["size"] == nil { pose["size"] = [size.width, size.height] }
        let text = String(decoding: (try? JSONSerialization.data(withJSONObject: pose)) ?? Data(), as: UTF8.self)
        self.pose = text
        feed = SceneFeed(resources: resources, under: view)
        scene = seoul_metal_web_create(Unmanaged.passUnretained(layer).toOpaque(), size.width, size.height, resources.path, text)
        started = CACurrentMediaTime()
        link = CADisplayLink(target: self, selector: #selector(tick(_:)))
        link?.add(to: .main, forMode: .common)
    }

    private var pixels: (width: UInt32, height: UInt32) {
        let scale = canvas.contentScaleFactor
        return (UInt32(max(1, canvas.bounds.width * scale)), UInt32(max(1, canvas.bounds.height * scale)))
    }

    @objc private func tick(_ link: CADisplayLink) {
        let size = pixels
        let result = seoul_metal_web_frame(scene, size.width, size.height, link.targetTimestamp)
        let status = status()
        if readyAt == nil || result == SEOUL_METAL_FRAME_ERROR {
            label.text = (try? JSONSerialization.jsonObject(with: Data(status.utf8)) as? [String: Any])?["status"] as? String
        }
        let now = CACurrentMediaTime()
        if readyAt == nil, result == SEOUL_METAL_FRAME_PRESENTED {
            readyAt = now
            label.isHidden = true
            print(String(format: "SCENE first picture %.2f s", now - started), pose)
        }
        let limit = UserDefaults.standard.double(forKey: "SceneWebSeconds")
        if limit > 0, let readyAt, now - readyAt >= limit {
            print(String(format: "SCENE %@ over %.1f s, %d x %d", status, now - readyAt, size.width, size.height))
            fflush(stdout)
            exit(0)
        }
    }

    private func status() -> String {
        var buffer = [CChar](repeating: 0, count: 4096)
        let length = seoul_metal_web_status(scene, &buffer, buffer.count)
        return length < buffer.count ? String(cString: buffer) : "{}"
    }
}
#endif
