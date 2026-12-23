// The columns of a task board: the states of the plan's workflow, never five fixed ones (AU-189). A task stands under the
// state it is in, also when its plan's workflow does not declare that state, and moves only where the workflow lets it.

import type { PlanWorkflow } from "./api/ppm.js";
import {
  builtInState,
  categoryOf,
  statesOf,
  type StateCategory,
  type TaskState,
} from "./task-state.js";

/** A plan with tasks on the board, and the workflow it follows; null when that could not be read. */
export interface BoardPlan {
  pid: string;
  name: string;
  workflow: PlanWorkflow | null;
}

/** One column: a state, with the plans whose workflow declares it. */
export interface BoardColumn {
  id: string;
  state: TaskState;
  title: string;
  /** Empty for a state that only a task is in. */
  plans: BoardPlan[];
}

/** The states of the plan in its own order, and then any other that one of its tasks is in. */
function statesWithTasks(
  plan: BoardPlan,
  statuses: readonly string[],
): TaskState[] {
  const states = [...statesOf(plan.workflow)];
  for (const key of statuses)
    if (!states.some((s) => s.key === key))
      states.push({
        key,
        label: builtInState(key)?.label ?? key,
        // A state nobody declares counts as started, as the service counts it.
        category: categoryOf(plan.workflow, key) ?? "active",
      });
  return states;
}

const declares = (plan: BoardPlan, key: string): boolean =>
  statesOf(plan.workflow).some((s) => s.key === key);

/** Two plans share a column when the state has the same key, name and meaning in both. */
const idOf = (state: TaskState, title: string): string =>
  `${state.key}/${state.category}/${title}`;

/** The columns for the plans' tasks: every state of every plan, each once. */
export function boardColumns(
  plans: readonly BoardPlan[],
  tasks: readonly { plan_pid: string; status: string }[],
  nameOf: (state: TaskState) => string,
): BoardColumn[] {
  const columns = new Map<string, BoardColumn>();
  for (const plan of plans) {
    const own = tasks.filter((x) => x.plan_pid === plan.pid);
    for (const state of statesWithTasks(
      plan,
      own.map((x) => x.status),
    )) {
      const title = nameOf(state);
      const id = idOf(state, title);
      const column = columns.get(id) ?? { id, state, title, plans: [] };
      if (declares(plan, state.key)) column.plans.push(plan);
      columns.set(id, column);
    }
  }
  return [...columns.values()];
}

const MEANINGS: readonly StateCategory[] = [
  "todo",
  "active",
  "waiting",
  "done",
];

/** The columns of several plans side by side: by what the states mean, and within that as the plans have them. */
export function byMeaning(columns: readonly BoardColumn[]): BoardColumn[] {
  return MEANINGS.flatMap((m) => columns.filter((c) => c.state.category === m));
}

/** The column a task of this plan stands in. */
export function columnOf(
  plan: BoardPlan,
  status: string,
  nameOf: (state: TaskState) => string,
): string {
  const state = statesWithTasks(plan, [status]).find((s) => s.key === status)!;
  return idOf(state, nameOf(state));
}

/**
 * Whether the plan's workflow lets a task move into a column: the plan declares that very state, and the move, when the
 * workflow lists the moves it allows. The service decides in the end; it also knows who may make a move, and the
 * deployment's own limits.
 */
export function mayMove(
  plan: BoardPlan,
  from: string,
  to: BoardColumn,
): boolean {
  if (!to.plans.some((p) => p.pid === plan.pid)) return false;
  const moves = plan.workflow?.workflow.transitions ?? [];
  return (
    moves.length === 0 ||
    moves.some((m) => m.from === from && m.to === to.state.key)
  );
}

/** Whether the plans do not all have the same states. */
export function statesDiffer(
  plans: readonly BoardPlan[],
  columns: readonly BoardColumn[],
): boolean {
  return columns.some(
    (c) => c.plans.length > 0 && c.plans.length < plans.length,
  );
}
