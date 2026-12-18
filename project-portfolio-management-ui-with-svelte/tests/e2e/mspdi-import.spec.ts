// NC-13 (NC-1 slice 12 part k) in a real browser: `/mspdi-import` takes up to ten MS Project files, each into a new plan
// or a chosen one; a preview that writes nothing comes first, then the same button imports after a question; each
// project's outcome is a word with the importer's report; resources are listed once and never matched to people; a
// failed project's English error is not shown. Linked from /jobs. Welsh; axe.

import { test, expect, type Page } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { PID, settle, stubPlansApi } from "./fixtures";

const XML =
  '<?xml version="1.0"?><Project xmlns="http://schemas.microsoft.com/project"><Name>Alpha</Name><CreationDate>2026-01-05T09:00:00</CreationDate></Project>';
const report = (dry: boolean) => ({
  dry_run: dry,
  tasks_in_file: 4,
  tasks_created: 4,
  tasks_updated: 0,
  links_in_file: 2,
  links_created: dry ? 0 : 2,
  links_already_present: 0,
  unmapped: [],
  note: "",
});
// AU-11: for a plan that does not exist yet, the service's preview holds the file's counts only (`summary_of` in
// `mspdi_batch.rs`): no `dry_run` and no outcome counts.
const fileOnly = {
  project_name: "Alpha",
  tasks_in_file: 4,
  links_in_file: 2,
  unmapped: [],
  note: "service text",
};
const answer = (dry: boolean, fail = false) => ({
  dry_run: dry,
  projects: fail
    ? [
        {
          project: "alpha.xml",
          outcome: "failed",
          error: "service text",
          plan_pid: "99999999-9999-4999-8999-999999999999",
          plan_created: true,
        },
        { project: "beta.xml", outcome: "not_attempted" },
      ]
    : [
        {
          project: "alpha.xml",
          outcome: dry ? "would_import" : "imported",
          plan_pid: dry ? null : "99999999-9999-4999-8999-999999999999",
          plan_created: !dry,
          plan_would_be_created: dry,
          report: dry ? fileOnly : report(dry),
        },
        {
          project: "beta.xml",
          outcome: dry ? "would_import" : "imported",
          plan_pid: PID,
          plan_created: false,
          plan_would_be_created: false,
          report: report(dry),
        },
      ],
  failed_at: fail ? 0 : null,
  resource_pool: [
    {
      name: "Ana",
      projects: ["alpha.xml", "beta.xml"],
      assignments: 3,
      note: "service text",
    },
  ],
  cross_project_links: dry
    ? { would_create: 1, unresolved: [{ reason: "service text" }] }
    : fail
      ? { created: 0, reason: "service text", unresolved: [] }
      : { created: 1, already_present: 0, unresolved: [] },
});

async function stub(
  page: Page,
  opts: { fail?: boolean; unfinished?: boolean } = {},
) {
  const sent: Array<{
    dry: string | null;
    body: { projects: Array<Record<string, string>>; parent_pid?: string };
  }> = [];
  await stubPlansApi(page);
  await page.route("**/api/import/mspdi-batch*", (route) => {
    const url = new URL(route.request().url());
    const dry = url.searchParams.get("dry_run");
    sent.push({ dry, body: route.request().postDataJSON() });
    return route.fulfill({
      json: {
        ...answer(dry === "true", opts.fail && dry === "false"),
        job_error: opts.unfinished && dry === "false" ? "service text" : null,
      },
    });
  });
  return sent;
}
const files = [
  { name: "alpha.xml", mimeType: "application/xml", buffer: Buffer.from(XML) },
  {
    name: "beta.xml",
    mimeType: "application/xml",
    buffer: Buffer.from(XML.replace("Alpha", "Beta")),
  },
];

