package io.github.projectportfoliomanagement.mobile.auth

import io.github.projectportfoliomanagement.mobile.api.HttpResponse
import io.github.projectportfoliomanagement.mobile.api.HttpTransport
import io.github.projectportfoliomanagement.mobile.api.SignedOutException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test
import java.io.IOException

class SessionTest {
    private val issuer = "https://id.example.org"
    private val discovery = HttpResponse(
        200,
        """{"issuer":"$issuer","authorization_endpoint":"$issuer/a","token_endpoint":"$issuer/t"}""",
    )

    private fun client(vararg answers: HttpResponse): OidcClient {
        val queue = ArrayDeque(answers.toList())
        return OidcClient(OidcSettings(issuer, "c", OidcSettings.DEFAULT_REDIRECT_URI), HttpTransport { queue.removeFirst() }) { 1000 }
    }

    @Test fun aFreshTokenIsUsedAsIs() {
        val session = Session(InMemoryTokenStore(Tokens("a1", "r1", expiresAt = 2000)), { error("no refresh expected") }, { 1000 })
        assertEquals("a1", session.accessToken())
    }

    @Test fun aTokenNearExpiryIsRefreshedAndStored() {
        val store = InMemoryTokenStore(Tokens("a1", "r1", expiresAt = 1030))
        val oidc = client(discovery, HttpResponse(200, """{"access_token":"a2","expires_in":300}"""))
        val session = Session(store, { oidc }, { 1000 })
        assertEquals("a2", session.accessToken())
        assertEquals(Tokens("a2", "r1", null, 1300), store.load())
    }

    @Test fun aRefusedRefreshSignsOutAndGivesNoToken() {
        var signedOut = false
        val store = InMemoryTokenStore(Tokens("a1", "r1", expiresAt = 1000))
        val oidc = client(discovery, HttpResponse(400, """{"error":"invalid_grant"}"""))
        val session = Session(store, { oidc }, { 1000 }, onSignedOut = { signedOut = true })
        assertThrows(SignedOutException::class.java) { session.accessToken() }
        assertNull(store.load())
        assertEquals(true, signedOut)
        assertFalse(session.isSignedIn)
    }

    // AU-34: a refusal is told apart from a sign-out that was asked for.
    @Test fun onlyARefusedRefreshIsReportedAsRefused() {
        var refused = 0
        val ran = mutableListOf<String>()
        val store = InMemoryTokenStore(Tokens("a1", "r1", expiresAt = 1000))
        val oidc = client(discovery, HttpResponse(400, """{"error":"invalid_grant"}"""))
        val session = Session(store, { oidc }, { 1000 }, onSignedOut = { ran += "signed out" }, onRefused = { refused++; ran += "refused" })
        assertThrows(SignedOutException::class.java) { session.accessToken() }
        assertEquals(1, refused)
        assertEquals("signed out before anything is dropped", listOf("signed out", "refused"), ran)
        session.signedIn(Tokens("a2"))
        session.signOut()
        assertEquals(1, refused)
    }

    /** A refused refresh's two callbacks run as one change, and a sign-out's runs before the lock is let go. */
    @Test fun aRefusedRefreshRunsItsCallbacksTogetherAndASignOutUnderTheLock() {
        val ran = mutableListOf<String>()
        val lock = Any()
        val store = InMemoryTokenStore(Tokens("a1", "r1", expiresAt = 1000))
        val oidc = client(discovery, HttpResponse(400, """{"error":"invalid_grant"}"""))
        val session = Session(
            store, { oidc }, { 1000 },
            onSignedOut = { ran += "signed out, lock held: ${Thread.holdsLock(lock)}" },
            onRefused = { ran += "refused" },
            lock = lock,
            together = { block -> ran += "begin"; block(); ran += "end" },
        )
        assertThrows(SignedOutException::class.java) { session.accessToken() }
        assertEquals(listOf("begin", "signed out, lock held: true", "refused", "end"), ran)
        ran.clear()
        session.signedIn(Tokens("a2"))
        session.signOut()
        assertEquals(listOf("signed out, lock held: true"), ran)
    }

