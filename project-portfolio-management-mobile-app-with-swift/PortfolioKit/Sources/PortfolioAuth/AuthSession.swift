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

    /// A current access token, refreshed first when it is near expiry. Throws `.signedOut` when there is none or the
    /// provider rejects the refresh (forgetting the tokens), or `.tokenRequestFailed` on a transient network/5xx error
    /// (leaving the stored tokens intact so the person can retry).
    public func accessToken() async throws(AuthError) -> String {
        guard let set = tokens.load() else { throw .signedOut }
        guard set.isNearExpiry(now: now()) else { return set.accessToken }
        let current = generation
        let next: TokenSet
        do {
            next = try await refreshed(set)
        } catch RefreshFailure.transient {
            throw .tokenRequestFailed
        } catch {
            throw .signedOut
        }
        guard generation == current else { throw .signedOut }
        return next.accessToken
    }

    /// Detaches and cancels outstanding operations before the app replaces this session or its credentials.
    public func invalidatePending() {
        generation = UUID()
        pendingState = nil
        refreshing?.cancel()
        refreshing = nil
    }

    /// Forgets the tokens, at once. Returns the ID token, which `endSessionURL` names the session with.
    public func signOut() -> String? {
        let idToken = tokens.load()?.idToken
        invalidatePending()
        tokens.clear()
        return idToken
    }

    /// The provider's end-session URL to open after `signOut`, when it has one. It may have to ask the provider; nil when the
    /// session was used again meanwhile.
    public func endSessionURL(idToken: String?) async -> URL? {
        let current = generation
        guard let configuration = try? await discover(), current == generation else { return nil }
        return TokenRequests.endSession(configuration: configuration, settings: settings, idToken: idToken)
    }

    private enum RefreshFailure: Error {
        case transient
        case rejected
    }

    /// One refresh at a time: a second caller waits for the first.
    private func refreshed(_ set: TokenSet) async throws -> TokenSet {
        if let refreshing { return try await refreshing.value }
        let current = generation
        let task = Task { () async throws -> TokenSet in
            defer { if generation == current { refreshing = nil } }
            do {
                guard let refreshToken = set.refreshToken else { throw RefreshFailure.rejected }
                let configuration: OIDCConfiguration
                do {
                    configuration = try await discover()
                } catch AuthError.discoveryFailed {
                    throw RefreshFailure.transient
                } catch {
                    throw RefreshFailure.rejected
                }
                guard generation == current else { throw AuthError.signedOut }
                let request = TokenRequests.refresh(
                    refreshToken: refreshToken, configuration: configuration, clientID: settings.clientID)
                let next = TokenSet(try await refreshTokenResponse(request), now: now(), previous: set)
                guard generation == current else { throw AuthError.signedOut }
                do { try tokens.save(next) } catch { throw RefreshFailure.transient }
                return next
            } catch RefreshFailure.transient {
                // Keep Keychain tokens intact on transient transport, 5xx or 429 failures.
                throw RefreshFailure.transient
            } catch is CancellationError {
                throw CancellationError()
            } catch {
                if generation == current { tokens.clear() }
                throw error
            }
        }
        refreshing = task
        return try await task.value
    }

    private func refreshTokenResponse(_ request: HTTPRequest) async throws -> TokenResponse {
        let response: HTTPResponse
        do {
            response = try await transport.send(request)
        } catch {
            throw RefreshFailure.transient
        }
        if response.status >= 500 || response.status == 429 {
            throw RefreshFailure.transient
        }
        guard (200..<300).contains(response.status),
            let decoded = try? JSONDecoder().decode(TokenResponse.self, from: response.body)
        else { throw RefreshFailure.rejected }
        return decoded
    }

    private func tokenResponse(_ request: HTTPRequest) async throws(AuthError) -> TokenResponse {
        guard let response = try? await transport.send(request), (200..<300).contains(response.status),
            let decoded = try? JSONDecoder().decode(TokenResponse.self, from: response.body)
        else { throw .tokenRequestFailed }
        return decoded
    }
}
