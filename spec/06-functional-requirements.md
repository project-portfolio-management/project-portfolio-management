## 6. Functional Requirements

Each requirement names its owning subproject. The trio is implemented
(§14); §6.1–§6.8 describe what is built unless a requirement says
**not built**, and delivery state per task is in the repo-root
[`tasks.md`](../tasks.md) (authoritative).

There is one plans collection — `/api/plans` — where `{pid}` is a plan
record. All matching, dedup, and merge endpoints are **kind-agnostic**:
any two plans may be compared (§5.5); the optional `kind` label neither
gates nor scores.

### 6.1 Registry CRUD — service (thin record)

- **FR-1** Create a plan: `POST /api/plans` with a `Plan` body (optional
  `kind` label); reject a blank `name` with `422`; return `{pid, name}`.
- **FR-1a** Validate the body (service): reject with `422` a blank
  `name`, a `lead_ref` that is not `person:<uuid>` or `worker:<uuid>`, a
  malformed `parent_ref` (must be a
  valid plan `pid`) or a `parent_ref` that would form a **containment
  cycle** (points a plan at itself or at one of its descendants), a
  malformed deterministic `identifiers` entry (UUID / URI / external-PM-id
  shape — rejecting a malformed *deterministic* identifier matters
  because a shared value short-circuits the match to 1.0, R-0), a
  relationship that self-references or names an unknown plan, or a
  malformed `in_language` (BCP-47). All problems are reported in one
  response. A `start_date` or `target_date` is a year, a month or a day
  that exists (`YYYY`, `YYYY-MM`, `YYYY-MM-DD`) or blank; any other text,
  like another form of lead, is `422` on create, on a full edit that
  changes it and as an import row's error, after the checks above. One stored before this rule stays
  until someone changes it, so an edit of something else, a goal, a merge
  or the confirmation of a held import row is not refused for it (AU-29, AU-123).
  `owner_org_id` is only limited in length.
- **FR-2** List active plans: `GET /api/plans` returns
  `{pid, name}` refs, most-recent first, capped at 100. A
  `?parent=<pid>` filter rolls up one plan's children.
- **FR-3** Read: `GET /api/plans/{pid}` returns the stored thin
  `Plan`; `404` for unknown or soft-deleted `pid`. The bare plan (no
  `include`) carries a weak `ETag` of what the caller is shown.
- **FR-4** Update: `PUT /api/plans/{pid}` replaces the whole
  thin payload (and the denormalized `name` / `parent_pid`); same
  validation as FR-1a. With `If-Match` naming an older tag it is `412`
  (`precondition_failed`) and writes nothing, whether the plan was edited
  or moved since (RE-43); without it the write goes ahead.
- **FR-5** Soft delete: `DELETE /api/plans/{pid}` sets
  `deleted_at`; the record and its sub-resources disappear from list /
  read / match.

### 6.2 Name search — service

- **FR-5a** `GET /api/plans/search?q=` — case-insensitive name
  search (Postgres `ILIKE` on the denormalized `name`, cap 50,
  wildcards escaped); blank `q` → `400`. Tantivy full-text over the
  payload is roadmap (§15).

### 6.3 Matching — matcher (algorithm) + service (endpoints)

Algorithm reference: [`agents/matching.md`](../agents/matching.md) and
the matcher [spec §5–§18](../project-portfolio-management-matcher-with-rust/spec/index.md).

- **FR-6 (kind-agnostic matching)** The matcher compares any two plans
  regardless of their optional `kind` label; there is **no kind gate**.
  Service endpoints feed candidate plans without kind filtering.
- **FR-7** Deterministic short-circuits (matcher): score pins to 1.0
  on —
  - **R-0**: any shared value on a **deterministic identifier scheme**
    (`Uri`, `Uuid`, `JiraProjectKey`, `AsanaGid`, `TrelloBoardId`,
    `MsProjectId`, `GitHubProjectId`, `LinearId`); the owner-scoped
    `Code` / `LocalId` and `Custom` are **excluded**;
  - **R-1**: same `owner_org_id`, one that names something, + equal normalized `code`, not empty;
  - **R-2**: any `same_as` URL overlap, the scheme and host compared without case and the rest exactly
    (AU-97). The service has this from the matcher release after 0.2.2; with 0.2.2 the whole URL is lowercased.
- **FR-8** Probabilistic components (matcher), renormalized weighted
  average over the components both records carry:

  | Component | Weight | Algorithm |
  |---|---:|---|
  | Name | 0.30 | Best Jaro-Winkler over `name` + `alternate_names` (alternate against alternate too, first 16 non-blank of each); Soundex +0.05 bonus capped at 0.95 |
  | Goals | 0.15 | Jaccard over folded goal *titles* |
  | Code | 0.15 | Same `owner_org_id`: 1.0/0.0; differing or missing owner: skipped |
  | Owner org | 0.10 | `owner_org_id` exact `EntityRef`; skipped when either is unset or names nothing |
  | Parent | 0.08 | `parent_ref` exact parent-plan match; skipped when either unset |
  | Timeframe | 0.07 | Date proximity over `start_date` / `target_date`; skipped when no dates |
  | Keywords | 0.05 | Jaccard over folded sets |
  | Relationships | 0.05 | Typed-set Jaccard over `(relation, plan_id)`; skipped when either empty |
  | Tags | 0.05 | Set Jaccard over case-folded sets; skipped when either empty |

  Weights sum to 1.00. (`status` and the optional `kind` label are
  informational-only and carry no weight; the parent component replaces
  the plan-family `plan_type` weight.)
- **FR-9** Explainability (matcher): every result carries `score`,
  `Confidence` (`High` ≥ 0.95, `Medium` ≥ 0.70, else `Low`),
  `is_match` (threshold 0.85 default; `strict` 0.95 / `lenient`
  0.70), and a per-component `MatchBreakdown`.
- **FR-10** Ad-hoc ranking (service): `POST /api/plans/match`
  scores a `{query, candidates}` set without persistence, returning
  ranked `(index, MatchResult)` pairs.
- **FR-11** Duplicate check (service):
  `POST /api/plans/check-duplicates` matches a query against
  stored plans and returns hits above threshold as
  `{pid, name, score, confidence, is_match}`, sorted by score
  descending.
- **FR-11a** Real-time duplicate detection on create (service):
  `POST /api/plans` returns `409 Conflict` with candidate
  matches when a likely duplicate is detected (family baseline,
  `agents/share/match-search-merge.md` (shared family guidance, not in this repository));
  a `force` flag bypasses for deliberate near-duplicates.
- **FR-11b** Record merge (service): `POST /api/plans/merge`
  folds a confirmed-duplicate plan into a surviving one (any two plans;
  no kind restriction) — union the list fields, keep the duplicate's
  name as the first `alternate_names` entry (so the matcher's capped pairing
  reaches it, AU-46), **re-home the duplicate's
  sub-resources** (tasks / issues re-keyed to the survivor's `pid`; **not built**, AU-64:
  they stay with the soft-deleted duplicate and are listed on neither plan),
  soft-delete the duplicate, write a `merge_records` history row
  (snapshot of the transferred payload), and publish a `Merged` event.
  Equal `main_pid`/`duplicate_pid` → `422`; unknown pid → `404`. A duplicate that holds the work of another live plan, the
  survivor's included, is refused `409` as its delete is (FR-44): its links are not moved, so they would point into a deleted plan (AU-113).
  A `relationships` entry of either plan that names either of the two is left out of the survivor: it would link to
  itself or to the deleted plan (AU-178).
  `GET /api/plans/merges/recent` lists the history.

### 6.4 Operational sub-resources — service (project-management tool)

Each is a child resource of a plan, keyed by `parent_pid`, in its own
Postgres table (§10.1). None enters the matcher payload (§5.6). All
sub-resource writes emit events and audit rows (§6.6). The sub-resources
hang off **any** plan.

- **FR-12 Goals.** CRUD goals under a plan
  (`/api/plans/{pid}/goals`); goal writes mutate `data.goals[]` on
  the parent so the matchable payload and the sub-resource stay
  consistent (§5.3, §10.2). `Goal { title, description?, target_date?,
  status }`. A goal has no identifier, so it is addressed by its
  zero-based position: `GET` and `POST /api/plans/{pid}/goals`,
  `PUT` and `DELETE /api/plans/{pid}/goals/{index}`, and the POST twin
  `…/{index}/delete`. Each answer is the whole list, every goal with its
  `index`; a delete moves the later goals down one, and an index past the
  end is `404`. Writes rewrite the plan like `PUT /api/plans/{pid}` (same
  validation, so a blank title is `422`, same audit row and event).
  Because a position moves, every answer carries a weak `ETag` of the goal
  list; a `PUT` or delete that sends `If-Match` with an older tag is `412`
  (`precondition_failed`) and changes nothing, so the caller re-reads instead
  of editing whatever goal now sits at that position (CF-2). Without
  `If-Match` the write goes ahead, as before. A list page that is the whole
  list keeps its `ETag`; a page that leaves rows out drops it.
- **FR-13 Tasks.** CRUD tasks under a plan
  (`/api/plans/{pid}/tasks`). `Task { pid, parent_pid, title,
  description?, assignee_ref? (EntityRef), status:
  Todo|InProgress|InReview|Done|Blocked, goal_id?, parent_task_id?,
  estimate?, remaining?, due_date? }`. A task may attach to a goal and
  nest under a parent task. Siblings (tasks with one parent, or the top
  level) have an order: `PUT /api/plans/{pid}/task-order` takes
  `{parent_task_pid?, order: [pid, ...]}`, which must name exactly the
  parent's live children once each (`409` otherwise, `422` for an unknown
  parent or a repeat), and task lists return positioned siblings first
  (`sibling_position`), the rest by age. Subtasks nest at most ten deep, counted with what is already
  under the task that moves (`422`, AU-178); a task of a tree that is deeper already can still be edited where it is.
- **FR-14 Issues register.** An issue is something that has **already
  happened** and needs managing (a risk is something that might). CRUD issues
  under a plan (`/api/plans/{pid}/issues`) and a portfolio-wide register
  (`GET /api/issues`, filterable by plan, severity, status, owner and age).
  `Issue { pid, parent_pid, title, description?, kind:
  Bug|Risk|Blocker|Question|Improvement|Concern, severity:
  Low|Med|High|Critical, priority?, status:
  Open|InProgress|Resolved|Closed, owner_ref? (EntityRef), raised_by,
  raised_on, due_date?, resolution?, resolved_on?, reported_at?,
  acknowledged_at?, resolved_at?, closed_at?, occurred_at?, detected_at?,
  source_risk_pid?, source_task_pid?, change_request_pid? }`. Rules: a `Closed` issue records a
  resolution; ageing is counted in **calendar days** since `raised_on`; an
  issue raised from a risk (escalation) or from a blocked task keeps a link
  back and the source is never altered by closing the issue; every change is
  audited (FR-19). Reads obey the same attribute-based policy as tasks. The
  times are specified in [service-management.md](service-management.md) (SM-2).
  An issue's type, its statuses and who may move it are the organization's to define, by issue type; see
  [issue configuration](issue-configuration.md) (OC-1). **Built (IR-1):** the plan-scoped CRUD at `/api/plans/{pid}/issues`
  (migration 50, entity, rules in `domain/src/issues.rs`, controller, OpenAPI,
  audited, soft delete, in the `risks` module). Also built (IR-2): the
  portfolio-wide `GET /api/issues` (readable plans only; filters by plan,
  status, severity, owner, open and `min_age_days`; summary by severity and
  status, overdue count and the oldest open issue, within the plan and owner
  filters only) and the UI page `/issues`.
  Also built (IR-3): `POST …/issues/from-risk/{risk_pid}` (severity from
  exposure; the risk is untouched) and `POST …/issues/from-task/{task_pid}`
  (a blocked task only; the task is untouched), one open issue per source
  (`409` otherwise). **Not built:** a button for either on the pages, and
  `priority` as anything but free text.
