// The built site: every page is there, axe finds no serious or critical WCAG 2.2 AA violation under the light and
// the dark system preference, the locale switcher opens the same brief in another locale, a right-to-left page
// mirrors without overflowing, and the content security policy blocks nothing the site itself does.
import { test, expect, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { lstatSync, readFileSync, readdirSync, readlinkSync } from "node:fs";
import {
  BRIEF_LOCALES,
  COMPARE_PRODUCTS,
  DOC_PAGES,
  HOME_LOCALES,
  PATH_LOCALES,
  ROLES,
  TOPIC_KEYS,
  briefsRoute,
  compareRoute,
  hasPage,
  pagePath,
  pathRoute,
  productRoute,
  roleRoute,
  topicSlug,
} from "../../src/lib/site.ts";
import messages from "../../src/lib/messages.json" with { type: "json" };

// Every theme the picker offers: PickerBar's default list is the package's whole catalogue.
const THEMES = readdirSync("node_modules/@lilydesignsystem/themes/dist")
  .filter((f) => f.endsWith(".css"))
  .map((f) => f.replace(/\.css$/, ""));
const PICKERS = ["Pages", "Search this site", "Theme", "Language", "Time zone", "Text size", "Share this page"];

/** A URL regexp: ends with one of these routes (the picker may choose either locale of a language). A folder name may be in any script. */
const endsWith = (...routes: string[]) =>
  new RegExp(`(${routes.map((r) => encodeURI(r).replace(/[.*+?^${}()|[\]\\/]/g, "\\$&")).join("|")})$`);

const docRoutes = DOC_PAGES.map((d) => `/${d.slug}/`);
const homeRoutes = ["/", ...HOME_LOCALES.map((l) => `/${l}/`)];
const topicRoutes = HOME_LOCALES.flatMap((l) => TOPIC_KEYS.map((k) => `/${l}/${topicSlug(l, k)}/`));
const compareRoutes = [compareRoute("en-001"), ...COMPARE_PRODUCTS.map((p) => productRoute("en-001", p))];
const indexRoutes = BRIEF_LOCALES.map((l) => briefsRoute(l));
const briefRoutes = BRIEF_LOCALES.flatMap((l) => ROLES.map((r) => roleRoute(l, r)));
const pathRoutes = PATH_LOCALES.map((l) => pathRoute(l));
// Audited: every document, every locale's list, and one brief per locale (a different role each time).
const audited = [
  ...docRoutes,
  ...homeRoutes,
  ...topicRoutes.filter((r) => /^\/(ar-001|en-001|cy-gb|hi-in|zh-cn)\//.test(r)),
  ...compareRoutes,
  ...indexRoutes,
  ...BRIEF_LOCALES.map((l, i) => roleRoute(l, ROLES[i % ROLES.length] as string)),
  "/search/?portfolio",
  "/en-001/evaluate/",
  ...pathRoutes,
];

/** Load a page under a colour scheme and wait until ThemePicker has applied the matching Lily theme. */
async function open(page: Page, route: string, scheme: "light" | "dark") {
  await page.emulateMedia({ colorScheme: scheme });
  await page.goto(route, { waitUntil: "networkidle" });
  await page.waitForFunction(
    (t) =>
      document.documentElement.dataset.theme === t &&
      [...document.styleSheets].some((s) => (s.href ?? "").endsWith(`/assets/themes/${t}.css`)),
    scheme,
  );
}

async function axe(page: Page): Promise<string[]> {
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  return results.violations
    .filter((v) => v.impact === "serious" || v.impact === "critical")
    .map((v) => `${v.id}: ${v.nodes.slice(0, 3).map((n) => n.target.join(" ")).join("; ")}`);
}

test("every page is built and answers 200", async ({ request }) => {
  const all = [...docRoutes, ...homeRoutes, ...topicRoutes, ...compareRoutes, ...indexRoutes, ...briefRoutes, ...pathRoutes, "/search/", "/en-001/evaluate/"];
  expect(new Set(all).size).toBe(all.length);
  for (const route of all) {
    const res = await request.get(route);
    expect(res.status(), route).toBe(200);
  }
});

for (const route of audited)
  for (const scheme of ["light", "dark"] as const)
    test(`${route} passes axe (${scheme})`, async ({ page }) => {
      const csp: string[] = [];
      page.on("console", (m) => {
        if (/Content Security Policy/i.test(m.text())) csp.push(m.text());
      });
      await open(page, route, scheme);
      await expect(page.locator("h1").first()).toBeVisible();
      expect(await axe(page)).toEqual([]);
      expect(csp).toEqual([]);
    });

test("a brief's html carries its locale; a document is English", async ({ page }) => {
  await page.goto(roleRoute("cy-gb", "chief-risk-officer"));
  await expect(page.locator("html")).toHaveAttribute("lang", "cy-GB");
  await expect(page.locator("html")).toHaveAttribute("dir", "ltr");
  await page.goto("/install/");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
});

test("the locale switcher opens the same brief in the chosen locale", async ({ page }) => {
  await open(page, roleRoute("en-gb", "chief-risk-officer"), "light");
  await page.getByRole("button", { name: "Language" }).click();
  await page.locator('.locale-picker-option[lang="cy-GB"], .locale-picker-option').filter({ hasText: /Cymraeg|Welsh/ }).first().click();
  await expect(page).toHaveURL(endsWith(roleRoute("cy-gb", "chief-risk-officer"), roleRoute("cy-001", "chief-risk-officer")));
  await expect(page.locator("html")).toHaveAttribute("lang", /^cy-/);
  await expect(page.locator("h1").first()).toContainText("Risg");
});

/** Choose a locale in the picker. The button's name is in the language the page is in now. */
async function chooseLocale(page: Page, current: string, option: RegExp) {
  await page.locator(".picker-bar").getByRole("button", { name: current }).click();
  await page.locator(".locale-picker-option").filter({ hasText: option }).first().click();
}

test("every language has every word, and no translation is left empty", () => {
  const keys = Object.keys(messages.en).sort();
  for (const lang of ["ar", "cy", "hi", "zh"] as const) {
    expect(Object.keys(messages[lang]).sort(), lang).toEqual(keys);
    for (const key of keys) expect(messages[lang][key as keyof typeof messages.en], `${lang} ${key}`).not.toBe("");
    for (const key of keys)
      expect(
        messages[lang][key as keyof typeof messages.en].match(/\{\w+\}/g)?.filter((v) => v !== "{n}").sort(),
        `${lang} ${key}`,
      ).toEqual(messages.en[key as keyof typeof messages.en].match(/\{\w+\}/g)?.filter((v) => v !== "{n}").sort());
  }
});

test("on a document the locale picker changes the site's words, stays put, and is remembered", async ({ page }) => {
  await open(page, "/readme/", "light");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  expect(page.url()).toMatch(/\/readme\/$/);
  await chooseLocale(page, "Language", /Cymraeg|Welsh/);
  await expect(page.getByRole("link", { name: "Nodweddion" }).first()).toBeVisible();
  await expect(page.locator("header")).toHaveAttribute("lang", /^cy/);
  await expect(page.locator("footer")).toContainText("Wedi'i adeiladu");
  await expect(page.locator(".english-only")).toContainText("Saesneg");
  // The document itself is still English, and says so.
  await expect(page).toHaveURL(/\/readme\/$/);
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await page.reload();
  await expect(page.getByRole("link", { name: "Nodweddion" }).first()).toBeVisible();
  await expect(page.locator(".picker-bar").getByRole("button", { name: "Thema" })).toBeVisible();
  await page.getByRole("link", { name: "Briffiau rôl" }).click();
  await expect(page).toHaveURL(endsWith(briefsRoute("cy-gb"), briefsRoute("cy-001")));

  await chooseLocale(page, "Iaith", /中文|Chinese/);
  await expect(page).toHaveURL(endsWith(briefsRoute("zh-cn"), briefsRoute("zh-001")));
  await expect(page.locator("h1").first()).toHaveText("角色简报");
  await expect(page.locator("html")).toHaveAttribute("lang", /^zh/);
});

test("a brief's page is prerendered with the site's words in its language", async ({ request }) => {
  const words = async (route: string) => (await request.get(route)).text();
  expect(await words(briefsRoute("cy-gb"))).toContain("Briffiau rôl");
  expect(await words(roleRoute("zh-cn", "chief-risk-officer"))).toContain("所有角色简报");
  expect(await words(briefsRoute("en-gb"))).toContain("Role briefs");
  expect(await words(briefsRoute("hi-in"))).toContain("भूमिका सारांश");
  expect(await words(briefsRoute("hi-in"))).toMatch(/<header[^>]*lang="hi-IN"/);
  expect(await words(briefsRoute("ar-001"))).toContain("موجزات الأدوار");
  expect(await words(briefsRoute("ar-001"))).toMatch(/<header[^>]*lang="ar-001"/);
});

test("a chosen language reaches the search page, and a word with no storage still works", async ({ page }) => {
  await open(page, "/", "light");
  await chooseLocale(page, "Language", /中文|Chinese/);
  await page.goto("/search/?zzzz-no-such-word");
  await expect(page.getByRole("status").filter({ hasText: "没有页面匹配" })).toBeVisible();
  await expect(page.locator("main [lang]").first()).toHaveAttribute("lang", /^zh/);
});

for (const route of ["/", "/install/", "/search/", briefsRoute("en-gb"), roleRoute("en-us", "chief-risk-officer")])
  test(`${route} has the full picker bar, in order`, async ({ page }) => {
    await open(page, route, "light");
    const buttons = page.locator(".picker-bar").getByRole("button");
    for (const name of PICKERS) await expect(page.locator(".picker-bar").getByRole("button", { name })).toBeVisible();
    const names = await buttons.evaluateAll((els) => els.map((e) => e.getAttribute("aria-label") ?? ""));
    expect(names.filter((n) => n !== "")).toEqual(PICKERS);
  });

test("the link picker goes to a page and marks the current one", async ({ page }) => {
  await open(page, "/install/", "light");
  await page.getByRole("button", { name: "Pages" }).click();
  await expect(page.locator(".link-picker-list [aria-current=page]")).toHaveText("Install");
  await page.locator(".link-picker-list").getByText("Specification").click();
  await expect(page).toHaveURL(/\/spec\/$/);
});

test("the search picker finds a document and a brief, by their words", async ({ page }) => {
  await open(page, "/", "light");
  await page.getByRole("button", { name: "Search this site" }).click();
  await page.getByRole("searchbox", { name: "Search terms" }).fill("Devaux DIPP");
  await page.getByRole("searchbox", { name: "Search terms" }).press("Enter");
  await expect(page).toHaveURL(/\/search\/\?Devaux%20DIPP$/);
  await expect(page.getByRole("status").filter({ hasText: /match/ })).toBeVisible();
  await expect(page.locator('.search-hits a[href$="/spec/"]').first()).toHaveAttribute("href", /\/spec\/$/);
  await page.locator('.search-hits a[href$="/spec/"]').first().click();
  await expect(page.locator("h1").first()).toContainText("Living Specification");

  // English search finds the English Chief Risk Officer brief in the active locale shard.
  await page.goto("/search/?Chief%20Risk%20Officer");
  await expect(page.locator('.search-hits li[lang^="en-"]').first()).toBeVisible();

  // Switching to Welsh loads the Welsh shard and finds Welsh briefs.
  await chooseLocale(page, "Language", /Cymraeg|Welsh/);
  await page.goto("/search/?Risg");
  await expect(page.locator('.search-hits li[lang^="cy-"]').first()).toBeVisible();
  await page.goto("/search/?zzzz-no-such-word");
  await expect(page.getByRole("status").filter({ hasText: /No page matches|Does dim tudalen/ })).toBeVisible();
  await page.goto("/search/?");
  await expect(page.getByRole("status").filter({ hasText: /Enter one or more words|Rhowch un neu ragor/ })).toBeVisible();
});

test("the search index is split per locale with every shard under 512 KB", async ({ request }) => {
  const manifestRes = await request.get("/search-index.json");
  expect(manifestRes.status()).toBe(200);
  const manifest = (await manifestRes.json()) as { site: string; locales: Record<string, string> };
  expect(manifest.site).toBe("/search-index-site.json");
  const siteRes = await request.get(manifest.site);
  expect(siteRes.status()).toBe(200);
  const siteBody = await siteRes.text();
  expect(Buffer.byteLength(siteBody)).toBeLessThan(512 * 1024);
  expect((JSON.parse(siteBody) as unknown[]).length).toBe(DOC_PAGES.length);
  for (const locale of BRIEF_LOCALES) {
    const path = manifest.locales[locale];
    expect(path, locale).toBe(`/${locale}/search-index.json`);
    const res = await request.get(path!);
    expect(res.status(), locale).toBe(200);
    const body = await res.text();
    expect(Buffer.byteLength(body), locale).toBeLessThan(512 * 1024);
    expect((JSON.parse(body) as unknown[]).length, locale).toBeGreaterThan(0);
  }
});

test("pages emit canonical links and valid Schema.org JSON-LD including FAQPage on /faq/", async ({ page }) => {
  for (const route of ["/", "/en-001/", "/install/", "/faq/", "/zh-cn/教程/"]) {
    await page.goto(route);
    const canonical = await page.locator('link[rel="canonical"]').getAttribute("href");
    expect(canonical, route).toBe(new URL(route, "https://project-portfolio-management.github.io").href);
    const raw = await page.locator('script[type="application/ld+json"]').textContent();
    expect(raw, route).toBeTruthy();
    const parsed = JSON.parse(raw!) as { "@context": string; "@graph": Record<string, unknown>[] };
    expect(parsed["@context"]).toBe("https://schema.org");
    const pageNode = parsed["@graph"].find((n) => n["@type"] === "WebPage" || n["@type"] === "FAQPage");
    expect(pageNode, route).toBeTruthy();
    expect(pageNode!.url, route).toBe(canonical);
    expect(pageNode!["@id"], route).toBe(canonical);
    if (route === "/faq/") {
      expect(pageNode!["@type"]).toBe("FAQPage");
      expect((pageNode!.mainEntity as unknown[]).length).toBeGreaterThanOrEqual(20);
    }
  }
});

test("the search page's own field searches again", async ({ page }) => {
  await page.goto("/search/?portfolio");
  await expect(page.locator(".search-hits li").first()).toBeVisible();
  await page.getByRole("searchbox", { name: /Search the documents/ }).fill("zzzz-no-such-word");
  await page.getByRole("searchbox", { name: /Search the documents/ }).press("Enter");
  await expect(page.getByRole("status").filter({ hasText: "No page matches" })).toBeVisible();
  await expect(page.locator(".search-hits")).toHaveCount(0);
});

test("every theme file the picker can ask for is built", async ({ request }) => {
  expect(THEMES.length).toBeGreaterThan(50);
  for (const theme of THEMES)
    expect((await request.get(`/assets/themes/${theme}.css`)).status(), theme).toBe(200);
});

test("choosing a theme applies it and it survives a reload", async ({ page }) => {
  await open(page, "/", "light");
  await page.getByRole("button", { name: "Theme" }).click();
  await page.locator(".theme-picker-option").filter({ hasText: /^Nord$/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "nord");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "nord");
});

// The site follows the browser's light/dark setting unless the reader picked a theme, which is kept in localStorage
// under `ppm-theme-choice` (src/lib/theme-choice.ts), as the UI does.
test("a picked theme is kept in localStorage, and picking the browser's own theme follows the browser again", async ({
  page,
}) => {
  await open(page, "/", "light");
  const pick = async (name: RegExp) => {
    await page.getByRole("button", { name: "Theme" }).click();
    await page.locator(".theme-picker-option").filter({ hasText: name }).click();
  };
  await pick(/^Nord$/);
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ppm-theme-choice"))).toBe("nord");
  expect(await page.evaluate(() => localStorage.getItem("lily-theme"))).toBeNull();
  await page.emulateMedia({ colorScheme: "dark" });
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "nord");
  await pick(/^Dark$/);
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ppm-theme-choice"))).toBeNull();
  await page.emulateMedia({ colorScheme: "light" });
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
});

test("with no choice, a later visit and a change while open both follow the browser", async ({ page }) => {
  await open(page, "/", "light");
  expect(await page.evaluate(() => localStorage.getItem("ppm-theme-choice"))).toBeNull();
  await page.emulateMedia({ colorScheme: "dark" });
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
});

test("a first visit stores nothing; a time zone and a text size the reader picks are kept and come back", async ({
  page,
  context,
  baseURL,
}) => {
  const elsewhere: string[] = [];
  page.on("request", (r) => {
    const url = new URL(r.url());
    if (/^https?:$/.test(url.protocol) && url.origin !== new URL(baseURL!).origin) elsewhere.push(r.url());
  });
  await open(page, "/", "light");
  const stored = () =>
    page.evaluate(() =>
      ["ppm-theme-choice", "lily-theme", "lily-locale", "lily-time-zone", "lily-text-size"].filter(
        (k) => localStorage.getItem(k) !== null,
      ),
    );
  expect(await stored()).toEqual([]);
  expect(await context.cookies()).toEqual([]);

  await page.getByRole("button", { name: "Time zone" }).click();
  await page.locator(".time-zone-picker-option").filter({ hasText: /Japan/ }).first().click();
  await page.getByRole("button", { name: "Text size" }).click();
  await page.locator(".text-size-picker-option").filter({ hasText: /^Larger$/ }).click();
  await expect.poll(stored).toEqual(["lily-time-zone", "lily-text-size"]);
  const zone = await page.evaluate(() => localStorage.getItem("lily-time-zone"));
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-time-zone", zone!);
  await expect(page.locator("html")).toHaveAttribute("data-text-size", "larger");
  expect(await context.cookies()).toEqual([]);
  // PRIVACY.md: everything the page loads comes from the site itself.
  expect(elsewhere).toEqual([]);
});

test("the privacy notice is a page, linked from every footer", async ({ page }) => {
  await open(page, "/", "light");
  await page.locator("footer").getByRole("link", { name: "Privacy" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Privacy notice for the documentation site");
  await expect(page.getByRole("cell", { name: "ppm-theme-choice" })).toBeVisible();
});

test("the old key moves across once: a stored light or dark was the picker's guess, any other theme was picked", async ({
  page,
}) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("seeded")) {
      sessionStorage.setItem("seeded", "1");
      localStorage.setItem("lily-theme", "light");
    }
  });
  await open(page, "/", "dark");
  expect(await page.evaluate(() => localStorage.getItem("lily-theme"))).toBeNull();
  expect(await page.evaluate(() => localStorage.getItem("ppm-theme-choice"))).toBeNull();

  await page.evaluate(() => localStorage.setItem("lily-theme", "nord"));
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "nord");
  expect(await page.evaluate(() => localStorage.getItem("ppm-theme-choice"))).toBe("nord");
  expect(await page.evaluate(() => localStorage.getItem("lily-theme"))).toBeNull();
});

