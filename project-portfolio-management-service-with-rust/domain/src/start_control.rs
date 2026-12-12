//! Start control (EX-8): a work-in-progress limit on programmes in active delivery, and a capacity check on
//! the constraint pool (the drum, CC-5). Pure rules; the database work is in
//! `project_portfolio_management::controllers::start_control`.
//!
//! A programme is **in active delivery** when its phase is executing or controlling **and** its status is
//! active: a paused or stopped programme does not use a place. A programme about to start (move into
//! executing) is refused when the places are full, or when the constraint pool is already short of supply
//! in the months ahead; or it starts only with a recorded override that gives a reason. Programmes refused
//! wait in a queue in the order they asked, and the order never changes.

#![expect(missing_docs)]

/// Whether a programme with this phase and status is in active delivery.
#[must_use]
pub fn in_delivery(phase: Option<&str>, status: &str) -> bool {
    status == "active" && matches!(phase, Some("executing" | "controlling"))
}

/// The limit in force: `PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT`, a whole number from 1 to 1000. Unset or
/// unusable means no limit; the flag says an unusable value was set.
#[must_use]
pub fn limit() -> (Option<usize>, bool) {
    limit_from(std::env::var(LIMIT_VAR).ok().as_deref())
}

/// The variable that sets the limit.
const LIMIT_VAR: &str = "PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT";

/// The limit a value of [`LIMIT_VAR`] sets (`None`: unset, or not readable as text), as [`limit`] gives it.
fn limit_from(value: Option<&str>) -> (Option<usize>, bool) {
    match value {
        None => (None, false),
        Some(v) => match v.trim().parse::<usize>() {
            Ok(n) if (1..=1000).contains(&n) => (Some(n), false),
            _ => (None, true),
        },
    }
}

/// Why a start is refused.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Refusal {
    /// All `limit` places are taken by programmes in active delivery.
    LimitReached { in_delivery: usize, limit: usize },
    /// The constraint pool is short of supply in these months (`YYYY-MM`).
    ConstraintPoolOver { pool: String, months: Vec<String> },
}

/// The refusals for a start, given the programmes now in delivery and the constraint pool's short months.
/// A programme already in delivery is never refused for being there: pass the count without it.
#[must_use]
pub fn refusals(
    in_delivery_now: usize,
    limit: Option<usize>,
    pool: Option<(&str, &[String])>,
) -> Vec<Refusal> {
    let mut out = Vec::new();
    if let Some(l) = limit
        && in_delivery_now >= l
    {
        out.push(Refusal::LimitReached {
            in_delivery: in_delivery_now,
            limit: l,
        });
    }
    if let Some((name, short)) = pool
        && !short.is_empty()
    {
        out.push(Refusal::ConstraintPoolOver {
            pool: name.to_string(),
            months: short.to_vec(),
        });
    }
    out
}

impl Refusal {
    /// The English sentence for one refusal, as the 422's `detail` gives it.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::LimitReached { in_delivery, limit } => format!(
                "{in_delivery} of {limit} places for programmes in active delivery are taken"
            ),
            Self::ConstraintPoolOver { pool, months } => format!(
                "the {pool} pool is short of supply in {}",
                months.join(", ")
            ),
        }
    }
}

/// The structured part of a 422 `start_refused` (its `errors` member): the refusals, each tagged by `reason` with its
/// numbers (`limit_reached` with `in_delivery` and `limit`; `constraint_pool_over` with `pool` and `months`), and the
/// programme's place in the queue among those the caller may read. The same shapes as
/// `GET /api/plans/{pid}/start-check`'s `refusals` and `queue_position`, so a client need not read the check again.
#[must_use]
pub fn refused_errors(refusals: &[Refusal], queue_position: usize) -> serde_json::Value {
    serde_json::json!({ "refusals": refusals, "queue_position": queue_position })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_carries_its_reason_as_a_code_and_its_numbers() {
        let m = vec!["2026-11".to_string()];
        let e = refused_errors(&refusals(3, Some(3), Some(("Data", &m))), 2);
        assert_eq!(
            e,
            serde_json::json!({
                "refusals": [
                    { "reason": "limit_reached", "in_delivery": 3, "limit": 3 },
                    { "reason": "constraint_pool_over", "pool": "Data", "months": ["2026-11"] },
                ],
                "queue_position": 2,
            })
        );
        assert_eq!(
            Refusal::LimitReached {
                in_delivery: 1,
                limit: 1
            }
            .message(),
            "1 of 1 places for programmes in active delivery are taken"
        );
    }

    #[test]
    fn a_short_pool_is_named_with_its_months_in_the_sentence() {
        let r = Refusal::ConstraintPoolOver {
            pool: "Data".to_string(),
            months: vec!["2026-11".to_string(), "2026-12".to_string()],
        };
        assert_eq!(
            r.message(),
            "the Data pool is short of supply in 2026-11, 2026-12"
        );
    }

    #[test]
    fn only_an_active_programme_in_executing_or_controlling_uses_a_place() {
        assert!(in_delivery(Some("executing"), "active"));
        assert!(in_delivery(Some("controlling"), "active"));
        assert!(
            !in_delivery(Some("executing"), "paused"),
            "paused does not count"
        );
        assert!(!in_delivery(Some("executing"), "stopped"));
        assert!(!in_delivery(Some("planning"), "active"));
        assert!(!in_delivery(None, "active"));
        assert!(!in_delivery(Some("closing"), "active"));
    }

    #[test]
    fn the_limit_is_reached_at_the_limit_and_not_below_it() {
        assert!(
            refusals(2, Some(3), None).is_empty(),
            "two of three places: room"
        );
        assert_eq!(
            refusals(3, Some(3), None),
            [Refusal::LimitReached {
                in_delivery: 3,
                limit: 3
            }]
        );
        assert!(refusals(99, None, None).is_empty(), "no limit set");
    }

    #[test]
    fn a_short_constraint_pool_refuses_and_names_the_months() {
        let months = vec!["2026-11".to_string(), "2026-12".to_string()];
        let r = refusals(0, Some(5), Some(("Engineering", &months)));
        assert_eq!(
            r,
            [Refusal::ConstraintPoolOver {
                pool: "Engineering".into(),
                months
            }]
        );
        assert!(
            refusals(0, None, Some(("Engineering", &[]))).is_empty(),
            "no short month, no refusal"
        );
    }

    #[test]
    fn the_limit_is_a_whole_number_from_one_to_a_thousand() {
        assert_eq!(limit_from(None), (None, false), "unset: no limit");
        assert_eq!(limit_from(Some(" 1 ")), (Some(1), false));
        assert_eq!(limit_from(Some("1000")), (Some(1000), false));
        for bad in ["0", "1001", "-1", "two", ""] {
            assert_eq!(limit_from(Some(bad)), (None, true), "{bad:?}");
        }
        if std::env::var_os(LIMIT_VAR).is_none() {
            assert_eq!(limit(), (None, false));
        }
    }

    #[test]
    fn both_can_refuse_at_once() {
        let m = vec!["2026-11".to_string()];
        assert_eq!(refusals(3, Some(3), Some(("X", &m))).len(), 2);
    }
}
