// What a state of a task means. A plan's workflow may name its states as it likes, so "finished" is read from the state's
// category, never from the word `done` (AU-168 in the service; the same rule here).

import type { PlanWorkflow } from "./api/ppm.js";

export type StateCategory =
  PlanWorkflow["workflow"]["states"][number]["category"];

/** The states of a plan that names none of its own, in the board's order, as the service has them. */
const BUILT_IN: ReadonlyArray<{ key: string; category: StateCategory }> = [
  { key: "todo", category: "todo" },
  { key: "in_progress", category: "active" },
  { key: "in_review", category: "active" },
  { key: "blocked", category: "waiting" },
  { key: "done", category: "done" },
];

/** The labels the service gives the built-in states. */
const SEEDED_LABEL: Record<string, string> = {
  todo: "To do",
  in_progress: "In progress",
  in_review: "In review",
  done: "Done",
  blocked: "Blocked",
};

/**
 * Whether a state is a built-in one with the service's own label, so that the catalogue has the word for it. A state that
 * someone renamed is theirs, in a plan's workflow and in the deployment's default alike: the service does not say which of
 * the two is in force when the plan has none of its own.
 */
export function isSeeded(state: { key: string; label: string }): boolean {
  return SEEDED_LABEL[state.key] === state.label;
}

/** A state's category: as the plan's workflow says, else as the built-in states have it, else undefined. */
export function categoryOf(
  workflow: PlanWorkflow | null | undefined,
  status: string,
): StateCategory | undefined {
  return (
    workflow?.workflow.states.find((s) => s.key === status)?.category ??
    BUILT_IN.find((s) => s.key === status)?.category
  );
}

/** Whether a task in this state is finished. Without a workflow to hand, only the built-in state is. */
export function isFinished(
  workflow: PlanWorkflow | null | undefined,
  status: string,
): boolean {
  return categoryOf(workflow, status) === "done";
}

/** The states in force: the workflow's own, else the built-in ones. */
export function statesOf(
  workflow: PlanWorkflow | null | undefined,
): ReadonlyArray<{ key: string; category: StateCategory }> {
  return workflow?.workflow.states ?? BUILT_IN;
}
