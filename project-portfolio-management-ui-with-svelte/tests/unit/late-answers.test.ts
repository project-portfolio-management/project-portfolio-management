// AU-181, AU-140: an answer that comes late may not replace a newer one. A component that puts what the service answered on
// the page by hand, in a function that can run again, asks after the wait whether it is still the one that counts (`if
// (!mine()) return`), or leaves it to `resource()`. The failure and the "loading" word are part of the answer.
// Read from every component's syntax tree. A load that runs once, as the page opens, and shares nothing with another load
// has no newer answer to replace, and is let be: the layout makes a new page for another plan or task.
// What it does not see: the answer to a write; a read made inside a function handed to a helper (`act(() => …)`); a value
// passed to another function to be shown; and whether the two things compared are the right ones.
import { readFileSync } from "node:fs";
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

/** The client methods that read: those whose body asks with `GET`. */
const READS = new Set(
  ["ppm", "plans", "capabilities", "tba"].flatMap((module) =>
    readFileSync(`src/lib/api/${module}.ts`, "utf8")
      .split(/\n {2}(?=(?:async )?\w+(?:<[^>]*>)?\()/)
      .filter((method) =>
        /\b(http|this)\s*\.(get|getPage|getWithNext|getText|getBlob|followPages\w*|listPage)\b/.test(
          method,
        ),
      )
      .map((method) => /^(?:async )?(\w+)/.exec(method)?.[1] ?? ""),
  ),
);
/** Writes in name only: the service works something out and keeps nothing. */
const QUESTIONS = ["checkDuplicates"];
for (const q of QUESTIONS) READS.add(q);

const isFunction = (n: Node): boolean =>
  /^(FunctionDeclaration|FunctionExpression|ArrowFunctionExpression)$/.test(
    n.type,
  );
const isCallOf = (n: Node, name: string): boolean =>
  n.type === "CallExpression" && (n.callee as Node).name === name;

/** `node` and what is under it, without the functions in it. */
function* here(node: Node): Generator<Node> {
  yield node;
  for (const child of children(node))
    if (!isFunction(child)) yield* here(child);
}

/** The variable an assignment changes: `x` of `x`, `x.a` and `x[i]`; several for a list. */
function targets(n: Node): string[] {
  if (n.type === "ArrayPattern")
    return (n.elements as Node[]).filter(Boolean).flatMap(targets);
  let e = n;
  while (e.type === "MemberExpression" || e.type === "TSNonNullExpression")
    e = (e.object ?? e.expression) as Node;
  return e.type === "Identifier" ? [String(e.name)] : [];
}

/** Whether a test asks "am I still the one that counts": two values compared, one of them the function's own. */
function asks(
  test: Node,
  operator: "===" | "!==",
  states: Set<string>,
  flags: Set<string>,
  checks: Set<string>,
): boolean {
  // `if (live)` and `if (!live)`, for a flag taken down when the thing asked about has gone.
  const flag = operator === "===" ? test : (test.argument as Node | undefined);
  if (
    flag?.type === "CallExpression" &&
    (operator === "===" || test.operator === "!") &&
    checks.has(String((flag.callee as Node).name))
  )
    return true;
  if (
    flag?.type === "Identifier" &&
    (operator === "===" || test.operator === "!") &&
    flags.has(String(flag.name))
  )
    return true;
  for (const n of walk(test)) {
    if (n.type !== "BinaryExpression" || n.operator !== operator) continue;
    const sides = [n.left as Node, n.right as Node];
    if (
      sides.every((s) => ["Identifier", "MemberExpression"].includes(s.type)) &&
      sides.some((s) =>
        targets(s).some((name) => !states.has(name) && name !== "undefined"),
      )
    )
      return true;
  }
  return false;
}

const leaves = (n: Node): boolean =>
  n.type === "ReturnStatement" ||
  n.type === "ThrowStatement" ||
  n.type === "ContinueStatement" ||
  (n.type === "BlockStatement" && (n.body as Node[]).some(leaves));

/** The functions that put a late answer on the page, each with the first place where it does. */
function late(source: string, root = tree(source)): string[] {
  const states = new Set<string>();
  const flags = new Set<string>();
  const functions = new Map<Node, string>();
  const trackers = new Set<string>();
  for (const n of here(root)) {
    if (n.type !== "VariableDeclarator") continue;
    const init = n.init as Node | null;
    if (init && isCallOf(init, "latestRequest"))
      trackers.add(String((n.id as Node).name));
  }
  for (const n of walk(root)) {
    if (n.type === "VariableDeclarator") {
      const init = n.init as Node | null;
      const id = n.id as Node;
      if (init && isFunction(init)) functions.set(init, String(id.name));
      if (init?.type === "Literal" && init.value === true)
        flags.add(String(id.name));
      if (
        init?.type === "CallExpression" &&
        /^\$state\b/.test(source.slice(init.start, init.end))
      )
        states.add(String(id.name));
    }
    if (n.type === "FunctionDeclaration")
      functions.set(n, String((n.id as Node).name));
    else if (isFunction(n) && !functions.has(n)) functions.set(n, "");
  }

  const isRead = (n: Node): boolean => {
    if (n.type !== "CallExpression") return false;
    const callee = n.callee as Node;
    return callee.type === "MemberExpression"
      ? READS.has(String((callee.property as Node).name)) &&
          (callee.object as Node).type !== "MemberExpression"
      : readers.has(String(callee.name));
  };
  /** The page's own functions that hand back what they read. */
  const readers = new Set<string>();
  for (let grew = true; grew;) {
    grew = false;
    for (const [fn, name] of functions) {
      if (!name || readers.has(name)) continue;
      const body = fn.body as Node;
      const answers =
        body.type !== "BlockStatement"
          ? [body]
          : [...here(body)].filter(
              (n) =>
                n.type === "ReturnStatement" &&
                n.argument &&
                (n.argument as Node).operator !== "void",
            );
      if (answers.length > 0 && [...walk(body)].some(isRead)) {
        readers.add(name);
        grew = true;
      }
    }
  }
  const reads = (n: Node): boolean => [...walk(n)].some(isRead);
  /** `x[id] = answer` and `x = { ...x, [id]: answer }`: added to what is there, under what was asked for. */
  const filed = (n: Node): boolean => {
    const [left, right] = [n.left as Node, n.right as Node];
    if (left.type === "MemberExpression" && left.computed) return true;
    return (
      right.type === "ObjectExpression" &&
      !reads(right) &&
      (right.properties as Node[]).some(
        (p) =>
          p.type === "SpreadElement" &&
          targets(p.argument as Node).join() === targets(left).join(),
      )
    );
  };
  const awaitsRead = (n: Node): boolean =>
    [...here(n)].some((a) => a.type === "AwaitExpression" && reads(a));

  /** Where `fn` changes the page after waiting for a read without asking; and all the state it changes after one. */
  function run(fn: Node, start: boolean) {
    const found: Node[] = [];
    const checks = new Set<string>();
    const changed = new Set<string>();
    const said = new Set<Node>();
    let files = false;
    let waited = start;
    let aside = false; // in a `catch` or `finally`: what is said about the read, not what was read
    const go = (n: Node, late: boolean): boolean => {
      if (isFunction(n)) return late;
      switch (n.type) {
        case "VariableDeclarator": {
          const init = n.init as Node | null;
          if (init?.type === "CallExpression") {
            const callee = init.callee as Node;
            if (
              !late &&
              callee.type === "MemberExpression" &&
              (callee.property as Node).name === "begin" &&
              trackers.has(String((callee.object as Node).name))
            ) {
              checks.add(String((n.id as Node).name));
            }
          }
          return init ? go(init, late) : late;
        }
        case "AwaitExpression":
          late = go(n.argument as Node, late);
          if (reads(n)) return (waited = true);
          return late;
        case "AssignmentExpression": {
          late = go(n.right as Node, late);
          const mine = targets(n.left as Node).filter((t) => states.has(t));
          if (mine.length === 0) return late;
          if (filed(n)) files = true;
          else {
            if (waited && !aside) for (const t of mine) changed.add(t);
            if (late) found.push(n);
            if (!aside) said.add(n);
          }
          return late;
        }
        case "IfStatement": {
          late = go(n.test as Node, late);
          const test = n.test as Node;
          const then = n.consequent as Node;
          const after = go(
            then,
            late && !asks(test, "===", states, flags, checks),
          );
          const other = n.alternate ? go(n.alternate as Node, late) : late;
          if (leaves(then))
            return other && !asks(test, "!==", states, flags, checks);
          return after || other;
        }
        case "TryStatement": {
          const block = n.block as Node;
          const inside = late || awaitsRead(block);
          const end = go(block, late);
          const was = aside;
          aside = true;
          const handler = n.handler as Node | null;
          const caught = handler ? go(handler.body as Node, inside) : false;
          if (n.finalizer) go(n.finalizer as Node, inside);
          aside = was;
          return end || caught;
        }
        default:
          for (const child of children(n)) late = go(child, late);
          return late;
      }
    };
    go(fn.body as Node, start);
    // Where every answer is filed under its own id, a failure is about that id too, not about something since replaced.
    const own =
      files && ![...found].some((n) => said.has(n)) && changed.size === 0;
    return { found: own ? [] : found, changed };
  }

  // What is handed to `.then` and its like runs after the wait.
  const afterwards = new Set<Node>();
  for (const n of walk(root)) {
    if (n.type !== "CallExpression") continue;
    const callee = n.callee as Node;
    if (
      callee.type === "MemberExpression" &&
      /^(then|catch|finally)$/.test(String((callee.property as Node).name)) &&
      reads(callee.object as Node)
    )
      for (const a of n.arguments as Node[])
        if (isFunction(a)) afterwards.add(a);
  }

  // A function runs once when all that names it is, once, in something that runs once as the page opens.
  const within = new Map<Node, Node | "mount" | null>();
  const place = (n: Node, owner: Node | "mount" | null) => {
    within.set(n, owner);
    for (const child of children(n))
      place(
        child,
        isCallOf(n, "onMount") && owner === null && child !== n.callee
          ? "mount"
          : isFunction(n) && owner !== "mount"
            ? n
            : owner,
      );
  };
  place(root, null);
  const once = (fn: Node, seen = new Set<Node>()): boolean => {
    if (within.get(fn) === "mount") return true;
    const name = functions.get(fn);
    if (!name || seen.has(fn)) {
      const owner = within.get(fn);
      return afterwards.has(fn) && !!owner && owner !== "mount" && !seen.has(fn)
        ? once(owner, new Set([...seen, fn]))
        : false;
    }
    const named = [...walk(root)].filter(
      (n) => n.type === "Identifier" && n.name === name && n !== fn.id,
    );
    const owner = named.length === 1 ? within.get(named[0]!) : null;
    return (
      owner === "mount" || (!!owner && once(owner, new Set([...seen, fn])))
    );
  };

  const all = [...functions].map(([fn, name]) => ({
    fn,
    name,
    ...run(fn, afterwards.has(fn)),
  }));
  return all
    .filter(({ fn, found, changed }) => {
      if (found.length === 0) return false;
      const shared = all.some(
        (o) =>
          o.fn !== fn &&
          !once(o.fn) &&
          [...o.changed].some((s) => changed.has(s)),
      );
      return shared || !once(fn);
    })
    .map(
      ({ name, found }) =>
        `line ${lineOf(source, found[0]!.start)}: ${name || "a function"}: ${source.slice(found[0]!.start, found[0]!.end).split("\n")[0]}`,
    );
}

describe("late answers", () => {
  it("no component lets one replace a newer one", { timeout: 60_000 }, () => {
    expect(READS.size).toBeGreaterThan(100);
    const found = svelteFiles().flatMap((file) => {
      const { source, tree } = read(file);
      return late(source, tree).map((m) => `${file} ${m}`);
    });
    expect(found).toEqual([]);
  });

  const page = (script: string) =>
    `<script lang="ts">
      let x = $state(null); let all = $state({}); let busy = $state(false); let error = $state(null);
      let latest = 0;
      ${script}
    </script><button onclick={() => load(1)}>a</button>`;
  const guarded = (body: string) =>
    `async function load(id) { const mine = ++latest; ${body} }`;

  it.each([
    [
      "a shared request check",
      "const reads = latestRequest(); async function load(id) { const current = reads.begin(); const a = await ppm.goals(id); if (!current()) return; x = a; }",
      0,
    ],
    [
      "an unrelated predicate",
      "async function load(id) { const a = await ppm.goals(id); if (!current()) return; x = a; }",
      1,
    ],
    ["a plain load", "async function load(id) { x = await ppm.goals(id); }", 1],
    [
      "a load through a list of reads",
      "async function load(id) { const [a] = await Promise.all([ppm.goals(id)]); x = a; }",
      1,
    ],
    [
      "a callback",
      "const load = (id) => ppm.goals(id).then((v) => (x = v));",
      1,
    ],
    [
      "a read behind the page's own function",
      "async function get(id) { return await ppm.goals(id); } async function load(id) { x = await get(id); }",
      1,
    ],
    [
      "an answer that is asked about",
      guarded(
        "const a = await ppm.goals(id); if (mine !== latest) return; x = a;",
      ),
      0,
    ],
    [
      "one asked about the other way",
      guarded("const a = await ppm.goals(id); if (mine === latest) x = a;"),
      0,
    ],
    [
      "a second read after the question",
      guarded(
        "const a = await ppm.goals(id); if (mine !== latest) return; x = a; x = await ppm.goals(id);",
      ),
      1,
    ],
    [
      "a failure nobody asks about",
      guarded(
        "try { const a = await ppm.goals(id); if (mine !== latest) return; x = a; } catch { error = 1; }",
      ),
      1,
    ],
    [
      "a tracker recreated on every load",
      "async function load(id) { const reads = latestRequest(); const current = reads.begin(); const a = await ppm.goals(id); if (!current()) return; x = a; }",
      1,
    ],
    [
      "a busy word taken down for a newer load",
      guarded(
        "try { const a = await ppm.goals(id); if (mine !== latest) return; x = a; } finally { busy = false; }",
      ),
      1,
    ],
    [
      "a question about something else",
      guarded("const a = await ppm.goals(id); if (a === null) return; x = a;"),
      1,
    ],
    [
      "an answer filed under its id",
      "async function load(id) { const a = await ppm.goals(id); all = { ...all, [id]: a }; }",
      0,
    ],
    [
      "one that forgets what was filed meanwhile",
      "async function load(id) { all = { ...all, [id]: await ppm.goals(id) }; }",
      1,
    ],
    [
      "the answer to a write",
      "async function load(id) { x = await ppm.addGoal(id); }",
      0,
    ],
    [
      "resource()",
      "const x2 = resource(() => ppm.goals(1), 'k'); const load = () => x2.reload();",
      0,
    ],
  ])("in %s sees what it should", (_what, script, count) => {
    expect(late(page(script))).toHaveLength(count);
  });

  it("lets a load be that runs once, unless another load fills the same", () => {
    const once = "onMount(async () => { x = await ppm.goals(1); });";
    const named =
      "async function first() { x = await ppm.goals(1); } onMount(first);";
    const again = guarded(
      "const a = await ppm.goals(id); if (mine !== latest) return; x = a;",
    );
    expect(late(page(`${once} function load() {}`))).toEqual([]);
    expect(late(page(`${named} function load() {}`))).toEqual([]);
    expect(late(page(`${named} ${again}`))).toHaveLength(1);
  });
});
