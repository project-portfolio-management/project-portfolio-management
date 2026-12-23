// PL-6 in a real browser: the list says what is in force, a draft is edited and sent for
// review, an approved version is brought into force, a final version cannot be edited,
// each state has one primary button, and the pages pass the axe audit.

import { test, expect, type Page } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { holdFirst, primaryButtons, settle, whileSaving } from "./fixtures";

async function audit(page: Page) {
  await settle(page);
  const r = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
    .analyze();
  expect(
    r.violations
      .filter((v) => v.impact === "serious" || v.impact === "critical")
      .map(
        (v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join("; ")}`,
      ),
  ).toEqual([]);
}

const ver = (n: number, status: string, over = {}) => ({
  pid: `v${n}`,
  version: n,
  status,
  change_summary: null,
  approval_pid: null,
  effective_from: null,
  superseded_on: null,
  superseded_by: null,
  created_by: "me",
  ...over,
});
const APPROVER = "3f2c6b7e-0000-4000-8000-0000000000b2";

test("the list shows what is in force and creates a document", async ({
  page,
}) => {
  let created: unknown = null;
  const doc = {
    pid: "d1",
    title: "Safety policy",
    plan_pid: null,
    created_by: "me",
    in_force_today: 2,
    versions: [ver(1, "superseded"), ver(2, "effective")],
  };
  await page.route("**/api/documents", (r) => {
    if (r.request().method() === "POST") {
      created = r.request().postDataJSON();
      return r.fulfill({
        json: {
          ...doc,
          pid: "d2",
          title: "Travel policy",
          in_force_today: null,
          versions: [ver(1, "draft")],
        },
      });
    }
    return r.fulfill({ json: [doc] });
  });
  await page.goto("/en-001/documents");
  await expect(page.getByRole("link", { name: "Safety policy" })).toBeVisible();
  await expect(page.getByText("Version 2 in force")).toBeVisible();
  await page.getByLabel("Title").fill("Travel policy");
  await page.getByRole("button", { name: "Create document" }).click();
  await expect(page.getByRole("link", { name: "Travel policy" })).toBeVisible();
  expect(created).toMatchObject({ title: "Travel policy" });
  expect(await primaryButtons(page)).toEqual(["Create document"]);
  await audit(page);
});

test("a draft is edited and sent for review; one primary button", async ({
  page,
}) => {
  let sent: unknown = null;
  let edited: unknown = null;
  const draft = {
    pid: "d1",
    title: "Safety policy",
    plan_pid: null,
    created_by: "me",
    in_force_today: null,
    versions: [ver(1, "draft")],
  };
  await page.route("**/api/documents/d1", (r) => r.fulfill({ json: draft }));
  await page.route("**/api/documents/d1/versions/1", (r) => {
    if (r.request().method() === "PUT") {
      edited = r.request().postDataJSON();
      return r.fulfill({ json: { ...ver(1, "draft"), body: "New text" } });
    }
    return r.fulfill({ json: { ...ver(1, "draft"), body: "Wear boots." } });
  });
  await page.route("**/api/documents/d1/versions/1/submit", (r) => {
    sent = r.request().postDataJSON();
    return r.fulfill({ json: ver(1, "in_review", { approval_pid: "a1" }) });
  });
  await page.goto("/en-001/documents/d1");
  await expect(page.getByLabel("Text", { exact: true })).toHaveValue(
    "Wear boots.",
  );
  expect(await primaryButtons(page)).toEqual(["Send for review"]);
  await page.getByLabel("Text", { exact: true }).fill("New text");
  await page.getByRole("button", { name: "Save draft" }).click();
  await expect(page.getByRole("status")).toContainText("Saved.");
  expect(edited).toMatchObject({ body: "New text" });
  await page.getByLabel("Approver's id").fill("not-an-id");
  await page.getByRole("button", { name: "Send for review" }).click();
  await expect(page.getByRole("alert")).toContainText("approver's id");
  expect(sent).toBeNull();
  await page.getByLabel("Approver's id").fill(APPROVER);
  await page.getByRole("button", { name: "Send for review" }).click();
  await expect(page.getByRole("status")).toContainText("Sent for review.");
  await expect.poll(() => sent).toEqual({ approver_ref: `person:${APPROVER}` });
  await audit(page);
});

test("an approved version comes into force; a final version is read-only; the date lookup answers", async ({
  page,
}) => {
  let made = false;
  const approved = {
    pid: "d1",
    title: "Safety policy",
    plan_pid: null,
    created_by: "me",
    in_force_today: 1,
    versions: [
      ver(1, "effective", { effective_from: "2026-10-01" }),
      ver(2, "approved", { approval_pid: "a2" }),
    ],
  };
  await page.route("**/api/documents/d1", (r) => r.fulfill({ json: approved }));
  await page.route("**/api/documents/d1/versions/2", (r) =>
    r.fulfill({
      json: { ...ver(2, "approved", { approval_pid: "a2" }), body: "v2 text" },
    }),
  );
  await page.route("**/api/documents/d1/versions/1", (r) =>
    r.fulfill({
      json: {
        ...ver(1, "effective", { effective_from: "2026-10-01" }),
        body: "v1 text",
      },
    }),
  );
  await page.route("**/api/documents/d1/versions/2/make-effective", (r) => {
    made = true;
    return r.fulfill({
      json: ver(2, "effective", { effective_from: "2026-10-06" }),
    });
  });
  await page.route("**/api/documents/d1/in-force**", (r) =>
    r.fulfill({
      json: {
        document_pid: "d1",
        on: "2026-10-02",
        in_force: ver(1, "effective"),
      },
    }),
  );
  await page.goto("/en-001/documents/d1");
  await expect(
    page.getByRole("button", { name: "Bring into force today" }),
  ).toBeVisible();
  expect(await primaryButtons(page)).toEqual(["Bring into force today"]);
  await page.getByRole("button", { name: /Version 1 — In force/ }).click();
  await expect(page.getByText("This version's text is final")).toBeVisible();
  await expect(page.getByLabel("Text", { exact: true })).toHaveCount(0);
  await page.getByLabel("Date", { exact: true }).fill("2026-10-02");
  await page.getByRole("button", { name: "Look up" }).click();
  await expect(page.getByTestId("in-force")).toContainText(
    "Version 1 was in force on 2 Oct 2026.",
  );
  await page.getByRole("button", { name: "Bring into force today" }).click();
  await expect(page.getByRole("status")).toContainText("In force from today.");
  expect(made).toBe(true);
  await audit(page);
});

// AU-179: the version sent for review was the stored one, not the one on the screen, and opening another lost the text.
test("changed text is saved before it is sent, and nothing is sent when saving fails", async ({
  page,
}) => {
  const calls: string[] = [];
  let refuse = true;
  let status = "draft";
  let body = "Wear boots.";
  await page.route("**/api/documents/d1", (r) =>
    r.fulfill({
      json: {
        pid: "d1",
        title: "Safety policy",
        plan_pid: null,
        created_by: "me",
        in_force_today: null,
        versions: [ver(1, status, { approval_pid: "a1" })],
      },
    }),
  );
  await page.route("**/api/documents/d1/versions/1", (r) => {
    if (r.request().method() === "PUT") {
      calls.push("save");
      if (refuse)
        return r.fulfill({ status: 409, json: { error: "conflict" } });
      body = (r.request().postDataJSON() as { body: string }).body;
    }
    return r.fulfill({ json: { ...ver(1, status), body } });
  });
  await page.route("**/api/documents/d1/versions/1/submit", (r) => {
    calls.push("submit");
    status = "in_review";
    return r.fulfill({ json: ver(1, "in_review", { approval_pid: "a1" }) });
  });
  await page.goto("/en-001/documents/d1");
  const text = page.getByLabel("Text", { exact: true });
  await expect(text).toHaveValue("Wear boots.");
  await text.fill("Wear boots and a hat.");
  await page.getByLabel("Approver's id").fill(APPROVER);
  await page.getByRole("button", { name: "Send for review" }).click();
  await expect(page.getByRole("alert")).toBeVisible();
  expect(calls).toEqual(["save"]);
  await expect(text).toHaveValue("Wear boots and a hat.");

  refuse = false;
  await page.getByRole("button", { name: "Send for review" }).click();
  await expect(page.getByRole("status")).toContainText("Sent for review.");
  expect(calls).toEqual(["save", "save", "submit"]);
  await expect(page.locator("pre.body")).toHaveText("Wear boots and a hat.");
});

test("opening another version asks before typed text is lost, and a failed read is said", async ({
  page,
}) => {
  let fail = true;
  await page.route("**/api/documents/d1", (r) =>
    r.fulfill({
      json: {
        pid: "d1",
        title: "Safety policy",
        plan_pid: null,
        created_by: "me",
        in_force_today: 1,
        versions: [ver(1, "effective"), ver(2, "draft")],
      },
    }),
  );
  await page.route("**/api/documents/d1/versions/*", (r) => {
    if (r.request().url().endsWith("/2"))
      return r.fulfill({ json: { ...ver(2, "draft"), body: "v2 text" } });
    return fail
      ? r.fulfill({ status: 500, json: { error: "boom" } })
      : r.fulfill({ json: { ...ver(1, "effective"), body: "v1 text" } });
  });
  await page.goto("/en-001/documents/d1");
  const text = page.getByLabel("Text", { exact: true });
  await expect(text).toHaveValue("v2 text");
  await text.fill("typed");
  const ask = page.getByRole("alertdialog");
  const first = page.getByRole("button", { name: /Version 1 — In force/ });
  await first.click();
  await expect(ask).toContainText(
    "Your changes to this version are not saved.",
  );
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(text).toHaveValue("typed");

  // The other version cannot be read: that is said, and the text is still there.
  await first.click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.getByRole("alert")).toHaveText(
    "Could not load the document",
  );
  await expect(text).toHaveValue("typed");

  fail = false;
  await first.click();
  await ask.getByRole("button", { name: "OK" }).click();
  await expect(page.locator("pre.body")).toHaveText("v1 text");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

/** Version 1 in force, 2 a draft (what is stored changes when it is saved), 3 refused by the service when `fail`. */
async function stubVersions(page: Page, fail: number[] = []) {
  let stored = "v2 text";
  const versions = [ver(1, "effective"), ver(2, "draft"), ver(3, "superseded")];
  await page.route("**/api/documents/d1", (r) =>
    r.fulfill({
      json: {
        pid: "d1",
        title: "Safety policy",
        plan_pid: null,
        created_by: "me",
        in_force_today: 1,
        versions,
      },
    }),
  );
  await page.route("**/api/documents/d1/versions/*", (r) => {
    const n = Number(r.request().url().split("/").at(-1));
    if (fail.includes(n))
      return r.fulfill({ status: 500, json: { error: "boom" } });
    if (r.request().method() === "PUT")
      stored = (r.request().postDataJSON() as { body: string }).body;
    return r.fulfill({
      json: { ...versions[n - 1], body: n === 2 ? stored : `v${n} text` },
    });
  });
  await page.route("**/api/documents/d1/versions/2/submit", (r) => {
    versions[1] = ver(2, "in_review", { approval_pid: "a1" });
    return r.fulfill({ json: versions[1] });
  });
  await page.goto("/en-001/documents/d1");
  const text = page.getByLabel("Text", { exact: true });
  await expect(text).toHaveValue("v2 text");
  return {
    text,
    version: (n: number) =>
      page.getByRole("button", { name: new RegExp(`Version ${n} — `) }),
  };
}

test("a version that arrives late does not replace text typed since, nor the version gone back to", async ({
  page,
}) => {
  const { text, version } = await stubVersions(page);
  const slow = await holdFirst(page, /versions\/1$/);
  await version(1).click();
  await text.fill("typed");
  await slow.release();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText(
    "Your changes to this version are not saved.",
  );
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(text).toHaveValue("typed");

  // Going back to the version on the screen gives up the one on its way, without a question.
  const again = await holdFirst(page, /versions\/1$/);
  await version(1).click();
  await ask.getByRole("button", { name: "OK" }).click();
  await version(2).click();
  await again.release();
  await expect(ask).toHaveCount(0);
  await expect(text).toHaveValue("typed");
  await expect(page.locator("pre.body")).toHaveCount(0);
});

test("text typed while the draft is being saved stays", async ({ page }) => {
  const { text } = await stubVersions(page);
  const slow = await holdFirst(page, /versions\/2$/);
  await text.fill("one");
  await page.getByRole("button", { name: "Save draft" }).click();
  await text.fill("one two");
  await slow.release();
  await expect(page.getByRole("status")).toContainText("Saved.");
  await expect(text).toHaveValue("one two");
  // It is still unsaved, and the next save sends it.
  const saved = page.waitForResponse(
    (r) => r.request().method() === "PUT" && r.url().endsWith("/versions/2"),
  );
  await page.getByRole("button", { name: "Save draft" }).click();
  await saved;
  await page.reload();
  await expect(text).toHaveValue("one two");
});

test("a late failure is not said of the version now open, and a late answer does not hide a newer failure", async ({
  page,
}) => {
  const { text, version } = await stubVersions(page, [1]);
  const failing = await holdFirst(page, /versions\/1$/);
  await version(1).click();
  await version(3).click();
  await expect(page.locator("pre.body")).toHaveText("v3 text");
  await failing.release();
  await expect(page.getByRole("alert")).toHaveCount(0);

  await version(2).click();
  await expect(text).toHaveValue("v2 text");
  const late = await holdFirst(page, /versions\/3$/);
  await version(3).click();
  await version(1).click();
  await expect(page.getByRole("alert")).toBeVisible();
  await late.release();
  await expect(page.getByRole("alert")).toBeVisible();
});

// The draft sent for review stayed on the screen as a draft, as only the version being opened was read.
for (const back of ["it cannot be read", "the reader goes back"])
  test(`a version sent for review is final on the screen when another is opened meanwhile and ${back}`, async ({
    page,
  }) => {
    const { text, version } = await stubVersions(page, [1]);
    await page.getByLabel(/approver's id/i).fill(APPROVER);
    const sending = await holdFirst(page, /versions\/2\/submit$/);
    const opening = await holdFirst(page, /versions\/1$/);
    await page.getByRole("button", { name: "Send for review" }).click();
    await version(1).click();
    await sending.release();
    await expect(page.getByRole("status")).toContainText("Sent for review");
    await expect(text).toHaveValue("v2 text");
    if (back === "the reader goes back") await version(2).click();
    else await opening.release();
    await expect(page.locator("pre.body")).toHaveText("v2 text");
    await expect(page.getByRole("button", { name: "Save draft" })).toHaveCount(
      0,
    );
    // That the other version could not be read is still said.
    if (back === "it cannot be read")
      await expect(page.getByRole("alert")).toHaveText(
        "Could not load the document",
      );
  });

// Two saves at once: the first one's re-read arrived after the second save, and put the older text back.
test("a draft is saved or sent one at a time, until the text is read again", async ({
  page,
}) => {
  const { text } = await stubVersions(page);
  let free = () => {};
  const gate = new Promise<void>((resolve) => (free = resolve));
  const reread = page.waitForRequest(
    (r) => r.method() === "GET" && r.url().endsWith("/versions/2"),
  );
  await page.route("**/api/documents/d1/versions/2", async (r) => {
    if (r.request().method() === "GET") await gate;
    return r.fallback();
  });
  const save = page.getByRole("button", { name: "Save draft" });
  const send = page.getByRole("button", { name: "Send for review" });
  await text.fill("one");
  await save.click();
  await reread;
  await expect(save).toBeDisabled();
  await expect(send).toBeDisabled();
  await text.fill("one two");
  free();
  await expect(save).toBeEnabled();
  await expect(send).toBeEnabled();
  await save.click();
  await expect(save).toBeEnabled();
  await expect(text).toHaveValue("one two");
});

test("a draft left and opened again while it is being saved has the text that was saved", async ({
  page,
}) => {
  const { text, version } = await stubVersions(page);
  await text.fill("one");
  const save = page.getByRole("button", { name: "Save draft" });
  await whileSaving(page, /versions\/2$/, save, async () => {
    await version(1).click();
    await page
      .getByRole("alertdialog")
      .getByRole("button", { name: "OK" })
      .click();
    await expect(page.locator("pre.body")).toHaveText("v1 text");
    await version(2).click();
    await expect(text).toHaveValue("v2 text");
  });
  await expect(page.getByRole("status")).toContainText("Saved.");
  await expect(text).toHaveValue("one");
});
