// PPM wire shapes and the small pure helpers that format or reshape them (CQ-9: split out of ppm.ts).
// `ppm.ts` re-exports everything here, so `#lib/api/ppm.js` imports are unchanged.

import type { Collection, Goal } from "./types";
import type {
  RoadmapItem,
  ShownTranslations,
} from "#lib/product-roadmap-view.js";
import type { BoardRead } from "#lib/list-stops.js";
import { t } from "../i18n.svelte.js";

// ---- wire shapes (mirroring the service responses) ----

/** `POST /api/plans/{pid}/risks`; checked against the service's schema by `client-bodies.test.ts` (CQ-9). */
export interface CreateRiskBody {
  title: string;
  probability: number;
  impact: number;
  category?: string | null;
  description?: string | null;
  mitigation?: string | null;
  owner_ref?: string | null;
  review_date?: string | null;
  /** Why it was scored so; kept with the first score in the history (OF-3), at most 500 characters. */
  reason?: string | null;
}

/** `PUT /api/plans/{pid}/risks/{risk_pid}`: only the fields that change; one left out keeps what is stored. */
export interface RiskUpdateBody {
  status?: string;
  probability?: number;
  impact?: number;
  mitigation?: string;
  review_date?: string;
  /** Why the score changed; kept with the score history (OF-3), at most 500 characters. */
  reason?: string;
}

/** One row of a risk's score history, oldest first (`GET /api/plans/{pid}/risks/{risk_pid}/scores`, OF-3). */
export interface RiskScoreRow {
  probability: number;
  impact: number;
  score: number;
  recorded_at: string;
  actor: string | null;
  reason: string | null;
  /** The first score known when the history began, not the risk's past. */
  backfilled: boolean;
}

/** `POST /api/plans/{pid}/tasks`. */
export interface CreateTaskBody {
  title: string;
  assignee_ref?: string | null;
  component_pid?: string | null;
  custom?: Record<string, unknown> | null;
  description?: string | null;
  due_date?: string | null;
  duration_days?: number | null;
  flow_type?: string | null;
  parent_task_pid?: string | null;
  points?: number | null;
  sprint_pid?: string | null;
  start_date?: string | null;
  status?: string | null;
}

/** `POST /api/plans/{pid}/milestones`. */
export interface CreateMilestoneBody {
  name: string;
  due: string;
  kind?: string | null;
}

/** `POST /api/scenarios`. */
export interface CreateScenarioBody {
  name: string;
  plan_pids?: string[];
  proposal_pids?: string[];
  must_include?: string[];
  budget_cap_minor?: number | null;
  currency?: string | null;
  description?: string | null;
}

/** `POST /api/proposals`. */
export interface CreateProposalBody {
  title: string;
  kind_target: string;
  currency?: string | null;
  external_ask?: boolean;
  requested_minor?: number | null;
  sponsor_ref?: string | null;
  strategic_rationale?: string | null;
  summary?: string | null;
  tradeoff?: string | null;
}

/** `POST /api/ideas`. */
export interface CreateIdeaBody {
  title: string;
  pitch?: string | null;
  tags?: string[];
}

/** `POST /api/plans/{pid}/budget-lines`. */
export interface CreateBudgetLineBody {
  category: string;
  currency: string;
  description: string;
  planned_minor: number;
  funding_source_pid?: string | null;
  gate?: string | null;
  period_end?: string | null;
  period_start?: string | null;
}

/** `POST /api/plans/{pid}/benefits`. */
export interface CreateBenefitBody {
  title: string;
  category: string;
  currency?: string | null;
  expected_on?: string | null;
  target_minor?: number | null;
  target_note?: string | null;
}

/** `POST /api/plans/{pid}/allocations`. */
export interface CreateAllocationBody {
  percent: number;
  booking?: string | null;
  end_date?: string | null;
  person_ref?: string;
  placeholder?: boolean;
  requested?: boolean;
  role?: string | null;
  skills_required?: string[];
  start_date?: string | null;
}

/** `POST /api/plans/{pid}/gate-reviews`. */
export interface ReviewGateBody {
  gate: string;
  decision: string;
  approver_ref?: string | null;
  conditions?: string | null;
}

/** `POST /api/objectives`. */
export interface CreateObjectiveBody {
  title: string;
  description?: string | null;
  period?: string | null;
}

/** `POST /api/objectives/{pid}/key-results`. */
export interface CreateKeyResultBody {
  title: string;
  metric: string;
  direction: string;
  start_value: number;
  target_value: number;
  currency?: string | null;
  owner_ref?: string | null;
  tolerance?: number | null;
  unit?: string | null;
}

/** `PUT /api/key-results/{pid}`. */
export interface UpdateKeyResultBody {
  title: string;
  target_value: number;
  due_date?: string | null;
  owner_ref?: string | null;
  tolerance?: number | null;
  unit?: string | null;
}

/** `PUT /api/kpis/{pid}`. */
export interface UpdateKpiBody {
  name: string;
  red_value: number;
  target_value: number;
  cadence?: string | null;
  description?: string | null;
  objective_pid?: string | null;
  owner_ref?: string | null;
  unit?: string | null;
}

/** `POST /api/kpis`. */
export interface CreateKpiBody extends UpdateKpiBody {
  direction: string;
  plan_pid?: string | null;
}

/** `POST /api/reports`. */
export interface CreateReportBody {
  name: string;
  collection: string;
  fields: string[];
  filters?: unknown;
  group_by?: string | null;
}

/** `POST /api/plans/{pid}/sprints`. */
export interface CreateSprintBody {
  name: string;
  starts_on: string;
  ends_on: string;
}

/** `POST /api/plans/{pid}/escalations`. */
export interface RaiseEscalationBody {
  title: string;
  reason_kind?: string;
  description?: string | null;
  tolerance_dimension?: string | null;
  level?: number | null;
  escalated_to?: string | null;
  owner_ref?: string | null;
  respond_by?: string | null;
  risk_pid?: string | null;
}

/** `POST /api/plans/{pid}/benefits/{b_pid}/realize`. */
export interface RealizeBenefitBody {
  amount_minor?: number | null;
  note?: string | null;
  status?: string | null;
}

/** `POST /api/plans/{pid}/sprints/{s_pid}/notes`. */
export interface CreateSprintNoteBody {
  category: string;
  body: string;
}

export interface Proposal {
  pid: string;
  title: string;
  summary: string | null;
  kind_target: Collection;
  sponsor_ref: string | null;
  strategic_rationale: string | null;
  requested_minor: number | null;
  currency: string | null;
  status:
    "draft" | "submitted" | "in_review" | "approved" | "rejected" | "promoted";
  promoted_plan_pid: string | null;
  /** An ask from the sponsor (EX-13): approving it needs a named trade-off. */
  external_ask: boolean;
  /** What the ask displaces; `null` when none is named. */
  tradeoff: string | null;
}

export interface DemandHit {
  source: "plan" | "proposal";
  pid: string;
  name: string;
  score: number;
}

export interface Idea {
  pid: string;
  title: string;
  pitch: string | null;
  tags: string[] | unknown;
  votes: number;
  status: "open" | "converted" | "dismissed";
  converted_proposal_pid: string | null;
}

export interface GateJourney {
  stage: string | null;
  next_gate: string | null;
  reviews: {
    pid: string;
    gate: string;
    decision: string;
    conditions: string | null;
    approver_ref: string | null;
    decided_at: string;
  }[];
}

export interface Risk {
  pid: string;
  title: string;
  description?: string | null;
  status: string;
  probability: number;
  impact: number;
  exposure: number;
  owner_ref: string | null;
  mitigation: string | null;
  review_date: string | null;
  escalated_at: string | null;
  /** Simulation inputs (schedule risk and cost risk); one probability is shared. */
  task_pid?: string | null;
  /** Business days the risk adds to its task. */
  schedule_impact_days?: number | null;
  probability_percent?: number | null;
  cost_impact_minor?: number | null;
  cost_currency?: string | null;
}

export interface BudgetBoard {
  lines: {
    pid: string;
    category: string;
    description: string;
    currency: string;
    planned_minor: number;
    actual_minor: number;
    /** Low and high final cost for cost risk; the planned amount is the likely one. */
    low_minor?: number | null;
    high_minor?: number | null;
    /** The funding source the line draws on (DP-6); absent or null for none. */
    funding_source_pid?: string | null;
    /** The funding allocation the line draws on (EX-12); absent or null for none. */
    funding_allocation_pid?: string | null;
    /** The gate a stage-gated tranche is held until; null for an ordinary line. */
    gate?: string | null;
    /** When a gated line was released; null while held. */
    released_at?: string | null;
  }[];
  totals: {
    currency: string;
    planned_minor: number;
    actual_minor: number;
    variance_minor: number;
  }[];
}

export interface GovernanceSummary {
  pid: string;
  name: string;
  stage: string | null;
  next_gate: string | null;
  gate_reviews: number;
  latest_review: { gate: string; decision: string; decided_at: string } | null;
  risks: {
    open: number;
    materialized: number;
    max_exposure: number | null;
    total_exposure: number;
  };
  budget: BudgetBoard["totals"];
}

export interface ScheduleView {
  portfolio_pid: string;
  items: {
    pid: string;
    kind: string;
    name: string;
    stage: string | null;
    start: string | null;
    end: string | null;
    on_critical_path: boolean;
  }[];
  edges: {
    pid: string;
    predecessor_pid: string;
    successor_pid: string;
    /** Business days; negative is a lead. */
    lag_days: number;
  }[];
  violations: {
    edge_pid: string;
    predecessor: string;
    successor: string;
    earliest_start: string;
    actual_start: string;
  }[];
  critical_path: string[];
  undated: string[];
}

export interface Milestone {
  pid: string;
  name: string;
  due: string;
  done: boolean;
  overdue: boolean;
}

// ---- Scheduling canon views (SC-6 .. SC-9) ----

/** One of the fourteen schedule health checks (SC-9). */
export interface HealthCheck {
  id: number;
  key: string;
  name: string;
  of_what: string;
  count: number;
  of: number;
  value: number | null;
  threshold: {
    op: string;
    limit: number | null;
    unit: "percent" | "milli" | "days";
  };
  /** Null when the check cannot be computed (never a pass). */
  pass: boolean | null;
  reason: string | null;
  offenders: { pid: string; title: string | null }[];
  note: string | null;
}

/** `GET /api/plans/{pid}/schedule-health`. */
export interface ScheduleHealth {
  name: string;
  disclaimer: string;
  preset: string;
  thresholds: { values: Record<string, number>; source: string };
  plan_pid: string;
  as_of: string;
  calendar: string;
  baseline: { version: number; taken: string } | null;
  tasks: number;
  checks: HealthCheck[];
  passed: number;
  failed: number;
  not_computable: number;
  all_pass: boolean;
  note: string;
}

export interface LevelingRun {
  person: string;
  person_ref: string | null;
  masked?: boolean;
  from: string;
  to: string;
  demand: number | null;
  capacity: number | null;
  tasks: { pid: string; title: string | null }[];
  reason?: string | null;
}

export interface LevelingMove {
  pid: string;
  title: string | null;
  person: string;
  person_ref: string | null;
  masked?: boolean;
  from_start: string;
  to_start: string;
  scheduled_start: string;
  from_finish: string;
  to_finish: string;
  /** Business days the start moves later. */
  delay_days: number;
  critical: boolean;
  float_before: number;
  float_after: number;
  because_of: string;
}

/** `GET /api/plans/{pid}/leveling` (advice only). */
export interface LevelingProposal {
  advisory: boolean;
  calendar: string;
  allow_critical: boolean;
  load_percent: number;
  moves: LevelingMove[];
  effects: {
    pid: string;
    title: string | null;
    moved: string;
    /** Business days the start moved; positive is later. */
    start_days: number;
    /** Business days the finish moved; positive is later. */
    finish_days: number;
  }[];
  over_allocated: LevelingRun[];
  unresolved: LevelingRun[];
  finish_before: string | null;
  finish_after: string | null;
  /** Business days the project finish moves. */
  finish_delay_days: number;
  critical_moved: boolean;
  truncated: boolean;
  /** People with work on a day no availability range covers (CF-7): neither over nor within capacity there. */
  capacity_undeclared: {
    person: string;
    person_ref: string | null;
    masked?: boolean;
  }[];
  note: string;
}

export interface LevelingApplyResult {
  requested: number;
  ok: number;
  refused: number;
  results: { pid: string; result: "ok" | "refused"; note: string | null }[];
  finish_before: string | null;
  finish_after: string | null;
  /** Business days the project finish moved. */
  finish_delay_days: number;
}

export interface ResourceRow {
  key: string;
  demand_fte: number;
  named_fte: number;
  placeholder_fte: number;
  proposed_fte: number;
  /** Null for skills: supply is not known for them. */
  supply_fte: number | null;
  gap_fte: number | null;
  headcount: number;
}

export interface ResourcePeriod {
  from: string;
  to: string;
  /** Calendar days in the period, both ends included. */
  days: number;
  rows: ResourceRow[];
  total_demand_fte: number;
  total_placeholder_fte: number;
  total_proposed_fte: number;
}

/** A ways-of-working or governance framework record (`/api/ways-of-working`, `/api/governance-frameworks`). */
export interface Framework {
  pid: string;
  name: string;
  description: string | null;
  scope: "organization" | "plan";
  owner_plan_pid: string | null;
  plans_using: number;
  /** The version shown: the record's current one, or in `FrameworkInForce` the one the plan follows (CF-4). */
  version?: number;
  // Ways of working.
  methodology?: string;
  cadence_days?: number | null;
  wip_limit?: number | null;
  definition_of_ready?: string | null;
  definition_of_done?: string | null;
  ceremonies?: { name: string; cadence: string; purpose?: string | null }[];
  // Governance.
  decision_model?: string;
  review_cadence_days?: number | null;
  reporting_cadence_days?: number | null;
  escalation_path?: { level: number; body: string; trigger: string }[];
  decision_rights?: {
    decision: string;
    decides: string;
    consulted?: string | null;
  }[];
  forums?: { name: string; cadence: string; purpose?: string | null }[];
}

/** `GET /api/plans/{pid}/ways-of-working` and `…/governance-framework`: what is in force and where it came from. */
export interface FrameworkInForce {
  plan_pid: string;
  source: "own" | "inherited" | "none";
  from_plan_pid: string | null;
  ways_of_working?: Framework | null;
  governance_framework?: Framework | null;
  reason: string | null;
  /** The record's current version (CF-4). */
  latest_version?: number | null;
  /** The plan follows an older version than the record now has; moving it is a deliberate act. */
  behind?: boolean;
}

/** One version of a framework (`GET /api/<family>/{pid}/versions`): its text then, and who follows it now. */
export type FrameworkVersion = Omit<
  Framework,
  "scope" | "owner_plan_pid" | "plans_using" | "pid"
> & {
  version: number;
  current: boolean;
  created_by: string | null;
  created_at: string;
  plans_following: number;
};

/** `GET /api/<family>/{pid}/versions`, newest first. */
export interface FrameworkVersions {
  framework_pid: string;
  current_version: number;
  versions: FrameworkVersion[];
}

/** One link on a plan (`/api/plans/{pid}/links`). */
export interface PlanLink {
  pid: string;
  kind: string;
  url: string;
  label: string;
  system: string | null;
  external_id: string | null;
}

export type FrameworkFamily = "ways-of-working" | "governance-frameworks";

export type EscalationStatus =
  "open" | "acknowledged" | "resolved" | "withdrawn";

/** One escalation (`/api/plans/{pid}/escalations`, `/api/escalations`). */
export interface Escalation {
  pid: string;
  plan_pid: string;
  plan_name?: string | null;
  title: string;
  description: string | null;
  reason_kind: string;
  tolerance_dimension: string | null;
  level: number;
  escalated_to: string | null;
  owner_ref: string | null;
  status: EscalationStatus;
  raised_by: string | null;
  raised_on: string;
  respond_by: string | null;
  outcome: string | null;
  response: string | null;
  resolved_on: string | null;
  age_days: number;
  overdue: boolean;
  /** The risk of the same plan it is about (OF-3b); absent or null for none. */
  risk_pid?: string | null;
  /** What was left out of the single read, such as the risk where the plan's risks are switched off. */
  omitted?: { name: string; reason: string }[];
  /** Only on the single-escalation read. */
  events?: {
    event: string;
    level: number;
    actor: string | null;
    note: string | null;
    at: string;
    /** The risk as it stood, when raised and at each level; null for none, or when it was deleted by then. */
    risk?: EscalatedRisk | null;
  }[];
}

/** A risk as it stood when an escalation naming it was raised or went up a level (OF-3b). */
export interface EscalatedRisk {
  title: string;
  description: string | null;
  mitigation: string | null;
  status: string;
  probability: number;
  impact: number;
}

/** `GET /api/escalations`. */
export interface EscalationRegister {
  escalations: Escalation[];
  counts: Record<string, number>;
  overdue: number;
}

/** `GET`/`PUT /api/plans/{pid}/escalations/{epid}/acknowledgement` (CF-4): the acknowledgement at the current level. */
export interface EscalationAcknowledgement {
  escalation_pid: string;
  plan_pid: string;
  level: number;
  /** A reference (`person:…`), not a name; `null` when the service recorded none. */
  acknowledged_by: string | null;
  acknowledged_at: string;
  note: string | null;
}

/** `PUT …/acknowledgement` body: a note is optional (a blank one is stored as none). */
export interface AcknowledgeEscalationBody {
  note?: string;
}

/** `GET`/`PUT /api/plans/{pid}/escalations/{epid}/resolution` (CF-4): a record, never overwritten. */
export interface EscalationResolution {
  escalation_pid: string;
  plan_pid: string;
  outcome: string | null;
  response: string | null;
  resolved_on: string | null;
  resolved_by: string | null;
  resolved_at: string | null;
}

/** `PUT …/resolution` body. */
export interface ResolveEscalationBody {
  outcome: string;
  response: string;
}

/** One programme in `GET /api/register-completeness` (EX-1). */
export interface RegisterProgramme {
  plan_pid: string;
  name: string;
  complete: boolean;
  score_pct: number;
  present: number;
  applicable: number;
  /** Field keys (`sro`, `partners`, …) that apply and are missing. */
  missing: string[];
  /** Field keys that are not asked of this programme. */
  not_applicable: string[];
}

/** `GET /api/register-completeness` (EX-1). `note` is the service's English and is not shown. */
export interface RegisterCompleteness {
  enforced: boolean;
  programmes: RegisterProgramme[];
  fields: string[];
  note?: string;
}

export type ToleranceStatus = "green" | "amber" | "red" | "unknown" | "not_set";

/** One dimension of a plan's tolerances (`GET /api/plans/{pid}/tolerances`). */
export interface ToleranceDimension {
  dimension: "time" | "schedule" | "cost" | "risk" | "resources";
  unit: string;
  basis: string;
  status: ToleranceStatus;
  limit: number | null;
  amber_from_percent?: number;
  measured?: number | null;
  usage_percent?: number | null;
  reason?: string | null;
  source: "own" | "inherited" | "none";
  from_plan_pid?: string | null;
  note?: string | null;
  /** Live escalations that cite this dimension. */
  open_escalations?: number;
  /** Red, and nobody has escalated it. */
  escalation_needed?: boolean;
}

/** A plan's tolerances in force, measured and coloured. */
export interface TolerancePicture {
  plan_pid: string;
  plan_name: string;
  overall: ToleranceStatus;
  /** Some red dimension has no live escalation. */
  escalation_needed?: boolean;
  as_of: string;
  dimensions: ToleranceDimension[];
  how_to_read: string;
}

/** `GET /api/tolerances`: every readable plan with a tolerance, worst first. */
export interface ToleranceBoard {
  plans: TolerancePicture[];
  truncated: boolean;
  measured_at_most: number;
  note: string;
}

/** An approval process definition (`GET /api/processes`). The list has no `steps`. */
export interface ProcessDefinition {
  pid: string;
  name: string;
  current_version: number;
  steps?: {
    kind: "approve" | "todo" | "notify";
    person_ref: string;
    title: string;
  }[];
}

/** A run of a process (`GET /api/process-executions`; the detail adds `steps` and `log`). */
export interface ProcessRun {
  pid: string;
  process_pid: string;
  process_name?: string | null;
  version: number;
  subject_kind: string;
  subject_pid: string;
  status: "running" | "completed" | "rejected" | "cancelled" | "failed";
  current_step: number;
  started_by: string;
  finished_at: string | null;
  note?: string | null;
  steps?: {
    index: number;
    kind: "approve" | "todo" | "notify";
    person_ref: string;
    title: string;
    state:
      "pending" | "waiting" | "completed" | "skipped" | "rejected" | "failed";
  }[];
  log?: {
    step: number | null;
    event: string;
    actor: string | null;
    note: string | null;
    at: string;
  }[];
}

/** `GET /api/resource-plan/role-tasks`: the open tasks of the people in a role. */
export interface RoleTasks {
  role: string;
  people: {
    person_ref: string;
    tasks: {
      pid: string;
      title: string;
      status: string;
      due_date: string | null;
      plan_pid: string;
      plan_name: string;
    }[];
  }[];
  tasks: number;
  /** Tasks in plans the reader cannot read: counted, never shown. */
  omitted_unreadable: number;
  truncated: boolean;
}

/** `GET /api/resource-plan`. */
export interface ResourcePlan {
  scope: { kind: string; name?: string };
  from: string;
  to: string;
  period: "week" | "month";
  group_by: "role" | "skill";
  overlapping: boolean;
  periods: ResourcePeriod[];
  placeholders: {
    allocation_pid: string;
    plan_pid: string;
    role: string | null;
    percent: number;
    start_date: string | null;
    end_date: string | null;
    booking: string;
  }[];
  people_by_role: Record<string, string[]> | null;
  masked: boolean;
  note: string;
}

