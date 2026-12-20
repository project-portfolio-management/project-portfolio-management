import { json } from "@sveltejs/kit";
import type { RequestHandler } from "./$types";
import { searchIndexManifest } from "#lib/server/content.js";

// Manifest listing the site-wide shard and one shard per locale.
export const prerender = true;
export const GET: RequestHandler = () => json(searchIndexManifest());
