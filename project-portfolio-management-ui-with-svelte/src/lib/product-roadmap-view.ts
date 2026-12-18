// The rules of a product plan's public roadmap page (`/plans/[pid]/roadmap`, RE-1, RE-3; NC-1 slice 12 part l), kept out of
// the component so they are unit-tested: the service's limits (a title 1 to 200 characters, a vision, a description
// or an outcome up to 2,000, a phase up to 100, at most 20 tags of 1 to 50 characters with no comma and no repeat,
// a slug of lower-case letters, digits and single hyphens up to 64, at most 50 detail lines of up to 300 characters at
// levels 0 to 2, at most 50 organizations), what a change sends (only what changed), how
// the items fall into their placements, and where a move puts one.

/** Every placement, in page order (`public_roadmap::PLACEMENTS`); an item with none is unplaced, shown last. */
export const PLACEMENTS = [
  "recently_delivered",
  "now",
  "next",
  "later",
  "delivered_this_year",
  "not_doing",
] as const;
export type Placement = (typeof PLACEMENTS)[number];

export const TITLE_MAX = 200;
export const TEXT_MAX = 2000;
export const PHASE_MAX = 100;
export const TAGS_MAX = 20;
export const TAG_MAX = 50;
export const SLUG_MAX = 64;
export const DETAILS_MAX = 50;
export const DETAIL_MAX = 300;
export const DETAIL_LEVEL_MAX = 2;
export const ORGANIZATIONS_MAX = 50;

/** One line of an item's details; level 0 is the top, at most one deeper than the line above, at most 2. */
export interface Detail {
  text: string;
  level: number;
}

/** The details as their text area holds them: a line each, indented two spaces a level. */
export const detailsText = (details: readonly Detail[]): string =>
  details.map((d) => `${"  ".repeat(d.level)}${d.text}`).join("\n");

/**
 * The details a text area says (a tab is two spaces; two spaces make a level; blank lines dropped), with every
 * problem as catalogue keys: too many lines, a line too long, a line more than one level deeper than the one above or
 * deeper than 2.
 */
export function parseDetails(text: string): {
  details: Detail[];
  problems: string[];
} {
  const problems = new Set<string>();
  const details: Detail[] = [];
  let above: number | null = null;
  for (const raw of text.replaceAll("\t", "  ").split("\n")) {
    const t = raw.trim();
    if (t === "") continue;
    const level = Math.floor((raw.length - raw.trimStart().length) / 2);
    const deepest = above === null ? 0 : Math.min(above + 1, DETAIL_LEVEL_MAX);
    if ([...t].length > DETAIL_MAX)
      problems.add("p.product_roadmap.detail_long");
    if (level > deepest) problems.add("p.product_roadmap.detail_deep");
    details.push({ text: t, level });
    above = level;
  }
  if (details.length > DETAILS_MAX)
    problems.add("p.product_roadmap.details_many");
  return { details, problems: [...problems] };
}

const chars = (s: string) => [...s.trim()].length;

/** Whether `s` is a slug the service takes. */
export function isSlug(s: string): boolean {
  return (
    s.length > 0 &&
    s.length <= SLUG_MAX &&
    /^[a-z0-9](?:[a-z0-9-]*[a-z0-9])?$/.test(s) &&
    !s.includes("--")
  );
}

/** The tags typed as one comma-separated line, trimmed, blanks dropped. */
export const tagsOf = (line: string): string[] =>
  line
    .split(",")
    .map((t) => t.trim())
    .filter((t) => t !== "");

/** Every problem with a list of tags, as catalogue keys. */
function tagProblems(tags: readonly string[], out: string[]) {
  if (tags.length > TAGS_MAX) out.push("p.product_roadmap.tags_many");
  const seen = new Set<string>();
  for (const t of tags) {
    if (chars(t) > TAG_MAX) out.push("p.product_roadmap.tag_long");
    else if (seen.has(t.toLowerCase())) out.push("p.product_roadmap.tag_twice");
    seen.add(t.toLowerCase());
  }
}

/** The roadmap's own fields as its form holds them; `category` is a category's id, or "" for none. */
export interface RoadmapForm {
  title: string;
  slug: string;
  vision: string;
  service_description: string;
  category: string;
}

/** What `PUT /api/plans/{pid}/roadmap` takes: an absent field is kept, `""` clears a text, `null` clears the category. */
export interface RoadmapBody {
  title?: string;
  slug?: string;
  vision?: string;
  service_description?: string;
  category_pid?: string | null;
}

/** What the service holds of them. */
export interface RoadmapFields {
  title: string;
  slug: string;
  vision: string | null;
  service_description: string | null;
  category_pid?: string | null;
}

export const roadmapFormOf = (r: RoadmapFields | null): RoadmapForm => ({
  title: r?.title ?? "",
  slug: r?.slug ?? "",
  vision: r?.vision ?? "",
  service_description: r?.service_description ?? "",
  category: r?.category_pid ?? "",
});

/**
 * What a change to the roadmap's own fields sends (`PUT /api/plans/{pid}/roadmap`): only what changed, an emptied text
 * as `""` (which clears it); for a new roadmap the title, and the slug only when one is typed (the service makes one
 * from the title). Every problem first, as catalogue keys; `null` when nothing changed.
 */
