// AU-145: a page never prints a stored code ("approved_with_conditions", "g2_definition", "went_well") where a person reads.
// The word comes from the catalogue, through `enumLabel` or a view module, in the reader's language. Read from every
// component's syntax tree: the text of the page, the attributes a screen reader says, the values given to a sentence, and
// the columns of a table. What it does not see: a code under a name that is not in the list below; one copied into a
// variable first; the keys of an object that is looped over; and a code inside the English the service writes.
import { describe, expect, it } from "vitest";
import { lineOf, read, svelteFiles, tree, walk, type Node } from "./svelte-ast";

/** The names under which the service sends one of a closed set of codes. */
const CODES = new Set(
  (
    "status kind category decision gate stage next_gate contour booking recommendation reviewer_scope action_kind " +
    "trigger_kind subject_kind from_status to_status direction cadence preset calendar group_by confidence outcome event " +
    "rule ring scheme band severity collection grain majority action"
  ).split(" "),
);

/** Where one of those names holds something else, and why it may be shown as it is. */
const OWN_WORDS: Record<string, string> = {
  "src/routes/auditor/+page.svelte action":
    "an action this version has no words for",
  "src/routes/plans/[pid]/buffers/+page.svelte action": "what a person wrote",
  "src/lib/components/MeetingTasks.svelte outcome": "the number of a line",
  "src/lib/components/PasteTasks.svelte status": "built by the page",
  "src/routes/calendar/+page.svelte kind": "built by the page",
  "src/routes/calendar/+page.svelte status": "built by the page",
  "src/routes/capacity-commitments/+page.svelte outcome": "built by the view",
  "src/routes/capacity-heatmap/+page.svelte status": "built by the view",
  "src/routes/exceptions/+page.svelte decision": "what a person wrote",
};

const SAID = /^(aria-label|title|alt|placeholder|label|description|caption)$/;
const name = (n: Node | undefined): string => String(n?.name ?? n?.value ?? "");

/** The codes an expression shows as they are: `x.status`, a branch of a choice, or one inside a template or a join. */
function bare(n: Node | undefined): string[] {
  if (!n) return [];
  switch (n.type) {
    case "MemberExpression":
      return !n.computed && CODES.has(name(n.property as Node))
        ? [name(n.property as Node)]
        : [];
    case "ChainExpression":
    case "TSNonNullExpression":
    case "TSAsExpression":
      return bare(n.expression as Node);
    case "ConditionalExpression":
      return [...bare(n.consequent as Node), ...bare(n.alternate as Node)];
    case "LogicalExpression":
    case "BinaryExpression":
      return n.type === "LogicalExpression" || n.operator === "+"
        ? [
            ...(n.operator === "&&" ? [] : bare(n.left as Node)),
            ...bare(n.right as Node),
          ]
        : [];
    case "TemplateLiteral":
      return (n.expressions as Node[]).flatMap(bare);
    case "ArrowFunctionExpression": {
      const body = n.body as Node;
      if (body.type !== "BlockStatement") return bare(body);
      return [...walk(body)]
        .filter((x) => x.type === "ReturnStatement")
        .flatMap((x) => bare(x.argument as Node));
    }
    case "CallExpression": {
      const callee = n.callee as Node;
      if (callee.type === "Identifier")
        return callee.name === "String" ? bare((n.arguments as Node[])[0]) : [];
      if (callee.type !== "MemberExpression") return [];
      const method = name(callee.property as Node);
      // A stored record as it is, every field name in it a code.
      if (method === "stringify") return ["a whole record"];
      if (method === "map") return bare((n.arguments as Node[])[0]);
      return /^(replace|replaceAll|join|toUpperCase|toLowerCase|trim)$/.test(
        method,
      )
        ? bare(callee.object as Node)
        : [];
    }
    default:
      return [];
  }
}

/** Every stored code shown as it is: its line and its name. */
function shown(source: string, root = tree(source)): [number, string][] {
  const silent = new Set<Node>();
  for (const n of walk(root))
    if (
      /^(Attribute|StyleDirective|ClassDirective|BindDirective)$/.test(
        n.type,
      ) &&
      !SAID.test(name(n))
    )
      for (const inner of walk(n)) silent.add(inner);
  const found: [number, string][] = [];
  const add = (n: Node, codes: string[]) => {
    for (const code of codes) found.push([lineOf(source, n.start), code]);
  };
  for (const n of walk(root)) {
    if (n.type === "ExpressionTag" && !silent.has(n))
      add(n, bare(n.expression as Node));
    if (
      n.type === "CallExpression" &&
      /^(t|tn|tDynamic)$/.test(name(n.callee as Node))
    )
      for (const arg of n.arguments as Node[])
        if (arg.type === "ObjectExpression")
          for (const p of arg.properties as Node[])
            add(n, bare(p.value as Node));
    if (n.type === "ObjectExpression") {
      const of = (key: string) =>
        (n.properties as Node[]).find((p) => name(p.key as Node) === key)
          ?.value as Node | undefined;
      if (!of("id") || !of("header")) continue;
      const id = name(of("id"));
      if (of("format")) continue;
      if (of("accessor")) add(n, bare(of("accessor")));
      else if (CODES.has(id)) add(n, [id]);
    }
  }
  return found;
}

describe("stored codes", () => {
  it("no component shows one", { timeout: 60_000 }, () => {
    const excused = new Set<string>();
    const found = svelteFiles().flatMap((file) => {
      const { source, tree } = read(file);
      return shown(source, tree)
        .filter(([, code]) => {
          const key = `${file} ${code}`;
          if (key in OWN_WORDS) excused.add(key);
          return !(key in OWN_WORDS);
        })
        .map(([line, code]) => `${file}:${line} ${code}`);
    });
    expect([...new Set(found)]).toEqual([]);
    // An exception that is no longer needed is taken out.
    expect([...excused].sort()).toEqual(Object.keys(OWN_WORDS).sort());
  });

  it.each([
    ["<b>{r.status}</b>", ["status"]],
    ["<b>{r.contour.replace('_', ' ')}</b>", ["contour"]],
    ["<b>{r.gate ?? '—'}: {a ? r.decision : ''}</b>", ["gate", "decision"]],
    ["<b aria-label={r.kind}></b>", ["kind"]],
    ["<b class={r.kind} data-kind={r.kind}></b>", []],
    ["<b>{t('a', { s: r.status })}</b>", ["status"]],
    ["<b>{t('a', { s: r.majority ?? t('b') })}</b>", ["majority"]],
    ["<b>{enumLabel('risk_status', r.status)}</b>", []],
    ["<b>{r.action}</b>", ["action"]],
    ["<b>{JSON.stringify(r.detail)}</b>", ["a whole record"]],
    ["<b>{r.status === 'open' ? t('a') : t('b')}</b>", []],
    ["<script>const c = [{ id: 'status', header: 'S' }];</script>", ["status"]],
    [
      "<script>const c = [{ id: 'x', header: 'S', accessor: (r) => r.kind }];</script>",
      ["kind"],
    ],
    [
      "<script>const c = [{ id: 'status', header: 'S', format: word }];</script>",
      [],
    ],
  ])("reads %s", (source, codes) => {
    expect(shown(source).map(([, code]) => code)).toEqual(codes);
  });
});
