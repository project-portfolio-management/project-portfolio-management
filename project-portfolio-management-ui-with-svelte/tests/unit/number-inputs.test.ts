// AU-163: Svelte binds a number box to a number, and to `null` once it is emptied; never to text. A page that asks
// whether it is `""`, trims it, or takes it for true or false is wrong for an emptied box, for a typed one, or for 0.
// Nor may one that can be empty be made a number (`Number(null)` is 0) or be handed to the service's client as it stands.
// Read from every component's syntax tree. What it does not see: a value copied into another variable or handed to a helper
// first, a client handed down under a name other than `ppm`, and a `required` box sent by something other than its form.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  attribute,
  lineOf,
  read,
  svelteFiles,
  textValue,
  tree,
  walk,
  type Node,
} from "./svelte-ast";

/** The text of an expression, without the parts that do not change what it names. */
const name = (source: string, n: Node): string => {
  let e = n;
  while (
    ["TSNonNullExpression", "TSAsExpression", "ChainExpression"].includes(
      e.type,
    )
  )
    e = e.expression as Node;
  return source
    .slice(e.start, e.end)
    .replace(/\s|[!?](?=[.[])/g, "")
    .replace(/\[[^\]]*\]/g, "[]"); // a record of boxes: whichever key it is read by
};

/** The expressions bound to a `type="number"` box, by their text, and whether none of them can be empty when its form is sent. */
function numberBound(source: string, root: Node): Map<string, boolean> {
  const out = new Map<string, boolean>();
  // A form the browser does not check may send a `required` box empty.
  const unchecked = new Set<Node>();
  for (const n of walk(root))
    if (n.name === "form" && n.attributes && attribute(n, "novalidate"))
      for (const inside of walk(n)) unchecked.add(inside);
  for (const n of walk(root)) {
    if (n.type !== "RegularElement" || n.name !== "input") continue;
    if (textValue(attribute(n, "type")) !== "number") continue;
    const bound = (n.attributes as Node[]).find(
      (a) => a.type === "BindDirective" && a.name === "value",
    );
    if (!bound) continue;
    const key = name(source, bound.expression as Node);
    const required =
      attribute(n, "required")?.value === true && !unchecked.has(n);
    out.set(key, required && (out.get(key) ?? true));
  }
  return out;
}

const isBlankText = (n: Node): boolean =>
  n.type === "Literal" && n.value === "";

/** The variables that hold a client of the service: made by `withFetch()`, or the prop `ppm` a page hands down. */
function clients(root: Node): Set<string> {
  const out = new Set(["ppm"]);
  for (const n of walk(root)) {
    if (n.type !== "VariableDeclarator") continue;
    const made = (n.init as Node | null)?.callee as Node | undefined;
    if ((made?.property as Node | undefined)?.name === "withFetch")
      out.add(String((n.id as Node).name));
  }
  return out;
}

/** The values an argument hands over as they stand: itself, and the fields of an object or the items of a list. */
function handedOver(n: Node | null): Node[] {
  switch (n?.type) {
    case "ObjectExpression":
      return (n.properties as Node[]).flatMap((p) =>
        handedOver((p.value ?? p.argument) as Node),
      );
    case "ArrayExpression":
      return (n.elements as (Node | null)[]).flatMap(handedOver);
    case "ConditionalExpression":
      return [n.consequent, n.alternate].flatMap((e) => handedOver(e as Node));
    default:
      return n ? [n] : [];
  }
}

/**
 * Where a number box's value is read as if it were text, or as true or false; and where a box that may be empty is made a
 * number (`Number(null)` is 0) or handed to the service's client as it stands (an emptied one is `null`).
 */