export function roadmapChange(
  f: RoadmapForm,
  r: RoadmapFields | null,
): { body: RoadmapBody } | { problems: string[] } | null {
  const problems: string[] = [];
  const title = f.title.trim();
  const slug = f.slug.trim();
  if (title === "" || chars(title) > TITLE_MAX)
    problems.push("p.product_roadmap.title_bad");
  if ((slug !== "" || r) && !isSlug(slug))
    problems.push("p.product_roadmap.slug_bad");
  if (chars(f.vision) > TEXT_MAX || chars(f.service_description) > TEXT_MAX)
    problems.push("p.product_roadmap.text_long");
  if (problems.length > 0) return { problems };
  const body: RoadmapBody = {};
  if (!r) {
    body.title = title;
    if (slug !== "") body.slug = slug;
    if (f.vision.trim() !== "") body.vision = f.vision.trim();
    if (f.service_description.trim() !== "")
      body.service_description = f.service_description.trim();
    if (f.category !== "") body.category_pid = f.category;
    return { body };
  }
  if (title !== r.title) body.title = title;
  if (slug !== r.slug) body.slug = slug;
  if (f.vision.trim() !== (r.vision ?? "")) body.vision = f.vision.trim();
  if (f.service_description.trim() !== (r.service_description ?? ""))
    body.service_description = f.service_description.trim();
  if (f.category !== (r.category_pid ?? ""))
    body.category_pid = f.category === "" ? null : f.category;
  return Object.keys(body).length === 0 ? null : { body };
}

/** One item, as the page reads it. */
export interface RoadmapItem {
  pid: string;
  public_id: string;
  title: string;
  description: string | null;
  expected_outcome: string | null;
  phase: string | null;
  tags: string[];
  /** RE-7: the organizations it is for, by id. */
  organization_pids?: string[];
  details?: Detail[];
  placement: Placement | null;
  position: number;
  /** RE-6: by language, each translated field's value and whether its source changed since. */
  translations?: ShownTranslations;
}

/** An item as its form holds it; the tags as one comma-separated line. */
export interface ItemForm {
  title: string;
  description: string;
  expected_outcome: string;
  phase: string;
  tags: string;
  /** The details, a line each, indented two spaces a level. */
  details: string;
  /** The organizations it is for, by id. */
  organizations: string[];
}

export const itemFormOf = (i: RoadmapItem | null): ItemForm => ({
  title: i?.title ?? "",
  description: i?.description ?? "",
  expected_outcome: i?.expected_outcome ?? "",
  phase: i?.phase ?? "",
  tags: (i?.tags ?? []).join(", "),
  details: detailsText(i?.details ?? []),
  organizations: [...(i?.organization_pids ?? [])],
});

/** An item's fields in its editor (Lily's RecordEditor), in order; each value is a text, the organizations one id a line. */
export const ITEM_KEYS = [
  "title",
  "description",
  "expected_outcome",
  "phase",
  "tags",
  "details",
  "organizations",
] as const;
export type ItemKey = (typeof ITEM_KEYS)[number];

const lines = (v: string): string[] => v.split("\n").filter((x) => x !== "");

/** An item's form as its editor's values. */
export const itemValues = (f: ItemForm): Record<ItemKey, string> => ({
  ...f,
  organizations: (f.organizations ?? []).join("\n"),
  details: f.details ?? "",
});

/** An item's form with what its editor changed put in. */
export const itemFormWith = (
  f: ItemForm,
  patch: Partial<Record<ItemKey, string>>,
): ItemForm => {
  const { organizations, ...texts } = patch;
  return {
    ...f,
    ...texts,
    organizations:
      organizations === undefined ? f.organizations : lines(organizations),
  };
};

/** Every problem with one of an item's fields, as catalogue keys. */
export function itemFieldProblems(key: ItemKey, value: string): string[] {
  const out: string[] = [];
  switch (key) {
    case "title":
      if (value.trim() === "" || chars(value) > TITLE_MAX)
        out.push("p.product_roadmap.title_bad");
      break;
    case "description":
    case "expected_outcome":
      if (chars(value) > TEXT_MAX) out.push("p.product_roadmap.text_long");
      break;
    case "phase":
      if (chars(value) > PHASE_MAX) out.push("p.product_roadmap.phase_long");
      break;
    case "tags":
      tagProblems(tagsOf(value), out);
      break;
    case "details":
      out.push(...parseDetails(value).problems);
      break;
    case "organizations":
      if (new Set(lines(value)).size > ORGANIZATIONS_MAX)
        out.push("p.product_roadmap.orgs_many");
      break;
  }
  return [...new Set(out)];
}

export interface ItemBody {
  title?: string;
  description?: string;
  expected_outcome?: string;
  phase?: string;
  tags?: string[];
  details?: Detail[];
  organization_pids?: string[];
  placement?: Placement;
}

/**
 * What adding an item (`i` null) or changing one sends: for a change only what changed (an emptied text as `""`, the
 * tags as the whole list), for an add what is filled in, and the placement. Every problem first; `null` when a
 * change changes nothing.
 */
