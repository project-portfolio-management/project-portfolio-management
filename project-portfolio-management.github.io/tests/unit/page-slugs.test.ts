// LOC-2: a folder has a name in each language, so a route parameter takes a slug from ANY locale and the page checks it is its
// own locale's. That is safe only if no two kinds of page ever share a slug: SvelteKit takes the first route whose matchers
// accept the path, so a shared slug would send a page to the wrong route and the right one would never be reached.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  BRIEF_LOCALES,
  COMPARE_PRODUCTS,
  HOME_LOCALES,
  ROLES,
  TOPIC_KEYS,
  briefsRoute,
  childSlug,
  compareRoute,
  hasPage,
  isBriefsSlug,
  isCompareSlug,
  isPathSlug,
  isProductSlug,
  isRoleSlug,
  pagePath,
  pathRoute,
  productRoute,
  roleRoute,
  routeOfRepoPath,
  slugOf,
  topicSlug,
} from "../../src/lib/site.ts";

/** The kinds of page whose slug sits directly under a locale (the first segment) or under its list (the second). */
const FIRST = {
  briefs: isBriefsSlug,
  path: isPathSlug,
  compare: isCompareSlug,
  topic: (s: string) => HOME_LOCALES.some((l) => TOPIC_KEYS.some((k) => topicSlug(l, k) === s)),
} as const;
const SECOND = { role: isRoleSlug, product: isProductSlug } as const;

test("no two kinds of page share a first segment in any locale", () => {
  const slugs: [string, string][] = [];
  for (const l of BRIEF_LOCALES) {
    if (hasPage(l, "for")) slugs.push(["briefs", slugOf(l, "for")]);
    if (hasPage(l, "path-to-production")) slugs.push(["path", slugOf(l, "path-to-production")]);
    if (hasPage(l, "compare")) slugs.push(["compare", slugOf(l, "compare")]);
    for (const k of TOPIC_KEYS) slugs.push(["topic", topicSlug(l, k)]);
  }
  for (const [kind, slug] of slugs)
    for (const [other, accepts] of Object.entries(FIRST))
      if (other !== kind) assert.equal(accepts(slug), false, `"${slug}" is a ${kind} slug and the ${other} matcher takes it too`);
});

test("a role and a product never share a slug, so the second segment is unambiguous", () => {
  for (const l of BRIEF_LOCALES) {
    for (const r of ROLES) if (hasPage(l, `for/${r}`)) assert.equal(isProductSlug(childSlug(l, "for", r)), false, `${l} ${r}`);
    for (const p of COMPARE_PRODUCTS)
      if (hasPage(l, `compare/${p}`)) assert.equal(isRoleSlug(childSlug(l, "compare", p)), false, `${l} ${p}`);
  }
  assert.ok(Object.keys(SECOND).length === 2);
});

test("inside one locale, no two pages of a kind have the same slug", () => {
  for (const l of BRIEF_LOCALES) {
    const roles = ROLES.filter((r) => hasPage(l, `for/${r}`)).map((r) => childSlug(l, "for", r));
    assert.equal(new Set(roles).size, roles.length, `${l}: two roles share a folder name`);
    const products = COMPARE_PRODUCTS.filter((p) => hasPage(l, `compare/${p}`)).map((p) => childSlug(l, "compare", p));
    assert.equal(new Set(products).size, products.length, `${l}: two products share a folder name`);
    const topics = TOPIC_KEYS.map((k) => topicSlug(l, k));
    assert.equal(new Set(topics).size, topics.length, `${l}: two topics share a slug`);
  }
});

test("a page's repository path and its route lead to each other, in every locale", () => {
  for (const l of BRIEF_LOCALES) {
    if (hasPage(l, "for")) assert.equal(routeOfRepoPath(`locales/${l}/${pagePath(l, "for")}/index.md`), briefsRoute(l));
    if (hasPage(l, "path-to-production"))
      assert.equal(routeOfRepoPath(`locales/${l}/${pagePath(l, "path-to-production")}/index.md`), pathRoute(l));
    if (hasPage(l, "compare")) assert.equal(routeOfRepoPath(`locales/${l}/${pagePath(l, "compare")}/index.md`), compareRoute(l));
    for (const r of ROLES)
      if (hasPage(l, `for/${r}`)) assert.equal(routeOfRepoPath(`locales/${l}/${pagePath(l, `for/${r}`)}/index.md`), roleRoute(l, r));
    for (const p of COMPARE_PRODUCTS)
      if (hasPage(l, `compare/${p}`))
        assert.equal(routeOfRepoPath(`locales/${l}/${pagePath(l, `compare/${p}`)}/index.md`), productRoute(l, p));
    for (const k of TOPIC_KEYS)
      assert.equal(routeOfRepoPath(`locales/${l}/${pagePath(l, "topics")}/${topicSlug(l, k)}/index.md`), `/${l}/${topicSlug(l, k)}/`);
  }
});
