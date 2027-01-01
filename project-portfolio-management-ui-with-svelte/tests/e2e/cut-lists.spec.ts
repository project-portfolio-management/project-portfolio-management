// AU-183 in a real browser, over a stubbed service: a list or a chooser the service cut says where it stops, and a whole
// one says nothing.
import { test, expect, type Page } from "./test";
import { PID, settle, stubPlansApi } from "./fixtures";

const many = <T>(n: number, one: (i: number) => T) =>
  Array.from({ length: n }, (_, i) => one(i));
const stops = (page: Page) => page.getByTestId("list-stops");

const idea = (i: number) => ({
  pid: `i${i}`,
  title: `Idea ${i}`,
  pitch: null,
  votes: 1,
  status: "open",
});

for (const [count, said] of [
  [200, true],
  [199, false],
] as const)
  test(`the idea board with ${count} ideas ${said ? "says" : "does not say"} that the list stops`, async ({
    page,
  }) => {
    await page.route("**/api/ideas*", (r) =>
      r.fulfill({ json: many(count, idea) }),
    );
    await page.goto("/en-001/ideas");
    await expect(page.getByText(`Idea ${count - 1}`)).toBeVisible();
    if (said)
      await expect(stops(page)).toHaveText(
        "The list stops at 200. There may be more.",
      );
    else await expect(stops(page)).toHaveCount(0);
  });

test("the email deliveries are asked for up to the most there is, and say where they stop", async ({
  page,
}) => {
  const asked: string[] = [];
  await page.route("**/api/email-deliveries**", (r) => {
    asked.push(new URL(r.request().url()).search);
    return r.fulfill({
      json: {
        deliveries: many(500, (i) => ({
          pid: `d${i}`,
          kind: "sink",
          subject_ref: "s1",
          recipient: `r${i}@example.test`,
          subject: "Weekly pack",
          status: "sent",
          attempts: 1,
          last_error: null,
          sender: "smtp",
          next_attempt_at: null,
          sent_at: "2026-10-12T09:00:00Z",
        })),
        counts: { retry: 0, sent: 900, failed: 0 },
      },
    });
  });
  await page.goto("/en-001/email-deliveries");
  await expect(stops(page)).toContainText("stops at 500");
  expect(asked[0]).toContain("limit=500");
});

test("the approvals that wait on the reader say where they stop", async ({
  page,
}) => {
  await stubPlansApi(page);
  await page.route("**/api/approvals?**", (r) =>
    r.fulfill({
      json: r.request().url().includes("mine=approver")
        ? many(500, (i) => ({
            pid: `r${i}`,
            subject_kind: "plan",
            subject_pid: PID,
            requested_by: "person:ana",
            approver_ref: "person:bo",
            message: null,
            status: "pending",
            decision_comment: null,
            decided_by: null,
            decided_at: null,
            created_at: "2026-11-26T10:00:00Z",
            process_execution_pid: null,
            process_step: null,
          }))
        : [],
    }),
  );
  await page.goto("/en-001/approvals");
  await expect(stops(page)).toHaveCount(1);
  await expect(stops(page)).toContainText("stops at 500");
});

test("the kanban board says when it does not hold every open task", async ({
  page,
}) => {
  await page.route("**/api/me/tasks*", (r) =>
    r.fulfill({
      json: {
        tz: "UTC",
        as_of: "2026-10-13T00:00:00Z",
        today: "2026-10-13",
        buckets: {
          overdue: [],
          today: [
            {
              pid: "t1",
              title: "Brief the drivers",
              status: "todo",
              due_date: "2026-10-13",
              points: 2,
              plan_pid: "p1",
              plan_name: "North Line",
            },
          ],
          this_week: [],
          later: [],
          undated: [],
        },
        counts: { overdue: 0, today: 1, this_week: 0, later: 0, undated: 0 },
        total: 1,
        omitted_unreadable: 0,
        truncated: true,
        reason: null,
      },
    }),
  );
  await page.goto("/en-001/kanban");
  await expect(stops(page)).toBeVisible();
});

test("a task chooser says that the plan has more tasks than it offers", async ({
  page,
}) => {
  await page.route(`**/api/plans/${PID}/deployment-moves`, (r) =>
    r.fulfill({ json: { moves: [], cost_by_requester: [], note: "x" } }),
  );
  let truncated = true;
  await page.route(`**/api/plans/${PID}/tasks`, (r) =>
    r.fulfill({
      json: {
        tasks: [
          { pid: "t1", title: "Build", status: "todo" },
          { pid: "t2", title: "Test", status: "todo" },
        ],
        counts: {},
        total: truncated ? 900 : 2,
        truncated,
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/deployment-moves`);
  await settle(page);
  await expect(stops(page)).toHaveText(
    "The list stops at 2. There may be more.",
  );
  truncated = false;
  await page.reload();
  await expect(page.getByRole("option", { name: "Build" })).toBeAttached();
  await expect(stops(page)).toHaveCount(0);
});

test("choosing one of a plan's records says which kinds were cut", async ({
  page,
}) => {
  const record = (kind: string) => (i: number) => ({
    pid: `${kind}${i}`,
    title: `${kind} ${i}`,
    name: `${kind} ${i}`,
  });
  const reads: Record<string, unknown> = {
    lessons: [],
    tasks: { tasks: [record("task")(1)], counts: {}, truncated: false },
    risks: many(500, record("risk")),
    milestones: many(499, record("milestone")),
    issues: { issues: many(3, record("issue")), total: 3, truncated: true },
  };
  await stubPlansApi(page);
  for (const [path, json] of Object.entries(reads))
    await page.route(`**/api/plans/${PID}/${path}`, (r) => r.fulfill({ json }));
  await page.goto(`/en-001/plans/${PID}/lessons`);
  const notes = page
    .locator("form")
    .filter({ has: page.locator("textarea") })
    .getByTestId("list-stops");
  await expect(notes).toHaveText([
    "Risks: the list stops at 500. There may be more.",
    "Issues: the list stops at 3. There may be more.",
  ]);
});

// AU-273: the proposals list is cut too, on its own page and on the roadmap.
const proposal = (i: number) => ({
  pid: `p${i}`,
  title: `Proposal ${i}`,
  summary: null,
  kind_target: "projects",
  sponsor_ref: null,
  strategic_rationale: null,
  requested_minor: null,
  currency: null,
  status: "draft",
  promoted_plan_pid: null,
  external_ask: false,
  tradeoff: null,
});

for (const [count, said] of [
  [200, true],
  [199, false],
] as const)
  test(`the intake board with ${count} proposals ${said ? "says" : "does not say"} that the list stops`, async ({
    page,
  }) => {
    await page.route("**/api/proposals*", (r) =>
      r.fulfill({ json: many(count, proposal) }),
    );
    await page.goto("/en-001/proposals");
    await expect(page.getByRole("rowheader").first()).toBeVisible();
    if (said)
      await expect(stops(page)).toHaveText(
        "The list stops at 200. There may be more.",
      );
    else await expect(stops(page)).toHaveCount(0);
  });

test("the roadmap names which of its two lists stops", async ({ page }) => {
  await page.route("**/api/ideas*", (r) => r.fulfill({ json: [idea(1)] }));
  await page.route("**/api/proposals*", (r) =>
    r.fulfill({ json: many(200, proposal) }),
  );
  await page.goto("/en-001/roadmap");
  await expect(stops(page)).toHaveText(
    "Proposal: the list stops at 200. There may be more.",
  );
});
