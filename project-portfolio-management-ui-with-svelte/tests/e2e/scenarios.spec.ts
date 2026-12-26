// NC-1 slice 12 part (g) (NC-7): choosing a portfolio on /scenarios, in a real browser over a stubbed service. The
// efficient frontier's rules said first and checked before anything is asked (the ten steps the service assumes not
// sent), drawn as a chart with a table twin, each point's choice plan by plan with why a plan was left out, and a point
// saved as a draft; a generated draft's name and cap checked first, its body and its choice; a committed scenario
// rolled back after a question (Cancel sends nothing), and its 409 in the catalogue's words. Every stub that would
// carry the service's English carries "service text", which never shows. Welsh; axe with the forms open.

import { test, expect, type Page } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { PID, settle, stubPlansApi } from "./fixtures";

const UNKNOWN = "99999999-9999-4999-8999-999999999999";
const RATIONALE_AT_1000 = [
  { pid: PID, included: true, score: 62.5, cost_minor: 80000 },
  {
    pid: "22222222-2222-4222-8222-222222222222",
    included: false,
    reason: "no_score",
    cost_minor: 0,
  },
  { pid: UNKNOWN, included: false, reason: "must_include_conflict" },
];

async function stub(
  page: Page,
  opts: { rollbackStatus?: number; generateStatus?: number } = {},
) {
  const scenarios = [
    {
      pid: "s1",
      name: "Roomy",
      description: null,
      status: "draft",
      budget_cap_minor: 100000,
      currency: "GBP",
      committed_at: null,
    },
    {
      pid: "s2",
      name: "Chosen",
      description: null,
      status: "committed",
      budget_cap_minor: 50000,
      currency: "GBP",
      committed_at: "2026-11-01T09:00:00Z",
    },
  ];
  const sent: Array<{ method: string; path: string; body?: unknown }> = [];
  await stubPlansApi(page);
  await page.route(/\/api\/scenarios/, async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const path = url.pathname.replace(/^\/api\/proxy/, "");
    if (req.method() === "GET") {
      if (path === "/api/scenarios") return route.fulfill({ json: scenarios });
      if (path === "/api/scenarios/frontier") {
        sent.push({ method: "GET", path: `${path}${url.search}` });
        return route.fulfill({
          json: {
            currency: "GBP",
            value: "service text",
            points: [
              {
                budget_cap_minor: 0,
                value: 0,
                cost_minor: 0,
                cost_incomplete: [],
                included: 0,
                dominated: false,
                rationale: [],
              },
              {
                budget_cap_minor: 100000,
                value: 62.5,
                cost_minor: 80000,
                cost_incomplete: [],
                included: 1,
                dominated: false,
                rationale: RATIONALE_AT_1000,
              },
              {
                budget_cap_minor: 200000,
                value: 62.5,
                cost_minor: 80000,
                cost_incomplete: [],
                included: 1,
                dominated: true,
                rationale: RATIONALE_AT_1000,
              },
            ],
          },
        });
      }
      return route.fulfill({ json: {} });
    }
    const body = req.postDataJSON();
    sent.push({ method: req.method(), path, body });
    if (path === "/api/scenarios/generate") {
      if (opts.generateStatus)
        return route.fulfill({
          status: opts.generateStatus,
          json: { code: "unprocessable", detail: "service text" },
        });
      scenarios.push({
        pid: `g${scenarios.length}`,
        name: body.name,
        description: null,
        status: "draft",
        budget_cap_minor: body.budget_cap_minor ?? null,
        currency: body.currency ?? null,
        committed_at: null,
      });
      return route.fulfill({
        json: {
          pid: "g1",
          name: "service text",
          status: "draft",
          rationale: RATIONALE_AT_1000,
        },
      });
    }
    if (path.endsWith("/rollback")) {
      if (opts.rollbackStatus) {
        scenarios[1]!.status = "draft";
        return route.fulfill({
          status: opts.rollbackStatus,
          json: { code: "conflict", detail: "service text" },
        });
      }
      scenarios[1]!.status = "draft";
      return route.fulfill({ json: scenarios[1] });
    }
    return route.fulfill({ json: {} });
  });
  return sent;
}

