// AU-87: the graph's session state is changed from the main thread and from calls on the io dispatcher at once.
package io.github.projectportfoliomanagement.mobile.app

import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import java.util.concurrent.CountDownLatch
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class AppGraphThreadsTest {
    private val service = RouteTransport()

    private fun graph() = AppGraph(
        InMemorySettingsStore(ServerSettings("https://ppm.example.org", "https://id.example.org", "ppm-mobile")),
        InMemoryTokenStore(null),
        service,
        { },
    )

    /** Threads that sign in, expire, sign out and change server at once leave the flag and the tokens agreeing. */
    @Test fun sessionChangesFromManyThreadsLeaveTheFlagAndTheTokensAgreeing() {
        repeat(20) {
            val graph = graph()
            val failures = CopyOnWriteArrayList<Throwable>()
            val go = CountDownLatch(1)
            val threads = (0 until 8).map { n ->
                Thread {
                    try {
                        go.await()
                        repeat(200) { i ->
                            when ((n + i) % 5) {
                                0 -> graph.signedIn(Tokens("tok-$n-$i"))
                                1 -> graph.sessionExpired(graph.sessionGeneration)
                                2 -> graph.session.signOut()
                                3 -> graph.redirect = "r-$n-$i"
                                else -> graph.saveSettings(
                                    ServerSettings("https://ppm$i.example.org", "https://id.example.org", "ppm-mobile"),
                                )
                            }
                        }
                    } catch (e: Throwable) {
                        failures += e
                    }
                }.also { it.start() }
            }
            go.countDown()
            threads.forEach { it.join(TimeUnit.SECONDS.toMillis(30)) }
            assertTrue("no thread is stuck", threads.none { it.isAlive })
            assertEquals(emptyList<Throwable>(), failures.toList())
            assertEquals("the flag says what the store holds", graph.session.isSignedIn, graph.signedIn)
        }
    }

    /** A change is seen whole: never signed out with the old generation still showing. */
    @Test fun anExpiryIsOneChange() {
        val graph = graph()
        graph.signedIn(Tokens("tok"))
        val before = graph.sessionGeneration
        val seen = CopyOnWriteArrayList<String>()
        val stop = CountDownLatch(1)
        val reader = Thread {
            while (stop.count > 0) {
                val snapshot = androidx.compose.runtime.snapshots.Snapshot.takeSnapshot()
                try {
                    snapshot.enter {
                        if (!graph.signedIn && graph.sessionGeneration == before) seen += "signed out, old generation"
                        if (graph.sessionEnded && graph.signedIn) seen += "ended, still signed in"
                    }
                } finally {
                    snapshot.dispose()
                }
            }
        }.also { it.start() }
        Thread.sleep(20)
        graph.sessionExpired(before)
        Thread.sleep(20)
        stop.countDown()
        reader.join(10_000)
        assertEquals(emptyList<String>(), seen.toList())
        assertEquals(before + 1, graph.sessionGeneration)
    }
}
