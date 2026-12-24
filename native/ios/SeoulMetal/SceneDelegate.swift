import UIKit

/// Chooses the screen and passes on the scene's life cycle. The web page of
/// Debug builds follows it by itself (`visibilitychange`).
final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var native: NativeGameViewController? { window?.rootViewController as? NativeGameViewController }

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: windowScene)
        window.backgroundColor = .black
        self.window = window
        AudioSession.shared.configure()
        AudioSession.shared.onAvailabilityChange = { [weak self] in self?.native?.setAudible($0) }
        window.rootViewController = screen()
        window.makeKeyAndVisible()
        open(options.urlContexts)
    }

    /// A preset of names from AirDrop, Files or another app.
    func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) { open(contexts) }
    private func open(_ contexts: Set<UIOpenURLContext>) { contexts.first.map { native?.open($0.url) } }

    private func screen() -> UIViewController {
        #if DEBUG
        if UserDefaults.standard.bool(forKey: "SceneWeb") { return SceneWebViewController() }
        #endif
        return NativeGameViewController()
    }

    func sceneDidBecomeActive(_ scene: UIScene) { AudioSession.shared.activate() }

    func sceneWillEnterForeground(_ scene: UIScene) { native?.setForeground(true) }

    func sceneDidEnterBackground(_ scene: UIScene) {
        native?.setForeground(false)
        AudioSession.shared.deactivate()
    }
}
