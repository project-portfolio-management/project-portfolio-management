// AU-144: what a first visit downloads and shows. An English page does not download another language; a Welsh one
// downloads Welsh, shows nothing in English while it is on its way, and gives the title to share in Welsh.
import { test, expect, type Page } from "./test";
import { settle, stubPlansApi } from "./fixtures";
import { PAGES_CY } from "../../src/lib/i18n-pages.cy";
import { PAGES_DE } from "../../src/lib/i18n-pages.de";
import { PAGES_EN } from "../../src/lib/i18n-pages";

// A sentence of the page text with no letter or mark a minifier would write another way.
const PROBE = "p.plans.pid.earned_value.rollup_left_out" as const;

// A script may still be on its way when a test ends: its handler ends first, or its error is counted against the next test.
test.afterEach(({ page }) => page.unrouteAll({ behavior: "wait" }));

/** Every script the page downloads that holds the text; each such script waits `delay` ms on its way. */
async function scriptsHolding(page: Page, text: string, delay = 0) {
  const found: string[] = [];
  await page.route("**/_app/immutable/**/*.js", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    if (body.includes(text)) {
      found.push(route.request().url());
      await new Promise((done) => setTimeout(done, delay));
    }
    await route.fulfill({ response, body });
  });
  return found;
}

test("an English page downloads English and no other language", async ({
  page,
}) => {
  await stubPlansApi(page);
  const welsh = await scriptsHolding(page, PAGES_CY[PROBE]);
  await page.goto("/en-001/plans");
  await settle(page);
  await expect(page.locator("h1").first()).toBeVisible();
  expect(welsh).toEqual([]);
});

for (const [locale, pages] of [
  ["cy-001", PAGES_CY],
  ["de-001", PAGES_DE],
] as const)
  test(`a first visit in ${locale} shows no English while the language is on its way`, async ({
    page,
  }) => {
    await stubPlansApi(page);
    const downloaded = await scriptsHolding(page, pages[PROBE], 700);
    // Every text the page puts on the screen, from the first one.
    await page.addInitScript(() => {
      const seen = new Set<string>();
      (window as unknown as { seen: Set<string> }).seen = seen;
      new MutationObserver(() => {
        for (const h of document.querySelectorAll(
          "title, h1, h2, p, label, button, th",
        ))
          seen.add(h.textContent?.trim() ?? "");
      }).observe(document, {
        childList: true,
        subtree: true,
        characterData: true,
      });
    });
    await page.goto(`/${locale}/plans`);
    await settle(page);
    await expect(page.locator("h1").first()).toBeVisible();
    expect(downloaded).toHaveLength(1);
    const seen = await page.evaluate(() => [
      ...(window as unknown as { seen: Set<string> }).seen,
    ]);
    expect(seen.length).toBeGreaterThan(0);
    expect(seen).toContain(pages["p.plans.plans_main_x"]);
    const own = new Set<string>(Object.values(pages));
    const english = new Set<string>(Object.values(PAGES_EN));
    expect(seen.filter((s) => english.has(s) && !own.has(s))).toEqual([]);
  });

test("when the language cannot be downloaded the page still works, in English where the text is missing", async ({
  page,
}) => {
  await stubPlansApi(page);
  await page.route("**/_app/immutable/**/*.js", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    if (body.includes(PAGES_CY[PROBE])) return route.abort();
    await route.fulfill({ response, body });
  });
  await page.goto("/cy-001/plans");
  await settle(page);
  await expect(page.getByText("Internal Error")).toHaveCount(0);
  // The interface's own words are always there; the page text reads English.
  await expect(page.locator("h1")).toHaveText("Cynlluniau");
  await expect(
    page.getByRole("link", { name: PAGES_EN["p.layout.display"] }),
  ).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("lang", "cy-001");
});

// The title to share comes from the page's own load: in the browser (`/plans`), or on the server (`/tour`).
for (const [path, key] of [
  ["/plans", "p.plans.plans_main_x"],
  ["/tour", "p.tour.tour_main_x_plans"],
] as const)
  for (const [locale, pages] of [
    ["cy-001", PAGES_CY],
    ["de-001", PAGES_DE],
  ] as const)
    test(`the title to share is in the reader's language on a first visit: /${locale}${path}`, async ({
      page,
    }) => {
      await stubPlansApi(page);
      await page.goto(`/${locale}${path}`);
      await settle(page);
      await page.locator(".share-picker-button").click();
      await expect(page.locator('a[href^="mailto:"]').first()).toHaveAttribute(
        "href",
        new RegExp(`subject=${encodeURIComponent(pages[key])}&`),
      );
    });
