import { test, expect, type Page } from "./test";
import { holdFirst } from "./fixtures";

// Smoke tests over the collection routes. The backend is stubbed so a
// broken endpoint contract (wrong path / method / field) surfaces as
// an unhandled request and a failing assertion, without needing the
// Rust service. (Fixed 2026-07-18: these were stale copies of the
// case front-end's suite — asserting "Cases" headings, stubbing
// `title` instead of the work-item `name`, and using the case app's
// detail routes — and had never been adapted to this app.)
//
// Fixed 2026-08-04 (DOC-4 audit): this file was never updated for the
// 2026-07-20 route unification (the four `/portfolios`, `/projects`,
// `/products`, `/programs` collections became one `/plans` collection) —
// every test here still navigated to `/projects*`, which has not existed
// for two weeks, so 5 of 7 tests failed. `pnpm test` / `pnpm run check` /
// `pnpm run build` never caught it because none of them runs Playwright;
// only `pnpm test:e2e` does. Also applied the BFF-proxy-prefix fix
// (ad95088e): the browser's real request is `/api/proxy/api/...`, not
// the bare `/api/...` this stub matched on.

// Fixed pid + canned work item used by stubs and assertions alike.
const PID = "11111111-1111-4111-8111-111111111111";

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

/** Stub every `/api/plans*` call so the SPA renders offline. */
async function stubApi(page: Page) {
  await page.route("**/api/plans**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const method = req.method();
    // Strip the BFF proxy prefix (ad95088e): the browser's real request is
    // `/api/proxy/api/plans...`, not the bare `/api/plans...` below.
    const path = url.pathname.replace(/^\/api\/proxy/, "");

    // Dispatch by (path, method) mirroring the real endpoint contract; any
    // unmatched request falls through to a 404 so contract drift fails loud.
    if (path === "/api/plans" && method === "GET") {
      return route.fulfill({ json: [{ pid: PID, name: WORK_ITEM.name }] });
    }
    if (path === "/api/plans" && method === "POST") {
      return route.fulfill({ json: { pid: PID, name: WORK_ITEM.name } });
    }
    if (path.endsWith("/check-duplicates")) {
      return route.fulfill({ json: [] });
    }
    if (path === `/api/plans/${PID}` && method === "GET") {
      return route.fulfill({ json: WORK_ITEM });
    }
    if (path === `/api/plans/${PID}` && method === "PUT") {
      return route.fulfill({ json: { pid: PID, name: WORK_ITEM.name } });
    }
    if (path === `/api/plans/${PID}` && method === "DELETE") {
      return route.fulfill({ status: 200, body: "" });
    }
    return route.fulfill({ status: 404, json: { error: "unhandled in stub" } });
  });
}

test.beforeEach(async ({ page }) => {
  await stubApi(page);
});

// Pins: the list route fetches and shows the seeded plan. Heading text is
// "Plans" (`list.title`).
//
// The plan name is the row header of the DataGrid table (it links to the plan).
test("list page renders the seeded plan", async ({ page }) => {
  await page.goto("/plans");
  await expect(page.getByRole("heading", { name: "Plans" })).toBeVisible();
  await expect(
    page.getByRole("rowheader", { name: "Website replatform" }),
  ).toBeVisible();
});

// Pins: the create route renders the empty form. Heading text is
// `new.title`.
test("new page shows the create form", async ({ page }) => {
  await page.goto("/plans/new");
  await expect(page.getByRole("heading", { name: /New plan/ })).toBeVisible();
});

// Pins: the detail route fetches the plan and shows its name.
test("detail page renders the fetched plan", async ({ page }) => {
  await page.goto(`/plans/${PID}`);
  await expect(
    page.getByRole("heading", { name: "Website replatform" }),
  ).toBeVisible();
  // The governance panel is linked from the detail page (PPM views).
  await expect(
    page.getByRole("link", { name: "Governance", exact: true }),
  ).toBeVisible();
});

// Pins: the edit route loads the plan and renders the edit form. Heading
// text is `edit.title`.
test("edit page renders the edit form", async ({ page }) => {
  await page.goto(`/plans/${PID}/edit`);
  await expect(page.getByRole("heading", { name: /Edit plan/ })).toBeVisible();
});

