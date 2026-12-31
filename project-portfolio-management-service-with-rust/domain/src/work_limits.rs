//! Pure rules for optional limits on open objectives per period and open milestones per plan
//! (OF-5, EX-8 shape).
//!
//! Unset means no limit. When a limit is reached, adding another open item is either refused
//! or recorded as an override with a non-trivial reason (at least [`MIN_OVERRIDE_REASON`]
//! characters). Lowering or setting a limit never hides existing items.

/// Minimum trimmed character count for a limit override reason (mirrors EX-8).
pub const MIN_OVERRIDE_REASON: usize = 10;

/// Maximum trimmed character count for a limit override reason.
pub const MAX_OVERRIDE_REASON: usize = 2000;

/// Maximum allowed configured limit value (upper sanity bound).
pub const MAX_LIMIT: i32 = 10_000;

/// Scope kinds stored in `work_limits` / `limit_overrides`.
pub const LIMIT_KINDS: &[&str] = &["objectives_per_period", "milestones_per_plan"];

/// Portfolio-wide default scope key when no period-specific or plan-specific limit is set.
pub const DEFAULT_SCOPE_KEY: &str = "default";

/// Validate an explicit period label (when provided): trimmed, non-empty, not the reserved
/// sentinel [`DEFAULT_SCOPE_KEY`] (case-insensitively), and within `max_len` characters.
/// Returns `Ok(None)` when absent or blank, `Ok(Some(trimmed))` when valid.
///
/// # Errors
///
/// Returns an explanation when the period collides with `"default"` or exceeds `max_len`.
pub fn normalize_period(raw: Option<&str>, max_len: usize) -> Result<Option<String>, String> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.eq_ignore_ascii_case(DEFAULT_SCOPE_KEY) {
        return Err(format!(
            "period cannot be the reserved word '{DEFAULT_SCOPE_KEY}'; omit period to target the default scope"
        ));
    }
    if trimmed.chars().count() > max_len {
        return Err(format!("period is at most {max_len} characters"));
    }
    Ok(Some(trimmed.to_string()))
}
/// Verdict of checking an optional limit before creating or opening an objective or milestone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitDecision {
    /// No limit is configured, or the open count is strictly below the limit.
    Allowed,
    /// The limit is reached and no valid override reason was supplied; refuse the write.
    Refused {
        /// Number of currently open items in scope.
        open_count: i32,
        /// Configured limit that was reached or exceeded.
        max_open: i32,
    },
    /// The limit is reached and a valid override reason was supplied; allow and record override.
    Overridden {
        /// Number of currently open items in scope before this addition.
        open_count: i32,
        /// Configured limit being overridden.
        max_open: i32,
        /// Trimmed override reason to persist.
        reason: String,
    },
}

/// Validate a configured limit value (`None` unsets the limit; `Some(n)` must be `1..=MAX_LIMIT`).
///
/// # Errors
///
/// Returns an explanation when `Some(n)` is outside `1..=MAX_LIMIT`.
pub fn validate_max_open(max_open: Option<i32>) -> Result<Option<i32>, String> {
    match max_open {
        None => Ok(None),
        Some(n) if (1..=MAX_LIMIT).contains(&n) => Ok(Some(n)),
        Some(n) => Err(format!("max_open must be 1–{MAX_LIMIT}, got {n}")),
    }
}

/// Validate an optional objective rank (positive integer, 1-indexed, no ties).
///
/// # Errors
///
/// Returns an explanation when `Some(r)` is less than 1.
pub fn validate_rank(rank: Option<i32>) -> Result<Option<i32>, String> {
    match rank {
        None => Ok(None),
        Some(r) if r >= 1 => Ok(Some(r)),
        Some(r) => Err(format!("rank must be 1 or greater, got {r}")),
    }
}

