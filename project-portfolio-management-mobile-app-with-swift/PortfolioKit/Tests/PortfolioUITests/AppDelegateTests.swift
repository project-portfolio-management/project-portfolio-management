// MA-8.8. UIKit only, so `swift test` on macOS skips it; the PortfolioKit-Package scheme runs it on a simulator.

#if canImport(UIKit)
@testable import PortfolioUI
import Testing
import UIKit

@MainActor @Suite struct AppDelegateTests {
    @Test func customKeyboardsAreRefusedAndNothingElseIs() {
        let delegate: any UIApplicationDelegate = AppDelegate()
        #expect(delegate.application?(.shared, shouldAllowExtensionPointIdentifier: .keyboard) == false)
        let other = UIApplication.ExtensionPointIdentifier(rawValue: "com.example.other")
        #expect(delegate.application?(.shared, shouldAllowExtensionPointIdentifier: other) == true)
    }
}
#endif
