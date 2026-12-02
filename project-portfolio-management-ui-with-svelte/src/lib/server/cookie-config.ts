// The cookie policy for a request, from this server's settings (RE-32). The rules are in `cookie-policy.ts`.

import * as env from "$app/env/private";
import {
  cookiePolicy,
  ignoredOptInReason,
  type CookiePolicy,
  type CookieSettings,
} from "./cookie-policy";

const settings: CookieSettings = {
  PPM_ENV: env.PPM_ENV,
  PPM_LOCAL_HTTP_COOKIES: env.PPM_LOCAL_HTTP_COOKIES,
};

let warned = false;

/** The cookie names and the `Secure` attribute for a request to `url`. */
export function cookiesFor(url: URL): CookiePolicy {
  if (!warned) {
    const why = ignoredOptInReason(url, settings);
    if (why) {
      warned = true;
      console.warn(
        `PPM_LOCAL_HTTP_COOKIES is set and was ignored: ${why}. The secure cookies are used.`,
      );
    }
  }
  return cookiePolicy(url, settings);
}

/** Attributes for `cookies.set` and `cookies.delete`: httpOnly, `Secure` unless the local-HTTP exception is in force. */
export function cookieOptions(url: URL) {
  return {
    path: "/",
    httpOnly: true,
    secure: cookiesFor(url).secure,
    sameSite: "lax",
  } as const;
}