export function itemChange(
  f: ItemForm,
  i: RoadmapItem | null,
  placement?: Placement | null,
): { body: ItemBody } | { problems: string[] } | null {
  const values = itemValues(f);
  const problems = ITEM_KEYS.flatMap((k) => itemFieldProblems(k, values[k]));
  if (problems.length > 0) return { problems: [...new Set(problems)] };
  const title = f.title.trim();
  const tags = tagsOf(f.tags);
  const d = parseDetails(f.details ?? "");
  const orgs = [...new Set(f.organizations ?? [])];
  const body: ItemBody = {};
  const texts = ["description", "expected_outcome", "phase"] as const;
  if (!i) {
    body.title = title;
    for (const k of texts) if (f[k].trim() !== "") body[k] = f[k].trim();
    if (tags.length > 0) body.tags = tags;
    if (d.details.length > 0) body.details = d.details;
    if (orgs.length > 0) body.organization_pids = orgs;
    if (placement) body.placement = placement;
    return { body };
  }
  if (title !== i.title) body.title = title;
  for (const k of texts)
    if (f[k].trim() !== (i[k] ?? "")) body[k] = f[k].trim();
  if (JSON.stringify(tags) !== JSON.stringify(i.tags)) body.tags = tags;
  if (JSON.stringify(d.details) !== JSON.stringify(i.details ?? []))
    body.details = d.details;
  const had = [...(i.organization_pids ?? [])].sort();
  if (JSON.stringify([...orgs].sort()) !== JSON.stringify(had))
    body.organization_pids = orgs;
  return Object.keys(body).length === 0 ? null : { body };
}

/** The items in page order, grouped: each placement that has items, then the unplaced. */
export function groups(
  items: readonly RoadmapItem[],
): { placement: Placement | null; items: RoadmapItem[] }[] {
  const order: (Placement | null)[] = [...PLACEMENTS, null];
  return order
    .map((placement) => ({
      placement,
      items: items
        .filter((i) => (i.placement ?? null) === placement)
        .sort((a, b) => a.position - b.position),
    }))
    .filter((g) => g.items.length > 0);
}

/** The move that takes an item one place up or down within its placement, or `null` at the end it cannot pass. */
export function step(
  items: readonly RoadmapItem[],
  item: RoadmapItem,
  by: -1 | 1,
): { placement: Placement | null; index: number } | null {
  const same = items
    .filter((i) => (i.placement ?? null) === (item.placement ?? null))
    .sort((a, b) => a.position - b.position);
  const at = same.findIndex((i) => i.pid === item.pid);
  const to = at + by;
  if (at < 0 || to < 0 || to >= same.length) return null;
  return { placement: item.placement ?? null, index: to };
}

// ---- publishing as one change set (`POST …/roadmap/publish/preview`, then `…/publish`; RE-2) ----

/** One field of a change set: what the editor first saw, and what it wants. */
export interface FieldChange {
  base: unknown;
  value: unknown;
}

/** One translated field of a change set; `source` is the text it was made from, left out when the translation goes. */
export interface TranslationChange extends FieldChange {
  source?: unknown;
}
/** Language, then field, then its change. */
export type TranslationChanges = Record<
  string,
  Record<string, TranslationChange>
>;

/** One touched placement's order (`null`: the unplaced), as first seen and as wanted. */
export interface OrderChange {
  placement: Placement | null;
  base: string[];
  value: string[];
}

/** A change set: the roadmap's own fields and translations, items changed, added and removed, and placements' orders. */
export interface ChangeSet {
  roadmap?: Record<string, FieldChange>;
  translations?: TranslationChanges;
  items?: {
    pid: string;
    fields?: Record<string, FieldChange>;
    translations?: TranslationChanges;
  }[];
  new?: ItemBody[];
  removed?: { pid: string; base: Record<string, unknown> }[];
  order?: OrderChange[];
}

/** One line of a preview or of what was applied. */
export interface ChangeLine {
  subject: "roadmap" | "item" | "new_item" | "removed_item" | "order";
  field?: string | null;
  item?: string;
  from?: unknown;
  to?: unknown;
  title?: string | null;
  placement?: string | null;
  /** Set on a translation's line. */
  language?: string;
  /** The translation is of a text that has changed since, so it will need review. */
  needs_review?: boolean;
}

/** One conflict: someone else changed the field or the order to something else, or the item is gone. */
export interface ConflictLine {
  subject: "roadmap" | "item" | "order";
  placement?: string | null;
  language?: string;
  /** The item was to be removed, and this field of it changed since. */
  removed?: boolean;
  /** The address belongs, or belonged, to another roadmap. */
  taken?: boolean;
  /** A translation's source changed shape since (another number of tags): what it was made from, and what is there now. */
  source?: unknown;
  current_source?: unknown;
  field?: string | null;
  item?: string;
  base?: unknown;
  value?: unknown;
  current?: unknown;
  gone?: boolean;
}

/** The change set that publishes the roadmap (`true`) or takes it off the public reader, from what was read. */
export const publishSet = (
  publishedNow: boolean,
  publish: boolean,
): ChangeSet => ({
  roadmap: { published: { base: publishedNow, value: publish } },
});

/**
 * A field's value in words for a preview line: yes or no for `published`, a placement by name, a list joined, a text as
 * written, and `null` (or an empty list) as none.
 */
export function valueWords(
  field: string | null | undefined,
  v: unknown,
  words: {
    yes: string;
    no: string;
    none: string;
    placement: (p: string) => string;
  },
): string {
  if (v === null || v === undefined || (Array.isArray(v) && v.length === 0))
    return words.none;
  if (field === "published") return v ? words.yes : words.no;
  if (field === "placement" && typeof v === "string") return words.placement(v);
  if (Array.isArray(v))
    return v
      .map((x) =>
        typeof x === "object" && x && "text" in x ? String(x.text) : String(x),
      )
      .join(", ");
  return String(v);
}

