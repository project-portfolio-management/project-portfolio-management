//! No passwords and no built-in account (SA-3, supplier assurance SA-R3).
//!
//! The service signs nobody in: a caller arrives with a token an identity provider issued, and multi-factor
//! authentication and conditional access are that provider's. So no route may take a password or a secret, no route
//! may mint a credential other than the ones listed here with their reason, and no subject may be written into the
//! authorisation code. This reads the generated `OpenAPI` document, the route table and the source of `src/auth`.
//! No database.

use std::path::Path;

use serde_json::Value;

/// A name holding one of these is a password or a secret by another name.
const SECRET_WORDS: &[&str] = &[
    "password",
    "passwd",
    "passphrase",
    "secret",
    "credential",
    "api_key",
    "apikey",
    "private_key",
];

/// A route whose path holds one of these words signs someone in or hands out a credential.
const MINTING_WORDS: &[&str] = &[
    "password",
    "login",
    "signin",
    "sign-in",
    "token",
    "credential",
    "session",
    "api-key",
    "secret",
];

/// The routes that may hold a minting word, each with why it is not a way in. The list may only shrink; a new entry
/// is a decision for the security reviewer.
const ALLOWED_MINTING_ROUTES: &[(&str, &str)] = &[
    (
        "POST /api/me/feed-token",
        "a signed-in caller's own calendar-feed address: read-only, their own work only, revocable",
    ),
    ("DELETE /api/me/feed-token", "revokes it"),
    (
        "POST /api/me/feed-token/revoke",
        "revokes it (the POST twin of the DELETE)",
    ),
];

fn manifest(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap_or_else(|e| panic!("read {file}: {e}"))
}

fn secret_word(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    SECRET_WORDS.iter().copied().find(|w| name.contains(w))
}

/// Every property name and parameter name in the document, with where it was found.
fn names(value: &Value, at: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Object(properties)) = map.get("properties") {
                for key in properties.keys() {
                    out.push((key.clone(), at.to_string()));
                }
            }
            if let (Some(Value::String(name)), Some(Value::String(_))) =
                (map.get("name"), map.get("in"))
            {
                out.push((name.clone(), at.to_string()));
            }
            for (key, child) in map {
                names(child, &format!("{at}/{key}"), out);
            }
        }
        Value::Array(items) => {
            for (n, child) in items.iter().enumerate() {
                names(child, &format!("{at}/{n}"), out);
            }
        }
        _ => {}
    }
}

#[test]
fn no_route_takes_a_password_or_a_secret() {
    let document: Value =
        serde_json::from_str(&manifest("openapi.json")).expect("openapi.json is JSON");
    let mut found = Vec::new();
    names(&document, "", &mut found);
    assert!(
        found.len() > 500,
        "the document was read: {} names",
        found.len()
    );
    let secrets: Vec<String> = found
        .iter()
        .filter_map(|(name, at)| secret_word(name).map(|word| format!("{name} ({word}) at {at}")))
        .collect();
    assert!(
        secrets.is_empty(),
        "a request or a response names a password or a secret; the service takes neither (SA-3): {secrets:?}"
    );
}

#[test]
fn no_route_signs_anyone_in_or_mints_a_credential_beyond_the_listed_ones() {
    let routes = manifest("api-routes.txt");
    let minting: Vec<&str> = routes
        .lines()
        .map(str::trim)
        .filter(|line| {
            let path = line.to_ascii_lowercase();
            MINTING_WORDS.iter().any(|w| path.contains(w))
        })
        .collect();
    let unlisted: Vec<&&str> = minting
        .iter()
        .filter(|route| {
            !ALLOWED_MINTING_ROUTES
                .iter()
                .any(|(allowed, _)| allowed == *route)
        })
        .collect();
    assert!(
        unlisted.is_empty(),
        "a route looks like a sign-in or hands out a credential and is not in ALLOWED_MINTING_ROUTES (SA-3): {unlisted:?}"
    );
    let gone: Vec<&str> = ALLOWED_MINTING_ROUTES
        .iter()
        .map(|(route, _)| *route)
        .filter(|route| !minting.contains(route))
        .collect();
    assert!(
        gone.is_empty(),
        "listed routes that no longer exist; remove them: {gone:?}"
    );
    assert!(
        ALLOWED_MINTING_ROUTES
            .iter()
            .all(|(_, why)| !why.trim().is_empty())
    );
}

/// The authorisation code names no person: no subject identifier and no address is written into it. Test files
/// (`tests.rs`, `*_tests.rs`) are not read; they name fictitious subjects on purpose.
#[test]
fn no_subject_is_written_into_the_authorisation_code() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/auth");
    let mut found = Vec::new();
    let mut read = 0;
    for entry in std::fs::read_dir(&dir).expect("src/auth") {
        let path = entry.expect("entry").path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        if path.extension().is_none_or(|e| e != "rs") || stem == "tests" || stem.ends_with("_tests")
        {
            continue;
        }
        read += 1;
        let text = std::fs::read_to_string(&path).expect("read");
        // The unit tests at the foot of a file are not the code that decides.
        let code = text.split("#[cfg(test)]").next().unwrap_or_default();
        for (n, line) in code.lines().enumerate() {
            let line_code = line.split("//").next().unwrap_or_default();
            if has_uuid(line_code) || has_address(line_code) {
                found.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(read >= 4, "src/auth was read: {read} files");
    assert!(
        found.is_empty(),
        "a subject or an address is written into the authorisation code; access comes from the token's claims and the \
         policy, never from a name in the source (SA-3): {found:?}"
    );
}

/// Whether `line` holds a UUID in its hyphenated form.
fn has_uuid(line: &str) -> bool {
    let bytes = line.as_bytes();
    let shape = [8, 4, 4, 4, 12];
    (0..bytes.len()).any(|start| {
        let mut at = start;
        for (n, len) in shape.iter().enumerate() {
            if at + len > bytes.len() || !bytes[at..at + len].iter().all(u8::is_ascii_hexdigit) {
                return false;
            }
            at += len;
            if n < shape.len() - 1 {
                if bytes.get(at) != Some(&b'-') {
                    return false;
                }
                at += 1;
            }
        }
        true
    })
}

/// Whether `line` holds a string literal that looks like an e-mail address.
fn has_address(line: &str) -> bool {
    line.split('"').skip(1).step_by(2).any(|literal| {
        literal.split_once('@').is_some_and(|(name, host)| {
            !name.is_empty() && !name.contains(' ') && host.contains('.') && !host.contains(' ')
        })
    })
}

#[test]
fn the_scans_find_what_they_are_for() {
    assert_eq!(secret_word("new_Password"), Some("password"));
    assert_eq!(secret_word("client_secret"), Some("secret"));
    assert_eq!(secret_word("name"), None);
    assert!(has_uuid(
        r#"if sub == "3f2c6b7e-0000-4000-8000-0000000000a1" {"#
    ));
    assert!(!has_uuid("let pid = Uuid::new_v4();"));
    assert!(has_address(r#"if email == "root@example.org" {"#));
    assert!(!has_address(r#"format!("{sub}@{issuer}")"#));
}
