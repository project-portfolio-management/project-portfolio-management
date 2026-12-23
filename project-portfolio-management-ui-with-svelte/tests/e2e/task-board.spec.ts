// The plan's task board (/<locale>/plans/<pid>/board) on Lily's KanbanBoard, over stubbed API answers.
import { test, expect, type Page } from "./test";

const TASK = (
  pid: string,
  title: string,
  status: string,
  over: Record<string, unknown> = {},
) => ({
  pid,
  title,
  status,
  assignee_ref: "person:ada",
  points: 3,
  blocked_days: null,
  sprint_pid: null,
  ...over,
});
const TASKS = [
  TASK("t1", "Wire the API", "todo"),
  TASK("t2", "Survey the route", "in_progress", {
    points: null,
    assignee_ref: null,
  }),
  TASK("t3", "Fix the signal", "blocked", { blocked_days: 2 }),
];

async function stub(
  page: Page,
  moves: { url: string; body: string }[],
  fail = false,
) {
  await page.route(/\/api\/plans\/w-1\/tasks(\?.*)?$/, (r) =>
    r.fulfill({ json: { tasks: TASKS, truncated: false, total: 3 } }),
  );
  await page.route(/\/api\/plans\/w-1\/tasks\/[^/]+$/, (r) => {
    if (r.request().method() !== "PATCH") return r.fallback();
    moves.push({ url: r.request().url(), body: r.request().postData() ?? "" });
    return fail
      ? r.fulfill({ status: 409, json: { error: "x" } })
      : r.fulfill({ json: TASKS[0] });
  });
  await page.route("**/api/plans/w-1/sprints", (r) => r.fulfill({ json: [] }));
  await page.route("**/api/plans/w-1/standup", (r) =>
    r.fulfill({
      json: { tasks_created: [], tasks_moved: [], blocked_now: [] },
    }),
  );
  await page.route("**/api/plans/w-1/velocity", (r) =>
    r.fulfill({ json: { sprints: [], note: "" } }),
  );
}

