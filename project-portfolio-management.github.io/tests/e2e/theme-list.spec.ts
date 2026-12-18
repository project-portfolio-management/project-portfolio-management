// The home page's theme picker offers every theme the installed package ships, the NHS Wales DHCW pair by name, and
// choosing one applies its stylesheet.
import { readdirSync } from "node:fs";
import { expect, test } from "@playwright/test";

const SHIPPED = readdirSync("node_modules/@lilydesignsystem/themes/dist").filter((f) => f.endsWith(".css")).length;
const DHCW = "united-kingdom-national-health-service-wales-dhcw-design-system";

test("the home page's theme picker lists every shipped theme, with NHS Wales DHCW Light and Dark", async ({ page }) => {
  await page.goto("/");
  await page.locator(".theme-picker-button").click();
  const options = page.locator(".theme-picker-option");
  await expect(options).toHaveCount(SHIPPED);
  for (const name of ["NHS Wales DHCW Light", "NHS Wales DHCW Dark", "United Nations", "United Arab Emirates AEGOV Design System"])
    await expect(page.getByRole("option", { name, exact: true })).toBeVisible();
});

for (const [name, slug, background] of [
  ["NHS Wales DHCW Light", DHCW, "light"],
  ["NHS Wales DHCW Dark", `${DHCW}-dark`, "dark"],
] as const) {
  test(`choosing ${name} on the home page applies it`, async ({ page }) => {
    await page.goto("/");
    await page.locator(".theme-picker-button").click();
    const sheet = page.waitForResponse((r) => r.url().endsWith(`/assets/themes/${slug}.css`));
    await page.getByRole("option", { name, exact: true }).click();
    expect((await sheet).ok()).toBe(true);
    await expect(page.locator("html")).toHaveAttribute("data-theme", slug);
    // The stylesheet is in force, not only asked for: the page is light in one and dark in the other.
    await expect
      .poll(() => page.evaluate(() => getComputedStyle(document.documentElement).colorScheme))
      .toContain(background);
  });
}
