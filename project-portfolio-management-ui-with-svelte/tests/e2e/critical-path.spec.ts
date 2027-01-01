// The critical path (CQ-24): the schedule as a table with its float in words, the chains, a task
// left unscheduled and why, the editor and what it says moved, and the baselines note.
import { test, expect, type Page } from "./test";
import { whileReadingAgain, whileSaving } from "./fixtures";

const PID = "66666666-6666-4666-8666-666666666666";
const node = (pid: string, title: string, over: Record<string, unknown>) => ({
  pid,
  title,
  status: "todo",
  early_start: "2026-10-05",
  early_finish: "2026-10-09",
  late_start: "2026-10-05",
  late_finish: "2026-10-09",
  total_float: 0,
  free_float: 0,
  critical: true,
  near_critical: false,
  planned_start: "2026-10-05",
  duration_days: 5,
  pushed_days: 0,
  constraint: null,
  constraint_date: null,
  deadline: null,
  hard_conflict: false,
  calendar: "plan",
  ...over,
});
/** A task left unscheduled, with what is stored for it (AU-162). */
const unscheduled = (
  pid: string,
  title: string,
  reason: string,
  over: Record<string, unknown>,
) => ({
  pid,
  title,
  reason,
  planned_start: null,
  duration_days: null,
  duration_optimistic_days: null,
  duration_pessimistic_days: null,
  constraint: null,
  constraint_date: null,
  deadline: null,
  ...over,
});
const CPM = {
  plan_pid: PID,
  calendar: "default",
  calendar_conflicts: [],
  project_finish: "2026-10-16",
  nodes: [
    node("c1", "Design", {}),
    node("c2", "Build", {
      early_start: "2026-10-12",
      early_finish: "2026-10-16",
      late_start: "2026-10-12",
      late_finish: "2026-10-16",
    }),
    node("c3", "Write docs", {
      critical: false,
      total_float: 6,
      free_float: 6,
      early_start: "2026-10-05",
      early_finish: "2026-10-07",
      late_start: "2026-10-13",
      late_finish: "2026-10-15",
    }),
  ],
  edges: [
    {
      pid: "e1",
      predecessor_pid: "c1",
      successor_pid: "c2",
      kind: "fs",
      lag_days: 0,
    },
  ],
  unscheduled: [unscheduled("c4", "Train staff", "no_duration", {})],
  ignored_edges: [],
  critical_chains: [["c1", "c2"]],
  chains_truncated: false,
};

async function stub(page: Page, cpm: unknown = CPM) {
  const puts: Record<string, unknown> = {};
  await page.route(`**/api/plans/${PID}/**`, async (r) => {
    const req = r.request();
    const path = new URL(req.url()).pathname.replace(/^\/api\/proxy/, "");
    if (req.method() === "PUT") {
      puts[path] = req.postDataJSON();
      return r.fulfill({
        json: {
          task: { pid: "c4" },
          moved: [{ pid: "c2", moved: "both", start_days: 2, finish_days: 2 }],
          note: null,
        },
      });
    }
    if (path.endsWith("/cpm")) return r.fulfill({ json: cpm });
    if (path.endsWith("/schedule-baselines")) return r.fulfill({ json: [] });
    if (path.endsWith("/schedule-variance"))
      return r.fulfill({
        json: {
          baseline: null,
          reason: "no_baseline",
          note: "none",
          variance: null,
        },
      });
    return r.fulfill({ status: 404, json: { error: "unhandled in stub" } });
  });
  return puts;
}