test("the time zone picker records the choice on the page", async ({ page }) => {
  await open(page, "/", "light");
  await page.getByRole("button", { name: "Time zone" }).click();
  await page.locator(".time-zone-picker-option").filter({ hasText: /Japan/ }).first().click();
  await expect(page.locator("html")).toHaveAttribute("data-time-zone", /tokyo/i);
});

test("the share picker offers the destinations and copies the link", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await open(page, "/install/", "light");
  await page.evaluate(() => Object.defineProperty(navigator, "share", { value: undefined }));
  await page.getByRole("button", { name: "Share this page" }).click();
  const list = page.locator(".share-picker-list");
  for (const name of ["Email", "LinkedIn", "Reddit", "Bluesky", "Mastodon", "Copy link"])
    await expect(list.getByText(name)).toBeVisible();
  await list.getByText("Copy link").click();
  await expect(page.locator(".share-picker-status")).toHaveText("Link copied");
  expect(await page.evaluate(() => navigator.clipboard.readText())).toMatch(/\/install\/$/);
});

test("axe finds nothing serious with a picker's popup open, in each language", async ({ page }) => {
  for (const lang of ["Language", "Iaith"]) {
    await open(page, "/", "dark");
    if (lang === "Iaith") await chooseLocale(page, "Language", /Cymraeg|Welsh/);
    const names = lang === "Iaith" ? ["Tudalennau", "Thema", "Iaith", "Cylchfa amser", "Maint testun"] : PICKERS;
    for (const name of names) {
      await page.locator(".picker-bar").getByRole("button", { name }).click();
      // axe wants a scrolling list to be focusable from the page's tab order. These lists take focus themselves when
      // they open and move through their options with aria-activedescendant, which the next test proves for the longest.
      const results = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
        .disableRules(["scrollable-region-focusable"])
        .analyze();
      const serious = results.violations.filter((v) => v.impact === "serious" || v.impact === "critical");
      expect(serious.map((v) => v.id), name).toEqual([]);
      await page.keyboard.press("Escape");
    }
  }
});

