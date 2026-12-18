//! Pure rules for per-user saved views (T-28l): payload validation.
//! DB-free and unit-tested.

use crate::validation::{MAX_ARRAY_LEN, MAX_ITEM_LEN, MAX_TEXT_LEN};

/// A saved view's short, human-facing name.
pub const MAX_NAME_LEN: usize = 128;
/// A route string's cap — a front-end path, never a whole document.
pub const MAX_ROUTE_LEN: usize = 256;

/// Validate a saved-view payload's shape: every problem, not just the
/// first (family convention).
#[must_use]
pub fn problems(route: &str, name: &str, columns: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    if route.trim().is_empty() {
        out.push("route is required".to_string());
    } else if route.len() > MAX_ROUTE_LEN {
        out.push(format!("route: exceeds {MAX_ROUTE_LEN} characters"));
    }
    if name.trim().is_empty() {
        out.push("name is required".to_string());
    } else if crate::validation::too_long(name, MAX_NAME_LEN) {
        out.push(format!("name: exceeds {MAX_NAME_LEN} characters"));
    }
    if columns.len() > MAX_ARRAY_LEN {
        out.push(format!("columns: exceeds {MAX_ARRAY_LEN} entries"));
    }
    for (i, col) in columns.iter().enumerate() {
        if col.trim().is_empty() {
            out.push(format!("columns[{i}]: must not be blank"));
        } else if col.chars().count() > MAX_ITEM_LEN {
            out.push(format!("columns[{i}]: exceeds {MAX_ITEM_LEN} characters"));
        }
    }
    out
}

/// The largest JSON-encoded blob, in bytes: a size, not a length of text.
const MAX_JSON_BYTES: usize = MAX_TEXT_LEN * 8;

/// The cap on the JSON-encoded `filter`/`sort` blobs, so a caller
/// cannot use a "preference" endpoint to store an arbitrarily large
/// document.
#[must_use]
pub fn json_blob_too_large(value: &serde_json::Value) -> bool {
    serde_json::to_string(value).is_ok_and(|s| s.len() > MAX_JSON_BYTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_route_and_name_are_named() {
        let found = problems("", "", &[]);
        assert!(found.iter().any(|p| p.contains("route is required")));
        assert!(found.iter().any(|p| p.contains("name is required")));
    }

    /// AU-81: a name is counted in characters, so an accented or non-Latin one may be as long as any other.
    #[test]
    fn a_name_is_counted_in_characters() {
        assert!(problems("/plans", &"ŵ".repeat(MAX_NAME_LEN), &[]).is_empty());
        assert!(problems("/plans", &"計".repeat(MAX_NAME_LEN), &[]).is_empty());
        let over = problems("/plans", &"ŵ".repeat(MAX_NAME_LEN + 1), &[]);
        assert!(
            over.iter().any(|p| p.starts_with("name: exceeds")),
            "{over:?}"
        );
    }

    #[test]
    fn oversized_route_and_name_are_named() {
        let found = problems(&"a".repeat(300), &"b".repeat(200), &[]);
        assert!(found.iter().any(|p| p.contains("route")));
        assert!(found.iter().any(|p| p.contains("name")));
    }

    #[test]
    fn blank_and_oversized_columns_are_each_named() {
        let found = problems("/plans", "My view", &[String::new(), "x".repeat(600)]);
        assert!(found.iter().any(|p| p.contains("columns[0]")));
        assert!(found.iter().any(|p| p.contains("columns[1]")));
    }

    #[test]
    fn a_valid_payload_has_no_problems() {
        assert!(problems("/plans", "My view", &["name".to_string()]).is_empty());
    }

    #[test]
    fn json_blob_size_cap() {
        assert!(!json_blob_too_large(&serde_json::json!({"a": 1})));
        let huge = serde_json::json!({ "q": "x".repeat(MAX_TEXT_LEN * 9) });
        assert!(json_blob_too_large(&huge));
    }

    #[test]
    fn every_saved_view_limit_is_inclusive() {
        let cols =
            |n: usize, len: usize| -> Vec<String> { (0..n).map(|_| "c".repeat(len)).collect() };
        assert!(
            problems(
                &"r".repeat(MAX_ROUTE_LEN),
                &"n".repeat(MAX_NAME_LEN),
                &cols(MAX_ARRAY_LEN, MAX_ITEM_LEN)
            )
            .is_empty()
        );
        assert_eq!(problems(&"r".repeat(MAX_ROUTE_LEN + 1), "n", &[]).len(), 1);
        assert_eq!(problems("r", &"n".repeat(MAX_NAME_LEN + 1), &[]).len(), 1);
        assert_eq!(problems("r", "n", &cols(MAX_ARRAY_LEN + 1, 1)).len(), 1);
        assert_eq!(problems("r", "n", &cols(1, MAX_ITEM_LEN + 1)).len(), 1);
        // A JSON string is its text and two quotes.
        let blob = |n: usize| serde_json::Value::String("x".repeat(n - 2));
        assert!(!json_blob_too_large(&blob(MAX_TEXT_LEN * 8)));
        assert!(json_blob_too_large(&blob(MAX_TEXT_LEN * 8 + 1)));
    }
}
