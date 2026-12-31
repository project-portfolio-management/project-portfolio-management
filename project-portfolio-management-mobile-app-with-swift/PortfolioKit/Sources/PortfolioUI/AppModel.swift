// The app's state across screens: the server settings, whether the person is signed in, and the client every screen calls
// through. A `401` from any screen comes here and signs the person out (spec/mobile-apps.md MA-3).

import Foundation
import Observation
import PortfolioAPI
import PortfolioAuth
import PortfolioStub

/// The server screen's settings (MA-1.1). They hold no secret (MA-2) and are kept in the Keychain beside the tokens.
public struct ServerSettings: Sendable, Hashable, Codable {
    public var serviceURL: URL
    /// The sign-in settings; nil only for a development address used without signing in.
    public var oidc: OIDCSettings?
    /// The person chose **Continue without signing in** (a development address only).
    public var withoutSignIn: Bool

    public init(serviceURL: URL, oidc: OIDCSettings?, withoutSignIn: Bool = false) {
        self.serviceURL = serviceURL
        self.oidc = oidc
        self.withoutSignIn = withoutSignIn
    }
}

/// What the app runs against: the real network and the Keychain for the tokens and the settings; or the
/// stub and memory (the UI tests' `-stub`).
public struct AppEnvironment: Sendable {
    /// Where the UI tests' stub starts.
    public enum StubStart: Sendable {
        case plans, server, signIn
    }

    public let transport: any HTTPTransport
    /// The tokens' store: the Keychain.
    public let store: any KeyValueStore
    /// The server settings' store: the Keychain too, so that no backup holds them (MA-8.4).
    public let preferences: any KeyValueStore
    public let isStub: Bool
    /// MA-8.3: what a device-management service supplies; empty on a device that is not managed.
    public let managed: ManagedSettings

    public init(
        transport: any HTTPTransport, store: any KeyValueStore, preferences: (any KeyValueStore)? = nil,
        isStub: Bool = false, managed: ManagedSettings = ManagedSettings()
    ) {
        self.managed = managed
        self.transport = transport
        self.store = store
        self.preferences = preferences ?? store
        self.isStub = isStub
    }

    public static func live() -> AppEnvironment {
        // MA-8.4: keep both tokens and server settings in the device-only Keychain
        // (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`) so neither is included in device or iCloud backups.
        let keychain = KeychainStore()
        return AppEnvironment(
            transport: URLSessionTransport(), store: keychain, preferences: keychain, managed: .ofDevice())
    }

    /// The stub service at a loopback address, in memory, starting at `start`.
    public static func stub(start: StubStart, refusesMovesLate: Bool = false) -> AppEnvironment {
        let store = InMemoryStore()
        let settings: ServerSettings? =
            switch start {
            case .plans: ServerSettings(serviceURL: stubURL, oidc: nil, withoutSignIn: true)
            case .signIn: ServerSettings(serviceURL: stubURL, oidc: nil, withoutSignIn: false)
            case .server: nil
            }
        if let settings { try? StoredValue<ServerSettings>(store: store, key: AppModel.settingsKey).save(settings) }
        let service = StubService(refusesMovesLate: refusesMovesLate)
        if refusesMovesLate { service.refusesHeldMoveWhenTold() }
        return AppEnvironment(transport: StubTransport(service: service), store: store, isStub: true)
    }

    public static let stubURL = URL(string: "http://127.0.0.1:5150")!
}

@MainActor @Observable
public final class AppModel {
    public nonisolated static let settingsKey = "server-settings"

    public enum Phase: Sendable, Hashable {
        case server, signIn, ready
    }

    public private(set) var phase: Phase
    /// Where to return after looking at settings. Initial setup has no previous screen.
    private var serverOrigin: Phase?
    public var canCancelServer: Bool { serverOrigin != nil }
    public private(set) var settings: ServerSettings?
    /// Why the sign-in screen is showing, when it is not the first sign-in.
    public var signInNotice: String?
    /// Whether a sign-in is running.
    public private(set) var signingIn = false
    /// The last sign-in failure.
    public private(set) var signInError: String?
    /// Counts sign-in failures, so the same one twice is brought into view twice.
    public private(set) var signInRefusals = 0

