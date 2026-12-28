#!/usr/bin/env node
// Chaos test for the service: random faults while a mixed workload runs, then check what must still be true.
//
//   node scripts/chaos-test.mjs --service project-portfolio-management-service-with-rust/target/debug/project-portfolio-management \
//        --database-url postgres://postgres:postgres@127.0.0.1:5432/project_portfolio_management_test \
//        --service-dir project-portfolio-management-service-with-rust [--runtime podman] [--db-container mxi-project-portfolio-management-test-db] \
//        [--seconds 60] [--workers 8] [--seed 1] [--port 5199] [--self-test]
//
// Normally run through `scripts/chaos-test.sh`, which starts Postgres, migrates and builds first.
//
// Faults (all seeded, so a failing seed can be replayed; timing is not deterministic, so a replay is a
// second chance to see it, not a guarantee):
//   - pause the database container for 1-6 s (queries hang; connections stay open),
//   - terminate every client connection of the database (the pool is handed dead connections),
//   - kill -9 the service and start it again (a crash in the middle of requests).
// Not covered: a Postgres crash, a full disk,
// network partitions between hosts, clock jumps, Redis (the container-dev profile uses the in-memory cache),
// and anything on a multi-replica deployment.
//
// What is checked:
//   1. The service answers `/_health/live` again within 30 s of every fault, and exits only when this script kills it.
//   2. Every response is either a success, a client error that the request deserves, or a clean 5xx
//      (500, 502, 503, 504) with a JSON or empty body. Anything else is a violation.
//   3. Every write that was acknowledged (2xx) is still there once the faults stop: acknowledged plans can be
//      read, and every acknowledged goal is in its plan, in order. A write that failed may or may not have
//      landed; the report counts those and does not call them a violation.
//   4. After the last fault the service is healthy and a listing answers 200 in under 2 s.
// Exit code 1 on any violation; the Markdown report and a JSON copy go to stdout and `--report`.

import { spawn, spawnSync } from "node:child_process";
import { createServer } from "node:net";
import { writeFileSync } from "node:fs";

const args = Object.fromEntries(
  process.argv.slice(2).reduce((acc, a, i, all) => {
    if (a.startsWith("--")) acc.push([a.slice(2), all[i + 1] && !all[i + 1].startsWith("--") ? all[i + 1] : "true"]);
    return acc;
  }, []),
);
const need = (k) => args[k] ?? (console.error(`missing --${k}`), process.exit(2));
const service = need("service");
const databaseUrl = need("database-url");
const serviceDir = args["service-dir"] ?? "."; // the working directory the service is started in
const runtime = args.runtime ?? "podman";
const dbContainer = args["db-container"] ?? "mxi-project-portfolio-management-test-db";
const seconds = Number(args.seconds ?? 60);
const workers = Number(args.workers ?? 8);
const seed = Number(args.seed ?? Date.now() % 100000);
const port = Number(args.port ?? 5199);
const base = `http://127.0.0.1:${port}`;
const tag = `chaos-${seed}-${Date.now().toString(36)}`;

