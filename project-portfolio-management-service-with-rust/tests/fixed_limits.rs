//! AU-132: the queries and lists with a limit, and what the answer says when it stops there.
//!
//! The test reads the Rust source of the service (`src`) and of its domain crate (`domain/src`), without comments and
//! without the items under `#[cfg(test)]`. In each function it counts these, however they are spread over lines, and
//! compares the count with [`CUTS`]:
//!
//! * in a statement, a `LIMIT` or a `FETCH FIRST` (or `NEXT`) other than of one row, in any case, and `row_number() OVER`;
//! * `.take(…)` other than of the characters of a text straight after `.chars()`, `.truncate(…)`, `cut(&mut …)`,
//!   `.split_off(…)`, `.chunks(…).next()`;
//! * an `if` that compares the length of a list and then leaves a loop or a function, or says `truncated`; a `while` or a
//!   `push` that goes on only while a list is shorter than something.
//!
//! A new one fails until someone decides what its answer says, and writes it here. Where the answer has a word for it, the
//! test looks for that word in the function that answers, so that the word cannot be taken away alone.
//!
//! What it does not see: a limit that is written some other way (a slice of a list, a loop that counts by itself, a range such
//! as `0..64`, a `LIMIT` in a file of SQL or in another crate), and whether the word is true;
//! `tests/requests/limits_after_filters.rs` and `tests/limits_signed_in.rs` check that for the lists they store rows for.
//!
//! No database: `cargo test --test main fixed_limits::`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What an answer says when the rows stop at the limit.
enum Says {
    /// The function's own source has this word: a field, the header (`say_cut(`), or the link to the next page.
    Word(&'static str),
    /// Another function answers: its file, its name, and the word its source has.
    Caller(&'static str, &'static str, &'static str),
    /// No word: the number is part of what the answer is, or the caller asked for it. The reason is here.
    Described(&'static str),
    /// Nothing is left out of an answer. The reason is here.
    NotCut(&'static str),
}

/// For the lists walked by the request tests, identify the handler by its documented HTTP route.
/// Other entries use a file under `src` (or `domain/src`, written so), a function (or a constant with SQL) in it, how many places in it cut rows, and what is said.
const CUTS: &[(&str, &str, usize, Says)] = &[
    (
        "controllers/announcements.rs",
        "list",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/approval_waits.rs",
        "waits",
        1,
        Says::Word("\"waiting_total\""),
    ),
    (
        "controllers/approvals.rs",
        "list",
        2,
        Says::Word("say_cut("),
    ),
    (
        "controllers/attachments.rs",
        "search",
        5,
        Says::Described("up to 50 hits, as its description says"),
    ),
    (
        "controllers/audit_feed.rs",
        "audit_feed",
        1,
        Says::Word("\"more\""),
    ),
    (
        "controllers/audit_feed.rs",
        "rows_after",
        1,
        Says::Caller("controllers/audit_feed.rs", "audit_feed", "\"more\""),
    ),
    (
        "controllers/audit_feed.rs",
        "settled",
        1,
        Says::Caller("controllers/audit_feed.rs", "audit_feed", "\"waiting\""),
    ),
    (
        "controllers/automation.rs",
        "due_milestones",
        2,
        Says::Caller(
            "controllers/automation.rs",
            "sweep_milestones",
            "\"capped\"",
        ),
    ),
    (
        "controllers/automation.rs",
        "push_page",
        1,
        Says::NotCut("one page of a cursor list; its callers answer with `Page::respond`"),
    ),
    (
        "controllers/automation.rs",
        "sweep_due",
        1,
        Says::Caller("controllers/automation.rs", "sweep", "\"capped\""),
    ),
    (
        "controllers/break_glass.rs",
        "list",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/buffer_management.rs",
        "manage",
        1,
        Says::Word("\"snapshots_truncated\""),
    ),
    (
        "controllers/bulk.rs",
        "BY_NAME",
        1,
        Says::NotCut("one statement of an import, whose matches go to a person; not an answer"),
    ),
    (
        "controllers/bulk.rs",
        "export",
        1,
        Says::Word("narrow the filter"),
    ),
    (
        "controllers/bulk.rs",
        "top_up",
        1,
        Says::NotCut(
            "a batch of the plans an import reads for their keys; the next is read until none is left",
        ),
    ),
    (
        "controllers/bulk.rs",
        "near_key_hits",
        1,
        Says::NotCut(
            "plans sharing a key with one imported row, oldest first; the row is held for a person if one of these matches",
        ),
    ),
    ("GET /api/plans/bulk-jobs", "", 2, Says::Word("say_cut(")),
    ("GET /api/plans/review-queue", "", 2, Says::Word("say_cut(")),
    (
        "controllers/bulk.rs",
        "run_sweep",
        2,
        Says::Word("\"artifacts_capped\""),
    ),
    (
        "controllers/capacity_heatmap.rs",
        "list_commitments",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/capacity_heatmap.rs",
        "withdraw_on_unlink",
        2,
        Says::Caller(
            "controllers/capacity_heatmap.rs",
            "set_peer_link",
            "\"peer_demand_withdrawals_truncated\"",
        ),
    ),
    (
        "controllers/change_requests.rs",
        "list",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/change_requests.rs",
        "portfolio",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/collaboration.rs",
        "list_notifications",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/collaboration.rs",
        "list_reviews",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/compliance.rs",
        "verify_audit",
        1,
        Says::Described(
            "the caller's own `limit`, 1,000 when absent; the answer counts the rows that it checked",
        ),
    ),
    (
        "controllers/compliance.rs",
        "verify_records",
        1,
        Says::Described(
            "the caller's own `limit`, 1,000 when absent; the answer counts the rows that it checked",
        ),
    ),
    (
        "controllers/confidence.rs",
        "list_exceptions",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/controlled_documents.rs",
        "list",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/cpm.rs",
        "load_network_cross",
        2,
        Says::Word("truncated = true"),
    ),
    (
        "controllers/custom_fields.rs",
        "search",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/distribution.rs",
        "items_for",
        4,
        Says::Caller(
            "controllers/distribution.rs",
            "flow_distribution",
            "\"truncated\"",
        ),
    ),
    (
        "controllers/earned_value.rs",
        "counted",
        1,
        Says::Caller("controllers/earned_value.rs", "rollup", "not_counted"),
    ),
    (
        "controllers/earned_value.rs",
        "periods_of",
        1,
        Says::NotCut("a baseline is refused at more than 256 periods, so 5,000 never cuts"),
    ),
    (
        "controllers/earned_value.rs",
        "snapshot_all",
        1,
        Says::Word("the first being"),
    ),
    (
        "controllers/effort.rs",
        "capacity_rows",
        4,
        Says::Caller("controllers/effort.rs", "utilization", "\"truncated\""),
    ),
    (
        "controllers/effort.rs",
        "effort_rollup",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "GET /api/plans/{pid}/time-entries",
        "",
        2,
        Says::Word("say_cut("),
    ),
    (
        "controllers/email_deliveries.rs",
        "list",
        1,
        Says::Described("the caller's own `limit`, 100 when absent"),
    ),
    (
        "controllers/engineering/agile.rs",
        "standup",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/engineering/board.rs",
        "list_tasks",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/engineering/devops.rs",
        "devops_releases",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/feeds.rs",
        "atom",
        1,
        Says::Described("a news feed holds the newest 100; a reader keeps what it has seen"),
    ),
    (
        "controllers/feeds.rs",
        "calendar",
        4,
        Says::Word("say_cut("),
    ),
    (
        "controllers/funding.rs",
        "money_section",
        1,
        Says::Word("\"lines_with_no_funding_source\""),
    ),
    (
        "controllers/funding.rs",
        "programme_trees",
        1,
        Says::Caller("controllers/funding.rs", "money_section", "\"truncated\""),
    ),
    ("GET /api/proposals", "", 1, Says::Word("say_cut(")),
    (
        "controllers/governance.rs",
        "proposal_duplicates",
        2,
        Says::Word("say_cut("),
    ),
    (
        "controllers/governance.rs",
        "risk_scores",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/includes.rs",
        "build",
        6,
        Says::Caller("controllers/plans.rs", "get_one", "\"truncated\""),
    ),
    (
        "controllers/includes.rs",
        "live",
        1,
        Says::Caller("controllers/includes.rs", "build", "truncated.push"),
    ),
    (
        "controllers/insights.rs",
        "executive_alignment",
        1,
        Says::Word("\"unaligned\""),
    ),
    (
        "controllers/insights.rs",
        "executive_decisions",
        1,
        Says::Word("\"total\""),
    ),
    (
        "controllers/insights.rs",
        "technology_dependency_risk",
        1,
        Says::Described("the ten plans that most others depend on"),
    ),
    (
        "controllers/insights.rs",
        "technology_radar",
        1,
        Says::Word("\"per_collection\""),
    ),
    (
        "controllers/issues.rs",
        "list",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/issues.rs",
        "register",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/kpis.rs",
        "latest_two",
        1,
        Says::NotCut("the latest and the one before it, which is what the caller compares"),
    ),
    (
        "controllers/lessons.rs",
        "for_proposal",
        1,
        Says::Word("say_cut("),
    ),
    (
        "controllers/meetings.rs",
        "references",
        4,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/milestone_slips.rs",
        "list",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/mod.rs",
        "cut",
        1,
        Says::NotCut("the helper itself; each use of it has a line here"),
    ),
    ("controllers/mod.rs", "slice", 1, Says::Word("self.fetch()")),
    (
        "controllers/mspdi_batch.rs",
        "store_costs",
        1,
        Says::NotCut("the length of a currency code, and an answer with the reason"),
    ),
    (
        "controllers/mspdi_import.rs",
        "run_parsed",
        1,
        Says::Word("holidays were imported"),
    ),
    (
        "controllers/my_work.rs",
        "my_tasks",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/notification_prefs.rs",
        "inbox",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/oversight.rs",
        "auditor_trail",
        1,
        Says::Word("\"returned\""),
    ),
    (
        "controllers/oversight.rs",
        "board_investments",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/oversight.rs",
        "board_trends",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/oversight.rs",
        "evidence_pack",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/oversight.rs",
        "risk_heatmap",
        2,
        Says::Word("\"overdue_reviews_total\""),
    ),
    (
        "controllers/plan_roles.rs",
        "list",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/planner.rs",
        "my_plan",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/plans.rs",
        "visible_candidates",
        1,
        Says::Described("the nearest 200 that the caller may see are compared, the best first"),
    ),
    (
        "controllers/portfolio_resources.rs",
        "hours",
        2,
        Says::Word("truncated"),
    ),
    (
        "controllers/prioritization.rs",
        "prioritization",
        1,
        Says::Word("\"scored_of\""),
    ),
    (
        "controllers/prioritization.rs",
        "rank_by_inputs",
        1,
        Says::Word("\"scored_of\""),
    ),
    (
        "controllers/processes.rs",
        "list_executions",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/processes.rs",
        "list_processes",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/public_roadmaps.rs",
        "list_roadmaps",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/report_schedules.rs",
        "run_due",
        1,
        Says::NotCut("a batch of the background sweep; the next pass takes the rest"),
    ),
    (
        "controllers/roadmap_families.rs",
        "list_families",
        1,
        Says::Word("respond("),
    ),
    (
        "controllers/role_tasks.rs",
        "role_tasks",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/sinks.rs",
        "sink_log",
        2,
        Says::Word("say_cut("),
    ),
    ("GET /api/ideas", "", 1, Says::Word("say_cut(")),
    (
        "controllers/subject_documents.rs",
        "export",
        2,
        Says::Caller("controllers/subjects.rs", "export", "\"truncated\""),
    ),
    (
        "controllers/subjects.rs",
        "export",
        5,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/task_get.rs",
        "get_task",
        5,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/task_get.rs",
        "of_task",
        1,
        Says::Caller("controllers/task_get.rs", "get_task", "\"truncated\""),
    ),
    (
        "controllers/task_tree.rs",
        "descendants",
        1,
        Says::Caller("controllers/task_tree.rs", "rollup", "\"truncated\""),
    ),
    (
        "controllers/tba.rs",
        "load_board",
        2,
        Says::NotCut(
            "every reader of a board names the tasks left out; `tests/requests/limits_after_filters.rs` checks it",
        ),
    ),
    (
        "controllers/tba.rs",
        "load_subtree",
        2,
        Says::Caller("controllers/tba.rs", "rollup", "truncated"),
    ),
    (
        "controllers/tba.rs",
        "task_transitions_of",
        2,
        Says::Caller("controllers/tba.rs", "list_transitions", "\"truncated\""),
    ),
    (
        "controllers/timesheets.rs",
        "time_report",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/timesheets.rs",
        "week_entries",
        1,
        Says::NotCut("at most 20,000 entries of one person in one week, which has 10,080 minutes"),
    ),
    (
        "controllers/tolerances.rs",
        "pictures",
        1,
        Says::Caller("controllers/tolerances.rs", "board", "\"truncated\""),
    ),
    (
        "controllers/tolerances.rs",
        "with_a_tolerance",
        1,
        Says::NotCut("a plan and the 64 above it, as deep as plans are walked anywhere"),
    ),
    (
        "controllers/tpc.rs",
        "triage",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/unserved_objectives.rs",
        "list",
        1,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/value.rs",
        "performance",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/value.rs",
        "value_realization",
        2,
        Says::Word("\"truncated\""),
    ),
    ("GET /api/dependencies", "", 1, Says::Word("say_cut(")),
    (
        "controllers/visibility/reports.rs",
        "execute_report",
        2,
        Says::Word("say_truncated("),
    ),
    (
        "controllers/watchers.rs",
        "my_watching",
        2,
        Says::Word("\"truncated\""),
    ),
    (
        "controllers/webhook_deliveries.rs",
        "list",
        1,
        Says::Described("the caller's own `limit`, 100 when absent"),
    ),
    (
        "domain/src/artifacts.rs",
        "filename_with_tail",
        1,
        Says::NotCut("characters of a file name"),
    ),
    (
        "domain/src/artifacts.rs",
        "sanitize_filename",
        1,
        Says::NotCut("characters of a file name"),
    ),
    (
        "domain/src/cpm.rs",
        "analyze_with",
        1,
        Says::Word("truncated"),
    ),
    (
        "domain/src/cpm.rs",
        "index_of",
        1,
        Says::NotCut("the working days in part of a week"),
    ),
    (
        "domain/src/drum.rs",
        "stagger",
        1,
        Says::Word("possible starts fits"),
    ),
    (
        "domain/src/mspdi.rs",
        "days_off",
        2,
        Says::Word("later days are not read"),
    ),
    (
        "domain/src/mspdi.rs",
        "parse",
        1,
        Says::NotCut("resource list capped at MAX_RESOURCES; resource_terms_of reports it"),
    ),
    (
        "domain/src/mspdi_exceptions.rs",
        "days",
        2,
        Says::Word("only its first {MAX_DAYS} are read"),
    ),
    (
        "scheduled_jobs.rs",
        "claim",
        1,
        Says::NotCut(
            "the runs of one interval and what is left of the one before, five of each at most",
        ),
    ),
    (
        "controllers/oversight.rs",
        "count_actorless",
        1,
        Says::NotCut("one page of a loop that reads every row"),
    ),
    (
        "domain/src/exceptions_digest.rs",
        "build",
        1,
        Says::Word("truncated"),
    ),
    (
        "domain/src/extract.rs",
        "office_text",
        1,
        Says::NotCut("bytes of one part of a file whose text is taken"),
    ),
    (
        "domain/src/extract.rs",
        "strip_xml",
        1,
        Says::NotCut("characters of one XML entity"),
    ),
    (
        "domain/src/schedule_risk.rs",
        "keep_earliest",
        1,
        Says::Caller(
            "controllers/schedule_risk.rs",
            "schedule_risk",
            "\"histogram_truncated\"",
        ),
    ),
    (
        "domain/src/sinks.rs",
        "mask_destination",
        1,
        Says::NotCut("the last four characters of an address"),
    ),
    (
        "domain/src/task_rollup.rs",
        "refused_parents",
        1,
        Says::NotCut("ends when a round refused nothing more"),
    ),
    (
        "domain/src/tracker_import.rs",
        "parse_date",
        1,
        Says::NotCut("the length of a date"),
    ),
    (
        "domain/src/validation.rs",
        "inspected",
        1,
        Says::NotCut("a longer list is refused for its length"),
    ),
    (
        "flow_metrics.rs",
        "refresh_scanning",
        1,
        Says::Word("unscanned_plans"),
    ),
    (
        "models/audit_logs.rs",
        "recent",
        1,
        Says::Described("the newest 100 of the audit log"),
    ),
    (
        "models/capabilities.rs",
        "due_actions",
        1,
        Says::Caller("controllers/automation.rs", "sweep_due", "capped"),
    ),
    (
        "models/event_outbox.rs",
        "recent",
        1,
        Says::Described("the newest 100 events"),
    ),
    (
        "models/merge_records.rs",
        "recent",
        1,
        Says::Described("the newest 100 merges"),
    ),
    (
        "models/plans.rs",
        "list_children",
        1,
        Says::NotCut("no route calls it; the caller gives the limit"),
    ),
    (
        "models/plans.rs",
        "list_paged",
        1,
        Says::Caller("controllers/plans.rs", "list", "cursor"),
    ),
    (
        "models/plans.rs",
        "search_paged",
        1,
        Says::NotCut("no route calls it; the caller gives the window"),
    ),
    (
        "models/plans.rs",
        "ancestor_pids",
        1,
        Says::NotCut("the 64 plans above one, as deep as plans are walked anywhere"),
    ),
    (
        "models/plans.rs",
        "ancestor_pids_on",
        1,
        Says::NotCut("the 64 plans above one, as deep as plans are walked anywhere"),
    ),
    (
        "observability.rs",
        "path_area",
        1,
        Says::NotCut("the first two parts of a path, for a log label"),
    ),
    (
        "search/mod.rs",
        "shared_places",
        2,
        Says::Described(
            "the caller gives the number of candidates: check-duplicates says it scores the nearest 200, and an import row is compared with 50, where the best match decides, not the number; identifiers come first and every fourth place after them is for the character pairs",
        ),
    ),
    (
        "streaming.rs",
        "recent",
        1,
        Says::Described("the newest 100 events"),
    ),
    (
        "tasks/search.rs",
        "fill",
        1,
        Says::NotCut("one page of a loop that reads every plan there was at its start"),
    ),
    (
        "tasks/search.rs",
        "look",
        1,
        Says::NotCut("one page of a loop that reads every plan changed since the last look"),
    ),
    (
        "tba/cumulative.rs",
        "cumulative_flow",
        1,
        Says::NotCut("400 samples, and the route takes at most 365 days of one a day"),
    ),
    (
        "tba/gauges.rs",
        "flow_metric_rows",
        1,
        Says::Word("dropped_plans"),
    ),
    (
        "tba/rollup.rs",
        "walk_descendants",
        1,
        Says::Word("truncated"),
    ),
    (
        "webhooks.rs",
        "send",
        1,
        Says::NotCut("takes one delivery off a queue; not a limit"),
    ),
];

/// The functions of `source` that cut rows, with how often, and the text of every function (tests left out).
pub(super) fn cuts_of(source: &str) -> (BTreeMap<String, usize>, BTreeMap<String, String>) {
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut joined: BTreeMap<String, String> = BTreeMap::new();
    let mut name = String::from("-");
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        let code = line.trim();
        if code == "#[cfg(test)]" {
            skip_item(&line[..line.len() - line.trim_start().len()], &mut lines);
            continue;
        }
        if code.starts_with("//") {
            continue;
        }
        if let Some(found) = item_name(line) {
            name = found;
        }
        let text = texts.entry(name.clone()).or_default();
        text.push_str(line);
        text.push('\n');
        // One line of code for each function, so that a statement written over several is one: a chain has no gaps, and
        // a text that goes on in the next line does so here.
        let all = joined.entry(name.clone()).or_default();
        if !code.starts_with('.') {
            all.push(' ');
        }
        all.push_str(uncommented(code).trim_end_matches('\\').trim_end());
    }
    let cuts = joined
        .into_iter()
        .map(|(name, code)| {
            let places = limits(&code)
                + fetches(&code)
                + takes(&code)
                + truncates(&code)
                + first_chunks(&code)
                + words(&code, "row_number() over").len()
                + while_shorter(&code)
                + stops(&code);
            (name, places)
        })
        .filter(|(_, places)| *places > 0)
        .collect();
    (cuts, texts)
}

/// Passes over the item that a `#[cfg(test)]` at `margin` is on: as rustfmt writes it, it ends at the first line of the same
/// margin that closes a brace, or that ends in a semicolon before any brace is opened.
fn skip_item<'a>(margin: &str, lines: &mut impl Iterator<Item = &'a str>) {
    for line in lines {
        let Some(code) = line.strip_prefix(margin) else {
            continue;
        };
        if code.starts_with('}') || (!code.starts_with(' ') && code.ends_with([';', '}'])) {
            return;
        }
    }
}

/// `code` without a comment at its end.
fn uncommented(code: &str) -> &str {
    code.match_indices(" // ")
        .find(|(at, _)| code[..*at].matches('"').count().is_multiple_of(2))
        .map_or(code, |(at, _)| code[..at].trim_end())
}

/// The name of the function that `line` starts, or of the constant when it is at the margin.
fn item_name(line: &str) -> Option<String> {
    let code = line.trim_start();
    let code = match code.strip_prefix("pub") {
        Some(rest) => rest
            .trim_start_matches("(crate)")
            .trim_start_matches("(super)"),
        None => code,
    }
    .trim_start();
    let word = |rest: &str| -> String {
        rest.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    };
    let bare = code
        .trim_start_matches("const ")
        .trim_start_matches("async ");
    if let Some(rest) = bare.strip_prefix("fn ") {
        return Some(word(rest));
    }
    if line.starts_with(' ') {
        return None;
    }
    code.strip_prefix("const ").map(word)
}

/// The places in `code` where `word` stands alone, in any case, with what is before and after it.
fn words<'a>(code: &'a str, word: &str) -> Vec<(&'a str, &'a str)> {
    let of_a_name = |c: char| c.is_alphanumeric() || c == '_';
    code.to_ascii_lowercase()
        .match_indices(word)
        .map(|(at, found)| {
            (
                &code[..at],
                &code[at..at + found.len()],
                &code[at + found.len()..],
            )
        })
        .filter(|(before, _, after)| !before.ends_with(of_a_name) && !after.starts_with(of_a_name))
        .map(|(before, _, after)| (before, after))
        .collect()
}

/// Whether `rest` starts with the number 1.
fn is_one(rest: &str) -> bool {
    rest.strip_prefix('1')
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// How many times `code` has the SQL word `LIMIT`, in any case, with something other than 1 after it: a number, a
/// parameter, or the end of this text. In a sentence another word follows, and a field's name has no space after it.
fn limits(code: &str) -> usize {
    words(code, "limit")
        .into_iter()
        .filter(|(before, after)| {
            let rest = after.trim_start();
            let upper = code[before.len()..].starts_with("LIMIT");
            (after.starts_with(' ') || (upper && after.starts_with('"')))
                && !is_one(rest)
                && (rest.starts_with(|c: char| c.is_ascii_digit() || ['$', '"'].contains(&c))
                    || (upper && rest.starts_with('{')))
        })
        .count()
}

/// How many times `code` has the other way to write it, `FETCH FIRST 5 ROWS ONLY`, other than of one row.
fn fetches(code: &str) -> usize {
    ["fetch first", "fetch next"]
        .iter()
        .flat_map(|word| words(code, word))
        .filter(|(_, after)| {
            let rest = after.trim_start();
            !is_one(rest) && !rest.to_ascii_lowercase().starts_with("row")
        })
        .count()
}

/// How many times `code` takes the first of some rows; the first characters of a text are not rows.
fn takes(code: &str) -> usize {
    code.match_indices(".take(")
        .filter(|(at, found)| {
            !code[..*at].ends_with(".chars()") && !code[at + found.len()..].starts_with(')')
        })
        .count()
}

/// How many times `code` cuts a list that is already read.
fn truncates(code: &str) -> usize {
    [".truncate(", "cut(&mut ", ".split_off("]
        .iter()
        .flat_map(|cut| code.match_indices(cut))
        .filter(|(at, _)| !code[..*at].ends_with("fn "))
        .count()
}

/// How many times `code` cuts a list in pieces and keeps the first.
fn first_chunks(code: &str) -> usize {
    code.match_indices(".chunks(")
        .filter(|(at, found)| {
            let rest = &code[at + found.len()..];
            let mut open = 1_usize;
            let end = rest.find(|c| {
                match c {
                    '(' => open += 1,
                    ')' => open -= 1,
                    _ => {}
                }
                open == 0
            });
            end.is_some_and(|end| rest[end..].starts_with(").next()"))
        })
        .count()
}

/// How many times `code` compares the length of a list and stops there: a loop with a limit.
fn stops(code: &str) -> usize {
    [".len() >= ", ".len() > ", ".len() == "]
        .iter()
        .flat_map(|compared| code.match_indices(compared))
        .filter(|(at, _)| {
            let rest = &code[*at..];
            let Some(open) = rest.find(" { ") else {
                return false;
            };
            let next = &rest[open + 3..];
            let leaves = ["break;", "continue;", "truncated = true;"]
                .iter()
                .any(|leave| next.starts_with(leave))
                || (next.starts_with("return ")
                    && !next.starts_with("return Err")
                    && !next.starts_with("return Ok(None"));
            !rest[..open].contains(';') && leaves
        })
        .count()
}

/// How many times `code` goes on, or adds to a list, only while it is shorter than a limit.
fn while_shorter(code: &str) -> usize {
    ["while ", "if "]
        .iter()
        .flat_map(|word| code.match_indices(word).map(move |(at, _)| (*word, at)))
        .filter(|(word, at)| {
            let rest = &code[*at..];
            let Some(open) = rest.find(" { ") else {
                return false;
            };
            let adds = rest[open + 3..]
                .split(['(', ' '])
                .next()
                .and_then(|call| call.rsplit_once('.'))
                .is_some_and(|(_, name)| name == "push");
            rest[..open].contains(".len() < ")
                && !rest[..open].contains(';')
                && (*word == "while " || adds)
        })
        .count()
}

/// Every Rust file under `dir`.
pub(super) fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a readable directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn every_limit_has_a_line_that_says_what_the_answer_says() {
    let service = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    sources(&service.join("src"), &mut files);
    sources(&service.join("domain/src"), &mut files);
    let mut handlers = BTreeMap::new();
    let mut found: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut texts: BTreeMap<(String, String), String> = BTreeMap::new();
    for path in files {
        let source = std::fs::read_to_string(&path).expect("a readable file");
        let file = path
            .strip_prefix(service)
            .expect("under the service")
            .to_string_lossy()
            .replace('\\', "/");
        let file = file.strip_prefix("src/").unwrap_or(&file).to_string();
        // The handler can move or change name. The public route and the number of cuts must stay.
        let mut route = None;
        for line in source.lines() {
            let code = line.trim();
            if let Some(doc) = code.strip_prefix("/// `")
                && let Some((path, _)) = doc.split_once('`')
                && CUTS
                    .iter()
                    .any(|(key, _, _, _)| *key == path && key.starts_with("GET "))
            {
                route = Some(path);
            } else if !code.starts_with("///")
                && !code.starts_with("#[")
                && let Some(path) = route.take()
                && let Some(name) = item_name(line)
            {
                let previous = handlers.insert(path.to_owned(), (file.clone(), name));
                assert!(previous.is_none(), "{path} has two handlers");
            }
        }
        let (cuts, functions) = cuts_of(&source);
        found.extend(cuts.into_iter().map(|(name, n)| ((file.clone(), name), n)));
        texts.extend(
            functions
                .into_iter()
                .map(|(name, text)| ((file.clone(), name), text)),
        );
    }
    let mut wrong = Vec::new();
    for (file, name, places, says) in CUTS {
        let key = if file.starts_with("GET ") {
            handlers
                .remove(*file)
                .unwrap_or_else(|| panic!("missing handler for {file}"))
        } else {
            ((*file).to_string(), (*name).to_string())
        };
        match found.remove(&key) {
            None => wrong.push(format!("{file} {name}: cuts nothing now; take its line out")),
            Some(n) if n != *places => wrong.push(format!(
                "{file} {name}: {n} places cut rows and its line says {places}; what does the answer say of the new one?"
            )),
            Some(_) => {}
        }
        let (at, word) = match says {
            Says::Word(word) => (key, *word),
            Says::Caller(file, name, word) => ((file.to_string(), name.to_string()), *word),
            Says::Described(why) | Says::NotCut(why) => {
                assert!(!why.is_empty(), "{file} {name}: give the reason");
                continue;
            }
        };
        if !texts.get(&at).is_some_and(|text| text.contains(word)) {
            wrong.push(format!("{} {}: does not say {word}", at.0, at.1));
        }
    }
    for ((file, name), n) in found {
        wrong.push(format!(
            "{file} {name}: {n} place(s) cut rows; decide what the answer says when it stops, and add a line"
        ));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_scan_sees_each_way_to_cut_and_passes_over_what_is_not_one() {
    let source = r#"
/// At most, with LIMIT 7 in a comment.
const BY_AGE: &str = "SELECT 1 LIMIT 10";
#[cfg(test)]
use some::helper;
async fn one() {
    sqlx::query("SELECT 1 LIMIT 1"); // LIMIT 9, says the comment
    sqlx::query("SELECT 1 limit 1");
    sqlx::query("SELECT 1 FETCH FIRST ROW ONLY");
    title.chars().take(5);
    title
        .chars()
        .take(5);
    slot.take();
    within(q.limit, "limit", 5);
    refuse("the limit is 5");
    let limit = limit;
    if at > limit {
        return at;
    }
}
#[cfg(test)]
mod early_tests {
    fn in_a_test() {
        rows.truncate(5);
    }
}
pub(crate) fn many() {
    q.push(" LIMIT ").push_bind(n);
    rows.iter().take(5);
    rows.truncate(5);
    let more = super::cut(&mut rows, 5);
    if rows.len() >= 5 {
        break;
    }
    if rows.len() > 5 {
        return Err(too_many());
    }
}
fn in_sql() {
    sqlx::query("SELECT 1 limit 5");
    sqlx::query(
        "SELECT 1 LIMIT
         $1",
    );
    sqlx::query("SELECT 1 LIMIT \
                 $1");
    sqlx::query("(SELECT 1 LIMIT 5) UNION (SELECT 2 LIMIT 6)");
    sqlx::query("SELECT 1 FETCH FIRST 5 ROWS ONLY");
    sqlx::query("SELECT 1 fetch next $1 rows only");
    sqlx::query("SELECT row_number() OVER (ORDER BY id) AS place");
    format!("SELECT 1 LIMIT {n}");
}
fn in_lists() {
    rows.chunks(size(5)).next();
    rows
        .chunks(5)
        .next();
    for part in rows.chunks(5) {}
    if first.is_none()
        && rows.len() >= 5
    {
        continue;
    }
    while at < end && rows.len() < 5 {
        rows.push(1);
    }
    if rows.len() < 5 {
        rows.push(1);
    }
    if rows.len() < 5 {
        return Err(too_few());
    }
    while at < rows.len() {}
}
fn cut(&mut self) {}
#[cfg(test)]
mod tests {
    fn in_a_test() {
        rows.truncate(5);
    }
}
fn after_the_tests() {
    rows.truncate(5);
}
"#;
    let (cuts, _) = cuts_of(source);
    let found: Vec<(&str, usize)> = cuts.iter().map(|(name, n)| (name.as_str(), *n)).collect();
    assert_eq!(
        found,
        [
            ("BY_AGE", 1),
            ("after_the_tests", 1),
            ("in_lists", 5),
            ("in_sql", 9),
            ("many", 5)
        ]
    );
}
