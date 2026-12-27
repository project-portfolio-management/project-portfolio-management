// A form stays usable while a save is on its way, so what is typed meanwhile is not what was sent (AU-180). A form may empty
// only the boxes that still hold what was sent: `x = rebased(sent, x, "")` (`src/lib/rebase.ts`). This reads every component
// and refuses the old shape: a box of the form set to something fixed once the answer is there.
//
// What counts as a box: a variable that a `bind:` in the markup writes to. What counts as "once the answer is there": after an
// `await` in the same function, or in a function handed to a call (`.then(…)`, `act(…, done)`). A call of a function of the
// component that does only that counts too, and so does one passed by its name (`act(save, reset)`).
//
// A second reading (`after-save.ts`) starts from the writes: what a component does once a request that changes something was answered.
// It refuses a box filled again from the stored record without `rebased`, and a sentence that reads a box for what was saved. An editor,
// a form that a person opens on a record and can close, is refused more: "the same record" does not say that it is the same opening of the
// form, so it closes only `if (opening.done(form))` and is filled again only with `opening.refill` (`src/lib/openings.ts`).
//
// A third reading finds every function that puts a record into a form and asks that it says so: `openings.open(id, form)`.
//
// A box is also one with its own `oninput` or `onchange` that writes the variable it shows, a line of a list, and a snippet's parameter.
//
// What none sees: a form in a `.svelte.ts` module, a component of a form that the parent closes and shows again (`RiskEditForm` and
// `ScoringEstimates` are such, and follow what their page reads), a box whose handler hands the text to another component, a write reached
// through a name that is not a method of an API client, a read for a form opened again that began before the save was stored and ended after
// it, and whether `openings.open` was given the right record.
import { describe, expect, it } from "vitest";
import {
  afterSave,
  asksDone,
  asksSame,
  boxesOf,
  namedFunctions,
  own,
  root,
  unopened,
  writeMethods,
} from "./after-save";
import { lineOf, read, svelteFiles, tree, walk, type Node } from "./svelte-ast";

const FUNCTIONS = [
  "FunctionDeclaration",
  "FunctionExpression",
  "ArrowFunctionExpression",
];
const isFunction = (n: Node) => FUNCTIONS.includes(n.type);

/**
 * Whether a value is an empty form: `""`, `null`, `[]`, `EMPTY`, `emptyForm()`, or an object of these. A field may keep what the box itself
 * holds (`{ note: "", currency: form.currency }`), which is not the same as keeping what was typed in the others.
 */
function empty(node: Node, box: string): boolean {
  switch (node.type) {
    case "Literal":
      return node.value !== true;
    case "Identifier":
      return /^(EMPTY|undefined$)/.test(String(node.name));
    case "ConditionalExpression":
      return (
        empty(node.consequent as Node, box) ||
        empty(node.alternate as Node, box)
      );
    case "CallExpression":
      return /^(empty|blank)/.test(root(node.callee as Node) ?? "");
    case "AssignmentExpression":
      return empty(node.right as Node, box);
    case "ArrayExpression":
      return (node.elements as Node[]).every((e) => empty(e, box));
    case "ObjectExpression":
      if ((node.properties as Node[]).length === 0) return true;
      return (node.properties as Node[]).some((p) =>
        p.type === "SpreadElement"
          ? empty(p.argument as Node, box)
          : empty(p.value as Node, box),
      );
    default:
      return false;
  }
}

