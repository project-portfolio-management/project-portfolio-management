// AU-189: the columns of a task board are the states of the plans' workflows, and no task stands under a state it is not in.
import { describe, expect, it } from "vitest";
import type { PlanWorkflow } from "#lib/api/ppm.js";
import {
  boardColumns,
  byMeaning,
  columnOf,
  mayMove,
  statesDiffer,
  type BoardPlan,
} from "#lib/task-board-view.js";
import type { StateCategory, TaskState } from "#lib/task-state.js";

const plan = (
  pid: string,
  states: Array<[key: string, category: StateCategory, label?: string]>,
  moves: Array<[string, string]> = [],
): BoardPlan => ({
  pid,
  name: `Plan ${pid}`,
  workflow: {
    plan_pid: pid,
    applies_to: "task",
    source: "plan",
    constrained: moves.length > 0,
    workflow: {
      states: states.map(([key, category, label], i) => ({
        key,
        label: label ?? key,
        category,
        wip_limit: null,
        is_initial: i === 0,
        is_terminal: false,
      })),
      transitions: moves.map(([from, to]) => ({ from, to, roles: [] })),
    },
  } satisfies PlanWorkflow,
});
const unread = (pid: string): BoardPlan => ({ pid, name: pid, workflow: null });
const nameOf = (state: TaskState) => state.label;
const task = (plan_pid: string, status: string) => ({ plan_pid, status });
const keys = (columns: { state: TaskState }[]) =>
  columns.map((c) => c.state.key);

const A = plan("a", [
  ["ready", "todo"],
  ["building", "active"],
  ["live", "done"],
]);
const B = plan("b", [
  ["ready", "todo"],
  ["held", "waiting"],
  ["live", "done", "In service"],
]);

describe("the columns of a plan's board", () => {
  it("are the plan's states in its own order", () => {
    expect(keys(boardColumns([A], [], nameOf))).toEqual([
      "ready",
      "building",
      "live",
    ]);
  });

  it("are the built-in states when the workflow could not be read, and those its tasks are in", () => {
    const columns = boardColumns([unread("a")], [task("a", "ready")], nameOf);
    expect(keys(columns)).toEqual([
      "todo",
      "in_progress",
      "in_review",
      "blocked",
      "done",
      "ready",
    ]);
  });

  it("put every task in the state it is in, whatever its plan says of it", () => {
    const tasks = ["ready", "blocked", "gone"].map((s) => task("a", s));
    const columns = boardColumns([A], tasks, nameOf);
    for (const { status } of tasks) {
      const at = columns.find((c) => c.id === columnOf(A, status, nameOf));
      expect(at?.state.key).toBe(status);
    }
    const left = columns.find((c) => c.state.key === "blocked")!;
    expect(left).toMatchObject({ title: "Blocked", plans: [] });
    expect(left.state.category).toBe("waiting");
  });
});

describe("the columns of several plans", () => {
  const columns = byMeaning(
    boardColumns([A, B], [task("b", "blocked"), task("a", "ready")], nameOf),
  );

  it("are each state once, by what it means", () => {
    expect(columns.map((c) => c.title)).toEqual([
      "ready",
      "building",
      "held",
      "Blocked",
      "live",
      "In service",
    ]);
    expect(columns[0]!.plans).toEqual([A, B]);
  });

  it("keep a state apart that has the same key and another name or meaning", () => {
    const C = plan("c", [["ready", "active"]]);
    const both = boardColumns([A, C], [], nameOf);
    expect(keys(both).filter((k) => k === "ready")).toHaveLength(2);
    expect(columnOf(A, "live", nameOf)).not.toBe(columnOf(B, "live", nameOf));
  });

  it("differ only when a plan lacks a state another has", () => {
    expect(statesDiffer([A, B], columns)).toBe(true);
    const twin = { ...A, pid: "a2" };
    expect(statesDiffer([A, twin], boardColumns([A, twin], [], nameOf))).toBe(
      false,
    );
    const odd = boardColumns([A, twin], [task("a", "gone")], nameOf);
    expect(statesDiffer([A, twin], odd)).toBe(false);
  });
});

describe("a move", () => {
  const to = (p: BoardPlan[], key: string, tasks = [task("a", "gone")]) =>
    boardColumns(p, tasks, nameOf).find((c) => c.state.key === key)!;

  it("goes to any state of the task's own plan when the workflow lists no moves", () => {
    expect(mayMove(A, "ready", to([A, B], "live"))).toBe(true);
    expect(mayMove(A, "gone", to([A, B], "ready"))).toBe(true);
  });

  it("never goes to another plan's state, nor to one no workflow declares", () => {
    expect(mayMove(A, "ready", to([A, B], "held"))).toBe(false);
    expect(mayMove(A, "ready", to([A], "gone"))).toBe(false);
  });

  it("is one the workflow lists, when it lists any", () => {
    const strict = plan(
      "a",
      [
        ["ready", "todo"],
        ["building", "active"],
        ["live", "done"],
      ],
      [["ready", "building"]],
    );
    expect(mayMove(strict, "ready", to([strict], "building"))).toBe(true);
    expect(mayMove(strict, "ready", to([strict], "live"))).toBe(false);
    expect(mayMove(strict, "building", to([strict], "ready"))).toBe(false);
  });

  it("goes to a built-in state when the workflow could not be read", () => {
    const u = unread("a");
    expect(mayMove(u, "ready", to([u], "done"))).toBe(true);
  });
});
