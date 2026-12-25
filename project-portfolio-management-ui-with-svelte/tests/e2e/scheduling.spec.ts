// The scheduling-canon views (SC-11, plus KPIs, OKRs and milestones) in a real
// browser over a page.route-stubbed API: what they say, that "not computable" is
// never a pass, that leveling needs an explicit confirm, and an axe audit of
// every page. No Rust service needed.

import { test, expect, type Page, type Route } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { settle, whileSaving } from "./fixtures";

const PLAN = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const T1 = "11111111-1111-4111-8111-111111111111";
const T2 = "22222222-2222-4222-8222-222222222222";

type Handler = (route: Route, body: unknown) => unknown;

/** Stub the API: `routes` maps "METHOD /api/path" to a JSON answer or a handler. */
async function stub(page: Page, routes: Record<string, unknown | Handler>) {
  await page.route("**/api/**", async (route) => {
    const req = route.request();
    const path = new URL(req.url()).pathname.replace(/^\/api\/proxy/, "");
    const key = `${req.method()} ${path}`;
    const hit = routes[key];
    if (hit === undefined)
      return route.fulfill({ status: 404, json: { error: "not_found", key } });
    const body = req.postData() ? JSON.parse(req.postData() ?? "null") : null;
    const out = typeof hit === "function" ? (hit as Handler)(route, body) : hit;
    return route.fulfill({ json: out });
  });
}

async function audit(page: Page) {
  await settle(page);
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  const bad = results.violations.filter(
    (v) => v.impact === "serious" || v.impact === "critical",
  );
  expect(
    bad.map(
      (v) =>
        `${v.id}: ${v.help} — ${v.nodes.map((n) => `${n.target.join(" ")} [${n.any[0]?.message ?? ""}]`).join("; ")}`,
    ),
  ).toEqual([]);
}

const HEALTH = {
  name: "Schedule health self-check",
  disclaimer:
    "This is a self-check in the style of the DCMA 14-Point Assessment. It is not a DCMA assessment and does not show DCMA compliance.",
  preset: "dcma-default",
  thresholds: { values: {}, source: "default" },
  plan_pid: PLAN,
  as_of: "2026-10-05",
  calendar: "default",
  baseline: null,
  tasks: 3,
  passed: 2,
  failed: 1,
  not_computable: 1,
  all_pass: false,
  note: "A check that cannot be computed never counts as a pass.",
  checks: [
    {
      id: 1,
      key: "missing_logic",
      name: "Missing logic",
      of_what: "incomplete tasks",
      count: 0,
      of: 3,
      value: 0,
      threshold: { op: "<=", limit: 5, unit: "percent" },
      pass: true,
      reason: null,
      offenders: [],
      note: null,
    },
    {
      id: 8,
      key: "high_duration",
      name: "High duration",
      of_what: "incomplete tasks that have a duration",
      count: 1,
      of: 3,
      value: 33.3,
      threshold: { op: "<=", limit: 5, unit: "percent" },
      pass: false,
      reason: null,
      offenders: [{ pid: T1, title: "Build the thing" }],
      note: null,
    },
    {
      id: 12,
      key: "critical_path_test",
      name: "Critical path test",
      of_what: "one critical task",
      count: 600,
      of: 600,
      value: 600,
      threshold: { op: "pass", limit: 600, unit: "days" },
      pass: true,
      reason: null,
      offenders: [],
      note: null,
    },
    {
      id: 14,
      key: "bei",
      name: "Baseline execution index",
      of_what: "tasks baselined to finish by the status date",
      count: 0,
      of: 0,
      value: null,
      threshold: { op: ">=", limit: 950, unit: "milli" },
      pass: null,
      reason: "no_baseline",
      offenders: [],
      note: null,
    },
  ],
};

test("schedule health: a check that cannot be computed is not a pass, and offenders link to the task", async ({
  page,
}) => {
  await stub(page, { [`GET /api/plans/${PLAN}/schedule-health`]: HEALTH });
  await page.goto(`/en-001/plans/${PLAN}/schedule-health`);
  await expect(page.getByText("not a DCMA assessment")).toBeVisible();
  await expect(
    page.getByText("2 passed, 1 failed, 1 not computable."),
  ).toBeVisible();
  const bei = page.getByRole("row", { name: /Baseline execution index/ });
  await expect(bei).toContainText("Not computable");
  await expect(bei).toContainText(
    "Not enough data: No schedule baseline has been taken",
  );
  await expect(bei).not.toContainText(/\bPass\b/);
  await expect(
    page.getByRole("row", { name: /Critical path test/ }),
  ).toContainText(
    "A delay of 600 business days moved the finish by 600 business days",
  );
  await page.getByText("1 task", { exact: true }).click();
  await expect(
    page.getByRole("link", { name: "Build the thing" }),
  ).toHaveAttribute("href", new RegExp(`/critical-path#task-${T1}$`));
  await audit(page);
});

