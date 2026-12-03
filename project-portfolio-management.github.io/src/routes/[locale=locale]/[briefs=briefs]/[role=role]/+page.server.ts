import { error } from "@sveltejs/kit";
import type { EntryGenerator, PageServerLoad } from "./$types";
import { BRIEF_LOCALES, ROLES, childOfSlug, childSlug, hasPage, pagePath, slugOf, type BriefLocale } from "#lib/site.js";
import { render } from "#lib/server/content.js";
import { href } from "#lib/href.js";

export const entries: EntryGenerator = () =>
  BRIEF_LOCALES.filter((locale) => hasPage(locale, "for")).flatMap((locale) =>
    ROLES.filter((role) => hasPage(locale, `for/${role}`)).map((role) => ({
      locale,
      briefs: slugOf(locale, "for"),
      role: childSlug(locale, "for", role),
    })),
  );

export const load: PageServerLoad = ({ params }) => {
  // The matchers take each segment from any locale: both must be this locale's.
  const locale = params.locale as BriefLocale;
  const role = childOfSlug(locale, "for", params.role);
  if (!role || params.briefs !== slugOf(locale, "for")) error(404, "Not found");
  const path = `locales/${locale}/${pagePath(locale, `for/${role}`)}/index.md`;
  const { title, html } = render(path, href);
  // `role` is the en-001 name of the role, whatever the locale calls its folder.
  return { title, html, path, locale, role };
};