- **FR-14a Change requests.** A change request is a controlled proposal to
  change an approved baseline: scope, schedule, budget or a deliverable.
  `ChangeRequest { pid, plan_pid, title, description, reason, kind:
  Scope|Schedule|Cost|Quality|Other, impact_schedule_days? (**business
  days**), impact_cost_minor? + currency, impact_summary?, status:
  Draft|Submitted|UnderReview|Approved|Rejected|Implemented|Withdrawn,
  requested_by, requested_on, decided_by?, decided_on?, decision_reason?,
  issue_pids[], risk_pids[] }`. Rules: decision is by a person with the
  approval permission, never the requester (the same separation as controlled
  documents); an approved request that moves the finish or the budget can
  take a new **baseline** (never replacing one) only when a person chooses to;
  the decision log keeps who decided, when and why; impacts are stated, not
  guessed (the schedule impact may be shown as a *what-if* preview from the
  existing scheduler and is labelled a forecast). **Built (IR-4, IR-5):** `/api/plans/{pid}/change-requests` with the actions `submit`, `review`, `decision`, `implement`, `withdraw`, `links`, `preview` and `baseline` (one per request: the baseline, its link and the audit rows commit together under the request's lock, AU-23, 2026-12-05), and `GET /api/change-requests` across plans; the named approver is the only person who reviews or decides, and not even an administrator decides for them. A rejected or withdrawn request holds the issues linked to it no longer; another that takes one up records whom it was taken from (AU-175). **Screen (NC-1 slice 2):** `/plans/{pid}/change-requests` drafts, edits a draft, submits, reviews, decides and withdraws (UI spec); implement, links, preview and baseline have no screen yet. **Not built:** an approval chain of more than one approver; a notification to the approver.
- **FR-15 Timeline (derived).** `GET /api/plans/{pid}/timeline`
  returns a Gantt-style projection: goals with a `target_date` as
  milestones + tasks with `due_date` / date ranges as bars. Read-only;
  computed, not stored.
- **FR-16 Burndown (derived).** `GET /api/plans/{pid}/burndown`
  returns remaining-vs-estimate over time, from periodic snapshots of
  task `estimate` / `remaining`. Read-only; computed from snapshots.

### 6.4a Collaboration, automation, and prioritization — service

Delivered 2026-07-22 (service spec §9.4a). None of this enters the
matcher payload (§5.6); every mutation audits (§6.6).

- **FR-16a Collaborative review.** Delegate an idea / proposal / plan
  to one internal or external expert (`/api/reviews`), track
  accept / decline, collect a verdict (`score` 0–100 optional,
  `recommendation` advance|hold|reject), and read the consensus.
  Reviewers are `EntityRef` URNs, **never raw email** — an external
  expert is a record in the person registry — and `reviewer_scope`
  (internal / external) is recorded explicitly, because disclosure to an
  outsider is a decision, not an inference. Only a reviewer who
  **accepted** may submit, so an unanswered invitation never becomes
  evidence; consensus reports a **strict** majority only (a tie or a
  plurality reports none), a `null` mean until somebody scores, and the
  count still outstanding. A review of a plan, or of a proposal that became
  one, is hidden with that plan from everyone but the invited reviewer:
  the invitation is the disclosure decision. Of two steps made on one
  review at the same time, the later is refused (`409`), so a verdict is
  not replaced (AU-257).
- **FR-16b Assignee management.** Assign / unassign a task
  (`…/tasks/{t_pid}/assign`; `null` unassigns) and read the open
  workload per assignee, which surfaces the **unassigned** pile rather
  than dropping it.
- **FR-16c Workflow automation.** Rules configured once
  (`/api/automations`) fire as work crosses the Kanban board (or when a
  plan review is submitted) and apply one action: assign, add label,
  notify, schedule an action, or set a task status. Action shapes are
  validated at **write** time; a failing rule is recorded as a `failed`
  run and **never** undoes the operator's move; actions are applied
  without re-entering the engine, so automations cannot cascade. Every
  firing — applied, skipped, or failed — is logged.
- **FR-16d Set and forget.** A deadline configured once
  (`/api/scheduled-actions`) is held until due and fired **exactly
  once**: the sweep claims each row and acts in the transaction that marks
  it fired, so the optional in-process ticker and a manual sweep cannot
  double-fire, and one that fails is tried again (five attempts; FR-16e8).
  Its notification goes to the in-app inbox and, by each person's own
  choices, to their webhook, chat or email destinations (LT-6, RM-11), at most
  ten for a person; there is no push. Each such delivery is claimed just before
  it is sent, for longer than a send may take, so two senders do not send it twice. A person has at most twenty report
  schedules. One more of either is a `422`, and creates for a person take
  turns, so two at once cannot both find the last place (AG-5).
- **FR-16e Smart Score (data-driven prioritization).** A derived,
  renormalized weighted average over ROI, strategic alignment, expert
  review, risk (inverted), demand, MoSCoW priority, and momentum, with a
  full per-component breakdown. **Strategic alignment** is the weight of
  the plan's heaviest objective link over the greatest weight a link takes
  (5), so weight 1 is a fifth and weight 5 is full marks (AU-254). **Absent evidence is dropped and
  disclosed** (`missing` + `coverage`), never scored zero; no evidence at
  all ⇒ `null` / `unscored`, sorted last rather than as a zero. ROI is
  computed only within a single currency (no FX conversion), and only once a
  benefit in money has an amount recorded or is marked realized or missed. Weights are
  deployment-tunable as a complete basis-point map; anything else falls
  back to the documented defaults with a warning. Nothing is stored, so
  the score cannot drift from its inputs.
- **FR-16e2 WSJF and RICE (NC-6).** Two more ways to rank, beside the Smart Score, from numbers a person
  estimates and the service stores per plan (`PUT /api/plans/{pid}/scoring-inputs`, all optional, audited with
  the before and after; `GET` reads them). **WSJF** is `(business value + time criticality + risk reduction or
  opportunity enablement) / job size`, each on a relative 1 to 20 scale. **RICE** is `reach × impact ×
  confidence / effort`: reach is a count per period, impact one of 0.25, 0.5, 1, 2 or 3, confidence 0 to 100
  percent, effort person-months above 0. `GET /api/plans/{pid}/score?model=wsjf|rice` returns the score, the
  formula in words, every component with what it means, and the inputs still missing, each with the reason it is
  needed. **Absent input is absent, not zero:** with any input missing the score is `null`; a stated zero (zero
  confidence) is a stated answer and scores 0. `GET /api/prioritization?model=smart|wsjf|rice` ranks by the chosen
  model (the Smart Score by default), highest first, the unscored last with their missing inputs; `band` applies
  to the Smart Score only (`422` otherwise). The ranking reads the plans the caller may read, as the Smart Score
  ranking does. Nothing but the inputs is stored. Not built: a screen for the inputs and the choice of model; weights.
- **FR-16e3 Efficient frontier (NC-7).** `GET /api/scenarios/frontier?currency=` re-runs the scenario generator
  (FR-16d) over a sweep of budget caps (`caps=` up to 50 minor-unit amounts, or `steps=` 2 to 50 caps spread evenly from
  0 to the cost of every scored, priceable plan, both ends exact, and a `500` when that total does not fit 64 bits (AU-205); `must_include=` as in generate) and returns, per cap, the value
  (the sum of the Smart Scores of the included plans), the cost, the number included, and the same per-plan rationale
  rows a single `POST /api/scenarios/generate` at that cap returns. Nothing is saved. The selection is greedy, so it
  is not guaranteed optimal and the value need not rise with every cap: a point whose value is no more than that of a
  cheaper cap is marked `dominated`. Plans the caller may not read are not candidates. **No unknown cost is shown as zero
  (AU-203):** an included plan with budget lines in another currency (one that must be included and has no line in this
  one, or one with lines in both) is named in the point's `cost_incomplete`, as `cost_minor` is then the least that the
  choice costs; each rationale row says the same of its plan. The page writes "at least" before such a cost and names
  the plans under the chart and the choice. Nothing is converted. A plan with no budget line costs nothing.
- **FR-16e4 Lessons-learned register (NC-8).** A plan records a lesson at a phase gate or at closure
  (`POST /api/plans/{pid}/lessons`: `occasion` is a gate or `closure`; `category` is `went_well`, `went_badly` or
  `recommendation`; a one-sentence `summary`, optional `detail`). Lessons are append-only: one can be withdrawn
  (`POST …/{lpid}/withdraw`), after which it is no longer shown; both are audited. `GET /api/proposals/{pid}/lessons`
  matches the proposal's title with the engine the duplicate check uses against the plans that have lessons and returns
  each probable match with its score, confidence and per-component breakdown and that plan's lessons, best match first.
  Plans the caller may not read are not compared. Not built: matching on more than the title; limiting the comparison
  to closed plans; a screen; showing the lessons in the intake form.
- **FR-16e5 CloudEvents webhooks and an AsyncAPI document (NC-11).** A webhook target may set
  `"format": "cloudevents_structured"` (`application/cloudevents+json`, the envelope as `data`) or
  `"cloudevents_binary"` (`ce-specversion`, `ce-id`, `ce-source`, `ce-type`, `ce-subject` headers, the envelope as
  the body); the default `native` is unchanged. The CloudEvents `id` is the envelope's `event_id`, `source` is
  `urn:project-portfolio-management:<entity>`, `type` is `org.project-portfolio-management.<entity>.<kind>`, `subject`
  the record's pid; `time` is sent only when the envelope carries `occurred_at` (it does not today). The signature is
  unchanged: HMAC-SHA256 over the exact request body bytes, `X-Mxi-Signature`. `asyncapi.json` (AsyncAPI 3.0) describes
  the per-plan live stream (`task_created`, `task_updated`, `task_moved`, `raci_updated`, `comment_added`, `resync`)
  and the three webhook shapes. Not built: serving the document over HTTP; CloudEvents on the live stream.
- **FR-16e6 Weekly portfolio-exceptions digest (NC-17).** One short message of what is wrong across the portfolio:
  every red or amber tolerance, every open exception opened by a threshold and every live escalation (overdue ones
  first), worst first, with counts over all of them and at most 20 listed. `GET /api/exceptions/digest` shows it for
  the caller (only plans they can read). The `exceptions_digest` task, run weekly, builds it as the system identity
  (so a private plan or a plan under a handling mark is never in it) and sends it as an `exceptions_digest`
  notification, through each recipient's own sinks and preferences, to the `person:` references in
  `PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS`; a recipient who already has this week's (Monday to Sunday of the
  deployment's "today") is skipped. A recipient whose notification fails does not keep the others from theirs, and
  has it from the next run; a run that is tried again keeps the week of its first run, so one that failed on a Sunday does
  not send a second one on Monday, and two senders at one moment send one. A run, scheduled or by the task, **fails**
  when an entry is not a `person:` or `worker:` reference with a user id, or when a notification could not be written
  (AU-267); a scheduled run's record gives counts only, and the others still have theirs. A recipient who has turned the digest off
  is not a failure, and neither is a run with no recipient configured: nobody was to be told. Such a scheduled run is
  `ok`, its record and a warning in the log say that the setting names nobody, and it is the week's run for the
  scheduler; the task only prints that and succeeds. Not built: recipients as an administrator setting or a per-person subscription;
  per-recipient content (every recipient gets the same digest); a screen.
- **FR-16e7 Status updates on a cadence (NC-4).** A plan sets how often it expects a status update
  (`PUT /api/plans/{pid}/status-cadence`, 1 to 92 days; setting it restarts the clock). A person posts an
  `on_track`, `at_risk` or `off_track` call with a narrative (`POST /api/plans/{pid}/status-updates`); updates are
  append-only and audited, newest first in the history. `GET /api/plans/{pid}/status` gives the latest update and where
  the plan stands: the date the next is due (a cadence after the last update, or after the cadence was set when there
  has been none), whether it is due or overdue and by how many days, in the deployment's time zone.
  `GET /api/status-updates/due` lists the plans the caller can read whose update is due, most overdue first.
  `POST /api/status-updates/remind`, and the scheduler ticker when it is on, tell the person who last posted (else who
  set the cadence) once per due date, as a `status_update_due` notification; one that fails is tried again (FR-16e8). The director pack carries a
  `status_updates` section: per included plan with a cadence, the latest update posted on or before the cut-off and
  where it stood on the cut-off's date. Not built: removing a cadence; a screen; the pack screen showing the section;
  a reminder to anyone but that one person.
- **FR-16e8 The service runs its own scheduled jobs (NC-5).** Opt in with `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_JOBS`
  (comma-separated: `tolerance_escalations`, `exception_breaches`, `retention_purge`, `threshold_sweep`,
  `exceptions_digest`; unset runs none) and the scheduler ticker (`PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES`).
  Each job has its own minimum interval (5 minutes for breaches, an hour for the threshold sweep, a day for escalations
  and retention, a week for the digest). A replica claims a job in a short transaction that takes a PostgreSQL advisory
  lock and writes a `scheduled_job_runs` row; one that finds a run started within the interval skips, so several
  replicas run a job once. Each run is audited at its start and its end as `system:scheduler` and counted in
  `scheduled_job_runs_total{job,outcome}`, where every job and outcome is there at `0` from start-up, so that
  `increase()` sees the first failure after a restart (AU-280). Retention is a dry run unless
  `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_RETENTION_APPLY` is on. Not built: a notice to the plan lead on an automatic
  escalation (who the plan lead is is owner question §70.6); an endpoint to read the runs.
  **Trying again (AU-138).** A job that failed runs again within its interval after 1, 5, 25 and 125 minutes, five runs
  in all; a run that never ended counts as failed after 6 hours, and the interval counts from the first of them. A status reminder, a scheduled director pack and a
  scheduled action follow the same waits and the same limit, one by one, and are marked done in the transaction that
  does them; the last failure closes them and is recorded.
- **FR-16e9 Blueprint sync (NC-12).** A plan made from a template remembers it: the template, its place in the
  template's tree, the version it was last brought up to, a baseline of the template's tasks for that plan, and which
  of its tasks came from which template task. A template is revised from a plan tree
  (`POST /api/plan-templates/{pid}/revise`, a new version); the revision may change tasks and add plans at the end of
  the tree but not move, rename or drop one. Tasks keep their template keys by title, so a task renamed in a revision
  reads as a removal and an addition. `GET /api/plan-templates/{pid}/plans` lists the plans made from a template that the
  caller can read, with the number of changes waiting. `GET /api/plans/{pid}/template-diff` lists them as
  `add:`, `change:` or `remove:` plus the template task's key, each marked `locally_edited` when the plan's people have
  since changed or removed that task. `POST /api/plans/{pid}/template-sync` applies the changes named in `accept` in
  one transaction and audits it; a change marked `locally_edited` is refused (listed, not an error) unless it is also
  named in `overwrite_local`; a change not named stays waiting. Scope: the tasks' title, description and points. Not
  built: milestones, components, plan fields, workflows and task dates or hierarchy; plans made before this existed
  (no link, so no diff); events for the tasks a sync creates; a screen.
- **FR-16e10 Meetings (NC-14).** A plan holds meetings. `POST /api/plans/{pid}/meetings` plans one with a title, a
  date and an agenda; each agenda item, and later each outcome, may point at a task, risk, issue, milestone, change
  request or cutover decision **of the same plan** (a record of another plan, or of a kind not listed, is `422`).
  `POST …/{mid}/held` records the minutes (required, up to 20,000 characters) and the outcomes (`decision`, `action` or
  `note`), once; a held or cancelled meeting answers `409` to being held or cancelled again and is not edited.
  `GET …/{mid}` shows it with each linked record named as it is now, or marked as no longer there;
  `GET …/{mid}/pdf` prints the same, stating the meeting's own dates and not the moment of rendering, so two renders
  are byte-identical. Planning, holding and cancelling are audited in the write's own transaction. Meetings are
  retention class `COM`, kept with the plan and not purged by the service. Not built: attendees and apologies
  (people are not recorded, to keep the personal-data inventory small); a single decision log across kinds (outcomes
  of kind `decision` are listed per meeting and link to the change-request or cutover decision that records the
  formal decision); editing or correcting held minutes; a screen.
- **FR-16e11 Many MSPDI files in one job (NC-13).** `POST /api/import/mspdi-batch` (dry run by default; `dry_run=false`
  applies) takes up to ten MSPDI files. Each goes into an existing plan (`plan_pid`) or a new plan (`name`, else the
  file's project name, under `parent_pid`); every file is read and checked before anything is written, and a bad one is
  `422` naming its position. The resources of all the files are listed once (names equal after trimming, collapsing
  spaces and ignoring case), with the projects that use each and its assignments; they are still not matched to people.
  Each file is imported by the single-file importer (FR-PJ-10), so what that leaves out is still reported. A project's
  declared custom fields, enterprise ones included, are stored on the matching tasks according to the caller's
  `field_map` (the field's alias, name or id to the key of an existing task custom field, validated by that field's type);
  a field with no mapping, and a value the type refuses, are listed with the reason. Not one transaction: the job stops
  at the first project that fails and lists the rest as not attempted; a plan created by a failed run is kept, and the failed project's entry names it (`plan_pid`,
  `plan_created`), so that the next try can go into it. When the projects are saved but the job cannot be finished (the links between the
  files, with the job's audit row), the answer is still `200` with the projects, and `job_error` says why (AU-112). Pay that cannot be
  stored is listed as failed in `resource_terms`.
  **Links between files:** a predecessor link written with `CrossProject` and `CrossProjectName` is placed when that
  name (last path segment, extension ignored) is another file of the job, matched to its label or project name, and the
  predecessor's `UID` is a task of that file; it becomes a dependency between the two plans' tasks (already-linked pairs
  skipped, a cycle refused). A link to a file not in the job, or to a task it lacks, is listed with the reason.
  **Pay:** each resource's standard and overtime rates (per hour, or per minute or day converted; week, month and year
  are not), calendar and per-use cost are merged across the files; a value the files give differently is a conflict and
  is not taken. `resource_map` says who a resource is (`person_ref` or `role`); only then, with finance access and a
  currency in the files, are rates written to that person's or role's `standard` / `overtime` rate table from
  `rates_effective_from` (append-only; the same rate again is "already there"). A calendar is written only for the
  caller's own `person_ref`, since a person's calendar is theirs to set; otherwise it is shown. A task's `FixedCost`
  becomes a fixed task cost once (with finance access and a currency). Costs that follow from rates and work are not
  carried; the service computes its own. **Custom fields:** with `create_fields`, a mapped field that has no task custom
  field is declared with the type that fits all its values (integer, date, yes/no, else text) and labelled by its alias.
  Not built: week, month and year rates, per-use costs, resource skills; writing another person's calendar; links the
  other direction (a successor in another file); a screen.
- **FR-16e12 Webhook replay protection and redelivery (BR-5).** Every webhook attempt carries `X-Mxi-Timestamp` (Unix
  seconds, taken afresh on each attempt), `X-Mxi-Signature-V2` (the integrity MAC over `"<timestamp>."` and the exact
  body bytes), `X-Mxi-Delivery-Id` (one delivery, all its attempts) and, unchanged for one more release,
  `X-Mxi-Signature` over the body alone. A receiver should refuse a timestamp more than 300 seconds from its clock.
  `GET /api/webhook-deliveries[?event_id=][&status=][&limit=]` lists the delivery log and
  `POST /api/webhook-deliveries/{id}/redeliver` sends a logged delivery again: one attempt, to the same target if it
  is still configured, from the event the outbox still holds (about a week); the event id is the same, the delivery id
  is new, a new log row records the outcome, and the audit row is written first. Both are administrators only (`404`
  for anyone else). **The backlog is bounded (AG-6):** at most 1,024 deliveries wait or are sent at once, 64 of them sending. One
  more is not sent: `webhook_deliveries_refused_total` counts it and the log keeps it as `failed` with `0` attempts, to redeliver.
  Shutdown waits up to 10 seconds for those in hand, then gives the rest up, logs how many, and tries for 2 seconds to record each as `failed`;
  one given up during an attempt may have arrived. A process that is killed, or whose database does not answer, records nothing.
  Not built: redelivery of a notification-sink delivery (those have their own retry); redelivery
  after the outbox has dropped the event; an automatic replay-window check on our side (it is the receiver's rule).
- **FR-16e13 Action items from minutes to tasks (BR-3).** The service runs no model. For a **held** meeting (any other
  is `409`), `POST /api/plans/{pid}/meetings/{mid}/task-proposals/preview` judges up to 20 proposed tasks and writes
  nothing; `…/commit` creates them in one transaction, all or none, audited (`meeting_tasks_created`). A proposal gives
  a `title`, an `excerpt`, the `outcome` (0-based position among the meeting's outcomes, which must be an `action`)
  and optionally `assignee_ref`, `due_on` and `points`. It is **dropped** with a named reason when the excerpt (at least
  8 characters, case and spacing ignored) is not in the minutes (`excerpt_not_in_minutes`), the outcome is missing or
  not an action or already has a task, the due date is more than 7 days before or 365 days after the meeting, the title
  or points are invalid, or the assignee is not already a person of the plan (on a live task or a RACI row of it).
  Preview returns each verdict and the counts; commit refuses the whole request (`422`, every reason listed) if any
  item is not ready. Each task is linked to its outcome in `meeting_tasks`, whose unique `(meeting, outcome)` means an
  outcome has at most one task, and `GET …/{mid}` shows `index` and `task_pid` on each outcome. A retry under the same
  `Idempotency-Key` (NFR-7) returns the first answer. Not built: matching a *name* in the minutes to a person (the
  service holds no names, only `person:`/`worker:` URNs, so the proposer resolves them; the ambiguous-assignee choice
  in the task text is therefore not built); creating risks or issues from minutes; a screen.
- **FR-16e14 Evidence behind a status update (BR-2).** `POST /api/plans/{pid}/status-updates` may carry up to 10
  `claims`, each a sentence (up to 500 characters) with up to 5 `sources`: `task:<pid>`, `risk:<pid>`, `issue:<pid>`,
  `milestone:<pid>`, `change_request:<pid>`, `cutover_decision:<pid>` or `metric:<key>`. Every source is checked on
  save: a record that is not a live record of this plan, an unknown kind or metric, or a malformed id makes the whole
  update `422` and nothing is stored. Sources are stored as ids and never as titles. When an update is read (the
  history, the latest, the response to the post) each source is resolved as it is now: a record gives its title; one
  that has since been deleted is `unavailable` with no title and no id; a metric gives its current value and its
  definition. `GET /api/status-metrics` publishes the definitions: `overdue` (open tasks due before today; due today is
  not overdue), `due_soon` (due today to 7 days ahead), `blocked` and `no_due_date`, over the plan's open tasks (a
  workflow state that is not done). `overdue` and `due_soon` are `null` (unknown, `known: false`), never zero, when
  the plan has open tasks and none has a due date. The service computes no health score: the status stays a person's
  call. Not built: a per-record visibility check beyond the plan's (the service has none for tasks and risks, so a
  reader of the plan can open every source in it); claims on the director pack's section; editing a posted update; a
  screen.
- **FR-16e15 Reverse references (BR-4).** `GET /api/plans/{pid}/references?kind=&pid=` lists the meetings (agenda items
  and outcomes) and the lessons that point at one task, risk, issue, milestone, change request or cutover decision of
  the plan, and a `count` that is the length of the two lists together (each list holds at most 100, and `truncated` says that there are more). A lesson may now carry an optional `link`
  (`{kind, pid}`), checked on save like a meeting's (a record of another plan or an unknown kind is `422`); a lesson
  recorded before has none and appears under nothing. The plan guard runs first, so a private plan the caller cannot
  read is `404`; then the target must be a live record of this plan, else `404`, so a wrong plan, an unknown kind and a
  missing record are indistinguishable. A withdrawn lesson and a deleted meeting are not listed; a cancelled meeting is
  (its `meeting_status` says so). Not built: references from comments, tasks or risks; a screen; setting a link on an
  existing lesson.
- **FR-16e16 Starter templates (BR-13).** Five templates ship with the service, in the template snapshot format and as
  code rather than rows: a stage-gated project (four stages, gates 0 to 5), a programme with three workstreams, a
  benefits-realisation review, a change-request process and an incident response. `GET /api/plan-templates` lists them
  after the stored templates with `"starter": true`; each is read with `GET /api/plan-templates/{pid}` and instantiated
  with `POST /api/plans/from-template/{pid}` like any template (a `start_date` is required: the dates are offsets).
  A starter has no people or identifiers and tasks start at the workflow's initial state. It cannot be deleted or
  revised (`422`), and a saved template cannot take its name (`409`, case-insensitive); to change one, instantiate it
  and save the result under another name. Changing a starter in a release changes later instantiations only. Not
  built: a starter per locale (the names and task titles are English); a task workflow of its own for any starter; a
  screen that marks them; hiding them for a deployment that does not want them.
- **FR-16e17 Resolving a placeholder (CF-6).** `POST /api/plans/{pid}/allocations/{a_pid}/resolve` names a person for a
  placeholder allocation (an administrator or `role=resource_manager`). The booking is locked before it is
  read: of several concurrent resolvers exactly one succeeds, and the rest get `409` "this allocation already
  names a person". Over capacity is also `409` unless `confirm` is true. This check, and the one of
  `POST …/allocations/{a_pid}/commit`, reads the person's firm bookings and availability under one lock for each person, so
  of two bookings made firm at the same moment the second counts the first (AU-174). An allocation that already names a person is
  `409`. Not built: changing a named person's allocation in place (there is no edit); an `If-Match` header.
- **FR-16e18 Lists defined once (RE-7).** An organization has an optional short `code` (a letter or digit, then up to
  19 letters, digits or hyphens; unique ignoring case, `409` on a clash; an empty string clears it) and a `national`
  flag, held by one organization at most (`422` for a second), which `GET /api/organizations` lists first. It may
  have a `short_name` (at most 50 characters, trimmed, not unique; an empty string clears it) and names in other
  languages, `translations`, keyed by language code (such as `cy`, `zh-hans` or `en`, so the English name can differ
  from the stored one): each a `name` (1 to 200 characters) and an optional `short_name` (at most 50), trimmed, in at
  most 50 languages. A `PUT` with `translations` replaces the set, and `{}` removes it; any problem is one `422` that
  writes nothing. They are names the organization goes by, not translations of a source, so they carry no
  `needs_review`. Not built: a name unique within each language; choosing a language for the caller.
  `/api/roadmap-categories` (`GET`, `POST`, `PUT /{pid}`) holds the categories a public product roadmap is filed under:
  a name (1 to 100 characters, unique ignoring case) with translations by language code under the issue-label rule,
  retired rather than deleted. A roadmap links a category by id and holds no copy, so a rename shows everywhere and
  nothing can drift. An edit that gives no `translations` leaves the stored ones as they are and does not check them,
  so a stored set that would not pass the rule now cannot refuse a rename, a retirement or (for a family) a change of
  colour; translations an edit gives are checked (AU-79, AU-85). Not built: product families with a colour (a product's family is its parent plan, which the
  service already has); a category's colour.
- **FR-16e19 The public product roadmap (RE-1).** A plan of kind `Product` may have one public product roadmap
  (`/api/plans/{pid}/roadmap`, module `roadmap`): a title, a public `slug` (made from the title when not given;
  unique, `409` on a clash; a rename keeps it), a vision, a service description, an active roadmap category
  (FR-16e18), `published` and `reviewed_on`. Its items have a title, a description, an expected outcome, a phase,
  ordered tags (each 1 to 50 characters, no comma, no repeats ignoring case), the active organizations the work is
  for, details nested at most three levels (each line at most one deeper than the line above) and a placement:
  `recently_delivered`, `now`, `next`, `later`, `delivered_this_year`, `not_doing`, or none (unplaced, kept for its
  editors and never public). An item gets a public id of eight lower-case letters and digits starting with a letter;
  a removed item keeps its row, so an id is never reused. Items are listed in page order, unplaced last; a move puts
  an item at an index in a placement and numbers the rest again. Text is stored as typed, trimmed. An item is never
  derived from a task or milestone. Every write is audited, and the plan guard governs every route, so a private
  plan's roadmap is a `404` to a non-member. Not built: links from an item to the plan's milestones or tasks as
  evidence; a screen; NC-10 reading it.
- **FR-16e20 Translations that know when they are out of date (RE-6).** A roadmap's title, vision and service
  description, and an item's title, description, expected outcome, phase, tags and details, can each be translated
  (`PUT …/roadmap/translations/{lang}`, `PUT …/items/{ipid}/translations/{lang}`). A translation records the hash of
  the source it was made from and has the source's shape (text for text; as many tags; the same detail lines at the
  same levels). When the source changes, the translation is kept and shown with `needs_review: true`; saving it
  again clears that. A source that is cleared shows no translation. The service never writes one language from
  another. `null` or an empty value removes a translation; a language code that is not one is `422`.
