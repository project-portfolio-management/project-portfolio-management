// The audit trail's actions in words (`/auditor`, AU-145). The service records each action as a code ("budget_line_released").
// Its words are what the action is about and what happened to it ("Budget line: released"), each from the catalogue, so a
// few hundred actions need a few hundred words and not a sentence each. The filter still asks the service for the code.
import { i18n, t, tDynamic, type StringKey } from "./i18n.svelte.js";

/** What each action is about, and what happened. `tests/unit/audit-view.test.ts` holds it against the service's source. */
const ACTIONS: Record<string, Record<string, string>> = {
  access: { access_confirmed: "confirmed", access_recorded: "recorded" },
  access_review: { access_review_read: "read" },
  adoption: { adoption_recorded: "recorded" },
  allocation: {
    allocation_added: "added",
    allocation_committed: "committed",
    allocation_removed: "removed",
    allocation_resolved: "resolved",
    allocation_handed_over: "handed_over",
    allocation_released: "released",
  },
  announcement: {
    announcement_edited: "changed",
    announcement_published: "published",
    announcement_retracted: "withdrawn",
  },
  approval: {
    approval_requested: "requested",
    approval_withdrawn: "withdrawn",
    approval_approved: "approved",
    approval_rejected: "rejected",
  },
  attachment: {
    attachment_added: "added",
    attachment_refused_by_scan: "refused_by_scan",
    attachment_removed: "removed",
  },
  automation: {
    automation_created: "created",
    automation_deleted: "removed",
    automation_enabled: "turned_on",
    automation_disabled: "turned_off",
    automation_fired: "ran",
    automation_shifted_dependent: "dependent_moved",
  },
  availability: { availability_set: "set", availability_removed: "removed" },
  benefit: {
    benefit_classified: "classified",
    benefit_declared: "added",
    benefit_realized: "realized",
    benefit_validated: "validated",
  },
  break_glass: {
    break_glass_opened: "opened",
    break_glass_access: "used",
    break_glass_revoked: "revoked",
  },
  budget_actual: { budget_actual_recorded: "recorded" },
  budget_baseline: { budget_baseline_approved: "approved" },
  budget_line: {
    budget_line_created: "created",
    budget_line_released: "released",
  },
  budget_line_allocation: { budget_line_allocation_set: "set" },
  budget_line_estimate: { budget_line_estimate_set: "set" },
  budget_line_source: { budget_line_funding_source_set: "set" },
  buffer: {
    buffer_red: "red",
    project_buffer_set: "set",
    buffer_snapshot_taken: "recorded",
    buffer_plan_frozen: "frozen",
  },
  buffer_action: {
    buffer_recovery_action_recorded: "recorded",
    buffer_recovery_action_closed: "closed",
  },
  bulk_export: { bulk_export: "exported" },
  bulk_import: {
    bulk_import_requested: "requested",
    bulk_import_finished: "finished",
  },
  bulk_job: {
    bulk_job_cancel_requested: "cancel_requested",
    bulk_job_cancelled: "cancelled",
  },
  import_row: { import_row_rejected: "rejected" },
  business_case: { business_case_target_set: "set" },
  calendar: { calendar_set: "set" },
  canvas: { canvas_created: "created", canvas_deleted: "removed" },
  canvas_item: {
    canvas_item_added: "added",
    canvas_item_updated: "changed",
    canvas_item_deleted: "removed",
    canvas_item_promoted: "promoted",
  },
  capacity_commitment: { capacity_commitment_set: "set" },
  ceremony: { ceremony_held: "held" },
  change_request: {
    change_request_drafted: "drafted",
    change_request_edited: "changed",
    change_request_relinked: "relinked",
    change_request_submitted: "submitted",
    change_request_under_review: "under_review",
    change_request_approved: "approved",
    change_request_rejected: "rejected",
    change_request_baselined: "baselined",
    change_request_implemented: "implemented",
    change_request_withdrawn: "withdrawn",
  },
  comment: {
    comment_added: "added",
    comment_edited: "changed",
    comment_deleted: "removed",
  },
  component: {
    component_created: "created",
    component_updated: "changed",
    component_deleted: "removed",
  },
  contingent_worker: { contingent_worker_set: "set" },
  control: { control_registered: "added", control_withdrawn: "withdrawn" },
  standard_controls: { standard_controls_registered: "added" },
  control_reading: { control_reading_recorded: "recorded" },
  control_action: {
    control_action_recorded: "recorded",
    control_action_converted: "converted",
  },
  cost_code: { cost_code_mapped: "linked" },
  cost_rate: { cost_rate_added: "added" },
  cost_rate_table: { cost_rate_table_created: "created" },
  custom_field: {
    custom_field_declared: "added",
    custom_field_withdrawn: "withdrawn",
  },
  custom_values: { custom_fields_set: "set" },
  cutover: {
    cutover_decision_drafted: "drafted",
    cutover_decision_opened: "opened",
    cutover_decision_new_version: "new_version",
    cutover_cosigned: "cosigned",
    cutover_decided: "decided",
  },
  cutover_criteria: {
    cutover_criteria_edited: "changed",
    cutover_criteria_published: "published",
    cutover_criterion_marked: "assessed",
  },
  deescalation: { deescalation_criterion_added: "added" },
  deescalation_evidence: { deescalation_evidence_recorded: "recorded" },
  delivery_confidence: { delivery_confidence_set: "set" },
  delivery_exception: {
    delivery_exception_opened: "opened",
    delivery_exception_updated: "changed",
    delivery_exception_worsened: "worsened",
    delivery_exception_closed: "closed",
  },
  delivery_model: { delivery_model_set: "set" },
  dependency: { dependency_added: "added", dependency_removed: "removed" },
  deployment: {
    deployment_bound: "bound",
    deployment_renamed: "renamed",
    deployment_exported: "exported",
  },
  go_live: { deployment_go_live_moved: "moved" },
  deployment_move: {
    deployment_move_requested: "requested",
    deployment_move_approved: "approved",
    deployment_move_refused: "refused",
  },
  devops_event: { devops_event_ingested: "received" },
  director_pack: {
    director_pack_drafted: "drafted",
    director_pack_drafted_by_schedule: "drafted_by_schedule",
    director_pack_reissue_drafted: "reissue_drafted",
    director_pack_reviewed: "reviewed",
    director_pack_issued: "issued",
  },
  pack_schedule: {
    director_pack_schedule_created: "created",
    director_pack_schedule_updated: "changed",
    director_pack_schedule_failed: "failed",
  },
  pack_subscription: { director_pack_subscription_set: "set" },
  document: { document_created: "created" },
  document_version: {
    document_version_created: "created",
    document_version_edited: "changed",
    document_version_submitted: "submitted",
    document_version_approved: "approved",
    document_version_returned_to_draft: "returned_to_draft",
    document_version_made_effective: "made_effective",
    document_version_superseded: "superseded",
  },
  ev_method: { earned_value_method_set: "set" },
  percent_method: { percent_complete_method_set: "set" },
  effort: { effort_recorded: "recorded" },
  non_working: { non_working_recorded: "recorded" },
  escalation: {
    escalation_raised: "created",
    escalation_acknowledged: "acknowledged",
    escalation_level_raised: "level_raised",
    escalation_resolved: "resolved",
    escalation_withdrawn: "withdrawn",
  },
  escalation_level: { escalation_level_set: "set" },
  framework: {
    framework_created: "created",
    framework_updated: "changed",
    framework_deleted: "removed",
    framework_linked: "linked",
    framework_unlinked: "unlinked",
  },
  funding: { funding_allocation_recorded: "recorded" },
  funding_source: {
    funding_source_created: "created",
    funding_source_updated: "changed",
  },
  gate: { gate_planned: "planned", gate_reviewed: "reviewed" },
  guest: { guest_granted: "given", guest_revoked: "revoked" },
  hammock: { hammock_enabled: "turned_on", hammock_disabled: "turned_off" },
  hammock_link: {
    hammock_link_added: "added",
    hammock_link_removed: "removed",
  },
  handling_mark: { handling_mark_set: "set" },
  idea: {
    idea_captured: "added",
    idea_voted: "voted",
    idea_converted: "converted",
    idea_dismissed: "dismissed",
    idea_from_canvas_item: "from_canvas",
  },
  issue: {
    issue_raised: "added",
    issue_changed: "changed",
    issue_removed: "removed",
  },
  issue_type: { issue_type_added: "added", issue_type_changed: "changed" },
  plan_issue_types: { plan_issue_types_changed: "changed" },
  key_person: {
    key_person_recorded: "recorded",
    key_person_removed: "removed",
  },
  key_result: {
    key_result_declared: "added",
    key_result_checked_in: "checked_in",
    key_result_updated: "changed",
    key_result_deleted: "removed",
  },
  kpi: { kpi_defined: "added", kpi_updated: "changed", kpi_deleted: "removed" },
  kpi_reading: { kpi_reading_added: "added" },
  labour: { labour_costs_recorded: "recorded" },
  lesson: { lesson_recorded: "recorded", lesson_withdrawn: "withdrawn" },
  meeting: {
    meeting_planned: "planned",
    meeting_held: "held",
    meeting_cancelled: "cancelled",
  },
  meeting_tasks: { meeting_tasks_created: "created" },
  milestone: {
    milestone_added: "added",
    milestone_completed: "completed",
    milestone_reopened: "reopened",
    milestone_rescheduled: "moved",
    milestone_signed_off: "signed_off",
  },
  milestone_signoff: {
    milestone_signoff_required_set: "set",
    milestone_signoff_withdrawn: "withdrawn",
  },
  milestone_links: { milestone_links_set: "set" },
  mspdi: {
    mspdi_import: "imported",
    mspdi_batch_import: "batch_imported",
    mspdi_export: "exported",
  },
  jira: { jira_import: "imported" },
  asana: { asana_import: "imported" },
  sink: {
    notification_sink_created: "created",
    notification_sink_deleted: "removed",
  },
  objective: {
    objective_created: "created",
    objective_updated: "changed",
    objective_linked: "linked",
    objective_deleted: "removed",
    objective_from_canvas_item: "from_canvas",
  },
  onboarding: {
    onboarding_case_opened: "opened",
    onboarding_case_completed: "completed",
    onboarding_case_cancelled: "cancelled",
  },
  onboarding_item: { onboarding_item_updated: "changed" },
  onboarding_template: {
    onboarding_template_set: "set",
    onboarding_template_deleted: "removed",
  },
  organization: {
    organization_created: "created",
    organization_changed: "changed",
  },
  organization_role: {
    organization_role_added: "added",
    organization_role_changed: "changed",
  },
  outbox: { outbox_erased: "erased" },
  audit_trail: { oversight_auditor_trail_read: "read" },
  audit_feed: { oversight_audit_feed_read: "read" },
  evidence_pack: { oversight_evidence_pack_exported: "exported" },
  phase: { phase_changed: "changed" },
  plan: {
    created: "created",
    updated: "changed",
    deleted: "removed",
    merged: "merged",
    merged_into: "merged_into",
    exported: "exported",
  },
  plan_access: { plan_access_changed: "changed" },
  plan_link: { plan_link_added: "added", plan_link_removed: "removed" },
  plan_modules: { plan_modules_changed: "changed" },
  plan_role: { plan_role_added: "added", plan_role_removed: "removed" },
  plan_template: {
    plan_template_saved: "saved",
    plan_template_revised: "changed",
    plan_template_instantiated: "instantiated",
    plan_template_synced: "synced",
    plan_template_deleted: "removed",
  },
  drum: { portfolio_drum_set: "set" },
  primary_aim: { primary_aim_set: "set" },
  strategic_aim: {
    strategic_aim_marked: "set",
    strategic_aim_unmarked: "removed",
  },
  process: {
    process_defined: "created",
    process_versioned: "new_version",
    process_retired: "retired",
    process_started: "started",
    process_completed: "completed",
    process_rejected: "rejected",
    process_cancelled: "cancelled",
    process_failed: "failed",
  },
  programme: {
    programme_triaged: "triaged",
    programme_paused: "paused",
    programme_resumed: "resumed",
    programme_stopped: "stopped",
  },
  proposal: {
    proposal_created: "created",
    proposal_updated: "changed",
    proposal_submitted: "submitted",
    proposal_in_review: "under_review",
    proposal_approved: "approved",
    proposal_rejected: "rejected",
    proposal_promoted: "promoted",
  },
  tradeoff: { proposal_tradeoff_set: "set" },
  roadmap: {
    public_roadmap_created: "created",
    public_roadmap_changed: "changed",
    public_roadmap_imported: "imported",
    public_roadmap_reviewed: "reviewed",
    public_roadmap_translated: "translated",
    public_roadmap_order_changed: "reordered",
  },
  roadmap_item: {
    public_roadmap_item_added: "added",
    public_roadmap_item_changed: "changed",
    public_roadmap_item_moved: "moved",
    public_roadmap_item_removed: "removed",
    public_roadmap_item_translated: "translated",
  },
  roadmap_category: {
    roadmap_category_created: "created",
    roadmap_category_changed: "changed",
  },
  roadmap_family: { roadmap_family_changed: "changed" },
  raci: {
    raci_set: "set",
    raci_handed_over: "handed_over",
    raci_released: "released",
    raci_already_held: "already_held",
  },
  register: { register_incomplete_warning: "incomplete" },
  report: { report_saved: "saved", report_deleted: "removed" },
  report_run: {
    report_run_scheduled: "scheduled",
    report_run_failed: "failed",
  },
  report_schedule: {
    report_schedule_created: "created",
    report_schedule_deleted: "removed",
  },
  reporting_method: { reporting_method_changed: "changed" },
  resource_role: { resource_role_set: "set" },
  retention: { retention_purged: "erased" },
  review: {
    review_invited: "invited",
    review_accepted: "accepted",
    review_declined: "declined",
    review_submitted: "submitted",
    review_withdrawn: "withdrawn",
  },
  risk: {
    risk_raised: "added",
    risk_updated: "changed",
    risk_escalated: "escalated",
    risk_handed_over: "handed_over",
    risk_from_canvas_item: "from_canvas",
  },
  risk_mitigation: {
    risk_mitigation_created: "created",
    risk_mitigation_updated: "changed",
    risk_mitigation_deleted: "removed",
  },
  risk_cost: { risk_cost_impact_set: "set" },
  risk_delay: { risk_schedule_impact_set: "set" },
  satisfaction: { satisfaction_recorded: "recorded" },
  scenario: {
    scenario_created: "created",
    scenario_generated: "generated",
    scenario_committed: "committed",
    scenario_rolled_back: "rolled_back",
  },
  schedule: { schedule_baselined: "baselined" },
  scheduled_action: {
    scheduled_action_created: "created",
    scheduled_action_fired: "ran",
    scheduled_action_cancelled: "cancelled",
  },
  scheduled_job: {
    scheduled_job_started: "started",
    scheduled_job_finished: "finished",
  },
  scorecard: {
    scorecard_created: "created",
    scorecard_from_template: "from_template",
  },
  scorecard_kpis: { scorecard_kpis_set: "set" },
  scoring: { scoring_inputs_set: "set" },
  skill_pool: {
    skill_pool_created: "created",
    skill_pool_updated: "changed",
    skill_pool_peer_linked: "linked",
    skill_pool_peer_unlinked: "unlinked",
  },
  slot: { slot_planned: "planned", slot_removed: "removed" },
  snapshot: { snapshot_taken: "recorded" },
  sprint: { sprint_created: "created", sprint_committed: "committed" },
  sprint_note: {
    sprint_note_added: "added",
    sprint_note_converted: "converted",
  },
  start: { start_refused: "refused", start_override: "allowed_over_limit" },
  start_queue: { start_queue_withdrawn: "withdrawn" },
  status_cadence: { status_cadence_set: "set" },
  status_update: {
    status_update_posted: "published",
    status_update_reminded: "reminded",
  },
  person_data: {
    subject_exported: "exported",
    subject_erased: "erased",
    subject_pseudonymised: "pseudonymised",
  },
  task: {
    task_created: "created",
    task_updated: "changed",
    task_bulk_edited: "bulk_edited",
    task_moved: "moved",
    task_moved_plan: "moved_plan",
    task_copied: "copied",
    task_deleted: "removed",
    task_closed_as_duplicate: "duplicate",
    task_assigned: "assigned",
    task_leveled: "leveled",
    task_handed_over: "handed_over",
  },
  assignment: { task_assignment_set: "set" },
  task_contour: { task_contour_set: "set" },
  task_cost: { task_cost_added: "added", task_cost_removed: "removed" },
  task_estimate: { task_estimate_set: "set" },
  task_ccpm: { task_ccpm_estimate_set: "set" },
  task_order: { task_order_set: "set" },
  task_relation: {
    task_relation_added: "added",
    task_relation_removed: "removed",
  },
  task_schedule: { task_schedule_updated: "changed" },
  threshold: {
    threshold_set: "set",
    threshold_removed: "removed",
    threshold_exception_opened: "exception_opened",
    threshold_attached_to_exception: "attached",
    threshold_decision: "decided",
  },
  timesheet: {
    timesheet_submitted: "submitted",
    timesheet_approved: "approved",
    timesheet_rejected: "rejected",
  },
  time_zone: { today_time_zone_changed: "changed" },
  tolerance: { tolerance_set: "set", tolerance_removed: "removed" },
  tpc: { tpc_recorded: "recorded" },
  value: { value_observed: "recorded" },
  webhook: { webhook_redelivered: "resent" },
  workflow: {
    workflow_registered: "added",
    workflow_changed: "changed",
    workflow_withdrawn: "withdrawn",
  },
  working_time: {
    working_time_declared: "set",
    working_time_replaced: "replaced",
  },
};

