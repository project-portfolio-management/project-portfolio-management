// MA-1.1 and MA-2: the service's base URL and the sign-in settings. These are not secrets and are kept in plain
// SharedPreferences; the tokens are not (KeystoreTokenStore).
package io.github.projectportfoliomanagement.mobile.app

import android.content.Context
import android.content.RestrictionsManager
import androidx.core.content.edit
import io.github.projectportfoliomanagement.mobile.api.Addresses
import io.github.projectportfoliomanagement.mobile.auth.OidcSettings

data class ServerSettings(
    val serviceUrl: String,
    val issuer: String = "",
    val clientId: String = "",
    val redirectUri: String = OidcSettings.DEFAULT_REDIRECT_URI,
) {
    /** The sign-in settings, or null when no issuer is set (a development service with enforcement off). */
    val oidc: OidcSettings? get() =
        if (issuer.isBlank() || clientId.isBlank()) null else OidcSettings(issuer.trim(), clientId.trim(), redirectUri.trim())

    companion object {
        /** The scheme the manifest's intent filter registers; a redirect URI with another scheme never comes back. */
        const val REDIRECT_SCHEME: String = "io.github.projectportfoliomanagement.mobile"
    }
}

/** What is wrong with these settings, as field key ("url", "issuer", "client", "redirect") to the message's resource. */
fun ServerSettings.problems(): List<Pair<String, Int>> = buildList {
    val dev = Addresses.isDevelopment(serviceUrl)
    if (!Addresses.isAllowed(serviceUrl)) add("url" to R.string.server_error_url)
    if (issuer.isBlank()) {
        if (!dev) add("issuer" to R.string.server_error_issuer_required)
    } else {
        if (!Addresses.isAllowed(issuer)) add("issuer" to R.string.server_error_issuer)
        if (clientId.isBlank()) add("client" to R.string.server_error_client_id)
        // The redirect URI matters only with a sign-in, as on iOS: with no issuer it is never used.
        if (!redirectUri.trim().startsWith(ServerSettings.REDIRECT_SCHEME + ":")) add("redirect" to R.string.server_error_redirect)
    }
}

/**
 * MA-8.3: the server settings a device-management service supplies (Android managed configurations). A value supplied
 * wins over what the person saved and cannot be edited; one not supplied (null) stays the person's. Read once, when the
 * app starts: a configuration changed while the app runs is taken up at the next launch.
 */
data class ManagedSettings(
    val serviceUrl: String? = null,
    val issuer: String? = null,
    val clientId: String? = null,
    val redirectUri: String? = null,
) {
    val isEmpty: Boolean get() = serviceUrl == null && issuer == null && clientId == null && redirectUri == null

    /** Whether the field with this key ("url", "issuer", "client", "redirect") is supplied, and so locked. */
    fun locks(key: String): Boolean = when (key) {
        "url" -> serviceUrl != null
        "issuer" -> issuer != null
        "client" -> clientId != null
        "redirect" -> redirectUri != null
        else -> false
    }

    /** [base] with every supplied value put over it. */
    fun fill(base: ServerSettings): ServerSettings = base.copy(
        serviceUrl = serviceUrl ?: base.serviceUrl,
        issuer = issuer ?: base.issuer,
        clientId = clientId ?: base.clientId,
        redirectUri = redirectUri ?: base.redirectUri,
    )

    /**
     * The settings the app starts with: the stored ones with the supplied values over them. Null when there is nothing
     * to use yet (no service address from either), or when the result breaks the app's own rules, such as an address
     * that is not HTTPS: the server screen then shows the supplied values, locked, and says what is wrong. A managed
     * value never makes the app use an address it would refuse from a person.
     */
    fun over(stored: ServerSettings?): ServerSettings? {
        if (isEmpty) return stored
        val filled = fill(stored ?: ServerSettings(""))
        return filled.takeIf { it.serviceUrl.isNotBlank() && it.problems().isEmpty() }
    }

    companion object {
        const val KEY_SERVICE_URL: String = "service_url"
        const val KEY_ISSUER: String = "issuer"
        const val KEY_CLIENT_ID: String = "client_id"
        const val KEY_REDIRECT_URI: String = "redirect_uri"

        /** Reads the four keys through [value]. A missing or blank value is not supplied. */
        fun from(value: (String) -> String?): ManagedSettings {
            fun read(key: String) = value(key)?.trim()?.takeIf { it.isNotEmpty() }
            return ManagedSettings(
                serviceUrl = read(KEY_SERVICE_URL)?.let(Addresses::normalise),
                issuer = read(KEY_ISSUER),
                clientId = read(KEY_CLIENT_ID),
                redirectUri = read(KEY_REDIRECT_URI),
            )
        }

        /** What the device's management service supplies for this app; empty on a device that is not managed. */
        fun of(context: Context): ManagedSettings {
            val restrictions = (context.getSystemService(Context.RESTRICTIONS_SERVICE) as? RestrictionsManager)
                ?.applicationRestrictions
            return from { key -> restrictions?.getString(key) }
        }
    }
}

interface SettingsStore {
    fun load(): ServerSettings?
    fun save(settings: ServerSettings)
}

class InMemorySettingsStore(private var settings: ServerSettings? = null) : SettingsStore {
    override fun load(): ServerSettings? = settings
    override fun save(settings: ServerSettings) { this.settings = settings }
}

class PreferencesSettingsStore(context: Context) : SettingsStore {
    private val prefs = context.getSharedPreferences("server_settings", Context.MODE_PRIVATE)

    override fun load(): ServerSettings? {
        val url = prefs.getString("service_url", null) ?: return null
        return ServerSettings(
            serviceUrl = url,
            issuer = prefs.getString("issuer", "").orEmpty(),
            clientId = prefs.getString("client_id", "").orEmpty(),
            redirectUri = prefs.getString("redirect_uri", null) ?: OidcSettings.DEFAULT_REDIRECT_URI,
        )
    }

    override fun save(settings: ServerSettings) {
        prefs.edit {
            putString("service_url", settings.serviceUrl)
            putString("issuer", settings.issuer)
            putString("client_id", settings.clientId)
            putString("redirect_uri", settings.redirectUri)
        }
    }
}
