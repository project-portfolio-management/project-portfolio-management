// The signed-in session: the tokens in the protected store, refreshed near expiry, forgotten on sign-out (MA-2).
package io.github.projectportfoliomanagement.mobile.auth

import io.github.projectportfoliomanagement.mobile.api.AccessTokenSource

/** Where the tokens are kept. On Android, values encrypted with an Android Keystore key (`:app` KeystoreTokenStore). */
public interface TokenStore {
    public fun load(): Tokens?
    public fun save(tokens: Tokens)
    public fun clear()
}

/** A store that keeps nothing on disk; for tests and for a service with enforcement off. */
public class InMemoryTokenStore(private var tokens: Tokens? = null) : TokenStore {
    override fun load(): Tokens? = tokens
    override fun save(tokens: Tokens) { this.tokens = tokens }
    override fun clear() { tokens = null }
}

/**
 * Gives the access token for each request. A token within [refreshMarginSeconds] of expiry is refreshed first; when the
 * refresh fails, or there is no refresh token, the tokens are forgotten and [onSignedOut] runs.
 */
public class Session(
    private val store: TokenStore,
    private val client: () -> OidcClient?,
    private val now: () -> Long = { System.currentTimeMillis() / 1000 },
    private val refreshMarginSeconds: Long = 60,
    private val onSignedOut: () -> Unit = {},
) : AccessTokenSource {
    private val stateLock = Any()
    private val refreshLock = Any()
    private var generation: Long = 0

    override fun accessToken(): String? {
        val (tokens, gen) = synchronized(stateLock) {
            val loaded = store.load() ?: return null
            val expiresAt = loaded.expiresAt ?: return loaded.accessToken
            if (expiresAt - now() > refreshMarginSeconds) return loaded.accessToken
            loaded to generation
        }
        // Serialize refreshes separately from stateLock so signOut()/saveSettings() on the main
        // thread never block on network I/O (preventing ANRs).
        return synchronized(refreshLock) {
            val current = synchronized(stateLock) {
                if (generation != gen) return@synchronized null
                val loaded = store.load() ?: return@synchronized null
                val expiresAt = loaded.expiresAt
                if (expiresAt == null || expiresAt - now() > refreshMarginSeconds) {
                    return@synchronized loaded to true
                }
                loaded to false
            } ?: return@synchronized null
            if (current.second) return@synchronized current.first.accessToken

            val refreshed = client()?.refresh(current.first)
            if (refreshed is AuthResult.Ok) {
                synchronized(stateLock) {
                    if (generation != gen) return@synchronized null
                    store.save(refreshed.value)
                    refreshed.value.accessToken
                }
            } else {
                val transient = refreshed is AuthResult.Failed &&
                    refreshed.failure is AuthFailure.Unreachable &&
                    (refreshed.failure.status == null || refreshed.failure.status >= 500)
                if (!transient) {
                    val shouldNotify = synchronized(stateLock) {
                        if (generation != gen) return@synchronized false
                        generation++
                        store.clear()
                        true
                    }
                    if (shouldNotify) onSignedOut()
                }
                null
            }
        }
    }

    public val isSignedIn: Boolean get() = synchronized(stateLock) { store.load() != null }

    public fun signedIn(tokens: Tokens) {
        synchronized(stateLock) {
            generation++
            store.save(tokens)
        }
    }

    /** Forgets the tokens; returns the ones forgotten (for the end-session call). */
    public fun signOut(): Tokens? {
        val tokens = synchronized(stateLock) {
            generation++
            val prev = store.load()
            store.clear()
            prev
        }
        onSignedOut()
        return tokens
    }
}
