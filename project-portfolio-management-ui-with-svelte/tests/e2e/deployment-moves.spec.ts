// The deployment moves screen (EX-5), over stubbed API answers.
import { test, expect } from "./test";

const PID = "11111111-1111-4111-8111-111111111111";
const MOVES = {
  moves: [
    {
      pid: "mv1",
      plan_pid: PID,
      task_pid: "t1",
      from_start: "2026-11-02",
      to_start: "2026-11-16",
      reason: "Vendor late",
      requested_by: "ana",
      approver_ref: "role:Programme director",
      status: "requested",
      decided_by: null,
      decided_on: null,
      decision_reason: null,
      knock_on: [
        {
          task_pid: "t2",
          title: "Test",
          plan_pid: PID,
          other_deployment: false,
          moved: true,
          start_days: 10,
          finish_days: 10,
        },
      ],
      knock_on_cost: { labour: [{ currency: "GBP", delta_minor: 120000 }] },
    },
    {
      pid: "mv2",
      plan_pid: PID,
      task_pid: "t1",
      from_start: "2026-10-01",
      to_start: "2026-10-08",
      reason: "Earlier",
      requested_by: "ana",
      approver_ref: "role:Programme director",
      status: "refused",
      decided_by: "dir",
      decided_on: "2026-10-02T09:00:00Z",
      decision_reason: "Too late",
      knock_on: [],
      knock_on_cost: {
        labour: [],
        unrated_minutes_before: 0,
        unrated_minutes_after: 0,
        unplaced_minutes_before: 0,
        unplaced_minutes_after: 480,
      },
    },
  ],
  cost_by_requester: [
    {
      requested_by: "ana",
      requests: 2,
      knock_on_labour: [{ currency: "GBP", delta_minor: 120000 }],
    },
  ],
  note: "x",
};

