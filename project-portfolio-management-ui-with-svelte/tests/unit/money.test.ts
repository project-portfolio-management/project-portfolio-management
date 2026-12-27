// WW-1.3: one money formatter and parser. No currency is built in, the minor unit is the currency's own
// (JPY 0, EUR 2, KWD 3, CLF 4) from the same ISO 4217 table as the service, and an amount is read in the
// reader's own number format.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { LOCALES } from "../../src/lib/locales";
import {
  MINOR_UNITS,
  currencyCode,
  amountExample,
  exponentOf,
  minorToInput,
  money,
  parseAmount,
  signedMoney,
  toMinor,
} from "../../src/lib/money";

describe("exponentOf", () => {
  it("is the currency's own minor unit", () => {
    expect(exponentOf("JPY", "en-GB")).toBe(0);
    expect(exponentOf("EUR", "en-GB")).toBe(2);
    expect(exponentOf("KWD", "en-GB")).toBe(3);
    expect(exponentOf("CLF", "en-GB")).toBe(4);
  });
  it("follows ISO 4217, not CLDR, where the two differ, as the service does", () => {
    // CLDR (and so Intl) shows these with no decimals; ISO 4217 gives them 2, and the Iraqi dinar 3.
    for (const code of [
      "AFN",
      "ALL",
      "COP",
      "HUF",
      "IDR",
      "IRR",
      "KPW",
      "LAK",
      "LBP",
      "MGA",
      "MMK",
      "PKR",
      "SOS",
      "SYP",
      "YER",
    ]) {
      expect(exponentOf(code, "en-GB"), code).toBe(2);
    }
    expect(exponentOf("IQD", "en-GB")).toBe(3);
  });
  it("falls back to Intl, then 2, for a code the table does not hold", () => {
    expect(exponentOf("XAU", "en-GB")).toBe(
      new Intl.NumberFormat("en-GB", {
        style: "currency",
        currency: "XAU",
      }).resolvedOptions().maximumFractionDigits,
    );
    expect(exponentOf("not a code", "en-GB")).toBe(2);
  });
});

describe("the ISO 4217 table", () => {
  it("is exactly the service's (src/currency.rs), so both scale by the same exponent", () => {
    const rust = readFileSync(
      join(
        __dirname,
        "../../../project-portfolio-management-service-with-rust/domain/src/currency.rs",
      ),
      "utf8",
    );
    const start = rust.indexOf("pub const MINOR_UNITS");
    const table = rust.slice(start, rust.indexOf("];", start));
    const service = Object.fromEntries(
      [...table.matchAll(/\("([A-Z]{3})", (\d)\)/g)].map((m) => [
        m[1]!,
        Number(m[2]),
      ]),
    );
    expect(Object.keys(service).length).toBeGreaterThan(150);
    expect(MINOR_UNITS).toEqual(service);
  });
});

describe("round trips in the ISO exponent", () => {
  // What is typed, what is stored (minor units, as the service reads them) and what is shown agree.
  it.each([
    ["HUF", "1500.50", 150_050, "1,500.50"],
    ["IDR", "1500.50", 150_050, "1,500.50"],
    ["COP", "1500.50", 150_050, "1,500.50"],
    ["JPY", "1500", 1500, "1,500"],
    ["KWD", "1.234", 1234, "1.234"],
    ["CLF", "1.2345", 12_345, "1.2345"],
  ] as const)("%s", (code, typed, minor, shown) => {
    expect(toMinor(typed, code, "en-GB")).toBe(minor);
    expect(toMinor(minorToInput(minor, code, "en-GB"), code, "en-GB")).toBe(
      minor,
    );
    expect(minorToInput(minor, code, "en-GB")).toBe(typed);
    expect(money(minor, code, "en-GB")).toContain(shown);
    // In a decimal-comma locale too.
    expect(toMinor(minorToInput(minor, code, "de-DE"), code, "de-DE")).toBe(
      minor,
    );
  });
  it("shows the forint with its two places, not rounded to whole forints", () => {
    expect(money(150_049, "HUF", "en-GB")).toContain("1,500.49");
    expect(money(1_500_000, "HUF", "hu-HU")).toMatch(/^15\s000,00\sFt$/u);
  });
});

