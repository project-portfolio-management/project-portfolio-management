//! Helpers for reading secrets from either an environment variable or a mounted `_FILE` path.
//!
//! Matches `axa`'s `DB_URL` / `DB_URL_FILE` contract: empty or whitespace-only values count as
//! unset, setting both variables is refused (fail closed), and a single trailing line ending is
//! stripped from the secret file. Error messages name the setting, never the path or content.

/// Read a secret from `var` or the file path named by `file_var`.
///
/// # Errors
///
/// Returns an error naming `var` / `file_var` if both are set, if the file cannot be read,
/// or if the file is empty after trimming a trailing line ending.
pub fn read_env_or_file(
    var: &str,
    file_var: &str,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<Option<String>, String> {
    let direct = lookup(var).filter(|v| !v.trim().is_empty());
    let file_path = lookup(file_var).filter(|v| !v.trim().is_empty());
    match (direct, file_path) {
        (Some(_), Some(_)) => Err(format!("set either {var} or {file_var}, not both")),
        (Some(val), None) => Ok(Some(val)),
        (None, Some(path)) => {
            let raw = std::fs::read_to_string(path.trim())
                .map_err(|_| format!("{file_var} could not be read"))?;
            let trimmed = strip_trailing_newline(&raw);
            if trimmed.trim().is_empty() {
                return Err(format!("{file_var} is empty"));
            }
            Ok(Some(trimmed.to_owned()))
        }
        (None, None) => Ok(None),
    }
}

/// Strip one trailing `\r\n` or `\n` added by shell redirection or secret tooling.
fn strip_trailing_newline(s: &str) -> &str {
    s.strip_suffix("\r\n")
        .or_else(|| s.strip_suffix('\n'))
        .unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn map_lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn returns_none_when_neither_is_set_or_both_are_blank() {
        assert_eq!(read_env_or_file("X", "X_FILE", map_lookup(&[])), Ok(None));
        assert_eq!(
            read_env_or_file("X", "X_FILE", map_lookup(&[("X", "   "), ("X_FILE", "")])),
            Ok(None)
        );
    }

    #[test]
    fn returns_direct_value_when_only_env_is_set() {
        assert_eq!(
            read_env_or_file("X", "X_FILE", map_lookup(&[("X", "secret-value")])),
            Ok(Some("secret-value".to_owned()))
        );
    }

    #[test]
    fn refuses_both_env_and_file() {
        let err = read_env_or_file(
            "X",
            "X_FILE",
            map_lookup(&[("X", "a"), ("X_FILE", "/tmp/does-not-matter")]),
        )
        .unwrap_err();
        assert!(err.contains('X') && err.contains("X_FILE"), "{err}");
    }

    #[test]
    fn reads_file_and_strips_one_trailing_newline() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("secret");
        std::fs::write(&path, "top-secret\r\n").unwrap();
        let p = path.to_str().unwrap();
        assert_eq!(
            read_env_or_file("X", "X_FILE", map_lookup(&[("X_FILE", p)])),
            Ok(Some("top-secret".to_owned()))
        );

        std::fs::write(&path, "line1\nline2\n").unwrap();
        assert_eq!(
            read_env_or_file("X", "X_FILE", map_lookup(&[("X_FILE", p)])),
            Ok(Some("line1\nline2".to_owned()))
        );
    }

    #[test]
    fn refuses_missing_or_empty_file_without_leaking_path() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("secret-missing-name");
        let err = read_env_or_file(
            "X",
            "X_FILE",
            map_lookup(&[("X_FILE", missing.to_str().unwrap())]),
        )
        .unwrap_err();
        assert_eq!(err, "X_FILE could not be read");
        assert!(!err.contains("secret-missing-name"));

        let empty = dir.path().join("empty");
        std::fs::write(&empty, "  \n").unwrap();
        let err = read_env_or_file(
            "X",
            "X_FILE",
            map_lookup(&[("X_FILE", empty.to_str().unwrap())]),
        )
        .unwrap_err();
        assert_eq!(err, "X_FILE is empty");
    }
}
