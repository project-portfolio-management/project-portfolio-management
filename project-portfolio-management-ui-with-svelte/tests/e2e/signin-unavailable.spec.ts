// AU-177: the authentication service cannot be reached (the test run has none), and the person has a magic-link session.
// They are told that sign-in is unavailable, never that they are signed out.
import { test, expect } from "./test";
import { settle } from "./fixtures";

const SESSION = {
  name: "__Host-mxi_session",
  value: "a-session-nobody-can-check",
  domain: "localhost",
  path: "/",
  secure: true,
  httpOnly: true,
  sameSite: "Lax" as const,
};
const NOTICE =
  "Sign-in is unavailable just now, so your sign-in could not be checked. Please try again in a moment.";

test.describe("sign-in is unavailable", () => {
  test("a page opens, says so, and offers to sign out; its own requests say so too", async ({
    page,
    context,
  }) => {
    await context.addCookies([SESSION]);
    const opened = await page.goto("/en-001/plans");
    expect(opened?.status()).toBe(200);
    await expect(page.getByTestId("sign-in-unavailable")).toHaveText(NOTICE);
    await expect(page.getByRole("button", { name: "Sign out" })).toBeVisible();
    await expect(
      page.getByRole("main").getByText(NOTICE, { exact: false }),
    ).toBeVisible();

    const api = await page.request.get("/api/proxy/api/plans");
    expect(api.status()).toBe(503);
    expect(await api.json()).toMatchObject({ code: "sign_in_unavailable" });
  });

  test("the notice goes at the next page when it no longer holds", async ({
    page,
    context,
  }) => {
    await context.addCookies([SESSION]);
    await page.goto("/en-001/signin");
    await expect(page.getByTestId("sign-in-unavailable")).toBeVisible();
    await context.clearCookies({ name: SESSION.name });
    await page.getByRole("link", { name: "Display", exact: true }).click();
    await expect(page).toHaveURL(/\/en-001\/display$/);
    await expect(page.getByTestId("sign-in-unavailable")).toHaveCount(0);
  });

  test("asking for a link says that the service cannot be reached", async ({
    page,
  }) => {
    await page.goto("/en-001/signin");
    await expect(page.getByTestId("sign-in-unavailable")).toHaveCount(0);
    await page.getByLabel("Email").fill("a@example.test");
    await page.getByRole("button", { name: /magic link/i }).click();
    await expect(page.getByRole("alert")).toHaveText(
      "The sign-in service cannot be reached. Please try again later.",
    );
  });

  test("reads in Welsh and passes axe", async ({ page, context }) => {
    await context.addCookies([SESSION]);
    await page.goto("/cy-001/signin");
    await expect(page.getByTestId("sign-in-unavailable")).toContainText(
      "Nid yw mewngofnodi ar gael",
    );
    await settle(page);
    const { default: AxeBuilder } = await import("@axe-core/playwright");
    const r = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    expect(r.violations.map((v) => v.id)).toEqual([]);
  });
});
