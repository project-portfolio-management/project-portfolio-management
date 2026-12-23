// The signed-in session: the tokens in the protected store, refreshed near expiry, forgotten on sign-out (MA-2).
package io.github.projectportfoliomanagement.mobile.auth

import io.github.projectportfoliomanagement.mobile.api.AccessTokenSource
import io.github.projectportfoliomanagement.mobile.api.SignedOutException
import java.io.IOException

/** Where the tokens are kept. On Android, values encrypted with an Android Keystore key (`:app` KeystoreTokenStore). */
public interface TokenStore {
    /** The tokens, or null when there are none or they can no longer be read. */
    public fun load(): Tokens?

    /** Stores [tokens]; throws [IOException] when the device cannot. */
    @Throws(IOException::class)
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
 * Gives the access token for each request. A token within [refreshMarginSeconds] of expiry is refreshed first. When the
 * provider refuses the refresh, or there is no refresh token, the tokens are forgotten, [onSignedOut] runs and
 * [SignedOutException] is thrown. When the provider cannot answer for now (no answer, `429`, `5xx`, or no readable
 * discovery document) the tokens are kept and an [IOException] is thrown (MA-2, as the iOS app does).
 */
public class Session(
    private val store: TokenStore,
    private val client: () -> OidcClient?,
    private val now: () -> Long = { System.currentTimeMillis() / 1000 },
    private val refreshMarginSeconds: Long = 60,
    private val onSignedOut: () -> Unit = {},
    /**
     * Runs, after [onSignedOut], when the provider refused the refresh or the store lost the tokens: the session ended
     * without being asked to.
     */
    private val onRefused: () -> Unit = {},
    /**
     * Guards the tokens and the generation. An owner that keeps state of its own in step with the session (the app's
     * graph) passes its lock, so both change under one lock and neither order of taking two can deadlock (AU-87).
     */
    lock: Any = Any(),
    /**
     * Runs the callbacks of one change together. The app's graph passes its own, which makes them one Compose snapshot,
     * so a screen never reads a refused refresh half applied (signed out, but the session not yet marked ended).
     */
    private val together: (() -> Unit) -> Unit = { it() },
) : AccessTokenSource {
    private val stateLock = lock
    private val refreshLock = Any()
    private var generation: Long = 0

    /** Whether there should be tokens, so that ones the store has lost are told apart from nobody being signed in. */
    private var held: Boolean = store.load() != null

    /**
     * Whether tokens were there when they were last read or stored, without reading again: what an owner that shows "signed
     * in" starts from. A second read could answer otherwise, and the two would disagree (AU-147).
     */
    public val holdsTokens: Boolean get() = synchronized(stateLock) { held }

    private fun isFresh(tokens: Tokens): Boolean =
        tokens.expiresAt?.let { it - now() > refreshMarginSeconds } ?: true

    override fun accessToken(): String? {
        val gen = synchronized(stateLock) {
            val loaded = store.load()
            if (loaded == null) {
                if (!held) return null
                // Lost by the store (AU-147). The call is not sent without them (MA-2).
                end()
                throw SignedOutException()
            }
            if (isFresh(loaded)) return loaded.accessToken
            generation
        }
        // Serialize refreshes separately from stateLock so signOut()/saveSettings() on the main
        // thread never block on network I/O (preventing ANRs).
        synchronized(refreshLock) {
            // The client is read with the tokens: a server change signs out first, so these belong together.
            val (current, oidc) = synchronized(stateLock) {
                checkSame(gen)
                (store.load() ?: throw SignedOutException()) to client()
            }
            // Another caller refreshed while this one waited.
            if (isFresh(current)) return current.accessToken

            val refreshed = refresh(oidc, current)
            synchronized(stateLock) {
                checkSame(gen)
                if (refreshed != null) {
                    runCatching { store.save(refreshed) }
                        .onFailure { throw IOException("the new tokens could not be stored", it) }
                    return refreshed.accessToken
                }
                end()
            }
            throw SignedOutException()
        }
    }

    /** Ends a session that nobody asked to end. Called under [stateLock]. */
    private fun end() {
        generation++
        held = false
        store.clear()
        // Recorded before the lock is let go, so a sign-in or sign-out made at the same moment comes after and has the last
        // word. Signed out first: what onRefused drops is rebuilt, and must not be rebuilt as a signed-in screen. Neither
        // callback may block or call back into another thread.
        together {
            onSignedOut()
            onRefused()
        }
    }

    /** A sign-in or sign-out happened meanwhile: this request belongs to the old one, so it is not sent. */
    private fun checkSame(gen: Long) {
        if (generation == gen) return
        if (store.load() == null) throw SignedOutException()
        throw IOException("the session changed")
    }

    /** The new tokens, or null when the provider refuses; throws [IOException] when it cannot answer for now. */
    private fun refresh(oidc: OidcClient?, tokens: Tokens): Tokens? {
        // With no refresh token there is nothing to ask for, whether or not the provider can answer.
        if (oidc == null || tokens.refreshToken == null) return null
        val discovered = oidc.discover()
        if (discovered is AuthResult.Failed && discovered.failure is AuthFailure.Unreachable) {
            throw IOException("the identity provider's discovery document could not be read")
        }
        return when (val answer = oidc.refresh(tokens)) {
            is AuthResult.Ok -> answer.value
            is AuthResult.Failed -> {
                val failure = answer.failure
                if (failure is AuthFailure.Unreachable &&
                    (failure.status == null || failure.status == 429 || failure.status >= 500)
                ) {
                    throw IOException("the identity provider could not be reached")
                }
                null
            }
        }
    }

    public val isSignedIn: Boolean get() = synchronized(stateLock) { store.load() != null }

    /** Stores the tokens of a sign-in; throws [IOException], with nobody signed in, when the device cannot (AU-147). */
    @Throws(IOException::class)
    public fun signedIn(tokens: Tokens) {
        synchronized(stateLock) {
            generation++
            held = false
            try {
                store.save(tokens)
            } catch (e: IOException) {
                store.clear()
                throw e
            }
            held = true
        }
    }

    /** Forgets the tokens; returns the ones forgotten (for the end-session call). */
    public fun signOut(): Tokens? {
        // The callback runs under the lock, as a refused refresh's does: run after it, it could land after a sign-in made
        // meanwhile and mark that session signed out while its tokens are stored.
        return synchronized(stateLock) {
            generation++
            held = false
            val prev = store.load()
            store.clear()
            onSignedOut()
            prev
        }
    }
}
