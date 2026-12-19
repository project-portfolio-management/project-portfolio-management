// Component tests for PlanForm. These pin its build() behaviour:
// required-name validation, comma-list splitting, blank -> null nulling of
// scalars, optional kind label, status dropdown, identifier rows, and the
// general parent_ref (kept for any plan).
import { describe, it, expect, vi } from "vitest";
import { render, fireEvent } from "@testing-library/svelte";
import { ApiError } from "#lib/api/client.js";
import PlanForm from "#lib/components/PlanForm.svelte";
import { ALL_KINDS } from "#lib/api/types.js";
import type { Plan } from "#lib/api/types.js";

/** Render the form with a spy `onsubmit`, returning it plus captured records. */
function renderForm(initial: Plan) {
  const submitted: Plan[] = [];
  const onsubmit = vi.fn(async (record: Plan) => {
    submitted.push(record);
  });
  const utils = render(PlanForm, { initial, onsubmit });
  return { ...utils, onsubmit, submitted };
}

/** Submit the form element that owns the given container. */
async function submit(container: HTMLElement) {
  const form = container.querySelector("form");
  if (!form) throw new Error("no <form> rendered");
  await fireEvent.submit(form);
}

describe("PlanForm assembly", () => {
  it("blocks submit and shows an error when the name is blank", async () => {
    const { container, onsubmit } = renderForm({ name: "   " });
    await submit(container);
    expect(onsubmit).not.toHaveBeenCalled();
    expect(container.querySelector(".banner")).toBeTruthy();
    expect(document.activeElement).toBe(container.querySelector("input"));
  });

  it("trims the name before building the record", async () => {
    const { container, submitted } = renderForm({
      name: "  Apollo migration  ",
    });
    await submit(container);
    expect(submitted[0]?.name).toBe("Apollo migration");
  });

  it("carries a seeded kind label into the record", async () => {
    const { container, submitted } = renderForm({
      kind: "Program",
      name: "Delivery",
    });
    await submit(container);
    expect(submitted[0]?.kind).toBe("Program");
  });

  it("offers every kind label, including the newer ones", async () => {
    const { container } = renderForm({ name: "Kind options" });
    const options = [...container.querySelectorAll("select option")].map((o) =>
      o.textContent?.trim(),
    );
    for (const kind of ALL_KINDS) expect(options).toContain(kind);
    for (const kind of [
      "Practice",
      "Process",
      "Purpose",
      "Pathway",
      "Proposal",
    ])
      expect(ALL_KINDS).toContain(kind as (typeof ALL_KINDS)[number]);
  });

  it("carries a newer kind label into the record", async () => {
    const { container, submitted } = renderForm({
      kind: "Pathway",
      name: "Route",
    });
    await submit(container);
    expect(submitted[0]?.kind).toBe("Pathway");
  });

  it("nulls the kind when none is selected (optional label)", async () => {
    const { container, submitted } = renderForm({ name: "No kind" });
    await submit(container);
    expect(submitted[0]?.kind).toBeNull();
  });

  it("splits a changed comma-list field into trimmed, non-empty tokens", async () => {
    const { container, getByDisplayValue, submitted } = renderForm({
      name: "Apollo",
      keywords: ["old"],
      tags: ["q1", "fast-track"],
    });
    await fireEvent.input(getByDisplayValue("old"), {
      target: { value: "infra,  latency , " },
    });
    await submit(container);
    const rec = submitted[0]!;
    expect(rec.keywords).toEqual(["infra", "latency"]);
    expect(rec.tags).toEqual(["q1", "fast-track"]);
  });

  it("nulls blank scalar fields (code, owner_org_id, owner_org_name)", async () => {
    const { container, submitted } = renderForm({ name: "Apollo" });
    await submit(container);
    const rec = submitted[0]!;
    expect(rec.code).toBeNull();
    expect(rec.owner_org_id).toBeNull();
    expect(rec.owner_org_name).toBeNull();
  });

  it("maps an unselected status dropdown to null", async () => {
    const { container, submitted } = renderForm({ name: "Apollo" });
    await submit(container);
    expect(submitted[0]?.status).toBeNull();
  });

  it("preserves a selected status value", async () => {
    const { container, submitted } = renderForm({
      name: "Apollo",
      status: "Active",
    });
    await submit(container);
    expect(submitted[0]?.status).toBe("Active");
  });

  it("carries a typed code into the record", async () => {
    const { container, getByPlaceholderText, submitted } = renderForm({
      name: "Apollo",
    });
    await fireEvent.input(getByPlaceholderText("PROJ-2026"), {
      target: { value: "  PROJ-2026  " },
    });
    await submit(container);
    expect(submitted[0]?.code).toBe("PROJ-2026");
  });

  it("emits non-empty identifier rows and drops empty ones", async () => {
    const { container, submitted } = renderForm({
      name: "Apollo",
      identifiers: [
        { scheme: "JiraProjectKey", value: "APOLLO" },
        { scheme: "LocalId", value: "" },
      ],
    });
    await submit(container);
    expect(submitted[0]?.identifiers).toEqual([
      { scheme: "JiraProjectKey", value: "APOLLO" },
    ]);
  });

  it("keeps Custom-scheme identifiers, which it does not show, in their place", async () => {
    const identifiers: Plan["identifiers"] = [
      { scheme: { Custom: "InternalRef" }, value: "X-1" },
      { scheme: "JiraProjectKey", value: "APOLLO" },
    ];
    const { container, queryByDisplayValue, submitted } = renderForm({
      name: "Apollo",
      identifiers,
    });
    expect(queryByDisplayValue("X-1")).toBeNull();
    await submit(container);
    expect(submitted[0]?.identifiers).toEqual(identifiers);
  });

  it("does not tidy a value the operator did not touch", async () => {
    const seed: Plan = {
      name: "Apollo",
      code: " P-1 ",
      owner_org_name: "",
      in_language: "en ",
    };
    const { container, submitted } = renderForm(seed);
    await submit(container);
    expect(submitted[0]).toMatchObject(seed);
  });

  it("clears a custom status when the empty choice is picked", async () => {
    const { container, submitted } = renderForm({
      name: "Apollo",
      status: { Custom: "Paused" },
    });
    const select = [...container.querySelectorAll("select")].find((s) =>
      [...s.options].some((o) => o.value === "Active"),
    )!;
    await fireEvent.change(select, { target: { value: "Active" } });
    await fireEvent.change(select, { target: { value: "" } });
    await submit(container);
    expect(submitted[0]?.status).toBeNull();
  });

  // AU-1: the service replaces the stored plan with what is sent.
  it("changes only what was edited in a full plan", async () => {
    const full: Plan = {
      kind: "Project",
      name: "Apollo",
      alternate_names: ["Moon, the programme"],
      code: "PROJ-1",
      owner_org_id: "organization:1",
      owner_org_name: "Acme",
      lead_ref: "person:1",
      parent_ref: "11111111-1111-1111-1111-111111111111",
      status: { Custom: "Paused for audit" },
      phase: "Executing",
      goals: [{ title: "Land", target_date: "2027-01-01" }],
      start_date: "2026-01-01",
      target_date: "2027-06-30",
      keywords: ["a, b", "c"],
      tags: ["q1"],
      identifiers: [{ scheme: { Custom: "InternalRef" }, value: "X-1" }],
      same_as: ["https://example.org/a,b"],
      in_language: "en",
      relationships: [{ relation: "DependsOn", plan_id: "p2" }],
    };
    const { container, getByDisplayValue, submitted } = renderForm(full);
    await fireEvent.input(getByDisplayValue("Apollo"), {
      target: { value: "Apollo 2" },
    });
    await submit(container);
    expect(submitted[0]).toEqual({ ...full, name: "Apollo 2" });
  });

  it("keeps parent_ref for any plan (blank -> null)", async () => {
    const withParent = renderForm({
      name: "Apollo",
      parent_ref: "11111111-1111-1111-1111-111111111111",
    });
    await submit(withParent.container);
    expect(withParent.submitted[0]?.parent_ref).toBe(
      "11111111-1111-1111-1111-111111111111",
    );

    const rootPlan = renderForm({ name: "Roadmap" });
    await submit(rootPlan.container);
    expect(rootPlan.submitted[0]?.parent_ref).toBeNull();
  });

  it("rebases backing fields and an untouched parent_ref on HTTP 409 without losing typed edits", async () => {
    const latestParent = "22222222-2222-2222-2222-222222222222";
    const initial: Plan = {
      name: "Apollo",
      parent_ref: "11111111-1111-1111-1111-111111111111",
      goals: [{ title: "Original goal" }],
    };
    const submitted: Plan[] = [];
    let attempt = 0;
    const onsubmit = vi.fn(async (record: Plan) => {
      attempt += 1;
      if (attempt === 1) {
        throw new ApiError(
          409,
          "Conflict",
          "the plan was moved while you edited it",
        );
      }
      submitted.push(record);
    });
    const onconflict = vi.fn(async (): Promise<Plan> => ({
      name: "Apollo",
      parent_ref: latestParent,
      goals: [{ title: "Rebased goal" }],
    }));

    const { container, getByDisplayValue } = render(PlanForm, {
      initial,
      onsubmit,
      onconflict,
    });
    await fireEvent.input(getByDisplayValue("Apollo"), {
      target: { value: "Apollo edited" },
    });
    await submit(container);
    expect(onconflict).toHaveBeenCalledTimes(1);
    expect(container.querySelector('[role="alert"]')).toBeTruthy();

    await submit(container);
    expect(submitted[0]).toEqual({
      name: "Apollo edited",
      kind: null,
      code: null,
      owner_org_id: null,
      owner_org_name: null,
      parent_ref: latestParent,
      status: null,
      in_language: null,
      alternate_names: [],
      keywords: [],
      tags: [],
      same_as: [],
      identifiers: [],
      lead_ref: null,
      start_date: null,
      target_date: null,
      relationships: [],
      goals: [{ title: "Rebased goal" }],
    });
  });

  it("sends none of the old values of fields nobody edited, after HTTP 409 (RE-34)", async () => {
    const plan = (n: string): Plan => ({
      name: `Name ${n}`,
      kind: n === "old" ? "Project" : "Program",
      code: `C-${n}`,
      owner_org_id: `org-${n}`,
      owner_org_name: `Board ${n}`,
      parent_ref: `parent-${n}`,
      status: n === "old" ? "Active" : "OnHold",
      in_language: n === "old" ? "en" : "cy",
      alternate_names: [`alias ${n}`],
      keywords: [`keyword ${n}`],
      tags: [`tag, ${n}`],
      same_as: [`https://example.com/${n}`],
      identifiers: [{ scheme: "JiraProjectKey", value: n.toUpperCase() }],
      lead_ref: `person:${n}`,
      start_date: n === "old" ? "2026" : "2027",
      target_date: n === "old" ? "2026-09" : "2027-09",
      relationships: [{ relation: "DependsOn", plan_id: `plan-${n}` }],
    });
    const sent: Plan[] = [];
    const { container } = render(PlanForm, {
      initial: plan("old"),
      onsubmit: async (record: Plan) => {
        sent.push(record);
        if (sent.length === 1) throw new ApiError(409, "Conflict", "moved");
      },
      onconflict: async () => plan("new"),
    });
    await submit(container);
    await expect
      .poll(() => container.querySelector('[role="alert"]'))
      .toBeTruthy();
    await submit(container);
    expect(sent).toEqual([plan("old"), plan("new")]);
  });

  it("does not count a status chosen back, or an identifier row left empty, as an edit (RE-34)", async () => {
    const sent: Plan[] = [];
    const { container, getByLabelText, getByRole } = render(PlanForm, {
      initial: { name: "Apollo", status: "Active" } as Plan,
      onsubmit: async (record: Plan) => {
        sent.push(record);
        if (sent.length === 1) throw new ApiError(409, "Conflict", "moved");
      },
      onconflict: async () =>
        ({
          name: "Apollo",
          status: "Completed",
          identifiers: [{ scheme: "JiraProjectKey", value: "APO" }],
        }) as Plan,
    });
    const status = getByLabelText("Status");
    await fireEvent.change(status, { target: { value: "OnHold" } });
    await fireEvent.change(status, { target: { value: "Active" } });
    await fireEvent.click(getByRole("button", { name: /add identifier/i }));
    await submit(container);
    await expect
      .poll(() => container.querySelector('[role="alert"]'))
      .toBeTruthy();
    await submit(container);
    expect(sent[0]?.status).toBe("Active");
    expect(sent[1]?.status).toBe("Completed");
    expect(sent[1]?.identifiers).toEqual([
      { scheme: "JiraProjectKey", value: "APO" },
    ]);
  });

  it("goes on from the newer plan after HTTP 412, and says so only when it was read (RE-43)", async () => {
    const sent: Plan[] = [];
    let reads = 0;
    const { container, getByDisplayValue } = render(PlanForm, {
      initial: { name: "Apollo", code: "OLD" } as Plan,
      onsubmit: async (record: Plan) => {
        sent.push(record);
        if (sent.length < 3)
          throw new ApiError(412, "Precondition Failed", "the plan changed");
      },
      onconflict: async () => {
        reads += 1;
        if (reads === 1) throw new Error("offline");
        return { name: "Apollo", code: "NEW" } as Plan;
      },
    });
    await fireEvent.input(getByDisplayValue("Apollo"), {
      target: { value: "Apollo edited" },
    });
    const alert = () => container.querySelector('[role="alert"]')?.textContent;
    await submit(container);
    await expect.poll(alert).toContain("Save failed");
    await submit(container);
    await expect.poll(alert).toContain("Your edits are kept");
    await submit(container);
    expect(sent.map((p) => [p.name, p.code])).toEqual([
      ["Apollo edited", "OLD"],
      ["Apollo edited", "OLD"],
      ["Apollo edited", "NEW"],
    ]);
  });
});