    // AU-26: an outage is not a refusal. No token is given (so no request goes out without one) and nothing is forgotten.
    @Test fun aProviderThatCannotAnswerKeepsTheTokens() {
        val outages = listOf(
            arrayOf(discovery, HttpResponse(503, "")),
            arrayOf(discovery, HttpResponse(429, "")),
            arrayOf(HttpResponse(503, "")),
            arrayOf(HttpResponse(429, "")),
            arrayOf(HttpResponse(404, "not found")),
        )
        for (answers in outages) {
            val tokens = Tokens("a1", "r1", expiresAt = 1000)
            val store = InMemoryTokenStore(tokens)
            val oidc = client(*answers)
            val session = Session(store, { oidc }, { 1000 }, onSignedOut = { error("signed out on an outage") })
            assertThrows(IOException::class.java) { session.accessToken() }
            assertEquals(tokens, store.load())
        }
    }

    // AU-54: with no refresh token there is nothing to ask the provider, so its being unreachable changes nothing.
    @Test fun noRefreshTokenSignsOutWithoutAskingTheProvider() {
        var refused = 0
        val store = InMemoryTokenStore(Tokens("a1", refreshToken = null, expiresAt = 1000))
        val oidc = client() // Any request would find no answer.
        val session = Session(store, { oidc }, { 1000 }, onRefused = { refused++ })
        assertThrows(SignedOutException::class.java) { session.accessToken() }
        assertNull(store.load())
        assertEquals(1, refused)
    }

    // AU-54: what a refusal records is done before a sign-in or sign-out made at the same moment, so that one has the
    // last word. Here the other call arrives while the refusal is still being recorded.
    @Test fun aSignInMadeWhileARefusalIsRecordedComesAfterIt() {
        val ran = java.util.Collections.synchronizedList(mutableListOf<String>())
        val store = InMemoryTokenStore(Tokens("a1", "r1", expiresAt = 1000))
        val oidc = client(discovery, HttpResponse(400, """{"error":"invalid_grant"}"""))
        lateinit var session: Session
        lateinit var other: Thread
        session = Session(
            store, { oidc }, { 1000 },
            onSignedOut = {
                other = Thread { session.signedIn(Tokens("a2")); ran += "signed in" }.apply { start() }
                other.join(500)
            },
            onRefused = { ran += "refused" },
        )
        assertThrows(SignedOutException::class.java) { session.accessToken() }
        other.join(5000)
        assertEquals(listOf("refused", "signed in"), ran.toList())
        assertEquals(Tokens("a2"), store.load())
    }

    // AU-147: tokens the store can no longer read end the session; the call is not sent without one (MA-2).
    @Test fun tokensLostByTheStoreEndTheSession() {
        val ran = mutableListOf<String>()
        val store = InMemoryTokenStore(Tokens("a1"))
        val session = Session(store, { null }, onSignedOut = { ran += "signed out" }, onRefused = { ran += "refused" })
        assertEquals("a1", session.accessToken())
        store.clear()
        assertThrows(SignedOutException::class.java) { session.accessToken() }
        assertEquals(listOf("signed out", "refused"), ran)
        // Nobody is signed in now: there is no token to send, and nothing more to say.
        assertNull(session.accessToken())
        session.signedIn(Tokens("a2"))
        session.signOut()
        assertNull(session.accessToken())
    }

    // A protected store that cannot write is a failed call, not a crash.
    @Test fun aStoreThatCannotSaveFailsTheCall() {
        val store = object : TokenStore {
            override fun load() = Tokens("a1", "r1", expiresAt = 1000)
            override fun save(tokens: Tokens) = throw IllegalStateException("keystore")
            override fun clear() = error("not cleared")
        }
        val oidc = client(discovery, HttpResponse(200, """{"access_token":"a2","expires_in":300}"""))
        assertThrows(IOException::class.java) { Session(store, { oidc }, { 1000 }).accessToken() }
    }

    @Test fun signOutForgetsTheTokens() {
        val store = InMemoryTokenStore(Tokens("a1"))
        val session = Session(store, { null })
        assertEquals(Tokens("a1"), session.signOut())
        assertNull(store.load())
    }
}
