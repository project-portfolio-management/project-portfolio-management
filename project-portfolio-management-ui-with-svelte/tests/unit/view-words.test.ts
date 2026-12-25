// The lists of words that the pages show for a code: the English of each code, and in every language words of its own for each code. A
// reader who meets the same words for two choices of a list cannot tell them apart. Not covered: whether a translation is right.
import { afterEach, describe, expect, it } from "vitest";
import {
  ACTION_LABEL,
  STATUS_TEXT,
  STEP_HELP,
  STEP_TITLE,
} from "../../src/lib/document-view";
import {
  DECISION_MODELS,
  LINK_KINDS,
  LINK_SYSTEMS,
  METHODOLOGIES,
  decisionModelLabel,
  kindLabel,
  methodologyLabel,
  systemLabel,
} from "../../src/lib/framework-view";
import { i18n } from "../../src/lib/i18n.svelte";
import { SOURCE_LABEL } from "../../src/lib/import-view";
import { HOLDING_TEXT, KIND_TEXT } from "../../src/lib/onboarding-view";
import { CONSTRAINTS, EDIT_TEXT } from "../../src/lib/whatif-view";
import {
  CONTOUR_TEXT,
  NO_RATE_TEXT,
  RULE_HELP,
  RULE_TEXT,
  UNPLACED_TEXT,
} from "../../src/lib/work-view";

type Words = Record<string, string>;
/** Each list, and its English, which ties a text to its code; the other languages are only told apart. */
const LISTS: [string, Words, Words][] = [
  [
    "document state",
    STATUS_TEXT,
    {
      draft: "Draft",
      in_review: "In review",
      approved: "Approved, not yet in force",
      effective: "In force",
      superseded: "Replaced",
    },
  ],
  [
    "document action",
    ACTION_LABEL,
    {
      send_for_review: "Send for review",
      decide: "Approve",
      make_effective: "Bring into force today",
      start_next_draft: "Start the next draft",
    },
  ],
  [
    "document step",
    STEP_TITLE,
    {
      send_for_review: "Review",
      decide: "Waiting for the approver",
      make_effective: "Approved",
      start_next_draft: "Change this document",
    },
  ],
  [
    "document step help",
    STEP_HELP,
    {
      send_for_review:
        "Someone else approves it: you cannot approve your own document.",
      decide: "Only the person asked can decide.",
      make_effective:
        "It comes into force today and replaces the version now in force.",
      start_next_draft: "The next draft starts as a copy of the latest text.",
    },
  ],
  [
    "import source",
    SOURCE_LABEL,
    {
      jira: "Jira (CSV export)",
      asana: "Asana (CSV export)",
      mspdi: "Microsoft Project (XML file)",
    },
  ],
  [
    "onboarding kind",
    KIND_TEXT,
    {
      person_join: "Someone joins this plan",
      person_leave: "Someone leaves this plan",
      plan_intake: "Take this plan in",
      plan_closeout: "Close this plan out",
    },
  ],
  [
    "what a person holds",
    HOLDING_TEXT,
    { task: "Task", allocation: "Booking", raci: "Role", risk: "Risk" },
  ],
  [
    "what-if edit",
    EDIT_TEXT,
    {
      move: "Move a task (set its start)",
      duration: "Change a task's duration",
      constraint: "Change a task's constraint",
      add_link: "Add a link",
      remove_link: "Remove a link",
    },
  ],
  [
    "constraint",
    CONSTRAINTS,
    {
      snet: "Start no earlier than",
      snlt: "Start no later than",
      fnet: "Finish no earlier than",
      fnlt: "Finish no later than",
      mso: "Must start on (hard)",
      mfo: "Must finish on (hard)",
    },
  ],
  [
    "contour",
    CONTOUR_TEXT,
    {
      flat: "Flat: the same each day",
      front_loaded: "Front loaded: more at the start",
      back_loaded: "Back loaded: more at the end",
      bell: "Bell: most in the middle",
      turtle: "Turtle: ramps up, holds, ramps down",
      custom: "Custom percentages",
    },
  ],
  [
    "no rate",
    NO_RATE_TEXT,
    {
      no_rate: "no rate applies",
      no_rate_on_some_days: "no rate applied on some days",
      no_assignee: "has nobody assigned",
    },
  ],
  [
    "scheduling rule",
    RULE_TEXT,
    {
      fixed_units: "Fixed units",
      fixed_duration: "Fixed duration",
      fixed_work: "Fixed work",
    },
  ],
  [
    "scheduling rule help",
    RULE_HELP,
    {
      fixed_units:
        "Changing the work changes how long it takes; the share of the day stays.",
      fixed_duration:
        "Changing the work changes the share of the day; the duration stays.",
      fixed_work:
        "Changing the duration or the share of the day changes the other; the work stays.",
    },
  ],
  [
    "work without a place",
    UNPLACED_TEXT,
    {
      unscheduled: "has no dates yet",
      no_working_days: "has no business day to fall on",
      no_weight: "has a contour that gives it no weight",
    },
  ],
];
const FUNCTIONS: [
  string,
  readonly string[],
  (code: string) => string,
  Words,
][] = [
  [
    "methodology",
    METHODOLOGIES,
    methodologyLabel,
    {
      scrum: "Scrum",
      kanban: "Kanban",
      scrumban: "Scrumban",
      waterfall: "Waterfall",
      safe: "SAFe",
      xp: "XP",
      lean: "Lean",
      hybrid: "Hybrid",
      other: "Other",
    },
  ],
  [
    "decision model",
    DECISION_MODELS,
    decisionModelLabel,
    {
      sponsor: "Sponsor decides",
      steering_committee: "Steering committee",
      product_owner: "Product owner",
      delegated: "Delegated",
      consensus: "Consensus",
      other: "Other",
    },
  ],
  [
    "link kind",
    LINK_KINDS,
    kindLabel,
    {
      docs: "Documents",
      repo: "Code repository",
      ticket: "Ticket",
      design: "Design",
      chat: "Chat",
      tracker: "Work tracker",
      other: "Other",
    },
  ],
  [
    "link system",
    LINK_SYSTEMS,
    systemLabel,
    {
      jira: "Jira",
      trello: "Trello",
      asana: "Asana",
      linear: "Linear",
      monday: "Monday",
      clickup: "ClickUp",
      azure_devops: "Azure DevOps",
      github: "GitHub",
      other: "Another tool",
    },
  ],
];

afterEach(() => i18n.set("en-001"));

function eachInWords(codes: readonly string[], words: (c: string) => string) {
  for (const locale of i18n.locales) {
    i18n.set(locale);
    const shown = codes.map(words);
    shown.forEach((text, n) => {
      expect(text, `${locale} ${codes[n]}`).not.toBe(codes[n]);
      expect(text.trim(), `${locale} ${codes[n]}`).not.toBe("");
      // A key of the catalogue in place of its text.
      expect(text, locale).not.toMatch(/^[lcp]\.\w+\./);
    });
    expect(new Set(shown).size, `${locale}: ${shown.join(" | ")}`).toBe(
      codes.length,
    );
  }
}

describe("the words for a code, in every language", () => {
  it.each(LISTS)("%s", (_name, list, english) => {
    expect({ ...list }).toEqual(english);
    eachInWords(Object.keys(list), (c) => list[c]!);
  });
  it.each(FUNCTIONS)("%s", (_name, codes, words, english) => {
    expect(Object.fromEntries(codes.map((c) => [c, words(c)]))).toEqual(
      english,
    );
    eachInWords(codes, words);
    expect(words("something_new")).toBe("something_new");
  });
});