test("the keyboard reaches the last of the 57 themes, scrolled into view", async ({ page }) => {
  await open(page, "/", "light");
  await page.locator(".theme-picker-button").focus();
  await page.keyboard.press("Enter");
  const list = page.locator(".theme-picker-list");
  await expect(list).toBeFocused();
  await page.keyboard.press("End");
  const last = THEMES.length - 1;
  await expect(list).toHaveAttribute("aria-activedescendant", new RegExp(`-${last}$`));
  await expect(page.locator(".theme-picker-option").last()).toBeInViewport();
});

test("every non-English locale's home page has a translated title and its own word for Translations", async ({ request }) => {
  const words: Record<string, string> = {
    ar: "الترجمات:", bn: "অনুবাদ:", cy: "Cyfieithiadau:", da: "Oversættelser:", de: "Übersetzungen:", es: "Traducciones:",
    fr: "Traductions\u00a0:", hi: "अनुवाद:", id: "Terjemahan:", it: "Traduzioni:", ja: "翻訳:", ko: "번역:", nl: "Vertalingen:",
    pt: "Traduções:", ru: "Переводы:", sv: "Översättningar:", sw: "Tafsiri:", ur: "تراجم:", vi: "Bản dịch:", zh: "翻译：",
  };
  for (const locale of BRIEF_LOCALES) {
    const [language] = locale.split("-");
    if (language === "en") continue;
    const html = await (await request.get(`/${locale}/`)).text();
    const title = /<title>([^<]*)<\/title>/.exec(html)?.[1] ?? "";
    expect(title, locale).not.toBe("");
    expect(title, locale).not.toContain("Project Portfolio Management");
    const word = locale === "zh-tw" ? "翻譯：" : words[language ?? ""];
    expect(html, locale).toContain(word ?? "?");
  }
});