test("files are previewed first, then imported after a question", async ({
  page,
}) => {
  const sent = await stub(page);
  await page.goto("/en-001/mspdi-import");
  await settle(page);
  await expect(
    page.getByRole("heading", {
      level: 1,
      name: "Import several MS Project files",
    }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(page.getByRole("alert")).toHaveText(
    "Choose at least one file first.",
  );
  await page
    .getByLabel("Files (MS Project XML, at most ten)")
    .setInputFiles(files);
  const beta = page.getByRole("group", { name: "beta.xml" });
  await beta.getByLabel("Into").selectOption("existing");
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(page.getByRole("alert")).toHaveText(
    "Choose the plan for “beta.xml” first.",
  );
  expect(sent).toEqual([]);
  await beta.getByRole("combobox", { name: /^Plan/ }).selectOption(PID);
  await page
    .getByRole("group", { name: "alpha.xml" })
    .getByLabel(/New plan's name/)
    .fill(" Alpha rollout ");
  await page.getByRole("button", { name: "Preview the import" }).click();
  const result = page.getByTestId("batch-result");
  await expect(
    result.getByRole("heading", { level: 2, name: "Preview" }),
  ).toBeVisible();
  await expect(result).toContainText("alpha.xml · would be imported");
  await expect(result).toContainText("a new plan would be made");
  await expect(result).toContainText(
    "Links between the files that would be made: 1.",
  );
  await expect(result).toContainText(
    "Links that point outside the files or to a missing task, not made: 1.",
  );
  await expect(result).toContainText("Ana — assignments: 3");
  const counted = result.getByRole("article");
  await expect(counted.nth(0)).toContainText(
    "In the file: 4 tasks; 2 dependencies. The plan does not exist yet, so the full report comes with the import.",
  );
  await expect(counted.nth(0)).not.toContainText("reated");
  await expect(counted.nth(1)).toContainText(
    "Would create 4 tasks and update 0; 2 dependencies.",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
  expect(sent[0]?.dry).toBe("true");
  expect(
    sent[0]?.body.projects.map((p) => ({ name: p.name, plan_pid: p.plan_pid })),
  ).toEqual([
    { name: "Alpha rollout", plan_pid: undefined },
    { name: undefined, plan_pid: PID },
  ]);
  const ask = page.getByRole("alertdialog");
  await page.getByRole("button", { name: "Import", exact: true }).click();
  await expect(ask).toContainText("This is not one transaction");
  await ask.getByRole("button", { name: "Cancel" }).click();
  expect(sent).toHaveLength(1);
  await page.getByRole("button", { name: "Import", exact: true }).click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(
    result.getByRole("heading", { level: 2, name: "Imported" }),
  ).toBeVisible();
  await expect(result).toContainText("a new plan was made");
  await expect(result).toContainText("Links made: 1; already there: 0.");
  expect(sent[1]?.dry).toBe("false");
  const a = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    a.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map((v) => v.id),
  ).toEqual([]);
});

// AU-6: what is imported is what was previewed.
test("a change after a preview needs a new preview", async ({ page }) => {
  const sent = await stub(page);
  await page.goto("/en-001/mspdi-import");
  await settle(page);
  await page
    .getByLabel("Files (MS Project XML, at most ten)")
    .setInputFiles(files);
  const result = page.getByTestId("batch-result");
  const preview = page.getByRole("button", { name: "Preview the import" });
  const alpha = page.getByRole("group", { name: "alpha.xml" });

  await preview.click();
  await expect(result).toBeVisible();
  await alpha.getByLabel(/New plan's name/).fill("Another name");
  await expect(result).toHaveCount(0);

  await preview.click();
  await expect(result).toBeVisible();
  await alpha.getByLabel("Into").selectOption("existing");
  await expect(result).toHaveCount(0);
  await expect(preview).toBeVisible();
  expect(sent.map((s) => s.dry)).toEqual(["true", "true"]);
});

test("nothing can be changed while a preview is pending", async ({ page }) => {
  await stub(page);
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route("**/api/import/mspdi-batch*", async (route) => {
    await held;
    await route.fulfill({ json: answer(true) });
  });
  await page.goto("/en-001/mspdi-import");
  await settle(page);
  const picker = page.getByLabel("Files (MS Project XML, at most ten)");
  await picker.setInputFiles(files);
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect(picker).toBeDisabled();
  await expect(
    page.getByRole("group", { name: "alpha.xml" }).getByLabel("Into"),
  ).toBeDisabled();
  release();
  await expect(picker).toBeEnabled();
});

test("a failed project is said in the page's words, and the rest are not attempted", async ({
  page,
}) => {
  const sent = await stub(page, { fail: true });
  await page.goto("/en-001/mspdi-import");
  await settle(page);
  await page
    .getByLabel("Files (MS Project XML, at most ten)")
    .setInputFiles(files);
  await page.getByRole("button", { name: "Preview the import" }).click();
  await page.getByRole("button", { name: "Import", exact: true }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  const result = page.getByTestId("batch-result");
  await expect(result).toContainText("alpha.xml · failed");
  await expect(result).toContainText(
    "This project failed, so the ones after it were not attempted.",
  );
  await expect(result).toContainText("beta.xml · not attempted");
  await expect(result).toContainText(
    "No links between the files were made, because a project failed.",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
  // The plan the failed project had made is named, and the next try goes into it (AU-112).
  await expect(result.getByRole("link", { name: "alpha.xml" })).toHaveAttribute(
    "href",
    "/en-001/plans/99999999-9999-4999-8999-999999999999",
  );
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect.poll(() => sent.length).toBe(3);
  expect(sent[2]?.body.projects.map((p) => p.plan_pid)).toEqual([
    "99999999-9999-4999-8999-999999999999",
    undefined,
  ]);
  // The mended file is chosen again, and still goes into that plan.
  await page
    .getByLabel("Files (MS Project XML, at most ten)")
    .setInputFiles(files);
  await expect(
    page.getByRole("group", { name: "alpha.xml" }).getByLabel("Into"),
  ).toHaveValue("existing");
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect.poll(() => sent.length).toBe(4);
  expect(sent[3]?.body.projects.map((p) => p.plan_pid)).toEqual([
    "99999999-9999-4999-8999-999999999999",
    undefined,
  ]);
});

test("projects saved by a job that could not finish are said to be saved", async ({
  page,
}) => {
  const sent = await stub(page, { unfinished: true });
  await page.goto("/en-001/mspdi-import");
  await settle(page);
  await page
    .getByLabel("Files (MS Project XML, at most ten)")
    .setInputFiles(files);
  await page.getByRole("button", { name: "Preview the import" }).click();
  await page.getByRole("button", { name: "Import", exact: true }).click();
  await page
    .getByRole("alertdialog")
    .getByRole("button", { name: "OK" })
    .click();
  await expect(page.getByRole("alert")).toHaveText(
    "The projects were saved, but the links between the files were not made. Import again to finish: plans that exist are updated, not duplicated.",
  );
  await expect(page.getByText("service text")).toHaveCount(0);
  await page.getByRole("button", { name: "Preview the import" }).click();
  await expect.poll(() => sent.length).toBe(3);
  expect(sent[2]?.body.projects[0]?.plan_pid).toBe(
    "99999999-9999-4999-8999-999999999999",
  );
});

test("more than ten files are refused before anything is read; /jobs links here", async ({
  page,
}) => {
  await stub(page);
  await page.goto("/en-001/mspdi-import");
  await settle(page);
  await page.getByLabel("Files (MS Project XML, at most ten)").setInputFiles(
    Array.from({ length: 11 }, (_, i) => ({
      name: `p${i}.xml`,
      mimeType: "application/xml",
      buffer: Buffer.from(XML),
    })),
  );
  await expect(page.getByRole("alert")).toHaveText("Choose at most ten files.");
  await page.route("**/api/plans/bulk-jobs*", (r) => r.fulfill({ json: [] }));
  await page.route("**/api/plans/review-queue*", (r) =>
    r.fulfill({ json: [] }),
  );
  await page.goto("/en-001/jobs");
  await expect(
    page.getByRole("link", { name: "Import several MS Project files" }),
  ).toHaveAttribute("href", "/en-001/mspdi-import");
});

test("reads in Welsh", async ({ page }) => {
  await stub(page);
  await page.goto("/cy-001/mspdi-import");
  await expect(
    page.getByRole("heading", {
      level: 1,
      name: "Mewnforio sawl ffeil MS Project",
    }),
  ).toBeVisible();
});
