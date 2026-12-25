// AU-195: a code of the service is shown in the reader's language. The codes are read from the service's own source, so a
// new one without words fails here. Not covered: the kinds of notification, which are written in fifteen files of the service; the two
// that had no words are named below.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { noDrumWhy, noPointWhy } from "../../src/lib/chain-view";
import { enumLabel, type EnumGroup } from "../../src/lib/enum-labels";
import { i18n } from "../../src/lib/i18n.svelte";
import { writtenByTheService } from "../../src/lib/notifications-view";
import { personText } from "../../src/lib/scheduling-view";

const rust = (path: string) => readFileSync(join(process.cwd(), path), "utf8");
const LIFECYCLE = rust(
  "../project-portfolio-management-service-with-rust/domain/src/lifecycle.rs",
);
const FEVER = rust(
  "../project-portfolio-management-service-with-rust/domain/src/fever.rs",
);
const EVM = rust(
  "../project-portfolio-management-service-with-rust/domain/src/evm.rs",
);
const DRUM = rust(
  "../project-portfolio-management-service-with-rust/src/controllers/drum.rs",
);

const between = (s: string, from: string, to: string) => {
  const start = s.indexOf(from);
  expect(start, from).toBeGreaterThan(-1);
  return s.slice(start, s.indexOf(to, start));
};
const all = (s: string, re: RegExp) => [
  ...new Set([...s.matchAll(re)].map((m) => m[1]!)),
];
const snake = (s: string) =>
  s.replace(/(?!^)[A-Z]/g, (c) => `_${c}`).toLowerCase();

const CODES: [EnumGroup, string[], number][] = [
  [
    "funnel_phase",
    all(between(LIFECYCLE, "pub const PHASES", "];"), /"([a-z_]+)"/g),
    6,
  ],
  [
    "no_buffer_point",
    all(between(FEVER, "pub enum Absent", "}"), /^\s+([A-Z]\w+),/gm).map(snake),
    4,
  ],
  [
    "forecast_lead",
    all(between(EVM, "pub fn recommended(", "\n}\n"), /\(\s*"([a-z_]+)",\s*"/g),
    3,
  ],
  [
    "forecast_formula",
    all(
      between(EVM, "pub fn eac_variants(", "\n}\n"),
      /eac_row\(\s*"([a-z_]+)"/g,
    ),
    4,
  ],
  ["no_drum", all(DRUM, /Err\(\(\s*"([a-z_]+)"/g), 3],
];

afterEach(() => i18n.set("en-001"));

describe("the service's codes have words in every language (AU-195)", () => {
  it.each(CODES)("%s", (group, codes, count) => {
    expect(codes).toHaveLength(count);
    for (const locale of i18n.locales) {
      i18n.set(locale);
      const words = codes.map((c) => enumLabel(group, c));
      expect(new Set(words).size, locale).toBe(codes.length);
      words.forEach((w, i) => {
        expect(w, `${locale} ${codes[i]}`).not.toBe(codes[i]);
        expect(w).not.toContain("_");
      });
    }
  });

  it("the two kinds of notification that were shown as a code", () => {
    for (const kind of ["director_pack_issued", "delivery_exception_breach"])
      expect(enumLabel("notify_kind", kind)).not.toBe(kind);
  });

  it("says why there is no drum and no fever reading from the code, not from the English sentence", () => {
    i18n.set("de-001");
    expect(noDrumWhy({ reason: "no_skill_pools" })).toContain("Kompetenzpools");
    expect(noPointWhy({ no_point: "no_buffer" })).toContain("Puffer");
    expect(noDrumWhy({})).toBe("");
    // A code newer than this page: the service's English, not the code.
    expect(noDrumWhy({ reason: "new_code", why: "A new reason" })).toBe(
      "A new reason",
    );
    expect(
      noPointWhy({ no_point: "new_code", no_point_reason: "A new reason" }),
    ).toBe("A new reason");
    expect(noPointWhy({ no_point: null })).toBe("");
  });
});

describe("a person this reader may not see", () => {
  it("is a numbered person in the reader's language", () => {
    const hidden = { person: "person-12", person_ref: null, masked: true };
    expect(personText(hidden)).toBe("Person 12");
    i18n.set("fr-001");
    expect(personText(hidden)).toBe("Personne 12");
  });
  it("is named where the service gives the reference, but never when masked", () => {
    expect(personText({ person: "person-1", person_ref: "person:abc" })).toBe(
      "person:abc",
    );
    expect(
      personText({
        person: "person-1",
        person_ref: "person:abc",
        masked: true,
      }),
    ).toBe("Person 1");
    expect(personText({ person: "someone else" })).toBe("someone else");
  });
});

describe("the message of a notification", () => {
  it("is marked as English unless the whole of it may be a person's words", () => {
    for (const kind of ["approval_requested", "review_invited", "escalation"])
      expect(writtenByTheService(kind), kind).toBe(true);
    for (const kind of [
      "automation",
      "scheduled",
      "process_todo",
      "process_notice",
    ])
      expect(writtenByTheService(kind), kind).toBe(false);
  });
});