describe("money", () => {
  it("scales by the currency's exponent", () => {
    expect(money(123_456, "JPY", "en-GB")).toBe("JP¥123,456");
    expect(money(1_234_567, "KWD", "en-GB")).toContain("1,234.567");
    expect(money(123_450, "EUR", "en-GB")).toBe("€1,234.50");
    expect(money(null, "EUR", "en-GB")).toBe("–");
  });
  it("uses the reader's own separators", () => {
    expect(money(123_450, "EUR", "de-DE")).toMatch(/^1\.234,50\s€$/u);
    expect(money(123_450, "EUR", "fr-FR")).toMatch(/^1\s234,50\s€$/u);
  });
  it("shows the sign of a change", () => {
    expect(signedMoney(1000, "JPY", "en-GB")).toBe("+JP¥1,000");
    expect(signedMoney(-5, "EUR", "en-GB")).toBe("-€0.05");
    expect(signedMoney(0, "EUR", "en-GB")).toBe("€0.00");
  });
});

describe("parseAmount and toMinor", () => {
  it("reads a decimal comma where the locale uses one", () => {
    expect(parseAmount("1,5", "de-DE")).toBe(1.5);
    expect(parseAmount("1 234,50", "fr-FR")).toBe(1234.5);
    expect(parseAmount("1.234,50", "de-DE")).toBe(1234.5);
    expect(toMinor("1 234,50", "EUR", "fr-FR")).toBe(123_450);
  });
  it("reads a decimal point where the locale uses one", () => {
    expect(parseAmount("1,234.50", "en-GB")).toBe(1234.5);
    expect(parseAmount("1234.5", "en-GB")).toBe(1234.5);
  });
  it("never turns text into a number", () => {
    expect(parseAmount("", "en-GB")).toBeNull();
    expect(parseAmount("abc", "en-GB")).toBeNull();
    expect(parseAmount("1.2.3", "en-GB")).toBeNull();
    expect(parseAmount("12 EUR", "en-GB")).toBeNull();
  });
  it("reads back a negative amount as every locale writes it (AU-101)", () => {
    for (const locale of [...LOCALES, "fa", "he", "sv-SE"]) {
      const shown = minorToInput(-123_450, "EUR", locale);
      expect([locale, toMinor(shown, "EUR", locale)]).toEqual([
        locale,
        -123_450,
      ]);
    }
    expect(parseAmount("\u200e-1234.50", "ar-001")).toBe(-1234.5);
    expect(parseAmount("\u22121 234,50", "sv-SE")).toBe(-1234.5);
    expect(parseAmount("-5", "sv-SE")).toBe(-5);
    expect(parseAmount("5-", "en-GB")).toBeNull();
    expect(parseAmount("--5", "en-GB")).toBeNull();
  });
  it("reads groups of digits as every locale writes them, and as people in India do (AU-201)", () => {
    for (const locale of LOCALES)
      for (const n of [1234.5, 12_345, 1_234_567.25, 123_456_789]) {
        const shown = new Intl.NumberFormat(locale).format(n);
        expect([locale, shown, parseAmount(shown, locale)]).toEqual([
          locale,
          shown,
          n,
        ]);
      }
    for (const locale of LOCALES)
      expect(parseAmount(amountExample(locale), locale)).toBe(1234.5);
    expect(parseAmount("12,34,567.50", "en-001")).toBe(1_234_567.5);
    expect(parseAmount("12,34,567", "hi-IN")).toBe(1_234_567);
    expect(parseAmount("1\u202f234\u202f567,5", "fr-001")).toBe(1_234_567.5);
    expect(parseAmount("1 234.50", "en-001")).toBe(1234.5);
    expect(parseAmount("1'234.50", "en-001")).toBe(1234.5);
    expect(parseAmount("- 1 234,50", "fr-001")).toBe(-1234.5);
  });
  it("refuses a mark that ends no group, and does not make the amount larger (AU-201)", () => {
    expect(toMinor("12,34", "EUR", "en-001")).toBeNull();
    expect(toMinor("12.34", "EUR", "de-001")).toBeNull();
    expect(toMinor("12,34", "EUR", "fr-001")).toBe(1234);
    for (const typed of [
      "1,5",
      "0,50",
      "0,500",
      "0,050",
      "00,12,345",
      "1,2345",
      "1234,567",
      "1,234,56",
      "12,3456",
      ",123",
      "1,,234",
      "1,234 567",
      "1.234,5",
      "1.234 5",
      "1,23.4",
      "1 2",
    ])
      expect([typed, parseAmount(typed, "en-001")]).toEqual([typed, null]);
  });
  it("scales by the exponent without float error", () => {
    expect(toMinor("1500", "JPY", "en-GB")).toBe(1500);
    expect(toMinor("1.25", "huf", "en-GB")).toBe(125);
    expect(toMinor("1.234", "KWD", "en-GB")).toBe(1234);
    expect(toMinor("1.005", "EUR", "en-GB")).toBeNull();
    expect(toMinor("1.0", "JPY", "en-GB")).toBeNull();
    expect(toMinor("1.005", "KWD", "en-GB")).toBe(1005);
    expect(toMinor("90071992547409.90", "EUR", "en-GB")).toBe(9007199254740990);
    expect(toMinor("-90071992547409.91", "EUR", "en-GB")).toBe(
      Number.MIN_SAFE_INTEGER,
    );
    expect(toMinor("-90071992547409.92", "EUR", "en-GB")).toBeNull();
    expect(parseAmount("12.34", "fr-FR")).toBeNull();
    expect(parseAmount("12,.34", "fr-FR")).toBeNull();
    expect(toMinor("0,5", "EUR", "de-DE")).toBe(50);
    expect(toMinor("1.2345", "CLF", "en-GB")).toBe(12345);
  });
});

