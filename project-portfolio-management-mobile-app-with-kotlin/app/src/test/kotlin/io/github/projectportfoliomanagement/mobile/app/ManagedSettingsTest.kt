// MA-8.3, MD-2: a server setting a device-management service supplies wins and cannot be edited; one it does not
// supply stays the person's. The values are read once, at launch. Nothing here talks to a management service.
package io.github.projectportfoliomanagement.mobile.app

import android.content.Context
import android.content.RestrictionsManager
import android.os.Bundle
import androidx.test.core.app.ApplicationProvider
import io.github.projectportfoliomanagement.mobile.app.ui.ServerViewModel
import io.github.projectportfoliomanagement.mobile.auth.InMemoryTokenStore
import io.github.projectportfoliomanagement.mobile.auth.Tokens
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

@RunWith(RobolectricTestRunner::class)
class ManagedSettingsTest {
    private val stored = ServerSettings("https://ppm.example.org", "https://id.example.org", "ppm-mobile")

    private fun graph(managed: ManagedSettings, saved: ServerSettings? = stored, tokens: Tokens? = Tokens("tok")) =
        Triple(InMemorySettingsStore(saved), InMemoryTokenStore(tokens), managed).let { (settings, tokenStore, m) ->
            Triple(AppGraph(settings, tokenStore, RouteTransport(), { }, managed = m), settings, tokenStore)
        }

    @Test fun aSuppliedValueWinsAndAnAbsentOneStaysThePersons() {
        val managed = ManagedSettings.from(
            mapOf("service_url" to " https://managed.example.org/ ", "issuer" to "   ", "client_id" to null)::get,
        )
        assertEquals(ManagedSettings(serviceUrl = "https://managed.example.org"), managed)
        assertEquals(stored.copy(serviceUrl = "https://managed.example.org"), managed.over(stored))
        assertTrue(managed.locks("url"))
        assertFalse(managed.locks("issuer") || managed.locks("client") || managed.locks("redirect"))
        // Nothing supplied: nothing changes, and nothing is locked.
        assertEquals(stored, ManagedSettings().over(stored))
        assertNull(ManagedSettings().over(null))
    }

    @Test fun aFullConfigurationNeedsNoServerScreen() {
        val managed = ManagedSettings("https://managed.example.org", "https://login.example.org", "managed-client")
        val (graph, settings, _) = graph(managed, saved = null, tokens = null)
        val expected = ServerSettings("https://managed.example.org", "https://login.example.org", "managed-client")
        assertEquals(expected, graph.settings)
        assertEquals("kept, so the next launch starts from it", expected, settings.load())
    }

    @Test fun aChangeOfServiceAtLaunchForgetsTheOldServicesTokens() {
        val (graph, _, tokens) = graph(ManagedSettings(serviceUrl = "https://managed.example.org"))
        assertEquals("https://managed.example.org", graph.settings?.serviceUrl)
        assertEquals("https://id.example.org", graph.settings?.issuer)
        assertFalse(graph.signedIn)
        assertNull("the tokens were the old service's", tokens.load())
    }

    @Test fun theSameValuesAtLaunchKeepTheSession() {
        val (graph, _, tokens) = graph(ManagedSettings(serviceUrl = stored.serviceUrl, clientId = stored.clientId))
        assertEquals(stored, graph.settings)
        assertTrue(graph.signedIn)
        assertEquals(Tokens("tok"), tokens.load())
    }

    @Test fun aSuppliedAddressTheAppWouldRefuseIsNotUsed() {
        val (graph, _, tokens) = graph(ManagedSettings(serviceUrl = "http://ppm.example.org"))
        assertNull("the server screen is shown instead", graph.settings)
        assertNull(tokens.load())
        val vm = ServerViewModel(graph)
        assertEquals("http://ppm.example.org", vm.serviceUrl)
        // Said on arrival, not only after Save: the person cannot change it.
        assertEquals(listOf("url" to R.string.server_error_url), vm.problems)
        assertFalse(vm.save())
        // What the person had saved is gone with the session, so the other fields are empty and say so too.
        assertEquals("url" to R.string.server_error_url, vm.problems.first())
    }

    @Test fun aNewRedirectUriAloneKeepsTheSessionAndMattersOnlyWithASignIn() {
        val (graph, _, tokens) = graph(ManagedSettings(redirectUri = "io.github.projectportfoliomanagement.mobile:/other"))
        assertEquals("io.github.projectportfoliomanagement.mobile:/other", graph.settings?.redirectUri)
        assertTrue("the tokens belong to the service, the issuer and the client", graph.signedIn)
        assertEquals(Tokens("tok"), tokens.load())
        // A development address with no sign-in never uses the redirect URI, so a strange one is not a reason to refuse.
        val dev = ServerSettings("http://127.0.0.1:5150")
        val (devGraph, _, _) = graph(ManagedSettings(redirectUri = "https://x.example.org"), saved = dev, tokens = null)
        assertEquals("https://x.example.org", devGraph.settings?.redirectUri)
    }

    @Test fun aLockedFieldCannotBeEditedAndIsSavedAsSupplied() {
        val (graph, _, _) = graph(ManagedSettings(serviceUrl = stored.serviceUrl, issuer = stored.issuer))
        val vm = ServerViewModel(graph)
        vm.serviceUrl = "https://elsewhere.example.org"
        assertEquals("an edit of a locked field is dropped", stored.serviceUrl, vm.serviceUrl)
        // The issuer field is a plain state; whatever reaches it, the supplied value is what is saved.
        vm.issuer = "https://evil.example.org"
        vm.clientId = "another-client"
        assertTrue(vm.save())
        assertEquals(stored.copy(clientId = "another-client"), graph.settings)
    }

    @Test fun theValuesComeFromTheDevicesManagedConfiguration() {
        val context = ApplicationProvider.getApplicationContext<Context>()
        assertTrue("an unmanaged device supplies nothing", ManagedSettings.of(context).isEmpty)
        val manager = context.getSystemService(Context.RESTRICTIONS_SERVICE) as RestrictionsManager
        shadowOf(manager).setApplicationRestrictions(
            Bundle().apply {
                putString(ManagedSettings.KEY_SERVICE_URL, "https://managed.example.org")
                putString(ManagedSettings.KEY_CLIENT_ID, "managed-client")
            },
        )
        assertEquals(
            ManagedSettings(serviceUrl = "https://managed.example.org", clientId = "managed-client"),
            ManagedSettings.of(context),
        )
    }

    @Test fun theRestrictionsFileDeclaresExactlyTheKeysTheAppReads() {
        val declared = Regex("android:key=\"([a-z_]+)\"")
            .findAll(File("src/main/res/xml/app_restrictions.xml").readText())
            .map { it.groupValues[1] }
            .toList()
        assertEquals(
            listOf(
                ManagedSettings.KEY_SERVICE_URL, ManagedSettings.KEY_ISSUER,
                ManagedSettings.KEY_CLIENT_ID, ManagedSettings.KEY_REDIRECT_URI,
            ),
            declared,
        )
        assertTrue(File("src/main/AndroidManifest.xml").readText().contains("android.content.APP_RESTRICTIONS"))
    }
}