export interface RiskTask {
  pid: string;
  title: string | null;
  optimistic: number;
  likely: number;
  pessimistic: number;
  source: "estimated" | "fallback" | "milestone";
  widened: boolean;
  criticality_bp: number;
  sensitivity: number | null;
}

/** `GET /api/plans/{pid}/schedule-risk`. */
export interface ScheduleRisk {
  plan_pid: string;
  calendar: string;
  assumptions: {
    seed: number;
    iterations: number;
    max_iterations: number;
    distribution: "triangular" | "pert";
    fallback_band_percent: number;
    correlation: string;
    independence: string;
    durations: string;
    tasks_using_fallback: string[];
    fallback: string;
  };
  cpm_finish: string | null;
  percentiles: { p: number; finish: string }[];
  cpm_finish_confidence_bp: number;
  earliest: string | null;
  latest: string | null;
  histogram: { date: string; count: number }[];
  tasks: RiskTask[];
  events: {
    used: {
      risk_pid: string;
      title: string;
      task_pid: string;
      probability_percent: number;
      /** Business days it adds. */
      impact_days: number;
    }[];
    skipped: { risk_pid: string; title: string; reason: string }[];
    risks_without_schedule_fields: number;
  };
  unscheduled: { pid: string; title: string | null; reason: string }[];
  note: string;
}

// ---- Cost-risk and joint cost-and-schedule Monte Carlo ----

export interface CostLineResult {
  pid: string;
  plan: string;
  description?: string;
  category?: string;
  low: number;
  likely: number;
  high: number;
  actual: number;
  source: "estimated" | "fallback";
  widened: boolean;
  sensitivity: number | null;
}

export interface CostCurrencyResult {
  currency: string;
  budget_minor: number;
  spent_minor: number;
  mean_minor: number;
  percentiles: { p: number; minor: number }[];
  budget_confidence_bp: number;
  min_minor: number;
  max_minor: number;
  histogram: { from_minor: number; to_minor: number; count: number }[];
  lines: CostLineResult[];
  events: {
    risk: string;
    plan: string;
    title: string | null;
    probability_bp: number;
    impact_minor: number;
    hit_bp: number;
  }[];
  plans: {
    plan: string;
    name: string | null;
    budget_minor: number;
    mean_minor: number;
  }[];
}

export interface CostRiskAssumptions {
  seed: number;
  iterations: number;
  max_iterations: number;
  distribution: "triangular" | "pert";
  fallback_band_percent: number;
  correlation: string;
  independence: string;
  floor: string;
  currencies: string;
  budget: string;
  fallback: string;
  lines_using_fallback?: string[];
}

/** `GET /api/plans/{pid}/cost-risk` and `GET /api/cost-risk`. */
export interface CostRisk {
  scope: { kind: "plan" | "portfolio"; plans: number; plan_pid?: string };
  assumptions: CostRiskAssumptions;
  currencies: CostCurrencyResult[];
  events: {
    used: {
      risk_pid: string;
      plan_pid: string;
      title: string;
      probability_percent: number;
      cost_impact_minor: number;
      currency: string;
      also_a_schedule_event: boolean;
    }[];
    skipped: { risk_pid: string; title: string; reason: string }[];
    risks_without_cost_fields: number;
  };
  note: string;
}

/** `GET /api/plans/{pid}/joint-risk`. */
export interface JointRisk {
  plan_pid: string;
  currency: string;
  other_currencies_not_simulated: string[];
  calendar: string;
  assumptions: CostRiskAssumptions & {
    delay_cost: { per_day_minor: number; currency: string; rule: string };
    shared_events: string[];
    shared_events_rule: string;
    durations?: string;
  };
  schedule: {
    cpm_finish: string | null;
    percentiles: { p: number; finish: string }[];
    earliest: string | null;
    latest: string | null;
    tasks: RiskTask[];
  };
  cost: {
    budget_minor: number;
    spent_minor: number;
    mean_minor: number;
    mean_delay_cost_minor: number;
    percentiles: { p: number; minor: number }[];
    lines: CostLineResult[];
  };
  confidence: { budget_bp: number; finish_bp: number; joint_bp: number };
  quadrants: {
    both: number;
    budget_only: number;
    time_only: number;
    neither: number;
  };
  points: { days_late: number; cost_minor: number }[];
  events: {
    schedule: {
      used: unknown[];
      skipped: { risk_pid: string; title: string; reason: string }[];
      risks_without_schedule_fields: number;
    };
    cost: {
      used: unknown[];
      skipped: { risk_pid: string; title: string; reason: string }[];
      risks_without_cost_fields: number;
    };
  };
  note: string;
}

// ---- Milestones as a concept (portfolio view) ----

export type MilestoneStatus = "achieved" | "late" | "due_soon" | "upcoming";
export type MilestoneScheduleState =
  "on_track" | "at_risk" | "forecast_late" | "no_forecast";
export type MilestoneMode = "manual" | "linked";

export interface MilestoneSchedule {
  /** Null once achieved. */
  state: MilestoneScheduleState | null;
  forecast: string | null;
  /** Business days between the forecast and the due date; negative is late. */
  slack_days: number | null;
  /** Why there is no forecast (or `achieved`). */
  reason: string | null;
  partial: boolean;
  unforecast_tasks: string[];
}

export interface MilestoneLink {
  task_pid: string;
  title: string;
  complete: boolean;
  early_finish: string | null;
  total_float: number | null;
}

export interface MilestoneSlip {
  original_due: string;
  reschedules: number;
  later_moves: number;
  /** Calendar days from the original due date to now. */
  net_days: number;
}

/** A milestone with everything derived on read. */
/** A milestone's partner sign-off (EX-4), when it requires one. */
export interface MilestoneSignoff {
  state: "met" | "delivered_not_met" | "not_delivered" | "not_required";
  delivered_on: string | null;
  met_on: string | null;
  /** The names still to sign. Drops an organization once it signs: use `required` for the set. */
  outstanding: string[];
  /** Every required organization, signed or not: the set `PUT …/signoff-required` replaces. */
  required: Array<{
    organization_pid: string;
    name: string;
    signed_on: string | null;
  }>;
}

export interface MilestoneView {
  pid: string;
  plan_pid: string;
  name: string;
  kind: string;
  due: string;
  completion_mode: MilestoneMode;
  achieved: boolean;
  achieved_by: "manual" | "tasks" | null;
  achieved_on: string | null;
  done_reason: string | null;
  status: MilestoneStatus;
  schedule: MilestoneSchedule;
  linked_tasks: number;
  open_tasks: number;
  links: MilestoneLink[];
  slip: MilestoneSlip;
  /** Only when the milestone requires partner sign-off. */
  signoff?: MilestoneSignoff;
  /** Only on `GET /api/milestones/{pid}`. */
  history?: {
    from: string;
    to: string;
    reason: string | null;
    actor: string | null;
    at: string;
  }[];
}

/** One issue (IR-1/IR-2). */
export interface Issue {
  pid: string;
  plan_pid: string;
  title: string;
  description: string | null;
  /** A key in `/api/issue-types`: built in, or the organization's own (OC-1). */
  kind: string;
  severity: "low" | "med" | "high" | "critical";
  priority: string | null;
  /** A state of the workflow in force for this issue's type. */
  status: string;
  /** What the status means. "Open" and "done" are read from this, never from the status's name. */
  status_category?: IssueStatusCategory;
  /** On the cross-plan register: the status's own label, when a live workflow declares it (OC-6). */
  status_label?: string;
  /** On the cross-plan register: that label by language code. */
  status_labels?: Labels;
  owner_ref: string | null;
  raised_by: string | null;
  raised_on: string;
  due_date: string | null;
  resolution: string | null;
  resolved_on: string | null;
  /** Calendar days since raised, until resolved. */
  age_calendar_days: number;
  overdue: boolean;
  /** The risk it was raised from (IR-3), if any; the risk is never changed by it. */
  source_risk_pid?: string | null;
  /** The blocked task it was raised from (IR-3), if any; the task is never changed by it. */
  source_task_pid?: string | null;
  /** The change request that answers it (IR-4), if any; an issue answers one at most. */
  change_request_pid?: string | null;
}

/** A label by lowercase language code (`cy`, `zh-cn`). An organization writes these itself (OC-6). */
export type Labels = Record<string, string>;

/** What an issue status means (OC-1). */
export type IssueStatusCategory = "todo" | "active" | "waiting" | "done";

/** One status of an issue workflow. */
export interface IssueState {
  key: string;
  label: string;
  labels?: Labels;
  category: IssueStatusCategory;
  is_initial: boolean;
  is_terminal: boolean;
  field_rules?: FieldRule[];
}

/** A field a status makes required or read-only, for everyone or named roles (OC-4). */
export interface FieldRule {
  field: string;
  rule: "required" | "read_only";
  roles: string[];
}

/** One allowed move. No roles means anyone. */
export interface IssueTransition {
  from: string;
  to: string;
  roles: string[];
}

/** The statuses of a type and the moves between them. No transitions means any move. */
export interface IssueWorkflow {
  states: IssueState[];
  transitions: IssueTransition[];
}

/** One issue type (`/api/issue-types`). */
export interface IssueType {
  key: string;
  label: string;
  labels?: Labels;
  position: number;
  retired: boolean;
  /** On a plan's options: whether a person can choose it there (OC-5). */
  offered?: boolean;
}

/** `GET /api/plans/{pid}/issues/options`: what a plan's issue form offers. */
export interface IssueOptions {
  types: (IssueType & { workflow: IssueWorkflow })[];
  caller_roles: string[];
  /** Whether the plan has role members, so issue actions need a permission (OC-3). */
  enforced?: boolean;
  /** What the caller may do to issues on this plan. */
  caller_permissions?: IssuePermission[];
  /** Whether the caller is an administrator, whom read-only fields do not bind. */
  caller_admin?: boolean;
}

/** What a role can allow on a plan with role members (OC-3). */
export type IssuePermission =
  "issue_add" | "issue_edit" | "issue_move" | "issue_delete";

/** One role the organization recognizes (`/api/organization-roles`), and what it allows. */
export interface OrganizationRole {
  key: string;
  label: string;
  labels?: Labels;
  permissions?: IssuePermission[];
  description: string | null;
  position: number;
  retired: boolean;
}

/** `POST /api/issue-types`. */
export interface NewIssueType {
  key: string;
  label: string;
  labels?: Labels;
  position?: number;
}

/** `PUT /api/issue-types/{key}`. */
export interface IssueTypeChange {
  label: string;
  labels?: Labels;
  position?: number;
  retired?: boolean;
}

/** `POST /api/organization-roles`. */
export interface NewOrganizationRole {
  key: string;
  label: string;
  labels?: Labels;
  permissions?: IssuePermission[];
  description?: string | null;
  position?: number;
}

/** `PUT /api/organization-roles/{key}`. */
export interface OrganizationRoleChange {
  label: string;
  labels?: Labels;
  permissions?: IssuePermission[];
  description?: string | null;
  position?: number;
  retired?: boolean;
}

/** `GET /api/workflows`: one registered workflow. */
export interface WorkflowSummary {
  pid: string;
  name: string;
  applies_to: "task" | "issue";
  issue_type: string | null;
  plan_pid: string | null;
  is_default: boolean;
}

/** `POST /api/workflows`, for a deployment-wide or a plan's issue workflow. */
export interface NewIssueWorkflow {
  name: string;
  applies_to: "issue";
  issue_type?: string | null;
  plan_pid?: string | null;
  is_default: boolean;
  states: IssueState[];
  transitions: IssueTransition[];
}

/** `PUT /api/workflows/{pid}`: its name, states and moves. What it governs cannot change. */
export interface IssueWorkflowChange {
  name: string;
  states: IssueState[];
  transitions: IssueTransition[];
}

/** `GET /api/workflows/{pid}`: one workflow with its definition. */
export interface WorkflowDetail extends WorkflowSummary {
  workflow: IssueWorkflow;
}

/** `GET /api/plans/{pid}/role-members`: one person's role on a plan (OC-3). */
export interface PlanRoleMember {
  pid: string;
  plan_pid: string;
  person_ref: string;
  role_key: string;
  added_by: string | null;
  added_at: string;
}

/** `GET /api/plans/{pid}/role-members`. */
export interface PlanRoleMembers {
  plan_pid: string;
  enforced: boolean;
  members: PlanRoleMember[];
  truncated: boolean;
}

/** `GET`, `PUT /api/plans/{pid}/issue-types`: the types a plan limits itself to (OC-5). */
export interface PlanIssueTypes {
  plan_pid: string;
  limited: boolean;
  types: string[];
}

/** `GET /api/issues`. */
export interface IssueRegister {
  issues: Issue[];
  matching: number;
  truncated: boolean;
  summary: {
    by_severity: Record<string, number>;
    by_status: Record<string, number>;
    overdue: number;
    oldest_open: Issue | null;
    /** The words for the statuses counted, when a live workflow declares them (OC-6). */
    status_words?: Record<string, { label: string; labels?: Labels }>;
  };
  as_of: string;
  note: string;
}

/** `GET /api/plans/{pid}/issues`: one plan's issues, most serious first. */
export interface PlanIssueList {
  plan_pid: string;
  issues: Issue[];
  total: number;
  open: number;
  overdue: number;
  /** The plan has more issues than the service lists. */
  truncated?: boolean;
  as_of: string;
}

/**
 * `POST /api/plans/{pid}/issues` and `PUT /api/plans/{pid}/issues/{issue_pid}` (same fields); checked against the
 * service's schema by `client-bodies.test.ts` (CQ-9). A closed issue needs a resolution.
 */
export interface IssueBody {
  title: string;
  description?: string | null;
  kind?: Issue["kind"];
  severity?: Issue["severity"];
  priority?: string | null;
  status?: Issue["status"];
  owner_ref?: string | null;
  raised_on?: string | null;
  due_date?: string | null;
  resolution?: string | null;
  source_risk_pid?: string | null;
  source_task_pid?: string | null;
}

/** One change request (IR-4). */
export interface ChangeRequest {
  pid: string;
  plan_pid: string;
  title: string;
  description: string;
  reason: string;
  kind: "scope" | "schedule" | "cost" | "quality" | "other";
  impact: {
    schedule_business_days: number | null;
    cost_minor: number | null;
    cost_currency: string | null;
    summary: string | null;
    has_forecast_edits: boolean;
  };
  status:
    | "draft"
    | "submitted"
    | "under_review"
    | "approved"
    | "rejected"
    | "implemented"
    | "withdrawn";
  requested_by: string;
  requested_on: string;
  /** Calendar days since requested. */
  age_calendar_days: number;
  approver_ref: string | null;
  decided_by: string | null;
  decided_on: string | null;
  decision_reason: string | null;
  /** The what-if edits attached, sent back unchanged on an edit so they are not cleared. */
  edits?: unknown[] | null;
  implemented_on?: string | null;
  baseline_pid?: string | null;
  /** The issues it answers: on one request (`GET …/{cr}`) and after a step; `null` on a list (not loaded). */
  issue_pids?: string[] | null;
  /** The risks it answers, as `issue_pids`. */
  risk_pids?: string[] | null;
}

/**
 * `POST /api/plans/{pid}/change-requests` and `PUT …/change-requests/{cr}` (same fields; the PUT replaces them all);
 * checked against the service's schema by `client-bodies.test.ts` (CQ-9). A null impact is "not assessed", not zero.
 */
export interface ChangeRequestBody {
  title: string;
  description: string;
  reason: string;
  kind?: ChangeRequest["kind"];
  impact_schedule_days?: number | null;
  impact_cost_minor?: number | null;
  cost_currency?: string | null;
  impact_summary?: string | null;
  edits?: unknown[] | null;
}

/** `POST …/change-requests/{cr}/submit`: the one person who will decide. */
export interface ChangeRequestSubmitBody {
  approver_ref: string;
}

/** `POST …/change-requests/{cr}/decision`: a reason of at least 10 characters. */
export interface ChangeRequestDecisionBody {
  decision: "approve" | "reject";
  reason: string;
}

/** `PUT …/change-requests/{cr}/links`: the whole sets, which replace the request's links (IR-4). */
export interface ChangeRequestLinksBody {
  issue_pids: string[];
  risk_pids: string[];
}

/** `GET …/change-requests/{cr}/preview` (IR-5): the scheduler's forecast for the request's what-if edits, beside the
 * impact the requester stated. Its `label` and `note` are the service's English and are never shown. */
export interface ChangeRequestPreview {
  change_request_pid: string;
  label: string;
  note: string;
  stated_impact: {
    schedule_business_days: number | null;
    cost_minor: number | null;
    cost_currency: string | null;
  };
  forecast: SandboxPreview;
}

/** `POST …/change-requests/{cr}/baseline` (IR-5). */
export interface ChangeRequestBaselined {
  change_request_pid: string;
  baseline_pid: string;
  baseline_version: number;
}

/** `GET /api/plans/{pid}/change-requests`. */
export interface PlanChangeRequestList {
  plan_pid: string;
  change_requests: ChangeRequest[];
  total: number;
}

/** A director pack's row (DP-1). */
// ---- CC-6: the critical chain, its buffers, buffer management and the drum --------------------------

export interface TitledRef {
  pid: string;
  title: string | null;
}

export interface ChainTaskRow {
  pid: string;
  title: string | null;
  duration_days: number;
  start: string | null;
  finish: string | null;
  on_critical_path: boolean;
}

export interface ChainLink {
  from: string;
  to: string;
  kind: "dependency" | "resource";
  person?: string;
  person_ref?: string | null;
  masked?: boolean;
}

/** `GET /api/plans/{pid}/critical-chain`. */
export interface CriticalChain {
  advisory: boolean;
  state: "chain" | "no_critical_chain";
  reason?: string;
  calendar: string;
  critical_path: { tasks: TitledRef[]; finish: string | null; chains: number };
  levelled_finish: string | null;
  finish_delay_days: number;
  over_allocated_after: number;
  chain_days?: number;
  crosses_paths?: boolean;
  tied_chains?: boolean;
  tasks?: ChainTaskRow[];
  links?: ChainLink[];
  note: string;
}

export interface FeedingBuffer {
  joins: TitledRef;
  tasks: TitledRef[];
  duration_days: number;
  buffer_days: number | null;
  room_before_join_days?: number;
  would_push_chain?: boolean;
  push_days?: number;
  reason?: string;
  tasks_missing_estimates?: TitledRef[];
}

export interface ResourceBuffer {
  task: TitledRef;
  starts: string;
  alert_on: string;
  person: string;
  person_ref: string | null;
  masked?: boolean;
}

/** `GET /api/plans/{pid}/critical-chain-buffers`. */
export interface ChainBuffers {
  advisory: boolean;
  state: "buffers" | "no_buffers";
  reason?: string;
  buffer_rule: string;
  estimate_rule: string;
  resource_buffer_lead_days: number;
  chain_tasks_missing_estimates?: TitledRef[];
  scheduled_at_likely_duration?: TitledRef[];
  chain_days_at_aggressive?: number;
  chain?: TitledRef[];
  project_buffer?: {
    days: number;
    safety_removed_days: number;
    chain_finish: string;
    finish_with_buffer: string;
  };
  feeding_buffers?: FeedingBuffer[];
  resource_buffers?: ResourceBuffer[];
  note: string;
}

export interface FeverPoint {
  chain_completed_pct: number;
  buffer_consumed_pct: number;
  plotted_x_pct: number;
  plotted_y_pct: number;
  edge: "below" | "above" | null;
  zone: "green" | "amber" | "red";
  slip_days: number;
  buffer_days: number;
}

export interface FeverLines {
  green_amber: { at_start: number; at_end: number };
  amber_red: { at_start: number; at_end: number };
}

export interface BufferReading {
  key: string;
  kind: "project" | "feeding";
  buffer_days: number | null;
  chain_done_days: number;
  chain_total_days: number;
  slip_days: number | null;
  point: FeverPoint | null;
  no_point: string | null;
  no_point_reason?: string;
  chain: string[];
  joins: string | null;
}

export interface RecoveryAction {
  pid: string;
  buffer_key: string;
  action: string;
  due_date: string | null;
  status: "open" | "done" | "dropped";
  closed_on: string | null;
  owner: string | null;
  owner_ref: string | null;
}

/** `GET /api/plans/{pid}/buffer-management`. */
export interface BufferManagement {
  state: "readings" | "no_buffer_plan";
  reason?: string;
  buffer_plan?: { pid: string; taken_on: string };
  lines?: FeverLines;
  readings?: BufferReading[];
  alerts?: {
    kind: string;
    buffer_key: string;
    chain: string[];
    joins: string | null;
    buffer_consumed_pct: number | null;
  }[];
  red_without_open_recovery_action?: string[];
  recovery_actions?: RecoveryAction[];
  snapshots?: {
    pid: string;
    taken_on: string;
    zones: Record<string, string | null>;
  }[];
  note?: string;
}

export interface DrumView {
  state: "drum" | "no_drum";
  skill_pool_pid?: string;
  name?: string;
  source?: "named" | "most_overloaded";
  why?: string;
  reason?: string;
}

export interface PipelineProject {
  plan_pid: string;
  name: string;
  outcome: "as_planned" | "staggered" | "exceeds_drum" | "no_slot";
  first_drum_use: string;
  last_drum_use: string;
  peak_fte: number;
  delay_days: number;
  proposed_first_drum_use: string;
  explanation: string;
}

/** `GET /api/portfolio-pipeline`. */
export interface Pipeline {
  state: "pipeline" | "no_drum" | "no_capacity";
  reason?: string;
  why?: string;
  drum?: { skill_pool_pid: string; name: string; source: string; why: string };
  capacity_fte?: number;
  capacity_buffer_days: number;
  from: string;
  months: number;
  projects?: PipelineProject[];
  staggered?: number;
  note: string;
}

