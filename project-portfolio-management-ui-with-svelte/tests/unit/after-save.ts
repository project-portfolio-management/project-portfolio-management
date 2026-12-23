// What a component does to its forms once a write has been answered (AU-180), read from its syntax tree. Used by
// `emptied-forms.test.ts`.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { children, lineOf, walk, type Node } from "./svelte-ast";

const API = "src/lib/api";

/** The API clients' methods that change something: their request is not a GET. A preview is one of them, as it is a POST. */
export function writeMethods(): Set<string> {
  const names = new Set<string>();
  for (const file of readdirSync(API).filter((f) => f.endsWith(".ts"))) {
    const parts = readFileSync(join(API, file), "utf8").split(
      /^ {2}(?:async )?(\w+)(?:<[^>]*>)?\(/m,
    );
    for (let i = 1; i < parts.length; i += 2)
      if (/\.(post|put|patch|delete)(<[^(]*>)?\(/.test(parts[i + 1]!))
        names.add(parts[i]!);
  }
  return names;
}

const isFunction = (n: Node) =>
  [
    "FunctionDeclaration",
    "FunctionExpression",
    "ArrowFunctionExpression",
  ].includes(n.type);

/** `node` and what is under it, but not what is inside another function. */
export function* own(node: Node): Generator<Node> {
  yield node;
  for (const child of children(node)) if (!isFunction(child)) yield* own(child);
}

/** The variable a place is in: `form` for `form.name`, `why` for `why[id]`. */
export function root(node: Node): string | null {
  let at = node;
  while (
    at.type === "MemberExpression" ||
    at.type === "TSNonNullExpression" ||
    at.type === "TSAsExpression" ||
    at.type === "ChainExpression"
  )
    at = (at.object ?? at.expression) as Node;
  return at.type === "Identifier" ? String(at.name) : null;
}

/** Whether a condition holds only when nothing was typed since: `same(sent, form)`, alone or with `&&`. */
export function asksSame(test: Node): boolean {
  if (test.type === "LogicalExpression" && test.operator === "&&")
    return asksSame(test.left as Node) || asksSame(test.right as Node);
  return test.type === "CallExpression" && root(test.callee as Node) === "same";
}

const callee = (n: Node): string | null =>
  n.type === "CallExpression" && (n.callee as Node).type === "Identifier"
    ? String((n.callee as Node).name)
    : null;

/** The variables that a `bind:` in the markup writes to; a box of one line of a list is a box of the list. */
function boxesOf(nodes: Node[]): Set<string> {
  const boxes = new Set<string>();
  for (const n of nodes)
    if (n.type === "BindDirective" && n.name !== "this")
      boxes.add(root(n.expression as Node) ?? "");
  for (const n of nodes.filter((x) => x.type === "EachBlock").reverse())
    if (n.context && boxes.has(root(n.context as Node) ?? ""))
      boxes.add(root(n.expression as Node) ?? "");
  return boxes;
}

const isBox = (n: Node) =>
  n.type === "BindDirective" ||
  n.type === "RenderTag" ||
  (n.type === "RegularElement" &&
    ["input", "textarea", "select"].includes(String(n.name)));

/** The variables whose `{#if}` or `{#key}` holds a box: setting one to nothing closes that form. */
function doorsOf(nodes: Node[], boxes: Set<string>): Set<string> {
  const doors = new Set<string>();
  for (const n of nodes) {
    if (n.type !== "IfBlock") continue;
    const holds = [n.consequent, n.alternate].some(
      (part) => part && [...walk(part as Node)].some(isBox),
    );
    if (!holds) continue;
    for (const x of walk(n.test as Node))
      if (x.type === "Identifier" && !boxes.has(String(x.name)))
        doors.add(String(x.name));
  }
  return doors;
}

const nothing = (n: Node): boolean =>
  (n.type === "Literal" &&
    (n.value === null || n.value === "" || n.value === false)) ||
  (n.type === "Identifier" && n.name === "undefined") ||
  (n.type === "AssignmentExpression" && nothing(n.right as Node));

export interface Found {
  line: number;
  /** The function it is in. */
  in: string;
  what: string;
  /** A box filled, a form closed, or a box read for what the page says of the save. */
  kind: "box" | "door" | "read";
}

/** The boxes filled and the forms closed after a write was answered, with nothing that asks what was typed meanwhile. */
export function afterSave(
  source: string,
  component: Node,
  writes: Set<string>,
): Found[] {
  const nodes = [...walk(component)];
  const boxes = boxesOf(nodes);
  const doors = doorsOf(nodes, boxes);
  const named = new Map<string, Node>();
  for (const n of nodes) {
    if (n.type === "FunctionDeclaration")
      named.set(String((n.id as Node).name), n);
    if (n.type === "VariableDeclarator" && n.init && isFunction(n.init as Node))
      named.set(String((n.id as Node).name), n.init as Node);
  }
  const given = new Set(
    [...named.values()].flatMap((f) =>
      (f.params as Node[]).flatMap((p) =>
        p.type === "Identifier" ? [String(p.name)] : [],
      ),
    ),
  );
  // A function of the component that writes, or calls one that does, is a write itself.
  const isWrite = (n: Node): boolean => {
    if (n.type !== "CallExpression") return false;
    const c = n.callee as Node;
    if (c.type === "MemberExpression")
      return writes.has(String((c.property as Node).name));
    // `run(change)` that calls the `change` it was given: what it is given is a write.
    return writing.has(callee(n) ?? "") || given.has(callee(n) ?? "");
  };
  const writing = new Set<string>();
  for (let before = -1; before !== writing.size;) {
    before = writing.size;
    for (const [name, f] of named)
      if ([...walk(f.body as Node)].some(isWrite)) writing.add(name);
  }
  const hasWrite = (n: Node) => [...walk(n)].some(isWrite);

  const guarded = nodes
    .filter((n) => n.type === "IfStatement" && asksSame(n.test as Node))
    .map((n) => n.consequent as Node);
  /** `if (!pick) pick = …`: what is filled was empty. */
  const wasEmpty = (n: Node, name: string) =>
    nodes.some(
      (x) =>
        x.type === "IfStatement" &&
        (x.consequent as Node).start <= n.start &&
        n.end <= (x.consequent as Node).end &&
        [...walk(x.test as Node)].some(
          (y) =>
            y.type === "UnaryExpression" &&
            y.operator === "!" &&
            root(y.argument as Node) === name,
        ),
    );
  const free = (n: Node) =>
    !guarded.some((g) => g.start <= n.start && n.end <= g.end);
  const kept = (n: Node): boolean =>
    [...walk(n)].some(
      (x) =>
        x.type === "CallExpression" &&
        /^rebase/.test(root(x.callee as Node) ?? ""),
    );
  const sets = (body: Node): { node: Node; kind: Found["kind"] }[] =>
    [...own(body)].flatMap((n) => {
      if (n.type !== "AssignmentExpression" || n.operator !== "=" || !free(n))
        return [];
      const left = n.left as Node;
      const name = root(left);
      // What the page says of the save is no form.
      if (/error|problem|notice|denied|busy$/i.test(name ?? "")) return [];
      if (
        name &&
        boxes.has(name) &&
        !kept(n.right as Node) &&
        !wasEmpty(n, name)
      )
        return [{ node: n, kind: "box" as const }];
      if (
        name &&
        left.type === "Identifier" &&
        doors.has(name) &&
        nothing(n.right as Node)
      )
        return [{ node: n, kind: "door" as const }];
      return [];
    });

  const found: Found[] = [];
  const seen = new Set<string>();
  const say = (
    at: Node,
    set: { node: Node; kind: Found["kind"] },
    by: string,
  ) => {
    const within = [...named]
      .filter(([, f]) => f.start <= at.start && at.end <= f.end)
      .sort(([, a], [, b]) => b.start - a.start)[0];
    const f: Found = {
      line: lineOf(source, at.start),
      in: within?.[0] ?? "markup",
      what:
        by + source.slice(set.node.start, set.node.end).replace(/\s+/g, " "),
      kind: set.kind,
    };
    const key = `${f.line} ${f.what}`;
    if (!seen.has(key)) found.push(f);
    seen.add(key);
  };
  /** What a function of the component sets, by itself or through the others it calls. */
  const through = (at: Node, name: string) => {
    if (free(at)) for (const s of setsOf(name, [])) say(at, s, `${name}(): `);
  };
  const setsOf = (
    name: string,
    path: string[],
  ): { node: Node; kind: Found["kind"] }[] => {
    const f = named.get(name);
    if (!f || path.includes(name)) return [];
    return [
      // A page that is read again puts its parts away by itself; what counts as closing is what the save does.
      ...sets(f.body as Node).filter((s) => s.kind === "box" || !f.async),
      ...[...own(f.body as Node)].flatMap((n) => {
        const next = callee(n);
        return next && free(n) && !writing.has(next)
          ? setsOf(next, [...path, name])
          : [];
      }),
    ];
  };

  /** The boxes a sentence of the page reads: `t("added", { name })` once the answer is there. */
  const reads = (n: Node): Node[] => {
    if (!["t", "tn", "tDynamic"].includes(callee(n) ?? "")) return [];
    const inside = [...walk(n)];
    const names = new Set(
      inside.flatMap((x) =>
        x.type === "MemberExpression" && !x.computed
          ? [x.property as Node]
          : x.type === "Property" && !x.computed && !x.shorthand
            ? [x.key as Node]
            : [],
      ),
    );
    return inside.filter(
      (x) =>
        x.type === "Identifier" && boxes.has(String(x.name)) && !names.has(x),
    );
  };

  const answered = (body: Node, from: number) => {
    for (const n of own(body))
      if (n.start >= from)
        for (const x of reads(n)) say(x, { node: n, kind: "read" }, "");
    for (const s of sets(body)) if (s.node.start >= from) say(s.node, s, "");
    for (const n of own(body)) {
      const name = callee(n);
      if (name && n.start >= from && free(n) && !writing.has(name))
        through(n, name);
    }
  };
  for (const f of nodes.filter(isFunction)) {
    const waits = [...own(f.body as Node)].filter(
      (n) => n.type === "AwaitExpression" && hasWrite(n.argument as Node),
    );
    if (waits.length > 0)
      answered(f.body as Node, Math.min(...waits.map((n) => n.end)));
  }
  // `write().then(done)`, `act(() => write(), done)`: a function given beside or after a write.
  for (const n of nodes) {
    if (n.type !== "CallExpression") continue;
    const args = n.arguments as Node[];
    const c = n.callee as Node;
    const chained = c.type === "MemberExpression" && hasWrite(c.object as Node);
    args.forEach((a, i) => {
      const beside = args.some((b, j) => j !== i && hasWrite(b));
      if (!chained && !beside) return;
      if (isFunction(a) && !hasWrite(a)) answered(a.body as Node, 0);
      if (a.type === "Identifier" && !writing.has(String(a.name)))
        through(a, String(a.name));
    });
  }
  return found.sort((a, b) => a.line - b.line);
}