/// Decide whether adding one more open item is allowed, refused, or overridden (OF-5 / EX-8).
///
/// # Errors
///
/// Returns an explanation when `override_reason` is supplied but shorter than
/// [`MIN_OVERRIDE_REASON`] or longer than [`MAX_OVERRIDE_REASON`] characters.
pub fn check_limit(
    open_count: i32,
    effective_limit: Option<i32>,
    override_reason: Option<&str>,
) -> Result<LimitDecision, String> {
    let trimmed_reason = override_reason.map(str::trim).filter(|s| !s.is_empty());
    if let Some(reason) = trimmed_reason {
        let len = reason.chars().count();
        if !(MIN_OVERRIDE_REASON..=MAX_OVERRIDE_REASON).contains(&len) {
            return Err(format!(
                "override_reason must be {MIN_OVERRIDE_REASON} to {MAX_OVERRIDE_REASON} characters"
            ));
        }
    }
    let Some(max_open) = effective_limit else {
        return Ok(LimitDecision::Allowed);
    };
    if open_count < max_open {
        return Ok(LimitDecision::Allowed);
    }
    match trimmed_reason {
        Some(reason) => Ok(LimitDecision::Overridden {
            open_count,
            max_open,
            reason: reason.to_string(),
        }),
        None => Ok(LimitDecision::Refused {
            open_count,
            max_open,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_limit_always_allows() {
        assert_eq!(check_limit(0, None, None), Ok(LimitDecision::Allowed));
        assert_eq!(check_limit(500, None, None), Ok(LimitDecision::Allowed));
    }

    #[test]
    fn below_limit_allows_and_at_limit_refuses_without_reason() {
        assert_eq!(check_limit(2, Some(3), None), Ok(LimitDecision::Allowed));
        assert_eq!(
            check_limit(3, Some(3), None),
            Ok(LimitDecision::Refused {
                open_count: 3,
                max_open: 3,
            })
        );
        assert_eq!(
            check_limit(5, Some(3), Some("   ")),
            Ok(LimitDecision::Refused {
                open_count: 5,
                max_open: 3,
            })
        );
    }

    #[test]
    fn override_requires_reason_of_sufficient_length() {
        assert!(check_limit(3, Some(3), Some("too short")).is_err());
        assert!(check_limit(0, None, Some("too short")).is_err());
        assert_eq!(
            check_limit(3, Some(3), Some("  Regulatory deadline requires this  ")),
            Ok(LimitDecision::Overridden {
                open_count: 3,
                max_open: 3,
                reason: "Regulatory deadline requires this".to_string(),
            })
        );
        let huge = "a".repeat(MAX_OVERRIDE_REASON + 1);
        assert!(check_limit(3, Some(3), Some(&huge)).is_err());
    }

    #[test]
    fn bounds_check_max_open_and_rank() {
        assert_eq!(validate_max_open(None), Ok(None));
        assert_eq!(validate_max_open(Some(1)), Ok(Some(1)));
        assert_eq!(validate_max_open(Some(MAX_LIMIT)), Ok(Some(MAX_LIMIT)));
        assert!(validate_max_open(Some(0)).is_err());
        assert!(validate_max_open(Some(-1)).is_err());
        assert!(validate_max_open(Some(MAX_LIMIT + 1)).is_err());

        assert_eq!(validate_rank(None), Ok(None));
        assert_eq!(validate_rank(Some(1)), Ok(Some(1)));
        assert!(validate_rank(Some(0)).is_err());
        assert!(validate_rank(Some(-3)).is_err());

        assert_eq!(normalize_period(None, 200), Ok(None));
        assert_eq!(normalize_period(Some("   "), 200), Ok(None));
        assert_eq!(
            normalize_period(Some(" 2026-Q3 "), 200),
            Ok(Some("2026-Q3".to_string()))
        );
        assert!(normalize_period(Some("default"), 200).is_err());
        assert!(normalize_period(Some("Default"), 200).is_err());
        assert!(normalize_period(Some(&"p".repeat(201)), 200).is_err());
    }
}
