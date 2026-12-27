#if DEBUG
import QuartzCore
import UIKit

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
