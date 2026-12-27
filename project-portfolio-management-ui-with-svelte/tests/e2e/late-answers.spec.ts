// AU-140, AU-181: an answer that comes after the reader has moved on is dropped. Each test holds the first plan's or sprint's
// answer back, lets the second one's arrive, then lets the first go. The unit test `late-answers.test.ts` reads every
// component for the guard; these show that it works on pages where the wrong answer would stand under another name.
import { test, expect, type Page } from "./test";
import { holdFirst } from "./fixtures";

const PLANS = [
  { pid: "a", name: "Alpha", kind: "Project" },
  { pid: "b", name: "Beta", kind: "Project" },
];

/** Answer each path of the service with what `answers` gives it, and anything else with 404. */
async function stub(page: Page, answers: (path: string, url: URL) => unknown) {
  await page.route("**/api/proxy/api/**", (route) => {
    const url = new URL(route.request().url());
    const path = url.pathname.replace(/^\/api\/proxy/, "");
    const json = path === "/api/plans" ? PLANS : answers(path, url);
    return json === undefined
      ? route.fulfill({ status: 404, json: { error: "unhandled in stub" } })
      : route.fulfill({ json });
  });
}

test("the board shows the chosen sprint's notes, not those of the one left", async ({
  page,
}) => {
  const sprint = (pid: string, name: string) => ({
    pid,
    name,
    starts_on: "2026-12-07",
    ends_on: "2026-12-18",
  });
  await stub(page, (path, url) => {
    if (path === "/api/plans/a/tasks") return { tasks: [], counts: {} };
    if (path === "/api/plans/a/sprints")
      return [sprint("s1", "Sprint one"), sprint("s2", "Sprint two")];
    if (path === "/api/plans/a/velocity") return { sprints: [] };
    if (path === "/api/plans/a/standup")
      return { tasks_created: [], tasks_moved: [], blocked_now: [] };
    if (path === "/api/plans/a/burndown")
      return {
        sprint: sprint(url.searchParams.get("sprint")!, "x"),
        total_tasks: 0,
        points: [],
      };
    const notes = /sprints\/(s\d)\/notes$/.exec(path);
    if (notes)
      return [
        {
          pid: `n-${notes[1]}`,
          sprint_pid: notes[1],
          category: "action",
          body: `Note of ${notes[1]}`,
          task_pid: null,
        },
      ];
  });
  const late = await holdFirst(page, /sprints\/s1\/notes$/);
  await page.goto("/en-001/plans/a/board");
  const notes = page.getByTestId("sprint-notes");
  await page.locator("select:has(option[value=s2])").first().selectOption("s2");
  await expect(notes.getByText("Note of s2")).toBeVisible();
  await late.release();
  await expect(notes.getByText("Note of s2")).toBeVisible();
  await expect(notes.getByText("Note of s1")).toHaveCount(0);
});

async function stubSchedules(page: Page) {
  await stub(page, (path) => {
    const of = /^\/api\/plans\/(a|b)\/schedule$/.exec(path)?.[1];
    if (of)
      return {
        portfolio_pid: of,
        items: [
          {
            pid: `${of}1`,
            kind: "Project",
            name: `Work of ${of}`,
            stage: null,
            start: "2026-12-07",
            end: "2026-12-18",
            on_critical_path: false,
          },
        ],
        edges: [],
        violations: [],
        critical_path: [],
        undated: [],
      };
  });
}

test("a superseded schedule failure leaves the current request loading", async ({
  page,
}) => {
  await stubSchedules(page);
  const first = /plans\/a\/schedule$/;
  const second = /plans\/b\/schedule$/;
  await page.route(first, (route) =>
    route.fulfill({ status: 422, json: { error: "old plan" } }),
  );
  const old = await holdFirst(page, first);
  const current = await holdFirst(page, second);
  const started = page.waitForRequest(first);
  await page.goto("/en-001/gantt");
  await started;
  const changed = page.waitForRequest(second);
  await page.locator("main select").first().selectOption("b");
  await changed;
  await old.release();
  await expect(page.getByText("Loading…", { exact: true })).toBeVisible();
  await expect(page.locator("main [role=alert]")).toHaveCount(0);
  await current.release();
  await expect(
    page.getByTestId("ppm-gantt").getByRole("rowheader", { name: "Work of b" }),
  ).toBeVisible();
  await expect(page.locator("main [role=alert]")).toHaveCount(0);
});

test("the Gantt draws the chosen plan's schedule under its name", async ({
  page,
}) => {
  await stubSchedules(page);
  const late = await holdFirst(page, /plans\/a\/schedule$/);
  await page.goto("/en-001/gantt");
  await page.locator("main select").first().selectOption("b");
  const chart = page.getByTestId("ppm-gantt");
  await expect(
    chart.getByRole("rowheader", { name: "Work of b" }),
  ).toBeVisible();
  await late.release();
  await expect(
    chart.getByRole("rowheader", { name: "Work of b" }),
  ).toBeVisible();
});

test("the queue explains the plan that was opened last", async ({ page }) => {
  const row = (p: (typeof PLANS)[number], score: number) => ({
    ...p,
    stage: null,
    score,
    band: "high",
    coverage: 1,
    missing_evidence: [],
  });
  await stub(page, (path) => {
    if (path === "/api/prioritization")
      return {
        plans: PLANS.map((p, i) => row(p, 70 + i)),
        scored_of: 2,
        as_of: "2026-12-23",
      };
    const of = /^\/api\/plans\/(a|b)\/smart-score$/.exec(path)?.[1];
    if (of)
      return {
        pid: of,
        name: of,
        as_of: "2026-12-23",
        smart_score: {
          score: 70,
          band: "high",
          coverage: 1,
          missing_evidence: [],
          components: [
            {
              name: "roi",
              weight: 0.5,
              raw: 0.9,
              contribution: of === "a" ? 11 : 22,
            },
          ],
        },
      };
  });
  const late = await holdFirst(page, /plans\/a\/smart-score$/);
  await page.goto("/en-001/prioritization");
  await page
    .getByRole("row", { name: /Alpha/ })
    .getByRole("button", { name: "Explain" })
    .click();
  await page
    .getByRole("row", { name: /Beta/ })
    .getByRole("button", { name: "Explain" })
    .click();
  await expect(
    page.getByRole("heading", { level: 2, name: "Beta" }),
  ).toBeVisible();
  const contribution = page.getByText(/^22(\.0)?$/);
  await expect(contribution).toBeVisible();
  await late.release();
  await expect(contribution).toBeVisible();
});

test("funding lists the budget lines of the chosen plan", async ({ page }) => {
  await stub(page, (path) => {
    if (path === "/api/funding-sources") return { funding_sources: [] };
    const of = /^\/api\/plans\/(a|b)\/budget-lines$/.exec(path)?.[1];
    if (of)
      return {
        lines: [
          {
            pid: `l-${of}`,
            category: "capex",
            description: `Line of ${of}`,
            currency: "GBP",
            planned_minor: 100,
            actual_minor: 0,
            funding_source_pid: null,
          },
        ],
        totals: [],
      };
  });
  const late = await holdFirst(page, /plans\/a\/budget-lines$/);
  await page.goto("/en-001/funding");
  const plan = page.locator("select:has(option[value=a])").first();
  await plan.selectOption("a");
  await plan.selectOption("b");
  await expect(page.getByText("Line of b").first()).toBeVisible();
  await late.release();
  await expect(page.getByText("Line of b").first()).toBeVisible();
  await expect(page.getByText("Line of a")).toHaveCount(0);
});
