import type { RequestHandler } from "./$types";
import { sitemap, unlocalisedRoutes } from "#lib/server/content.js";
import { BRIEF_LOCALES } from "#lib/site.js";

export const prerender = true;
export const GET: RequestHandler = () => sitemap(unlocalisedRoutes(BRIEF_LOCALES));