export interface SkillPool {
  pid: string;
  name: string;
  active: boolean;
  roles: string[];
  skills: string[];
  /** FB-1: the workforce service's pool id this pool is linked to, or null. Older answers may leave it out. */
  peer_pool_ref?: string | null;
  /** FB-5: only on a peer-link answer that removed or changed a link: the withdrawal (`fte_centi: 0`) started for
   *  each programme and month whose figure had been sent to the old workforce service pool. */
  peer_demand_withdrawals?: {
    plan_pid: string;
    month: string;
    outcome: string;
    detail: string | null;
    fte_centi: number | null;
    peer_event_id: string;
  }[];
}

/** The answer of `POST /api/director-packs/{pid}/review`: not the pack, which has to be read again (AU-207). */
export interface DirectorPackReviewed {
  pid: string;
  reviewed: true;
}

export interface DirectorPackMeta {
  pid: string;
  period: string;
  audience: string;
  version: number;
  status: "draft" | "issued";
  cut_off: string;
  change_note: string | null;
  supersedes_pid: string | null;
  issued_at: string | null;
  issued_by: string | null;
  /** `manual`, or `scheduled` for a draft the monthly schedule made (DP-12), which must be reviewed before issue. */
  origin?: string;
  /** Whether the portfolio office has reviewed this draft (DP-12). */
  reviewed?: boolean;
  /** A draft whose cut-off is before the end of its period, past that end. */
  stale?: boolean;
  covers_whole_period?: boolean;
}

/** `POST /api/director-packs` body (DP-1): a period `YYYY-MM`, an audience, and a cut-off no later than now. */
export interface DirectorPackDraftBody {
  period: string;
  audience: string;
  cut_off?: string;
}

/** A monthly director-pack schedule (DP-12): it drafts the audience's pack on a day of each month; it never issues. */
export interface PackSchedule {
  pid: string;
  audience: string;
  /** 1 to 28, so that every month has it. */
  day_of_month: number;
  next_run_date: string;
  enabled: boolean;
  last_run_on: string | null;
  /** The service's own words for the last run: `drafted YYYY-MM` or `skipped YYYY-MM: …`. */
  last_result: string | null;
}

/** `GET /api/director-packs/{pid}`: the pack row and its frozen body, as stored. */
export interface DirectorPack {
  pack: DirectorPackMeta;
  body: Record<string, unknown>;
}

/** `GET /api/change-requests`. */
export interface ChangeRequestList {
  change_requests: ChangeRequest[];
  summary: {
    by_status: Record<string, number>;
    awaiting_decision: number;
    oldest_open: ChangeRequest | null;
  };
  as_of: string;
}

/** `GET /api/milestones`. */
export interface MilestoneList {
  as_of: string;
  /** The "due soon" window, in calendar days. */
  due_soon_days: number;
  /** Business days of slack under which a forecast is at risk. */
  at_risk_days: number;
  milestones: MilestoneView[];
  summary: {
    by_status: Record<MilestoneStatus, number>;
    by_schedule_state: Partial<Record<MilestoneScheduleState, number>>;
  };
  note: string;
}

export interface Allocation {
  pid: string;
  person_ref: string;
  role: string | null;
  percent: number;
  start_date: string | null;
  end_date: string | null;
  /** `committed` (firm) or `proposed` (hoped for; never counts toward utilization). PJ-4. */
  booking: "committed" | "proposed";
  /** Asked of the resource manager. */
  requested: boolean;
}

/** A run of calendar days where demand exceeded the capacity in force (PJ-3). */
export interface OverCapacitySpan {
  from: string;
  to: string;
  /** Summed percent asked for on each of those days. */
  demand: number;
  /** The capacity in force on each of those days; `null` where none is declared (the demand is then over 100). */
  capacity: number | null;
}

/** One availability range (PJ-3): the most of their time a person can commit between two dates. */
export interface AvailabilityRange {
  pid: string;
  person_ref: string;
  from: string;
  to: string;
  max_percent: number;
  note: string | null;
}

export interface CapacityView {
  from: string;
  to: string;
  people: {
    person_ref: string;
    /** Committed bookings only; a proposal never counts here. */
    allocated_percent: number;
    /** `null` when no day is over and some day with work has no declared capacity (CF-7: nothing is assumed). */
    over_allocated: boolean | null;
    over_allocated_reason?: "capacity_undeclared" | null;
    allocations: number;
    /** Whether ranges cover every day of the window, some, or none; the lowest declared capacity, if any. */
    capacity: {
      source: "availability" | "partly_declared" | "undeclared";
      min_percent: number | null;
      undeclared_days: number;
      unknown_days: number;
    };
    peak_percent: number;
    over_capacity: OverCapacitySpan[];
    /** The hoped-for bookings, kept apart from the firm figures. */
    proposed: {
      percent: number;
      allocations: number;
      would_exceed_capacity: boolean | null;
    };
  }[];
}

export interface ReportDefinition {
  pid: string;
  name: string;
  collection: Collection;
  filters: Record<string, unknown>;
  fields: string[] | unknown;
}

export interface ReportRun {
  name: string;
  collection: string;
  rows: number;
  data: Record<string, string>[];
  /** True when older plans were not looked at: the service reads the newest 1,000. */
  truncated?: boolean;
}

export interface ReportGroup {
  /** The grouped field's value; `unspecified` when a plan has none. */
  value: string;
  count: number;
  /** One entry per currency; empty when the group has no budget lines. */
  money: {
    currency: string;
    planned_minor: number;
    actual_minor: number;
    remaining_minor: number;
    overrun: boolean;
    line_count: number;
  }[];
}

/** The run of a report that has `group_by`: groups, not rows of fields. */
export interface GroupedReportRun {
  name: string;
  group_by: string;
  /** Plans grouped. */
  rows: number;
  groups: ReportGroup[];
  truncated?: boolean;
}

export interface Dashboard {
  as_of: string;
  collections: {
    collection: string;
    total: number;
    rag: { red: number; amber: number; green: number };
    stages: Record<string, number>;
  }[];
  site_tiles: {
    plans: number;
    proposals_open: number;
    materialized_risks: number;
    open_risk_exposure: number;
    schedule_violations: number;
    over_allocated_people: number;
  };
}

export interface Scenario {
  pid: string;
  name: string;
  description: string | null;
  status: "draft" | "committed";
  budget_cap_minor: number | null;
  currency: string | null;
  committed_at?: string | null;
}

export interface ScenarioEvaluation {
  /** When it was worked out. */
  as_of?: string;
  pid: string;
  name: string;
  status: string;
  feasible: boolean;
  evaluation: {
    planned_by_currency: [string, number][];
    /** The currencies of a cost that the cap was not compared with (AU-211). */
    outside_cap?: string[];
    total_exposure: number;
    total_alignment: number;
    /** Members that were deleted: in no total, and each a violation (AU-139). */
    missing_members?: string[];
    violations: string[];
  };
}

export interface Objective {
  pid: string;
  title: string;
  description: string | null;
  period: string | null;
}

// ---- OKRs (the portfolio view) and KPIs ----

export type KeyResultMetric = "number" | "percent" | "currency" | "boolean";
export type KeyResultDirection = "increase" | "decrease" | "maintain";

export interface KeyResult {
  pid: string;
  objective_pid: string;
  title: string;
  metric: KeyResultMetric;
  direction: KeyResultDirection;
  start_value: number;
  target_value: number;
  current_value: number;
  tolerance: number | null;
  unit: string | null;
  currency: string | null;
  owner_ref: string | null;
  due_date: string | null;
}

export interface OkrKeyResult {
  key_result: KeyResult;
  /** Null with `unmeasurable` saying why; never a zero standing in for "unknown". */
  progress_basis_points: number | null;
  unmeasurable: string | null;
  latest_check_in: {
    observed_at: string;
    value: number;
    /** 0-100; recorded beside the score, never blended into it. */
    confidence: number | null;
    note: string | null;
  } | null;
}

export interface OkrObjective {
  objective: Objective;
  score_basis_points: number | null;
  measured: boolean;
  key_results: OkrKeyResult[];
  single_currency: boolean;
}

/** `GET /api/okrs`. */
export interface OkrList {
  period: string | null;
  objectives: OkrObjective[];
  as_of: string;
  note: string;
}

export type KpiStatus = "green" | "amber" | "red" | "no_data";
export type KpiDirection = "higher_better" | "lower_better";
export type KpiCadence = "daily" | "weekly" | "monthly" | "quarterly";
export type KpiTrend = "improving" | "worsening" | "flat";

export interface Kpi {
  pid: string;
  plan_pid: string | null;
  objective_pid: string | null;
  name: string;
  description: string | null;
  unit: string | null;
  direction: KpiDirection;
  target_value: number;
  red_value: number;
  cadence: KpiCadence | null;
  owner_ref: string | null;
  /** The scorecard template measure it was made from (NC-1 slice 12 part a), or null; a page names such a KPI from
   * its catalogue by this key. */
  template_key?: string | null;
}

export interface KpiReading {
  pid: string;
  observed_on: string;
  value: number;
  note: string | null;
  actor: string | null;
}

/** A KPI with everything derived on read. */
export interface KpiView {
  kpi: Kpi;
  status: KpiStatus;
  latest: { value: number; observed_on: string; note: string | null } | null;
  trend: KpiTrend | null;
  /** Null when the KPI has no cadence. */
  stale: boolean | null;
  readings: number;
  /** Only on `GET /api/kpis/{pid}`. */
  history?: KpiReading[];
}

export interface KpiSummary {
  green: number;
  amber: number;
  red: number;
  no_data: number;
}

/** `GET /api/kpis`. */
export interface KpiList {
  as_of: string;
  kpis: KpiView[];
  summary: KpiSummary;
  note: string;
}

export interface Alignment {
  objective_pid: string;
  title: string;
  period: string | null;
  items: { pid: string; kind: string; name: string; weight: number }[];
  weight_by_collection: Record<string, number>;
  total_weight: number;
}

export interface BenefitBoard {
  benefits: {
    pid: string;
    title: string;
    category: string;
    currency: string | null;
    target_minor: number | null;
    realized_minor: number;
    target_note: string | null;
    status: string;
    expected_on: string | null;
    /** DP-9: `recurring` or `one_off`; null when not stated. */
    recurrence?: string | null;
    /** DP-9: the yearly amount of a recurring, financial benefit, in minor units. */
    annualized_minor?: number | null;
    /** DP-9: `cash_releasing`, `non_cash_releasing` or `societal`; null when not stated. */
    classification?: string | null;
    /** DP-9: the KPI that measures a non-financial benefit. */
    kpi_pid?: string | null;
  }[];
  totals: {
    currency: string;
    target_minor: number;
    realized_minor: number;
    spend_minor: number;
    roi_basis_points: number | null;
  }[];
}

/** Money in minor units, in the reader's locale with the currency's own exponent (see `money.ts`). */
export { money } from "../money.js";

/** The PPM endpoints, bound to the configured base URL. */

// ---- executive insight areas (CEO / CFO / CTO derived views) ----

/** `{pid, name, kind}` reference carried by the insight views. */
export interface InsightItemRef {
  pid: string;
  name: string;
  kind: string;
}

/** One per-currency variance row (minor units; currencies never merge). */
export interface VarianceRow {
  currency: string;
  planned_minor: number;
  actual_minor: number;
  remaining_minor: number;
  overrun: boolean;
  line_count: number;
}

export type AnnouncementSeverity = "info" | "important" | "urgent";

/** One thing a tracker import left out, with the reason. */
export interface ImportUnmapped {
  what: string;
  key: string | null;
  reason: string;
}

/** `POST /api/plans/{pid}/import/{jira|asana}`. */
export interface TrackerImportReport {
  dry_run: boolean;
  source: "jira" | "asana" | "mspdi";
  items_in_file: number;
  tasks_created: number;
  tasks_updated: number;
  links_in_file: number;
  links_created: number;
  links_already_present: number;
  unmapped: ImportUnmapped[];
  note: string;
}

/**
 * The MS Project report, shaped like a tracker report so one screen shows both: its task
 * `uid` is the item key, and its project calendar (imported or not) is one more line.
 */
export function mspdiReport(r: Record<string, unknown>): TrackerImportReport {
  const un = Array.isArray(r.unmapped)
    ? (r.unmapped as { what?: string; uid?: number | null; reason?: string }[])
    : [];
  return {
    dry_run: r.dry_run === true,
    source: "mspdi",
    items_in_file: Number(r.tasks_in_file ?? 0),
    tasks_created: Number(r.tasks_created ?? 0),
    tasks_updated: Number(r.tasks_updated ?? 0),
    links_in_file: Number(r.links_in_file ?? 0),
    links_created: Number(r.links_created ?? 0),
    links_already_present: Number(r.links_already_present ?? 0),
    unmapped: un.map((u) => ({
      what: u.what ?? "field",
      key:
        u.uid === null || u.uid === undefined
          ? null
          : t("l.api_ppm.task", { uid: u.uid }),
      reason: u.reason ?? "",
    })),
    note:
      String(r.note ?? "") +
      (r.calendar_imported
        ? t("l.api_ppm.the_project_calendar_comes_across")
        : ""),
  };
}

/** PL-6: where a version of a controlled document is in its life. */
export type DocumentStatus =
  "draft" | "in_review" | "approved" | "effective" | "superseded";

/** One version of a controlled document (text only on a single-version read). */
export interface DocumentVersion {
  pid: string;
  version: number;
  status: DocumentStatus;
  change_summary: string | null;
  approval_pid: string | null;
  effective_from: string | null;
  superseded_on: string | null;
  superseded_by: string | null;
  created_by: string | null;
  body?: string;
}

/** `GET /api/documents[/{pid}]`. */
export interface ControlledDocument {
  pid: string;
  title: string;
  plan_pid: string | null;
  created_by: string | null;
  /** The version number in force today, or null. */
  in_force_today: number | null;
  versions: DocumentVersion[];
}

/** `GET /api/documents/{pid}/in-force`. */
export interface DocumentInForce {
  document_pid: string;
  on: string;
  in_force: DocumentVersion | null;
}

/** One announcement (`GET /api/announcements`). */
export interface Announcement {
  pid: string;
  title: string;
  body: string;
  severity: AnnouncementSeverity;
  pinned: boolean;
  publish_at: string;
  expires_at: string | null;
  author_ref: string | null;
  state: "scheduled" | "live" | "expired";
}

export interface AnnouncementList {
  announcements: Announcement[];
  total: number;
  truncated: boolean;
  as_of: string;
}

export interface AnnouncementInput {
  title: string;
  body: string;
  severity: AnnouncementSeverity;
  pinned: boolean;
  publish_at?: string | null;
  expires_at?: string | null;
}

export type SchedulingRule = "fixed_units" | "fixed_duration" | "fixed_work";
export type Contour =
  "flat" | "front_loaded" | "back_loaded" | "bell" | "turtle" | "custom";
export type Grain = "day" | "week" | "month";

export interface AssignmentBody {
  rule?: SchedulingRule;
  /** Duration in business days. */
  duration_days?: number;
  units_percent?: number;
  work_minutes?: number;
}

export interface AssignmentResult {
  task_pid: string;
  rule: SchedulingRule;
  /** Duration in business days. */
  duration_days: number;
  units_percent: number;
  work_minutes: number;
  derived: "duration" | "units" | "work" | null;
  exact: boolean | null;
  capacity: {
    checked: boolean;
    reason?: string;
    /** `null` when no day is over and some has no declared capacity (CF-7). */
    over_capacity?: boolean | null;
    /** Calendar days on which demand exceeds capacity. */
    days_over?: number;
    from?: string;
    to?: string;
  };
  note: string;
}

export interface Bucket {
  from: string;
  to: string;
  minutes: number;
}

export interface WorkProfile {
  plan_pid: string;
  from?: string;
  to?: string;
  period?: Grain;
  tasks: Array<{
    pid: string;
    title: string;
    contour: Contour;
    work_minutes: number;
    buckets: Bucket[];
    placed: boolean;
    assignee?: string | null;
  }>;
  totals: {
    buckets: Bucket[] | null;
    work_minutes: number;
    placed_work_minutes?: number;
    unplaced_work_minutes?: number;
    outside_window_minutes?: number;
  };
  unplaced: Array<{
    pid: string;
    title: string;
    work_minutes: number;
    reason: string;
  }>;
  reason?: string;
  note: string;
}

export interface CostRateTable {
  pid: string;
  name: string;
  person_ref: string | null;
  role: string | null;
  currency: string;
  rates: Array<{ effective_from: string; per_hour_minor: number }>;
}

export interface TaskCost {
  pid: string;
  kind: "material" | "fixed";
  description: string;
  amount_minor: number;
  currency: string;
  accrual: "start" | "prorated" | "end";
}

export interface MoneyBuckets {
  total_minor: number;
  buckets: Array<{ from: string; to: string; minor: number }>;
}

export interface CostPlan {
  plan_pid: string;
  from?: string;
  to?: string;
  currencies: Array<{
    currency: string;
    labour: MoneyBuckets;
    fixed: MoneyBuckets;
    total: MoneyBuckets;
  }>;
  unrated: Array<{
    pid: string;
    title: string;
    work_minutes: number;
    reason: string;
  }>;
  unassigned: Array<{
    pid: string;
    title: string;
    work_minutes: number;
    reason: string;
  }>;
  /** Assigned work with no working day to price it on, so in no figure; absent from an older service (AU-170). */
  unplaced_work?: Array<{
    pid: string;
    title: string;
    work_minutes: number;
    reason: string;
  }>;
  unplaced: Array<{
    cost_pid: string;
    task_pid: string;
    amount_minor: number;
    currency: string;
    reason: string;
  }>;
  reason?: string;
  note: string;
}

export interface LabourCosts {
  currencies: Array<{
    currency: string;
    cost_minor: number;
    minutes: number;
    entries: number;
  }>;
  unpriced: { entries: number; minutes: number; reason: string | null };
  note: string;
}

export type SandboxEdit =
  | { op: "move"; task_pid: string; start_date: string }
  | { op: "duration"; task_pid: string; duration_days: number }
  | {
      op: "constraint";
      task_pid: string;
      constraint_kind: string | null;
      constraint_date: string | null;
      reason?: string;
    }
  | {
      op: "add_link";
      predecessor_pid: string;
      successor_pid: string;
      kind?: string;
      /** Business days; negative is a lead. */
      lag_days?: number;
    }
  | { op: "remove_link"; link_pid: string };

export interface SandboxDates {
  early_start: string;
  early_finish: string;
  late_finish: string;
  total_float: number;
  critical: boolean;
}

export interface SandboxPreview {
  plan_pid: string;
  plan_etag: string;
  result_etag: string;
  changes: Array<{ item: "task" | "link_added" | "link_removed"; pid: string }>;
  finish: { before: string | null; after: string | null };
  tasks: Array<{
    pid: string;
    title: string;
    assignee?: string | null;
    before: SandboxDates | null;
    after: SandboxDates | null;
  }>;
  moved: Array<{
    pid: string;
    moved: string;
    /** Business days the start moved; positive is later. */
    start_days: number;
    /** Business days the finish moved; positive is later. */
    finish_days: number;
  }>;
  critical_path: {
    before: string[];
    after: string[];
    added: string[];
    removed: string[];
  };
  assignments_recomputed: Array<{
    task_pid: string;
    derived: string | null;
    exact: boolean | null;
    units_percent: number;
    work_minutes: number;
  }>;
  cost_impact:
    | { available: false; reason: string }
    | {
        available: true;
        labour: Array<{
          currency: string;
          before_minor: number;
          after_minor: number;
          delta_minor: number;
        }>;
        unrated_minutes_before: number;
        unrated_minutes_after: number;
        /** Assigned work with no working day to price it on; absent from an older service (AU-170). */
        unplaced_minutes_before?: number;
        unplaced_minutes_after?: number;
      };
  masked: boolean;
  note: string;
}

export interface SandboxCommitted {
  committed: boolean;
  audit_entries: number;
  finish: { before: string | null; after: string | null };
}

export type OnboardingKind =
  "person_join" | "person_leave" | "plan_intake" | "plan_closeout";

export interface OnboardingProgress {
  total: number;
  done: number;
  skipped: number;
  open: number;
  overdue: number;
  resolved_bp: number | null;
}

export interface OnboardingItem {
  pid: string;
  position: number;
  title: string;
  owner_ref: string | null;
  due_date: string | null;
  resolution: "done" | "skipped" | null;
  note: string | null;
  overdue: boolean;
}

export interface OnboardingCase {
  pid: string;
  kind: OnboardingKind;
  plan_pid: string;
  title: string;
  subject_ref: string | null;
  effective_date: string;
  status: "open" | "completed" | "cancelled";
  closed_reason: string | null;
  progress: OnboardingProgress;
  items: OnboardingItem[];
  masked: boolean;
}

export interface OnboardingCaseSummary {
  pid: string;
  kind: OnboardingKind;
  title: string;
  status: "open" | "completed" | "cancelled";
  subject_ref: string | null;
  effective_date: string;
  progress: OnboardingProgress;
}

export interface Closeout {
  plan_pid: string;
  ready: boolean;
  counts: {
    open_tasks: number;
    open_risks: number;
    active_allocations: number;
    outstanding_access: number;
    open_cases: number;
  };
  findings: Array<{ code: string; count: number; text: string }>;
}

export interface AccessRecords {
  outstanding: Array<{
    person_ref: string;
    access: string;
    granted_on: string;
  }>;
  records: Array<{
    pid: string;
    person_ref: string;
    access: string;
    action: "granted" | "revoked";
    recorded_on: string;
    note: string | null;
  }>;
  note: string;
}

