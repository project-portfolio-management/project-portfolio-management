// BFF reverse proxy for entity-API calls.
//
// The browser calls this same-origin proxy (sending the httpOnly session
// cookie automatically, no token in JS). The server exchanges the session
// for a short-lived PASETO and forwards the request to the portfolio service
// with `Authorization: Bearer <paseto>`. The browser thus never holds a
// token, and pages keep using the existing client unchanged (its base URL
// points here).

import type { RequestHandler } from "./$types";
import { PROJECT_PORTFOLIO_MANAGEMENT_API_URL } from "#lib/server/config.js";
import { exchangeToken } from "#lib/server/auth.js";
import { oidcConfig } from "#lib/server/config.js";
import { accessTokenFor, providerMetadata } from "#lib/server/oidc-session.js";
import { sessions } from "#lib/server/session-store-instance.js";
import { demoEnabled } from "#lib/server/demo.js";
import { relayResponseHeaders } from "#lib/server/proxy-headers.js";
import {
  allowedProxyPath,
  allowsAnonymousProxy,
  crossSiteRefusal,
  forwardedRequestHeaders,
  readBoundedBody,
} from "#lib/server/proxy-guard.js";

/** A JSON error with the members of the service's own (`detail`, `code`), which the web client reads; the others are older. */
function problem(status: number, error: string, description: string): Response {
  const body = { status, detail: description, code: error, error, description };
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json" },
  });
}

/**
 * The authentication service, the provider or the session store cannot answer for now. Without a token the API would answer 401, which
 * says that the person is signed out, and they are not (PR-10, AU-177).
 */
const signInUnavailable = () =>
  problem(
    503,
    "sign_in_unavailable",
    "your sign-in could not be checked just now; try again",
  );

const proxy: RequestHandler = async ({
  request,
  params,
  url,
  locals,
  fetch,
  getClientAddress,
}) => {
  const refusal = crossSiteRefusal(request.method, request.headers, url.origin);
  if (refusal) return problem(403, "forbidden", refusal);

  if (!allowedProxyPath(params.path)) {
    return problem(404, "not_found", "unknown API path");
  }

  const target = `${PROJECT_PORTFOLIO_MANAGEMENT_API_URL}/${params.path}${url.search}`;

  // Copy request headers, but drop hop-by-hop / origin-specific ones, the
  // browser's cookie and any bearer the browser chose (see proxy-guard.ts).
  const headers = forwardedRequestHeaders(request.headers);
  if (typeof getClientAddress === "function") {
    try {
      const clientAddress = getClientAddress();
      if (clientAddress) headers.set("x-forwarded-for", clientAddress);
    } catch {
      // Adapters or unit tests without a socket address leave the header unset.
    }
  }

  // Negotiate the API version via header, not the URL (URLs are
  // version-free). See `agents/share/api-versioning.md` §6.4.
  headers.set("accepts-version", "1.0");

  // Inject the server-exchanged PASETO when a session is present.
  if (locals.sessionId) {
    try {
      const token = await exchangeToken(fetch, locals.sessionId);
      if (token) headers.set("authorization", `Bearer ${token}`);
    } catch (e) {
      console.error(`no token for a request: ${(e as Error).message}`);
      return signInUnavailable();
    }
  } else if (locals.oidcUnavailable) {
    return signInUnavailable();
  } else if (locals.oidc && demoEnabled()) {
    // A demonstration session: its access token was signed with the published demonstration key at sign-in.
    headers.set("authorization", `Bearer ${locals.oidc.accessToken}`);
  } else if (locals.oidc) {
    // A direct OpenID Connect session: the provider's access token (refreshed when it is
    // about to expire) goes to the API, which verifies it. The BFF never interprets it.
    const cfg = oidcConfig();
    if (cfg) {
      try {
        const token = await accessTokenFor(sessions(), locals.oidc, {
          fetchFn: fetch,
          cfg,
          meta: () => providerMetadata(fetch, cfg.issuer),
        });
        if (token) headers.set("authorization", `Bearer ${token}`);
      } catch (e) {
        console.error(`no access token for a request: ${(e as Error).message}`);
        return signInUnavailable();
      }
    }
  }

  if (
    !headers.has("authorization") &&
    !allowsAnonymousProxy(request.method, params.path, url.searchParams)
  ) {
    return problem(401, "unauthorized", "authentication required");
  }

  const MAX_PROXY_BODY_BYTES = 32 * 1024 * 1024;
  const UPSTREAM_TIMEOUT_MS = 120_000;
  const signal = request.signal
    ? AbortSignal.any([
        request.signal,
        AbortSignal.timeout(UPSTREAM_TIMEOUT_MS),
      ])
    : AbortSignal.timeout(UPSTREAM_TIMEOUT_MS);
  const init: RequestInit = {
    method: request.method,
    headers,
    redirect: "manual",
    signal,
  };
  if (request.method !== "GET" && request.method !== "HEAD") {
    const body = await readBoundedBody(request, MAX_PROXY_BODY_BYTES);
    if (body === null) {
      return problem(
        413,
        "payload_too_large",
        "request body exceeds proxy limit",
      );
    }
    init.body = body;
  }

  let upstream: Response;
  try {
    // Not the event's `fetch`: SvelteKit's adds the app's `Origin` and forwards the browser's cookie to a host it
    // reckons is the app's, which undoes forwardedRequestHeaders, and the service then refuses every write as
    // cross-site (`origin_mismatch`) unless it lists the app in CORS_ORIGINS. Found by tests/real (RE-26).
    upstream = await globalThis.fetch(target, init);
  } catch {
    // The service is down or unreachable: say so, rather than an unhandled 500.
    return problem(
      502,
      "bad_gateway",
      "the portfolio service could not be reached",
    );
  }

  // Relay status + body, and the response headers the client reads (an allow-list).
  return new Response(upstream.body, {
    status: upstream.status,
    headers: relayResponseHeaders(upstream.headers),
  });
};

export const GET = proxy;
export const POST = proxy;
export const PUT = proxy;
export const PATCH = proxy;
export const DELETE = proxy;
