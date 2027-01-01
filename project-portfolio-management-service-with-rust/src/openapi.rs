//! Hand-written `OpenAPI` 3 description of the portfolio REST API.
//!
//! The request/response `Plan` body is the `project_portfolio_management_matcher::Plan`
//! shape. That crate is intentionally dependency-light (no `utoipa`), so
//! the schema is authored here by hand rather than derived — which also
//! keeps the doc accurate to the wire format. All plans live in one
//! recursive collection under `/api/plans`; `kind` is an optional
//! descriptive label and any plan may contain any other via `parent_ref`.

use serde_json::{Value, json};

/// The full `OpenAPI` document, served at `/api-docs/openapi.json`.
#[must_use]
pub fn spec() -> Value {
    let mut doc = json!({
        "openapi": "3.0.3",
        "info": {
            "title": "Project Portfolio Management Service API",
            "version": env!("CARGO_PKG_VERSION"),
            "description": "Registry of plan identities in one recursive collection (any plan may contain any other via parent_ref; kind is an optional descriptive label): CRUD + matching. The request/response body is the project-portfolio-management-matcher Plan shape. Validation failures (blank name, blank goal title, malformed identifier, malformed parent_ref / in_language, or a containment cycle) return 422. Matching is not gated by kind."
        },
        "paths": paths(),
        "components": components(),
    });
    // The request and response schemas of the director-pack work live beside their attachments.
    if let (Some(dst), Some(src)) = (
        doc["components"]["schemas"].as_object_mut(),
        crate::openapi_schemas::schemas().as_object(),
    ) {
        for (k, v) in src {
            dst.insert(k.clone(), v.clone());
        }
    }
    doc
}

/// The `paths` object, composed from the CRUD/matching paths and the
/// auxiliary (auth/audit/events/metrics) paths.
fn paths() -> Value {
    let mut paths = crud_paths();
    merge_object(&mut paths, aux_paths());
    merge_object(&mut paths, insight_paths());
    merge_object(&mut paths, capability_paths());
    merge_object(&mut paths, tba_paths());
    merge_object(&mut paths, tba_plan_paths());
    merge_object(&mut paths, tba_forecast_paths());
    merge_object(&mut paths, tba_rollup_paths());
    merge_object(&mut paths, tpc_paths());
    merge_object(&mut paths, financials_paths());
    merge_object(&mut paths, control_paths());
    merge_object(&mut paths, phase_paths());
    merge_object(&mut paths, distribution_paths());
    merge_object(&mut paths, okr_paths());
    merge_object(&mut paths, workflow_paths());
    merge_object(&mut paths, effort_paths());
    merge_object(&mut paths, ceremony_paths());
    merge_object(&mut paths, value_paths());
    merge_object(&mut paths, canvas_paths());
    merge_object(&mut paths, discussion_paths());
    merge_object(&mut paths, personal_paths());
    merge_object(&mut paths, module_paths());
    merge_object(&mut paths, settings_paths());
    merge_object(&mut paths, crate::openapi_more::paths());
    crate::openapi_bodies::document_missing(&mut paths);
    document_paging(&mut paths);
    crate::openapi_bodies::attach_queries(&mut paths);
    document_path_parameters(&mut paths);
    crate::openapi_schemas::attach(&mut paths);
    crate::openapi_bodies::attach(&mut paths);
    paths
}

/// Every `GET` that answers with a bare JSON array — a list. Each pages the same way
/// (RM-12b, [`crate::controllers::paging`]): `limit`, a signed `cursor`, and
/// `Link: rel="next"` while more rows follow, with no total. A test calls every documented
/// `GET` it can reach and checks that the lists it finds are exactly these
/// (and that the ones it cannot reach are named, with a reason), so a new list
/// cannot go undocumented.
pub const PAGED_LISTS: &[&str] = &[
    "/api/ideas",
    "/api/objectives",
    "/api/plans/{pid}/allocations",
    "/api/plans/{pid}/milestones",
    "/api/plans/{pid}/objectives",
    "/api/plans/{pid}/risks",
    "/api/proposals",
    "/api/proposals/{pid}/duplicates",
    "/api/reports",
    "/api/saved-views",
    "/api/scenarios",
    "/api/governance-frameworks",
    "/api/ways-of-working",
    "/api/approvals",
    "/api/attachments",
    "/api/automations",
    "/api/automations/runs",
    "/api/availability",
    "/api/canvas-templates",
    "/api/canvases",
    "/api/comments",
    "/api/comments/{pid}/history",
    "/api/controls/{pid}/readings",
    "/api/custom-fields",
    "/api/dependencies",
    "/api/me/notification-sinks",
    "/api/me/notification-sinks/{pid}/deliveries",
    "/api/objectives/{pid}/key-results",
    "/api/plan-templates",
    "/api/plan-templates/{pid}/plans",
    "/api/plans",
    "/api/plans/audit/recent",
    "/api/plans/bulk-jobs",
    "/api/plans/events/recent",
    "/api/plans/merges/recent",
    "/api/plans/review-queue",
    "/api/plans/search",
    "/api/plans/{pid}/audit",
    "/api/plans/{pid}/budget-baselines",
    "/api/plans/{pid}/meetings",
    "/api/plans/{pid}/components",
    "/api/plans/{pid}/controls",
    "/api/plans/{pid}/goals",
    "/api/plans/{pid}/guests",
    "/api/plans/{pid}/links",
    "/api/plans/{pid}/schedule-baselines",
    "/api/plans/{pid}/sprints",
    "/api/plans/{pid}/sprints/{s_pid}/notes",
    "/api/plans/{pid}/time-entries",
    "/api/plans/{pid}/tpc",
    "/api/report-schedules",
    "/api/resource-roles",
    "/api/reviews",
    "/api/scheduled-actions",
    "/api/workflows",
    "/api/issue-types",
    "/api/organization-roles",
    "/api/custom-fields/search",
    "/api/key-results/{pid}/check-ins",
    "/api/report-schedules/{pid}/latest",
    "/api/notifications",
    "/api/processes",
    "/api/process-executions",
    "/api/documents",
    "/api/plans/{pid}/lessons",
    "/api/proposals/{pid}/lessons",
    "/api/plans/{pid}/status-updates",
    "/api/status-updates/due",
    "/api/public-roadmaps",
    "/api/roadmap-families",
];

/// The `GET`s that answer with an object and page a list inside it by the same rule as [`PAGED_LISTS`], each with the name
/// of that list. (A few other objects page with limits of their own and document them where they are.)
pub const PAGED_OBJECTS: &[(&str, &str)] =
    &[("/api/plans/{pid}/risks/{risk_pid}/scores", "scores")];

/// Add `limit`, `cursor` and the `Link` header to every list in [`PAGED_LISTS`] and [`PAGED_OBJECTS`].
fn document_paging(paths: &mut Value) {
    let Some(map) = paths.as_object_mut() else {
        return;
    };
    for path in PAGED_LISTS
        .iter()
        .chain(PAGED_OBJECTS.iter().map(|(path, _)| path))
    {
        let Some(get) = map
            .get_mut(*path)
            .and_then(|p| p.get_mut("get"))
            .and_then(Value::as_object_mut)
        else {
            continue;
        };
        let params = get.entry("parameters").or_insert_with(|| json!([]));
        if let Some(list) = params.as_array_mut() {
            for (name, text, kind) in [
                (
                    "limit",
                    "Page size, 1 to 500 (500 when absent); outside that a 422",
                    "integer",
                ),
                (
                    "cursor",
                    "Opaque: copy it from the previous page's Link header; a made-up, edited or moved one is a 422",
                    "string",
                ),
            ] {
                if !list.iter().any(|p| p["name"] == name) {
                    list.push(
                        json!({ "name": name, "in": "query", "required": false, "description": text,
                        "schema": { "type": kind } }),
                    );
                }
            }
        }
        if let Some(ok) = get
            .get_mut("responses")
            .and_then(|r| r.get_mut("200"))
            .and_then(Value::as_object_mut)
        {
            ok.insert("headers".to_string(), json!({
                "Link": { "description": "<next page>; rel=\"next\" while more rows follow, absent on the last page. There is no total: it would count rows the caller may not see", "schema": { "type": "string" } },
            }));
        }
    }
}

/// Give each operation the parameters its path names and nobody wrote down (AU-209): required, and a string.
fn document_path_parameters(paths: &mut Value) {
    for (path, item) in paths.as_object_mut().into_iter().flatten() {
        let names: Vec<&str> = path
            .split('/')
            .filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'))
            .collect();
        let shared = item["parameters"].clone();
        for (_, op) in item
            .as_object_mut()
            .into_iter()
            .flatten()
            .filter(|(method, _)| *method != "parameters")
        {
            let Some(op) = op.as_object_mut() else {
                continue;
            };
            let list = op.entry("parameters").or_insert_with(|| json!([]));
            let has = |list: &Value, name: &str| {
                list.as_array()
                    .is_some_and(|l| l.iter().any(|p| p["in"] == "path" && p["name"] == name))
            };
            for name in &names {
                if !has(&shared, name)
                    && !has(list, name)
                    && let Some(list) = list.as_array_mut()
                {
                    list.push(crate::openapi_more::str_param(name));
                }
            }
        }
    }
}

/// The collaboration / automation / prioritization capability paths:
/// collaborative review, assignee management, workflow automation, the
/// set-and-forget scheduler, the Smart Score, and bird's-eye lifecycle
/// visibility.
fn capability_paths() -> Value {
    let get = |tag: &str, summary: &str| {
        json!({ "get": { "tags": [tag], "summary": summary,
            "responses": { "200": { "description": "OK" } } } })
    };
    let derived = |tag: &str, summary: &str| {
        json!({ "get": { "tags": [tag], "summary": summary,
            "responses": { "200": { "description": "Derived view (ETag-conditional; carries as_of)" },
                           "304": { "description": "Not modified" } } } })
    };
    json!({
        // --- collaborative review --------------------------------------
        "/api/reviews": {
            "post": { "tags": ["collaboration"],
                "summary": "Delegate an idea / proposal / plan to one internal or external expert",
                "description": "reviewer_ref is an EntityRef URN (person:/worker:/organization:), never a raw email; reviewer_scope records the internal/external disclosure decision explicitly. A second live invitation for the same reviewer + subject is refused.",
                "requestBody": { "required": true, "content": { "application/json": {
                    "schema": { "$ref": "#/components/schemas/ReviewInvite" } } } },
                "responses": { "200": { "description": "The invitation" },
                               "422": { "description": "Validation failure / already invited / unknown subject" } } },
            "get": { "tags": ["collaboration"],
                "summary": "List review invitations (?subject_kind=&subject_pid=&reviewer=&status=; cap 200)",
                "responses": { "200": { "description": "Invitations, newest first" } } } },
        "/api/reviews/consensus": {
            "get": { "tags": ["collaboration"],
                "summary": "Aggregate verdict for one subject (?subject_kind=&subject_pid=): mean score, recommendation counts, strict majority (a tie reports none), outstanding invitations",
                "description": "mean_score is null when nobody has scored yet, never a fabricated zero. majority is null on a tie or with no verdicts — a plurality is never promoted to a majority. outstanding and declined come from the live invitation counts, so an unanswered invitation is never silently dropped from the picture, and complete is true only once every invitation has been answered.",
                "responses": { "200": { "description": "Consensus" } } } },
        "/api/reviews/{pid}/respond": { "post": { "tags": ["collaboration"],
            "summary": "Reviewer accepts or declines the invitation",
            "responses": { "200": { "description": "The updated invitation" },
                           "422": { "description": "Illegal transition" } } } },
        "/api/reviews/{pid}/submit": { "post": { "tags": ["collaboration"],
            "summary": "Submit the verdict (score 0-100 optional, recommendation advance|hold|reject); only an accepted invitation may submit",
            "responses": { "200": { "description": "The submitted review" },
                           "422": { "description": "Illegal transition / validation failure" } } } },
        "/api/reviews/{pid}": { "delete": { "tags": ["collaboration"],
            "summary": "Withdraw an invitation; a submitted verdict cannot be withdrawn",
            "responses": { "204": { "description": "Withdrawn" },
                           "422": { "description": "Already final" } } } },
        // --- assignees --------------------------------------------------
        "/api/plans/{pid}/tasks/{t_pid}/assign": { "post": { "tags": ["collaboration"],
            "summary": "Assign or unassign one task (null assignee_ref unassigns); notifies the new assignee",
            "responses": { "200": { "description": "The updated task" },
                           "422": { "description": "assignee_ref is not a person:/worker: URN" } } } },
        "/api/assignees/workload": derived("collaboration", "Open work per assignee, busiest first, including the unassigned pile (?plan=)"),
        // --- notifications ----------------------------------------------
        "/api/notifications": get("collaboration", "The caller's own in-app inbox (?recipient=&unread=; cap 200), or an organization's they belong to; anyone else's is 403. In-app only: this service sends no email or push"),
        "/api/notifications/{pid}/read": { "post": { "tags": ["collaboration"],
            "summary": "Mark one notification read (idempotent)",
            "responses": { "200": { "description": "The notification" } } } },
        // --- workflow automation ----------------------------------------
        "/api/automations": {
            "post": { "tags": ["automation"],
                "summary": "Configure one rule: when a trigger fires, apply its actions in declared order (FR-32)",
                "description": "Triggers: task_moved (with optional from_status/to_status), review_submitted, plan_stage_changed, plan_phase_changed (with optional from_status/to_status naming project phases, not task statuses). Actions (1-20, applied in array order, each outcome logged separately): assign, add_label, notify, schedule_action, set_task_status. Every action's shape is validated here, at write time.",
                "requestBody": { "required": true, "content": { "application/json": {
                    "schema": { "$ref": "#/components/schemas/Automation" } } } },
                "responses": { "200": { "description": "The stored rule" },
                               "422": { "description": "Unknown trigger, empty/oversized actions array, or a malformed action in it" } } },
            "get": { "tags": ["automation"], "summary": "List rules (?plan=&trigger=&enabled=; cap 200)",
                "responses": { "200": { "description": "Rules" } } } },
        "/api/automations/runs": get("automation", "What the automations actually did (?automation=&subject=&outcome=applied|skipped|failed; cap 200)"),
        "/api/automations/{pid}/enable": { "post": { "tags": ["automation"], "summary": "Switch a rule on",
            "responses": { "200": { "description": "The rule" } } } },
        "/api/automations/{pid}/disable": { "post": { "tags": ["automation"], "summary": "Switch a rule off, keeping it and its run history",
            "responses": { "200": { "description": "The rule" } } } },
        "/api/automations/{pid}": { "delete": { "tags": ["automation"], "summary": "Soft-delete a rule",
            "responses": { "204": { "description": "Deleted" } } } },
        // --- set and forget ----------------------------------------------
        "/api/scheduled-actions": {
            "post": { "tags": ["automation"],
                "summary": "Configure one deadline (notify | expire_review) in_days ahead, then forget it",
                "responses": { "200": { "description": "The queued action" },
                               "422": { "description": "Unknown action_kind, out-of-range in_days, or a notify with no recipient" } } },
            "get": { "tags": ["automation"], "summary": "The deadline queue, soonest first (?status=&subject=&overdue=; cap 200)",
                "responses": { "200": { "description": "Scheduled actions" } } } },
        "/api/scheduled-actions/sweep": { "post": { "tags": ["automation"],
            "summary": "Fire every action now due (claim-based, so a deadline fires exactly once; capped per sweep)",
            "responses": { "200": { "description": "Counts: fired, skipped_already_claimed, capped (more are due than one sweep takes)" } } } },
        "/api/automations/milestones/sweep": { "post": { "tags": ["automation"],
            "summary": "Fire every enabled milestone_due rule matching a milestone whose due date has arrived (FR-32; claim-based, so each rule/milestone pair fires exactly once, ever — not once per sweep)",
            "responses": { "200": { "description": "Counts: fired, already_claimed, capped" } } } },
        "/api/scheduled-actions/{pid}": { "delete": { "tags": ["automation"],
            "summary": "Cancel a pending deadline; an action that already fired cannot be cancelled",
            "responses": { "204": { "description": "Cancelled" },
                           "422": { "description": "Not pending" } } } },
        // --- data-driven prioritization + bird's-eye visibility ----------
        "/api/plans/{pid}/smart-score": derived("prioritization", "One plan's Smart Score with the full breakdown: per-component weight/raw/contribution, the components with no evidence, and the coverage those gaps leave. No evidence scores null, never zero"),
        "/api/prioritization": derived("prioritization", "Ranked queue, highest Smart Score first (?limit=&band=high|medium|low|unscored); unscored plans sort last rather than as zeros"),
        "/api/lifecycle": derived("prioritization", "Bird's-eye challenge funnel: live and stalled counts for every lifecycle phase, plus any items in an unknown phase"),
        "/api/plans/{pid}/lifecycle": derived("prioritization", "One plan's phase, its next gate, the readiness checklist with each blocker named, and its review consensus"),
    })
}