/** The catalogue key naming a field of the roadmap or of an item. */
export const fieldKey = (field: string | null | undefined) =>
  `p.product_roadmap.field.${field ?? "item"}`;

// ---- translations (`PUT …/roadmap/translations/{lang}` and `…/items/{ipid}/translations/{lang}`, RE-6) ----

/** A record's translations as the service shows them: language, then field, then its value and whether its source moved. */
export type ShownTranslations = Record<
  string,
  Record<string, { value: unknown; needs_review: boolean }>
>;

/** The roadmap's translatable fields, and an item's (its details are not offered here). */
export const ROADMAP_TRANSLATABLE = [
  "title",
  "vision",
  "service_description",
] as const;
export const ITEM_TRANSLATABLE = [
  "title",
  "description",
  "expected_outcome",
  "phase",
  "tags",
] as const;

const MAXES: Record<string, number> = { title: TITLE_MAX, phase: PHASE_MAX };

/** The text a field's translation input holds: tags as one comma-separated line. */
export function translationInput(value: unknown): string {
  if (Array.isArray(value)) return value.map(String).join(", ");
  return value === null || value === undefined ? "" : String(value);
}

/** A record's fields by name, for reading its translatable sources without a cast. */
export function fieldsOf(record: object): Record<string, unknown> {
  return Object.fromEntries(Object.entries(record));
}

/**
 * What a translation into one language sends: each changed field (a field with no source text is never sent), an
 * emptied one as `""`, which removes that translation; tags as a list as long as the source's. Every problem first as
 * catalogue keys (with the field); `null` when nothing changed.
 */
export function translationChange(
  fields: readonly string[],
  sources: Record<string, unknown>,
  shown: Record<string, { value: unknown }> | undefined,
  inputs: Record<string, string>,
):
  | { body: Record<string, unknown> }
  | { problems: { key: string; field: string }[] }
  | null {
  const body: Record<string, unknown> = {};
  const problems: { key: string; field: string }[] = [];
  for (const f of fields) {
    const source = sources[f];
    if (
      source === null ||
      source === undefined ||
      (Array.isArray(source) && source.length === 0)
    )
      continue;
    const typed = (inputs[f] ?? "").trim();
    const before = translationInput(shown?.[f]?.value).trim();
    if (typed === before) continue;
    if (typed === "") {
      body[f] = "";
      continue;
    }
    if (f === "tags") {
      const tags = tagsOf(typed);
      if (tags.length !== (source as unknown[]).length)
        problems.push({ key: "p.product_roadmap.tr_tags_count", field: f });
      else if (tags.some((t) => [...t].length > TAG_MAX))
        problems.push({ key: "p.product_roadmap.tr_tag_long", field: f });
      else body[f] = tags;
      continue;
    }
    if ([...typed].length > (MAXES[f] ?? TEXT_MAX))
      problems.push({ key: "p.product_roadmap.tr_too_long", field: f });
    else body[f] = typed;
  }
  if (problems.length > 0) return { problems };
  return Object.keys(body).length === 0 ? null : { body };
}

/** Every language a record and its items are translated into, sorted, and how many of their fields need review. */
export function translationSummary(
  records: readonly (ShownTranslations | undefined)[],
): { lang: string; review: number }[] {
  const out = new Map<string, number>();
  for (const r of records)
    for (const [lang, fields] of Object.entries(r ?? {}))
      out.set(
        lang,
        (out.get(lang) ?? 0) +
          Object.values(fields).filter((f) => f.needs_review).length,
      );
  return [...out.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([lang, review]) => ({ lang, review }));
}

// ---- gathering several edits into one pending change set (RE-2, RE-13) ----

/** Edits gathered in this tab, not yet sent. Every base is what was read when the first edit to it was made. */
export interface Pending {
  roadmap: Record<string, FieldChange>;
  /** The roadmap's translations, and items' by item. */
  translations: TranslationChanges;
  itemTranslations: Record<string, TranslationChanges>;
  items: Record<string, Record<string, FieldChange>>;
  new: ItemBody[];
  /** Items to remove, as first seen. Their gathered edits stay above, unsent, so putting one back restores them. */
  removed: Record<string, Record<string, unknown>>;
  /** Touched placements by `placementKey`. An item to be removed keeps its place here; it is left out when sent. */
  order: Record<string, { base: string[]; value: string[] }>;
}

export const emptyPending = (): Pending => ({
  roadmap: {},
  translations: {},
  itemTranslations: {},
  items: {},
  new: [],
  removed: {},
  order: {},
});

/** A placement as a key; the unplaced are "none". */
export const placementKey = (p: string | null | undefined): string =>
  p ?? "none";
const placementOf = (key: string): Placement | null =>
  PLACEMENTS.find((p) => p === key) ?? null;

/** A value as the service compares it: an empty text is none; organizations in any order. */
function comparable(field: string, v: unknown): string {
  if (v === "" || v === undefined) return "null";
  if (field === "organization_pids" && Array.isArray(v))
    return JSON.stringify([...v].map(String).sort());
  return JSON.stringify(v);
}