/** The boxes set after an answer: the line, the function it is in, and what is set. */
export function emptied(source: string, component = tree(source)): string[] {
  const nodes = [...walk(component)];
  const boxes: Set<string | null> = boxesOf(nodes);
  const named = namedFunctions(nodes);
  const sets = (body: Node): Node[] =>
    [...own(body)].filter(
      (n) =>
        n.type === "AssignmentExpression" &&
        n.operator === "=" &&
        boxes.has(root(n.left as Node)) &&
        !(n.left as Node).type.endsWith("Pattern") &&
        empty(n.right as Node, root(n.left as Node)!),
    );
  const guarded = nodes
    .filter(
      (n) =>
        n.type === "IfStatement" &&
        (asksSame(n.test as Node) || asksDone(n.test as Node)),
    )
    .map((n) => n.consequent as Node);
  const free = (n: Node) =>
    !guarded.some((g) => g.start <= n.start && n.end <= g.end);
  const say = (at: Node, set: Node, by = "") => {
    const inside = [...named]
      .filter(([, f]) => f.start <= at.start && at.end <= f.end)
      .sort(([, a], [, b]) => b.start - a.start)[0];
    const what = source.slice(set.start, set.end).replace(/\s+/g, " ");
    found.push(
      `${lineOf(source, at.start)} ${inside?.[0] ?? "markup"}: ${by}${what}`,
    );
  };
  const found: string[] = [];
  const handed = new Set(
    nodes
      .filter(
        (n) =>
          n.type === "CallExpression" &&
          !["$effect", "onMount"].includes(root(n.callee as Node) ?? ""),
      )
      .flatMap((n) => (n.arguments as Node[]).filter(isFunction)),
  );
  for (const f of nodes.filter(isFunction)) {
    const body = f.body as Node;
    const inside = [...own(body)];
    const first = handed.has(f)
      ? body.start
      : Math.min(
          ...inside
            .filter((n) => n.type === "AwaitExpression")
            .map((n) => n.end),
        );
    for (const n of sets(body)) if (n.start >= first && free(n)) say(n, n);
    for (const n of inside)
      if (n.type === "CallExpression" && n.start >= first && free(n)) {
        const g = named.get(root(n.callee as Node) ?? "");
        if (g && (n.callee as Node).type === "Identifier" && !g.async)
          for (const s of sets(g.body as Node))
            say(n, s, `${String((n.callee as Node).name)}(): `);
      }
  }
  // A function passed by its name: `act(save, reset)`.
  for (const n of nodes) {
    if (n.type !== "CallExpression" || !free(n)) continue;
    if (/^(\$effect|onMount|untrack)$/.test(root(n.callee as Node) ?? ""))
      continue;
    for (const a of n.arguments as Node[]) {
      const g = a.type === "Identifier" ? named.get(String(a.name)) : undefined;
      if (g && !g.async)
        for (const s of sets(g.body as Node))
          say(a, s, `${String(a.name)}(): `);
    }
  }
  return found;
}

/** Where what was chosen is dropped on purpose, and why. An entry that no longer matches anything fails too. */
const ON_PURPOSE: Record<string, string> = {
  "src/routes/director-packs/+page.svelte loadSubs: subscribed = null":
    "the subscriptions could not be read; each tick is saved by itself",
  "src/routes/mspdi-import/+page.svelte choose: rows = []":
    "other files were chosen; their rows take the place of the last ones",
  "src/routes/plans/[pid]/issues/+page.svelte remove: reset(): form = emptyIssueForm()":
    "the issue being edited was removed, so there is nothing to save it to",
  "src/routes/plans/[pid]/leveling/+page.svelte propose: confirmed = false":
    "a new proposal has to be read and confirmed again",
  'src/routes/plans/[pid]/meetings/+page.svelte toggle: minutes = ""':
    "another meeting was opened; the minutes were of the last one",
  'src/routes/plans/[pid]/meetings/+page.svelte toggle: heldOn = ""':
    "another meeting was opened",
  "src/routes/plans/[pid]/meetings/+page.svelte toggle: outcomes = []":
    "another meeting was opened",
  "src/routes/plans/[pid]/roadmap/+page.svelte publishNow: choices = {}":
    "the service refused with new conflicts; a choice was made over the old ones",
  "src/routes/plans/[pid]/template/+page.svelte load: accepted = {}":
    "a new list of changes was read; the ticks were on the old one",
  "src/routes/plans/[pid]/template/+page.svelte load: overwrite = {}":
    "a new list of changes was read; the ticks were on the old one",
};