export interface HandoverPreview {
  plan_pid: string;
  from_person: string;
  to_person: string | null;
  handover_etag: string;
  action: "reassign" | "release";
  holdings: Array<{
    kind: "task" | "allocation" | "raci" | "risk";
    pid: string;
    label: string;
    /** The new person already has this role on the same task, so it is removed, not moved. An older service leaves it out. */
    already_held?: boolean;
  }>;
  counts: Record<string, number>;
  note: string;
}

/** `GET /api/executive/health` response. */
export interface ExecutiveHealth {
  as_of: string;
  derivation: string;
  portfolios: Array<{
    portfolio: InsightItemRef | null;
    status: "red" | "amber" | "green";
    rag: { red: number; amber: number; green: number };
    members: number;
    overdue_milestones: number;
    escalated_risks: number;
    open_risk_exposure: number;
    overrun_currencies: string[];
    /** Calendar days since the last update. */
    days_since_last_update: number;
  }>;
}

/** One decision-log entry (`GET /api/executive/decisions`). */
export interface DecisionEntry {
  kind: "gate_review" | "scenario_commit" | "proposal" | "merge";
  at: string;
  decision: string;
  subject: { pid: string; name: string | null };
  actor?: string | null;
  gate?: string;
  sponsor?: string | null;
  merged_from?: string;
  reason?: string | null;
  conditions?: string | null;
}

/** `GET /api/executive/benefits` response. */
export interface ExecutiveBenefits {
  as_of: string;
  note: string;
  portfolios: Array<{
    portfolio: InsightItemRef | null;
    benefits: number;
    non_financial: number;
    statuses: Record<string, number>;
    financial: Array<{
      currency: string;
      target_minor: number;
      realized_minor: number;
      realization_ratio: number | null;
    }>;
  }>;
}

/** `GET /api/financials/variance` response. */
export interface FinancialVariance {
  as_of: string;
  note: string;
  by_collection: Array<{ collection: string; variance: VarianceRow[] }>;
  by_category: Array<{ category: string; variance: VarianceRow[] }>;
  by_portfolio: Array<{
    portfolio: InsightItemRef | null;
    variance: VarianceRow[];
  }>;
}

/** `GET /api/financials/exposure` response. */
export interface FinancialExposure {
  as_of: string;
  note: string;
  currencies: Array<VarianceRow & { plans: number }>;
}

/** `GET /api/technology/dependency-risk` response. */
export interface DependencyRisk {
  as_of: string;
  edges: number;
  top_fan_out: Array<{
    item: InsightItemRef;
    dependents: number;
    rag: string | null;
  }>;
  cross_portfolio: Array<{
    edge: string;
    predecessor: InsightItemRef;
    successor: InsightItemRef;
  }>;
  red_predecessor_edges: Array<{
    edge: string;
    predecessor: InsightItemRef;
    successor: InsightItemRef;
  }>;
}

/** `GET /api/technology/radar` response. */
export interface TechnologyRadar {
  as_of: string;
  convention: string;
  technologies: Array<{
    technology: string;
    ring: "assess" | "trial" | "adopt" | "hold" | "unclassified";
    ring_votes: number;
    per_collection: Record<string, number>;
    items: InsightItemRef[];
  }>;
}

/** `GET /api/executive/alignment` response. */
export interface AlignmentCoverage {
  as_of: string;
  derivation: string;
  by_collection: Array<{
    collection: string;
    total: number;
    aligned: number;
    unaligned: number;
  }>;
  unaligned_spend: VarianceRow[];
  unaligned_items: Array<{
    item: InsightItemRef;
    planned: Array<{ currency: string; planned_minor: number }>;
  }>;
}

/** `GET /api/technology/debt` response. */
export interface TechDebtRegister {
  as_of: string;
  note: string;
  open_exposure: number;
  statuses: Record<string, number>;
  register: Array<{
    pid: string;
    title: string;
    status: string;
    exposure: number;
    escalated: boolean;
    owner_ref: string | null;
    item: InsightItemRef | null;
  }>;
}

/** `GET /api/technology/flow` response. */
export interface FlowMetrics {
  as_of: string;
  window_months: number;
  derivation: string;
  throughput_by_month: Record<string, number>;
  timed_completions: number;
  /** Median lead time in calendar days; null with no timed completions. */
  median_lead_days: number | null;
  undated_completions: number;
}

/** `GET /api/scenarios/compare` response. */
export interface ScenarioComparison {
  a: ScenarioSide;
  b: ScenarioSide;
  deltas: {
    planned_by_currency: Array<{
      currency: string;
      a_minor: number;
      b_minor: number;
      delta_minor: number;
    }>;
    exposure: number;
    alignment: number;
  };
  note: string;
}

/** One side of a scenario comparison. */
export interface ScenarioSide {
  /** When it was worked out. */
  as_of?: string;
  pid: string;
  name: string;
  status: string;
  feasible: boolean;
  evaluation: {
    planned_by_currency: Array<[string, number]>;
    /** The currencies of a cost that the cap was not compared with (AU-211). */
    outside_cap?: string[];
    total_exposure: number;
    total_alignment: number;
    violations: string[];
  };
}

/** A risk-register row shared by the compliance / security views. */
export interface RegisterRow {
  pid: string;
  title: string;
  status: string;
  exposure: number;
  escalated: boolean;
  owner_ref: string | null;
  item: InsightItemRef | null;
}

/** A category risk register (`/compliance/register`, `/security/register`). */
export interface RiskRegister {
  as_of: string;
  note: string;
  open_exposure: number;
  statuses: Record<string, number>;
  register: RegisterRow[];
  unreviewed_at_late_stage?: {
    heuristic: string;
    items: Array<{ item: InsightItemRef; stage: string | null }>;
  };
}

/** `GET /api/board/pack` response. */
export interface BoardPack {
  as_of: string;
  window: { from: string; to: string };
  health_now: { portfolios: Record<string, number>; note: string };
  decisions: DecisionEntry[];
  benefits_realized: {
    events: number;
    per_currency_minor: Record<string, number>;
    unattributed_events: number;
  };
  milestones_completed: number;
  tranches_released: { count: number; per_currency: VarianceRow[] };
}

/** One board investment entry. */
export interface Investment {
  kind: "scenario_commit" | "tranche_release" | "proposal";
  at: string;
  name?: string;
  title?: string;
  description?: string;
  gate?: string | null;
  decision?: string;
  planned_minor?: number;
  requested_minor?: number | null;
  budget_cap_minor?: number | null;
  currency?: string | null;
  item?: InsightItemRef | null;
}

/** `GET /api/board/trends` response. */
export interface TrendSeries {
  as_of: string;
  note: string;
  /** Older snapshots are left out: the series holds the latest, oldest first. */
  truncated: boolean;
  series: Array<{ taken_at: string; body: Record<string, unknown> }>;
}

/** `GET /api/auditor/trail` response. */
export interface AuditTrail {
  as_of: string;
  returned: number;
  stats: {
    per_day: Record<string, number>;
    distinct_actors: number;
    actorless: number;
  };
  rows: Array<{
    created_at: string;
    actor: string | null;
    action: string;
    entity_pid: string;
  }>;
}

/** `GET /api/auditor/findings` response. */
export interface AuditorFindings {
  as_of: string;
  note: string;
  findings: Array<Record<string, unknown> & { rule: string; detail: string }>;
  actorless_actions: number;
}

/** `GET /api/compliance/findings` response. */
export interface ConformanceFindings {
  as_of: string;
  /** Gate-review recency threshold, in calendar days. */
  review_days: number;
  findings: Array<Record<string, unknown> & { rule: string; detail: string }>;
}

/** `GET /api/risk/heatmap` response. */
export interface RiskHeatmap {
  as_of: string;
  open_risks: number;
  estate_open_exposure: number;
  cells: Record<string, number>;
  top_risks: Array<{
    pid: string;
    title: string;
    exposure: number;
    category: string;
    item: InsightItemRef | null;
  }>;
  posture: Array<{
    portfolio: InsightItemRef | null;
    open_exposure: number;
    escalated: number;
    materialized: number;
  }>;
  concentration: Array<{ pid: string; title: string; exposure: number }>;
  overdue_reviews: Array<{
    pid: string;
    title: string;
    review_date: string | null;
  }>;
  appetite: {
    max_open_exposure: number | null;
    max_item_exposure: number | null;
  } | null;
  appetite_note: string;
  breaches: Array<Record<string, unknown> & { rule: string }>;
}

/** `GET /api/regulator/extract` response. */
export interface RegulatorExtract {
  as_of: string;
  masked: boolean;
  note: string;
  portfolios: Array<{
    pid: string;
    name: string | null;
    stage: string | null;
    members: Record<string, number>;
    gate_decisions: Record<string, number>;
    spend: Array<{
      currency: string;
      planned_minor: number;
      actual_minor: number;
    }>;
    benefits: Array<{
      currency: string;
      target_minor: number;
      realized_minor: number;
    }>;
  }>;
}

/** One task (the per-item Kanban sub-resource). */
export interface Task {
  pid: string;
  /** A digest of the fields a full update writes (AU-40), sent back as `If-Match`. */
  edit_tag?: string;
  title: string;
  description: string | null;
  status: "todo" | "in_progress" | "in_review" | "done" | "blocked";
  assignee_ref: string | null;
  points: number | null;
  /** Due calendar date (`YYYY-MM-DD`, no zone), or null. */
  due_date: string | null;
  /** The deadline (`YYYY-MM-DD`), or null: what an import or a paste sets; the board does not show it. */
  deadline?: string | null;
  sprint_pid: string | null;
  created_at: string;
  status_changed_at: string;
  done_at: string | null;
  /** Calendar days since the task entered blocked; null when not blocked. */
  blocked_days: number | null;
  /** The parent task (a sub-task's), or null for a top-level task. */
  parent_task_pid?: string | null;
  /** Position among the siblings; null until a reorder sets it. */
  sibling_position?: number | null;
  /** The component (grouping) of the plan the task is in, or null; sent back unchanged on an edit. */
  component_pid?: string | null;
  is_hammock?: boolean;
}

/**
 * `PUT /api/plans/{pid}/tasks/{t_pid}` (NC-1 slice 3): the edit replaces every field here, so a field left out is
 * cleared. Status is not sent (a status change is the board move, PATCH). Checked against the service's schema by
 * `client-bodies.test.ts` (CQ-9).
 */
export interface UpdateTaskBody {
  title: string;
  description: string | null;
  assignee_ref: string | null;
  points: number | null;
  due_date: string | null;
  component_pid: string | null;
  parent_task_pid: string | null;
  sprint_pid: string | null;
}

/** The kinds of link between two tasks (LT-10), as the service names them. */
export type TaskRelationKind =
  "related" | "blocks" | "precedes" | "duplicates" | "copied_from";

/** `POST /api/plans/{pid}/tasks/{t_pid}/relations`: a link from this task to another. */
export interface TaskRelationBody {
  kind: TaskRelationKind;
  to_task_pid: string;
}

/** The stored link, as `POST …/relations` answers. */
export interface TaskRelationRow {
  pid: string;
  from_task_pid: string;
  to_task_pid: string;
  kind: TaskRelationKind;
}

/** One link of a task, from its own side: `outgoing` when this task is the link's `from`. */
export interface TaskRelation {
  pid: string;
  kind: TaskRelationKind;
  direction: "outgoing" | "incoming";
  other_task: {
    pid: string;
    title: string;
    plan_pid: string;
    status: string;
    due_date: string | null;
  };
}

/** `GET /api/plans/{pid}/tasks/{t_pid}/relations`: a link to a task in a plan the caller cannot read says nothing of that task. */
export interface TaskRelationList {
  relations: TaskRelation[];
  hidden: number;
  /** The hidden ones, so that they can be removed; absent from an older service. */
  hidden_relations?: Pick<TaskRelation, "pid" | "kind" | "direction">[];
}

/**
 * What a comment, a reaction, a watch or an attachment is on (LT-4, LT-5, RM-3), as the service names it
 * (`discussion::SUBJECT_KINDS`). NC-1 slice 5 shows them on a task only.
 */
export type DiscussionSubjectKind =
  | "plan"
  | "task"
  | "risk"
  | "proposal"
  | "idea"
  | "canvas_item"
  | "budget_line"
  | "scenario"
  | "document_version";

/** One live comment, as `GET /api/comments` lists it (oldest first). `author_sub` is the writer's token `sub`. */
export interface Comment {
  pid: string;
  subject_kind: DiscussionSubjectKind;
  subject_pid: string;
  author_sub: string | null;
  body: string;
  created_at: string;
  updated_at: string;
  /** When the author last changed it; null when never edited. */
  edited_at: string | null;
}

/** `POST /api/comments` (LT-4): at most 4000 characters, not blank. */
export interface CommentBody {
  subject_kind: DiscussionSubjectKind;
  subject_pid: string;
  body: string;
}

/** `PUT /api/comments/{pid}`: the author's new text; the previous one is kept. */
export interface CommentEditBody {
  body: string;
}

/** One earlier version of a comment, from `GET /api/comments/{pid}/history` (oldest first). */
export interface CommentEdit {
  previous_body: string;
  edited_by: string | null;
  created_at: string;
}

/** The closed set of reactions (`discussion::REACTION_KINDS`). */
export type ReactionKind =
  "thumbs_up" | "heart" | "celebrate" | "eyes" | "question";

/** `POST /api/reactions` and its `POST /api/reactions/remove` twin. */
export interface ReactionBody {
  subject_kind: DiscussionSubjectKind;
  subject_pid: string;
  kind: ReactionKind;
}

/** `GET /api/reactions`: a count for every kind (zero included) and the caller's own. */
export interface ReactionSummary {
  counts: Partial<Record<ReactionKind, number>>;
  mine: ReactionKind[];
}

/** `POST /api/watchers` and its `POST /api/watchers/unwatch` twin (RM-3). */
export interface WatchBody {
  subject_kind: DiscussionSubjectKind;
  subject_pid: string;
}

/** `GET /api/watchers`: how many follow the subject and whether the caller does; nobody is named. */
export interface WatchStatus {
  count: number;
  mine: boolean;
}

/** One live attachment, as `GET /api/attachments` lists it (LT-5). */
export interface Attachment {
  pid: string;
  filename: string;
  content_type: string;
  size_bytes: number;
  sha256: string;
  uploaded_by: string | null;
  created_at: string;
}

/** What `POST /api/attachments` answers: the stored name (cleaned by the service), type, size and hash. */
export interface AttachmentUploaded {
  pid: string;
  filename: string;
  content_type: string;
  size_bytes: number;
  sha256: string;
}

/** One task in `GET /api/plans/{pid}/cpm` (SC-1, SC-2). Dates are `YYYY-MM-DD`. */
export interface CpmNode {
  pid: string;
  title: string | null;
  status: string | null;
  early_start: string;
  early_finish: string;
  late_start: string;
  late_finish: string;
  /** Business days it can slip before the project finish moves; negative = cannot meet a constraint or deadline. */
  total_float: number;
  /** Business days before any successor is delayed. */
  free_float: number;
  critical: boolean;
  near_critical: boolean;
  planned_start: string | null;
  /** The stored business-day duration (0 = milestone). */
  duration_days: number | null;
  /** Optimistic duration in business days for schedule risk; the likely one is `duration_days`. */
  duration_optimistic_days?: number | null;
  /** Pessimistic duration in business days. */
  duration_pessimistic_days?: number | null;
  /** Business-day logic forces the start later than planned. */
  pushed_days: number;
  constraint: "snet" | "snlt" | "fnet" | "fnlt" | "mso" | "mfo" | null;
  /** PJ-5 / PJ-6: work in minutes, units as a percent of the assignee's day, and the rule and contour. */
  work_minutes?: number | null;
  units_percent?: number | null;
  scheduling_rule?: SchedulingRule | null;
  contour?: Contour | null;
  constraint_date: string | null;
  deadline: string | null;
  /** PJ-13: a task of another plan, in this plan's network because a link joins them. */
  external?: boolean;
  plan_pid?: string;
  plan_name?: string;
  /** A hard constraint pins this task earlier than its predecessors allow. */
  hard_conflict: boolean;
  /** `plan`, or `plan+person` when the assignee's own calendar narrows it. */
  calendar: "plan" | "plan+person";
}

/** A dependency between two tasks. */
export interface CpmEdge {
  pid: string;
  predecessor_pid: string;
  successor_pid: string;
  kind: "fs" | "ss" | "ff" | "sf";
  /** Business days; negative is a lead. */
  lag_days: number;
  /** PJ-13: exactly one end is a task of another plan. */
  cross_plan?: boolean;
}

/**
 * A task `GET /api/plans/{pid}/cpm` could not schedule, and why. The stored fields are named as on {@link CpmNode} and are
 * `null` when unset; a service from before AU-162 leaves them out, so absent means "not said", never "unset".
 */
export interface CpmUnscheduled {
  pid: string;
  title: string | null;
  reason: "no_duration" | "no_anchor" | "date_out_of_range";
  /** A task of another plan, as on {@link CpmNode}. Its stored fields are then `null` for "not given here", not "unset". */
  external?: boolean;
  planned_start?: string | null;
  duration_days?: number | null;
  duration_optimistic_days?: number | null;
  duration_pessimistic_days?: number | null;
  constraint?: CpmNode["constraint"];
  constraint_date?: string | null;
  deadline?: string | null;
}

/** `GET /api/plans/{pid}/cpm`. */
export interface Cpm {
  plan_pid: string;
  /** `plan` or `default` (all seven days work). */
  calendar: "plan" | "default";
  calendar_conflicts: string[];
  project_finish: string | null;
  nodes: CpmNode[];
  /** The dependencies used, so a diagram can draw them. */
  edges: CpmEdge[];
  unscheduled: CpmUnscheduled[];
  ignored_edges: string[];
  critical_chains: string[][];
  chains_truncated: boolean;
  /** The latest finish across the plan and what it is linked to. */
  network_finish?: string | null;
  /** Dependencies to a plan the caller may not read: counted, never named. */
  restricted_edges?: {
    pid: string;
    task_pid: string;
    side: "predecessor" | "successor";
    label: string;
  }[];
  external_truncated?: boolean;
  /** PJ-7: each hammock with the span derived across the linked network. */
  hammocks?: Hammock[];
  note: string;
}

/** A schedule baseline (SC-3): a numbered, append-only snapshot. */
export interface ScheduleBaseline {
  pid: string;
  version: number;
  reason: string;
  created_by: string | null;
  created_at: string;
  task_count: number;
  project_finish: string | null;
}

/** How a task compares with a baseline. */
export type VarianceStanding =
  | "slipped"
  | "pulled_in"
  | "on_baseline"
  | "added"
  | "removed"
  | "unmeasurable";

export interface VarianceRow {
  task_pid: string;
  title: string;
  standing: VarianceStanding;
  baseline_start: string | null;
  baseline_finish: string | null;
  start: string | null;
  finish: string | null;
  /** Business days; positive is later; null when no variance can be stated. */
  start_variance_days: number | null;
  finish_variance_days: number | null;
  duration_variance_days: number | null;
  reason?: string;
}

/** `GET /api/plans/{pid}/schedule-variance`. */
export interface ScheduleVariance {
  /** `null` when no baseline has been taken. */
  baseline: ScheduleBaseline | null;
  reason?: "no_baseline";
  note: string;
  variance: {
    rows: VarianceRow[];
    summary: {
      baseline_tasks: number;
      current_tasks: number;
      matched: number;
      slipped: number;
      pulled_in: number;
      on_baseline: number;
      unmeasurable: number;
      added: number;
      removed: number;
      /** Business days the plan's own finish moved; null when either side has no finish. */
      plan_finish_slip_days: number | null;
    };
  } | null;
}

/** What is incomplete on a RACI row. */
export type RaciFinding =
  "no_accountable" | "no_responsible" | "many_accountable";

/** `GET /api/plans/{pid}/raci`. */
export interface RaciMatrix {
  plan_pid: string;
  /** Everyone who holds a letter anywhere, sorted. */
  people: string[];
  rows: {
    task_pid: string;
    title: string;
    cells: Record<string, string>;
    findings: RaciFinding[];
  }[];
  summary: {
    tasks: number;
    complete: number;
    missing_accountable: number;
    multiple_accountable: number;
    missing_responsible: number;
  };
  workload: {
    person_ref: string;
    responsible: number;
    accountable: number;
    consulted: number;
    informed: number;
  }[];
}

/** A basis-point ratio (10 000 = 1.0), or why there is none. */
export interface EvRatio {
  bp: number | null;
  absent?:
    | "no_planned_value_yet"
    | "no_actuals_recorded"
    | "no_planned_value"
    | "finish_date_unknown"
    | "finished_before_baseline";
}

/** One currency's earned-value figures (SC-4). Money is minor units. */
export interface EvBlock {
  currency: string;
  baseline_version: number;
  bac_minor: number;
  pv_minor: number;
  ev_minor: number;
  /** `null` when actual cost cannot be stated. */
  ac_minor: number | null;
  sv_minor: number;
  cv_minor: number | null;
  spi: EvRatio;
  cpi: EvRatio;
  /** Earned schedule: the calendar days elapsed at which the plan should have earned what has been earned. */
  earned_schedule_days: number | null;
  /** Calendar days elapsed since the baseline started (the actual time). */
  actual_days: number;
  spi_t: EvRatio;
}