const PROPOSAL = {
  advisory: true,
  calendar: "default",
  allow_critical: false,
  load_percent: 100,
  moves: [
    {
      pid: T1,
      title: "Build",
      person: "person-1",
      person_ref: "person:abc",
      from_start: "2026-10-05",
      to_start: "2026-10-07",
      scheduled_start: "2026-10-07",
      from_finish: "2026-10-06",
      to_finish: "2026-10-08",
      delay_days: 2,
      critical: false,
      float_before: 3,
      float_after: 1,
      because_of: "2026-10-05",
    },
    {
      pid: T2,
      title: "Test",
      person: "person-1",
      person_ref: "person:abc",
      from_start: "2026-10-09",
      to_start: "2026-10-12",
      scheduled_start: "2026-10-12",
      from_finish: "2026-10-09",
      to_finish: "2026-10-12",
      delay_days: 1,
      critical: false,
      float_before: 2,
      float_after: 1,
      because_of: "2026-10-09",
    },
  ],
  effects: [],
  over_allocated: [
    {
      person: "person-1",
      person_ref: "person:abc",
      from: "2026-10-05",
      to: "2026-10-06",
      demand: 200,
      capacity: 100,
      tasks: [{ pid: T1, title: "Build" }],
    },
  ],
  unresolved: [],
  finish_before: "2026-10-16",
  finish_after: "2026-10-16",
  finish_delay_days: 0,
  critical_moved: false,
  truncated: false,
  capacity_undeclared: [{ person: "person-2", person_ref: "person:def" }],
  note: "This is advice; nothing has been changed.",
};

test("leveling: nothing is applied until the moves are ticked, confirmed and sent", async ({
  page,
}) => {
  let applied: { moves: { task_pid: string }[]; confirm: boolean } | null =
    null;
  await stub(page, {
    [`GET /api/plans/${PLAN}/leveling`]: PROPOSAL,
    [`POST /api/plans/${PLAN}/leveling/apply`]: (_r: Route, body: unknown) => {
      applied = body as typeof applied;
      return {
        requested: 1,
        ok: 1,
        refused: 0,
        results: [{ pid: T1, result: "ok", note: null }],
        finish_before: "2026-10-16",
        finish_after: "2026-10-16",
        finish_delay_days: 0,
      };
    },
  });
  await page.goto(`/en-001/plans/${PLAN}/leveling`);
  await expect(page.getByText("This is advice.")).toBeVisible();
  await expect(page.getByText("person:abc is asked for 200%")).toBeVisible();
  // CF-7: who has work on days with no availability declared is listed, not called within capacity.
  await expect(page.getByTestId("capacity-undeclared")).toContainText(
    "person:def",
  );
  const apply = page.getByRole("button", { name: /^Apply \d+ move/ });
  await expect(apply).toBeDisabled();
  await page.getByLabel(/I have read the proposal/).check();
  await expect(apply).toBeEnabled();
  await page.getByRole("checkbox", { name: /Apply: Test/ }).uncheck();
  await expect(
    page.getByRole("button", { name: "Apply 1 move" }),
  ).toBeEnabled();
  await audit(page);
  await page.getByRole("button", { name: "Apply 1 move" }).click();
  await expect(page.getByText(/Applied 1 of 1 move/)).toBeVisible();
  expect(applied).not.toBeNull();
  expect(applied?.confirm).toBe(true);
  expect(applied?.moves.map((m) => m.task_pid)).toEqual([T1]);
});

const RESOURCES = {
  scope: { kind: "portfolio" },
  from: "2026-10-05",
  to: "2026-10-11",
  period: "week",
  group_by: "role",
  overlapping: false,
  periods: [
    {
      from: "2026-10-05",
      to: "2026-10-11",
      days: 7,
      total_demand_fte: 2.5,
      total_placeholder_fte: 1,
      total_proposed_fte: 0,
      rows: [
        {
          key: "dev",
          demand_fte: 2.5,
          named_fte: 1.5,
          placeholder_fte: 1,
          proposed_fte: 0,
          supply_fte: 2,
          gap_fte: -0.5,
          headcount: 2,
        },
      ],
    },
  ],
  placeholders: [
    {
      allocation_pid: "p1",
      plan_pid: PLAN,
      role: "dev",
      percent: 100,
      start_date: "2026-10-05",
      end_date: "2026-10-11",
      booking: "committed",
    },
  ],
  people_by_role: null,
  masked: true,
  note: "FTE is percent-days divided by 100 times the calendar days in the period.",
};

// AU-163: an emptied box was sent as the word "null".
for (const [what, api, path, answer] of [
  [
    "schedule risk",
    `/api/plans/${PLAN}/schedule-risk`,
    `plans/${PLAN}/schedule-risk`,
    () => RISK,
  ],
  [
    "cost risk",
    `/api/plans/${PLAN}/cost-risk`,
    `plans/${PLAN}/cost-risk`,
    () => COST_RISK,
  ],
  [
    "joint risk",
    `/api/plans/${PLAN}/joint-risk`,
    `plans/${PLAN}/joint-risk`,
    () => JOINT,
  ],
  [
    "portfolio cost risk",
    "/api/cost-risk",
    "cost-risk",
    () => ({ ...COST_RISK, scope: { kind: "portfolio", plans: 3 } }),
  ],
] as const)
  test(`${what}: emptied number boxes are left out of the request`, async ({
    page,
  }) => {
    await stub(page, { [`GET ${api}`]: () => answer() });
    await page.goto(`/en-001/${path}`);
    const boxes = page.getByRole("spinbutton");
    await expect(boxes).toHaveCount(3);
    for (const box of await boxes.all()) await box.fill("");
    const asked = page.waitForRequest((r) => r.url().includes(`${api}?`));
    await page.getByRole("button", { name: "Run", exact: true }).click();
    // The delay cost of the joint risk is typed as text, and none is 0 by design.
    const names = [...new URL((await asked).url()).searchParams.keys()];
    expect(names.filter((name) => name !== "delay_cost_per_day_minor")).toEqual(
      ["distribution"],
    );
  });