    /// The moves of one plan's tasks.
    struct PlanMoves {
        /// The tasks whose moves run, whichever screen of the plan began them.
        var running: Set<String> = []
        /// The refused moves, at most one for each task, until each is forgotten.
        var refusals: [PlanViewModel.Refusal] = []
        /// How many moves were refused.
        var refused = 0
    }

    /// Each plan's moves, by the plan's pid. They are kept here and not by the plan's screen, so that a move refused after the
    /// person has left the plan is said when it is next opened (AG-31). In memory only, and gone with the session.
    var moves: [String: PlanMoves] = [:]
    /// How many of each plan's refusals the plan has said. Not observed: drawing the plan again at that moment would stop the
    /// scrolling that brings the refusal into view.
    @ObservationIgnored var saidRefusals: [String: Int] = [:]

    public let environment: AppEnvironment
    @ObservationIgnored private var auth: AuthSession?
    @ObservationIgnored private(set) var sessionID = UUID()
    @ObservationIgnored private let storedSettings: StoredValue<ServerSettings>

    public init(environment: AppEnvironment) {
        self.environment = environment
        storedSettings = StoredValue(store: environment.preferences, key: Self.settingsKey)
        var settings = storedSettings.load()
        var signInAgain = false
        // MA-8.3: the managed values are taken up here, once. Where they change the service or the sign-in settings,
        // the tokens belong to the old ones and are forgotten, as for a change the person makes (`save`).
        if !environment.managed.isEmpty {
            let effective = environment.managed.over(settings)
            if effective != settings {
                // The tokens belong to a service, an issuer and a client; a new redirect URI alone keeps them, as on
                // Android.
                if effective?.serviceURL != settings?.serviceURL || effective?.oidc?.issuer != settings?.oidc?.issuer
                    || effective?.oidc?.clientID != settings?.oidc?.clientID
                {
                    // Signed in again even when the removal fails: the old service's tokens must not go to the new one.
                    try? environment.store.remove(AuthSession.tokensKey)
                    signInAgain = true
                }
                // Not stored is not fatal here: the same values are supplied again at the next launch.
                if let effective { try? storedSettings.save(effective) }
                settings = effective
            }
        }
        self.settings = settings
        phase = .server
        if let settings {
            auth = settings.oidc.map {
                AuthSession(settings: $0, transport: environment.transport, store: environment.store)
            }
            phase = .signIn
            if settings.withoutSignIn && ServerAddress.isDevelopment(settings.serviceURL) {
                phase = .ready
            } else if !signInAgain, (try? environment.store.read(AuthSession.tokensKey)) != nil {
                phase = .ready
            }
        }
    }

    /// The client for the current settings: no token without sign-in, else the session's (refreshed when near expiry).
    public var client: PortfolioClient? {
        guard phase == .ready, !signingIn, let settings else { return nil }
        if settings.withoutSignIn {
            return PortfolioClient(baseURL: settings.serviceURL, transport: environment.transport)
        }
        let current = sessionID
        return PortfolioClient(baseURL: settings.serviceURL, transport: environment.transport) { @MainActor [weak self] in
            guard let self, self.sessionID == current, let auth = self.auth else { throw AuthError.signedOut }
            do {
                return try await auth.accessToken()
            } catch AuthError.tokenRequestFailed {
                throw APIError.unreachable(.offline)
            }
        }
    }

    /// Whether **Continue without signing in** is offered: only for a development (loopback) address (MA-2).
    public var offersWithoutSignIn: Bool {
        settings.map { ServerAddress.isDevelopment($0.serviceURL) } ?? false
    }

    /// Unchanged settings return to the previous screen. Storing new settings forgets the old tokens
    /// and goes to sign-in. A failed write leaves the current settings and session intact (S-5).
    @discardableResult
    public func save(_ new: ServerSettings) -> Bool {
        // The form edits the server and sign-in fields. The choice to continue without signing in
        // belongs to the existing session and is not a field on the form.
        if canCancelServer, let settings, settings.serviceURL == new.serviceURL, settings.oidc == new.oidc {
            cancelServer()
            return true
        }
        var new = new
        new.withoutSignIn = false
        do { try storedSettings.save(new) } catch { return false }
        supersedeSession()
        try? environment.store.remove(AuthSession.tokensKey)
        settings = new
        auth = new.oidc.map { AuthSession(settings: $0, transport: environment.transport, store: environment.store) }
        signInNotice = nil
        signInError = nil
        phase = .signIn
        return true
    }