- **FR-16e21 Freshness of a public product roadmap (RE-3).** `reviewed_on` changes only through
  `PUT /api/plans/{pid}/roadmap/reviewed` (`today: true`, a date not after today, or `null`); publishing and editing
  never touch it. A roadmap reads `stale` when more than `PROJECT_PORTFOLIO_MANAGEMENT_ROADMAP_STALE_DAYS` calendar
  days (1 to 3650, default 42) have passed since its review, `unknown` when never reviewed, else `fresh`, by the
  deployment's today. `GET /api/public-roadmaps/stale` lists the stale and unknown ones of live plans the caller may
  read, never-reviewed first.
- **FR-16e22 The public roadmap reader (RE-4).** `GET /api/public/roadmaps` and `GET /api/public/roadmaps/{slug}`
  need no token and are off (`404`) unless `PROJECT_PORTFOLIO_MANAGEMENT_PUBLIC_ROADMAPS=on`. They serve only
  published roadmaps of live plans that are not private and are at the lowest handling-mark level; unknown,
  unpublished, private, marked and deleted all answer the same `404`. Only placed, live items are served. The fields
  are a whitelist (`public_reader::ROADMAP_FIELDS`, `ITEM_FIELDS`), with no person, plan id or internal id; a test
  fails when a column has no decision. Organizations appear as code, name, national, short name and names in other
  languages (FR-16e18); a category as name and
  translations. Translations carry `needs_review`, and `…_PUBLIC_ROADMAPS_REVIEWED_ONLY=on` leaves those out. A weak
  `ETag` gives `304`; `Cache-Control: public, max-age=60`; `…_PUBLIC_ROADMAPS_NOINDEX=on` adds `X-Robots-Tag:
  noindex`. The rate limiter applies as to every request.