test("every locale's home page has a translated hero and names the translations", async ({ request }) => {
  const heroes: Record<string, [string, string]> = {
    "en-001": ["Project Portfolio Management", "plans an organization funds"],
    "en-gb": ["Project Portfolio Management", "plans an organisation funds"],
    "cy-gb": ["Rheoli Portffolio Prosiectau", "Cofrestr o waith a ariennir"],
    "cy-001": ["Rheoli Portffolio Prosiectau", "Cofrestr o waith a ariennir"],
    "zh-cn": ["项目组合管理", "已出资工作的登记册"],
    "zh-001": ["项目组合管理", "已出资工作的登记册"],
    "ar-001": ["إدارة محافظ المشاريع", "سجل للأعمال المموَّلة"],
    "hi-in": ["परियोजना पोर्टफ़ोलियो प्रबंधन", "निधि-प्राप्त कार्य का एक रजिस्टर"],
    "hi-001": ["परियोजना पोर्टफ़ोलियो प्रबंधन", "निधि-प्राप्त कार्य का एक रजिस्टर"],
  };
  for (const [locale, [headline, sub]] of Object.entries(heroes)) {
    const html = await (await request.get(`/${locale}/`)).text();
    expect(html, locale).toMatch(new RegExp(`<h1[^>]*>${headline}</h1>`));
    expect(html, locale).toContain(sub);
    for (const name of ["English", "العربية", "Cymraeg", "हिन्दी", "中文"]) expect(html, locale).toContain(name);
  }
  expect(await (await request.get("/")).text()).toContain("Translations:");
  expect(await (await request.get("/cy-gb/")).text()).toContain("Cyfieithiadau:");
  expect(await (await request.get("/zh-cn/")).text()).toContain("翻译：");
  expect(await (await request.get("/ar-001/")).text()).toContain("الترجمات:");
  expect(await (await request.get("/hi-in/")).text()).toContain("अनुवाद:");
});

