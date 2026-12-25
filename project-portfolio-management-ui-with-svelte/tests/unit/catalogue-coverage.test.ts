// HD-13: every page renders fully in Welsh. Two guards:
//  1. the Welsh page catalogue is complete, differs from the English except where a string is
//     genuinely the same in both (the allow-list below), and keeps every {placeholder};
//  2. no page or component template carries visible English outside the catalogue: any text node
//     or accessible-name attribute with words in it must come from `t()`, or be on the
//     allow-list of brand names and code.

import { describe, expect, it } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { parse } from "svelte/compiler";
import { PAGES_EN } from "../../src/lib/i18n-pages";
import { PAGES_CY } from "../../src/lib/i18n-pages.cy";
import { PAGES_AR } from "../../src/lib/i18n-pages.ar";
import { PAGES_BN } from "../../src/lib/i18n-pages.bn";
import { PAGES_DE } from "../../src/lib/i18n-pages.de";
import { PAGES_ES } from "../../src/lib/i18n-pages.es";
import { PAGES_FR } from "../../src/lib/i18n-pages.fr";
import { PAGES_HI } from "../../src/lib/i18n-pages.hi";
import { PAGES_ID } from "../../src/lib/i18n-pages.id";
import { PAGES_JA } from "../../src/lib/i18n-pages.ja";
import { PAGES_KO } from "../../src/lib/i18n-pages.ko";
import { PAGES_PT } from "../../src/lib/i18n-pages.pt";
import { PAGES_RU } from "../../src/lib/i18n-pages.ru";
import { PAGES_VI } from "../../src/lib/i18n-pages.vi";
import { PAGES_ZH } from "../../src/lib/i18n-pages.zh";

/** English strings that are correct, unchanged, in Welsh (names, units, codes, symbols). */
const SAME_IN_WELSH = new Set([
  "CSV",
  "GBP",
  "EUR",
  "PERT",
  "Gantt",
  "RACI — PPM",
  "PROJ-2026",
  "uuid",
  "person:…",
  "person:<uuid>",
  "worker:<uuid>",
  "CPI {value}",
  "Delta (b − a)",
  "Asana (allforio CSV)",
  // Same word in Welsh, or a name/abbreviation:
  "Excel",
  "TSV",
  "Agenda",
  "Cost",
  "cost",
  "CPI",
  "Person",
  "Band",
  "Cap",
  "label",
  "pts",
  "PPM",
  "ROI",
  "SPI",
  "SPI {ratioOrReason} ·",
  "· ROI {toFixed}%",
  "Cost — {title}: {costSkippedText}",
  "band",
  "person",
  "{word}: SPI {ratioText}, {gap}.",
  " · {points}pt",
  "{headcount} person",
  "Main X",
  "Gantt — Main X",
  "Plans — Main X",
  "Main X · Plans",
  "{name} — Main X",
  "{t} — Main X",
  "{v} — Main X",
  "Edit plan — Main X",
  "New plan — Main X",
  "Tour · Main X Plans",
]);
const SAME_PREFIX = /^(?:[A-Za-z ]+ — PPM|\{\w+\} — PPM|ROI|SPI|Main X)/;

/** Visible text in a template that is deliberately not translated (brand, code, symbols). */
const TEMPLATE_ALLOW = new Set([
  "PPM",
  "Kanban",
  "OpenDyslexic",
  "Jira",
  "Asana",
  "Microsoft Project",
  "Keycloak",
  "PERT",
  "RACI",
  "KPI",
  "OKR",
  "ROI",
  "FTE",
  "CSV",
  "GBP",
  "P50",
  "P80",
  "P90",
  "EV",
  "PV",
  "AC",
  "CPI",
  "SPI",
]);

const PH = /\{(\w+)\}/g;
const placeholders = (s: string): string[] =>
  [...s.matchAll(PH)].map((m) => m[1]!).sort();

