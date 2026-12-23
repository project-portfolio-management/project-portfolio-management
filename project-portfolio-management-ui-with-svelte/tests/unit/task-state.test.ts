// "Finished" is read from what a state means, never from the word `done`, and the flow chart draws every state.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { PlanWorkflow } from "#lib/api/ppm.js";
import type { FlowSample } from "#lib/api/tba.js";
import { bandsOf, inBand, stackedStates } from "#lib/cumulative-flow-view.js";
import {
  categoryOf,
  isFinished,
  isSeeded,
  type StateCategory,
} from "#lib/task-state.js";
import { read, svelteFiles } from "./svelte-ast";

const flow = (...states: Array<[string, StateCategory]>): PlanWorkflow => ({
  plan_pid: "p",
  applies_to: "task",
  source: "plan",
  constrained: false,
  workflow: {
    states: states.map(([key, category], i) => ({
      key,
      label: key,
      category,
      wip_limit: null,
      is_initial: i === 0,
      is_terminal: false,
    })),
    transitions: [],
  },
});
const sample = (counts: Record<string, number>): FlowSample => ({
  at_ms: 0,
  counts,
  total: Object.values(counts).reduce((a, b) => a + b, 0),
  done: 0,
  work_in_progress: 0,
});
const OWN = flow(["ready", "todo"], ["building", "active"], ["live", "done"]);

describe("a task's state", () => {
  it("is finished when its category is", () => {
    expect(isFinished(OWN, "live")).toBe(true);
    expect(isFinished(OWN, "building")).toBe(false);
    // Work from before the workflow keeps the built-in meaning.
    expect(isFinished(OWN, "done")).toBe(true);
    expect(isFinished(flow(["done", "active"]), "done")).toBe(false);
    expect(isFinished(null, "done")).toBe(true);
    expect(isFinished(null, "live")).toBe(false);
    expect(categoryOf(null, "live")).toBeUndefined();
  });

  it("is the service's own when its label is the one the service gives it", () => {
    const source = readFileSync(
      "../project-portfolio-management-service-with-rust/src/workflow.rs",
      "utf8",
    );
    const from = source.indexOf("pub fn built_in_task()");
    const states = [
      ...source
        .slice(from, source.indexOf("pub fn built_in_issue()", from))
        .matchAll(/state\("(\w+)", "([^"]+)"/g),
    ];
    expect(states).toHaveLength(5);
    for (const [, key, label] of states)
      expect(isSeeded({ key: key!, label: label! })).toBe(true);
    expect(isSeeded({ key: "todo", label: "Queue" })).toBe(false);
    expect(isSeeded({ key: "ready", label: "Ready" })).toBe(false);
  });

  it("no component compares a task's state with the word done", () => {
    const found = svelteFiles().filter((file) =>
      /\bstatus\s*[!=]==?\s*["']done["']/.test(read(file).source),
    );
    expect(found).toEqual([]);
  });
});

describe("the bands of the cumulative flow", () => {
  it("are the board's states from the bottom up, as before, without a workflow", () => {
    expect(bandsOf(null, []).map((b) => [b.id, b.slot])).toEqual([
      ["done", 1],
      ["in_review", 2],
      ["in_progress", 3],
      ["blocked", 4],
      ["todo", 5],
    ]);
  });

  it("are the plan's own states, by what they mean", () => {
    const zero = { todo: 0, in_progress: 0, in_review: 0, blocked: 0, done: 0 };
    const samples = [sample({ ...zero, ready: 2, building: 1, live: 3 })];
    const bands = bandsOf(OWN, samples);
    expect(bands.map((b) => b.id)).toEqual(["live", "building", "ready"]);
    expect(bands.map((b) => inBand(samples[0]!, b))).toEqual([3, 1, 2]);
  });

  it("hold every task, also in a state that nobody declares", () => {
    const samples = [sample({ ready: 1, gone: 2, done: 4 })];
    const states = stackedStates(OWN, samples).map((s) => s.key);
    expect(states).toEqual(["done", "live", "gone", "building", "ready"]);
    const all = bandsOf(OWN, samples).reduce(
      (n, b) => n + inBand(samples[0]!, b),
      0,
    );
    expect(all).toBe(samples[0]!.total);
  });

  it("are one for each meaning when there are more states than colours", () => {
    const many = flow(
      ["idea", "todo"],
      ["ready", "todo"],
      ["building", "active"],
      ["testing", "active"],
      ["held", "waiting"],
      ["live", "done"],
    );
    const s = sample({ idea: 1, ready: 1, building: 1, testing: 2, live: 5 });
    const bands = bandsOf(many, [s]);
    expect(bands.map((b) => [b.id, b.slot, inBand(s, b)])).toEqual([
      ["done", 1, 5],
      ["active", 2, 3],
      ["waiting", 3, 0],
      ["todo", 4, 2],
    ]);
  });
});