/** `GET /api/plans/{pid}/earned-value`. */
export interface EarnedValue {
  plan_pid: string;
  as_of: string;
  /** `null` with `absent` when there is nothing to show. */
  blocks: EvBlock[] | null;
  absent?: "no_baseline" | "no_weighted_tasks";
  reason?: string;
  percent_complete?: {
    percent_bp: number;
    default_method: "zero_hundred" | "fifty_fifty" | "points";
    weighting: "equal" | "points";
    tasks_counted: number;
    unweighted_tasks: string[];
    manual_tasks: string[];
    /** Any task is counted by a person-entered percent. */
    manual: boolean;
    tasks: {
      pid: string;
      weight: number;
      percent_bp: number;
      method: "zero_hundred" | "fifty_fifty" | "manual";
    }[];
  };
  unbaselined_currencies?: string[];
  /** Currencies with a baseline whose figures cannot be worked out. */
  unreadable_currencies?: string[];
  ac_source?: string;
  note?: string;
}

export type EvRag = "green" | "amber" | "red" | "unknown";

/** An amount, or why there is none (EVM analytics, SC-5). */
export interface EvAmount {
  minor: number | null;
  absent?:
    | "no_actual_cost"
    | "undefined_denominator"
    | "no_bottom_up_estimate"
    | "budget_exhausted"
    | "no_remaining_cost"
    | "too_large";
}

export interface EvTcpi {
  bp: number | null;
  absent?: EvAmount["absent"];
  needs_improved_efficiency: boolean;
}

/** `GET /api/plans/{pid}/earned-value/forecast`. */
export interface EvForecast {
  plan_pid: string;
  as_of: string;
  /** `null` with `absent` when there is nothing to forecast against. */
  forecasts:
    | {
        currency: string;
        baseline_version: number;
        spi: { bp: number | null; rag: EvRag };
        cpi: { bp: number | null; rag: EvRag };
        variants: {
          variant: "budget_rate" | "cpi" | "cpi_spi" | "bottom_up";
          formula: string;
          eac: EvAmount;
          etc: EvAmount;
          vac: EvAmount;
        }[];
        recommended: { variant: string; why: string; eac_minor: number | null };
        tcpi_to_budget: { tcpi: EvTcpi; rag: EvRag };
        tcpi_to_recommended_eac: { tcpi: EvTcpi; rag: EvRag } | null;
        bac_minor: number;
        ev_minor: number;
        ac_minor: number | null;
      }[]
    | null;
  absent?: "no_baseline" | "no_weighted_tasks";
  reason?: string;
  thresholds?: { values: Record<string, number>; source: string };
  note?: string;
}

/** `GET /api/plans/{pid}/earned-value/series`. */
export interface EvSeries {
  plan_pid: string;
  curves: {
    currency: string;
    baseline_version: number;
    bac_minor: number;
    snapshots: number;
    /** Earned value and actual cost are null except on the days a snapshot was recorded. */
    points: {
      date: string;
      pv_minor: number;
      ev_minor: number | null;
      ac_minor: number | null;
    }[];
  }[];
  note: string;
}

/** `GET /api/plans/{pid}/earned-value/rollup`. */
export interface EvRollup {
  root_plan_pid: string;
  as_of: string;
  currencies: {
    currency: string;
    totals: {
      bac_minor: number;
      pv_minor: number;
      ev_minor: number;
      ac_minor: number;
      plans: number;
      plans_without_ac: number;
    };
    spi: { bp: number | null; rag: EvRag };
    cpi: { bp: number | null; rag: EvRag; absent?: string | null };
    eac: {
      minor: number | null;
      plans_counted: number;
      plans_total: number;
      note: string;
    };
    vac_minor: number | null;
  }[];
  plans_without_figures: number;
  plans_with_a_currency_left_out?: number;
  /** The plans beneath are more than one roll-up reads, so the totals are not of every plan. */
  truncated?: boolean;
  /** How many of those plans the totals do not hold. */
  plans_not_counted?: number;
  note: string;
}

/** `PUT …/tasks/{pid}/schedule` body; an absent field clears it. */
export interface TaskScheduleBody {
  start_date?: string | null;
  /** Duration in business days. */
  duration_days?: number | null;
  constraint_kind?: string | null;
  constraint_date?: string | null;
  deadline?: string | null;
  /** Required for a hard constraint (`mso`, `mfo`). */
  reason?: string | null;
}

/** What moved across the network after a schedule edit (PJ-8). */
export interface ScheduleMoved {
  task: { pid: string };
  moved:
    | {
        pid: string;
        moved: "start" | "finish" | "both";
        /** Business days the start moved; positive is later. */
        start_days: number;
        /** Business days the finish moved; positive is later. */
        finish_days: number;
      }[]
    | null;
  note: string | null;
}

/** A working calendar (SC-2): seven `0`/`1` characters, Monday first, plus holidays. */
export interface WorkCalendarView {
  source: "default" | "plan" | "person";
  weekdays: string;
  holidays: string[];
  note?: string;
}

/** `GET /api/plans/{pid}/modules` (RM-7): the feature modules a plan exposes. */
export interface PlanModules {
  plan_pid: string;
  /** `plan` when someone chose a set for this plan, `default` otherwise. */
  source: "plan" | "default";
  /** The enabled module keys. */
  modules: string[];
  available: Array<{ key: string; enabled: boolean; segments: string[] }>;
  default: string[];
  personal_preset: string[];
}

/** The five due-date buckets of `GET /api/me/tasks`, in display order. */
export const MY_WORK_BUCKETS = [
  "overdue",
  "today",
  "this_week",
  "later",
  "undated",
] as const;
export type MyWorkBucket = (typeof MY_WORK_BUCKETS)[number];

/**
 * A task's own schedule figure (SC-10): the critical-path total float in
 * business days. Only ever the caller's own task; absent (`null` on the task)
 * when the engine has no schedule data for it.
 */
export interface MyTaskSchedule {
  total_float: number;
  critical: boolean;
  late: boolean;
}

/** One task on the "My work" view. */
export interface MyTask {
  pid: string;
  title: string;
  status: string;
  due_date: string | null;
  points: number | null;
  plan_pid: string;
  plan_name: string;
  /** Null when there is no schedule data; `schedule_reason` says why. */
  schedule?: MyTaskSchedule | null;
  schedule_reason?: string | null;
}

/** `GET /api/me/tasks` response (LT-3). Every bucket is always present. */
export interface MyWork {
  tz: string;
  as_of: string;
  /** The caller's local calendar date in `tz`. */
  today: string;
  buckets: Record<MyWorkBucket, MyTask[]>;
  counts: Record<MyWorkBucket, number>;
  total: number;
  /** Tasks left out because their plan is not readable by this caller. */
  omitted_unreadable: number;
  truncated: boolean;
  /** Set (e.g. `sub_not_addressable`) when the buckets are empty for a stated reason. */
  reason: string | null;
}

/**
 * One line of `GET /api/me/inbox` (PL-5, NC-1 slice 4): a single notification, or a daily digest of several about
 * one subject on one local day. Nothing is dropped: `pids` names every notification the line stands for.
 */
export interface InboxItem {
  kind: string;
  subject_kind: string;
  subject_pid: string;
  /** The newest message in the group, as the service wrote it. */
  message: string;
  count: number;
  pids: string[];
  /** Whether any of them is unread. */
  unread: boolean;
  latest_at: string;
  /** Whether the line is a digest the person chose (`daily`). */
  digest: boolean;
}

/** `GET /api/me/inbox?tz=&unread=`: `unread_count` counts notifications, not lines. */
export interface MyInbox {
  tz: string;
  items: InboxItem[];
  unread_count: number;
}

/** A delivery channel a preference applies to (PL-5, LT-6, RM-11). */
export type NotificationChannel = "in_app" | "webhook" | "chat" | "email";

/** When an in-app notification of a kind arrives. */
export type NotificationDigest = "instant" | "daily";

/** One stored choice (`GET`/`PUT /api/me/notification-prefs`); no row for a kind and channel means the default. */
export interface NotificationPref {
  pid: string;
  kind: string;
  channel: string;
  enabled: boolean;
  digest: string;
}

/** `GET /api/me/notification-prefs`: the caller's own choices, what can be chosen and the default. */
export interface NotificationPrefs {
  prefs: NotificationPref[];
  known_kinds: string[];
  channels: string[];
  digests: string[];
  default: { enabled: boolean; digest: string };
}

/**
 * `PUT /api/me/notification-prefs`: set one choice. The channel is always sent (the service reads a missing one as
 * `in_app`). Checked against the service's schema by `client-bodies.test.ts` (CQ-9).
 */
export interface NotificationPrefBody {
  kind: string;
  channel: NotificationChannel;
  enabled: boolean;
  digest: NotificationDigest;
}

/** `POST /api/me/notification-prefs/reset`: back to the default for one kind and channel. */
export interface NotificationPrefResetBody {
  kind: string;
  channel: NotificationChannel;
}

/** The kinds of destination a person may register (LT-6, RM-11). */
export type SinkKind =
  "webhook" | "slack" | "mattermost" | "discord" | "telegram" | "email";

/** `POST /api/me/notification-sinks`: the destination is a secret, never shown back in full. */
export interface NotificationSinkBody {
  kind: SinkKind;
  destination: string;
  /** Only Telegram needs one: `{ chat_id }`. */
  settings?: { chat_id: string };
}

/** One of the caller's destinations, as the service shows it: the destination is masked. */
export interface NotificationSink {
  pid: string;
  kind: string;
  enabled: boolean;
  channel: string;
  /** Scheme and host and the last four characters, or `***@domain`; never the whole secret. */
  destination: string;
}

/**
 * One recent delivery to a sink (`GET …/notification-sinks/{pid}/deliveries`). `last_error` is the service's own
 * text, and a transport error can quote the destination, so no page shows it.
 */
export interface SinkDelivery {
  notification_pid: string;
  status: string;
  attempts: number;
  last_error: string | null;
  next_attempt_at: string | null;
  delivered_at: string | null;
}

/** A time-boxed sprint. */
export interface Sprint {
  pid: string;
  name: string;
  starts_on: string;
  ends_on: string;
}

/** `GET .../burndown` response. */
export interface Burndown {
  as_of: string;
  sprint: { pid: string; name: string; starts_on: string; ends_on: string };
  total_tasks: number;
  derivation: string;
  points: Array<{ date: string; remaining: number }>;
}

/** `GET .../standup` response. */
export interface Standup {
  as_of: string;
  since: string;
  item: InsightItemRef;
  tasks_created: Array<{
    at: string;
    task: string | null;
    actor: string | null;
  }>;
  tasks_moved: Array<{
    at: string;
    task: string | null;
    actor: string | null;
    move: unknown;
  }>;
  blocked_now: Task[];
  /** More happened than is listed (AU-132). */
  truncated?: boolean;
  risks_raised_estate_wide: number;
}

/** `GET /api/engineering/blocked` response. */
export interface BlockedWork {
  as_of: string;
  derivation: string;
  blocked: Array<Task & { item: InsightItemRef | null }>;
}

/** `GET /api/engineering/moscow` response. */
export interface MoscowView {
  as_of: string;
  convention: string;
  bands: Record<string, InsightItemRef[]>;
  untagged: number;
}

/** `GET /api/engineering/delivery-links` response. */
export interface DeliveryLinks {
  as_of: string;
  schemes: string[];
  tracked: Array<{
    item: InsightItemRef;
    links: Array<{ scheme: string; value: string }>;
  }>;
  untracked: InsightItemRef[];
}

/** `GET /api/engineering/milestone-calendar` response. */
export interface MilestoneCalendar {
  as_of: string;
  kinds: string[];
  milestones: Array<{
    pid: string;
    name: string;
    kind: string;
    due: string;
    done: boolean;
    item: InsightItemRef | null;
  }>;
}

/** One sprint retro / feedback note. */
export interface SprintNote {
  pid: string;
  sprint_pid: string;
  category: "went_well" | "improve" | "action" | "feedback";
  body: string;
  task_pid: string | null;
}

/** `GET .../velocity` response. */
export interface Velocity {
  as_of: string;
  note: string;
  sprints: Array<{
    sprint: { pid: string; name: string; starts_on: string; ends_on: string };
    tasks_done: number;
    points_done: number;
    unpointed_done: number;
  }>;
}

/** `GET /api/devops/metrics` response. */
export interface DevopsMetrics {
  as_of: string;
  window_months: number;
  derivation: string;
  deploys: number;
  deploys_by_month: Record<string, number>;
  deploys_by_environment: Record<string, number>;
  incidents: number;
  incidents_by_month: Record<string, number>;
  resolved_incidents: number;
  unresolved_incidents: number;
  median_recovery_hours: number | null;
  declared_cause_incidents: number;
  change_failure_rate: number | null;
}

/** `GET /api/devops/releases` response. */
export interface DevopsReleases {
  as_of: string;
  releases: Array<{
    pid: string;
    occurred_at: string;
    environment: string | null;
    version: string | null;
    reference: string | null;
    item: InsightItemRef | null;
  }>;
}

/** Options shared by the Monte Carlo endpoints. */
export interface SimOptions {
  iterations?: number;
  seed?: number;
  distribution?: "triangular" | "pert";
  fallbackBandPercent?: number;
}

/** Those of the joint run of schedule and cost, which alone reads the last two. */
export interface JointSimOptions extends SimOptions {
  currency?: string;
  delayCostPerDayMinor?: number;
}

export function simQuery(o: JointSimOptions): string {
  const q = new URLSearchParams();
  if (o.iterations) q.set("iterations", String(o.iterations));
  if (o.seed !== undefined) q.set("seed", String(o.seed));
  if (o.distribution) q.set("distribution", o.distribution);
  if (o.fallbackBandPercent !== undefined)
    q.set("fallback_band_percent", String(o.fallbackBandPercent));
  if (o.currency) q.set("currency", o.currency);
  if (o.delayCostPerDayMinor !== undefined)
    q.set("delay_cost_per_day_minor", String(o.delayCostPerDayMinor));
  const qs = q.toString();
  return qs ? `?${qs}` : "";
}

// ---- timesheets (LT-11; NC-1 slice 6) ----

/** Where a person's week stands: `open` until it is submitted; `approved` is final and locks the week. */
export type TimesheetStatus = "open" | "submitted" | "approved" | "rejected";

/** Whole minutes, billable and non-billable always apart. */
export interface TimesheetSplit {
  billable: number;
  non_billable: number;
}

/** One plan's line of the week: minutes on each of the seven days, Monday first. */
export interface TimesheetRow {
  plan_pid: string;
  by_day: number[];
  split: TimesheetSplit;
  total: number;
}

/** The week grid (`timesheets::grid`). An empty week has `total: null` and `reason: "no_entries"`, never zero. */
export interface TimesheetGrid {
  /** The seven civil dates, Monday to Sunday. */
  days: string[];
  rows: TimesheetRow[];
  day_totals: number[];
  split: TimesheetSplit;
  total: number | null;
  reason: "no_entries" | null;
}

/** `GET /api/timesheets?person=&week=`: one person's week and its approval state. */
export interface TimesheetWeek {
  person: string;
  week: string;
  week_start: string;
  status: string;
  decided_by: string | null;
  decision_comment: string | null;
  grid: TimesheetGrid;
  /** Entries in plans the reader may not see, left out of the grid. */
  omitted_unreadable: number;
}

/** `POST /api/timesheets/submit`: the caller's own week (the person is taken from the token when left out). */
export interface TimesheetSubmitBody {
  person?: string | null;
  week: string;
}

/** `POST /api/timesheets/decide`: an approver's decision on someone else's submitted week. */
export interface TimesheetDecideBody {
  person: string;
  week: string;
  decision: "approved" | "rejected";
  /** Required, and not blank, when rejecting. */
  comment?: string | null;
}

/** The stored state row `submit` and `decide` answer with. */
export interface TimesheetWeekState {
  pid: string;
  person_ref: string;
  week_start: string;
  status: string;
  submitted_at: string | null;
  decided_by: string | null;
  decided_at: string | null;
  decision_comment: string | null;
}

// ---- access review and break-glass access (RG-9, RG-10; NC-1 slice 7) ----

/** One grant that stands today in the access ledger (`GET /api/access-review`). */
export interface AccessReviewGrant {
  plan_pid: string;
  person_ref: string;
  /** What access, in the words it was recorded with. */
  access: string;
  /** The civil date the grant was recorded. */
  granted_on: string;
  granted_by: string | null;
  note: string | null;
  /** Calendar days since it was granted. */
  age_calendar_days: number;
  /** Whether it is at or over the review age. */
  review_due: boolean;
  /** The civil date a reviewer last confirmed this grant, if any (RE-22). */
  last_confirmed_on?: string | null;
  /** Who last confirmed this grant, if any (RE-22). */
  last_confirmed_by?: string | null;
  /** Calendar days since the grant was granted or last confirmed (RE-22). */
  review_age_calendar_days?: number;
}

/** `POST /api/access-review/confirmations`: a named reviewer confirms a standing grant (RE-22). */
export interface ConfirmAccessBody {
  plan_pid: string;
  /** `person:` or `worker:` reference; cannot be the caller. */
  person_ref: string;
  /** The access, as it was recorded (compared without case). */
  access: string;
  /** Optional note, at most 500 characters. */
  note?: string | null;
}

/** The recorded confirmation returned by `POST /api/access-review/confirmations` (RE-22). */
export interface AccessConfirmation {
  pid: string;
  confirmed_on: string;
  confirmed_by: string;
}

/** `GET /api/access-review`: administrators only; longest unreviewed first; the caller's readable plans only; audited. */
export interface AccessReview {
  /** The deployment's today, a civil date. */
  as_of: string;
  older_than_days: number;
  standing: number;
  review_due: number;
  grants: AccessReviewGrant[];
  note: string;
}

/** The access review's query: one plan or every readable one, and the review age in calendar days. */
export interface AccessReviewQuery {
  plan?: string;
  older_than_days?: number;
}

/** `POST /api/break-glass`: open a private plan for a limited time, telling a second person. */
export interface BreakGlassOpenBody {
  plan_pid: string;
  /** Why, at least 20 characters once trimmed, at most 1000. */
  reason: string;
  /** 1 to 240; the service's default is 60 when left out. */
  minutes?: number | null;
  /** A `person:` or `worker:` reference, not the caller. */
  notify_ref: string;
}

/** What `POST /api/break-glass` answers. */
export interface BreakGlassOpened {
  pid: string;
  plan_pid: string;
  expires_at: string;
  notified: boolean;
}

/** One break-glass grant (`GET /api/break-glass`, and the revoke's answer). A grant is never deleted. */
export interface BreakGlassGrant {
  pid: string;
  plan_pid: string;
  /** Who holds it (the token subject). */
  sub: string;
  reason: string;
  notify_ref: string;
  opened_at: string;
  expires_at: string;
  revoked_at: string | null;
  revoked_by: string | null;
  /** In force now: not revoked and not expired, as the service read it. */
  live: boolean;
}

/** `GET /api/break-glass`: the caller's grants (every grant for an administrator), newest first, at most 500. */
export interface BreakGlassList {
  grants: BreakGlassGrant[];
  live: number;
}

// ---- strategy canvases (LT-1, NC-1 slice 9) ----

/** One box of a built-in canvas template (`GET /api/canvas-templates`); `title` is the service's English label. */
export interface CanvasBoxDef {
  key: string;
  title: string;
}

/** A built-in canvas template: an ordered list of boxes. */
export interface CanvasTemplate {
  key: string;
  title: string;
  boxes: CanvasBoxDef[];
}

/** A canvas row; `plan_pid` is `null` for a free-standing canvas. */
export interface Canvas {
  pid: string;
  plan_pid: string | null;
  template: string;
  title: string;
  description: string | null;
  created_at: string;
  updated_at: string;
}

/** One item on a canvas. `promoted_to_*` are set once it has become an idea, a risk or an objective. */
export interface CanvasItem {
  pid: string;
  canvas_pid: string;
  box_key: string;
  body: string;
  owner_ref: string | null;
  position: number;
  promoted_to_kind: "idea" | "risk" | "objective" | null;
  promoted_to_pid: string | null;
  created_at: string;
  updated_at: string;
}

/** `GET /api/canvases/{pid}`: the canvas, every box of its template (empty ones at count 0) and its items in order. */
export interface CanvasView {
  canvas: Canvas;
  boxes: Array<{ key: string; title: string; count: number }>;
  items: CanvasItem[];
}

/** `POST /api/canvases` body. */
export interface CanvasCreateBody {
  template: string;
  title: string;
  description?: string;
  plan_pid?: string;
}

/** `POST /api/canvases/{pid}/items` body. */
export interface CanvasItemBody {
  box: string;
  body: string;
}

/** `PUT /api/canvases/{pid}/items/{item}` body; a field left out is kept. */
export interface CanvasItemUpdateBody {
  box?: string;
  body?: string;
}

/** `POST …/items/{item}/promote` body; a risk needs probability and impact, 1 to 5, never defaulted. */
export interface CanvasPromoteBody {
  target: "idea" | "risk" | "objective";
  probability?: number;
  impact?: number;
}

// ---- plan templates (LT-2, NC-1 slice 9) ----

/** One row of `GET /api/plan-templates`: name, description and size, not the snapshot. A starter is built in (BR-13). */
export interface PlanTemplateSummary {
  pid: string;
  name: string;
  description: string | null;
  starter: boolean;
  plans: number;
  needs_start_date: boolean;
}

/** One task as a template keeps it: no person, no date but an offset in days from the start. */
export interface TemplateTask {
  key: number;
  title: string;
  description: string | null;
  points: number | null;
  flow_type: string | null;
  due_offset_days: number | null;
  component: string | null;
  parent: number | null;
}

/** One plan as a template keeps it; `parent` is the key of its parent within the template. */
export interface TemplateNode {
  key: number;
  parent: number | null;
  plan: { name: string; kind?: string | null; [field: string]: unknown };
  start_offset_days: number | null;
  target_offset_days: number | null;
  components: string[];
  tasks: TemplateTask[];
  milestones: Array<{ name: string; kind: string | null; offset_days: number }>;
}

