//! Field-level validation for incoming `Plan` payloads.
//!
//! The service stores the matcher's `Plan` verbatim, so payload
//! validation is the *service's* responsibility — the matcher is a pure
//! scoring library and performs none. These checks return human-readable
//! problem strings that the controller surfaces as a single `422
//! Unprocessable Entity` (every problem reported at once).
//!
//! ## Rules
//!
//! - **`name`** — required; must not be blank.
//! - **`goals[i].title`** — each goal title must not be blank.
//! - **`identifiers[i].value`** — must not be blank; a `Uuid`-scheme
//!   value must be a valid UUID, a `Uri`-scheme value must look like a URI.
//! - **`parent_ref`** — when present, must be a valid UUID.
//! - **`in_language`** — when present, must look like a BCP-47 tag.
//! - **`keywords[i]` / `tags[i]` / `alternate_names[i]`** — non-blank.
//! - **`relationships[i].plan_id`** — non-blank.
//! - **input-size caps (SEC-M1)** — every scalar text field is bounded at
//!   [`MAX_TEXT_LEN`], every array at [`MAX_ARRAY_LEN`] entries, and every
//!   string entry inside an array at [`MAX_ITEM_LEN`]. The matcher runs
//!   `O(n·m)` string similarity and Jaccard over these fields, so an
//!   unbounded string or array is a CPU/memory denial-of-service vector
//!   (amplified by the check-duplicates scan) — rejected here, before the
//!   record is stored or matched.

use project_portfolio_management_matcher::{IdentifierScheme, Plan, RelationKind};

/// Maximum length, in Unicode scalar values, of any single scalar text
/// field (e.g. `name`, `code`). SEC-M1 denial-of-service guard.
pub const MAX_TEXT_LEN: usize = 1024;

/// Whether `text` has more than `max` characters. Every limit on what a person writes is counted so: counted in bytes,
/// accented and non-Latin text is refused at a half or a third of the length the message states (AU-81).
#[must_use]
pub fn too_long(text: &str, max: usize) -> bool {
    text.chars().count() > max
}

/// Maximum number of entries in any array field (e.g. `keywords`,
/// `identifiers`). SEC-M1 denial-of-service guard.
pub const MAX_ARRAY_LEN: usize = 256;

/// Maximum length, in Unicode scalar values, of any single string entry
/// inside an array field (e.g. a `keywords` entry or a `goals` title).
/// SEC-M1 denial-of-service guard.
pub const MAX_ITEM_LEN: usize = 512;

/// Collect every validation problem for `wi`. An empty vector means the
/// payload is valid. The controller joins these into one `422`.
#[must_use]
pub fn problems(wi: &Plan) -> Vec<String> {
    let mut out = Vec::new();

    if wi.name.trim().is_empty() {
        out.push("name is required".to_string());
    }

    for (i, alt) in inspected(&wi.alternate_names) {
        if alt.trim().is_empty() {
            out.push(format!("alternate_names[{i}]: must not be blank"));
        }
    }

    for (i, goal) in inspected(&wi.goals) {
        if goal.title.trim().is_empty() {
            out.push(format!("goals[{i}]: title must not be blank"));
        }
    }

    for (i, ident) in inspected(&wi.identifiers) {
        let value = ident.value.trim();
        if value.is_empty() {
            out.push(format!("identifiers[{i}]: value must not be blank"));
            continue;
        }
        match ident.scheme {
            IdentifierScheme::Uuid if uuid::Uuid::parse_str(value).is_err() => {
                out.push(format!("identifiers[{i}]: {value:?} is not a valid UUID"));
            }
            IdentifierScheme::Uri if !looks_like_uri(value) => {
                out.push(format!("identifiers[{i}]: {value:?} is not a valid URI"));
            }
            _ => {}
        }
    }

    if let Some(parent) = &wi.parent_ref
        && uuid::Uuid::parse_str(parent.trim()).is_err()
    {
        out.push(format!("parent_ref: {parent:?} is not a valid UUID"));
    }

    if let Some(lang) = &wi.in_language
        && !looks_like_bcp47(lang.trim())
    {
        out.push(format!("in_language: {lang:?} is not a valid BCP-47 tag"));
    }

    for (i, kw) in inspected(&wi.keywords) {
        if kw.trim().is_empty() {
            out.push(format!("keywords[{i}]: must not be blank"));
        }
    }
    for (i, tag) in inspected(&wi.tags) {
        if tag.trim().is_empty() {
            out.push(format!("tags[{i}]: must not be blank"));
        }
    }
    for (i, rel) in inspected(&wi.relationships) {
        if rel.plan_id.trim().is_empty() {
            out.push(format!("relationships[{i}]: plan_id must not be blank"));
        }
    }

    push_size_cap_problems(wi, &mut out);

    out
}

