import UIKit

/// Chooses the screen and passes on the scene's life cycle. The web page
/// follows it by itself (`visibilitychange`).
final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var native: NativeGameViewController? { window?.rootViewController as? NativeGameViewController }

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: windowScene)
        window.backgroundColor = .black
        self.window = window
        AudioSession.shared.configure()
        if !UserDefaults.standard.bool(forKey: "SceneWeb") {
            AudioSession.shared.onAvailabilityChange = { [weak self] in self?.native?.setAudible($0) }
            window.rootViewController = NativeGameViewController()
        } else {
            window.rootViewController = SceneWebViewController()
        }
        window.makeKeyAndVisible()
    }

    func sceneDidBecomeActive(_ scene: UIScene) { AudioSession.shared.activate() }

    func sceneWillEnterForeground(_ scene: UIScene) { native?.setForeground(true) }

    func sceneDidEnterBackground(_ scene: UIScene) {
        native?.setForeground(false)
        AudioSession.shared.deactivate()
    }
}