/// The executive-insight read paths (CEO / CFO / CTO derived views;
/// all ETag-conditional GETs with an `as_of` stamp).
fn insight_paths() -> Value {
    let get = |tag: &str, summary: &str| {
        json!({ "get": { "tags": [tag], "summary": summary,
            "responses": { "200": { "description": "Derived view (ETag-conditional; carries as_of)" },
                           "304": { "description": "Not modified" } } } })
    };
    json!({
        "/api/executive/health": get("executive", "CEO portfolio-health briefing: per-portfolio RAG rollup, overdue milestones, escalated risks, exposure, overrun currencies, staleness"),
        "/api/executive/decisions": get("executive", "Decision log: gate reviews, scenario commits, decided proposals, merges (newest first; ?limit=)"),
        "/api/executive/benefits": get("executive", "Benefits realization per portfolio: per-currency target vs realized (ratio only with a positive target) + non-financial status counts"),
        "/api/financials/variance": get("financials", "Budget variance (minor units, per currency, never merged) by collection, portfolio, and category"),
        "/api/financials/exposure": get("financials", "Per-currency estate exposure: planned / actual / remaining totals; deliberately no FX conversion"),
        "/api/technology/dependency-risk": get("technology", "Dependency lens: the ten items that most others depend on, cross-portfolio edges, edges with a RAG-red predecessor"),
        "/api/technology/radar": get("technology", "Technology radar from tech:<name>[:<ring>] tags; majority ring vote, ties break cautious"),
        "/api/executive/alignment": get("executive", "Strategic-alignment coverage: per-collection aligned/unaligned counts, unaligned spend per currency, ranked unaligned items"),
        "/api/technology/debt": get("technology", "Technical-debt register: risks categorized tech_debt, exposure-sorted, with status counts"),
        "/api/technology/flow": get("technology", "Delivery-flow metrics: milestone throughput per month + median lead time in calendar days (?months=, cap 24)"),
        "/api/scenarios/compare": get("executive", "Side-by-side scenario comparison (?a=&b=): live evaluations + per-currency planned deltas, exposure/alignment deltas"),
        "/api/board/pack": get("oversight", "Board pack (?from=&to=): window decisions, benefits realized, milestones completed, tranches released + as-of-now health"),
        "/api/board/investments": get("oversight", "Money-moving decisions: scenario commits, tranche releases, approved proposals (newest first, at most 100; truncated says that there are more)"),
        "/api/board/trends": get("oversight", "The latest stored estate snapshots (?limit=, default 100, at most 500), oldest first; truncated says older ones are left out; no interpolated history"),
        "/api/auditor/feed": { "get": { "tags": ["oversight"],
            "summary": "Audit feed for a collector (?after=&limit=): every audit row after an id, oldest first, none passed over; next_after is the place to keep. access=admin or audit=feed, a read-only token included",
            "description": "Read from audit_logs in the order of id. A page ends before an id that an open transaction may still fill (waiting: true), so that a row committed late is not passed over; a rolled-back id is skipped once no writer open at the time is left. Without finance access a row about a rate or a cost has its snapshot and digests withheld. The read is itself audited, unless its page holds only such records.",
            "responses": { "200": { "description": "A page: schema, rows, next_after, more, waiting (operations/audit-feed.md)" },
                           "403": { "description": "Neither access=admin nor audit=feed" },
                           "409": { "description": "feed_position_unknown: no audit row has this id yet, as after a restore" },
                           "422": { "description": "after is negative, or limit is not 1 to 1,000" } } } },
        "/api/auditor/trail": get("oversight", "Audit explorer (?actor=&action=&entity=&from=&to=&limit=): filtered rows + integrity stats. Without finance access a row about a rate or a cost says so in its snapshot (withheld) and has no digests"),
        "/api/auditor/findings": get("oversight", "Segregation-of-duties + hygiene findings over recorded audit actors"),
        "/api/auditor/evidence-pack": get("oversight", "Period evidence bundle (?from=&to=&format=json|csv): audit rows (at most 2000, oldest first) + decisions. truncated says that more rows exist; a CSV says it in its file name and in the x-report-truncated header. Rows about rates and costs are withheld as in the trail"),
        "/api/compliance/register": get("oversight", "Compliance risk register (category=compliance, exposure-sorted)"),
        "/api/compliance/findings": get("oversight", "Conformance findings (?review_days=): overdue-unreviewed items, ownerless escalations, overdue reviews, approver-less approvals"),
        "/api/risk/heatmap": get("oversight", "CRO heatmap: probability x impact cells, the ten top risks, posture, concentration, hygiene (ten reviews that are overdue, and how many there are), declared appetite + breaches"),
        "/api/security/register": get("oversight", "Security risk register + the no-security-risk-at-late-stage heuristic"),
        "/api/regulator/extract": get("oversight", "Deliberately coarse per-portfolio aggregates; ABAC mask obligation withholds names"),
        "/api/plans/{pid}/tasks": {
            "parameters": [{ "name": "pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } }],
            "get": { "tags": ["engineering"], "summary": "The item's live tasks + per-status board counts",
                "description": "Returns {tasks, counts, total, truncated, limit}. counts and total cover every task that matches (?component narrows), not just the page. A page is 2,000 tasks unless ?limit asks for fewer (at most 2,000; outside that a 422): a plan of 12,667 tasks otherwise made one ~400 KB response that took seconds. truncated says whether more follow, and then Link: rel=\"next\" names the next page, whose signed cursor reads the rest.",
                "parameters": [
                    { "name": "component", "in": "query", "required": false, "description": "a component pid, or unassigned", "schema": { "type": "string" } },
                    { "name": "limit", "in": "query", "required": false, "description": "page size, 1 to 2,000", "schema": { "type": "integer" } },
                    { "name": "cursor", "in": "query", "required": false, "description": "opaque, from the previous page's Link header", "schema": { "type": "string" } }],
                "responses": { "200": { "description": "Tasks, counts, total, truncated" }, "400": { "description": "A cursor past 10,000 tasks" }, "422": { "description": "A bad limit or cursor" } } },
            "post": { "tags": ["engineering"], "summary": "Create a task (default status todo; done on create stamps done_at)",
                "responses": { "200": { "description": "The task" }, "422": { "description": "Validation failure" } } }
        },
        "/api/plans/{pid}/tasks/{t_pid}": {
            "parameters": [
                { "name": "pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } },
                { "name": "t_pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } }],
            "get": { "tags": ["engineering"], "summary": "One task, optionally with its sub-resources embedded",
                "description": "Without include the answer is the bare task, as the list shows it. ?include=children,relations,transitions,raci,time_entries answers {task, included, omitted, truncated} instead, each set being the live rows its own route would return (at most 200; truncated names those that have more). A sub-resource whose module is off for the plan is omitted (reason module_disabled); transitions, raci and time_entries name people, so they are omitted for a caller who may not manage people (reason masked); an omitted name is listed, never silently missing. An unknown name is a 422 listing the allowed ones. A task of another plan, or a deleted one, is 404.",
                "parameters": [{ "name": "include", "in": "query", "required": false, "description": "comma-separated: children, relations, transitions, raci, time_entries", "schema": { "type": "string" } }],
                "responses": { "200": { "description": "The task, or {task, included, omitted, truncated}" }, "404": { "description": "Unknown plan or task" }, "422": { "description": "An unknown include" } } },
            "put": { "tags": ["engineering"], "summary": "Update task fields (status changes go through PATCH)", "description": "Replaces the fields it takes; one left out is cleared (flow_type is kept). The task list, a single task and the answers of create, update and move carry edit_tag, a digest of those fields (a plan read with ?include=tasks does not). Sent back as If-Match, a task whose fields changed since is refused with 412 and nothing is written; without If-Match the write goes ahead.", "responses": { "200": { "description": "The task" }, "412": { "description": "If-Match no longer names the task: read it again, then retry" }, "422": { "description": "Validation failure" } } },
            "patch": { "tags": ["engineering"], "summary": "Board move: {status, blocked_reason?}; stamps status_changed_at, first done stamps done_at. blocked_reason (waiting_on_person, external_dependency, awaiting_decision, awaiting_resource, other) is allowed only on a move into blocked and is recorded on the transition", "responses": { "200": { "description": "The task" }, "422": { "description": "Unknown status, or a blocked_reason outside the list or on a move to another status" } } },
            "delete": { "tags": ["engineering"], "summary": "Soft-delete the task", "responses": { "200": { "description": "Deleted" } } }
        },
        "/api/plans/{pid}/sprints": {
            "parameters": [{ "name": "pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } }],
            "get": { "tags": ["engineering"], "summary": "The item's sprints", "responses": { "200": { "description": "Sprints" } } },
            "post": { "tags": ["engineering"], "summary": "Create a time-boxed sprint", "responses": { "200": { "description": "The sprint" }, "422": { "description": "ends_on before starts_on" } } }
        },
        "/api/plans/{pid}/burndown": get("engineering", "Honest sprint burndown (?sprint=): remaining per day from real done_at stamps; no ideal line"),
        "/api/plans/{pid}/standup": get("engineering", "Last-24h digest: tasks created/moved, current blockers (audit-derived). truncated says that the plan had more than the 500 latest task events read out"),
        "/api/plans/{pid}/velocity": get("engineering", "Per-sprint completed counts + story-point sums (points are team-local; item-own trend only)"),
        "/api/plans/{pid}/sprints/{s_pid}/notes": {
            "get": { "tags": ["engineering"], "summary": "The sprint's retro/feedback notes", "responses": { "200": { "description": "Notes" } } },
            "post": { "tags": ["engineering"], "summary": "Add a note (went_well/improve/action/feedback)", "responses": { "200": { "description": "The note" }, "422": { "description": "Unknown category / blank body" } } }
        },
        "/api/plans/{pid}/sprints/{s_pid}/notes/{n_pid}/convert": { "post": { "tags": ["engineering"],
            "summary": "Convert an action/feedback note into a task (once)",
            "responses": { "200": { "description": "The note + created task" }, "422": { "description": "Not convertible / already converted" } } } },
        "/api/devops/events": { "post": { "tags": ["devops"],
            "summary": "Ingest a deploy/incident/recovery event (deploy needs environment; recovery references its incident)",
            "responses": { "200": { "description": "The stored event" }, "422": { "description": "Validation failure" } } } },
        "/api/devops/metrics": get("devops", "DORA-style metrics from ingested events only (?months=): deploys, incidents, MTTR over linked pairs, declared-cause change failure"),
        "/api/devops/releases": get("devops", "Release register: ingested deploy events, newest first (at most 200; truncated says that there are more)"),
        "/api/engineering/blocked": get("engineering", "Estate blocked-work aging (calendar days since entering blocked)"),
        "/api/engineering/moscow": get("engineering", "MoSCoW scope cut from moscow:<band> tags (untagged counted, never guessed)"),
        "/api/engineering/delivery-links": get("engineering", "External delivery-tracker identifiers per item + the untracked list"),
        "/api/engineering/milestone-calendar": get("engineering", "Estate milestone calendar (?kind=milestone|demo|release|checkpoint)"),
        "/api/board/snapshots": { "post": { "tags": ["oversight"],
            "summary": "Capture one estate snapshot now (portfolio counts, open exposure, per-currency money)",
            "responses": { "200": { "description": "The stored snapshot row" } } } },
    })
}

/// Shallow-merge the top-level keys of `src` into `dst`.
fn merge_object(dst: &mut Value, src: Value) {
    if let (Some(dst), Value::Object(src)) = (dst.as_object_mut(), src) {
        for (k, v) in src {
            dst.insert(k, v);
        }
    }
}

/// The CRUD + matching + merge paths over the single `/api/plans`
/// collection.
fn crud_paths() -> Value {
    json!({
            "/api/plans": {
                "get": {
                    "tags": ["plans"],
                    "summary": "List active plans (cap 100; ?parent= rolls up a plan children)",
                    "responses": { "200": { "description": "List of references",
                        "content": { "application/json": { "schema": { "type": "array", "items": { "$ref": "#/components/schemas/PlanRef" } } } } } }
                },
                "post": {
                    "tags": ["plans"],
                    "summary": "Create a plan",
                    "requestBody": { "required": true, "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Plan" } } } },
                    "responses": {
                        "200": { "description": "Created", "content": { "application/json": { "schema": { "$ref": "#/components/schemas/PlanRef" } } } },
                        "409": {
                            "description": "Likely visible duplicate plan(s) detected (FR-11a); RFC 9457 application/problem+json carrying error, code: \"duplicate_detected\", detail, and candidates. Pass ?force=true to create anyway.",
                            "content": {
                                "application/problem+json": {
                                    "schema": {
                                        "type": "object",
                                        "required": ["error", "code", "detail", "candidates"],
                                        "properties": {
                                            "type": { "type": "string" },
                                            "title": { "type": "string" },
                                            "status": { "type": "integer" },
                                            "error": { "type": "string", "enum": ["duplicate_detected"] },
                                            "code": { "type": "string", "enum": ["duplicate_detected"] },
                                            "detail": { "type": "string" },
                                            "candidates": {
                                                "type": "array",
                                                "items": {
                                                    "type": "object",
                                                    "required": ["pid", "name", "score", "confidence", "is_match"],
                                                    "properties": {
                                                        "pid": { "type": "string", "format": "uuid" },
                                                        "name": { "type": "string" },
                                                        "score": { "type": "number" },
                                                        "confidence": { "type": "string" },
                                                        "is_match": { "type": "boolean" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                        "422": { "description": "Validation failure: blank name, a containment cycle, or a malformed goal/identifier/parent_ref/in_language" },
                        "503": { "description": "Visibility lookup failed during duplicate checking; creation fails closed" }
                    }
                }
            },
            "/api/plans/search": {
                "get": {
                    "tags": ["plans"],
                    "summary": "Case-insensitive name search (Postgres ILIKE, cap 50)",
                    "parameters": [{ "name": "q", "in": "query", "required": true, "schema": { "type": "string" } }],
                    "responses": {
                        "200": { "description": "Matches", "content": { "application/json": { "schema": { "type": "array", "items": { "$ref": "#/components/schemas/PlanRef" } } } } },
                        "400": { "description": "Missing or blank `q`" }
                    }
                }
            },
            "/api/plans/match": {
                "post": {
                    "tags": ["matching"],
                    "summary": "Rank a query against an explicit candidate list (no persistence; kind does not gate matching)",
                    "requestBody": { "required": true, "content": { "application/json": { "schema": { "$ref": "#/components/schemas/MatchRequest" } } } },
                    "responses": { "200": { "description": "Ranked results (index + MatchResult)" },
                        "422": { "description": "More than 1000 candidates, or the query or a candidate is not a valid plan, by create's checks" } }
                }
            },
            "/api/plans/check-duplicates": {
                "post": {
                    "tags": ["matching"],
                    "summary": "Match a query against stored plans",
                    "description": "The search index names the plans that are nearest to the query, and the nearest 200 that the caller may read are scored.",
                    "requestBody": { "required": true, "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Plan" } } } },
                    "responses": { "200": { "description": "Scored matches",
                        "content": { "application/json": { "schema": { "type": "array", "items": { "$ref": "#/components/schemas/ScoredRef" } } } } },
                        "422": { "description": "The query is not a valid plan, by create's checks" } }
                }
            },
            "/api/plans/merge": {
                "post": {
                    "tags": ["matching"],
                    "summary": "Merge a confirmed duplicate into a surviving plan",
                    "requestBody": { "required": true, "content": { "application/json": { "schema": { "$ref": "#/components/schemas/MergeRequest" } } } },
                    "responses": {
                        "200": { "description": "The survivor's merged payload + the merged pids" },
                        "404": { "description": "main_pid or duplicate_pid not found" },
                        "409": { "description": "Other plans, the survivor among them, are linked to the duplicate or to its tasks, by a dependency or a precedes or blocks relation; those the caller may read are named, and nothing is changed" },
                        "422": { "description": "main_pid and duplicate_pid are equal, or the combined plan is not valid by create's checks (for example a list past its cap); nothing is changed" }
                    }
                }
            },
            "/api/plans/merges/recent": {
                "get": { "tags": ["matching"], "summary": "The newest 100 merge-history records", "responses": { "200": { "description": "Merge records" } } }
            }
    })
}

/// The auth / audit / events / single-record / metrics paths.
fn aux_paths() -> Value {
    json!({
            "/api/plans/whoami": {
                "get": {
                    "tags": ["auth"],
                    "summary": "Echo the verified claims of the bearer token",
                    "security": [{ "bearer": [] }],
                    "responses": {
                        "200": { "description": "Verified token claims" },
                        "401": { "description": "Missing or invalid bearer token" }
                    }
                }
            },
            "/api/plans/audit/recent": {
                "get": { "tags": ["audit"], "summary": "Recent audit-log entries", "description": "Newest first, at most 100. Rows about rates and costs are left out for a caller without finance access.", "responses": { "200": { "description": "Audit entries" } } }
            },
            "/api/plans/events/recent": {
                "get": { "tags": ["audit"], "summary": "The newest 100 events", "responses": { "200": { "description": "Events" } } }
            },
            "/api/plans/{pid}": {
                "parameters": [{ "name": "pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } }],
                "get": { "tags": ["plans"], "summary": "Fetch the stored plan",
                    "description": "Without include the response is the bare plan, unchanged, with an ETag to send back as If-Match when replacing it. With include (a comma list of milestones, risks, tasks, components, time_entries, budget_lines) the response is { plan, included, omitted, truncated }: the same live rows each sub-resource's own route returns (at most 200 each; truncated names those that have more), saving a request apiece. A sub-resource whose module is off for the plan is left out and listed in omitted with reason module_disabled; a masked read pulls nothing operational and lists every requested name as masked. An unknown name is 422 listing the allowed ones.",
                    "parameters": [{ "name": "include", "in": "query", "required": false, "description": "Comma-separated sub-resources to embed", "schema": { "type": "string" } }],
                    "responses": { "200": { "description": "Plan, or { plan, included, omitted, truncated } with include", "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Plan" } } } }, "404": { "description": "Not found" }, "422": { "description": "Unknown include name" } } },
                "put": { "tags": ["plans"], "summary": "Replace a plan's payload",
                    "description": "Replaces the whole plan. Send If-Match with the ETag of GET /api/plans/{pid} and a plan changed or moved since is refused with 412 and not written; without it the write goes ahead, over whatever was saved meanwhile.",
                    "requestBody": { "required": true, "content": { "application/json": { "schema": { "$ref": "#/components/schemas/Plan" } } } },
                    "responses": { "200": { "description": "Updated", "content": { "application/json": { "schema": { "$ref": "#/components/schemas/PlanRef" } } } }, "404": { "description": "Not found" }, "409": { "description": "Conflict: plan moved concurrently" }, "412": { "description": "If-Match names an older state of the plan" }, "422": { "description": "Validation failure" } } },
                "delete": { "tags": ["plans"], "summary": "Soft-delete a plan", "responses": { "200": { "description": "Deleted" }, "404": { "description": "Not found" }, "409": { "description": "Other plans are linked to this one or to its tasks, by a dependency or a precedes or blocks relation; those the caller may read are named" } } }
            },
            "/api/plans/{pid}/audit": {
                "parameters": [{ "name": "pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } }],
                "get": { "tags": ["audit"], "summary": "Audit trail for one plan", "description": "Rows about rates and costs are left out for a caller without finance access.", "responses": { "200": { "description": "Audit entries" } } }
            },
            "/metrics.prom": {
                "get": {
                    "tags": ["observability"],
                    "summary": "Prometheus metrics (text-exposition format)",
                    "description": "Process-wide metric registry rendered as text/plain; version=0.0.4. Mounted at the root (not under /api). Not public: under blanket auth enforcement it needs a bearer token like any other route, since it shows route and traffic shape. Configure your scraper with metrics_path: /metrics.prom and a bearer token.",
                    "responses": { "200": { "description": "Prometheus text exposition",
                        "content": { "text/plain": { "schema": { "type": "string" } } } } }
                }
            }
    })
}

/// The `components` object of the `OpenAPI` document.
pub(crate) fn components() -> Value {
    json!({
            "securitySchemes": {
                "bearer": { "type": "http", "scheme": "bearer", "bearerFormat": "PASETO",
                    "description": "Short-lived PASETO v4.public token from the authentication-service, verified offline against its published Ed25519 key." }
            },
            "schemas": {
                "PlanRef": { "type": "object", "required": ["pid", "name"], "properties": {
                    "pid": { "type": "string", "format": "uuid" }, "name": { "type": "string" } } },
                "ScoredRef": { "type": "object", "properties": {
                    "pid": { "type": "string" }, "name": { "type": "string" },
                    "score": { "type": "number", "format": "double" }, "confidence": { "type": "string" },
                    "is_match": { "type": "boolean" } } },
                "MatchRequest": { "type": "object", "required": ["query", "candidates"], "properties": {
                    "query": { "$ref": "#/components/schemas/Plan" },
                    "candidates": { "type": "array", "items": { "$ref": "#/components/schemas/Plan" } } } },
                "ReviewInvite": { "type": "object", "required": ["subject_kind", "subject_pid", "reviewer_ref"], "properties": {
                    "subject_kind": { "type": "string", "enum": ["idea", "proposal", "plan"] },
                    "subject_pid": { "type": "string", "format": "uuid" },
                    "reviewer_ref": { "type": "string", "description": "EntityRef URN: person:<uuid> / worker:<uuid> / organization:<uuid>" },
                    "reviewer_scope": { "type": "string", "enum": ["internal", "external"], "default": "internal" },
                    "expertise": { "type": "string", "nullable": true, "description": "Why this expert: the specialism the delegation is for" },
                    "due_on": { "type": "string", "format": "date", "nullable": true } } },
                "Automation": { "type": "object", "required": ["name", "trigger_kind", "actions"], "properties": {
                    "plan_pid": { "type": "string", "format": "uuid", "nullable": true, "description": "Scope to one plan's board; absent = every plan" },
                    "name": { "type": "string" },
                    "trigger_kind": { "type": "string", "enum": ["task_moved", "review_submitted", "plan_stage_changed", "plan_phase_changed"] },
                    "from_status": { "type": "string", "nullable": true, "description": "task_moved (a task status) or plan_phase_changed (a project phase) only; absent = any" },
                    "to_status": { "type": "string", "nullable": true, "description": "task_moved (a task status) or plan_phase_changed (a project phase) only; absent = any" },
                    "actions": { "type": "array", "minItems": 1, "maxItems": 20, "description": "Applied in declared order; each action's outcome is logged separately (FR-32)", "items": { "type": "object", "required": ["kind"], "properties": {
                        "kind": { "type": "string", "enum": ["assign", "add_label", "notify", "schedule_action", "set_task_status"] },
                        "value": { "type": "object", "description": "Action-specific: assign {assignee_ref}, add_label {label}, notify {recipient_ref, message?}, schedule_action {action_kind, in_days, recipient_ref?}, set_task_status {status}" } } } } } },
                "MergeRequest": { "type": "object", "required": ["main_pid", "duplicate_pid"], "properties": {
                    "main_pid": { "type": "string", "format": "uuid" },
                    "duplicate_pid": { "type": "string", "format": "uuid" },
                    "reason": { "type": "string", "nullable": true } } },
                "PlanIdentifier": { "type": "object", "required": ["scheme", "value"], "properties": {
                    "scheme": { "description": "Uri | Uuid | JiraProjectKey | AsanaGid | TrelloBoardId | MsProjectId | GitHubProjectId | LinearId | Code | LocalId | {Custom: string}" },
                    "value": { "type": "string", "description": "Must be non-blank." } } },
                "Plan": { "type": "object", "required": ["name"], "properties": {
                    "kind": { "type": "string", "enum": ["Portfolio", "Project", "Product", "Program", "Practice", "Process", "Purpose", "Pathway", "Proposal"], "nullable": true, "description": "Optional descriptive label; does not gate matching or fix a collection" },
                    "name": { "type": "string" },
                    "alternate_names": { "type": "array", "items": { "type": "string" } },
                    "code": { "type": "string", "nullable": true, "description": "Owner-scoped code, e.g. PROJ-2026" },
                    "owner_org_id": { "type": "string", "nullable": true, "description": "EntityRef organization:<id>" },
                    "owner_org_name": { "type": "string", "nullable": true },
                    "lead_ref": { "type": "string", "nullable": true, "description": "EntityRef person:<id> | worker:<id>" },
                    "parent_ref": { "type": "string", "nullable": true, "description": "Parent plan pid (the containment link; any plan may contain any other; UUID)" },
                    "status": { "type": "string", "nullable": true, "description": "Proposed | Active | OnHold | Completed | Cancelled | {Custom: string}" },
                    "phase": { "type": "string", "enum": ["Initiating", "Planning", "Executing", "Controlling", "Closing"], "nullable": true, "description": "Change it with PUT /api/plans/{pid}/phase; an edit of an existing plan ignores a different or missing value" },
                    "goals": { "type": "array", "items": { "type": "object", "properties": { "title": { "type": "string" }, "description": { "type": "string", "nullable": true }, "target_date": { "type": "string", "nullable": true }, "status": { "type": "string", "nullable": true } } } },
                    "start_date": { "type": "string", "nullable": true, "description": "ISO-8601 YYYY / YYYY-MM / YYYY-MM-DD" },
                    "target_date": { "type": "string", "nullable": true },
                    "keywords": { "type": "array", "items": { "type": "string" } },
                    "tags": { "type": "array", "items": { "type": "string" } },
                    "identifiers": { "type": "array", "items": { "$ref": "#/components/schemas/PlanIdentifier" } },
                    "same_as": { "type": "array", "items": { "type": "string" } },
                    "in_language": { "type": "string", "nullable": true, "description": "BCP-47 language tag" },
                    "relationships": { "type": "array", "items": { "type": "object", "properties": { "relation": { "type": "string" }, "plan_id": { "type": "string" } } } } } }
            }
    })
}

/// The time-based-analysis paths (`spec/time-based-analysis.md` §10).
///
/// Read-only by design. Transitions are written by the existing
/// `POST /api/plans/{pid}/tasks` and `PATCH .../{t_pid}` calls, so the
/// measurement is a by-product of moving the card rather than another
/// thing to keep up to date — and there is deliberately no edit or
/// delete, because an editable flow log measures whatever the editor
/// wanted.
fn tba_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    let task = json!({
        "name": "t_pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/flow-classes": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "The status → VSM category map in force, and the vocabularies behind it",
                "description": "`todo` is inventory waste rather than merely not-started: work bought and not yet used, aging while it waits. An unclassified status falls back to unnecessary_non_value_adding, so adding a board column cannot silently improve the flow efficiency. Override with PROJECT_PORTFOLIO_MANAGEMENT_FLOW_CLASSES; an unparsable or unknown-category override falls back whole rather than half-applying.",
                "responses": { "200": { "description": "The classification in force" } }
            }
        },
        "/api/plans/{pid}/tasks/{t_pid}/transitions": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "The append-only status-transition log for one task",
                "description": "Read-only: there is no edit or delete route. Correcting history means moving the card, which is itself recorded. `backfilled` marks a transition synthesized by the migration rather than observed. The oldest 5,000 are given; truncated says that there are more.",
                "parameters": [plan, task],
                "responses": { "200": { "description": "Transitions in time order" },
                               "404": { "description": "Unknown plan or task" } }
            }
        },
        "/api/plans/{pid}/tasks/{t_pid}/time-analysis": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Per-task time-based analysis",
                "description": "Cycle time is what the team controls (first started → finished); lead time is what the requester waits (created → finished). They are different numbers and the difference is the backlog dwell — quoting the first as delivery time is the commonest misreport in flow measurement, so both are always returned. flow_efficiency is work over cycle time; by_status and by_category partition the lead time, so no time is lost. The oldest 5,000 transitions are read; truncated says that there are more, and then the figures stop short.",
                "parameters": [plan, task],
                "responses": { "200": { "description": "Analysis" },
                               "404": { "description": "Unknown plan or task" } }
            }
        },
    })
}

/// The **plan-level** time-based-analysis paths
/// (`spec/time-based-analysis.md` §10.2).
fn tba_plan_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    let sprint = json!({
        "name": "sprint", "in": "query",
        "schema": { "type": "string", "format": "uuid" }
    });
    let plan_for_cfd = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/time-analysis": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Plan-level flow: cycle/lead distributions, flow efficiency, first-pass yield, and the service level expectation",
                "description": "Percentiles are nearest-rank, so every one is an observed item. The SLE — 'p% of items finish within N calendar days' — is derived from the plan's own history and is refused below a minimum sample rather than computed from noise. Throughput is reported beside rolled_first_pass_yield: throughput rising while yield falls is not going faster, it is shipping work back to yourself.",
                "parameters": [
                    plan,
                    { "name": "sle_percentile", "in": "query", "schema": { "type": "number", "default": 0.85, "minimum": 0, "maximum": 1 } },
                    { "name": "target_days", "in": "query", "schema": { "type": "number" }, "description": "Score an existing commitment instead of, or as well as, the derived expectation" },
                    sprint
                ],
                "responses": {
                    "200": { "description": "Plan analysis. `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "sle_percentile outside [0,1], a non-positive target_days, or a malformed sprint" }
                }
            }
        },
        "/api/plans/{pid}/constraints": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Ranked constraints: where the plan's time goes",
                "description": "Disclosed-rule findings ordered by recoverable time. Deliberately not a composite score, and deliberately never per-person — flow is a property of the system, and measuring individuals on card movement destroys the data it depends on.",
                "parameters": [plan, sprint],
                "responses": { "200": { "description": "Findings. `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                               "404": { "description": "Unknown plan" } }
            }
        },
        "/api/plans/{pid}/aging-wip": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Open items ranked by age against the plan's service level expectation",
                "description": "The only view here about work that can still be helped: cycle time, throughput and WIP are all history, while an item's age is a fact about today. Items with no expectation to compare against are listed with a null ratio rather than dropped.",
                "parameters": [
                    plan,
                    { "name": "sle_percentile", "in": "query", "schema": { "type": "number", "default": 0.85 } },
                    sprint
                ],
                "responses": { "200": { "description": "Aging work in progress. `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                               "404": { "description": "Unknown plan" } }
            }
        },
        "/api/plans/{pid}/cumulative-flow": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "The board's composition sampled daily — the cumulative flow diagram",
                "description": "Every status band is present at every sample, including at zero, so a stacked chart never has to decide whether a missing band means zero. A task does not appear before it was created, and one whose history predates its first recorded transition reads as `todo` rather than vanishing and reappearing mid-chart. The vertical gap between the total and the done band is work in progress, and its width is approximately the cycle time — Little's Law read straight off the chart. Served here rather than assembled in the browser because it needs every task's whole history at once.",
                "parameters": [
                    plan_for_cfd,
                    { "name": "days", "in": "query", "description": "The window in calendar days", "schema": { "type": "integer", "default": 60, "minimum": 1, "maximum": 365 } }
                ],
                "responses": {
                    "200": { "description": "Daily samples. `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "days out of range" }
                }
            }
        },
        "/api/plans/{pid}/flow": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Queueing-theory flow: arrival rate, throughput, utilization, WIP, and Little's Law",
                "description": "Little's Law κ = λτ used as a consistency check on observed figures, not as a forecast — it assumes arrivals and departures balance over the window. Column occupancy against the configured WIP limits is reported alongside, because lowering a cap shortens cycle time without anyone working faster.",
                "parameters": [
                    plan,
                    { "name": "window_days", "in": "query", "schema": { "type": "integer", "default": 90, "minimum": 1, "maximum": 3650 } }
                ],
                "responses": {
                    "200": { "description": "Flow analysis. `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "Window out of range" }
                }
            }
        }
    })
}

