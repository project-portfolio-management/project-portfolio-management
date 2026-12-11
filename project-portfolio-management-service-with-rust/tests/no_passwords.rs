//! No passwords and no built-in account (SA-3, supplier assurance SA-R3).
//!
//! The service signs nobody in: a caller arrives with a token an identity provider issued, and multi-factor
//! authentication and conditional access are that provider's. So no route may take a password or a secret, no route
//! may mint a credential other than the ones listed here with their reason, and no subject may be written into the
//! authorisation code. This reads the generated `OpenAPI` document, the route table and the source of `src/auth`.
//! No database.

use std::path::Path;

use serde_json::Value;

/// Names of a password or a secret, as whole words (a name is split at `_`, `-` and a change to upper case), so
/// `secretary_ref` passes and `new_pwd` and `clientSecret` do not. A plural counts (`credentials`), and so does a
/// run-together name ([`RUN_TOGETHER_SECRETS`]).
const SECRET_WORDS: &[&[&str]] = &[
    &["password"],
    &["passwd"],
    &["passphrase"],
    &["passcode"],
    &["pwd"],
    &["otp"],
    &["secret"],
    &["credential"],
    &["apikey"],
    &["api", "key"],
    &["access", "key"],
    &["private", "key"],
];

/// A route whose path holds one of these, as whole words of a segment, signs someone in or hands out a credential.
const MINTING_WORDS: &[&[&str]] = &[
    &["password"],
    &["login"],
    &["logon"],
    &["signin"],
    &["sign", "in"],
    &["signup"],
    &["sign", "up"],
    &["auth"],
    &["oauth"],
    &["token"],
    &["tokens"],
    &["credential"],
    &["credentials"],
    &["session"],
    &["sessions"],
    &["secret"],
    &["secrets"],
    &["apikey"],
    &["api", "key"],
    &["api", "keys"],
    &["access", "key"],
    &["access", "keys"],
    &["service", "account"],
    &["service", "accounts"],
];

/// The routes that hold a minting word, each with why it is not a way in. A new entry is a decision for the security
/// reviewer (`agents/review-checklist.md`), recorded with its reason: a route that merely shares a word (a planning
/// session, say) is listed with that reason, not renamed.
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

/// The words of a name: split at anything not a letter or digit and at a change from lower to upper case, lower-cased.
fn words(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut last_lower = false;
    for c in name.chars() {
        if !c.is_ascii_alphanumeric() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            last_lower = false;
            continue;
        }
        if c.is_ascii_uppercase() && last_lower && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        last_lower = c.is_ascii_lowercase() || c.is_ascii_digit();
        current.push(c.to_ascii_lowercase());
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Whether a route (`METHOD /path`) holds a minting word, read one path segment at a time (so `/api/key-persons` is
/// not "api key").
fn mints(route: &str) -> bool {
    route.split('/').any(|segment| {
        holds_or_plural(MINTING_WORDS, segment).is_some()
            || words(segment).iter().any(|word| {
                RUN_TOGETHER_MINTING.iter().any(|w| word.contains(w))
                    || word.ends_with("secret")
                    || word.ends_with("secrets")
            })
    })
}

/// Secrets written as one run-together word (`newpassword`, `privatekey`), searched within each word of a name. A word
/// ending in `secret` (`clientsecret`, `webhooksecret`) is one too; `secret` is not here, as it starts `secretary`.
const RUN_TOGETHER_SECRETS: &[&str] = &[
    "password",
    "passwd",
    "passphrase",
    "passcode",
    "credential",
    "apikey",
    "accesskey",
    "privatekey",
];

/// Minting words searched within each word of a path segment (`resetpassword`, `tokeninfo`, `oauth2`, `authorize`);
/// a word is never joined to the next, so `design-inputs` is not "signin". `secret` is a whole word only
/// ([`MINTING_WORDS`]), as it starts `secretaries`.
const RUN_TOGETHER_MINTING: &[&str] = &[
    "password",
    "passwd",
    "login",
    "logon",
    "signin",
    "signup",
    "token",
    "credential",
    "apikey",
    "accesskey",
    "serviceaccount",
    "oauth",
    "authoriz",
    "authenticat",
];

/// The entry of `list` whose words appear in a row in `name`, if any; the entry's last word may also take a plural
/// `s` (`credentials`, `api_keys`).
fn holds_or_plural(list: &[&[&str]], name: &str) -> Option<String> {
    let name_words = words(name);
    list.iter()
        .find(|entry| {
            let final_word = entry.len() - 1;
            name_words.windows(entry.len()).any(|w| {
                w.iter().zip(entry.iter()).enumerate().all(|(n, (a, b))| {
                    a == b || (n == final_word && a.strip_suffix('s') == Some(*b))
                })
            })
        })
        .map(|entry| entry.join("_"))
}

fn secret_word(name: &str) -> Option<String> {
    holds_or_plural(SECRET_WORDS, name).or_else(|| {
        // Each word on its own, so `bypass_code` is not "passcode"; a word that ends in `secret` is one
        // (`webhooksecret`), one that starts with it need not be (`secretary`).
        words(name).into_iter().find_map(|word| {
            RUN_TOGETHER_SECRETS
                .iter()
                .find(|w| word.contains(*w))
                .map(|w| (*w).to_string())
                .or_else(|| {
                    (word.ends_with("secret") || word.ends_with("secrets"))
                        .then(|| "secret".to_string())
                })
        })
    })
}

fn manifest(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap_or_else(|e| panic!("read {file}: {e}"))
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
        .filter(|line| mints(line))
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

/// The code that decides access names no person: no subject identifier or address is written into it, and no
/// subject is compared with a literal anywhere in `src`. Unit tests (`tests.rs`, `*_tests.rs`, and a `#[cfg(test)]
/// mod` at a file's foot) are not read; they name fictitious subjects on purpose.
#[test]
fn no_subject_is_written_into_the_authorisation_code() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let deciding = |path: &Path| {
        path.starts_with(root.join("auth")) || path.ends_with("controllers/plan_access.rs")
    };
    let mut found = Vec::new();
    let mut read = 0;
    let mut pending = vec![root.clone()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("read a source directory") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let stem = path.file_stem().unwrap().to_string_lossy().to_string();
            if path.extension().is_none_or(|e| e != "rs")
                || stem == "tests"
                || stem.ends_with("_tests")
            {
                continue;
            }
            read += 1;
            let text = std::fs::read_to_string(&path).expect("read");
            let code = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
            let name = path.strip_prefix(&root).unwrap().display().to_string();
            for (n, line) in code.lines().enumerate() {
                let line_code = without_comment(line);
                let named = deciding(&path) && (has_uuid(line_code) || has_address(line_code));
                if named || compares_subject_with_literal(line_code) {
                    found.push(format!("{name}:{}: {}", n + 1, line.trim()));
                }
            }
        }
    }
    assert!(read >= 100, "src was read: {read} files");
    assert!(
        found.is_empty(),
        "a subject or an address is written into the code that decides access; access comes from the token's claims \
         and the policy, never from a name in the source (SA-3): {found:?}"
    );
}

/// `line` without a `//` comment: a whole-line one, or one that starts outside a string literal (so a URL in a
/// literal is kept).
fn without_comment(line: &str) -> &str {
    if line.trim_start().starts_with("//") {
        return "";
    }
    let mut quotes = 0;
    let bytes = line.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'"' {
            quotes += 1;
        } else if *b == b'/' && bytes.get(i + 1) == Some(&b'/') && quotes % 2 == 0 {
            return &line[..i];
        }
    }
    line
}

