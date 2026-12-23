// Shared by the phone-viewport audit and the accessibility audit.
import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import type { Locator, Page } from "@playwright/test";

export const PID = "11111111-1111-4111-8111-111111111111";

const WORK_ITEM = {
  kind: "Project",
  name: "Website replatform",
  alternate_names: [],
  code: "WEB-42",
  status: "Active",
  goals: [],
  keywords: ["platform"],
  tags: [],
  identifiers: [],
  relationships: [],
  same_as: [],
  in_language: "en",
};

/** Stub `/api/plans*` (mirrors `smoke.spec.ts`) so `/plans` and
 *  `/plans/{pid}*` render their real, populated layout rather than an
 *  error banner — the only routes whose SVAR grid/Gantt this suite
 *  needs to see in its non-empty, real state. */
export async function stubPlansApi(page: Page) {
  await page.route("**/api/plans**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const method = req.method();
    const path = url.pathname.replace(/^\/api\/proxy/, "");

    if (path === "/api/plans" && method === "GET") {
      return route.fulfill({ json: [{ pid: PID, name: WORK_ITEM.name }] });
    }
    if (path.endsWith("/check-duplicates")) {
      return route.fulfill({ json: [] });
    }
    if (path === `/api/plans/${PID}` && method === "GET") {
      return route.fulfill({ json: WORK_ITEM });
    }
    if (path === `/api/plans/${PID}/schedule` && method === "GET") {
      return route.fulfill({
        json: {
          portfolio_pid: PID,
          items: [],
          edges: [],
          violations: [],
          critical_path: [],
          undated: [],
        },
      });
    }
    if (path === "/api/me/tasks" && method === "GET") {
      const empty = {
        overdue: [],
        today: [],
        this_week: [],
        later: [],
        undated: [],
      };
      return route.fulfill({
        json: {
          tz: "UTC",
          as_of: "2026-10-02T00:00:00Z",
          today: "2026-10-02",
          buckets: empty,
          counts: { overdue: 0, today: 0, this_week: 0, later: 0, undated: 0 },
          total: 0,
          omitted_unreadable: 0,
          truncated: false,
          reason: null,
        },
      });
    }
    return route.fulfill({ status: 404, json: { error: "unhandled in stub" } });
  });
}

function pages(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) pages(full, out);
    else if (name === "+page.svelte") out.push(full);
  }
  return out;
}

/**
 * Every real page route, **enumerated from `src/routes` when the suite runs**, so
 * a route nobody has heard of cannot go unaudited. `[pid]` is filled with the
 * fixture `PID`; `[locale]`-style prefixes do not exist (the locale is a URL
 * prefix handled by `reroute`, not a route directory).
 */
export const ROUTES: string[] = pages("src/routes")
  .map(
    (f) => f.slice("src/routes".length).replace(/\/\+page\.svelte$/, "") || "/",
  )
  .map((r) =>
    r
      .replace(/\[pid\]/g, PID)
      .replace(/\[tpid\]/g, "33333333-3333-4333-8333-333333333333"),
  )
  .sort();

/** The visible primary buttons on screen, by name (LT-12: there is at most one). */
export async function primaryButtons(page: Page): Promise<string[]> {
  return page
    .locator("button.primary:visible, a.primary:visible")
    .evaluateAll((els) => els.map((e) => (e.textContent ?? "").trim()));
}

/**
 * Wait until the theme's stylesheet applies (its base colour is defined on the root). The picker adds the stylesheet after
 * the page starts, and it sizes and places the header and the tables' buttons: measured or audited before it, a button is
 * the browser's bare 21px one.
 */
export async function themed(page: Page): Promise<void> {
  await page.waitForFunction(
    () =>
      getComputedStyle(document.documentElement)
        .getPropertyValue("--color-base-100")
        .trim() !== "",
  );
}

/**
 * Stop CSS transitions and animations so an accessibility audit reads the final colours: a
 * button that has just changed from primary to secondary is otherwise measured halfway
 * through its fade, which axe reports as a (false) colour-contrast failure about 1 run in 20.
 */
export async function settle(page: Page): Promise<void> {
  await themed(page);
  // A constructed stylesheet, not an injected <style> tag: the app's CSP (HD-4) forbids
  // inline style elements, and adopted stylesheets are exempt from it.
  await page.evaluate(() => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(
      "*, *::before, *::after { transition: none !important; animation: none !important; }",
    );
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  });
}

/**
 * No custom fields are declared (`GET /api/custom-fields` is empty), so a plan's or a task's values section has nothing
 * to show and makes no other call. For specs whose pages carry that section but are about something else; a route a
 * test adds afterwards still wins.
 */
export async function stubNoCustomFields(page: Page) {
  await page.route(/\/api\/custom-fields(\/values)?(\?.*)?$/, (route) => {
    const url = new URL(route.request().url());
    return url.pathname.endsWith("/values")
      ? route.fulfill({
          json: {
            subject_pid: url.searchParams.get("subject_pid"),
            values: {},
            missing_required: [],
          },
        })
      : route.fulfill({ json: [] });
  });
}

/**
 * Hold the first request that matches `url` until `release()`, then let it go on to the test's own stub. For a slow
 * answer that arrives after the reader has moved on (AU-179): `release()` returns once the page has had time to use it.
 * Call it after the stub, as the route added last is asked first.
 */
export async function holdFirst(page: Page, url: RegExp) {
  let free = () => {};
  const gate = new Promise<void>((resolve) => (free = resolve));
  let held = false;
  await page.route(url, async (route) => {
    if (held) return route.fallback();
    held = true;
    await gate;
    return route.fallback();
  });
  return {
    async release() {
      const answered = page.waitForResponse(url);
      free();
      await (await answered).finished();
      await page.evaluate(() => new Promise((done) => setTimeout(done, 100)));
    },
  };
}

/**
 * Press `save`, whose write goes to `url`, put `text` in `box` while it is on its way, and let the answer come (AU-180). Call it once
 * the page has read what it needs, as the first request to `url` is the one that waits.
 */
export const typeWhileSaving = (
  page: Page,
  url: RegExp,
  save: Locator,
  box: Locator,
  text: string,
) => whileSaving(page, url, save, () => box.fill(text));

/** As `typeWhileSaving`, for anything a reader does before the answer: closing the form and opening it again. */
export async function whileSaving(
  page: Page,
  url: RegExp,
  save: Locator,
  meanwhile: () => Promise<unknown>,
) {
  const held = await holdFirst(page, url);
  const sent = page.waitForRequest(
    (r) => url.test(r.url()) && r.method() !== "GET",
  );
  await save.click();
  await sent;
  await meanwhile();
  await held.release();
}

/** Press `save`, let its write be answered, and do `meanwhile` while the page is still reading `url` again after it (AU-180). */
export async function whileReadingAgain(
  page: Page,
  url: RegExp,
  save: Locator,
  meanwhile: () => Promise<unknown>,
) {
  const held = await holdFirst(page, url);
  const reading = page.waitForRequest(url);
  await save.click();
  await reading;
  await meanwhile();
  await held.release();
}
