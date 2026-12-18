// A product roadmap's rules (RE-1, RE-3; NC-1 slice 12 part l).

import { describe, expect, it } from "vitest";
import {
  TAG_MAX,
  TITLE_MAX,
  groups,
  isSlug,
  translationChange,
  translationInput,
  translationSummary,
  fieldKey,
  publishSet,
  valueWords,
  itemChange,
  itemFieldProblems,
  itemFormWith,
  itemValues,
  itemFormOf,
  roadmapChange,
  roadmapFormOf,
  step,
  tagsOf,
  type RoadmapItem,
  detailsText,
  parseDetails,
  emptyPending,
  gatherItem,
  gatherNew,
  gatherRoadmap,
  pendingCount,
  pendingLines,
  pendingSet,
  withPending,
} from "../../src/lib/product-roadmap-view";

const r = {
  title: "Payments",
  slug: "payments",
  vision: "Pay in a tap",
  service_description: null,
  category_pid: null,
};
const item = (
  pid: string,
  placement: RoadmapItem["placement"],
  position: number,
  over: Partial<RoadmapItem> = {},
): RoadmapItem => ({
  pid,
  public_id: `R-${pid}`,
  title: `Item ${pid}`,
  description: null,
  expected_outcome: null,
  phase: null,
  tags: [],
  placement,
  position,
  ...over,
});

describe("isSlug and tagsOf", () => {
  it("takes the service's slugs only", () => {
    expect(isSlug("payments-2")).toBe(true);
    for (const bad of [
      "",
      "Pay",
      "-pay",
      "pay-",
      "pa--y",
      "pay me",
      "x".repeat(65),
    ])
      expect(isSlug(bad)).toBe(false);
  });
  it("reads tags from one line", () => {
    expect(tagsOf(" cards, , wallets ")).toEqual(["cards", "wallets"]);
  });
});

describe("roadmapChange", () => {
  it("makes a roadmap from a title alone, the slug left to the service", () => {
    expect(
      roadmapChange({ ...roadmapFormOf(null), title: " Payments " }, null),
    ).toEqual({ body: { title: "Payments" } });
  });
  it("sends only what changed, an emptied text as empty, and nothing for no change", () => {
    expect(roadmapChange(roadmapFormOf(r), r)).toBeNull();
    expect(
      roadmapChange(
        {
          ...roadmapFormOf(r),
          vision: " ",
          service_description: "Card payments",
        },
        r,
      ),
    ).toEqual({
      body: { vision: "", service_description: "Card payments" },
    });
  });
  it("says every problem first", () => {
    expect(
      roadmapChange({ ...roadmapFormOf(r), title: " ", slug: "Bad Slug" }, r),
    ).toEqual({
      problems: ["p.product_roadmap.title_bad", "p.product_roadmap.slug_bad"],
    });
    expect(
      roadmapChange(
        { ...roadmapFormOf(r), title: "x".repeat(TITLE_MAX + 1) },
        r,
      ),
    ).toEqual({
      problems: ["p.product_roadmap.title_bad"],
    });
  });
});

describe("itemChange", () => {
  it("adds an item with what is filled in and its placement", () => {
    expect(
      itemChange(
        { ...itemFormOf(null), title: " Tap to pay ", tags: "cards, mobile" },
        null,
        "next",
      ),
    ).toEqual({
      body: {
        title: "Tap to pay",
        tags: ["cards", "mobile"],
        placement: "next",
      },
    });
  });
  it("changes only what changed, the tags as the whole list", () => {
    const i = item("a", "now", 0, { tags: ["cards"], phase: "Beta" });
    expect(itemChange(itemFormOf(i), i)).toBeNull();
    expect(
      itemChange({ ...itemFormOf(i), phase: "", tags: "cards, wallets" }, i),
    ).toEqual({
      body: { phase: "", tags: ["cards", "wallets"] },
    });
  });
  it("refuses a repeated or a long tag", () => {
    expect(
      itemChange(
        { ...itemFormOf(null), title: "a", tags: "Cards, cards" },
        null,
      ),
    ).toEqual({ problems: ["p.product_roadmap.tag_twice"] });
    expect(
      itemChange(
        { ...itemFormOf(null), title: "a", tags: "x".repeat(TAG_MAX + 1) },
        null,
      ),
    ).toEqual({
      problems: ["p.product_roadmap.tag_long"],
    });
  });
});

