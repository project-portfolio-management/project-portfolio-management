// AU-141: what the governance, board and work pages do with a value: an amount leaves a benefit's status alone, a benefit
// with no currency has a dash, "back" opens the plan, refused text stays, and a saved assignment shows what it changed.
import { test, expect, type Page } from "./test";
import { PID } from "./fixtures";

type Answer = { status?: number; json: unknown };

async function stub(
  page: Page,
  reads: Record<string, () => unknown>,
  write: (path: string, body: unknown) => Answer,
) {
  await page.route("**/api/proxy/api/**", (route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname
      .replace(/^\/api\/proxy\/api\//, "")
      .replace(`plans/${PID}/`, "");
    if (request.method() !== "GET")
      return route.fulfill(write(path, request.postDataJSON()));
    const read = reads[path];
    return read
      ? route.fulfill({ json: read() })
      : route.fulfill({ status: 404, json: { error: "unhandled in stub" } });
  });
}

const REFUSED: Answer = { status: 422, json: { code: "unprocessable" } };

test("an amount leaves a benefit's status alone; no currency is a dash; back opens the plan", async ({
  page,
}) => {
  const benefit = (pid: string, title: string, currency: string | null) => ({
    pid,
    title,
    category: "quality",
    currency,
    target_minor: null,
    realized_minor: 0,
    target_note: null,
    status: "missed",
    expected_on: null,
  });
  const sent: unknown[] = [];
  await stub(
    page,
    {
      governance: () => ({
        pid: PID,
        name: "Apollo",
        stage: null,
        next_gate: null,
        gate_reviews: 0,
        latest_review: null,
        risks: {
          open: 0,
          materialized: 0,
          max_exposure: null,
          total_exposure: 0,
        },
        budget: [],
      }),
      "gate-reviews": () => ({ stage: null, next_gate: null, reviews: [] }),
      "budget-lines": () => ({ lines: [], totals: [] }),
      benefits: () => ({
        benefits: [
          benefit("b1", "Fewer calls", "GBP"),
          benefit("b2", "Happier staff", null),
        ],
        totals: [],
      }),
      risks: () => [],
      objectives: () => [],
      milestones: () => [],
      allocations: () => [],
    },
    (_, body) => {
      sent.push(body);
      return { json: {} };
    },
  );
  await page.goto(`/en-001/plans/${PID}/governance`);
  const row = page.getByRole("row", { name: /Happier staff/ });
  await expect(row).toContainText("—");
  await expect(row).not.toContainText("null");
  await expect(row.locator('input[name="realize"]')).toHaveCount(0);
  const amount = page
    .getByRole("row", { name: /Fewer calls/ })
    .locator('input[name="realize"]');
  await amount.fill("a lot");
  await amount.press("Enter");
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(amount).toHaveValue("a lot");
  await amount.fill("12");
  await amount.press("Enter");
  await expect.poll(() => sent).toEqual([{ amount_minor: 1200 }]);
  await expect(amount).toHaveValue("");
  await expect(
    page.getByRole("link", { name: "back to the work item" }),
  ).toHaveAttribute("href", `/en-001/plans/${PID}`);
});

test("a task, a sprint and a note the service refused keep their text", async ({
  page,
}) => {
  const sprint = {
    pid: "s1",
    name: "Sprint one",
    starts_on: "2026-12-07",
    ends_on: "2026-12-18",
  };
  await stub(
    page,
    {
      tasks: () => ({ tasks: [], counts: {} }),
      sprints: () => [sprint],
      velocity: () => ({ sprints: [] }),
      standup: () => ({ tasks_created: [], tasks_moved: [], blocked_now: [] }),
      burndown: () => ({ sprint, total_tasks: 0, points: [] }),
      "sprints/s1/notes": () => [],
    },
    () => REFUSED,
  );
  await page.goto(`/en-001/plans/${PID}/board`);
  const refused = async (label: string, text: string) => {
    const box = page.getByLabel(label, { exact: true });
    await box.fill(text);
    const answer = page.waitForResponse((r) => r.status() === 422);
    await box.press("Enter");
    await answer;
    await expect(page.getByRole("alert").first()).toBeVisible();
    await expect(box).toHaveValue(text);
  };
  await page.getByLabel("Story points", { exact: true }).fill("3");
  await refused("New task title", "Order the racks");
  await expect(page.getByLabel("Story points", { exact: true })).toHaveValue(
    "3",
  );
  await page.getByLabel("Sprint start", { exact: true }).fill("2027-01-04");
  await page.getByLabel("Sprint end", { exact: true }).fill("2027-01-15");
  await refused("Sprint name", "Sprint two");
  await page.locator("select:has(option[value=s1])").first().selectOption("s1");
  await refused("Note body", "Shorter stand-ups");
});

test("a saved assignment shows what the rule changed, and another task keeps what is typed", async ({
  page,
}) => {
  let units = 100;
  const node = (pid: string, title: string, percent: number) => ({
    pid,
    title,
    status: "todo",
    duration_days: 5,
    units_percent: percent,
    work_minutes: 2400,
    scheduling_rule: "fixed_work",
    contour: "flat",
  });
  await stub(
    page,
    {
      cpm: () => ({
        nodes: [node("t1", "Build", units), node("t2", "Test", 100)],
      }),
      "work-profile": () => ({
        reason: "no_assignments",
        tasks: [],
        totals: { work_minutes: 0, buckets: null },
        unplaced: [],
      }),
    },
    () => {
      units = 50;
      return {
        json: {
          duration_days: 10,
          units_percent: 50,
          work_minutes: 2400,
          rule: "fixed_work",
          exact: true,
          derived: "units",
          capacity: { checked: false, reason: "no_assignee" },
          note: "",
        },
      };
    },
  );
  await page.goto(`/en-001/plans/${PID}/work`);
  const task = (name: string) =>
    page
      .getByRole("listitem")
      .filter({ has: page.getByRole("heading", { name }) });
  for (const name of ["Build", "Test"])
    await task(name).locator("summary").click();
  const change = (name: string) => task(name).locator("select").nth(1);
  await task("Test").getByRole("spinbutton").fill("30");
  await change("Build").selectOption("duration");
  await task("Build").getByRole("spinbutton").fill("10");
  await task("Build").locator('button[type="submit"]').click();
  await expect(task("Build").getByRole("status")).toBeVisible();
  await change("Build").selectOption("units");
  await expect(task("Build").getByRole("spinbutton")).toHaveValue("50");
  await expect(task("Test").getByRole("spinbutton")).toHaveValue("30");
});
