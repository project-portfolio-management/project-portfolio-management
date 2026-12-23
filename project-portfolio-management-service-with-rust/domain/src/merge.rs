//! Pure record-merge logic for plans.
//!
//! Merging folds a confirmed-duplicate plan into a surviving "main"
//! record: list fields are unioned, scalar identity fields keep main's
//! value (falling back to the duplicate's when main's is empty), and the
//! duplicate's former name is preserved as an `alternate_names` entry.
//! The DB orchestration (update main, soft-delete the duplicate, write
//! the audit + merge-history rows, publish the event) lives in the
//! controller; this module is pure and unit-testable. The survivor keeps
//! its own optional `kind` label — merging never changes `name` or
//! `kind`.

use project_portfolio_management_matcher::{Goal, Plan};
use serde_json::Value;
use uuid::Uuid;

/// The result of merging a duplicate into a surviving (main) plan.
pub struct MergeOutcome {
    /// The survivor's new payload — main plus everything transferred.
    pub merged: Plan,
    /// Snapshot of the duplicate at merge time, kept in the merge-history
    /// record for auditability.
    pub transferred: Value,
}

/// Merge `duplicate` into `main`, returning the survivor's new payload.
///
/// - **Scalars** (`code`, `owner_org_id`, `owner_org_name`, `lead_ref`,
///   `parent_ref`, `status`, `start_date`, `target_date`,
///   `in_language`): keep main's value, else take the duplicate's.
/// - **Lists** (`alternate_names`, `goals`, `keywords`, `tags`,
///   `same_as`, `identifiers`, `relationships`): unioned, dropping exact
///   duplicates. A link of one of the two plans to the other, or to itself,
///   is left out: `pids` are theirs, and it would lead to the survivor itself
///   or to the deleted plan (AU-178).
/// - The duplicate's primary `name` is put first in the survivor's
///   `alternate_names` (when it differs). `name` and `kind` are never
///   changed.
#[must_use]
pub fn merge_plans(main: &Plan, duplicate: &Plan, pids: [Uuid; 2]) -> MergeOutcome {
    let mut merged = main.clone();

    // The duplicate's former name becomes an alternate name on main.
    // It goes first: the matcher compares only the first alternate names of two records with each other (AU-46).
    let mut alt_seed = main.alternate_names.clone();
    if duplicate.name != main.name {
        alt_seed.retain(|n| n != &duplicate.name);
        alt_seed.insert(0, duplicate.name.clone());
    }
    merged.alternate_names = union_strings(&alt_seed, &duplicate.alternate_names);

    // Scalars: keep main's, else adopt the duplicate's.
    merged.code = main.code.clone().or_else(|| duplicate.code.clone());
    merged.owner_org_id = main
        .owner_org_id
        .clone()
        .or_else(|| duplicate.owner_org_id.clone());
    merged.owner_org_name = main
        .owner_org_name
        .clone()
        .or_else(|| duplicate.owner_org_name.clone());
    merged.lead_ref = main.lead_ref.clone().or_else(|| duplicate.lead_ref.clone());
    merged.parent_ref = main
        .parent_ref
        .clone()
        .or_else(|| duplicate.parent_ref.clone());
    merged.status = main.status.clone().or_else(|| duplicate.status.clone());
    merged.start_date = main
        .start_date
        .clone()
        .or_else(|| duplicate.start_date.clone());
    merged.target_date = main
        .target_date
        .clone()
        .or_else(|| duplicate.target_date.clone());
    merged.in_language = main
        .in_language
        .clone()
        .or_else(|| duplicate.in_language.clone());

    // List unions.
    merged.keywords = union_strings(&main.keywords, &duplicate.keywords);
    merged.tags = union_strings(&main.tags, &duplicate.tags);
    merged.same_as = union_strings(&main.same_as, &duplicate.same_as);
    merged.goals = union_by(&main.goals, &duplicate.goals, goal_eq);
    merged.identifiers = union_by(&main.identifiers, &duplicate.identifiers, |a, b| {
        a.scheme == b.scheme && a.value == b.value
    });
    merged.relationships = union_by(&main.relationships, &duplicate.relationships, |a, b| {
        a.relation == b.relation && a.plan_id == b.plan_id
    });
    merged.relationships.retain(|link| {
        Uuid::parse_str(link.plan_id.trim()).map_or(true, |named| !pids.contains(&named))
    });

    let transferred = serde_json::to_value(duplicate).unwrap_or(Value::Null);
    MergeOutcome {
        merged,
        transferred,
    }
}

