// MA-8.8: the app refuses custom keyboards, which may keep or send what is typed. The refusal covers every field in the app; the
// system's own keyboard, with its languages and emoji, is not an extension and stays.

#if canImport(UIKit)
import UIKit

public final class AppDelegate: NSObject, UIApplicationDelegate {
    public func application(
        _ application: UIApplication,
        shouldAllowExtensionPointIdentifier extensionPointIdentifier: UIApplication.ExtensionPointIdentifier
    ) -> Bool {
        extensionPointIdentifier != .keyboard
    }
}
#endif