test("a committed scenario with a deleted member is not told it cannot be committed (AU-139)", async ({
  page,
}) => {
  await stub(page);
  const evaluation = {
    planned_by_currency: [["GBP", 150000]],
    total_exposure: 0,
    total_alignment: 0,
    violations: [`member ${UNKNOWN} is missing: it was deleted`],
  };
  await page.route("**/api/scenarios/s2/evaluate", (r) =>
    r.fulfill({
      json: {
        pid: "s2",
        name: "Tight",
        status: "committed",
        feasible: false,
        evaluation,
      },
    }),
  );
  await page.goto("/en-001/scenarios");
  await page
    .getByRole("row", { name: /committed/i })
    .getByRole("button", { name: "Evaluate" })
    .click();
  await expect(page.getByTestId("violations").getByRole("listitem")).toHaveText(
    "#99999999 has been deleted. It is in no figure.",
  );
});

test("a scenario that cannot be chosen says why, in the reader's language (AU-139)", async ({
  page,
}) => {
  await stub(page);
  await page.route("**/api/scenarios/s1/evaluate", (r) =>
    r.fulfill({
      json: {
        pid: "s1",
        name: "Roomy",
        status: "draft",
        feasible: false,
        evaluation: {
          planned_by_currency: [["GBP", 150000]],
          total_exposure: 0,
          total_alignment: 0,
          missing_members: [UNKNOWN],
          violations: [
            "budget cap exceeded: 150000 > 100000 GBP (minor units)",
            `member ${UNKNOWN} is missing: it was deleted`,
            `must-include member ${PID} is missing`,
            "a rule of a later service",
          ],
        },
      },
    }),
  );
  await page.goto("/en-001/scenarios");
  await page.getByRole("button", { name: "Evaluate" }).first().click();
  const why = page.getByTestId("violations");
  await expect(why.getByRole("listitem")).toHaveText([
    "The planned cost, £1,500.00, is over the cap of £1,000.00.",
    "#99999999 was deleted. It is in no figure, and the scenario cannot be committed: make it again without it.",
    "Website replatform must be included, and is not.",
    "a rule of a later service",
  ]);
  await expect(why.getByText("a rule of a later service")).toHaveAttribute(
    "lang",
    "en",
  );
});

test("the frontier: its rules said first, checked before anything is asked, drawn with its table twin, and a point's choice", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto("/en-001/scenarios");
  await settle(page);
  const c = page.getByRole("region", { name: "Choosing a portfolio" });
  await expect(c).toContainText(
    "A plan with no Smart Score is left out; a plan with no budget lines costs nothing.",
  );
  await expect(
    c.getByRole("checkbox", { name: "Website replatform" }),
  ).toBeVisible();
  const f = c.getByRole("region", { name: "Efficient frontier" });
  await expect(f).toContainText("Spread 2 to 50 caps evenly");
  await f.getByLabel("Currency of the costs (three letters)").fill("12");
  await f.getByLabel("How many caps (empty for 10)").fill("1");
  await f.getByRole("button", { name: "Draw the frontier" }).click();
  await expect(f.getByRole("alert")).toHaveText(
    "Give the currency as three letters. The number of caps must be a whole number from 2 to 50.",
  );
  expect(sent).toEqual([]);
  await f.getByLabel("Currency of the costs (three letters)").fill("gbp");
  await f.getByLabel("How many caps (empty for 10)").fill("10");
  await f.getByRole("button", { name: "Draw the frontier" }).click();
  await expect(page.getByTestId("frontier-chart")).toContainText(
    "3 budget caps. The most value, 62.5, costs £800.00. 1 cap buys no more value than a cheaper one.",
  );
  expect(sent).toEqual([
    { method: "GET", path: "/api/scenarios/frontier?currency=GBP" },
  ]);
  const table = page.getByTestId("frontier-table");
  await expect(
    table.getByRole("row", {
      name: /£2,000\.00.*No: a cheaper cap reaches as much/,
    }),
  ).toBeVisible();
  await f.getByRole("button", { name: "Show the choice at £1,000.00" }).click();
  const choice = c.getByRole("region", {
    name: "What a cap of £1,000.00 chooses",
  });
  await expect(choice).toContainText("1 plan chosen of 3.");
  await expect(
    choice.getByRole("row", {
      name: /Website replatform.*✓ chosen.*62\.5.*£800\.00/,
    }),
  ).toBeVisible();
  await expect(choice).toContainText(
    "it has no Smart Score, which is not a score of zero",
  );
  await expect(choice).toContainText(
    "A plan you cannot read, or that no longer exists",
  );
  await expect(choice).toContainText(
    "it must be included, but it is not a plan you can read",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
});

