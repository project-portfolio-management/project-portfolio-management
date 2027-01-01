//! Meetings (NC-14): an agenda before, minutes and outcomes after, linked to the plan's items. The rules and the
//! printable text. DB-free, unit-tested.
//!
//! A meeting is `planned`, then `held` or `cancelled`; a held or cancelled meeting is a record and is not edited.
//! The printable text states the meeting's own dates and never the moment it was rendered, so two renders of the same
//! meeting are byte-identical (the PDF writer is deterministic, [`crate::pdf`]).

use serde::{Deserialize, Serialize};

/// The most agenda items, and the most outcomes, one meeting holds.
pub const MAX_ITEMS: usize = 50;
/// The longest title, in characters.
pub const MAX_TITLE: usize = 200;
/// The longest agenda item or outcome text, in characters.
pub const MAX_TEXT: usize = 500;
/// The longest minutes, in characters.
pub const MAX_MINUTES: usize = 20_000;
/// The longest forum name, in characters (OF-12).
pub const MAX_FORUM: usize = 120;
/// The longest text for each part of a five-part decision paper, in characters (OF-12).
pub const MAX_PAPER_PART: usize = 2_000;
/// The most decision papers attached to one meeting (OF-12).
pub const MAX_PAPERS: usize = 25;
/// Allowed confidence levels in the evidence of a five-part paper (OF-12).
pub const EVIDENCE_CONFIDENCES: &[&str] = &["low", "medium", "high", "not_stated"];
/// What an outcome is.
pub const OUTCOME_KINDS: &[&str] = &["decision", "action", "note"];
/// The plan items an agenda item or outcome may point at. Each names a record of the same plan.
pub const LINK_KINDS: &[&str] = &[
    "task",
    "risk",
    "issue",
    "milestone",
    "change_request",
    "cutover_decision",
];

/// A pointer from an agenda item or outcome to a record of the plan.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, schemars::JsonSchema)]
pub struct Link {
    /// One of [`LINK_KINDS`].
    pub kind: String,
    /// The record's `pid`.
    pub pid: uuid::Uuid,
}

/// One agenda item as given.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub struct AgendaIn {
    /// What is to be discussed.
    pub text: String,
    /// The plan record it concerns, if any.
    #[serde(default)]
    pub link: Option<Link>,
}

/// One outcome as given.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
pub struct OutcomeIn {
    /// `decision`, `action` or `note`.
    pub kind: String,
    /// What was decided, to be done, or noted.
    pub text: String,
    /// The plan record it concerns, if any.
    #[serde(default)]
    pub link: Option<Link>,
}

/// One five-part decision paper attached to a meeting (OF-12).
///
/// The service records the five structured parts without reading or summarizing external paper text.
#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PaperIn {
    /// Short paper title (up to 200 characters).
    pub title: String,
    /// Part 1: the decision wanted from the forum (1–2000 characters).
    pub decision_wanted: String,
    /// Part 2: the options considered (1–2000 characters).
    pub options: String,
    /// Part 3: the exposure — risks, costs, or operational impact (1–2000 characters).
    pub exposure: String,
    /// Part 4: confidence in the evidence (`low`, `medium`, `high`, or `not_stated`).
    pub evidence_confidence: String,
    /// Part 5: what happens if nothing is decided (1–2000 characters).
    pub if_nothing_decided: String,
    /// Optional plan record the paper concerns (for follow-through and multi-forum tracking).
    #[serde(default)]
    pub link: Option<Link>,
}

/// Validate and trim an optional forum label on a meeting (OF-12).
///
/// # Errors
///
/// When a provided forum name is blank or longer than [`MAX_FORUM`] characters.
pub fn validate_forum(raw: Option<&str>) -> Result<Option<String>, String> {
    let Some(s) = raw else {
        return Ok(None);
    };
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err("forum cannot be blank when provided".to_string());
    }
    if trimmed.chars().count() > MAX_FORUM {
        return Err(format!("forum must be at most {MAX_FORUM} characters"));
    }
    Ok(Some(trimmed.to_string()))
}

/// Append a message when a required paper part is blank or exceeds [`MAX_PAPER_PART`] characters.
fn paper_part_problem(field: &str, text: &str, out: &mut Vec<String>) {
    if text.trim().is_empty() || text.chars().count() > MAX_PAPER_PART {
        out.push(format!(
            "{field} is required (up to {MAX_PAPER_PART} characters)"
        ));
    }
}