test("leveling: an emptied load is left out, of the proposal and of what is applied", async ({
  page,
}) => {
  let applied: Record<string, unknown> | null = null;
  await stub(page, {
    [`GET /api/plans/${PLAN}/leveling`]: PROPOSAL,
    [`POST /api/plans/${PLAN}/leveling/apply`]: (_r: Route, body: unknown) => {
      applied = body as Record<string, unknown>;
      return {
        requested: 1,
        ok: 1,
        refused: 0,
        results: [],
        finish_before: "2026-10-16",
        finish_after: "2026-10-16",
        finish_delay_days: 0,
      };
    },
  });
  await page.goto(`/en-001/plans/${PLAN}/leveling`);
  await page.getByLabel(/^Load per task/).fill("");
  const asked = page.waitForRequest(/\/leveling(\?|$)/);
  await page.getByRole("button", { name: "Propose again" }).click();
  expect(new URL((await asked).url()).search).toBe("");
  await page.getByLabel(/I have read the proposal/).check();
  await page.getByRole("button", { name: /^Apply \d+ move/ }).click();
  await expect.poll(() => applied).not.toBeNull();
  expect(applied).not.toHaveProperty("load_percent");
});

test("resources: a shortage is said in words and FTE, with a table twin", async ({
  page,
}) => {
  await stub(page, { "GET /api/resource-plan": RESOURCES });
  await page.goto("/en-001/resources");
  const cell = page.getByRole("cell", { name: /Short 0\.5 FTE/ });
  await expect(cell).toBeVisible();
  await expect(page.getByText("roles and totals only")).toBeVisible();
  await page.getByText("Every figure as a table").click();
  await expect(page.getByRole("cell", { name: "-0.5" })).toBeVisible();
  await expect(
    page.getByText("Roles asked for with no person yet"),
  ).toBeVisible();
  await audit(page);
});

test("resources: people's primary roles are listed and set, and the plan is read again (NC-1 slice 12 part n)", async ({
  page,
}) => {
  let reads = 0;
  let roles = [
    { person_ref: "person:aaaaaaaa-0000-4000-8000-000000000001", role: "dev" },
  ];
  const put: unknown[] = [];
  await stub(page, {
    "GET /api/resource-plan": () => {
      reads += 1;
      return RESOURCES;
    },
    "GET /api/resource-roles": () => roles,
    "PUT /api/resource-roles": (_r: Route, body: unknown) => {
      put.push(body);
      const b = body as { person_ref: string; role: string | null };
      roles = b.role
        ? [...roles, { person_ref: b.person_ref, role: b.role }]
        : roles.filter((r) => r.person_ref !== b.person_ref);
      return b;
    },
  });
  await page.goto("/en-001/resources");
  const section = page.getByTestId("resource-roles");
  await expect(section).toContainText(
    "person:aaaaaaaa-0000-4000-8000-000000000001: dev",
  );
  const form = section.getByRole("form", {
    name: "Set a person's primary role",
  });
  await form.getByLabel(/^Person/).fill("Ana");
  await form.getByRole("button", { name: "Set the role" }).click();
  await expect(section.getByRole("alert")).toHaveText(
    "The person must be a person: or worker: reference.",
  );
  expect(put).toEqual([]);
  const before = reads;
  await form
    .getByLabel(/^Person/)
    .fill(" worker:3f2c6b7e-0000-4000-8000-000000000007 ");
  await form.getByLabel(/^Role/).fill(" qa ");
  await form.getByRole("button", { name: "Set the role" }).click();
  await expect(section.getByRole("status")).toHaveText(
    "worker:3f2c6b7e-0000-4000-8000-000000000007 now has the primary role “qa”.",
  );
  expect(put).toEqual([
    { person_ref: "worker:3f2c6b7e-0000-4000-8000-000000000007", role: "qa" },
  ]);
  await expect(section).toContainText(
    "worker:3f2c6b7e-0000-4000-8000-000000000007: qa",
  );
  await expect.poll(() => reads).toBeGreaterThan(before);
  await form
    .getByLabel(/^Person/)
    .fill("worker:3f2c6b7e-0000-4000-8000-000000000007");
  await form.getByRole("button", { name: "Set the role" }).click();
  await expect(section.getByRole("status")).toHaveText(
    "worker:3f2c6b7e-0000-4000-8000-000000000007 no longer has a primary role.",
  );
  expect(put.at(-1)).toEqual({
    person_ref: "worker:3f2c6b7e-0000-4000-8000-000000000007",
    role: null,
  });
  await audit(page);
});

