import UIKit

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        #if DEBUG
        if UserDefaults.standard.bool(forKey: "UITestMode"),
           UserDefaults.standard.bool(forKey: "UITestDisableAnimations") {
            UIView.setAnimationsEnabled(false)
        }
        #endif
        return true
    }

    /// The scene delegate is chosen in code, so Info.plist only needs an
    /// empty UIApplicationSceneManifest with multiple scenes disabled.
    func application(_ application: UIApplication,
                     configurationForConnecting connectingSceneSession: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let config = UISceneConfiguration(name: "SeoulMetal", sessionRole: connectingSceneSession.role)
        config.delegateClass = SceneDelegate.self
        return config
    }
}
