// AU-272: a read that failed is said, and never shows the page's "there is nothing" text instead. Each read is tried
// against a refused request (503) and a dropped connection, over a stubbed service.
import { test, expect, type Page, type Route } from "./test";
import { PID } from "./fixtures";

const FAILURES = [
  [
    "a 503",
    (r: Route) =>
      r.fulfill({ status: 503, json: { error: "service_unavailable" } }),
  ],
  ["a dropped connection", (r: Route) => r.abort("connectionreset")],
] as const;

/** Everything a test does not name is "not there", so no read of it reaches a server. */
const nothing = (page: Page) =>
  page.route("**/api/**", (r) =>
    r.fulfill({ status: 404, json: { error: "not_found" } }),
  );

const plansList = (page: Page) =>
  page.route(/\/api\/plans(\?.*)?$/, (r) =>
    r.fulfill({ json: [{ pid: "p1", name: "North Line", kind: "portfolio" }] }),
  );

const NODE = {
  pid: "t1",
  title: "Build",
  duration_days: 5,
  work_minutes: 2400,
  units_percent: 100,
  scheduling_rule: "fixed_units",
  contour: "flat",
};

for (const [how, fail] of FAILURES) {
  test(`the work page says that the work over time was not read, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await page.route(`**/api/plans/${PID}/cpm**`, (r) =>
      r.fulfill({ json: { nodes: [NODE] } }),
    );
    await page.route(`**/api/plans/${PID}/work-profile**`, (r) =>
      new URL(r.request().url()).searchParams.get("period") === "month"
        ? r.fulfill({
            json: {
              reason: "no_assignments",
              tasks: [],
              unplaced: [],
              totals: {},
            },
          })
        : fail(r),
    );
    await page.goto(`/en-001/plans/${PID}/work`);
    await expect(page.getByRole("heading", { name: "Build" })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveText(
      "Could not load the work profile",
    );
    // A later read that works takes the alert away.
    await page.getByLabel("Period").selectOption("month");
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test(`the work page does not call a plan it could not read empty, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await page.route(`**/api/plans/${PID}/cpm**`, fail);
    await page.goto(`/en-001/plans/${PID}/work`);
    await expect(page.getByRole("alert")).toHaveText("Could not load the plan");
    await expect(page.getByText("This plan has no scheduled")).toHaveCount(0);
  });

  test(`the ledger says that the cost codes were not read, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await plansList(page);
    await page.route("**/api/funding-allocations", (r) =>
      r.fulfill({ json: { allocations: [] } }),
    );
    await page.route("**/api/funding-sources", (r) =>
      r.fulfill({ json: { funding_sources: [] } }),
    );
    await page.route("**/api/cost-codes", fail);
    await page.goto("/en-001/ledger");
    const codes = page.locator('[aria-labelledby="lg-codes"]');
    await expect(codes.getByRole("alert")).toHaveText(
      "Could not load the ledger",
    );
    await expect(codes.getByText("No cost code is mapped yet")).toHaveCount(0);
  });

  test(`the ledger says that the sources and plans to choose from were not read, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await page.route(/\/api\/plans(\?.*)?$/, fail);
    await page.route("**/api/funding-allocations", (r) =>
      r.fulfill({ json: { allocations: [] } }),
    );
    await page.route("**/api/funding-sources", fail);
    await page.route("**/api/cost-codes", (r) =>
      r.fulfill({ json: { cost_codes: [] } }),
    );
    await page.goto("/en-001/ledger");
    await expect(
      page.locator('[aria-labelledby="lg-record"]').getByRole("alert"),
    ).toHaveText("Could not load the ledger");
    await expect(
      page.locator('[aria-labelledby="lg-lines"]').getByRole("alert"),
    ).toHaveText("Could not read the plans.");
    // Read and empty is still said.
    await expect(page.getByText("No cost code is mapped yet")).toBeVisible();
  });

  test(`the Gantt page does not say there are no plans when the list was not read, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await page.route(/\/api\/plans(\?.*)?$/, fail);
    await page.goto("/en-001/gantt");
    await expect(page.getByRole("alert")).toHaveText(
      "Could not read the plans.",
    );
    await expect(page.getByText("No plans yet.")).toHaveCount(0);
  });

  test(`the Gantt page does not say there are no plans when a schedule was not read, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await plansList(page);
    await page.route("**/api/plans/p1/schedule", fail);
    await page.goto("/en-001/gantt");
    await expect(page.getByRole("alert")).toHaveText(
      "Could not load the schedule",
    );
    await expect(page.getByText("No plans yet.")).toHaveCount(0);
  });

  test(`the critical chain page says that the buffers were not read, on ${how}`, async ({
    page,
  }) => {
    await nothing(page);
    await page.route(`**/api/plans/${PID}/critical-chain`, (r) =>
      r.fulfill({
        json: {
          state: "no_critical_chain",
          reason: "no_scheduled_tasks",
          critical_path: { tasks: [] },
        },
      }),
    );
    await page.route(`**/api/plans/${PID}/critical-chain-buffers`, fail);
    await page.goto(`/en-001/plans/${PID}/critical-chain`);
    await expect(
      page.getByRole("alert").filter({ hasText: "buffer management" }),
    ).toHaveText("Could not load buffer management");
  });
}

test("the Gantt page lists undated work, and does not say there are no plans", async ({
  page,
}) => {
  await nothing(page);
  await plansList(page);
  await page.route("**/api/plans/p1/schedule", (r) =>
    r.fulfill({
      json: {
        portfolio_pid: "p1",
        items: [
          {
            pid: "d",
            kind: "project",
            name: "Training",
            stage: null,
            start: null,
            end: null,
            on_critical_path: false,
          },
        ],
        edges: [],
        violations: [],
        critical_path: [],
        undated: ["d"],
      },
    }),
  );
  await page.goto("/en-001/gantt");
  await expect(page.getByText("Training")).toBeVisible();
  await expect(page.getByText("undated:")).toBeVisible();
  await expect(page.getByText("No plans yet.")).toHaveCount(0);
});
