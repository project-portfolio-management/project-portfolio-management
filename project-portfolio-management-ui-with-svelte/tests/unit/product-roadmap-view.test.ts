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
  clashesOf,
  dropNew,
  gatherMove,
  gatherRemoval,
  gatherTranslation,
  hasChoice,
  isDropped,
  isPublishedRefusal,
  publishNotes,
  typedSince,
  sameTranslation,
  withSent,
  withTranslation,
  overtakenFields,
  stillOvertaken,
  translationCount,
  restoreItem,
  settle,
  fieldsOf,
  type Choice,
  type Clash,
  type Pending,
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
  it("tells what was typed since, a space at either end being no change (RE-40)", () => {
    expect(
      typedSince({ title: "Pay ", vision: "X", slug: "" }, { title: "Pay" }),
    ).toEqual({ vision: "X" });
    expect(
      typedSince({ organizations: ["o1"] }, { organizations: [] }),
    ).toEqual({ organizations: ["o1"] });
    expect(typedSince({ organizations: [] }, { organizations: [] })).toEqual(
      {},
    );
  });

  it("names a typed field a colleague has saved another value for, until it is typed no more (RE-40)", () => {
    const was = { title: "Pay", vision: "A" };
    const typed = { vision: "X" };
    const named = [{ key: "form", field: "vision", value: "B" }];
    const at = (read: object, prior: typeof named = [], text: object = typed) =>
      overtakenFields("form", text, was, read, prior);
    expect(at({ title: "Pay", vision: "A" })).toEqual([]);
    expect(at({ title: "Paid", vision: "B" })).toEqual(named);
    expect(at({ title: "Pay", vision: "X" })).toEqual([]);
    // Read again with nothing new, it is still named; once saved or put back, it is not.
    expect(
      overtakenFields("form", typed, { vision: "B" }, { vision: "B" }, named),
    ).toEqual(named);
    expect(
      overtakenFields("form", {}, { vision: "B" }, { vision: "B" }, named),
    ).toEqual([]);
  });

  it("stops naming an overtaken field once its box agrees or is gone (RE-40)", () => {
    const named = [{ key: "i1", field: "title", value: "B" }];
    expect(stillOvertaken(named, { i1: { title: "X" } })).toEqual(named);
    expect(stillOvertaken(named, { i1: { title: "B " } })).toEqual([]);
    expect(stillOvertaken(named, { form: { title: "X" } })).toEqual([]);
  });

  it("says in the publish question that nothing is placed, or that pending changes go too (RE-40)", () => {
    const placed = [{ placement: null }, { placement: "now" as const }];
    expect(publishNotes(placed, false, 0)).toEqual([]);
    expect(publishNotes(placed, true, 2)).toEqual([]);
    expect(publishNotes(placed, false, 2)).toEqual(["publish_pending_too"]);
    expect(publishNotes([{ placement: null }], true, 1)).toEqual([
      "publish_nothing_placed",
    ]);
    expect(publishNotes([], false, 1)).toEqual([
      "publish_nothing_placed",
      "publish_pending_too",
    ]);
  });

  it("tells a published roadmap's refusal from another conflict (RE-36)", () => {
    expect(isPublishedRefusal({ code: "roadmap_published" })).toBe(true);
    expect(isPublishedRefusal({ code: "conflict" })).toBe(false);
    expect(isPublishedRefusal(null)).toBe(false);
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
    let p = gatherRoadmap(emptyPending(), read, {
      title: "Pay",
      vision: "Tap",
    });
    p = gatherRoadmap(p, { ...read, title: "Pay" }, { title: "Pay now" });
    expect(p.roadmap).toEqual({
      title: { base: "Payments", value: "Pay now" },
      vision: { base: null, value: "Tap" },
    });
    expect(Object.keys(gatherRoadmap(p, read, { vision: "" }).roadmap)).toEqual(
      ["title"],
    );
    expect(
      gatherRoadmap(emptyPending(), read, { slug: "pay" }).roadmap,
    ).toEqual({ slug: { base: "payments", value: "pay" } });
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
    p = {
      ...r,
      roadmap: {
        ...r.roadmap,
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

describe("moves, removals and translations in a change set (RE-37)", () => {
  const items = [
    item("a", "now", 0, { title: "A" }),
    item("b", "now", 1, { title: "B" }),
    item("c", "now", 2, { title: "C" }),
    item("d", "next", 0, { title: "D" }),
  ];
  const read = { items };
  const shownAs = (p: Pending) =>
    Object.fromEntries(
      groups(withPending(read, p).items).map((g) => [
        g.placement ?? "none",
        g.items.map((i) => i.pid).join(""),
      ]),
    );
  const move = (
    p: Pending,
    pid: string,
    placement: RoadmapItem["placement"],
    index?: number,
  ) =>
    gatherMove(
      p,
      items,
      pid,
      index === undefined ? { placement } : { placement, index },
    );

  it("counts one order change a placement however many moves made it, and none once it is back", () => {
    let p = move(emptyPending(), "c", "now", 1);
    p = move(p, "c", "now", 0);
    expect(pendingCount(p)).toBe(1);
    expect(pendingSet(p)).toEqual({
      order: [
        { placement: "now", base: ["a", "b", "c"], value: ["c", "a", "b"] },
      ],
    });
    p = move(p, "c", "now", 2);
    expect(p).toEqual(emptyPending());
    p = move(p, "a", "next", 0);
    expect(pendingCount(p)).toBe(2);
    expect(shownAs(p)).toEqual({ now: "bc", next: "ad" });
    expect(move(p, "a", "now", 0)).toEqual(emptyPending());
    expect(shownAs(move(p, "a", null))).toEqual({
      now: "bc",
      next: "d",
      none: "a",
    });
  });

  it("keeps a removed item's edits and place for when it is put back, and sends neither meanwhile", () => {
    let p = gatherItem(emptyPending(), items[0]!, { title: "A again" });
    p = move(p, "a", "now", 1);
    const gone = gatherRemoval(p, { ...items[0]!, title: "A elsewhere" });
    expect(shownAs(gone)).toEqual({ now: "bc", next: "d" });
    expect(pendingLines(gone)).toEqual([
      { subject: "removed_item", item: "a", title: "A" },
    ]);
    expect(pendingSet(gone)).toEqual({
      removed: [
        {
          pid: "a",
          base: {
            title: "A",
            description: null,
            expected_outcome: null,
            phase: null,
            tags: [],
            organization_pids: [],
            details: [],
            placement: "now",
            translations: {},
          },
        },
      ],
    });
    // A move made while it is out counts the items shown.
    const moved = move(gone, "c", "now", 0);
    expect(shownAs(moved)).toEqual({ now: "cb", next: "d" });
    expect(restoreItem(gone, "a")).toEqual(p);
    expect(shownAs(restoreItem(moved, "a"))).toEqual({ now: "cba", next: "d" });
  });

  it("drops a gathered new item", () => {
    const p = gatherNew(gatherNew(emptyPending(), { title: "x" }), {
      title: "y",
    });
    expect(dropNew(p, 0).new).toEqual([{ title: "y" }]);
  });

  it("gathers a translation with the text it was made from, and shows what will need review", () => {
    const cy = { cy: { title: { value: "Hen", needs_review: false } } };
    const r = { items: [], title: "Old", vision: "V", translations: cy };
    let p = gatherTranslation(emptyPending(), null, "cy", cy, r, {
      title: "Newydd",
      vision: "G",
    });
    expect(pendingSet(p).translations).toEqual({
      cy: {
        title: { base: "Hen", value: "Newydd", source: "Old" },
        vision: { base: null, value: "G", source: "V" },
      },
    });
    expect(pendingCount(p)).toBe(2);
    const edited = {
      ...p,
      roadmap: { title: { base: "Old", value: "New" } },
    };
    expect(withPending(r, edited).translations).toEqual({
      cy: {
        title: { value: "Newydd", needs_review: true },
        vision: { value: "G", needs_review: false },
      },
    });
    p = gatherTranslation(p, null, "cy", cy, r, { title: "Hen", vision: "" });
    expect(p).toEqual(emptyPending());
    const off = gatherTranslation(p, "a", "cy", cy, r, { title: "" });
    expect(pendingSet(off).items).toEqual([
      { pid: "a", translations: { cy: { title: { base: "Hen", value: "" } } } },
    ]);
  });

  describe("settling conflicts", () => {
    it("keeps the saved value by dropping the change, or the lead's over what is saved now", () => {
      const p = gatherItem(emptyPending(), items[0]!, {
        title: "Mine",
        phase: "Beta",
      });
      const clashes = clashesOf(
        ["title", "phase"].map((field) => ({
          subject: "item",
          item: "a",
          field,
          current: "Theirs",
        })),
      );
      expect(clashes.map((c) => c.kind)).toEqual(["field", "field"]);
      expect(
        settle(p, items, clashes, {
          [clashes[0]!.id]: "mine",
          [clashes[1]!.id]: "saved",
        }).items,
      ).toEqual({ a: { title: { base: "Theirs", value: "Mine" } } });
    });

    it("asks once about a removal, and drops what cannot be made", () => {
      let p = gatherRemoval(emptyPending(), items[0]!);
      p = gatherItem(p, items[1]!, { title: "Mine" });
      p = gatherRoadmap(
        p,
        {
          title: "T",
          slug: "t",
          vision: null,
          service_description: null,
          category_pid: null,
        },
        { slug: "taken" },
      );
      const clashes = clashesOf([
        {
          subject: "item",
          item: "a",
          field: "title",
          removed: true,
          current: "A2",
        },
        {
          subject: "item",
          item: "a",
          field: "phase",
          removed: true,
          current: "Live",
        },
        { subject: "item", item: "b", gone: true },
        { subject: "roadmap", field: "slug", taken: true, current: "t" },
      ]);
      expect(clashes.map((c) => [c.kind, hasChoice(c)])).toEqual([
        ["removal", true],
        ["gone", false],
        ["taken", false],
      ]);
      const still = settle(p, items, clashes, { [clashes[0]!.id]: "mine" });
      expect(still.removed.a).toMatchObject({ title: "A2", phase: "Live" });
      expect([still.items, still.roadmap]).toEqual([{}, {}]);
      expect(
        settle(p, items, clashes, { [clashes[0]!.id]: "saved" }).removed,
      ).toEqual({});
    });

    it("makes the orders again over what is saved, each item in one of them", () => {
      // The lead moved "a" to next; a colleague added "e" to now and moved "d" to later.
      const p = move(emptyPending(), "a", "next", 0);
      const now = [
        items[0]!,
        items[1]!,
        items[2]!,
        item("e", "now", 3),
        item("d", "later", 0),
      ];
      const clashes = clashesOf([
        {
          subject: "order",
          placement: "now",
          current: ["a", "b", "c", "e"],
        },
        { subject: "order", placement: "next", current: [] },
      ]);
      const [first, second] = clashes.map((c) => c.id) as [string, string];
      const pick = (x: Choice, y: Choice) =>
        settle(p, now, clashes, { [first]: x, [second]: y }).order;
      expect(pick("mine", "mine")).toEqual({
        now: { base: ["a", "b", "c", "e"], value: ["b", "c", "e"] },
        next: { base: [], value: ["a", "d"] },
        later: { base: ["d"], value: [] },
      });
      expect(pick("saved", "saved")).toEqual({});
      // Keeping the saved order of now keeps "a" there.
      expect(pick("saved", "mine")).toEqual({
        next: { base: [], value: ["d"] },
        later: { base: ["d"], value: [] },
      });
      // Keeping the saved order of next leaves "a" where it is saved, last.
      expect(pick("mine", "saved")).toEqual({
        now: { base: ["a", "b", "c", "e"], value: ["b", "c", "a", "e"] },
      });
    });

    it("keeps an item a colleague moved where they put it, or brings its placement into the orders", () => {
      const p = move(emptyPending(), "a", "next");
      const now = [items[1]!, items[2]!, items[3]!, item("a", "later", 0)];
      const clashes = clashesOf([
        { subject: "item", item: "a", field: "placement", current: "later" },
      ]);
      expect(clashes[0]!.kind).toBe("placement");
      expect(
        settle(p, now, clashes, { [clashes[0]!.id]: "saved" }).order,
      ).toEqual({});
      expect(
        settle(p, now, clashes, { [clashes[0]!.id]: "mine" }).order,
      ).toEqual({
        next: { base: ["d"], value: ["d", "a"] },
        later: { base: ["a"], value: [] },
      });
    });

    it("keeps an item a colleague moved since it was removed where they put it", () => {
      const p = gatherRemoval(move(emptyPending(), "c", "now", 1), items[0]!);
      const now = [
        items[1]!,
        items[2]!,
        items[3]!,
        item("a", "later", 0, { title: "A" }),
      ];
      const clashes = clashesOf([
        {
          subject: "item",
          item: "a",
          field: "placement",
          removed: true,
          current: "later",
        },
      ]);
      const kept = settle(p, now, clashes, { [clashes[0]!.id]: "saved" });
      expect(kept.removed).toEqual({});
      expect(Object.keys(kept.order)).toEqual(["now"]);
      expect(kept.order.now!.value).toEqual(["c", "b"]);
    });

    it("leaves an order that did not clash on its own base, so a change to it since still conflicts", () => {
      let p = move(emptyPending(), "c", "now", 0);
      p = gatherItem(p, items[1]!, { title: "Mine" });
      const reordered = [
        item("b", "now", 0),
        item("a", "now", 1),
        item("c", "now", 2),
        items[3]!,
      ];
      const clashes = clashesOf([
        { subject: "item", item: "b", field: "title", current: "Theirs" },
      ]);
      expect(
        settle(p, reordered, clashes, { [clashes[0]!.id]: "mine" }).order,
      ).toEqual(p.order);
    });

    it("drops a removed colleague's item from the orders it was moved to", () => {
      const p = move(emptyPending(), "a", "next", 0);
      const now = [items[1]!, items[2]!, items[3]!];
      const clashes = clashesOf([
        { subject: "item", item: "a", field: "placement", gone: true },
      ]);
      expect(settle(p, now, clashes, {}).order).toEqual({});
    });

    it("keeps a translation made from the lead's own text when that text is kept", () => {
      let p = gatherItem(emptyPending(), items[0]!, { tags: ["x", "y"] });
      p = gatherTranslation(
        p,
        "a",
        "cy",
        {},
        { tags: ["x", "y"] },
        {
          tags: ["ecs", "ei"],
        },
      );
      const clashes = clashesOf([
        { subject: "item", item: "a", field: "tags", current: ["z"] },
        {
          subject: "item",
          item: "a",
          field: "tags",
          language: "cy",
          source: ["x", "y"],
          current_source: ["z"],
        },
      ]);
      const [field, shape] = clashes as [Clash, Clash];
      expect([field.kind, shape.kind]).toEqual(["field", "shape"]);
      const mine = { [field.id]: "mine" } as const;
      const saved = { [field.id]: "saved" } as const;
      expect(isDropped(shape, clashes, {})).toBe(false);
      expect(translationCount(settle(p, items, clashes, mine))).toBe(1);
      expect(isDropped(shape, clashes, saved)).toBe(true);
      expect(settle(p, items, clashes, saved)).toEqual(emptyPending());
    });
  });

  it("brings in what a removed item's placement holds now, though that order was never sent", () => {
    // The lead moved "d" to later and removed it, then moved "a" to next; a colleague moved "a" to later.
    let p = gatherRemoval(move(emptyPending(), "d", "later"), items[3]!);
    p = move(p, "a", "next");
    const now = [items[1]!, items[2]!, items[3]!, item("a", "later", 0)];
    const clashes = clashesOf([
      { subject: "item", item: "a", field: "placement", current: "later" },
    ]);
    const next = settle(p, now, clashes, { [clashes[0]!.id]: "mine" });
    expect(pendingSet(next).order).toEqual([
      { placement: "next", base: ["d"], value: ["a"] },
      { placement: "later", base: ["a"], value: [] },
    ]);
  });

  it("asks at the next review about a colleague's move the lead was not shown", () => {
    // The lead moved "a" to next; a colleague moved it to later and added "e" to next: only next clashes.
    const p = move(emptyPending(), "a", "next");
    const now = [
      items[1]!,
      items[2]!,
      items[3]!,
      item("e", "next", 1),
      item("a", "later", 0),
    ];
    const clashes = clashesOf([
      { subject: "order", placement: "next", current: ["d", "e"] },
    ]);
    const next = settle(p, now, clashes, { [clashes[0]!.id]: "mine" });
    // "a" is in the base of now, where it no longer is, so the service names it; later is not touched.
    expect(next.order).toEqual({
      now: { base: ["a", "b", "c"], value: ["b", "c"] },
      next: { base: ["d", "e"], value: ["d", "a", "e"] },
    });
  });

  it("says a removed item's fields as first seen, a base of none among them", () => {
    const p = gatherItem(emptyPending(), items[0]!, { phase: "Beta" });
    const reread = { ...items[0]!, phase: "Live" };
    expect(gatherRemoval(p, reread).removed.a!.phase).toBeNull();
  });

  it("drops a gathered translation its source can no longer have", () => {
    const tagged = { ...items[0]!, tags: ["x"], description: "D" };
    const p = gatherTranslation(
      emptyPending(),
      "a",
      "cy",
      {},
      fieldsOf(tagged),
      {
        tags: ["ecs"],
        description: "Dd",
      },
    );
    expect(translationCount(p)).toBe(2);
    expect(translationCount(gatherItem(p, tagged, { tags: ["x", "y"] }))).toBe(
      1,
    );
    expect(translationCount(gatherItem(p, tagged, { description: "" }))).toBe(
      1,
    );
    expect(translationCount(gatherItem(p, tagged, { description: "E" }))).toBe(
      2,
    );
  });
});

describe("what a form holds with nothing typed (RE-47)", () => {
  it("takes the gathered value, else the one sent, else the one read", () => {
    const read = { title: "A", vision: "V", slug: "s" };
    const gathered = { ...read, title: "C" };
    expect(withSent(gathered, read, { title: "B", vision: "W" })).toEqual({
      title: "C",
      vision: "W",
      slug: "s",
    });
    expect(withSent(gathered, read, null)).toEqual(gathered);
  });

  it("shows a saved translation, and none for an emptied field", () => {
    const item = {
      pid: "a",
      translations: { cy: { title: { value: "X" }, phase: { value: "P" } } },
    };
    const roadmap = { title: "R", items: [item] } as never;
    const saved = withTranslation(roadmap, "a", "cy", {
      title: "Y",
      phase: "",
    });
    expect(saved.items[0]!.translations).toEqual({
      cy: { title: { value: "Y", needs_review: false } },
    });
    expect(
      withTranslation(roadmap, null, "cy", { title: "T" }).translations,
    ).toEqual({ cy: { title: { value: "T", needs_review: false } } });
  });

  it("reads a translation's text as the service stores it", () => {
    expect(sameTranslation("tags", "x,y", "x, y")).toBe(true);
    expect(sameTranslation("tags", "x,z", "x, y")).toBe(false);
    expect(sameTranslation("title", "Waledi ", "Waledi")).toBe(true);
    expect(sameTranslation("title", "a,b", "a, b")).toBe(false);
  });
});