/// The cross-plan rollup path (`spec/time-based-analysis.md` §15
/// TBA-9; the `attrition` key is TBA-12).
fn tba_rollup_paths() -> Value {
    let plan_for_rollup = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/rollup": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Flow across a plan and everything it contains",
                "description": "The combined figures are the **union of every task under this plan**, not an average of the children's ratios — averaging would weight a five-task plan equally with a five-hundred-task one. The per-plan table is returned alongside and, for a portfolio, is usually the more useful half: a rollup mixes boards whose teams mean different things by `in_progress`, so which child differs is a firmer finding than the combined number. The walk is bounded by depth and node caps and reports `truncated` when one fires; `revisits` is non-zero when containment is not a tree, which the write path should have refused. The `attrition` key names each step from the root plan down to the finished/work-in-progress/not-started split, so the combined figures' denominator is explained inside the response rather than left for the caller to reconstruct from `tree`/`combined` by hand.",
                "parameters": [
                    plan_for_rollup,
                    { "name": "depth", "in": "query", "schema": { "type": "integer", "default": 32, "minimum": 1, "maximum": 32 } }
                ],
                "responses": {
                    "200": { "description": "Combined figures, the walked tree, the per-plan comparison, and the attrition record explaining the denominator. In each row of by_plan, `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "depth out of range" }
                }
            }
        }
    })
}

/// The Monte-Carlo forecasting path (`spec/time-based-analysis.md` §15
/// TBA-11), its own function because the description carries the two
/// things a reader gets wrong: the input is throughput, not cycle time,
/// and the conservative percentile flips between its two answers.
fn tba_forecast_paths() -> Value {
    let plan_for_forecast = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/forecast": {
            "get": {
                "tags": ["time-based-analysis"],
                "summary": "Monte-Carlo delivery forecast: how long for N items, and how many in N periods",
                "description": "Samples the plan's own **throughput** history — how many items it actually finished per period — not its cycle-time distribution. Cycle time answers a question about one item (that is the service level expectation); using it for a batch assumes items are worked one at a time, which for a team running several in parallel is pessimistic by roughly that factor. Both directions are returned together because quoting one without the other is how a forecast gets misread, and the percentile direction reverses between them: for `how long` the higher percentile is conservative, for `how many` it is the lower one (`at_least_items` is the 15th percentile, not the 85th). Sampling is with replacement and the seed is fixed unless supplied, so the same question gives the same answer — a forecast that moves on every reload is not one anybody will act on.",
                "parameters": [
                    plan_for_forecast,
                    { "name": "items", "in": "query", "schema": { "type": "integer" }, "description": "Batch size; defaults to the plan's open items" },
                    { "name": "periods", "in": "query", "schema": { "type": "integer", "default": 4 }, "description": "Horizon for the how-many forecast" },
                    { "name": "history_periods", "in": "query", "schema": { "type": "integer", "default": 12, "minimum": 1, "maximum": 260 } },
                    { "name": "period_days", "in": "query", "schema": { "type": "integer", "default": 7, "minimum": 1, "maximum": 90 } },
                    { "name": "trials", "in": "query", "schema": { "type": "integer", "default": 10_000, "minimum": 1, "maximum": 100_000 } },
                    { "name": "seed", "in": "query", "schema": { "type": "integer", "format": "uint64", "minimum": 0 } }
                ],
                "responses": {
                    "200": { "description": "Both forecasts, each carrying a `reason` instead of a figure when the history is too thin to forecast from. `board` says how many tasks the plan has and how many were read: at most 1000 unfinished and the 1000 last finished; truncated when some were left out." },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "A parameter outside its range" }
                }
            }
        }
    })
}

