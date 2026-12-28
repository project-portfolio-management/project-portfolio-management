// Exercise the command's JSON and exit status without a database or a listening service.
import assert from "node:assert/strict";
import childProcess from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import net from "node:net";
import { syncBuiltinESMExports } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "fixture") {
  const scenario = process.argv[3];
  childProcess.spawn = () => ({ stderr: { on() {} }, on() {}, kill: () => true });
  childProcess.spawnSync = (_, args, { input }) => {
    if (scenario === "failed pause" || scenario === "failed delete") return { status: 1 };
    if (input?.includes("pg_terminate_backend")) return { status: 0, stdout: "f\n" };
    assert.ok(input.includes("RETURNING pid") && args.includes("victim=p1"));
    return { status: 0, stdout: scenario === "no deletion" ? "" : "p1\n" };
  };
  net.createServer = () => ({ once() {}, listen(port, host, ready) { ready(); }, close(done) { done(); } });
  syncBuiltinESMExports();
  let created = 0;
  globalThis.fetch = async (url, options) => {
    if (options?.method === "POST") {
      if (scenario === "bad 503") return new Response("{bad", { status: 503 });
      return Response.json({ pid: "p" + ++created });
    }
    if (scenario === "bad listing" && url.endsWith("?limit=5")) return new Response("{");
    if (!url.endsWith("/goals")) return Response.json([]);
    if (scenario === "bad listing") return Response.json([]);
    if (scenario === "failed read") throw new Error("connection closed");
    if (scenario === "malformed") return new Response("not JSON");
    if (scenario === "busy") return new Response("", { status: 503 });
    if (scenario === "wrong plan" && url.includes("/p1/")) return Response.json([]);
    return new Response("", { status: 404 });
  };
  globalThis.setTimeout = (callback) => setImmediate(callback);
  await import("./chaos-test.mjs");
} else {
  const dir = mkdtempSync(join(tmpdir(), "chaos-test-"));
  let sequence = 0;
  function run(scenario, ...extra) {
    const report = join(dir, `report-${++sequence}.json`);
    const child = childProcess.spawnSync(process.execPath, [
      fileURLToPath(import.meta.url), "fixture", scenario, "--service", "stub", "--database-url", "stub",
      "--report", report, "--seconds", "0", "--workers", "1", ...extra,
    ], { encoding: "utf8", timeout: 5000 });
    assert.equal(child.status, scenario === "self-test" ? 0 : 1, scenario + child.stderr);
    return JSON.parse(readFileSync(report));
  }
  try {
    for (const scenario of ["failed read", "malformed", "busy"]) {
      const { result } = run(scenario);
      assert.equal(result.readErrors, 1);
      assert.equal(result.missingPlans, 0);
      assert.equal(result.checked, 0);
    }
    assert.equal(run("bad listing").result.listMs, null);
    assert.equal(run("bad 503").counts.clean_5xx, 0);
    assert.equal(run("missing").result.missingPlans, 1);
    for (const scenario of ["failed delete", "no deletion", "wrong plan", "failed read"]) {
      assert.equal(run(scenario, "--self-test", "--workers", "2").result.victimMissing, false);
    }
    const check = run("self-test", "--self-test");
    assert.ok(check.selfTest && check.result.victimMissing);
    for (const [scenario, seed, kind] of [["failed pause", "0", "pause_database"], ["failed drop", "8", "drop_connections"]]) {
      const r = run(scenario, "--workers", "0", "--seconds", "10", "--seed", seed);
      assert.equal(r.faults, 0);
      assert.equal(r.result.missingPlans, null);
      assert.equal(r.faultAttempts[0].kind, kind);
      assert.ok(r.faultAttempts[0].error);
    }
    console.log("Chaos report checks passed");
  } finally {
    rmSync(dir, { recursive: true });
  }
}
