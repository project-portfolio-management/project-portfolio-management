// Lists the service cuts at a fixed number of rows (AU-183). Where its answer does not say that it was cut, a list as long as
// the cut may have been, and the reader is told so.

/** How many rows the service answers at most, by list. Each number is the service's own. */
export const CUT_AT = {
  /** `GET /api/ideas`, the most voted first. */
  ideas: 200,
  /** `GET /api/proposals`, the newest first. */
  proposals: 200,
  /** `GET /api/plans/bulk-jobs`, the newest first. */
  jobs: 200,
  /** `GET /api/plans/review-queue`, the oldest first. */
  held: 500,
  /** `GET /api/approvals`, the newest first. */
  approvals: 500,
  /** `GET /api/email-deliveries`: the most that may be asked for. */
  emails: 500,
  /** Any list that is a plain array, such as a plan's risks and its milestones (the service's paging layer). */
  plain: 500,
} as const;

/** The number a list stops at when it is as long as the service's cut, else null. */
export function stopsAt(
  rows: readonly unknown[] | null | undefined,
  cut: number,
): number | null {
  return rows && rows.length >= cut ? rows.length : null;
}

/** The number a plan's task list stops at when the service says that more follow, else null. */
export function tasksStopAt(answer: {
  tasks: readonly unknown[];
  truncated?: boolean;
}): number | null {
  return answer.truncated ? answer.tasks.length : null;
}

/** As {@link tasksStopAt}, for a plan's issues. */
export function issuesStopAt(answer: {
  issues: readonly unknown[];
  truncated?: boolean;
}): number | null {
  return answer.truncated ? answer.issues.length : null;
}

/** What an answer made from a plan's tasks says of the tasks it was made from (AU-172). */
export interface BoardRead {
  /** The plan's live tasks. */
  tasks: number;
  /** How many of them were read. */
  tasks_read: number;
  truncated: boolean;
}

/** Of several answers about one plan, what the first that was cut read; null when each read every task, or does not say. */
export function boardCut(
  ...boards: readonly (BoardRead | null | undefined)[]
): BoardRead | null {
  return boards.find((b) => b?.truncated) ?? null;
}
