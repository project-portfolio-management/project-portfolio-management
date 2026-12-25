// Plural rules (WW-1.24 in part; UI spec "Numbers, dates and plurals"): a string that fills a count is a plural group
// chosen with `Intl.PluralRules` in the page's locale (`tn`), never with `n === 1`. Ported from the workforce planning
// management UI's test of the same name (WPM-T374), adapted to this flat catalogue (`<base>_one`, `<base>_other`).

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";

import {
  LOCALES,
  PLURAL_CATEGORIES,
  PLURAL_KEYS,
  STRINGS_BY_LOCALE,
  pluralCategories,
  pluralCategory,
  pluralKey,
  translatePlural,
} from "../../src/lib/i18n.svelte";

const KEY = "p.common.business_day" as const;

describe("plural selection", () => {
  it("English has two forms: one and other", () => {
    expect(pluralCategory(1, "en-001")).toBe("one");
    expect(pluralCategory(-1, "en-001")).toBe("one");
    expect(pluralCategory(0, "en-001")).toBe("other");
    expect(pluralCategory(2, "en-001")).toBe("other");
    expect(pluralCategory(1.5, "en-001")).toBe("other");
    expect(translatePlural(KEY, 1, "en-001", { n: 1 })).toBe("1 business day");
    expect(translatePlural(KEY, 5, "en-001", { n: 5 })).toBe("5 business days");
  });

  it("Arabic and Welsh have six categories, each with its own rules", () => {
    expect(pluralCategories("ar-001")).toEqual([...PLURAL_CATEGORIES]);
    expect(
      [0, 1, 2, 3, 11, 100].map((n) => pluralCategory(n, "ar-001")),
    ).toEqual(["zero", "one", "two", "few", "many", "other"]);
    expect(pluralCategories("cy-001")).toEqual([...PLURAL_CATEGORIES]);
    expect([0, 1, 2, 3, 6, 4].map((n) => pluralCategory(n, "cy-001"))).toEqual([
      "zero",
      "one",
      "two",
      "few",
      "many",
      "other",
    ]);
  });

  it("French counts 0 and 1 as one; Chinese has one form for every count", () => {
    expect(pluralCategory(0, "fr-001")).toBe("one");
    expect(pluralCategory(1, "fr-001")).toBe("one");
    expect(pluralCategories("zh-001")).toEqual(["other"]);
    expect(pluralCategories("zh-cn")).toEqual(["other"]);
  });

  it("a Welsh category the catalogue lacks uses the Welsh other form, not English", () => {
    // Welsh 3 is "few"; "diwrnod" does not change after 3, so the catalogue holds no form of its own for it.
    expect(pluralKey(KEY, 3, "cy-001")).toBe(`${KEY}_other`);
    expect(translatePlural(KEY, 3, "cy-001", { n: 3 })).toBe(
      "3 diwrnod gwaith",
    );
    expect(pluralKey(KEY, 2, "cy-001")).toBe(`${KEY}_two`);
    expect(pluralKey(KEY, 1, "cy-001")).toBe(`${KEY}_one`);
  });

  it("every locale has text for the group, so its own rules choose the form (WW-1.1)", () => {
    // Arabic 1 is "one"; 0 is "zero", which the catalogue lacks, so Arabic's other form.
    expect(pluralKey(KEY, 1, "ar-001")).toBe(`${KEY}_one`);
    expect(pluralKey(KEY, 0, "ar-001")).toBe(`${KEY}_other`);
    // Chinese has only "other", so 1 is "other" in Chinese (until WW-1.1 it fell back to English's "one").
    expect(pluralKey(KEY, 1, "zh-cn")).toBe(`${KEY}_other`);
    expect(translatePlural(KEY, 1, "de-de", { n: 1 })).toBe("1 Arbeitstag");
    expect(translatePlural(KEY, 2, "de-de", { n: 2 })).toBe("2 Arbeitstage");
  });

  it("no English string fills a count with (s)", () => {
    const english = Object.entries(STRINGS_BY_LOCALE["en-001"]).filter(
      ([, text]) => /\w\(s\)/.test(text),
    );
    expect(english).toEqual([]);
  });
});

