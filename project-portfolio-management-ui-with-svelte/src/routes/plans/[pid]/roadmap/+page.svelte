<!--
  A product plan's public roadmap (`/plans/[pid]/roadmap`, RE-1, RE-3; NC-1 slice 12 part l): made for a plan of kind
  Product (`PUT /api/plans/{pid}/roadmap`), its title, address (slug), vision and service description changed (only
  what changed sent), how fresh it is and when it was last reviewed, marked reviewed today (`PUT …/reviewed`), and its
  items in page order by placement, then the unplaced: added, changed, moved one place up or down or to another
  placement, and removed after a question. Every limit is said before sending; a slug another roadmap has or had (409)
  has its own sentence. Publishing or taking it off the public reader goes as one change set (RE-2): previewed first
  (`POST …/publish/preview`: what would change, what conflicts), then published (`POST …/publish`), a conflict meanwhile
  (409) said in the page's words. An item's details (indented lines) and the organizations it is for are set with its
  other fields; the roadmap and its items are translated field by field (RE-6), its category chosen (RE-7). With gathering on,
  every edit but a review is gathered in memory into one pending change set (RE-13, RE-37; always on while published, RE-36): fields, new items, translations, moves
  (one order change a placement) and removals (put back with their earlier edits), previewed and published together, each
  conflict settled between the saved value and the lead's, kept
  through an ended session, and leaving with any, or with typed text, asks first. An item is changed in Lily's RecordEditor. Translating details is not on this page yet. Rules in
  `src/lib/product-roadmap-view.ts`.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { beforeNavigate } from "$app/navigation";
  import { isSessionEnded } from "#lib/unsaved.js";
  import { page } from "$app/state";
  import { askConfirm, askConfirmWith } from "#lib/confirm.svelte.js";
  import { errorText } from "#lib/error-text.js";
  import { i18n, localeHref, t, tDynamic } from "#lib/i18n.svelte.js";
  import { formatDate, formatInteger } from "#lib/locale-format.js";
  import { ApiError } from "#lib/api/client.js";
  import { PlanRepository } from "#lib/api/plans.js";
  import { PpmClient, type ProductRoadmap } from "#lib/api/ppm.js";
  import { isLanguageCode, shownName, type RoadmapCategory } from "#lib/roadmap-category-view.js";
  import { shownOrgName } from "#lib/organization-view.js";
  import type { Organization } from "#lib/api/ppm.js";
  import RoadmapItemEditor, { itemDraft } from "#lib/components/RoadmapItemEditor.svelte";
  import {
    PHASE_MAX,
    PLACEMENTS,
    SLUG_MAX,
    TEXT_MAX,
    TITLE_MAX,
    fieldKey,
    groups,
    itemChange,
    emptyPending,
    gatherItem,
    gatherNew,
    gatherRoadmap,
    gatherMove,
    gatherRemoval,
    gatherTranslation,
    dropNew,
    restoreItem,
    clashesOf,
    sameTranslation,
    withSent,
    withTranslation,
    hasChoice,
    isDropped,
    isPublishedRefusal,
    publishNotes,
    typedSince,
    overtakenFields,
    stillOvertaken,
    type Overtaken,
    settle,
    translationCount,
    type Choice,
    type Clash,
    pendingCount,
    pendingLines,
    pendingSet as gatheredSet,
    withPending,
    type Pending,
    publishSet,
    valueWords,
    ITEM_TRANSLATABLE,
    ROADMAP_TRANSLATABLE,
    translationChange,
    fieldsOf,
    translationInput,
    translationSummary,
    type ChangeLine,
    type ChangeSet,
    type ConflictLine,
    itemFormOf,
    itemFormWith,
    roadmapChange,
    roadmapFormOf,
    step,
    type ItemForm,
    type ItemKey,
    type Placement,
    type RoadmapForm,
    type RoadmapItem,
  } from "#lib/product-roadmap-view.js";

  const ppm = PpmClient.withFetch();
  const repo = PlanRepository.withFetch();
  const pid = $derived(page.params.pid ?? "");

  let roadmap = $state<ProductRoadmap | null>(null);
  let categories = $state<RoadmapCategory[]>([]);
  let organizations = $state<Organization[]>([]);
  // RE-2, RE-13: edits gathered in this tab (in memory only), published as one change set; leaving with any asks first.
  let gatherChosen = $state(false);
  let gathered = $state<Pending>(emptyPending());
  /**
   * RE-36: a published roadmap is changed only through the change set, so gathering is on whatever was chosen; and it
   * stays on while anything is pending, though a colleague has taken the roadmap off the reader since.
   */
  const gathering = $derived(gatherChosen || roadmap?.published === true || pendingCount(gathered) > 0);
  let sessionEnded = $state(false);
  const shown = $derived(roadmap ? withPending(roadmap, gathered) : null);
  const unsent = <T extends object>(now: T, was: T) => Object.keys(typedSince(now, was)).length > 0;
  beforeNavigate(({ cancel, type }) => {
    if (pendingCount(gathered) === 0 && !typedAndUnsent() && !typedInItem() && !unsent(draft, itemFormOf(null))) return;
    if (type === "leave") {
      cancel();
      return;
    }
    if (!confirm(t("form.leaveUnsaved"))) cancel();
  });
  let isProduct = $state<boolean | null>(null);
  let loaded = $state(false);
  let loadError = $state<string | null>(null);
  /** Something was written and could not be read back, so the page offers to read it again. */
  let unread = $state(false);
  let error = $state<string | null>(null);
  let problems = $state<string[]>([]);
  let notice = $state<string | null>(null);
  let busy = $state(false);
  let form = $state<RoadmapForm>(roadmapFormOf(null));
  let draft = $state<ItemForm>(itemFormOf(null));
  let draftTitle = $state<HTMLInputElement | null>(null);
  let draftPlacement = $state<Placement | "">("now");
  /** The item whose editor is open, and its draft, kept here so it outlives the editor when the item changes placement. */
  let editing = $state.raw<{ pid: string; draft: ReturnType<typeof itemDraft> } | null>(null);
  /** Whether the open editor holds text that leaving would lose. Once its item is gone, so is the text. */
  const typedInItem = () => editing !== null && editing.draft.changed.length > 0 && (roadmap?.items.some((i) => i.pid === editing?.pid) ?? false);
  let moveTo = $state<Record<string, Placement | "">>({});
  let pendingSet = $state<ChangeSet | null>(null);
  let lang = $state("cy");
  /** The language code as typed, taken as `lang` once the input is left. */
  let langTyped = $state("cy");
  /** Whether typed text holds back a change of language; nothing is saved then, as it could be for either one. */
  let langHeld = $state(false);
  /** Each record's translation inputs for `lang`: "roadmap", or an item's id, then field to text. */
  let trInputs = $state<Record<string, Record<string, string>>>({});
  let trProblems = $state<{ key: string; field: string }[]>([]);

  /** The translation inputs of a roadmap as shown, for `lang`. */
  function translationInputs(r: ProductRoadmap): Record<string, Record<string, string>> {
    const of = (stored: Record<string, { value: unknown }> | undefined, fields: readonly string[]) =>
      Object.fromEntries(fields.map((f) => [f, translationInput(stored?.[f]?.value)]));
    return {
      roadmap: of(r.translations?.[lang], ROADMAP_TRANSLATABLE),
      ...Object.fromEntries(r.items.map((i) => [i.pid, of(i.translations?.[lang], ITEM_TRANSLATABLE)])),
    };
  }
  /** Fill the translation inputs from what is shown for `lang`. */
  function fillTranslations() {
    if (roadmap) trInputs = translationInputs(withPending(roadmap, gathered));
  }
  /** Text typed for items whose removal is gathered: it has no box, and waits in case the item is put back. */
  function waiting(): Record<string, Record<string, string>> {
    if (!roadmap || !shown) return {};
    const all = translationInputs(withPending(roadmap, { ...gathered, removed: {} }));
    const boxes = translationInputs(shown);
    return Object.fromEntries(
      Object.entries(trInputs).filter(([key, fields]) => all[key] && !boxes[key] && Object.keys(typedSince(fields, all[key])).length > 0),
    );
  }
  /** Another language: its code as the service writes it, so what is stored for it is found. */
  function changeLanguage() {
    const next = langTyped.trim().toLowerCase();
    // The boxes are filled again for the new language, so text typed for the last one would be lost.
    langHeld = next !== lang && typedTranslation();
    if (langHeld) return;
    langTyped = next;
    if (next === lang) return;
    goneTyped = Object.keys(waiting()).map((key) => titles[key] ?? key);
    lang = next;
    sentTranslations = {};
    overtaken = overtaken.filter((o) => o.key === "form");
    fillTranslations();
  }
  // A change of language that typed text held back goes on once that text is saved or cleared.
  $effect(() => {
    if (langHeld && !typedTranslation()) changeLanguage();
  });
  /** What the preview was asked to do about publishing, so reviewing again asks the same. */
  let asked: boolean | null = null;
  let choices = $state<Record<string, Choice>>({});
  /** Each item's title as first read, for naming one that is gone since. */
  const titles: Record<string, string> = {};
  let preview = $state<{ changes: ChangeLine[]; conflicts: ConflictLine[]; problems: string[]; would_publish: boolean } | null>(null);
  const clashes = $derived(clashesOf(preview?.conflicts ?? []));

  /** Whether a translation's input holds text that is neither saved nor gathered, nor the text in `sent`. */
  function typedTranslation(sent: typeof trInputs = {}): boolean {
    if (!shown) return false;
    const differs = (key: string, record: object, fields: readonly string[], of: Record<string, { value: unknown }> | undefined) =>
      trInputs[key] !== undefined &&
      (sent[key] ? unsent(trInputs[key], sent[key]) : translationChange(fields, fieldsOf(record), of, trInputs[key]) !== null);
    return (
      differs("roadmap", shown, ROADMAP_TRANSLATABLE, shown.translations?.[lang]) ||
      shown.items.some((i) => differs(i.pid, i, ITEM_TRANSLATABLE, i.translations?.[lang]))
    );
  }
  /** Whether the roadmap's form or a translation's does. */
  const typed = () => shown !== null && (roadmapChange(form, shown) !== null || typedTranslation());
  /** Say that typed text would be lost, as previewing, publishing and settling read the roadmap again. */
  function typedFirst(): boolean {
    problems = typed() ? ["p.product_roadmap.typed_first"] : [];
    return problems.length > 0;
  }

  /** What was sent and not read back yet, so text typed since can be told from it. */
  let sentForm: RoadmapForm | null = null;
  let sentTranslations: typeof trInputs = {};
  /** Whether leaving would lose typed text. What a save sent is saved, though it could not be read back (RE-44). */
  const typedAndUnsent = () =>
    (sentForm === null && shown !== null && roadmapChange(form, shown) !== null) ||
    unsent(form, formBase()) ||
    typedTranslation(sentTranslationsNow());
  /** The form with nothing typed in it: each field as gathered, else as sent and not read back, else as read (RE-47). */
  const formBase = (): RoadmapForm => withSent(roadmapFormOf(shown), roadmapFormOf(roadmap), sentForm);
  /** The translation inputs with nothing typed in them, for the roadmap `at` some gathered edits; as `formBase`. */
  function translationBase(at: ProductRoadmap): typeof trInputs {
    const read = roadmap ? translationInputs(roadmap) : {};
    return Object.fromEntries(Object.entries(translationInputs(at)).map(([key, now]) => [key, withSent(now, read[key] ?? {}, sentTranslations[key])]));
  }
  /** Of the records whose translation was sent and not read back, what their inputs hold with nothing typed. */
  function sentTranslationsNow(): typeof trInputs {
    const base = shown ? translationBase(shown) : {};
    return Object.fromEntries(Object.entries(sentTranslations).map(([key, sent]) => [key, base[key] ?? sent]));
  }
  /** Typed fields whose saved value a colleague has changed meanwhile. */
  let overtaken = $state<Overtaken[]>([]);
  const overtakenNow = $derived(
    shown ? stillOvertaken(overtaken, { ...Object.fromEntries(["roadmap", ...shown.items.map((i) => i.pid)].map((key) => [key, trInputs[key] ?? {}])), form }) : [],
  );
  /** Items removed while a translation was typed for them, by title. */
  let goneTyped = $state<string[]>([]);
  /** Show the roadmap as the service has it. Text typed in a form and not sent stays over it. */
  function take(r: ProductRoadmap | null) {
    const before = roadmap;
    const formWas = formBase();
    const translationsWas = { ...(before ? translationInputs(before) : {}), ...sentTranslations, ...(shown ? translationBase(shown) : {}) };
    const inForm = typedSince(form, formWas);
    const inTranslations = Object.entries(trInputs).map(([key, fields]) => [key, typedSince(fields, translationsWas[key] ?? {})] as const);
    roadmap = r;
    for (const i of r?.items ?? []) titles[i.pid] ??= i.title;
    fillTranslations();
    const formRead = roadmapFormOf(shown);
    const read = r ? translationInputs(r) : {};
    overtaken = [
      ...overtakenFields("form", inForm, formWas, formRead, overtaken),
      ...inTranslations.flatMap(([key, texts]) => overtakenFields(key, texts, translationsWas[key] ?? {}, trInputs[key] ?? read[key] ?? texts, overtaken)),
    ];
    goneTyped = [];
    for (const [key, texts] of inTranslations) {
      if (Object.keys(texts).length === 0) continue;
      // An item whose removal is gathered has no box now; its text waits in case it is put back.
      if (trInputs[key] || read[key]) trInputs[key] = { ...(trInputs[key] ?? read[key]), ...texts } as Record<string, string>;
      else if (before?.items.some((i) => i.pid === key)) goneTyped.push(titles[key] ?? key);
    }
    sentForm = null;
    sentTranslations = {};
    form = { ...formRead, ...inForm };
  }
  // Only the latest of overlapping reads may show (AU-181).
  let loadTurn = 0;
  /** Read the roadmap again; `wrote` when a write has just succeeded, so a failed read does not look like a failed write. */
  async function load(wrote = false) {
    const turn = ++loadTurn;
    try {
      const [r, plan, cats, orgs] = await Promise.all([
        ppm.productRoadmap(pid),
        repo.get(pid),
        // The categories only fill the picker; without them the roadmap still reads.
        ppm.roadmapCategories().catch(() => [] as RoadmapCategory[]),
        // The organizations only fill the picker and name an item's; without them the roadmap still reads.
        ppm.organizations().then((r) => r.organizations, () => [] as Organization[]),
      ]);
      if (turn !== loadTurn) return;
      categories = cats;
      organizations = orgs;
      isProduct = plan.kind === "Product";
      // After the wait, so text typed during it stays as well.
      take(r);
      loaded = true;
      loadError = null;
      unread = false;
    } catch (err) {
      if (turn !== loadTurn) return;
      unread = wrote;
      loadError = wrote ? t("p.product_roadmap.not_reread") : errorText(err, "p.product_roadmap.could_not_load");
    }
  }
  /** Read again after a write that could not be read back; what is typed stays. */
  async function readAgain() {
    busy = true;
    await load(true);
    busy = false;
  }
  onMount(() => void load());

  const placementLabel = (p: Placement | null) => tDynamic(`p.product_roadmap.placement.${p ?? "none"}`);

  /** A refusal in the page's words where it has its own sentence. */
  function refused(err: unknown, fallback: "p.product_roadmap.could_not_save" | "p.product_roadmap.could_not_change_item") {
    sessionEnded = isSessionEnded(err);
    if (sessionEnded) error = t("form.sessionEnded");
    else if (err instanceof ApiError && err.status === 409 && isPublishedRefusal(err.body)) {
      // Published since this page read it: what was typed stays, and the next try is gathered.
      if (roadmap) roadmap = { ...roadmap, published: true };
      else {
        // A colleague has made it as well: read theirs, with what was typed here over it.
        void load();
      }
      error = t("p.product_roadmap.published_meanwhile");
    } else if (err instanceof ApiError && err.status === 409) error = t("p.product_roadmap.slug_taken");
    else if (err instanceof ApiError && err.status === 404) error = t("p.product_roadmap.gone");
    else error = errorText(err, fallback);
  }

  async function run(work: () => Promise<unknown>, done: string, fallback: "p.product_roadmap.could_not_save" | "p.product_roadmap.could_not_change_item", sent: () => void = () => {}) {
    busy = true;
    error = notice = null;
    try {
      await work();
      sent();
      await load(true);
      notice = done;
      return true;
    } catch (err) {
      refused(err, fallback);
      return false;
    } finally {
      busy = false;
    }
  }

  /** What to say when a changed text dropped a translation gathered for it. */
  const unfit = (next: Pending) => (translationCount(next) < translationCount(gathered) ? t("p.product_roadmap.tr_unfit") : "");
  /** Let each translation input that was not typed in follow what is shown now: one dropped, or an item put back. */
  function followTranslations(before: ProductRoadmap) {
    const was = translationBase(before);
    const now = translationBase(shown ?? before);
    for (const [key, fields] of Object.entries(now)) {
      const typedIn = (trInputs[key] ??= { ...fields });
      for (const [f, text] of Object.entries(fields)) if (sameTranslation(f, typedIn[f] ?? "", was[key]?.[f] ?? "")) typedIn[f] = text;
    }
  }
  /** Keep the gathered edits and say how many are pending. */
  function gather(next: Pending, done = "") {
    const before = shown;
    gathered = next;
    if (before) followTranslations(before);
    // A preview of the earlier edits no longer says what publishing would do.
    preview = pendingSet = null;
    error = null;
    notice = [done, t("p.product_roadmap.pending_added", { n: formatInteger(pendingCount(next)) })].filter(Boolean).join(" ");
  }
  /** Drop every gathered edit, after a question. */
  async function discard() {
    if (!(await askConfirm(t("p.product_roadmap.pending_discard_ask", { n: formatInteger(pendingCount(gathered)) })))) return;
    // What is typed and not gathered stays: the question named only the gathered edits.
    // An item to be removed has no box, and its gathered translation goes with the rest.
    const before = roadmap ? withPending(roadmap, { ...gathered, removed: {} }) : null;
    const inForm = typedSince(form, formBase());
    gathered = emptyPending();
    preview = pendingSet = null;
    // What was saved and not read back is still newer than the roadmap shown (RE-44).
    form = { ...formBase(), ...inForm };
    if (before) followTranslations(before);
    notice = t("p.product_roadmap.pending_discarded");
  }

  async function saveRoadmap(e: SubmitEvent) {
    e.preventDefault();
    const r = roadmapChange(form, shown);
    if (r === null) {
      notice = t("p.product_roadmap.unchanged");
      return;
    }
    if ("problems" in r) {
      problems = r.problems;
      return;
    }
    if (gathering && roadmap) {
      problems = [];
      overtaken = overtaken.filter((o) => o.key !== "form");
      const next = gatherRoadmap(gathered, roadmap, r.body);
      return gather(next, unfit(next));
    }
    problems = [];
    const sent = { ...form };
    await run(
      () => ppm.saveProductRoadmap(pid, r.body),
      roadmap ? t("p.product_roadmap.saved") : t("p.product_roadmap.made"),
      "p.product_roadmap.could_not_save",
      () => {
        sentForm = sent;
        // Shown as saved from now on, as an item is (RE-47).
        if (roadmap) roadmap = { ...roadmap, ...r.body } as ProductRoadmap;
      },
    );
  }

  async function addItem(e: SubmitEvent) {
    e.preventDefault();
    const r = itemChange(draft, null, draftPlacement === "" ? null : draftPlacement);
    if (!r) return;
    if ("problems" in r) {
      problems = r.problems;
      return;
    }
    problems = [];
    if (gathering && roadmap) {
      gather(gatherNew(gathered, r.body));
      return nextItem(draft);
    }
    const sent = { ...draft };
    if (await run(() => ppm.addRoadmapItem(pid, r.body), t("p.product_roadmap.item_added", { title: r.body.title ?? "" }), "p.product_roadmap.could_not_change_item"))
      nextItem(sent);
  }
  /**
   * Ready for the next item: in the same placement, with the title in focus, so several can be added in a row. Empty but
   * for what was typed since `sent`.
   */
  function nextItem(sent: ItemForm) {
    draft = { ...itemFormOf(null), ...typedSince(draft, sent) };
    draftTitle?.focus();
  }

  function openItem(i: RoadmapItem, typed: [ItemKey, string][] = []) {
    const form = itemFormOf(i);
    const draft = itemDraft(form, orgChoices(form).map((o) => ({ value: o.pid, label: orgName(o.pid) })));
    for (const [key, text] of typed) draft.change(key, text);
    editing = { pid: i.pid, draft };
    problems = [];
  }

  async function saveItem(patch: Partial<Record<ItemKey, string>>, i: RoadmapItem) {
    const r = itemChange(itemFormWith(itemFormOf(i), patch), i);
    if (r === null) {
      editing = null;
      return;
    }
    if ("problems" in r) {
      problems = r.problems;
      return;
    }
    problems = [];
    const read = roadmap?.items.find((x) => x.pid === i.pid);
    if (gathering && read) {
      const next = gatherItem(gathered, read, r.body);
      gather(next, unfit(next));
      editing = null;
      return;
    }
    const held = editing;
    const sent = { ...held?.draft.draft };
    // What was sent is saved from then on; what is typed after it stays, and the editor with it (RE-47).
    if (
      (await run(
        () => ppm.changeRoadmapItem(pid, i.pid, r.body),
        t("p.product_roadmap.item_saved", { title: r.body.title ?? i.title }),
        "p.product_roadmap.could_not_change_item",
        () => {
          held?.draft.accept(sent);
          // Shown as saved from now on, so the next save compares with it even if the page cannot be read again.
          if (roadmap) roadmap = { ...roadmap, items: roadmap.items.map((x) => (x.pid === i.pid ? ({ ...x, ...r.body } as RoadmapItem) : x)) };
        },
      )) &&
      editing?.pid === i.pid
    ) {
      if (editing === held) {
        if (held.draft.changed.length === 0) editing = null;
      } else {
        // Closed and opened again before the answer (AU-180): it shows what is stored now, but for what was typed since.
        const now = roadmap?.items.find((x) => x.pid === i.pid);
        const { draft, changed } = editing.draft;
        if (now) openItem(now, changed.map((key) => [key, draft[key]]));
      }
    }
  }

  async function move(i: RoadmapItem, to: { placement: Placement | null; index?: number }) {
    if (gathering && roadmap) return gather(gatherMove(gathered, roadmap.items, i.pid, to));
    await run(
      () => ppm.moveRoadmapItem(pid, i.pid, to),
      t("p.product_roadmap.item_moved", { title: i.title, placement: placementLabel(to.placement) }),
      "p.product_roadmap.could_not_change_item",
    );
  }

  const words = $derived({
    yes: t("p.product_roadmap.yes"),
    no: t("p.product_roadmap.no"),
    none: t("p.product_roadmap.none"),
    placement: (p: string) => placementLabel(p as Placement),
  });
  const titleOf = (pid: string | undefined) => shown?.items.find((i) => i.pid === pid)?.title ?? titles[pid ?? ""] ?? pid ?? "";
  const titlesOf = (pids: unknown) => (Array.isArray(pids) && pids.length > 0 ? pids.map((x) => titleOf(String(x))).join(", ") : words.none);
  /** A field by name, with its language when it is a translation. */
  const fieldName = (c: ChangeLine | ConflictLine) =>
    c.language === undefined ? tDynamic(fieldKey(c.field)) : t("p.product_roadmap.field_in_lang", { field: tDynamic(fieldKey(c.field)), lang: c.language });

  /** A category or organizations by name rather than id, for a change line. */
  function named(field: string | null | undefined, v: unknown): unknown {
    if (field === "category_pid" && typeof v === "string") {
      const c = categories.find((x) => x.pid === v);
      return c ? shownName(c, i18n.locale) : v;
    }
    if (field === "organization_pids" && Array.isArray(v)) return v.map((o) => orgName(String(o)));
    return v;
  }
  /** That a colleague has saved another value for a field whose typed text was kept. */
  function overtakenText(o: Overtaken): string {
    const name = o.key === "form" ? (o.field === "category" ? "category_pid" : o.field) : o.field;
    const item = o.key !== "form" && o.key !== "roadmap";
    const line = { subject: "roadmap", field: name, ...(o.key === "form" ? {} : { language: lang }) } as ConflictLine;
    const field = item ? t("p.product_roadmap.clash_item_field", { title: titleOf(o.key), field: fieldName(line) }) : fieldName(line);
    return t("p.product_roadmap.overtaken", { field, value: valueWords(name, named(name, o.value === "" ? null : o.value), words) });
  }
  /** A change line in words. */
  function changeText(c: ChangeLine): string {
    if (c.subject === "new_item") return t("p.product_roadmap.new_item_line", { title: c.title ?? "" });
    if (c.subject === "removed_item") return t("p.product_roadmap.removed_item_line", { title: c.title ?? titleOf(c.item) });
    if (c.subject === "order")
      return t("p.product_roadmap.order_line", { placement: placementLabel((c.placement ?? null) as Placement | null), from: titlesOf(c.from), to: titlesOf(c.to) });
    const params = {
      field: fieldName(c),
      from: valueWords(c.field, named(c.field, c.from), words),
      to: valueWords(c.field, named(c.field, c.to), words),
    };
    const line =
      c.subject === "item" ? t("p.product_roadmap.item_change_line", { ...params, title: titleOf(c.item) }) : t("p.product_roadmap.change_line", params);
    return c.needs_review ? t("p.product_roadmap.line_needs_review", { line }) : line;
  }
  /** The saved value of a removed item's field; of its translations, the languages. */
  const savedWords = (c: ConflictLine) =>
    c.field === "translations" ? Object.keys(c.current ?? {}).join(", ") || words.none : valueWords(c.field, named(c.field, c.current), words);
  /** What a conflict is about, and why nothing can be chosen where nothing can. */
  function clashText(c: Clash): string {
    const line = c.lines[0]!;
    const title = titleOf(line.item);
    const field = line.subject === "item" ? t("p.product_roadmap.clash_item_field", { title, field: fieldName(line) }) : fieldName(line);
    switch (c.kind) {
      case "gone":
        return t("p.product_roadmap.conflict_gone", { title });
      case "taken":
        return t("p.product_roadmap.clash_taken", { slug: String(line.value ?? "") });
      case "shape":
        return t("p.product_roadmap.clash_shape", { field });
      case "order":
        return t("p.product_roadmap.clash_order", { placement: placementLabel((line.placement ?? null) as Placement | null) });
      case "removal":
        return t("p.product_roadmap.clash_removed", { title, fields: c.lines.map((l) => `${fieldName(l)}: ${savedWords(l)}`).join("; ") });
      default:
        return field;
    }
  }
  /** The two sides of a conflict: what is saved now, and the lead's. */
  function sideText(c: Clash, side: Choice): string {
    if (c.kind === "removal") return side === "saved" ? t("p.product_roadmap.clash_keep_item") : t("p.product_roadmap.clash_remove_item");
    const line = c.lines[0]!;
    const v = side === "saved" ? line.current : line.value;
    const value = c.kind === "order" ? titlesOf(v) : valueWords(line.field, named(line.field, v), words);
    return side === "saved" ? t("p.product_roadmap.clash_saved", { value }) : t("p.product_roadmap.clash_mine", { value });
  }
  /** Settle every conflict as chosen, then preview what is left. */
  async function reviewAgain() {
    if (!roadmap || typedFirst()) return;
    if (clashes.some((c) => hasChoice(c) && !choices[c.id])) return void (problems = ["p.product_roadmap.clash_choose"]);
    problems = [];
    // The lead's side is asked for again: their "not published" takes it off the reader. Whatever leaves it public asks first (PV-1).
    const published = clashes.find((c) => c.kind === "field" && c.lines.some((l) => l.subject === "roadmap" && l.field === "published"));
    if (published) asked = choices[published.id] === "mine" ? published.lines[0]!.value === true : null;
    [sentForm, sentTranslations] = [null, {}];
    const wait = waiting();
    gathered = settle(gathered, roadmap.items, clashes, choices);
    form = roadmapFormOf(withPending(roadmap, gathered));
    fillTranslations();
    // An item that settling put back shows what was typed for it, which previewing then asks to save first.
    for (const [key, fields] of Object.entries(wait)) trInputs[key] = fields;
    await previewPublish(asked);
  }

  /** Mark the roadmap reviewed today; the page then reads it again. */
  async function markReviewed() {
    await run(() => ppm.markProductRoadmapReviewed(pid), t("p.product_roadmap.reviewed_done"), "p.product_roadmap.could_not_save");
  }

  /** Preview the change set that publishes the roadmap or takes it off the public reader. */
  async function previewPublish(publish: boolean | null) {
    if (!roadmap || typedFirst()) return;
    error = notice = null;
    asked = publish;
    choices = {};
    // Gathered over a private roadmap, the set says so: one published meanwhile is a conflict, not a surprise (PV-1, RE-36).
    const published = publish ?? (roadmap.published ? null : false);
    const set = gatheredSet(gathered, published === null ? undefined : publishSet(roadmap.published, published).roadmap?.published);
    busy = true;
    try {
      preview = await ppm.previewRoadmapPublish(pid, set);
      pendingSet = set;
      // The choices are made over what is saved now, so it is read again.
      if (preview.conflicts.length > 0) await load();
    } catch (err) {
      error = errorText(err, "p.product_roadmap.could_not_publish");
    } finally {
      busy = false;
    }
  }

  /** Publish the change set just previewed; a conflict meanwhile refuses it all and is shown. */
  async function publishNow() {
    if (!pendingSet || typedFirst()) return;
    // PV-1: what becomes public is said first, with the product's name.
    let review = false;
    if (shown && (asked ?? roadmap?.published)) {
      const answer = await askConfirmWith(
        [t("p.product_roadmap.publish_ask", { title: shown.title }), ...publishNotes(shown.items, roadmap?.published === true, pendingCount(gathered)).map((n) => t(`p.product_roadmap.${n}`))].join(" "),
        t("p.product_roadmap.mark_reviewed"),
      );
      if (!answer.yes) return;
      review = answer.ticked;
    }
    busy = true;
    error = notice = null;
    const form0 = { ...form };
    const translations0 = Object.fromEntries(Object.entries(trInputs).map(([key, fields]) => [key, { ...fields }]));
    try {
      const published = await ppm.publishRoadmap(pid, pendingSet);
      [sentForm, sentTranslations] = [form0, translations0];
      preview = pendingSet = null;
      gathered = emptyPending();
      // From the answer, so the page is right even when the read below fails.
      take(published.roadmap);
      sessionEnded = false;
      if (review)
        await ppm.markProductRoadmapReviewed(pid).catch(() => {
          error = t("p.product_roadmap.reviewed_failed");
        });
      await load(true);
      notice = t("p.product_roadmap.published_done");
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        const body = err.body as { conflicts?: ConflictLine[] } | undefined;
        error = t("p.product_roadmap.conflict_refused");
        choices = {};
        preview = { changes: [], conflicts: body?.conflicts ?? [], problems: [], would_publish: false };
        await load();
      } else if (isSessionEnded(err)) {
        sessionEnded = true;
        error = t("form.sessionEnded");
      } else {
        error = errorText(err, "p.product_roadmap.could_not_publish");
      }
    } finally {
      busy = false;
    }
  }

  /** Save one record's translation into `lang`: only what changed; an emptied field removes its translation. */
  async function saveTranslation(e: SubmitEvent, key: string) {
    e.preventDefault();
    if (langHeld) return;
    if (!roadmap) return;
    error = notice = null;
    if (!isLanguageCode(lang.trim().toLowerCase())) {
      trProblems = [];
      error = t("p.product_roadmap.tr_lang_bad");
      return;
    }
    const code = lang.trim().toLowerCase();
    const now = withPending(roadmap, gathered);
    const item = now.items.find((i) => i.pid === key);
    const r = item
      ? translationChange(ITEM_TRANSLATABLE, fieldsOf(item), item.translations?.[code], trInputs[key] ?? {})
      : translationChange(ROADMAP_TRANSLATABLE, fieldsOf(now), now.translations?.[code], trInputs.roadmap ?? {});
    if (r === null) return void (notice = t("p.product_roadmap.unchanged"));
    if ("problems" in r) return void (trProblems = r.problems);
    trProblems = [];
    const body = r.body;
    if (gathering) {
      overtaken = overtaken.filter((o) => o.key !== key);
      const read = item ? roadmap.items.find((i) => i.pid === key) : roadmap;
      return gather(gatherTranslation(gathered, item?.pid ?? null, code, read?.translations, fieldsOf(item ?? now), body));
    }
    const sent = { ...trInputs[key] };
    await run(
      () => (item ? ppm.translateRoadmapItem(pid, item.pid, code, body) : ppm.translateRoadmap(pid, code, body)),
      t("p.product_roadmap.tr_saved", { lang: code }),
      "p.product_roadmap.could_not_save",
      () => {
        sentTranslations[key] = sent;
        if (roadmap) roadmap = withTranslation(roadmap, item?.pid ?? null, code, body);
      },
    );
  }

  /** An organization's name in the reader's language, a retired one marked; an unknown id as itself. */
  const orgName = (opid: string) => {
    const o = organizations.find((x) => x.pid === opid);
    if (!o) return opid;
    const n = shownOrgName(o, i18n.locale);
    return o.active ? n : t("p.product_roadmap.org_retired", { name: n });
  };
  /** The organizations an item's form offers: the active ones, and any retired one the item already has. */
  const orgChoices = (f: ItemForm) => organizations.filter((o) => o.active || f.organizations.includes(o.pid));

  const sourceOf = (record: Record<string, unknown>, f: string) => {
    const v = record[f];
    return Array.isArray(v) ? v.join(", ") : (v as string | null | undefined);
  };

  async function remove(i: RoadmapItem) {
    const read = roadmap?.items.find((x) => x.pid === i.pid);
    // Gathered, a removal needs no question: nothing is sent, and it can be put back.
    if (gathering && read) return gather(gatherRemoval(gathered, read), t("p.product_roadmap.removed_item_line", { title: i.title }));
    if (!(await askConfirm(t("p.product_roadmap.remove_ask", { title: i.title, id: i.public_id })))) return;
    await run(() => ppm.removeRoadmapItem(pid, i.pid), t("p.product_roadmap.item_removed", { title: i.title }), "p.product_roadmap.could_not_change_item");
  }