function misread(source: string, root = tree(source)): string[] {
  const bound = numberBound(source, root);
  if (bound.size === 0) return [];
  const is = (n: unknown): boolean => !!n && bound.has(name(source, n as Node));
  const client = clients(root);
  const mayBeEmpty = (n: Node) => bound.get(name(source, n)) === false;
  const found: string[] = [];
  const say = (n: Node, what: string) =>
    found.push(
      `line ${lineOf(source, n.start)}: ${what}: ${source.slice(n.start, n.end).split("\n")[0]}`,
    );
  for (const n of walk(root)) {
    switch (n.type) {
      case "BinaryExpression": {
        const [l, r] = [n.left as Node, n.right as Node];
        if ((is(l) && isBlankText(r)) || (is(r) && isBlankText(l)))
          say(n, "compared with empty text");
        break;
      }
      case "MemberExpression":
        // `toFixed` and the like are a number's own; everything a page would want of text is not.
        if (
          is(n.object) &&
          /^(trim|length|replace|match|split|slice)$/.test(
            String((n.property as Node).name),
          )
        )
          say(n, "read as text");
        break;
      case "LogicalExpression":
        if (
          n.operator !== "??" &&
          (is(n.left) || (n.operator === "&&" && is(n.right)))
        )
          say(n, "taken for true or false");
        break;
      case "CallExpression": {
        const callee = n.callee as Node;
        const args = n.arguments as Node[];
        if (callee.name === "Number" && args[0] && mayBeEmpty(args[0]))
          say(n, "an empty box made 0");
        if (
          callee.type === "MemberExpression" &&
          client.has(String((callee.object as Node).name)) &&
          args.flatMap(handedOver).some(mayBeEmpty)
        )
          say(n, "sent as it stands");
        break;
      }
      case "UnaryExpression":
        if (n.operator === "!" && is(n.argument))
          say(n, "taken for true or false");
        break;
      case "ConditionalExpression":
      case "IfStatement":
      case "IfBlock":
        if (is(n.test)) say(n, "taken for true or false");
        break;
    }
  }
  return found;
}

describe("number boxes", () => {
  it(
    "no component reads one as text, or as true or false, or sends an empty one",
    { timeout: 60_000 },
    () => {
      let boxes = 0;
      const found = svelteFiles().flatMap((file) => {
        if (!readFileSync(file, "utf8").includes('type="number"')) return [];
        const { source, tree } = read(file);
        boxes += numberBound(source, tree).size;
        return misread(source, tree).map((m) => `${file} ${m}`);
      });
      expect(boxes).toBeGreaterThan(60);
      expect(found).toEqual([]);
    },
  );

  it.each([
    ["{x === ''}", 1],
    ["{'' !== x}", 1],
    ["{x.trim()}", 1],
    ["{x?.length}", 1],
    ["{x ? 1 : 2}", 1],
    ["{!x}", 1],
    ["{x || 5}", 1],
    ["{y && x}", 1],
    ["{#if x}a{/if}", 1],
    ["{x ?? 5}", 0],
    ["{x === null}", 0],
    ["{y === ''}", 0],
    ["{Number(x)}", 1],
    ["{Number(y)}", 0],
    ["{ppm.save(pid, x)}", 1],
    ["{ppm.save({ a: { x } })}", 1],
    ["{ppm.save({ a: y ? x : 1 })}", 1],
    ["{ppm.save({ x: numberIn(x) })}", 0],
    ["{ppm.save({ x: x ?? undefined })}", 0],
  ])("in %s sees %i", (markup, count) => {
    expect(
      misread(`<input type="number" bind:value={x} />${markup}`),
    ).toHaveLength(count);
  });

  it.each(["{Number(x)}", "{ppm.save({ x })}"])(
    "in %s allows a box the browser does not let be empty",
    (markup) => {
      const box = '<input type="number" bind:value={x} required />';
      expect(misread(box + markup)).toEqual([]);
      // Not in a form the browser does not check, nor when another box for the same value may be empty.
      expect(misread(`<form novalidate>${box}</form>${markup}`)).toHaveLength(
        1,
      );
      expect(
        misread(`${box}<input type="number" bind:value={x} />${markup}`),
      ).toHaveLength(1);
    },
  );

  it("knows a client by how it is made", () => {
    const script = (made: string) =>
      `<script lang="ts">const c = ${made};</script><input type="number" bind:value={x} />{c.save(x)}`;
    expect(misread(script("PlanRepository.withFetch()"))).toHaveLength(1);
    expect(misread(script("new Set()"))).toEqual([]);
  });

  it("sees a record of boxes read by another key", () => {
    expect(
      misread(
        '<script lang="ts">const f = (pid: string) => (v[pid] ? 1 : 2);</script><input type="number" bind:value={v[k.pid]} />',
      ),
    ).toHaveLength(1);
  });
});
