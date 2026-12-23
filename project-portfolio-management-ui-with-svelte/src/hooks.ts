import type { Reroute } from "@sveltejs/kit/hooks";
import { loadLocale } from "#lib/i18n.svelte.js";
import { splitPath } from "#lib/locales.js";

// Locale-prefixed URLs (`/cy-001/plans`) are served by the routes that already
// exist (`/plans`): strip a supported locale prefix before route matching.
// Only the *matched route* changes — `url`, links and `page.url` keep the
// prefix. An unprefixed path (including a two-letter one such as `/en/plans`, which is
// not a locale) is left alone here; the server's `handle` redirects it before any page is rendered.
//
// The language's page text is loaded here too, on the server and in the browser: this runs before every load function,
// so a title that one makes (`pageTitle`) is in the reader's language on the first visit (AU-144). If it
// cannot be fetched the page text reads English, as any missing text does.
export const reroute: Reroute = async ({ url }) => {
  const { locale, rest } = splitPath(url.pathname);
  if (locale) await loadLocale(locale).catch(() => undefined);
  return locale ? rest : undefined;
};
