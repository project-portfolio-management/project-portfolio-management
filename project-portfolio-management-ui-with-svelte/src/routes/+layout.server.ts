// BFF layout load: expose whether a session is present (resolved
// server-side from the httpOnly cookie) so the chrome can show signed-in
// state without the browser ever holding a token. When signed in, also
// resolves the caller's `view` ABAC attribute (T-28f, repo `tasks.md`
// EV-1) for role-tailored nav ordering / landing route — a presentation
// choice only; every route stays reachable by URL regardless.

import type { LayoutServerLoad } from "./$types";
import { currentUser, type CurrentUser } from "#lib/server/auth.js";
import { demoEnabled } from "#lib/server/demo.js";
import { bridgeConfig } from "#lib/server/config.js";
import { KNOWN_NAV_HREFS, landingRouteForView, viewAttr } from "#lib/nav.js";

const DEFAULT_LANDING_ROUTE = "/plans";

export const load: LayoutServerLoad = async (event) => {
  // `+layout.svelte` asks again under this name while sign-in is unavailable.
  event.depends("app:session");
  const data = await loadSession(event);
  return { ...data, demo: demoEnabled(), bridges: bridgeConfig() };
};

const loadSession = async ({
  locals,
  fetch,
}: Parameters<LayoutServerLoad>[0]) => {
  if (!locals.sessionId && locals.oidc) {
    // A direct OpenID Connect sign-in: no authentication-service session to ask
    // about attributes, so the default landing route applies.
    return {
      signedIn: true,
      view: null,
      landingRoute: DEFAULT_LANDING_ROUTE,
      userName: locals.oidc.user.name,
    };
  }
  if (!locals.sessionId) {
    return {
      signedIn: false,
      view: null,
      landingRoute: DEFAULT_LANDING_ROUTE,
      ...(locals.oidcUnavailable ? { signInUnavailable: true } : {}),
    };
  }
  let user: CurrentUser | null;
  try {
    user = await currentUser(fetch, locals.sessionId);
  } catch (e) {
    // Nobody said that the person is signed out: show the page, and say why parts of it will be missing (AU-177).
    console.error(`the layout shows no user: ${(e as Error).message}`);
    return {
      signedIn: true,
      view: null,
      landingRoute: DEFAULT_LANDING_ROUTE,
      signInUnavailable: true,
    };
  }
  const view = viewAttr(user?.attrs);
  return {
    signedIn: true,
    view,
    landingRoute: landingRouteForView(
      KNOWN_NAV_HREFS,
      view,
      DEFAULT_LANDING_ROUTE,
    ),
  };
};