/// The Total Project Control paths (entity spec §9.2c / FR-37).
fn tpc_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/tpc": {
            "post": {
                "tags": ["total-project-control"],
                "summary": "Record a TPC observation (EMV, cost estimate to complete, DIPP)",
                "description": "Money in minor units, ratios in basis points — no float touches a currency figure. A negative expected monetary value is accepted deliberately: a project can be worth less than nothing to finish, and refusing to record that would hide the one case the metric exists to expose. A negative cost estimate to complete is refused.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Recorded" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "Bad currency, or a negative cost estimate to complete" }
                }
            },
            "get": {
                "tags": ["total-project-control"],
                "summary": "TPC observation history, newest first",
                "parameters": [plan],
                "responses": { "200": { "description": "Observations" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/plans/{pid}/tpc/report": {
            "get": {
                "tags": ["total-project-control"],
                "summary": "DIPP, the progress index, and the stored-versus-computed divergence",
                "description": "DIPP = EMV / CEC asks whether the value still to come is worth the money still to spend; sunk cost appears nowhere in it. A cost estimate to complete of zero reports null with a reason, never infinity. A plan with no observation reports unmeasured, never a zero.",
                "parameters": [plan],
                "responses": { "200": { "description": "Derived report" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/tpc": {
            "get": {
                "tags": ["total-project-control"],
                "summary": "Portfolio triage ranked by DIPP descending, within one currency",
                "description": "Plans recorded in another currency and plans whose DIPP is undefined are excluded and reported, rather than sorted last as though measured and bad. This service never converts currency. Each plan is ranked once, on its newest observation; at most scanned_cap plans are read, the most recently observed first, and truncated is true when any was left out.",
                "parameters": [
                    { "name": "currency", "in": "query", "required": true, "description": "A three-letter ISO 4217 code, for example EUR, JPY or GBP. No currency is built in: omitting it is a 422.", "schema": { "type": "string" } }
                ],
                "responses": { "200": { "description": "Ranked triage" } }
            }
        }
    })
}

/// The phased budget baseline and EAC/ETC forecast paths (T-28b, spec
/// `13-tasks.md`).
fn financials_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/budget-baselines": {
            "post": {
                "tags": ["financials"],
                "summary": "Approve a new budget-baseline version: planned cost per period, in one currency",
                "description": "Frozen at approval, append-only — a baseline is never edited; a re-baseline is a new row at version + 1. The first baseline needs no reason; every one after it does, the same distinction a backward phase move already draws between a plan's first phase and a later regression.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Approved: pid and version" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "Bad currency, no periods, a period ending before it starts, a negative planned_minor, periods whose total is too large, or a re-baseline (version > 1) with no reason" }
                }
            },
            "get": {
                "tags": ["financials"],
                "summary": "Every baseline version for this plan, newest first, with its periods",
                "description": "The predecessor is preserved, never overwritten — an older forecast that named its baseline version stays reproducible from that version.",
                "parameters": [plan],
                "responses": { "200": { "description": "Baseline versions" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/plans/{pid}/financials/forecast": {
            "get": {
                "tags": ["financials"],
                "summary": "Estimate at completion: EAC = actual cost (AC) + estimate to complete (ETC)",
                "description": "ETC prefers the plan's latest TPC cost-estimate-to-complete where recorded; failing that, the baseline's own not-yet-elapsed periods, summed — and the response names which source it used. A plan without a baseline and without a TPC observation reports null with no_currency_signal, unchanged by this endpoint existing. Where the latest baseline's periods total more than the service can hold and no cost-to-complete gives the estimate, absent is unreadable_baseline and the estimate is null. Actual cost recorded in a different currency than the forecast's own is disclosed and never merged in: excluded_other_currencies lists it by currency, and excluded_other_currency_minor is that amount where there is one other currency, 0 where there is none and null where there are more, because they have no sum. This task does not build a finance connector — actuals still arrive by hand or by a future bulk import.",
                "parameters": [plan],
                "responses": { "200": { "description": "The forecast" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/financials/forecast": {
            "get": {
                "tags": ["financials"],
                "summary": "The EAC/ETC forecast rolled over parent_ref from a root plan, one row per currency (?plan=&depth=)",
                "description": "Reuses the same bounded, cycle-safe containment walk GET /plans/{pid}/rollup already uses, so a depth/node cap or a revisit is disclosed the same way. Currencies are never merged — a subtree spanning two currencies reports two rows, never one sum. A walked plan with neither a baseline nor a TPC observation is counted under no_currency_signal rather than silently missing from the total, and one whose baseline cannot be totalled under unreadable_baseline.",
                "parameters": [
                    { "name": "plan", "in": "query", "required": true, "schema": { "type": "string", "format": "uuid" } },
                    { "name": "depth", "in": "query", "schema": { "type": "integer", "default": 32, "minimum": 1, "maximum": 32 } }
                ],
                "responses": { "200": { "description": "The per-currency rollup" }, "404": { "description": "Unknown plan" }, "422": { "description": "depth out of range" } }
            }
        }
    })
}

/// The members of a JSON object, or none for any other value.
fn into_object(value: Value) -> serde_json::Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    }
}

/// The Controlling-process paths (entity spec §9.2c / FR-38, FR-39).
/// Split across two functions purely to stay under clippy's
/// `too_many_lines`; the two `Value::Object`s are merged here.
fn control_paths() -> Value {
    // Both are `json!({ … })` objects, so neither reads as empty.
    let mut merged = into_object(control_register_paths());
    merged.extend(into_object(control_action_paths()));
    Value::Object(merged)
}

/// `OpenAPI` path items for the per-plan control register (collection and listing routes under `/api/plans/{pid}/controls`).
fn control_register_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/controls": {
            "post": {
                "tags": ["controls"],
                "summary": "Register a control: standard, timing, source, cadence",
                "description": "The timing decides what a failing control may do: feedforward may block a write, concurrent may warn and escalate but never silently undo the operator's action, feedback may only record. A control naming a metric this service does not produce is refused here rather than left registered — a check nobody can evaluate is indistinguishable from one that passes.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Registered, with the response its timing permits" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "Unknown metric, bad timing or comparator, or a within-control with no tolerance" }
                }
            },
            "get": {
                "tags": ["controls"],
                "summary": "The control register for one plan",
                "parameters": [plan],
                "responses": { "200": { "description": "Controls" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/plans/{pid}/controls/register-standard": {
            "post": {
                "tags": ["controls"],
                "summary": "Opt this plan into the four controls this service already knows how to evaluate but registers for no plan automatically (PRO-P33)",
                "description": "gate_readiness (feedforward, fixed at 100%), work_in_progress (concurrent, caller-supplied limit), cycle_time_p85 (concurrent, caller-supplied SLE calendar days), and budget_variance (feedback, defaults to a 10% tolerance). Opt-in and per-plan, never automatic: a feedforward control's whole design intent is to be able to block a write once something enforces that, so silently registering one on every plan would be an unrequested behavioural change. work_in_progress_limit and cycle_time_p85_days have no default (both are plan-specific; inventing one would be the exact risk this endpoint exists to avoid) and are required. Idempotent per metric: one already registered and enabled is reported already_registered rather than duplicated. Retrospectives are deliberately not included — no metric exists for 'a retrospective happened' and this endpoint does not invent one.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Per-metric outcome: registered (with pid) or already_registered" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "work_in_progress_limit or cycle_time_p85_days missing/non-positive, or a negative budget_variance_tolerance_bps" }
                }
            }
        }
    })
}

/// `OpenAPI` path items for actions on a single control, under `/api/controls/{pid}`.
fn control_action_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/controls/{pid}": {
            "delete": {
                "tags": ["controls"],
                "summary": "Withdraw a control",
                "description": "Soft-delete. The readings stay: they are the history of what was measured, and withdrawing a control does not unmeasure the past.",
                "parameters": [plan],
                "responses": { "204": { "description": "Withdrawn" }, "404": { "description": "Unknown control" } }
            }
        },
        "/api/controls/{pid}/readings": {
            "post": {
                "tags": ["controls"],
                "summary": "Measure and compare in one step",
                "description": "The verdict is derived at write from the standard in force, so a reading can never disagree with the standard it was taken against. A reading with no value is unmeasured — a third verdict, never a pass — and is excluded from pass rates rather than counted as either half.",
                "parameters": [plan],
                "responses": { "200": { "description": "Reading with verdict and gap" }, "404": { "description": "Unknown control" } }
            },
            "get": {
                "tags": ["controls"],
                "summary": "Readings for one control, newest first",
                "description": "Append-only: correcting a reading means recording another one, because a control history that can be rewritten measures whatever the editor wanted.",
                "parameters": [plan],
                "responses": { "200": { "description": "Readings" }, "404": { "description": "Unknown control" } }
            }
        },
        "/api/readings/{pid}/actions": {
            "post": {
                "tags": ["controls"],
                "summary": "Record what a failing reading provoked",
                "description": "The fourth step of the Controlling process. An action of kind accept also stamps the reading as explicitly accepted, which is what stops it being reported as unanswered.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Action recorded" },
                    "404": { "description": "Unknown reading" },
                    "409": { "description": "Kind accept, and the reading is already accepted: the first acceptance stands" },
                    "422": { "description": "Bad kind, or a missing description" }
                }
            }
        },
        "/api/actions/{pid}/convert": {
            "post": {
                "tags": ["controls"],
                "summary": "Convert a control action into a task (default) or, with ?to=issue, an issue on its own plan",
                "description": "Actions convert into the work stores that already exist rather than becoming a fifth one. Created into the workflow-initial state of the control's own plan, carrying the action's description as the task title. With ?to=issue it raises an issue in the issues register instead (kind concern, severity med, owner and due date from the action, the description as title and in the text) and records converted_issue_pid. An action converts once, to one or the other.",
                "parameters": [plan, { "name": "to", "in": "query", "required": false, "schema": { "type": "string", "enum": ["task", "issue"], "default": "task" } }],
                "responses": {
                    "200": { "description": "Converted; body carries the new task_pid (or issue_pid)" },
                    "404": { "description": "Unknown action" },
                    "422": { "description": "Already converted, already closed, or to is not task or issue" }
                }
            }
        },
        "/api/plans/{pid}/controls/coverage": {
            "get": {
                "tags": ["controls"],
                "summary": "What is not being controlled on one plan",
                "description": "Controls that have never produced a reading, controls whose cadence has lapsed, unanswered failures, and the count per timing with every timing present even at zero — an empty cell is a finding, not a row to omit.",
                "parameters": [plan],
                "responses": { "200": { "description": "Coverage" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/controls/coverage": {
            "get": {
                "tags": ["controls"],
                "summary": "Portfolio-wide control coverage, naming plans with no controls at all",
                "responses": { "200": { "description": "Coverage" } }
            }
        }
    })
}

/// The project-phase paths (entity spec §9.2b / FR-30).
fn phase_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/phase": {
            "put": {
                "tags": ["phase"],
                "summary": "Advance one step, or move back with a stated reason",
                "description": "Advancement is one step at a time and a skip is refused, naming the phase that would have been jumped. A backward move is permitted but must carry a reason: re-planning is normal, an unexplained regression is not. The phase never gates an operational write — tasks may be created in initiating and issues raised in closing, because refusing writes on that basis teaches operators to misreport the phase. An unrecognized token is refused, never coerced to a default. START CONTROL (EX-8): for a plan of kind Program, moving into executing is refused with 422 start_refused when the limit on programmes in active delivery is full (PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT; paused and stopped programmes do not count) or the constraint pool (the drum) is short of supply in a month of the next six; the problem's errors member carries the reasons as codes with their numbers (refusals: reason limit_reached with in_delivery and limit, or constraint_pool_over with pool and months) and queue_position, the same shapes GET /api/plans/{pid}/start-check gives; the programme joins the queue (GET /api/start-queue) and starts when asked again with room, or at once with start_override_reason (10 or more characters), which is recorded and audited. GET /api/plans/{pid}/start-check shows what a start would meet without moving anything.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "New phase, and the next one available" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "A skipped phase, a silent regression, no change, or an unknown token" }
                }
            }
        },
        "/api/plans/{pid}/phase-history": {
            "get": {
                "tags": ["phase"],
                "summary": "Transitions and time spent in each phase",
                "description": "The log is append-only — there is no edit or delete route, because a phase history that can be rewritten cannot support a duration claim. Every phase is reported even at zero, and a phase entered more than once reports its visit count: two visits of 50 and one of 100 are different stories that the total alone would hide.",
                "parameters": [plan],
                "responses": { "200": { "description": "History and durations" }, "404": { "description": "Unknown plan" } }
            }
        }
    })
}

/// The Flow Distribution path (entity spec §9.2b / FR-31).
fn distribution_paths() -> Value {
    json!({
        "/api/plans/{pid}/flow-distribution": {
            "get": {
                "tags": ["flow-distribution"],
                "summary": "The feature / defect / risk / debt mix of completed work",
                "description": "The fifth Flow Framework metric, and the only one not already computed under time-based-analysis vocabulary — Flow Time, Velocity, Efficiency and Load are served by /api/plans/{pid}/time-analysis and /flow, and are deliberately not republished here under Flow-Framework names. Work with no declared type is reported as unclassified and counted separately, never folded into feature, because absorbing it would flatter the share a reader is most likely to act on. An intended mix is reported against only when a deployment declares one: absent that, the mix is reported without judgement, since an unlabelled target is how a measurement becomes a quota. The latest 5,000 tasks done in the window and as many closed risks are read of each plan; truncated says that there is more, or that a rollup left plans out.",
                "parameters": [
                    { "name": "pid", "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } },
                    { "name": "window_days", "in": "query", "schema": { "type": "integer", "default": 90, "minimum": 1, "maximum": 3650 } },
                    { "name": "rollup", "in": "query", "schema": { "type": "boolean", "default": false } },
                    { "name": "depth", "in": "query", "schema": { "type": "integer" } }
                ],
                "responses": { "200": { "description": "The mix" }, "404": { "description": "Unknown plan" } }
            }
        }
    })
}

/// The OKR-engine paths (entity spec §9.2b / FR-27).
fn okr_paths() -> Value {
    let id = |name: &str| {
        json!({ "name": name, "in": "path", "required": true,
                "schema": { "type": "string", "format": "uuid" } })
    };
    json!({
        "/api/objectives/{pid}/key-results": {
            "post": {
                "tags": ["okr"],
                "summary": "Declare a key result on an objective",
                "description": "Key results hang off an objective, which has a pid, a period and weighted plan alignment — not off a plan's goals[], whose entries carry no identifier and would be orphaned by any reordering. current_value starts at the baseline, so a key result running from 100 defects to 0 reads 0% on the day it is created rather than complete. A maintain key result needs a tolerance band, a currency-valued one must name its currency, and one whose start equals its target is refused: it has no distance to travel and could never report progress. So is an increase whose target is below its start, or a decrease whose target is above it; one stored before that rule is unmeasurable, wrong_way.",
                "parameters": [id("pid")],
                "responses": {
                    "200": { "description": "Declared" },
                    "404": { "description": "Unknown objective" },
                    "422": { "description": "Unmeasurable: no range, a target on the wrong side of the start, no tolerance, or no currency" }
                }
            },
            "get": {
                "tags": ["okr"],
                "summary": "Key results with derived progress, and the reason where absent",
                "parameters": [id("pid")],
                "responses": { "200": { "description": "Key results" }, "404": { "description": "Unknown objective" } }
            }
        },
        "/api/key-results/{pid}/check-ins": {
            "post": {
                "tags": ["okr"],
                "summary": "Record an observation",
                "description": "Advances current_value and never start_value: progress measured from a moving baseline is not progress, so there is no path here that touches it. Confidence is recorded and never blended into any score — a self-report and a measurement are different kinds of evidence, and averaging them would make the measured half unfalsifiable.",
                "parameters": [id("pid")],
                "responses": {
                    "200": { "description": "Recorded, with recomputed progress" },
                    "404": { "description": "Unknown key result" },
                    "422": { "description": "Confidence out of range" }
                }
            },
            "get": {
                "tags": ["okr"],
                "summary": "Check-ins, newest first",
                "parameters": [id("pid")],
                "responses": { "200": { "description": "Check-ins" }, "404": { "description": "Unknown key result" } }
            }
        },
        "/api/plans/{pid}/okr": {
            "get": {
                "tags": ["okr"],
                "summary": "The plan's alignment-weighted OKR score",
                "description": "Weighted by the existing objective_links weight rather than a second notion of importance. An objective with no measurable key result reports unmeasured and is excluded from both halves of the mean — it must neither drag the plan down nor silently lift it — and is reported rather than hidden. Every score is derived on read, so recording a check-in corrects every figure resting on it.",
                "parameters": [id("pid")],
                "responses": { "200": { "description": "Score and the objectives behind it" }, "404": { "description": "Unknown plan" } }
            }
        }
    })
}

/// The custom-workflow paths (entity spec §9.2b / FR-26).
fn workflow_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/workflows": {
            "post": {
                "tags": ["workflow"],
                "summary": "Register a state vocabulary for a plan's tasks or issues",
                "description": "Every state must declare a category (todo, active, waiting, done): the board, the burndown and every flow figure are computed from what a state means, not its name, so a state without one is refused by name here and by the schema too. A plan-scoped workflow is never the deployment default — default means the fallback when a plan has none. A transition may name roles; a move restricted to roles is refused 403 (naming them, and writing no transition row) for a caller whose token role attribute holds none of them, while a transition with no roles stays open to anyone.",
                "responses": {
                    "200": { "description": "Registered" },
                    "404": { "description": "plan_pid names no live plan" },
                    "422": { "description": "applies_to not task or issue, a blank or over-long name, a state without a recognized category, or a workflow that fails validation" }
                }
            },
            "get": {
                "tags": ["workflow"],
                "summary": "Every registered workflow",
                "responses": { "200": { "description": "Workflows" } }
            }
        },
        "/api/workflows/{pid}": {
            "delete": {
                "tags": ["workflow"],
                "summary": "Withdraw a workflow",
                "description": "Refused while any live task sits in a state only this workflow declares: withdrawing it would leave that work in a state no vocabulary explains — exactly the uncategorized-state problem the category column exists to prevent.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Withdrawn (soft-delete)" },
                    "404": { "description": "Unknown workflow" },
                    "422": { "description": "Live work sits in a state only this workflow declares" }
                }
            }
        },
        "/api/plans/{pid}/workflow": {
            "get": {
                "tags": ["workflow"],
                "summary": "The vocabulary actually in force, and where it came from",
                "description": "Resolution order: the plan's own workflow if it has one, else the deployment default, else the built-in vocabulary — never none, which is what keeps every existing board working with nothing configured. The source is named because 'why can I not move this card' is answered by which vocabulary is in force, not by the vocabulary alone.",
                "parameters": [
                    plan,
                    { "name": "applies_to", "in": "query",
                      "schema": { "type": "string", "enum": ["task", "issue"], "default": "task" } }
                ],
                "responses": {
                    "200": { "description": "Derived view (ETag-conditional)" },
                    "304": { "description": "Not modified" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "applies_to not task or issue" }
                }
            }
        }
    })
}

