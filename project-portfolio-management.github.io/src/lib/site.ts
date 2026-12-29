// The site's pages and how a repository path maps to one. Safe for the browser: the document text itself is read
// only on the server side, during prerendering (`$lib/server/content.ts`).

import topics from "../content/topics.json" with { type: "json" };

export const REPO_URL = "https://github.com/project-portfolio-management/project-portfolio-management";
/** The site's address, for the sitemaps. */
export const SITE_URL = "https://project-portfolio-management.github.io";

/** A page made from one repository document. `slug` is the route under the site root ("" is the home page). */
export type DocPage = { slug: string; path: string };

export const DOC_PAGES: readonly DocPage[] = [
  { slug: "docs", path: "index.md" },
  { slug: "readme", path: "README.md" },
  { slug: "install", path: "INSTALL.md" },
  { slug: "privacy", path: "PRIVACY.md" },
  { slug: "faq", path: "docs/faq/index.md" },
  { slug: "wpm-bridge", path: "operations/wpm-bridge.md" },
  { slug: "spec", path: "spec/index.md" },
  { slug: "skill", path: "skills/project-portfolio-management-skill/SKILL.md" },
];

/** The locales that have role briefs (`locales/<locale>/for/`), in the repository's spelling. */
export const BRIEF_LOCALES = [
  "ar-001",
  "ar-dz",
  "ar-eg",
  "cy-001",
  "cy-gb",
  "en-001",
  "en-gb",
  "en-gb-oxendict",
  "en-us",
  "hi-001",
  "hi-in",
  "zh-001",
  "zh-cn",
  "zh-th",
  "zh-tw",
  "hi-np",
  "cy-ar",
  "ru-ru",
  "ru-001",
  "ru-by",
  "bn-bd",
  "bn-001",
  "bn-in",
  "id-id",
  "id-001",
  "id-my",
  "ja-jp",
  "ja-001",
  "ko-kr",
  "ko-001",
  "sw-tz",
  "sw-001",
  "sv-se",
  "sv-001",
  "nl-nl",
  "nl-001",
  "vi-vn",
  "vi-001",
  "pt-br",
  "pt-001",
  "pt-pt",
  "ur-001",
  "da-001",
  "it-it",
  "it-001",
  "de-de",
  "de-001",
  "de-at",
  "es-mx",
  "es-001",
  "es-es",
  "fr-fr",
  "fr-001",
  "fr-ca",
] as const;
export type BriefLocale = (typeof BRIEF_LOCALES)[number];

/**
 * The locales with only a path-to-production page (`locales/<locale>/path-to-production/`): the interface's languages
 * that have no role briefs or home page (`spec/locales.md`). The site's own words stay English on them.
 */
export const PAGE_ONLY_LOCALES = [] as const;
/** Every locale with a path-to-production page. */
export const PATH_LOCALES = [...BRIEF_LOCALES, ...PAGE_ONLY_LOCALES].sort();
export type PathLocale = BriefLocale | (typeof PAGE_ONLY_LOCALES)[number];
export function isPathLocale(s: string): s is PathLocale {
  return (PATH_LOCALES as readonly string[]).includes(s);
}

/** The locale of the site's canonical pages: `/` is this locale's home page. */
export const DEFAULT_LOCALE: BriefLocale = "en-001";