/// Two goals are "the same" for the union when their (trimmed,
/// case-insensitive) titles match.
fn goal_eq(a: &Goal, b: &Goal) -> bool {
    a.title.trim().eq_ignore_ascii_case(b.title.trim())
}

/// Union of two string lists: all of `main`, then any `extra` entries not already present (exact match).
fn union_strings(main: &[String], extra: &[String]) -> Vec<String> {
    union_by(main, extra, |a, b| a == b)
}

/// Clone `main`, then append every `extra` not already present per `eq`.
fn union_by<T: Clone>(main: &[T], extra: &[T], eq: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let mut out = main.to_vec();
    for e in extra {
        if !out.iter().any(|x| eq(x, e)) {
            out.push(e.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use project_portfolio_management_matcher::{
        IdentifierScheme, PlanIdentifier, PlanRelationship, RelationKind,
    };

    /// The merge of two plans whose pids nothing names.
    fn merge_plans(main: &Plan, duplicate: &Plan) -> MergeOutcome {
        super::merge_plans(main, duplicate, [Uuid::from_u128(1), Uuid::from_u128(2)])
    }

    /// AU-178: two plans that refer to each other left the survivor a link to itself and one to the deleted plan.
    #[test]
    fn the_links_between_the_two_plans_go_with_the_merge() {
        let (one, two, third) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        let link = |relation, plan_id: String| PlanRelationship { relation, plan_id };
        let mut main = project("P");
        main.relationships = vec![
            link(RelationKind::DependsOn, two.to_string()),
            link(RelationKind::DependsOn, third.to_string()),
        ];
        let mut dup = project("Q");
        dup.relationships = vec![
            // Any way of writing the pid is the pid.
            link(
                RelationKind::BlockedBy,
                format!(" {} ", one.braced().to_string().to_uppercase()),
            ),
            link(RelationKind::BlockedBy, "elsewhere".into()),
        ];
        let out = super::merge_plans(&main, &dup, [one, two]);
        let left: Vec<String> = out
            .merged
            .relationships
            .into_iter()
            .map(|r| r.plan_id)
            .collect();
        assert_eq!(left, [third.to_string(), "elsewhere".to_string()]);
        assert_eq!(
            out.transferred["relationships"].as_array().map(Vec::len),
            Some(2),
            "the record of the merge keeps what the duplicate said"
        );
    }

    fn project(name: &str) -> Plan {
        Plan::new(name)
    }

    fn ident(scheme: IdentifierScheme, value: &str) -> PlanIdentifier {
        PlanIdentifier {
            scheme,
            value: value.to_string(),
        }
    }

    #[test]
    fn duplicate_name_becomes_an_alternate_name() {
        let main = project("Apollo platform migration");
        let dup = project("Apollo migration");
        let out = merge_plans(&main, &dup);
        assert_eq!(out.merged.name, "Apollo platform migration");
        assert!(
            out.merged
                .alternate_names
                .contains(&"Apollo migration".to_string())
        );
    }

    /// AU-46: the matcher pairs only the first alternate names, so the one a merge adds goes in front of the rest,
    /// whether or not the survivor already listed it further down.
    #[test]
    fn duplicate_name_leads_the_alternate_names() {
        let mut main = project("Apollo");
        main.alternate_names = (0..20).map(|i| format!("alias {i}")).collect();
        let mut dup = project("Artemis");
        dup.alternate_names = vec!["Gemini".into()];
        let names = merge_plans(&main, &dup).merged.alternate_names;
        assert_eq!(
            (names[0].as_str(), names[1].as_str(), names.len()),
            ("Artemis", "alias 0", 22)
        );
        assert_eq!(names.last().map(String::as_str), Some("Gemini"));

        main.alternate_names.push("Artemis".into());
        let names = merge_plans(&main, &dup).merged.alternate_names;
        assert_eq!(
            (names[0].as_str(), names.len()),
            ("Artemis", 22),
            "{names:?}"
        );
    }

    #[test]
    fn same_name_is_not_added_as_alternate() {
        let main = project("Apollo");
        let dup = project("Apollo");
        assert!(merge_plans(&main, &dup).merged.alternate_names.is_empty());
    }

    #[test]
    fn scalars_fill_from_duplicate_only_when_main_is_empty() {
        let mut main = project("P");
        main.code = Some("MAIN-01".into());
        let mut dup = project("Q");
        dup.code = Some("DUP-01".into());
        dup.owner_org_id = Some("organization:9a2f".into());
        let out = merge_plans(&main, &dup);
        assert_eq!(out.merged.code.as_deref(), Some("MAIN-01")); // kept
        assert_eq!(
            out.merged.owner_org_id.as_deref(),
            Some("organization:9a2f")
        ); // adopted
    }

    #[test]
    fn list_fields_union_without_duplicates() {
        let mut main = project("P");
        main.keywords = vec!["infra".into(), "latency".into()];
        main.identifiers = vec![ident(IdentifierScheme::JiraProjectKey, "APOLLO")];
        main.relationships = vec![PlanRelationship {
            relation: RelationKind::DependsOn,
            plan_id: "p2".into(),
        }];
        let mut dup = project("Q");
        dup.keywords = vec!["latency".into(), "perf".into()]; // "latency" overlaps
        dup.identifiers = vec![
            ident(IdentifierScheme::JiraProjectKey, "APOLLO"), // same → dropped
            ident(IdentifierScheme::LinearId, "LIN-9"),        // new
        ];
        dup.relationships = vec![PlanRelationship {
            relation: RelationKind::DependsOn,
            plan_id: "p2".into(), // same → dropped
        }];
        let out = merge_plans(&main, &dup);
        assert_eq!(out.merged.keywords, vec!["infra", "latency", "perf"]);
        assert_eq!(out.merged.identifiers.len(), 2);
        assert_eq!(out.merged.relationships.len(), 1);
    }

    #[test]
    fn goals_union_by_title_case_insensitive() {
        let mut main = project("P");
        main.goals = vec![Goal {
            title: "Cut latency".into(),
            ..Default::default()
        }];
        let mut dup = project("Q");
        dup.goals = vec![
            Goal {
                title: "cut latency".into(), // dup of main (case-insensitive)
                ..Default::default()
            },
            Goal {
                title: "Improve uptime".into(), // new
                ..Default::default()
            },
        ];
        let out = merge_plans(&main, &dup);
        assert_eq!(out.merged.goals.len(), 2);
    }

    #[test]
    fn transferred_snapshot_is_the_duplicate() {
        let main = project("P");
        let mut dup = project("Q");
        dup.keywords = vec!["x".into()];
        let out = merge_plans(&main, &dup);
        assert_eq!(out.transferred["name"], "Q");
        assert_eq!(out.transferred["keywords"][0], "x");
    }

    #[test]
    fn an_identifier_is_one_only_when_scheme_and_value_both_match() {
        let mut main = project("Apollo");
        main.identifiers = vec![ident(IdentifierScheme::JiraProjectKey, "APOLLO")];
        let mut dup = project("Apollo 2");
        dup.identifiers = vec![
            ident(IdentifierScheme::JiraProjectKey, "ARTEMIS"),
            ident(IdentifierScheme::LinearId, "APOLLO"),
        ];
        assert_eq!(merge_plans(&main, &dup).merged.identifiers.len(), 3);
        let rel = |relation, plan_id: &str| PlanRelationship {
            relation,
            plan_id: plan_id.into(),
        };
        main.relationships = vec![rel(RelationKind::DependsOn, "p2")];
        dup.relationships = vec![
            rel(RelationKind::DependsOn, "p3"),
            rel(RelationKind::BlockedBy, "p2"),
        ];
        assert_eq!(merge_plans(&main, &dup).merged.relationships.len(), 3);
    }
}