/** What the third reading finds and is no form filled from a record that a person opens, and why. An entry that no longer matches fails too. */
const NOT_OPENED: Record<string, string> = {
  'src/lib/components/CustomFieldValues.svelte toggle: inputs[key] = { text: "", many: on ? [...cur, option] : cur.filter((o) => o !== option) }':
    "a tick of the person's own; `cur` is what the box holds",
  'src/lib/components/DeescalationTracker.svelte reload: evCriterion = tr.criteria[0]?.pid ?? ""':
    "the first choice of a new record, filled once",
  'src/lib/components/DeescalationTracker.svelte reload: evQuarter = tr.by_quarter.at(-1)?.quarter ?? ""':
    "the first choice of a new record, filled once",
  "src/lib/components/LedgerWrites.svelte readFile: csv = await file.text()":
    "a file of the person's own",
  "src/lib/components/MeetingTasks.svelte markup: rows = Object.values(kept)":
    "follows the page with `rebasedForms`",
  "src/lib/components/MyDayPlanner.svelte markup: dayInput = today":
    "chooses the day to read",
  "src/lib/components/MyDayPlanner.svelte goTo: dayInput = next":
    "chooses the day to read",
  "src/routes/jobs/+page.svelte choose: importFormat = formatOfName(f.name)":
    "a file of the person's own",
  "src/routes/me/timesheet/+page.svelte goTo: weekInput = next":
    "chooses the week to read",
  "src/routes/mspdi-import/+page.svelte choose: rows = read":
    "files of the person's own",
  "src/routes/onboarding-templates/+page.svelte move: rows = next":
    "the person's own order of the lines in the form",
  'src/routes/plans/[pid]/board/+page.svelte load: selectedSprint = sprints[0]?.pid ?? ""':
    "chooses the sprint to read",
  "src/routes/plans/[pid]/board/+page.svelte selectSprint: selectedSprint = value":
    "chooses the sprint to read",
  "src/routes/plans/[pid]/costs/+page.svelte loadBaselines: baselines = answer":
    "the list of versions; `loadBaselines` fills the form itself with `rebasedForm`",
  "src/routes/plans/[pid]/issues/+page.svelte markup: form.status = initialStatus(workflow)":
    "another type was chosen, which does not have the status",
  "src/routes/plans/[pid]/leveling/+page.svelte propose: picked = Object.fromEntries(proposal.moves.map((m) => [m.pid, true]))":
    "a new proposal, with moves of its own",
  "src/routes/plans/[pid]/modules/+page.svelte show: chosen = [...m.modules]":
    "the only form of the page, and its boxes are off while it is saved",
  "src/routes/plans/[pid]/roadmap/+page.svelte changeLanguage: langTyped = next":
    "chooses the language to translate into",
  "src/routes/plans/[pid]/roadmap/+page.svelte take: form = { ...formRead, ...inForm }":
    "`inForm` is what was typed (RE-47)",
  "src/routes/plans/[pid]/roadmap/+page.svelte discard: form = { ...formBase(), ...inForm }":
    "`inForm` is what was typed (RE-47)",
  "src/routes/plans/[pid]/roadmap/+page.svelte reviewAgain: trInputs[key] = fields":
    "puts back what was typed (RE-47)",
};

