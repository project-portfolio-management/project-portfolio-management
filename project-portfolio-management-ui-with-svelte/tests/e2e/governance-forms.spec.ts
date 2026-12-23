// AU-124: the gate decision, the budget line and the benefit are sent as the service's own codes, whatever the reader's
// language. In German each label differs from its code, so a label sent by mistake shows.
import { test, expect, type Page, type Route } from "./test";
import { PID, settle, stubPlansApi } from "./fixtures";

async function stub(page: Page) {
  const sent: Array<{ path: string; body: unknown }> = [];
  await stubPlansApi(page);
  const answer = async (route: Route, body: unknown) => {
    const req = route.request();
    if (req.method() !== "GET") {
      sent.push({
        path: new URL(req.url()).pathname.replace(/^.*\//, ""),
        body: req.postDataJSON(),
      });
      return route.fulfill({ json: {} });
    }
    return route.fulfill({ json: body });
  };
  const of = (name: string) => `**/api/plans/${PID}/${name}`;
  await page.route(of("governance"), (r) =>
    answer(r, {
      pid: PID,
      name: "Apollo",
      stage: null,
      next_gate: "g0_concept",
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
  );
  await page.route(of("gate-reviews"), (r) =>
    answer(r, { stage: null, next_gate: "g0_concept", reviews: [] }),
  );
  await page.route(of("budget-lines"), (r) =>
    answer(r, { lines: [], totals: [] }),
  );
  await page.route(of("benefits"), (r) =>
    answer(r, { benefits: [], totals: [] }),
  );
  for (const name of ["objectives", "allocations", "milestones", "risks"])
    await page.route(of(name), (r) => answer(r, []));
  await page.route(/\/api\/objectives(\?|$)/, (r) => answer(r, []));
  await page.route(/\/api\/milestones\?/, (r) =>
    answer(r, {
      as_of: "2026-11-18",
      due_soon_days: 14,
      at_risk_days: 5,
      summary: { by_status: {}, by_schedule_state: {} },
      note: "",
      milestones: [],
    }),
  );
  await page.route(/\/api\/organizations/, (r) =>
    answer(r, { organizations: [] }),
  );
  await page.goto(`/de-de/plans/${PID}/governance`);
  await settle(page);
  return sent;
}

test("a gate decision made in German is sent as the service's code, chosen or left as it stands", async ({
  page,
}) => {
  const sent = await stub(page);
  const decision = page.getByRole("combobox", { name: "Entscheidung" });
  // It starts on a real choice, not blank.
  await expect(decision.locator("option:checked")).toHaveText("genehmigt");
  const form = page.locator("form").filter({ has: decision });
  await form.getByRole("button").click();
  await expect.poll(() => sent.length).toBe(1);
  for (const label of [
    "mit Auflagen genehmigt",
    "zurückgestellt",
    "abgelehnt",
  ]) {
    const before = sent.length;
    await decision.selectOption({ label });
    await form.getByRole("button").click();
    await expect.poll(() => sent.length).toBe(before + 1);
  }
  expect(sent).toEqual(
    ["approved", "approved_with_conditions", "hold", "rejected"].map(
      (decision) => ({
        path: "gate-reviews",
        body: { gate: "g0_concept", decision },
      }),
    ),
  );
});

test("a budget line and a benefit made in German are sent with the service's categories", async ({
  page,
}) => {
  const sent = await stub(page);
  const category = page.getByRole("combobox", {
    name: "Kategorie",
    exact: true,
  });
  await expect(category.locator("option:checked")).toHaveText(
    "Investitionskosten",
  );
  const line = page.locator("form").filter({ has: category });
  await line.getByRole("textbox").nth(0).fill("Server");
  await category.selectOption({ label: "Betriebskosten" });
  await line.getByRole("textbox").nth(1).fill("GBP");
  await line.getByRole("textbox").nth(2).fill("100");
  await line.getByRole("button").click();
  await expect.poll(() => sent.length).toBe(1);

  const kind = page.getByRole("combobox", { name: "Nutzenkategorie" });
  await expect(kind.locator("option:checked")).toHaveText("Kosteneinsparung");
  const benefit = page.locator("form").filter({ has: kind });
  await benefit.getByRole("textbox").nth(0).fill("Weniger Ausfälle");
  await kind.selectOption({ label: "Risikominderung" });
  await benefit.getByRole("button").click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent).toMatchObject([
    {
      path: "budget-lines",
      body: { category: "opex", description: "Server", planned_minor: 10000 },
    },
    {
      path: "benefits",
      body: { category: "risk_reduction", title: "Weniger Ausfälle" },
    },
  ]);
});

// AU-163: each of these numbers is required by the service, and an emptied box was sent as null.
test("a risk, a weight and an allocation are not sent while their number is empty", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.route(/\/api\/objectives(\?|$)/, (r) =>
    r.fulfill({
      json: [{ pid: "o1", title: "Wachsen", period: null, plan_pid: null }],
    }),
  );
  await page.reload();
  await expect(page.locator("option", { hasText: "Wachsen" })).toHaveCount(1);
  // The objectives and the allocations are in sections that start closed.
  await page
    .locator("details")
    .evaluateAll((all) =>
      all.forEach((d) => ((d as HTMLDetailsElement).open = true)),
    );
  const objective = page.getByRole("combobox").filter({ hasText: "Wachsen" });
  await objective.selectOption({ label: "Wachsen" });
  const forms = page
    .locator("form.row")
    .filter({ has: page.locator('input[type="number"]') });
  await expect(forms).toHaveCount(3);
  await forms.nth(0).getByRole("textbox").fill("Lieferant fällt aus");
  await forms.nth(2).getByRole("textbox").fill("worker:w1");
  for (const form of await forms.all()) {
    for (const box of await form.getByRole("spinbutton").all()) {
      const was = await box.inputValue();
      await box.fill("");
      await form.locator('button[type="submit"]').click();
      await expect(box).toBeFocused();
      await box.fill(was);
    }
  }
  expect(sent).toEqual([]);
  await forms.nth(1).locator('button[type="submit"]').click();
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0]?.body).toMatchObject({ weight: 3 });
});
