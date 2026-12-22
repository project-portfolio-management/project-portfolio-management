// AU-124: an `<option>` with no `value` sends its label. A label that is an expression changes with the language, so in
// every language but English the service was sent a translated word. Read from every component's syntax tree.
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

/** The options whose label is computed and that carry no `value`. */
const unvalued = (root: Node): Node[] =>
  [...walk(root)].filter(
    (n) =>
      n.type === "RegularElement" &&
      n.name === "option" &&
      !attribute(n, "value") &&
      [...walk(n.fragment as Node)].some((c) => c.type === "ExpressionTag"),
  );

describe("options and what they send", () => {
  it("no option has a computed label and no value", { timeout: 60_000 }, () => {
    const files = svelteFiles();
    expect(files.length).toBeGreaterThan(100);
    const found = files.flatMap((file) => {
      if (!readFileSync(file, "utf8").includes("<option")) return [];
      const { source, tree } = read(file);
      return unvalued(tree).map((n) => `${file}:${lineOf(source, n.start)}`);
    });
    expect(found).toEqual([]);
  });

  it("sees one when there is one", () => {
    const count = (s: string) => unvalued(tree(s)).length;
    expect(count('<select><option>{t("a.b")}</option></select>')).toBe(1);
    expect(
      count('<select><option>x {#if a}{t("a.b")}{/if}</option></select>'),
    ).toBe(1);
    expect(
      count('<select><option value="a">{t("a.b")}</option></select>'),
    ).toBe(0);
    expect(count("<select><option>5</option></select>")).toBe(0);
  });
});

/** A `pub const NAME: &[&str] = &[…];` of the service's domain crate. */
function serviceCodes(module: string, name: string): string[] {
  const rust = readFileSync(
    `../project-portfolio-management-service-with-rust/domain/src/${module}.rs`,
    "utf8",
  );
  const body = new RegExp(
    `pub const ${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`,
  ).exec(rust)?.[1];
  return [...(body ?? "").matchAll(/"([^"]+)"/g)].map((m) => m[1]!);
}

describe("the governance page sends the service's own codes", () => {
  const { source, tree: page } = read(
    "src/routes/plans/[pid]/governance/+page.svelte",
  );
  it.each([
    ["gateDecision", "governance", "DECISIONS"],
    ["lineCategory", "governance", "BUDGET_CATEGORIES"],
    ["benefitCategory", "strategy", "BENEFIT_CATEGORIES"],
  ])("%s", (state, module, constant) => {
    const codes = serviceCodes(module, constant);
    expect(codes.length).toBeGreaterThan(1);
    const select = [...walk(page)].find(
      (n) =>
        n.type === "RegularElement" &&
        n.name === "select" &&
        (attribute(n, "value")?.expression as Node | undefined)?.name === state,
    );
    const values = [...walk(select!)]
      .filter((n) => n.type === "RegularElement" && n.name === "option")
      .map((n) => textValue(attribute(n, "value")));
    expect(values).toEqual(codes);
    const start = new RegExp(`let ${state} = \\$state\\("([^"]*)"\\)`).exec(
      source,
    )?.[1];
    expect(codes).toContain(start);
  });
});