/** `GET /api/plan-templates/{pid}`: the template and its whole snapshot, parents before children. */
export interface PlanTemplate {
  pid: string;
  name: string;
  description: string | null;
  version: number;
  created_by: string | null;
  source_plan_pid: string | null;
  created_at: string;
  updated_at: string;
  snapshot: {
    base_date: string | null;
    has_offsets: boolean;
    nodes: TemplateNode[];
  };
}

/** `POST /api/plans/{pid}/save-as-template` body. */
export interface SaveTemplateBody {
  name: string;
  description?: string;
}

/** What saving a plan as a template captured; `omitted_unreadable` counts plans under it the caller cannot read. */
export interface SavedTemplate {
  pid: string;
  name: string;
  plans: number;
  tasks: number;
  milestones: number;
  needs_start_date: boolean;
  omitted_unreadable: number;
}

/** `POST /api/plans/from-template/{tpl}` body. `start_date` is required when the template carries dates. */
export interface InstantiateTemplateBody {
  name?: string;
  start_date?: string;
  parent_pid?: string;
}

/** What starting a plan from a template made; `root_pid` is the new top plan. */
export interface InstantiatedTemplate {
  root_pid: string;
  plans: string[];
  tasks_created: number;
  milestones_created: number;
}

// ---- delivery confidence (DP-2, NC-1 slice 11) ----

/** The five-point scale, best first (`SCALE` in the service's `src/delivery_confidence.rs`). */
export const CONFIDENCE_SCALE = [
  "green",
  "amber_green",
  "amber",
  "amber_red",
  "red",
] as const;
export type ConfidenceValue = (typeof CONFIDENCE_SCALE)[number];

/** One stated assessment; the history is append-only. `assessor` is the recorded actor, not a resolved person. */
export interface ConfidenceAssessment {
  pid: string;
  plan_pid: string;
  value: ConfidenceValue;
  kind: "self" | "independent";
  rationale: string;
  assessor: string | null;
  assessed_on: string;
}

/** `GET /api/plans/{pid}/delivery-confidence`: what the map shows (the latest independent one, else the latest self
 * one, else `not_assessed`) and the whole history, oldest first. */
export interface ConfidenceView {
  plan_pid: string;
  shown: {
    value: ConfidenceValue | "not_assessed";
    kind?: "self" | "independent";
    assessed_on?: string;
    stale?: boolean;
    marked_self?: boolean;
  };
  history: ConfidenceAssessment[];
}

/** `PUT /api/plans/{pid}/delivery-confidence` body: a value, who says it, why (ten characters or more), and when. */
export interface ConfidenceBody {
  value: ConfidenceValue;
  kind: "self" | "independent";
  rationale: string;
  assessed_on?: string;
}

// ---- delivery exceptions (DP-3, NC-1 slice 11) ----

/** One delivery exception: opened when confidence reaches amber/red or red; complete when its cause, the decision
 * needed, an owner and a decide-by date are there; closed only by a recorded decision. */
export interface DeliveryException {
  pid: string;
  plan_pid: string;
  status: "open" | "closed";
  opened_at: string;
  opened_value: string;
  worst_value: string;
  worsened_count: number;
  cause: string | null;
  decision_needed: string | null;
  owner_ref: string | null;
  owner_role: string | null;
  decide_by: string | null;
  completed_at: string | null;
  complete: boolean;
  /** Which of `cause`, `decision_needed`, `owner` and `decide_by` are still missing. */
  missing: Array<"cause" | "decision_needed" | "owner" | "decide_by">;
  /** Not completed within the window, counted from when it opened; a late completion stays a breach. */
  breached: boolean;
  window_hours: number;
  hours_open: number;
  closed_at: string | null;
  decision: string | null;
  decided_by: string | null;
  /** The threshold that opened or joined it (EX-7, NC-1 slice 12 part a); null for one delivery confidence alone
   * opened. */
  threshold_kind?: "confidence_red_packs" | "forecast_past" | "p80_cap" | null;
}

/** `PUT /api/exceptions/{pid}` body; a field left out keeps its stored value. */
export interface ExceptionCompleteBody {
  cause?: string;
  decision_needed?: string;
  owner_ref?: string;
  owner_role?: string;
  decide_by?: string;
}

// ---- strategic aims and the portfolio map (DP-4, NC-1 slice 11) ----

/** `GET /api/portfolio-map`: the programmes (plans of kind Program) the caller can read, each once, under its primary
 * strategic aim; every aim is listed, with or without programmes, and the last group (`aim_pid: null`) is the
 * programmes with no primary aim. The same shape as a director pack's `portfolio_map`. */
export interface PortfolioMap {
  period: string;
  programmes_total: number;
  groups: Array<{
    aim_pid: string | null;
    aim: string;
    programmes: Array<{
      plan_pid: string;
      name: string;
      [field: string]: unknown;
    }>;
  }>;
}

// ---- planned gates and programme status (DP-5, NC-1 slice 11) ----

/** The gates, in order (`GATES` in the service's `src/governance.rs`). */
export const PLAN_GATES = [
  "g0_concept",
  "g1_feasibility",
  "g2_definition",
  "g3_delivery",
  "g4_launch",
  "g5_benefits",
] as const;

/** `GET /api/plans/{pid}/planned-gates`: the dates the plan expects its reviews at, for the gates that have one. */
export interface PlannedGates {
  plan_pid: string;
  planned_gates: Array<{ gate: string; planned_on: string }>;
}

export type ProgrammeStatus = "active" | "paused" | "stopped";

/** `GET /api/plans/{pid}/programme-status`: the status, the decisions behind it oldest first, and, while paused or
 * stopped, what the programme still holds. */
export interface ProgrammeStatusView {
  plan_pid: string;
  status: ProgrammeStatus;
  history: Array<{
    status: ProgrammeStatus;
    reason: string;
    decided_by: string | null;
    decided_on: string;
    gate_review_pid: string | null;
    exception_pid: string | null;
  }>;
  still_held: {
    allocations_flagged: number;
    money_by_currency: Array<{
      currency: string;
      planned_minor: number;
      actual_minor: number;
    }>;
    benefits: number;
  } | null;
}

/** `POST /api/plans/{pid}/programme-status` body: pause, resume (`active`) or stop, with a reason of ten characters or
 * more, citing a gate review or an exception of the programme if it follows from one. */
export interface ProgrammeStatusBody {
  status: ProgrammeStatus;
  reason: string;
  gate_review_pid?: string;
  exception_pid?: string;
}

// ---- funding sources (DP-6, NC-1 slice 11) ----

/** A funding source from the owner-supplied list; a retired one stays on the lines that have it. */
export interface FundingSource {
  pid: string;
  name: string;
  active: boolean;
}

// ---- the ledger's writes (EX-12, NC-1 slice 11) ----

/** `POST /api/funding-allocations` body; allocations are append-only. */
export interface AllocationBody {
  funding_source_pid: string;
  amount_minor: number;
  currency: string;
  allocated_on: string;
  reference?: string;
}

/** `POST /api/ledger/reconcile`'s answer: nothing is written. */
export interface ReconcileReport {
  rows: number;
  report: {
    matched: Array<{
      cost_code: string;
      line_pid: string;
      currency: string;
      ledger_minor: number;
      register_minor: number;
      difference_minor: number;
      rows: number;
    }>;
    unmatched: Array<{
      cost_code: string;
      currency: string;
      amount_minor: number;
      rows: number;
    }>;
    currency_mismatches: Array<{
      cost_code: string;
      row_currency: string;
      line_currency: string;
      amount_minor: number;
    }>;
    reconciled: boolean;
  };
}

// ---- the project buffer (DP-7, NC-1 slice 11) ----

/** `GET /api/plans/{pid}/project-buffer`: every declaration oldest first (append-only; the latest is the buffer), the
 * fever-chart reading now (an entry of a director pack's `buffer_fever.programmes`), and the chart's lines. */
export interface ProjectBufferView {
  plan_pid: string;
  history: Array<{
    buffer_days: number;
    source: "declared" | "rule";
    rule: string | null;
    note: string | null;
    declared_by: string | null;
    declared_on: string;
    baseline_version: number | null;
  }>;
  now: Record<string, unknown>;
  lines: Record<string, unknown>;
}

/** `PUT /api/plans/{pid}/project-buffer` body: a number of business days, or the rule, not both. */
export type ProjectBufferBody =
  | { buffer_days: number; note?: string }
  | { rule: "half_of_critical_duration"; note?: string };

// ---- benefit classification and validation (DP-9, NC-1 slice 11) ----

/** `PUT …/benefits/{benefit}/classification` body: a field left out is cleared, so the whole classification is sent. */
export interface BenefitClassifyBody {
  recurrence?: "recurring" | "one_off";
  annualized_minor?: number;
  classification?: "cash_releasing" | "non_cash_releasing" | "societal";
  kpi_pid?: string;
}

/** `GET …/benefits/{benefit}/validations`: the claim, the latest validated amount, the standing, and the history. */
export interface BenefitValidations {
  benefit: string;
  claimed_minor: number;
  validated_minor: number | null;
  standing: "not_claimed" | "claimed" | "partly_validated" | "validated";
  history: Array<{
    amount_minor: number;
    currency: string;
    validator: string | null;
    validated_on: string;
    evidence_attachment_pid: string | null;
    note: string | null;
  }>;
}

// ---- delivery model and reporting method (EX-2, EX-14, NC-1 slice 11) ----

/** The delivery models (`MODELS` in the service's `src/delivery_model.rs`). */
export const DELIVERY_MODELS = [
  "central_product",
  "central_platform_local_deployment",
  "local_programme_central_standards",
] as const;

/** `GET /api/plans/{pid}/delivery-model`: a programme's delivery model, its owning organization and its reporting method. */
export interface DeliveryProfile {
  delivery_model: (typeof DELIVERY_MODELS)[number] | null;
  delivery_owner: { organization_pid: string; name: string | null } | null;
  delivered_by_organization: boolean | null;
  /** `evm` (earned value, the default) or `product` (burn-up and flow). */
  reporting_method: "evm" | "product";
}

// ---- the threshold sweep (EX-7, NC-1 slice 11) ----

/** One threshold checked by `POST /api/threshold-sweep`. */
export interface ThresholdSweepRow {
  plan_pid: string;
  programme: string;
  kind: "confidence_red_packs" | "forecast_past" | "p80_cap";
  /** `null` when it could not be worked out (`not_computed`): neither crossed nor not crossed. */
  crossed: boolean | null;
  /** Set when it crossed (what the sweep did about it), or when it could not be worked out. */
  outcome?:
    | "opened"
    | "already_open"
    | "attached_to_open_exception"
    | "suppressed_by_override"
    | "not_computed";
  /** Why it could not be worked out: a sentence of the service, in English. */
  reason?: string;
  exception_pid?: string;
}

// ---- scorecards and the de-escalation tracker (EX-10, NC-1 slice 11) ----

/**
 * How a finished quarter stands. `because` is the service's own English (`"X: nothing recorded"`) and is never
 * shown: the page names what is not met or missing from the detail (`deescalation-view.ts`, `quarterReasons`).
 */
export type QuarterState =
  | { state: "met" }
  | { state: "not_met"; because: string[] }
  | { state: "missing"; because: string[] };

/** A quarter's label (`2026-Q3`) and its state. */
export interface QuarterStanding {
  quarter: string;
  state: QuarterState;
}

/** One scorecard in `GET /api/scorecards`. */
export interface ScorecardRow {
  pid: string;
  name: string;
  for_deescalation: boolean;
  active: boolean;
}

/** One KPI of a scorecard by finished quarter; `met` is null when nothing was recorded in the quarter. */
export interface ScorecardKpi {
  kpi_pid: string;
  name: string;
  /** The template measure it was made from, or null (NC-1 slice 12 part a). */
  template_key?: string | null;
  unit: string | null;
  direction: KpiDirection;
  target_value: number;
  quarters: Array<{
    quarter: string;
    value: number | null;
    observed_on: string | null;
    met: boolean | null;
  }>;
}

/** `GET /api/scorecards/{pid}?quarters=N`. `note` is the service's English and is not shown. */
export interface ScorecardView {
  scorecard: { pid: string; name: string; for_deescalation: boolean };
  quarters: string[];
  kpis: ScorecardKpi[];
  kpis_you_may_not_read: number;
  by_quarter: QuarterStanding[];
  note?: string;
}

/** One measure of `GET /api/scorecard-template`: no target. `name` is English and is not shown. */
export interface TemplateMeasure {
  key: string;
  name: string;
  direction: KpiDirection;
  unit: string;
}

/** A de-escalation criterion with the latest evidence per quarter (`met` null: nothing recorded). */
export interface DeescalationCriterion {
  pid: string;
  criterion: string;
  quarters: Array<{
    quarter: string;
    met: boolean | null;
    link: string | null;
    note: string | null;
    /** Who recorded the latest evidence (a person's reference, as stored) and when; null where nothing is recorded
     * (NC-1 slice 12 part a). */
    recorded_by?: string | null;
    recorded_on?: string | null;
  }>;
}

/** `GET /api/deescalation`. `level_note` is the service's English and is not shown. */
export interface DeescalationTracker {
  /** `set_by` is a person's reference as stored (NC-1 slice 12 part a), shown as returned. */
  level: {
    level: string;
    set_on: string;
    note: string | null;
    set_by?: string | null;
  } | null;
  level_note?: string;
  scorecard: { pid: string; name: string } | null;
  required_quarters: number;
  required_quarters_setting_unusable: boolean;
  consecutive_quarters_met: number;
  rule_satisfied: boolean;
  by_quarter: QuarterStanding[];
  criteria_count: number;
  kpis_you_may_not_read: number;
  kpis: ScorecardKpi[];
  criteria: DeescalationCriterion[];
  /** Newest first. */
  level_history: Array<{
    level: string;
    set_on: string;
    set_by?: string | null;
  }>;
}

// ---- status updates on a cadence, with their evidence (NC-4, BR-2, NC-1 slice 12 part b) ----

/** The call a status update makes. */
export type StatusCall = "on_track" | "at_risk" | "off_track";

/** Where a plan stands against its cadence, today in the deployment's time zone. */
export interface StatusStanding {
  due_on: string;
  due: boolean;
  overdue: boolean;
  days_overdue: number;
}

/**
 * One source of a claim, resolved for the reader: a record of the plan with its title (the record's own data), a
 * published number with its value now (`known: false` and `value: null` when it cannot be known, never zero), or
 * `unavailable` (gone, or not a record of the plan). A number's `definition` is the service's English and is not shown.
 */
export type StatusSource =
  | {
      source: string;
      state: "ok";
      kind: "metric";
      key: string;
      value: number | null;
      known: boolean;
      definition?: string | null;
    }
  | { source: string; state: "ok"; kind: string; pid: string; title: string }
  | { source: string; state: "unavailable" };

/** One status update, as posted (append-only). `posted_by` is a person's reference as stored, not a name. */
export interface StatusUpdate {
  pid: string;
  plan_pid: string;
  status: StatusCall;
  narrative: string;
  posted_on: string;
  posted_by: string | null;
  posted_at: string;
  claims: Array<{ text: string; sources: StatusSource[] }>;
}

/** `GET /api/plans/{pid}/status`: the latest update and where the plan stands; both cadence fields null with none. */
export interface PlanStatus {
  plan_pid: string;
  as_of: string;
  latest: StatusUpdate | null;
  cadence_days: number | null;
  standing: StatusStanding | null;
}

/** `GET`/`PUT /api/plans/{pid}/status-cadence` (the GET is a 404 when no cadence is set). */
export interface StatusCadence {
  plan_pid: string;
  cadence_days: number;
  set_on: string;
  set_by: string | null;
  standing: StatusStanding;
}

/** `GET /api/status-metrics`. `label`, `definition` and `note` are the service's English and are not shown. */
export interface StatusMetrics {
  due_soon_days: number;
  metrics: Array<{ key: string; label: string; definition: string }>;
  note: string;
}

/** One plan in `GET /api/status-updates/due`, most overdue first. `plan_name` is the plan's own data. */
export interface StatusDue {
  plan_pid: string;
  plan_name: string | null;
  cadence_days: number;
  standing: StatusStanding;
  latest_status: StatusCall | null;
  last_update_on: string | null;
}

/** `POST /api/plans/{pid}/status-updates` body. */
export interface StatusUpdateBody {
  status: StatusCall;
  narrative: string;
  claims?: Array<{ text: string; sources: string[] }>;
}

// ---- meetings, lessons and references (NC-14, BR-3, NC-8, BR-4; NC-1 slice 12 part e) ----------------------------

/** A meeting's state: planned, then held or cancelled; a held or cancelled meeting is a record and is not edited. */
export type MeetingStatus = "planned" | "held" | "cancelled";
/** What a meeting's outcome is. */
export type OutcomeKind = "decision" | "action" | "note";

/** A pointer from an agenda item, an outcome or a lesson to a record of the plan. */
export interface RecordLink {
  kind: string;
  pid: string;
}

/** Confidence in the evidence of a five-part decision paper (OF-12). */
export type EvidenceConfidence = "low" | "medium" | "high" | "not_stated";

/** One meeting in `GET /api/plans/{pid}/meetings`, newest first, without its items. */
export interface MeetingSummary {
  pid: string;
  title: string;
  forum?: string | null;
  scheduled_on: string;
  status: MeetingStatus;
  held_on: string | null;
}

/** One five-part decision paper attached to a meeting (OF-12). */
export interface MeetingPaper {
  pid: string;
  meeting_pid: string;
  title: string;
  decision_wanted: string;
  options: string;
  exposure: string;
  evidence_confidence: EvidenceConfidence;
  if_nothing_decided: string;
  link: { kind: string; pid: string; name: string | null } | null;
  created_at: string;
}

/** `POST /api/plans/{pid}/meetings/{mid}/papers` body (OF-12). */
export interface PaperBody {
  title: string;
  decision_wanted: string;
  options: string;
  exposure: string;
  evidence_confidence: EvidenceConfidence;
  if_nothing_decided: string;
  link?: RecordLink;
}

/** `GET /api/plans/{pid}/meetings/{mid}/papers` response (OF-12). */
export interface MeetingPapersResponse {
  meeting_pid: string;
  forum: string | null;
  reads_paper_text: false;
  papers: MeetingPaper[];
}

/** `GET /api/plans/{pid}/meetings/follow-through` and `GET /api/meetings/follow-through` response (OF-12). */
export interface MeetingFollowThrough {
  reads_paper_text: false;
  derivation: Record<string, unknown>;
  items_without_conclusion: Array<{
    plan_pid: string;
    plan_name: string;
    meeting_pid: string;
    meeting_title: string;
    forum: string | null;
    held_on: string | null;
    link: RecordLink | null;
    paper_pid?: string;
    paper_title?: string;
    sources: Array<"agenda" | "paper">;
  }>;
  open_actions: Array<{
    plan_pid: string;
    plan_name: string;
    meeting_pid: string;
    meeting_title: string;
    forum: string | null;
    held_on: string | null;
    outcome_index: number;
    text: string;
    link: RecordLink | null;
    task_pid: string | null;
    task_status: string | null;
    task_deleted: boolean;
  }>;
  items_in_multiple_forums: Array<{
    plan_pid: string;
    plan_name: string;
    link: RecordLink;
    forums: string[];
    meeting_count: number;
    meeting_pids: string[];
  }>;
  counts: {
    items_without_conclusion: number;
    open_actions: number;
    items_in_multiple_forums: number;
  };
  truncated: boolean;
}

/** An agenda item or outcome as `GET …/meetings/{mid}` returns it; `link.name` is the record's own title now, `null`
 * when the record is no longer there. */
export interface MeetingItem {
  kind: OutcomeKind | null;
  text: string;
  link: { kind: string; pid: string; name: string | null } | null;
}

/** `GET /api/plans/{pid}/meetings/{mid}`: an outcome carries its position and the task made from it (BR-3). */
export interface Meeting extends MeetingSummary {
  minutes: string | null;
  agenda: MeetingItem[];
  outcomes: Array<MeetingItem & { index: number; task_pid: string | null }>;
  papers?: MeetingPaper[];
}

/** `POST /api/plans/{pid}/meetings` body. */
export interface PlanMeetingBody {
  title: string;
  forum?: string;
  scheduled_on: string;
  agenda?: Array<{ text: string; link?: RecordLink }>;
}

/** `POST …/meetings/{mid}/held` body. */
export interface HeldMeetingBody {
  minutes: string;
  held_on?: string;
  outcomes?: Array<{ kind: OutcomeKind; text: string; link?: RecordLink }>;
}

/** One proposed task from a held meeting's minutes (BR-3). */
export interface TaskProposal {
  title: string;
  excerpt: string;
  outcome: number;
  assignee_ref?: string;
  due_on?: string;
  points?: number;
}

/** `POST …/task-proposals/preview` and `…/commit` body. */
export interface TaskProposalsBody {
  items: TaskProposal[];
}

/** `POST …/task-proposals/preview`: each proposal ready (with its assignee) or dropped with a reason code. */
export interface TaskProposalPreview {
  meeting: string;
  counts: { ready: number; dropped: number };
  items: Array<
    | { index: number; status: "ready"; assignee: string | null }
    | { index: number; status: "dropped"; reason: string }
  >;
}

/** `POST …/task-proposals/commit`: the tasks made, each with the outcome it came from. */
export interface TaskProposalCommit {
  meeting: string;
  created: Array<{ index: number; outcome: number; task_pid: string }>;
}

/** A lesson's category. */
export type LessonCategory = "went_well" | "went_badly" | "recommendation";

/** One lesson as stored (append-only; withdrawn ones are not listed). `recorded_by` is a reference, not a name. */
export interface Lesson {
  pid: string;
  plan_pid: string;
  occasion: string;
  category: LessonCategory;
  summary: string;
  detail: string | null;
  recorded_by: string | null;
  link_kind: string | null;
  link_pid: string | null;
  created_at: string;
}

