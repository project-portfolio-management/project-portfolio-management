// Exercise the CLI with deterministic oha reports, without starting a server or generating load.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = mkdtempSync(join(tmpdir(), "load-gate-"));
const script = fileURLToPath(new URL("./load-test.mjs", import.meta.url));
const fixture = join(dir, "seed.mjs");
const stateFile = join(dir, "load-test-state.json");
const seed = { base: "http://127.0.0.1:0", write_plan: "target", plans: [{ pid: "one", tasks: [] }] };
let sequence = 0;

function run(data, limits, expected, only = "read one plan", command = "run", target = "Load write target") {
  const output = join(dir, `result-${++sequence}.json`);
  // Even a regression that enters seed must never contact a real service.
  const args = ["--import", fixture, script, command, "--base", seed.base, "--only", only, "--out", output, ...limits];
  const result = spawnSync(process.execPath, args, {
    cwd: dir,
    encoding: "utf8",
    env: { ...process.env, PATH: dir + ":" + process.env.PATH, REPORT: JSON.stringify(data), TARGET: target },
  });
  assert.equal(result.status, expected, JSON.stringify(limits) + result.stderr + result.stdout);
  if (!existsSync(output)) {
    assert.match(result.stderr, /--(slo-p9[59]-ms|max-error-rate) must be|invalid oha count|--slo-p99-ms requires run|duplicate check (needs a seed|could not confirm)/);
    return null;
  }
  return JSON.parse(readFileSync(output));
}

try {
  writeFileSync(fixture, `
    globalThis.fetch = async (url, {method}) => {
      if (method !== "GET" || url !== "${seed.base}/api/plans/target") throw new Error("unexpected request");
      return Response.json({ name: process.env.TARGET });
    };
  `);
  writeFileSync(stateFile, JSON.stringify({ ...seed, base: "http://other.invalid" }));
  writeFileSync(join(dir, "oha"), '#!/bin/sh\necho called >> calls\nprintf "%s\\n" "$REPORT"\n', { mode: 0o755 });
  const sample = { summary: { requestsPerSec: 9 }, statusCodeDistribution: { 200: 9 }, latencyPercentiles: { p95: 0.25 } };
  const p95 = ["--slo-p95-ms", "250"];
  const p99 = ["--slo-p99-ms", "500"];
  const duplicate = "duplicate check";
  assert.equal(run(sample, p99, 1, duplicate), null);
  writeFileSync(stateFile, JSON.stringify(seed));
  assert.equal(run(sample, p99, 1, duplicate, "run", "other plan"), null);
  for (const invalid of [[], ["-1"], ["NaN"], ["Infinity"], [""]]) {
    assert.equal(run(sample, ["--slo-p99-ms", ...invalid], 1, duplicate), null);
  }
  for (const command of ["seed", "soak", "ramp"]) {
    assert.equal(run(sample, p99, 1, duplicate, command), null);
  }
  for (const limits of [["--slo-p95-ms"], ["--max-error-rate=NaN"], ["--slo-p95-ms", "NaN"], ["--slo-p95-ms", "-1"],
    ["--max-error-rate", "Infinity"], ["--max-error-rate", "1.01"], ["--max-error-rate", ""]]) {
    assert.equal(run(sample, limits, 1), null);
  }
  assert.ok(!existsSync(join(dir, "calls")), "invalid limits must fail before oha runs");
  for (const bad of ["0", -1, 0.5, null]) {
    assert.equal(run({ ...sample, statusCodeDistribution: { 200: bad } }, p95, 1), null);
    assert.equal(run({ ...sample, errorDistribution: { refused: bad } }, p95, 1), null);
  }
  const empty = { ...sample, statusCodeDistribution: {} };
  assert.match(run(empty, p99, 1, duplicate).breaches[0].why, /no HTTP responses/);
  for (const value of [null, undefined, -1, "0.01", true, Number.MAX_VALUE]) {
    const invalid = run({ ...sample, latencyPercentiles: { p99: value } }, p99, 1, duplicate);
    assert.equal(invalid.rows[0].p99_ms, null);
    assert.deepEqual(invalid.breaches, [{ scenario: duplicate, why: "no valid p99 measurement" }]);
  }
  const atLimit = { ...sample, latencyPercentiles: { p99: 0.5 } };
  assert.deepEqual(run(atLimit, ["--slo-p99-ms=500", "--max-error-rate", "0"], 0, duplicate).breaches, []);
  const failed = { ...atLimit, statusCodeDistribution: { 503: 9 } };
  assert.match(run(failed, [...p99, "--max-error-rate", "0"], 1, duplicate).breaches[0].why, /error rate/);
  const justOver = { ...sample, latencyPercentiles: { p99: 0.50001 } };
  assert.match(run(justOver, p99, 1, duplicate).breaches[0].why, /p99 .* > 500 ms/);
  const over = run({ ...sample, latencyPercentiles: { p95: 0.251, p99: 0.50001 } }, [...p95, ...p99], 1, duplicate);
  assert.ok(over.rows[0].p99_ms > 500);
  assert.equal(over.breaches.length, 2);
  assert.match(over.breaches[0].why, /p95 .* > 250 ms/);
  assert.match(over.breaches[1].why, /p99 .* > 500 ms/);
  for (const limits of [p95, ["--slo-p95-ms=250"], ["--max-error-rate", "1"]]) {
    assert.match(run(empty, limits, 1).breaches[0].why, /no HTTP responses/);
  }
  for (const value of [null, undefined, -1, "invalid"]) {
    assert.match(run({ ...sample, latencyPercentiles: { p95: value } }, p95, 1).breaches[0].why, /no valid p95/);
  }
  assert.deepEqual(run(sample, p95, 0).breaches, []);
  assert.match(run({ ...sample, latencyPercentiles: { p95: 0.25001 } }, p95, 1).breaches[0].why, / > 250 ms/);
  const errors = { ...sample, errorDistribution: { refused: 1, "deadline exceeded": 4 } };
  const [row] = run(errors, ["--max-error-rate", "0.1"], 0).rows;
  assert.deepEqual([row.requests, row.attempts, row.errors], [9, 10, 1]);
  assert.match(run(errors, ["--max-error-rate", "0.099"], 1).breaches[0].why, /0.1000/);
  const httpError = { ...sample, statusCodeDistribution: { 200: 8, 500: 1 } };
  assert.match(run(httpError, ["--max-error-rate", "0"], 1).breaches[0].why, /0.1111/);
  console.log("Load gate checks passed");
} finally {
  rmSync(dir, { recursive: true });
}
