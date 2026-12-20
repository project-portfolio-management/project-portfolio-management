import { json } from "@sveltejs/kit";
import type { EntryGenerator, RequestHandler } from "./$types";
import { localeSearchIndex } from "#lib/server/content.js";
import { BRIEF_LOCALES } from "#lib/site.js";

// Per-locale search index shard fetched alongside `/search-index-site.json`.
export const prerender = true;
export const entries: EntryGenerator = () => BRIEF_LOCALES.map((locale) => ({ locale }));
export const GET: RequestHandler = ({ params }) => json(localeSearchIndex(params.locale));
