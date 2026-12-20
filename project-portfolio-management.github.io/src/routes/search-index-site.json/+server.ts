import { json } from "@sveltejs/kit";
import type { RequestHandler } from "./$types";
import { siteSearchIndex } from "#lib/server/content.js";

// Unlocalized reference documents for browser search.
export const prerender = true;
export const GET: RequestHandler = () => json(siteSearchIndex());