/// The recorded-effort and utilization paths (entity spec §9.2c /
/// FR-28, FR-35; `agents/share/time-based-analysis.md` §7.1).
fn effort_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/time-entries": {
            "post": {
                "tags": ["effort"],
                "summary": "Record effort against a plan (and optionally one task)",
                "description": "actor_ref is a person: or worker: URN, never a raw name. Minutes are capped at 1440 — a single day cannot hold more, so anything above is a typo or a fabrication, and either way it is not effort.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Recorded" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "actor_ref not a person:/worker: URN, or minutes outside 1..=1440" }
                }
            },
            "get": {
                "tags": ["effort"],
                "summary": "The plan's time entries, newest first (at most 5,000; the header x-list-truncated: true says that there are more)",
                "parameters": [plan],
                "responses": { "200": { "description": "Entries" }, "404": { "description": "Unknown plan" } }
            }
        },
        "/api/plans/{pid}/effort": {
            "get": {
                "tags": ["effort"],
                "summary": "Effort roll-ups per plan, per task and per assignee — every figure labelled asserted",
                "description": "Recorded effort is what people said they spent, not an observation, so the roll-up says asserted rather than presenting it as measurement. The per-assignee table returns in stable actor order and is deliberately not sorted by size — a size-ranked effort table is a league table.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Derived view (ETag-conditional; carries as_of)" },
                    "304": { "description": "Not modified" },
                    "404": { "description": "Unknown plan" }
                }
            }
        },
        "/api/working-time": {
            "post": {
                "tags": ["effort"],
                "summary": "Declare the capacity basis: minutes per day and business days per week",
                "description": "The denominator every utilization figure divides by. Declared, not inferred — a capacity basis reverse-engineered from effort entries would make 100% true by construction. One declaration is in force per scope: scope_ref absent is the organization's default, and `plan:<pid>` is one plan's own, read for that plan before the default. Declaring again for a scope replaces what it had.",
                "responses": {
                    "200": { "description": "Declared" },
                    "404": { "description": "scope_ref names a plan that does not exist or that the caller cannot read" },
                    "422": { "description": "minutes_per_day outside 1..=1440, working_days_per_week outside 1..=7, or a scope_ref that is not plan:<pid>" }
                }
            }
        },
        "/api/non-working": {
            "post": {
                "tags": ["effort"],
                "summary": "Record leave, holiday, study leave or non-project duty",
                "description": "This is what stops somebody on leave reporting 0% utilization, which would read as measured idleness. The working days of the period that fall in the window asked for are deducted from the person's denominator, and a person entirely absent still appears in the utilization view — precisely so the answer is 'on leave' rather than a silent absence.",
                "responses": {
                    "200": { "description": "Recorded" },
                    "422": { "description": "kind not leave, holiday, study_leave or non_project_duty, or ends_on precedes starts_on" }
                }
            }
        },
        "/api/capacity/utilization": {
            "get": {
                "tags": ["effort"],
                "summary": "Recorded effort against declared capacity, by plan, team or person",
                "description": "A team or plan figure over fewer than PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE people (default 5) is withheld as small_group, and a figure on less than PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES of declared capacity (default 2400) is suppressed; `suppression` in the answer names the two values used. Both are deployment settings, not legal thresholds (WW-1.6). Per-person utilization is served under the five stated obligations (time-based-analysis §7.1): each figure ships beside its numerator, its denominator and the non-working deduction that produced the denominator; the per-person view returns in stable actor order, never sorted by utilization; a person under the suppression floor is withheld rather than reported on noise; and utilization near or above 100% is a warning about the queue, not an achievement. No per-person cycle time, throughput or flow efficiency is served here or derivable from what it returns — that refusal was narrowed, not repealed. The window is window_days days, the last of them today. An absence takes off declared capacity × its working days in the window ÷ the window's working days, each day once; working days are those of the plan's own calendar with plan_pid, else the deployment's working week. With plan_pid the plan's own declared working time is read before the organization's. At most 5,000 time entries (and 5,000 non-working periods) are read; truncated is true when there were more.",
                "parameters": [
                    { "name": "by", "in": "query",
                      "schema": { "type": "string", "enum": ["plan", "team", "person"], "default": "team" } },
                    { "name": "window_days", "in": "query",
                      "schema": { "type": "integer", "default": 28, "minimum": 1, "maximum": 366 } },
                    { "name": "plan_pid", "in": "query",
                      "schema": { "type": "string", "format": "uuid" } }
                ],
                "responses": {
                    "200": { "description": "Derived view (ETag-conditional)" },
                    "304": { "description": "Not modified" },
                    "422": { "description": "by is not plan, team or person" }
                }
            }
        }
    })
}

/// The sprint-ceremony and commitment paths (entity spec §9.2b /
/// FR-29).
fn ceremony_paths() -> Value {
    let sprint = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/sprints/{pid}/ceremonies": {
            "post": {
                "tags": ["ceremony"],
                "summary": "Hold a ceremony: planning, daily, review or retrospective",
                "description": "A second planning or review on the same sprint is refused — that is a re-plan, which is a new sprint. Dailies and retrospectives may repeat.",
                "parameters": [sprint],
                "responses": {
                    "200": { "description": "Held" },
                    "404": { "description": "Unknown sprint" },
                    "422": { "description": "Unknown kind, or a second planning/review on the same sprint" }
                }
            },
            "get": {
                "tags": ["ceremony"],
                "summary": "The sprint's ceremonies, with per-kind counts and the retrospective notes",
                "description": "Every kind is reported even at zero — a sprint that never held a retrospective is a finding, not a missing row.",
                "parameters": [sprint],
                "responses": { "200": { "description": "Ceremonies" }, "404": { "description": "Unknown sprint" } }
            }
        },
        "/api/sprints/{pid}/commit": {
            "post": {
                "tags": ["ceremony"],
                "summary": "Snapshot the committed task set — once",
                "description": "Refuses a second call: a rewritable commitment is not a commitment, and a sprint that grew by half would otherwise look like one that was always that size. A sprint with no tasks has nothing to commit.",
                "parameters": [sprint],
                "responses": {
                    "200": { "description": "The count committed" },
                    "404": { "description": "Unknown sprint" },
                    "422": { "description": "Already committed, or no tasks" }
                }
            }
        },
        "/api/sprints/{pid}/commitment": {
            "get": {
                "tags": ["ceremony"],
                "summary": "The committed set beside the current one, so a scope change reads as a change",
                "description": "Tasks added or removed after commitment are named, not just counted — 'what was added' is the question. Sprint velocity and burndown are sprint-scoped and count-based; the Flow Framework metrics are item-scoped and time-based. Neither is derived from the other.",
                "parameters": [sprint],
                "responses": {
                    "200": { "description": "Derived view (ETag-conditional)" },
                    "304": { "description": "Not modified" },
                    "404": { "description": "Unknown sprint" }
                }
            }
        }
    })
}

/// The realized-gains and strategic-performance paths (entity spec
/// §9.2c / FR-33, FR-34, FR-36).
fn value_paths() -> Value {
    let plan = json!({
        "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" }
    });
    json!({
        "/api/plans/{pid}/business-case": {
            "post": {
                "tags": ["value"],
                "summary": "Record a promised business-case target",
                "description": "approved_at is stamped here and has no update path: it is the Time-to-Value clock start, and a clock start that can move is not a measurement.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Recorded" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "source not charter or gate_review, or a blank metric" }
                }
            }
        },
        "/api/plans/{pid}/value-points": {
            "post": {
                "tags": ["value"],
                "summary": "Record observed value",
                "description": "A second first-measurable point is refused: the Time-to-Value clock stops once.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Recorded" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "A second first-measurable value point" }
                }
            }
        },
        "/api/plans/{pid}/adoption": {
            "post": {
                "tags": ["value"],
                "summary": "Record an adoption snapshot",
                "description": "A zero or negative target is refused here rather than divided at read, and the definition of 'active user' is required and stored beside the rate — it is the term most easily redefined between two readings.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Recorded" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "Non-positive target_users or window_days, negative active_users, or a blank definition" }
                }
            }
        },
        "/api/plans/{pid}/satisfaction": {
            "post": {
                "tags": ["value"],
                "summary": "Record a satisfaction response (NPS or CSAT)",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Recorded" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "instrument not nps or csat, score outside 0..=10, or an unknown respondent_role" }
                }
            }
        },
        "/api/plans/{pid}/value-realization": {
            "get": {
                "tags": ["value"],
                "summary": "The realized-gains view: transformation ROI, Time-to-Value, adoption, performance to business case",
                "description": "Every figure is derived on read, so recording a value point corrects every number resting on it. Investment is actual cost, not planned — ROI on money not yet spent is a forecast, and this view reports what happened. Only value points with a currency are money; the others are counted in points_not_money and are in no figure. When the value and the cost are not all in one currency, the ROI and both its inputs are null with mixed_currency rather than silently adding pounds to euros. With no value point in money the ROI and realized_minor are null with unrealized; investment_minor is still given. Absent evidence reports null with a reason and sorts last, never 0: a plan with no value points has not failed to deliver — it has not been measured, and those are different findings. The earliest 5,000 value points are read; truncated says that there are more, and then the figures stop short.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Derived view (ETag-conditional; carries as_of)" },
                    "304": { "description": "Not modified" },
                    "404": { "description": "Unknown plan" }
                }
            }
        },
        "/api/plans/{pid}/performance": {
            "get": {
                "tags": ["value"],
                "summary": "The strategic-performance view: stakeholder NPS, schedule and financial indices",
                "description": "SPI and CPI need a phased budget baseline this service does not yet hold, so they are reported as unmeasured with the reason — rather than omitted (which would look like nothing to say) or defaulted to 1.0 (which would say 'exactly on plan'). The newest 5,000 survey answers are read; stakeholder.truncated says that there are more.",
                "parameters": [plan],
                "responses": {
                    "200": { "description": "Derived view (ETag-conditional; carries as_of)" },
                    "304": { "description": "Not modified" },
                    "404": { "description": "Unknown plan" }
                }
            }
        }
    })
}

/// Strategy canvases (LT-1): templates, canvases, items, and promotion of
/// an item into an idea, risk or objective.
fn canvas_paths() -> Value {
    let pid = json!({ "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" } });
    let item = json!({ "name": "item_pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" } });
    json!({
        "/api/canvas-templates": {
            "get": {
                "tags": ["canvas"],
                "summary": "Every built-in canvas template and its ordered boxes",
                "description": "Lean, Business Model, SWOT, empathy map, logic model, risk and goal. A template is only a list of boxes, so a new canvas type is a code change to that list, never a migration. The risk and goal box sets are this service's own design.",
                "responses": { "200": { "description": "Templates" } }
            }
        },
        "/api/canvases": {
            "post": {
                "tags": ["canvas"],
                "summary": "Create a canvas from a template",
                "description": "Optionally scoped to a plan (plan_pid); without one it is a free-standing, pre-proposal canvas.",
                "responses": {
                    "200": { "description": "Created ({ pid })" },
                    "404": { "description": "plan_pid names no live plan" },
                    "422": { "description": "Unknown template, or a blank or over-long title" }
                }
            },
            "get": {
                "tags": ["canvas"],
                "summary": "Live canvases, optionally by plan and template",
                "parameters": [
                    { "name": "plan", "in": "query", "schema": { "type": "string", "format": "uuid" } },
                    { "name": "template", "in": "query", "schema": { "type": "string" } }
                ],
                "responses": { "200": { "description": "Canvases" }, "422": { "description": "plan is not a UUID" } }
            }
        },
        "/api/canvases/{pid}": {
            "get": {
                "tags": ["canvas"],
                "summary": "A canvas with every box of its template, and its items",
                "description": "Every box is reported, empty ones at count 0: an empty box is itself the finding on a canvas, so it never silently disappears.",
                "parameters": [pid],
                "responses": { "200": { "description": "canvas, boxes (with counts), items" }, "404": { "description": "Unknown or deleted canvas" } }
            },
            "delete": {
                "tags": ["canvas"],
                "summary": "Soft-delete a canvas and its items, atomically",
                "parameters": [pid],
                "responses": { "200": { "description": "Deleted" }, "404": { "description": "Unknown canvas" } }
            }
        },
        "/api/canvases/{pid}/items": {
            "post": {
                "tags": ["canvas"],
                "summary": "Add an item to a box",
                "description": "The box must belong to the canvas's template, the body is capped, and a canvas holds a bounded number of items.",
                "parameters": [pid],
                "responses": {
                    "200": { "description": "Added ({ pid })" },
                    "404": { "description": "Unknown canvas" },
                    "422": { "description": "Unknown box for this template, a blank or over-long body, a malformed owner_ref, or the canvas is full" }
                }
            }
        },
        "/api/canvases/{pid}/items/{item_pid}": {
            "put": {
                "tags": ["canvas"],
                "summary": "Edit or move an item",
                "description": "Every field is optional. An item is addressable only through its own canvas; another canvas's item is a 404.",
                "parameters": [pid, item],
                "responses": { "200": { "description": "Updated item" }, "404": { "description": "Unknown canvas or item" }, "422": { "description": "Invalid box, body, owner_ref or position" } }
            },
            "delete": {
                "tags": ["canvas"],
                "summary": "Soft-delete one item",
                "parameters": [pid, item],
                "responses": { "200": { "description": "Deleted" }, "404": { "description": "Unknown canvas or item" } }
            }
        },
        "/api/canvases/{pid}/items/{item_pid}/promote": {
            "post": {
                "tags": ["canvas"],
                "summary": "Promote an item to an idea, a risk or an objective",
                "description": "One transaction: the target row, the item's back-link and two audit rows commit together or not at all, and the target's audit row names its source item. Never repeatable: a second promotion is 409. A risk needs a plan-scoped canvas, and probability and impact (1-5) must be supplied; they are never defaulted.",
                "parameters": [pid, item],
                "responses": {
                    "200": { "description": "Promoted ({ kind, pid })" },
                    "404": { "description": "Unknown canvas or item" },
                    "409": { "description": "Already promoted" },
                    "422": { "description": "Unknown target, an item with no text, or a risk without a plan or without probability and impact" }
                }
            }
        }
    })
}

