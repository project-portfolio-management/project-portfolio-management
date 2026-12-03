import type { RequestHandler } from "./$types";
import { sitemapIndex } from "#lib/server/content.js";
import { BRIEF_LOCALES } from "#lib/site.js";

export const prerender = true;
/** The index of the sitemaps: one for each locale, and `/sitemap-site.xml` for the pages that belong to no locale. */
export const GET: RequestHandler = () =>
  sitemapIndex([...BRIEF_LOCALES.map((l) => `/${l}/sitemap.xml`), "/sitemap-site.xml"]);
