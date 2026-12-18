// Waiting until a page has finished rendering, without `networkidle`'s half second of silence (TA-2).
import type { Page, Request } from "@playwright/test";
import { expect } from "./test";

/** The number of elements in the page's body. */
export const elements = (page: Page): Promise<number> =>
  page.evaluate(() => document.body.querySelectorAll("*").length);

/**
 * Open `path` and wait until it looks whole: its heading is there, it has at least `atLeast` elements, and no request is out
 * and its text is the same two frames later. `atLeast` is the size of the same page in English: text that has not arrived cannot be
 * found untranslated, so a page read too early would pass.
 */
export async function openWhole(
  page: Page,
  path: string,
  atLeast: number,
  timeout = 15_000,
): Promise<void> {
  const out = new Set<Request>();
  const sent = (r: Request) => void out.add(r);
  const ended = (r: Request) => void out.delete(r);
  page.on("request", sent);
  page.on("requestfinished", ended);
  page.on("requestfailed", ended);
  try {
    await page.goto(path, { waitUntil: "domcontentloaded" });
    await expect(page.locator("h1").first()).toBeVisible();
    await expect(async () => {
      expect(out.size, "requests still out").toBe(0);
      const before = await page.locator("body").innerText();
      await page.evaluate(
        () =>
          new Promise<void>((done) =>
            requestAnimationFrame(() => requestAnimationFrame(() => done())),
          ),
      );
      expect(await elements(page), "elements").toBeGreaterThanOrEqual(atLeast);
      // One line swapped for another ("Loading" for what was loaded) leaves the number of elements as it was.
      expect(await page.locator("body").innerText(), "the text").toBe(before);
      expect(out.size, "requests sent meanwhile").toBe(0);
    }).toPass({ timeout, intervals: [10, 20, 50, 100] });
  } finally {
    page.off("request", sent);
    page.off("requestfinished", ended);
    page.off("requestfailed", ended);
  }
}
