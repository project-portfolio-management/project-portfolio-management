import { error } from "@sveltejs/kit";
import type { EntryGenerator, PageServerLoad } from "./$types";
import { COMPARE_PRODUCTS, HOME_LOCALES, childSlug, hasPage, pagePath, slugOf, type BriefLocale } from "#lib/site.js";
import { briefSummary } from "#lib/server/content.js";

export const entries: EntryGenerator = () =>
  HOME_LOCALES.filter((locale) => hasPage(locale, "compare")).map((locale) => ({
    locale,
    compare: slugOf(locale, "compare"),
  }));

export const load: PageServerLoad = ({ params }) => {
  // The matcher takes this segment from any locale: it must be this locale's.
  const locale = params.locale as BriefLocale;
  if (!hasPage(locale, "compare") || params.compare !== slugOf(locale, "compare")) error(404, "Not found");
  const products = COMPARE_PRODUCTS.filter((product) => hasPage(locale, `compare/${product}`)).map((product) => ({
    product,
    slug: childSlug(locale, "compare", product),
    ...briefSummary(`locales/${locale}/${pagePath(locale, `compare/${product}`)}/index.md`),
  }));
  return { title: "Compare", locale, products };
};
