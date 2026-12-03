import { redirect } from "@sveltejs/kit";
import type { PageServerLoad } from "./$types";
import { compareRoute } from "#lib/site.js";
import { href } from "#lib/href.js";

// The comparison pages moved under their locale (`/en-001/compare/`, and each locale's own name for it). The old address
// is kept as a redirect: prerendered, it is a page that sends the reader on.
export const load: PageServerLoad = () => {
  redirect(308, href(compareRoute("en-001")));
};
