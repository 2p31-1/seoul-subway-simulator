import QuartzCore
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// Full-screen view backed by the CAMetalLayer the Rust renderer draws into.
/// It also owns the scene gestures: one finger = engine pointer (tap is a
/// click on the engine HUD, drag turns the view), pinch = wheel, two-finger
/// tap = reset view.
final class MetalView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    var metalLayer: CAMetalLayer { layer as! CAMetalLayer }

    weak var bridge: EngineBridge?
    /// Gesture gain from settings (0.5–2.0).
    var sensitivity: CGFloat = 1
    /// Settings "invert Y": flips the vertical look direction on both paths.
    var invertY = false
    /// Pointer positions go to the engine unchanged (no sensitivity, no
    /// invert-Y) unless the drag turns the camera: the map pans and picks at
    /// the real finger position, menus are tapped where touched, and follow
    /// (Y) aims at the finger. Only a driving look-drag is scaled.
    var rawPointer = true
    /// The route map is open: pinch is map scale, never look sensitivity.
    var mapZoom = false
    /// In free / flight views the drag goes straight to `look` because the
    /// engine there uses relative motion, not a pressed-button drag.
    var relativeLook = false
    /// Two-finger tap action (reset view), only meaningful while driving.
    var onTwoFingerTap: (() -> Void)?

    private var tracked: UITouch?
    private var origin: CGPoint = .zero
    private var last: CGPoint = .zero
    private var pinchScale: CGFloat = 1

    override init(frame: CGRect) {
        super.init(frame: frame)
        isMultipleTouchEnabled = true
        backgroundColor = .black
        metalLayer.pixelFormat = .bgra8Unorm_srgb
        metalLayer.framebufferOnly = true
        metalLayer.isOpaque = true
        metalLayer.presentsWithTransaction = false

        isAccessibilityElement = true
        accessibilityIdentifier = AccessibilityID.metalView
        accessibilityLabel = "서울 지하철 화면"
        // No .updatesFrequently: VoiceOver must not keep re-reading speed;
        // state changes are announced as transitions by the host.
        accessibilityTraits = [.allowsDirectInteraction]

        let pinch = UIPinchGestureRecognizer(target: self, action: #selector(pinched(_:)))
        pinch.cancelsTouchesInView = false
        addGestureRecognizer(pinch)
        let twoTap = UITapGestureRecognizer(target: self, action: #selector(twoFingerTapped))
        twoTap.numberOfTouchesRequired = 2
        twoTap.cancelsTouchesInView = false
        addGestureRecognizer(twoTap)
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if let w = window { metalLayer.contentsScale = w.screen.nativeScale }
        #if DEBUG
        if UserDefaults.standard.bool(forKey: "UITestMode") {
            sceneProbe.removeFromSuperview()
            // Behind the root view, not on top: measured on a real iPad, the
            // probe as the window's last subview blocked every touch despite
            // isUserInteractionEnabled = false. At index 0 the scene and the
            // controls stay above it, and it is still in the window's
            // accessibility children for XCUITest.
            if let w = window { w.insertSubview(sceneProbe, at: 0) }
        }
        #endif
    }

    #if DEBUG
    /// UI test only (`-UITestMode 1`): the part of the scene a touch really
    /// reaches. XCUIElement.pinch with a scale below 1 starts the fingers
    /// near the corners of the element, and on the full-screen Metal view
    /// those corners lie under the dock, the lever and the buttons, so a
    /// pinch-in there never reaches this view. Tests pinch, press and drag
    /// on this element when they need the touch to land on the scene.
    private lazy var sceneProbe = SceneTouchProbe(scene: self)
    #endif

    // MARK: One finger → engine pointer

    /// Drag distance is scaled by the sensitivity around the touch origin, so
    /// a tap still lands exactly where the finger is.
    private func scaled(_ p: CGPoint) -> CGPoint {
        if rawPointer { return p }
        return CGPoint(x: origin.x + (p.x - origin.x) * sensitivity,
                y: origin.y + (p.y - origin.y) * sensitivity * (invertY ? -1 : 1))
    }

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let bridge else { return }
        // Count only fingers on this view: a thumb holding the flight stick or
        // a climb button must not cancel the look drag (move, look
        // and climb at the same time).
        if tracked != nil || (event?.touches(for: self)?.count ?? 1) > 1 {
            cancelPointer()
            return
        }
        guard let t = touches.first else { return }
        tracked = t
        origin = t.location(in: self)
        last = origin
        if !relativeLook { bridge.pointer(UInt32(SEOUL_METAL_POINTER_DOWN), origin) }
    }

    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let bridge, let t = tracked, touches.contains(t) else { return }
        let p = t.location(in: self)
        if relativeLook {
            bridge.look(dx: (p.x - last.x) * sensitivity, dy: (p.y - last.y) * sensitivity * (invertY ? -1 : 1))
        } else {
            bridge.pointer(UInt32(SEOUL_METAL_POINTER_MOVE), scaled(p))
        }
        last = p
    }

    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let bridge, let t = tracked, touches.contains(t) else { return }
        if !relativeLook {
            // Release where the (scaled) drag ended; a tap releases at origin.
            bridge.pointer(UInt32(SEOUL_METAL_POINTER_UP), scaled(t.location(in: self)))
        }
        tracked = nil
    }

    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let t = tracked, touches.contains(t) else { return }
        cancelPointer()
    }

    func cancelPointer() {
        if tracked != nil, !relativeLook { bridge?.pointer(UInt32(SEOUL_METAL_POINTER_CANCEL), last) }
        tracked = nil
    }

    // MARK: Two fingers

    @objc private func pinched(_ g: UIPinchGestureRecognizer) {
        switch g.state {
        case .began:
            cancelPointer()
            pinchScale = 1
        case .changed:
            // log2 so equal pinch ratios give equal steps; 4 lines per doubling.
            // Map zoom follows the fingers exactly; camera zoom (FOV, flight
            // speed) keeps the look sensitivity, also while following (Y).
            let lines = log2(g.scale / pinchScale) * 4 * (mapZoom ? 1 : sensitivity)
            if abs(lines) >= 0.25 {
                bridge?.zoom(lines: lines)
                pinchScale = g.scale
            }
        default:
            break
        }
    }

    @objc private func twoFingerTapped() {
        cancelPointer()
        onTwoFingerTap?()
    }
}

