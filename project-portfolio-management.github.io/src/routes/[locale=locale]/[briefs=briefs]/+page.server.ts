import { error } from "@sveltejs/kit";
import type { EntryGenerator, PageServerLoad } from "./$types";
import { BRIEF_LOCALES, ROLES, childSlug, hasPage, pagePath, slugOf, type BriefLocale } from "#lib/site.js";
import { briefSummary } from "#lib/server/content.js";

export const entries: EntryGenerator = () =>
  BRIEF_LOCALES.filter((locale) => hasPage(locale, "for")).map((locale) => ({ locale, briefs: slugOf(locale, "for") }));

export const load: PageServerLoad = ({ params }) => {
  // The matcher takes this segment from any locale: it must be this locale's.
  const locale = params.locale as BriefLocale;
  if (!hasPage(locale, "for") || params.briefs !== slugOf(locale, "for")) error(404, "Not found");
  const briefs = ROLES.filter((role) => hasPage(locale, `for/${role}`)).map((role) => ({
    role,
    slug: childSlug(locale, "for", role),
    ...briefSummary(`locales/${locale}/${pagePath(locale, `for/${role}`)}/index.md`),
  }));
  return { title: "Role briefs", locale, briefs };
};
