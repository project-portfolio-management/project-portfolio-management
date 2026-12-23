// MA-2: HTTPS is required for the service and the issuer, except for a development address (a loopback address or the
// Android emulator's host); only a development address offers "Continue without signing in".
package io.github.projectportfoliomanagement.mobile.api

import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull

public object Addresses {
    /** The emulator's alias for the host machine's loopback interface. */
    public const val EMULATOR_HOST: String = "10.0.2.2"

    /** OkHttp would also read `https:host` and `https:///host`; an address is written in full here. */
    private val written = Regex("""^https?://[^/\\]""", RegexOption.IGNORE_CASE)

    /**
     * [url] as OkHttp, which sends the requests, reads it; null when it cannot. Another parser accepts addresses that OkHttp
     * then throws on, such as one with the port 99999 (AU-147).
     */
    private fun parse(url: String): HttpUrl? = url.trim().takeIf(written::containsMatchIn)?.toHttpUrlOrNull()

    /** The host of [url], in lower case and without an IPv6 address's brackets; null when the app cannot use [url]. */
    public fun host(url: String): String? = parse(url)?.host

    /** True for `localhost`, `127.0.0.0/8`, `::1` and `10.0.2.2`. */
    public fun isDevelopment(url: String): Boolean {
        val host = host(url) ?: return false
        return host == "localhost" || host == "::1" || host == EMULATOR_HOST ||
            Regex("""127(\.\d{1,3}){3}""").matches(host)
    }

    /** True when [url] is an absolute https URL, or http to a development address. */
    public fun isAllowed(url: String): Boolean {
        val parsed = parse(url) ?: return false
        return parsed.isHttps || isDevelopment(url)
    }

    /** [url] trimmed, without a trailing slash. */
    public fun normalise(url: String): String = url.trim().trimEnd('/')
}
