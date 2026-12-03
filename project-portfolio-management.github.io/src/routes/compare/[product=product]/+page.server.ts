import { redirect } from "@sveltejs/kit";
import type { EntryGenerator, PageServerLoad } from "./$types";
import { COMPARE_PRODUCTS, productRoute } from "#lib/site.js";
import { href } from "#lib/href.js";

export const entries: EntryGenerator = () => COMPARE_PRODUCTS.map((product) => ({ product }));

// The old address of an English comparison, kept as a redirect to the page under its locale.
export const load: PageServerLoad = ({ params }) => {
  redirect(308, href(productRoute("en-001", params.product)));
};