test.describe("task board", () => {
  test("a stand-up of more than is read at once says so (AU-132)", async ({
    page,
  }) => {
    await stub(page, []);
    await page.route("**/api/plans/w-1/standup", (r) =>
      r.fulfill({
        json: {
          tasks_created: [{ at: "", task: "A", actor: null }],
          tasks_moved: [{ at: "", task: "B", actor: null, move: null }],
          blocked_now: [],
          truncated: true,
        },
      }),
    );
    await page.goto("/en-001/plans/w-1/board");
    await expect(page.getByTestId("standup")).toContainText(
      "More happened than is read at once: only the latest 2 events are counted.",
    );
  });

  test("shows a card's assignee and points as fields, and says a blocked task is blocked in words", async ({
    page,
  }) => {
    await stub(page, []);
    await page.goto("/en-001/plans/w-1/board");
    const board = page.getByTestId("task-board");
    for (const col of ["To do", "In progress", "In review", "Done", "Blocked"])
      await expect(
        board.getByRole("columnheader", { name: new RegExp(col) }),
      ).toBeVisible();
    await expect(board.getByText("Wire the API")).toBeVisible();
    await expect(board.getByText("person:ada").first()).toBeVisible();
    await expect(board.getByText("unassigned")).toBeVisible();
    await expect(board.getByText("blocked 2 calendar days")).toBeVisible();
  });

  test("moves a card from its menu and saves the status", async ({ page }) => {
    const moves: { url: string; body: string }[] = [];
    await stub(page, moves);
    await page.goto("/en-001/plans/w-1/board");
    await page.getByRole("button", { name: /^Move Wire the API/ }).click();
    await page.getByRole("option", { name: "In review" }).click();
    await expect.poll(() => moves.length).toBe(1);
    expect(moves[0]!.url).toContain("/api/plans/w-1/tasks/t1");
    expect(moves[0]!.body).toBe('{"status":"in_review"}');
  });

  test("puts the card back and says so when the service refuses the move", async ({
    page,
  }) => {
    await stub(page, [], true);
    await page.goto("/en-001/plans/w-1/board");
    await page.getByRole("button", { name: /^Move Wire the API/ }).click();
    await page.getByRole("option", { name: "Done" }).click();
    await expect(page.getByRole("alert")).toContainText(
      "Could not move the task",
    );
  });

  test("exports the board as CSV", async ({ page }) => {
    await stub(page, []);
    await page.goto("/en-001/plans/w-1/board");
    const download = page.waitForEvent("download");
    await page
      .getByTestId("task-board")
      .getByRole("button", { name: "CSV" })
      .click();
    expect((await download).suggestedFilename()).toBe("tasks.csv");
  });

  test.describe("on a plan with states of its own (AU-189)", () => {
    const state = (
      key: string,
      label: string,
      category: string,
      over: Record<string, unknown> = {},
    ) => ({
      key,
      label,
      category,
      wip_limit: null,
      is_initial: false,
      is_terminal: false,
      ...over,
    });
    const OWN = {
      plan_pid: "w-1",
      applies_to: "task",
      source: "plan",
      constrained: true,
      workflow: {
        states: [
          state("ready", "Ready", "todo", { is_initial: true }),
          state("building", "Building", "active", { wip_limit: 1 }),
          state("testing", "Testing", "active"),
          state("live", "Live", "done"),
        ],
        transitions: [
          { from: "ready", to: "building", roles: [] },
          { from: "ready", to: "testing", roles: [] },
          { from: "building", to: "testing", roles: [] },
          { from: "testing", to: "live", roles: [] },
        ],
      },
    };
    const OWN_TASKS = [
      TASK("t1", "Wire the API", "ready"),
      TASK("t2", "Survey the route", "building"),
      TASK("t3", "Fix the signal", "blocked"),
    ];
    async function stubOwn(
      page: Page,
      moves: { url: string; body: string }[] = [],
      tasks = OWN_TASKS,
    ) {
      await stub(page, moves);
      await page.route(/\/api\/plans\/w-1\/tasks(\?.*)?$/, (r) =>
        r.fulfill({ json: { tasks, truncated: false, total: tasks.length } }),
      );
      await page.route("**/api/plans/w-1/workflow", (r) =>
        r.fulfill({ json: OWN }),
      );
    }
    const headers = (page: Page) =>
      page.getByTestId("task-board").getByRole("columnheader");
    /** The column a card stands in, by its place in the row. */
    const columnOf = (page: Page, title: string) =>
      page
        .getByTestId("task-board")
        .getByRole("gridcell")
        .filter({ hasText: title })
        .evaluate((cell) => (cell as HTMLTableCellElement).cellIndex);

    test("the columns are the plan's states, and a task in another one stands in a column of its own", async ({
      page,
    }) => {
      await stubOwn(page);
      await page.goto("/en-001/plans/w-1/board");
      await expect(headers(page)).toHaveText([
        /^\s*Ready/,
        /^\s*Building/,
        /^\s*Testing/,
        /^\s*Live/,
        /^\s*Blocked\s+not in the plan's workflow/,
      ]);
      expect(await columnOf(page, "Wire the API")).toBe(0);
      expect(await columnOf(page, "Survey the route")).toBe(1);
      expect(await columnOf(page, "Fix the signal")).toBe(4);
    });

    test("a card moves only where the workflow and the limit let it, and the state is what is sent", async ({
      page,
    }) => {
      const moves: { url: string; body: string }[] = [];
      await stubOwn(page, moves);
      await page.goto("/en-001/plans/w-1/board");
      await expect(headers(page).nth(1)).toContainText("at most 1");
      await page.getByRole("button", { name: /^Move Wire the API/ }).click();
      const option = (name: string) => page.getByRole("option", { name });
      // Building holds its one task; Live and Blocked are not where the workflow lets it go.
      for (const name of ["Building", "Live", "Blocked"])
        await expect(option(name)).toHaveAttribute("aria-disabled", "true");
      await option("Testing").click();
      await expect
        .poll(() => moves.map((m) => m.body))
        .toEqual(['{"status":"testing"}']);
    });

    test("a card is dropped on a state, and not on one the workflow refuses", async ({
      page,
    }) => {
      const moves: { url: string; body: string }[] = [];
      await stubOwn(page, moves);
      await page.goto("/en-001/plans/w-1/board");
      const cells = page.getByTestId("task-board").getByRole("gridcell");
      const card = page.getByTestId("task-board").getByText("Survey the route");
      await card.dragTo(cells.nth(3));
      expect(moves).toEqual([]);
      await card.dragTo(cells.nth(2));
      await expect
        .poll(() => moves.map((m) => m.body))
        .toEqual(['{"status":"testing"}']);
    });

    test("a column over its limit says so", async ({ page }) => {
      await stubOwn(
        page,
        [],
        [
          TASK("t1", "Wire the API", "building"),
          TASK("t2", "Survey the route", "building"),
        ],
      );
      await page.goto("/en-001/plans/w-1/board");
      await expect(headers(page).nth(1)).toContainText("over the limit");
    });

    test("states that cannot be read are said to be the standard ones, and no task is put under another", async ({
      page,
    }) => {
      await stubOwn(page);
      await page.route("**/api/plans/w-1/workflow", (r) =>
        r.fulfill({ status: 500, json: { error: "x" } }),
      );
      await page.goto("/en-001/plans/w-1/board");
      await expect(page.getByTestId("states-unread")).toBeVisible();
      await expect(headers(page)).toHaveText([
        /^\s*To do/,
        /^\s*In progress/,
        /^\s*In review/,
        /^\s*Blocked/,
        /^\s*Done/,
        /^\s*ready/,
        /^\s*building/,
      ]);
    });
  });

  for (const locale of ["en-001", "cy-001"]) {
    test(`passes axe in ${locale}`, async ({ page }) => {
      await stub(page, []);
      await page.goto(`/${locale}/plans/w-1/board`, {
        waitUntil: "networkidle",
      });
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
  }
});
