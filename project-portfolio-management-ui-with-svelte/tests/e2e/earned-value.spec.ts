// Earned value (CQ-24): the figures and their sentences, how percent complete is counted and
// changed, the snapshot button, and the states where there is nothing to show.
import { test, expect, type Page } from "./test";
import { whileReadingAgain } from "./fixtures";

const PID = "77777777-7777-4777-8777-777777777777";
const BLOCK = {
  currency: "GBP",
  baseline_version: 2,
  bac_minor: 10_000_000,
  pv_minor: 4_000_000,
  ev_minor: 3_000_000,
  ac_minor: 3_500_000,
  sv_minor: -1_000_000,
  cv_minor: -500_000,
  spi: { bp: 7500 },
  cpi: { bp: 8571 },
  earned_schedule_days: 20,
  actual_days: 28,
  spi_t: { bp: 7143 },
};
const EV = {
  plan_pid: PID,
  as_of: "2026-10-12",
  blocks: [BLOCK],
  note: "Figures are advisory.",
  percent_complete: {
    percent_bp: 3000,
    default_method: "zero_hundred",
    weighting: "equal",
    tasks_counted: 2,
    unweighted_tasks: [],
    manual_tasks: ["t2"],
    manual: true,
    tasks: [
      { pid: "t1", weight: 1, percent_bp: 0, method: "zero_hundred" },
      { pid: "t2", weight: 1, percent_bp: 6000, method: "manual" },
    ],
  },
};

const variant = (variant: string) => ({
  variant,
  formula: "NOT TRANSLATED",
  eac: { minor: 11_000_000 },
  etc: { minor: 7_500_000 },
  vac: { minor: -1_000_000 },
});
const FORECAST = {
  plan_pid: PID,
  as_of: "2026-10-12",
  forecasts: [
    {
      currency: "GBP",
      baseline_version: 2,
      spi: { bp: 7500, rag: "red" },
      cpi: { bp: 8571, rag: "amber" },
      variants: ["budget_rate", "cpi", "cpi_spi", "bottom_up"].map(variant),
      recommended: {
        variant: "cpi_spi",
        why: "NOT TRANSLATED",
        eac_minor: 11_000_000,
      },
      tcpi_to_budget: {
        tcpi: { bp: 10_769, needs_improved_efficiency: true },
        rag: "amber",
      },
      tcpi_to_recommended_eac: null,
      bac_minor: 10_000_000,
      ev_minor: 3_000_000,
      ac_minor: 3_500_000,
    },
  ],
};

async function stub(page: Page, ev: unknown = EV, forecast: unknown = {}) {
  const sent: Record<string, unknown> = {};
  const calls: string[] = [];
  await page.route(`**/api/plans/${PID}/**`, async (r) => {
    const req = r.request();
    const path = new URL(req.url()).pathname.replace(/^\/api\/proxy/, "");
    calls.push(`${req.method()} ${path}`);
    if (req.method() !== "GET") {
      sent[path] = req.postData() ? req.postDataJSON() : null;
      return r.fulfill({ json: {} });
    }
    if (path.endsWith("/earned-value")) return r.fulfill({ json: ev });
    if (path.endsWith("/earned-value/forecast"))
      return r.fulfill({ json: forecast });
    if (path.endsWith("/earned-value/series"))
      return r.fulfill({ json: { curves: [], note: "" } });
    if (path.endsWith("/earned-value/rollup"))
      return r.fulfill({ json: { currencies: [], plans_without_figures: 0 } });
    if (path.endsWith("/tasks"))
      return r.fulfill({
        json: {
          tasks: [
            { pid: "t1", title: "Design" },
            { pid: "t2", title: "Build" },
          ],
          total: 2,
        },
      });
    return r.fulfill({ status: 404, json: { error: "unhandled in stub" } });
  });
  return { sent, calls };
}

