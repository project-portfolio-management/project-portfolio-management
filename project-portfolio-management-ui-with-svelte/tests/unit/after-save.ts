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

/** A call of a method by its name, on whatever it is: `opening.done(form)`, `openings[id]?.sent(form)`. */
const calls = (n: Node, method: string): boolean => {
  const c = n.callee as Node | undefined;
  return (
    n.type === "CallExpression" &&
    c?.type === "MemberExpression" &&
    !c.computed &&
    (c.property as Node).name === method
  );
};

/** Whether a condition holds only when nothing was typed since: `same(sent, form)`, alone or with `&&`. */
export function asksSame(test: Node): boolean {
  if (test.type === "LogicalExpression" && test.operator === "&&")
    return asksSame(test.left as Node) || asksSame(test.right as Node);
  return test.type === "CallExpression" && root(test.callee as Node) === "same";
}

/** Whether a condition holds only for the opening the save was sent from, with nothing typed since: `opening.done(form)` (`openings.ts`). */
export function asksDone(test: Node): boolean {
  if (test.type === "LogicalExpression" && test.operator === "&&")
    return asksDone(test.left as Node) || asksDone(test.right as Node);
  if (test.type === "ChainExpression") return asksDone(test.expression as Node);
  return calls(test, "done");
}

const callee = (n: Node): string | null =>
  n.type === "CallExpression" && (n.callee as Node).type === "Identifier"
    ? String((n.callee as Node).name)
    : null;

/** The functions a component declares, by name. */
export function namedFunctions(nodes: Node[]): Map<string, Node> {
  const named = new Map<string, Node>();
  for (const n of nodes) {
    if (n.type === "FunctionDeclaration")
      named.set(String((n.id as Node).name), n);
    if (n.type === "VariableDeclarator" && n.init && isFunction(n.init as Node))
      named.set(String((n.id as Node).name), n.init as Node);
  }
  return named;
}

/** What an assignment writes to: `a` in `a.b = 1`, `a` and `b` in `({ a, b } = …)` and `[a, b] = …`. */
export function targets(left: Node): string[] {
  if (left.type === "ObjectPattern")
    return (left.properties as Node[]).flatMap((p) =>
      targets((p.type === "RestElement" ? p.argument : p.value) as Node),
    );
  if (left.type === "ArrayPattern")
    return (left.elements as (Node | null)[]).flatMap((e) =>
      e ? targets(e) : [],
    );
  if (left.type === "AssignmentPattern") return targets(left.left as Node);
  const name = root(left);
  return name ? [name] : [];
}

/** The variables a box without `bind:` writes to: `value={rate[id]} oninput={(e) => (rate[id] = …)}`. */
function typedInto(element: Node, named: Map<string, Node>): string[] {
  const attributes = (element.attributes as Node[] | undefined) ?? [];
  const within = (names: string[]) =>
    attributes
      .filter((a) => a.type === "Attribute" && names.includes(String(a.name)))
      .flatMap((a) => [...walk(a)]);
  const shown = new Set(
    within(["value", "checked"])
      .filter((n) => n.type === "Identifier")
      .map((n) => String(n.name)),
  );
  return within(["oninput", "onchange"])
    .flatMap((n) =>
      n.type === "Identifier" && named.has(String(n.name))
        ? [...walk(named.get(String(n.name))!)]
        : [n],
    )
    .filter((n) => n.type === "AssignmentExpression")
    .flatMap((n) => targets(n.left as Node))
    .filter((name) => shown.has(name));
}

/**
 * The variables that a box in the markup writes to, by a `bind:` or by its own handler. A box of one line of a list is a box of the list, and one
 * of a snippet's parameter is a box of what the snippet is given.
 */
