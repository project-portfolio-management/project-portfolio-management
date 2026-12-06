// Saved report runs (AU-56). A report with `group_by` (made through the API) answers groups, not rows of fields.

import type {
  GroupedReportRun,
  ReportGroup,
  ReportRun,
} from "#lib/api/ppm-types.js";

/** Whether the run came back grouped. */
export function isGrouped(
  run: ReportRun | GroupedReportRun,
): run is GroupedReportRun {
  return "groups" in run;
}

/** One table row per group and currency, as the CSV has them. Currencies are never added together. */
export interface GroupRow {
  value: string;
  count: number;
  currency: string | null;
  planned: number | null;
  actual: number | null;
  remaining: number | null;
  lines: number;
}

export function groupRows(groups: ReportGroup[]): GroupRow[] {
  return groups.flatMap(({ value, count, money }): GroupRow[] =>
    money.length === 0
      ? [
          {
            value,
            count,
            currency: null,
            planned: null,
            actual: null,
            remaining: null,
            lines: 0,
          },
        ]
      : money.map((m) => ({
          value,
          count,
          currency: m.currency,
          planned: m.planned_minor,
          actual: m.actual_minor,
          remaining: m.remaining_minor,
          lines: m.line_count,
        })),
  );
}