describe("PlanForm dates, lead and relationships (AU-32)", () => {
  it("sends what was typed, trimmed, and leaves out a link to no plan", async () => {
    const { container, getByLabelText, getByRole, submitted } = renderForm({
      name: "Apollo",
      relationships: [{ relation: { Custom: "Funds" }, plan_id: "p1" }],
    });
    for (const [label, value] of [
      ["Start date", "2026"],
      ["Target date", " 2026-09 "],
      [
        "Lead (person:… or worker:…)",
        "person:3f2c6b7e-0000-4000-8000-000000000007",
      ],
    ] as const)
      await fireEvent.input(getByLabelText(label), { target: { value } });
    const add = getByRole("button", { name: "Add a relationship" });
    await fireEvent.click(add);
    await fireEvent.click(add);
    const plans = container.querySelectorAll<HTMLInputElement>(
      'input[aria-label="Id of the other plan"]',
    );
    expect(plans).toHaveLength(3);
    await fireEvent.change(
      container.querySelector('select[aria-label="Relationship"]')!,
      {
        target: { value: "DependsOn" },
      },
    );
    await fireEvent.input(plans[1]!, { target: { value: "p2" } });
    await submit(container);
    expect(submitted[0]).toMatchObject({
      start_date: "2026",
      target_date: "2026-09",
      lead_ref: "person:3f2c6b7e-0000-4000-8000-000000000007",
      relationships: [
        { relation: { Custom: "Funds" }, plan_id: "p1" },
        { relation: "DependsOn", plan_id: "p2" },
      ],
    });
  });

  it("refuses a new date the service refuses, and sends a stored one as it was", async () => {
    const { container, getByLabelText, onsubmit, submitted } = renderForm({
      name: "Apollo",
      target_date: "2026-Q3",
    });
    const start = getByLabelText("Start date");
    await fireEvent.input(start, { target: { value: "2026-02-30" } });
    await submit(container);
    expect(onsubmit).not.toHaveBeenCalled();
    expect(container.querySelector(".banner")?.textContent).toContain(
      "Start date:",
    );
    await fireEvent.input(start, { target: { value: "2026-02-28" } });
    await submit(container);
    expect(submitted[0]).toMatchObject({
      start_date: "2026-02-28",
      target_date: "2026-Q3",
    });
  });

  it("refuses a name as the lead, marks the field, and keeps the focus when a row goes", async () => {
    const { getByLabelText, getByRole, container, onsubmit } = renderForm({
      name: "Apollo",
      relationships: [{ relation: "DependsOn", plan_id: "p1" }],
    });
    const lead = getByLabelText("Lead (person:… or worker:…)");
    await fireEvent.input(lead, {
      target: { value: "person:ada@example.com" },
    });
    await submit(container);
    expect(onsubmit).not.toHaveBeenCalled();
    expect(lead.getAttribute("aria-invalid")).toBe("true");
    expect(document.activeElement).toBe(lead);
    const row = getByRole("group", { name: "Relationship 1" });
    await fireEvent.click(row.querySelector("button")!);
    expect(document.activeElement).toBe(
      getByRole("button", { name: "Add a relationship" }),
    );
    await fireEvent.input(lead, {
      target: { value: "worker:3f2c6b7e-0000-4000-8000-000000000007" },
    });
    await submit(container);
    expect(onsubmit).toHaveBeenCalledOnce();
  });
});