test("resources: setting a role without the right says so in the catalogue's words", async ({
  page,
}) => {
  await stub(page, {
    "GET /api/resource-plan": RESOURCES,
    "GET /api/resource-roles": [],
  });
  // Registered after the stub, so it answers first: a 403 for the write.
  await page.route("**/api/proxy/api/resource-roles", (route) =>
    route.request().method() === "PUT"
      ? route.fulfill({
          status: 403,
          json: { code: "forbidden", detail: "service text" },
        })
      : route.fallback(),
  );
  await page.goto("/en-001/resources");
  const section = page.getByTestId("resource-roles");
  await expect(section).toContainText("No one has a primary role yet.");
  await section
    .getByLabel(/^Person/)
    .fill("person:3f2c6b7e-0000-4000-8000-000000000007");
  await section.getByRole("button", { name: "Set the role" }).click();
  await expect(section.getByRole("alert")).toHaveText(
    "Setting a role needs the resource manager role or an administrator.",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
});

const RISK = {
  plan_pid: PLAN,
  calendar: "default",
  assumptions: {
    seed: 1,
    iterations: 2000,
    max_iterations: 20000,
    distribution: "triangular",
    fallback_band_percent: 20,
    correlation: "none",
    independence:
      "Every task duration and every risk event is drawn independently: there is no correlation between them.",
    durations: "Whole business days of the plan calendar.",
    tasks_using_fallback: [T2],
    fallback:
      "A task with no estimate is simulated at its likely duration plus and minus the band.",
  },
  cpm_finish: "2026-10-12",
  percentiles: [
    { p: 10, finish: "2026-10-11" },
    { p: 50, finish: "2026-10-13" },
    { p: 80, finish: "2026-10-15" },
    { p: 90, finish: "2026-10-16" },
  ],
  cpm_finish_confidence_bp: 2500,
  earliest: "2026-10-10",
  latest: "2026-10-20",
  histogram: [
    { date: "2026-10-11", count: 300 },
    { date: "2026-10-12", count: 500 },
    { date: "2026-10-13", count: 600 },
    { date: "2026-10-15", count: 400 },
    { date: "2026-10-16", count: 200 },
  ],
  tasks: [
    {
      pid: T1,
      title: "Build",
      optimistic: 3,
      likely: 5,
      pessimistic: 9,
      source: "estimated",
      widened: false,
      criticality_bp: 9000,
      sensitivity: 0.8,
    },
    {
      pid: T2,
      title: "Test",
      optimistic: 3,
      likely: 4,
      pessimistic: 5,
      source: "fallback",
      widened: false,
      criticality_bp: 2000,
      sensitivity: null,
    },
  ],
  events: {
    used: [],
    skipped: [
      { risk_pid: "r1", title: "Vendor slips", reason: "no_probability" },
    ],
    risks_without_schedule_fields: 1,
  },
  unscheduled: [],
  note: "P50, P80 and P90 are finish dates.",
};

test("schedule risk: P50, P80 and P90 are labelled, the figures have a table twin, and the assumptions are stated", async ({
  page,
}) => {
  await stub(page, { [`GET /api/plans/${PLAN}/schedule-risk`]: RISK });
  await page.goto(`/en-001/plans/${PLAN}/schedule-risk`);
  const svg = page.getByRole("img", {
    name: /Histogram of simulated finish dates/,
  });
  await expect(svg).toBeVisible();
  for (const label of ["P50", "P80", "P90"])
    await expect(svg.getByText(label, { exact: true })).toBeVisible();
  await expect(
    page.getByText(
      "25% of the simulated outcomes finish on or before 12 Oct 2026.",
    ),
  ).toBeVisible();
  await expect(page.getByText(/drawn independently/)).toBeVisible();
  await expect(
    page.getByText("No estimate: using the fallback band"),
  ).toBeVisible();
  await expect(page.getByText("Vendor slips: no probability")).toBeVisible();
  await page.getByText("The same figures as a table").click();
  await expect(page.getByRole("cell", { name: "300" })).toBeVisible();
  await audit(page);
});

test("leveling and the simulation name no code and no English to a French reader (AU-195)", async ({
  page,
}) => {
  const hidden = { person_ref: null, masked: true };
  await stub(page, {
    [`GET /api/plans/${PLAN}/leveling`]: {
      ...PROPOSAL,
      moves: PROPOSAL.moves.map((m) => ({ ...m, ...hidden })),
      capacity_undeclared: [{ person: "person-2", ...hidden }],
    },
    [`GET /api/plans/${PLAN}/schedule-risk`]: {
      ...RISK,
      unscheduled: [{ pid: T2, title: "Steering", reason: "no_duration" }],
    },
  });
  await page.goto(`/fr-001/plans/${PLAN}/leveling`);
  await expect(
    page.getByRole("checkbox", { name: /^Appliquer.*Test \(Personne 1\)/ }),
  ).toBeVisible();
  await expect(page.getByTestId("capacity-undeclared")).toContainText(
    "Personne 2",
  );
  await expect(
    page.getByRole("cell", { name: "Personne 1", exact: true }),
  ).toHaveCount(2);
  await page.goto(`/fr-001/plans/${PLAN}/schedule-risk`);
  await expect(page.getByText(/Steering \(/)).toBeVisible();
  await expect(page.getByText(/no_duration/)).toHaveCount(0);
});

test("milestones, KPIs and OKRs pass the axe audit", async ({ page }) => {
  await stub(page, {
    "GET /api/milestones": {
      as_of: "2026-10-05",
      due_soon_days: 14,
      at_risk_days: 5,
      summary: {
        by_status: { late: 0, due_soon: 1, upcoming: 0, achieved: 0 },
        by_schedule_state: { no_forecast: 1 },
      },
      note: "",
      milestones: [
        {
          pid: "m1",
          plan_pid: PLAN,
          name: "Beta",
          kind: "milestone",
          due: "2026-10-12",
          completion_mode: "manual",
          achieved: false,
          achieved_by: null,
          achieved_on: null,
          done_reason: null,
          status: "due_soon",
          schedule: {
            state: "no_forecast",
            forecast: null,
            slack_days: null,
            reason: "no_linked_tasks",
            partial: false,
            unforecast_tasks: [],
          },
          linked_tasks: 0,
          open_tasks: 0,
          links: [],
          slip: {
            original_due: "2026-10-12",
            reschedules: 0,
            later_moves: 0,
            net_days: 0,
          },
        },
      ],
    },
    "GET /api/kpis": {
      as_of: "2026-10-05",
      note: "",
      summary: { green: 0, amber: 0, red: 0, no_data: 1 },
      kpis: [
        {
          kpi: {
            pid: "k1",
            plan_pid: null,
            objective_pid: null,
            name: "Uptime",
            description: null,
            unit: "percent",
            direction: "higher_better",
            target_value: 95,
            red_value: 80,
            cadence: "weekly",
            owner_ref: null,
          },
          status: "no_data",
          latest: null,
          trend: null,
          stale: true,
          readings: 0,
        },
      ],
    },
    "GET /api/okrs": {
      period: null,
      as_of: "2026-10-05T00:00:00Z",
      note: "",
      objectives: [
        {
          objective: {
            pid: "o1",
            title: "Grow",
            description: null,
            period: "2026-Q4",
          },
          score_basis_points: 4000,
          measured: true,
          single_currency: true,
          key_results: [
            {
              key_result: {
                pid: "kr1",
                objective_pid: "o1",
                title: "Users",
                metric: "number",
                direction: "increase",
                start_value: 0,
                target_value: 100,
                current_value: 40,
                tolerance: null,
                unit: "users",
                currency: null,
                owner_ref: null,
                due_date: null,
              },
              progress_basis_points: 4000,
              unmeasurable: null,
              latest_check_in: {
                observed_at: "2026-10-04T00:00:00Z",
                value: 40,
                confidence: 70,
                note: null,
              },
            },
            {
              key_result: {
                pid: "kr2",
                objective_pid: "o1",
                title: "Complaints",
                metric: "number",
                direction: "decrease",
                start_value: 10,
                target_value: 20,
                current_value: 12,
                tolerance: null,
                unit: null,
                currency: null,
                owner_ref: null,
                due_date: null,
              },
              progress_basis_points: null,
              unmeasurable: "wrong_way",
              latest_check_in: null,
            },
          ],
        },
      ],
    },
  });
  for (const path of ["/en-001/milestones", "/en-001/kpis", "/en-001/okrs"]) {
    await page.goto(path);
    await expect(page.locator("h1")).toBeVisible();
    await audit(page);
  }
  await page.goto("/en-001/kpis");
  await expect(page.getByText("No data yet").first()).toBeVisible();
  // Why a key result has no progress is a sentence, not the service's code (AU-200).
  await page.goto("/fr-001/okrs");
  await expect(
    page.getByText(
      "Non mesurable : le départ et la cible vont à l'encontre du sens choisi",
    ),
  ).toBeVisible();
  await expect(page.getByText("wrong_way")).toHaveCount(0);
});

const COST_ASSUMPTIONS = {
  seed: 1,
  iterations: 5000,
  max_iterations: 50000,
  distribution: "triangular",
  fallback_band_percent: 20,
  correlation: "none",
  independence:
    "Every line cost and every risk event is drawn independently: there is no correlation between them.",
  floor: "What is already spent is never given back.",
  currencies:
    "Each currency is simulated and reported on its own; currencies are never added or converted.",
  budget: "The budget is the sum of the lines' planned amounts.",
  fallback:
    "A line with no low or high estimate is simulated at its planned amount plus and minus the band.",
};

const COST_RISK = {
  scope: { kind: "plan", plan_pid: PLAN, plans: 1 },
  assumptions: COST_ASSUMPTIONS,
  currencies: [
    {
      currency: "GBP",
      budget_minor: 1_500_000,
      spent_minor: 200_000,
      mean_minor: 1_620_000,
      percentiles: [
        { p: 10, minor: 1_450_000 },
        { p: 50, minor: 1_600_000 },
        { p: 80, minor: 1_720_000 },
        { p: 90, minor: 1_800_000 },
      ],
      budget_confidence_bp: 3500,
      min_minor: 1_300_000,
      max_minor: 2_000_000,
      histogram: [1_300_000, 1_435_000, 1_570_000, 1_705_000, 1_840_000].map(
        (from, i) => ({
          from_minor: from,
          to_minor: from + 135_000,
          count: [100, 600, 1500, 500, 100][i] ?? 0,
        }),
      ),
      lines: [
        {
          pid: "l1",
          plan: PLAN,
          description: "Platform build",
          category: "capex",
          low: 800_000,
          likely: 1_000_000,
          high: 1_400_000,
          actual: 200_000,
          source: "estimated",
          widened: false,
          sensitivity: 0.9,
        },
        {
          pid: "l2",
          plan: PLAN,
          description: "Training",
          category: "opex",
          low: 400_000,
          likely: 500_000,
          high: 600_000,
          actual: 0,
          source: "fallback",
          widened: false,
          sensitivity: 0.3,
        },
      ],
      events: [
        {
          risk: "r1",
          plan: PLAN,
          title: "Vendor price rise",
          probability_bp: 3000,
          impact_minor: 150_000,
          hit_bp: 2950,
        },
      ],
      plans: [
        {
          plan: PLAN,
          name: "Apollo",
          budget_minor: 1_500_000,
          mean_minor: 1_620_000,
        },
      ],
    },
  ],
  events: {
    used: [
      {
        risk_pid: "r1",
        plan_pid: PLAN,
        title: "Vendor price rise",
        probability_percent: 30,
        cost_impact_minor: 150_000,
        currency: "GBP",
        also_a_schedule_event: false,
      },
    ],
    skipped: [
      { risk_pid: "r2", title: "Unquantified", reason: "no_probability" },
    ],
    risks_without_cost_fields: 2,
  },
  note: "Percentiles are the cost that share of iterations came in at or under.",
};

test("cost risk: budget confidence, labelled P50/P80/P90 and budget, a table twin, and the fallback marked", async ({
  page,
}) => {
  await stub(page, { [`GET /api/plans/${PLAN}/cost-risk`]: COST_RISK });
  await page.goto(`/en-001/plans/${PLAN}/cost-risk`);
  await expect(
    page.getByText(
      /35% of the simulated outcomes cost no more than the budget/,
    ),
  ).toBeVisible();
  const svg = page.getByRole("img", {
    name: /Histogram of simulated GBP cost/,
  });
  for (const label of ["P50", "P80", "P90", "budget"])
    await expect(svg.getByText(label, { exact: true })).toBeVisible();
  await expect(
    page.getByText("No estimate: using the fallback band"),
  ).toBeVisible();
  await expect(
    page.getByText(/stated 30%, struck in 29\.5% of runs/),
  ).toBeVisible();
  await expect(page.getByText("Unquantified: no probability")).toBeVisible();
  await expect(page.getByText(/drawn independently/)).toBeVisible();
  await page.getByText("The same figures as a table").click();
  await expect(
    page.getByRole("cell", { name: "1500", exact: true }),
  ).toBeVisible();
  await audit(page);
});

test("portfolio cost risk lists each plan's mean beside its budget and passes axe", async ({
  page,
}) => {
  await stub(page, {
    "GET /api/cost-risk": {
      ...COST_RISK,
      scope: { kind: "portfolio", plans: 3 },
    },
  });
  await page.goto("/en-001/cost-risk");
  await expect(page.getByText("All 3 plans you can read")).toBeVisible();
  await expect(page.getByRole("heading", { name: "By plan" })).toBeVisible();
  await expect(page.getByRole("rowheader", { name: "Apollo" })).toBeVisible();
  await audit(page);
});

const JOINT = {
  plan_pid: PLAN,
  currency: "GBP",
  other_currencies_not_simulated: ["USD"],
  calendar: "default",
  assumptions: {
    ...COST_ASSUMPTIONS,
    iterations: 2000,
    delay_cost: {
      per_day_minor: 50_000,
      currency: "GBP",
      rule: "Each business day the finish is later than the critical-path finish adds this much.",
    },
    shared_events: ["r1"],
    shared_events_rule:
      "A risk with both a schedule impact and a cost impact is one event with one probability: it strikes once and drives both.",
  },
  schedule: {
    cpm_finish: "2026-10-12",
    percentiles: [
      { p: 10, finish: "2026-10-11" },
      { p: 50, finish: "2026-10-13" },
      { p: 80, finish: "2026-10-15" },
      { p: 90, finish: "2026-10-16" },
    ],
    earliest: "2026-10-10",
    latest: "2026-10-20",
    tasks: [],
  },
  cost: {
    budget_minor: 1_500_000,
    spent_minor: 0,
    mean_minor: 1_640_000,
    mean_delay_cost_minor: 90_000,
    percentiles: [
      { p: 10, minor: 1_450_000 },
      { p: 50, minor: 1_620_000 },
      { p: 80, minor: 1_750_000 },
      { p: 90, minor: 1_830_000 },
    ],
    lines: [
      {
        pid: "l1",
        plan: PLAN,
        description: "Platform build",
        low: 800_000,
        likely: 1_000_000,
        high: 1_400_000,
        actual: 0,
        source: "estimated",
        widened: false,
        sensitivity: 0.9,
      },
    ],
  },
  confidence: { budget_bp: 4000, finish_bp: 3000, joint_bp: 1800 },
  quadrants: { both: 360, budget_only: 440, time_only: 240, neither: 960 },
  points: [
    { days_late: -1, cost_minor: 1_400_000 },
    { days_late: 0, cost_minor: 1_500_000 },
    { days_late: 5, cost_minor: 1_900_000 },
  ],
  events: {
    schedule: { used: [], skipped: [], risks_without_schedule_fields: 0 },
    cost: {
      used: [],
      skipped: [
        { risk_pid: "r2", title: "Unquantified", reason: "no_probability" },
      ],
      risks_without_cost_fields: 0,
    },
  },
  note: "Joint confidence is never above the smaller of the two on their own.",
};

test("joint risk: the joint confidence sits beside both marginals, with a quadrant table and the shared-event rule", async ({
  page,
}) => {
  await stub(page, { [`GET /api/plans/${PLAN}/joint-risk`]: JOINT });
  await page.goto(`/en-001/plans/${PLAN}/joint-risk`);
  await expect(
    page.getByText(
      "Both within budget and on time: 18% (within budget alone 40%; on time alone 30%).",
    ),
  ).toBeVisible();
  await expect(
    page.getByRole("row", { name: /Within budget but late/ }),
  ).toContainText("440");
  await expect(
    page.getByRole("img", { name: /Scatter of simulated total cost/ }),
  ).toBeVisible();
  await expect(
    page.getByText(/1 risk affect both the schedule and the cost/),
  ).toBeVisible();
  await expect(
    page.getByText(/Budget lines in USD are not part of this run/),
  ).toBeVisible();
  await expect(
    page.getByText(
      /Each business day late adds £500\.00; finishing early earns nothing back\./,
    ),
  ).toBeVisible();
  await expect(
    page.getByText("Cost — Unquantified: no probability"),
  ).toBeVisible();
  // An amount in another format is said to be one, and nothing is asked (AU-201).
  const asked: string[] = [];
  page.on("request", (r) => {
    if (r.url().includes("/joint-risk")) asked.push(r.url());
  });
  await page.getByLabel(/^Currency/).fill("GBP");
  const late = page.getByLabel(/Cost of each business day/);
  await late.fill("12,34");
  await late.press("Enter");
  await expect(page.getByRole("alert")).toContainText("1,234.50");
  expect(asked).toEqual([]);
  await late.fill("12.34");
  await late.press("Enter");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect
    .poll(() => asked)
    .toEqual([expect.stringContaining("delay_cost_per_day_minor=1234")]);
  await audit(page);
});

// ───────────────────────── the simulation input forms ─────────────────────────

const RISK_ID = "99999999-9999-4999-8999-999999999999";
const LINE_ID = "88888888-8888-4888-8888-888888888888";

async function stubGovernance(
  page: Page,
  sent: { method: string; path: string; body: unknown }[],
) {
  const put = (path: string) => (_r: Route, body: unknown) => {
    sent.push({ method: "PUT", path, body });
    return { ok: true };
  };
  await stub(page, {
    [`GET /api/plans/${PLAN}/governance`]: {
      pid: PLAN,
      name: "Apollo",
      stage: null,
      next_gate: null,
      gate_reviews: 0,
      latest_review: null,
      risks: { open: 1, materialized: 0, max_exposure: 9, total_exposure: 9 },
      budget: [],
    },
    [`GET /api/plans/${PLAN}/gate-reviews`]: {
      stage: null,
      next_gate: null,
      reviews: [],
    },
    [`GET /api/plans/${PLAN}/risks`]: [
      {
        pid: RISK_ID,
        title: "Vendor slips",
        status: "open",
        probability: 3,
        impact: 3,
        exposure: 9,
        owner_ref: null,
        mitigation: null,
        review_date: null,
        escalated_at: null,
        task_pid: null,
        schedule_impact_days: null,
        probability_percent: null,
        cost_impact_minor: null,
        cost_currency: null,
      },
    ],
    [`GET /api/plans/${PLAN}/budget-lines`]: {
      lines: [
        {
          pid: LINE_ID,
          category: "capex",
          description: "Platform build",
          currency: "GBP",
          planned_minor: 1_000_000,
          actual_minor: 0,
          low_minor: null,
          high_minor: null,
        },
      ],
      totals: [],
    },
    [`GET /api/plans/${PLAN}/benefits`]: { benefits: [], totals: [] },
    [`GET /api/plans/${PLAN}/objectives`]: [],
    [`GET /api/plans/${PLAN}/milestones`]: [],
    [`GET /api/plans/${PLAN}/allocations`]: [],
    "GET /api/objectives": [],
    [`GET /api/plans/${PLAN}/tasks`]: {
      tasks: [
        {
          pid: T1,
          title: "Build the thing",
          description: null,
          status: "todo",
          assignee_ref: null,
          points: null,
          due_date: null,
        },
      ],
      counts: {},
    },
    [`PUT /api/plans/${PLAN}/risks/${RISK_ID}/cost-impact`]: put(
      `/risks/${RISK_ID}/cost-impact`,
    ),
    [`PUT /api/plans/${PLAN}/risks/${RISK_ID}/schedule-impact`]: put(
      `/risks/${RISK_ID}/schedule-impact`,
    ),
    [`PUT /api/plans/${PLAN}/budget-lines/${LINE_ID}/estimate`]: put(
      `/budget-lines/${LINE_ID}/estimate`,
    ),
  });
}

test("risk inputs: a cost-only risk sends only the cost call, with one shared probability", async ({
  page,
}) => {
  const sent: { method: string; path: string; body: unknown }[] = [];
  await stubGovernance(page, sent);
  await page.goto(`/en-001/plans/${PLAN}/governance`);
  await expect(page.getByText("Not used in the simulations")).toBeVisible();
  const risk = page.locator("details.risk-inputs");
  await risk.locator("summary").click();
  await risk.getByLabel("Probability (%)").fill("40");
  await risk.getByLabel("Adds cost").fill("1500.50");
  await risk.getByLabel("Currency").fill("gbp");
  await risk.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0]).toEqual({
    method: "PUT",
    path: `/risks/${RISK_ID}/cost-impact`,
    body: {
      cost_impact_minor: 150_050,
      cost_currency: "GBP",
      probability_percent: 40,
    },
  });
});

