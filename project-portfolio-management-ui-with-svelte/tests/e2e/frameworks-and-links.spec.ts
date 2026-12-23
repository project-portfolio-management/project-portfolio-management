// FR-52 and LT-8 in a real browser: a plan's ways of working and governance framework (in force, followed, unfollowed,
// written for the plan) and its links to external tools. The service is stubbed; the pages pass the axe audit.

import { test, expect, type Page } from "./test";
import AxeBuilder from "@axe-core/playwright";
import {
  PID,
  settle,
  typeWhileSaving,
  whileReadingAgain,
  whileSaving,
} from "./fixtures";

async function audit(page: Page) {
  await settle(page);
  const r = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map(
        (v) =>
          v.id +
          ": " +
          v.nodes
            .map((n) => n.target.join(" ") + " " + (n.any[0]?.message ?? ""))
            .join(" | "),
      ),
  ).toEqual([]);
}

const scrum = {
  pid: "w1",
  name: "Scrum, two weeks",
  description: null,
  scope: "organization",
  owner_plan_pid: null,
  plans_using: 2,
  methodology: "scrum",
  cadence_days: 14,
};
const kanban = {
  pid: "w2",
  name: "Kanban flow",
  description: null,
  scope: "organization",
  owner_plan_pid: null,
  plans_using: 0,
  methodology: "kanban",
  wip_limit: 4,
};

test("a plan can follow a shared way of working and stop following it", async ({
  page,
}) => {
  let followed: unknown = null;
  let sent: unknown = "unset";
  await page.route("**/api/ways-of-working", (r) =>
    r.fulfill({ json: [scrum, kanban] }),
  );
  await page.route(`**/api/plans/${PID}/ways-of-working`, (r) => {
    if (r.request().method() === "PUT") {
      sent = r.request().postDataJSON();
      followed =
        (sent as { framework_pid: string | null }).framework_pid === "w2"
          ? kanban
          : null;
      return r.fulfill({
        json: {
          plan_pid: PID,
          source: followed ? "own" : "inherited",
          from_plan_pid: followed ? null : "p-prog",
          ways_of_working: followed ?? scrum,
          reason: null,
        },
      });
    }
    return r.fulfill({
      json: {
        plan_pid: PID,
        source: "inherited",
        from_plan_pid: "p-prog",
        ways_of_working: scrum,
        reason: null,
      },
    });
  });
  await page.goto(`/en-001/plans/${PID}/ways-of-working`);
  await expect(
    page.getByRole("heading", { name: "Ways of working" }),
  ).toBeVisible();
  await expect(page.getByText("Scrum, two weeks")).toBeVisible();
  await expect(page.getByText("inherited from a plan above")).toBeVisible();
  await expect(page.getByText("14 days")).toBeVisible();
  await audit(page);

  await page.getByLabel("Shared or existing").selectOption("w2");
  await page.getByRole("button", { name: "Follow this" }).click();
  await expect.poll(() => sent).toEqual({ framework_pid: "w2" });
  await expect(page.getByRole("status")).toContainText("Now following it.");
  await expect(page.getByText("set on this plan")).toBeVisible();

  await page
    .getByRole("button", { name: "Stop following (inherit again)" })
    .click();
  await expect.poll(() => sent).toEqual({ framework_pid: null });
  await expect(page.getByText("inherited from a plan above")).toBeVisible();
});

