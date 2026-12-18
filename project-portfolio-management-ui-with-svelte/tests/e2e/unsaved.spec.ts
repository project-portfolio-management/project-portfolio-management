// RE-13: what was typed into the plan form outlives an ended session, and leaving with changes not saved asks first.
import { test, expect, type Page } from "./test";
import { PID, settle, stubPlansApi } from "./fixtures";

test("a save refused because the session ended keeps what was typed and offers sign-in in a new tab", async ({
  page,
}) => {
  await stubPlansApi(page);
  let answer = 401;
  await page.route("**/api/proxy/api/plans", async (route) => {
    if (route.request().method() !== "POST") return route.fallback();
    if (answer === 401)
      return route.fulfill({ status: 401, json: { error: "unauthorized" } });
    return route.fulfill({ json: { pid: PID, name: "Clinic move" } });
  });
  await page.goto("/en-001/plans/new");
  const name = page.locator("main form input[type=text]").first();
  await name.fill("Clinic move");
  await page.locator("main form button[type=submit]").click();

  const alert = page.locator("main [role=alert]");
  await expect(alert).toContainText(
    "Your session has ended. What you typed is still here",
  );
  const signIn = alert.getByRole("link", {
    name: "Sign in again (opens a new tab)",
  });
  await expect(signIn).toHaveAttribute("target", "_blank");
  await expect(signIn).toHaveAttribute("href", "/en-001/signin");
  await expect(name).toHaveValue("Clinic move");
  await expect(page).toHaveURL(/\/plans\/new$/);

  // Signed in again elsewhere, the same form saves.
  answer = 200;
  await page.locator("main form button[type=submit]").click();
  await expect(alert).toHaveCount(0);
});

test("leaving the form with changes not saved asks first, and staying keeps them", async ({
  page,
}) => {
  await stubPlansApi(page);
  await page.goto("/en-001/plans/new");
  const name = page.locator("main form input[type=text]").first();
  await name.fill("Half-written plan");
  const asked: string[] = [];
  page.once("dialog", async (d) => {
    asked.push(d.message());
    await d.dismiss();
  });
  await page.evaluate(() => {
    const a = document.querySelector<HTMLAnchorElement>('a[href$="/plans"]');
    a?.click();
  });
  await expect
    .poll(() => asked)
    .toEqual(["You have changes that are not saved. Leave this page anyway?"]);
  await expect(page).toHaveURL(/\/plans\/new$/);
  await expect(name).toHaveValue("Half-written plan");
});

test("leaving by the command palette while a save is on its way asks, and the save's own move does not (RE-48)", async ({
  page,
}) => {
  await stubPlansApi(page);
  let answer = () => {};
  const held = new Promise<void>((done) => (answer = done));
  await page.route("**/api/proxy/api/plans", async (route) => {
    if (route.request().method() !== "POST") return route.fallback();
    await held;
    return route.fulfill({ json: { pid: PID, name: "Clinic move" } });
  });
  let asked = 0;
  page.on("dialog", (d) => {
    asked += 1;
    void d.dismiss();
  });
  await page.goto("/en-001/plans/new");
  await settle(page);
  const name = page.locator("main form input[type=text]").first();
  await name.fill("Clinic move");
  const sent = page.waitForRequest(
    (r) => r.method() === "POST" && r.url().endsWith("/api/plans"),
  );
  await page.locator("main form button[type=submit]").click();
  await sent;
  await page.keyboard.press("Control+k");
  const palette = page.getByRole("dialog", { name: "Search and commands" });
  await palette.getByRole("combobox").pressSequentially("my wo");
  await expect(palette.getByRole("option")).toHaveCount(1);
  await page.keyboard.press("Enter");
  await expect.poll(() => asked).toBe(1);
  await expect(name).toHaveValue("Clinic move");
  answer();
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
  expect(asked).toBe(1);
});

/** The new-plan page with a first save held until `answer` is called; what is written is kept in `sent`. */
async function heldSave(page: Page, unreadable = 0) {
  await stubPlansApi(page);
  let answer = () => {};
  const held = new Promise<void>((done) => (answer = done));
  const sent: { method: string; body: { name: string; code?: string } }[] = [];
  await page.route(/\/api\/proxy\/api\/plans(\/[^/]+)?$/, async (route) => {
    const r = route.request();
    if (r.method() === "GET" && r.url().endsWith(PID))
      return unreadable-- > 0
        ? route.fulfill({ status: 503, json: { code: "unavailable" } })
        : route.fulfill({ json: { name: "Clinic move", code: "THEIRS" } });
    if (r.method() === "GET") return route.fallback();
    sent.push({ method: r.method(), body: r.postDataJSON() });
    if (r.method() === "POST") await held;
    return route.fulfill({ json: { pid: PID, name: "Clinic move" } });
  });
  await page.goto("/en-001/plans/new");
  await settle(page);
  const name = page.locator("main form input[type=text]").first();
  await name.fill("Clinic move");
  await page.locator("main form button[type=submit]").click();
  await expect.poll(() => sent.length).toBe(1);
  return { sent, name, answer: () => answer() };
}

test("text typed while a save is on its way asks before the page moves on, and saving again makes no second plan (RE-48)", async ({
  page,
}) => {
  const { sent, name, answer } = await heldSave(page);
  let asked = 0;
  page.on("dialog", (d) => {
    asked += 1;
    void d.dismiss();
  });
  await name.fill("Clinic move, phase 2");
  answer();
  await expect.poll(() => asked).toBe(1);
  await expect(name).toHaveValue("Clinic move, phase 2");
  const save = page.locator("main form button[type=submit]");
  await expect(save).toBeEnabled();
  await save.click();
  await expect(page).toHaveURL(new RegExp(`/plans/${PID}$`));
  expect(sent.map((s) => [s.method, s.body.name])).toEqual([
    ["POST", "Clinic move"],
    ["PUT", "Clinic move, phase 2"],
  ]);
  expect(asked).toBe(1);
});

test("saving again after the new plan could not be read keeps what a colleague added to it (RE-48)", async ({
  page,
}) => {
  const { sent, name, answer } = await heldSave(page, 1);
  const asked = page.waitForEvent("dialog");
  await name.fill("Clinic move, phase 2");
  const unread = page.waitForResponse((r) => r.status() === 503);
  answer();
  await (await asked).dismiss();
  await unread;
  const save = page.locator("main form button[type=submit]");
  await expect(save).toBeEnabled();
  await save.click();
  await expect.poll(() => sent.length).toBe(2);
  expect(sent[1]?.body).toMatchObject({
    name: "Clinic move, phase 2",
    code: "THEIRS",
  });
});

test("a save that ends after the person left does not pull them back (RE-48)", async ({
  page,
}) => {
  const { answer } = await heldSave(page);
  page.on("dialog", (d) => void d.accept());
  await page.evaluate(() =>
    document.querySelector<HTMLAnchorElement>('a[href$="/me"]')?.click(),
  );
  await expect(page).toHaveURL(/\/me$/);
  const answered = page.waitForResponse(
    (r) => r.request().method() === "POST" && r.url().endsWith("/api/plans"),
  );
  answer();
  await answered;
  // Being pulled back would show the plan's address within this time.
  await expect(
    page.waitForURL(new RegExp(`/plans/${PID}$`), { timeout: 3000 }),
  ).rejects.toThrow();
  await expect(page).toHaveURL(/\/me$/);
});
