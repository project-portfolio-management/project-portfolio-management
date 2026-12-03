import { error } from "@sveltejs/kit";
import type { EntryGenerator, PageServerLoad } from "./$types";
import { PATH_LOCALES, hasPage, pagePath, slugOf, type PathLocale } from "#lib/site.js";
import { readiness } from "#lib/server/content.js";
import { href } from "#lib/href.js";

export const entries: EntryGenerator = () =>
  PATH_LOCALES.filter((locale) => hasPage(locale, "path-to-production")).map((locale) => ({
    locale,
    ptp: slugOf(locale, "path-to-production"),
  }));

export const load: PageServerLoad = ({ params }) => {
  // The matcher takes this segment from any locale: it must be this locale's.
  const locale = params.locale as PathLocale;
  if (!hasPage(locale, "path-to-production") || params.ptp !== slugOf(locale, "path-to-production")) error(404, "Not found");
  const path = `locales/${locale}/${pagePath(locale, "path-to-production")}/index.md`;
  return { ...readiness(path, href), path, locale, pathToProduction: true };
};