test("the wordmark and the draft notice follow the locale", async ({ page }) => {
  await open(page, "/cy-gb/", "light");
  await expect(page.locator(".brand")).toHaveText("Rheoli Portffolio Prosiectau");
  await expect(page.locator("footer .draft")).toContainText("drafft");
  await open(page, "/en-gb/", "light");
  await expect(page.locator(".brand")).toHaveText("Project Portfolio Management");
  await expect(page.locator("footer .draft")).toHaveCount(0);
});

test("the locale picker opens the same topic under its own slug, by peer id", async ({ page }) => {
  await open(page, "/en-001/features/", "light");
  await chooseLocale(page, "Language", /^Cymraeg - /);
  await expect(page).toHaveURL(/\/cy-gb\/nodweddion\/$/);
  await expect(page.locator("h1").first()).toHaveText("Nodweddion");
  await chooseLocale(page, "Iaith", /^中文 - /);
  await expect(page.locator("h1").first()).toHaveText("功能");
  expect(decodeURI(page.url())).toMatch(/\/zh-cn\/功能\/$/);
  await chooseLocale(page, "语言", /^हिन्दी - /);
  await expect(page.locator("h1").first()).toHaveText("सुविधाएँ");
  expect(decodeURI(page.url())).toMatch(/\/hi-in\/सुविधाएँ\/$/);
  await chooseLocale(page, "भाषा", /^العربية$/);
  await expect(page.locator("h1").first()).toHaveText("الميزات");
  expect(decodeURI(page.url())).toMatch(/\/ar-001\/الميزات\/$/);
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
});

test("the locale picker on / opens that locale's home page", async ({ page }) => {
  await open(page, "/", "light");
  await chooseLocale(page, "Language", /^中文$/);
  await expect(page).toHaveURL(/\/zh-001\/$/);
  await expect(page.locator("h1").first()).toHaveText("项目组合管理");
});