/// Comments and reactions (LT-4).
fn discussion_paths() -> Value {
    let pid = json!({ "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" } });
    let subject = json!([
        { "name": "subject_kind", "in": "query", "required": true,
          "schema": { "type": "string", "enum": crate::discussion::SUBJECT_KINDS } },
        { "name": "subject_pid", "in": "query", "required": true,
          "schema": { "type": "string", "format": "uuid" } }
    ]);
    json!({
        "/api/comments": {
            "post": {
                "tags": ["discussion"],
                "summary": "Comment on a plan, task, risk, proposal, idea, canvas item, budget line, scenario or document version",
                "description": "Notifies the subject's owner and every earlier commenter, never the author, each exactly once. A subject owned by a plan applies that plan's record-level read check, so a thread never reveals a plan its reader could not GET.",
                "responses": {
                    "200": { "description": "Added ({ pid })" },
                    "403": { "description": "The owning plan is not readable by this caller" },
                    "404": { "description": "The subject does not exist" },
                    "422": { "description": "Unknown subject_kind, or a blank or over-long body" }
                }
            },
            "get": {
                "tags": ["discussion"],
                "summary": "A subject's live thread, oldest first",
                "parameters": subject,
                "responses": { "200": { "description": "Comments" }, "403": { "description": "Owning plan not readable" }, "404": { "description": "Unknown subject" } }
            }
        },
        "/api/comments/{pid}": {
            "put": {
                "tags": ["discussion"],
                "summary": "Edit a comment (author only)",
                "description": "The previous body is kept in the same transaction, so a discussion cannot be silently rewritten.",
                "parameters": [pid],
                "responses": { "200": { "description": "Updated comment" }, "403": { "description": "Not the author" }, "404": { "description": "Unknown or deleted comment" }, "422": { "description": "Blank or over-long body" } }
            },
            "delete": {
                "tags": ["discussion"],
                "summary": "Soft-delete a comment (author only)",
                "parameters": [pid],
                "responses": { "200": { "description": "Deleted" }, "403": { "description": "Not the author" }, "404": { "description": "Unknown comment" } }
            }
        },
        "/api/comments/{pid}/history": {
            "get": {
                "tags": ["discussion"],
                "summary": "A comment's previous bodies, oldest first",
                "parameters": [pid],
                "responses": { "200": { "description": "Edit history" }, "403": { "description": "Owning plan not readable" }, "404": { "description": "Unknown comment" } }
            }
        },
        "/api/reactions": {
            "post": {
                "tags": ["discussion"],
                "summary": "React to a subject (idempotent)",
                "description": "One reaction per (subject, user, kind). A repeat is 200 with created false and writes nothing. The kinds are a small closed set: thumbs_up, heart, celebrate, eyes, question.",
                "responses": { "200": { "description": "{ created: bool }" }, "404": { "description": "Unknown subject" }, "422": { "description": "Unknown subject_kind or reaction kind" } }
            },
            "get": {
                "tags": ["discussion"],
                "summary": "Reaction counts per kind and the caller's own",
                "description": "Every kind is reported, zero included, so a client can render a stable bar.",
                "parameters": subject,
                "responses": { "200": { "description": "{ counts, mine }" }, "404": { "description": "Unknown subject" } }
            },
            "delete": {
                "tags": ["discussion"],
                "summary": "Remove the caller's own reaction (idempotent)",
                "parameters": [
                    { "name": "subject_kind", "in": "query", "required": true, "schema": { "type": "string" } },
                    { "name": "subject_pid", "in": "query", "required": true, "schema": { "type": "string", "format": "uuid" } },
                    { "name": "kind", "in": "query", "required": true, "schema": { "type": "string" } }
                ],
                "responses": { "200": { "description": "Removed (or already absent)" }, "422": { "description": "Unknown kind" } }
            }
        }
    })
}

/// The caller's own views: "My work" (LT-3), notification preferences and
/// the inbox (PL-5). All require a bearer token.
fn personal_paths() -> Value {
    let tz = json!({ "name": "tz", "in": "query", "required": true,
        "description": "An IANA zone such as Asia/Kolkata, America/Sao_Paulo or Africa/Lagos. Fixed offsets and abbreviations are refused: they cannot follow daylight saving.",
        "schema": { "type": "string" } });
    json!({
        "/api/me/tasks": {
            "get": {
                "tags": ["me"],
                "summary": "The caller's open tasks by due date, in the caller's own zone",
                "description": "Five buckets, always all present: overdue, today, this_week (the next six calendar days), later, undated. An undated task is a finding, never treated as due. 'Today' is the caller's local date in tz, so one due date can be today in one zone and overdue in another at the same instant. Tasks in plans the caller cannot read are omitted and counted in omitted_unreadable. A token whose sub is not a UUID cannot be matched to assignments and gets empty buckets with reason sub_not_addressable. Each task also carries schedule (SC-10): its own critical-path total_float in business days with critical and late flags, or null with schedule_reason when there is no schedule data (never a zero); only the caller's own tasks' figures are read, none about anyone else's.",
                "security": [{ "bearer": [] }],
                "parameters": [
                    tz,
                    { "name": "as_of", "in": "query",
                      "description": "Evaluate as of this RFC 3339 instant instead of now.",
                      "schema": { "type": "string", "format": "date-time" } }
                ],
                "responses": {
                    "200": { "description": "tz, as_of, today, buckets, counts, total, omitted_unreadable, truncated, reason" },
                    "401": { "description": "Missing or invalid bearer token" },
                    "422": { "description": "Missing, unknown, fixed-offset or abbreviated tz, or a malformed as_of" }
                }
            }
        },
        "/api/me/notification-prefs": {
            "put": {
                "tags": ["me"],
                "summary": "Set one notification choice (kind x channel)",
                "description": "Switch a kind off, or set it to a daily digest. No choice means the default: everything on, instant, in-app. Refused for a sign-in identity that is not a UUID, because its preference could never take effect.",
                "security": [{ "bearer": [] }],
                "responses": { "200": { "description": "The stored choice" }, "401": { "description": "Missing or invalid bearer token" }, "422": { "description": "Unknown kind, channel or digest, or an identity that cannot be addressed" } }
            },
            "get": {
                "tags": ["me"],
                "summary": "The caller's own choices, what can be chosen, and the default",
                "description": "Never returns another user's preferences.",
                "security": [{ "bearer": [] }],
                "responses": { "200": { "description": "prefs, known_kinds, channels, digests, default" }, "401": { "description": "Missing or invalid bearer token" } }
            },
            "delete": {
                "tags": ["me"],
                "summary": "Restore the default for one kind (idempotent)",
                "security": [{ "bearer": [] }],
                "parameters": [
                    { "name": "kind", "in": "query", "required": true, "schema": { "type": "string" } },
                    { "name": "channel", "in": "query", "schema": { "type": "string", "default": "in_app" } }
                ],
                "responses": { "200": { "description": "Reset" }, "401": { "description": "Missing or invalid bearer token" }, "422": { "description": "Unknown kind or channel" } }
            }
        },
        "/api/me/inbox": {
            "get": {
                "tags": ["me"],
                "summary": "The caller's notifications with their digest choices applied",
                "description": "A kind set to daily collapses into one line per (subject, local day in tz) that lists every notification it stands for in pids; nothing is dropped or delayed. unread_count counts individual notifications, not lines. The newest 500 are read; truncated says that there are older ones.",
                "security": [{ "bearer": [] }],
                "parameters": [
                    tz,
                    { "name": "unread", "in": "query", "schema": { "type": "boolean" } }
                ],
                "responses": { "200": { "description": "tz, items, unread_count, truncated" }, "401": { "description": "Missing or invalid bearer token" }, "422": { "description": "Invalid tz, or an identity that cannot be addressed" } }
            }
        }
    })
}

/// Per-plan feature modules (RM-7).
fn module_paths() -> Value {
    let pid = json!({ "name": "pid", "in": "path", "required": true,
        "schema": { "type": "string", "format": "uuid" } });
    json!({
        "/api/plans/{pid}/modules": {
            "get": {
                "tags": ["modules"],
                "summary": "Which feature modules this plan exposes, and where that came from",
                "description": "source is plan when someone chose a set for this plan, default otherwise. A plan nobody configured gets the deployment default, which is every module unless PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_MODULES narrows it, so existing plans behave exactly as before. Each available module lists the plan-scoped path segments it owns.",
                "parameters": [pid],
                "responses": { "200": { "description": "plan_pid, source, modules, available, default, personal_preset" }, "404": { "description": "Unknown plan" } }
            },
            "put": {
                "tags": ["modules"],
                "summary": "Set the plan's modules, apply the personal preset, or reset to the default",
                "description": "Send exactly one of modules (a list), preset (personal: tasks and time only) or reset (true). Disabling a module hides its plan-scoped routes with 404 module_disabled; it never deletes data, so re-enabling restores everything written while it was on. Only plan-scoped paths are gated: portfolio-wide views read across plans and are unaffected. Every change is audited with the before and after sets.",
                "parameters": [pid],
                "responses": {
                    "200": { "description": "The new view" },
                    "404": { "description": "Unknown plan" },
                    "422": { "description": "Not exactly one of modules / preset / reset, an unknown module, or an unknown preset" }
                }
            }
        }
    })
}