/// The plan dates of `wi` that are not `YYYY`, `YYYY-MM` or `YYYY-MM-DD`, each as its field and what is wrong (AU-29).
/// Any other form is passed over by most of what reads a date (schedules, reports, matching), and nobody is told.
///
/// A date that `held`, the plan as stored, has already is left alone: the service took any text once, and an edit of
/// something else must not be refused for it. A blank one is no date.
#[must_use]
pub fn date_problems(wi: &Plan, held: Option<&Plan>) -> Vec<(&'static str, String)> {
    [
        (
            "start_date",
            &wi.start_date,
            held.and_then(|h| h.start_date.as_ref()),
        ),
        (
            "target_date",
            &wi.target_date,
            held.and_then(|h| h.target_date.as_ref()),
        ),
    ]
    .into_iter()
    .filter_map(|(field, date, before)| {
        let date = date.as_ref().filter(|d| Some(*d) != before)?;
        (!is_plan_date(date.trim())).then(|| {
            (
                field,
                format!("{field}: must be a date as YYYY, YYYY-MM or YYYY-MM-DD"),
            )
        })
    })
    .collect()
}

/// What is wrong with the lead of `wi`, if it is not a `person:<id>` or `worker:<id>` reference with a UUID as its id, as the
/// shared check of references asks (AU-123): an erasure, which looks for the id, does not find a name or an e-mail address. One that `held`, the plan as stored, has already is left
/// alone, as in [`date_problems`]. A blank one is no lead.
#[must_use]
pub fn lead_problem(wi: &Plan, held: Option<&Plan>) -> Option<(&'static str, String)> {
    let lead = wi.lead_ref.as_ref()?;
    if held.is_some_and(|h| h.lead_ref.as_ref() == Some(lead)) {
        return None;
    }
    let text = lead.trim();
    let named = ["person:", "worker:"]
        .iter()
        .find_map(|kind| text.strip_prefix(kind))
        .is_some_and(|id| id.len() == 36 && uuid::Uuid::parse_str(id).is_ok());
    (!text.is_empty() && !named).then(|| {
        (
            "lead_ref",
            "lead_ref: must be person:<id> or worker:<id>, where the id is a UUID".to_string(),
        )
    })
}

/// [`date_problems`] and [`lead_problem`]: what a new value is refused for, and a stored one is not.
#[must_use]
pub fn new_value_problems(wi: &Plan, held: Option<&Plan>) -> Vec<(&'static str, String)> {
    let mut out = date_problems(wi, held);
    out.extend(lead_problem(wi, held));
    out
}

/// Blank, or a year, month or day that exists, with every digit written.
fn is_plan_date(text: &str) -> bool {
    let shaped = text.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    });
    text.is_empty()
        || (shaped
            && matches!(text.len(), 4 | 7 | 10)
            && crate::visibility::parse_flex_date(text, false).is_some())
}

/// The entries a per-entry check actually inspects: at most
/// [`MAX_ARRAY_LEN`] of them, paired with their index.
///
/// An array over the cardinality cap is **already rejected** by its own
/// problem, so inspecting the tail decides nothing — while reporting a
/// problem for every entry turns a small request into a large response
/// (ten thousand blank entries produced ten thousand strings, all joined
/// into one `422` body). Bounding the *report* is the same
/// input-bounding rule as bounding the work (SEC-M1/SEC-M8).
///
/// Named rather than inlined as `.take(MAX_ARRAY_LEN)` at each call site
/// so a per-entry loop added later without it reads as different from the
/// ones that have it.
fn inspected<T>(items: &[T]) -> impl Iterator<Item = (usize, &T)> {
    items.iter().take(MAX_ARRAY_LEN).enumerate()
}

