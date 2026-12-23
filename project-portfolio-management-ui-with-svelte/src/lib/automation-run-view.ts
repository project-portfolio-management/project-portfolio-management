// What one run of an automation did (`/automations`, AU-145). The service stores it as a small record whose fields depend on
// the action ("from" and "to", "label", "reason"). It is said in the reader's language here. A reason the service writes that
// is not in the list below, such as a database error, stays its own English sentence and is marked as one.
import { enumLabel } from "./enum-labels.js";
import { t, type StringKey } from "./i18n.svelte.js";
import { formatDate, formatDateTime } from "./locale-format.js";

const REASONS: [RegExp, StringKey][] = [
  [
    /^no (assignee_ref|status|recipient_ref|action_kind|in_days|label)$/,
    "p.automations.run_incomplete",
  ],
  [/ only applies to a task$/, "p.automations.run_only_task"],
  [/ only applies to plan_timeframe_changed$/, "p.automations.run_only_dates"],
  [/^task no longer live$/, "p.automations.run_task_gone"],
  [/^task already in that status$/, "p.automations.run_same_state"],
  [/^recipient_opted_out$/, "p.automations.run_opted_out"],
  [/^in_days is outside the range of dates$/, "p.automations.run_bad_days"],
  [/^plan already carries that label$/, "p.automations.run_has_label"],
  [/^no parseable target_date change$/, "p.automations.run_no_dates"],
  [/^no dependent plans$/, "p.automations.run_no_dependents"],
  [/^unknown action_kind /, "p.automations.run_unknown_action"],
];

/** The words for what a run did, and whether they are the service's own English. */
export function runDetail(detail: unknown): {
  text: string;
  fromService: boolean;
} {
  const d = (detail ?? {}) as Record<string, unknown>;
  const text = (v: unknown): string | null =>
    typeof v === "string" && v !== "" ? v : null;
  const who = text(d.recipient_ref);
  const reason = text(d.reason);
  if (reason) {
    const key = REASONS.find(([is]) => is.test(reason))?.[1];
    const words = key ? t(key) : reason;
    return {
      text: who ? `${who}: ${words}` : words,
      fromService: !key,
    };
  }
  const state = (v: unknown) => (text(v) ? enumLabel("task_status", v) : "—");
  const day = (v: unknown) => (text(v) ? formatDate(String(v)) : "—");
  const { shifts, moved } = d;
  const parts = [
    text(d.to) && `${state(d.from)} → ${state(d.to)}`,
    who && t("p.automations.run_notified", { who }),
    text(d.label) &&
      t("p.automations.run_labelled", { label: String(d.label) }),
    text(d.due_at) &&
      t("p.automations.run_scheduled", {
        when: formatDateTime(String(d.due_at)),
      }),
    Array.isArray(shifts) &&
      (Array.isArray(moved)
        ? t("p.automations.run_moved", {
            count: moved.length,
            total: shifts.length,
          })
        : t("p.automations.run_proposed", { count: shifts.length })),
    typeof d.delta_days === "number" &&
      t("p.automations.run_shift", {
        start: day(d.proposed_start),
        end: day(d.proposed_end),
        days: d.delta_days,
      }),
    d.already_violated === true && t("p.automations.run_violated"),
  ].filter(Boolean);
  return {
    text: parts.join(" · ") || t("p.automations.run_other"),
    fromService: false,
  };
}