test("risk inputs: a risk that delays a task and adds cost makes both calls, and mistakes are refused before any call", async ({
  page,
}) => {
  const sent: { method: string; path: string; body: unknown }[] = [];
  await stubGovernance(page, sent);
  await page.goto(`/en-001/plans/${PLAN}/governance`);
  const risk = page.locator("details.risk-inputs");
  await risk.locator("summary").click();
  // Business days without a task: refused in words, nothing sent.
  await risk.getByLabel("Probability (%)").fill("100");
  await risk.getByLabel("by (business days)").fill("4");
  await risk.getByRole("button", { name: "Save", exact: true }).click();
  await expect(
    risk
      .getByRole("alert")
      .filter({ hasText: "task and the business days it adds together" }),
  ).toBeVisible();
  expect(sent).toHaveLength(0);
  // Fix it and add a cost.
  await risk
    .getByLabel("Delays task")
    .selectOption({ label: "Build the thing" });
  await risk.getByLabel("Adds cost").fill("40");
  await risk.getByLabel("Currency").fill("GBP");
  await risk.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent.map((s) => s.path)).toEqual([
    `/risks/${RISK_ID}/schedule-impact`,
    `/risks/${RISK_ID}/cost-impact`,
  ]);
  expect(sent[0]?.body).toEqual({
    task_pid: T1,
    impact_days: 4,
    probability_percent: 100,
  });
  expect(sent[1]?.body).toEqual({
    cost_impact_minor: 4000,
    cost_currency: "GBP",
    probability_percent: 100,
  });
});

