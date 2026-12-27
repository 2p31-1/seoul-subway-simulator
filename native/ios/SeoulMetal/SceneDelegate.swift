import UIKit

/// Opens the game and passes on the scene's life cycle.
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
        window.rootViewController = NativeGameViewController()
        window.makeKeyAndVisible()
        open(options.urlContexts)
    }

    /// A preset of names from AirDrop, Files or another app.
    func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) { open(contexts) }
    private func open(_ contexts: Set<UIOpenURLContext>) { contexts.first.map { native?.open($0.url) } }

    func sceneDidBecomeActive(_ scene: UIScene) { AudioSession.shared.activate() }

    func sceneWillEnterForeground(_ scene: UIScene) { native?.setForeground(true) }

    func sceneDidEnterBackground(_ scene: UIScene) {
        native?.setForeground(false)
        AudioSession.shared.deactivate()
    }
}