/** Subjects that another part of the interface already has a word for. */
const SAME_AS: Record<string, StringKey> = {
  plan: "p.watching.kind_plan",
  task: "p.watching.kind_task",
  risk: "p.watching.kind_risk",
  risk_mitigation: "p.risk_edit.f_mitigation",
  proposal: "p.watching.kind_proposal",
  idea: "p.watching.kind_idea",
  canvas_item: "p.watching.kind_canvas_item",
  budget_line: "p.watching.kind_budget_line",
  scenario: "p.watching.kind_scenario",
  document_version: "p.watching.kind_document_version",
  phase: "p.phase.heading",
  sprint: "p.plans.pid.board.sprint",
  gate: "p.director_pack.c_gate",
  milestone: "p.calendar.milestone",
};

const BY_CODE: ReadonlyMap<string, readonly [about: string, did: string]> =
  new Map(
    Object.entries(ACTIONS).flatMap(([about, codes]) =>
      Object.entries(codes).map(([code, did]) => [code, [about, did]] as const),
    ),
  );

/** Every action this version has words for. */
export const KNOWN_ACTIONS: ReadonlySet<string> = new Set(BY_CODE.keys());

/** The action in the reader's language, or `null` for one this version does not know. */
export function actionWords(code: string): string | null {
  const known = BY_CODE.get(code);
  if (!known) return null;
  const [about, did] = known;
  const same = SAME_AS[about];
  const subject = same ? t(same) : tDynamic(`p.audit.about.${about}`);
  return `${subject}: ${tDynamic(`p.audit.did.${did}`)}`;
}

/** The actions to filter by, in the order of their words: every one known here, any other in the rows shown, and the one chosen, which filters also when
 * no row is left. */
export function actionChoices(
  inRows: readonly string[],
  chosen = "",
): { code: string; words: string }[] {
  const order = new Intl.Collator(i18n.locale);
  return [
    ...new Set([...KNOWN_ACTIONS, ...inRows, ...(chosen ? [chosen] : [])]),
  ]
    .map((code) => ({ code, words: actionWords(code) ?? code }))
    .sort((a, b) => order.compare(a.words, b.words));
}