function walk(dir: string, out: string[] = []): string[] {
  for (const f of readdirSync(dir)) {
    const p = join(dir, f);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (p.endsWith(".svelte")) out.push(p);
  }
  return out;
}

/** The `.ts` source files under `dir`, the catalogues themselves left out. */
function walkTs(dir: string, out: string[] = []): string[] {
  for (const f of readdirSync(dir)) {
    const p = join(dir, f);
    if (statSync(p).isDirectory()) walkTs(p, out);
    else if (p.endsWith(".ts") && !/i18n/.test(f)) out.push(p);
  }
  return out;
}

/** A plural form English has not, of a group English has: `plurals.test.ts` holds these (AU-49, AU-60). */
const ownForm = (key: string, forms: string[]) =>
  forms.some(
    (f) =>
      key.endsWith(`_${f}`) &&
      `${key.slice(0, -f.length)}other` in PAGES_EN &&
      `${key.slice(0, -f.length)}one` in PAGES_EN &&
      !(key in PAGES_EN),
  );

describe("the Welsh page catalogue", () => {
  const keys = Object.keys(PAGES_EN) as (keyof typeof PAGES_EN)[];

  it("has every key, and no others but its own plural forms (AU-60)", () => {
    expect(
      Object.keys(PAGES_CY)
        .filter((k) => !ownForm(k, ["two", "few", "many"]))
        .sort(),
    ).toEqual([...keys].sort());
  });

  it("keeps the placeholders of the English text", () => {
    const bad = keys.filter(
      (k) =>
        placeholders(PAGES_EN[k]).join() !== placeholders(PAGES_CY[k]).join(),
    );
    expect(bad).toEqual([]);
  });

  it("is translated: Welsh differs from English unless the string is on the allow-list", () => {
    const same = keys.filter(
      (k) =>
        PAGES_CY[k] === PAGES_EN[k] &&
        /[A-Za-z]{3,}/.test(PAGES_EN[k]) &&
        !SAME_IN_WELSH.has(PAGES_EN[k]) &&
        !SAME_PREFIX.test(PAGES_EN[k]),
    );
    expect(same).toEqual([]);
  });
});

// WW-1.1: the same three guards for every other locale's page catalogue (machine drafts, unreviewed; see
// governance/translation-reviews/). A string left identical to the English must be a name or code (the Welsh
// allow-list and `CODE` below). Arabic, Hindi, Chinese and Japanese may leave nothing else. German, Spanish, French and Portuguese share many words
// with English (Status, Budget, Plan, Description, Total), and Korean and Russian keep a few format templates made of
// placeholders alone (`{date}: {outcome}`); those are counted, and the count in
// `SAME_LIMIT` may only fall, so a new English string copied across unchanged fails.
const OTHERS = {
  ar: PAGES_AR,
  bn: PAGES_BN,
  de: PAGES_DE,
  es: PAGES_ES,
  fr: PAGES_FR,
  hi: PAGES_HI,
  id: PAGES_ID,
  ja: PAGES_JA,
  ko: PAGES_KO,
  pt: PAGES_PT,
  ru: PAGES_RU,
  vi: PAGES_VI,
  zh: PAGES_ZH,
} as const;
/** Code and identifiers shown as written in every language. */
const CODE = new Set(["organization:…", "HTTP {status}", "bearer sub"]);
/** Upper bound on strings identical to English and not on the name list, per language. It may only fall. */
const SAME_LIMIT: Record<keyof typeof OTHERS, number> = {
  ar: 0,
  bn: 2,
  de: 114,
  es: 52,
  fr: 137,
  hi: 0,
  id: 70,
  ja: 0,
  ko: 3,
  pt: 29,
  ru: 4,
  vi: 7,
  zh: 0,
};

