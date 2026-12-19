import UIKit

/// Maps scene lifecycle onto the engine: inactive scenes stop the clock,
/// audio and held inputs; backgrounding also saves the session.
final class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?
    private var native: NativeGameViewController? { window?.rootViewController as? NativeGameViewController }
    private var game: GameViewController? { window?.rootViewController as? GameViewController }

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }
        let window = UIWindow(windowScene: windowScene)
        window.backgroundColor = .black
        self.window = window
        if NativeGameViewController.requested {
            AudioSession.shared.configure()
            AudioSession.shared.onAvailabilityChange = { [weak self] in self?.native?.setAudible($0) }
            window.rootViewController = NativeGameViewController()
            window.makeKeyAndVisible()
            return
        }
        if SceneWebViewController.requested {
            AudioSession.shared.configure()
            window.rootViewController = SceneWebViewController()
            window.makeKeyAndVisible()
            return
        }
        window.rootViewController = GameViewController()
        window.makeKeyAndVisible()
        AudioSession.shared.configure()
        AudioSession.shared.onAvailabilityChange = { [weak self] available in
            guard let self, let scene = self.window?.windowScene else { return }
            self.game?.setSceneActive(available && scene.activationState == .foregroundActive)
        }
    }

    func sceneDidBecomeActive(_ scene: UIScene) {
        AudioSession.shared.activate()
        game?.setSceneState("active")
        game?.setSceneActive(!AudioSession.shared.interrupted)
    }

    func sceneWillResignActive(_ scene: UIScene) {
        game?.setSceneState("inactive")
        game?.setSceneActive(false)
    }

    func sceneWillEnterForeground(_ scene: UIScene) {
        native?.setForeground(true)
        game?.setSceneState("inactive")
    }

    func sceneDidEnterBackground(_ scene: UIScene) {
        native?.setForeground(false)
        game?.sceneDidEnterBackground()
        AudioSession.shared.deactivate()
    }

    func windowScene(_ windowScene: UIWindowScene, didUpdate previousCoordinateSpace: UICoordinateSpace,
                     interfaceOrientation previousInterfaceOrientation: UIInterfaceOrientation,
                     traitCollection previousTraitCollection: UITraitCollection) {
        // Stage Manager / Split View resizes arrive through layout; the
        // screen may also change (external display), so refresh refresh-rate.
        SeoulSettingsStore.shared.updateScreen(windowScene.screen)
        if windowScene.effectiveGeometry.interfaceOrientation != previousInterfaceOrientation {
            game?.interfaceOrientationDidChange()
        }
    }
}
