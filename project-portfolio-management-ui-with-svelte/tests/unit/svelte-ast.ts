// Shared by the tests that read every component's syntax tree (Svelte's own parser), so that a rule about the markup
// does not depend on how the file happens to be laid out.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { parse } from "svelte/compiler";

/** A node of Svelte's or ESTree's tree, as loosely as a walk needs it. */
export interface Node {
  type: string;
  start: number;
  end: number;
  [key: string]: unknown;
}

/** Every `.svelte` file under `dir`. */
export function svelteFiles(dir = "src"): string[] {
  return readdirSync(dir).flatMap((name) => {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) return svelteFiles(full);
    return name.endsWith(".svelte") ? [full] : [];
  });
}

/** The file's text and its tree. */
export function read(file: string): { source: string; tree: Node } {
  const source = readFileSync(file, "utf8");
  return { source, tree: tree(source) };
}

/** The tree of a component's text. */
export const tree = (source: string): Node =>
  parse(source, { modern: true }) as unknown as Node;

const isNode = (v: unknown): v is Node =>
  typeof v === "object" &&
  v !== null &&
  typeof (v as { type?: unknown }).type === "string";

/** The node's own child nodes. */
export function children(node: Node): Node[] {
  return Object.entries(node).flatMap(([key, value]) => {
    if (key === "metadata" || key === "parent") return [];
    // The top of the tree holds its script and markup without a `type` of their own in some versions.
    const list: unknown[] = Array.isArray(value) ? value : [value];
    return list.filter(isNode);
  });
}

/** `node` and everything under it. */
export function* walk(node: Node): Generator<Node> {
  yield node;
  for (const child of children(node)) yield* walk(child);
}

/** The element's attribute or directive of that name, if it is written out. */
export function attribute(element: Node, name: string): Node | undefined {
  return (element.attributes as Node[]).find((a) => a.name === name);
}

/** The attribute's value when it is plain text, else `undefined`. */
export function textValue(attr: Node | undefined): string | undefined {
  const parts = attr?.value;
  if (!Array.isArray(parts) || parts.length !== 1) return undefined;
  const only = parts[0] as Node;
  return only.type === "Text" ? String(only.data) : undefined;
}

/** The 1-based line of a position. */
export const lineOf = (source: string, at: number): number =>
  source.slice(0, at).split("\n").length;
