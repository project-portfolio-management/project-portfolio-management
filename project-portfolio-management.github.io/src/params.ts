import { defineParams } from "@sveltejs/kit/params";
import {
  DOC_PAGES,
  HOME_LOCALES,
  TOPIC_KEYS,
  isBriefLocale,
  isBriefsSlug,
  isCompareSlug,
  isPathLocale,
  isPathSlug,
  isProductSlug,
  isRoleSlug,
  topicSlug,
} from "#lib/site.ts";

// Route parameters: [slug=doc] is one of the documents (not the home page), [locale=locale] a role-brief locale and
// [role=role] one of the roles,
// [locale=home] a locale with a home page, [topic=topic] a topic's slug in any locale and [product=product] a compared product.
// A folder name differs by locale (LOC-2), so each of these takes the name from any locale and the page checks it is this one's:
// [briefs=briefs] the role briefs' folder, [ptp=ptp] the path-to-production folder, [compare=compare] the comparisons' folder,
// [role=role] a role's and [product=product] a product's folder.
export const params = defineParams({
  doc: (p: string) => (DOC_PAGES.some((d) => d.slug !== "" && d.slug === p) ? p : undefined),
  locale: (p: string) => (isBriefLocale(p) ? p : undefined),
  // A locale with a path-to-production page: every brief locale, and the page-only ones.
  path: (p: string) => (isPathLocale(p) ? p : undefined),
  role: (p: string) => (isRoleSlug(p) ? p : undefined),
  briefs: (p: string) => (isBriefsSlug(p) ? p : undefined),
  ptp: (p: string) => (isPathSlug(p) ? p : undefined),
  compare: (p: string) => (isCompareSlug(p) ? p : undefined),
  home: (p: string) => ((HOME_LOCALES as readonly string[]).includes(p) ? p : undefined),
  topic: (p: string) => (HOME_LOCALES.some((l) => TOPIC_KEYS.some((k) => topicSlug(l, k) === p)) ? p : undefined),
  product: (p: string) => (isProductSlug(p) ? p : undefined),
});
