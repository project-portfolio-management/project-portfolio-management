import { error } from "@sveltejs/kit";
import type { EntryGenerator, PageServerLoad } from "./$types";
import { COMPARE_PRODUCTS, HOME_LOCALES, childOfSlug, childSlug, hasPage, pagePath, slugOf, type BriefLocale } from "#lib/site.js";
import { render } from "#lib/server/content.js";
import { href } from "#lib/href.js";

export const entries: EntryGenerator = () =>
  HOME_LOCALES.filter((locale) => hasPage(locale, "compare")).flatMap((locale) =>
    COMPARE_PRODUCTS.filter((product) => hasPage(locale, `compare/${product}`)).map((product) => ({
      locale,
      compare: slugOf(locale, "compare"),
      product: childSlug(locale, "compare", product),
    })),
  );

export const load: PageServerLoad = ({ params }) => {
  // The matchers take each segment from any locale: both must be this locale's.
  const locale = params.locale as BriefLocale;
  const product = childOfSlug(locale, "compare", params.product);
  if (!product || params.compare !== slugOf(locale, "compare")) error(404, "Not found");
  const path = `locales/${locale}/${pagePath(locale, `compare/${product}`)}/index.md`;
  const { title, html } = render(path, href);
  // `product` is the en-001 name of the product, whatever the locale calls its folder.
  return { title, html, path, locale, product };
};