test.describe("critical path", () => {
  test("the table says in words which tasks are critical and how much float the others have", async ({
    page,
  }) => {
    await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await expect(
      page.getByRole("heading", { level: 1, name: "Critical path" }),
    ).toBeVisible();
    await expect(page.getByText("Finishes 16 Oct 2026.")).toBeVisible();
    await page.getByRole("button", { name: "Table", exact: true }).click();
    await expect(page.getByRole("row", { name: /^Design/ })).toContainText(
      "On the critical path: any slip moves the finish",
    );
    await expect(
      page.getByRole("row", { name: /^Write docs/ }),
    ).not.toContainText("On the critical path");
    await expect(
      page.getByRole("row", {
        name: /^Write docs\s+5 Oct 2026\s+7 Oct 2026\s+6\s+6/,
      }),
    ).toBeVisible();
    await expect(
      page.getByRole("heading", { name: "Critical chains", exact: true }),
    ).toBeVisible();
    await expect(page.getByText("Design → Build")).toBeVisible();
    await expect(
      page.getByText("No baseline yet, so nothing can be said about slip."),
    ).toBeVisible();
  });

  test("a task that cannot be scheduled is listed with the reason, and opens the editor", async ({
    page,
  }) => {
    const puts = await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await expect(
      page.getByRole("heading", { name: "Not scheduled" }),
    ).toBeVisible();
    await page.getByRole("button", { name: "Train staff" }).click();
    await expect(
      page.getByRole("heading", { name: "Train staff" }),
    ).toBeVisible();
    await page.getByLabel(/^Planned start/).fill("2026-10-19");
    await page.getByLabel(/^Duration/).fill("3");
    await page.getByRole("button", { name: "Save schedule" }).click();
    await expect
      .poll(() => puts[`/api/plans/${PID}/tasks/c4/schedule`])
      .toMatchObject({
        start_date: "2026-10-19",
        duration_days: 3,
        constraint_kind: null,
        deadline: null,
      });
    await expect(page.getByTestId("moved")).toContainText("Saved. Moved:");
    await expect(page.getByTestId("moved")).toContainText("Build");
  });

  // AU-162: the form was blank for an unscheduled task, so giving it a duration erased the rest.
  test("a task that is not scheduled shows what is stored, and a save keeps it", async ({
    page,
  }) => {
    const puts = await stub(page, {
      ...CPM,
      unscheduled: [
        unscheduled("c5", "Sign the lease", "no_duration", {
          planned_start: "2026-11-02",
          constraint: "snet",
          constraint_date: "2026-11-03",
          deadline: "2026-11-30",
        }),
        unscheduled("c6", "Fit out", "no_anchor", {
          duration_days: 10,
          duration_optimistic_days: 8,
        }),
      ],
    });
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await page.getByRole("button", { name: "Sign the lease" }).click();
    await expect(page.getByLabel(/^Planned start/)).toHaveValue("2026-11-02");
    await expect(page.getByLabel(/^Constraint(?! date)/)).toHaveValue("snet");
    await expect(page.getByLabel(/^Constraint date/)).toHaveValue("2026-11-03");
    await expect(page.getByLabel(/^Deadline/)).toHaveValue("2026-11-30");
    await page.getByLabel(/^Duration/).fill("5");
    await page.getByRole("button", { name: "Save schedule" }).click();
    await expect
      .poll(() => puts[`/api/plans/${PID}/tasks/c5/schedule`])
      .toEqual({
        start_date: "2026-11-02",
        duration_days: 5,
        constraint_kind: "snet",
        constraint_date: "2026-11-03",
        deadline: "2026-11-30",
        reason: null,
      });

    // The range needs a duration, which this one has though it is not scheduled.
    await page.getByRole("button", { name: "Fit out" }).click();
    await expect(page.getByLabel(/^Duration/)).toHaveValue("10");
    await expect(page.getByLabel(/^Optimistic/)).toHaveValue("8");
    await page.getByLabel(/^Pessimistic/).fill("15");
    await page.getByRole("button", { name: "Save range" }).click();
    await expect
      .poll(() => puts[`/api/plans/${PID}/tasks/c6/estimate`])
      .toEqual({ optimistic_days: 8, pessimistic_days: 15 });
  });

  test("a service that does not say what is stored gets no save that would erase it", async ({
    page,
  }) => {
    const puts = await stub(page, {
      ...CPM,
      unscheduled: [{ pid: "c4", title: "Train staff", reason: "no_duration" }],
    });
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await page.getByRole("button", { name: "Train staff" }).click();
    await expect(page.getByTestId("fields-unknown")).toContainText(
      "The service did not say what is stored for this task.",
    );
    await expect(page.getByLabel(/^Duration/)).toBeDisabled();
    await expect(
      page.getByRole("button", { name: "Save schedule" }),
    ).toBeDisabled();
    await expect(
      page.getByRole("button", { name: "Save range" }),
    ).toBeDisabled();
    // A scheduled task is still edited.
    await page
      .getByRole("button", { name: /Design/ })
      .first()
      .click();
    await expect(page.getByTestId("fields-unknown")).toHaveCount(0);
    await expect(page.getByLabel(/^Duration/)).toBeEnabled();
    expect(Object.keys(puts)).toHaveLength(0);
  });

  // A linked plan's task is in this network but not under this plan: saving it here answers 404.
  test("a task of another plan cannot be changed here, scheduled or not, and the page says why", async ({
    page,
  }) => {
    const puts = await stub(page, {
      ...CPM,
      nodes: [
        ...CPM.nodes,
        node("x1", "Lay the cable", {
          external: true,
          plan_pid: "p2",
          plan_name: "Network",
        }),
      ],
      unscheduled: [
        unscheduled("x2", "Test the cable", "no_duration", { external: true }),
      ],
    });
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    for (const title of ["Lay the cable", "Test the cable"]) {
      await page.getByRole("button", { name: title }).first().click();
      await expect(
        page.getByRole("heading", { name: title, level: 2 }),
      ).toBeVisible();
      await expect(page.getByTestId("external-task")).toHaveText(
        "This task belongs to another plan, so it cannot be changed here. Open that plan to change it.",
      );
      for (const save of ["Save schedule", "Save range"])
        await expect(page.getByRole("button", { name: save })).toBeDisabled();
    }
    await page
      .getByRole("button", { name: /Design/ })
      .first()
      .click();
    await expect(page.getByTestId("external-task")).toHaveCount(0);
    await expect(
      page.getByRole("button", { name: "Save schedule" }),
    ).toBeEnabled();
    expect(Object.keys(puts)).toHaveLength(0);
  });

  // AU-163: an emptied number box holds nothing, not 0 days, which would make the task a milestone.
  test("a duration that is emptied is cleared, and a 0 is kept", async ({
    page,
  }) => {
    const puts = await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await page
      .getByRole("button", { name: /Design/ })
      .first()
      .click();
    const duration = page.getByLabel(/^Duration/);
    await expect(duration).toHaveValue("5");
    await duration.fill("");
    await page.getByRole("button", { name: "Save schedule" }).click();
    const path = `/api/plans/${PID}/tasks/c1/schedule`;
    await expect
      .poll(() => puts[path])
      .toMatchObject({ start_date: "2026-10-05", duration_days: null });
    await duration.fill("0");
    await page.getByRole("button", { name: "Save schedule" }).click();
    await expect.poll(() => puts[path]).toMatchObject({ duration_days: 0 });
    await page.getByLabel(/^Optimistic/).fill("4");
    await page.getByLabel(/^Optimistic/).fill("");
    await page.getByRole("button", { name: "Save range" }).click();
    await expect
      .poll(() => puts[`/api/plans/${PID}/tasks/c1/estimate`])
      .toEqual({ optimistic_days: null, pessimistic_days: null });
  });

  test("an emptied near-critical limit is left out of the request", async ({
    page,
  }) => {
    await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    const near = page.locator("input.short");
    await expect(near).toHaveValue("5");
    const asked = page.waitForRequest(/\/cpm(\?|$)/);
    await near.fill("");
    await near.blur();
    expect(new URL((await asked).url()).search).toBe("");
  });

  test("a hard constraint will not save without its date and a reason", async ({
    page,
  }) => {
    const puts = await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await page.getByRole("button", { name: "Train staff" }).click();
    await page.getByLabel(/^Constraint(?! date)/).selectOption("mso");
    await expect(page.getByLabel(/^Constraint date/)).toBeVisible();
    await expect(page.getByLabel(/^Reason/)).toBeVisible();
    await page.getByLabel(/^Constraint date/).fill("2026-10-20");
    await page.getByRole("button", { name: "Save schedule" }).click();
    expect(Object.keys(puts)).toHaveLength(0);
    await page.getByLabel(/^Reason/).fill("Contract date");
    await page.getByRole("button", { name: "Save schedule" }).click();
    await expect
      .poll(() => puts[`/api/plans/${PID}/tasks/c4/schedule`])
      .toMatchObject({
        constraint_kind: "mso",
        constraint_date: "2026-10-20",
        reason: "Contract date",
      });
  });

  test("an estimate range with the optimistic above the likely is refused before it is sent", async ({
    page,
  }) => {
    const puts = await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await page.getByRole("button", { name: "Train staff" }).click();
    await page.getByLabel(/^Optimistic/).fill("9");
    await page.getByLabel(/^Pessimistic/).fill("2");
    await page.getByRole("button", { name: "Save range" }).click();
    await expect(page.getByRole("alert").first()).toBeVisible();
    expect(Object.keys(puts)).toHaveLength(0);
  });

  test("says when nothing is scheduled, and when the schedule cannot be loaded", async ({
    page,
  }) => {
    await stub(page, {
      ...CPM,
      nodes: [],
      edges: [],
      unscheduled: [],
      critical_chains: [],
      project_finish: null,
    });
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await expect(page.getByText("Nothing is scheduled yet.")).toBeVisible();
    await page.unrouteAll();
    await page.route(`**/api/plans/${PID}/**`, (r) =>
      r.fulfill({ status: 500, json: { error: "boom" } }),
    );
    await page.goto(`/en-001/plans/${PID}/critical-path`);
    await expect(page.getByRole("alert")).toBeVisible();
  });

  test("passes axe with the schedule shown as a table", async ({ page }) => {
    await stub(page);
    await page.goto(`/en-001/plans/${PID}/critical-path`, {
      waitUntil: "networkidle",
    });
    await page.getByRole("button", { name: "Table", exact: true }).click();
    await expect(page.getByTestId("cpm-table")).toBeVisible();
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

// AU-180: both forms send every field, so an old one would undo the save before.
test("a task left and chosen again before its save is answered shows what was saved", async ({
  page,
}) => {
  const puts = await stub(page);
  await page.goto(`/en-001/plans/${PID}/critical-path`);
  const task = page.getByRole("button", { name: "Train staff" });
  await task.click();
  const duration = page.getByLabel(/^Duration/);
  await duration.fill("3");
  const save = page.getByRole("button", { name: "Save schedule" });
  await whileSaving(page, /\/tasks\/c4\/schedule$/, save, async () => {
    await page
      .getByRole("button", { name: /Design/ })
      .first()
      .click();
    await expect(duration).toHaveValue("5");
    await task.click();
    await expect(duration).toHaveValue("");
    await page.getByLabel(/^Planned start/).fill("2026-10-19");
  });
  await expect(duration).toHaveValue("3");
  await save.click();
  await expect
    .poll(() => puts[`/api/plans/${PID}/tasks/c4/schedule`])
    .toMatchObject({ duration_days: 3, start_date: "2026-10-19" });
});

test("a task chosen again while the schedule is read again waits with both saves, then shows the range that was saved", async ({
  page,
}) => {
  await stub(page);
  await page.goto(`/en-001/plans/${PID}/critical-path`);
  const task = page.getByRole("button", { name: /Design/ }).first();
  await task.click();
  const shortest = page.getByLabel(/^Optimistic/);
  const longest = page.getByLabel(/^Pessimistic/);
  await shortest.fill("3");
  await longest.fill("8");
  const save = page.getByRole("button", { name: "Save range" });
  await whileReadingAgain(page, /\/cpm(\?.*)?$/, save, async () => {
    await page.getByRole("button", { name: "Train staff" }).click();
    await task.click();
    await expect(shortest).toHaveValue("");
    await expect(save).toBeDisabled();
    await expect(
      page.getByRole("button", { name: "Save schedule" }),
    ).toBeDisabled();
  });
  await expect(shortest).toHaveValue("3");
  await expect(longest).toHaveValue("8");
  await expect(save).toBeEnabled();
});

test("Arabic network labels start inside their task boxes", async ({
  page,
}) => {
  await stub(page, {
    ...CPM,
    nodes: [node("c1", "تصميم", {}), ...CPM.nodes.slice(1)],
  });
  await page.goto(`/ar-001/plans/${PID}/critical-path`);
  await page.getByRole("button", { name: "الشبكة", exact: true }).click();
  const diagram = page.getByTestId("network-diagram");
  await expect(diagram).toHaveCSS("direction", "ltr");
  await expect(page.locator(".net > details")).toHaveCSS("direction", "rtl");
  const nodes = diagram.locator(".node");
  await expect(nodes).toHaveCount(3);
  for (const node of await nodes.all()) {
    const box = await node.locator("rect").boundingBox();
    const labels = node.locator("text");
    await expect(labels).toHaveCount(2);
    for (const label of await labels.all()) {
      const text = await label.boundingBox();
      expect(text!.x).toBeGreaterThan(box!.x);
      expect(text!.x + text!.width).toBeLessThanOrEqual(box!.x + box!.width);
    }
  }
});
