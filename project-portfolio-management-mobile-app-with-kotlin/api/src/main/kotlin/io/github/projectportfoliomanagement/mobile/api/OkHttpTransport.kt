package io.github.projectportfoliomanagement.mobile.api

import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import okhttp3.MediaType.Companion.toMediaTypeOrNull
import java.util.concurrent.TimeUnit
import java.io.IOException

/** [HttpTransport] over OkHttp (OkHttp because `HttpURLConnection` cannot send `PATCH`, which the move needs). */
public class OkHttpTransport(
    private val client: OkHttpClient = OkHttpClient.Builder()
        .connectTimeout(15, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS)
        .callTimeout(45, TimeUnit.SECONDS)
        .followRedirects(false)
        .build(),
) : HttpTransport {
    /** MA-8.8: exposed for tests asserting the default HTTP client is built with no cache. */
    public val hasCache: Boolean get() = client.cache != null

    /** MA-2: exposed for tests asserting the default HTTP client never follows redirects. */
    public val followsRedirects: Boolean get() = client.followRedirects

    override fun execute(request: HttpRequest): HttpResponse {
        val contentType = request.headers.entries.firstOrNull { it.key.equals("Content-Type", ignoreCase = true) }?.value
        val body = request.body?.toRequestBody(contentType?.toMediaTypeOrNull())
        // OkHttp throws unchecked on an address or a header it cannot send. No answer came, so it is a failed call like any
        // other, not the end of the app (AU-147). The cause is left out: it may quote the header.
        val built = try {
            val builder = Request.Builder().url(request.url).method(request.method, body)
            request.headers.forEach { (name, value) -> builder.header(name, value) }
            builder.build()
        } catch (_: IllegalArgumentException) {
            throw IOException("the request could not be built")
        }
        client.newCall(built).execute().use { response ->
            val headers = response.headers.names().associate { it.lowercase() to response.headers.values(it).joinToString(", ") }
            return HttpResponse(response.code, response.body.string(), headers)
        }
    }
}