test("a home page's and a topic's source files follow the rule", () => {
  const root = "../locales";
  const peers = new Map<string, Set<string>>();
  const check = (dir: string, key: string) => {
    expect(lstatSync(`${dir}/index.md`).isFile(), dir).toBe(true);
    expect(readlinkSync(`${dir}/README.md`), dir).toBe("index.md");
    const id = readFileSync(`${dir}/.locale-peer-id`, "utf8");
    expect(id, dir).toMatch(/^[0-9a-f]{32}\n$/);
    peers.set(key, (peers.get(key) ?? new Set()).add(id));
  };
  for (const locale of HOME_LOCALES) {
    check(`${root}/${locale}`, "home");
    for (const key of TOPIC_KEYS) check(`${root}/${locale}/${pagePath(locale, "topics")}/${topicSlug(locale, key)}`, key);
  }
  for (const [key, ids] of peers) expect(ids.size, key).toBe(1);
  expect(new Set([...peers.values()].flatMap((ids) => [...ids])).size).toBe(peers.size);
  // cy-gb is copied to cy-001, hi-in to hi-001 and zh-cn to zh-001.
  for (const [from, to] of [["cy-gb", "cy-001"], ["hi-in", "hi-001"], ["zh-cn", "zh-001"]] as const) {
    expect(readFileSync(`${root}/${from}/index.md`, "utf8")).toBe(readFileSync(`${root}/${to}/index.md`, "utf8"));
    for (const key of TOPIC_KEYS) {
      const path = (l: string) => `${root}/${l}/${pagePath(l, "topics")}/${topicSlug(l, key)}/index.md`;
      expect(readFileSync(path(from), "utf8"), key).toBe(readFileSync(path(to), "utf8"));
    }
  }
  // Slugs are in the language, not merely English.
  for (const locale of ["ar-001", "cy-gb", "hi-in", "zh-cn"])
    for (const key of TOPIC_KEYS) expect(topicSlug(locale, key), key).not.toBe(key);
});

test("the English dialects spell as the rule asks", () => {
  const read = (l: string) =>
    [`../locales/${l}/index.md`, ...TOPIC_KEYS.map((k) => `../locales/${l}/${pagePath(l, "topics")}/${k}/index.md`)]
      .map((f) => readFileSync(f, "utf8"))
      .join("\n");
  expect(read("en-us")).not.toMatch(/organis|programme|licence|levelling/i);
  expect(read("en-gb")).not.toMatch(/organiz/i);
  expect(read("en-gb")).toMatch(/programme/);
  expect(read("en-gb-oxendict")).toMatch(/organization/);
  expect(read("en-gb-oxendict")).toMatch(/programme/);
});

test("the sitemap index lists one sitemap for each locale, and the sitemaps list every page, each within the limits", async ({ request }) => {
  const res = await request.get("/sitemap.xml");
  expect(res.status()).toBe(200);
  const index = await res.text();
  expect(index.startsWith("<?xml")).toBe(true);
  expect(index).toContain("<sitemapindex");
  const base = "https://project-portfolio-management.github.io";
  const listed = [...index.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1] ?? "");
  // one sitemap for each locale, named for it, and one for the pages that belong to no locale
  for (const locale of BRIEF_LOCALES) expect(listed, locale).toContain(`${base}/${locale}/sitemap.xml`);
  expect(listed).toContain(`${base}/sitemap-site.xml`);
  expect(listed.length).toBe(BRIEF_LOCALES.length + 1);

  let all = "";
  for (const loc of listed) {
    const r = await request.get(loc.slice(base.length));
    expect(r.status(), loc).toBe(200);
    const xml = await r.text();
    // the sitemaps.org limits: 50 000 addresses and 50 MB in one file
    expect(Buffer.byteLength(xml), loc).toBeLessThan(50 * 1024 * 1024);
    expect((xml.match(/<loc>/g) ?? []).length, loc).toBeLessThanOrEqual(50_000);
    all += xml;
  }
  for (const route of [...homeRoutes, ...topicRoutes, ...compareRoutes, ...docRoutes, ...indexRoutes, ...pathRoutes, "/search/"])
    expect(all, route).toContain(`<loc>${base}${encodeURI(route)}</loc>`);
  for (const route of briefRoutes.slice(0, 3)) expect(all, route).toContain(encodeURI(route));

  for (const locale of BRIEF_LOCALES) {
    const own = await (await request.get(`/${locale}/sitemap.xml`)).text();
    const urls = [...own.matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1] ?? "");
    expect(urls.length, locale).toBeGreaterThan(0);
    for (const url of urls) expect(url.startsWith(`${base}/${locale}/`), url).toBe(true);
  }
});

for (const name of PICKERS)
  test(`the ${name} button changes colour on hover, and its dropdown opens beneath it without moving the page`, async ({
    page,
  }) => {
    await open(page, "/", "light");
    const button = page.locator(".picker-bar").getByRole("button", { name });
    const looks = () =>
      button.evaluate((e) => {
        const c = getComputedStyle(e);
        return `${c.backgroundColor} ${c.color} ${c.borderColor} ${c.outlineColor}`;
      });
    await page.mouse.move(0, 0);
    const before = await looks();
    await button.hover();
    await expect.poll(looks).not.toBe(before);

    const main = page.locator("main");
    const top = (await main.boundingBox())?.y;
    await button.click();
    const box = await button.boundingBox();
    const popup = page.locator(".picker-bar [role=listbox]:visible, .picker-bar [role=menu]:visible, .picker-bar [role=search]:visible, .picker-bar ul:visible").first();
    await expect(popup).toBeVisible();
    const under = await popup.boundingBox();
    expect(under && box && under.y >= box.y + box.height - 1, name).toBe(true);
    expect((await main.boundingBox())?.y).toBe(top);
  });

test("a comparison page keeps the honest parts", async ({ page }) => {
  for (const product of COMPARE_PRODUCTS) {
    await page.goto(productRoute("en-001", product));
    const text = (await page.locator("main").innerText()).replace(/\s+/g, " ");
    expect(text, product).toMatch(/was not installed or run/);
    expect(text, product).toMatch(/is on the path to production page/);
    expect(text, product).not.toMatch(/production-ready|ready for (controlled )?deployment|unsupervised production/i);
    await expect(page.locator("main a", { hasText: "path to production" }).first()).toHaveAttribute(
      "href",
      /\/en-001\/path-to-production\/$/,
    );
    expect(text, product).toMatch(/not affiliated with or endorsed by/);
    expect(text, product).toMatch(/may be the better fit/);
  }
  await page.goto(productRoute("en-001", "trello"));
  await expect(page.locator("main")).toContainText("no Trello importer");
  await expect(page.locator("h1").first()).toContainText("Trello");
});