- **FR-16e23 Stable public addresses (RE-8).** A roadmap's earlier slugs are kept (`public_roadmap_slugs`); the
  reader answers an earlier slug with `301` to the current address when that roadmap is served, else `404`. A slug,
  current or earlier, belongs to one roadmap only: another roadmap asking for it is `409`, and a roadmap may take
  back its own. An item's public id is eight lower-case letters and digits, starting with a letter, drawn again on a
  clash and never reused, since a removed item keeps its row.
- **FR-16e24 Publishing a roadmap as one change set (RE-2).** `POST /api/plans/{pid}/roadmap/publish` takes the
  roadmap's changed fields and its items' changed fields, each as `{ base, value }`, and items to add. A field
  conflicts when its stored value is neither its base nor its value; a field already at its value is not a conflict
  and changes nothing; an item that is gone is a conflict. Any conflict is a `409` that lists each one (subject, item,
  field, base, value, current) and writes nothing; a bad value is a `422` that writes nothing. Values compare as
  stored. Otherwise every change is written in one transaction with one audit row per record and kind
  of change (fields, translations, removal, order). `…/publish/preview`
  answers the same changes, conflicts and problems from the same code, and writes nothing. A retry with the same
  `Idempotency-Key` replays the first answer (BR-1).
  The set also carries (RE-37) the roadmap's `slug`, translations of the roadmap and its items, removals and orders. A
  slug another roadmap has or had is a conflict marked `taken`. A translation is `{ base, value, source }` per language
  and field, where `source` is the text it was made from: when the record has another text by the time of the publish,
  the translation is kept with `needs_review: true` (FR-16e20), or, when it no longer fits that text's shape (another
  number of tags, say), is a conflict naming the language, the field and both texts. A removal carries every field of the item and its
  translations as first seen: one changed since is a conflict, and an item already gone is already done. An order names one touched placement, its item ids as
  first seen and as wanted; a placement that now has another order is a conflict naming the placement, an item to be
  moved that a colleague has moved elsewhere or removed is a conflict naming the item, and orders that lose, repeat or borrow an item are a `422`. The review has one line, and the audit log one row, per placement
  whose order changes, however many items moved.
  **A published roadmap changes only this way (RE-36).** While `published` is true, `PUT …/roadmap`, adding, changing,
  moving and removing an item, and both translation routes answer `409` with the code `roadmap_published` and write
  nothing. Two writes stay direct: `PUT …/roadmap` with `published: false`, which takes the roadmap off the reader (and may
  carry other fields, as no reader sees them), and `…/reviewed`, which changes no public text. On an unpublished
  roadmap every direct write is taken, `published: true` among them. The rule covers the roadmap's own text, address, items,
  order and translations. What the reader takes from elsewhere still changes at its next read: a category's or an
  organization's name, code or retirement, and the plan's own visibility.
  **Opening a plan says when that publishes its roadmap (RE-42).** A private or marked plan may hold a published roadmap, which the
  reader does not serve. A `PUT …/access` or `PUT …/handling-mark` that would make it public answers `409` with the code
  `roadmap_becomes_public`, naming the roadmap, and writes nothing, until the body says `confirm_roadmap_public: true` or the
  roadmap is taken off the reader. With both a privacy and a mark in the way, only the write that lifts the last one is asked. It is
  asked whether or not the reader is turned on, and the audit row says `roadmap_made_public`. Not covered: a change of the
  deployment's handling-mark scheme, or turning the reader on. Renaming a category or an organization is **not** asked about: it
  is one name shown wherever it is used, it opens no text that was not public, and a question could name only the roadmaps
  the person may read.