test.describe("earned value", () => {
  test("states the figures, and what each ratio means in words", async ({
    page,
  }) => {
    await stub(page);
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await expect(
      page.getByRole("heading", {
        level: 1,
        name: "Progress against budget (earned value)",
      }),
    ).toBeVisible();
    await expect(page.getByText("Measured as of 12 Oct 2026")).toBeVisible();
    await expect(page.getByRole("heading", { name: /^GBP/ })).toContainText(
      "baseline version 2",
    );
    const figures = page.getByRole("table", {
      name: "GBP earned value figures",
    });
    await expect(
      figures.getByRole("row", { name: /^Budget at completion/ }),
    ).toContainText("100,000");
    await expect(
      figures.getByRole("row", { name: /^Planned value/ }),
    ).toContainText("40,000");
    await expect(
      figures.getByRole("row", { name: /^Earned value/ }),
    ).toContainText("30,000");
    await expect(
      figures.getByRole("row", { name: /^Actual cost/ }),
    ).toContainText("35,000");
    await expect(page.getByText(/behind schedule/i).first()).toBeVisible();
    await expect(page.getByText(/over budget/i).first()).toBeVisible();
  });

  test("says how percent complete is counted, and flags a hand-entered percent", async ({
    page,
  }) => {
    await stub(page);
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await expect(
      page.getByRole("heading", { name: "30% complete" }),
    ).toBeVisible();
    await expect(
      page.getByRole("note").filter({ hasText: "Build" }),
    ).toBeVisible();
    await expect(
      page.getByRole("listitem").filter({ hasText: "Build: 60%" }),
    ).toContainText("manual");
    await expect(
      page.getByRole("listitem").filter({ hasText: "Design: 0%" }),
    ).toContainText("finished only");
  });

  test("names a currency whose figures cannot be worked out", async ({
    page,
  }) => {
    await stub(page, { ...EV, unreadable_currencies: ["USD"] });
    await page.route(`**/api/plans/${PID}/earned-value/rollup`, (r) =>
      r.fulfill({
        json: {
          currencies: [],
          plans_without_figures: 0,
          plans_with_a_currency_left_out: 2,
        },
      }),
    );
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await expect(
      page.getByRole("note").filter({
        hasText:
          "No figures could be worked out for USD, so it is not part of any figure above.",
      }),
    ).toBeVisible();
    await expect(
      page.getByRole("note").filter({
        hasText: "Plans with a currency left out of these totals: 2.",
      }),
    ).toBeVisible();
  });

  test("says why there is no SPI(t), and that a roll-up does not hold every plan (AU-171)", async ({
    page,
  }) => {
    const [block] = EV.blocks;
    await stub(page, {
      ...EV,
      blocks: [
        { ...block, spi_t: { bp: null, absent: "finish_date_unknown" } },
      ],
    });
    await page.route(`**/api/plans/${PID}/earned-value/rollup`, (r) =>
      r.fulfill({
        json: {
          currencies: [],
          plans_without_figures: 0,
          truncated: true,
          plans_not_counted: 1204,
        },
      }),
    );
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await expect(
      page.getByText(
        "Earned schedule: no ratio, no record says when the work was finished.",
      ),
    ).toBeVisible();
    await expect(
      page.getByRole("note").filter({
        hasText:
          "Plans past the limit of one roll-up, not in these totals: 1,204.",
      }),
    ).toBeVisible();
  });

  test("changing the plan's method sends it", async ({ page }) => {
    const s = await stub(page);
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await page.getByLabel(/^Count tasks/).selectOption("fifty_fifty");
    await expect
      .poll(() => s.sent[`/api/plans/${PID}/earned-value-settings`])
      .toEqual({ default_method: "fifty_fifty" });
  });

  test("a hand-entered percent needs a reason, and is sent with it", async ({
    page,
  }) => {
    const s = await stub(page);
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await page
      .getByRole("listitem")
      .filter({ hasText: "Design: 0%" })
      .getByRole("button", { name: "Change" })
      .click();
    await page.getByLabel(/^Method/).selectOption("manual");
    await page.getByLabel(/^Percent complete/).fill("40");
    await page.getByRole("button", { name: "Save", exact: true }).click();
    expect(
      Object.keys(s.sent).filter((k) => k.endsWith("/tasks/t1/percent")),
    ).toHaveLength(0);
    await page.getByLabel(/^Why/).fill("Half the screens are done");
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect
      .poll(
        () =>
          Object.entries(s.sent).find(([k]) => k.includes("/tasks/t1/"))?.[1],
      )
      .toMatchObject({
        method: "manual",
        percent: 40,
        note: "Half the screens are done",
      });
  });

  test("recording today's figures posts a snapshot and says so", async ({
    page,
  }) => {
    const s = await stub(page);
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await page
      .getByRole("button", { name: "Record today's figures now" })
      .click();
    await expect
      .poll(() => s.calls)
      .toContain(`POST /api/plans/${PID}/earned-value/snapshot`);
    await expect(
      page.getByRole("status").filter({ hasText: "Recorded" }),
    ).toBeVisible();
  });

  test("says how each forecast is worked and why one leads, in the reader's language (AU-195)", async ({
    page,
  }) => {
    await stub(page, EV, FORECAST);
    await page.goto(`/de-001/plans/${PID}/earned-value`);
    await expect(
      page.getByText(/steht vorn, weil der Terminplan hinter der gelben Linie/),
    ).toBeVisible();
    for (const words of [
      /Die bisherige Überschreitung ist einmalig/,
      /Die heutige Kosteneffizienz hält an/,
      /Kosten- und Termindruck halten beide an/,
      /eigene Schätzung des Plans/,
    ])
      await expect(page.getByRole("row", { name: words })).toBeVisible();
    await expect(page.getByText(/NOT TRANSLATED/)).toHaveCount(0);
  });

  test("a plan with no baseline says why there are no figures", async ({
    page,
  }) => {
    await stub(page, {
      plan_pid: PID,
      as_of: "2026-10-12",
      blocks: null,
      absent: "no_baseline",
      reason: "Take a cost baseline first.",
    });
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await expect(page.getByTestId("ev-absent")).toHaveText(
      "Take a cost baseline first.",
    );
  });

  test("says so when the figures cannot be loaded", async ({ page }) => {
    await page.route(`**/api/plans/${PID}/**`, (r) =>
      r.fulfill({ status: 500, json: { error: "boom" } }),
    );
    await page.goto(`/en-001/plans/${PID}/earned-value`);
    await expect(page.getByRole("alert")).toBeVisible();
  });

  test("passes axe with the figures shown", async ({ page }) => {
    await stub(page);
    await page.goto(`/en-001/plans/${PID}/earned-value`, {
      waitUntil: "networkidle",
    });
    await expect(
      page.getByRole("table", { name: "GBP earned value figures" }),
    ).toBeVisible();
    const { default: AxeBuilder } = await import("@axe-core/playwright");
    const r = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    expect(
      r.violations
        .filter((v) => v.impact === "serious" || v.impact === "critical")
        .map(
          (v) =>
            `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(" | ")}`,
        ),
    ).toEqual([]);
  });
});

