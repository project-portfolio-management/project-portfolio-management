//! A person is the token's `sub`; an email never identifies one (RE-24, spec NFR-18).
//!
//! An Entra ID token carries no `email_verified`, and an address is not a stable key: a directory can reuse or change it. So
//! the service keys a caller on `sub` alone, and `Claims::email` is carried for display and audit only. This test fails when
//!
//! - two tokens with the same email and different `sub` do not come out as two different callers;
//! - any source file outside `src/auth/oidc.rs` reads a token's `email` (`claims.email`, `claims().email`, `c.email`) to choose,
//!   match or join a person, or a record to a person.
//!
//! **Not covered:** an email read under another variable name, or by SQL (`WHERE email = ...`: the schema holds no such column
//! for a caller, and `personal_data_inventory` lists the ones it has). The configured issuer is a single value, so the same `sub`
//! from another issuer is refused at verification, not keyed apart. No database: this runs in a normal `cargo test`.

use project_portfolio_management::auth::oidc::{OidcSettings, claims_from};
use serde_json::json;
use std::path::{Path, PathBuf};

fn settings() -> OidcSettings {
    OidcSettings {
        issuer: "https://id.example.org".into(),
        audiences: vec!["ppm".into()],
        roles_claim: "groups".into(),
        role_map: std::collections::BTreeMap::default(),
        require_verified_email: true,
    }
}

fn token(sub: &str) -> serde_json::Value {
    json!({
        "iss": "https://id.example.org", "aud": "ppm", "sub": sub, "exp": 4_000_000_000_i64, "iat": 1,
        "email": "ana@example.org", "email_verified": true,
    })
}

#[test]
fn two_tokens_with_one_email_and_two_subs_are_two_callers() {
    let a = claims_from(&token("sub-a"), &settings()).unwrap();
    let b = claims_from(&token("sub-b"), &settings()).unwrap();
    assert_eq!(a.email, b.email);
    assert_ne!(a.sub, b.sub);
}

fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable").flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Whether a line of code reads a token's email.
fn reads_email(line: &str) -> bool {
    let code = line.split("//").next().unwrap_or("");
    ["claims.email", "claims().email", "c.email"]
        .iter()
        .any(|p| code.contains(p))
}

/// Source that reads the email of a token's claims, outside the one file that builds them and the tests.
fn email_reads() -> Vec<String> {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    files_under(&src, &mut files);
    let mut found = Vec::new();
    for path in files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name == "oidc.rs" || name.contains("test") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        for (n, line) in text.lines().enumerate() {
            if reads_email(line) {
                found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
            }
        }
    }
    found
}

#[test]
fn no_source_reads_a_tokens_email_to_identify_a_person() {
    let found = email_reads();
    assert!(
        found.is_empty(),
        "a token's email is read:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_scan_sees_a_planted_read_and_ignores_a_comment() {
    assert!(reads_email("let who = claims.email.clone();"));
    assert!(reads_email("find(caller.claims().email)"));
    assert!(!reads_email("// the claims.email is display only"));
}