test("named caps and the plans to include are sent; a point is saved as a draft in the page's own words", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto("/en-001/scenarios");
  await settle(page);
  const c = page.getByRole("region", { name: "Choosing a portfolio" });
  await c.getByRole("checkbox", { name: "Website replatform" }).check();
  const f = c.getByRole("region", { name: "Efficient frontier" });
  await f.getByLabel("Currency of the costs (three letters)").fill("GBP");
  await f.getByRole("radio", { name: "Caps I name" }).check();
  await f
    .getByLabel("Budget caps, one per line (up to 50)")
    .fill("0\n1000\n2,000");
  await f.getByRole("button", { name: "Draw the frontier" }).click();
  await expect(page.getByTestId("frontier-table")).toBeVisible();
  await f
    .getByRole("button", { name: "Save the choice at £1,000.00 as a draft" })
    .click();
  await expect(f.getByRole("status")).toHaveText(
    "Draft Frontier at £1,000.00 saved; it is in the list above.",
  );
  expect(sent).toEqual([
    {
      method: "GET",
      path: `/api/scenarios/frontier?currency=GBP&caps=0%2C100000%2C200000&must_include=${PID}`,
    },
    {
      method: "POST",
      path: "/api/scenarios/generate",
      body: {
        name: "Frontier at £1,000.00",
        budget_cap_minor: 100000,
        currency: "GBP",
        must_include: [PID],
      },
    },
  ]);
  await expect(
    page.getByRole("row", { name: /Frontier at £1,000\.00/ }).first(),
  ).toBeVisible();
  await expect(page.getByText("service text")).toHaveCount(0);
});

test("a generated draft: its name and cap checked first, the body, its choice; a refusal in the catalogue's words", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto("/en-001/scenarios");
  await settle(page);
  const g = page.getByRole("region", { name: "Generate a draft" });
  await expect(g).toContainText("A name is needed, at most 1024 bytes.");
  await g.getByLabel("Budget cap (optional)").fill("500");
  await g.getByRole("button", { name: "Generate the draft" }).click();
  await expect(g.getByRole("alert")).toHaveText(
    "Give the draft a name. A cap needs its currency.",
  );
  expect(sent).toEqual([]);
  await g.getByLabel("Name of the draft").fill(" Spring ");
  await g.getByLabel("Currency (needed with a cap)").fill("gbp");
  await g.getByRole("button", { name: "Generate the draft" }).click();
  await expect(g.getByRole("status")).toHaveText(
    "Draft Spring saved; it is in the list above.",
  );
  expect(sent).toEqual([
    {
      method: "POST",
      path: "/api/scenarios/generate",
      body: { name: "Spring", budget_cap_minor: 50000, currency: "GBP" },
    },
  ]);
  await expect(
    page.getByRole("region", { name: "What Spring chose" }),
  ).toContainText("1 plan chosen of 3.");
  await expect(page.getByText("service text")).toHaveCount(0);
});