test("budget line range: the high cannot be below the planned amount; a valid range is sent in minor units", async ({
  page,
}) => {
  const sent: { method: string; path: string; body: unknown }[] = [];
  await stubGovernance(page, sent);
  await page.goto(`/en-001/plans/${PLAN}/governance`);
  await expect(
    page.getByText("No range: the simulation uses its fallback band"),
  ).toBeVisible();
  const range = page.locator("details.line-range");
  await range.locator("summary").click();
  await range.getByLabel("Low", { exact: true }).fill("8000");
  await range.getByLabel("High", { exact: true }).fill("5000");
  await range.getByRole("button", { name: "Save range" }).click();
  await expect(
    range
      .getByRole("alert")
      .filter({ hasText: "high amount cannot be below the planned amount" }),
  ).toBeVisible();
  expect(sent).toHaveLength(0);
  await range.getByLabel("High", { exact: true }).fill("16000");
  await range.getByRole("button", { name: "Save range" }).click();
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0]?.body).toEqual({ low_minor: 800_000, high_minor: 1_600_000 });
});

test("the governance page with its new input forms open passes axe", async ({
  page,
}) => {
  await stubGovernance(page, []);
  await page.goto(`/en-001/plans/${PLAN}/governance`);
  const risk = page.locator("details.risk-inputs");
  await risk.locator("summary").click();
  await page
    .getByText("No range: the simulation uses its fallback band")
    .click();
  await expect(page.getByLabel("Probability (%)")).toBeVisible();
  await audit(page);
});