describe("minorToInput", () => {
  it("is what the same locale reads back", () => {
    for (const [minor, cur, loc] of [
      [150_050, "EUR", "de-DE"],
      [Number.MAX_SAFE_INTEGER, "EUR", "fr-FR"],
      [Number.MIN_SAFE_INTEGER, "EUR", "en-GB"],
      [1500, "JPY", "en-GB"],
      [1_234_567, "KWD", "fr-FR"],
    ] as const) {
      const text = minorToInput(minor, cur, loc);
      expect(toMinor(text, cur, loc)).toBe(minor);
    }
    expect(minorToInput(150_050, "EUR", "de-DE")).toBe("1500,50");
    expect(minorToInput(1500, "JPY", "en-GB")).toBe("1500");
  });
});

describe("currencyCode", () => {
  it("is three letters, upper-cased, and nothing is assumed", () => {
    expect(currencyCode("jpy")).toBe("JPY");
    expect(currencyCode(" EUR ")).toBe("EUR");
    expect(currencyCode("")).toBeNull();
    expect(currencyCode("EU")).toBeNull();
    expect(currencyCode("E1R")).toBeNull();
  });
});

describe("no built-in currency (spec 02-scope 2.0)", () => {
  const read = (p: string) =>
    readFileSync(join(__dirname, "../../src/routes", p), "utf8");
  it.each([
    ["plans/[pid]/costs/+page.svelte", /let currency = \$state\(""\)/],
    ["plans/[pid]/governance/+page.svelte", /let lineCurrency = \$state\(""\)/],
    ["cost-rates/+page.svelte", /let currency = \$state\(""\)/],
    ["scenarios/+page.svelte", /let currency = \$state\(""\)/],
    ["proposals/+page.svelte", /let currency = \$state\(""\)/],
  ])("%s starts with no currency", (file, empty) => {
    const source = read(file);
    expect(source).toMatch(empty);
    expect(source).not.toMatch(/\$state\("GBP"\)/);
  });
  it("no page divides or multiplies money by a fixed 100", () => {
    for (const file of [
      "ledger/+page.svelte",
      "plans/[pid]/deployment-moves/+page.svelte",
      "plans/[pid]/governance/+page.svelte",
      "plans/[pid]/joint-risk/+page.svelte",
      "scenarios/+page.svelte",
      "proposals/+page.svelte",
      "change-requests/+page.svelte",
    ]) {
      expect(read(file), file).not.toMatch(
        /(minor|Cost|cap|requested|Number\([^)]*\)) ?[*/] ?100\b/,
      );
    }
  });
});
