// LT-12: an axe-core audit of **every page route** (enumerated from `src/routes`
// when the suite runs, so a new page cannot go unaudited), over the same stubbed
// plans API the phone audit uses. Zero serious or critical WCAG 2 A/AA violations.
// Pages whose data calls are not stubbed render their own error state, which is
// audited too — an error page must be accessible as well.

import { test, expect } from "./test";
import AxeBuilder from "@axe-core/playwright";
import { ROUTES, settle, stubPlansApi } from "./fixtures";

test.describe("axe audit of every route (LT-12)", () => {
  test.beforeEach(async ({ page }) => {
    await stubPlansApi(page);
  });

  test("the route list is not empty and includes the pages added recently", () => {
    expect(ROUTES.length).toBeGreaterThan(40);
    for (const r of [
      "/me",
      "/okrs",
      "/kpis",
      "/milestones",
      "/resources",
      "/cost-risk",
      "/display",
    ]) {
      expect(ROUTES, r).toContain(r);
    }
  });

  // Every route under the light and the dark system preference: the layout follows the OS preference
  // (ThemePicker `detectFromSystem`), so the dark theme is what a dark-mode visitor sees first.
  for (const route of ROUTES)
    for (const colorScheme of ["light", "dark"] as const) {
      test(`${route} has no serious or critical violations${colorScheme === "dark" ? " (dark theme)" : ""}`, async ({
        page,
      }) => {
        await page.emulateMedia({ colorScheme });
        await page.goto(`/en-001${route === "/" ? "" : route}`, {
          waitUntil: "networkidle",
        });
        await expect(page.locator("h1").first()).toBeVisible();
        await settle(page);
        if (colorScheme === "light") {
          // LT-12, one primary action per screen, rendered (the static half is tests/unit/primary-action.test.ts).
          // It was its own sweep of every route (tests/e2e/primary-action.spec.ts) until RE-17 folded it in: the
          // same page, the same stub, one load fewer per route.
          const primaries = await page
            .locator(
              "button.primary:visible, a.primary:visible, a.button.primary:visible",
            )
            .evaluateAll((els) => els.map((e) => (e.textContent ?? "").trim()));
          expect(
            primaries.length,
            `primary buttons on screen: ${primaries.join(", ")}`,
          ).toBeLessThanOrEqual(1);
        }
        const results = await new AxeBuilder({ page })
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
          .analyze();
        const bad = results.violations.filter(
          (v) => v.impact === "serious" || v.impact === "critical",
        );
        expect(
          bad.map(
            (v) =>
              `${v.id}: ${v.help} — ${v.nodes
                .slice(0, 3)
                .map(
                  (n) =>
                    `${n.target.join(" ")} [${n.any[0]?.message ?? n.all[0]?.message ?? ""}]`,
                )
                .join("; ")}`,
          ),
        ).toEqual([]);
      });
    }

  // AU-143: the rows a person adds are not on the page when it opens, so the sweep above does not see them.
  test("the plan form with an identifier row has no serious or critical violations", async ({
    page,
  }) => {
    await page.goto("/en-001/plans/new");
    await page.getByRole("button", { name: "Add identifier" }).click();
    await expect(
      page.getByRole("combobox", { name: "Identifier 1: scheme" }),
    ).toBeVisible();
    await expect(
      page.getByRole("textbox", { name: "Identifier 1: value" }),
    ).toBeVisible();
    await settle(page);
    const results = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    expect(
      results.violations
        .filter((v) => v.impact === "serious" || v.impact === "critical")
        .map((v) => v.id),
    ).toEqual([]);
  });
});