/// Everything wrong with a five-part decision paper (OF-12).
#[must_use]
pub fn problems_paper(p: &PaperIn) -> Vec<String> {
    let mut out = Vec::new();
    if p.title.trim().is_empty() || p.title.chars().count() > MAX_TITLE {
        out.push(format!("title is required (up to {MAX_TITLE} characters)"));
    }
    paper_part_problem("decision_wanted", &p.decision_wanted, &mut out);
    paper_part_problem("options", &p.options, &mut out);
    paper_part_problem("exposure", &p.exposure, &mut out);
    if !EVIDENCE_CONFIDENCES.contains(&p.evidence_confidence.as_str()) {
        out.push(format!(
            "evidence_confidence must be one of {}",
            EVIDENCE_CONFIDENCES.join(", ")
        ));
    }
    paper_part_problem("if_nothing_decided", &p.if_nothing_decided, &mut out);
    link_problem("a paper's", p.link.as_ref(), &mut out);
    out
}

/// Whether a linked action task's status counts as closed (so no longer reported as an open action).
#[must_use]
pub fn is_terminal_task_status(status: Option<&str>) -> bool {
    status.is_some_and(|s| {
        matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "done" | "completed" | "cancelled" | "canceled" | "closed"
        )
    })
}

/// Minimal meeting fact fed into pure OF-12 follow-through derivation.
#[derive(Debug, Clone)]
pub struct FollowThroughMeeting {
    /// Meeting UUID.
    pub pid: uuid::Uuid,
    /// Owning plan UUID.
    pub plan_pid: uuid::Uuid,
    /// Owning plan display name.
    pub plan_name: String,
    /// Meeting title.
    pub title: String,
    /// Optional governance forum name.
    pub forum: Option<String>,
    /// `planned` or `held` (cancelled meetings are excluded before derivation).
    pub status: String,
    /// ISO date when held, if held.
    pub held_on: Option<String>,
}

/// Minimal agenda/outcome fact fed into pure OF-12 follow-through derivation.
#[derive(Debug, Clone)]
pub struct FollowThroughItem {
    /// Owning meeting UUID.
    pub meeting_pid: uuid::Uuid,
    /// `agenda` or `outcome`.
    pub part: String,
    /// `decision`, `action`, or `note` for outcomes; `None` for agenda items.
    pub outcome_kind: Option<String>,
    /// Item text.
    pub text: String,
    /// Optional linked record kind.
    pub link_kind: Option<String>,
    /// Optional linked record UUID.
    pub link_pid: Option<uuid::Uuid>,
}

/// Minimal paper fact fed into pure OF-12 follow-through derivation.
#[derive(Debug, Clone)]
pub struct FollowThroughPaper {
    /// Paper UUID.
    pub pid: uuid::Uuid,
    /// Owning meeting UUID.
    pub meeting_pid: uuid::Uuid,
    /// Paper title.
    pub title: String,
    /// Optional linked record kind.
    pub link_kind: Option<String>,
    /// Optional linked record UUID.
    pub link_pid: Option<uuid::Uuid>,
}

/// Task completion state for an action outcome's linked task (from `meeting_tasks` or direct link).
#[derive(Debug, Clone)]
pub struct TaskCompletion {
    /// Task UUID.
    pub task_pid: uuid::Uuid,
    /// Current task status token, if present.
    pub status: Option<String>,
    /// Whether `tasks.done_at IS NOT NULL` (covers custom workflows).
    pub done_at_set: bool,
    /// Whether the task row is soft-deleted (OF-P2: never silently closes an action).
    pub deleted: bool,
}

/// One held-meeting item or unlinked five-part paper with no matching `decision` outcome.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UnconcludedItem {
    /// Owning plan UUID.
    pub plan_pid: uuid::Uuid,
    /// Owning plan name.
    pub plan_name: String,
    /// Held meeting UUID.
    pub meeting_pid: uuid::Uuid,
    /// Held meeting title.
    pub meeting_title: String,
    /// Forum name, if any.
    pub forum: Option<String>,
    /// Date held.
    pub held_on: Option<String>,
    /// Linked plan record, if linked; `None` for an unlinked five-part paper.
    pub link: Option<Link>,
    /// Paper UUID when reporting an unlinked five-part paper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_pid: Option<uuid::Uuid>,
    /// Paper title when reporting an unlinked five-part paper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_title: Option<String>,
    /// Where the item was raised (`agenda` and/or `paper`).
    pub sources: Vec<&'static str>,
}

/// One action outcome from a held meeting whose linked task is absent, open, or soft-deleted.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct OpenActionItem {
    /// Owning plan UUID.
    pub plan_pid: uuid::Uuid,
    /// Owning plan name.
    pub plan_name: String,
    /// Held meeting UUID.
    pub meeting_pid: uuid::Uuid,
    /// Held meeting title.
    pub meeting_title: String,
    /// Forum name, if any.
    pub forum: Option<String>,
    /// Date held.
    pub held_on: Option<String>,
    /// 0-based outcome index within the meeting's outcomes.
    pub outcome_index: i32,
    /// Action text.
    pub text: String,
    /// Optional linked plan record.
    pub link: Option<Link>,
    /// Linked task UUID (from `meeting_tasks` or direct task link), if any.
    pub task_pid: Option<uuid::Uuid>,
    /// Linked task status, if any.
    pub task_status: Option<String>,
    /// True when the linked task was soft-deleted (OF-P2: surfaced explicitly rather than closing the action).
    pub task_deleted: bool,
}

