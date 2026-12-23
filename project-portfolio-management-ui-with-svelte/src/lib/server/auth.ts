// BFF server-side calls to the authentication service (never bundled into
// the browser). The SvelteKit server holds the session cookie and does all
// token handling here; the browser never sees an access token.

import { AUTH_API_URL } from "./config";
import { within } from "./patience";
import { SESSION_COOKIE } from "./session";

type FetchFn = typeof fetch;

/** How long one call from a page may take, all its requests to the authentication service together. */
const PATIENCE_MS = 5_000;
/** How long a link may take, asked for or used: the service sends an email before it answers, and a link works only once. */
const LINK_PATIENCE_MS = 15_000;

/**
 * The authentication service cannot answer for now: it is down, too slow, or has a fault. It says nothing about who
 * is signed in, so a caller must not read it as "signed out" (AU-177).
 */
export class AuthUnavailable extends Error {
  override name = "AuthUnavailable";
  /** The status it answered with, if it answered. */
  status?: number;

  constructor(why: unknown, status?: number) {
    super(
      `the authentication service cannot answer: ${why instanceof Error ? why.message : String(why)}`,
    );
    this.status = status;
  }
}

/** Whether an answer is the service's own trouble (a fault, or too many requests) and not its decision. */
const noDecision = (status: number) =>
  status >= 500 || status === 408 || status === 429;

/** Ask the authentication service, and read the answer with `read`. No answer is {@link AuthUnavailable}. */
async function ask<T>(
  fetchFn: FetchFn,
  path: string,
  init: RequestInit & { signal: AbortSignal },
  read: (res: Response) => T | Promise<T>,
): Promise<T> {
  try {
    const res = await fetchFn(`${AUTH_API_URL}${path}`, init);
    if (noDecision(res.status))
      throw new AuthUnavailable(`it answered ${res.status}`, res.status);
    return await read(res);
  } catch (e) {
    throw e instanceof AuthUnavailable ? e : new AuthUnavailable(e);
  }
}

/** One or more calls that have `ms` milliseconds together; none in time is {@link AuthUnavailable}. */
async function inTime<T>(
  ms: number,
  calls: (signal: AbortSignal) => Promise<T>,
): Promise<T> {
  try {
    return await within(ms, calls);
  } catch (e) {
    throw e instanceof AuthUnavailable ? e : new AuthUnavailable(e);
  }
}

/** Consume a magic-link token; returns the raw upstream response so the
 *  caller can read the `Set-Cookie` that establishes the session. Throws
 *  {@link AuthUnavailable}. */
export function verifyMagicLink(
  fetchFn: FetchFn,
  token: string,
): Promise<Response> {
  return inTime(LINK_PATIENCE_MS, (signal) =>
    ask(
      fetchFn,
      `/api/auth/magic-link/${encodeURIComponent(token)}`,
      { signal },
      (res) => res,
    ),
  );
}

/** Request a magic link for an existing account, telling the auth service
 *  to return to THIS app's `/verify` (per-app login). `false` if it
 *  refuses; throws {@link AuthUnavailable}. */
export async function requestMagicLink(
  fetchFn: FetchFn,
  email: string,
  returnUrl: string,
  locale?: string,
): Promise<boolean> {
  return inTime(LINK_PATIENCE_MS, (signal) =>
    ask(
      fetchFn,
      "/api/auth/magic-link",
      {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ email, locale, return_url: returnUrl }),
        signal,
      },
      (res) => res.ok,
    ),
  );
}

/** Exchange the opaque session id for a short-lived PASETO (server-to-
 *  server; sends the session as a `Cookie` header). `null` if the service
 *  says that the session is not valid; throws {@link AuthUnavailable} when
 *  it does not say. */
export async function exchangeToken(
  fetchFn: FetchFn,
  sid: string,
): Promise<string | null> {
  return inTime(PATIENCE_MS, (signal) => exchange(fetchFn, sid, signal));
}

/** {@link exchangeToken}, for a caller that keeps the time. */
async function exchange(
  fetchFn: FetchFn,
  sid: string,
  signal: AbortSignal,
): Promise<string | null> {
  return ask(
    fetchFn,
    "/api/auth/token",
    {
      method: "POST",
      headers: { cookie: `${SESSION_COOKIE}=${sid}` },
      signal,
    },
    async (res) => {
      if (!res.ok) return null;
      const body = (await res.json()) as { token?: string };
      if (!body.token) throw new Error("it answered without a token");
      return body.token;
    },
  );
}

/** Revoke the session server-side. The person waits for it, so a service that does not answer has 5 seconds for both calls. */
export async function signout(fetchFn: FetchFn, sid: string): Promise<void> {
  await inTime(PATIENCE_MS, async (signal) => {
    const token = await exchange(fetchFn, sid, signal);
    if (!token) return;
    await fetchFn(`${AUTH_API_URL}/api/auth/signout`, {
      method: "POST",
      headers: { authorization: `Bearer ${token}` },
      signal,
    });
  });
}

/** The caller's own public fields, including their live ABAC subject
 *  attributes (T-28f, repo `tasks.md` EV-1) — a string→strings map,
 *  e.g. `{ view: ["executive"] }`, sourced from `users.attributes`, not
 *  decoded from the PASETO token itself (this BFF never parses PASETO —
 *  that would mean hand-rolling a second verifier in TypeScript, the
 *  exact thing `authentication-verifier` exists to avoid). */
export interface CurrentUser {
  pid: string;
  name: string;
  email: string;
  attrs: Record<string, string[]>;
}

/** Who the session belongs to. `null` when the session or its token is
 *  invalid; throws {@link AuthUnavailable} when the service does not say.
 *  Both requests share one time limit, as a page waits for them. */
export async function currentUser(
  fetchFn: FetchFn,
  sid: string,
): Promise<CurrentUser | null> {
  return inTime(PATIENCE_MS, async (signal) => {
    const token = await exchange(fetchFn, sid, signal);
    if (!token) return null;
    return ask(
      fetchFn,
      "/api/auth/me",
      { headers: { authorization: `Bearer ${token}` }, signal },
      async (res) => (res.ok ? ((await res.json()) as CurrentUser) : null),
    );
  });
}

/**
 * The OIDC federation entry point (EV-2, `agents/share/authentication-sessions.md`
 * §7a) on the auth service's own origin. `originForReturn` (this app's origin)
 * is passed as `return_url` so the post-federation bridge lands back here.
 * A browser NAVIGATION target, not a `fetch` call — the browser itself must
 * visit the identity provider. Pure string-building.
 */
export function oidcLoginUrl(originForReturn: string): string {
  const params = new URLSearchParams({ return_url: originForReturn });
  return `${AUTH_API_URL}/api/auth/oidc/login?${params.toString()}`;
}
