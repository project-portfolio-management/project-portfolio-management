// AU-144: a visitor downloads English and the one language they read. Every other language's page text, Welsh included,
// is loaded for its own locale; page text is registered nowhere it is not read from; and it is loaded before a page's
// own load runs, so a title made there is in the reader's language.
import { readFileSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { LOCALES } from "../../src/lib/locales";

const registered: Record<string, string[]> = {};
vi.mock("@sveltia/i18n", async (original) => {
  const real = await original<typeof import("@sveltia/i18n")>();
  return {
    ...real,
    addMessages: (locale: string, messages: Record<string, string>) => {
      registered[locale] = Object.keys(messages);
      real.addMessages(locale, messages);
    },
  };
});

/** The catalogue as a browser first has it: `setup-locales.ts` loads every language for the other tests. */
async function fresh() {
  vi.resetModules();
  const i18n = await import("../../src/lib/i18n.svelte");
  const { PAGES_EN, PAGE_KEYS } = await import("../../src/lib/i18n-pages");
  const { reroute } = await import("../../src/hooks");
  return { ...i18n, PAGES_EN, PAGE_KEYS, reroute };
}

const url = (path: string) => new URL(`http://localhost${path}`);

describe("the page catalogues", () => {
  beforeEach(() => {
    for (const k of Object.keys(registered)) delete registered[k];
  });

  it("start with English only, and each language is loaded for its own locale", async () => {
    const { STRINGS_BY_LOCALE, PAGE_KEYS, loadLocale } = await fresh();
    const pageKeys = (l: (typeof LOCALES)[number]) =>
      Object.keys(STRINGS_BY_LOCALE[l]).filter((k) => PAGE_KEYS.has(k)).length;
    for (const l of LOCALES)
      expect(pageKeys(l), l).toBe(l === "en-001" ? PAGE_KEYS.size : 0);
    await loadLocale("cy-001");
    expect(pageKeys("cy-001")).toBe(PAGE_KEYS.size);
    expect(pageKeys("fr-001")).toBe(0);
  });

  it("are no part of the file every page needs, except English", () => {
    const source = readFileSync("src/lib/i18n.svelte.ts", "utf8");
    const imported = [
      ...source.matchAll(/^import [^;]*? from "(\.\/i18n-pages[^"]*)"/gm),
    ].map((m) => m[1]);
    expect(imported).toEqual(["./i18n-pages"]);
  });

  it("are not registered with the message formatter, which never reads them", async () => {
    const { PAGE_KEYS, STRING_KEYS } = await fresh();
    expect(Object.keys(registered).sort()).toEqual([...LOCALES].sort());
    for (const l of LOCALES) {
      expect(
        registered[l]!.filter((k) => PAGE_KEYS.has(k)),
        l,
      ).toEqual([]);
    }
    expect(registered["en-001"]).toHaveLength(
      STRING_KEYS.length - PAGE_KEYS.size,
    );
  });

  for (const l of ["cy-001", "de-de", "ar-001"] as const)
    it(`are loaded before a page's own load, so its title is right: ${l}`, async () => {
      const { reroute, pageTitle, PAGES_EN, STRINGS_BY_LOCALE } = await fresh();
      const at = url(`/${l}/plans`);
      expect(await reroute({ url: at, fetch })).toBe("/plans");
      const title = pageTitle(at, "p.signin.sign_in");
      expect(title).toBe(STRINGS_BY_LOCALE[l]["p.signin.sign_in"]);
      expect(title).not.toBe(PAGES_EN["p.signin.sign_in"]);
    });
});