for (const [lang, pages] of Object.entries(OTHERS) as [
  keyof typeof OTHERS,
  Record<string, string>,
][]) {
  describe(`the ${lang} page catalogue`, () => {
    const keys = Object.keys(PAGES_EN) as (keyof typeof PAGES_EN)[];
    // Russian and Arabic also hold forms English has no key for (AU-49, AU-60).
    const forms =
      lang === "ru" ? ["few"] : lang === "ar" ? ["two", "few", "many"] : [];
    it("has every key, and no others", () => {
      expect(
        Object.keys(pages)
          .filter((k) => !ownForm(k, forms))
          .sort(),
      ).toEqual([...keys].sort());
    });
    it("keeps the placeholders of the English text", () => {
      // A "one" form shows the count where English spells it ("Create 1 task") in a language whose "one" is more than 1:
      // 21 too in Russian (AU-49), 0 too in the others (AU-142; `plurals.test.ts` requires it there).
      const wideOne = ["ru", "bn", "fr", "hi", "pt"].includes(lang);
      const other = (k: string) =>
        (PAGES_EN as Record<string, string>)[k.replace(/_one$/, "_other")]!;
      const bad = keys.filter((k) => {
        const held = placeholders(pages[k]!).join();
        return (
          placeholders(PAGES_EN[k]).join() !== held &&
          !(
            wideOne &&
            k.endsWith("_one") &&
            placeholders(other(k)).join() === held
          )
        );
      });
      expect(bad).toEqual([]);
    });
    it("is translated: few strings are left identical to the English", () => {
      const same = keys.filter(
        (k) =>
          pages[k] === PAGES_EN[k] &&
          /[A-Za-z]{3,}/.test(PAGES_EN[k]) &&
          !SAME_IN_WELSH.has(PAGES_EN[k]) &&
          !CODE.has(PAGES_EN[k]) &&
          !SAME_PREFIX.test(PAGES_EN[k]),
      );
      expect(same.length).toBeLessThanOrEqual(SAME_LIMIT[lang]);
    });
  });
}

describe("no visible English outside the catalogue", () => {
  const found: string[] = [];
  const word = /[A-Za-z]{3,}/;
  // eslint-disable-next-line @typescript-eslint/no-explicit-any -- the Svelte AST is untyped here
  const visit = (n: any, file: string, inCode: boolean): void => {
    if (!n || typeof n !== "object") return;
    const code =
      inCode ||
      (n.type === "RegularElement" &&
        ["code", "kbd", "pre", "script", "style", "title"].includes(n.name));
    if (n.type === "Text" && !code) {
      const s = String(n.data).trim();
      if (
        word.test(s) &&
        !TEMPLATE_ALLOW.has(s) &&
        !/^[\p{P}\p{S}\s\d]*$/u.test(s)
      )
        found.push(`${file}: ${JSON.stringify(s.slice(0, 60))}`);
    }
    for (const a of n.attributes ?? []) {
      if (
        a.type !== "Attribute" ||
        !/^(aria-label|title|placeholder|alt)$/.test(a.name) ||
        !Array.isArray(a.value)
      )
        continue;
      for (const p of a.value) {
        if (
          p.type === "Text" &&
          word.test(p.data) &&
          !TEMPLATE_ALLOW.has(p.data.trim())
        ) {
          found.push(
            `${file}: ${a.name}=${JSON.stringify(String(p.data).slice(0, 60))}`,
          );
        }
      }
    }
    for (const k of Object.keys(n)) {
      if (k === "parent" || k === "attributes") continue;
      const v = n[k];
      if (Array.isArray(v)) v.forEach((c) => visit(c, file, code));
      else if (v && typeof v === "object" && v.type) visit(v, file, code);
    }
  };
  for (const file of walk(join(process.cwd(), "src"))) {
    const ast = parse(readFileSync(file, "utf8"), { modern: true });
    visit(ast.fragment, file.replace(process.cwd() + "/", ""), false);
  }
  it("finds no literal words in templates", () => {
    expect(found).toEqual([]);
  });
});

