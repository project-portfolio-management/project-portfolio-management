// A form stays usable while a save is on its way, so what is typed meanwhile is not what was sent (AU-180). A form may empty
// only the boxes that still hold what was sent: `x = rebased(sent, x, "")` (`src/lib/rebase.ts`). This reads every component
// and refuses the old shape: a box of the form set to something fixed once the answer is there.
//
// What counts as a box: a variable that a `bind:` in the markup writes to. What counts as "once the answer is there": after an
// `await` in the same function, or in a function handed to a call (`.then(…)`, `act(…, done)`). A call of a function of the
// component that does only that counts too.
import { describe, expect, it } from "vitest";
import {
  children,
  lineOf,
  read,
  svelteFiles,
  tree,
  walk,
  type Node,
} from "./svelte-ast";

const FUNCTIONS = [
  "FunctionDeclaration",
  "FunctionExpression",
  "ArrowFunctionExpression",
];
const isFunction = (n: Node) => FUNCTIONS.includes(n.type);

/** `node` and what is under it, but not what is inside another function. */
function* own(node: Node): Generator<Node> {
  yield node;
  for (const child of children(node)) if (!isFunction(child)) yield* own(child);
}

/** The variable a place is in: `form` for `form.name`, `why` for `why[id]`. */
function root(node: Node): string | null {
  let at = node;
  while (at.type === "MemberExpression") at = at.object as Node;
  return at.type === "Identifier" ? String(at.name) : null;
}

/**
 * Whether a value is an empty form: `""`, `null`, `[]`, `EMPTY`, `emptyForm()`, or an object of these. A field may keep what the box itself
 * holds (`{ note: "", currency: form.currency }`), which is not the same as keeping what was typed in the others.
 */
function empty(node: Node, box: string): boolean {
  switch (node.type) {
    case "Literal":
      return node.value !== true;
    case "Identifier":
      return /^EMPTY/.test(String(node.name));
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

/** Whether a condition holds only when nothing was typed since: `same(sent, form)`, alone or with `&&`. */
function asksSame(test: Node): boolean {
  if (test.type === "LogicalExpression" && test.operator === "&&")
    return asksSame(test.left as Node) || asksSame(test.right as Node);
  return test.type === "CallExpression" && root(test.callee as Node) === "same";
}

/** The boxes set after an answer: the line, the function it is in, and what is set. */
export function emptied(source: string, component = tree(source)): string[] {
  const nodes = [...walk(component)];
  const boxes = new Set(
    nodes
      .filter((n) => n.type === "BindDirective" && n.name !== "this")
      .map((n) => root(n.expression as Node)),
  );
  // A box of one line of a list (`{#each steps as step}`, `bind:value={step.title}`) is a box of the list.
  for (const n of nodes.filter((x) => x.type === "EachBlock").reverse())
    if (n.context && boxes.has(root(n.context as Node)))
      boxes.add(root(n.expression as Node));
  const named = new Map<string, Node>();
  for (const n of nodes) {
    if (n.type === "FunctionDeclaration")
      named.set(String((n.id as Node).name), n);
    if (n.type === "VariableDeclarator" && n.init && isFunction(n.init as Node))
      named.set(String((n.id as Node).name), n.init as Node);
  }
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
    .filter((n) => n.type === "IfStatement" && asksSame(n.test as Node))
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
  return found;
}

/** Where what was chosen is dropped on purpose, and why. An entry that no longer matches anything fails too. */
const ON_PURPOSE: Record<string, string> = {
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
  });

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
});
