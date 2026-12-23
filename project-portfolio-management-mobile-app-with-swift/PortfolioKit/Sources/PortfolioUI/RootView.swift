// The app's root: the server screen, the sign-in screen or the plans, themed with Lily's light or dark theme as the system
// is (spec/mobile-apps.md MA-4).

import AuthenticationServices
import LilyThemes
import SwiftUI
#if canImport(UIKit)
import UIKit
#endif

public struct RootView: View {
    @State private var app: AppModel
    @State private var isCaptured = false
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.webAuthenticationSession) private var webAuthenticationSession

    public init(environment: AppEnvironment) {
        _app = State(initialValue: AppModel(environment: environment))
    }

    public var body: some View {
        ZStack {
            Group {
                switch app.phase {
                case .server: NavigationStack { ServerScreen(app: app) }
                case .signIn: NavigationStack { SignInScreen(app: app) }
                case .ready: PlansScreen(app: app, signOut: signOut)
                }
            }
            // MA-8.8: blank signed-in record text in the app switcher and during screen recording/mirroring.
            if app.phase == .ready && (scenePhase != .active || isCaptured) {
                Rectangle()
                    .fill(.background)
                    .ignoresSafeArea()
                    .accessibilityHidden(true)
            }
        }
        .lilyTheme(colorScheme == .dark ? .dark : .light)
        #if canImport(UIKit)
        .onAppear { isCaptured = Self.anyScreenCaptured }
        .onReceive(NotificationCenter.default.publisher(for: UIScreen.capturedDidChangeNotification)) { _ in
            isCaptured = Self.anyScreenCaptured
        }
        #endif
    }

    /// The plans go at once and the provider's end-session page opens over the sign-in screen, so the browser session is this
    /// view's, which stays (AU-148).
    private func signOut() {
        Task {
            await app.signOut { url in
                guard let scheme = app.settings?.oidc?.callbackScheme else { return }
                _ = try? await webAuthenticationSession.authenticate(
                    using: url, callbackURLScheme: scheme, preferredBrowserSession: .ephemeral)
            }
        }
    }

    #if canImport(UIKit)
    private static var anyScreenCaptured: Bool {
        UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .contains { $0.screen.isCaptured }
    }
    #endif
}