- **FR-16e25 The editors' list of roadmaps (RE-5).** `GET /api/public-roadmaps` lists every public product roadmap
  of a live plan the caller may read, published or not, ordered by title ignoring case, as a bare array paged as
  every list is (FR-46). Each carries its plan id, which every editor route goes by, its slug, title, category id,
  published flag, `reviewed_on`, freshness state (FR-16e21) and how many live items are placed and unplaced. Private
  plans the caller is not a member of are left out, as from every list.
- **FR-16e26 Importing the DHCW roadmap spreadsheet (RE-5).** `task dhcw_roadmaps_dry_run dir:` reports what each
  row would become and writes nothing. `task dhcw_roadmaps_apply dir: plans:` writes the roadmaps whose `Sheet` the
  plans file (`Sheet`, `Plan`) names onto those existing, live `Product` plans: unpublished whatever `Enabled` says,
  never onto a plan that has a roadmap, never with a slug another roadmap has or had, and making no plan, category or
  organization. Each roadmap, with its items and Welsh translations, is one transaction audited once on its plan
  (`public_roadmap_imported`, actor `system:dhcw-import`); an item the roadmap rules refuse is skipped with the
  reasons; the report accounts for every roadmap.
- **FR-16e27 Product family colours (RE-5, RE-7).** A product family is a plan that holds product plans; its
  editors choose its colour, any `#rrggbb` (stored lower case), and its name in other languages, with
  `PUT /api/plans/{pid}/roadmap-family` (`colour: null` removes both; audited with the old and new colour). No colour
  is refused for its contrast: `GET /api/plans/{pid}/roadmap-family`, `GET /api/roadmap-families` (every live plan
  that holds a live `Product` plan or has a colour, by name, paged) and the family on each row of
  `GET /api/public-roadmaps` say how it reads under white and under black text (WCAG 2 ratio, and whether each meets
  AA at 4.5:1), and which reads better. A family the caller may not read is left out and not counted, as is a
  product.
- **FR-16f Bird's-eye visibility.** The challenge funnel
  (`/api/lifecycle`) reports every phase even at zero, with live and
  stalled counts, and items in an unresolvable phase counted separately.
  Per plan (`/api/plans/{pid}/lifecycle`), readiness for the next gate
  is a five-check **checklist** — each check reported with the count
  behind it — so "ready" means every check ran and passed.

### 6.4b Full-suite capabilities — service (§1.4–§1.6)

Committed by §1.4–§1.6; delivered in service 0.3.0 except where a
requirement says otherwise (§14). None enters the
matcher payload (§5.6); every mutation audits and emits its event
(§6.6). Types in §5.9, endpoints in §9.2b, tables in §10.6.

- **FR-26 Custom workflows.** CRUD workflow configurations
  (`/api/workflows`), deployment-wide or scoped to one plan, for tasks
  and for issues. Each state declares one of `todo` / `active` /
  `waiting` / `done`; **a state without a category is refused `422`**,
  never defaulted, so the board, burndown, timeline and every
  time-based-analysis figure stay computable over a custom vocabulary.
  A workflow must declare exactly one initial state and at least one
  `done` state, every transition must name declared states, and a state
  holding live work cannot be deleted. For the deployment's default workflow that is
  the work of every live plan with no workflow of its own; of several defaults the
  oldest is in force (AU-175). Whether work is finished goes by the
  category of its state, never by the name `done`; a state that the workflow
  does not declare keeps its built-in meaning (AU-168). The built-in vocabularies become
  the default workflows, so a plan with nothing configured is unchanged.
  A task or issue move to a state its workflow does not permit from the
  current one is `422`, and — as today — a refused move writes **no**
  transition row.
- **FR-27 Objectives and key results.** CRUD key results under a goal
  (`/api/plans/{pid}/goals/{gid}/key-results`) and dated check-ins under
  a key result. Progress, objective score and plan score are **derived
  on read**, never stored. An objective with no measurable key result
  scores `null` / `unmeasured` and sorts last — never `0`.
  `start_value` is captured once and never recomputed. Check-in
  confidence is recorded and **never blended into the score**. The target
  of an `increase` is above its start and that of a `decrease` below it
  (`422`); one stored otherwise is unmeasurable, `wrong_way` (AU-178), and
  can still be edited: a target is judged only when it changes. Alignment
  rolls up through `parent_ref`; there is no second OKR hierarchy.
  Currency-valued key results compare within one currency only.
- **FR-28 Time tracking.** CRUD time entries against a plan and
  optionally a task (`/api/plans/{pid}/time-entries`), with roll-ups per
  task, per plan, and per assignee. Recorded effort is **never**
  substituted for elapsed time in a flow ratio, and is **never** an
  input to Smart Score (FR-16e) or to any Flow Framework metric
  (FR-31). Per-assignee roll-ups serve capacity, cost, "who should be
  asked about this", and **per-person utilization** (FR-35). Every
  roll-up is labelled as **asserted**, distinguishing it from the
  observed transition log — which matters more now that a per-person
  figure is published from it.
  A person's week (Monday to Sunday) can be submitted and then approved,
  which locks it against new entries. Submission, decision and a new entry
  are **serialized per person and week**, and each reads the week's state
  under that lock (AU-4, 2026-12-04).
  In the time report, utilization, resource-plan hours and saved report runs, a
  private plan the caller is not in is left out **before** the row limit, so its
  rows never push a visible plan's out. The effort roll-up says
  `truncated` when it stops at its limit (AU-24, 2026-12-05). So do
  utilization (5,000 time entries or non-working periods) and a saved report
  run (the newest 1,000 plans, read before its filters), listed or grouped; the
  interface says it for all three (AU-37, 2026-12-05). A saved report run that
  stopped also sends `x-report-truncated: true`, as a CSV has no field to say
  it in; a CSV download, and the file a scheduled run stores (CSV or JSON),
  have names ending `-truncated`. The time report's CSV says the same, and how many
  entries it left out as unreadable, in `x-report-omitted-unreadable` (AU-271). The reports page draws a grouped run as one
  row per group and currency (AU-56, 2026-12-05).
  The release register, the capacity commitments and the duplicate-demand check
  likewise leave a private plan out before their limits, and the commitments
  another organization's, and a deleted plan's commitments; the role drill-down
  reads the tasks of private and deleted plans last, and counts what it omits
  among the 500 it reads. A plan refused only by an attribute policy still
  counts towards the drill-down's and the commitments' limits (AU-38,
  2026-12-05).
- **FR-29 Sprint ceremonies.** CRUD sprints and the four ceremonies
  (planning / daily / review / retrospective) with categorized notes.
  Planning writes a **commitment snapshot** of the task set at sprint
  start, so later scope change reads as change rather than as a moved
  goalpost. A sprint with no tasks has nothing to commit (`422`). Daily blockers convert into issues (FR-14); `action` and
  `feedback` retrospective notes convert into tasks, so an improvement
  gets an owner. Such a task starts in the initial state of the task workflow in force and its opening transition is
  logged (AU-256). Sprint burndown and velocity stay **sprint-scoped and
  count-based**, and are neither derived from nor merged into the
  item-scoped Flow Framework metrics.
- **FR-30 Project phases.** A plan carries `phase` (§5.9.4) and a
  transition log. Advancement is **one step at a time** — a skip is
  `422`. A backward move is permitted and **records a reason**; only a
  silent backward move is refused. `GET /api/plans/{pid}/phase-history`
  reports the transitions and the duration spent in each phase, with
  every phase present even at zero. **Phase never gates an operational
  write**: tasks may be created in Initiating and issues raised in
  Closing, because refusing writes on that basis would teach operators
  to misreport the phase. No constraint is enforced between `phase`, the
  lifecycle funnel, and the gate stage (§1.5.1); divergence surfaces as
  a readiness finding (FR-16f), not as a refused write.
- **FR-31 Flow Distribution.** `GET /api/plans/{pid}/flow-distribution`
  reports the feature / defect / risk / debt mix of completed work over
  a window, per plan and rolled up across a containment subtree. Items
  are classified from records already held (§5.9.5); an unclassifiable
  item is reported as **`unclassified` and counted separately**, never
  folded into `feature`. Where a deployment declares an intended mix the
  gap is shown against it; absent one, the mix is reported without
  judgement. The other four Flow Framework metrics are **already
  delivered** under time-based-analysis vocabulary and are not
  reimplemented — Flow Time is cycle/lead time, Flow Velocity is
  throughput, Flow Efficiency is flow efficiency, Flow Load is WIP
  (§1.6).