/// One plan record raised across two or more distinct governance forums.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MultiForumItem {
    /// Owning plan UUID.
    pub plan_pid: uuid::Uuid,
    /// Owning plan name.
    pub plan_name: String,
    /// Linked plan record.
    pub link: Link,
    /// Distinct forum names (case-insensitively deduplicated, sorted).
    pub forums: Vec<String>,
    /// Number of distinct meetings across those forums.
    pub meeting_count: usize,
    /// UUIDs of those meetings.
    pub meeting_pids: Vec<uuid::Uuid>,
}

/// Full pure OF-12 follow-through result (before response capping).
#[derive(Debug, Clone, Default)]
pub struct FollowThroughReport {
    /// Held-meeting linked items and unlinked five-part papers with no decision outcome in that meeting.
    pub items_without_conclusion: Vec<UnconcludedItem>,
    /// Held-meeting action outcomes that have no completed linked task.
    pub open_actions: Vec<OpenActionItem>,
    /// Plan records raised across two or more distinct forums.
    pub items_in_multiple_forums: Vec<MultiForumItem>,
}

/// Record open actions and unconcluded items for one held meeting.
fn collect_held_meeting<S1: std::hash::BuildHasher, S2: std::hash::BuildHasher>(
    m: &FollowThroughMeeting,
    m_items: &[&FollowThroughItem],
    m_papers: &[&FollowThroughPaper],
    meeting_task_map: &std::collections::HashMap<(uuid::Uuid, i32), TaskCompletion, S1>,
    direct_task_map: &std::collections::HashMap<uuid::Uuid, TaskCompletion, S2>,
    report: &mut FollowThroughReport,
) {
    use std::collections::{BTreeMap, BTreeSet, HashSet};

    let mut decided_links: HashSet<(&str, uuid::Uuid)> = HashSet::new();
    let mut any_decision = false;
    for (outcome_idx, it) in (0_i32..).zip(m_items.iter().filter(|i| i.part == "outcome")) {
        if it.outcome_kind.as_deref() == Some("decision") {
            any_decision = true;
            if let (Some(lk), Some(lp)) = (it.link_kind.as_deref(), it.link_pid) {
                decided_links.insert((lk, lp));
            }
        }
        if it.outcome_kind.as_deref() == Some("action") {
            let linked = meeting_task_map.get(&(m.pid, outcome_idx)).or_else(|| {
                (it.link_kind.as_deref() == Some("task"))
                    .then_some(it.link_pid)
                    .flatten()
                    .and_then(|tp| direct_task_map.get(&tp))
            });
            let (task_pid, task_status, task_deleted, is_open) = match linked {
                None => (None, None, false, true),
                Some(tc) => {
                    let closed = !tc.deleted
                        && (tc.done_at_set || is_terminal_task_status(tc.status.as_deref()));
                    (Some(tc.task_pid), tc.status.clone(), tc.deleted, !closed)
                }
            };
            if is_open {
                report.open_actions.push(OpenActionItem {
                    plan_pid: m.plan_pid,
                    plan_name: m.plan_name.clone(),
                    meeting_pid: m.pid,
                    meeting_title: m.title.clone(),
                    forum: m.forum.clone(),
                    held_on: m.held_on.clone(),
                    outcome_index: outcome_idx,
                    text: it.text.clone(),
                    link: it.link_kind.as_ref().zip(it.link_pid).map(|(k, p)| Link {
                        kind: k.clone(),
                        pid: p,
                    }),
                    task_pid,
                    task_status,
                    task_deleted,
                });
            }
        }
    }

    let mut raised: BTreeMap<(String, uuid::Uuid), BTreeSet<&'static str>> = BTreeMap::new();
    for it in m_items.iter().filter(|i| i.part == "agenda") {
        if let (Some(lk), Some(lp)) = (&it.link_kind, it.link_pid) {
            raised.entry((lk.clone(), lp)).or_default().insert("agenda");
        }
    }
    for pp in m_papers {
        if let (Some(lk), Some(lp)) = (&pp.link_kind, pp.link_pid) {
            raised.entry((lk.clone(), lp)).or_default().insert("paper");
        } else if !any_decision {
            report.items_without_conclusion.push(UnconcludedItem {
                plan_pid: m.plan_pid,
                plan_name: m.plan_name.clone(),
                meeting_pid: m.pid,
                meeting_title: m.title.clone(),
                forum: m.forum.clone(),
                held_on: m.held_on.clone(),
                link: None,
                paper_pid: Some(pp.pid),
                paper_title: Some(pp.title.clone()),
                sources: vec!["paper"],
            });
        }
    }
    for ((lk, lp), sources) in raised {
        if !decided_links.contains(&(lk.as_str(), lp)) {
            report.items_without_conclusion.push(UnconcludedItem {
                plan_pid: m.plan_pid,
                plan_name: m.plan_name.clone(),
                meeting_pid: m.pid,
                meeting_title: m.title.clone(),
                forum: m.forum.clone(),
                held_on: m.held_on.clone(),
                link: Some(Link { kind: lk, pid: lp }),
                paper_pid: None,
                paper_title: None,
                sources: sources.into_iter().collect(),
            });
        }
    }
}