/** Fold a change into gathered fields: the base is what was read (kept from the first edit); a field back at its base drops out. */
function fold(
  fields: Record<string, FieldChange>,
  read: Record<string, unknown>,
  body: Record<string, unknown>,
): Record<string, FieldChange> {
  const out = { ...fields };
  for (const [f, value] of Object.entries(body)) {
    const base = f in out ? out[f]!.base : (read[f] ?? null);
    if (comparable(f, base) === comparable(f, value)) delete out[f];
    else out[f] = { base, value };
  }
  return out;
}

/** `map` with `key` set to `value`, or without it when `value` holds nothing. */
function put<T extends object>(
  map: Record<string, T>,
  key: string,
  value: T,
): Record<string, T> {
  const out = { ...map };
  if (Object.keys(value).length === 0) delete out[key];
  else out[key] = value;
  return out;
}

/** Whether a translation can be of this text: there is one, and a list has as many parts. */
const fits = (value: unknown, source: unknown): boolean =>
  shownValue(value) === null ||
  (shownValue(source ?? null) !== null &&
    (!Array.isArray(value) ||
      (Array.isArray(source) && source.length === value.length)));

/** The gathered translations that can still be of the record's texts as the gathered edits leave them. */
function fitting(
  translations: TranslationChanges,
  sources: Record<string, unknown>,
): TranslationChanges {
  let out: TranslationChanges = {};
  for (const [lang, fields] of Object.entries(translations))
    out = put(
      out,
      lang,
      Object.fromEntries(
        Object.entries(fields).filter(([f, c]) => fits(c.value, sources[f])),
      ),
    );
  return out;
}

/** The record's texts with the gathered values in them. */
const textsWith = (record: object, fields: Record<string, FieldChange>) => ({
  ...fieldsOf(record),
  ...Object.fromEntries(Object.entries(fields).map(([f, c]) => [f, c.value])),
});

/**
 * Gather a change to the roadmap's own fields, its address among them. A gathered translation that can no longer be of
 * the new text (it was cleared, or a list has another number of parts) is dropped.
 */
export function gatherRoadmap(
  p: Pending,
  read: RoadmapFields,
  body: RoadmapBody,
): Pending {
  const roadmap = fold(p.roadmap, fieldsOf(read), { ...body });
  return {
    ...p,
    roadmap,
    translations: fitting(p.translations, textsWith(read, roadmap)),
  };
}

/** Gather a change to an item, against the item as read; its gathered translations as for the roadmap's own. */
export function gatherItem(
  p: Pending,
  read: RoadmapItem,
  body: ItemBody,
): Pending {
  const fields = fold(p.items[read.pid] ?? {}, fieldsOf(read), { ...body });
  return {
    ...p,
    items: put(p.items, read.pid, fields),
    itemTranslations: put(
      p.itemTranslations,
      read.pid,
      fitting(p.itemTranslations[read.pid] ?? {}, textsWith(read, fields)),
    ),
  };
}

/** How many translations are gathered, so the page can say when an edit dropped one. */
export const translationCount = (p: Pending): number =>
  [p.translations, ...Object.values(p.itemTranslations)]
    .flatMap((t) => Object.values(t))
    .reduce((n, fields) => n + Object.keys(fields).length, 0);

/**
 * Gather a translation into `lang` of the roadmap (`item` null) or an item: `read` is the record's translations as
 * read, `sources` the texts the translator saw (the gathered edits in them).
 */
export function gatherTranslation(
  p: Pending,
  item: string | null,
  lang: string,
  read: ShownTranslations | undefined,
  sources: Record<string, unknown>,
  body: Record<string, unknown>,
): Pending {
  const all = item === null ? p.translations : (p.itemTranslations[item] ?? {});
  const was = Object.fromEntries(
    Object.entries(read?.[lang] ?? {}).map(([f, t]) => [f, t.value]),
  );
  const folded: Record<string, TranslationChange> = fold(
    all[lang] ?? {},
    was,
    body,
  );
  for (const f of Object.keys(body)) {
    const c = folded[f];
    if (c && c.value !== "") folded[f] = { ...c, source: sources[f] ?? null };
  }
  const next = put(all, lang, folded);
  return item === null
    ? { ...p, translations: next }
    : { ...p, itemTranslations: put(p.itemTranslations, item, next) };
}

/** Gather a new item. */
export const gatherNew = (p: Pending, body: ItemBody): Pending => ({
  ...p,
  new: [...p.new, body],
});

/** Drop the gathered new item at `index`: nothing of it was ever sent. */
export const dropNew = (p: Pending, index: number): Pending => ({
  ...p,
  new: p.new.filter((_, n) => n !== index),
});

/** The fields a removal says it first saw. */
const REMOVAL_FIELDS = [
  "title",
  "description",
  "expected_outcome",
  "phase",
  "tags",
  "organization_pids",
  "details",
  "placement",
] as const;
const LIST_FIELDS: readonly string[] = ["tags", "organization_pids", "details"];