/** Each locale's name, in that language, in the UI's form (`spec/locales.md`). */
export const LOCALE_LABELS: Record<PathLocale, string> = {
  "ar-001": "العربية",
  "ar-dz": "العربية - الجزائر",
  "ar-eg": "العربية - مصر",
  "cy-001": "Cymraeg",
  "cy-gb": "Cymraeg - Prydain Fawr",
  "de-001": "Deutsch",
  "de-de": "Deutsch - Deutschland",
  "en-001": "English",
  "en-gb": "English - Great Britain",
  "en-gb-oxendict": "English - Great Britain - Oxford",
  "en-us": "English - United States",
  "es-001": "Español",
  "fr-001": "Français",
  "hi-001": "हिन्दी",
  "hi-in": "हिन्दी - भारत",
  "zh-001": "中文",
  "zh-cn": "中文 - 中国",
  "zh-th": "中文 - 泰国",
  "zh-tw": "中文 - 台灣",
  "hi-np": "हिन्दी - नेपाल",
  "cy-ar": "Cymraeg - Ariannin",
  "de-at": "Deutsch - Österreich",
  "es-es": "Español - España",
  "es-mx": "Español - México",
  "fr-fr": "Français - France",
  "fr-ca": "Français - Canada",
  "ru-ru": "Русский - Россия",
  "ru-001": "Русский",
  "ru-by": "Русский - Беларусь",
  "bn-bd": "বাংলা - বাংলাদেশ",
  "bn-001": "বাংলা",
  "bn-in": "বাংলা - ভারত",
  "id-id": "Indonesia - Indonesia",
  "id-001": "Indonesia",
  "id-my": "Indonesia - Malaysia",
  "ja-jp": "日本語 - 日本",
  "ja-001": "日本語",
  "ko-kr": "한국어 - 대한민국",
  "ko-001": "한국어",
  "sw-tz": "Kiswahili - Tanzania",
  "sw-001": "Kiswahili",
  "sv-se": "Svenska - Sverige",
  "sv-001": "Svenska",
  "nl-nl": "Nederlands - Nederland",
  "nl-001": "Nederlands",
  "vi-vn": "Tiếng Việt - Việt Nam",
  "vi-001": "Tiếng Việt",
  "pt-br": "Português - Brasil",
  "pt-001": "Português",
  "pt-pt": "Português - Portugal",
  "ur-001": "اردو",
  "da-001": "Dansk",
  "it-it": "Italiano - Italia",
  "it-001": "Italiano",
};

/** The topics, by their en-001 slug. A topic's slug differs by locale: `TOPIC_SLUGS` comes from the peer ids. */
export const TOPIC_KEYS = ["benefits", "features", "comparisons", "tutorial"] as const;
export type TopicKey = (typeof TOPIC_KEYS)[number];
const TOPIC_SLUGS: Record<string, Record<TopicKey, string>> = topics.locales;

/** The locales with a home page and topics. Today that is every locale; the type allows one with role briefs only. */
export const HOME_LOCALES = BRIEF_LOCALES.filter((l) => l in TOPIC_SLUGS);
export function isHomeLocale(s: string): boolean {
  return s in TOPIC_SLUGS;
}
/** The locales the "Translations" line names: one for each language, as the rule asks. */
export const WORLD_LOCALES = HOME_LOCALES.filter((l) => l.endsWith("-001"));

/** The products with a comparison page (`/compare/<product>/`, English). */
export const COMPARE_PRODUCTS: readonly string[] = topics.compare;

export function topicSlug(locale: string, key: TopicKey): string {
  return TOPIC_SLUGS[locale]?.[key] ?? key;
}
export function topicKeyOf(locale: string, slug: string): TopicKey | null {
  return TOPIC_KEYS.find((k) => TOPIC_SLUGS[locale]?.[k] === slug) ?? null;
}

// ---- Pages whose folder has a name in each language (LOC-2) --------------------------------------------------------------
// `scripts/sync-content.mjs` writes, for every folder with a `.locale-peer-id`, the folder's path in each locale, keyed by its
// en-001 path (`for`, `for/chief-executive-officer`, `compare`, `compare/asana`, `path-to-production`, `topics`). A name may be
// in any language and script, so a page is found through this table, never by comparing names.
const PAGES: Record<string, Record<string, string>> = topics.pages;