/// Derive OF-12 follow-through findings purely from meeting, item, paper, and task completion facts.
#[must_use]
pub fn compute_follow_through<S1: std::hash::BuildHasher, S2: std::hash::BuildHasher>(
    meetings: &[FollowThroughMeeting],
    items: &[FollowThroughItem],
    papers: &[FollowThroughPaper],
    meeting_task_map: &std::collections::HashMap<(uuid::Uuid, i32), TaskCompletion, S1>,
    direct_task_map: &std::collections::HashMap<uuid::Uuid, TaskCompletion, S2>,
    forum_filter: Option<&str>,
) -> FollowThroughReport {
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    type ForumKey = (uuid::Uuid, String, uuid::Uuid);
    type ForumBuckets = (BTreeMap<String, String>, BTreeSet<uuid::Uuid>);

    let mut items_by_meeting: HashMap<uuid::Uuid, Vec<&FollowThroughItem>> = HashMap::new();
    for it in items {
        items_by_meeting.entry(it.meeting_pid).or_default().push(it);
    }
    let mut papers_by_meeting: HashMap<uuid::Uuid, Vec<&FollowThroughPaper>> = HashMap::new();
    for pp in papers {
        papers_by_meeting
            .entry(pp.meeting_pid)
            .or_default()
            .push(pp);
    }
    let filter_lc = forum_filter.map(|f| f.trim().to_lowercase());
    let mut plan_names: HashMap<uuid::Uuid, &str> = HashMap::new();
    let mut report = FollowThroughReport::default();
    let mut item_forums: BTreeMap<ForumKey, ForumBuckets> = BTreeMap::new();

    for m in meetings {
        plan_names.entry(m.plan_pid).or_insert(m.plan_name.as_str());
        let m_items = items_by_meeting.get(&m.pid).map_or_default(Vec::as_slice);
        let m_papers = papers_by_meeting.get(&m.pid).map_or_default(Vec::as_slice);

        if let Some(forum_label) = m.forum.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let key_forum = forum_label.to_lowercase();
            let linked_agenda = m_items
                .iter()
                .filter(|i| i.part == "agenda")
                .filter_map(|i| i.link_kind.as_ref().zip(i.link_pid));
            let linked_papers = m_papers
                .iter()
                .filter_map(|p| p.link_kind.as_ref().zip(p.link_pid));
            for (lk, lp) in linked_agenda.chain(linked_papers) {
                let entry = item_forums.entry((m.plan_pid, lk.clone(), lp)).or_default();
                entry
                    .0
                    .entry(key_forum.clone())
                    .or_insert_with(|| forum_label.to_string());
                entry.1.insert(m.pid);
            }
        }

        let matches_forum = match &filter_lc {
            Some(f) => m
                .forum
                .as_deref()
                .is_some_and(|mf| mf.trim().to_lowercase() == *f),
            None => true,
        };
        if m.status == "held" && matches_forum {
            collect_held_meeting(
                m,
                m_items,
                m_papers,
                meeting_task_map,
                direct_task_map,
                &mut report,
            );
        }
    }

    for ((plan_pid, lk, lp), (forums_map, m_pids)) in item_forums {
        if forums_map.len() < 2 {
            continue;
        }
        if let Some(f) = &filter_lc
            && !forums_map.contains_key(f)
        {
            continue;
        }
        let forums: Vec<String> = forums_map.into_values().collect();
        report.items_in_multiple_forums.push(MultiForumItem {
            plan_pid,
            plan_name: plan_names
                .get(&plan_pid)
                .copied()
                .unwrap_or_default()
                .to_string(),
            link: Link { kind: lk, pid: lp },
            forums,
            meeting_count: m_pids.len(),
            meeting_pids: m_pids.into_iter().collect(),
        });
    }

    report
}

/// Append a message when an agenda or outcome line is blank or longer than `MAX_TEXT` characters (counted as characters, not bytes).
fn text_problem(what: &str, text: &str, out: &mut Vec<String>) {
    if text.trim().is_empty() || text.chars().count() > MAX_TEXT {
        out.push(format!(
            "{what} text is required (up to {MAX_TEXT} characters)"
        ));
    }
}

/// Append a message when a line links to a record kind outside `LINK_KINDS`; no link at all is fine.
fn link_problem(what: &str, link: Option<&Link>, out: &mut Vec<String>) {
    if let Some(l) = link
        && !LINK_KINDS.contains(&l.kind.as_str())
    {
        out.push(format!(
            "{what} link kind is one of {}",
            LINK_KINDS.join(", ")
        ));
    }
}

