// AU-180: a page made of several forms saves one of them and reads itself again. What is typed in the others stays, and so does
// what was typed in a form the service refused. Each test types in one part, saves another, and looks at the first.
import { test, expect, type Page } from "./test";
import { PID, settle } from "./fixtures";

/** Answer each read with what `reads` gives for its path, and each write with `{}` or the given refusal. */
async function stub(
  page: Page,
  reads: Record<string, unknown>,
  write: (path: string) => { status?: number; json: unknown } = () => ({
    json: {},
  }),
) {
  const sent: string[] = [];
  await page.route("**/api/proxy/api/**", (route) => {
    const path = new URL(route.request().url()).pathname
      .replace(/^\/api\/proxy\/api\//, "")
      .replace(`plans/${PID}/`, "");
    if (route.request().method() !== "GET") {
      sent.push(path);
      return route.fulfill(write(path));
    }
    return path in reads
      ? route.fulfill({ json: reads[path] })
      : route.fulfill({ status: 404, json: { error: "unhandled in stub" } });
  });
  return sent;
}

const REFUSED = { status: 422, json: { code: "unprocessable" } };

const risk = (pid: string, title: string) => ({
  pid,
  title,
  mitigation: null,
  probability: 3,
  impact: 3,
  exposure: 9,
  status: "open",
  task_pid: null,
  schedule_impact_days: null,
  probability_percent: null,
  cost_impact_minor: null,
  cost_currency: null,
});
const line = (pid: string, description: string) => ({
  pid,
  category: "capex",
  description,
  currency: "GBP",
  planned_minor: 10000,
  actual_minor: 0,
  low_minor: null,
  high_minor: null,
});
const benefit = (pid: string, title: string) => ({
  pid,
  title,
  category: "quality",
  currency: "GBP",
  target_minor: 10000,
  realized_minor: 0,
  target_note: null,
  status: "planned",
  expected_on: null,
  recurrence: null,
  annualized_minor: null,
  classification: null,
  kpi_pid: null,
});

const GOVERNANCE = {
  governance: {
    pid: PID,
    name: "Apollo",
    stage: null,
    next_gate: null,
    gate_reviews: 0,
    latest_review: null,
    risks: { open: 2, materialized: 0, max_exposure: 9, total_exposure: 18 },
    budget: [],
  },
  "gate-reviews": { stage: null, next_gate: null, reviews: [] },
  risks: [risk("r1", "Supplier fails"), risk("r2", "Late delivery")],
  "budget-lines": {
    lines: [line("l1", "Servers"), line("l2", "Licences")],
    totals: [],
  },
  benefits: { benefits: [benefit("b1", "Fewer calls")], totals: [] },
  objectives: [],
  milestones: [],
  allocations: [],
};

async function openGovernance(page: Page) {
  await page.goto(`/en-001/plans/${PID}/governance`);
  await expect(page.getByText("Supplier fails")).toBeVisible();
  await settle(page);
  await page
    .locator("details")
    .evaluateAll((all) =>
      all.forEach((d) => ((d as HTMLDetailsElement).open = true)),
    );
}

test("a refused governance form keeps what was typed", async ({ page }) => {
  const sent = await stub(page, GOVERNANCE, () => REFUSED);
  await openGovernance(page);
  const refuse = async (
    placeholder: string,
    text: string,
    rest: Array<[string, string]> = [],
  ) => {
    const box = page.getByPlaceholder(placeholder, { exact: true });
    const form = page.locator("form").filter({ has: box });
    await box.fill(text);
    for (const [css, value] of rest) await form.locator(css).fill(value);
    const before = sent.length;
    await form.locator('button[type="submit"]').click();
    await expect.poll(() => sent.length).toBe(before + 1);
    await expect(page.getByRole("alert").first()).toBeVisible();
    await expect(box).toHaveValue(text);
    for (const [css, value] of rest)
      await expect(form.locator(css)).toHaveValue(value);
  };
  await refuse("New risk", "Strike");
  await refuse("New budget line", "Desks", [
    ['input[maxlength="3"]', "GBP"],
    ['input[inputmode="decimal"]', "100"],
  ]);
  await refuse("New benefit", "Fewer errors");
  await refuse("New milestone", "Go-live", [
    ['input[type="date"]', "2027-01-29"],
  ]);
  await refuse("worker:<uuid>", "worker:w1");
  for (const name of ["amount", "realize"]) {
    const box = page.locator(`input[name="${name}"]`).first();
    await box.fill("12");
    const before = sent.length;
    await box.press("Enter");
    await expect.poll(() => sent.length).toBe(before + 1);
    await expect(page.getByRole("alert").first()).toBeVisible();
    await expect(box).toHaveValue("12");
  }
});

test("saving one risk or budget line keeps what is typed for another", async ({
  page,
}) => {
  const sent = await stub(page, GOVERNANCE);
  await openGovernance(page);
  const chance = page.locator('details.risk-inputs input[max="100"]');
  await chance.nth(1).fill("40");
  const low = page.locator("details.line-range input").nth(2);
  await low.fill("90");
  const amounts = page.locator('input[name="amount"]');
  await amounts.nth(1).fill("7");
  // The other risk is saved, and the page reads everything again.
  await chance.nth(0).fill("10");
  await page.locator("details.risk-inputs select").nth(0).focus();
  await page
    .locator("details.risk-inputs")
    .nth(0)
    .locator('input[type="text"][inputmode="decimal"]')
    .fill("5");
  await page
    .locator("details.risk-inputs")
    .nth(0)
    .locator('input[maxlength="3"]')
    .fill("GBP");
  const again = page.waitForResponse(/\/risks$/);
  await page
    .locator("details.risk-inputs")
    .nth(0)
    .locator('button[type="submit"]')
    .click();
  await again;
  await expect.poll(() => sent.length).toBeGreaterThan(0);
  // The saved one shows what the service has (the stub stored nothing), so the page has been drawn again.
  await expect(chance.nth(0)).toHaveValue("");
  await expect(chance.nth(1)).toHaveValue("40");
  await expect(low).toHaveValue("90");
  await expect(amounts.nth(1)).toHaveValue("7");
});

// An amount typed in pounds is not an amount in the currency that a colleague has just stored.
test("a typed cost keeps its currency, and a typed delay its task, when someone else changed them", async ({
  page,
}) => {
  const stored = {
    ...risk("r2", "Late delivery"),
    task_pid: "t1",
    schedule_impact_days: 5,
    probability_percent: 20,
    cost_impact_minor: 10000,
    cost_currency: "GBP",
  };
  const task = (pid: string, title: string) => ({ pid, title, status: "todo" });
  const reads: Record<string, unknown> = {
    ...GOVERNANCE,
    risks: [risk("r1", "Supplier fails"), stored],
    tasks: { tasks: [task("t1", "Build"), task("t2", "Test")], counts: {} },
  };
  await stub(page, reads);
  await openGovernance(page);
  const inputs = (n: number) => page.locator("details.risk-inputs").nth(n);
  const cost = inputs(1).locator('input[inputmode="decimal"]');
  const currency = inputs(1).locator('input[maxlength="3"]');
  await expect(currency).toHaveValue("GBP");
  await cost.fill("250");
  await inputs(1).locator('input[max="365"]').fill("9");
  reads.risks = [
    risk("r1", "Supplier fails"),
    {
      ...stored,
      task_pid: "t2",
      probability_percent: 60,
      cost_impact_minor: 9000,
      cost_currency: "EUR",
    },
  ];
  await inputs(0).locator('input[max="100"]').fill("10");
  await inputs(0).locator('input[inputmode="decimal"]').fill("5");
  await inputs(0).locator('input[maxlength="3"]').fill("GBP");
  await inputs(0).locator('button[type="submit"]').click();
  // What nobody typed in here is the colleague's; the line above the form says what is stored.
  await expect(inputs(1).locator('input[max="100"]')).toHaveValue("60");
  await expect(inputs(1).locator("summary")).toContainText("EUR");
  await expect(cost).toHaveValue("250");
  await expect(currency).toHaveValue("GBP");
  await expect(inputs(1).locator("select")).toHaveValue("t1");
});

test("a typed cap keeps its currency when someone else changed it", async ({
  page,
}) => {
  const cap = (cap_minor: number, currency: string) => ({
    kind: "p80_cap",
    count: null,
    date: null,
    cap_minor,
    currency,
  });
  const reads: Record<string, unknown> = {
    [`plans/${PID}`]: { pid: PID, name: "Apollo", kind: "Program" },
    "planned-gates": { planned_gates: [] },
    "programme-status": { status: "active", history: [] },
    "delivery-model": {
      delivery_model: null,
      delivery_owner: null,
      delivered_by_organization: null,
      reporting_method: "evm",
    },
    organizations: { organizations: [] },
    triage: { triage: null, history: [] },
    thresholds: { thresholds: [cap(10000, "GBP")] },
  };
  await stub(page, reads);
  await page.goto(`/en-001/plans/${PID}/programme`);
  const form = page.locator("form.threshold").nth(2);
  const amount = form.locator('input[inputmode="decimal"]');
  const currency = form.locator('input[maxlength="3"]');
  await expect(currency).toHaveValue("GBP");
  await amount.fill("250");
  reads.thresholds = { thresholds: [cap(9000, "EUR")] };
  const packs = page.locator("form.threshold").nth(0);
  await packs.getByRole("spinbutton").fill("4");
  await packs.locator('button[type="submit"]').click();
  await expect(form.locator("p").first()).toContainText("90");
  await expect(amount).toHaveValue("250");
  await expect(currency).toHaveValue("GBP");
});

test("classifying one benefit keeps what is chosen for another", async ({
  page,
}) => {
  await stub(page, {
    benefits: {
      benefits: [benefit("b1", "Fewer calls"), benefit("b2", "Faster answers")],
      totals: [],
    },
    kpis: { as_of: "2026-12-01", kpis: [], summary: {}, note: "" },
  });
  await page.goto(`/en-001/plans/${PID}/benefits`);
  const [one, two] = ["Fewer calls", "Faster answers"].map((name) =>
    page.getByRole("article", { name }),
  );
  await two!.getByLabel("Recurs").selectOption("recurring");
  await two!.getByLabel("Yearly amount (GBP)").fill("300");
  await one!.getByLabel("Classification").selectOption("cash_releasing");
  await one!.getByRole("button", { name: "Save the classification" }).click();
  await expect(one!.getByRole("status").first()).toHaveText(
    "Classification saved.",
  );
  await expect(two!.getByLabel("Recurs")).toHaveValue("recurring");
  await expect(two!.getByLabel("Yearly amount (GBP)")).toHaveValue("300");
});

test("setting one tolerance keeps what is typed for another", async ({
  page,
}) => {
  const dimension = (name: string) => ({
    dimension: name,
    unit: "u",
    basis: "x",
    status: "not_set",
    limit: null,
    source: "none",
  });
  const tolerances = {
    plan_pid: PID,
    plan_name: "Apollo",
    overall: "not_set",
    as_of: "2026-12-01T10:00:00Z",
    dimensions: ["time", "cost", "risk", "resources"].map(dimension),
    how_to_read: "x",
  };
  await stub(page, { tolerances }, () => ({ json: tolerances }));
  await page.goto(`/en-001/plans/${PID}/tolerances`);
  const cost = page.getByRole("region", { name: /Cost/ });
  const time = page.getByRole("region", { name: /Time/ });
  await cost.getByRole("spinbutton").first().fill("10");
  await cost.getByRole("textbox").fill("Agreed with the board");
  await time.getByRole("spinbutton").first().fill("5");
  await time.getByRole("button", { name: "Set the limit" }).click();
  await expect(page.getByRole("status")).toContainText("Saved the Time limit.");
  await expect(cost.getByRole("spinbutton").first()).toHaveValue("10");
  await expect(cost.getByRole("textbox")).toHaveValue("Agreed with the board");
});

test("inviting a guest keeps the members typed and not yet saved", async ({
  page,
}) => {
  await stub(page, {
    access: { plan_pid: PID, private: false, members: [] },
    guests: [],
  });
  await page.goto(`/en-001/plans/${PID}/access`);
  const user = "3f2c6b7e-0000-4000-8000-000000000002";
  await page.getByRole("checkbox", { name: /^Private/ }).check();
  await page.getByLabel(/^Members/).fill(user);
  const invite = page.locator("form").filter({
    has: page.getByRole("button", { name: "Grant access" }),
  });
  await invite.getByRole("textbox").first().fill(user);
  await invite.locator('button[type="submit"]').click();
  await expect(page.getByTestId("access-notice")).toBeVisible();
  await expect(page.getByRole("checkbox", { name: /^Private/ })).toBeChecked();
  await expect(page.getByLabel(/^Members/)).toHaveValue(user);
});

test("each form of the programme page keeps what is typed when another is saved", async ({
  page,
}) => {
  let refuse = false;
  await stub(
    page,
    {
      [`plans/${PID}`]: { pid: PID, name: "Apollo", kind: "Program" },
      "planned-gates": {
        planned_gates: [{ gate: "g1_feasibility", planned_on: "2026-12-01" }],
      },
      "programme-status": { status: "active", history: [] },
      "delivery-model": {
        delivery_model: null,
        delivery_owner: null,
        delivered_by_organization: null,
        reporting_method: "evm",
      },
      organizations: { organizations: [] },
      triage: { triage: null, history: [] },
      thresholds: { thresholds: [] },
    },
    () => (refuse ? REFUSED : { json: {} }),
  );
  await page.goto(`/en-001/plans/${PID}/programme`);
  await expect(
    page.getByRole("heading", { name: "Programme status", exact: true }),
  ).toBeVisible();
  await settle(page);

  // The delivery model is chosen; the reporting method is saved.
  const model = page
    .locator("select")
    .filter({ has: page.locator('option[value="central_product"]') });
  await model.selectOption("central_product");
  const product = page.locator('input[value="product"]');
  await product.check();
  await page
    .locator("form")
    .filter({ has: product })
    .locator('button[type="submit"]')
    .click();
  // Saved, so it shows what the service has: the stub stored nothing.
  await expect(page.locator('input[value="evm"]')).toBeChecked();
  await expect(model).toHaveValue("central_product");

  // One threshold is typed; another is saved.
  const packs = page.locator("form.threshold").nth(0);
  const past = page.locator("form.threshold").nth(1);
  await past.locator('input[type="date"]').fill("2027-03-31");
  await packs.getByRole("spinbutton").fill("4");
  await packs.locator('button[type="submit"]').click();
  await expect(packs.getByRole("spinbutton")).toHaveValue("");
  await expect(past.locator('input[type="date"]')).toHaveValue("2027-03-31");

  // A date the service refused stays in its box.
  refuse = true;
  const gate = page.locator('input[type="date"]').first();
  await gate.fill("2027-02-01");
  await page.getByRole("button", { name: "Save the gate dates" }).click();
  await expect(page.getByRole("alert").first()).toBeVisible();
  await expect(gate).toHaveValue("2027-02-01");
});

test("naming a role member keeps the types ticked for the plan", async ({
  page,
}) => {
  const type = (key: string, label: string) => ({
    key,
    label,
    labels: {},
    position: 0,
    retired: false,
  });
  const sent = await stub(page, {
    "role-members": { enforced: false, members: [] },
    "organization-roles": [
      {
        key: "lead",
        label: "Lead",
        labels: {},
        permissions: [],
        retired: false,
      },
    ],
    "issue-types": [type("bug", "Bug"), type("risk", "Risk")],
    workflows: [],
  });
  await page.route(/\/plans\/[^/]+\/issue-types$/, (r) =>
    r.fulfill({ json: { types: ["bug"] } }),
  );
  await page.goto(`/en-001/plans/${PID}/issue-settings`);
  const second = page.getByRole("checkbox", { name: "Risk" });
  await second.check();
  const member = page.locator("form").filter({ has: page.locator("select") });
  await member.getByRole("textbox").first().fill("person:ann");
  await member.locator("select").first().selectOption("lead");
  await member.locator('button[type="submit"]').first().click();
  await expect.poll(() => sent.length).toBe(1);
  await expect(page.getByRole("status").first()).toHaveText("Saved.");
  await expect(second).toBeChecked();
});

test("saving one issue type keeps what is typed for another, and for a role", async ({
  page,
}) => {
  const item = (key: string, label: string) => ({
    key,
    label,
    labels: {},
    position: 0,
    retired: false,
  });
  await stub(page, {
    "issue-types": [item("bug", "Bug"), item("risk", "Risk")],
    "organization-roles": [
      { ...item("lead", "Lead"), description: null, permissions: [] },
    ],
    workflows: [],
  });
  await page.goto("/en-001/issue-settings");
  const words = (name: string) =>
    page.getByLabel(
      `Translations (language=name, separated by semicolons): ${name}`,
    );
  await words("Risk").fill("cy=Risg");
  await words("Lead").fill("cy=Arweinydd");
  const right = page.getByRole("checkbox", {
    name: "Move issues: Lead",
    exact: true,
  });
  await right.check();
  await words("Bug").fill("cy=Nam");
  await page.getByRole("button", { name: "Save: Bug" }).click();
  await expect(page.getByRole("status").first()).toHaveText("Saved.");
  // Saved, so it shows what the service has: the stub stored nothing.
  await expect(words("Bug")).toHaveValue("");
  await expect(words("Risk")).toHaveValue("cy=Risg");
  await expect(words("Lead")).toHaveValue("cy=Arweinydd");
  await expect(right).toBeChecked();
});

test("removing one goal keeps the edit of another, on that goal", async ({
  page,
}) => {
  const goal = (index: number, title: string) => ({ index, title });
  await stub(
    page,
    { goals: [goal(0, "Ship"), goal(1, "Retire"), goal(2, "Train")] },
    () => ({ json: [goal(0, "Retire"), goal(1, "Train")] }),
  );
  await page.goto(`/en-001/plans/${PID}/goals`);
  const items = page.getByTestId("goals").getByRole("listitem");
  await items.nth(1).getByRole("button", { name: "Change" }).click();
  await items.nth(1).getByRole("textbox").first().fill("Retire it in May");
  await items.nth(0).getByRole("button", { name: "Remove" }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(items).toHaveCount(2);
  await expect(items.nth(0).getByRole("heading")).toHaveText("Retire");
  await expect(items.nth(0).getByRole("textbox").first()).toHaveValue(
    "Retire it in May",
  );
});

test("a reading of one KPI keeps the edit of another", async ({ page }) => {
  const kpi = (pid: string, name: string) => ({
    kpi: {
      pid,
      plan_pid: null,
      objective_pid: null,
      name,
      description: null,
      unit: null,
      direction: "higher_better",
      target_value: 95,
      red_value: 80,
      cadence: null,
      owner_ref: null,
    },
    status: "no_data",
    latest: null,
    trend: null,
    stale: null,
    readings: 0,
  });
  await stub(page, {
    kpis: {
      as_of: "2026-12-01",
      note: "",
      summary: { green: 0, amber: 0, red: 0, no_data: 2 },
      kpis: [kpi("k1", "Uptime"), kpi("k2", "Speed")],
    },
  });
  await page.goto("/en-001/kpis");
  const [one, two] = ["Uptime", "Speed"].map((name) =>
    page.getByRole("article", { name }),
  );
  await expect(two!).toBeVisible();
  await page
    .locator("article details")
    .evaluateAll((all) =>
      all.forEach((d) => ((d as HTMLDetailsElement).open = true)),
    );
  await two!.getByLabel("Name").fill("Speed of answers");
  await one!.getByLabel("Name").fill("Up");
  const read = page.waitForResponse(/\/api\/kpis(\?|$)/);
  await one!.getByRole("button", { name: "Save" }).click();
  await read;
  await expect(one!.getByLabel("Name")).toHaveValue("Uptime");
  await expect(two!.getByLabel("Name")).toHaveValue("Speed of answers");
});

test("saving one objective keeps the edit of another", async ({ page }) => {
  const objective = (pid: string, title: string) => ({
    objective: { pid, title, description: null, period: null },
    score_basis_points: null,
    measured: false,
    single_currency: true,
    key_results: [],
  });
  await stub(page, {
    okrs: {
      period: null,
      as_of: "2026-12-01T00:00:00Z",
      note: "",
      objectives: [objective("o1", "Grow"), objective("o2", "Learn")],
    },
  });
  await page.goto("/en-001/okrs");
  const [one, two] = ["Grow", "Learn"].map((name) =>
    page.getByRole("article", { name }),
  );
  await expect(two!).toBeVisible();
  await page
    .locator("article details")
    .evaluateAll((all) =>
      all.forEach((d) => ((d as HTMLDetailsElement).open = true)),
    );
  const title = (card: typeof one) =>
    card!
      .locator("form")
      .filter({ has: page.getByLabel("Period") })
      .getByLabel("Title");
  await title(two).fill("Learn faster");
  await title(one).fill("Grow more");
  const read = page.waitForResponse(/\/api\/okrs(\?|$)/);
  await one!
    .locator("form")
    .filter({ has: page.getByLabel("Period") })
    .locator('button[type="submit"]')
    .click();
  await read;
  await expect(title(one)).toHaveValue("Grow");
  await expect(title(two)).toHaveValue("Learn faster");
});

test("making the task of one action keeps what is typed for another", async ({
  page,
}) => {
  const action = (index: number, text: string) => ({
    index,
    kind: "action",
    text,
    link: null,
    task_pid: null as string | null,
  });
  const held = {
    pid: "m2",
    title: "Kick-off",
    scheduled_on: "2026-11-03",
    status: "held",
    held_on: "2026-11-04",
    minutes: "Priya will order the racks by the tenth.",
    agenda: [],
    outcomes: [action(0, "Order the racks"), action(1, "Book the room")],
  };
  await stub(page, { meetings: [held], "meetings/m2": held }, (path) => {
    if (path.endsWith("/preview"))
      return {
        json: {
          meeting: "m2",
          counts: { ready: 1, dropped: 0 },
          items: [{ index: 0, status: "ready", assignee: null }],
        },
      };
    held.outcomes[0]!.task_pid = "t-new";
    return {
      json: {
        meeting: "m2",
        created: [{ index: 0, outcome: 0, task_pid: "t-new" }],
      },
    };
  });
  await page.goto(`/en-001/plans/${PID}/meetings`);
  await page.getByRole("button", { name: "Open the meeting Kick-off" }).click();
  const tasks = page.getByRole("region", { name: "Tasks from the actions" });
  // The second is written and left for later; its fields show only while it is chosen.
  const second = tasks.getByLabel("Propose a task for action 2");
  const title = tasks.getByLabel(
    "Task title for action 2 (up to 200 characters)",
  );
  await second.check();
  await title.fill("Book the big room");
  await second.uncheck();
  await tasks.getByLabel("Propose a task for action 1").check();
  await tasks
    .getByLabel("Passage of the minutes for action 1 (at least 8 characters)")
    .fill("order the racks");
  await tasks.getByRole("button", { name: "Check the proposals" }).click();
  await tasks.getByRole("button", { name: "Create the tasks" }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(tasks.getByRole("group")).toHaveCount(1);
  await second.check();
  await expect(title).toHaveValue("Book the big room");
});