/** Whether `locale` has the folder `key` (an en-001 path such as `compare/asana`). */
export function hasPage(locale: string, key: string): boolean {
  return PAGES[locale]?.[key] !== undefined;
}
/** The folder of `key` in `locale`, relative to the locale: its translated path, or the English one if the locale has none. */
export function pagePath(locale: string, key: string): string {
  return PAGES[locale]?.[key] ?? key;
}
/** The last segment of that folder: the segment a route uses. */
export function slugOf(locale: string, key: string): string {
  const p = pagePath(locale, key);
  return p.slice(p.lastIndexOf("/") + 1);
}
/** The en-001 name of each page directly under `parent` (`for`, `compare`): the roles, the products. */
export function childNames(parent: string): string[] {
  const keys = Object.keys(PAGES["en-001"] ?? {});
  return keys.filter((k) => k.startsWith(`${parent}/`) && !k.slice(parent.length + 1).includes("/")).map((k) => k.slice(parent.length + 1));
}
/** A page under `parent` in `locale`: the segment its route uses. */
export function childSlug(locale: string, parent: string, name: string): string {
  return slugOf(locale, `${parent}/${name}`);
}
/** The en-001 name of the page under `parent` whose slug in `locale` is `slug`, or null. */
export function childOfSlug(locale: string, parent: string, slug: string): string | null {
  return childNames(parent).find((name) => hasPage(locale, `${parent}/${name}`) && childSlug(locale, parent, name) === slug) ?? null;
}
/** Every slug any locale uses for a page of this kind: what a route parameter accepts (the page then checks its locale). */
function slugsOf(keys: (locale: string) => string[]): Set<string> {
  const out = new Set<string>();
  for (const locale of Object.keys(PAGES)) for (const k of keys(locale)) if (hasPage(locale, k)) out.add(slugOf(locale, k));
  return out;
}
const BRIEFS_SLUGS = slugsOf(() => ["for"]);
const PATH_SLUGS = slugsOf(() => ["path-to-production"]);
const COMPARE_SLUGS = slugsOf(() => ["compare"]);
const ROLE_SLUGS = slugsOf(() => childNames("for").map((n) => `for/${n}`));
const PRODUCT_SLUGS = slugsOf(() => childNames("compare").map((n) => `compare/${n}`));
export const isBriefsSlug = (s: string): boolean => BRIEFS_SLUGS.has(s);
export const isPathSlug = (s: string): boolean => PATH_SLUGS.has(s);
export const isCompareSlug = (s: string): boolean => COMPARE_SLUGS.has(s);
export const isRoleSlug = (s: string): boolean => ROLE_SLUGS.has(s);
export const isProductSlug = (s: string): boolean => PRODUCT_SLUGS.has(s);

/** The routes of the pages whose names differ by locale. Each is `/<locale>/<segment>/…/`. */
export const briefsRoute = (l: string): string => `/${l}/${slugOf(l, "for")}/`;
export const roleRoute = (l: string, role: string): string => `${briefsRoute(l)}${childSlug(l, "for", role)}/`;
export const pathRoute = (l: string): string => `/${l}/${slugOf(l, "path-to-production")}/`;
export const compareRoute = (l: string): string => `/${l}/${slugOf(l, "compare")}/`;
export const productRoute = (l: string, product: string): string => `${compareRoute(l)}${childSlug(l, "compare", product)}/`;

/** The roles that have a brief in every locale. */
export const ROLES = [
  "chief-executive-officer",
  "chief-information-officer",
  "chief-legal-officer",
  "chief-operating-officer",
  "chief-people-officer",
  "chief-risk-officer",
  "chief-security-officer",
  "chief-strategy-officer",
  "chief-technology-officer",
  "governance-risk-compliance",
  "independent-security-tester",
] as const;
export type Role = (typeof ROLES)[number];

export function isBriefLocale(s: string): s is BriefLocale {
  return (BRIEF_LOCALES as readonly string[]).includes(s);
}
export function isRole(s: string): s is Role {
  return (ROLES as readonly string[]).includes(s);
}