// AU-145: the day of the run is the deployment's, not the one in UTC.
test("schedule risk: the run is dated by the deployment's day", async ({
  page,
}) => {
  await page.clock.setFixedTime(new Date("2026-12-31T23:30:00Z"));
  await stub(page, {
    [`GET /api/plans/${PLAN}/schedule-risk`]: RISK,
    "GET /api/settings/today-time-zone": { today: "2027-01-01" },
  });
  await page.goto(`/en-001/plans/${PLAN}/schedule-risk`);
  await expect(page.getByText(/Run on 1 Jan 2027/)).toBeVisible();
});

// AU-180: every link is sent, so a list filled from the old ones would undo the save before.
test("a milestone's tasks opened again before their save is answered show what was saved", async ({
  page,
}) => {
  const links: { task_pid: string }[] = [];
  const sent: unknown[] = [];
  const task = (pid: string, title: string) => ({ pid, title, status: "todo" });
  await stub(page, {
    "GET /api/milestones": () => ({
      as_of: "2026-10-05",
      due_soon_days: 14,
      at_risk_days: 5,
      summary: { by_status: {}, by_schedule_state: {} },
      note: "",
      milestones: [
        {
          pid: "m1",
          plan_pid: PLAN,
          name: "Beta",
          kind: "milestone",
          due: "2026-10-12",
          completion_mode: "manual",
          achieved: false,
          status: "due_soon",
          schedule: { state: "no_forecast", unforecast_tasks: [] },
          linked_tasks: links.length,
          open_tasks: links.length,
          links: [...links],
          slip: {
            original_due: "2026-10-12",
            reschedules: 0,
            later_moves: 0,
            net_days: 0,
          },
        },
      ],
    }),
    [`GET /api/plans/${PLAN}/tasks`]: {
      tasks: [task(T1, "Build"), task(T2, "Test")],
      counts: {},
    },
    [`PUT /api/plans/${PLAN}/milestones/m1/tasks`]: (
      _: Route,
      body: unknown,
    ) => {
      sent.push(body);
      const picked = (body as { task_pids: string[] }).task_pids;
      links.splice(0, links.length, ...picked.map((p) => ({ task_pid: p })));
      return {};
    },
  });
  await page.goto("/en-001/milestones");
  const part = page
    .locator("details")
    .filter({ hasText: "Tasks it waits for" });
  const summary = part.locator("summary");
  await summary.click();
  const build = part.getByRole("checkbox", { name: "Build" });
  await build.check();
  const save = part.getByRole("button", { name: "Save" });
  await whileSaving(page, /\/m1\/tasks$/, save, async () => {
    await summary.click();
    await summary.click();
    await expect(build).not.toBeChecked();
    await part.getByRole("checkbox", { name: "Test" }).check();
  });
  await expect(build).toBeChecked();
  await save.click();
  await expect
    .poll(() => sent)
    .toMatchObject([{ task_pids: [T1] }, { task_pids: [T1, T2] }]);
});
