// The bands of the cumulative flow diagram, from the states of the plan's own workflow (AU-168). Every task that the
// samples count is in a band, whatever its state is called.

import type { PlanWorkflow } from "./api/ppm.js";
import type { FlowSample } from "./api/tba.js";
import { categoryOf, statesOf, type StateCategory } from "./task-state.js";

/** The palette has this many colours, and a colour is never used twice in one chart. */
export const COLOURS = 5;

/** One band: the states it counts, and its colour. */
export interface Band {
  id: string;
  /** Set when the band is all the states of one meaning, not one state. */
  category: StateCategory | null;
  states: string[];
  slot: number;
}

/** From the bottom of the chart: finished work only ever grows, and what has not started lies on top. */
const STACK: readonly StateCategory[] = ["done", "active", "waiting", "todo"];

/** Every state of the chart from the bottom up: those in force, and any other that a sample counts a task in. */
export function stackedStates(
  workflow: PlanWorkflow | null | undefined,
  samples: readonly FlowSample[],
): Array<{ key: string; category: StateCategory }> {
  const states = [...statesOf(workflow)];
  for (const sample of samples)
    for (const [key, count] of Object.entries(sample.counts))
      if (count > 0 && !states.some((s) => s.key === key))
        // A state nobody declares counts as started, as the service counts it.
        states.push({
          key,
          label: key,
          category: categoryOf(workflow, key) ?? "active",
        });
  return STACK.flatMap((c) => states.filter((s) => s.category === c).reverse());
}

/** One band for each state, or, when there are more states than colours, one for each meaning. */
export function bandsOf(
  workflow: PlanWorkflow | null | undefined,
  samples: readonly FlowSample[],
): Band[] {
  const states = stackedStates(workflow, samples);
  if (states.length <= COLOURS)
    return states.map((s, i) => ({
      id: s.key,
      category: null,
      states: [s.key],
      slot: i + 1,
    }));
  return STACK.map((category, i) => ({
    id: category,
    category,
    states: states.filter((s) => s.category === category).map((s) => s.key),
    slot: i + 1,
  }));
}

/** How many tasks a sample counts in a band. */
export function inBand(sample: FlowSample, band: Band): number {
  return band.states.reduce((n, key) => n + (sample.counts[key] ?? 0), 0);
}