    public func changeServer() {
        guard phase != .server else { return }
        // Stop a pending browser flow, but leave a running plans session and its moves intact.
        if phase == .signIn { supersedeSession() }
        serverOrigin = phase
        phase = .server
    }

    public func cancelServer() {
        guard let serverOrigin else { return }
        self.serverOrigin = nil
        phase = serverOrigin
    }

    private func supersedeSession() {
        serverOrigin = nil
        sessionID = UUID()
        auth?.invalidatePending()
        signingIn = false
        moves = [:]
        saidRefusals = [:]
    }

    private func refuseSignIn(_ why: String) {
        signInError = why
        signInRefusals += 1
    }

    /// Signs in through the system browser; `authenticate` opens the URL and returns the redirect.
    public func signIn(authenticate: @MainActor (URL, String) async throws -> URL) async {
        guard let auth else {
            refuseSignIn(Copy.signInNoIssuer.text)
            return
        }
        supersedeSession()
        let attempt = sessionID
        signingIn = true
        signInError = nil
        defer { if sessionID == attempt { signingIn = false } }
        do {
            let (pending, scheme) = try await auth.beginSignIn()
            guard sessionID == attempt else { return }
            let redirect: URL
            do { redirect = try await authenticate(pending.url, scheme) } catch { throw AuthError.cancelled }
            guard sessionID == attempt else { return }
            try await auth.completeSignIn(redirect: redirect, pending: pending)
            guard sessionID == attempt else { return }
            signInNotice = nil
            phase = .ready
        } catch {
            guard sessionID == attempt else { return }
            refuseSignIn(ErrorPresentation.of(error as? AuthError ?? .cancelled))
        }
    }

    /// Uses a development service with no token (MA-2); refused for any other address.
    public func continueWithoutSigningIn() {
        guard var settings, offersWithoutSignIn else { return }
        settings.withoutSignIn = true
        // Not stored, not done: the sign-in screen stays and says so (S-5).
        do { try storedSettings.save(settings) } catch {
            refuseSignIn(Copy.serverSaveFailed.text)
            return
        }
        supersedeSession()
        try? environment.store.remove(AuthSession.tokensKey)
        self.settings = settings
        signInNotice = nil
        signInError = nil
        phase = .ready
    }

    /// Forgets the tokens and leaves the signed-in screens, both at once: neither waits for the network (AU-148). Then opens
    /// the provider's end-session page when it has one (`openEndSession`), unless the person has gone on meanwhile. The
    /// screen that asked is gone by then, so the browser session must come from a view that stays (`RootView`).
    public func signOut(openEndSession: @MainActor (URL) async -> Void = { _ in }) async {
        supersedeSession()
        let current = sessionID
        let auth = auth
        let idToken = auth?.signOut()
        leave(notice: Copy.signInSignedOut.text)
        guard let endSession = await auth?.endSessionURL(idToken: idToken), sessionID == current else { return }
        await openEndSession(endSession)
    }

    /// Handles the errors every screen shares. Returns true when the error was a `401`, which signs the person out and
    /// shows the sign-in screen; the screen then shows nothing of its own.
    @discardableResult
    public func handle(_ error: APIError) -> Bool {
        guard error == .unauthorized else { return false }
        supersedeSession()
        let wasWithoutSignIn = settings?.withoutSignIn ?? false
        try? environment.store.remove(AuthSession.tokensKey)
        leave(notice: wasWithoutSignIn ? Copy.signInRequired.text : Copy.signInSessionEnded.text)
        return true
    }

    private func leave(notice: String) {
        if var settings, settings.withoutSignIn {
            settings.withoutSignIn = false
            try? storedSettings.save(settings)
            self.settings = settings
        }
        signInNotice = notice
        signInError = nil
        phase = .signIn
    }
}
