// One person's sign-in with one provider (spec/mobile-apps.md MA-2): sign in through the system browser, hand out an access
// token (refreshing one near expiry), and sign out. When a refresh fails the tokens are forgotten and the person is signed
// out.

import Foundation
import PortfolioAPI

@MainActor public final class AuthSession {
    public nonisolated static let tokensKey = "tokens"

    public let settings: OIDCSettings
    private let transport: any HTTPTransport
    private let tokens: StoredValue<TokenSet>
    private let now: @Sendable () -> Date
    private var configuration: OIDCConfiguration?
    private var refreshing: Task<TokenSet, any Error>?
    private var generation = UUID()
    private var pendingState: String?

    public nonisolated init(
        settings: OIDCSettings, transport: any HTTPTransport, store: any KeyValueStore,
        now: @escaping @Sendable () -> Date = { Date() }
    ) {
        self.settings = settings
        self.transport = transport
        self.tokens = StoredValue(store: store, key: Self.tokensKey)
        self.now = now
    }

    /// Whether tokens are stored (they may still fail to refresh).
    public var hasTokens: Bool { tokens.load() != nil }

    /// The provider's configuration, fetched once per session.
    public func discover() async throws(AuthError) -> OIDCConfiguration {
        if let configuration { return configuration }
        let found = try await OIDCDiscovery.discover(settings: settings, transport: transport)
        configuration = found
        return found
    }

    /// The first half of a sign-in: discovery, and the authorization request to open in the system browser
    /// (`ASWebAuthenticationSession` on iOS) together with the scheme its redirect comes back on.
    public func beginSignIn() async throws(AuthError) -> (pending: PendingAuthorization, callbackScheme: String) {
        invalidatePending()
        let attempt = generation
        let configuration = try await discover()
        guard generation == attempt else { throw .cancelled }
        guard let scheme = settings.callbackScheme else { throw .invalidRedirectURI }
        let pending = AuthorizationFlow.begin(configuration: configuration, settings: settings)
        pendingState = pending.state
        return (pending, scheme)
    }

    /// The second half: the `state` check, the code exchange (with the verifier), and storing the tokens.
    public func completeSignIn(redirect: URL, pending: PendingAuthorization) async throws(AuthError) {
        guard pending.state == pendingState, let configuration else { throw .cancelled }
        let attempt = generation
        let code = try AuthorizationFlow.code(from: redirect, pending: pending)
        pendingState = nil
        let request = TokenRequests.exchange(
            code: code, pending: pending, configuration: configuration, clientID: settings.clientID)
        let set = TokenSet(try await tokenResponse(request), now: now())
        guard generation == attempt else { throw .cancelled }
        invalidatePending()
        do { try tokens.save(set) } catch { throw .tokenRequestFailed }
    }

    /// A current access token, refreshed first when it is near expiry. Throws `.signedOut` when there is none or the refresh
    /// fails, having forgotten the tokens.
    public func accessToken() async throws(AuthError) -> String {
        guard let set = tokens.load() else { throw .signedOut }
        guard set.isNearExpiry(now: now()) else { return set.accessToken }
        let current = generation
        let next: TokenSet
        do { next = try await refreshed(set) } catch { throw .signedOut }
        guard generation == current else { throw .signedOut }
        return next.accessToken
    }

    /// Detaches outstanding operations before the app replaces this session or its credentials.
    public func invalidatePending() {
        generation = UUID()
        pendingState = nil
        refreshing = nil
    }

    /// Forgets the tokens, and returns the provider's end-session URL to open when it has one.
    public func signOut() async -> URL? {
        let idToken = tokens.load()?.idToken
        invalidatePending()
        tokens.clear()
        let current = generation
        guard let configuration = try? await discover(), current == generation else { return nil }
        return TokenRequests.endSession(configuration: configuration, settings: settings, idToken: idToken)
    }

    /// One refresh at a time: a second caller waits for the first.
    private func refreshed(_ set: TokenSet) async throws -> TokenSet {
        if let refreshing { return try await refreshing.value }
        let current = generation
        let task = Task { () async throws -> TokenSet in
            defer { if generation == current { refreshing = nil } }
            do {
                guard let refreshToken = set.refreshToken else { throw AuthError.signedOut }
                let configuration = try await discover()
                guard generation == current else { throw AuthError.signedOut }
                let request = TokenRequests.refresh(
                    refreshToken: refreshToken, configuration: configuration, clientID: settings.clientID)
                let next = TokenSet(try await tokenResponse(request), now: now(), previous: set)
                guard generation == current else { throw AuthError.signedOut }
                try tokens.save(next)
                return next
            } catch {
                if generation == current { tokens.clear() }
                throw error
            }
        }
        refreshing = task
        return try await task.value
    }

    private func tokenResponse(_ request: HTTPRequest) async throws(AuthError) -> TokenResponse {
        guard let response = try? await transport.send(request), (200..<300).contains(response.status),
            let decoded = try? JSONDecoder().decode(TokenResponse.self, from: response.body)
        else { throw .tokenRequestFailed }
        return decoded
    }
}
