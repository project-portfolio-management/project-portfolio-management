// What the screens share: the settings, the session, the transport and the browser. The app builds one in PpmApplication;
// a test builds one with a stub transport and in-memory stores.
package io.github.projectportfoliomanagement.mobile.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshots.Snapshot
import io.github.projectportfoliomanagement.mobile.api.Addresses
import io.github.projectportfoliomanagement.mobile.api.ApiClient
import io.github.projectportfoliomanagement.mobile.api.HttpTransport
import io.github.projectportfoliomanagement.mobile.auth.OidcClient
import io.github.projectportfoliomanagement.mobile.auth.PendingAuthorization
import io.github.projectportfoliomanagement.mobile.auth.Session
import io.github.projectportfoliomanagement.mobile.auth.TokenStore
import kotlinx.coroutines.Dispatchers
import kotlin.coroutines.CoroutineContext

class AppGraph(
    private val settingsStore: SettingsStore,
    tokenStore: TokenStore,
    val transport: HttpTransport,
    val browser: Browser,
    /** Where calls run; a test passes Dispatchers.Unconfined to run them in step. */
    val io: CoroutineContext = Dispatchers.IO,
    /** MA-8.3: what a device-management service supplies; empty on a device that is not managed. */
    val managed: ManagedSettings = ManagedSettings(),
) {
    /**
     * One lock for everything that begins or ends a session, shared with [session], so the tokens and what the screens
     * read change together whichever thread asks: a screen on the main thread, or a call on [io] whose refresh was
     * refused (AU-87).
     */
    private val lock = Any()

    /**
     * Runs [block] under [lock] and in one snapshot, so a screen never sees half of a change (signed out but the
     * generation not yet bumped), and a write from a background thread is applied as a whole.
     */
    private fun <T> change(block: () -> T): T = synchronized(lock) { Snapshot.withMutableSnapshot(block) }

    /** What the person saved; the managed values are put over it in the `init` below. */
    var settings: ServerSettings? by mutableStateOf(settingsStore.load())
        private set

    /** Set from [session] in the `init` below, which reads the store, so the two start from one read (AU-147). */
    var signedIn: Boolean by mutableStateOf(false)
        private set

    /** "Continue without signing in" was chosen (development addresses only). Kept in memory only. */
    var withoutSignIn: Boolean by mutableStateOf(false)
        private set

    /** The service answered 401, or a refresh failed: the sign-in screen says the session ended. */
    var sessionEnded: Boolean by mutableStateOf(false)
        private set

    /** The person signed out: the sign-in screen says so, until the next sign-in or another server. */
    var signedOut: Boolean by mutableStateOf(false)
        private set

    /** Monotonic counter bumped on sign-out, 401 expiry or server change so cached screens and ViewModels are dropped (MA-8.8). */
    var sessionGeneration: Long by mutableStateOf(0L)
        private set

    private var lastRedirect: String? by mutableStateOf(null)

    /** The last redirect the activity received; the sign-in screen completes it. Written under the lock, as the rest. */
    var redirect: String?
        get() = lastRedirect
        set(value) = change { lastRedirect = value }

    /** The sign-in under way. Kept in memory only, so a process killed while the browser is open starts again. */
    @Volatile var pending: PendingAuthorization? = null

    private var oidcClient: OidcClient? = null

    // A refused refresh is recorded here, not by the screen that made the call: signing out replaces that screen, which
    // cancels it before it can read the answer.
    val session = Session(
        tokenStore,
        { oidc() },
        onSignedOut = { change { signedIn = false } },
        onRefused = { endSession() },
        lock = lock,
        together = { block -> change(block) },
    )

    init {
        signedIn = session.holdsTokens
        // MA-8.3: the managed values are taken up here, once. Where they change the service, the issuer or the client,
        // the tokens belong to the old one and are forgotten, as for a change the person makes (saveSettings).
        if (!managed.isEmpty) {
            val effective = managed.over(settings)
            if (effective == null) {
                // Nothing usable: the server screen shows the supplied values, locked, and what is wrong with them.
                if (settings != null) {
                    session.signOut()
                    settings = null
                }
            } else if (effective != settings) {
                saveSettings(effective)
            }
        }
    }

    /** The OIDC client for the current settings, or null when no issuer is set. */
    @Synchronized
    fun oidc(): OidcClient? {
        val wanted = settings?.oidc ?: return null
        oidcClient?.takeIf { it.settings == wanted }?.let { return it }
        return OidcClient(wanted, transport).also { oidcClient = it }
    }

    fun api(): ApiClient = ApiClient(settings?.serviceUrl.orEmpty(), transport, session)

    /** MA-2: "Continue without signing in" is offered only for a development address. */
    val mayContinueWithoutSignIn: Boolean get() = settings?.let { Addresses.isDevelopment(it.serviceUrl) } == true

    /** Saves new settings. A change of service, issuer or client forgets the tokens: they belong to the old one. */
    fun saveSettings(new: ServerSettings) = change {
        val old = settings
        if (old == null || old.serviceUrl != new.serviceUrl || old.issuer != new.issuer || old.clientId != new.clientId) {
            pending = null
            lastRedirect = null
            session.signOut()
            withoutSignIn = false
            sessionEnded = false
            signedOut = false
            sessionGeneration++
        }
        settingsStore.save(new)
        settings = new
    }

    fun signedIn(tokens: io.github.projectportfoliomanagement.mobile.auth.Tokens) = change {
        session.signedIn(tokens)
        sessionEnded = false
        signedOut = false
        signedIn = true
    }

    fun continueWithoutSignIn() = change {
        sessionEnded = false
        signedOut = false
        withoutSignIn = true
    }

    /**
     * MA-3 401: forget the tokens and ask the person to sign in again. [since] is [sessionGeneration] as it was when the
     * call was made: a call from a session already ended says nothing about the present one (AU-54).
     */
    fun sessionExpired(since: Long) = change {
        if (since == sessionGeneration) {
            session.signOut()
            endSession()
        }
    }

    /** What the app drops when a session ends unasked; the sign-in screen then says so. */
    private fun endSession() = change {
        pending = null
        lastRedirect = null
        withoutSignIn = false
        sessionEnded = true
        signedOut = false
        sessionGeneration++
    }

    /** Sign out (MA-2): forgets the tokens and returns the provider's end-session URL, when it has one. Does network I/O. */
    fun signOut(): String? {
        val tokens = change {
            pending = null
            lastRedirect = null
            val forgotten = session.signOut()
            withoutSignIn = false
            sessionEnded = false
            signedOut = true
            sessionGeneration++
            forgotten
        }
        // The network call is made with the lock let go.
        return runCatching { oidc()?.endSessionUrl(tokens) }.getOrNull()
    }
}