test("the comparisons page leads to every product, and the comparison list has them", async ({ page }) => {
  // A locale's comparisons page links to its own product pages, or to en-001's where the locale has none yet.
  for (const [route, locale] of [
    [compareRoute("en-001"), "en-001"],
    ["/en-001/comparisons/", "en-001"],
    ["/cy-gb/cymariaethau/", "cy-gb"],
    ["/zh-cn/比较/", "zh-cn"],
  ] as const) {
    await page.goto(route);
    for (const product of COMPARE_PRODUCTS) {
      const expected = hasPage(locale, `compare/${product}`) ? productRoute(locale, product) : productRoute("en-001", product);
      await expect(page.locator(`main a[href$="${encodeURI(expected)}"]`).first(), `${route} ${product}`).toBeVisible();
    }
  }
});

test("a Welsh reader who opens an English comparison gets the page, and the site's words, in English", async ({ page }) => {
  await open(page, "/readme/", "light");
  await chooseLocale(page, "Language", /Cymraeg/);
  await page.goto(productRoute("en-001", "jira"));
  await expect(page.locator("html")).toHaveAttribute("lang", "en-001");
  await expect(page.locator("h1").first()).toContainText("Jira");
});

test("the old /compare/ addresses send the reader on to the page under its locale", async ({ page }) => {
  await page.goto("/compare/");
  await expect(page).toHaveURL(new RegExp(`${compareRoute("en-001")}$`));
  await page.goto("/compare/asana/");
  await expect(page).toHaveURL(new RegExp(`${productRoute("en-001", "asana")}$`));
});

test("links between the site's own documents stay on the site; others go to the repository", async ({ page }) => {
  await page.goto("/docs/");
  const readme = page.locator("main a", { hasText: "README.md" }).first();
  await expect(readme).toHaveAttribute("href", /readme\/$/);
  const tasks = page.locator("main a", { hasText: "tasks.md" }).first();
  await expect(tasks).toHaveAttribute(
    "href",
    "https://github.com/project-portfolio-management/project-portfolio-management/blob/main/tasks.md",
  );
});

for (const route of ["/", "/readme/", briefsRoute("en-gb"), roleRoute("zh-cn", "chief-executive-officer")])
  for (const scheme of ["light", "dark"] as const)
    test(`${route} under dir=rtl mirrors without overflow and passes axe (${scheme})`, async ({ page }) => {
      await open(page, route, scheme);
      await page.evaluate(() => {
        document.documentElement.dir = "rtl";
        document.querySelector("header")?.setAttribute("dir", "rtl");
      });
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow).toBeLessThanOrEqual(0);
      // The brand sits at the inline start: on the right under rtl.
      const brand = await page.locator(".brand").boundingBox();
      const width = page.viewportSize()?.width ?? 0;
      expect(brand && brand.x + brand.width).toBeGreaterThan(width / 2);
      expect(await axe(page)).toEqual([]);
    });

// Arabic is right to left for real, not forced: from the prerendered HTML, before any script runs.
for (const route of ["/ar-001/", "/ar-001/المزايا/", briefsRoute("ar-001"), roleRoute("ar-001", "chief-risk-officer")])
  for (const scheme of ["light", "dark"] as const)
    test(`${route} is right to left (${scheme})`, async ({ page, request }) => {
      expect(await (await request.get(encodeURI(route))).text()).toMatch(/<html lang="ar-001" dir="rtl">/);
      await open(page, encodeURI(route), scheme);
      await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow).toBeLessThanOrEqual(0);
      const brand = await page.locator(".brand").boundingBox();
      const width = page.viewportSize()?.width ?? 0;
      expect(brand && brand.x + brand.width).toBeGreaterThan(width / 2);
      await expect(page.locator("footer .draft")).toContainText("مسودة آلية");
      expect(await axe(page)).toEqual([]);
    });

test("a reader who chooses Arabic on an English document gets Arabic words, right to left, around a left-to-right page", async ({
  page,
}) => {
  await open(page, "/readme/", "light");
  await chooseLocale(page, "Language", /^العربية$/);
  await expect(page.locator("header.site-header")).toHaveAttribute("dir", "rtl");
  await expect(page.locator("footer.site-footer")).toHaveAttribute("dir", "rtl");
  await expect(page.locator(".english-only")).toHaveAttribute("dir", "rtl");
  await expect(page.locator("html")).toHaveAttribute("dir", "ltr");
  await expect(page).toHaveURL(/\/readme\/$/);
});

test("security.txt follows RFC 9116 and is not close to expiring", async ({ request }) => {
  const response = await request.get("/.well-known/security.txt");
  expect(response.status()).toBe(200);
  expect(response.headers()["content-type"]).toContain("text/plain");
  const lines = (await response.text()).split("\n");
  const field = (name: string) => lines.filter((l) => l.startsWith(`${name}: `)).map((l) => l.slice(name.length + 2));
  const contact = field("Contact")[0] ?? "";
  expect(contact).toMatch(/^mailto:/);
  expect(readFileSync("../SECURITY.md", "utf8")).toContain(contact.replace("mailto:", ""));
  const expires = field("Expires");
  expect(expires.length, "exactly one Expires").toBe(1);
  const days = (Date.parse(expires[0] ?? "") - Date.now()) / 86_400_000;
  expect(days, "under a year away, as the RFC recommends").toBeLessThan(366);
  expect(days, "renew it: an expired file is worse than none").toBeGreaterThan(60);
});