describe("an item's editor (RecordEditor)", () => {
  const form = itemFormOf({
    pid: "a",
    public_id: "RA",
    title: "Tap to pay",
    description: null,
    expected_outcome: null,
    phase: "Beta",
    tags: ["cards"],
    organization_pids: ["o1", "o2"],
    placement: "now",
    position: 0,
  });

  it("keeps organizations one to a line and puts back only what changed", () => {
    expect(itemValues(form).organizations).toBe("o1\no2");
    expect(itemFormWith(form, {})).toEqual(form);
    expect(itemFormWith(form, { phase: "", organizations: "" })).toEqual({
      ...form,
      phase: "",
      organizations: [],
    });
  });

  it("says each field's own problems", () => {
    expect(itemFieldProblems("title", " ")).toEqual([
      "p.product_roadmap.title_bad",
    ]);
    expect(itemFieldProblems("description", "x".repeat(2001))).toEqual([
      "p.product_roadmap.text_long",
    ]);
    expect(itemFieldProblems("tags", "a, A")).toEqual([
      "p.product_roadmap.tag_twice",
    ]);
    expect(itemFieldProblems("details", "  deep")).toEqual([
      "p.product_roadmap.detail_deep",
    ]);
    expect(
      itemFieldProblems(
        "organizations",
        Array.from({ length: 51 }, (_, n) => `o${n}`).join("\n"),
      ),
    ).toEqual(["p.product_roadmap.orgs_many"]);
    expect(itemFieldProblems("phase", "Beta")).toEqual([]);
  });
});

describe("groups and step", () => {
  const list = [
    item("c", null, 0),
    item("b", "now", 1),
    item("a", "now", 0),
    item("d", "later", 0),
  ];
  it("puts the placements in page order and the unplaced last", () => {
    expect(
      groups(list).map((g) => [g.placement, g.items.map((i) => i.pid)]),
    ).toEqual([
      ["now", ["a", "b"]],
      ["later", ["d"]],
      [null, ["c"]],
    ]);
  });
  it("moves one place within the placement, and not past either end", () => {
    expect(step(list, list[2]!, 1)).toEqual({ placement: "now", index: 1 });
    expect(step(list, list[2]!, -1)).toBeNull();
    expect(step(list, list[1]!, 1)).toBeNull();
  });
});

describe("publishing (RE-2)", () => {
  const words = {
    yes: "Yes",
    no: "No",
    none: "none",
    placement: (p: string) => p.toUpperCase(),
  };
  it("publishes or withdraws through one change set, the base being what was read", () => {
    expect(publishSet(false, true)).toEqual({
      roadmap: { published: { base: false, value: true } },
    });
    expect(publishSet(true, false)).toEqual({
      roadmap: { published: { base: true, value: false } },
    });
  });
  it("says a value in words", () => {
    expect(valueWords("published", true, words)).toBe("Yes");
    expect(valueWords("placement", "now", words)).toBe("NOW");
    expect(valueWords("tags", ["a", "b"], words)).toBe("a, b");
    expect(valueWords("details", [{ text: "x", level: 0 }], words)).toBe("x");
    expect(valueWords("vision", null, words)).toBe("none");
    expect(valueWords("tags", [], words)).toBe("none");
    expect(fieldKey("vision")).toBe("p.product_roadmap.field.vision");
    expect(fieldKey(null)).toBe("p.product_roadmap.field.item");
  });
});

describe("a roadmap's category (RE-7)", () => {
  const r = {
    title: "Payments",
    slug: "payments",
    vision: null,
    service_description: null,
    category_pid: "c1",
  };
  it("sends a chosen category, null to clear it, and nothing when it is the same", () => {
    expect(roadmapChange(roadmapFormOf(r), r)).toBeNull();
    expect(roadmapChange({ ...roadmapFormOf(r), category: "c2" }, r)).toEqual({
      body: { category_pid: "c2" },
    });
    expect(roadmapChange({ ...roadmapFormOf(r), category: "" }, r)).toEqual({
      body: { category_pid: null },
    });
    expect(
      roadmapChange(
        { ...roadmapFormOf(null), title: "New", category: "c1" },
        null,
      ),
    ).toEqual({
      body: { title: "New", category_pid: "c1" },
    });
  });
});