/** `POST /api/plans/{pid}/lessons` body. */
export interface LessonBody {
  occasion: string;
  category: LessonCategory;
  summary: string;
  detail?: string;
  link?: RecordLink;
}

/** `GET /api/plans/{pid}/references?kind=&pid=`: the meetings and lessons that point at one record (BR-4). */
export interface RecordReferences {
  target: { kind: string; pid: string; title: string };
  meetings: Array<{
    meeting_pid: string;
    meeting_title: string;
    meeting_status: MeetingStatus;
    scheduled_on: string;
    part: "agenda" | "outcome";
    outcome_kind: OutcomeKind | null;
    text: string;
  }>;
  lessons: Array<{
    lesson_pid: string;
    occasion: string;
    category: LessonCategory;
    summary: string;
  }>;
  count: number;
}

/** One similar plan in `GET /api/proposals/{pid}/lessons`, best match first, with the match's evidence. */
export interface ProposalLessonMatch {
  plan_pid: string;
  plan_name: string;
  match: {
    score: number;
    confidence: "High" | "Medium" | "Low";
    breakdown: Record<string, number | boolean | null>;
  };
  lessons: Lesson[];
}

// ---- programme money, value and benefits, read live (NC-1 slice 12 part f, DP-7, DP-8, DP-9) ----

/** Where a forecast's estimate to complete came from. */
export type EtcSource = "tpc" | "baseline_remaining";

/** One plan's estimate at completion (`EAC = AC + ETC`), as `domain/src/financials.rs` builds it. */
export interface Forecast {
  /** `null` only when neither a baseline nor a total project control observation names a currency. */
  currency: string | null;
  actual_minor: number;
  /** Actual cost recorded in another currency than the forecast's: disclosed, never added in. `null` when it is in more
   * than one currency, as such amounts have no sum; `excluded_other_currencies` lists them. */
  excluded_other_currency_minor: number | null;
  /** The actual cost in each other currency, by currency code; one with nothing spent is not listed. */
  excluded_other_currencies: { currency: string; minor: number }[];
  estimate_to_complete_minor: number | null;
  etc_source: EtcSource | null;
  estimate_at_completion_minor: number | null;
  baseline_version: number | null;
  /** `unreadable_baseline`: the latest budget baseline cannot be totalled, so nothing is estimated from it. */
  absent: "no_currency_signal" | "unreadable_baseline" | null;
}

/** `GET /api/plans/{pid}/financials/forecast`. */
export interface PlanForecast {
  plan_pid: string;
  forecast: Forecast;
  as_of: string;
}

/** `GET /api/financials/forecast?plan=&depth=`: the forecast rolled up over the plans beneath one, a row per currency.
 * Its `note` is the service's English and is not shown. */
export interface ForecastRollup {
  as_of: string;
  root: { pid: string; name: string };
  note?: string;
  tree: {
    plans: number;
    depth_limit: number;
    truncated: boolean;
    revisits: number;
  };
  rollup: {
    rows: {
      currency: string;
      actual_minor: number;
      estimate_to_complete_minor: number;
      estimate_at_completion_minor: number;
      plans: number;
    }[];
    no_currency_signal: number;
    /** Plans left out of `rows`: their budget baseline cannot be totalled. */
    unreadable_baseline?: number;
  };
}

/** One phased budget baseline period. */
export interface BaselinePeriod {
  period_start: string;
  period_end: string;
  planned_minor: number;
}

/** One phased budget baseline version, newest first in `GET /api/plans/{pid}/budget-baselines`. */
export interface BudgetBaseline {
  pid: string;
  version: number;
  currency: string;
  approved_at: string;
  reason: string | null;
  periods: BaselinePeriod[];
}

/** `POST /api/plans/{pid}/budget-baselines`: a new version, frozen once approved. */
export interface BudgetBaselineBody {
  currency: string;
  periods: BaselinePeriod[];
  reason?: string;
}

/** A budget line as `GET /api/plans/{pid}/budget-lines` sends it, with its funding gate (a held tranche). */
export interface GatedBudgetLine {
  pid: string;
  description: string;
  currency: string;
  planned_minor: number;
  gate?: string | null;
  released_at?: string | null;
}

/** `POST /api/plans/{pid}/business-case`: a promised target, in the metric's own unit. */
export interface BusinessCaseBody {
  metric: string;
  baseline_value: number;
  target_value: number;
  unit?: string;
  source?: "charter" | "gate_review";
}

/** How a value point was arrived at. */
export type ValueMethod = "measured" | "estimated" | "asserted";

/** `POST /api/plans/{pid}/value-points`: an observed value. */
export interface ValuePointBody {
  value: number;
  method: ValueMethod;
  currency?: string;
  is_first_measurable?: boolean;
  evidence_ref?: string;
}

/** Why a value figure is absent (`domain/src/value.rs`). */
export type ValueAbsent =
  | "unrealized"
  | "no_denominator"
  | "mixed_currency"
  | "no_baseline"
  | "no_responses"
  | "overflow";

/** `GET /api/plans/{pid}/value-realization`. The adoption `reason` is the service's English and is not shown. */
export interface ValueRealization {
  plan_pid: string;
  transformation_roi: {
    basis_points: number | null;
    absent: ValueAbsent | null;
    /** The one currency of both amounts; `null` when there is no money, or more than one currency. */
    currency?: string | null;
    /** `null` with `unrealized` or `mixed_currency`. */
    realized_minor: number | null;
    /** `null` with `mixed_currency`. */
    investment_minor: number | null;
    measured_share_basis_points: number | null;
    /** Value points that are not money, so are in no figure here. */
    points_not_money?: number;
  };
  time_to_value: {
    observations: number;
    p50_days: number | null;
    p85_days: number | null;
    absent: ValueAbsent | null;
  };
  adoption: {
    measured: boolean;
    basis_points?: number | null;
    absent?: ValueAbsent | null;
    active_users?: number;
    target_users?: number;
    definition?: string;
    window_days?: number;
    reason?: string;
  };
  performance_to_business_case: {
    metric: string;
    baseline_value: number;
    target_value: number;
    promised_by: string | null;
    source: string;
    approved_at: string;
  }[];
  as_of: string;
}

/** Which actual cost the portfolio's earned value reads. */
export type AcSource = "budget_lines" | "labour" | "both";

// ---- Ranking and choosing (NC-1 slice 12 part g: NC-6, NC-7, EX-13) ----

/** How the prioritization queue ranks: the Smart Score, or a model scored from a person's estimates (NC-6). */
export type RankModel = "smart" | "wsjf" | "rice";
/** The two models scored from estimates. */
export type EstimateModel = "wsjf" | "rice";

/** A plan's estimated inputs for WSJF and RICE (`PUT` replaces them all; `null` is not estimated). */
export interface ScoringInputs {
  business_value: number | null;
  time_criticality: number | null;
  risk_reduction: number | null;
  job_size: number | null;
  reach: number | null;
  impact: number | null;
  confidence_percent: number | null;
  effort: number | null;
}

/** `GET /api/plans/{pid}/scoring-inputs`: `set` is false when none were ever saved. */
export interface ScoringInputsView {
  plan_pid: string;
  set: boolean;
  inputs: ScoringInputs;
  set_by: string | null;
  updated_at: string | null;
}

/** One component of a WSJF or RICE score; `explanation` is the service's English, never shown. */
export interface ModelScoreComponent {
  name: string;
  value: number | null;
  explanation: string;
}

/** An input a score is waiting for; `reason` is the service's English, never shown. */
export interface ModelScoreMissing {
  input: string;
  reason: string;
}

/** A model's score with its derivation; `formula` is the service's English, never shown. */
export interface ModelScore {
  model: EstimateModel;
  score: number | null;
  formula: string;
  components: ModelScoreComponent[];
  missing: ModelScoreMissing[];
}

/** `GET /api/plans/{pid}/score?model=`. */
export interface PlanModelScore {
  pid: string;
  name: string;
  inputs_set: boolean;
  score: ModelScore;
}

/** One plan in `GET /api/prioritization?model=wsjf|rice`, highest first, unscored last. */
export interface ModelRankedPlan {
  pid: string;
  name: string;
  kind: string | null;
  stage: string | null;
  score: number | null;
  missing_inputs: ModelScoreMissing[];
}

/** `GET /api/prioritization?model=wsjf|rice`. */
export interface ModelRanking {
  model: EstimateModel;
  plans: ModelRankedPlan[];
  scored_of: number;
  as_of: string;
}

/** Why the generator left a plan out. */
export type ScenarioExcludeReason =
  "no_score" | "foreign_currency" | "over_cap" | "must_include_conflict";

/** One plan's row in a generated choice: included, or left out with its reason. */
export interface ScenarioChoice {
  pid: string;
  included: boolean;
  score?: number | null;
  cost_minor?: number | null;
  /** It has budget lines in another currency, which the cost does not hold (AU-203). Absent from an older service. */
  cost_incomplete?: boolean;
  reason?: ScenarioExcludeReason | null;
}

/** One point of the efficient frontier: what the generator chooses at one budget cap. */
export interface FrontierPoint {
  budget_cap_minor: number;
  value: number;
  cost_minor: number;
  /** The chosen plans with budget lines in another currency: the cost is then the least that the choice costs (AU-203).
   * Absent from an older service, which does not say. */
  cost_incomplete?: string[];
  included: number;
  dominated: boolean;
  rationale: ScenarioChoice[];
}

/** `GET /api/scenarios/frontier`; `value` is the service's English, never shown. */
export interface Frontier {
  currency: string;
  value: string;
  points: FrontierPoint[];
}

/** `POST /api/scenarios/generate`. */
export interface GenerateScenarioBody {
  name?: string;
  budget_cap_minor?: number;
  currency?: string;
  must_include?: string[];
}

/** `POST /api/scenarios/generate`'s answer: the draft saved and every plan's row. */
export interface GeneratedScenario {
  pid: string;
  name: string;
  status: "draft";
  rationale: ScenarioChoice[];
}

/** `GET /api/proposals/forecast`: how many proposals will be approved in the next periods. `note`, `forecast.note` and
 * `forecast.reason` are the service's English, never shown. */
export interface IntakeForecast {
  as_of: string;
  note: string;
  history_window: {
    from: string;
    to: string;
    periods: number;
    period_days: number;
  };
  arrivals_per_period: number[];
  approvals_per_period: number[];
  forecast: {
    periods: number;
    days: number;
    trials: number;
    history_periods: number;
    median_items: number | null;
    at_least_items: number | null;
    at_most_items: number | null;
    reason: string | null;
    note: string;
  };
}

// ---- a person's own work (NC-1 slice 12 part h: PL-4, LT-7, RM-3, LT-11, RM-10, PJ-5) ----

/** `POST /api/me/planned-slots` (PL-4): time blocked for a task, as UTC instants. */
export interface PlannedSlotBody {
  task_pid: string;
  starts_at: string;
  ends_at: string;
}

/** A planned slot as the service stored it (its owner's own; never shown to anyone else). */
export interface PlannedSlot {
  pid: string;
  task_pid: string;
  starts_at: string;
  ends_at: string;
}

/** One slot of `GET /api/me/plan`, with the task it is for. */
export interface DayPlanSlot {
  pid: string;
  task: {
    pid: string;
    title: string;
    status: string;
    plan_pid: string;
    plan_name: string | null;
  };
  /** UTC. */
  starts_at: string;
  ends_at: string;
  /** The same instants written in the asked zone (not used: the page formats the UTC instants itself). */
  starts_local: string;
  ends_local: string;
}

/** `GET /api/me/plan?day=&tz=` (PL-4): one local day of the caller's slots, their clashes and what is due. */
export interface DayPlan {
  day: string;
  tz: string;
  /** The day's UTC bounds; 23 or 25 hours when the clocks change. */
  window: { from: string; to: string; hours: number };
  slots: DayPlanSlot[];
  /** Groups of slot pids that overlap (back to back is not a clash). */
  clashes: string[][];
  /** Open tasks assigned to the caller and due on the day. */
  due_on_day: Array<{ pid: string; title: string; plan_pid: string }>;
  /** Slots on tasks the caller can no longer read, left out. */
  omitted_unreadable: number;
}

/** `POST /api/me/feed-token` (LT-7): a feed token, shown once. `note` is the service's English and is never shown. */
export interface FeedTokenIssued {
  token: string;
  calendar_url: string;
  atom_url: string;
  note?: string;
}

/** `GET /api/me/watching` (RM-3): what the caller follows, newest first, at most 500; no names. */
export interface MyWatching {
  count: number;
  items: Array<{ subject_kind: string; subject_pid: string }>;
}

/** `GET /api/work-profile` (PJ-5): the work in every plan the caller can read, spread over periods. */
export interface PortfolioWorkProfile {
  from?: string;
  to?: string;
  period?: Grain;
  plans: Array<{
    plan_pid: string;
    name: string | null;
    work_minutes: number;
    unplaced_work_minutes: number;
    buckets: Bucket[];
  }>;
  totals: {
    buckets: Bucket[] | null;
    work_minutes: number;
    unplaced_work_minutes?: number;
  };
  /** `no_assignments` when no readable plan has a task carrying work. */
  reason?: string | null;
  /** English; never shown. */
  note?: string;
}

/** The three effort categories a time entry carries (anything else is stored as `unclassified`). */
export type EffortCategory = "unclassified" | "capex" | "opex";

/** `POST /api/plans/{pid}/time-entries` (LT-11): recorded effort, an assertion by a person. */
export interface TimeEntryBody {
  actor_ref: string;
  spent_on: string;
  minutes: number;
  task_pid?: string;
  category?: EffortCategory;
  billable?: boolean;
  note?: string;
}

/** One entry of `GET /api/plans/{pid}/time-entries` (every person's, newest first). */
export interface TimeEntry {
  pid: string;
  plan_pid: string;
  task_pid: string | null;
  actor_ref: string;
  spent_on: string;
  minutes: number;
  category: string;
  billable: boolean;
  note: string | null;
  created_at: string;
}

/** What `GET /api/time-reports` groups by (RM-10). */
export type TimeReportGroupBy =
  "person" | "plan" | "category" | "billable" | "month";

/** The query of `GET /api/time-reports`; a left-out date is the service's default (the last 90 days to today). */
export interface TimeReportQuery {
  groupBy: TimeReportGroupBy;
  from?: string;
  to?: string;
  plan?: string;
  person?: string;
}

/** `GET /api/time-reports` (RM-10): time grouped, billable and not billable always apart. */
export interface TimeReport {
  group_by: string;
  from: string;
  to: string;
  groups: Array<{
    key: string;
    entries: number;
    split: { billable: number; non_billable: number };
    minutes: number;
  }>;
  split: { billable: number; non_billable: number };
  /** Null with `reason: "no_entries"` when nothing was recorded, never zero. */
  total_minutes: number | null;
  reason: string | null;
  omitted_unreadable: number;
  truncated: boolean;
}

/** The query string of `GET /api/time-reports` (and of its CSV). */
export function timeReportSearch(q: TimeReportQuery, csv = false): string {
  const s = new URLSearchParams({ group_by: q.groupBy });
  if (q.from) s.set("from", q.from);
  if (q.to) s.set("to", q.to);
  if (q.plan) s.set("plan", q.plan);
  if (q.person) s.set("person", q.person);
  if (csv) s.set("format", "csv");
  return `?${s.toString()}`;
}

// ---- scheduling, the rest (NC-1 slice 12 part i: PJ-7, PJ-13, LT-10, CC-2, CC-3, RM-5, SC-4) ----

/** A hammock's span (PJ-7), derived from the tasks it links: dated, or not yet with a machine reason. */
export type HammockSpan =
  | { state: "scheduled"; start: string; finish: string }
  | { state: "unscheduled"; reason: "no_links" | "members_unscheduled" };

/** One hammock: a summary that spans the tasks it links and is never in the dependency network. */
export interface Hammock {
  pid: string;
  title: string;
  span: HammockSpan;
  links: { pid: string; title: string | null; is_hammock: boolean }[];
}

/** `GET /api/plans/{pid}/hammocks`. The `note` is English and not shown. */
export interface HammockList {
  hammocks: Hammock[];
  note: string;
}

/** `POST /api/plans/{pid}/tasks/{t_pid}/hammock`. */
export interface HammockSet {
  pid: string;
  is_hammock: boolean;
  changed: boolean;
}

/** One row of `GET /api/dependencies` (PJ-13): the link, or an opaque one with an end the caller cannot read. */
export type DependencyRow =
  | {
      pid: string;
      predecessor_pid: string;
      successor_pid: string;
      lag_days: number;
      kind: "fs" | "ss" | "ff" | "sf";
      created_at?: string;
      restricted?: undefined;
    }
  | { pid: string; restricted: true; label: string };

/** `POST /api/dependencies`: a kind of `fs` and a lag of 0 are the service's defaults and not sent. */
export interface DependencyBody {
  predecessor_pid: string;
  successor_pid: string;
  kind?: "ss" | "ff" | "sf";
  lag_days?: number;
}

/** A figure that may be absent, with the machine reason (RM-5). */
export interface Derived<T> {
  value: T | null;
  reason: "no_children" | "no_dated_children" | "no_estimates" | null;
}

/** `GET /api/plans/{pid}/tasks/{t_pid}/rollup` (RM-5): derived on read, never stored. */
export interface TaskRollup {
  task_pid: string;
  rollup: {
    descendants: number;
    done: number;
    due: Derived<string>;
    estimate_points: Derived<number>;
    /** Basis points, 0 to 10000, weighted by the estimated descendants only. */
    progress_bp: Derived<number>;
    excluded_unestimated: string[];
    spent_minutes: number;
  };
}

/** A time distribution of the flow measures (in days, among other units not read here). */
export interface FlowTimes {
  n: number;
  p50_days: number;
  p85_days: number;
}

/** A ratio; `value` is null when it cannot be measured. */
export interface FlowRatio {
  value: number | null;
}

/** `GET /api/plans/{pid}/rollup` (TBA-9): flow across a plan and the plans it contains. Prose fields not shown. */
export interface PlanFlowRollup {
  as_of: string;
  root: { pid: string; name: string };
  tree: {
    plans: number;
    max_depth: number;
    depth_limit: number;
    truncated: boolean;
    revisits: number;
  };
  combined: {
    tasks: number;
    finished: number;
    work_in_progress: number;
    not_started: number;
    cycle_time: FlowTimes | null;
    lead_time: FlowTimes | null;
    aggregate_flow_efficiency: FlowRatio;
  };
  by_plan: {
    plan: { pid: string; name: string };
    depth: number;
    board?: BoardRead;
    tasks: number;
    finished: number;
    work_in_progress: number;
    flow_efficiency: FlowRatio;
  }[];
}

/** Recorded effort in minutes, every figure as people asserted it. */
export interface EffortTotals {
  minutes: number;
  capex_minutes: number;
  opex_minutes: number;
  unclassified_minutes: number;
  billable_minutes: number;
  asserted: boolean;
}

/** `GET /api/plans/{pid}/effort`. */
export interface PlanEffort {
  plan_pid: string;
  plan: EffortTotals;
  by_assignee: { actor_ref: string; totals: EffortTotals }[];
  by_task: { task_pid: string; totals: EffortTotals }[];
  /** True when there were more entries than the service reads. */
  truncated?: boolean;
  as_of: string;
}

/** The query of `GET /api/plans/{pid}/forecast`; a left-out value is the service's default. */
export interface DeliveryForecastQuery {
  items?: number;
  periods?: number;
  period_days?: number;
  history_periods?: number;
}

/** `GET /api/plans/{pid}/forecast` (TBA-11), from the plan's own throughput. `reason` and `note` are English. */
export interface DeliveryForecast {
  as_of: string;
  plan: { pid: string; name: string };
  board?: BoardRead;
  throughput_history: number[];
  open_items: number;
  batch: {
    items: number;
    trials: number;
    history_periods: number;
    period_days: number;
    p50_days: number | null;
    p85_days: number | null;
    p95_days: number | null;
    trials_hit_ceiling: number | boolean;
    reason: string | null;
  };
  horizon: {
    periods: number;
    days: number;
    median_items: number | null;
    at_least_items: number | null;
    at_most_items: number | null;
    reason: string | null;
  };
}

/** Why a performance figure is absent (machine values). */
export type PerformanceAbsent =
  | "no_baseline"
  | "no_weighted_tasks"
  | "not_yet_defined"
  | "several_currencies";

/** `GET /api/plans/{pid}/performance`: schedule and cost in basis points and the stakeholder score. */
export interface PlanPerformance {
  plan_pid: string;
  stakeholder: {
    nps: {
      score: number | null;
      absent: "no_responses" | null;
      responses: number;
      promoters: number;
      passives: number;
      detractors: number;
    };
  };
  schedule: { spi: number | null; absent: PerformanceAbsent | null };
  financial: { cpi: number | null; absent: PerformanceAbsent | null };
  as_of: string;
}

/** The kinds of work a flow distribution counts, in the service's order. */
export type FlowType = "feature" | "defect" | "risk" | "debt" | "unclassified";

/** The query of `GET /api/plans/{pid}/flow-distribution`; 90 days and no roll-up are the defaults, not sent. */
export interface FlowDistributionQuery {
  window_days?: number;
  rollup?: boolean;
  depth?: number;
}

/** `GET /api/plans/{pid}/flow-distribution`. The `note` is English and not shown. */
export interface FlowDistribution {
  plan_pid: string;
  window_days: number;
  rollup: boolean;
  plans_counted: number;
  truncated: boolean;
  distribution: {
    total: number;
    shares: {
      flow_type: FlowType;
      count: number;
      basis_points: number | null;
      intended_basis_points: number | null;
      gap_basis_points: number | null;
    }[];
    intent_declared: boolean;
  };
  as_of: string;
}