// upload-pages-artifact leaves out dotfiles by default: the file would pass every test here and never reach the site.
test("the deploy keeps the .well-known directory", () => {
  expect(readFileSync(".github/workflows/deploy.yml", "utf8")).toContain("include-hidden-files: true");
});

test("at phone width no page scrolls sideways", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  for (const route of [...docRoutes, briefsRoute("en-gb"), roleRoute("hi-in", "chief-technology-officer"), "/search/?portfolio"]) {
    await page.goto(route);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, route).toBeLessThanOrEqual(0);
  }
});

test("no element carries a style attribute (the CSP allows only SvelteKit's announcer)", async ({ page }) => {
  for (const route of ["/", "/spec/", roleRoute("cy-001", "chief-legal-officer")]) {
    await open(page, route, "dark");
    const styled = await page.evaluate(() =>
      [...document.querySelectorAll("[style]")]
        .filter((e) => e.id !== "svelte-announcer")
        .map((e) => e.outerHTML.slice(0, 120)),
    );
    expect(styled, route).toEqual([]);
  }
});

/** The readiness items of a path-to-production page's Markdown: `- **Title** — NN%. Text`. */
function readinessItems(locale: string): { title: string; percent: number }[] {
  const md = readFileSync(`../locales/${locale}/${pagePath(locale, "path-to-production")}/index.md`, "utf8");
  return [...md.matchAll(/^- \*\*([^*]+)\*\* — (\d{1,3})%\. /gm)].map((m) => ({
    title: m[1] ?? "",
    percent: Number(m[2]),
  }));
}

test("every path-to-production page gives each item a slider that starts at its estimate", async ({ page }) => {
  const english = readinessItems("en-001");
  expect(english.length).toBeGreaterThan(5);
  for (const locale of PATH_LOCALES) {
    const items = readinessItems(locale);
    // Every locale lists the same items with the same estimates, in the same order.
    expect(items.map((i) => i.percent), locale).toEqual(english.map((i) => i.percent));
    await page.goto(pathRoute(locale));
    const sliders = page.locator("main input[type=range]");
    await expect(sliders, locale).toHaveCount(items.length);
    for (const [n, item] of items.entries()) {
      const slider = sliders.nth(n);
      await expect(slider).toHaveValue(String(item.percent));
      await expect(slider).toHaveAttribute("min", "0");
      await expect(slider).toHaveAttribute("max", "100");
      await expect(slider).toHaveAttribute("aria-label", new RegExp(`^${item.title.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}: `));
    }
  }
});

test("moving a readiness slider changes only the reader's figure, and it is not kept", async ({ page }) => {
  await open(page, "/en-001/path-to-production/", "light");
  const slider = page.getByRole("slider", { name: /^Accessibility: / });
  await expect(slider).toHaveValue("40");
  await slider.focus();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect(slider).toHaveValue("50");
  await expect(slider).toHaveAttribute("aria-valuetext", "50%");
  const item = page.locator(".readiness li").filter({ has: slider });
  await expect(item.locator("output")).toHaveText("50%");
  await expect(item.locator(".estimate")).toHaveText("Readiness estimate: 40%");
  await page.reload();
  await expect(page.getByRole("slider", { name: /^Accessibility: / })).toHaveValue("40");
});

test("the locale switcher opens the path to production in the chosen locale", async ({ page }) => {
  await open(page, "/en-gb/path-to-production/", "light");
  await chooseLocale(page, "Language", /中文/);
  await expect(page).toHaveURL(endsWith(pathRoute("zh-cn"), pathRoute("zh-001")));
  await expect(page.locator("h1").first()).toHaveText("通往生产之路");
  await expect(page.locator("main input[type=range]").first()).toHaveValue("0");
});

test("no page calls the software production-ready or not ready for production", () => {
  const docs = JSON.parse(readFileSync("src/content/docs.json", "utf8")) as { files: Record<string, string> };
  for (const [path, text] of Object.entries(docs.files)) {
    if (!path.startsWith("locales/")) continue;
    expect(text, path).not.toMatch(/production-ready|not ready for (unsupervised )?production|ready for controlled deployment/i);
  }
});

test("the path to production opens in German, Spanish and French, with their own lang", async ({ page }) => {
  // de-de is copied to de-001.
  expect(readFileSync("../locales/de-de/weg-in-den-produktivbetrieb/index.md", "utf8")).toBe(
    readFileSync("../locales/de-001/weg-in-den-produktivbetrieb/index.md", "utf8"),
  );
  for (const [locale, lang, heading] of [
    ["de-de", "de-DE", "Weg in den Produktivbetrieb"],
    ["es-001", "es-001", "Camino a producción"],
    ["fr-001", "fr-001", "Chemin vers la production"],
  ] as const) {
    await page.goto(pathRoute(locale));
    await expect(page.locator("html")).toHaveAttribute("lang", lang);
    await expect(page.locator("h1").first()).toHaveText(heading);
  }
  await open(page, "/en-001/path-to-production/", "light");
  await chooseLocale(page, "Language", /^Deutsch$/);
  await expect(page).toHaveURL(endsWith(pathRoute("de-001")));
  await expect(page.locator("h1").first()).toHaveText("Weg in den Produktivbetrieb");
});