/** What the second reading finds and is right as it is, and why. An entry that no longer matches anything fails too. */
const KEPT_OR_GONE: Record<string, string> = {
  'src/lib/components/DeescalationTracker.svelte saveLevel: reload(): evCriterion = tr.criteria[0]?.pid ?? ""':
    "only the first read fills it",
  'src/lib/components/DeescalationTracker.svelte saveLevel: reload(): evQuarter = tr.by_quarter.at(-1)?.quarter ?? ""':
    "only the first read fills it",
  'src/lib/components/DeescalationTracker.svelte addCriterion: reload(): evCriterion = tr.criteria[0]?.pid ?? ""':
    "only the first read fills it",
  'src/lib/components/DeescalationTracker.svelte addCriterion: reload(): evQuarter = tr.by_quarter.at(-1)?.quarter ?? ""':
    "only the first read fills it",
  'src/lib/components/DeescalationTracker.svelte saveEvidence: reload(): evCriterion = tr.criteria[0]?.pid ?? ""':
    "only the first read fills it",
  'src/lib/components/DeescalationTracker.svelte saveEvidence: reload(): evQuarter = tr.by_quarter.at(-1)?.quarter ?? ""':
    "only the first read fills it",
  "src/routes/director-packs/+page.svelte toggleSub: subscribed = on ? [...before, a] : before":
    "the list worked out from the ticks as they are when the answer comes",
  "src/routes/plans/[pid]/issue-settings/+page.svelte saveTypes: offered = offered.filter(usable)":
    "what is ticked when the answer comes, without the retired types that the save took off (AU-183)",
  "src/routes/plans/[pid]/modules/+page.svelte send: show(): chosen = [...m.modules]":
    "the boxes are off while the list is saved",
  "src/routes/proposals/+page.svelte saveDraft: openDraft(): draftForm = proposalEditFormOf(read, (m, c) => minorToInput(m, c))":
    "the draft was opened again and its read is still on the way, so there is no form yet",
  "src/lib/components/FeedToken.svelte revoke: shown = null":
    "the address that was withdrawn; nothing is typed there",
  "src/lib/components/IssueWorkflows.svelte submit: draft.issueType = sent.issueType":
    "what the workflow is for cannot be changed once it is registered",
  'src/lib/components/LedgerWrites.svelte draw: loadLines(): codeLine = ""':
    "only when another set of lines is asked for, not after a save",
  "src/routes/approval-processes/+page.svelte retire: editing = null":
    "the process was retired, so it can no longer be changed",
  "src/routes/approval-processes/+page.svelte retire: startFor = null":
    "the process was retired, so it can no longer be started",
  "src/routes/canvases/[pid]/+page.svelte promote: promoting = null":
    "an item is promoted once",
  'src/routes/documents/[pid]/+page.svelte run: load(): text = answer.body ?? ""':
    "`show` asks itself whether anything was typed (AU-179)",
  'src/routes/documents/[pid]/+page.svelte run: load(): summary = answer.change_summary ?? ""':
    "`show` asks itself whether anything was typed (AU-179)",
  "src/routes/jobs/+page.svelte decide: tDynamic(decisionRefusalKey(status))":
    "`status` there is the answer's, not the filter's",
  "src/routes/onboarding-templates/+page.svelte reset: editing = null":
    "the person agreed to go back to the built-in checklist",
  "src/routes/plans/[pid]/change-requests/+page.svelte save: refused(): chosen = null":
    "the request is gone",
  "src/routes/plans/[pid]/change-requests/+page.svelte take: refused(): chosen = null":
    "the request is gone",
  "src/routes/plans/[pid]/change-requests/+page.svelte takeBaseline: refused(): chosen = null":
    "the request is gone",
  "src/routes/plans/[pid]/costs/+page.svelte approve: loadBaselines(): baselines = answer":
    "the list of versions; `loadBaselines` fills the form itself with `rebasedForm`",
  "src/routes/plans/[pid]/critical-path/+page.svelte takeBaseline: loadBaselines(): chosen = variance.baseline?.version ?? null":
    "the version the answer compares with; another choice asks again, and only the latest answer counts",
  "src/routes/plans/[pid]/critical-path/+page.svelte saveEstimate: load(): chosen = variance.baseline?.version ?? null":
    "the version the answer compares with; another choice asks again, and only the latest answer counts",
  "src/routes/plans/[pid]/critical-path/+page.svelte save: load(): chosen = variance.baseline?.version ?? null":
    "the version the answer compares with; another choice asks again, and only the latest answer counts",
  "src/routes/plans/[pid]/handover/+page.svelte run: preview = null":
    "the preview was used, or is of what was asked before; the reason stays",
  "src/routes/plans/[pid]/handover/+page.svelte commit: preview = null":
    "the preview was used, or is of what was asked before; the reason stays",
  "src/routes/plans/[pid]/issues/+page.svelte remove: reset(): editing = null":
    "the issue being edited was removed",
  "src/routes/plans/[pid]/issues/+page.svelte remove: reset(): form = emptyIssueForm()":
    "the issue being edited was removed",
  "src/routes/plans/[pid]/issues/+page.svelte remove: refused(): editing = null":
    "the issue being edited is gone",
  "src/routes/plans/[pid]/issues/+page.svelte remove: refused(): form = emptyIssueForm()":
    "the issue being edited is gone",
  "src/routes/plans/[pid]/leveling/+page.svelte apply: propose(): picked = Object.fromEntries(proposal.moves.map((m) => [m.pid, true]))":
    "a new proposal, with moves of its own",
  "src/routes/plans/[pid]/leveling/+page.svelte apply: propose(): confirmed = false":
    "a new proposal has to be confirmed again",
  'src/routes/plans/[pid]/onboarding/+page.svelte update: status = ""':
    "what the page says, not a form",
  "src/routes/plans/[pid]/roadmap/+page.svelte saveItem: editing = null":
    "asks whether a field of the draft differs from what was accepted (RE-47)",
  "src/routes/plans/[pid]/roadmap/+page.svelte publishNow: preview = pendingSet = null":
    "the edits were published",
  "src/routes/plans/[pid]/roadmap/+page.svelte publishNow: choices = {}":
    "new conflicts; a choice was made over the old ones",
  "src/routes/plans/[pid]/template/+page.svelte apply: load(): accepted = {}":
    "a new list of changes was read",
  "src/routes/plans/[pid]/template/+page.svelte apply: load(): overwrite = {}":
    "a new list of changes was read",
  "src/routes/plans/[pid]/what-if/+page.svelte run: reviewed = null":
    "the preview was used, or is of edits staged before; the reason and the edits stay",
  "src/routes/plans/[pid]/what-if/+page.svelte commit: reviewed = null":
    "the preview was used, or is of edits staged before; the reason and the edits stay",
  "src/routes/scenarios/+page.svelte commit: forgetEvaluation(): comparison = null":
    "an answer on show, of a scenario that is another one now; nothing is typed there",
  "src/routes/scenarios/+page.svelte rollback: forgetEvaluation(): comparison = null":
    "an answer on show, of a scenario that is another one now; nothing is typed there",
  "src/routes/skill-pools/+page.svelte change: editing = null":
    "the pool is gone",
};

