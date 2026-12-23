// AU-143: every box, list and text area has a name of its own, which a screen reader says. A placeholder is not one: it goes
// when something is typed, and not every reader says it. Read from every component's syntax tree. What it does not see: a box
// drawn by another library's component, and whether the name says what the box is for.
import { describe, expect, it } from "vitest";
import { PAGES_CY } from "../../src/lib/i18n-pages.cy";
import { PAGES_HI } from "../../src/lib/i18n-pages.hi";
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

/** The value of an attribute as it is written, so that a `for` and an `id` built the same way are the same. */
const written = (source: string, attr: Node): string =>
  source.slice(attr.start, attr.end).replace(/^[\w-]+=/, "");

/** The boxes with no label around them, no label for them and no `aria-label`. */
function unnamed(source: string, root = tree(source)): string[] {
  const inside = new Set<Node>();
  const named = new Set<string>();
  for (const n of walk(root)) {
    if (n.type !== "RegularElement" || n.name !== "label") continue;
    for (const child of walk(n)) inside.add(child);
    const of = attribute(n, "for");
    if (of) named.add(written(source, of));
  }
  const found: string[] = [];
  for (const n of walk(root)) {
    if (n.type !== "RegularElement") continue;
    if (!["input", "select", "textarea"].includes(String(n.name))) continue;
    if (/^(hidden|submit|button)$/.test(textValue(attribute(n, "type")) ?? ""))
      continue;
    const id = attribute(n, "id");
    if (
      inside.has(n) ||
      attribute(n, "aria-label") ||
      attribute(n, "aria-labelledby") ||
      (id && named.has(written(source, id)))
    )
      continue;
    found.push(
      `line ${lineOf(source, n.start)}: ${source.slice(n.start, n.end).split("\n")[0]}`,
    );
  }
  return found;
}

describe("the name of every box", () => {
  it("no component has a box without one", { timeout: 60_000 }, () => {
    let boxes = 0;
    const found = svelteFiles().flatMap((file) => {
      const { source, tree } = read(file);
      boxes += source.match(/<(input|select|textarea)\b/g)?.length ?? 0;
      return unnamed(source, tree).map((m) => `${file} ${m}`);
    });
    expect(boxes).toBeGreaterThan(500);
    expect(found).toEqual([]);
  });

  it("no button has the name of a box beside it", { timeout: 60_000 }, () => {
    const names = (source: string, root: Node, type: RegExp) =>
      [...walk(root)]
        .filter((n) => n.type === "RegularElement" && type.test(String(n.name)))
        .map((n) => attribute(n, "aria-label"))
        .filter((a) => a !== undefined)
        .map((a) => source.slice(a.start, a.end));
    const found = svelteFiles().flatMap((file) => {
      const { source, tree } = read(file);
      const boxes = names(source, tree, /^(input|select|textarea)$/);
      return names(source, tree, /^button$/)
        .filter((n) => boxes.includes(n))
        .map((n) => `${file} ${n}`);
    });
    expect(found).toEqual([]);
  });

  // "Cynllun" and "योजना" are the words for a plan too.
  it("the box for an identifier's scheme does not say plan", () => {
    const key = "p.plan_form.identifier_scheme";
    for (const [pages, plan] of [
      [PAGES_CY, "cynllun"],
      [PAGES_HI, "योजना"],
    ] as const) {
      expect(pages["p.reviews.plan"]).toBe(plan);
      expect(pages[key]).not.toContain(plan);
    }
  });

  it.each([
    ['<input placeholder="Name" />', 1],
    ["<select><option>a</option></select>", 1],
    ["<textarea></textarea>", 1],
    ["<p>Name</p><input id={x} />", 1],
    ['<label for="a">Name</label><input id="b" />', 1],
    ["<label>Name <input /></label>", 0],
    ["<label for={`f-${n}`}>Name</label><input id={`f-${n}`} />", 0],
    ['<input aria-label="Name" />', 0],
    ['<input type="hidden" />', 0],
  ])("in %s finds %i", (markup, count) => {
    expect(unnamed(markup)).toHaveLength(count);
  });
});
