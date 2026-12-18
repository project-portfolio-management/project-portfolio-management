// TA-2: `openWhole` waits for a slow API answer and a slow language catalogue, so `every-locale.spec.ts` reads whole pages.
import { test, expect, type Page, type Route } from "./test";
import { stubPlansApi } from "./fixtures";
import { elements, openWhole } from "./rendered";

/**
 * Open `path` with one answer held back: not whole until it is let go, and then of the `size` it has without the delay.
 * It is given no size to reach, so the request that is out is all it can wait for.
 */
async function heldBack(
  page: Page,
  path: string,
  size: number,
  url: string,
  isHeld: (route: Route) => Promise<boolean>,
): Promise<void> {
  let letGo = () => {};
  const gate = new Promise<void>((done) => (letGo = done));
  let caught = () => {};
  const held = new Promise<void>((done) => (caught = done));
  await page.route(url, async (route) => {
    if (await isHeld(route)) {
      caught();
      await gate;
    }
    await route.fallback();
  });
  let whole = false;
  const opened = openWhole(page, path, 0).then(() => (whole = true));
  await held;
  // Long enough for a page that did not wait to be taken for whole.
  for (let frame = 0; frame < 30; frame++)
    await page.evaluate(
      () => new Promise((done) => requestAnimationFrame(done)),
    );
  expect(whole).toBe(false);
  letGo();
  await opened;
  expect(await elements(page)).toBe(size);
}

test.beforeEach(async ({ page }) => {
  await stubPlansApi(page);
});

async function german(page: Page): Promise<number> {
  await openWhole(page, "/de-001/plans", 0);
  await expect(page.getByText("Website replatform").first()).toBeVisible();
  return elements(page);
}

test("a page is not whole while the API has not answered", async ({ page }) => {
  const size = await german(page);
  await heldBack(
    page,
    "/de-001/plans",
    size,
    "**/api/plans**",
    async () => true,
  );
});

test("a page is not whole while its language has not arrived", async ({
  page,
}) => {
  const size = await german(page);
  let seen = 0;
  await heldBack(
    page,
    "/de-001/plans",
    size,
    "**/_app/immutable/**",
    async (route) => {
      const body = await (await route.fetch()).text();
      const catalogue =
        body.includes("Abhängigkeit") && !body.includes("Dibyniaeth");
      if (catalogue) seen++;
      return catalogue;
    },
  );
  expect(seen).toBeGreaterThan(0);
});

test("a page smaller than the one it is compared with is not whole", async ({
  page,
}) => {
  const size = await german(page);
  await expect(
    openWhole(page, "/de-001/plans", size + 1, 2_000),
  ).rejects.toThrow(/elements/);
});
