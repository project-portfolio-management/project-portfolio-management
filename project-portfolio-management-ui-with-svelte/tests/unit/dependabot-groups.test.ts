// The packages that the UI and the site both hold are raised in one pull request (AU-154). Dependabot refreshes a pull request only
// in the directories it touches, so one that changed packages of the UI alone raised Svelte there and left the site behind, and
// syncpack refused it. The shared packages are therefore a group of their own, first, as a package goes to the first group that
// names it. This keeps the list equal to what the two `package.json` files share.
//
// Not covered: what Dependabot does with the file, which only a run on GitHub shows.
import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const REPO = join(import.meta.dirname, "..", "..", "..");
const DIRECTORIES = [
  "project-portfolio-management-ui-with-svelte",
  "project-portfolio-management.github.io",
] as const;

/** Every package a `package.json` names. */
function packages(directory: string): string[] {
  const manifest = JSON.parse(
    readFileSync(join(REPO, directory, "package.json"), "utf8"),
  ) as Record<string, Record<string, string> | undefined>;
  return ["dependencies", "devDependencies", "optionalDependencies"].flatMap(
    (kind) => Object.keys(manifest[kind] ?? {}),
  );
}

/** The groups of the update entry for both directories, in the file's order: name and patterns. */
function groups(): [string, string[]][] {
  const file = readFileSync(join(REPO, ".github", "dependabot.yml"), "utf8");
  const entry = file
    .split(/^ {2}- package-ecosystem: /m)
    .find((e) => DIRECTORIES.every((d) => e.includes(`      - /${d}\n`)));
  const body = /^ {4}groups:\n((?: {6}.*\n)+)/m.exec(entry ?? "")?.[1] ?? "";
  return body
    .split(/^(?= {6}\S)/m)
    .map((g) => [
      /^ {6}([^:]+):/.exec(g)?.[1] ?? "",
      [...g.matchAll(/"([^"]+)"/g)].map((m) => m[1]!),
    ]);
}

describe("the npm updates of the UI and the site", () => {
  it("raise what both hold in a group of its own, before the rest", () => {
    const [ui, site] = DIRECTORIES.map(packages);
    const shared = ui!.filter((p) => site!.includes(p)).sort();
    expect(shared).toContain("svelte");
    expect(groups()).toEqual([
      ["npm-shared", shared],
      ["npm-ui-and-site", ["*"]],
    ]);
  });
});
