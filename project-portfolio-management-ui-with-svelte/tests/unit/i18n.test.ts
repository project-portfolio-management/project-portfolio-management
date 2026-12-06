import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, it, expect, vi } from "vitest";

// The i18n store seeds from localStorage behind `$app/environment`'s
// `browser`; stub it to the server value so the module is deterministic.
vi.mock("$app/environment", () => ({ browser: false }));

import {
  LOCALES,
  LOCALE_LABELS,
  STRING_KEYS,
  STRINGS_BY_LOCALE,
  DEFAULT_LOCALE,
  translate,
  isRtl,
  i18n,
  toMessageFormat,
  type Locale,
  loadAllLocales,
} from "../../src/lib/i18n.svelte";
import { PAGE_KEYS } from "../../src/lib/i18n-pages";

describe("i18n catalog", () => {
  it("supports exactly the required locales, sorted by code", () => {
    expect([...LOCALES]).toEqual([
      "ar-001",
      "bn-001",
      "cy-001",
      "de-001",
      "de-de",
      "en-001",
      "es-001",
      "fr-001",
      "hi-001",
      "id-001",
      "ja-001",
      "ko-001",
      "pt-001",
      "ru-001",
      "vi-001",
      "zh-001",
      "zh-cn",
    ]);
    expect(LOCALE_LABELS).toEqual({
      "ar-001": "العربية",
      "bn-001": "বাংলা",
      "cy-001": "Cymraeg",
      "de-001": "Deutsch",
      "de-de": "Deutsch - Deutschland",
      "en-001": "English",
      "es-001": "Español",
      "fr-001": "Français",
      "hi-001": "हिन्दी",
      "id-001": "Bahasa Indonesia",
      "ja-001": "日本語",
      "ko-001": "한국어",
      "pt-001": "Português",
      "ru-001": "Русский",
      "vi-001": "Tiếng Việt",
      "zh-001": "中文",
      "zh-cn": "中文 - 中国",
    });
  });

  it("labels never use parentheses, and -001 locales are language-only", () => {
    for (const [code, label] of Object.entries(LOCALE_LABELS)) {
      expect(label).not.toMatch(/[()]/);
      if (code.endsWith("-001")) expect(label).not.toContain(" - ");
    }
  });

  it("normalizes legacy and regional codes to the supported locale of that language", () => {
    i18n.set("en_US");
    expect(i18n.locale).toBe("en-001");
    i18n.set("en-US");
    expect(i18n.locale).toBe("en-001");
    i18n.set("es-MX");
    expect(i18n.locale).toBe("es-001");
    i18n.set("zh-cn");
    expect(i18n.locale).toBe("zh-cn");
    i18n.set("ZH-CN");
    expect(i18n.locale).toBe("zh-cn");
    i18n.set("de-DE");
    expect(i18n.locale).toBe("de-de");
    i18n.set("ja");
    expect(i18n.locale).toBe("ja-001");
    i18n.set("sw");
    expect(i18n.locale).toBe("en-001");
  });

  it("has a human-readable label for every locale", () => {
    for (const locale of LOCALES) {
      expect(LOCALE_LABELS[locale]).toBeTruthy();
    }
  });

  // The catalogue has two tiers (HD-13). The long-standing keys (the chrome, the first screens,
  // the merge flow, ...) are translated in EVERY locale, and that guarantee is frozen: the list in
  // fixtures/catalogue-baseline-keys.json may only grow. The page and component keys (`p.*`, `c.*`,
  // `i18n-pages.ts`) are complete in English and Welsh; the other locales show English for them
  // until they are translated. Welsh completeness is pinned below and in catalogue-coverage.test.ts.
  it("every locale covers every long-standing key (frozen baseline), with no extra keys", () => {
    const baseline = JSON.parse(
      readFileSync(
        resolve(
          process.cwd(),
          "tests/unit/fixtures/catalogue-baseline-keys.json",
        ),
        "utf8",
      ),
    ) as string[];
    expect(baseline.length).toBeGreaterThan(300);
    // One lookup per key in a set, and one assertion per locale and rule: the same guard as an assertion per key, which
    // scanned the whole key list for each of the catalogue's thousands of keys and ran past the 5-second limit under a
    // full run's load (NC-1 slice 12 part f).
    const known = new Set<string>(STRING_KEYS);
    for (const locale of LOCALES) {
      const table = STRINGS_BY_LOCALE[locale];
      expect(
        baseline.filter((key) => !table[key]),
        `${locale} missing keys`,
      ).toEqual([]);
      // Nothing beyond the English source of truth, except a plural form this language uses and English does not
      // (Russian "few", AU-49): its `_other` must be an English key.
      const forms = new Intl.PluralRules(locale).resolvedOptions()
        .pluralCategories as string[];
      const pluralForm = (key: string) => {
        const m = key.match(/^(.+)_(zero|two|few|many)$/);
        return (
          !!m &&
          forms.includes(m[2]!) &&
          known.has(`${m[1]}_other`) &&
          known.has(`${m[1]}_one`)
        );
      };
      expect(
        Object.keys(table).filter((key) => !known.has(key) && !pluralForm(key)),
        `${locale} has extra keys`,
      ).toEqual([]);
    }
  });

  it("Welsh (cy-001) covers every key English has", () => {
    const cy = STRINGS_BY_LOCALE["cy-001"];
    const missing = STRING_KEYS.filter((k) => !cy[k]);
    expect(
      missing,
      `cy-001 is missing ${missing.length} keys, e.g. ${missing.slice(0, 5)}`,
    ).toEqual([]);
  });

  it("every locale has its own text for every page key (WW-1.1); none falls back to English", () => {
    for (const locale of LOCALES) {
      const table = STRINGS_BY_LOCALE[locale] as Record<string, string>;
      expect(
        [...PAGE_KEYS].filter((k) => table[k] === undefined),
        locale,
      ).toEqual([]);
    }
    expect(translate("p.cost_rates.a_person" as never, "de-de")).not.toBe(
      translate("p.cost_rates.a_person" as never, "en-001"),
    );
  });

  it("default locale is English", () => {
    expect(DEFAULT_LOCALE).toBe("en-001");
  });

  it("spot-checks the PPM keys in non-Latin locales", () => {
    expect(translate("ppm.dashboard.title", "zh-cn")).toBe("组合仪表盘");
    expect(translate("ppm.gov.title", "ar-001")).toBe("الحوكمة");
    expect(translate("ppm.nav.proposals", "hi-001")).toBe("प्रस्ताव");
  });

  // The merge page's keys: present in English, genuinely translated
  // elsewhere (not English copies), and carrying both placeholders in
  // the confirmation prompt so the substitution cannot silently break.
  it("covers the merge keys in every locale", () => {
    const mergeKeys = STRING_KEYS.filter(
      (key) => key === "nav.merge" || key.startsWith("merge."),
    );
    expect(mergeKeys.length).toBeGreaterThanOrEqual(24);
    for (const locale of LOCALES) {
      for (const key of mergeKeys) {
        expect(
          translate(key, locale, { dup: "x", main: "y" }),
          `${locale} missing ${key}`,
        ).toBeTruthy();
      }
      // Both values must arrive (MF2 may wrap them in bidi isolates).
      const confirm = translate("merge.confirm", locale, {
        dup: "DUP-ID",
        main: "MAIN-ID",
      });
      expect(confirm, `${locale} merge.confirm dup`).toContain("DUP-ID");
      expect(confirm, `${locale} merge.confirm main`).toContain("MAIN-ID");
      expect(confirm, `${locale} unfilled placeholder`).not.toMatch(/[{}$]/);
    }
    expect(translate("merge.title", "fr-001")).toBe("Fusionner des plans");
    expect(translate("merge.title", "zh-cn")).toBe("合并计划");
    expect(translate("nav.merge", "ar-001")).toBe("دمج");
  });

  it("spot-checks a non-Latin locale (Chinese)", () => {
    expect(translate("nav.cases", "zh-cn")).toBe("案件");
    expect(translate("form.save", "zh-cn")).toBe("保存");
  });

  it("spot-checks a right-to-left locale (Arabic)", () => {
    expect(translate("nav.cases", "ar-001")).toBe("القضايا");
  });

  it("falls back to English then to the key", () => {
    // A locale not present falls back to English.
    expect(translate("form.save", "xx" as unknown as Locale)).toBe(
      translate("form.save", "en-001"),
    );
  });

  it("isRtl is true for ar-001 only", () => {
    expect(isRtl("ar-001")).toBe(true);
    // Legacy / region subtags are tolerated.
    expect(isRtl("ar")).toBe(true);
    expect(isRtl("ar-EG")).toBe(true);
    for (const locale of LOCALES) {
      if (locale !== "ar-001") expect(isRtl(locale)).toBe(false);
    }
  });

  it("has the splash copy in every locale (six benefits and six features)", () => {
    for (const locale of LOCALES) {
      for (const area of ["benefits", "features", "trust"]) {
        for (let n = 1; n <= 6; n++) {
          for (const part of ["title", "body"]) {
            const key = `splash.${area}.${n}.${part}` as never;
            expect(translate(key, locale), `${locale} ${key}`).not.toBe(key);
          }
        }
      }
    }
  });
});