test("a governance framework is written for the plan with an escalation path, and a bad path is refused in words", async ({
  page,
}) => {
  let created: Record<string, unknown> | null = null;
  const written = () => ({
    pid: "g1",
    name: "Board governance",
    description: null,
    scope: "plan",
    owner_plan_pid: PID,
    plans_using: 1,
    decision_model: "steering_committee",
    ...created,
  });
  await page.route("**/api/governance-frameworks", (r) => {
    if (r.request().method() === "POST") {
      created = r.request().postDataJSON();
      return r.fulfill({ json: written() });
    }
    return r.fulfill({ json: created ? [written()] : [] });
  });
  await page.route(`**/api/plans/${PID}/governance-framework`, (r) =>
    r.fulfill({
      json: created
        ? {
            plan_pid: PID,
            source: "own",
            from_plan_pid: null,
            governance_framework: written(),
            reason: null,
          }
        : {
            plan_pid: PID,
            source: "none",
            from_plan_pid: null,
            governance_framework: null,
            reason:
              "neither this plan nor any plan above it declares a governance framework",
          },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/governance-framework`);
  await expect(
    page.getByText("neither this plan nor any plan above it declares"),
  ).toBeVisible();
  await page
    .getByRole("button", { name: "Write a new one for this plan" })
    .click();
  await page.getByLabel("Name").fill("Board governance");
  await page.getByRole("button", { name: "Add a level" }).click();
  await page.getByLabel("Who hears it").fill("Sponsor");
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("alert")).toContainText("Each escalation level");
  expect(created).toBeNull();
  await page.getByLabel("What sends it there").fill("A red tolerance");
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("status")).toContainText("Saved.");
  expect(created).toMatchObject({
    name: "Board governance",
    plan_pid: PID,
    escalation_path: [
      { level: 1, body: "Sponsor", trigger: "A red tolerance" },
    ],
  });
  await expect(page.getByText("1: Sponsor")).toBeVisible();
  await audit(page);
});

test("links to Jira and Trello are added, kept on their own domain, and removed", async ({
  page,
}) => {
  let links: unknown[] = [];
  let sent: unknown = null;
  await page.route(`**/api/plans/${PID}/links`, (r) => {
    if (r.request().method() === "POST") {
      sent = r.request().postDataJSON();
      links = [{ pid: "l1", ...(sent as object) }];
      return r.fulfill({ json: links[0] });
    }
    return r.fulfill({ json: links });
  });
  await page.route(`**/api/plans/${PID}/links/l1/delete`, (r) => {
    links = [];
    return r.fulfill({ json: {} });
  });
  await page.goto(`/en-001/plans/${PID}/links`);
  await expect(page.getByText("No links yet.")).toBeVisible();
  await page.getByLabel("Label").fill("Delivery board");
  await page
    .getByLabel("Address (http or https)")
    .fill("https://eviltrello.com/b/abc");
  await page.getByLabel("Kind").selectOption("tracker");
  await page.getByLabel("External tool").selectOption("trello");
  await page.getByRole("button", { name: "Add the link" }).click();
  await expect(page.getByRole("alert")).toContainText("trello.com");
  expect(sent).toBeNull();

  await page
    .getByLabel("Address (http or https)")
    .fill("https://trello.com/b/abc/delivery");
  await page.getByRole("button", { name: "Add the link" }).click();
  await expect
    .poll(() => sent)
    .toEqual({
      kind: "tracker",
      url: "https://trello.com/b/abc/delivery",
      label: "Delivery board",
      system: "trello",
    });
  await expect(
    page.getByRole("link", { name: "Delivery board" }),
  ).toHaveAttribute("target", "_blank");
  await audit(page);
  await page.getByRole("button", { name: "Remove Delivery board" }).click();
  await expect(page.getByText("No links yet.")).toBeVisible();
});

test("a task shows its status and keeps its own links to the issue it is tracked as", async ({
  page,
}) => {
  const TASK = "33333333-3333-4333-8333-333333333333";
  let links: unknown[] = [];
  let sent: unknown = null;
  await page.route(`**/api/plans/${PID}/tasks/${TASK}`, (r) =>
    r.fulfill({
      json: {
        pid: TASK,
        title: "Fix login",
        description: null,
        status: "in_progress",
        assignee_ref: null,
        points: null,
        due_date: "2026-11-01",
        sprint_pid: null,
        created_at: "2026-10-01T00:00:00Z",
        status_changed_at: "2026-10-01T00:00:00Z",
        done_at: null,
        blocked_days: null,
      },
    }),
  );
  await page.route(`**/api/plans/${PID}/tasks/${TASK}/links`, (r) => {
    if (r.request().method() === "POST") {
      sent = r.request().postDataJSON();
      links = [{ pid: "l9", ...(sent as object) }];
      return r.fulfill({ json: links[0] });
    }
    return r.fulfill({ json: links });
  });
  await page.goto(`/en-001/plans/${PID}/tasks/${TASK}`);
  await expect(page.getByRole("heading", { name: "Fix login" })).toBeVisible();
  await expect(page.getByText("In progress")).toBeVisible();
  await page.getByLabel("Label").fill("PPM-7");
  await page
    .getByLabel("Address (http or https)")
    .fill("https://acme.atlassian.net/browse/PPM-7");
  await page.getByLabel("Kind").selectOption("ticket");
  await page.getByLabel("External tool").selectOption("jira");
  await page.getByLabel("Its identifier there").fill("PPM-7");
  await page.getByRole("button", { name: "Add the link" }).click();
  await expect
    .poll(() => sent)
    .toEqual({
      kind: "ticket",
      url: "https://acme.atlassian.net/browse/PPM-7",
      label: "PPM-7",
      system: "jira",
      external_id: "PPM-7",
    });
  await expect(page.getByRole("link", { name: "PPM-7" })).toBeVisible();
  await audit(page);
});

test("the ceremonies, definitions and forums of a plan's own framework can be edited and are all sent", async ({
  page,
}) => {
  let saved: Record<string, unknown> | null = null;
  const own = {
    pid: "w9",
    name: "Our way",
    description: null,
    scope: "plan",
    owner_plan_pid: PID,
    plans_using: 1,
    methodology: "scrum",
    ceremonies: [{ name: "Standup", cadence: "daily" }],
    definition_of_done: "Tested",
  };
  await page.route("**/api/ways-of-working", (r) => r.fulfill({ json: [own] }));
  await page.route("**/api/ways-of-working/w9", (r) => {
    saved = r.request().postDataJSON();
    return r.fulfill({ json: { ...own, ...saved } });
  });
  await page.route(`**/api/plans/${PID}/ways-of-working`, (r) =>
    r.fulfill({
      json: {
        plan_pid: PID,
        source: "own",
        from_plan_pid: null,
        ways_of_working: saved ? { ...own, ...saved } : own,
        reason: null,
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/ways-of-working`);
  await page.getByRole("button", { name: "Edit", exact: true }).click();
  await expect(page.getByLabel("Definition of done")).toHaveValue("Tested");
  await page.getByLabel("Description").fill("How the platform team works");
  await page.getByLabel("Definition of ready").fill("Has a clear title");
  await page.getByRole("button", { name: "Add a ceremony" }).click();
  await page.getByLabel("Name").nth(2).fill("Retrospective");
  await page.getByLabel("How often").nth(1).fill("every two weeks");
  await audit(page);
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("status")).toContainText("Saved.");
  expect(saved).toMatchObject({
    description: "How the platform team works",
    definition_of_ready: "Has a clear title",
    definition_of_done: "Tested",
    ceremonies: [
      { name: "Standup", cadence: "daily", purpose: null },
      { name: "Retrospective", cadence: "every two weeks", purpose: null },
    ],
  });
});

test("a shared way of working asks for confirmation before it is changed for other plans, and an unused one can be deleted", async ({
  page,
}) => {
  let saved: unknown = null;
  let removed = false;
  const shared = {
    pid: "w1",
    name: "Scrum, two weeks",
    description: null,
    scope: "organization",
    owner_plan_pid: null,
    plans_using: 3,
    methodology: "scrum",
    cadence_days: 14,
  };
  const unused = {
    pid: "w3",
    name: "Old kanban",
    description: null,
    scope: "organization",
    owner_plan_pid: null,
    plans_using: 0,
    methodology: "kanban",
  };
  await page.route("**/api/ways-of-working", (r) =>
    r.fulfill({ json: removed ? [shared] : [shared, unused] }),
  );
  await page.route("**/api/ways-of-working/w1", (r) => {
    saved = r.request().postDataJSON();
    return r.fulfill({ json: { ...shared, ...(saved as object) } });
  });
  await page.route("**/api/ways-of-working/w3/delete", (r) => {
    removed = true;
    return r.fulfill({ json: {} });
  });
  await page.route(`**/api/plans/${PID}/ways-of-working`, (r) =>
    r.fulfill({
      json: {
        plan_pid: PID,
        source: "own",
        from_plan_pid: null,
        ways_of_working: shared,
        reason: null,
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/ways-of-working`);
  await page.getByRole("button", { name: "Edit", exact: true }).click();
  await page.getByLabel("Iteration length (days)").fill("7");
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("alert")).toContainText(
    "Tick the box to confirm the change for 2 other plans.",
  );
  expect(saved).toBeNull();
  await page
    .getByLabel("This is shared: saving changes it for 2 other plans too.")
    .check();
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("status")).toContainText("Saved.");
  expect(saved).toMatchObject({ cadence_days: 7 });

  await page.getByLabel("Shared or existing").selectOption("w3");
  await page
    .getByRole("button", { name: "Delete Old kanban (nobody follows it)" })
    .click();
  await expect(page.getByRole("status")).toContainText("Deleted Old kanban.");
  await audit(page);
});

test("a plan behind its way of working is told, moves after a question, reads every version and pins one (CF-4)", async ({
  page,
}) => {
  const sent: unknown[] = [];
  let pinned = 1;
  const v = (n: number) => ({
    ...scrum,
    version: n,
    cadence_days: n === 1 ? 14 : 10,
    name: n === 1 ? "Scrum, two weeks" : "Scrum, ten days",
  });
  await page.route("**/api/ways-of-working", (r) =>
    r.fulfill({ json: [v(2), kanban] }),
  );
  await page.route("**/api/ways-of-working/w2", (r) =>
    r.fulfill({
      json: { ...kanban, version: 1, description: "Pull, never push" },
    }),
  );
  await page.route("**/api/ways-of-working/w1/versions", (r) =>
    r.fulfill({
      json: {
        framework_pid: "w1",
        current_version: 2,
        versions: [2, 1].map((n) => ({
          ...v(n),
          current: n === 2,
          created_by: "alice",
          created_at: "2026-11-0" + n + "T09:00:00Z",
          plans_following: n === pinned ? 1 : 0,
        })),
      },
    }),
  );
  await page.route(`**/api/plans/${PID}/ways-of-working`, (r) => {
    if (r.request().method() === "PUT") {
      const b = r.request().postDataJSON() as { version?: number };
      sent.push(b);
      pinned = b.version ?? 2;
    }
    return r.fulfill({
      json: {
        plan_pid: PID,
        source: "own",
        from_plan_pid: null,
        ways_of_working: v(pinned),
        reason: null,
        latest_version: 2,
        behind: pinned !== 2,
      },
    });
  });
  await page.goto(`/en-001/plans/${PID}/ways-of-working`);
  await expect(page.getByTestId("fw-version")).toHaveText("Version 1");
  await expect(page.getByTestId("fw-behind")).toContainText(
    "This plan follows version 1; the newest is version 2.",
  );
  await audit(page);
  const ask = page.getByRole("alertdialog");
  await page.getByRole("button", { name: "Move to version 2" }).click();
  await expect(ask).toContainText(
    "Move this plan to version 2 of “Scrum, two weeks”?",
  );
  await ask.getByRole("button", { name: "Cancel" }).click();
  expect(sent).toEqual([]);
  await page.getByRole("button", { name: "Move to version 2" }).click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByRole("status")).toContainText(
    "This plan now follows version 2.",
  );
  await expect(page.getByTestId("fw-behind")).toHaveCount(0);
  expect(sent).toEqual([{ framework_pid: "w1" }]);

  await page.getByRole("button", { name: "Show the versions" }).click();
  const rows = page.getByTestId("fw-versions").getByRole("listitem");
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(0)).toContainText("Version 2");
  await expect(rows.nth(0)).toContainText("newest");
  await expect(rows.nth(0)).toContainText("this plan's");
  await rows.nth(1).locator("summary").click();
  await expect(rows.nth(1)).toContainText("14 days");
  await rows.nth(1).getByRole("button", { name: "Follow version 1" }).click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByRole("status")).toContainText(
    "This plan now follows version 1.",
  );
  expect(sent.at(-1)).toEqual({ framework_pid: "w1", version: 1 });

  await page.getByLabel("Shared or existing").selectOption("w2");
  await expect(page.getByTestId("fw-preview")).toContainText(
    "Pull, never push",
  );
});

// AU-180: what is typed while a save is on its way is not lost with the answer.
test("a framework typed in while it is made is changed next, not made twice", async ({
  page,
}) => {
  const sent: string[] = [];
  let made: Record<string, unknown> | null = null;
  const answer = () => ({
    plan_pid: PID,
    source: made ? "own" : "none",
    from_plan_pid: null,
    governance_framework: made,
    reason: made ? null : "none above it",
  });
  await page.route(/\/api\/governance-frameworks(\/g1)?$/, (r) => {
    const q = r.request();
    if (q.method() === "GET") return r.fulfill({ json: made ? [made] : [] });
    sent.push(q.method());
    made = {
      pid: "g1",
      description: null,
      scope: "plan",
      owner_plan_pid: PID,
      plans_using: 1,
      ...q.postDataJSON(),
    };
    return r.fulfill({ json: made });
  });
  await page.route(`**/api/plans/${PID}/governance-framework`, (r) =>
    r.fulfill({ json: answer() }),
  );
  await page.goto(`/en-001/plans/${PID}/governance-framework`);
  await page
    .getByRole("button", { name: "Write a new one for this plan" })
    .click();
  const name = page.getByLabel("Name");
  await name.fill("Board");
  const save = page.getByRole("button", { name: "Save" });
  await typeWhileSaving(
    page,
    /\/governance-frameworks$/,
    save,
    name,
    "Board and sponsor",
  );
  await expect(page.getByRole("status")).toContainText("Saved.");
  await expect(name).toHaveValue("Board and sponsor");
  await save.click();
  await expect(name).toHaveCount(0);
  expect(sent).toEqual(["POST", "PUT"]);
});

test("a second new framework typed while the first is made is another one, not a change of the first", async ({
  page,
}) => {
  const sent: string[] = [];
  const list: Record<string, unknown>[] = [];
  await page.route(/\/api\/governance-frameworks(\/g\d)?$/, (r) => {
    const q = r.request();
    if (q.method() === "GET") return r.fulfill({ json: list });
    const body = q.postDataJSON() as { name: string };
    sent.push(`${q.method()} ${body.name}`);
    const made = {
      pid: `g${list.length + 1}`,
      description: null,
      scope: "plan",
      owner_plan_pid: PID,
      plans_using: 1,
      ...body,
    };
    if (q.method() === "POST") list.push(made);
    return r.fulfill({ json: made });
  });
  await page.route(`**/api/plans/${PID}/governance-framework`, (r) =>
    r.fulfill({
      json: {
        plan_pid: PID,
        source: list.length > 0 ? "own" : "none",
        from_plan_pid: null,
        governance_framework: list.at(-1) ?? null,
        reason: list.length > 0 ? null : "none above it",
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/governance-framework`);
  const another = page.getByRole("button", {
    name: "Write a new one for this plan",
  });
  await another.click();
  const name = page.getByLabel("Name");
  await name.fill("Board");
  const save = page.getByRole("button", { name: "Save" });
  await whileSaving(page, /\/governance-frameworks$/, save, async () => {
    await another.click();
    await name.fill("Safety board");
  });
  await expect(page.getByRole("status")).toContainText("Saved.");
  await expect(name).toHaveValue("Safety board");
  await save.click();
  await expect(name).toHaveCount(0);
  expect(sent).toEqual(["POST Board", "POST Safety board"]);
});

test("a framework opened again while the page is read again waits with its save, then shows what was saved", async ({
  page,
}) => {
  let stored: Record<string, unknown> = {
    pid: "g1",
    name: "Board",
    description: null,
    scope: "plan",
    owner_plan_pid: PID,
    plans_using: 1,
    path: [],
    decision_rights: [],
    forums: [],
  };
  await page.route(/\/api\/governance-frameworks(\/g1)?$/, (r) => {
    if (r.request().method() === "GET") return r.fulfill({ json: [stored] });
    stored = { ...stored, ...r.request().postDataJSON() };
    return r.fulfill({ json: stored });
  });
  await page.route(`**/api/plans/${PID}/governance-framework`, (r) =>
    r.fulfill({
      json: {
        plan_pid: PID,
        source: "own",
        from_plan_pid: null,
        governance_framework: stored,
        reason: null,
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/governance-framework`);
  const open = page.getByRole("button", { name: "Edit", exact: true });
  await open.click();
  const name = page.getByLabel("Name");
  await name.fill("Safety board");
  const save = page.getByRole("button", { name: "Save" });
  await whileReadingAgain(page, /\/governance-framework$/, save, async () => {
    await expect(name).toHaveCount(0);
    await open.click();
    await expect(name).toHaveValue("Board");
    await expect(save).toBeDisabled();
  });
  await expect(name).toHaveValue("Safety board");
  await expect(save).toBeEnabled();
});
