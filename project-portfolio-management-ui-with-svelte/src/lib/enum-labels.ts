// Display labels for the closed sets of values the service sends as bare words (a task status,
// a plan kind, a proposal status, ...). The wire value is never shown to a person directly: it
// is looked up in the page catalogue under `l.enum.<group>.<value>`, so it renders in the
// reader's language. A value the catalogue does not know (a custom status, say) is shown as is.

import { t, tDynamic, type StringKey } from "./i18n.svelte.js";
import { PAGE_KEYS } from "./i18n-pages";

export type EnumGroup =
  | "task_status"
  | "kind"
  | "plan_status"
  | "relation"
  | "collection"
  | "proposal_status"
  | "band"
  | "severity"
  | "issue_status"
  | "issue_kind"
  | "cr_status"
  | "cr_kind"
  | "risk_status"
  | "pk_conf"
  | "pk_trend"
  | "pk_status"
  | "pk_zone"
  | "pk_heat"
  | "pk_class"
  | "pk_recur"
  | "pk_cls"
  | "pk_gate"
  | "notify_kind"
  | "notify_channel"
  | "sink_kind"
  | "delivery_status"
  | "gate_decision"
  | "decision_kind"
  | "benefit_category"
  | "benefit_status"
  | "risk_category"
  | "milestone_kind"
  | "note_category"
  | "cadence"
  | "kr_direction"
  | "contour"
  | "link_kind"
  | "case_status"
  | "review_status"
  | "review_scope"
  | "recommendation"
  | "subject"
  | "trigger_kind"
  | "action_kind"
  | "run_outcome"
  | "process_event"
  | "id_scheme"
  | "calendar_source"
  | "threshold_source"
  | "health_preset"
  | "grouping"
  | "booking"
  | "radar_ring"
  | "moscow"
  | "finding"
  | "constraint"
  | "work_class"
  | "health_check"
  | "health_of"
  | "funnel_phase"
  | "forecast_formula"
  | "forecast_lead"
  | "no_drum"
  | "no_buffer_point";

/** Values whose word another part of the interface already has: a list of choices, say. The same word is used for both. */
const SAME_AS: Partial<Record<EnumGroup, Record<string, StringKey>>> = {
  pk_gate: { pre_gate: "p.common.pre_gate" },
  gate_decision: {
    approved: "p.plans.pid.governance.approved",
    approved_with_conditions: "p.plans.pid.governance.approved_with_conditions",
    hold: "p.plans.pid.governance.hold",
    returned: "p.audit.did.returned_to_draft",
    rejected: "p.plans.pid.governance.rejected",
    promoted: "l.enum.proposal_status.promoted",
    committed: "p.frontier.status_committed",
  },
  decision_kind: {
    gate_review: "l.ceo_view.gate_review",
    proposal: "l.ceo_view.proposal",
  },
  benefit_category: {
    cost_saving: "p.plans.pid.governance.cost_saving",
    revenue: "p.plans.pid.governance.revenue",
    risk_reduction: "p.plans.pid.governance.risk_reduction",
    quality: "p.plans.pid.governance.quality",
    compliance: "p.plans.pid.governance.compliance",
    other: "p.plans.pid.governance.other",
  },
  benefit_status: { on_track: "l.ev_view.on_track" },
  risk_category: {
    compliance: "p.plans.pid.governance.compliance",
    other: "p.plans.pid.governance.other",
  },
  note_category: {
    went_well: "p.plans.pid.board.went_well",
    improve: "p.plans.pid.board.improve",
    action: "p.plans.pid.board.action",
    feedback: "p.plans.pid.board.feedback",
  },
  kr_direction: {
    increase: "c.ObjectiveCard.increase",
    decrease: "c.ObjectiveCard.decrease",
    maintain: "c.ObjectiveCard.maintain",
  },
  cadence: {
    daily: "c.KpiCard.daily",
    weekly: "c.KpiCard.weekly",
    monthly: "c.KpiCard.monthly",
    quarterly: "c.KpiCard.quarterly",
  },
  contour: {
    flat: "l.work_view.flat_the_same_each_day",
    front_loaded: "l.work_view.front_loaded_more_at_the",
    back_loaded: "l.work_view.back_loaded_more_at_the",
    bell: "l.work_view.bell_most_in_the_middle",
  },
  link_kind: {
    fs: "p.plans.pid.what_if.finish_to_start",
    ss: "p.plans.pid.what_if.start_to_start",
    ff: "p.plans.pid.what_if.finish_to_finish",
    sf: "p.plans.pid.what_if.start_to_finish",
  },
  case_status: {
    open: "l.escalation.open",
    completed: "l.processes.run_completed",
    cancelled: "l.processes.run_cancelled",
  },
  review_status: {
    invited: "p.reviews.invited",
    accepted: "p.reviews.accepted",
    declined: "p.reviews.declined",
    submitted: "p.reviews.submitted",
    expired: "p.reviews.expired",
    withdrawn: "l.escalation.withdrawn",
  },
  review_scope: {
    internal: "p.reviews.internal",
    external: "p.reviews.external",
  },
  recommendation: {
    advance: "p.reviews.advance",
    hold: "p.reviews.hold",
    reject: "p.reviews.reject",
  },
  subject: {
    plan: "p.watching.kind_plan",
    task: "p.watching.kind_task",
    risk: "p.watching.kind_risk",
    proposal: "p.watching.kind_proposal",
    idea: "p.watching.kind_idea",
    canvas_item: "p.watching.kind_canvas_item",
    budget_line: "p.watching.kind_budget_line",
    scenario: "p.watching.kind_scenario",
    document_version: "p.watching.kind_document_version",
    portfolio: "l.enum.kind.Portfolio",
  },
  trigger_kind: {
    task_moved: "p.automations.task_moved",
    review_submitted: "p.automations.review_submitted",
    plan_stage_changed: "p.automations.plan_stage_changed",
  },
  action_kind: {
    assign: "p.automations.assign",
    add_label: "p.automations.add_label",
    notify: "p.automations.notify",
    schedule_action: "p.automations.schedule_action",
    set_task_status: "p.automations.set_task_status",
    expire_review: "p.automations.expire_review",
  },
  run_outcome: {
    skipped: "l.processes.state_skipped",
    failed: "l.processes.state_failed",
  },
  process_event: {
    step_completed: "l.processes.state_completed",
    step_skipped: "l.processes.state_skipped",
    step_failed: "l.processes.state_failed",
    step_rejected: "l.processes.state_rejected",
    execution_completed: "l.processes.run_completed",
    execution_failed: "l.processes.run_failed",
    execution_rejected: "l.processes.run_rejected",
    execution_cancelled: "l.processes.run_cancelled",
  },
  grouping: {
    role: "p.resources.role",
    skill: "p.resources.skill",
    week: "p.resources.week",
    month: "p.resources.month",
  },
  health_check: { resources: "p.resources.resources" },
  radar_ring: {
    hold: "p.plans.pid.governance.hold",
    unclassified: "p.resources.unclassified",
  },
};

/** The label for `value` in `group`, in the current language. */
export function enumLabel(group: EnumGroup, value: unknown): string {
  const text = typeof value === "string" ? value : String(value);
  const same = SAME_AS[group]?.[text];
  if (same) return t(same);
  const key = `l.enum.${group}.${text}`;
  return PAGE_KEYS.has(key) ? tDynamic(key) : text;
}

/** The label for a code, or the service's own English for a code this page does not know yet. */
export function enumLabelOr(
  group: EnumGroup,
  value: string,
  english: string | null | undefined,
): string {
  const label = enumLabel(group, value);
  return label === value && english ? english : label;
}
