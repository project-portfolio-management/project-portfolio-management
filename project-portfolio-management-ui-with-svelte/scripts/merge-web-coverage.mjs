// AU-156a: Convert Playwright Chromium V8 JS coverage into Istanbul line coverage
// (using the source maps emitted when Vite builds with PW_COVERAGE=1) and report it
// alongside Vitest's unit coverage. Uses only packages already installed via
// @vitest/coverage-v8 and vite; no extra npm dependencies.

import {
  appendFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const SCRIPT_DIR = path.dirname(fileURLToPath(import.meta.url));
const UI_DIR = path.resolve(SCRIPT_DIR, "..");

/** Map a browser script URL (e.g. http://localhost:4173/_app/immutable/chunks/a.js) to its built file. */
export function urlToClientFile(scriptUrl, clientDir) {
  let pathname;
  try {
    pathname = decodeURIComponent(new URL(scriptUrl).pathname);
  } catch {
    return null;
  }
  if (!pathname.startsWith("/_app/immutable/")) return null;
  const rel = pathname.replace(/^\/+/, "");
  const full = path.resolve(clientDir, rel);
  const immutableRoot = path.resolve(clientDir, "_app/immutable") + path.sep;
  if (!full.startsWith(immutableRoot)) return null;
  return full;
}

/** Resolve source map `sources` entries against `mapDir` so Istanbul keys match Vitest absolute paths. */
export function remapSourceMapPaths(rawMap, mapDir) {
  const sourceRoot = rawMap.sourceRoot ?? "";
  return {
    ...rawMap,
    sourceRoot: "",
    sources: (rawMap.sources ?? []).map((src) => {
      if (!src) return src;
      const joined = sourceRoot ? path.join(sourceRoot, src) : src;
      return path.resolve(mapDir, joined);
    }),
  };
}

// Return true if `absPath` is a project source file counted in COVERAGE.md (TypeScript or Svelte under `src/`).
export function isCountedSourceFile(absPath, srcDir) {
  const root = path.resolve(srcDir) + path.sep;
  const resolved = path.resolve(absPath);
  if (!resolved.startsWith(root)) return false;
  if (resolved.endsWith(".d.ts")) return false;
  return resolved.endsWith(".ts") || resolved.endsWith(".svelte");
}

/**
 * Combine two per-file line-hit maps (`Record<absPath, Record<lineNum, hits>>`).
 *
 * Vitest (jsdom/SSR transform) and Playwright (Vite production client bundle) compile
 * `.svelte` and `.ts` files differently, so Istanbul statement IDs do not align across
 * the two runs. Combining by source line number avoids statement-ID collisions and gives
 * an exact union of covered lines.
 */
export function mergeLineMaps(unitLines, browserLines) {
  const combined = {};
  const allFiles = new Set([
    ...Object.keys(unitLines),
    ...Object.keys(browserLines),
  ]);
  for (const file of allFiles) {
    const u = unitLines[file] ?? {};
    const b = browserLines[file] ?? {};
    const lines = {};
    for (const [line, hits] of Object.entries(u)) {
      lines[line] = (lines[line] ?? 0) + hits;
    }
    for (const [line, hits] of Object.entries(b)) {
      lines[line] = (lines[line] ?? 0) + hits;
    }
    combined[file] = lines;
  }
  return combined;
}

/** Compute `{ total, covered, pct }` totals from a per-file line-hit map. */
export function summarizeLineMap(lineMap) {
  let total = 0;
  let covered = 0;
  let files = 0;
  for (const lines of Object.values(lineMap)) {
    const entries = Object.values(lines);
    if (entries.length === 0) continue;
    files += 1;
    total += entries.length;
    for (const hits of entries) {
      if (hits > 0) covered += 1;
    }
  }
  const pct = total === 0 ? 0 : Math.round((covered / total) * 10_000) / 100;
  return { files, total, covered, pct };
}

/** Extract `{ [absPath]: { [line]: hits } }` from an Istanbul CoverageMap or `coverage-final.json` object. */
export function extractLineMap(istanbulJson, createCoverageMap, srcDir) {
  const map = createCoverageMap(istanbulJson);
  const out = {};
  for (const filePath of map.files()) {
    if (!isCountedSourceFile(filePath, srcDir)) continue;
    out[path.resolve(filePath)] = map
      .fileCoverageFor(filePath)
      .getLineCoverage();
  }
  return out;
}

/** Format a human-readable Markdown summary table comparing Unit, Browser, and Combined coverage. */
export function formatSummaryMarkdown({ unit, browser, combined }) {
  const row = (label, stats) =>
    stats
      ? `| ${label} | ${stats.pct.toFixed(2)}% | ${stats.covered} / ${stats.total} | ${stats.files} |`
      : `| ${label} | n/a | — | — |`;
  return [
    "### Web UI line coverage (AU-156a)",
    "",
    "| Suite | Lines | Covered / Total | Files |",
    "| --- | ---: | ---: | ---: |",
    row("Unit (Vitest)", unit),
    row("Browser (Playwright V8)", browser),
    row("Combined (union by source line)", combined),
    "",
    "_Playwright V8 coverage reflects browser-executed client bundles mapped back to `src/**/*.{ts,svelte}` via build source maps; server-only `+server.ts` / `src/lib/server/` modules are covered by Vitest._",
    "",
  ].join("\n");
}

async function loadCoverageDeps(uiDir) {
  const req = createRequire(path.join(uiDir, "package.json"));
  const v8Req = createRequire(req.resolve("@vitest/coverage-v8/package.json"));
  const astMod = await import(
    pathToFileURL(v8Req.resolve("ast-v8-to-istanbul")).href
  );
  const bcoe = v8Req("@bcoe/v8-coverage");
  const istanbulMod = await import(
    pathToFileURL(v8Req.resolve("@vitest/istanbul-lib-coverage")).href
  );
  const viteMod = await import(pathToFileURL(req.resolve("vite")).href);
  return {
    convert: astMod.convert,
    mergeScriptCovs: bcoe.mergeScriptCovs,
    createCoverageMap: istanbulMod.createCoverageMap,
    parseAst: viteMod.parseAst,
  };
}

/**
 * Convert all raw Playwright V8 coverage files in `rawDir`, merge per-bundle V8 ranges,
 * remap through `.map` files in `clientDir`, and optionally combine with Vitest's `unitFinalPath`.
 */
export async function collectAndMergeCoverage({
  uiDir = UI_DIR,
  rawDir = path.join(UI_DIR, "coverage/e2e/raw"),
  clientDir = path.join(UI_DIR, ".svelte-kit/output/client"),
  unitFinalPath = path.join(UI_DIR, "coverage/coverage-final.json"),
  outDir = path.join(UI_DIR, "coverage"),
} = {}) {
  const srcDir = path.join(uiDir, "src");
  const { convert, mergeScriptCovs, createCoverageMap, parseAst } =
    await loadCoverageDeps(uiDir);

  // 1. Group raw V8 ScriptCoverage entries by resolved client file path.
  const byFile = new Map();
  if (existsSync(rawDir)) {
    const rawFiles = readdirSync(rawDir).filter((f) => f.endsWith(".json"));
    for (const file of rawFiles) {
      let parsed;
      try {
        parsed = JSON.parse(readFileSync(path.join(rawDir, file), "utf8"));
      } catch {
        continue;
      }
      for (const entry of parsed.result ?? []) {
        const clientFile = urlToClientFile(entry.url, clientDir);
        if (!clientFile || !existsSync(clientFile)) continue;
        let list = byFile.get(clientFile);
        if (!list) {
          list = [];
          byFile.set(clientFile, list);
        }
        list.push({
          scriptId: "0",
          url: entry.url,
          functions: entry.functions,
        });
      }
    }
  }

  // 2. Merge V8 ranges per bundle file once, then convert via AST + source map to Istanbul.
  const browserLineMap = {};
  for (const [clientFile, entries] of byFile.entries()) {
    const mapFile = `${clientFile}.map`;
    if (!existsSync(mapFile)) continue;
    const merged = entries.length === 1 ? entries[0] : mergeScriptCovs(entries);
    if (!merged) continue;
    const code = readFileSync(clientFile, "utf8");
    const rawMap = JSON.parse(readFileSync(mapFile, "utf8"));
    const sourceMap = remapSourceMapPaths(rawMap, path.dirname(mapFile));
    let converted;
    try {
      converted = await convert({
        ast: parseAst(code),
        code,
        wrapperLength: 0,
        // ast-v8-to-istanbul expects a file:// URL for coverage.url.
        coverage: {
          url: pathToFileURL(clientFile).href,
          functions: merged.functions,
        },
        sourceMap,
      });
    } catch (err) {
      console.warn(
        `merge-web-coverage: skipping ${path.relative(uiDir, clientFile)}: ${err instanceof Error ? err.message : String(err)}`,
      );
      continue;
    }
    const bundleMap = createCoverageMap(converted);
    for (const filePath of bundleMap.files()) {
      if (!isCountedSourceFile(filePath, srcDir)) continue;
      const absPath = path.resolve(filePath);
      const fc = bundleMap.fileCoverageFor(filePath);
      const lineCov = fc.getLineCoverage();
      const prev = browserLineMap[absPath] ?? {};
      for (const [line, hits] of Object.entries(lineCov)) {
        prev[line] = (prev[line] ?? 0) + hits;
      }
      browserLineMap[absPath] = prev;
    }
  }

  const browserStats = summarizeLineMap(browserLineMap);
  const e2eOutDir = path.join(outDir, "e2e");
  mkdirSync(e2eOutDir, { recursive: true });
  writeFileSync(
    path.join(e2eOutDir, "coverage-summary.json"),
    JSON.stringify({ total: { lines: browserStats } }, null, 2) + "\n",
  );

  // 3. Load Vitest unit coverage if present, and compute the line-level union.
  let unitStats = null;
  let combinedStats = null;
  if (existsSync(unitFinalPath)) {
    const unitJson = JSON.parse(readFileSync(unitFinalPath, "utf8"));
    const unitLineMap = extractLineMap(unitJson, createCoverageMap, srcDir);
    unitStats = summarizeLineMap(unitLineMap);
    const combinedLineMap = mergeLineMaps(unitLineMap, browserLineMap);
    combinedStats = summarizeLineMap(combinedLineMap);
    const combinedOutDir = path.join(outDir, "combined");
    mkdirSync(combinedOutDir, { recursive: true });
    writeFileSync(
      path.join(combinedOutDir, "coverage-summary.json"),
      JSON.stringify(
        {
          unit: { lines: unitStats },
          browser: { lines: browserStats },
          combined: { lines: combinedStats },
        },
        null,
        2,
      ) + "\n",
    );
  }

  return { unit: unitStats, browser: browserStats, combined: combinedStats };
}

function parseArgs(argv) {
  const opts = {};
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--raw-dir") opts.rawDir = path.resolve(argv[++i]);
    else if (arg === "--client-dir") opts.clientDir = path.resolve(argv[++i]);
    else if (arg === "--unit-final")
      opts.unitFinalPath = path.resolve(argv[++i]);
    else if (arg === "--out-dir") opts.outDir = path.resolve(argv[++i]);
    else if (arg === "--summary") opts.summaryPath = argv[++i];
  }
  return opts;
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  const result = await collectAndMergeCoverage(opts);
  const md = formatSummaryMarkdown(result);
  process.stdout.write(md);
  if (opts.summaryPath) {
    appendFileSync(opts.summaryPath, "\n" + md);
  }
}

if (
  process.argv[1] &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  main().catch((err) => {
    console.error(err);
    process.exitCode = 1;
  });
}
