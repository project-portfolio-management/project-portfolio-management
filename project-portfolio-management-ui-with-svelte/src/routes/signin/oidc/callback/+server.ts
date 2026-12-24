// Finish a direct OpenID Connect sign-in (HD-12). The provider sends the browser
// here with a code. Every check fails closed to the sign-in page with a generic
// error (the specific reason is logged, never with a token or the code): the state
// must match both the cookie and a pending server-side login (single use), the
// code must exchange (PKCE verifier included), and the ID token must verify.

import type { RequestHandler } from "./$types";
import { error, redirect } from "@sveltejs/kit";
import { oidcConfig, oidcOptions } from "#lib/server/config.js";
import {
  OidcError,
  exchangeCode,
  isOutage,
  loggableReason,
  verifyIdToken,
} from "#lib/server/oidc.js";
import { providerMetadata, signingKeys } from "#lib/server/oidc-session.js";
import { cookieOptions, cookiesFor } from "#lib/server/cookie-config.js";
import { sessions } from "#lib/server/session-store-instance.js";
import { DEFAULT_LOCALE, localizePath, normalizeLocale } from "#lib/locales.js";

export const GET: RequestHandler = async ({ url, cookies, fetch, locals }) => {
  const cfg = oidcConfig();
  if (!cfg) error(404, "Sign-in with an identity provider is not enabled");
  // The callback is not locale-prefixed (the provider needs one fixed address), so the
  // reader's language comes from the login that was started in it.
  let fallbackLocale = locals.locale ?? DEFAULT_LOCALE;
  const fail = (reason: string): never => {
    console.warn(`oidc sign-in refused: ${reason}`);
    redirect(303, `${localizePath("/signin", fallbackLocale)}?error=oidc`);
  };
  // An outage is not a refusal (PR-10): the person is told to try again.
  const unavailable = (reason: string): never => {
    console.error(`oidc sign-in not finished: ${reason}`);
    const to = localizePath("/signin", fallbackLocale);
    redirect(303, `${to}?error=oidc_unavailable`);
  };

  const state = url.searchParams.get("state") ?? "";
  const names = cookiesFor(url);
  const bound = cookies.get(names.oidcTx) ?? "";
  cookies.delete(names.oidcTx, cookieOptions(url));
  // The transaction is taken (and so spent) whatever happens next.
  let tx;
  try {
    tx = state ? await sessions().takeTransaction(state) : null;
  } catch (e) {
    unavailable(`session store: ${(e as Error).message}`);
  }
  if (tx) fallbackLocale = normalizeLocale(tx.locale) ?? fallbackLocale;
  if (!tx || !bound || bound !== state) fail("state");

  const denied = url.searchParams.get("error");
  if (denied) {
    const reason = `provider error ${loggableReason(denied)}`;
    if (["server_error", "temporarily_unavailable"].includes(denied))
      unavailable(reason);
    if (denied !== "access_denied") fail(reason);
    console.warn(`oidc sign-in refused: ${reason}`);
    const to = localizePath("/signin", fallbackLocale);
    redirect(303, `${to}?error=oidc_denied`);
  }
  const code = url.searchParams.get("code");
  if (!code) fail("no code");

  let session;
  try {
    const meta = await providerMetadata(fetch, cfg.issuer);
    const tokens = await exchangeCode(fetch, meta, cfg, {
      code: code as string,
      verifier: tx!.verifier,
      redirectUri: tx!.redirectUri,
    });
    if (!tokens.id_token) throw new OidcError("id_token", "no ID token");
    const expect = {
      issuer: meta.issuer,
      audience: cfg.clientId,
      nonce: tx!.nonce,
      tenantId: cfg.tenantId,
    };
    let claims;
    try {
      claims = verifyIdToken(
        tokens.id_token,
        await signingKeys(fetch, meta),
        expect,
      );
    } catch (e) {
      // A key may have rotated since we cached the key set: re-read once.
      if (!(e instanceof OidcError) || e.message !== "no matching signing key")
        throw e;
      claims = verifyIdToken(
        tokens.id_token,
        await signingKeys(fetch, meta, true),
        expect,
      );
    }
    session = await sessions().createSession({
      accessToken: tokens.access_token,
      refreshToken: tokens.refresh_token,
      idToken: tokens.id_token,
      expiresInSeconds: tokens.expires_in,
      sessionSeconds: oidcOptions().sessionSeconds,
      claims,
    });
  } catch (e) {
    const reason = e instanceof OidcError ? e.code : (e as Error).message;
    if (isOutage(e)) unavailable(reason);
    fail(reason);
  }

  cookies.set(names.oidc, session!.id, {
    ...cookieOptions(url),
    maxAge: oidcOptions().sessionSeconds,
  });
  redirect(303, tx!.returnTo);
};
