// Exercise the CLI with deterministic oha reports, without starting a server or generating load.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = mkdtempSync(join(tmpdir(), "load-gate-"));
const script = fileURLToPath(new URL("./load-test.mjs", import.meta.url));
let sequence = 0;

function run(data, limits, expected) {
  const output = join(dir, `result-${++sequence}.json`);
  const result = spawnSync(process.execPath, [script, "run", "--only", "read one plan", "--out", output, ...limits], {
    cwd: dir,
    encoding: "utf8",
    env: { ...process.env, PATH: dir + ":" + process.env.PATH, REPORT: JSON.stringify(data) },
  });
  assert.equal(result.status, expected, JSON.stringify(limits) + result.stderr + result.stdout);
  if (!existsSync(output)) {
    assert.match(result.stderr, /--(slo-p95-ms|max-error-rate) must be|invalid oha count/);
    return null;
  }
  return JSON.parse(readFileSync(output));
}

try {
  writeFileSync(join(dir, "load-test-state.json"), JSON.stringify({ plans: [{ pid: "one", tasks: [] }] }));
  writeFileSync(join(dir, "oha"), '#!/bin/sh\necho called >> calls\nprintf "%s\\n" "$REPORT"\n', { mode: 0o755 });
  const sample = { summary: { requestsPerSec: 9 }, statusCodeDistribution: { 200: 9 }, latencyPercentiles: { p95: 0.25 } };
  const p95 = ["--slo-p95-ms", "250"];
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
