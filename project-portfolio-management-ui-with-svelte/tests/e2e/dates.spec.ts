// AU-274: an instant is shown in the page's locale and the reader's time zone, never as the service sends it. The reader
// is in Tokyo (UTC+9), so a time left in UTC shows as the wrong hour.
import { test, expect, type Page } from "./test";

test.use({ timezoneId: "Asia/Tokyo" });

const AT = "2026-10-12T21:30:00Z";
const SAID = /13 Oct 2026, 6:30\sam/;
const PID = "33333333-3333-4333-8333-333333333333";

/** Each path's answer; anything else is "not there". */
const stub = (page: Page, answers: Record<string, unknown>) =>
  page.route("**/api/**", (r) => {
    const path = new URL(r.request().url()).pathname.replace(
      /^\/api\/proxy/,
      "",
    );
    return path in answers
      ? r.fulfill({ json: answers[path] })
      : r.fulfill({ status: 404, json: { error: "not_found" } });
  });

/** The cell says when, and no part of the page shows the instant as sent. */
async function says(page: Page, cells: number) {
  await expect(
    page
      .getByRole("cell", { name: SAID })
      .or(page.getByRole("rowheader", { name: SAID })),
  ).toHaveCount(cells);
  await expect(page.getByText(/2026-10-12[T ]\d\d:\d\d/)).toHaveCount(0);
}

test("email deliveries", async ({ page }) => {
  await stub(page, {
    "/api/email-deliveries": {
      deliveries: [
        {
          pid: "d1",
          kind: "sink",
          subject_ref: "s1",
          recipient: "ana@example.test",
          subject: "Weekly pack",
          status: "retry",
          attempts: 1,
          last_error: null,
          sender: "smtp",
          next_attempt_at: AT,
          sent_at: AT,
        },
      ],
      counts: { retry: 1, sent: 0, failed: 0 },
    },
  });
  await page.goto("/en-001/email-deliveries");
  await says(page, 2);
});

test("automations: the deadlines and the runs", async ({ page }) => {
  await stub(page, {
    "/api/automations": [],
    "/api/scheduled-actions": [
      {
        pid: "s1",
        subject_kind: "review",
        subject_pid: PID,
        action_kind: "notify",
        payload: {},
        due_at: AT,
        status: "pending",
        source_automation_pid: null,
        created_by: null,
        fired_at: null,
        outcome: null,
      },
    ],
    "/api/automations/runs": [
      {
        pid: "n1",
        automation_pid: "u1",
        subject_kind: "task",
        subject_pid: PID,
        outcome: "failed",
        detail: {},
        created_at: AT,
      },
    ],
  });
  await page.goto("/en-001/automations");
  await says(page, 2);
});

test("the auditor's trail", async ({ page }) => {
  await stub(page, {
    "/api/auditor/trail": {
      as_of: AT,
      returned: 1,
      stats: { per_day: {}, distinct_actors: 1, actorless: 0 },
      rows: [
        {
          created_at: AT,
          actor: "user:ops",
          action: "budget_line_released",
          entity_pid: PID,
        },
      ],
    },
    "/api/auditor/findings": { as_of: AT, note: "n", findings: [] },
  });
  await page.goto("/en-001/auditor");
  await says(page, 1);
});

test("engineering's releases", async ({ page }) => {
  await stub(page, {
    "/api/engineering/blocked": { as_of: AT, derivation: "d", blocked: [] },
    "/api/engineering/moscow": {
      as_of: AT,
      convention: "c",
      bands: { must: [], should: [], could: [], wont: [] },
      untagged: 0,
    },
    "/api/engineering/delivery-links": {
      as_of: AT,
      schemes: [],
      tracked: [],
      untracked: [],
    },
    "/api/devops/metrics": {
      as_of: AT,
      window_months: 3,
      derivation: "d",
      deploys: 1,
      deploys_by_month: {},
      deploys_by_environment: {},
      incidents: 0,
      incidents_by_month: {},
      resolved_incidents: 0,
      unresolved_incidents: 0,
      median_recovery_hours: null,
      declared_cause_incidents: 0,
      change_failure_rate: null,
    },
    "/api/devops/releases": {
      as_of: AT,
      releases: [
        {
          pid: "d-1",
          occurred_at: AT,
          environment: "production",
          version: "1.4.0",
          reference: null,
          item: null,
        },
      ],
    },
  });
  await page.goto("/en-001/engineering");
  await says(page, 1);
});

test("the board pack, its window and its trends", async ({ page }) => {
  await stub(page, {
    "/api/board/pack": {
      as_of: AT,
      window: { from: "2026-07-14T21:30:00Z", to: AT },
      health_now: { portfolios: {}, note: "n" },
      decisions: [
        {
          kind: "gate_review",
          at: AT,
          decision: "approved",
          gate: "g1_feasibility",
          subject: { pid: PID, name: "Platform rebuild" },
        },
      ],
      benefits_realized: {
        events: 0,
        per_currency_minor: {},
        unattributed_events: 0,
      },
      milestones_completed: 0,
      tranches_released: { count: 0, per_currency: [] },
    },
    "/api/board/investments": {
      as_of: AT,
      investments: [{ kind: "scenario_commit", at: AT, name: "FY27 mix" }],
    },
    "/api/board/trends": {
      as_of: AT,
      note: "n",
      truncated: false,
      series: [{ taken_at: AT, body: {} }],
    },
  });
  await page.goto("/en-001/board");
  await says(page, 3);
  await expect(page.getByText("15 Jul 2026")).toBeVisible();
  await expect(page.getByText("13 Oct 2026").first()).toBeVisible();
  await expect(page.getByText("2026-07-14T21:30:00Z")).toHaveCount(0);
});