describe("translations (RE-6)", () => {
  const sources = {
    title: "Tap to pay",
    description: null,
    phase: "Beta",
    tags: ["cards", "mobile"],
  };
  const fields = ["title", "description", "phase", "tags"];
  const shown = {
    title: { value: "Talu â thap" },
    tags: { value: ["cardiau", "symudol"] },
  };
  it("sends only what changed, an emptied one as empty, never a field with no source", () => {
    const inputs = {
      title: "Talu â thap",
      description: "Disgrifiad",
      phase: "Beta",
      tags: "cardiau, symudol",
    };
    expect(translationChange(fields, sources, shown, inputs)).toEqual({
      body: { phase: "Beta" },
    });
    expect(
      translationChange(fields, sources, shown, {
        ...inputs,
        phase: "",
        title: "",
      }),
    ).toEqual({ body: { title: "" } });
    expect(
      translationChange(fields, sources, shown, {
        title: "Talu â thap",
        tags: "cardiau, symudol",
      }),
    ).toBeNull();
  });
  it("sends tags as a list as long as the source's, and says a wrong count or a long text first", () => {
    expect(
      translationChange(fields, sources, shown, {
        title: "Talu â thap",
        tags: "un, dau",
      }),
    ).toEqual({
      body: { tags: ["un", "dau"] },
    });
    expect(
      translationChange(fields, sources, shown, {
        title: "Talu â thap",
        tags: "un",
      }),
    ).toEqual({
      problems: [{ key: "p.product_roadmap.tr_tags_count", field: "tags" }],
    });
    expect(
      translationChange(fields, sources, shown, {
        title: "x".repeat(201),
        tags: "cardiau, symudol",
      }),
    ).toEqual({
      problems: [{ key: "p.product_roadmap.tr_too_long", field: "title" }],
    });
  });
  it("reads a translation into its input, and sums what needs review by language", () => {
    expect(translationInput(["a", "b"])).toBe("a, b");
    expect(translationInput(null)).toBe("");
    expect(
      translationSummary([
        { cy: { title: { value: "a", needs_review: true } } },
        {
          cy: { phase: { value: "b", needs_review: false } },
          fr: { title: { value: "c", needs_review: true } },
        },
        undefined,
      ]),
    ).toEqual([
      { lang: "cy", review: 1 },
      { lang: "fr", review: 1 },
    ]);
  });
});

describe("an item's details and organizations (RE-1, RE-7)", () => {
  const base = {
    pid: "a",
    public_id: "RA",
    title: "Tap to pay",
    description: null,
    expected_outcome: null,
    phase: null,
    tags: [],
    placement: null,
    position: 0,
    details: [
      { text: "Cards", level: 0 },
      { text: "Debit", level: 1 },
    ],
    organization_pids: ["o1", "o2"],
  };

  it("writes and reads the details a line each, two spaces a level", () => {
    expect(detailsText(base.details)).toBe("Cards\n  Debit");
    expect(parseDetails("Cards\n\t Debit \n\n    Visa\nPhones")).toEqual({
      details: [
        { text: "Cards", level: 0 },
        { text: "Debit", level: 1 },
        { text: "Visa", level: 2 },
        { text: "Phones", level: 0 },
      ],
      problems: [],
    });
  });

  it("says a line too deep, too long, or too many lines", () => {
    expect(parseDetails("  Cards").problems).toEqual([
      "p.product_roadmap.detail_deep",
    ]);
    expect(parseDetails("A\n  B\n      C").problems).toEqual([
      "p.product_roadmap.detail_deep",
    ]);
    expect(parseDetails("x".repeat(301)).problems).toEqual([
      "p.product_roadmap.detail_long",
    ]);
    expect(
      parseDetails(Array.from({ length: 51 }, () => "x").join("\n")).problems,
    ).toEqual(["p.product_roadmap.details_many"]);
  });

  it("sends the details and organizations only when they changed, the organizations in any order", () => {
    const f = itemFormOf(base);
    expect(f.details).toBe("Cards\n  Debit");
    expect(itemChange({ ...f, organizations: ["o2", "o1"] }, base)).toBeNull();
    expect(
      itemChange({ ...f, details: "", organizations: ["o1"] }, base),
    ).toEqual({ body: { details: [], organization_pids: ["o1"] } });
    expect(
      itemChange(
        {
          ...itemFormOf(null),
          title: "New",
          details: "A",
          organizations: ["o3"],
        },
        null,
      ),
    ).toEqual({
      body: {
        title: "New",
        details: [{ text: "A", level: 0 }],
        organization_pids: ["o3"],
      },
    });
    expect(
      itemChange(
        { ...f, organizations: Array.from({ length: 51 }, (_, n) => `o${n}`) },
        base,
      ),
    ).toEqual({ problems: ["p.product_roadmap.orgs_many"] });
  });
});