</script>

{#snippet itemFields(f: ItemForm)}
  <label>{t("p.product_roadmap.f_title")} <input bind:this={draftTitle} bind:value={f.title} maxlength={TITLE_MAX} /></label>
  <label>{t("p.product_roadmap.f_description")} <textarea rows="2" maxlength={TEXT_MAX} bind:value={f.description}></textarea></label>
  <label>{t("p.product_roadmap.f_outcome")} <textarea rows="2" maxlength={TEXT_MAX} bind:value={f.expected_outcome}></textarea></label>
  <label>{t("p.product_roadmap.f_phase")} <input bind:value={f.phase} maxlength={PHASE_MAX} /></label>
  <label>{t("p.product_roadmap.f_tags")} <input bind:value={f.tags} /></label>
  <label>{t("p.product_roadmap.f_details")} <textarea rows="4" bind:value={f.details}></textarea></label>
  {#if orgChoices(f).length > 0}
    <fieldset class="orgs">
      <legend>{t("p.product_roadmap.f_orgs")}</legend>
      {#each orgChoices(f) as o (o.pid)}
        <label class="inline"><input
            type="checkbox"
            checked={f.organizations.includes(o.pid)}
            onchange={(e) => (f.organizations = e.currentTarget.checked ? [...f.organizations, o.pid] : f.organizations.filter((x) => x !== o.pid))}
          /> {orgName(o.pid)}</label>
      {/each}
    </fieldset>
  {/if}
{/snippet}

<svelte:head><title>{t("p.product_roadmap.title_ppm")}</title></svelte:head>

<p class="small"><a href={localeHref(`/plans/${pid}`)}>{t("p.plan_modules.back")}</a></p>
<h1>{t("p.product_roadmap.title")}</h1>
<p class="lede">{t("p.product_roadmap.intro")}</p>
{#if loadError}<p class="banner" role="alert">{loadError}</p>{/if}
{#if unread}<div><button class="button" type="button" disabled={busy} onclick={readAgain}>{t("p.product_roadmap.reload")}</button></div>{/if}
{#if error}
  <p class="banner error" role="alert" data-testid="roadmap-error">
    {error}{#if sessionEnded}
      <a href={localeHref("/signin")} target="_blank" rel="noopener">{t("form.signInNewTab")}</a>{/if}
  </p>
{/if}
{#if notice}<p class="banner" role="status" data-testid="roadmap-notice">{notice}</p>{/if}
{#if problems.length > 0}
  <ul class="banner error" role="alert" data-testid="roadmap-problems">
    {#each problems as p (p)}<li>{tDynamic(p)}</li>{/each}
  </ul>
{/if}
{#if overtakenNow.length > 0 || goneTyped.length > 0}
  <ul class="banner" role="status" data-testid="overtaken">
    {#each overtakenNow as o (`${o.key}:${o.field}`)}<li>{overtakenText(o)}</li>{/each}
    {#each goneTyped as title, n (n)}<li>{t("p.product_roadmap.typed_gone", { title })}</li>{/each}
  </ul>
{/if}

{#if !loaded && !loadError}
  <p class="muted">{t("p.product_roadmap.loading")}</p>
{:else if loaded && !roadmap && !isProduct}
  <p data-testid="roadmap-not-product">{t("p.product_roadmap.not_product")}</p>
{:else if loaded}
  {#if roadmap}
    <section class="surface stack" aria-labelledby="state-h">
      <h2 id="state-h">{t("p.product_roadmap.state_h")}</h2>
      <p data-testid="roadmap-state">
        {roadmap.published ? t("p.product_roadmap.published") : t("p.product_roadmap.not_published")} ·
        {tDynamic(`p.product_roadmap.fresh.${roadmap.freshness.state}`)}{#if roadmap.reviewed_on} · {t("p.product_roadmap.reviewed_on", { date: formatDate(roadmap.reviewed_on) })}{/if}
      </p>
      <p class="small muted">{t("p.product_roadmap.stale_rule", { days: formatInteger(roadmap.freshness.stale_after_days) })}</p>
      <div class="row">
        <button class="button" type="button" disabled={busy} onclick={markReviewed}>{t("p.product_roadmap.mark_reviewed")}</button>
        <button class="button" type="button" disabled={busy} onclick={() => previewPublish(!roadmap!.published)}>{roadmap.published ? t("p.product_roadmap.unpublish") : t("p.product_roadmap.publish")}</button>
      </div>
      {#if preview}
        <section class="surface stack" aria-labelledby="preview-h" data-testid="publish-preview">
          <h3 id="preview-h">{t("p.product_roadmap.preview_h")}</h3>
          {#if preview.changes.length > 0}
            <ul data-testid="preview-changes">{#each preview.changes as c, n (n)}<li>{changeText(c)}</li>{/each}</ul>
          {:else if preview.conflicts.length === 0}
            <p>{t("p.product_roadmap.preview_nothing")}</p>
          {/if}
          {#if preview.conflicts.length > 0}
            <p>{t("p.product_roadmap.preview_conflicts")}</p>
            <ul class="clashes" data-testid="preview-conflicts">
              {#each clashes.filter((x) => hasChoice(x) || isDropped(x, clashes, choices)) as c (c.id)}
                <li>
                  {#if hasChoice(c)}
                    <fieldset>
                      <legend>{clashText(c)}</legend>
                      {#each ["saved", "mine"] as const as side (side)}
                        <label><input type="radio" name={`clash-${c.id}`} value={side} bind:group={choices[c.id]} /> {sideText(c, side)}</label>
                      {/each}
                    </fieldset>
                  {:else}
                    {clashText(c)}. {t("p.product_roadmap.clash_dropped")}
                  {/if}
                </li>
              {/each}
            </ul>
            <div><button class="button" type="button" disabled={busy} onclick={reviewAgain}>{t("p.product_roadmap.review_again")}</button></div>
          {/if}
          {#if preview.problems.length > 0}
            <p>{t("p.product_roadmap.preview_problems")}</p>
            <ul>{#each preview.problems as p, n (n)}<li>{p}</li>{/each}</ul>
          {/if}
          <div class="row">
            {#if preview.would_publish && preview.changes.length > 0}
              <button class="button" type="button" disabled={busy} onclick={publishNow}>{t("p.product_roadmap.publish_now")}</button>
            {/if}
            <button class="button" type="button" onclick={() => (preview = pendingSet = null)}>{t("p.product_roadmap.cancel")}</button>
          </div>
        </section>
      {/if}
    </section>

    <section class="surface stack" aria-labelledby="gather-h" data-testid="pending">
      <h2 id="gather-h">{t("p.product_roadmap.gather_h")}</h2>
      <p class="small muted">{t("p.product_roadmap.gather_intro")}</p>
      {#if roadmap.published}
        <p data-testid="gather-always">{t("p.product_roadmap.gather_always")}</p>
      {:else}
        <label class="inline"
          ><input type="checkbox" checked={gathering} onchange={(e) => (gatherChosen = e.currentTarget.checked)} disabled={pendingCount(gathered) > 0} />
          {t("p.product_roadmap.gather_on")}</label
        >
      {/if}
      {#if pendingCount(gathered) > 0}
        <p data-testid="pending-count">{t("p.product_roadmap.pending_n", { n: formatInteger(pendingCount(gathered)) })}</p>
        <ul data-testid="pending-lines">
          {#each pendingLines(gathered) as c, n (n)}
            <li>
              <span id={`pending-${n}`}>{changeText(c)}</span>
              {#if c.subject === "removed_item"}
                <button
                  class="button small"
                  type="button"
                  disabled={busy}
                  onclick={() => gather(restoreItem(gathered, c.item ?? ""))}
                  aria-describedby={`pending-${n}`}>{t("p.product_roadmap.put_back")}</button
                >
              {:else if c.subject === "new_item"}
                <!-- The new items are the last lines, in the order they were added. -->
                <button
                  class="button small"
                  type="button"
                  disabled={busy}
                  onclick={() => gather(dropNew(gathered, n - (pendingCount(gathered) - gathered.new.length)))}
                  aria-describedby={`pending-${n}`}>{t("p.product_roadmap.drop_new")}</button
                >
              {/if}
            </li>
          {/each}
        </ul>
        <div class="row">
          <button class="button" type="button" disabled={busy} onclick={() => previewPublish(null)}>{t("p.product_roadmap.pending_preview")}</button>
          <button class="button danger" type="button" disabled={busy} onclick={discard}>{t("p.product_roadmap.pending_discard")}</button>
        </div>
      {/if}
    </section>
  {/if}

  <form class="surface stack" onsubmit={saveRoadmap} aria-labelledby="own-h" novalidate>
    <h2 id="own-h">{roadmap ? t("p.product_roadmap.own_h") : t("p.product_roadmap.make_h")}</h2>
    <label>{t("p.product_roadmap.f_title")} <input bind:value={form.title} maxlength={TITLE_MAX} /></label>
    <label>{roadmap ? t("p.product_roadmap.f_slug") : t("p.product_roadmap.f_slug_new")} <input bind:value={form.slug} maxlength={SLUG_MAX} autocomplete="off" /></label>
    <label>{t("p.product_roadmap.f_vision")} <textarea rows="2" maxlength={TEXT_MAX} bind:value={form.vision}></textarea></label>
    <label>{t("p.product_roadmap.f_service")} <textarea rows="2" maxlength={TEXT_MAX} bind:value={form.service_description}></textarea></label>
    <label
      >{t("p.product_roadmap.f_category")}
      <select bind:value={form.category}>
        <option value="">{t("p.product_roadmap.no_category")}</option>
        {#each categories.filter((c) => c.active || c.pid === roadmap?.category_pid) as c (c.pid)}
          <option value={c.pid}>{shownName(c, i18n.locale)}{c.active ? "" : ` (${t("p.roadmap_categories.is_retired")})`}</option>
        {/each}
      </select></label
    >
    <p class="small muted"><a href={localeHref("/roadmap-categories")}>{t("p.product_roadmap.manage_categories")}</a></p>
    <button class="button" class:primary={!roadmap} type="submit" disabled={busy}>{roadmap ? t("p.product_roadmap.save") : t("p.product_roadmap.make")}</button>
  </form>

  {#if roadmap}
    <section class="stack" aria-labelledby="items-h">
      <h2 id="items-h">{t("p.product_roadmap.items_h")}</h2>
      <p class="small muted" data-testid="placements-say">{t("p.product_roadmap.placements_say")}</p>
      {#if roadmap.items.length === 0}<p class="muted" data-testid="roadmap-no-items">{t("p.product_roadmap.no_items")}</p>{/if}
      {#each groups(shown?.items ?? []) as g (g.placement ?? "none")}
        <section class="surface stack" aria-labelledby={`pl-${g.placement ?? "none"}`} data-testid={`placement-${g.placement ?? "none"}`}>
          <h3 id={`pl-${g.placement ?? "none"}`}>{placementLabel(g.placement)}</h3>
          <ol class="items">
            {#each g.items as i (i.pid)}
              <li>
                <p><strong id={`it-${i.pid}`}>{i.title}</strong> <span class="small muted">{i.public_id}</span></p>
                {#if i.phase}<p class="small">{t("p.product_roadmap.phase_is", { phase: i.phase })}</p>{/if}
                {#if i.tags.length > 0}<p class="small muted">{t("p.product_roadmap.tags_are", { tags: i.tags.join(", ") })}</p>{/if}
                {#if i.description}<p>{i.description}</p>{/if}
                {#if i.expected_outcome}<p class="small">{t("p.product_roadmap.outcome_is", { outcome: i.expected_outcome })}</p>{/if}
                {#if (i.details ?? []).length > 0}
                  <ul class="details" data-testid={`details-${i.pid}`}>
                    {#each i.details ?? [] as d, n (n)}<li style:margin-inline-start={`${d.level * 1.25}rem`}>{d.text}</li>{/each}
                  </ul>
                {/if}
                {#if (i.organization_pids ?? []).length > 0}
                  <p class="small">{t("p.product_roadmap.orgs_are", { orgs: (i.organization_pids ?? []).map(orgName).join(", ") })}</p>
                {/if}
                {#if editing?.pid === i.pid}
                  <RoadmapItemEditor
                    draft={editing.draft}
                    label={t("p.product_roadmap.change_item", { title: i.title })}
                    {busy}
                    onsave={(patch) => saveItem(patch, i)}
                    oncancel={() => (editing = null)}
                  />
                {:else}
                  <div class="row">
                    <button class="button small" type="button" onclick={() => openItem(i)} aria-describedby={`it-${i.pid}`}>{t("p.product_roadmap.change")}</button>
                    <button class="button small" type="button" disabled={busy || !step(shown?.items ?? [], i, -1)} onclick={() => move(i, step(shown!.items, i, -1)!)} aria-describedby={`it-${i.pid}`}>{t("p.product_roadmap.up")}</button>
                    <button class="button small" type="button" disabled={busy || !step(shown?.items ?? [], i, 1)} onclick={() => move(i, step(shown!.items, i, 1)!)} aria-describedby={`it-${i.pid}`}>{t("p.product_roadmap.down")}</button>
                    <label class="inline"
                      >{t("p.product_roadmap.move_to")}
                      <select bind:value={moveTo[i.pid]} aria-describedby={`it-${i.pid}`}>
                        <option value="">{placementLabel(null)}</option>
                        {#each PLACEMENTS as p (p)}<option value={p}>{placementLabel(p)}</option>{/each}
                      </select></label
                    >
                    <button
                      class="button small"
                      type="button"
                      disabled={busy || (moveTo[i.pid] ?? i.placement ?? "") === (i.placement ?? "")}
                      onclick={() => move(i, { placement: (moveTo[i.pid] ?? "") === "" ? null : (moveTo[i.pid] as Placement) })}
                      aria-describedby={`it-${i.pid}`}>{t("p.product_roadmap.move")}</button
                    >
                    <button class="button small danger" type="button" disabled={busy} onclick={() => remove(i)} aria-describedby={`it-${i.pid}`}>{t("p.product_roadmap.remove")}</button>
                  </div>
                {/if}
              </li>
            {/each}
          </ol>
        </section>
      {/each}
    </section>


    <section class="surface stack" aria-labelledby="tr-h" data-testid="translations">
      <h2 id="tr-h">{t("p.product_roadmap.tr_h")}</h2>
      <p class="small muted">{t("p.product_roadmap.tr_intro")}</p>
      {#each [translationSummary([shown?.translations, ...(shown?.items ?? []).map((i) => i.translations)])] as summary (summary.length)}
        {#if summary.length > 0}
          <p class="small" data-testid="tr-summary">
            {summary.map((s) => (s.review > 0 ? t("p.product_roadmap.tr_lang_review", { lang: s.lang, n: formatInteger(s.review) }) : s.lang)).join(" · ")}
          </p>
        {/if}
      {/each}
      <label>{t("p.product_roadmap.tr_lang")} <input bind:value={langTyped} onchange={changeLanguage} maxlength="35" autocomplete="off" /></label>
      {#if langHeld}
        <p class="banner error" role="alert" data-testid="lang-held">{t("p.product_roadmap.lang_held", { lang })}</p>
      {/if}
      {#if trProblems.length > 0}
        <ul class="banner error" role="alert" data-testid="tr-problems">
          {#each trProblems as p, n (n)}<li>{tDynamic(p.key, { field: tDynamic(fieldKey(p.field)) })}</li>{/each}
        </ul>
      {/if}
      {#snippet trFields(record: Record<string, unknown>, key: string, fields: readonly string[], shown: Record<string, { needs_review: boolean }> | undefined)}
        {#each fields as f (f)}
          {#if sourceOf(record, f)}
            <label
              >{tDynamic(fieldKey(f))}
              <span class="small muted">{t("p.product_roadmap.tr_source", { text: sourceOf(record, f) ?? "" })}</span>
              {#if shown?.[f]?.needs_review}<span class="small"> · {t("p.product_roadmap.tr_needs_review")}</span>{/if}
              {#if f === "vision" || f === "service_description" || f === "description" || f === "expected_outcome"}
                <textarea rows="2" bind:value={trInputs[key]![f]}></textarea>
              {:else}
                <input bind:value={trInputs[key]![f]} />
              {/if}
            </label>
          {/if}
        {/each}
      {/snippet}
      {#if trInputs.roadmap}
        <form class="stack" onsubmit={(e) => saveTranslation(e, "roadmap")} novalidate aria-label={t("p.product_roadmap.tr_roadmap_h")}>
          <h3>{t("p.product_roadmap.tr_roadmap_h")}</h3>
          {@render trFields(fieldsOf(shown ?? roadmap), "roadmap", ROADMAP_TRANSLATABLE, (shown ?? roadmap).translations?.[lang])}
          <div><button class="button" type="submit" disabled={busy}>{t("p.product_roadmap.tr_save")}</button></div>
        </form>
      {/if}
      {#each shown?.items ?? [] as i (i.pid)}
        {#if trInputs[i.pid]}
          <details>
            <summary>{t("p.product_roadmap.tr_item", { title: i.title })}</summary>
            <form class="stack" onsubmit={(e) => saveTranslation(e, i.pid)} novalidate aria-label={t("p.product_roadmap.tr_item", { title: i.title })}>
              {@render trFields(fieldsOf(i), i.pid, ITEM_TRANSLATABLE, i.translations?.[lang])}
              <div><button class="button" type="submit" disabled={busy}>{t("p.product_roadmap.tr_save")}</button></div>
            </form>
          </details>
        {/if}
      {/each}
    </section>

    <form class="surface stack" onsubmit={addItem} aria-labelledby="add-h" novalidate>
      <h2 id="add-h">{t("p.product_roadmap.add_h")}</h2>
      <label
        >{t("p.product_roadmap.f_placement")}
        <select bind:value={draftPlacement}>
          {#each PLACEMENTS as p (p)}<option value={p}>{placementLabel(p)}</option>{/each}
          <option value="">{placementLabel(null)}</option>
        </select></label
      >
      {@render itemFields(draft)}
      <button class="button primary" type="submit" disabled={busy}>{t("p.product_roadmap.add")}</button>
    </form>
  {/if}
{/if}

<style>
  .details {
    list-style: disc;
    padding-inline-start: 1.25rem;
  }
  .clashes {
    list-style: none;
    padding: 0;
    display: grid;
    gap: 0.75rem;
  }
  fieldset.orgs {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem 1rem;
  }
  .items {
    padding-inline-start: 1.25rem;
    display: grid;
    gap: 1rem;
  }
  h2 {
    font-size: 1.1rem;
  }
  h3 {
    font-size: 1rem;
  }
  label {
    display: block;
  }
  label.inline {
    display: inline-block;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: end;
  }
</style>