// A small seeded generator (mulberry32), so a run can be repeated.
let state = seed >>> 0;
const rand = () => {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const between = (lo, hi) => lo + Math.floor(rand() * (hi - lo + 1));
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const violations = [];
const violate = (msg) => {
  if (violations.length < 50) violations.push(msg);
};
const counts = { ok: 0, client_error: 0, clean_5xx: 0, network_error: 0, timeout: 0 };
const faultAttempts = [];
const slowest = [];

// ---- the service under test -------------------------------------------------------------------
let child = null;
let expectedExit = false;
function startService() {
  expectedExit = false;
  child = spawn(service, ["start"], {
    cwd: serviceDir,
    env: {
      ...process.env,
      APP_ENV: "container-dev",
      DB_URL: databaseUrl,
      PORT: String(port),
      BINDING: "127.0.0.1",
      PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH: "false",
    },
    stdio: ["ignore", "ignore", "pipe"],
  });
  let tail = "";
  child.stderr.on("data", (d) => (tail = (tail + d).slice(-2000)));
  const mine = child;
  child.on("exit", (code, signal) => {
    if (!expectedExit && mine === child) violate(`the service exited on its own (code ${code}, signal ${signal}): ${tail.slice(-400)}`);
  });
}
async function healthy(timeoutMs) {
  const end = Date.now() + timeoutMs;
  while (Date.now() < end) {
    try {
      const r = await fetch(`${base}/_health/live`, { signal: AbortSignal.timeout(2000) });
      if (r.ok) return true;
    } catch {
      /* not yet */
    }
    await sleep(250);
  }
  return false;
}
function container(args, input) {
  const run = spawnSync(runtime, args, { encoding: "utf8", input, timeout: 30000 });
  if (run.status !== 0) {
    throw new Error(`${args[0]} failed: ${run.error?.message ?? run.signal ?? run.status} ${run.stderr?.trim().slice(-300) ?? ""}`);
  }
  return run.stdout.trim();
}

function sql(database, statement, ...options) {
  return container(["exec", "-i", dbContainer, "psql", "-XqAt", "-v", "ON_ERROR_STOP=1",
    "-U", "postgres", "-d", database, ...options, "-f", "-"], statement);
}

// ---- the workload ------------------------------------------------------------------------------
// Each worker owns its plans, so the order of its own goals is known and nothing else touches them.
const acknowledgedPlans = new Map(); // pid -> { goals: [titles acknowledged, in order] }
let unacknowledgedCreates = 0;

async function call(method, path, body) {
  const started = Date.now();
  let res;
  try {
    res = await fetch(base + path, {
      method,
      headers: { "content-type": "application/json" },
      body: body === undefined ? undefined : JSON.stringify(body),
      signal: AbortSignal.timeout(12000),
    });
  } catch (e) {
    const timedOut = e?.name === "TimeoutError";
    counts[timedOut ? "timeout" : "network_error"]++;
    return { failed: true };
  }
  let text;
  try {
    text = await res.text();
  } catch {
    counts.network_error++;
    if (res.ok && method === "POST") violate(`cannot verify acknowledged write to ${path}: incomplete body`);
    return { failed: true };
  }
  const ms = Date.now() - started;
  if (ms > 5000 && slowest.length < 20) slowest.push({ method, path, ms, status: res.status });
  if (res.ok) {
    try {
      const json = JSON.parse(text);
      counts.ok++;
      return { status: res.status, json };
    } catch {
      violate(`${method} ${path}: ${res.status} with a body that is not JSON`);
      return { failed: true };
    }
  }
  if (res.status >= 500) {
    if (![500, 502, 503, 504].includes(res.status)) {
      violate(`${method} ${path}: unexpected ${res.status}`);
    } else {
      try {
        if (text) JSON.parse(text);
        counts.clean_5xx++;
      } catch {
        violate(`${method} ${path}: ${res.status} with a non-JSON body: ${text.slice(0, 120)}`);
      }
    }
    return { failed: true, status: res.status };
  }
  counts.client_error++;
  violate(`${method} ${path}: a valid request got ${res.status}: ${text.slice(0, 160)}`);
  return { failed: true, status: res.status };
}

let stop = false;
async function worker(id) {
  const mine = [];
  let n = 0;
  while (!stop) {
    n++;
    const roll = rand();
    if (roll < 0.25 || mine.length === 0) {
      const name = `${tag} w${id} p${n}`;
      const r = await call("POST", "/api/plans", { kind: "Project", name });
      if (r.json?.pid) {
        acknowledgedPlans.set(r.json.pid, { name, goals: [] });
        mine.push(r.json.pid);
      } else if (r.failed) unacknowledgedCreates++;
      else violate("acknowledged plan create without a pid");
    } else if (roll < 0.6) {
      const pid = mine[between(0, mine.length - 1)];
      const title = `${tag} goal ${id}.${n}`;
      const r = await call("POST", `/api/plans/${pid}/goals`, { title });
      if (!r.failed) acknowledgedPlans.get(pid).goals.push(title);
    } else if (roll < 0.8) {
      await call("GET", `/api/plans/${mine[between(0, mine.length - 1)]}/goals`);
    } else if (roll < 0.9) {
      await call("GET", "/api/plans?limit=20");
    } else {
      await call("GET", `/api/plans/${mine[between(0, mine.length - 1)]}`);
    }
    await sleep(between(5, 40));
  }
}

// ---- the faults --------------------------------------------------------------------------------
async function recoversWithin30s(label) {
  if (!(await healthy(30000))) violate(`${label}: the service was not healthy again 30 s after the fault`);
}
async function chaos() {
  const end = Date.now() + seconds * 1000;
  while (Date.now() < end) {
    await sleep(between(2000, 6000));
    if (Date.now() >= end) break;
    const kind = ["pause_database", "drop_connections", "kill_service"][between(0, 2)];
    const at = new Date().toISOString();
    const attempt = { kind, at, ok: false };
    faultAttempts.push(attempt);
    try {
      if (kind === "pause_database") {
        const ms = between(1000, 6000);
        container(["pause", dbContainer]);
        await sleep(ms);
        container(["unpause", dbContainer]);
        attempt.detail = `${ms} ms`;
      } else if (kind === "drop_connections") {
        const results = sql("postgres",
          "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = 'project_portfolio_management_test' AND backend_type = 'client backend';");
        if (!results || results.split("\n").some((r) => r !== "t")) throw new Error("did not terminate all target connections");
        attempt.detail = "every client connection";
      } else {
        expectedExit = true;
        if (!child.kill("SIGKILL")) throw new Error("service was already stopped");
        await sleep(between(500, 2000));
        startService();
        attempt.detail = "kill -9, restart";
      }
      attempt.ok = true;
    } catch (error) {
      attempt.error = error.message;
      violate(`${kind}: ${attempt.error}`);
      break;
    }
    await recoversWithin30s(kind);
  }
}

// ---- the checks afterwards ---------------------------------------------------------------------
async function verify(victim) {
  // A failed unpause can leave PostgreSQL unreachable even when liveness is green.
  // Do not spend one request timeout per plan trying to verify an invalid run.
  if (faultAttempts.some((attempt) => !attempt.ok)) {
    return { checked: 0, missingPlans: null, missingGoals: null };
  }
  if (!(await healthy(30000))) {
    violate("after the last fault the service never became healthy");
    return { checked: 0, missingPlans: null, missingGoals: null };
  }
  let readErrors = 0;
  let victimMissing = false;
  let missingPlans = 0;
  let missingGoals = 0;
  for (const [pid, plan] of acknowledgedPlans) {
    let goals;
    try {
      const r = await fetch(`${base}/api/plans/${pid}/goals`, { signal: AbortSignal.timeout(10000) });
      if (r.status === 404) {
        missingPlans++;
        if (pid === victim) victimMissing = true;
        else violate(`acknowledged plan ${pid} (${plan.name}) is gone`);
        continue;
      }
      if (!r.ok) throw new Error(`HTTP ${r.status}`);
      goals = (await r.json()).map((g) => {
        if (typeof g.title !== "string") throw new Error("invalid goal");
        return g.title;
      });
    } catch (error) {
      readErrors++;
      violate(`could not verify plan ${pid}: ${error.message}`);
      continue;
    }
    // Every acknowledged goal is present, in the order it was acknowledged. Extra goals are writes that
    // failed to answer but landed, which is allowed.
    let at = 0;
    for (const title of plan.goals) {
      const found = goals.indexOf(title, at);
      if (found < 0) {
        missingGoals++;
        violate(`acknowledged goal "${title}" is missing from plan ${pid} (or out of order)`);
      } else at = found + 1;
    }
  }
  const t = Date.now();
  let listMs = null;
  try {
    const list = await fetch(`${base}/api/plans?limit=5`, { signal: AbortSignal.timeout(10000) });
    if (list.status !== 200 || !Array.isArray(await list.json())) throw new Error("expected a 200 JSON array");
    listMs = Date.now() - t;
    if (listMs > 2000) violate(`a plan listing took ${listMs} ms after the faults stopped (limit 2000)`);
  } catch (error) {
    violate(`a plan listing failed after the faults stopped: ${error.message}`);
  }
  return { checked: acknowledgedPlans.size - readErrors, readErrors, missingPlans, missingGoals, victimMissing, listMs };
}

// ---- run ---------------------------------------------------------------------------------------
// Do not mistake another service's health endpoint for the process we start.
await new Promise((resolve, reject) => {
  const probe = createServer();
  probe.once("error", reject);
  probe.listen(port, "127.0.0.1", () => probe.close(resolve));
});
startService();
if (!(await healthy(60000))) {
  console.error("the service did not start");
  child.kill("SIGKILL");
  process.exit(2);
}
const pool = Array.from({ length: workers }, (_, i) => worker(i));
await chaos();
stop = true;
await Promise.all(pool);
const selfTest = Boolean(args["self-test"]);
let victim;
if (!acknowledgedPlans.size) violate("no acknowledged plans to verify");
if (selfTest && acknowledgedPlans.size && faultAttempts.every((attempt) => attempt.ok)) {
  const [pid] = acknowledgedPlans.keys();
  try {
    const deleted = sql("project_portfolio_management_test",
      "DELETE FROM plans WHERE pid = :'victim' RETURNING pid;", "-v", `victim=${pid}`);
    if (deleted !== pid) throw new Error("expected exactly one deleted plan");
    victim = pid;
  } catch (error) {
    violate(`self-test deletion failed: ${error.message}`);
  }
}
const result = await verify(victim);
if (selfTest && !result.victimMissing) violate("self-test did not detect the deliberately removed plan");
expectedExit = true;
child.kill("SIGTERM");

const faults = faultAttempts.filter((attempt) => attempt.ok);
const summary = { seed, seconds, workers, selfTest, victim, counts, faultAttempts, faults: faults.length, unacknowledgedCreates, result, violations };
const lines = [
  `# Chaos ${selfTest ? "self-test" : "test"} (seed ${seed}, ${seconds} s, ${workers} workers)`,
  "",
  "| | |",
  "|---|---|",
  `| Faults | ${["pause_database", "drop_connections", "kill_service"].map((k) => `${k} ${faults.filter((f) => f.kind === k).length}`).join(", ")} |`,
  `| Requests | ok ${counts.ok}, clean 5xx ${counts.clean_5xx}, network errors ${counts.network_error}, timeouts ${counts.timeout}, unexpected client errors ${counts.client_error} |`,
  `| Acknowledged plans checked | ${result.checked} (missing ${result.missingPlans ?? "n/a"}; missing goals ${result.missingGoals ?? "n/a"}; unreadable ${result.readErrors ?? "n/a"}) |`,
  `| Creates that got no answer | ${unacknowledgedCreates} (may or may not have landed; not a violation) |`,
  `| Plan listing after the faults | ${result.listMs ?? "n/a"} ms |`,
  `| Violations | ${violations.length} |`,
  ...violations.map((v) => `\n- ${v}`),
  slowest.length ? `\nSlow requests (over 5 s): ${JSON.stringify(slowest.slice(0, 5))}` : "",
];
console.log(lines.join("\n"));
if (args.report) writeFileSync(args.report, JSON.stringify(summary, null, 2));
process.exit(violations.length ? 1 : 0);