test("a refused draft is the catalogue's sentence", async ({ page }) => {
  await stub(page, { generateStatus: 422 });
  await page.goto("/en-001/scenarios");
  await settle(page);
  const g = page.getByRole("region", { name: "Generate a draft" });
  await g.getByLabel("Name of the draft").fill("Spring");
  await g.getByRole("button", { name: "Generate the draft" }).click();
  await expect(g.getByRole("alert")).toHaveText("The draft was refused.");
  await expect(page.getByText("service text")).toHaveCount(0);
});

test("a committed scenario is rolled back after a question; Cancel sends nothing; a draft offers no rollback", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto("/en-001/scenarios");
  await settle(page);
  await expect(
    page.getByText(
      "A committed scenario can be rolled back to a draft, after a question",
    ),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Roll back Roomy" }),
  ).toHaveCount(0);
  await page.getByRole("button", { name: "Roll back Chosen" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText(
    "Roll Chosen back to a draft? It is no longer the committed portfolio; the commitment stays in the audit trail.",
  );
  await ask.getByRole("button", { name: "Cancel" }).click();
  expect(sent).toEqual([]);
  await page.getByRole("button", { name: "Roll back Chosen" }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(page.getByText("Chosen is a draft again.")).toBeVisible();
  expect(sent).toEqual([
    { method: "POST", path: "/api/scenarios/s2/rollback", body: {} },
  ]);
  await expect(
    page.getByRole("button", { name: "Roll back Chosen" }),
  ).toHaveCount(0);
});

test("a rollback refused as no longer committed is the catalogue's sentence, and the list is read again", async ({
  page,
}) => {
  await stub(page, { rollbackStatus: 409 });
  await page.goto("/en-001/scenarios");
  await settle(page);
  await page.getByRole("button", { name: "Roll back Chosen" }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(page.getByRole("alert")).toHaveText(
    "Chosen is no longer committed, so there is nothing to roll back. The list has been read again.",
  );
  await expect(
    page.getByRole("button", { name: "Roll back Chosen" }),
  ).toHaveCount(0);
  await expect(page.getByText("service text")).toHaveCount(0);
});

test("choosing a portfolio reads in Welsh and passes axe with the frontier drawn and a choice open", async ({
  page,
}) => {
  await stub(page);
  await page.goto("/cy-001/scenarios");
  await settle(page);
  const c = page.getByRole("region", { name: "Dewis portffolio" });
  const f = c.getByRole("region", { name: "Ffin effeithlon" });
  await f.getByLabel("Arian cyfred y costau (tair llythyren)").fill("GBP");
  await f.getByRole("button", { name: "Llunio'r ffin" }).click();
  await expect(page.getByTestId("frontier-chart")).toContainText(
    "Mae'r gwerth mwyaf",
  );
  await f.getByRole("button", { name: "Dangos y dewis ar £1,000.00" }).click();
  await expect(
    c.getByRole("region", { name: "Beth mae terfyn o £1,000.00 yn ei ddewis" }),
  ).toBeVisible();
  await expect(c).toContainText(
    "nid oes ganddo Sgôr Smart, nad yw'n sgôr o sero",
  );
  await settle(page);
  const results = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    results.violations.filter(
      (v) => v.impact === "serious" || v.impact === "critical",
    ),
  ).toEqual([]);
});

// AU-180: a refused save emptied the form, so what was typed was lost.
test("a refused scenario keeps what was typed; a saved one clears the form", async ({
  page,
}) => {
  await stub(page);
  let refuse = true;
  await page.route("**/api/scenarios", (r) =>
    r.request().method() !== "POST"
      ? r.fallback()
      : refuse
        ? r.fulfill({ status: 422, json: { error: "unprocessable" } })
        : r.fulfill({ status: 201, json: { pid: "s9" } }),
  );
  await page.goto("/en-001/scenarios");
  const name = page.getByPlaceholder("Scenario name");
  const members = page.locator("form.row input").nth(1);
  const cap = page.getByPlaceholder("Budget cap (major)");
  await name.fill("Lean year");
  await members.fill(PID);
  await cap.fill("500");
  await page.getByLabel("Currency", { exact: true }).fill("GBP");
  await page.getByRole("button", { name: "Create", exact: true }).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(name).toHaveValue("Lean year");
  await expect(members).toHaveValue(PID);
  await expect(cap).toHaveValue("500");
  refuse = false;
  await page.getByRole("button", { name: "Create", exact: true }).click();
  await expect(name).toHaveValue("");
  await expect(members).toHaveValue("");
  await expect(cap).toHaveValue("");
});

test("a member pasted twice is named beside the field and nothing is sent (AU-202)", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto("/en-001/scenarios");
  const members = page.getByLabel("work-item pids (space/comma separated)");
  await page.getByPlaceholder("Scenario name").fill("Lean year");
  await members.fill(`${PID} ${UNKNOWN}, ${UNKNOWN.toUpperCase()}`);
  const create = page.getByRole("button", { name: "Create", exact: true });
  // An older message goes: one alert, and it is this one.
  const typed = await members.inputValue();
  await members.fill(PID);
  await page.getByPlaceholder("Budget cap (major)").fill("12,34");
  await create.click();
  await expect(page.getByRole("alert")).toContainText("1,234.50");
  await page.getByPlaceholder("Budget cap (major)").fill("");
  await members.fill(typed);
  await create.click();
  await expect(page.getByRole("alert")).toHaveText(
    `Give each work item once. Named more than once: ${UNKNOWN}.`,
  );
  await expect(members).toHaveAttribute("aria-invalid", "true");
  expect(sent).toEqual([]);
  await members.fill(`${PID} ${UNKNOWN}`);
  await create.click();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect
    .poll(() => sent)
    .toEqual([
      {
        method: "POST",
        path: "/api/scenarios",
        body: { name: "Lean year", plan_pids: [PID, UNKNOWN] },
      },
    ]);
});

test("a plan with no price in the currency is not shown as free (AU-203)", async ({
  page,
}) => {
  await stub(page);
  const rationale = [
    { pid: PID, included: true, score: 80, cost_incomplete: true },
    {
      pid: UNKNOWN,
      included: true,
      score: 10,
      cost_minor: 1000,
      cost_incomplete: false,
    },
  ];
  await page.route("**/api/scenarios/frontier?*", (r) =>
    r.fulfill({
      json: {
        currency: "GBP",
        value: "service text",
        points: [
          {
            budget_cap_minor: 1000,
            value: 90,
            cost_minor: 1000,
            cost_incomplete: [PID],
            included: 2,
            dominated: false,
            rationale,
          },
        ],
      },
    }),
  );
  await page.goto("/en-001/scenarios");
  const f = page.getByRole("region", { name: "Efficient frontier" });
  await f.getByLabel(/^Currency of the costs/).fill("GBP");
  await f.getByRole("button", { name: "Draw the frontier" }).click();
  const leftOut = /budget lines in currencies other than GBP, of (?!#)[^#]+\.$/;
  const caption = page.getByTestId("frontier-chart").locator("figcaption");
  await expect(caption).toContainText("costs at least £10.00.");
  await expect(caption).not.toContainText("other than");
  await expect(page.getByTestId("frontier-left-out")).toHaveText(leftOut);
  await expect(page.getByTestId("frontier-table")).toContainText(
    "at least £10.00",
  );
  await f.getByRole("button", { name: /^Show the choice/ }).click();
  await expect(page.getByText(leftOut).last()).toBeVisible();
  const chosen = page.getByTestId("choice-table");
  await expect(chosen.getByRole("row", { name: /80\.0/ })).toContainText("—");
});

test("an answer of a service that does not say which costs are whole is shown (AU-203)", async ({
  page,
}) => {
  await stub(page);
  await page.route("**/api/scenarios/frontier?*", (r) =>
    r.fulfill({
      json: {
        currency: "GBP",
        points: [
          {
            budget_cap_minor: 1000,
            value: 90,
            cost_minor: 1000,
            included: 1,
            dominated: false,
            rationale: [
              { pid: PID, included: true, score: 90, cost_minor: 1000 },
            ],
          },
        ],
      },
    }),
  );
  await page.goto("/en-001/scenarios");
  const f = page.getByRole("region", { name: "Efficient frontier" });
  await f.getByLabel(/^Currency of the costs/).fill("GBP");
  await f.getByRole("button", { name: "Draw the frontier" }).click();
  await expect(page.getByTestId("frontier-table")).toContainText("£10.00");
  await f.getByRole("button", { name: /^Show the choice/ }).click();
  await expect(page.getByTestId("choice-table")).toContainText("£10.00");
  await expect(page.getByTestId("frontier-left-out")).toHaveCount(0);
});

test("a scenario with costs outside its cap currency is not feasible and names those currencies (AU-211)", async ({
  page,
}) => {
  await stub(page);
  const answer = (pid: string, outside_cap: string[]) => ({
    pid,
    name: pid === "s1" ? "Roomy" : "Chosen",
    status: "draft",
    feasible: outside_cap.length === 0,
    evaluation: {
      planned_by_currency: [["GBP", 80000]],
      outside_cap,
      total_exposure: 0,
      total_alignment: 0,
      violations: [],
    },
  });
  await page.route(/\/api\/scenarios\/(s1|s2)\/evaluate/, (r) =>
    r.fulfill({
      json: r.request().url().includes("/s1/")
        ? answer("s1", ["EUR", "USD"])
        : answer("s2", []),
    }),
  );
  await page.route(/\/api\/scenarios\/compare/, (r) =>
    r.fulfill({
      json: {
        a: answer("s1", ["EUR", "USD"]),
        b: answer("s2", []),
        deltas: { planned_by_currency: [], exposure: 0, alignment: 0 },
        note: "service text",
      },
    }),
  );
  await page.goto("/en-001/scenarios");
  const said = "The cost in EUR, USD was not compared with the cap.";
  const outside = page.getByTestId("outside-cap");
  await page.getByRole("button", { name: "Evaluate" }).first().click();
  await expect(outside).toHaveText(said);
  await expect(page.getByText("feasible", { exact: true })).toHaveCount(0);
  // Only the scenario whose whole cost is in the cap's currency is feasible.
  await page.getByRole("button", { name: "Evaluate" }).last().click();
  await expect(page.getByText("feasible", { exact: true })).toHaveCount(1);
  await expect(outside).toHaveCount(1);
  await page.locator("form.compare select").first().selectOption("s1");
  await page.locator("form.compare select").last().selectOption("s2");
  await page.getByRole("button", { name: "Compare" }).click();
  const compare = page.getByTestId("scenario-compare");
  await expect(
    compare.getByRole("row", {
      name: /^Feasible\s*no\s*yes\s*—$/,
    }),
  ).toBeVisible();
  await expect(
    compare.getByRole("row", {
      name: /^Costs not compared with the cap\s*EUR, USD\s*—\s*—$/,
    }),
  ).toBeVisible();
});

/** AU-204: what a scenario was before it was committed or rolled back is not shown as what it is. */
test("a commit or a rollback removes the evaluation, and a late answer does not bring it back (AU-204)", async ({
  page,
}) => {
  await stub(page);
  const evaluated = (pid: string, status: string) => ({
    pid,
    name: pid === "s1" ? "Roomy" : "Chosen",
    status,
    feasible: true,
    as_of: "2026-12-25T09:30:00Z",
    evaluation: {
      planned_by_currency: [["GBP", 80000]],
      total_exposure: 4,
      total_alignment: 7,
      violations: [],
    },
  });
  let hold: Promise<void> | null = null;
  let release = () => {};
  await page.route(/\/api\/scenarios\/(s1|s2)\/evaluate/, async (r) => {
    const pid = r.request().url().includes("/s1/") ? "s1" : "s2";
    if (hold) await hold;
    await r.fulfill({ json: evaluated(pid, "draft") });
  });
  await page.route(/\/api\/scenarios\/compare/, (r) =>
    r.fulfill({
      json: {
        a: evaluated("s1", "draft"),
        b: evaluated("s2", "committed"),
        deltas: { planned_by_currency: [], exposure: 0, alignment: 0 },
        note: "service text",
      },
    }),
  );
  await page.goto("/en-001/scenarios");
  const row = (name: string) =>
    page
      .getByRole("row", { name: new RegExp(`^${name}`) })
      .filter({ has: page.getByRole("button") });
  const evaluate = (name: string) =>
    row(name).getByRole("button", { name: "Evaluate" });

  // Shown with its time, then gone with the commit, as is a comparison that names the scenario.
  await evaluate("Roomy").click();
  await expect(row("Roomy")).toContainText("£800.00");
  await expect(row("Roomy").getByTestId("worked-out")).toHaveText(
    /^Worked out .*2026.*\.$/,
  );
  await page.locator("form.compare select").first().selectOption("s1");
  await page.locator("form.compare select").last().selectOption("s2");
  await page.getByRole("button", { name: "Compare" }).click();
  await expect(page.getByTestId("scenario-compare")).toBeVisible();
  await expect(page.getByTestId("worked-out")).toHaveCount(2);
  await row("Roomy").getByRole("button", { name: "Commit" }).click();
  await expect(page.getByText("Roomy is committed.")).toBeVisible();
  await expect(row("Roomy")).not.toContainText("£800.00");
  await expect(page.getByTestId("scenario-compare")).toHaveCount(0);

  // An answer asked for before the rollback, and given after it, is not shown.
  hold = new Promise((done) => (release = done));
  await evaluate("Chosen").click();
  await row("Chosen")
    .getByRole("button", { name: /^Roll back/ })
    .click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(
    row("Chosen").getByRole("button", { name: "Commit" }),
  ).toBeVisible();
  const late = page.waitForResponse(/\/s2\/evaluate/);
  release();
  hold = null;
  await (await late).finished();
  // The page has read the answer once the browser is idle.
  await page.evaluate(() => new Promise((done) => requestIdleCallback(done)));
  await expect(row("Chosen")).not.toContainText("£800.00");
  // Asked again, it shows.
  await evaluate("Chosen").click();
  await expect(row("Chosen")).toContainText("£800.00");
});

/** The scenarios page with every evaluation and comparison answered by the test, in the order it chooses. */
async function answering(page: Page, opts: Parameters<typeof stub>[1] = {}) {
  await stub(page, opts);
  const asked: Array<{
    evaluated: (pounds: number) => Promise<void>;
    refused: () => Promise<void>;
  }> = [];
  const side = (pid: string, pounds: number) => ({
    pid,
    name: pid,
    status: "draft",
    feasible: pounds <= 100,
    as_of: "2026-12-25T09:30:00Z",
    evaluation: {
      planned_by_currency: [["GBP", pounds * 100]],
      total_exposure: 4,
      total_alignment: 7,
      violations: [],
    },
  });
  await page.route(/\/api\/scenarios\/(s\d\/evaluate|compare)/, (route) => {
    const comparing = route.request().url().includes("/compare");
    // An answer has been read by the page once the browser is idle after it.
    const answer = async (how: Parameters<typeof route.fulfill>[0]) => {
      await route.fulfill(how);
      await (await route.request().response())?.finished();
      await page.evaluate(
        () => new Promise((done) => requestIdleCallback(done)),
      );
    };
    asked.push({
      evaluated: (pounds) =>
        answer({
          json: comparing
            ? {
                a: side("s1", pounds),
                b: side("s2", pounds),
                deltas: { planned_by_currency: [], exposure: 0, alignment: 0 },
                note: "service text",
              }
            : side("s1", pounds),
        }),
      refused: () => answer({ status: 500, json: { detail: "service text" } }),
    });
  });
  await page.goto("/en-001/scenarios");
  const row = (name: string) =>
    page
      .getByRole("row", { name: new RegExp(`^${name}`) })
      .filter({ has: page.getByRole("button") });
  /** Ask, and give the question once it has reached the service. */
  const ask = async (click: () => Promise<void>) => {
    const before = asked.length;
    await click();
    await expect.poll(() => asked.length).toBe(before + 1);
    return asked[before]!;
  };
  const evaluate = (name: string) =>
    ask(() => row(name).getByRole("button", { name: "Evaluate" }).click());
  return { row, ask, evaluate };
}

test("a refused commit removes the evaluation from before it, as an accepted one does (AU-204)", async ({
  page,
}) => {
  const { row, evaluate } = await answering(page);
  const commit = row("Roomy").getByRole("button", { name: "Commit" });
  let refuse = true;
  await page.route(/\/api\/scenarios\/s1\/commit/, (r) =>
    refuse
      ? r.fulfill({ status: 422, json: { detail: "service text" } })
      : r.fallback(),
  );
  // £60 under a cap of £100; its budget is then £110, so the commit is refused.
  await (await evaluate("Roomy")).evaluated(60);
  await expect(row("Roomy")).toContainText("£60.00");
  await commit.click();
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(row("Roomy")).not.toContainText("£60.00");
  await (await evaluate("Roomy")).evaluated(110);
  await expect(row("Roomy")).toContainText("£110.00");
  // £60 asked for and still to come when it is committed at £90.
  const late = await evaluate("Roomy");
  refuse = false;
  await commit.click();
  await expect(page.getByText("Roomy is committed.")).toBeVisible();
  await late.evaluated(60);
  await expect(row("Roomy").getByTestId("worked-out")).toHaveCount(0);
});

for (const rollbackStatus of [409, 500])
  test(`a rollback answered ${rollbackStatus} removes the evaluation from before it (AU-204)`, async ({
    page,
  }) => {
    const { row, evaluate } = await answering(page, { rollbackStatus });
    await (await evaluate("Chosen")).evaluated(60);
    await expect(row("Chosen")).toContainText("£60.00");
    await row("Chosen")
      .getByRole("button", { name: /^Roll back/ })
      .click();
    await page
      .getByRole("alertdialog")
      .getByRole("button", { name: "OK" })
      .click();
    await expect(page.getByRole("alert")).toBeVisible();
    await expect(row("Chosen")).not.toContainText("£60.00");
  });

test("an older evaluation does not replace a newer one, nor does its error show (AU-204)", async ({
  page,
}) => {
  const { row, evaluate } = await answering(page);
  const [first, second] = [await evaluate("Roomy"), await evaluate("Roomy")];
  await second.evaluated(90);
  await first.evaluated(60);
  await expect(row("Roomy")).toContainText("£90.00");
  const [third, fourth] = [await evaluate("Roomy"), await evaluate("Roomy")];
  await fourth.evaluated(80);
  await third.refused();
  await expect(row("Roomy")).toContainText("£80.00");
  await expect(page.getByRole("alert")).toHaveCount(0);
  // The error of the newest one shows, until it is asked again.
  await (await evaluate("Roomy")).refused();
  await expect(page.getByRole("alert")).toBeVisible();
  await evaluate("Roomy");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("a comparison still to come is not shown once one of its scenarios is committed (AU-204)", async ({
  page,
}) => {
  const { row, ask } = await answering(page);
  await page.locator("form.compare select").first().selectOption("s1");
  await page.locator("form.compare select").last().selectOption("s2");
  const compare = () =>
    ask(() => page.getByRole("button", { name: "Compare" }).click());
  const late = await compare();
  await row("Roomy").getByRole("button", { name: "Commit" }).click();
  await expect(page.getByText("Roomy is committed.")).toBeVisible();
  await late.evaluated(60);
  await expect(page.getByTestId("scenario-compare")).toHaveCount(0);
  await (await compare()).evaluated(60);
  await expect(page.getByTestId("scenario-compare")).toBeVisible();
});