/** `GET /api/plans/{pid}/workflow`: the plan's task workflow. */
export interface PlanWorkflow {
  plan_pid: string;
  applies_to: "task" | "issue";
  source: "plan" | "built_in_or_default";
  constrained: boolean;
  workflow: {
    states: {
      key: string;
      label: string;
      labels?: Record<string, string>;
      category: "todo" | "active" | "waiting" | "done";
      wip_limit: number | null;
      is_initial: boolean;
      is_terminal: boolean;
    }[];
    transitions: { from: string; to: string; roles: string[] }[];
  };
}

/** Where a critical-chain figure came from (CC-2). */
export type CcpmSource = "recorded" | "risk_range" | "rule";
/** A task's standing for its two estimates. */
export type CcpmState =
  | "complete"
  | "derived"
  | "missing"
  | "inconsistent"
  | "milestone"
  | "no_duration";

/** One task's two estimates. */
export interface CcpmTask {
  pid: string;
  title: string;
  likely_days: number | null;
  aggressive: { days: number; source: CcpmSource } | null;
  safe: { days: number; source: CcpmSource } | null;
  state: CcpmState;
}

/** `GET /api/plans/{pid}/ccpm-estimates` (CC-2). The `note` is English and not shown. */
export interface CcpmEstimates {
  rule: "explicit_only" | "half_of_safe";
  rule_setting_unusable: boolean;
  total: number;
  limit: number;
  counts: Partial<Record<CcpmState, number>>;
  needing_attention: string[];
  tasks: CcpmTask[];
}

/** `PUT /api/plans/{pid}/tasks/{t_pid}/ccpm-estimate`: both null clears what is recorded. */
export interface CcpmEstimateBody {
  aggressive_days: number | null;
  safe_days: number | null;
}

/** One frozen buffer in a buffer plan (CC-3). */
export interface FrozenBuffer {
  key: string;
  days: number | null;
  tasks: { pid: string; title: string | null; days: number | null }[];
  planned_finish: string | null;
  joins?: { pid: string; title: string | null };
}

/** `GET /api/plans/{pid}/buffer-plan`: the latest frozen plan, or none (its `reason` is English and not shown). */
export type BufferPlan =
  | { state: "no_buffer_plan"; reason?: string }
  | {
      state: "buffer_plan";
      pid: string;
      taken_on: string;
      document: {
        version: number;
        calendar: "plan" | "default";
        buffer_rule: "cut_and_paste" | "root_sum_squares";
        project: FrozenBuffer;
        feeding: FrozenBuffer[];
      };
      history: { pid: string; taken_on: string }[];
    };

/** `POST /api/working-time`: a working day and week; no scope is the organization's default. */
export interface WorkingTimeBody {
  scope_ref?: string;
  minutes_per_day: number;
  working_days_per_week: number;
}

/** The kinds of time away from project work. */
export type NonWorkingKind =
  "leave" | "holiday" | "study_leave" | "non_project_duty";

/** `POST /api/non-working`: a blank note is not sent. */
export interface NonWorkingBody {
  person_ref: string;
  starts_on: string;
  ends_on: string;
  kind: NonWorkingKind;
  note?: string;
}

/** A query string from the values given; a left-out value is not sent. */
export function readingSearch(
  q: Record<string, number | boolean | undefined>,
): string {
  const s = new URLSearchParams();
  for (const [k, v] of Object.entries(q))
    if (v !== undefined) s.set(k, String(v));
  const qs = s.toString();
  return qs ? `?${qs}` : "";
}

// ---- the board, sprints, resources and the OKR and KPI reads (NC-1 slice 12 part j) ----

/** A query string from the values given, text included; a left-out or empty value is not sent. */
export function querySearch(
  q: Record<string, string | number | boolean | undefined>,
): string {
  const s = new URLSearchParams();
  for (const [k, v] of Object.entries(q))
    if (v !== undefined && v !== "") s.set(k, String(v));
  const qs = s.toString();
  return qs ? `?${qs}` : "";
}

/** `POST /api/tasks/bulk` body: the same fields set on many tasks; `null` clears one. */
export interface BulkEditBody {
  ids: string[];
  set: {
    assignee_ref?: string | null;
    due_date?: string | null;
    start_date?: string | null;
  };
}

/** `POST /api/tasks/copy` and `/move` body; `keep_assignee` is the copy's only, false when left out. */
export interface BulkTransferBody {
  ids: string[];
  to_plan_pid: string;
  keep_assignee?: boolean;
}

/** One requested task's outcome; the `note` is the service's English and is never shown. */
export interface BulkItemResult {
  pid: string;
  result: "ok" | "refused";
  note: string | null;
}

/** The answer to every bulk call: `ok + refused === requested`, after duplicates are removed. */
export interface BulkResult {
  requested: number;
  ok: number;
  refused: number;
  results: BulkItemResult[];
}

export type CeremonyKind = "planning" | "daily" | "review" | "retrospective";

/** `POST /api/sprints/{pid}/ceremonies` body. */
export interface CeremonyBody {
  kind: CeremonyKind;
  facilitator_ref?: string;
  summary?: string;
}

/** One ceremony held. */
export interface Ceremony {
  pid: string;
  sprint_pid: string;
  kind: string;
  held_at: string;
  facilitator_ref: string | null;
  summary: string | null;
}

/** `GET /api/sprints/{pid}/ceremonies`: those held, every kind counted (zero too), and the retrospective notes. */
export interface SprintCeremonies {
  ceremonies: Ceremony[];
  held: { kind: string; count: number }[];
  retrospective_notes: unknown[];
}

/** `GET /api/sprints/{pid}/commitment`: the committed set beside the current one. The `note` is English. */
export interface SprintCommitment {
  sprint_pid: string;
  committed: number;
  current: number;
  added_after_commitment: string[];
  removed_after_commitment: string[];
  was_committed: boolean;
  note: string;
}

/** `GET /api/capacity/utilization` query; left-out values are the defaults (`team`, 28 days, every plan). */
export interface UtilizationQuery {
  by?: "team" | "person";
  window_days?: number;
  plan_pid?: string;
}

export type UtilizationUnavailable =
  "no_declared_capacity" | "all_non_working" | "below_floor" | "small_group";

/** One person's (or the group's) effort against the capacity declared. */
export interface UtilizationFigure {
  actor_ref: string;
  basis_points: number | null;
  unavailable: UtilizationUnavailable | null;
  effort_minutes: number;
  available_minutes: number;
  declared_minutes: number;
  non_working_minutes: number;
  asserted: boolean;
  at_or_over_capacity: boolean;
}

/** `GET /api/capacity/utilization`: one figure for the team, a list by person. The `note` is English. */
export interface Utilization {
  by: string;
  window_days: number;
  utilization: UtilizationFigure | UtilizationFigure[];
  people_counted?: number;
  suppression: { floor_minutes: number; min_group_people: number };
  /** True when there were more entries or non-working periods than the service reads. */
  truncated?: boolean;
  note?: string;
}

/** `GET /api/resource-plan/hours`: planned against recorded hours, per plan. The `note` is English. */
export interface PlannedHours {
  from: string;
  to: string;
  plans: {
    plan_pid: string;
    planned_minutes: number;
    placeholder_planned_minutes: number;
    actual_minutes: number | null;
    actual_reason: "no_actuals" | null;
    variance_minutes: number | null;
  }[];
  unplanned_actuals: {
    plan_pid: string;
    minutes: number;
    people_count?: number;
  }[];
  total_planned_minutes: number;
  total_actual_minutes: number | null;
  total_actual_reason: "no_actuals" | null;
  truncated: boolean;
  masked: boolean;
  note: string;
}

/** `GET /api/resource-plan/hours` query; a left-out end is today, a left-out start 27 days before the end. */
export interface PlannedHoursQuery {
  from?: string;
  to?: string;
}

/** One required skill of an allocation against what its person holds; `reason` is English and never shown. */
export interface SkillGapFinding {
  allocation_pid: string;
  person_ref: string;
  tag: string;
  status: "covered" | "missing" | "unknown";
  reason?: string;
}

/** `GET /api/plans/{pid}/skill-gap`. */
export interface SkillGap {
  plan_pid: string;
  findings: SkillGapFinding[];
}

/** `GET /api/cost-rates/lookup` query; `table` left out is `standard`. */
export interface RateLookupQuery {
  person_ref: string;
  date: string;
  table?: string;
}

/** `GET /api/cost-rates/lookup`: the rate in force, from the person's own table or their role's, or none. */
export interface RateLookup {
  person_ref: string;
  date: string;
  table: string;
  rate: {
    per_hour_minor: number;
    currency: string;
    effective_from: string | null;
    table_pid: string;
    source: "person" | "role";
  } | null;
  reason: "no_rate" | null;
}

/** `POST /api/plans/{pid}/allocations/{a_pid}/resolve` body; `confirm` only to go over capacity. */
export interface ResolvePlaceholderBody {
  person_ref: string;
  confirm?: boolean;
}

/** `GET /api/plans/{pid}/okr`: the plan's alignment-weighted score and the objectives behind it. */
export interface PlanOkr {
  plan_pid: string;
  score_basis_points: number | null;
  measured: boolean;
  objectives: {
    objective_pid: string;
    weight: number;
    score_basis_points: number | null;
    measured: boolean;
    key_results: number;
    single_currency: boolean;
  }[];
  as_of: string;
}

/** One key result of `GET /api/objectives/{pid}/key-results`, its progress derived on read or why it has none. */
export interface ObjectiveKeyResult {
  key_result: KeyResult;
  progress_basis_points: number | null;
  unmeasurable: string | null;
}

/** One check-in of `GET /api/key-results/{pid}/check-ins`, newest first. */
export interface KeyResultCheckIn {
  pid: string;
  key_result_pid: string;
  observed_at: string;
  value: number;
  confidence: number | null;
  note: string | null;
  actor: string | null;
}

/** One reading of `GET /api/kpis/{pid}/readings`, newest first; `superseded` when a later one that day replaced it. */
export interface KpiReadingRow extends KpiReading {
  superseded: boolean;
}

/** `GET /api/kpis/{pid}/readings`. */
export interface KpiReadings {
  readings: KpiReadingRow[];
}

/** `POST /api/plans/{pid}/adoption` body. */
export interface AdoptionBody {
  active_users: number;
  target_users: number;
  window_days: number;
  definition: string;
}

// ---- bulk import and export jobs (T-8; NC-1 slice 12 part k) ----

/** A bulk job's kind. */
export type BulkJobKind = "import" | "export";
/** A bulk job's state, as the service stores it. */
export type BulkJobStatus =
  | "queued"
  | "running"
  | "completed"
  | "completed_with_errors"
  | "failed"
  | "cancelled";

/** One bulk job, as `GET /api/plans/bulk-jobs` and the status routes answer it. */
export interface BulkJob {
  job_id: string;
  kind: BulkJobKind;
  status: BulkJobStatus;
  format: "jsonl" | "csv";
  counts: {
    total: number;
    created: number;
    updated: number;
    unchanged: number;
    queued_for_review: number;
    failed: number;
  };
  /** Whether the counts add up to the total. */
  reconciles: boolean;
  rows_omitted: number;
  /** Set when some rows failed and their report is kept. */
  errors_url: string | null;
  /** Set when some rows are held for review. */
  review_url: string | null;
  /** Set for a finished export whose file is kept. */
  download_url: string | null;
  /** When the kept file goes; only the status routes say (the list does not). */
  expires_at: string | null;
  failure_reason: string | null;
  progress: number;
  cancel_requested: boolean;
  cancelled: boolean;
  /** English; not shown. */
  note: string | null;
  started_at: string | null;
  finished_at: string | null;
}

/** `POST /api/plans/export` body. */
export interface StartExportBody {
  format?: "jsonl" | "csv";
  masking_profile?: "masked" | "full";
  include_soft_deleted?: boolean;
  kind?: string;
  name_like?: string;
}

/** What starting a job answers (`202`, or `200` with `replayed` for an import sent again with the same key). */
export interface BulkJobStarted {
  job_id: string;
  status: BulkJobStatus;
  replayed?: boolean;
}

/** What `POST /api/plans/bulk-jobs/{id}/cancel` answers. */
export interface BulkJobCancel {
  job_id: string;
  status: BulkJobStatus;
  cancel_requested: boolean;
  /** Whether this request changed anything (false: already finished, or already asked to stop). */
  changed: boolean;
  /** English; not shown. */
  note: string;
}

/** A row an import held because it looked like a plan already here (`GET /api/plans/review-queue`). */
export interface ReviewQueueItem {
  pid: string;
  status: "pending" | "confirmed" | "rejected";
  provenance: string;
  /** The plan the row would create, as it was read. */
  candidate: { name?: string; kind?: string | null } & Record<string, unknown>;
  /** The plans it looked like, best first; plans the reader cannot see are left out. */
  matches: {
    pid: string;
    name: string;
    score: number;
    confidence: "High" | "Medium" | "Low" | string;
  }[];
  job_pid: string | null;
  source_line: number;
  resolved_by: string | null;
  resolved_at: string | null;
  /** The plan created when it was confirmed. */
  resolution_pid: string | null;
  resolution_comment: string | null;
  created_at: string;
  updated_at: string;
}

// ---- blueprint sync: a template's revisions reaching the plans made from it (NC-12; NC-1 slice 12 part k) ----

/** A plan made from a template (`GET /api/plan-templates/{pid}/plans`). */
export interface TemplatePlan {
  plan_pid: string;
  name: string | null;
  synced_version: number;
  template_version: number;
  changes_waiting: number;
}

/** What revising a template answers. */
export interface TemplateRevised {
  pid: string;
  version: number;
  /** Plans in the tree the caller cannot read, left out of the new version. */
  omitted_unreadable: number;
}

/** One change a template made since the plan was last brought up to date. */
export interface TemplateChange {
  /** `add:3`, `change:1`, `remove:2`. */
  id: string;
  kind: "add" | "change" | "remove";
  title: string;
  from: TemplateTask | null;
  to: TemplateTask | null;
  /** The plan's own people have edited or removed this task. */
  locally_edited: boolean;
}

/** `GET /api/plans/{pid}/template-diff`. */
export interface TemplateDiff {
  template_pid: string;
  template_name: string;
  synced_version: number;
  template_version: number;
  changes: TemplateChange[];
}

/** `POST /api/plans/{pid}/template-sync` body. */
export interface TemplateSyncBody {
  accept: string[];
  overwrite_local?: string[];
}

/** What applying template changes answers. */
export interface TemplateSynced {
  applied: string[];
  overwritten_local_edits: string[];
  /** English reasons; not shown. */
  refused: { id: string; reason: string }[];
  remaining: number;
}

// ---- MS Project batch import (NC-13; NC-1 slice 12 part k) ----

/** One file of a batch import: into an existing plan, or a new one (named, else the project's name in the file). */
export interface MspdiBatchProject {
  plan_pid?: string;
  name?: string;
  xml: string;
}

/** `POST /api/import/mspdi-batch` body, as far as this UI sends it. */
export interface MspdiBatchBody {
  projects: MspdiBatchProject[];
  parent_pid?: string;
}

/** One project's outcome in a batch answer. */
export interface MspdiBatchResult {
  project: string;
  outcome: "would_import" | "imported" | "failed" | "not_attempted" | string;
  plan_pid?: string | null;
  plan_created?: boolean;
  plan_would_be_created?: boolean;
  /** The single-file importer's report, read with `mspdiReport`. */
  report?: Record<string, unknown>;
  /** English; not shown. */
  error?: string;
}

/** `POST /api/import/mspdi-batch` answer, the parts this UI reads. */
export interface MspdiBatchAnswer {
  dry_run: boolean;
  projects: MspdiBatchResult[];
  failed_at: number | null;
  /** Why the job could not be finished though its projects were saved; English, not shown. */
  job_error?: string | null;
  resource_pool: { name: string; projects: string[]; assignments: number }[];
  cross_project_links: {
    would_create?: number;
    created?: number;
    already_present?: number;
    unresolved?: unknown[];
    reason?: string;
  };
}

// ---- task components (PL-11; NC-1 slice 12 part n) ----

/** One of a plan's components. */
export interface Component {
  pid: string;
  plan_pid: string;
  name: string;
  lead_ref: string | null;
  created_at: string;
  updated_at: string;
}

/** `GET /api/plans/{pid}/components/summary`: every component, empty ones at zero, then the unassigned bucket. */
export interface ComponentSummary {
  buckets: {
    component_pid: string | null;
    name: string;
    open: number;
    done: number;
    total: number;
  }[];
  total: number;
}

/** `POST` / `PUT` body. */
export interface ComponentBody {
  name: string;
  lead_ref?: string | null;
}

/** A person's primary role (`GET` / `PUT /api/resource-roles`; NC-1 slice 12 part n). */
export interface ResourceRole {
  person_ref: string;
  role: string | null;
}

/** A goal and its zero-based position, by which it is addressed (`GET /api/plans/{pid}/goals`, FR-12). */
export interface IndexedGoal extends Goal {
  index: number;
}

/** A plan's goals and the list's entity tag, sent back as `If-Match` so a write to a moved goal is refused (CF-2). */
export interface GoalList {
  goals: IndexedGoal[];
  /** `null` when the answer carried none (then a write is sent without `If-Match`). */
  etag: string | null;
}

/** A live custom field definition (`GET /api/custom-fields`, RM-1). */
export interface CustomFieldDef {
  pid: string;
  key: string;
  label: string;
  field_type: string;
  applies_to: string;
  kinds: string[];
  required: boolean;
  options: string[];
  created_at: string;
}

/** `GET /api/custom-fields/search`: the subjects whose value matches, those the caller can read. */
export interface CustomFieldSearch {
  count: number;
  pids: string[];
  /** More than 5,000 stored values: only the first were looked at. */
  truncated: boolean;
}

/** `GET` / `PUT /api/custom-fields/values`: one plan's or task's values, withdrawn definitions included and marked. */
export interface CustomFieldValues {
  subject_pid: string;
  values: Record<
    string,
    { value: unknown; label: string | null; definition: "live" | "withdrawn" }
  >;
  /** Required fields that apply and have no value yet. */
  missing_required: string[];
}

/** `PUT /api/custom-fields/values` body: a `null` clears that key. */
export interface CustomFieldValuesBody {
  applies_to: "plan" | "task";
  subject_pid: string;
  values: Record<string, unknown>;
}

/** One checklist template (`GET /api/onboarding/templates`): a kind's custom checklist, or the built-in one. */
export interface OnboardingTemplate {
  kind: OnboardingKind;
  /** `false` for the built-in checklist, whose titles the service writes in English. */
  custom: boolean;
  items: { title: string; offset_days: number }[];
}

/** `PUT /api/onboarding/templates/{kind}` body. */
export interface OnboardingTemplateBody {
  items: { title: string; offset_days: number }[];
}

/** `GET /api/processes/{pid}`: a definition with its current steps and every version (PL-2). */
export interface ProcessDetail {
  pid: string;
  name: string;
  current_version: number;
  created_by: string | null;
  steps:
    | {
        kind: "approve" | "todo" | "notify";
        person_ref: string;
        title: string;
      }[]
    | null;
  versions: {
    version: number;
    steps: {
      kind: "approve" | "todo" | "notify";
      person_ref: string;
      title: string;
    }[];
    created_by: string | null;
    created_at: string;
  }[];
}

/** One approval request (`/api/approvals`, PL-1). One a process raised carries its run and step. */
export interface ApprovalRequest {
  pid: string;
  subject_kind: string;
  subject_pid: string;
  requested_by: string;
  approver_ref: string;
  message: string | null;
  status: "pending" | "approved" | "rejected" | "withdrawn";
  decision_comment: string | null;
  decided_by: string | null;
  decided_at: string | null;
  created_at: string;
  process_execution_pid?: string | null;
  process_step?: number | null;
}

/** A product plan's public roadmap (`GET /api/plans/{pid}/roadmap`, RE-1), its items in page order. */
export interface ProductRoadmap {
  pid: string;
  plan_pid: string;
  slug: string;
  title: string;
  vision: string | null;
  service_description: string | null;
  category_pid: string | null;
  published: boolean;
  reviewed_on: string | null;
  /** RE-3: `unknown` when never reviewed, `stale` past the deployment's days, else `fresh`. */
  freshness: {
    state: "fresh" | "stale" | "unknown";
    stale_after_days: number;
    stale_from: string | null;
    today: string;
  };
  /** RE-6: by language, each translated field's value and whether its source changed since. */
  translations?: ShownTranslations;
  items: RoadmapItem[];
}

/** One roadmap in `GET /api/public-roadmaps` (RE-5): every roadmap of a live plan the caller may read. */
export interface ListedRoadmap {
  pid: string;
  plan_pid: string;
  slug: string;
  title: string;
  category_pid: string | null;
  published: boolean;
  reviewed_on: string | null;
  freshness: "fresh" | "stale" | "unknown" | null;
  items: { placed: number; unplaced: number };
  family: {
    plan_pid: string;
    name: string | null;
    colour: string | null;
  } | null;
}

/** `GET /api/public-roadmaps/stale` (RE-3): the roadmaps due a review, never reviewed first. */
export interface StaleRoadmaps {
  stale_after_days: number;
  today: string;
  count: number;
  roadmaps: {
    plan_pid: string;
    title: string;
    slug: string;
    published: boolean;
    reviewed_on: string | null;
    state: "stale" | "unknown";
  }[];
}

/** One product family in `GET /api/roadmap-families`. */
export interface RoadmapFamily {
  plan_pid: string;
  name: string;
  colour: string | null;
  products: number;
}