export function boxesOf(nodes: Node[]): Set<string> {
  const boxes = new Set<string>();
  const named = namedFunctions(nodes);
  for (const n of nodes) {
    if (n.type === "BindDirective" && n.name !== "this")
      boxes.add(root(n.expression as Node) ?? "");
    for (const name of typedInto(n, named)) boxes.add(name);
  }
  const parameters = new Map<string, Node[]>();
  for (const n of nodes)
    if (n.type === "SnippetBlock")
      parameters.set(
        String((n.expression as Node).name),
        n.parameters as Node[],
      );
  for (let before = -1; before !== boxes.size;) {
    before = boxes.size;
    for (const n of nodes.filter((x) => x.type === "EachBlock").reverse())
      if (n.context && boxes.has(root(n.context as Node) ?? ""))
        boxes.add(root(n.expression as Node) ?? "");
    for (const n of nodes) {
      if (n.type !== "RenderTag") continue;
      const call = n.expression as Node;
      if (call.type !== "CallExpression") continue;
      parameters
        .get(root(call.callee as Node) ?? "")
        ?.forEach((parameter, i) => {
          const given = (call.arguments as Node[])[i];
          if (given && boxes.has(root(parameter) ?? ""))
            boxes.add(root(given) ?? "");
        });
    }
  }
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

/**
 * The boxes of an editor: a function fills them and says in the same breath which record they are for (`editing = a.pid; form = formOf(a)`), and
 * what says so can be put back to nothing by a person. Such a form can be closed and opened again while its save is on its way.
 */
function editorBoxes(nodes: Node[], boxes: Set<string>): Set<string> {
  const asked = new Set(
    nodes
      .filter((n) => n.type === "IfBlock")
      .flatMap((n) => [...walk(n.test as Node)])
      .filter((n) => n.type === "Identifier")
      .map((n) => String(n.name)),
  );
  const functions = nodes.filter(isFunction);
  const setsIn = (f: Node) =>
    [...own(f.body as Node)].filter(
      (n) => n.type === "AssignmentExpression" && n.operator === "=",
    );
  const plain = (n: Node) =>
    (n.left as Node).type === "Identifier"
      ? String((n.left as Node).name)
      : null;
  const closed = new Set(
    functions
      .filter((f) => !f.async)
      .flatMap(setsIn)
      .filter((n) => nothing(n.right as Node))
      .map(plain),
  );
  const editors = new Set<string>();
  for (const f of functions) {
    // What keeps what was typed does not open a form.
    const all = setsIn(f).filter(
      (n) =>
        !targets(n.left as Node).some(isWord) &&
        ![...walk(n.right as Node)].some(
          (x) =>
            x.type === "CallExpression" &&
            /^(rebase|typedSince$)/.test(root(x.callee as Node) ?? ""),
        ),
    );
    const opens = all.some((n) => {
      const name = plain(n);
      return (
        name !== null &&
        !boxes.has(name) &&
        asked.has(name) &&
        closed.has(name) &&
        !nothing(n.right as Node)
      );
    });
    if (opens)
      for (const name of all.flatMap((n) => targets(n.left as Node)))
        if (boxes.has(name)) editors.add(name);
  }
  return editors;
}

/** What the page says of a save is no form. */
const isWord = (name: string) =>
  /error|problem|notice|denied|busy$/i.test(name);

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
  const editors = editorBoxes(nodes, boxes);
  const named = namedFunctions(nodes);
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

  const under = (asks: (test: Node) => boolean) =>
    nodes
      .filter((n) => n.type === "IfStatement" && asks(n.test as Node))
      .map((n) => n.consequent as Node);
  const guardedBySame = under(asksSame);
  const guarded = under(asksDone);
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
  const inside = (list: Node[], n: Node) =>
    list.some((g) => g.start <= n.start && n.end <= g.end);
  const free = (n: Node) => !inside(guarded, n);
  /** Whether what is typed stays: `rebased`, or for an editor, which may have been opened again, `opening.refill`. */
  const kept = (n: Node, editor: boolean): boolean =>
    [...walk(n)].some(
      (x) =>
        calls(x, "refill") ||
        (!editor &&
          x.type === "CallExpression" &&
          /^(rebase|typedSince$)/.test(root(x.callee as Node) ?? "")),
    );
  const sets = (body: Node): { node: Node; kind: Found["kind"] }[] =>
    [...own(body)].flatMap((n) => {
      if (!free(n)) return [];
      if (n.type === "UnaryExpression" && n.operator === "delete") {
        const name = root(n.argument as Node) ?? "";
        return !isWord(name) &&
          (boxes.has(name) || doors.has(name)) &&
          !inside(guardedBySame, n)
          ? [{ node: n, kind: "door" as const }]
          : [];
      }
      if (
        n.type === "CallExpression" &&
        /^Object\.assign$/.test(
          source.slice((n.callee as Node).start, (n.callee as Node).end),
        )
      ) {
        const [into, ...from] = n.arguments as Node[];
        const name = into ? (root(into) ?? "") : "";
        return boxes.has(name) &&
          !isWord(name) &&
          !from.some((x) => kept(x, editors.has(name)))
          ? [{ node: n, kind: "box" as const }]
          : [];
      }
      if (n.type !== "AssignmentExpression" || n.operator !== "=") return [];
      const left = n.left as Node;
      const names = targets(left).filter((name) => !isWord(name));
      if (
        names.some(
          (name) =>
            boxes.has(name) &&
            !kept(n.right as Node, editors.has(name)) &&
            !wasEmpty(n, name) &&
            (editors.has(name) || !inside(guardedBySame, n)),
        )
      )
        return [{ node: n, kind: "box" as const }];
      if (
        names.some((name) => doors.has(name)) &&
        left.type === "Identifier" &&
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
    // What holds the wait itself runs after it: `fill(await save(form))`.
    const after = (n: Node) => n.start >= from || n.end > from;
    for (const n of own(body))
      if (after(n))
        for (const x of reads(n)) say(x, { node: n, kind: "read" }, "");
    for (const s of sets(body)) if (after(s.node)) say(s.node, s, "");
    for (const n of own(body)) {
      const name = callee(n);
      if (name && after(n) && free(n) && !writing.has(name)) through(n, name);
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

/**
 * The functions that put a record into a form without saying that it was opened: `openings.open(id, form)`. Without it an answer cannot tell
 * the form it was sent from and a later one on the same record. A record is what a function is given, a line of a list, or something
 * `$derived`. Only what a person does counts (a function that waits for nothing), and only in a component that writes. A box worked out from what
 * it holds already is not filled from a record.
 */
export function unopened(
  source: string,
  component: Node,
  writes: Set<string>,
): string[] {
  const nodes = [...walk(component)];
  const writing = (n: Node) => [...writes].some((w) => calls(n, w));
  if (!nodes.some(writing)) return [];
  /** `planPid = p.pid` chooses a record; it does not fill a form from it. */
  const isId = (n: Node) =>
    n.type === "MemberExpression" &&
    /^(pid|id)$/.test(String((n.property as Node).name));
  const boxes = boxesOf(nodes);
  const names = (n: Node) =>
    [...walk(n)]
      .filter((x) => x.type === "Identifier")
      .map((x) => String(x.name));
  const records = nodes.flatMap((n) =>
    n.type === "EachBlock" && n.context
      ? names(n.context as Node)
      : n.type === "VariableDeclarator" &&
          n.init &&
          /^\$derived/.test(source.slice((n.init as Node).start))
        ? targets(n.id as Node)
        : [],
  );
  const named = [...namedFunctions(nodes)];
  const found: string[] = [];
  for (const f of nodes.filter(isFunction)) {
    const inside = [...own(f.body as Node)];
    if (inside.some((n) => calls(n, "open"))) continue;
    // What fills a form after a write is the answer, which `afterSave` reads.
    if ([...walk(f.body as Node)].some((n) => writing(n))) continue;
    const given = new Set([
      ...records,
      ...(f.params as Node[]).flatMap((p) => names(p)),
      ...inside.flatMap((n) =>
        n.type === "VariableDeclarator" ? targets(n.id as Node) : [],
      ),
    ]);
    for (const n of inside) {
      if (n.type !== "AssignmentExpression" || n.operator !== "=") continue;
      const into = targets(n.left as Node);
      const from = names(n.right as Node);
      if (
        !into.some((x) => boxes.has(x) && !isWord(x)) ||
        !from.some((x) => given.has(x)) ||
        from.some(
          (x) =>
            x === "currentTarget" ||
            into.includes(x) ||
            /^(rebase|typedSince$)/.test(x),
        ) ||
        isId(n.right as Node)
      )
        continue;
      found.push(
        `${lineOf(source, n.start)} ${named.find(([, g]) => g === f)?.[0] ?? "markup"}: ${source.slice(n.start, n.end).replace(/\s+/g, " ")}`,
      );
    }
  }
  return found;
}