describe("Sveltia I18n catalog", () => {
  // Every catalog string is plain text; MessageFormat 2 must give it back
  // unchanged, whatever braces, backslashes or leading dots it contains.
  it("returns every string of every locale unchanged (placeholders aside)", () => {
    for (const locale of LOCALES) {
      for (const [key, source] of Object.entries(STRINGS_BY_LOCALE[locale])) {
        if (/\{[A-Za-z_]\w*\}/.test(source)) continue;
        expect(translate(key as never, locale), `${locale} ${key}`).toBe(
          source,
        );
      }
    }
  });

  it("escapes MF2 syntax in plain text and converts placeholders", () => {
    expect(toMessageFormat("a {b} c")).toBe("{{a {$b} c}}");
    expect(toMessageFormat("{ } \\ .x")).toBe("{{\\{ \\} \\\\ .x}}");
  });

  it("falls back to the key when no locale has it", () => {
    expect(translate("no.such.key" as never, "cy-001")).toBe("no.such.key");
  });
});

describe("copied locales", () => {
  it("de-001 and zh-001 start as copies of de-de and zh-cn", () => {
    expect(STRINGS_BY_LOCALE["de-001"]).toEqual(STRINGS_BY_LOCALE["de-de"]);
    expect(STRINGS_BY_LOCALE["zh-001"]).toEqual(STRINGS_BY_LOCALE["zh-cn"]);
    expect(translate("nav.merge", "de-001")).toBe(
      translate("nav.merge", "de-de"),
    );
  });
});

// AU-48: the Welsh for one control was the German. Key coverage cannot see that, so a phrase of three words or more
// may not read the same in two different languages. Spanish and Portuguese share many whole phrases and are exempt.
describe("a phrase belongs to one language", () => {
  it("is not shared between two different languages", async () => {
    await loadAllLocales();
    const all = STRINGS_BY_LOCALE as unknown as Record<
      string,
      Record<string, string>
    >;
    const words = (s: string) =>
      s.replace(/\{[^}]*\}/g, " ").match(/\p{L}{2,}/gu)?.length ?? 0;
    const shared: string[] = [];
    for (const [key, english] of Object.entries(all["en-001"]!)) {
      const seen = new Map<string, Set<string>>();
      for (const [locale, catalogue] of Object.entries(all)) {
        const value = catalogue[key];
        if (!value || value === english || words(value) < 3) continue;
        const language = locale.slice(0, 2).replace(/^(es|pt)$/, "es/pt");
        seen.set(value, (seen.get(value) ?? new Set()).add(language));
      }
      for (const [value, languages] of seen) {
        if (languages.size > 1)
          shared.push(`${key} [${[...languages].join(", ")}] ${value}`);
      }
    }
    expect(shared).toEqual([]);
  });
});