/** Gather an item's removal, with the item as first seen: a base already gathered for one of its fields is older than `read`. */
export function gatherRemoval(p: Pending, read: RoadmapItem): Pending {
  const was = fieldsOf(read);
  const base: Record<string, unknown> = {};
  const edited = p.items[read.pid] ?? {};
  for (const f of REMOVAL_FIELDS)
    base[f] =
      (f in edited ? edited[f]!.base : was[f]) ??
      (LIST_FIELDS.includes(f) ? [] : null);
  const first = Object.entries(p.order).find(([, o]) =>
    o.base.includes(read.pid),
  );
  if (first) base.placement = placementOf(first[0]);
  const translations: ShownTranslations = { ...read.translations };
  for (const [lang, fields] of Object.entries(
    p.itemTranslations[read.pid] ?? {},
  )) {
    const of = { ...translations[lang] };
    for (const [f, c] of Object.entries(fields))
      if (c.base === null) delete of[f];
      else of[f] = { value: c.base, needs_review: false };
    translations[lang] = of;
  }
  base.translations = translations;
  return { ...p, removed: { ...p.removed, [read.pid]: base } };
}

/** Put back an item that was to be removed; its earlier gathered edits and place come back with it. */
export function restoreItem(p: Pending, pid: string): Pending {
  const removed = { ...p.removed };
  delete removed[pid];
  return { ...p, removed };
}

const same = (a: readonly string[], b: readonly string[]) =>
  a.length === b.length && a.every((x, n) => x === b[n]);

/** The ids of a placement's items as read, in order. */
const orderRead = (items: readonly RoadmapItem[], key: string): string[] =>
  items
    .filter((i) => placementKey(i.placement) === key)
    .sort((a, b) => a.position - b.position)
    .map((i) => i.pid);

/** The orders without those back at their base. */
const changedOrders = (order: Pending["order"]): Pending["order"] =>
  Object.fromEntries(
    Object.entries(order).filter(([, o]) => !same(o.base, o.value)),
  );

/** Gather a move to a placement, at `index` among the items shown there, or last. */
export function gatherMove(
  p: Pending,
  items: readonly RoadmapItem[],
  pid: string,
  to: { placement: Placement | null; index?: number },
): Pending {
  const order = { ...p.order };
  const entry = (key: string) => {
    const read = orderRead(items, key);
    return order[key] ?? { base: read, value: read };
  };
  const item = items.find((i) => i.pid === pid);
  const from =
    Object.entries(order).find(([, o]) => o.value.includes(pid))?.[0] ??
    placementKey(item?.placement);
  const source = entry(from);
  order[from] = { ...source, value: source.value.filter((x) => x !== pid) };
  const key = placementKey(to.placement);
  const target = entry(key);
  const shown = target.value.filter((x) => !(x in p.removed));
  const before = to.index === undefined ? undefined : shown[to.index];
  const at =
    before === undefined ? target.value.length : target.value.indexOf(before);
  order[key] = { ...target, value: target.value.toSpliced(at, 0, pid) };
  return { ...p, order: changedOrders(order) };
}

/** The orders to send: an item to be removed is left out, and so is a placement that is then as it was. */
function ordersOf(p: Pending): OrderChange[] {
  const stays = (pid: string) => !(pid in p.removed);
  return Object.entries(p.order)
    .map(([key, o]) => ({
      placement: placementOf(key),
      base: o.base,
      value: o.value.filter(stays),
    }))
    .filter((o) => !same(o.base.filter(stays), o.value));
}

/** The items with gathered fields or translations that are not to be removed. */
const changedItems = (p: Pending): string[] =>
  [
    ...new Set([...Object.keys(p.items), ...Object.keys(p.itemTranslations)]),
  ].filter((pid) => !(pid in p.removed));

/** How many changes are gathered: each field, translation, new item and removal, and each placement whose order changes. */
export const pendingCount = (p: Pending): number => pendingLines(p).length;

const shownValue = (v: unknown) => (v === "" ? null : v);

/** A record with its gathered fields and translations in it. */
function over<T extends { translations?: ShownTranslations }>(
  record: T,
  fields: Record<string, FieldChange>,
  translated: TranslationChanges,
): T {
  const out = Object.assign(
    {},
    record,
    Object.fromEntries(
      Object.entries(fields).map(([f, c]) => [f, shownValue(c.value)]),
    ),
  );
  const sources = fieldsOf(out);
  const translations: ShownTranslations = {};
  const langs = new Set([
    ...Object.keys(record.translations ?? {}),
    ...Object.keys(translated),
  ]);
  for (const lang of langs) {
    const of: ShownTranslations[string] = {};
    for (const [f, t] of Object.entries(record.translations?.[lang] ?? {}))
      of[f] = f in fields ? { ...t, needs_review: true } : t;
    for (const [f, c] of Object.entries(translated[lang] ?? {}))
      if (shownValue(c.value) === null) delete of[f];
      else
        of[f] = {
          value: c.value,
          needs_review: comparable(f, c.source) !== comparable(f, sources[f]),
        };
    if (Object.keys(of).length > 0) translations[lang] = of;
  }
  return Object.assign(out, { translations });
}

/** The roadmap as it will read once the gathered edits are published (new items aside). */
export function withPending<
  T extends { items: RoadmapItem[]; translations?: ShownTranslations },
>(r: T, p: Pending): T {
  const place = new Map<string, { placement: Placement | null; at: number }>();
  for (const [key, o] of Object.entries(p.order))
    o.value.forEach((pid, at) =>
      place.set(pid, { placement: placementOf(key), at }),
    );
  const items = r.items
    .filter((i) => !(i.pid in p.removed))
    .map((i) => {
      const to = place.get(i.pid);
      // One a colleague added to a placement ordered here is not in that order yet: it is shown last.
      const at = placementKey(i.placement) in p.order ? r.items.length : 0;
      return {
        ...over(i, p.items[i.pid] ?? {}, p.itemTranslations[i.pid] ?? {}),
        ...(to
          ? { placement: to.placement, position: to.at }
          : { position: i.position + at }),
      };
    });
  return Object.assign({}, over(r, p.roadmap, p.translations), { items });
}

