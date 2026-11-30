// A test waits on state, not on the clock (RE-21; DHCW's roadmaps ban the same).
//
// A fixed pause passes on a fast machine and fails on a slow runner. Two rules, kept by counting, because 245 `networkidle`
// waits already exist and are replaced one spec at a time (with RE-17):
//
//   1. `page.waitForTimeout` is allowed only in the files listed in FIXED_PAUSES, each with why no event can be awaited.
//   2. `networkidle` waits may not grow. The count is a ceiling: lower NETWORKIDLE_CEILING when you remove some, and the test
//      fails if you do not (a ratchet), so a removal is never given back.
//
// Not covered: `test.setTimeout` (a limit, not a pause), `setTimeout` inside a unit test's fake task, a pause in a helper under
// another name, and the service's tests (`tests/no_fixed_pauses.rs`).
import { describe, it, expect } from "vitest";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";

const ROOT = join(import.meta.dirname, "..", "..");

/** Files that may call `waitForTimeout`, with the count and why nothing can be awaited. */
const FIXED_PAUSES: Record<string, { count: number; why: string }> = {
  "tests/e2e/load-once.spec.ts": {
    count: 4,
    why: "proves a page makes no further request: the absence of an event has nothing to await",
  },
};

/** The number of `networkidle` waits in the tests today. Lower it; never raise it. */
const NETWORKIDLE_CEILING = 240;

const NETWORKIDLE =
  /waitUntil:\s*"networkidle"|waitForLoadState\(\s*"networkidle"/g;
const PAUSE = /\.waitForTimeout\(/g;

function files(dir: string, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) files(path, out);
    else if (/\.(ts|mjs|js)$/.test(name)) out.push(path);
  }
  return out;
}

/** Count matches of `pattern` in each file under `tests`, by path relative to the project. */
function counts(pattern: RegExp): Map<string, number> {
  const found = new Map<string, number>();
  for (const path of files(join(ROOT, "tests"))) {
    if (path.endsWith("no-fixed-pauses.test.ts")) continue;
    const n = (readFileSync(path, "utf8").match(pattern) ?? []).length;
    if (n > 0) found.set(relative(ROOT, path), n);
  }
  return found;
}

describe("tests wait on state, not the clock", () => {
  it("allows waitForTimeout only where a file is listed with its reason", () => {
    const found = counts(PAUSE);
    for (const [file, n] of found) {
      const allowed = FIXED_PAUSES[file];
      expect(
        allowed,
        `${file} pauses ${n} time(s) on the clock; wait on state, or list it with a reason`,
      ).toBeDefined();
      expect(
        n,
        `${file} has more fixed pauses than listed`,
      ).toBeLessThanOrEqual(allowed!.count);
    }
    for (const file of Object.keys(FIXED_PAUSES)) {
      expect(
        found.get(file),
        `${file} no longer pauses: remove it from FIXED_PAUSES`,
      ).toBe(FIXED_PAUSES[file]!.count);
    }
  });

  it("does not add networkidle waits, and the ceiling follows every removal", () => {
    const total = [...counts(NETWORKIDLE).values()].reduce((a, b) => a + b, 0);
    expect(
      total,
      "more networkidle waits than the ceiling: wait on a heading, a response or a fake clock",
    ).toBeLessThanOrEqual(NETWORKIDLE_CEILING);
    expect(
      total,
      "fewer than the ceiling: lower NETWORKIDLE_CEILING to the new count",
    ).toBe(NETWORKIDLE_CEILING);
  });

  it("sees a pause it is shown", () => {
    expect("await page.waitForTimeout(500);".match(PAUSE)).toHaveLength(1);
    expect(
      'await page.goto("/", { waitUntil: "networkidle" });'.match(NETWORKIDLE),
    ).toHaveLength(1);
    expect("// `networkidle` in a comment".match(NETWORKIDLE)).toBeNull();
  });
});
