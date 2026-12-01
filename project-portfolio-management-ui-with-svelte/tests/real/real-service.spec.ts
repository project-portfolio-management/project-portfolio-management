// RE-26: sign in, read the plans list, sign out, with the browser, the UI and the real service in one run.
//
// What this shows that a stubbed spec cannot: the UI's client and the service agree on the wire. The plan below is
// created through the UI's own proxy (so the service really stores it, with the signed-in person's token) and then
// read back through the plans page; if the service stopped sending a field the page reads, the page or this
// test fails.
//
// What it cannot show: any screen but these three steps, the mock Entra sign-in (the demonstration sign-in is the one
// the stack offers), load, or a real identity provider.
import { test, expect } from "@playwright/test";

const NAME = `Real-service check ${Date.now()}`;

test("sign in, read a plan created through the API, sign out", async ({
  page,
}) => {
  await page.goto("/en-001/signin");
  await page
    .getByRole("button", { name: "Sign in to the demonstration" })
    .click();
  await expect(page).toHaveURL(/\/en-001\/demo$/);
  await expect(page.getByRole("button", { name: "Sign out" })).toBeVisible();

  const created = await page.request.post("/api/proxy/api/plans", {
    // The proxy refuses a write whose Origin is not the app's, as a browser's would be.
    headers: { "accepts-version": "1.0", origin: new URL(page.url()).origin },
    data: { kind: "Project", name: NAME },
  });
  expect(created.status(), await created.text()).toBe(200);

  await page.goto("/en-001/plans");
  await expect(page.getByText(NAME).first()).toBeVisible();
  // The seeded portfolio is there too: the list is the service's, not a stub's.
  await expect(page.getByText("Signalling Renewal").first()).toBeVisible();

  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(
    page.getByRole("banner").getByRole("link", { name: "Sign in" }),
  ).toBeVisible();
});