- **FR-32 Automation breadth.** Extends FR-16c within its existing
  invariants: additional triggers (a field change, a **phase
  transition**, a date arriving, an SLE breach) and **more than one
  action per rule**, applied in declared order with each action's
  outcome logged separately. Unchanged and non-negotiable: a failing
  rule never undoes the operator's action, actions are applied without
  re-entering the engine so automations cannot cascade, and every firing
  is logged whether applied, skipped or failed.

### 6.4c Value realization and strategic performance — service

The realized-gains and strategic-performance metric set. Types in
§5.9.6, endpoints in §9.2c, tables in §10.6. **Every figure is derived
on read, never stored**, so it cannot drift from the evidence it claims
to summarize (the Smart Score rule, §6.4a).

Honest starting position: `benefits`, `budget_lines`, `risks`,
`allocations` and a basis-point ROI helper already exist (PPM-10/11/12,
2026-07-18). These requirements add the measurement layer plus the three
missing inputs — adoption, business-case targets, and stakeholder
sentiment.

- **FR-33 Realized gains.** `GET /api/plans/{pid}/value-realization`
  reports, per plan and rolled up across a containment subtree:
  - **Transformation ROI** = `(realized value − total investment) /
    total investment`, where investment is the plan's recorded costs
    (budget-line actuals, plus recorded effort where time tracking is
    configured). Reported as a ratio *and* its numerator and denominator,
    never a bare percentage.
  - **Value Realization Rate** = completed initiatives that delivered
    their projected value ÷ completed initiatives. **This is a count of
    initiatives**, deliberately distinct from Benefit Realization Rate
    (FR-34), which is a ratio of *value*. A portfolio can score 90% on
    one and 40% on the other, and that difference is the finding.
  - **Time to Value** = `approved_at` → the first `ValuePoint` flagged
    `is_first_measurable`. Reported as a distribution with percentiles
    across a cohort, never as a mean (the percentiles rule,
    [time-based-analysis.md](time-based-analysis.md) §7.1).
  - **Adoption Rate** = `active_users / target_users` from the latest
    snapshot, returned **with** its stored `definition` and
    `window_days`, and refused rather than computed where
    `target_users` is zero or absent.
  - **Performance to Business Case** = actual against each
    `BusinessCaseTarget`, per metric, with the promised date and the
    approval that set it.

  **Absent evidence is disclosed, never scored zero** — a plan with no
  value points reports `unrealized` with a reason and sorts last, not
  `0%`, which would read as measured failure. ROI is computed **within a
  single currency only** (no FX), the same restriction Smart Score
  already carries: when the value points and the budget lines are not all in
  one currency, the ROI, the realized value and the investment are `null`
  with `mixed_currency`. A value point with no currency (hours saved, say)
  is not money: it is in none of the three, and `points_not_money` counts
  it. With no value point in money the ROI and the realized value are `null`
  with `unrealized`, and the investment is still given (AU-170).

- **FR-34 Strategic performance metrics.** `GET /api/plans/{pid}/performance`
  and the portfolio-wide `GET /api/performance`, organized in the six
  dimensions the source framework uses. **Built so far:** the per-plan route
  with NPS and the schedule and cost performance indices; there is no
  portfolio-wide route (§9.2c).

  | Dimension | Metric | Formula | State |
  |---|---|---|---|
  | Strategic | Strategic Alignment Index | aligned deliverables ÷ strategic objectives × 100 | new; objectives exist (§5.9.2) |
  | Strategic | Benefit Realization Rate | realized ÷ planned benefits × 100 | substrate delivered (PPM-11) |
  | Financial | ROI | net gain ÷ investment × 100 | helper delivered (`roi_basis_points`) |
  | Financial | Cost Performance Index | earned value ÷ actual cost | new; needs a phased budget baseline |
  | Financial | Budget Variance | budgeted − actual | delivered (financial variance view) |
  | Financial | Net Present Value | Σ net cash flow ÷ (1 + discount rate)^t | new; discount rate is deployment config |
  | Schedule | Schedule Performance Index | earned value ÷ planned value | new; same baseline dependency |
  | Schedule | Time-to-Value · Lead Time | FR-33 · already delivered (TBA §6.1) | partly delivered |
  | People | Capacity Utilization | effective hours ÷ available capacity × 100 | new — **see the constraint below** |
  | Quality & Risk | Defect Density · Technical Debt | defects ÷ unit of output · open `tech_debt` register effort | partly delivered (risk register) |
  | Quality & Risk | Risk Exposure · Mitigation Effectiveness | Σ probability × impact · residual reduction | substrate delivered (PPM-12) |
  | Stakeholder | NPS · CSAT | standard instrument scoring | new (§5.9.6) |

  **SPI and CPI report `null` with a reason on a plan with no phased
  budget baseline**, never `1.0` — a project with no baseline is
  unmeasured, not on track. NPV's discount rate is deployment
  configuration and is echoed in the response, because an NPV whose rate
  is not visible is not reviewable.

- **FR-35 Utilization, including per person.** Report effective effort
  against available capacity at **plan, team, and individual** level
  (`/api/capacity/utilization?by=plan|team|person`; by plan, one figure for each plan, over the people who recorded
  effort on it). Effort comes from
  `time_entries` (FR-28); available capacity from `allocations` plus the
  deployment's working-time configuration.

  **This reverses a standing refusal, deliberately.**
  [time-based-analysis.md](time-based-analysis.md) §12.4 refused
  per-person measurement and §2.4 declined utilization; both were
  amended on 2026-08-25 to record this decision (§12.4a). The reversal
  is **scoped to utilization**: per-assignee **cycle time, throughput,
  and flow efficiency remain refused**, and no endpoint returns them.

  Five obligations make the figure honest rather than merely available,
  and each is testable:

  1. **The denominator is declared and returned with the number** —
     never assumed at 100%. The response carries effective hours,
     available capacity, and the configuration that produced it.
  2. **Non-working time is excluded from the denominator**, not counted
     as idle: leave, holiday and non-project duty are absence of
     capacity, not failure to use it.
  3. **Small denominators are suppressed** — below a configured floor of
     capacity-days in the window the figure is `null` with a reason, the
     same posture as the flow gauges' small-board suppression.
  4. **It is never the sole ranking key of a person list**, and ships
     beside its numerator, its denominator, and the same period's queue
     and wait figures — because a reading near 100% is a warning about
     the queue (§2.3 there), not an achievement.
  5. **Effort stays labelled as asserted** (FR-28, §5.9.3): a person can
     move this number by logging more hours or declaring less capacity,
     which the transition log's incidental collection protected against
     and a timesheet does not.

- **FR-38 Controls — the Controlling process (§5.9.8).** CRUD controls
  under a plan (`/api/plans/{pid}/controls`), record readings, and
  record the action a failing reading provokes. This gives the
  **Controlling** phase (§1.5) a mechanism rather than only a name, and
  implements the four process steps as records: **set a standard**
  (`ControlStandard`), **measure** (`ControlReading`), **compare**
  (the derived verdict and gap), **act** (`ControlAction`).

  **What a failing control may do is fixed by its timing**, and this is
  the requirement, not a convention:
  - **Feedforward** controls may **block** a write (`422` naming the
    control) — acting before the fact is their entire purpose.
  - **Concurrent** controls may **warn and escalate** but must **never**
    silently undo the operator's action, the invariant FR-16c already
    holds for automations.
  - **Feedback** controls may only **record**. The work they judge is
    finished, and a control that rewrites history is not a control.

  Rules: a control whose `source` names a metric the service does not
  produce is refused at **write** (`422`), never left permanently
  `Unmeasured`; `Unmeasured` is a third verdict and is excluded from
  pass rates rather than counted as either; a failing reading with
  neither an action nor an explicit `Accept` is reported as
  **unanswered**; actions convert into existing tasks and issues rather
  than a fifth work store; readings are **append-only** and audited.

- **FR-39 Control coverage.** `GET /api/plans/{pid}/controls/coverage`
  and the portfolio-wide `GET /api/controls/coverage` report what is
  **not** being controlled — the question a register exists to answer:
  controls that have **never produced a reading**, controls whose last
  reading is older than their cadence, phases with **no controls at
  all**, and failing readings still unanswered. Every phase and timing
  appears even at zero, the same honesty rule as the lifecycle funnel
  (FR-16f): an empty cell is a finding, not a row to omit. The number of
  statements does not grow with the controls or their readings (AU-136).

- **FR-37 Total Project Control (§5.9.7).** Record TPC observations per
  plan (`/api/plans/{pid}/tpc`) and report the derived view:
  - **DIPP** = EMV ÷ CEC, in basis points. Above `10_000` (1.0) the
    remaining value exceeds the remaining cost.
  - **DIPP Progress Index** = actual ÷ baseline DIPP, a Postgres
    `GENERATED ALWAYS` column so it cannot disagree with its own
    numerator and denominator.
  - **Divergence check**: the stored `dipp` against EMV ÷ CEC, reported
    as a finding rather than resolved by preferring either.
  - **Triage ordering**: `GET /api/tpc` ranks plans by DIPP descending,
    which is the use Devaux intends — scarce resources go to the highest
    DIPP, and **sunk cost appears nowhere in the figure**. Each plan is ranked
    once, on its newest observation; a deleted plan is left out of the ranking
    and of the excluded lists. At most 1,000 plans are read
    (`scanned_cap`), the most recently observed first, and `truncated` says
    when any was left out.

  Rules: money in minor units, ratios in basis points, **no float**;
  `CEC = 0` yields `null` with a reason, never infinity; a **negative
  EMV is legitimate and is not clamped**, because a project that is
  worth less than nothing to finish is exactly what the metric exists to
  expose; comparisons and rankings are **within one currency only**;
  every figure is labelled **asserted**, being an estimate rather than
  an observation.

- **FR-36 Stakeholder satisfaction.** Record NPS / CSAT responses
  against a plan (`/api/plans/{pid}/satisfaction`) and report the
  standard aggregate with its **response count and response rate**. A
  score without them is not reportable — an NPS of 100 from two
  respondents is not a finding. Responses store a role, never an
  identity (§5.9.6). **Built so far:** NPS and CSAT answers are recorded,
  and NPS is reported with its response count. **Not built:** a CSAT
  aggregate (no rule yet says which of the 0–10 answers count as satisfied),
  so CSAT answers are stored and no route reports them; and the response
  rate, as the number of people asked is not recorded.

### 6.4d Scheduling, cost, people and governance extensions — service

Delivered 2026-10-05 / 2026-10-06 (migrations `…_000040` – `…_000048`;
tasks PJ-2, PJ-5 – PJ-7, PJ-9, PJ-11, PJ-13, PL-1, PL-2, PL-6, RM-8b,
RM-12b in [`tasks.md`](../tasks.md)). Endpoints in §9; tables in §10.
Each is audited (§6.6). Money is integer minor units and never summed
across currencies.