describe("a pending change set (RE-2, RE-13)", () => {
  const read = {
    title: "Payments",
    slug: "payments",
    vision: null,
    service_description: null,
    category_pid: null,
    published: false,
    items: [
      {
        pid: "a",
        public_id: "RA",
        title: "Tap to pay",
        description: null,
        expected_outcome: null,
        phase: null,
        tags: ["cards"],
        placement: "now" as const,
        position: 0,
        organization_pids: ["o1", "o2"],
      },
    ],
  };

  it("gathers fields against what was read, keeps the first base, and drops a field put back", () => {
    let p = emptyPending();
    const r = gatherRoadmap(p, read, { title: "Pay", vision: "Tap" });
    if (!("pending" in r)) throw new Error("refused");
    p = r.pending;
    const again = gatherRoadmap(
      p,
      { ...read, title: "Pay" },
      { title: "Pay now" },
    );
    if (!("pending" in again)) throw new Error("refused");
    p = again.pending;
    expect(p.roadmap).toEqual({
      title: { base: "Payments", value: "Pay now" },
      vision: { base: null, value: "Tap" },
    });
    const back = gatherRoadmap(p, read, { vision: "" });
    if (!("pending" in back)) throw new Error("refused");
    expect(Object.keys(back.pending.roadmap)).toEqual(["title"]);
    expect(gatherRoadmap(p, read, { slug: "pay" })).toEqual({
      problems: ["p.product_roadmap.pending_slug"],
    });
  });

  it("gathers item fields and new items, counts them, and builds the change set and its lines", () => {
    let p = gatherItem(emptyPending(), read.items[0]!, {
      phase: "Beta",
      organization_pids: ["o2", "o1"],
    });
    expect(p.items).toEqual({ a: { phase: { base: null, value: "Beta" } } });
    p = gatherNew(p, { title: "Refunds", placement: "next" });
    expect(pendingCount(p)).toBe(2);
    expect(pendingSet(p, { base: false, value: true })).toEqual({
      roadmap: { published: { base: false, value: true } },
      items: [{ pid: "a", fields: { phase: { base: null, value: "Beta" } } }],
      new: [{ title: "Refunds", placement: "next" }],
    });
    expect(pendingLines(p)).toEqual([
      { subject: "item", item: "a", field: "phase", from: null, to: "Beta" },
      { subject: "new_item", title: "Refunds" },
    ]);
    expect(gatherItem(p, read.items[0]!, { phase: "" }).items).toEqual({});
  });

  it("shows the roadmap as it will read, an emptied text as none", () => {
    let p = gatherItem(emptyPending(), read.items[0]!, { phase: "Beta" });
    const r = gatherRoadmap(p, read, { title: "Pay", vision: "" });
    if (!("pending" in r)) throw new Error("refused");
    p = {
      ...r.pending,
      roadmap: {
        ...r.pending.roadmap,
        service_description: { base: "x", value: "" },
      },
    };
    const shown = withPending(read, p);
    expect(shown.title).toBe("Pay");
    expect(shown.service_description).toBeNull();
    expect(shown.items[0]!.phase).toBe("Beta");
    expect(read.items[0]!.phase).toBeNull();
  });
});