describe("every plural group has the forms it needs", () => {
  it("finds the plural groups", () => {
    expect(PLURAL_KEYS.length).toBeGreaterThanOrEqual(54);
    expect(PLURAL_KEYS).toContain(KEY);
  });

  it("English holds exactly one and other for each group", () => {
    const en = STRINGS_BY_LOCALE["en-001"];
    const problems: string[] = [];
    for (const base of PLURAL_KEYS) {
      const have = PLURAL_CATEGORIES.filter(
        (c) => en[`${base}_${c}`] !== undefined,
      );
      if (have.join() !== "one,other")
        problems.push(`${base}: has ${have.join(",")}`);
    }
    expect(problems, problems.join("\n")).toEqual([]);
  });

  it("each locale holds only categories its language uses, and other wherever it holds any", () => {
    const problems: string[] = [];
    for (const locale of LOCALES) {
      const table = STRINGS_BY_LOCALE[locale];
      const need = pluralCategories(locale) as string[];
      for (const base of PLURAL_KEYS) {
        const have = PLURAL_CATEGORIES.filter(
          (c) => table[`${base}_${c}`] !== undefined,
        );
        if (have.length === 0) continue;
        if (!have.includes("other"))
          problems.push(`${locale} ${base}: no other`);
        // English "one" is kept where a language has none (Chinese), as nothing reads it there.
        for (const c of have)
          if (!need.includes(c) && c !== "one")
            problems.push(
              `${locale} ${base}: ${c} is not a ${locale} category`,
            );
        for (const c of have)
          if (!table[`${base}_${c}`]?.trim())
            problems.push(`${locale} ${base}_${c} is empty`);
      }
    }
    expect(problems, problems.join("\n")).toEqual([]);
  });

  // AU-49. Whole numbers ending 2 to 4 (not 12 to 14) are "few" in Russian and take a form of their own; numbers
  // ending in 1, such as 21, are "one", so that form has to show the number. "many" reads "other".
  it("Russian holds one, few and other for every group, each showing what other shows", () => {
    const ru = STRINGS_BY_LOCALE["ru-001"] as Record<string, string>;
    const held = (text: string) => new Set(text.match(/\{\w+\}/g) ?? []);
    const problems: string[] = [];
    for (const base of PLURAL_KEYS) {
      const other = held(ru[`${base}_other`] ?? "");
      for (const form of ["one", "few"]) {
        const text = ru[`${base}_${form}`];
        if (text === undefined) problems.push(`${base}_${form} is missing`);
        else if ([...other].some((p) => !held(text).has(p)))
          problems.push(`${base}_${form} drops a placeholder: ${text}`);
        else if ([...held(text)].some((p) => !other.has(p)))
          problems.push(`${base}_${form} adds a placeholder: ${text}`);
      }
    }
    expect(problems, problems.join("\n")).toEqual([]);
    // Each is reached and read, not shown as its key: English has no "few" of its own.
    for (const base of PLURAL_KEYS)
      expect(translatePlural(base, 2, "ru-001", {})).not.toContain(`${base}_`);
    expect(
      [1, 2, 5, 12, 21, 22].map((n) =>
        translatePlural(KEY, n, "ru-001", { n }),
      ),
    ).toEqual([
      "1 рабочий день",
      "2 рабочих дня",
      "5 рабочих дней",
      "12 рабочих дней",
      "21 рабочий день",
      "22 рабочих дня",
    ]);
  });

  // AU-142, AU-208. "One" is also the form for 0 in French, Portuguese, Hindi and Bengali, and in a newer runtime in
  // Vietnamese, so "1 task would finish on a different day" was shown when none would. Which languages do so is the
  // runtime's to say and changes, so every language's text for one shows the number that is given.
  it("a singular shows the number, in every language and on any runtime", () => {
    const held = (text: string) => new Set(text.match(/\{\w+\}/g) ?? []);
    // "Every day" beside "every {n} days": the service takes 1 to 92 days, so 0 is never asked for.
    const neverZero = ["p.status.cadence_is", "p.status.cadence_saved"];
    const problems: string[] = [];
    for (const locale of LOCALES) {
      const table = STRINGS_BY_LOCALE[locale] as Record<string, string>;
      for (const base of PLURAL_KEYS) {
        const one = table[`${base}_one`];
        if (one === undefined || neverZero.includes(base)) continue;
        const lost = [...held(table[`${base}_other`] ?? "")].filter(
          (p) => !held(one).has(p),
        );
        if (lost.length > 0)
          problems.push(`${locale} ${base}_one: no ${lost.join()}: ${one}`);
      }
    }
    expect(problems, problems.join("\n")).toEqual([]);
  });

  it.each([
    ["en-001", ["0 tasks would", "1 task would", "2 tasks would"]],
    ["fr-001", ["0 tâche se", "1 tâche se", "2 tâches se"]],
    ["vi-001", ["0 nhiệm vụ", "1 nhiệm vụ", "2 nhiệm vụ"]],
  ])("the forecast says how many tasks move in %s", (locale, starts) => {
    starts.forEach((start, n) =>
      expect(
        translatePlural("p.plan_change_requests.forecast_moved", n, locale, {
          n,
        }),
      ).toMatch(new RegExp(`^${start} `)),
    );
  });

  // AU-60. "other" is for 100 and more, fractions, and 0, which holds no form of its own.
  it("Arabic holds one, two, few, many and other for every group, each showing what other shows", () => {
    const ar = STRINGS_BY_LOCALE["ar-001"] as Record<string, string>;
    const held = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort().join();
    // "ساعتان" is two hours: the dual says the number, and these stand beside each other in a table ("2 hr 5 min").
    const dualAlone = ["p.timesheet.hours", "p.timesheet.minutes"];
    // Worded so that the number does not touch the noun, or as "of the …": one wording serves every count from 3.
    const free = [
      "p.commitment.confirm",
      "p.crossplan.restricted",
      "p.deescalation.hidden_kpis",
      "p.hammock.confirm_unmake",
      "p.intake.at_least_label",
      "p.lessons.count",
      "p.lessons.refs_count",
      "p.meetings.checked",
      "p.meetings.confirm_tasks",
      "p.meetings.tasks_made",
      "p.readings.rollup_board_cut",
      "p.skillgap.count_unknown",
      "p.taskrollup.done_of",
      "p.value.points_not_money",
    ];
    const problems: string[] = [];
    const alike: Record<string, string[]> = { other: [], many: [], two: [] };
    for (const base of PLURAL_KEYS) {
      const other = ar[`${base}_other`] ?? "";
      for (const form of ["two", "few", "many"]) {
        const text = ar[`${base}_${form}`];
        if (text === undefined) problems.push(`${base}_${form} is missing`);
        else if (
          held(text) !== held(other) &&
          !(form === "two" && dualAlone.includes(base))
        )
          problems.push(`${base}_${form}: ${held(text)}, not ${held(other)}`);
      }
      for (const form of ["other", "many", "two"])
        if (ar[`${base}_${form}`] === ar[`${base}_few`])
          alike[form]!.push(base);
    }
    expect(problems, problems.join("\n")).toEqual([]);
    expect(alike.other!.sort()).toEqual(free);
    expect(alike.many!.sort()).toEqual(free);
    expect(alike.two!.filter((base) => !free.includes(base))).toEqual([]);
    expect(
      [0, 1, 2, 3, 10, 11, 99, 100, 102, 103].map((n) =>
        translatePlural(KEY, n, "ar-001", { n }),
      ),
    ).toEqual([
      "0 يوم عمل",
      "يوم عمل واحد (1)",
      "يوما عمل (2)",
      "3 أيام عمل",
      "10 أيام عمل",
      "11 يوم عمل",
      "99 يوم عمل",
      "100 يوم عمل",
      "102 يوم عمل",
      "103 أيام عمل",
    ]);
    expect(
      [2, 5, 25, 100].map((n) =>
        translatePlural("l.tolerance.day", n, "ar-001", { n }),
      ),
    ).toEqual(["يومان (2)", "5 أيام", "25 يومًا", "100 يوم"]);
  });

  // AU-60. A Welsh noun stays singular after a number, but its first letter changes after some: softly after 2, and after 1
  // if it is feminine; c, p and t roughly after 6, and after 3 if it is masculine. By noun: after 1, 2, 3 and 6.
  const WELSH: Record<string, [string, string, string, string]> = {
    budd: ["budd", "fudd", "budd", "budd"],
    cais: ["cais", "gais", "chais", "chais"],
    canlyniad: ["canlyniad", "ganlyniad", "chanlyniad", "chanlyniad"],
    carreg: ["garreg", "garreg", "carreg", "charreg"],
    cofnod: ["cofnod", "gofnod", "chofnod", "chofnod"],
    cyfnod: ["cyfnod", "gyfnod", "chyfnod", "chyfnod"],
    cyfyngiad: ["cyfyngiad", "gyfyngiad", "chyfyngiad", "chyfyngiad"],
    cynllun: ["cynllun", "gynllun", "chynllun", "chynllun"],
    cynnig: ["cynnig", "gynnig", "chynnig", "chynnig"],
    cyswllt: ["cyswllt", "gyswllt", "chyswllt", "chyswllt"],
    cysylltiad: ["cysylltiad", "gysylltiad", "chysylltiad", "chysylltiad"],
    dibyniaeth: ["ddibyniaeth", "ddibyniaeth", "dibyniaeth", "dibyniaeth"],
    diwrnod: ["diwrnod", "ddiwrnod", "diwrnod", "diwrnod"],
    dolen: ["ddolen", "ddolen", "dolen", "dolen"],
    dyraniad: ["dyraniad", "ddyraniad", "dyraniad", "dyraniad"],
    gwaith: ["waith", "waith", "gwaith", "gwaith"],
    gwers: ["wers", "wers", "gwers", "gwers"],
    mater: ["mater", "fater", "mater", "mater"],
    munud: ["munud", "funud", "munud", "munud"],
    peth: ["peth", "beth", "pheth", "pheth"],
    person: ["person", "berson", "pherson", "pherson"],
    pwynt: ["pwynt", "bwynt", "phwynt", "phwynt"],
    rhaglen: ["rhaglen", "raglen", "rhaglen", "rhaglen"],
    rhes: ["rhes", "res", "rhes", "rhes"],
    rhestr: ["rhestr", "restr", "rhestr", "rhestr"],
    tasg: ["dasg", "dasg", "tasg", "thasg"],
    terfyn: ["terfyn", "derfyn", "therfyn", "therfyn"],
  };

  it("Welsh changes the counted noun after 1, 2, 3 and 6", () => {
    const cy = STRINGS_BY_LOCALE["cy-001"] as Record<string, string>;
    // Not the count: medians beside it, and the thresholds that were checked. Already plural: "gwyliau", holidays.
    const skip = [
      "p.value.ttv",
      "p.readings.forecast_batch",
      "p.thresholds.sweep_done",
      "p.plans.pid.calendar.holiday",
    ];
    // Words that are no counted noun.
    const small = ["gan", "mewn", "diwethaf"];
    const problems: string[] = [];
    let seen = 0;
    const held = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort().join();
    for (const base of PLURAL_KEYS) {
      const other = cy[`${base}_other`]!;
      const own = ["two", "few", "many"].filter((f) => cy[`${base}_${f}`]);
      for (const form of own)
        if (held(cy[`${base}_${form}`]!) !== held(other))
          problems.push(`${base}_${form} has other placeholders than _other`);
      const unexpected = () => {
        if (own.length > 0)
          problems.push(`${base}: holds ${own.join()}, but no noun changes`);
      };
      if (skip.includes(base)) {
        unexpected();
        continue;
      }
      const after = [...other.matchAll(/(\{\w+\}) ([\p{L}'-]+)/gu)].filter(
        (m) => m[2]! in WELSH || /^(?:[cptgbdm]|ll|rh)/.test(m[2]!),
      );
      const hit = after.find((m) => !small.includes(m[2]!));
      if (!hit) {
        unexpected();
        continue;
      }
      const nouns = WELSH[hit[2]!];
      if (!nouns) {
        problems.push(`${base}: "${hit[2]}" is not in the list: ${other}`);
        continue;
      }
      seen += 1;
      for (const [i, n] of [2, 3, 6].entries()) {
        const text = cy[pluralKey(base, n, "cy-001")]!;
        const want = `${hit[1]} ${nouns[i + 1]}`;
        if (
          !new RegExp(`${want.replace(/[{}]/g, "\\$&")}(?![\\p{L}])`, "u").test(
            text,
          )
        )
          problems.push(`${base} for ${n}: ${text}, not "${want}"`);
      }
      const one = cy[`${base}_one`]!;
      if (
        nouns[0] !== hit[2] &&
        new RegExp(`(?:\\}|\\b1) ${hit[2]}(?![\\p{L}])`, "u").test(one)
      )
        problems.push(`${base} for 1: ${one}, not "${nouns[0]}"`);
    }
    expect(problems, problems.join("\n")).toEqual([]);
    expect(seen).toBeGreaterThanOrEqual(90);
    expect(
      [0, 1, 2, 3, 4, 6, 26].map((n) =>
        translatePlural("l.import_view.task", n, "cy-001", { n }),
      ),
    ).toEqual([
      "0 tasg",
      "1 dasg",
      "2 dasg",
      "3 tasg",
      "4 tasg",
      "6 thasg",
      "26 tasg",
    ]);
  });
});

// The scan: code names a plural group's `_one` or `_other` key itself only when it picks the form by hand
// (`n === 1 ? "…_one" : "…_other"`, English's rule). `tn` takes the base key.
const here = join(__dirname, "..", "..");

function walk(dir: string): string[] {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) out.push(...walk(path));
    else if (/\.(svelte|ts)$/.test(path)) out.push(path);
  }
  return out;
}

/** Lines of `text` that name a plural group's form directly. */
export function handPicked(
  text: string,
  groups: ReadonlySet<string>,
): string[] {
  const found: string[] = [];
  for (const line of text.split("\n")) {
    for (const m of line.matchAll(/"([\w.]+)_(zero|one|two|few|many|other)"/g))
      if (m[1] && groups.has(m[1])) found.push(line.trim().slice(0, 120));
  }
  return found;
}

describe("no plural form chosen by hand in src/", () => {
  const groups = new Set<string>(PLURAL_KEYS);

  it("finds it when it is there (the scan works)", () => {
    expect(
      handPicked('n === 1 ? t("p.common.business_day_one", { n }) : x', groups),
    ).toHaveLength(1);
    expect(handPicked('tn("p.common.business_day", n, { n })', groups)).toEqual(
      [],
    );
    // A key that merely ends in _one, with no _other beside it, is not a plural group.
    expect(handPicked('t("p.tolerances.raise_one")', groups)).toEqual([]);
  });

  it("finds none", () => {
    const offenders: string[] = [];
    for (const file of walk(join(here, "src"))) {
      if (/i18n\.svelte\.ts$|i18n-pages(?:\.[a-z]+)?\.ts$/.test(file)) continue;
      for (const f of handPicked(readFileSync(file, "utf8"), groups))
        offenders.push(`${relative(here, file)}: ${f}`);
    }
    expect(offenders, offenders.join("\n")).toEqual([]);
  });
});