- **FR-40 Assignments, scheduling rules and work contours (PJ-5, PJ-6).**
  `PUT /api/plans/{pid}/tasks/{t_pid}/assignment` sets units / work /
  duration under a rule (`fixed_units`, `fixed_duration`, `fixed_work`)
  and recomputes the third; an assignment needs an assignee.
  `PUT …/tasks/{t_pid}/contour` spreads work (`flat`, `front_loaded`,
  `back_loaded`, `bell`, `turtle`, `custom`). Each part of a `custom` contour covers the same share of the
  business days, and a day that two parts share takes its part of both (AU-178). `GET …/work-profile` and
  `GET /api/work-profile` return work as day / week / month buckets,
  **derived on read** (task → plan → portfolio). Bounds are CHECKed in
  the database (`work_minutes` 0..17 520 000, `units_percent` 1..1000).
- **FR-41 Cost rates and labour cost (PJ-2).** Named rate tables per
  person **or** role (exactly one), each rate effective from a date and
  append-only; a day before the first rate has no rate (`null`, never
  zero). Material and fixed task costs with an accrual (`start`,
  `prorated`, `end`); `GET …/cost-plan` (planned cost by period, per
  currency; assigned work with no working day to price it on is listed under
  `unplaced_work` with its minutes and the reason, and the what-if's cost
  counts it as `unplaced_minutes_before` and `_after`, AU-170); `POST …/labour-costs/record` snapshots the rate used so a
  later rate change never rewrites an actual. **Finance gate:** every
  route is admitted only for `access=admin` or `finance=cost_rates`
  (or authentication off); anyone else gets `404`, and no rate or cost
  appears in any other response: the knock-on cost of a deployment move and
  the what-if preview's say `no_finance_access`, the audit feeds leave out
  the rows about rates and costs, and an auditor's trail and evidence pack
  keep those rows with what they hold, and the digests made over it, withheld.
  A test stores amounts of its own and looks for them in the answers of the
  `GET` routes; it names those it cannot read (SA-5). Earned value can take actual cost from
  recorded labour (PJ-2 follow-up), for one plan and for the portfolio; asking for it without the finance area is
  `403`. **A director pack is the exception:** with `EVM_AC_SOURCE` set to `labour` or `both` it holds the labour cost of each
  programme, summed, for everyone who may read the pack: its audience, and whoever may draft or issue packs. A pack drafted so
  keeps it after the setting is changed.
- **FR-42 Hammock activities (PJ-7).** `POST …/tasks/{t_pid}/hammock`
  turns a task into a hammock (or back); `POST …/hammocks/{h_pid}/links`
  and `DELETE …/links/{member}` link it to the tasks or hammocks whose
  span it follows; `GET …/hammocks` lists each with its derived span.
  A hammock carries no duration, work, constraint or dependency (CHECK
  `tasks_hammock_is_derived`; a trigger refuses a dependency naming
  one), is never in the dependency network and cannot drive float; a
  link cycle or self-link is refused; no links or all-unscheduled
  members read as unscheduled, never a made-up span. Earned value does not
  count a hammock, and it has no percent complete of its own (`422`).
- **FR-43 What-if sandbox (PJ-9).** `POST /api/plans/{pid}/sandbox/preview`
  applies edits (move, duration, constraint, add / remove link) to an
  in-memory copy and returns dates, float, critical path and labour-cost
  impact; it writes nothing. `POST …/sandbox/commit` applies the same
  edits in one transaction, one audit entry per changed item, and needs
  `If-Match` with the preview's plan ETag (`409` if the plan changed;
  never merged). The resource-leveling apply goes through the same
  commit. Constraint permission, assignee masking and the finance gate
  apply to a preview as to a commit.
- **FR-44 Cross-plan task links (PJ-13).** A plan's critical-path
  network includes the tasks of other plans its tasks are linked to via
  `plan_dependencies`, so float is computed across the link (each node
  on its own plan's calendar); cross-plan edges are flagged
  `cross_plan`. The walk is bounded (8 other plans, 3000 tasks). A link
  to a plan the caller cannot read is omitted from the calculation and
  shown only as a restricted edge, with nothing about the far side.
  A plan that holds the work of another live plan is not deleted, nor merged into another (`409`, naming the plans the caller may read): through a
  dependency between the plans themselves or any of their live tasks, or through a `precedes` or `blocks` relation between live
  tasks, whichever end is here. Either would change the other plan's dates, or leave its task blocked by one nobody can finish.
  `related`, `duplicates` and `copied_from` constrain nothing and do not stop a delete (AU-115). A `precedes` or `blocks` relation to a
  task the caller cannot see is listed, with nothing of that task, to a caller who may edit the plan, and they may remove it. A link or relation holds
  both plans while it is made, so a delete and a link at the same moment wait for each other (AU-111).
  A task is moved or copied only into a live plan, and a move acts on the task as it is when it has the plans: one moved or deleted
  meanwhile is refused (AU-114). A task can be moved out of a deleted plan; its links to tasks left there stay.
  Dependencies and `precedes` relations order one schedule, so a new one of either kind is refused `422` when it closes a loop through
  both. The check and the write are one transaction under one lock, so two made at the same moment cannot close one together (AU-173,
  AU-134). A loop through a deleted
  task or plan is none.
- **FR-45 Private plans and the aggregate guard (RM-8, RM-8b).** A
  private plan answers `404` (existence not disclosed) to any request
  under `/api/plans/{pid}` from a non-member; lists, search and
  duplicate checks omit it. Every cross-plan aggregate loads through
  one shared `HiddenScope`, so a hidden plan contributes to no total,
  list, ranking or count; the admin-only bulk reads stay full and
  answer `403` to others. A route outside `/api/plans/{pid}` that
  reaches a plan by a record's own pid, or by a field of the body or
  query, gives the same answer as the guard. A failed lookup never fails open: when the
  guard cannot tell whether a plan is private it answers `503`
  (`unavailable`), and an aggregate hides what it could not check;
  either way the failure is logged and counted in
  `visibility_lookup_failed_total` (CQ-6). A read answers `503` when a lookup under it failed, including
  `POST /api/plans/check-duplicates`, which reads by `POST`, so a failure is not read as "no duplicates" (AU-69).
- **FR-46 Uniform paging and task `include` (RM-12b).** Every `GET`
  answering `200` with a bare JSON array pages by signed cursor
  (`axa-cursor-pagination`): `?limit=` (1 to 500, and 500 when absent;
  outside that `422`, never clamped) and an opaque `?cursor=`, with
  `Link: <…>; rel="next"` while more rows follow and none on the last
  page; body still the bare array. There is **no total**, because it would
  count rows the caller's record policy hides; for the same reason a page is
  never short because rows were hidden: a list whose rows a policy hides one
  by one (plans, plan search) reads on past them, up to ten pages' worth, and
  its next page starts right after the last row it returned. A cursor is signed with
  `PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY` over its position, path and
  filters, so a made-up, edited or moved one is `422`; one past 10 000 rows
  is `400` `offset_too_large`, and `?offset=` is `400`
  `offset_not_supported`. A list with a fixed limit of its own (the 200
  most-voted ideas, say) that left rows out sends
  `x-list-truncated: true` on every page; the last page's missing `Link`
  alone would say that this was all (AU-132).
  `GET /api/plans/{pid}/tasks/{t_pid}?include=` embeds sub-resources
  (`children`, `relations`, `transitions`, `raci`, `time_entries`); a name whose module is off is
  omitted with reason `module_disabled`, one naming people with reason
  `masked`, and an unknown name is `422` listing the allowed ones. Each
  set holds at most 200 rows, and `truncated` names the sets that have more;
  `GET /api/plans/{pid}?include=` does the same.
- **FR-47 Cancellable bulk jobs (PJ-11).** `bulk_jobs` carry `progress`
  (0-100, never decreasing, enforced by trigger) and the status
  `cancelled`. `POST /api/plans/bulk-jobs/{id}/cancel` is cooperative:
  a queued job is cancelled at once; a running job stops after its
  current row, keeping the rows already processed; cancelling a
  finished job is a no-op. Only the requester or an admin may cancel
  (others get the `404` of an unknown job).
- **FR-48 Approval processes (PL-1, PL-2).** Approval requests
  (`POST /api/approvals`, `…/{pid}/decide`, `…/{pid}/withdraw`) apply to
  any subject. An open request whose record or plan was deleted is in
  nobody's list and cannot be decided (`404`), nor can a new one be made
  there, by itself, by submitting a document version or by starting a
  process; a process that reaches a step for a person there ends `failed`
  for good, also when the record is moved to a live plan later.
  A decided one stays in the lists as history (AU-116). A
  **process** is a named list of up to 20 steps
  (`approve`, `todo`, `notify`); each edit adds an immutable version and
  an execution is pinned to the version it started on. Steps run one at
  a time; a rejection ends the execution `rejected` and skips and logs
  every later step; `cancel` does the same. State is in the database
  (execution status `running`, `completed`, `rejected`, `cancelled`,
  `failed`) with an append-only log; `resume` reconciles an execution
  with its approval after a restart. A decision or withdrawal and what it
  changes (a process step, a document version) **commit together**: if the
  change fails, the request stays `pending` (AU-22, 2026-12-05). Decisions
  left unapplied before that are repaired by
  `task reconcile_approvals` (a dry run unless `apply:true`).
- **FR-49 Controlled documents (PL-6).** Versions move `draft` ->
  `in_review` -> `approved` -> `effective` -> `superseded`. Review is an
  approval request on the version, so only the named approver approves;
  `make-effective` requires that approval to have been approved and, in
  the same step, supersedes the prior effective version naming its
  successor. Only a draft's text may change (an edit after that is the
  next draft). Exactly one effective and at most one in-flight version
  per document; immutability is enforced by a database trigger.
  `GET /api/documents/{pid}/in-force` returns the effective version.
- **FR-50 Onboarding, offboarding and handover.** Cases of kind
  `person_join`, `person_leave`, `plan_intake`, `plan_closeout` start
  from the kind's checklist (built-in or a custom template per kind);
  due dates are the effective date plus an item offset; an item is
  `done` or `skipped` (with a note) and a case completes only when none
  is open; one open case per (plan, kind, subject). Access grants and
  revocations are an append-only record (this service records access;
  it cannot change an identity provider). `GET …/closeout` lists what
  stands between a plan and closing (open tasks, risks, live bookings,
  unrevoked access, open cases). `POST …/handover/preview` lists a
  person's live holdings (unfinished tasks, bookings, RACI roles, open
  risks) and what each becomes; `…/handover/commit` applies it in one
  transaction and needs `If-Match` with the preview's handover ETag
  (`409` if holdings changed). A RACI role the new person already holds on the
  same task is removed instead of moved, with its own audit entry
  (`raci_already_held`), and the preview says so. The commit reads each holding **under its row
  lock** and keeps it until it commits, so a change made meanwhile is either
  seen (`409`) or waits. A bulk edit, a task assignment and an assignment's
  units, duration and work, and a schedule change, likewise read the task under
  its row lock before writing (AU-27, 2026-12-05). Anything naming a person needs the
  permission to manage people. `from_person` is any `person:` or `worker:` reference, so that work stored under an
  older form can be moved; `to_person` needs a UUID with hyphens.
