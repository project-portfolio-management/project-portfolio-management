// Which cookies the browser gets, and how they are marked (RE-32; UI spec §6.15).
//
// The session and sign-in cookies are `__Host-`, `Secure` and `HttpOnly`. There is one exception, an explicit opt-in that is
// never a default: Safari refuses `Secure` cookies over `http://localhost`, so a local sign-in loses its session there. The
// exception applies only when ALL THREE hold:
//   1. the environment is explicitly local (`PPM_ENV` is `local`; unset, empty or anything else is not),
//   2. a separate opt-in is set (`PPM_LOCAL_HTTP_COOKIES` is `true`), and
//   3. the app's own origin is an `http://` loopback address (`localhost`, `127.0.0.1` or `[::1]`).
// Then the cookies drop `Secure` and the `__Host-` prefix and carry the port in their name, because cookies on `localhost`
// are shared across ports. If any one is missing the exception is ignored and the secure cookies are used; this never fails open.
//
// Pure: the settings and the origin are arguments, so a test lists every combination. `cookie-config.ts` reads the settings.

export interface CookieSettings {
  PPM_ENV?: string;
  PPM_LOCAL_HTTP_COOKIES?: string;
}

export interface CookiePolicy {
  /** The `Secure` attribute. */
  secure: boolean;
  /** The session cookie the browser holds, when the authentication service's session id is used. */
  session: string;
  /** The OpenID Connect session cookie. */
  oidc: string;
  /** The cookie that binds an OpenID Connect callback to the browser that started it. */
  oidcTx: string;
  /** Whether the local-HTTP exception is in force. */
  relaxed: boolean;
}

const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "[::1]"]);

function isTrue(value: string | undefined): boolean {
  return (value ?? "").trim().toLowerCase() === "true";
}

function isLocalEnvironment(settings: CookieSettings): boolean {
  return (settings.PPM_ENV ?? "").trim().toLowerCase() === "local";
}

function isHttpLoopback(url: URL): boolean {
  return url.protocol === "http:" && LOOPBACK_HOSTS.has(url.hostname);
}

/** Whether the exception is in force: the environment, the opt-in and the origin all agree. */
export function localHttpCookies(url: URL, settings: CookieSettings): boolean {
  return (
    isLocalEnvironment(settings) &&
    isTrue(settings.PPM_LOCAL_HTTP_COOKIES) &&
    isHttpLoopback(url)
  );
}

/** Why an opt-in that was set is not in force, or `null` when it was not set or is in force. */
export function ignoredOptInReason(
  url: URL,
  settings: CookieSettings,
): string | null {
  if (!isTrue(settings.PPM_LOCAL_HTTP_COOKIES)) return null;
  if (!isLocalEnvironment(settings)) {
    return "PPM_ENV is not `local`";
  }
  if (!isHttpLoopback(url)) {
    return "the origin is not an http:// loopback address";
  }
  return null;
}

export function cookiePolicy(url: URL, settings: CookieSettings): CookiePolicy {
  if (localHttpCookies(url, settings)) {
    const port = url.port || "80";
    return {
      secure: false,
      session: `mxi_session_${port}`,
      oidc: `mxi_oidc_${port}`,
      oidcTx: `mxi_oidc_tx_${port}`,
      relaxed: true,
    };
  }
  return {
    secure: true,
    session: "__Host-mxi_session",
    oidc: "__Host-mxi_oidc",
    oidcTx: "__Host-mxi_oidc_tx",
    relaxed: false,
  };
}