// AU-180: every field is sent, so a form filled from the old figures would undo the save before.
test("a task's percent opened again while the figures are read again waits with its save, then shows what was saved", async ({
  page,
}) => {
  await stub(page);
  await page.goto(`/en-001/plans/${PID}/earned-value`);
  const open = page
    .getByRole("listitem")
    .filter({ hasText: "Design: 0%" })
    .getByRole("button", { name: "Change" });
  await open.click();
  const method = page.getByLabel(/^Method/);
  const percent = page.getByLabel(/^Percent complete/);
  await method.selectOption("manual");
  await percent.fill("40");
  await page.getByLabel(/^Why/).fill("Half the screens are done");
  const save = page.getByRole("button", { name: "Save", exact: true });
  await whileReadingAgain(page, /\/earned-value$/, save, async () => {
    await expect(method).toHaveCount(0);
    await open.click();
    await expect(method).toHaveValue("");
    await expect(save).toBeDisabled();
  });
  await expect(method).toHaveValue("manual");
  await expect(percent).toHaveValue("40");
  await expect(save).toBeEnabled();
});

test("Arabic budget bars start on the same side as the budget scale", async ({
  page,
}) => {
  await stub(page);
  await page.goto(`/ar-001/plans/${PID}/earned-value`);
  const bars = page.getByTestId("ev-bars");
  await expect(bars).toHaveCSS("direction", "rtl");
  const tracks = bars.locator(".track");
  await expect(tracks).toHaveCount(3);
  for (const track of await tracks.all()) {
    const bounds = await track.boundingBox();
    const fill = await track.locator(".fill").boundingBox();
    const limit = await track.locator(".bac").boundingBox();
    expect(fill!.x).toBeCloseTo(bounds!.x, 0);
    expect(fill!.x + fill!.width).toBeLessThan(limit!.x);
  }
});
