// AU-163: Svelte binds a number box to a number, and to `null` once it is emptied; never to text. A page that asks
// whether it is `""`, trims it, or takes it for true or false is wrong for an emptied box, for a typed one, or for 0.
// Read from every component's syntax tree.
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

/** The expressions bound to a `type="number"` box, by their text. */
function numberBound(source: string, root: Node): Set<string> {
  const out = new Set<string>();
  for (const n of walk(root)) {
    if (n.type !== "RegularElement" || n.name !== "input") continue;
    if (textValue(attribute(n, "type")) !== "number") continue;
    const bound = (n.attributes as Node[]).find(
      (a) => a.type === "BindDirective" && a.name === "value",
    );
    if (bound) out.add(name(source, bound.expression as Node));
  }
  return out;
}

const isBlankText = (n: Node): boolean =>
  n.type === "Literal" && n.value === "";

/** Where a number box's value is read as if it were text, or as true or false. */
function misread(source: string, root = tree(source)): string[] {
  const bound = numberBound(source, root);
  if (bound.size === 0) return [];
  const is = (n: unknown): boolean => !!n && bound.has(name(source, n as Node));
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
    "no component reads one as text, or as true or false",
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
  ])("in %s sees %i", (markup, count) => {
    expect(
      misread(`<input type="number" bind:value={x} />${markup}`),
    ).toHaveLength(count);
  });

  it("sees a record of boxes read by another key", () => {
    expect(
      misread(
        '<script lang="ts">const f = (pid: string) => (v[pid] ? 1 : 2);</script><input type="number" bind:value={v[k.pid]} />',
      ),
    ).toHaveLength(1);
  });
});