/// Everything wrong with a new meeting.
#[must_use]
pub fn problems_planned(title: &str, agenda: &[AgendaIn]) -> Vec<String> {
    let mut out = Vec::new();
    if title.trim().is_empty() || title.chars().count() > MAX_TITLE {
        out.push(format!("title is required (up to {MAX_TITLE} characters)"));
    }
    if agenda.len() > MAX_ITEMS {
        out.push(format!("an agenda holds at most {MAX_ITEMS} items"));
    }
    for a in agenda {
        text_problem("an agenda item's", &a.text, &mut out);
        link_problem("an agenda item's", a.link.as_ref(), &mut out);
    }
    out
}

/// Everything wrong with the record of a meeting held.
#[must_use]
pub fn problems_held(minutes: &str, outcomes: &[OutcomeIn]) -> Vec<String> {
    let mut out = Vec::new();
    if minutes.trim().is_empty() || minutes.chars().count() > MAX_MINUTES {
        out.push(format!(
            "minutes are required (up to {MAX_MINUTES} characters)"
        ));
    }
    if outcomes.len() > MAX_ITEMS {
        out.push(format!("a meeting holds at most {MAX_ITEMS} outcomes"));
    }
    for o in outcomes {
        if !OUTCOME_KINDS.contains(&o.kind.as_str()) {
            out.push(format!(
                "an outcome's kind is one of {}",
                OUTCOME_KINDS.join(", ")
            ));
        }
        text_problem("an outcome's", &o.text, &mut out);
        link_problem("an outcome's", o.link.as_ref(), &mut out);
    }
    out.dedup();
    out
}

/// One printed line item: its text and what it points at, already described.
#[derive(Debug, Clone)]
pub struct Line {
    /// `decision`, `action`, `note` for an outcome; empty for an agenda item.
    pub kind: String,
    /// The text.
    pub text: String,
    /// A description of the linked record, e.g. `task: Build the API`.
    pub link: Option<String>,
}

/// What the printed meeting holds.
#[derive(Debug, Clone)]
pub struct Printable {
    /// The plan's name.
    pub plan: String,
    /// The meeting title.
    pub title: String,
    /// `planned`, `held` or `cancelled`.
    pub status: String,
    /// The date it was scheduled for.
    pub scheduled_on: String,
    /// The date it was held, when it was.
    pub held_on: Option<String>,
    /// The agenda, in order.
    pub agenda: Vec<Line>,
    /// The minutes, when held.
    pub minutes: Option<String>,
    /// The outcomes, in order.
    pub outcomes: Vec<Line>,
}

/// Append one numbered section of the plain-text minutes: heading, then each line with its kind tag and linked record, or `(none)` when the list is empty.
fn items(heading: &str, lines: &[Line], out: &mut Vec<String>) {
    out.push(String::new());
    out.push(heading.to_string());
    if lines.is_empty() {
        out.push("  (none)".to_string());
    }
    for (i, l) in lines.iter().enumerate() {
        let kind = if l.kind.is_empty() {
            String::new()
        } else {
            format!("[{}] ", l.kind)
        };
        out.push(format!("  {}. {kind}{}", i + 1, l.text));
        if let Some(link) = &l.link {
            out.push(format!("      about {link}"));
        }
    }
}

