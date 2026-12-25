// The service says why a figure is missing with a code, and a page turns it into a sentence (AU-200). The codes are read from the
// service's own source by pattern, so a code the page does not know, or knows under another spelling, fails here when it is written
// like the others. Not covered: a code written in a new way, whether a translation is right, and `incomplete`, which the two lists of
// risks send only if their own checks disagree.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { decisionLines } from "../../src/lib/ceo-view";
import { unscheduledReason } from "../../src/lib/cpm-view";
import { absentText, amountAbsentText } from "../../src/lib/ev-view";
import { i18n, t } from "../../src/lib/i18n.svelte";
import { unmeasurableKey } from "../../src/lib/okr-reads-view";
import { unmeasurableText } from "../../src/lib/okr-view";
import { derivedKey } from "../../src/lib/plan-readings-view";
import {
  costSkippedText,
  levelingReason,
  skippedReasonText,
} from "../../src/lib/scheduling-view";

const rust = (path: string) => readFileSync(join(process.cwd(), path), "utf8");
const OKR = rust(
  "../project-portfolio-management-service-with-rust/domain/src/okr.rs",
);
const LEVELING = rust(
  "../project-portfolio-management-service-with-rust/domain/src/leveling.rs",
);
const CPM = rust(
  "../project-portfolio-management-service-with-rust/domain/src/cpm.rs",
);
const ROLLUP = rust(
  "../project-portfolio-management-service-with-rust/domain/src/task_rollup.rs",
);
const EVM = rust(
  "../project-portfolio-management-service-with-rust/domain/src/evm.rs",
);
const EARNED = rust(
  "../project-portfolio-management-service-with-rust/domain/src/earned_value.rs",
);
const SCHEDULE_RISK = rust(
  "../project-portfolio-management-service-with-rust/src/controllers/schedule_risk.rs",
);
const COST_RISK = rust(
  "../project-portfolio-management-service-with-rust/src/controllers/cost_risk.rs",
);
const INSIGHTS = rust(
  "../project-portfolio-management-service-with-rust/src/controllers/insights.rs",
);

const all = (s: string, re: RegExp) => [
  ...new Set([...s.matchAll(re)].map((m) => m[1]!)),
];
/** The variants of an enum that is written in snake case. */
function variants(source: string, name: string): string[] {
  const body = new RegExp(
    `rename_all = "snake_case"\\)\\]\\s*pub enum ${name} \\{([^}]*)\\}`,
  ).exec(source)?.[1];
  // A variant with a name of its own is not read here.
  expect(body, name).not.toMatch(/rename/);
  return all(body ?? "", /^\s+([A-Z]\w+),/gm).map((v) =>
    v.replace(/(?!^)[A-Z]/g, (c) => `_${c}`).toLowerCase(),
  );
}

const REASONS: [string, string[], number, (code: string) => string][] = [
  [
    "a key result, on its card",
    variants(OKR, "Unmeasurable"),
    4,
    unmeasurableText,
  ],
  [
    "a key result, on the plan",
    variants(OKR, "Unmeasurable"),
    4,
    (c) => t(unmeasurableKey(c)),
  ],
  [
    "a resource still over-allocated",
    all(LEVELING, /(?:Some\(|\.pid, |^\s+)"([a-z_]+)"\)?;?$/gm),
    6,
    levelingReason,
  ],
  [
    "a task without a place in the network",
    all(CPM, /unscheduled\.insert\([^,]+, "([a-z_]+)"\)/g),
    3,
    unscheduledReason,
  ],
  [
    "a rolled-up figure",
    all(ROLLUP, /(?:Derived::none|reason: Some)\(\s*"([a-z_]+)"/g),
    3,
    (reason) => t(derivedKey({ value: null, reason })!),
  ],
  [
    "an earned value amount",
    variants(EVM, "Absent"),
    6,
    (absent) => amountAbsentText({ minor: null, absent } as never),
  ],
  [
    "an earned value ratio",
    variants(EARNED, "Absent"),
    5,
    (absent) => absentText({ bp: null, absent } as never),
  ],
  [
    "a risk left out of the schedule simulation",
    all(SCHEDULE_RISK, /^\s+Some\("([a-z_]+)"\)$/gm),
    5,
    skippedReasonText,
  ],
  [
    "a risk left out of the cost simulation",
    all(COST_RISK, /^\s+Some\("([a-z_]+)"\)$/gm),
    3,
    costSkippedText,
  ],
  [
    "a decision on the CEO dashboard",
    all(
      INSIGHTS.slice(INSIGHTS.indexOf("fn decision_entries")).split(
        "\n}\n",
      )[0]!,
      /"kind": "([a-z_]+)"/g,
    ),
    4,
    (kind) =>
      decisionLines(
        [{ kind, decision: "x", at: "2026-12-25", subject: {} }] as never,
        1,
      ).lines[0]!.text.split(/[:：]/)[0]!,
  ],
];

afterEach(() => i18n.set("en-001"));

describe("why a figure is missing, in every language", () => {
  it.each(REASONS)("%s", (_name, codes, count, words) => {
    expect(codes, codes.join(" ")).toHaveLength(count);
    for (const locale of i18n.locales) {
      i18n.set(locale);
      const shown = codes.map(words);
      // What the page shows for a code it does not know.
      const unknown = words("zz_new");
      expect(new Set(shown).size, `${locale}: ${shown.join(" | ")}`).toBe(
        count,
      );
      shown.forEach((text, n) => {
        expect(text, `${locale} ${codes[n]}`).not.toBe(
          unknown.replace("zz_new", codes[n]!),
        );
      });
    }
  });
});
