// AU-182: every plan is under `/plans`, whatever its kind. Two pages built the path from the kind (`/projects/…`), so their
// links led nowhere. Every path handed to `localeHref` or `goto` must start with a route that exists, written out.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const files = (dir: string): string[] =>
  readdirSync(dir).flatMap((name) => {
    const full = join(dir, name);
    if (statSync(full).isDirectory()) return files(full);
    return /\.(svelte|ts)$/.test(name) ? [full] : [];
  });

const ROUTES = new Set(
  readdirSync("src/routes").filter((name) =>
    statSync(join("src/routes", name)).isDirectory(),
  ),
);

/** The literal paths handed to `localeHref(` or `goto(`, as written. */
const paths = (source: string): string[] =>
  [...source.matchAll(/\b(?:localeHref|goto)\(\s*(["'`])(\/.*?)\1/gs)].map(
    (m) => m[2]!,
  );

/** What is wrong with a path, or `null`. The home page has no first part. */
const problem = (path: string): string | null => {
  const first = path.slice(1).split(/[/?#]/)[0]!;
  if (first === "") return null;
  if (first.includes("${")) return `${path}: its first part is computed`;
  return ROUTES.has(first) ? null : `${path}: no such route`;
};

describe("in-app links", () => {
  const sources = files("src").map((file) => ({
    file,
    source: readFileSync(file, "utf8"),
  }));

  it("start with a route that exists", () => {
    const all = sources.flatMap(({ file, source }) =>
      paths(source).map((path) => ({ file, path })),
    );
    expect(all.length).toBeGreaterThan(100);
    expect(
      all
        .filter(({ path }) => problem(path))
        .map(({ file, path }) => `${file}: ${problem(path)}`),
    ).toEqual([]);
  });

  // Also where the path is built first and used later. The service's own paths (`src/lib/api`) may name a kind of subject.
  it("are never made from a plan's kind", () => {
    const found = sources
      .filter(({ file }) => !file.startsWith("src/lib/api/"))
      .filter(({ source }) => /kind\b[^`\n}]*\}s?\//.test(source))
      .map(({ file }) => file);
    expect(found).toEqual([]);
  });

  it("the check sees both faults", () => {
    const seen = paths(
      'localeHref(`/${item.kind.toLowerCase()}s/${item.pid}`) goto(\'/projects/1\') localeHref("/plans?x=1") goto("/")',
    );
    expect(seen).toHaveLength(4);
    expect(seen.map((p) => problem(p) === null)).toEqual([
      false,
      false,
      true,
      true,
    ]);
  });
});