// The three that read every page have a minute: on a busy machine the default five seconds are not enough.
describe("a form that was sent", () => {
  it("empties only the boxes that still hold what was sent", () => {
    const seen = new Set<string>();
    const found = svelteFiles().flatMap((file) => {
      const { source, tree: component } = read(file);
      return emptied(source, component).flatMap((f) => {
        const what = `${file} ${f.replace(/^\d+ /, "")}`;
        if (what in ON_PURPOSE) {
          seen.add(what);
          return [];
        }
        return [`${file}:${f}`];
      });
    });
    expect(found).toEqual([]);
    expect(Object.keys(ON_PURPOSE).filter((k) => !seen.has(k))).toEqual([]);
  }, 60_000);

  it("keeps what was typed when its form is filled again or closed", () => {
    const writes = writeMethods();
    const seen = new Set<string>();
    const found = svelteFiles().flatMap((file) => {
      const { source, tree: component } = read(file);
      return afterSave(source, component, writes).flatMap((f) => {
        const what = `${file} ${f.in}: ${f.what}`;
        if (what in KEPT_OR_GONE) {
          seen.add(what);
          return [];
        }
        return [`${file}:${f.line} ${f.in}: ${f.what}`];
      });
    });
    expect(found).toEqual([]);
    expect(Object.keys(KEPT_OR_GONE).filter((k) => !seen.has(k))).toEqual([]);
  }, 60_000);

  it("is known by its opening wherever a record is put into it", () => {
    const writes = writeMethods();
    const seen = new Set<string>();
    const found = svelteFiles().flatMap((file) => {
      const { source, tree: component } = read(file);
      return unopened(source, component, writes).flatMap((f) => {
        const what = `${file} ${f.replace(/^\d+ /, "")}`;
        if (what in NOT_OPENED) {
          seen.add(what);
          return [];
        }
        return [`${file}:${f}`];
      });
    });
    expect(found).toEqual([]);
    expect(Object.keys(NOT_OPENED).filter((k) => !seen.has(k))).toEqual([]);
  }, 60_000);

  const component = (script: string, markup = "<input bind:value={name} />") =>
    emptied(`<script lang="ts">\n${script}\n</script>\n${markup}\n`);

  it.each([
    [
      'async function add() { await save(name); name = ""; }',
      '2 add: name = ""',
    ],
    [
      'async function add() { void act(() => save(name)).then(() => { name = ""; }); }',
      '2 add: name = ""',
    ],
    [
      'function add() { void act(async () => { await save(name); name = ""; }); }',
      '2 add: name = ""',
    ],
    [
      'function reset() { name = ""; }\nasync function add() { await save(name); reset(); }',
      '3 add: reset(): name = ""',
    ],
    [
      'async function add() { if (!(await save(name))) return; name = other = ""; }',
      '2 add: name = other = ""',
    ],
  ])("refuses %s", (script, found) => {
    expect(component(script)).toEqual([found]);
  });

  it.each([
    [
      "async function add() { await save(name); name = undefined; }",
      "2 add: name = undefined",
    ],
    [
      'async function add() { await save(name); name = kept ? name : ""; }',
      '2 add: name = kept ? name : ""',
    ],
    [
      'function reset() { name = ""; }\nfunction add() { act(() => save(name), reset); }',
      '3 add: reset(): name = ""',
    ],
  ])("refuses the other shapes of the same: %s", (script, found) => {
    expect(component(script)).toEqual([found]);
  });

  it("refuses an emptied form, a kept field or not, and an emptied list", () => {
    expect(
      component(
        "async function add() { await save(form); form = { ...emptyForm(), day: form.day }; steps = [blankStep()]; }",
        "<input bind:value={form.name} />{#each steps as step}<input bind:value={step.title} />{/each}",
      ),
    ).toEqual([
      "2 add: form = { ...emptyForm(), day: form.day }",
      "2 add: steps = [blankStep()]",
    ]);
  });

  it.each([
    'async function add() { const sent = name; await save(sent); name = rebased(sent, name, ""); }',
    'async function add() { const sent = name; await save(sent); if (same(sent, name)) name = ""; }',
    'function clear() { name = ""; }',
    "async function open() { const read = await get(); name = read.name; }",
    'async function add() { await save(name); notice = ""; }',
  ])("lets through %s", (script) => {
    expect(component(script)).toEqual([]);
  });

  const later = (
    script: string,
    markup = "<input bind:value={form.name} />",
  ) => {
    const source = `<script lang="ts">\n${script}\n</script>\n${markup}\n`;
    return afterSave(source, tree(source), new Set(["save"])).map(
      (f) => `${f.line} ${f.in} ${f.kind}: ${f.what}`,
    );
  };
  const EDITOR = "{#if editing}<input bind:value={form.name} />{/if}";
  const EDIT =
    "function edit(a) { editing = a.pid; form = formOf(a); }\nfunction cancel() { editing = null; }\n";

  it.each([
    [
      "a refill",
      "async function add() { const now = await api.save(form); form = formOf(now); }",
      undefined,
      "2 add box: form = formOf(now)",
    ],
    [
      "a refill by a read that is waited for",
      "async function load() { form = formOf(await api.get()); }\nasync function add() { await api.save(form); await load(); }",
      undefined,
      "3 add box: load(): form = formOf(await api.get())",
    ],
    [
      "a refill passed by its name",
      "function fill() { form = formOf(stored); }\nfunction add() { void act(() => api.save(form), fill); }",
      undefined,
      "3 add box: fill(): form = formOf(stored)",
    ],
    [
      "a refill where the write is given to a function",
      "async function run(change) { await change(); form = formOf(stored); }\nfunction add() { void run(() => api.save(form)); }",
      undefined,
      "2 run box: form = formOf(stored)",
    ],
    [
      "a form closed",
      "async function add() { await api.save(form); editing = null; }",
      EDITOR,
      "2 add door: editing = null",
    ],
    [
      "a form closed when only its record is asked for",
      "async function add(c) { await api.save(form); if (editing === c.pid) editing = null; }",
      EDITOR,
      "2 add door: editing = null",
    ],
    [
      "a form closed when the record and the text are the same, but not the opening",
      "async function add(c) { const sent = { ...form }; await api.save(sent); if (editing === c.pid && same(sent, form)) editing = null; }",
      EDITOR,
      "2 add door: editing = null",
    ],
    [
      "an editor filled again without asking which opening it is",
      `${EDIT}async function add() { const sent = { ...form }; const now = await api.save(sent); form = rebasedForm(sent, form, formOf(now)); }`,
      EDITOR,
      "4 add box: form = rebasedForm(sent, form, formOf(now))",
    ],
    [
      "a refill that holds the wait",
      "function fill(now) { form = formOf(now); }\nasync function add() { fill(await api.save(form)); }",
      undefined,
      "3 add box: fill(): form = formOf(now)",
    ],
    [
      "a refill in the same statement as the wait",
      "async function add() { form = formOf(await api.save(form)); }",
      undefined,
      "2 add box: form = formOf(await api.save(form))",
    ],
    [
      "a form taken out of a list of open ones",
      "async function add(d) { await api.save(editing[d.pid]); delete editing[d.pid]; }",
      "{#if editing[d.pid] !== undefined}<textarea bind:value={editing[d.pid]}></textarea>{/if}",
      "2 add door: delete editing[d.pid]",
    ],
    [
      "a box of a snippet's parameter",
      "async function add() { await api.save(form); form = formOf(stored); }",
      "{#snippet fields(f)}<input bind:value={f.name} />{/snippet}{@render fields(form)}",
      "2 add box: form = formOf(stored)",
    ],
    [
      "a box with its own handler",
      'async function add(id) { await api.save(rate[id]); rate[id] = ""; }',
      "<input value={rate[id]} oninput={(e) => (rate[id] = e.currentTarget.value)} />",
      '2 add box: rate[id] = ""',
    ],
    [
      "boxes filled by taking a record apart",
      "async function add() { const now = await api.save(name); ({ name, words: [first] } = now); }",
      "<input bind:value={name} /><input bind:value={first} />",
      "2 add box: { name, words: [first] } = now",
    ],
    [
      "a form changed in place",
      "async function add() { const now = await api.save(form); Object.assign(form, now); }",
      undefined,
      "2 add box: Object.assign(form, now)",
    ],
    [
      "a notice that reads the box",
      'async function add() { await api.save(form); notice = t("saved", { name: form.name }); }',
      undefined,
      '2 add read: t("saved", { name: form.name })',
    ],
  ])("refuses %s", (_, script, markup, found) => {
    expect(later(script, markup)).toEqual([found]);
  });

  it.each([
    [
      "a refill that keeps what was typed",
      "async function add() { const sent = { ...form }; const now = await api.save(sent); form = rebasedForm(sent, form, formOf(now)); }",
      undefined,
    ],
    [
      "a form closed when nothing more was typed",
      `${EDIT}async function add() { const opening = openings.sent(form); await api.save(form); if (opening.done(form)) editing = null; }`,
      EDITOR,
    ],
    [
      "one of several open forms closed so",
      "async function add(d) { const opening = openings[d.pid]?.sent(editing[d.pid]); await api.save(editing[d.pid]); if (opening?.done(editing[d.pid])) delete editing[d.pid]; }",
      "{#if editing[d.pid] !== undefined}<textarea bind:value={editing[d.pid]}></textarea>{/if}",
    ],
    [
      "an editor filled again by its opening",
      `${EDIT}async function add() { const opening = openings.sent(form); const now = await api.save(form); form = opening.refill(form, formOf(now)); }`,
      EDITOR,
    ],
    [
      "a box filled only while it is empty",
      "async function add() { await api.save(form); if (!form.name) form.name = first; }",
      undefined,
    ],
    [
      "a read",
      "async function open() { form = formOf(await api.get()); editing = null; }",
      EDITOR,
    ],
    [
      "a notice of what was sent, or that only names a field so",
      'async function add() { const sent = form; await api.save(sent); notice = t("saved", { form: sent.name }); }',
      undefined,
    ],
  ])("lets through %s", (_, script, markup) => {
    expect(later(script, markup)).toEqual([]);
  });

  const opened = (script: string, markup = EDITOR) => {
    const source = `<script lang="ts">\nconst add = () => api.save(form);\n${script}\n</script>\n${markup}\n`;
    return unopened(source, tree(source), new Set(["save"]));
  };

  it.each([
    [
      "from what it is given",
      "function edit(a) { editing = a.pid; form = formOf(a); }",
      undefined,
      "3 edit: form = formOf(a)",
    ],
    [
      "from what it reads",
      "async function edit(p) { const read = await api.get(p); form = formOf(read); }",
      undefined,
      "3 edit: form = formOf(read)",
    ],
    [
      "from what is chosen",
      "const pool = $derived(find(chosen));\nfunction choose() { form = formOf(pool); }",
      undefined,
      "4 choose: form = formOf(pool)",
    ],
    [
      "in the markup, from a line of a list",
      "",
      "{#each list as c}<button onclick={() => (form = formOf(c))}></button>{/each}<input bind:value={form.name} />",
      "5 markup: form = formOf(c)",
    ],
  ])(
    "refuses a form filled %s without an opening",
    (_, script, markup, found) => {
      expect(opened(script, markup)).toEqual([found]);
    },
  );

  it.each([
    "function edit(a) { form = formOf(a); openings.open(a.pid, form); }",
    "function pick(p) { form.plan = p.pid; }",
    "function type(e) { form.name = e.currentTarget.value; }",
    "function drop(i) { form.lines = form.lines.filter((_, j) => j !== i); }",
    "function clear() { form = emptyForm(); }",
  ])("lets through %s", (script) => {
    expect(opened(script)).toEqual([]);
  });

  it("knows the methods that change something", () => {
    const writes = writeMethods();
    for (const name of ["updateProposal", "addGoal", "deleteTask"])
      expect(writes).toContain(name);
    for (const name of ["getProposal", "goals", "listProposals"])
      expect(writes).not.toContain(name);
  });
});
