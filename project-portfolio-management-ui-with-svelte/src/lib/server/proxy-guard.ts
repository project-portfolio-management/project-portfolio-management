// What the BFF proxy accepts from the browser (CQ-5).
//
// - The browser's own `Authorization` is never forwarded: the proxy injects
//   the session's bearer, and without a session the service must see none, so
//   a page script cannot reach the service with a token of its choosing.
// - A state-changing request from another site is refused. The session cookie
//   is SameSite=Lax, which already keeps it off cross-site POSTs; this checks
//   `Origin` (and, where a browser sends no `Origin`, `Sec-Fetch-Site`) so the
//   defence does not rest on the cookie attribute alone.

/** Request headers never forwarded to the service. */
const DROPPED_REQUEST_HEADERS = [
  "cookie",
  "host",
  "connection",
  "content-length",
  "authorization",
  // Where the browser's request came from describes the browser-to-app hop, which crossSiteRefusal has already
  // judged. Sent on, the API (axa 0.13 refuses a cross-site write) would compare the app's origin with its own host.
  "origin",
  "referer",
  "sec-fetch-site",
  "sec-fetch-mode",
  "sec-fetch-dest",
  "sec-fetch-user",
];

/** The browser's request headers, as the proxy forwards them (before it adds its own). */
export function forwardedRequestHeaders(browser: Headers): Headers {
  const out = new Headers(browser);
  for (const name of DROPPED_REQUEST_HEADERS) out.delete(name);
  return out;
}

/** Whether the method only reads. */
function safeMethod(method: string): boolean {
  return ["GET", "HEAD", "OPTIONS"].includes(method.toUpperCase());
}

/**
 * Whether a BFF proxy path targets the public `/api/...` surface and carries no
 * traversal segments, backslashes, or control characters.
 */
export function allowedProxyPath(path: string): boolean {
  if (!path || (path !== "api" && !path.startsWith("api/"))) return false;
  if (path.includes("\\") || /[\r\n\0]/.test(path)) return false;
  let decoded: string;
  try {
    decoded = decodeURIComponent(path);
  } catch {
    return false;
  }
  const segments = decoded.split("/");
  return !segments.some((s) => s === ".." || s === ".");
}

/**
 * Why a request must be refused as cross-site, or `null` when it may pass.
 * `appOrigin` is the origin the app is served from (SvelteKit's `url.origin`,
 * which honours `ORIGIN` behind a reverse proxy).
 */
export function crossSiteRefusal(
  method: string,
  headers: Headers,
  appOrigin: string,
): string | null {
  if (safeMethod(method)) return null;
  const origin = headers.get("origin");
  if (origin !== null) {
    return origin === appOrigin
      ? null
      : "cross-site request refused: Origin does not match";
  }
  const site = headers.get("sec-fetch-site");
  if (site !== null && site !== "same-origin" && site !== "none") {
    return "cross-site request refused: Sec-Fetch-Site is " + site;
  }
  const referer = headers.get("referer");
  if (referer !== null) {
    try {
      if (new URL(referer).origin !== appOrigin) {
        return "cross-site request refused: Referer origin does not match";
      }
    } catch {
      return "cross-site request refused: invalid Referer";
    }
  }
  // No browser cross-site header: not a browser request made by another site (browsers send
  // Origin or Sec-Fetch-Site on every cross-site write), so the session cookie rules apply.
  return null;
}

/**
 * Read a request body incrementally, aborting and returning `null` as soon as it exceeds
 * `maxBytes` — so chunked uploads without a `Content-Length` header cannot exhaust memory.
 */
export async function readBoundedBody(
  request: Request,
  maxBytes: number,
): Promise<Uint8Array<ArrayBuffer> | null> {
  const declared = Number(request.headers.get("content-length") ?? "0");
  if (Number.isFinite(declared) && declared > maxBytes) return null;
  if (!request.body) {
    const buf = new Uint8Array(await request.arrayBuffer());
    return buf.byteLength > maxBytes ? null : buf;
  }
  const reader = request.body.getReader();
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      if (!value) continue;
      total += value.byteLength;
      if (total > maxBytes) {
        await reader.cancel();
        return null;
      }
      chunks.push(value);
    }
  } finally {
    reader.releaseLock();
  }
  const out = new Uint8Array(new ArrayBuffer(total));
  let offset = 0;
  for (const chunk of chunks) {
    out.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return out;
}
