// What a state of a task means. A plan's workflow may name its states as it likes, so "finished" is read from the state's
// category, never from the word `done` (AU-168 in the service; the same rule here).

import type { PlanWorkflow } from "./api/ppm.js";

export type StateCategory =
  PlanWorkflow["workflow"]["states"][number]["category"];

/** A state as a workflow gives it, as far as the pages here read it. */
export type TaskState = Pick<
  PlanWorkflow["workflow"]["states"][number],
  "key" | "label" | "labels" | "category"
> & { wip_limit?: number | null };

/** The states of a plan that names none of its own, with the labels the service gives them. */
const BUILT_IN: readonly TaskState[] = [
  { key: "todo", label: "To do", category: "todo" },
  { key: "in_progress", label: "In progress", category: "active" },
  { key: "in_review", label: "In review", category: "active" },
  { key: "blocked", label: "Blocked", category: "waiting" },
  { key: "done", label: "Done", category: "done" },
];

/** The built-in state of this key, if there is one. */
export function builtInState(key: string): TaskState | undefined {
  return BUILT_IN.find((s) => s.key === key);
}

/**
 * Whether a state is a built-in one with the service's own label, so that the catalogue has the word for it. A state that
 * someone renamed is theirs, in a plan's workflow and in the deployment's default alike: the service does not say which of
 * the two is in force when the plan has none of its own.
 */
export function isSeeded(state: { key: string; label: string }): boolean {
  return builtInState(state.key)?.label === state.label;
}

/** A state's category: as the plan's workflow says, else as the built-in states have it, else undefined. */
export function categoryOf(
  workflow: PlanWorkflow | null | undefined,
  status: string,
): StateCategory | undefined {
  return (
    workflow?.workflow.states.find((s) => s.key === status)?.category ??
    builtInState(status)?.category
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
): readonly TaskState[] {
  return workflow?.workflow.states ?? BUILT_IN;
}