/// SEC-M1 input-size caps (CPU/memory denial-of-service guard).
///
/// The matcher runs `O(n·m)` string similarity (Jaro-Winkler / Soundex)
/// and Jaccard over these fields; an unbounded string or array is a
/// denial-of-service vector, amplified by the check-duplicates scan.
/// Reject oversized input here, before the record is stored or matched.
/// (The optional `kind` label is an enum, not free text — nothing to cap.)
fn push_size_cap_problems(wi: &Plan, out: &mut Vec<String>) {
    // Scalar text fields.
    if wi.name.chars().count() > MAX_TEXT_LEN {
        out.push(format!("name: exceeds {MAX_TEXT_LEN} characters"));
    }
    for (label, val) in [
        ("code", &wi.code),
        ("owner_org_id", &wi.owner_org_id),
        ("owner_org_name", &wi.owner_org_name),
        ("lead_ref", &wi.lead_ref),
        ("parent_ref", &wi.parent_ref),
        ("start_date", &wi.start_date),
        ("target_date", &wi.target_date),
        ("in_language", &wi.in_language),
    ] {
        if let Some(v) = val
            && v.chars().count() > MAX_TEXT_LEN
        {
            out.push(format!("{label}: exceeds {MAX_TEXT_LEN} characters"));
        }
    }

    // Array cardinality.
    for (label, len) in [
        ("alternate_names", wi.alternate_names.len()),
        ("goals", wi.goals.len()),
        ("keywords", wi.keywords.len()),
        ("tags", wi.tags.len()),
        ("identifiers", wi.identifiers.len()),
        ("same_as", wi.same_as.len()),
        ("relationships", wi.relationships.len()),
    ] {
        if len > MAX_ARRAY_LEN {
            out.push(format!("{label}: exceeds {MAX_ARRAY_LEN} entries"));
        }
    }

    // String entries inside arrays (cap the matchable string member).
    for (i, alt) in inspected(&wi.alternate_names) {
        if alt.chars().count() > MAX_ITEM_LEN {
            out.push(format!(
                "alternate_names[{i}]: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
    }
    for (i, kw) in inspected(&wi.keywords) {
        if kw.chars().count() > MAX_ITEM_LEN {
            out.push(format!("keywords[{i}]: exceeds {MAX_ITEM_LEN} characters"));
        }
    }
    for (i, tag) in inspected(&wi.tags) {
        if tag.chars().count() > MAX_ITEM_LEN {
            out.push(format!("tags[{i}]: exceeds {MAX_ITEM_LEN} characters"));
        }
    }
    for (i, s) in inspected(&wi.same_as) {
        if s.chars().count() > MAX_ITEM_LEN {
            out.push(format!("same_as[{i}]: exceeds {MAX_ITEM_LEN} characters"));
        }
    }
    for (i, goal) in inspected(&wi.goals) {
        if goal.title.chars().count() > MAX_ITEM_LEN {
            out.push(format!(
                "goals[{i}].title: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
    }
    for (i, ident) in inspected(&wi.identifiers) {
        if ident.value.chars().count() > MAX_ITEM_LEN {
            out.push(format!(
                "identifiers[{i}].value: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
    }
    // A custom scheme or relation is free text the matcher reads too.
    for (i, ident) in inspected(&wi.identifiers) {
        if let IdentifierScheme::Custom(s) = &ident.scheme
            && s.chars().count() > MAX_ITEM_LEN
        {
            out.push(format!(
                "identifiers[{i}].scheme: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
    }
    for (i, rel) in inspected(&wi.relationships) {
        if let RelationKind::Custom(s) = &rel.relation
            && s.chars().count() > MAX_ITEM_LEN
        {
            out.push(format!(
                "relationships[{i}].relation: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
        if rel.plan_id.chars().count() > MAX_ITEM_LEN {
            out.push(format!(
                "relationships[{i}].plan_id: exceeds {MAX_ITEM_LEN} characters"
            ));
        }
    }
}

/// A pragmatic URI shape check: a non-empty alpha-led scheme followed by
/// `:` and a non-empty remainder. Not a full RFC-3986 parser — enough to
/// reject obviously non-URI free text.
fn looks_like_uri(s: &str) -> bool {
    match s.split_once(':') {
        Some((scheme, rest)) => {
            !scheme.is_empty()
                && scheme
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
                && !rest.is_empty()
        }
        None => false,
    }
}

/// A pragmatic BCP-47 shape check: hyphen-separated subtags of ASCII
/// alphanumerics, the first being a 2–3 letter primary language. Not the
/// full registry — enough to reject obvious junk.
fn looks_like_bcp47(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let mut parts = s.split('-');
    let Some(primary) = parts.next() else {
        return false;
    };
    if !(2..=3).contains(&primary.len()) || !primary.chars().all(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use project_portfolio_management_matcher::{
        Goal, Plan, PlanIdentifier, PlanRelationship, RelationKind,
    };

    fn project(name: &str) -> Plan {
        Plan::new(name)
    }

    #[test]
    fn valid_plan_has_no_problems() {
        let mut wi = project("Apollo platform migration");
        wi.goals = vec![Goal {
            title: "Cut latency".into(),
            ..Default::default()
        }];
        wi.keywords = vec!["infra".into()];
        wi.in_language = Some("en".into());
        wi.parent_ref = Some(uuid::Uuid::new_v4().to_string());
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::JiraProjectKey,
            value: "APOLLO".into(),
        }];
        assert!(problems(&wi).is_empty(), "{:?}", problems(&wi));
    }

    /// AU-45: the matcher also reads the text of a custom relation and a custom identifier scheme.
    #[test]
    fn custom_relation_and_scheme_names_are_capped() {
        let long = "x".repeat(MAX_ITEM_LEN + 1);
        let wi: Plan = serde_json::from_value(serde_json::json!({
            "name": "Apollo",
            "identifiers": [{ "scheme": { "Custom": long }, "value": "a" }],
            "relationships": [{ "relation": { "Custom": long }, "plan_id": "b" }],
        }))
        .expect("a plan");
        let found = problems(&wi).join("; ");
        assert!(found.contains("identifiers[0].scheme: exceeds"), "{found}");
        assert!(
            found.contains("relationships[0].relation: exceeds"),
            "{found}"
        );
    }

    #[test]
    fn a_well_formed_uuid_identifier_is_no_problem() {
        let mut wi = project("Apollo");
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::Uuid,
            value: "67e55044-10b1-426f-9247-bb680e5fe0c8".into(),
        }];
        assert!(problems(&wi).is_empty(), "{:?}", problems(&wi));
    }

    #[test]
    fn a_plan_date_is_a_year_a_month_or_a_day() {
        let with = |date: &str| {
            let mut wi = project("Apollo");
            wi.start_date = Some(date.into());
            wi
        };
        for good in [
            "",
            " ",
            "2026",
            "2026-02",
            "2026-02-28",
            " 2026-02 ",
            "2028-02-29",
        ] {
            assert!(date_problems(&with(good), None).is_empty(), "{good:?}");
        }
        for bad in [
            "soon",
            "2026-Q3",
            "2026-13",
            "2026-00",
            "2026/02",
            "2026-2-3",
            "2026-02-29",
            "2026-02-",
            "202",
            "+026",
            "28/02/2026",
            "2026-02-28T00:00:00Z",
        ] {
            let found = date_problems(&with(bad), None);
            assert_eq!(found.len(), 1, "{bad:?}");
            assert_eq!(found[0].0, "start_date");
            // What is stored already may stay, on its own field only.
            assert!(date_problems(&with(bad), Some(&with(bad))).is_empty());
            let mut moved = with(bad);
            moved.target_date = moved.start_date.clone();
            assert_eq!(date_problems(&moved, Some(&with(bad)))[0].0, "target_date");
        }
    }

    #[test]
    fn blank_name_is_a_problem() {
        assert_eq!(
            problems(&project("   ")),
            vec!["name is required".to_string()]
        );
    }

    #[test]
    fn blank_goal_title_is_a_problem() {
        let mut wi = project("Apollo");
        wi.goals = vec![Goal {
            title: "  ".into(),
            ..Default::default()
        }];
        let p = problems(&wi);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("goals[0]"));
    }

    #[test]
    fn malformed_uuid_identifier_is_a_problem() {
        let mut wi = project("Apollo");
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::Uuid,
            value: "not-a-uuid".into(),
        }];
        let p = problems(&wi);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("identifiers[0]"));
    }

    #[test]
    fn malformed_uri_identifier_is_a_problem() {
        let mut wi = project("Apollo");
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::Uri,
            value: "just text".into(),
        }];
        assert_eq!(problems(&wi).len(), 1);
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::Uri,
            value: "https://pm.example.com/p/1".into(),
        }];
        assert!(problems(&wi).is_empty());
    }

    #[test]
    fn malformed_parent_ref_is_a_problem() {
        let mut wi = project("Apollo");
        wi.parent_ref = Some("nope".into());
        let p = problems(&wi);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("parent_ref"));
    }

    #[test]
    fn malformed_in_language_is_a_problem() {
        let mut wi = project("Apollo");
        wi.in_language = Some("english!".into());
        assert_eq!(problems(&wi).len(), 1);
        wi.in_language = Some("en-GB".into());
        assert!(problems(&wi).is_empty());
    }

    #[test]
    fn reports_every_issue_at_once() {
        let mut wi = project(""); // blank name
        wi.in_language = Some("zzzz!".into()); // bad
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::Uuid,
            value: " ".into(), // blank
        }];
        let p = problems(&wi);
        assert_eq!(p.len(), 3, "{p:?}");
        assert!(p.iter().any(|m| m.contains("name is required")));
        assert!(p.iter().any(|m| m.contains("in_language")));
        assert!(p.iter().any(|m| m.contains("identifiers[0]")));
    }

    // --- SEC-M1: input-size caps ------------------------------------

    #[test]
    fn oversized_single_field_is_a_problem() {
        let wi = project(&"x".repeat(MAX_TEXT_LEN + 1));
        let p = problems(&wi);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("name") && p[0].contains("1024"), "{p:?}");
    }

    #[test]
    fn oversized_array_is_a_problem() {
        let mut wi = project("Apollo");
        wi.keywords = vec!["infra".to_string(); MAX_ARRAY_LEN + 1];
        let p = problems(&wi);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("keywords") && p[0].contains("256"), "{p:?}");
    }

    #[test]
    fn oversized_array_item_is_a_problem() {
        let mut wi = project("Apollo");
        wi.keywords = vec!["x".repeat(MAX_ITEM_LEN + 1)];
        let p = problems(&wi);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(
            p[0].contains("keywords[0]") && p[0].contains("512"),
            "{p:?}"
        );
    }

    #[test]
    fn every_array_member_and_optional_scalar_has_its_own_bounded_problem() {
        let long_item = "x".repeat(MAX_ITEM_LEN + 1);
        let long_text = "y".repeat(MAX_TEXT_LEN + 1);
        let mut wi = project("Apollo");
        wi.alternate_names = vec![String::new(), long_item.clone()];
        wi.code = Some(long_text.clone());
        wi.owner_org_id = Some(long_text.clone());
        wi.owner_org_name = Some(long_text.clone());
        wi.lead_ref = Some(long_text.clone());
        wi.start_date = Some(long_text.clone());
        wi.target_date = Some(long_text);
        wi.tags = vec![long_item.clone()];
        wi.same_as = vec![long_item.clone()];
        wi.goals = vec![Goal {
            title: long_item.clone(),
            ..Default::default()
        }];
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::JiraProjectKey,
            value: long_item.clone(),
        }];
        wi.relationships = vec![
            PlanRelationship {
                relation: RelationKind::RelatedTo,
                plan_id: String::new(),
            },
            PlanRelationship {
                relation: RelationKind::RelatedTo,
                plan_id: long_item,
            },
        ];

        let out = problems(&wi).join("\n");
        for expected in [
            "alternate_names[0]: must not be blank",
            "alternate_names[1]: exceeds",
            "code: exceeds",
            "owner_org_id: exceeds",
            "owner_org_name: exceeds",
            "lead_ref: exceeds",
            "start_date: exceeds",
            "target_date: exceeds",
            "tags[0]: exceeds",
            "same_as[0]: exceeds",
            "goals[0].title: exceeds",
            "identifiers[0].value: exceeds",
            "relationships[0]: plan_id must not be blank",
            "relationships[1].plan_id: exceeds",
        ] {
            assert!(out.contains(expected), "missing {expected:?} from {out}");
        }
        assert!(!looks_like_bcp47(""));
    }

    #[test]
    fn within_caps_large_but_valid_has_no_problems() {
        let mut wi = project(&"x".repeat(MAX_TEXT_LEN)); // exactly at cap
        wi.code = Some("x".repeat(MAX_TEXT_LEN));
        wi.keywords = vec!["x".repeat(MAX_ITEM_LEN); MAX_ARRAY_LEN]; // exactly at caps
        wi.tags = vec!["y".repeat(MAX_ITEM_LEN); MAX_ARRAY_LEN];
        assert!(problems(&wi).is_empty(), "{:?}", problems(&wi));
    }
    #[test]
    fn every_entry_exactly_at_its_cap_has_no_problems() {
        let item = "x".repeat(MAX_ITEM_LEN);
        let text = "y".repeat(MAX_TEXT_LEN);
        let mut wi = project("Apollo");
        wi.owner_org_name = Some(text);
        wi.alternate_names = vec![item.clone(); MAX_ARRAY_LEN];
        wi.same_as = vec![item.clone()];
        wi.goals = vec![Goal {
            title: item.clone(),
            ..Default::default()
        }];
        wi.identifiers = vec![PlanIdentifier {
            scheme: IdentifierScheme::Custom(item.clone()),
            value: item.clone(),
        }];
        wi.relationships = vec![PlanRelationship {
            relation: RelationKind::Custom(item.clone()),
            plan_id: item,
        }];
        assert!(problems(&wi).is_empty(), "{:?}", problems(&wi));
    }

    #[test]
    fn uri_and_language_shapes_need_every_part() {
        assert!(looks_like_uri("urn:x"));
        for bad in ["1abc:x", "a_b:x", "https:", ":x"] {
            assert!(!looks_like_uri(bad), "{bad}");
        }
        assert!(looks_like_bcp47("en-GB"));
        for bad in ["e1", "english", "en-G!B", "en--GB"] {
            assert!(!looks_like_bcp47(bad), "{bad}");
        }
    }

    /// SEC-M8: the *report* is bounded, not just the work. A caller
    /// sending ten thousand blank entries used to get ten thousand
    /// problem strings back — a small request buying a large response.
    /// The cardinality problem alone is enough to reject the payload.
    #[test]
    fn a_new_lead_must_be_a_reference_and_a_stored_one_may_stay() {
        let with = |lead: &str| {
            let mut wi = project("Apollo");
            wi.lead_ref = Some(lead.into());
            wi
        };
        for good in [
            "",
            " ",
            "person:3F2C6B7E-0000-4000-8000-00000000000A",
            " worker:3f2c6b7e-0000-4000-8000-00000000000a ",
        ] {
            assert_eq!(lead_problem(&with(good), None), None, "{good:?}");
        }
        for bad in [
            "Ada Smith",
            "ada@example.com",
            "person:",
            "person: 1",
            "person:1",
            "person:ada@example.com",
            "person:3f2c6b7e00004000800000000000000a",
            "person:Ada Smith",
            "organization:1",
        ] {
            assert!(lead_problem(&with(bad), None).is_some(), "{bad:?}");
            assert_eq!(lead_problem(&with(bad), Some(&with(bad))), None, "{bad:?}");
            let mut both = with(bad);
            both.start_date = Some("soon".into());
            let fields: Vec<&str> = new_value_problems(&both, Some(&with("")))
                .iter()
                .map(|(field, _)| *field)
                .collect();
            assert_eq!(fields, ["start_date", "lead_ref"], "{bad:?}");
        }
    }

    #[test]
    fn an_oversized_array_of_blanks_does_not_produce_a_problem_per_entry() {
        let mut wi = project("Apollo platform migration");
        wi.keywords = vec![String::new(); 10_000];
        wi.tags = vec![String::new(); 10_000];
        let out = problems(&wi);
        assert!(
            out.len() <= 2 * (MAX_ARRAY_LEN + 1),
            "expected at most the two cardinality problems plus one per \
             inspected entry, got {}",
            out.len()
        );
        for field in ["keywords", "tags"] {
            assert!(
                out.contains(&format!("{field}: exceeds {MAX_ARRAY_LEN} entries")),
                "the {field} cardinality problem must still be reported"
            );
        }
    }
}