/** BCP 47 form for `lang` ("en-gb-oxendict" → "en-GB-oxendict", "zh-001" → "zh-001"). */
export function langTag(locale: string): string {
  const [lang, region, ...rest] = locale.split("-");
  if (!region) return lang ?? locale;
  const r = /^[a-z]{2}$/.test(region) ? region.toUpperCase() : region;
  return [lang, r, ...rest].join("-");
}

// Right-to-left base languages (the same list Lily's LocalePicker uses). Among the locales, only Arabic.
const RTL = new Set(["ar", "arc", "ckb", "dv", "fa", "he", "iw", "ji", "ks", "ku", "mzn", "ps", "sd", "ug", "ur", "yi"]);
export function isRtl(locale: string): boolean {
  return RTL.has(locale.split("-")[0] ?? "");
}

/** The locale of a site pathname's first segment for `lang` and `dir`: a brief locale, or a page-only one. */
export function pageLocaleOfPath(pathname: string, base = ""): PathLocale | null {
  const rest = pathname.startsWith(base) ? pathname.slice(base.length) : pathname;
  const first = rest.split("/").filter(Boolean)[0] ?? "";
  return isPathLocale(first) ? first : null;
}

/** The locale named by a site pathname's first segment, if it is one. */
export function localeOfPath(pathname: string, base = ""): BriefLocale | null {
  const rest = pathname.startsWith(base) ? pathname.slice(base.length) : pathname;
  const first = rest.split("/").filter(Boolean)[0] ?? "";
  return isBriefLocale(first) ? first : null;
}

/** The site route ("/install/", "/cy-gb/for/chief-risk-officer/") of a repository path, or null if it has none. */
export function routeOfRepoPath(path: string): string | null {
  const clean = path.replace(/\/+$/, "");
  for (const d of DOC_PAGES) {
    const dir = d.path.replace(/\/?[^/]+$/, "");
    if (clean === d.path || (dir && clean === dir && /\/(index|README)\.md$/.test("/" + d.path)))
      return d.slug ? `/${d.slug}/` : "/";
  }
  const home = /^locales\/([^/]+)(?:\/index\.md)?$/.exec(clean);
  if (home?.[1] && isHomeLocale(home[1])) return `/${home[1]}/`;
  // A page in a locale: the folder is the locale's own (a slug is any characters but "/", never \w+), found through the table.
  const m = /^locales\/([^/]+)\/(.+?)(?:\/index\.md)?$/.exec(clean);
  const locale = m?.[1];
  const rel = m?.[2];
  if (!locale || !rel || !isBriefLocale(locale)) return null;
  const topicsFolder = pagePath(locale, "topics");
  if (rel.startsWith(`${topicsFolder}/`)) {
    const slug = rel.slice(topicsFolder.length + 1);
    return !slug.includes("/") && topicKeyOf(locale, slug) ? `/${locale}/${slug}/` : null;
  }
  const entry = Object.entries(PAGES[locale] ?? {}).find(([, folder]) => folder === rel);
  const key = entry?.[0];
  if (!key) return null;
  if (key === "for") return briefsRoute(locale);
  if (key === "path-to-production") return isPathLocale(locale) ? pathRoute(locale) : null;
  if (key === "compare") return compareRoute(locale);
  const [parent, name] = key.split("/");
  if (!parent || !name) return null;
  if (parent === "for" && isRole(name)) return roleRoute(locale, name);
  if (parent === "compare" && COMPARE_PRODUCTS.includes(name)) return productRoute(locale, name);
  return null;
}

const NO_HREFLANG = new Set(["en-gb-oxendict"]);

function escapeSitemapXml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

/** `hreflang` attribute for a repository locale (`en-001` -> `en`, `zh-cn` -> `zh-CN`), or null for `en-gb-oxendict` (LOC-5). */
export function hreflangTag(locale: string): string | null {
  if (NO_HREFLANG.has(locale)) return null;
  const [lang, region] = locale.split("-");
  if (!lang) return null;
  if (!region || region === "001") return lang;
  return `${lang}-${region.toUpperCase()}`;
}