#if DEBUG
/// Invisible, non-interactive window-level element whose accessibility frame
/// is the largest rectangle in which a hit test lands on the Metal view. It
/// is measured with real hit tests each time it is asked, so it follows the
/// overlay layout (driving, flight, map panel) without knowing about it.
/// Touches pass through it (`isUserInteractionEnabled = false`).
final class SceneTouchProbe: UIView {
    private weak var scene: UIView?

    init(scene: UIView) {
        self.scene = scene
        super.init(frame: .zero)
        isUserInteractionEnabled = false
        backgroundColor = .clear
        alpha = 0.01
        autoresizingMask = [.flexibleWidth, .flexibleHeight]
        isAccessibilityElement = true
        accessibilityIdentifier = "seoul.metalView.free"
        accessibilityLabel = "화면 조작 영역"
        accessibilityTraits = [.allowsDirectInteraction]
    }

    required init?(coder: NSCoder) { fatalError("init(coder:) is not used") }

    override func didMoveToSuperview() {
        super.didMoveToSuperview()
        if let s = superview { frame = s.bounds }
    }

    override var accessibilityFrame: CGRect {
        get {
            guard let window, let rect = freeRect(in: window) else { return .zero }
            return UIAccessibility.convertToScreenCoordinates(rect, in: window)
        }
        set {}
    }

    /// Largest axis-aligned block of grid cells whose centres hit-test to the
    /// scene, in window coordinates. The rectangle spans from the first to
    /// the last free cell centre, so it never reaches past a measured point.
    private func freeRect(in window: UIWindow) -> CGRect? {
        guard let scene, !scene.isHidden else { return nil }
        let bounds = scene.convert(scene.bounds, to: window)
        let cols = 48, rows = 32
        let cw = bounds.width / CGFloat(cols), ch = bounds.height / CGFloat(rows)
        guard cw > 0, ch > 0 else { return nil }
        func centre(_ c: Int, _ r: Int) -> CGPoint {
            CGPoint(x: bounds.minX + (CGFloat(c) + 0.5) * cw, y: bounds.minY + (CGFloat(r) + 0.5) * ch)
        }
        // Maximal rectangle by column histograms, row by row.
        var heights = [Int](repeating: 0, count: cols)
        var best: (area: CGFloat, c0: Int, c1: Int, r0: Int, r1: Int)?
        for r in 0..<rows {
            for c in 0..<cols {
                heights[c] = window.hitTest(centre(c, r), with: nil) === scene ? heights[c] + 1 : 0
            }
            var stack: [Int] = []
            for c in 0...cols {
                let h = c == cols ? 0 : heights[c]
                while let top = stack.last, heights[top] >= h {
                    stack.removeLast()
                    let height = heights[top]
                    guard height > 0 else { continue }
                    let left = (stack.last ?? -1) + 1
                    let area = CGFloat(c - left) * cw * CGFloat(height) * ch
                    if area > (best?.area ?? 0) { best = (area, left, c - 1, r - height + 1, r) }
                }
                stack.append(c)
            }
        }
        guard let b = best else { return nil }
        let a = centre(b.c0, b.r0), z = centre(b.c1, b.r1)
        return CGRect(x: a.x, y: a.y, width: z.x - a.x, height: z.y - a.y)
    }
}
#endif
