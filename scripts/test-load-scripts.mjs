#!/usr/bin/env node
// Regression tests for load-script error handling and absent-evidence reporting (26 Dec audit #15).

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { call, LongRunningMetrics } from "./long-running-test.mjs";
import { MetricsCollector } from "./distributed-load-test.mjs";

// 1. Long-running test: 0 requests reports null error_rate and null latencies, never 0%.
{
  const m = new LongRunningMetrics();
  const s = m.getSummary();
  assert.equal(s.error_rate, null, "unmeasured error_rate must be null");
  assert.equal(s.latency_ms.p50, null);
  assert.equal(s.latency_ms.p95, null);
  assert.equal(s.latency_ms.p99, null);
  assert.match(m.toMarkdown(), /\| Error Rate \| n\/a \|/);
}

// 2. Distributed load test: 0 observations reports null latencies, never 0ms.
{
  const m = new MetricsCollector();
  const s = m.getSummary();
  assert.equal(s.p50_ms, null);
  assert.equal(s.p95_ms, null);
  assert.equal(s.p99_ms, null);
  assert.equal(s.max_ms, null);
  assert.equal(s.avg_ms, null);
  assert.match(m.toMarkdown(), /\| P95 Latency \| n\/a \|/);
}

// 3. Long-running test: mid-body transport failure after HTTP 200 is recorded as failed, not ok.
{
  const server = createServer((_req, res) => {
    res.writeHead(200, { "content-type": "application/json", "content-length": "100" });
    res.write('{"partial":');
    res.socket.destroy();
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  const { port } = server.address();
  try {
    const m = new LongRunningMetrics();
    const result = await call(m, "GET /api/plans", "GET", "/api/plans", undefined, `http://127.0.0.1:${port}`);
    assert.equal(result.ok, false, "truncated 200 body must not be ok");
    assert.equal(result.status, 0);
    assert.equal(m.successfulRequests, 0);
    assert.equal(m.failedRequests, 1);
    assert.equal(m.errors.length, 1);
  } finally {
    server.close();
  }
}

// 4. load-test.mjs seed fails non-zero if roadmap creation returns 500 (no silent swallow).
{
  let seq = 0;
  const server = createServer((req, res) => {
    let body = "";
    req.on("data", (c) => { body += c; });
    req.on("end", () => {
      if (req.url === "/_health/live") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end('{"ok":true}');
        return;
      }
      if (req.method === "PUT" && req.url.endsWith("/roadmap")) {
        res.writeHead(500, { "content-type": "application/json" });
        res.end('{"error":"simulated roadmap failure"}');
        return;
      }
      seq++;
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify({ pid: `00000000-0000-4000-8000-${String(seq).padStart(12, "0")}` }));
    });
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  const { port } = server.address();
  const dir = mkdtempSync(join(tmpdir(), "ppm-load-seed-"));
  try {
    const run = await new Promise((resolveRun, rejectRun) => {
      const child = spawn(
        process.execPath,
        [
          resolve("scripts/load-test.mjs"),
          "seed",
          "--base", `http://127.0.0.1:${port}`,
          "--plans", "4",
          "--tasks", "1",
          "--state", join(dir, "state.json"),
        ],
        { stdio: ["ignore", "pipe", "pipe"] },
      );
      let stderr = "";
      child.stderr.on("data", (d) => { stderr += d; });
      child.on("error", rejectRun);
      child.on("close", (status) => resolveRun({ status, stderr }));
    });
    assert.notEqual(run.status, 0, "seed must fail when roadmap creation returns 500");
    assert.match(run.stderr, /500/);
  } finally {
    server.close();
    rmSync(dir, { recursive: true, force: true });
  }
}

console.log("load-script verification tests passed");
