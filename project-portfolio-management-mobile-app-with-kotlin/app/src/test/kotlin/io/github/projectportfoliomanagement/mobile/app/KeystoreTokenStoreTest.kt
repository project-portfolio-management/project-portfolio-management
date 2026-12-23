// AU-147: a device whose Keystore does not work. Robolectric has no "AndroidKeyStore" provider, which is one such fault; the
// other is a provider that is there and fails with an unchecked exception, as Android's does. The store working is not
// covered here: that needs a device.
package io.github.projectportfoliomanagement.mobile.app

import android.content.Context
import androidx.test.core.app.ApplicationProvider
import io.github.projectportfoliomanagement.mobile.api.ApiError
import io.github.projectportfoliomanagement.mobile.api.ApiResult
import io.github.projectportfoliomanagement.mobile.auth.TokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.security.Key
import java.security.KeyStoreSpi
import java.security.Provider
import java.security.ProviderException
import java.security.Security
import java.security.cert.Certificate
import java.util.Collections
import java.util.Date
import java.util.Enumeration

@RunWith(RobolectricTestRunner::class)
class KeystoreTokenStoreTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()
    private val prefs = context.getSharedPreferences("tokens", Context.MODE_PRIVATE)

    @Before fun aStoredValue() {
        prefs.edit().putString("iv", "AAAAAAAAAAAAAAAA").putString("tokens", "AAAA").commit()
    }

    @After fun removeProvider() = Security.removeProvider(NAME)

    private fun faults(check: (String) -> Unit) {
        check("no Keystore")
        Security.addProvider(FaultyProvider())
        aStoredValue()
        check("a Keystore that fails unchecked")
    }

    @Test fun tokensThatCannotBeReadAreForgotten() = faults { fault ->
        assertNull(fault, KeystoreTokenStore(context).load())
        assertTrue(fault, prefs.all.isEmpty())
    }

    @Test fun tokensThatCannotBeEncryptedAreRefusedAndNotStored() = faults { fault ->
        prefs.edit().clear().commit()
        assertThrows(fault, IOException::class.java) { KeystoreTokenStore(context).save(Tokens("secret")) }
        assertTrue(fault, prefs.all.isEmpty())
    }

    @Test fun theAppStartsSignedOut() = faults { fault ->
        val settings = InMemorySettingsStore(ServerSettings("https://ppm.example.org", "https://id.example.org", "ppm-mobile"))
        assertFalse(fault, AppGraph(settings, KeystoreTokenStore(context), RouteTransport(), { }).signedIn)
    }

    // MA-2: a store that gives the tokens once and then fails must not leave the app signed in with no token to send.
    @Test fun tokensThatFailAfterTheFirstReadEndTheSession() {
        var reads = 0
        val store = object : TokenStore {
            override fun load() = if (reads++ == 0) Tokens("a") else null
            override fun save(tokens: Tokens) = Unit
            override fun clear() = Unit
        }
        val settings = InMemorySettingsStore(ServerSettings("https://ppm.example.org", "https://id.example.org", "ppm-mobile"))
        val service = RouteTransport()
        val graph = AppGraph(settings, store, service, { })
        assertTrue(graph.signedIn)
        assertEquals(ApiResult.Failed(ApiError.Unauthorized), graph.api().listPlans())
        assertEquals("no call goes out without a token", 0, service.requests.size)
        assertFalse(graph.signedIn)
        assertTrue(graph.sessionEnded)
    }

    private companion object {
        const val NAME = "AndroidKeyStore"
    }

    private class FaultyProvider : Provider(NAME, 1.0, "a Keystore that does not work") {
        init {
            put("KeyStore.$NAME", FaultyKeyStore::class.java.name)
        }
    }

    /** Fails as Android's does when its daemon does not answer: with a [ProviderException], which is unchecked. */
    class FaultyKeyStore : KeyStoreSpi() {
        private fun fail(): Nothing = throw ProviderException("Keystore operation failed")
        override fun engineGetKey(alias: String?, password: CharArray?): Key = fail()
        override fun engineGetCertificateChain(alias: String?): Array<Certificate> = fail()
        override fun engineGetCertificate(alias: String?): Certificate = fail()
        override fun engineGetCreationDate(alias: String?): Date = fail()
        override fun engineSetKeyEntry(alias: String?, key: Key?, password: CharArray?, chain: Array<out Certificate>?) = fail()
        override fun engineSetKeyEntry(alias: String?, key: ByteArray?, chain: Array<out Certificate>?) = fail()
        override fun engineSetCertificateEntry(alias: String?, cert: Certificate?) = fail()
        override fun engineDeleteEntry(alias: String?) = fail()
        override fun engineAliases(): Enumeration<String> = Collections.emptyEnumeration()
        override fun engineContainsAlias(alias: String?): Boolean = fail()
        override fun engineSize(): Int = 0
        override fun engineIsKeyEntry(alias: String?): Boolean = fail()
        override fun engineIsCertificateEntry(alias: String?): Boolean = fail()
        override fun engineGetCertificateAlias(cert: Certificate?): String = fail()
        override fun engineStore(stream: OutputStream?, password: CharArray?) = fail()
        override fun engineLoad(stream: InputStream?, password: CharArray?) = Unit
    }
}