type PeerResolver = (other: string) => string | null;

function resolverForRoute(route: string): PeerResolver | null {
  const segs = route.split("/").filter(Boolean);
  const locale = segs[0];
  if (!locale || !isBriefLocale(locale)) return null;

  if (segs.length === 1) {
    return (other) => (isHomeLocale(other) ? `/${other}/` : null);
  }
  if (segs.length === 2) {
    const seg = segs[1]!;
    const topic = topicKeyOf(locale, seg);
    if (topic) return (other) => (isHomeLocale(other) ? `/${other}/${topicSlug(other, topic)}/` : null);
    if (hasPage(locale, "for") && seg === slugOf(locale, "for")) {
      return (other) => (hasPage(other, "for") ? briefsRoute(other) : null);
    }
    if (hasPage(locale, "compare") && seg === slugOf(locale, "compare")) {
      return (other) => (hasPage(other, "compare") ? compareRoute(other) : null);
    }
    if (isPathLocale(locale) && hasPage(locale, "path-to-production") && seg === slugOf(locale, "path-to-production")) {
      return (other) => (isPathLocale(other) && hasPage(other, "path-to-production") ? pathRoute(other) : null);
    }
    return null;
  }
  if (segs.length === 3) {
    const [parentSlug, childSlugVal] = [segs[1]!, segs[2]!];
    if (hasPage(locale, "for") && parentSlug === slugOf(locale, "for")) {
      const role = childOfSlug(locale, "for", childSlugVal);
      if (role) return (other) => (hasPage(other, `for/${role}`) ? roleRoute(other, role) : null);
    }
    if (hasPage(locale, "compare") && parentSlug === slugOf(locale, "compare")) {
      const product = childOfSlug(locale, "compare", childSlugVal);
      if (product) return (other) => (hasPage(other, `compare/${product}`) ? productRoute(other, product) : null);
    }
  }
  return null;
}

/** Sorted `hreflang` alternates (plus `x-default` -> `en-001` when present) for a localized route (LOC-5). */
export function alternatesForRoute(
  route: string,
  available: ReadonlySet<string>,
): { hreflang: string; route: string }[] {
  const resolve = resolverForRoute(route);
  if (!resolve) return [];
  const out: { hreflang: string; route: string }[] = [];
  const sorted = [...BRIEF_LOCALES].sort();
  for (const other of sorted) {
    const tag = hreflangTag(other);
    if (!tag) continue;
    const peer = resolve(other);
    if (peer && available.has(peer)) out.push({ hreflang: tag, route: peer });
  }
  const enPeer = resolve("en-001");
  if (enPeer && available.has(enPeer)) out.push({ hreflang: "x-default", route: enPeer });
  return out;
}

/** Render a `<urlset>` XML document, emitting `xhtml:link rel="alternate"` entries when `allRoutes` is supplied (LOC-5). */
export function renderSitemapXml(routes: readonly string[], allRoutes?: readonly string[]): string {
  const available = allRoutes ? new Set(allRoutes) : null;
  const ns =
    available !== null
      ? 'xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml"'
      : 'xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"';
  const urls = routes
    .map((r) => {
      const alts = available ? alternatesForRoute(r, available) : [];
      if (alts.length === 0) return `  <url><loc>${escapeSitemapXml(SITE_URL + encodeURI(r))}</loc></url>`;
      const loc = `    <loc>${escapeSitemapXml(SITE_URL + encodeURI(r))}</loc>`;
      const links = alts
        .map(
          (a) =>
            `    <xhtml:link rel="alternate" hreflang="${escapeSitemapXml(a.hreflang)}" href="${escapeSitemapXml(SITE_URL + encodeURI(a.route))}"/>`,
        )
        .join("\n");
      return `  <url>\n${loc}\n${links}\n  </url>`;
    })
    .join("\n");
  return `<?xml version="1.0" encoding="UTF-8"?>\n<urlset ${ns}>\n${urls}\n</urlset>\n`;
}