// CQ-23: a browser dialog's text is not a template node, so the walk above cannot see it. Its first
// argument must come from the catalogue (`t(...)`), never a literal.
describe("no literal English in browser dialogs", () => {
  it("passes every confirm, alert and prompt a catalogue string", () => {
    const literal = /\b(?:window\.)?(confirm|alert|prompt)\(\s*[`"']/;
    const found = walk(join(process.cwd(), "src"))
      .concat(walkTs(join(process.cwd(), "src")))
      .flatMap((file) =>
        readFileSync(file, "utf8")
          .split("\n")
          .map((line, i) => [line, i] as const)
          .filter(([line]) => literal.test(line))
          .map(
            ([line, i]) =>
              `${file.replace(process.cwd() + "/", "")}:${i + 1}: ${line.trim().slice(0, 80)}`,
          ),
      );
    expect(found).toEqual([]);
  });
});

// AU-194: "(untitled)" and "(unassigned)" stood in for a missing name in five places, in English on every page. A pattern: it
// sees a word in brackets and the four words below, not every English phrase.
describe("no literal English for a missing name", () => {
  it("takes the words for what is absent from the catalogue", () => {
    const literal =
      /(\?\?|\|\||[?:])\s*["'`](\([A-Za-z]|(Untitled|Unassigned|Unnamed|Unknown)\b)/;
    const root = join(process.cwd(), "src");
    const found = walk(root)
      .concat(walkTs(root))
      .flatMap((file) => {
        const text = readFileSync(file, "utf8");
        return literal.test(text)
          ? [file.replace(process.cwd() + "/", "")]
          : [];
      });
    expect(found).toEqual([]);
  });
});

// CQ-23: a page key nothing refers to is dead text that translators still have to read.
describe("no unused page keys", () => {
  /** Groups whose keys are built or handed over as a set, so a search for the key cannot see them. */
  const SET_PREFIXES = [
    "p.director_pack.",
    "c.LilyGanttTable.",
    "c.LilyKanbanTable.",
    "c.CalendarMonth.",
  ];
  /** Unused when the census was added. It can only shrink: delete the key, or use it, and remove it here. */
  const KNOWN_UNUSED = new Set<string>([]);

  const sources = (dir: string, out: string[] = []): string[] => {
    for (const f of readdirSync(dir)) {
      const p = join(dir, f);
      if (statSync(p).isDirectory()) sources(p, out);
      else if (/\.(svelte|ts)$/.test(p) && !/i18n/.test(f))
        out.push(readFileSync(p, "utf8"));
    }
    return out;
  };
  const text = sources(join(process.cwd(), "src")).join("\n");
  // The text before a `${` in a quoted or template string: a key built at run time.
  const dynamic = [...text.matchAll(/[`"']([A-Za-z0-9_.]+)\$\{/g)]
    .map((m) => m[1]!)
    .filter((p) => p.length > 2);
  // A plural group's forms (`<base>_one`, `<base>_other`) are named by their base in a `tn("<base>", …)` call.
  const pluralBase = (k: string) =>
    /^(.+)_(?:zero|one|two|few|many|other)$/.exec(k)?.[1];
  const unused = Object.keys(PAGES_EN).filter(
    (k) =>
      !text.includes(k) &&
      !(pluralBase(k) && text.includes(`"${pluralBase(k)}"`)) &&
      !dynamic.some((p) => k.startsWith(p)) &&
      !SET_PREFIXES.some((p) => k.startsWith(p)),
  );

  it("finds no key nobody refers to, beyond the known list", () => {
    expect(unused.filter((k) => !KNOWN_UNUSED.has(k))).toEqual([]);
  });
  it("keeps the known list honest: every entry is still unused and still a key", () => {
    expect([...KNOWN_UNUSED].filter((k) => !unused.includes(k))).toEqual([]);
  });
});