/** The change set the gathered edits make, with the published flag's change when one is asked. */
export function pendingSet(p: Pending, published?: FieldChange): ChangeSet {
  const set: ChangeSet = {};
  const roadmap = { ...p.roadmap, ...(published ? { published } : {}) };
  if (Object.keys(roadmap).length > 0) set.roadmap = roadmap;
  if (Object.keys(p.translations).length > 0) set.translations = p.translations;
  const items = changedItems(p).map((pid) => ({
    pid,
    ...(p.items[pid] ? { fields: p.items[pid] } : {}),
    ...(p.itemTranslations[pid]
      ? { translations: p.itemTranslations[pid] }
      : {}),
  }));
  if (items.length > 0) set.items = items;
  if (p.new.length > 0) set.new = p.new;
  const removed = Object.entries(p.removed).map(([pid, base]) => ({
    pid,
    base,
  }));
  if (removed.length > 0) set.removed = removed;
  const order = ordersOf(p);
  if (order.length > 0) set.order = order;
  return set;
}

/** The gathered edits as change lines, in the order the preview gives them. */
export function pendingLines(p: Pending): ChangeLine[] {
  const of = (
    at: { subject: "roadmap" } | { subject: "item"; item: string },
    fields: Record<string, FieldChange> | undefined,
    translations: TranslationChanges | undefined,
  ): ChangeLine[] => [
    ...Object.entries(fields ?? {}).map(([field, c]) => ({
      ...at,
      field,
      from: c.base,
      to: c.value,
    })),
    ...Object.entries(translations ?? {}).flatMap(([language, changes]) =>
      Object.entries(changes).map(([field, c]) => ({
        ...at,
        language,
        field,
        from: c.base,
        to: c.value,
      })),
    ),
  ];
  return [
    ...of({ subject: "roadmap" }, p.roadmap, p.translations),
    ...changedItems(p).flatMap((item) =>
      of({ subject: "item", item }, p.items[item], p.itemTranslations[item]),
    ),
    ...Object.entries(p.removed).map(([item, base]): ChangeLine => ({
      subject: "removed_item",
      item,
      title: String(base.title),
    })),
    ...ordersOf(p).map((o): ChangeLine => ({
      subject: "order",
      placement: o.placement,
      from: o.base,
      to: o.value,
    })),
    ...p.new.map((n): ChangeLine => ({
      subject: "new_item",
      title: n.title ?? null,
    })),
  ];
}

// ---- choosing, conflict by conflict, between what is saved now and what was asked (RE-37) ----

/** A conflict to settle: one line, or every line about one item's removal. */
export interface Clash {
  id: string;
  kind:
    | "field"
    | "order"
    | "placement"
    | "removal"
    /** These leave no choice: the lead's change cannot be made, so it is dropped. */
    | "gone"
    | "taken"
    | "shape";
  lines: ConflictLine[];
}
export type Choice = "saved" | "mine";

/** Whether the lead may keep their own change. */
export const hasChoice = (c: Clash): boolean =>
  c.kind !== "gone" && c.kind !== "taken" && c.kind !== "shape";

/**
 * Whether the lead's change goes with no choice. A translation that no longer fits its source stays when the conflict on
 * that source is settled as the lead's: it was made from that text.
 */
export function isDropped(
  c: Clash,
  clashes: readonly Clash[],
  choices: Readonly<Record<string, Choice>>,
): boolean {
  if (hasChoice(c)) return false;
  if (c.kind !== "shape") return true;
  const { subject, item, field } = c.lines[0]!;
  const source = clashes.find(
    (x) =>
      x.kind === "field" &&
      x.lines[0]!.language === undefined &&
      x.lines[0]!.subject === subject &&
      x.lines[0]!.item === item &&
      x.lines[0]!.field === field,
  );
  return !source || choices[source.id] === "saved";
}

/** The conflicts as the page asks about them, in the order the service gave. */
export function clashesOf(conflicts: readonly ConflictLine[]): Clash[] {
  const out = new Map<string, Clash>();
  for (const c of conflicts) {
    const kind: Clash["kind"] = c.gone
      ? "gone"
      : c.removed
        ? "removal"
        : c.subject === "order"
          ? "order"
          : c.taken
            ? "taken"
            : c.current_source !== undefined
              ? "shape"
              : c.subject === "item" && c.field === "placement"
                ? "placement"
                : "field";
    const id =
      kind === "gone" || kind === "removal"
        ? `${kind}:${c.item}`
        : [c.subject, c.item, c.language, c.field, c.placement].join(":");
    const clash = out.get(id) ?? { id, kind, lines: [] };
    clash.lines.push(c);
    out.set(id, clash);
  }
  return [...out.values()];
}

/**
 * The gathered edits once every clash is settled. Keeping the saved value drops the lead's change; keeping the lead's
 * makes the saved value they were shown its base, so reviewing again conflicts only on what has changed since. `items`
 * are the items as read again.
 */
