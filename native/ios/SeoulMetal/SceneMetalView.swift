#if DEBUG
import QuartzCore
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// The Metal picture below the page. Packets are applied and drawn on a
/// thread of their own, so building a new stretch of track never delays a
/// touch. The drawable has the size of the web canvas and the system scales
/// it to the view, as the browser does.
final class SceneMetalView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    private let artist: SceneArtist

    init(resources: URL) {
        artist = SceneArtist(resources: resources)
        super.init(frame: .zero)
        isUserInteractionEnabled = false
        backgroundColor = .black
        // Until a picture of the new size is there, a turned screen shows a
        // part of the old one in its right proportions.
        layer.contentsGravity = .resizeAspectFill
        // UIView hands out its layer on the main thread only.
        nonisolated(unsafe) let layer = layer as! CAMetalLayer
        artist.perform { $0.open(layer) }
        artist.start()
    }

    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    #if DEBUG
    private lazy var probe = PictureProbe(of: self)
    override var accessibilityElements: [Any]? {
        get { PictureProbe.wanted ? [probe] : nil }
        set {}
    }
    #endif

    func packet(_ data: Data, _ number: Int, done: @escaping @Sendable (Bool) -> Void) {
        artist.perform { done($0.apply(data, number)) }
    }

    /// The page starts again and counts its packets from zero.
    func restart() { artist.perform { $0.expected = 0 } }

    /// Counters of seoul_metal_web_status.
    func status(_ done: @escaping @Sendable (String) -> Void) { artist.perform { done($0.status()) } }
}

/// Owns the engine's view. Everything but `perform` and `start` runs on its
/// thread, between display ticks.
private final class SceneArtist: NSObject, @unchecked Sendable {
    private let resources: URL
    private let lock = NSLock()
    private var jobs: [@Sendable (SceneArtist) -> Void] = []
    private var loop: CFRunLoop?
    private var scene: OpaquePointer?
    var expected = 0

    init(resources: URL) { self.resources = resources }

    func start() {
        let thread = Thread { [self] in
            let link = CADisplayLink(target: self, selector: #selector(tick))
            link.add(to: .current, forMode: .common)
            lock.withLock { loop = CFRunLoopGetCurrent() }
            work()
            while true { autoreleasepool { _ = RunLoop.current.run(mode: .default, before: .distantFuture) } }
        }
        thread.name = "scene"
        // Shaders are parsed on this thread, with deep recursion. The usual
        // 512 KB overflow in a debug build.
        thread.stackSize = 16 << 20
        thread.qualityOfService = .userInteractive
        thread.start()
    }

    func perform(_ job: @escaping @Sendable (SceneArtist) -> Void) {
        let loop = lock.withLock { jobs.append(job); return self.loop }
        guard let loop else { return }
        CFRunLoopPerformBlock(loop, CFRunLoopMode.commonModes.rawValue) { self.work() }
        CFRunLoopWakeUp(loop)
    }

    private func work() {
        while let job = lock.withLock({ jobs.isEmpty ? nil : jobs.removeFirst() }) { autoreleasepool { job(self) } }
    }

    func open(_ layer: CAMetalLayer) {
        scene = seoul_metal_web_create(Unmanaged.passUnretained(layer).toOpaque(), resources.path)
    }

    /// Packets are differences: all of them, in order.
    func apply(_ data: Data, _ number: Int) -> Bool {
        guard number == expected else { return false }
        expected += 1
        return data.withUnsafeBytes {
            seoul_metal_web_packet(scene, $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
    }

    @objc private func tick() { _ = seoul_metal_web_frame(scene) }

    func status() -> String {
        var buffer = [CChar](repeating: 0, count: 4096)
        let length = seoul_metal_web_status(scene, &buffer, buffer.count)
        return length < buffer.count ? String(cString: buffer) : "{}"
    }
}

#if DEBUG
/// Tells interface tests the size of the picture in a Metal view in pixels.
/// Launch argument: -PictureProbe 1
final class PictureProbe: UIAccessibilityElement {
    static let wanted = UserDefaults.standard.bool(forKey: "PictureProbe")
    private weak var view: UIView?

    init(of view: UIView) {
        self.view = view
        super.init(accessibilityContainer: view)
        accessibilityIdentifier = "seoul.picture"
        accessibilityLabel = "picture"
        accessibilityTraits = .staticText
    }
    override var accessibilityFrameInContainerSpace: CGRect { get { view?.bounds ?? .zero } set {} }
    override var accessibilityValue: String? {
        get {
            guard let size = (view?.layer as? CAMetalLayer)?.drawableSize else { return nil }
            return "\(Int(size.width))x\(Int(size.height))"
        }
        set {}
    }
}
#endif
#endif