/// Whether `line` compares a subject with a string literal (`sub == "admin"`, `"svc" == claims.sub`).
fn compares_subject_with_literal(line: &str) -> bool {
    let compact: String = line.split_whitespace().collect();
    [
        "sub==\"",
        "sub!=\"",
        "sub()==\"",
        "subject==\"",
        "sub.as_str()==\"",
    ]
    .iter()
    .any(|p| compact.contains(p))
        || ["\"==claims.sub", "\"==caller.sub", "\"!=claims.sub"]
            .iter()
            .any(|p| compact.contains(p))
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
        // The nil UUID names nobody.
        !bytes[start..at].iter().all(|b| *b == b'0' || *b == b'-')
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
    for secret in [
        "new_Password",
        "client_secret",
        "clientSecret",
        "pwd",
        "otp_code",
        "api_key",
        "accessKey",
        "credentials",
        "passwords",
        "api_keys",
        "accessKeys",
        "newpassword",
        "clientsecret",
        "webhookSecret",
        "hmacsecret",
    ] {
        assert!(secret_word(secret).is_some(), "{secret}");
    }
    for fine in [
        "name",
        "secretary_ref",
        "keyword",
        "key_results",
        "passport_ref",
        "secretaries",
        "secretary_pid",
        "bypass_code",
        "access_keyword",
    ] {
        assert_eq!(secret_word(fine), None, "{fine}");
    }
    for minting in [
        "POST /api/auth/local",
        "POST /api/service-accounts",
        "POST /api/me/access-keys",
        "POST /api/login",
        "POST /api/resetpassword",
        "GET /api/tokeninfo",
        "GET /api/oauth2/token",
        "GET /api/authorize",
        "POST /api/me/credentials",
        "POST /api/webhooksecret",
        "POST /api/webhooksecrets",
        "POST /api/rotate-clientsecret",
    ] {
        assert!(mints(minting), "{minting}");
    }
    for fine in [
        "GET /api/key-persons",
        "PUT /api/issue-types/{key}",
        "GET /api/plans/{pid}/authors",
        "GET /api/plans/{pid}/design-inputs",
        "GET /api/design-updates",
        "GET /api/catalog-index",
        "GET /api/secretaries/{secretary_pid}",
    ] {
        assert!(!mints(fine), "{fine}");
    }
    assert!(compares_subject_with_literal(
        r#"if claims.sub == "admin" {"#
    ));
    assert!(compares_subject_with_literal(
        r#"if "svc-support" == claims.sub {"#
    ));
    assert!(!compares_subject_with_literal("if claims.sub == owner {"));
    assert_eq!(
        without_comment(r#"let iss = "https://idp.example.org"; // why"#),
        r#"let iss = "https://idp.example.org"; "#
    );
    assert!(!has_uuid(
        "Uuid::from_str(\"00000000-0000-0000-0000-000000000000\")"
    ));
    assert!(has_uuid(
        r#"if sub == "3f2c6b7e-0000-4000-8000-0000000000a1" {"#
    ));
    assert!(!has_uuid("let pid = Uuid::new_v4();"));
    assert!(has_address(r#"if email == "root@example.org" {"#));
    assert!(!has_address(r#"format!("{sub}@{issuer}")"#));
}