export function settle(
  p: Pending,
  items: readonly RoadmapItem[],
  clashes: readonly Clash[],
  choices: Readonly<Record<string, Choice>>,
): Pending {
  let out = p;
  const orders: SettledOrders = {
    saved: new Set(),
    shown: {},
    stay: new Set(),
    take: new Set(),
    gone: new Set(),
  };
  for (const clash of clashes) {
    const mine = hasChoice(clash) && choices[clash.id] === "mine";
    if (clash.kind === "shape" && !isDropped(clash, clashes, choices)) continue;
    for (const c of clash.lines) {
      const item = c.item ?? "";
      if (clash.kind === "order") {
        const key = placementKey(c.placement);
        if (!mine) orders.saved.add(key);
        if (Array.isArray(c.current)) orders.shown[key] = c.current.map(String);
      } else if (clash.kind === "placement") {
        if (mine) orders.take.add(item);
        else orders.stay.add(item);
      } else if (clash.kind === "gone") {
        orders.gone.add(item);
        out = {
          ...restoreItem(out, item),
          items: put(out.items, item, {}),
          itemTranslations: put(out.itemTranslations, item, {}),
        };
      } else if (clash.kind === "removal") {
        if (!mine) {
          out = restoreItem(out, item);
          // Kept where a colleague has put it since.
          if (c.field === "placement") orders.stay.add(item);
        } else if (out.removed[item])
          out = {
            ...out,
            removed: {
              ...out.removed,
              [item]: { ...out.removed[item], [c.field ?? ""]: c.current },
            },
          };
      } else out = settleField(out, c, mine);
    }
  }
  return { ...out, order: settleOrders(out, items, orders) };
}

/** One field or translation settled. */
function settleField(p: Pending, c: ConflictLine, mine: boolean): Pending {
  const field = c.field ?? "";
  const change = <T extends FieldChange>(fields: Record<string, T>) => {
    const next = { ...fields };
    const was = next[field];
    if (!was) return next;
    if (mine) next[field] = { ...was, base: c.current ?? null };
    else delete next[field];
    return next;
  };
  if (c.subject === "roadmap")
    return c.language === undefined
      ? { ...p, roadmap: change(p.roadmap) }
      : {
          ...p,
          translations: put(
            p.translations,
            c.language,
            change(p.translations[c.language] ?? {}),
          ),
        };
  const item = c.item ?? "";
  if (c.language === undefined)
    return { ...p, items: put(p.items, item, change(p.items[item] ?? {})) };
  const all = p.itemTranslations[item] ?? {};
  return {
    ...p,
    itemTranslations: put(
      p.itemTranslations,
      item,
      put(all, c.language, change(all[c.language] ?? {})),
    ),
  };
}

/** What settling the clashes decided about the orders. */
interface SettledOrders {
  /** Placements whose saved order is kept. */
  saved: Set<string>;
  /** Each clashing placement's saved order, as the conflict showed it. */
  shown: Record<string, string[]>;
  /** Items that stay where they are saved. */
  stay: Set<string>;
  /** Items the lead takes from where a colleague has put them. */
  take: Set<string>;
  /** Items that are no longer there. */
  gone: Set<string>;
}

/**
 * The orders made again over what the lead was shown: a placement whose saved order is kept holds what it holds now; an
 * item kept where it is saved leaves the lead's orders; an item in none of them stays in its placement, last; and one a
 * colleague moved out of reach of them brings its placement in. Each item is then in exactly one order. An order that
 * did not clash keeps its own base, so a colleague's change to it since is still a conflict at the next review.
 */
function settleOrders(
  p: Pending,
  items: readonly RoadmapItem[],
  { saved, shown, stay, take, gone }: SettledOrders,
): Pending["order"] {
  const keys = Object.keys(p.order);
  const ordered = (x: string) =>
    keys.some((k) => p.order[k]!.value.includes(x));
  if (
    saved.size === 0 &&
    Object.keys(shown).length === 0 &&
    ![...stay, ...take, ...gone].some(ordered)
  )
    return p.order;
  const now = (key: string): string[] => {
    const read = orderRead(items, key);
    const o = p.order[key];
    const held = shown[key] ?? (o && !same(read, o.value) ? o.base : read);
    return held.filter((x) => !gone.has(x));
  };
  const where = new Map(items.map((i) => [i.pid, placementKey(i.placement)]));
  for (const k of keys)
    for (const x of now(k)) if (!stay.has(x)) where.set(x, k);
  const claimed = new Set<string>();
  const value: Record<string, string[]> = {};
  const claim = (key: string, pids: readonly string[]) => {
    const free = pids.filter(
      (x) => where.has(x) && !gone.has(x) && !claimed.has(x),
    );
    free.forEach((x) => claimed.add(x));
    value[key] = [...(value[key] ?? []), ...free];
  };
  for (const k of keys) if (saved.has(k)) claim(k, now(k));
  for (const k of keys)
    if (!saved.has(k))
      claim(
        k,
        p.order[k]!.value.filter((x) => !stay.has(x)),
      );
  // Placements the claimed items are saved in, and whatever those hold.
  for (const pid of [...claimed]) value[where.get(pid)!] ??= [];
  for (const k of Object.keys(value))
    claim(
      k,
      now(k).filter((x) => where.get(x) === k),
    );
  return changedOrders(
    Object.fromEntries(
      Object.entries(value).map(([k, to]) => [k, { base: now(k), value: to }]),
    ),
  );
}
