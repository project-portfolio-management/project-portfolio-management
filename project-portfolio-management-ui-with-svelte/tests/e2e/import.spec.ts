// T-28n in a real browser: a CSV is previewed (nothing written), the same button then
// imports, and what was left out is listed. One primary button throughout.

import { test, expect, type Page } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { PID, primaryButtons, settle } from "./fixtures";

async function audit(page: Page) {
  await settle(page);
  const r = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => v.id),
  ).toEqual([]);
}

const REPORT = {
  dry_run: true,
  source: "jira",
  items_in_file: 3,
  tasks_created: 3,
  tasks_updated: 0,
  links_in_file: 1,
  links_created: 0,
  links_already_present: 0,
  note: "Due dates come across as deadlines.",
  unmapped: [{ what: "column", key: null, reason: "sprint: not imported" }],
};

test("preview first, then import; the report lists what was left out", async ({
  page,
}) => {
  const calls: {
    dry: string | null;
    body: string | null;
    type: string | undefined;
  }[] = [];
  await page.route(`**/api/plans/${PID}/import/jira**`, (r) => {
    const dry = new URL(r.request().url()).searchParams.get("dry_run");
    calls.push({
      dry,
      body: r.request().postData(),
      type: r.request().headers()["content-type"],
    });
    return r.fulfill({
      json:
        dry === "false"
          ? { ...REPORT, dry_run: false, links_created: 1 }
          : REPORT,
    });
  });
  await page.goto(`/en-001/plans/${PID}/import`);
  await expect(
    page.getByRole("button", { name: "Preview the import" }),
  ).toBeDisabled();
  await page.getByLabel("File", { exact: true }).setInputFiles({
    name: "jira.csv",
    mimeType: "text/csv",
    buffer: Buffer.from("Issue key,Summary\nP-1,One\n"),
  });
  expect(await primaryButtons(page)).toEqual(["Preview the import"]);
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(page.getByRole("status")).toContainText(
    "Would create 3 tasks and update 0; 1 dependency.",
  );
  await expect(page.getByText("Columns not imported (1)")).toBeVisible();
  expect(calls).toHaveLength(1);
  expect(calls[0]).toMatchObject({
    dry: "true",
    body: "Issue key,Summary\nP-1,One\n",
    type: "text/csv",
  });
  expect(await primaryButtons(page)).toEqual(["Import 3 tasks"]);
  await audit(page);
  await page.getByRole("button", { name: "Import 3 tasks" }).click();
  await expect(page.getByRole("status")).toContainText(
    "Created 3 tasks and updated 0; 1 dependency.",
  );
  expect(calls[1]?.dry).toBe("false");
});

test("a parent left out by an import is said in words, and other reasons are marked as English (AU-174)", async ({
  page,
}) => {
  await page.route(`**/api/plans/${PID}/import/jira**`, (r) =>
    r.fulfill({
      json: {
        ...REPORT,
        unmapped: [
          ...REPORT.unmapped,
          {
            what: "parent",
            key: "P-7",
            reason:
              "with the parents set in the plan it would put the task under itself; its parent was left as it was",
          },
        ],
      },
    }),
  );
  await page.goto(`/de-001/plans/${PID}/import`);
  await page.locator("input[type=file]").setInputFiles({
    name: "jira.csv",
    mimeType: "text/csv",
    buffer: Buffer.from("Issue key,Summary\nP-1,One\n"),
  });
  await page.getByRole("button", { name: "Vorschau des Imports" }).click();
  const report = page.getByTestId("report");
  await expect(report).toBeVisible();
  for (const group of await report.locator("summary").all())
    await group.click();
  await expect(
    report.getByRole("listitem").filter({ hasText: "P-7" }),
  ).toContainText("läge die Aufgabe unter sich selbst");
  await expect(report.getByText("sprint: not imported")).toHaveAttribute(
    "lang",
    "en",
  );
});

test("a refusal is shown, and changing tracker clears the file", async ({
  page,
}) => {
  await page.route(`**/api/plans/${PID}/import/asana**`, (r) =>
    r.fulfill({
      status: 422,
      json: {
        error: "unprocessable_entity",
        description:
          "this does not look like that export: missing column(s) task id",
      },
    }),
  );
  await page.goto(`/en-001/plans/${PID}/import`);
  await page.getByLabel("Tracker").selectOption("asana");
  await page.getByLabel("File", { exact: true }).setInputFiles({
    name: "x.csv",
    mimeType: "text/csv",
    buffer: Buffer.from("a,b\n"),
  });
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(page.getByRole("alert")).toContainText(
    "Something you entered is not accepted.",
  );
  await page.getByLabel("Tracker").selectOption("jira");
  await expect(
    page.getByRole("button", { name: "Preview the import" }),
  ).toBeDisabled();
});

test("Microsoft Project XML goes to its own endpoint and its report reads the same way", async ({
  page,
}) => {
  let seen: { type: string | undefined; body: string | null } | null = null;
  await page.route(`**/api/plans/${PID}/import/mspdi**`, (r) => {
    seen = {
      type: r.request().headers()["content-type"],
      body: r.request().postData(),
    };
    return r.fulfill({
      json: {
        dry_run: true,
        project_name: "Apollo",
        tasks_in_file: 4,
        tasks_created: 4,
        tasks_updated: 0,
        links_in_file: 2,
        links_created: 0,
        links_already_present: 0,
        calendar_imported: true,
        note: "Summary tasks come without dates.",
        unmapped: [
          {
            what: "resource",
            uid: null,
            reason: "Ann: not matched to a person",
          },
          { what: "link", uid: 7, reason: "a link was skipped" },
        ],
      },
    });
  });
  await page.goto(`/en-001/plans/${PID}/import`);
  await page.getByLabel("Tracker").selectOption("mspdi");
  await expect(page.getByText("File → Save As → XML Format")).toBeVisible();
  await page.getByLabel("File", { exact: true }).setInputFiles({
    name: "plan.xml",
    mimeType: "application/xml",
    buffer: Buffer.from("<Project/>"),
  });
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(page.getByRole("status")).toContainText(
    "Would create 4 tasks and update 0; 2 dependencies.",
  );
  await expect(
    page.getByText("Resources not matched to people (1)"),
  ).toBeVisible();
  await expect(
    page.getByText("The project calendar comes across."),
  ).toBeVisible();
  expect(seen).toMatchObject({ type: "application/xml", body: "<Project/>" });
  await audit(page);
});

// AU-6: a preview answer cannot arrive for choices made after it was asked for.
test("the tracker and file cannot be changed while a preview is pending", async ({
  page,
}) => {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(`**/api/plans/${PID}/import/jira**`, async (r) => {
    await held;
    await r.fulfill({ json: REPORT });
  });
  await page.goto(`/en-001/plans/${PID}/import`);
  await page.getByLabel("File", { exact: true }).setInputFiles({
    name: "jira.csv",
    mimeType: "text/csv",
    buffer: Buffer.from("Issue key,Summary\nP-1,One\n"),
  });
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(page.getByLabel("Tracker")).toBeDisabled();
  await expect(page.getByLabel("File", { exact: true })).toBeDisabled();
  release();
  await expect(page.getByLabel("Tracker")).toBeEnabled();
});