test.describe("deployment moves", () => {
  let posted = "";
  let decided = "";
  test.beforeEach(async ({ page }) => {
    posted = decided = "";
    await page.route(`**/api/plans/${PID}/deployment-moves`, (r) => {
      if (r.request().method() === "POST") {
        posted = r.request().postData() ?? "";
        return r.fulfill({ json: {} });
      }
      return r.fulfill({ json: MOVES });
    });
    await page.route(
      `**/api/plans/${PID}/deployment-moves/mv1/decision`,
      (r) => {
        decided = r.request().postData() ?? "";
        return r.fulfill({ json: {} });
      },
    );
    await page.route(`**/api/plans/${PID}/tasks`, (r) =>
      r.fulfill({
        json: {
          tasks: [{ pid: "t1", title: "Build the interface", status: "todo" }],
          counts: {},
        },
      }),
    );
  });

  test("lists moves with the knock-on and cost, requests one and decides one", async ({
    page,
  }) => {
    await page.goto(`/en-001/plans/${PID}/deployment-moves`);
    await expect(
      page.getByRole("heading", { level: 1, name: "Deployment moves" }),
    ).toBeVisible();
    await expect(
      page.getByRole("row", {
        name: /Build the interface.*2 Nov 2026 → 16 Nov 2026.*waiting for the approver.*1 other tasks move; labour cost \+£1,200\.00/,
      }),
    ).toBeVisible();
    await expect(
      page.getByRole("row", { name: /refused.*dir on 2 Oct 2026: Too late/ }),
    ).toContainText("✖");
    // AU-170: a cost nobody could work out is not "no change".
    const refused = page.getByRole("row", { name: /refused/ });
    await expect(refused).toContainText(
      "labour cost not known, as some or all of the work could not be priced",
    );
    await expect(refused).toContainText("0 h before, 8 h after");
    await expect(refused).not.toContainText("no labour cost change");
    await page.getByLabel("New start").fill("2026-12-01");
    await page
      .getByLabel("Reason", { exact: true })
      .first()
      .fill("Customer asked");
    await page.getByRole("button", { name: "Request the move" }).click();
    await expect
      .poll(() => posted)
      .toBe(
        '{"task_pid":"t1","new_start":"2026-12-01","reason":"Customer asked"}',
      );
    await page.getByLabel("Reason for the decision").fill("Agreed");
    await page
      .getByRole("button", { name: "Approve the move of Build the interface" })
      .click();
    await expect
      .poll(() => decided)
      .toBe('{"decision":"approve","reason":"Agreed"}');
  });

  test("a cost with work left out is not a zero, nor a change without a warning (AU-170)", async ({
    page,
  }) => {
    const [first, second] = MOVES.moves;
    await page.route(`**/api/plans/${PID}/deployment-moves`, (r) =>
      r.fulfill({
        json: {
          ...MOVES,
          moves: [
            {
              ...first,
              requested_by: "ben",
              knock_on_cost: {
                labour: [{ currency: "GBP", delta_minor: 0 }],
                unrated_minutes_before: 480,
                unrated_minutes_after: 480,
              },
            },
            {
              ...second,
              knock_on_cost: {
                labour: [{ currency: "GBP", delta_minor: 50000 }],
                unrated_minutes_before: 480,
                unrated_minutes_after: 0,
              },
            },
          ],
          cost_by_requester: [
            {
              requested_by: "ana",
              requests: 1,
              knock_on_labour: [{ currency: "GBP", delta_minor: 50000 }],
            },
            {
              requested_by: "ben",
              requests: 1,
              knock_on_labour: [{ currency: "GBP", delta_minor: 0 }],
            },
          ],
        },
      }),
    );
    await page.goto(`/en-001/plans/${PID}/deployment-moves`);
    const unknown = "not known, as some or all of the work could not be priced";
    const waiting = page.getByRole("row", { name: /waiting for the approver/ });
    await expect(waiting).toContainText(`labour cost ${unknown}`);
    await expect(waiting).toContainText("8 h before, 8 h after");
    await expect(waiting).not.toContainText("£0.00");
    const rated = page.getByRole("row", { name: /refused/ });
    await expect(rated).toContainText("labour cost +£500.00");
    await expect(rated).toContainText("8 h before, 0 h after");
    await expect(rated).toContainText(
      "The work left out is not the same before and after",
    );
    await expect(
      page.getByRole("listitem").filter({ hasText: "ana:" }),
    ).toHaveText(
      "ana: 1 requests; labour +£500.00 ▲ Some of the work behind this could not be priced.",
    );
    await expect(
      page.getByRole("listitem").filter({ hasText: "ben:" }),
    ).toHaveText(`ben: 1 requests; labour ${unknown}`);
  });

  test("says that the cost is finance data to a reader without finance access", async ({
    page,
  }) => {
    const withheld = { available: false, reason: "no_finance_access" };
    await page.route(`**/api/plans/${PID}/deployment-moves`, (r) =>
      r.fulfill({
        json: {
          ...MOVES,
          cost_available: false,
          moves: MOVES.moves.map((m) => ({ ...m, knock_on_cost: withheld })),
          cost_by_requester: [
            { requested_by: "ana", requests: 2, knock_on_labour: [] },
          ],
        },
      }),
    );
    await page.goto(`/en-001/plans/${PID}/deployment-moves`);
    await expect(
      page.getByRole("row", { name: /waiting for the approver/ }),
    ).toContainText("1 other tasks move");
    await expect(
      page.getByText("Cost impact is finance data, so it is not shown to you."),
    ).toBeVisible();
    await expect(
      page.getByText(/move; labour cost|no labour cost/),
    ).toHaveCount(0);
  });

  test("reads in Welsh", async ({ page }) => {
    await page.goto(`/cy-001/plans/${PID}/deployment-moves`);
    await expect(
      page.getByRole("heading", { level: 1, name: "Symud lleoliadau" }),
    ).toBeVisible();
  });

  for (const locale of ["en-001", "cy-001", "zh-cn"]) {
    test(`passes axe in ${locale}`, async ({ page }) => {
      await page.goto(`/${locale}/plans/${PID}/deployment-moves`, {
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

// The chooser left out the state spelled "done", so a plan with its own states was offered its finished tasks.
test("a finished task is not offered, whatever its state is called", async ({
  page,
}) => {
  await page.route(`**/api/plans/${PID}/deployment-moves`, (r) =>
    r.fulfill({ json: MOVES }),
  );
  await page.route(`**/api/plans/${PID}/tasks`, (r) =>
    r.fulfill({
      json: {
        tasks: [
          { pid: "t0", title: "Launch", status: "live" },
          { pid: "t1", title: "Build the interface", status: "building" },
        ],
        counts: {},
      },
    }),
  );
  await page.route(`**/api/plans/${PID}/workflow`, (r) =>
    r.fulfill({
      json: {
        plan_pid: "p",
        applies_to: "task",
        source: "plan",
        constrained: false,
        workflow: {
          states: [
            ["ready", "Ready", "todo"],
            ["building", "Building", "active"],
            ["live", "Live", "done"],
          ].map(([key, label, category]) => ({
            key,
            label,
            category,
            labels: key === "live" ? { cy: "Yn fyw" } : {},
            wip_limit: null,
            is_initial: key === "ready",
            is_terminal: key === "live",
          })),
          transitions: [],
        },
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/deployment-moves`);
  const chooser = page.getByRole("combobox", { name: /^Task\b/ });
  await expect(chooser).toHaveValue("t1");
  await expect(chooser.getByRole("option")).toHaveText(["Build the interface"]);
});