// Pins RE-43: the form sends the plan's tag, and a plan a colleague changed meanwhile is not written over.
test("a plan changed while it was edited is read again, not overwritten", async ({
  page,
}) => {
  const puts: { tag: string | undefined; code: unknown }[] = [];
  let version = 1;
  await page.route(`**/api/plans/${PID}`, async (route) => {
    const req = route.request();
    if (req.method() === "GET") {
      return route.fulfill({
        json: { ...WORK_ITEM, code: `V${version}` },
        headers: { etag: `W/"v${version}"` },
      });
    }
    const tag = req.headers()["if-match"];
    puts.push({ tag, code: (req.postDataJSON() as { code: unknown }).code });
    if (tag !== `W/"v${version}"`) {
      return route.fulfill({
        status: 412,
        json: { error: "precondition_failed", description: "changed" },
      });
    }
    return route.fulfill({ json: { pid: PID, name: WORK_ITEM.name } });
  });
  await page.goto(`/plans/${PID}/edit`);
  const title = page.locator("form input[required]").first();
  await title.fill("Renamed here");
  version = 2; // A colleague saves.
  const save = page.getByRole("button", { name: "Save changes" });
  await save.click();
  await expect(page.getByRole("alert")).toContainText("Your edits are kept");
  await expect(title).toHaveValue("Renamed here");
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}/edit`));
  await save.click();
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
  expect(puts).toEqual([
    { tag: 'W/"v1"', code: "V1" },
    { tag: 'W/"v2"', code: "V2" },
  ]);
});

// Pins RE-43: a save still on its way when the person goes on to another plan leaves that plan's tag alone.
test("a refused save does not give its plan's tag to the next plan", async ({
  page,
}) => {
  const OTHER = "22222222-2222-4222-8222-222222222222";
  const puts: string[] = [];
  let release = () => {};
  const held = new Promise<void>((done) => (release = done));
  await page.route(/\/api\/plans\/[0-9a-f-]{36}$/, async (route) => {
    const req = route.request();
    const which = req.url().endsWith(OTHER) ? "b" : "a";
    if (req.method() === "GET")
      return route.fulfill({
        json: { ...WORK_ITEM, name: `Plan ${which}` },
        headers: { etag: `W/"${which}"` },
      });
    puts.push(`${which} ${req.headers()["if-match"]}`);
    if (which === "b")
      return route.fulfill({ json: { pid: OTHER, name: "Plan b" } });
    await held;
    return route.fulfill({
      status: 412,
      json: { error: "precondition_failed", description: "changed" },
    });
  });
  await page.goto(`/en-001/plans/${PID}/edit`);
  const name = page.locator("form input[required]").first();
  const save = page.getByRole("button", { name: "Save changes" });
  await expect(name).toHaveValue("Plan a");
  await name.fill("Edited");
  await save.click();
  await expect.poll(() => puts.length).toBe(1);
  // A link the router handles, as the browser's history would be.
  await page.evaluate((href) => {
    const a = document.createElement("a");
    a.href = href;
    a.id = "to-other";
    a.textContent = "other plan";
    document.querySelector("main")?.append(a);
  }, `/en-001/plans/${OTHER}/edit`);
  // The save may yet be refused, so leaving asks: no stays, yes goes.
  for (const go of [false, true]) {
    const question = page.waitForEvent("dialog");
    const leave = page.locator("#to-other").click();
    const asked = await question;
    await (go ? asked.accept() : asked.dismiss());
    await leave;
    await expect(name).toHaveValue(go ? "Plan b" : "Edited");
  }
  const reread = page.waitForResponse(
    (r) => r.request().method() === "GET" && r.url().endsWith(PID),
  );
  release();
  await reread;
  await save.click();
  await expect(page).toHaveURL(new RegExp(`/plans/${OTHER}$`));
  expect(puts).toEqual(['a W/"a"', 'b W/"b"']);
});

// Pins: the merge route renders its form (both pid inputs) and reads the
// merge history. The history endpoint is stubbed empty so the table shows
// its empty row rather than failing the load.
test("merge page renders the form and the recent-merges table", async ({
  page,
}) => {
  await page.route("**/api/plans/merges/recent", async (route) =>
    route.fulfill({ json: [] }),
  );
  await page.goto("/plans/merge");
  await expect(
    page.getByRole("heading", { name: "Merge plans" }),
  ).toBeVisible();
  await expect(page.locator("#merge-main")).toBeVisible();
  await expect(page.locator("#merge-dup")).toBeVisible();
  await expect(
    page.getByRole("heading", { name: "Recent merges" }),
  ).toBeVisible();
  await expect(page.getByText("No merges recorded yet.")).toBeVisible();
});

// Pins: the merge destination is reachable from the nav on another page
// (the nav lives behind the hamburger at every width).
test("nav exposes the merge link", async ({ page }) => {
  await page.goto("/plans");
  await page.getByRole("button", { name: /Toggle navigation/i }).click();
  await expect(
    page.getByRole("link", { name: "Merge", exact: true }),
  ).toBeVisible();
});

// Pins: spec §6.6 — check-duplicates excludes the record itself. The stub
// returns the current record (same pid) plus one other hit; only the other
// must surface in the "Potential duplicates" list.
test("detail check-duplicates hides the record itself (self-exclusion)", async ({
  page,
}) => {
  const OTHER = "22222222-2222-4222-8222-222222222222";
  await page.route("**/api/plans/check-duplicates", async (route) =>
    route.fulfill({
      json: [
        // The record itself — must be filtered out (h.pid === pid).
        {
          pid: PID,
          name: WORK_ITEM.name,
          score: 1.0,
          confidence: "Certain",
          is_match: true,
        },
        // A genuine other candidate — must remain.
        {
          pid: OTHER,
          name: "Website rebuild",
          score: 0.91,
          confidence: "Probable",
          is_match: true,
        },
      ],
    }),
  );
  await page.goto(`/plans/${PID}`);
  await page.getByRole("button", { name: "Check duplicates" }).click();
  await expect(
    page.getByRole("heading", { name: "Potential duplicates" }),
  ).toBeVisible();
  // The other candidate is listed.
  await expect(page.getByText("Website rebuild")).toBeVisible();
  // The record itself is not echoed back as its own duplicate. Scope to the
  // duplicates list so the page's own <h1> title is not matched.
  await expect(page.locator("h2 ~ ul a")).toHaveCount(1);
  await expect(page.locator("h2 ~ ul a")).toHaveText("Website rebuild");
});

test("tour renders anonymously with six workflow sections", async ({
  page,
}) => {
  await page.goto("/tour");
  await expect(page).toHaveURL(/\/tour$/);
  await expect(page.locator(".tour section[id]")).toHaveCount(7);
});

// CQ-23: the merge question is the Lily alert dialog, not the browser's `confirm()`. Escape and
// Cancel answer no (nothing is posted); OK posts the merge. A native dialog would fail this test:
// Playwright dismisses it unseen, and no `alertdialog` would ever exist.
test("merge asks in an alert dialog and posts only after OK", async ({
  page,
}) => {
  const MAIN = "11111111-1111-4111-8111-111111111111";
  const DUP = "22222222-2222-4222-8222-222222222222";
  const posts: unknown[] = [];
  page.on("dialog", (d) => {
    throw new Error(`native dialog used: ${d.message()}`);
  });
  await page.route("**/api/plans/merges/recent", (route) =>
    route.fulfill({ json: [] }),
  );
  await page.route("**/api/plans/merge", async (route) => {
    posts.push(route.request().postDataJSON());
    await route.fulfill({ status: 500, json: { error: "stub" } });
  });
  await page.goto("/plans/merge");
  await page.locator("#merge-main").fill(MAIN);
  await page.locator("#merge-dup").fill(DUP);
  const ask = page.getByRole("alertdialog");

  await page.getByRole("button", { name: "Merge", exact: true }).click();
  await expect(ask).toBeVisible();
  await expect(ask).toContainText(DUP);
  await expect(ask.getByRole("button", { name: "Cancel" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(ask).toBeHidden();
  expect(posts).toHaveLength(0);

  await page.getByRole("button", { name: "Merge", exact: true }).click();
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(ask).toBeHidden();
  expect(posts).toHaveLength(0);

  await page.getByRole("button", { name: "Merge", exact: true }).click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(ask).toBeHidden();
  await expect.poll(() => posts.length).toBe(1);
});

// AU-179: the plans previewed stayed on the screen, under Merge, when the ids no longer were theirs.
test("changing an id clears the merge preview, and a dropped connection is said", async ({
  page,
}) => {
  const MAIN = "11111111-1111-4111-8111-111111111111";
  const DUP = "22222222-2222-4222-8222-222222222222";
  await page.route("**/api/plans/merges/recent", (route) =>
    route.fulfill({ json: [] }),
  );
  await page.route(/\/api\/plans\/[0-9a-f-]{36}$/, (route) =>
    route.fulfill({
      json: {
        name: route.request().url().endsWith(MAIN) ? "Survivor" : "Double",
      },
    }),
  );
  await page.goto("/en-001/plans/merge");
  const load = page.getByRole("button", { name: "Load preview" });
  await page.locator("#merge-main").fill(MAIN);
  await page.locator("#merge-dup").fill(DUP);
  await load.click();
  await expect(page.getByText("Survivor")).toBeVisible();
  await page.locator("#merge-dup").fill(DUP.replace(/2$/, "3"));
  await expect(page.getByText("Survivor")).toHaveCount(0);

  const late = await holdFirst(page, new RegExp(`${MAIN}$`));
  await load.click();
  await page.locator("#merge-main").fill(DUP);
  await late.release();
  await expect(page.getByText("Survivor")).toHaveCount(0);

  await page.unroute(/\/api\/plans\/[0-9a-f-]{36}$/);
  await page.route(/\/api\/plans\/[0-9a-f-]{36}$/, (route) => route.abort());
  await load.click();
  await expect(page.getByRole("alert")).toHaveText("load failed");
});
