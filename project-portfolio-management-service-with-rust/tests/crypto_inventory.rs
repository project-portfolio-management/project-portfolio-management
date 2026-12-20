//! The cryptography inventory cannot go stale unnoticed (spec "Post-quantum key exchange", PQC-7): every crate in a
//! lock file whose name says it does cryptography is named in `spec/post-quantum-cryptography/inventory.md`. When this
//! fails, say in the inventory what the new crate is for, which algorithm it brings and whether it opens a connection
//! (a TLS stack with a provider of its own may not offer the hybrid).

use std::path::Path;

/// Words that, as a part of a crate's name between `-` and `_`, mark it. A name test cannot know every library: a
/// cryptographic crate with an unrelated name passes unseen.
const WORDS: &[&str] = &[
    "aes",
    "argon2",
    "bcrypt",
    "blake2",
    "blake3",
    "boring",
    "chacha",
    "chacha20",
    "chacha20poly1305",
    "crypto",
    "curve25519",
    "dalek",
    "digest",
    "dsa",
    "ecdsa",
    "ed25519",
    "fiat",
    "hkdf",
    "hmac",
    "jsonwebtoken",
    "keccak",
    "kem",
    "keycloak",
    "mac",
    "md",
    "openssl",
    "oqs",
    "p256",
    "p384",
    "p521",
    "paseto",
    "pbkdf2",
    "pqcrypto",
    "ring",
    "rsa",
    "rustls",
    "scrypt",
    "sha1",
    "sha2",
    "sha3",
    "signature",
    "stringprep",
    "subtle",
    "tls",
    "webpki",
    "x25519",
];

fn is_cryptographic(name: &str) -> bool {
    name.starts_with("aws-lc")
        || name == "authentication-verifier"
        || name.split(['-', '_']).any(|part| WORDS.contains(&part))
}

#[test]
fn the_name_test_finds_what_it_should() {
    for name in [
        "ring",
        "aws-lc-sys",
        "tokio-rustls",
        "md-5",
        "ml-kem",
        "ml-dsa",
        "rusty_paseto",
        "native-tls",
        "s2n-tls",
    ] {
        assert!(is_cryptographic(name), "{name}");
    }
    for name in [
        "sharded-slab",
        "windows-strings",
        "serde-querystring",
        "tokio",
        "aws-config",
    ] {
        assert!(!is_cryptographic(name), "{name}");
    }
}

#[test]
fn every_cryptographic_crate_is_in_the_inventory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let inventory =
        std::fs::read_to_string(root.join("spec/post-quantum-cryptography/inventory.md"))
            .expect("the inventory");
    let mut missing = Vec::new();
    for lock in [
        "project-portfolio-management-service-with-rust/Cargo.lock",
        "project-portfolio-management-matcher-with-rust/Cargo.lock",
    ] {
        let text = std::fs::read_to_string(root.join(lock)).expect("a lock file");
        let names = text
            .lines()
            .filter_map(|line| line.strip_prefix("name = \""))
            .filter_map(|rest| rest.strip_suffix('"'));
        for name in names.filter(|name| is_cryptographic(name)) {
            if !inventory.contains(&format!("`{name}`")) {
                missing.push(format!("{lock}: {name}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "not in spec/post-quantum-cryptography/inventory.md: {missing:#?}"
    );
}

/// PQC-13: where this service chooses a cryptography provider, it chooses `aws-lc-rs`. `ring` is still linked, because
/// libraries choose it (the inventory says which).
#[test]
fn the_service_selects_ring_nowhere_itself() {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .expect("the manifest");
    let mut offenders = Vec::new();
    for line in manifest
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
    {
        if line.contains("\"ring\"") {
            offenders.push(line.to_string());
        }
        // Its default feature is `ring`.
        if line.starts_with("testcontainers =")
            && !(line.contains("default-features = false") && line.contains("aws-lc-rs"))
        {
            offenders.push(line.to_string());
        }
    }
    assert!(offenders.is_empty(), "choose aws-lc-rs: {offenders:#?}");
}

/// PQC-1: the provider is this service's choice, so neither the service nor its tests call axa's `install_provider`.
#[test]
fn the_service_installs_its_own_provider_not_axas() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut stack = vec![root.join("src"), root.join("tests"), root.join("benches")];
    let mut offenders = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("read a directory") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if !path.ends_with("tls.rs")
                // This file names the call it looks for.
                && !path.ends_with("crypto_inventory.rs")
                && std::fs::read_to_string(&path)
                    .expect("read")
                    .contains("axa::tls::install_provider")
            {
                offenders.push(path);
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "use crate::tls::install_provider: {offenders:?}"
    );
}

/// PQC-3: the database client offers the post-quantum hybrid. A stand-in server says yes to TLS and reads what sqlx
/// sends first.
#[tokio::test]
async fn the_database_client_offers_a_hybrid_key_share() {
    use sqlx::Connection as _;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    project_portfolio_management::tls::install_provider();
    let server = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let url = format!(
        "postgres://u:p@{}/d?sslmode=require",
        server.local_addr().expect("address")
    );
    let hello = tokio::spawn(async move {
        let (mut socket, _) = server.accept().await.expect("accept");
        let mut ssl_request = [0; 8];
        socket
            .read_exact(&mut ssl_request)
            .await
            .expect("SSLRequest");
        socket.write_all(b"S").await.expect("yes");
        let mut header = [0; 5];
        socket.read_exact(&mut header).await.expect("record header");
        let mut body = vec![0; usize::from(u16::from_be_bytes([header[3], header[4]]))];
        socket.read_exact(&mut body).await.expect("ClientHello");
        body
    });
    // The stand-in hangs up after the ClientHello, so the connection fails.
    assert!(sqlx::PgConnection::connect(&url).await.is_err());
    let hello = hello.await.expect("the server task");
    // The group, 0x11EC, and its key share's length, 0x04C0.
    assert!(
        hello.windows(4).any(|w| w == [0x11, 0xEC, 0x04, 0xC0]),
        "no hybrid key share"
    );
}

/// PQC-10: PASETO refuses non-v4.public versions and OIDC refuses `alg: "none"` JWTs.
#[tokio::test]
async fn signed_tokens_refuse_unknown_versions_and_none_algorithm() {
    use authentication_verifier::Verifier;
    use project_portfolio_management::auth::oidc::{OidcSettings, OidcVerifier};
    use std::collections::BTreeMap;

    let paseto = Verifier::from_paseto_keys_value(
        &serde_json::json!({ "keys": [] }),
        "authentication-service",
        "main-x-service",
    )
    .expect("empty key set");
    for bad in ["v3.public.ZmFrZQ", "v4.local.ZmFrZQ", "v9.public.ZmFrZQ"] {
        assert!(paseto.verify(bad).is_err(), "accepted {bad}");
    }

    let settings = OidcSettings {
        issuer: "https://idp.example.com".to_string(),
        audiences: vec!["ppm".to_string()],
        roles_claim: "roles".to_string(),
        role_map: BTreeMap::new(),
        require_verified_email: true,
    };
    let oidc = OidcVerifier::with_keys(settings, jsonwebtoken::jwk::JwkSet { keys: Vec::new() });
    // {"alg":"none","typ":"JWT"}.{"sub":"1"}.
    let err = oidc
        .verify("eyJhbGciOiJub25lIiwidHlwIjoiSldUIn0.eyJzdWIiOiIxIn0.")
        .await
        .expect_err("alg=none must be refused");
    assert!(
        err.contains("unknown variant `none`") || err.contains("not accepted"),
        "unexpected error: {err}"
    );
}