/// The lines of the printed meeting.
#[must_use]
pub fn lines(p: &Printable) -> Vec<String> {
    let mut out = vec![
        format!("Plan: {}", p.plan),
        format!("Status: {}", p.status),
        format!("Scheduled for: {}", p.scheduled_on),
    ];
    if let Some(h) = &p.held_on {
        out.push(format!("Held on: {h}"));
    }
    items("Agenda", &p.agenda, &mut out);
    if let Some(m) = &p.minutes {
        out.push(String::new());
        out.push("Minutes".to_string());
        out.extend(m.lines().map(|l| format!("  {l}")));
        items("Outcomes", &p.outcomes, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agenda(text: &str) -> AgendaIn {
        AgendaIn {
            text: text.into(),
            link: None,
        }
    }

    #[test]
    fn a_new_meeting_needs_a_title_and_agenda_items_with_text_and_a_known_link() {
        assert!(problems_planned("Kick-off", &[agenda("Scope")]).is_empty());
        assert!(
            problems_planned("Kick-off", &[]).is_empty(),
            "an agenda may be empty"
        );
        assert_eq!(problems_planned("  ", &[agenda("")]).len(), 2);
        let bad = AgendaIn {
            text: "x".into(),
            link: Some(Link {
                kind: "plan".into(),
                pid: uuid::Uuid::nil(),
            }),
        };
        assert!(problems_planned("T", &[bad])[0].contains("link kind"));
        let many: Vec<AgendaIn> = (0..=MAX_ITEMS).map(|_| agenda("x")).collect();
        assert!(problems_planned("T", &many)[0].contains("at most"));
    }

    #[test]
    fn a_held_meeting_needs_minutes_and_outcomes_of_a_known_kind() {
        let ok = OutcomeIn {
            kind: "decision".into(),
            text: "Go".into(),
            link: None,
        };
        assert!(problems_held("We met.", std::slice::from_ref(&ok)).is_empty());
        assert_eq!(problems_held("", &[]).len(), 1);
        let bad = OutcomeIn {
            kind: "vote".into(),
            ..ok
        };
        assert!(problems_held("m", &[bad])[0].contains("kind is one of"));
    }

    /// The meeting printed in the golden test: one of each part, and a link.
    fn golden_meeting() -> Printable {
        Printable {
            plan: "Apollo".into(),
            title: "Gate 2 review".into(),
            status: "held".into(),
            scheduled_on: "2026-11-02".into(),
            held_on: Some("2026-11-03".into()),
            agenda: vec![
                Line {
                    kind: String::new(),
                    text: "Is the budget still right?".into(),
                    link: Some("milestone: Beta".into()),
                },
                Line {
                    kind: String::new(),
                    text: "Open risks".into(),
                    link: None,
                },
            ],
            minutes: Some("The sponsor attended.\nThe budget holds for one more quarter.".into()),
            outcomes: vec![
                Line {
                    kind: "decision".into(),
                    text: "Continue to gate 3".into(),
                    link: Some("change_request: Extend scope".into()),
                },
                Line {
                    kind: "action".into(),
                    text: "Re-baseline the schedule (by the lead)".into(),
                    link: Some("task: Re-plan".into()),
                },
            ],
        }
    }

    /// The PDF of a fixed meeting equals the file in `tests/fixtures`, byte for byte. Regenerate with
    /// `UPDATE_GOLDEN=1 cargo test -p project-portfolio-management-domain --lib meetings` after a deliberate change to the layout, and look at the file.
    #[test]
    fn the_printed_meeting_matches_the_golden_pdf() {
        let bytes = crate::pdf::render("Meeting: Gate 2 review", &lines(&golden_meeting()));
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/meeting-golden.pdf");
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(&path, &bytes).expect("write the golden file");
        }
        let golden = std::fs::read(&path)
            .expect("tests/fixtures/meeting-golden.pdf; regenerate with UPDATE_GOLDEN=1");
        assert!(
            bytes == golden,
            "the rendered meeting differs from the golden file; if the change is deliberate, rerun with UPDATE_GOLDEN=1"
        );
        let text = crate::pdf::text_of(&golden);
        assert!(
            text.contains("Continue to gate 3") && text.contains("Held on: 2026-11-03"),
            "{text}"
        );
    }

    #[test]
    fn the_printed_lines_state_the_agenda_and_only_a_held_meeting_has_minutes_and_outcomes() {
        let mut p = Printable {
            plan: "Apollo".into(),
            title: "Kick-off".into(),
            status: "planned".into(),
            scheduled_on: "2026-11-02".into(),
            held_on: None,
            agenda: vec![Line {
                kind: String::new(),
                text: "Scope".into(),
                link: Some("task: Build".into()),
            }],
            minutes: None,
            outcomes: vec![],
        };
        let planned = lines(&p).join("\n");
        assert!(planned.contains("1. Scope") && planned.contains("about task: Build"));
        assert!(!planned.contains("Minutes") && !planned.contains("Outcomes"));
        p.status = "held".into();
        p.held_on = Some("2026-11-02".into());
        p.minutes = Some("We agreed.\nGo.".into());
        p.outcomes = vec![Line {
            kind: "decision".into(),
            text: "Go ahead".into(),
            link: None,
        }];
        let held = lines(&p).join("\n");
        assert!(held.contains("Held on: 2026-11-02") && held.contains("  Go."));
        assert!(held.contains("1. [decision] Go ahead"));
    }

    #[test]
    fn every_meeting_limit_is_inclusive() {
        let full: Vec<AgendaIn> = (0..MAX_ITEMS)
            .map(|_| agenda(&"a".repeat(MAX_TEXT)))
            .collect();
        assert!(problems_planned(&"t".repeat(MAX_TITLE), &full).is_empty());
        assert_eq!(problems_planned(&"t".repeat(MAX_TITLE + 1), &[]).len(), 1);
        assert_eq!(
            problems_planned("T", &[agenda(&"a".repeat(MAX_TEXT + 1))]).len(),
            1
        );
        let outcome = |text: &str| OutcomeIn {
            kind: "note".into(),
            text: text.into(),
            link: None,
        };
        let held: Vec<OutcomeIn> = (0..MAX_ITEMS).map(|_| outcome("ok")).collect();
        assert!(problems_held(&"m".repeat(MAX_MINUTES), &held).is_empty());
        assert_eq!(problems_held(&"m".repeat(MAX_MINUTES + 1), &[]).len(), 1);
        let over: Vec<OutcomeIn> = (0..=MAX_ITEMS).map(|_| outcome("ok")).collect();
        assert_eq!(problems_held("m", &over).len(), 1);
    }

    #[test]
    fn forum_and_five_part_paper_validation() {
        assert_eq!(validate_forum(None), Ok(None));
        assert_eq!(
            validate_forum(Some("  Programme Board  ")),
            Ok(Some("Programme Board".to_string()))
        );
        assert!(validate_forum(Some("   ")).is_err());
        assert!(validate_forum(Some(&"f".repeat(MAX_FORUM + 1))).is_err());
        assert_eq!(
            validate_forum(Some(&"f".repeat(MAX_FORUM))),
            Ok(Some("f".repeat(MAX_FORUM)))
        );

        let valid = PaperIn {
            title: "t".repeat(MAX_TITLE),
            decision_wanted: "d".repeat(MAX_PAPER_PART),
            options: "1. Award now; 2. Re-tender".into(),
            exposure: "2 month schedule slip if delayed".into(),
            evidence_confidence: "medium".into(),
            if_nothing_decided: "Current contract lapses on 30 June".into(),
            link: None,
        };
        assert!(problems_paper(&valid).is_empty());

        let too_long_title = PaperIn {
            title: "t".repeat(MAX_TITLE + 1),
            ..valid.clone()
        };
        assert_eq!(problems_paper(&too_long_title).len(), 1);

        let invalid = PaperIn {
            title: " ".into(),
            decision_wanted: String::new(),
            options: "x".repeat(MAX_PAPER_PART + 1),
            exposure: String::new(),
            evidence_confidence: "certain".into(),
            if_nothing_decided: String::new(),
            link: Some(Link {
                kind: "bogus".into(),
                pid: uuid::Uuid::nil(),
            }),
        };
        let probs = problems_paper(&invalid);
        assert_eq!(probs.len(), 7, "{probs:?}");

        assert!(!is_terminal_task_status(None));
        assert!(!is_terminal_task_status(Some("in_progress")));
        assert!(is_terminal_task_status(Some("done")));
        assert!(is_terminal_task_status(Some("Completed")));
        assert!(is_terminal_task_status(Some("cancelled")));
    }

    #[test]
    fn follow_through_derives_unconcluded_and_multi_forum_items() {
        use std::collections::HashMap;
        let (plan, m1, m2) = (
            uuid::Uuid::from_u128(1),
            uuid::Uuid::from_u128(10),
            uuid::Uuid::from_u128(11),
        );
        let (t_open, paper_unlinked) = (uuid::Uuid::from_u128(20), uuid::Uuid::from_u128(30));
        let meetings = vec![
            FollowThroughMeeting {
                pid: m1,
                plan_pid: plan,
                plan_name: "Alpha".into(),
                title: "Board #1".into(),
                forum: Some("Programme Board".into()),
                status: "held".into(),
                held_on: Some("2026-11-10".into()),
            },
            FollowThroughMeeting {
                pid: m2,
                plan_pid: plan,
                plan_name: "Alpha".into(),
                title: "Arch #1".into(),
                forum: Some("Design Authority".into()),
                status: "planned".into(),
                held_on: None,
            },
        ];
        let items = vec![
            FollowThroughItem {
                meeting_pid: m1,
                part: "agenda".into(),
                outcome_kind: None,
                text: "Open item".into(),
                link_kind: Some("task".into()),
                link_pid: Some(t_open),
            },
            FollowThroughItem {
                meeting_pid: m2,
                part: "agenda".into(),
                outcome_kind: None,
                text: "Same item in second forum".into(),
                link_kind: Some("task".into()),
                link_pid: Some(t_open),
            },
        ];
        let papers = vec![FollowThroughPaper {
            pid: paper_unlinked,
            meeting_pid: m1,
            title: "Standalone paper".into(),
            link_kind: None,
            link_pid: None,
        }];
        let empty_mt = HashMap::new();
        let empty_direct = HashMap::new();
        let r = compute_follow_through(&meetings, &items, &papers, &empty_mt, &empty_direct, None);
        assert_eq!(r.items_without_conclusion.len(), 2);
        assert!(
            r.items_without_conclusion
                .iter()
                .any(|x| x.paper_pid == Some(paper_unlinked))
        );
        assert_eq!(r.items_in_multiple_forums.len(), 1);
        assert_eq!(
            r.items_in_multiple_forums[0].forums,
            vec!["Design Authority", "Programme Board"]
        );

        let filtered = compute_follow_through(
            &meetings,
            &items,
            &papers,
            &empty_mt,
            &empty_direct,
            Some("design authority"),
        );
        assert!(filtered.items_without_conclusion.is_empty());
        assert_eq!(filtered.items_in_multiple_forums.len(), 1);

        let unrelated = compute_follow_through(
            &meetings,
            &items,
            &papers,
            &empty_mt,
            &empty_direct,
            Some("unrelated forum"),
        );
        assert!(unrelated.items_in_multiple_forums.is_empty());
    }

    #[test]
    fn follow_through_hides_decided_items_and_single_forum_links() {
        use std::collections::HashMap;
        let (plan, m1) = (uuid::Uuid::from_u128(1), uuid::Uuid::from_u128(10));
        let (t_open, t_decided, paper_unlinked) = (
            uuid::Uuid::from_u128(20),
            uuid::Uuid::from_u128(25),
            uuid::Uuid::from_u128(30),
        );
        let meetings = vec![FollowThroughMeeting {
            pid: m1,
            plan_pid: plan,
            plan_name: "Alpha".into(),
            title: "Board #1".into(),
            forum: Some("Programme Board".into()),
            status: "held".into(),
            held_on: Some("2026-11-10".into()),
        }];
        let items = vec![
            FollowThroughItem {
                meeting_pid: m1,
                part: "agenda".into(),
                outcome_kind: None,
                text: "Open item".into(),
                link_kind: Some("task".into()),
                link_pid: Some(t_open),
            },
            FollowThroughItem {
                meeting_pid: m1,
                part: "agenda".into(),
                outcome_kind: None,
                text: "Single-forum decided item".into(),
                link_kind: Some("task".into()),
                link_pid: Some(t_decided),
            },
            FollowThroughItem {
                meeting_pid: m1,
                part: "outcome".into(),
                outcome_kind: Some("decision".into()),
                text: "Approved".into(),
                link_kind: Some("task".into()),
                link_pid: Some(t_decided),
            },
        ];
        let papers = vec![FollowThroughPaper {
            pid: paper_unlinked,
            meeting_pid: m1,
            title: "Standalone paper".into(),
            link_kind: None,
            link_pid: None,
        }];
        let empty_mt = HashMap::new();
        let empty_direct = HashMap::new();
        let r_dec =
            compute_follow_through(&meetings, &items, &papers, &empty_mt, &empty_direct, None);
        assert_eq!(r_dec.items_without_conclusion.len(), 1);
        assert_eq!(
            r_dec.items_without_conclusion[0]
                .link
                .as_ref()
                .map(|l| l.pid),
            Some(t_open)
        );
        assert!(r_dec.items_in_multiple_forums.is_empty());
    }

    #[test]
    fn follow_through_action_closure_respects_done_at_and_soft_delete() {
        use std::collections::HashMap;
        let (plan, m1) = (uuid::Uuid::from_u128(1), uuid::Uuid::from_u128(10));
        let (t_done, t_del) = (uuid::Uuid::from_u128(21), uuid::Uuid::from_u128(22));
        let meetings = vec![FollowThroughMeeting {
            pid: m1,
            plan_pid: plan,
            plan_name: "Alpha".into(),
            title: "Board #1".into(),
            forum: Some("Programme Board".into()),
            status: "held".into(),
            held_on: Some("2026-11-10".into()),
        }];
        let action = |text: &str, link: Option<uuid::Uuid>| FollowThroughItem {
            meeting_pid: m1,
            part: "outcome".into(),
            outcome_kind: Some("action".into()),
            text: text.into(),
            link_kind: link.map(|_| "task".into()),
            link_pid: link,
        };
        let items = vec![
            action("Done via custom workflow done_at", None),
            action("Deleted task stays open", None),
            action("Directly linked done task", Some(t_done)),
            action("Done via terminal status without done_at", None),
            action("Unlinked action stays open", None),
        ];
        let mut mt_map = HashMap::new();
        mt_map.insert(
            (m1, 0),
            TaskCompletion {
                task_pid: t_done,
                status: Some("shipped_custom".into()),
                done_at_set: true,
                deleted: false,
            },
        );
        mt_map.insert(
            (m1, 1),
            TaskCompletion {
                task_pid: t_del,
                status: Some("done".into()),
                done_at_set: true,
                deleted: true,
            },
        );
        mt_map.insert(
            (m1, 3),
            TaskCompletion {
                task_pid: t_done,
                status: Some("done".into()),
                done_at_set: false,
                deleted: false,
            },
        );
        let mut direct_map = HashMap::new();
        direct_map.insert(
            t_done,
            TaskCompletion {
                task_pid: t_done,
                status: Some("done".into()),
                done_at_set: true,
                deleted: false,
            },
        );
        let r = compute_follow_through(&meetings, &items, &[], &mt_map, &direct_map, None);
        assert_eq!(r.open_actions.len(), 2);
        assert!(r.open_actions[0].task_deleted);
        assert_eq!(r.open_actions[1].outcome_index, 4);
        assert!(r.open_actions[1].task_pid.is_none());
    }
}