/// Deployment settings an administrator changes at run time.
fn settings_paths() -> Value {
    json!({
        "/api/settings/today-time-zone": {
            "get": {
                "tags": ["settings"],
                "summary": "The time zone that defines \"today\" for portfolio-wide views",
                "description": "Returns time_zone (an IANA name), source (default until an administrator sets one, then admin), who set it and when, the current UTC instant and the date it gives in that zone. The default is UTC, so a deployment nobody configured behaves as it always did. A personal view still takes its own ?tz=. Each service instance re-reads the stored value every minute.",
                "responses": { "200": { "description": "time_zone, source, updated_by, updated_at, now_utc, today" } }
            },
            "put": {
                "tags": ["settings"],
                "summary": "Set the time zone that defines \"today\" (administrator)",
                "description": "Body { time_zone }, an IANA name such as Asia/Kolkata, America/Sao_Paulo or Pacific/Auckland. Fixed offsets and abbreviations are refused because they cannot follow daylight saving. It changes which calendar day a portfolio-wide default or overdue test means; it never moves a stored date or instant. Audited with the before and after.",
                "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object", "required": ["time_zone"], "properties": { "time_zone": { "type": "string" } } } } } },
                "responses": {
                    "200": { "description": "The new view, as GET" },
                    "403": { "description": "Not an administrator" },
                    "422": { "description": "Not an IANA time zone" }
                }
            },
            "delete": {
                "tags": ["settings"],
                "summary": "Go back to the default (UTC) (administrator)",
                "description": "Removes the stored zone. Audited.",
                "responses": { "200": { "description": "The new view, as GET" }, "403": { "description": "Not an administrator" } }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pins the document's basic shape and the core schemas.
    #[test]
    fn spec_is_wellformed() {
        let s = spec();
        assert_eq!(s["openapi"], "3.0.3");
        assert!(s["paths"]["/api/plans"]["post"].is_object());
        assert!(s["paths"]["/api/plans/check-duplicates"]["post"].is_object());
        assert!(s["components"]["schemas"]["Plan"]["properties"]["name"].is_object());
        assert!(s["components"]["schemas"]["Plan"]["properties"]["kind"].is_object());
        assert!(s["components"]["schemas"]["PlanIdentifier"]["properties"]["value"].is_object());
    }

    /// Pins the time-based-analysis surface, including the two
    /// statements the API makes about itself that a client needs: that
    /// cycle and lead time are different numbers, and that the log is
    /// append-only.
    #[test]
    fn spec_documents_the_time_based_analysis_surface() {
        let s = spec();
        let paths = &s["paths"];
        for path in [
            "/api/flow-classes",
            "/api/plans/{pid}/tasks/{t_pid}/transitions",
            "/api/plans/{pid}/tasks/{t_pid}/time-analysis",
            "/api/plans/{pid}/time-analysis",
            "/api/plans/{pid}/constraints",
            "/api/plans/{pid}/aging-wip",
            "/api/plans/{pid}/flow",
            "/api/plans/{pid}/cumulative-flow",
            "/api/plans/{pid}/forecast",
            "/api/plans/{pid}/rollup",
        ] {
            assert!(paths[path]["get"].is_object(), "{path} is undocumented");
        }
        let task_analysis =
            paths["/api/plans/{pid}/tasks/{t_pid}/time-analysis"]["get"]["description"]
                .as_str()
                .unwrap_or_default();
        assert!(
            task_analysis.contains("different numbers"),
            "the cycle-versus-lead distinction must be stated, not assumed"
        );
        let log = paths["/api/plans/{pid}/tasks/{t_pid}/transitions"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            log.contains("no edit or delete"),
            "the append-only property must be documented: it is what makes the \
             figures trustworthy"
        );
        // Every path here is a GET; a write route would mean the log had
        // gained an editing surface.
        for (path, item) in paths.as_object().expect("paths") {
            if path.contains("time-analysis") || path.contains("transitions") {
                assert!(
                    item.as_object().expect("item").keys().all(|m| m == "get"),
                    "{path} must be read-only"
                );
            }
        }
    }

    /// The forecast endpoint must document the two things a reader
    /// gets wrong: that it samples throughput rather than cycle time,
    /// and that the conservative percentile flips between its two
    /// answers.
    #[test]
    fn the_forecast_documents_its_input_and_its_percentile_direction() {
        let s = spec();
        let description = s["paths"]["/api/plans/{pid}/forecast"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            description.contains("throughput"),
            "the input must be named: {description}"
        );
        assert!(
            description.contains("15th percentile"),
            "the reversed direction must be stated, not left to the reader"
        );
    }

    /// Pins that the seven core CRUD + matching operations are documented.
    #[test]
    fn spec_documents_core_endpoints() {
        let s = spec();
        let paths = &s["paths"];
        assert!(paths["/api/plans"]["get"].is_object());
        assert!(paths["/api/plans"]["post"].is_object());
        assert!(paths["/api/plans/match"]["post"].is_object());
        assert!(paths["/api/plans/check-duplicates"]["post"].is_object());
        assert!(paths["/api/plans/{pid}"]["get"].is_object());
        assert!(paths["/api/plans/{pid}"]["put"].is_object());
        assert!(paths["/api/plans/{pid}"]["delete"].is_object());
    }

    /// Pins that the audit + event-stream endpoints are documented.
    #[test]
    fn spec_documents_audit_and_event_endpoints() {
        let s = spec();
        let paths = &s["paths"];
        assert!(paths["/api/plans/audit/recent"]["get"].is_object());
        assert!(paths["/api/plans/events/recent"]["get"].is_object());
        assert!(paths["/api/plans/{pid}/audit"]["get"].is_object());
    }

    /// Pins that the name-search endpoint is documented with its `q` param.
    #[test]
    fn spec_documents_search_endpoint() {
        let s = spec();
        let op = &s["paths"]["/api/plans/search"]["get"];
        assert!(op.is_object());
        assert_eq!(op["parameters"][0]["name"], "q");
    }

    /// Pins the merge endpoints + `MergeRequest` schema.
    #[test]
    fn spec_documents_merge_endpoints() {
        let s = spec();
        assert!(s["paths"]["/api/plans/merge"]["post"].is_object());
        assert!(s["paths"]["/api/plans/merges/recent"]["get"].is_object());
        assert!(s["components"]["schemas"]["MergeRequest"]["properties"]["main_pid"].is_object());
    }

    /// Pins the Prometheus `/metrics.prom` endpoint under the root path.
    #[test]
    fn spec_documents_metrics_endpoint() {
        let s = spec();
        let op = &s["paths"]["/metrics.prom"]["get"];
        assert!(op.is_object());
        assert!(op["responses"]["200"]["content"]["text/plain"].is_object());
    }

    /// Pins that the capability endpoints are documented.
    #[test]
    fn spec_documents_capability_endpoints() {
        let s = spec();
        let paths = &s["paths"];
        for path in [
            "/api/reviews",
            "/api/reviews/consensus",
            "/api/assignees/workload",
            "/api/notifications",
            "/api/automations",
            "/api/automations/runs",
            "/api/scheduled-actions",
            "/api/scheduled-actions/sweep",
            "/api/automations/milestones/sweep",
            "/api/prioritization",
            "/api/lifecycle",
            "/api/plans/{pid}/smart-score",
            "/api/plans/{pid}/lifecycle",
        ] {
            assert!(paths[path].is_object(), "{path} is undocumented");
        }
        assert!(paths["/api/reviews"]["post"].is_object());
        assert!(paths["/api/automations"]["post"].is_object());
        assert!(
            s["components"]["schemas"]["ReviewInvite"]["properties"]["reviewer_scope"].is_object()
        );
        assert!(s["components"]["schemas"]["Automation"]["properties"]["trigger_kind"].is_object());
    }

    /// Pins that `/whoami` carries a bearer security requirement.
    #[test]
    fn spec_documents_whoami_with_bearer_security() {
        let s = spec();
        assert!(s["paths"]["/api/plans/whoami"]["get"]["security"][0]["bearer"].is_array());
        assert_eq!(
            s["components"]["securitySchemes"]["bearer"]["scheme"],
            "bearer"
        );
    }

    /// Every Total Project Control and Controlling-process route is
    /// documented, and the two properties a reader must not have to
    /// guess at are stated rather than implied: that DIPP excludes sunk
    /// cost, and that the timing decides what a failing control may do.
    #[test]
    fn spec_documents_the_tpc_and_control_surface() {
        let s = spec();
        let paths = &s["paths"];
        for (path, method) in [
            ("/api/plans/{pid}/tpc", "post"),
            ("/api/plans/{pid}/tpc", "get"),
            ("/api/plans/{pid}/tpc/report", "get"),
            ("/api/tpc", "get"),
            ("/api/plans/{pid}/controls", "post"),
            ("/api/plans/{pid}/controls", "get"),
            ("/api/controls/{pid}", "delete"),
            ("/api/controls/{pid}/readings", "post"),
            ("/api/controls/{pid}/readings", "get"),
            ("/api/readings/{pid}/actions", "post"),
            ("/api/actions/{pid}/convert", "post"),
            ("/api/plans/{pid}/controls/coverage", "get"),
            ("/api/controls/coverage", "get"),
        ] {
            assert!(
                paths[path][method].is_object(),
                "{method} {path} is undocumented"
            );
        }

        let report = paths["/api/plans/{pid}/tpc/report"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            report.contains("sunk cost"),
            "DIPP's whole point is that sunk cost appears nowhere; say so"
        );
        assert!(
            report.contains("never infinity"),
            "a zero cost estimate to complete must document its null, not leave a sentinel implied"
        );

        let register = paths["/api/plans/{pid}/controls"]["post"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            register.contains("feedforward") && register.contains("feedback"),
            "the timing decides what a failing control may do: state it"
        );

        let reading = paths["/api/controls/{pid}/readings"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            reading.contains("Append-only"),
            "the append-only property is what makes a control history trustworthy"
        );
    }

    /// The phase surface is documented, and the two properties a reader
    /// must not have to guess are stated: that the log is append-only,
    /// and that the phase does not gate operational writes.
    #[test]
    fn spec_documents_the_phase_surface() {
        let s = spec();
        let paths = &s["paths"];
        assert!(paths["/api/plans/{pid}/phase"]["put"].is_object());
        assert!(paths["/api/plans/{pid}/phase-history"]["get"].is_object());

        let set = paths["/api/plans/{pid}/phase"]["put"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            set.contains("never gates an operational write"),
            "a reader must not have to discover that phase does not block work"
        );
        assert!(
            set.contains("must carry a reason"),
            "the regression rule is the non-obvious half of the contract"
        );

        let history = paths["/api/plans/{pid}/phase-history"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            history.contains("append-only"),
            "the append-only property is what makes a duration claim trustworthy"
        );
    }

    /// Flow Distribution is documented, and says both of the things a
    /// reader would otherwise have to discover: that unclassified work
    /// is counted separately, and that the other four Flow Framework
    /// metrics are not republished here under new names.
    #[test]
    fn spec_documents_flow_distribution() {
        let s = spec();
        let d = s["paths"]["/api/plans/{pid}/flow-distribution"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(!d.is_empty(), "flow-distribution is undocumented");
        assert!(
            d.contains("never folded into feature"),
            "the unclassified rule is the one that keeps the mix honest"
        );
        assert!(
            d.contains("not republished here"),
            "say that the other four metrics live elsewhere, or they get built twice"
        );
    }

    /// The OKR surface is documented, and states the two rules a reader
    /// would otherwise have to discover: the baseline never moves, and
    /// an unmeasured objective is excluded rather than scored zero.
    #[test]
    fn spec_documents_the_okr_surface() {
        let s = spec();
        let paths = &s["paths"];
        for (path, method) in [
            ("/api/objectives/{pid}/key-results", "post"),
            ("/api/objectives/{pid}/key-results", "get"),
            ("/api/key-results/{pid}/check-ins", "post"),
            ("/api/key-results/{pid}/check-ins", "get"),
            ("/api/plans/{pid}/okr", "get"),
        ] {
            assert!(
                paths[path][method].is_object(),
                "{method} {path} is undocumented"
            );
        }

        let check_in = paths["/api/key-results/{pid}/check-ins"]["post"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            check_in.contains("never start_value"),
            "the immutable baseline is the rule most worth stating"
        );
        assert!(
            check_in.contains("never blended"),
            "confidence not entering the score must be documented, not assumed"
        );

        let plan = paths["/api/plans/{pid}/okr"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            plan.contains("excluded from both halves"),
            "an unmeasured objective is neither a drag nor a lift; say so"
        );
    }

    /// The workflow, effort/utilization, ceremony and value surfaces are
    /// documented, and each states the rule a reader would otherwise
    /// have to discover: every state declares a category, per-person
    /// flow figures are refused, the commitment is written once, and
    /// absent evidence is null with a reason.
    #[test]
    fn spec_documents_the_workflow_effort_ceremony_value_surfaces() {
        let s = spec();
        let paths = &s["paths"];
        for (path, method) in [
            ("/api/workflows", "post"),
            ("/api/workflows", "get"),
            ("/api/workflows/{pid}", "delete"),
            ("/api/plans/{pid}/workflow", "get"),
            ("/api/plans/{pid}/time-entries", "post"),
            ("/api/plans/{pid}/time-entries", "get"),
            ("/api/plans/{pid}/effort", "get"),
            ("/api/working-time", "post"),
            ("/api/non-working", "post"),
            ("/api/capacity/utilization", "get"),
            ("/api/sprints/{pid}/ceremonies", "post"),
            ("/api/sprints/{pid}/ceremonies", "get"),
            ("/api/sprints/{pid}/commit", "post"),
            ("/api/sprints/{pid}/commitment", "get"),
            ("/api/plans/{pid}/business-case", "post"),
            ("/api/plans/{pid}/value-points", "post"),
            ("/api/plans/{pid}/adoption", "post"),
            ("/api/plans/{pid}/satisfaction", "post"),
            ("/api/plans/{pid}/value-realization", "get"),
            ("/api/plans/{pid}/performance", "get"),
        ] {
            assert!(
                paths[path][method].is_object(),
                "{method} {path} is undocumented"
            );
        }

        let register = paths["/api/workflows"]["post"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            register.contains("Every state must declare a category"),
            "the category rule is what every flow figure rests on: state it"
        );

        let utilization = paths["/api/capacity/utilization"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            utilization.contains("No per-person cycle time, throughput or flow efficiency"),
            "the §7.1 refusal was narrowed, not repealed — the doc must say so"
        );
        assert!(
            utilization.contains("never sorted by utilization"),
            "obligation 4: utilization is never the sole ranking key"
        );

        let commit = paths["/api/sprints/{pid}/commit"]["post"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            commit.contains("rewritable commitment is not a commitment"),
            "the once-only rule is the whole point of the snapshot"
        );

        let realization = paths["/api/plans/{pid}/value-realization"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            realization.contains("mixed_currency"),
            "the ROI is withheld, never converted; a reader must not have to discover that"
        );
        assert!(
            realization.contains("has not been measured"),
            "no-evidence is a different finding from no-delivery; say so"
        );

        let performance = paths["/api/plans/{pid}/performance"]["get"]["description"]
            .as_str()
            .unwrap_or_default();
        assert!(
            performance.contains("no_baseline") || performance.contains("phased budget baseline"),
            "SPI/CPI absence must carry its reason, not default to on-plan"
        );
    }

    /// CQ-9: the mounted routes as `METHOD /path` lines in `api-routes.txt` at the crate root, so
    /// the UI's tests can check its client's paths against what the service really serves.
    /// Regenerate with `UPDATE_API_ROUTES=1 cargo test --lib api_routes_file`.
    #[test]
    fn api_routes_file_is_current() {
        let want = mounted_routes()
            .iter()
            .fold(String::new(), |mut out, (path, method)| {
                use std::fmt::Write;
                let _ = writeln!(out, "{} {path}", method.to_uppercase());
                out
            });
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("api-routes.txt");
        if std::env::var_os("UPDATE_API_ROUTES").is_some() {
            std::fs::write(&file, &want).expect("write api-routes.txt");
        }
        let have = std::fs::read_to_string(&file).unwrap_or_default();
        assert!(
            have == want,
            "api-routes.txt is stale; regenerate with UPDATE_API_ROUTES=1 cargo test --lib api_routes_file"
        );
    }

    /// Write routes with no request body that the generator cannot see in a handler's signature: the POST twins
    /// of `DELETE` are registered by a closure that calls the shared remover, and the four proposal pipeline
    /// steps are made by a macro (`pipeline_handler!`); none of them reads a body.
    const NO_BODY_BY_CLOSURE: &[&str] = &[
        "post /api/governance-frameworks/{pid}/delete",
        "post /api/ways-of-working/{pid}/delete",
        "post /api/proposals/{pid}/submit",
        "post /api/proposals/{pid}/review",
        "post /api/proposals/{pid}/approve",
        "post /api/proposals/{pid}/reject",
    ];

    /// CQ-8: every documented write has a `requestBody` or is a route whose handler provably takes none
    /// (`crate::openapi_bodies::TAKES_NO_BODY`, generated from the handlers' signatures).
    #[test]
    fn every_documented_write_has_a_request_body_or_takes_none() {
        use std::collections::BTreeSet;
        let doc = spec();
        let none: BTreeSet<&str> = crate::openapi_bodies::TAKES_NO_BODY
            .iter()
            .chain(NO_BODY_BY_CLOSURE)
            .copied()
            .collect();
        let mut lacking = Vec::new();
        for (path, item) in doc["paths"].as_object().expect("paths") {
            for method in ["post", "put", "patch"] {
                if let Some(op) = item.get(method)
                    && op.get("requestBody").is_none()
                    && !none.contains(format!("{method} {path}").as_str())
                {
                    lacking.push(format!("{method} {path}"));
                }
            }
        }
        assert!(
            lacking.is_empty(),
            "document the request body of: {lacking:#?}"
        );
        // A route listed as taking no body that has one documented is a contradiction.
        let contradicted: Vec<String> = crate::openapi_bodies::TAKES_NO_BODY
            .iter()
            .chain(NO_BODY_BY_CLOSURE)
            .filter(|r| {
                r.split_once(' ')
                    .is_some_and(|(m, p)| doc["paths"][p][m].get("requestBody").is_some())
            })
            .map(|r| (*r).to_string())
            .collect();
        assert!(
            contradicted.is_empty(),
            "documented with a body, yet listed as taking none: {contradicted:#?}"
        );
    }

    /// AU-209: a parameter in the path is documented as one. `{version}` was documented as a query parameter on six
    /// routes, which is no valid `OpenAPI`, and a client made from the document asked for a path with `{version}` in it.
    #[test]
    fn every_name_in_a_path_is_a_path_parameter() {
        use std::collections::BTreeSet;
        let doc = spec();
        let mut wrong = Vec::new();
        for (path, item) in doc["paths"].as_object().expect("paths") {
            let named: BTreeSet<&str> = path
                .split('/')
                .filter_map(|s| s.strip_prefix('{')?.strip_suffix('}'))
                .collect();
            for (method, op) in item.as_object().expect("a path's operations") {
                if method == "parameters" {
                    continue;
                }
                let own = op["parameters"].as_array().into_iter().flatten();
                let shared = item["parameters"].as_array().into_iter().flatten();
                let documented: BTreeSet<&str> = own
                    .chain(shared)
                    .filter(|p| p["in"] == "path")
                    .map(|p| {
                        assert_eq!(p["required"], true, "{method} {path}: {p}");
                        p["name"].as_str().expect("a name")
                    })
                    .collect();
                if documented != named {
                    wrong.push(format!("{method} {path}: {documented:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// AU-209: the documented query parameters are those the handler's own type reads: none is left out (they are added
    /// from the type), none is made up, its type is the field's, and one the type cannot do without is documented as required. `limit` and
    /// `cursor` may come from the paging layer.
    #[test]
    fn the_documented_query_is_what_the_handler_reads() {
        use std::collections::{BTreeMap, BTreeSet};
        let read: BTreeMap<(&str, &str), Value> = crate::openapi_bodies::queries()
            .into_iter()
            .map(|(method, path, schema)| ((method, path), schema))
            .collect();
        assert!(read.len() > 130, "{}", read.len());
        let doc = spec();
        let mut wrong = Vec::new();
        let routes: BTreeSet<(&str, &str)> = crate::openapi_bodies::ROUTE_DOCS
            .iter()
            .map(|(method, path, _, _)| (*method, *path))
            .chain(read.keys().copied())
            .collect();
        for (method, path) in &routes {
            let names = |list: &Value| -> BTreeSet<String> {
                list.as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|n| n.as_str().map(str::to_owned))
                    .collect()
            };
            let schema = read.get(&(*method, *path));
            let fields: BTreeSet<String> = schema
                .and_then(|s| s["properties"].as_object())
                .map_or_default(|p| p.keys().cloned().collect());
            let needed = schema.map_or_default(|s| names(&s["required"]));
            let own =
                crate::openapi_bodies::TAKES_CURSOR.contains(&format!("{method} {path}").as_str());
            let paged = own
                || *method == "get"
                    && (PAGED_LISTS.contains(path) || PAGED_OBJECTS.iter().any(|(p, _)| p == path));
            let parameters = doc["paths"][*path][*method]["parameters"].as_array();
            let mut documented = BTreeSet::new();
            for p in parameters
                .into_iter()
                .flatten()
                .filter(|p| p["in"] == "query")
            {
                let name = p["name"].as_str().expect("a name").to_owned();
                if !(fields.contains(&name)
                    || paged && ["limit", "cursor"].contains(&name.as_str()))
                {
                    wrong.push(format!("{method} {path}: `{name}` is not read"));
                }
                let text = p["description"].as_str().unwrap_or_default();
                // Words for the reader of the API, not of the code.
                let inside = ["[`", "src/", "crate", "(RM-", "(NC-", "(AU-"];
                if text.is_empty() || inside.iter().any(|w| text.contains(w)) {
                    wrong.push(format!(
                        "{method} {path}: `{name}` is described as {text:?}"
                    ));
                }
                let kind = schema.map_or(&Value::Null, |s| &s["properties"][&name]["type"]);
                if !kind.is_null() && p["schema"]["type"] != *kind {
                    wrong.push(format!(
                        "{method} {path}: `{name}` is no {}",
                        p["schema"]["type"]
                    ));
                }
                if needed.contains(&name) && p["required"] != true {
                    wrong.push(format!("{method} {path}: `{name}` is required"));
                }
                if !documented.insert(name.clone()) {
                    wrong.push(format!("{method} {path}: `{name}` twice"));
                }
            }
            let paging = ["limit", "cursor"].map(str::to_owned);
            for name in paging.iter().filter(|n| own && !documented.contains(*n)) {
                wrong.push(format!("{method} {path}: `{name}` is not documented"));
            }
            for name in fields.difference(&documented) {
                wrong.push(format!("{method} {path}: `{name}` is not documented"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// CQ-9: the `OpenAPI` document as a file, so the UI can generate its types from it and a change to the API shows
    /// in review. Regenerate with `UPDATE_OPENAPI_JSON=1 cargo test --lib openapi_json_file`.
    #[test]
    fn openapi_json_file_is_current() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("openapi.json");
        let mut text = serde_json::to_string_pretty(&spec()).expect("serialise");
        text.push('\n');
        if std::env::var_os("UPDATE_OPENAPI_JSON").is_some() {
            std::fs::write(&path, &text).expect("write openapi.json");
        }
        let have = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            have == text,
            "openapi.json is stale; regenerate with UPDATE_OPENAPI_JSON=1 cargo test --lib openapi_json_file"
        );
    }

    /// CQ-8: the request bodies derived from the handlers' own types are usable in an `OpenAPI` 3.0 document:
    /// inline (no `$ref` or `$defs` that point nowhere) and without the JSON Schema 2020-12 vocabulary 3.0 lacks.
    #[test]
    fn derived_request_bodies_are_plain_openapi_3_0() {
        fn walk(v: &serde_json::Value, at: &str, bad: &mut Vec<String>) {
            match v {
                serde_json::Value::Object(m) => {
                    for (k, x) in m {
                        if matches!(k.as_str(), "$defs" | "$schema" | "const" | "prefixItems")
                            || (k == "$ref"
                                && !x.as_str().is_some_and(|r| r.starts_with("#/components/")))
                            || (k == "type" && x.is_array())
                        {
                            bad.push(format!("{at}: {k}"));
                        }
                        walk(x, &format!("{at}/{k}"), bad);
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, at, bad)),
                _ => {}
            }
        }
        let doc = spec();
        let mut bad = Vec::new();
        for (path, item) in doc["paths"].as_object().expect("paths") {
            for method in ["post", "put", "patch"] {
                if let Some(body) = item.get(method).and_then(|op| op.get("requestBody")) {
                    walk(body, &format!("{method} {path}"), &mut bad);
                }
            }
        }
        assert!(bad.is_empty(), "not plain OpenAPI 3.0: {bad:#?}");
        if std::env::var_os("DUMP_BODY").is_some() {
            eprintln!("{}", doc["paths"]["/api/approvals"]["post"]["requestBody"]);
            eprintln!(
                "{}",
                doc["paths"]["/api/plans/{pid}/escalations/{epid}/resolution"]["put"]["requestBody"]
            );
        }
    }

    /// Mounted-but-undocumented paths: the pre-existing gap
    /// (governance / strategy / visibility, the compliance verifiers,
    /// the masked/export views, and the docs surface itself, which
    /// documents the API rather than its own pages).
    const KNOWN_UNDOCUMENTED: &[&str] = &[
        // The docs surface documents the API rather than being part of it (the generator skips it).
        "/api-docs/openapi.json",
        "/swagger-ui",
    ];

    /// Every route the controllers mount, as `(path, method)` pairs —
    /// the same `routes()` functions `app.rs` wires, so the list below
    /// is kept in step with `App::routes`. (axa's `/_health/live`,
    /// `/_health/ready` and `/_health/startup` are added by `AppRoutes`, not a
    /// controller, and are out of scope here.)
    #[expect(clippy::too_many_lines)]
    fn mounted_routes() -> std::collections::BTreeSet<(String, String)> {
        let groups = [
            crate::controllers::plans::routes(),
            crate::controllers::settings::routes(),
            crate::controllers::scoring::routes(),
            crate::controllers::lessons::routes(),
            crate::controllers::status_updates::routes(),
            crate::controllers::exceptions_digest::routes(),
            crate::controllers::compliance::routes(),
            crate::controllers::governance::routes(),
            crate::controllers::visibility::routes(),
            crate::controllers::insights::routes(),
            crate::controllers::oversight::routes(),
            crate::controllers::audit_feed::routes(),
            crate::controllers::tba::routes(),
            crate::controllers::tpc::routes(),
            crate::controllers::financials::routes(),
            crate::controllers::controls::routes(),
            crate::controllers::phase::routes(),
            crate::controllers::distribution::routes(),
            crate::controllers::workflow::routes(),
            crate::controllers::okr::routes(),
            crate::controllers::effort::routes(),
            crate::controllers::ceremony::routes(),
            crate::controllers::value::routes(),
            crate::controllers::engineering::routes(),
            crate::controllers::strategy::routes(),
            crate::controllers::collaboration::routes(),
            crate::controllers::automation::routes(),
            crate::controllers::prioritization::routes(),
            crate::controllers::saved_views::routes(),
            crate::controllers::canvas::routes(),
            crate::controllers::modules::routes(),
            crate::controllers::my_work::routes(),
            crate::controllers::notification_prefs::routes(),
            crate::controllers::discussion::routes(),
            crate::controllers::docs::routes(),
            crate::controllers::components::routes(),
            crate::controllers::custom_fields::routes(),
            crate::controllers::watchers::routes(),
            crate::controllers::approvals::routes(),
            crate::controllers::approval_waits::routes(),
            crate::controllers::task_relations::routes(),
            crate::controllers::task_tree::routes(),
            crate::controllers::feeds::routes(),
            crate::controllers::plan_access::routes(),
            crate::controllers::task_bulk::routes(),
            crate::controllers::timesheets::routes(),
            crate::controllers::plan_templates::routes(),
            crate::controllers::blueprint_sync::routes(),
            crate::controllers::meetings::routes(),
            crate::controllers::meeting_actions::routes(),
            crate::controllers::mspdi_batch::routes(),
            crate::controllers::live::routes(),
            crate::controllers::planner::routes(),
            crate::controllers::attachments::routes(),
            crate::controllers::bulk::routes(),
            crate::controllers::guests::routes(),
            crate::controllers::goals::routes(),
            crate::controllers::plan_links::routes(),
            crate::controllers::frameworks::routes(),
            crate::controllers::tolerances::routes(),
            crate::controllers::escalations::routes(),
            crate::controllers::role_tasks::routes(),
            crate::controllers::pdf::routes(),
            crate::controllers::sinks::routes(),
            crate::controllers::report_schedules::routes(),
            crate::controllers::announcements::routes(),
            crate::controllers::issues::routes(),
            crate::controllers::issue_configuration::routes(),
            crate::controllers::plan_roles::routes(),
            crate::controllers::subjects::routes(),
            crate::controllers::access_review::routes(),
            crate::controllers::break_glass::routes(),
            crate::controllers::handling_marks::routes(),
            crate::controllers::change_requests::routes(),
            crate::controllers::director_summary::routes(),
            crate::controllers::confidence::routes(),
            crate::controllers::programme_gates::routes(),
            crate::controllers::funding::routes(),
            crate::controllers::fever::routes(),
            crate::controllers::pack_rhythm::routes(),
            crate::controllers::capacity_heatmap::routes(),
            crate::controllers::benefit_validation::routes(),
            crate::controllers::director_packs::routes(),
            crate::controllers::sandbox::routes(),
            crate::controllers::onboarding::routes(),
            crate::controllers::handover::routes(),
            crate::controllers::hammock::routes(),
            crate::controllers::controlled_documents::routes(),
            crate::controllers::processes::routes(),
            crate::controllers::task_get::routes(),
            crate::controllers::assignments::routes(),
            crate::controllers::cost_rates::routes(),
            crate::controllers::cost_risk::routes(),
            crate::controllers::cpm::routes(),
            crate::controllers::kpis::routes(),
            crate::controllers::critical_chain::routes(),
            crate::controllers::ccpm_estimates::routes(),
            crate::controllers::buffers::routes(),
            crate::controllers::buffer_management::routes(),
            crate::controllers::drum::routes(),
            crate::controllers::organizations::routes(),
            crate::controllers::roadmap_categories::routes(),
            crate::controllers::roadmap_families::routes(),
            crate::controllers::public_roadmaps::routes(),
            crate::controllers::public_reader::routes(),
            crate::controllers::roadmap_publish::routes(),
            crate::controllers::ledger::routes(),
            crate::controllers::deescalation::routes(),
            crate::controllers::cutover::routes(),
            crate::controllers::deployment_moves::routes(),
            crate::controllers::start_control::routes(),
            crate::controllers::email_deliveries::routes(),
            crate::controllers::webhook_deliveries::routes(),
            crate::controllers::thresholds::routes(),
            crate::controllers::key_persons::routes(),
            crate::controllers::register::routes(),
            crate::controllers::programme_profile::routes(),
            crate::controllers::people_impact::routes(),
            crate::controllers::milestone_signoffs::routes(),
            crate::controllers::milestone_slips::routes(),
            crate::controllers::unserved_objectives::routes(),
            crate::controllers::leveling::routes(),
            crate::controllers::milestones::routes(),
            crate::controllers::portfolio_resources::routes(),
            crate::controllers::schedule_risk::routes(),
            crate::controllers::schedule_health::routes(),
            crate::controllers::calendars::routes(),
            crate::controllers::mspdi_export::routes(),
            crate::controllers::mspdi_import::routes(),
            crate::controllers::tracker_import::routes(),
            crate::controllers::availability::routes(),
            crate::controllers::schedule_baselines::routes(),
            crate::controllers::raci::routes(),
            crate::controllers::earned_value::routes(),
            crate::controllers::metrics::routes(),
        ];
        groups
            .iter()
            .flat_map(axa::routes::Routes::mounted)
            .map(|(method, path)| (path, method.to_lowercase()))
            .filter(|(_, method)| {
                ["get", "post", "put", "patch", "delete"].contains(&method.as_str())
            })
            .collect()
    }

    /// Every documented `(path, method)` pair in the spec's `paths`
    /// object (non-operation keys such as `parameters` are skipped).
    fn documented_routes(s: &Value) -> std::collections::BTreeSet<(String, String)> {
        let mut documented = std::collections::BTreeSet::new();
        for (path, item) in s["paths"].as_object().expect("paths") {
            for method in item.as_object().expect("path item").keys() {
                if ["get", "post", "put", "patch", "delete"].contains(&method.as_str()) {
                    documented.insert((path.clone(), method.clone()));
                }
            }
        }
        documented
    }

    /// Two-way parity between the mounted router and this document.
    ///
    /// **Forward**: every route the controllers mount (enumerated by
    /// [`mounted_routes`]) appears in the document, unless its
    /// path sits in the explicit `KNOWN_UNDOCUMENTED` register.
    /// **Reverse**: every documented path + method is actually mounted,
    /// so the doc cannot describe a route that does not exist.
    ///
    /// The register is a debt list, not an allowance: an entry must be
    /// genuinely mounted (a stale entry fails) and must stay
    /// undocumented (documenting one without removing it fails), so it
    /// can only shrink as documentation lands. A brand-new route is
    /// therefore documented or explicitly registered — never silent.
    #[test]
    fn spec_and_mounted_routes_agree_both_ways() {
        use std::collections::BTreeSet;

        let mounted = mounted_routes();
        assert!(!mounted.is_empty(), "route enumeration returned nothing");
        let documented = documented_routes(&spec());

        let registered: BTreeSet<&str> = KNOWN_UNDOCUMENTED.iter().copied().collect();
        let mounted_paths: BTreeSet<&str> = mounted.iter().map(|(path, _)| path.as_str()).collect();
        let documented_paths: BTreeSet<&str> =
            documented.iter().map(|(path, _)| path.as_str()).collect();

        // Forward: mounted ⇒ documented or registered.
        let missing: Vec<String> = mounted
            .iter()
            .filter(|(path, _)| !registered.contains(path.as_str()))
            .filter(|entry| !documented.contains(*entry))
            .map(|(path, method)| format!("{method} {path}"))
            .collect();
        assert!(
            missing.is_empty(),
            "mounted but neither documented nor registered as known debt:\n{}",
            missing.join("\n")
        );

        // Reverse: documented ⇒ mounted (exact path + method).
        let phantom: Vec<String> = documented
            .iter()
            .filter(|entry| !mounted.contains(*entry))
            .map(|(path, method)| format!("{method} {path}"))
            .collect();
        assert!(
            phantom.is_empty(),
            "documented but not mounted (a doc typo, or a removed route):\n{}",
            phantom.join("\n")
        );

        // The register can only shrink: every entry is really mounted…
        let stale: Vec<&str> = registered
            .iter()
            .filter(|path| !mounted_paths.contains(**path))
            .copied()
            .collect();
        assert!(
            stale.is_empty(),
            "registered as undocumented but not mounted at all — remove:\n{}",
            stale.join("\n")
        );
        // …and still undocumented (documenting one must delete its entry).
        let done: Vec<&str> = registered
            .iter()
            .filter(|path| documented_paths.contains(**path))
            .copied()
            .collect();
        assert!(
            done.is_empty(),
            "registered as undocumented but now documented — remove from the register:\n{}",
            done.join("\n")
        );
    }

    // -- T-28j: explainability pin (repo tasks.md EV-5) --------------------
    //
    // The "no black-box output" property (agents/share/time-based-analysis.md
    // §8: every derived figure discloses its inputs and reasons, or is null
    // with a reason) is already true of every hand-written entry in this
    // document — this test makes it unbreakable rather than habitual, per
    // spec/13-tasks.md T-28j. A new derived `GET` that ships with only a
    // placeholder response description (`"OK"`, `"Recorded"`, a bare noun)
    // fails here, the same way `spec_and_mounted_routes_agree_both_ways`
    // already fails a new route that ships undocumented.

    /// `GET` paths that fetch or list a stored record (or a raw,
    /// unaggregated log of one) rather than compute a derived figure —
    /// exempt from the disclosure check below. Each entry is a plain
    /// CRUD read, an auth/audit/metrics utility, or a newest-first list
    /// of records with nothing computed across them.
    const NON_DERIVED_GET: &[&str] = &[
        // Documented from the handlers' own doc comments (CQ-8): plain reads of stored rows.
        "/api/plans/{pid}/scoring-inputs",
        "/api/plans/{pid}/lessons",
        "/api/objectives",
        "/api/plans/{pid}/allocations",
        "/api/plans/{pid}/gate-reviews",
        "/api/proposals/{pid}",
        "/api/scenarios",
        // Change requests (IR-4): plain record reads, stored fields only.
        "/api/plans/{pid}/change-requests",
        "/api/plans/{pid}/change-requests/{cr}",
        "/api/processes",
        "/api/plans",
        "/api/plans/search",
        "/api/plans/{pid}",
        "/api/plans/whoami",
        "/api/plans/audit/recent",
        "/api/plans/events/recent",
        "/api/plans/{pid}/audit",
        "/api/plans/merges/recent",
        "/metrics.prom",
        "/api/plans/{pid}/tasks",
        "/api/plans/{pid}/sprints",
        "/api/plans/{pid}/sprints/{s_pid}/notes",
        "/api/reviews",
        "/api/notifications",
        "/api/automations",
        "/api/automations/runs",
        "/api/scheduled-actions",
        "/api/workflows",
        "/api/plans/{pid}/tpc",
        "/api/key-results/{pid}/check-ins",
        "/api/plans/{pid}/controls",
        "/api/plans/{pid}/budget-baselines",
        "/api/plans/{pid}/time-entries",
        // plain record lists (LT-1 / LT-4): nothing computed across them
        "/api/canvases",
        "/api/comments",
        "/api/comments/{pid}/history",
        "/api/plans/{pid}/links",
        "/api/plans/{pid}/tasks/{tpid}/links",
        "/api/plans/{pid}/goals",
    ];

    /// Words and phrases this family's response conventions actually use
    /// when a derived figure discloses its inputs, its absence, or a
    /// refusal (`agents/share/time-based-analysis.md` §8–9). Not
    /// exhaustive by design — a `description` long enough to be a real
    /// paragraph (see [`discloses`]) is the primary signal; this list
    /// only rescues a shorter-but-still-genuine disclosure.
    const DISCLOSURE_MARKERS: &[&str] = &[
        "derived",
        "null",
        "reason",
        "unmeasured",
        "withheld",
        "as_of",
        "excluded",
        "coverage",
        "never",
        "fallback",
        "falls back",
        "override",
        "unscored",
        "even at zero",
    ];

    /// Whether one `GET` operation's own text discloses enough to count:
    /// a substantial `description` paragraph (this file's own style for
    /// explaining a disclosure-relevant behaviour), or a `summary` /
    /// response `description` carrying one of [`DISCLOSURE_MARKERS`].
    fn discloses(op: &Value) -> bool {
        if op["description"].as_str().is_some_and(|d| d.len() >= 40) {
            return true;
        }
        let mut text = op["summary"].as_str().unwrap_or_default().to_lowercase();
        if let Some(responses) = op["responses"].as_object() {
            for response in responses.values() {
                if let Some(desc) = response["description"].as_str() {
                    text.push(' ');
                    text.push_str(&desc.to_lowercase());
                }
            }
        }
        DISCLOSURE_MARKERS
            .iter()
            .any(|marker| text.contains(marker))
    }

    /// Every derived `GET` either discloses its inputs/reasons or is
    /// exempt as a plain record read — enumerated from this document
    /// itself, so a new derived route with no disclosure fails CI
    /// instead of merely disappointing a reviewer.
    #[test]
    fn every_derived_get_discloses_its_inputs_or_is_exempt_as_plain_crud() {
        let s = spec();
        let exempt: std::collections::BTreeSet<&str> = NON_DERIVED_GET.iter().copied().collect();
        let mut undisclosed: Vec<String> = Vec::new();
        for (path, item) in s["paths"].as_object().expect("paths") {
            if exempt.contains(path.as_str()) {
                continue;
            }
            let Some(op) = item.get("get") else { continue };
            if !discloses(op) {
                undisclosed.push(path.clone());
            }
        }
        undisclosed.sort();
        assert!(
            undisclosed.is_empty(),
            "derived GET with no disclosed inputs/reasons — add a real \
             description, or add to NON_DERIVED_GET if it is genuinely a \
             plain record read:\n{}",
            undisclosed.join("\n")
        );
    }

    /// Every `NON_DERIVED_GET` entry is a documented `GET`, so the
    /// exemption list can only shrink as the crate grows and cannot
    /// silently accumulate a stale or misspelled path.
    #[test]
    fn non_derived_get_register_is_accurate() {
        let s = spec();
        let paths = &s["paths"];
        for path in NON_DERIVED_GET {
            assert!(
                paths[*path]["get"].is_object(),
                "{path} is registered as a plain CRUD GET but is not a \
                 documented GET at all — fix or remove the entry"
            );
        }
    }

    /// LT-1 / LT-4 / LT-3 / PL-5: the canvas, discussion and personal
    /// surfaces are documented, and the descriptions carry the properties
    /// a client must rely on (not just the paths).
    #[test]
    fn spec_documents_the_canvas_discussion_and_personal_surfaces() {
        let s = spec();
        let paths = &s["paths"];
        for (path, method) in [
            ("/api/canvas-templates", "get"),
            ("/api/canvases", "post"),
            ("/api/canvases", "get"),
            ("/api/canvases/{pid}", "get"),
            ("/api/canvases/{pid}", "delete"),
            ("/api/canvases/{pid}/items", "post"),
            ("/api/canvases/{pid}/items/{item_pid}", "put"),
            ("/api/canvases/{pid}/items/{item_pid}", "delete"),
            ("/api/canvases/{pid}/items/{item_pid}/promote", "post"),
            ("/api/comments", "post"),
            ("/api/comments", "get"),
            ("/api/comments/{pid}", "put"),
            ("/api/comments/{pid}", "delete"),
            ("/api/comments/{pid}/history", "get"),
            ("/api/reactions", "post"),
            ("/api/reactions", "get"),
            ("/api/reactions", "delete"),
            ("/api/me/tasks", "get"),
            ("/api/me/notification-prefs", "put"),
            ("/api/me/notification-prefs", "get"),
            ("/api/me/notification-prefs", "delete"),
            ("/api/me/inbox", "get"),
        ] {
            assert!(
                paths[path][method].is_object(),
                "{method} {path} undocumented"
            );
        }
        let text = |path: &str, method: &str| {
            paths[path][method]["description"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        };
        assert!(text("/api/canvases/{pid}", "get").contains("count 0"));
        let promote = text("/api/canvases/{pid}/items/{item_pid}/promote", "post");
        assert!(promote.contains("409") && promote.contains("never defaulted"));
        assert!(text("/api/comments/{pid}", "put").contains("previous body"));
        assert!(text("/api/reactions", "post").contains("created false"));
        let mine = text("/api/me/tasks", "get");
        assert!(mine.contains("undated") && mine.contains("sub_not_addressable"));
        // The personal routes require a bearer token.
        for (path, method) in [
            ("/api/me/tasks", "get"),
            ("/api/me/notification-prefs", "put"),
            ("/api/me/inbox", "get"),
        ] {
            assert!(
                paths[path][method]["security"].is_array(),
                "{path} needs bearer security"
            );
        }
    }
}
