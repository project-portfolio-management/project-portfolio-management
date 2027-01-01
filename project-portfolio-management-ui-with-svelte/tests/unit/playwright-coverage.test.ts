import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
  collectAndMergeCoverage,
  formatSummaryMarkdown,
  isCountedSourceFile,
  mergeLineMaps,
  remapSourceMapPaths,
  summarizeLineMap,
  urlToClientFile,
} from "../../scripts/merge-web-coverage.mjs";

describe("Playwright V8 browser coverage merger (AU-156a)", () => {
  it("maps only /_app/immutable/ URLs inside clientDir and rejects traversal", () => {
    const clientDir = "/tmp/fake-client";
    expect(
      urlToClientFile(
        "http://localhost:4173/_app/immutable/chunks/app.js",
        clientDir,
      ),
    ).toBe(path.resolve(clientDir, "_app/immutable/chunks/app.js"));
    expect(
      urlToClientFile("http://localhost:4173/not-immutable/app.js", clientDir),
    ).toBeNull();
    expect(
      urlToClientFile(
        "http://localhost:4173/_app/immutable/../../../../etc/passwd",
        clientDir,
      ),
    ).toBeNull();
    expect(
      urlToClientFile(
        "http://localhost:4173/_app/immutable/%2e%2e/%2e%2e/secret.js",
        clientDir,
      ),
    ).toBeNull();
    expect(
      urlToClientFile(
        "http://localhost:4173/_app/immutable/%E0%A4%A",
        clientDir,
      ),
    ).toBeNull();
    expect(urlToClientFile("not a url", clientDir)).toBeNull();
  });

  it("remaps relative source-map paths against mapDir and filters src/**/*.{ts,svelte}", () => {
    const remapped = remapSourceMapPaths(
      {
        version: 3,
        sources: ["../../src/lib/demo.ts", "../../src/lib/types.d.ts"],
        mappings: "AAAA",
      },
      "/repo/ui/.svelte-kit/output",
    );
    expect(remapped.sources).toEqual([
      path.resolve("/repo/ui/src/lib/demo.ts"),
      path.resolve("/repo/ui/src/lib/types.d.ts"),
    ]);
    expect(
      isCountedSourceFile("/repo/ui/src/lib/demo.ts", "/repo/ui/src"),
    ).toBe(true);
    expect(
      isCountedSourceFile("/repo/ui/src/routes/+page.svelte", "/repo/ui/src"),
    ).toBe(true);
    expect(
      isCountedSourceFile("/repo/ui/src/lib/types.d.ts", "/repo/ui/src"),
    ).toBe(false);
    expect(
      isCountedSourceFile("/repo/ui/node_modules/pkg/index.ts", "/repo/ui/src"),
    ).toBe(false);
  });

  it("unions unit and browser line hits by source line and formats Markdown", () => {
    const unit = {
      "/ui/src/a.ts": { "1": 1, "2": 0, "3": 1 },
      "/ui/src/server.ts": { "1": 1 },
    };
    const browser = {
      "/ui/src/a.ts": { "1": 0, "2": 2, "3": 0 },
      "/ui/src/page.svelte": { "10": 1, "11": 0 },
    };
    const combined = mergeLineMaps(unit, browser);
    expect(combined["/ui/src/a.ts"]).toEqual({ "1": 1, "2": 2, "3": 1 });
    expect(summarizeLineMap(unit)).toEqual({
      files: 2,
      total: 4,
      covered: 3,
      pct: 75,
    });
    expect(summarizeLineMap(browser)).toEqual({
      files: 2,
      total: 5,
      covered: 2,
      pct: 40,
    });
    expect(summarizeLineMap(combined)).toEqual({
      files: 3,
      total: 6,
      covered: 5,
      pct: 83.33,
    });

    const md = formatSummaryMarkdown({
      unit: summarizeLineMap(unit),
      browser: summarizeLineMap(browser),
      combined: summarizeLineMap(combined),
    });
    expect(md).toContain("| Unit (Vitest) | 75.00% | 3 / 4 | 2 |");
    expect(md).toContain("| Browser (Playwright V8) | 40.00% | 2 / 5 | 2 |");
    expect(md).toContain(
      "| Combined (union by source line) | 83.33% | 5 / 6 | 3 |",
    );
  });

  it("converts raw V8 script coverage through a source map and merges with Vitest JSON", async () => {
    const tmp = mkdtempSync(path.join(os.tmpdir(), "ppm-pw-cov-"));
    try {
      const uiDir = path.resolve(process.cwd());
      const srcFile = path.join(uiDir, "src/lib/__synthetic_cov_test__.ts");
      const clientDir = path.join(tmp, "client");
      const chunkDir = path.join(clientDir, "_app/immutable/chunks");
      const rawDir = path.join(tmp, "raw");
      const outDir = path.join(tmp, "out");
      mkdirSync(chunkDir, { recursive: true });
      mkdirSync(rawDir, { recursive: true });

      const jsCode = "export function add(a, b) {\n  return a + b;\n}\n";
      const chunkPath = path.join(chunkDir, "chunk.js");
      writeFileSync(chunkPath, jsCode);
      writeFileSync(
        `${chunkPath}.map`,
        JSON.stringify({
          version: 3,
          file: "chunk.js",
          sources: [path.relative(chunkDir, srcFile)],
          names: [],
          // Identity line mappings for lines 1..3
          mappings: "AAAA;AACA;AACA",
        }),
      );
      writeFileSync(
        path.join(rawDir, "test-1.json"),
        JSON.stringify({
          result: [
            {
              url: "http://localhost:4173/_app/immutable/chunks/chunk.js",
              functions: [
                {
                  functionName: "",
                  ranges: [
                    { startOffset: 0, endOffset: jsCode.length, count: 1 },
                  ],
                  isBlockCoverage: true,
                },
                {
                  functionName: "add",
                  ranges: [
                    {
                      startOffset: 7,
                      endOffset: jsCode.length - 1,
                      count: 1,
                    },
                  ],
                  isBlockCoverage: true,
                },
              ],
            },
          ],
        }),
      );

      // Synthetic Vitest coverage-final.json with an uncovered line 2 on the same file
      // and a covered server-only file.
      const serverFile = path.join(uiDir, "src/lib/server/__synthetic__.ts");
      const unitFinalPath = path.join(tmp, "coverage-final.json");
      writeFileSync(
        unitFinalPath,
        JSON.stringify({
          [srcFile]: {
            path: srcFile,
            statementMap: {
              "0": {
                start: { line: 2, column: 2 },
                end: { line: 2, column: 15 },
              },
            },
            fnMap: {},
            branchMap: {},
            s: { "0": 0 },
            f: {},
            b: {},
          },
          [serverFile]: {
            path: serverFile,
            statementMap: {
              "0": {
                start: { line: 1, column: 0 },
                end: { line: 1, column: 10 },
              },
            },
            fnMap: {},
            branchMap: {},
            s: { "0": 1 },
            f: {},
            b: {},
          },
        }),
      );

      const res = await collectAndMergeCoverage({
        uiDir,
        rawDir,
        clientDir,
        unitFinalPath,
        outDir,
      });

      expect(res.browser.covered).toBeGreaterThanOrEqual(1);
      expect(res.unit).toEqual({ files: 2, total: 2, covered: 1, pct: 50 });
      expect(res.combined?.covered).toBeGreaterThanOrEqual(2);

      const e2eSummary = JSON.parse(
        readFileSync(path.join(outDir, "e2e/coverage-summary.json"), "utf8"),
      );
      expect(e2eSummary.total.lines.covered).toBe(res.browser.covered);

      const combinedSummary = JSON.parse(
        readFileSync(
          path.join(outDir, "combined/coverage-summary.json"),
          "utf8",
        ),
      );
      expect(combinedSummary.combined.lines.covered).toBe(
        res.combined?.covered,
      );
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  });
});
