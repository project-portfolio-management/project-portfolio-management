// The first slice's calls (../spec/mobile-apps.md MA-1). Every request sends `Accept: application/json` and
// `Accepts-version: 1.0`, and the bearer token when [tokens] has one.
package io.github.projectportfoliomanagement.mobile.api

import kotlinx.serialization.KSerializer
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import java.io.IOException

/**
 * Gives the access token for the next request, refreshing it first when it is near expiry; null when there is none to
 * send (nobody has signed in, as against a service with enforcement off). When there should be a token and none can be
 * had, it throws, and no request is sent: [SignedOutException] when the sign-in has ended, [IOException] when the
 * provider cannot answer for now.
 */
public fun interface AccessTokenSource {
    public fun accessToken(): String?
}

/** The sign-in has ended: the person must sign in again. */
public class SignedOutException : RuntimeException("signed out")

public class ApiClient(
    baseUrl: String,
    private val transport: HttpTransport,
    private val tokens: AccessTokenSource = AccessTokenSource { null },
) {
    private val base = Addresses.normalise(baseUrl)

    /**
     * `GET /_health/ready`: true when the service says it is ready, `{"ok":true}` (MA-1.1). False when something else
     * answered, with a success or a `404`.
     */
    public fun checkReady(): ApiResult<Boolean> {
        val result = call("GET", "/_health/ready", null, authorised = false) { saysReady(it.body) }
        return if (result is ApiResult.Failed && result.error == ApiError.NotFound) ApiResult.Ok(false) else result
    }

    private fun saysReady(body: String): Boolean {
        val answer = runCatching { WireJson.parseToJsonElement(body) as? JsonObject }.getOrNull()
        val ok = answer?.get("ok") as? JsonPrimitive ?: return false
        return !ok.isString && ok.content == "true"
    }

    /** `GET /api/plans`: the active plans. */
    public fun listPlans(): ApiResult<PlanPage> = plans("/api/plans")

    /** `GET /api/plans/search?q=`. */
    public fun searchPlans(query: String): ApiResult<PlanPage> = plans("/api/plans/search?q=${percentEncode(query)}")

    /** `GET /api/plans/{pid}`. */
    public fun getPlan(pid: String): ApiResult<Plan> =
        call("GET", "/api/plans/${percentEncode(pid)}", null) { WireJson.decodeFromString(Plan.serializer(), it.body) }

    /** `GET /api/plans?parent={pid}`: the plan's direct children. */
    public fun childPlans(pid: String): ApiResult<PlanPage> = plans("/api/plans?parent=${percentEncode(pid)}")

    /** `GET /api/plans/{pid}/tasks`. */
    public fun tasks(pid: String): ApiResult<TaskPage> =
        call("GET", "/api/plans/${percentEncode(pid)}/tasks", null) { WireJson.decodeFromString(TaskPage.serializer(), it.body) }

    /** `PATCH /api/plans/{pid}/tasks/{tid}` with `{"status": …}`; answers the moved task. */
    public fun moveTask(pid: String, taskPid: String, status: String): ApiResult<Task> = call(
        "PATCH",
        "/api/plans/${percentEncode(pid)}/tasks/${percentEncode(taskPid)}",
        WireJson.encodeToString(TaskMove.serializer(), TaskMove(status)),
    ) { WireJson.decodeFromString(Task.serializer(), it.body) }

    /**
     * `POST /api/plans`; answers `{pid, name}`. A `409` is [ApiError.Duplicate], [ApiError.EarlierTry] or [ApiError.StillRunning].
     * [idempotencyKey] stays the same when the same plan is sent again, so that a try whose answer was lost does not make
     * a second plan (AU-146), and is another for another plan.
     */
    public fun createPlan(plan: NewPlan, idempotencyKey: String): ApiResult<PlanRef> = call(
        "POST",
        "/api/plans",
        WireJson.encodeToString(NewPlan.serializer(), plan),
        isCreate = true,
        idempotencyKey = idempotencyKey,
    ) { WireJson.decodeFromString(PlanRef.serializer(), it.body) }

    /** The request [call] sends; public so tests can state it exactly. */
    public fun request(
        method: String,
        path: String,
        body: String?,
        authorised: Boolean = true,
        idempotencyKey: String? = null,
    ): HttpRequest {
        val headers = linkedMapOf("Accept" to "application/json", "Accepts-version" to "1.0")
        if (body != null) headers["Content-Type"] = "application/json"
        if (idempotencyKey != null) headers["Idempotency-Key"] = idempotencyKey
        if (authorised) tokens.accessToken()?.let { headers["Authorization"] = "Bearer $it" }
        return HttpRequest(method, base + path, headers, body)
    }

    /** The first page of a list of plans; a `Link` header with `rel="next"` says that more follow (AU-150). */
    private fun plans(path: String): ApiResult<PlanPage> = call("GET", path, null) {
        PlanPage(WireJson.decodeFromString(planRefs, it.body), more = nextLink.containsMatchIn(it.headers["link"].orEmpty()))
    }

    private fun <T> call(
        method: String,
        path: String,
        body: String?,
        authorised: Boolean = true,
        isCreate: Boolean = false,
        idempotencyKey: String? = null,
        decode: (HttpResponse) -> T,
    ): ApiResult<T> {
        val response = try {
            transport.execute(request(method, path, body, authorised, idempotencyKey))
        } catch (e: IOException) {
            return ApiResult.Failed(ErrorMapping.fromException(e))
        } catch (_: SignedOutException) {
            return ApiResult.Failed(ApiError.Unauthorized)
        }
        if (response.status !in 200..299) {
            return ApiResult.Failed(ErrorMapping.fromResponse(response.status, response.body, isCreate))
        }
        return try {
            ApiResult.Ok(decode(response))
        } catch (e: IllegalArgumentException) {
            // kotlinx.serialization's SerializationException is an IllegalArgumentException.
            ApiResult.Failed(ApiError.Unexpected(response.status, e.message))
        }
    }

    private companion object {
        val nextLink = Regex(""";\s*rel="?next"?""", RegexOption.IGNORE_CASE)
        val planRefs: KSerializer<List<PlanRef>> = ListSerializer(PlanRef.serializer())
    }
}