- **FR-51 Announcements.** `GET /api/announcements` is the live feed for
  anyone; publish / edit / retract need `access=admin` or
  `comms=publish` (otherwise `403`); severity `info`, `important`,
  `urgent`; optional expiry after publication; `?include=all`
  (publishers only) also lists scheduled and expired ones.
- **FR-52 Ways of working and governance frameworks.** Every plan can follow a
  **ways of working** (how the team works: `methodology`, `cadence_days`, `wip_limit`,
  `definition_of_ready`, `definition_of_done`, `ceremonies`) and a **governance
  framework** (how the work is governed: `decision_model`, `review_cadence_days`,
  `reporting_cadence_days`, `escalation_path`, `decision_rights`, `forums`), each as a
  named, reusable record. A record is organisation-wide, or owned by one plan
  (`plan_pid` on create). `POST/GET /api/ways-of-working` and
  `/api/governance-frameworks`, `GET/PUT/DELETE …/{pid}` (and a POST delete twin).
  A plan links to one record per family with `PUT /api/plans/{pid}/ways-of-working`
  or `…/governance-framework` (`{framework_pid}`, null to unlink), and reads what is
  **in force** with `GET` on the same path: its own link, else the **nearest
  ancestor's** (`source: inherited`, with `from_plan_pid`), else `none` with a reason,
  never invented defaults. The inheritance is resolved on read and never stored, so
  changing a programme's link changes every project beneath it that has none of its
  own. An unknown field is `422`, not dropped; a name is unique per family and owner
  (`409`); a record that live plans still follow cannot be deleted (`409`). A record owned by a
  plan the caller cannot read is `404` and absent from lists, and an inherited record
  from such a plan is withheld with a reason. **Versions and who may change one (CF-4).** An edit
  (`PUT …/{pid}`) is a new **version**: it appends to the record's history (`GET …/{pid}/versions`, newest
  first, each with the plans following it) and never changes an earlier one. A plan's link **pins** the version it
  follows (the record's current one when it links, or the `version` it names) and keeps it, with the escalation
  path and every other field of that version, until it is moved by linking again; the answer says
  `version`, `latest_version` and `behind`. So one plan's edit, or a programme's, does not change the plans that
  follow it. Existing records became version 1 and existing links were pinned to 1. Creating, editing or deleting an
  **organisation-wide** record needs `access=admin` or `framework=edit` (policy area `shared_framework`, which a
  deployment's policy file cannot widen), otherwise `403`; a record a plan owns follows that plan's write access.
  Not built: a notice to the plans that are behind; moving all of them at once; a diff between versions.
- **FR-53 Tolerances.** Every plan can set how far it may drift on five dimensions before it must be
  referred upward, and sees how much of each limit is used as **red / amber / green**.
  `PUT /api/plans/{pid}/tolerances/{dimension}` (`time`, `schedule`, `cost`, `risk`, `resources`; body
  `{limit, amber_from_percent?, note?}`), `DELETE` or `POST …/delete` to remove it, `GET /api/plans/{pid}/tolerances`
  for the five in force, and `GET /api/tolerances?status=&dimension=` for every readable plan with a tolerance,
  worst first. A plan's limit is its own, else the nearest ancestor's (`source: inherited`; resolved on read,
  as for FR-52). **Measured, never entered:** `time` is the calendar days the critical-path forecast finish
  is after the plan's `target_date`; `schedule` is the calendar days that forecast finish is after the finish
  recorded in the plan's latest schedule baseline (`unknown`, never green, when there is none); `cost` is the basis points the estimate at completion is over the latest
  approved baseline; `risk` is the highest probability x impact among open and mitigating risks; `resources` is
  the percentage points above 100 that the plan's named, committed people are booked at worst over the next 90 days
  across the plans the caller can read. **Colour:** green below `amber_from_percent` (default 75) of the limit,
  amber from there up to it, red beyond it; zero or favourable is green; a limit that could not be measured is
  `unknown` with a reason and is never green (absent evidence is not good news); `overall` is the worst, with
  unknown ranking above green; `not_set` when there is no limit here or above. A zero limit means zero tolerance.
- **FR-54 Project escalations.** A project can refer something upward. `POST /api/plans/{pid}/escalations`
  raises one (`title`, `reason_kind` of tolerance, risk, issue, dependency, decision, resource or other,
  `tolerance_dimension` only for a tolerance, `level`, `escalated_to`, `owner_ref`, `respond_by`) at a **level of the
  escalation path of the governance framework in force for the plan** (FR-52: its own, else the nearest ancestor's):
  the level defaults to the path's first, a level not on the path is `422`, `escalated_to` defaults to the body the
  path names, and with no declared path any level 1 to 9 is allowed. It is `open`, then `acknowledged`; **raising
  it a level** (`…/raise-level`, with a reason of at least 10 characters) moves to the next level the path declares and
  back to `open`; it ends `resolved` (`…/resolve`, an outcome of decided, guidance_given or rejected and a written
  response of at least 10 characters) or `withdrawn`. A finished escalation accepts nothing more (`409`). Every step is
  kept in an append-only history that a database trigger protects. `GET /api/plans/{pid}/escalations` (`?status=` incl.
  `live`), `GET …/{epid}` with the history, and `GET /api/escalations` across the plans the caller can read, with
  `counts` and `overdue` (a live escalation past its `respond_by`). **A risk may be named** (OF-3b): `risk_pid`, a
  risk of the same plan, else `422`. Its title, description, mitigation, status, probability and impact are kept in the history
  as they stand when it is raised and each time it goes up a level, so that a softer wording on the way up can be seen; a
  risk deleted by then leaves `null`. No verdict is given and no text is changed. Where the
  plan's `risks` module is off, naming one is `422` and the kept text is left out of the answer (`omitted`, reason
  `module_disabled`); it is still kept, as it cannot be made up later. **Tolerances (FR-53) point here:** each dimension
  reports its `open_escalations`, and a red one with none is `escalation_needed`. `POST /api/plans/{pid}/tolerances/escalate`
  raises one `tolerance` escalation at the path's first level for every such dimension (asking again raises nothing new).
  A dimension has one live escalation at a time: raising a second by hand is `409` until the first is resolved or withdrawn (AU-174).
  A person asking is one way; the other is the task `cargo run -- task tolerance_escalations` (schedule it daily), which
  does the same for every live plan as the identity `system:tolerance-escalations`, marks each description "Raised
  automatically", and skips a dimension that has a live escalation or one raised in the last 7 days, so an answered
  escalation on a plan that stays red is not raised again at once. Nothing runs the task unless the operator schedules
  it. The person it names as responsible (`owner_ref`) and the person who raised it are told in their in-app
  inbox (kind `escalation`, which a person can switch off) when it is raised, acknowledged, taken up a level, resolved
  or withdrawn, never the person who acted; no email or push is sent.
  **Who may acknowledge or resolve (CF-4).** Two separate rights, on top of write access to the plan: to
  acknowledge, `access=admin` or `escalation=acknowledge` (policy area `escalation_acknowledgement`); to resolve,
  `access=admin` or `escalation=resolve` (area `escalation_resolution`). Neither implies the other, a deployment's
  policy file cannot widen them (the service puts these rules first, like `finance` and `comms`), and anyone else
  gets `403`. **The acknowledgement and the resolution are resources**: `GET`/`PUT
  /api/plans/{pid}/escalations/{epid}/acknowledgement` and `…/resolution`. `PUT` is the same act as the older
  `POST …/acknowledge` and `…/resolve` (same rights, same history event, same audit entry carrying the level and
  note, or the outcome and response), and is idempotent: repeating it answers the record already there and writes
  nothing. A resolution is a record and is never overwritten: a different outcome or response is `409`. Taking an
  escalation up a level sends it back to `open`, so the acknowledgement of the level below is `404` until the new
  level acknowledges. Not built: restricting who may act to the members of the body the escalation is addressed to
  (`escalated_to` is free text with no link to people); this is a right held by an attribute, not by a seat.

### 6.5 Cross-service links & bulk — service

- **FR-17 Cross-service links.** A plan / goal / task / issue can
  link to **any** index entity. The service ships the **write-side**:
  `POST`/`GET`/`DELETE /api/plans/{pid}/links` over an `entity_links`
  table and `linked` / `unlinked` events, per
  `agents/share/cross-service-linking.md` §4.
  Links are **never** a match signal (§7 there). The read-model
  aggregator (`link-graph-service`) is out of scope here (§2.3).
- **FR-18 Bulk import / export.** Async, job-based bulk per
  [`agents/share/bulk-import-export.md`](bulk-import-export.md):
  the five endpoints on `bg_pg`, JSONL / CSV / Parquet codecs,
  upsert-by-stable-key + dedupe-to-review, per-row error report, and
  export masking + audit, on the one plans collection.
  Portfolio-specific stable keys and CSV columns are in §9.6.

### 6.6 Auditability — service

- **FR-19** Audit log: an `audit_logs` row per create / update /
  delete / merge on a plan **and on every sub-resource write**, without
  which the write is refused (NFR-6) (action + JSON snapshot + actor + timestamp), durable in
  Postgres; read at `/api/plans/audit/recent` and
  `/api/plans/{pid}/audit`. Per
  `agents/share/auditability.md`.
- **FR-20** Event streaming: a `PlanEvent`
  (`created`/`updated`/`deleted`/`merged`, plus sub-resource and
  `linked`/`unlinked` events) per write to an in-memory stream (MVP),
  read at `/api/plans/events/recent`; the durable bus
  (`agents/share/event-bus.md`) is
  roadmap (§15).

### 6.7 Security — service

- **FR-21** Offline PASETO v4 public token verification against the
  central auth-service's published Ed25519 key (embeds
  `authentication-verifier`, now a PASETO verifier); `whoami`
  protected; the audit / merge `actor` is stamped from the token when
  present. Blanket `/api/*` enforcement and paseto-keys-over-HTTP fetch are
  follow-ups (§13, awaiting the coordinated family SSO rollout). Auth
  source of truth (supersedes the RS256-JWT model):
  `agents/share/authentication-sessions.md`.

### 6.8 Operator UI — front-end

- **FR-22** List active plans at `/plans`; create at `/plans/new`;
  detail at `/plans/[pid]` (render, edit, delete, check-duplicates);
  edit at `/plans/[pid]/edit`. A plan detail rolls up its child plans.
- **FR-23** Sub-resource workspaces under `/plans/[pid]`: goals, tasks
  (board + list), issues; plus the timeline and burndown views (§9.3).
- **FR-24** Check-duplicates posts the current record and lists matches
  (name, score, confidence), excluding the record itself; a merge
  action initiates `POST /api/plans/merge` (roadmap leg of the
  front-end).
- **FR-25** The plan form edits the full thin DTO: an optional `kind`
  label selector, comma-list inputs for names / keywords / tags /
  sameAs, row editors for goals, identifiers, and relationships, an
  `EntityRef` picker for `owner_org_id` / `lead_ref`, and a
  parent-plan picker for `parent_ref`.
