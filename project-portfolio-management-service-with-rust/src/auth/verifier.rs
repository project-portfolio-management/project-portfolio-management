//! Token verification: the process-wide PASETO verifier (and the Keycloak one), its key sources and refresh, and the bearer-token extraction.

#[allow(
    clippy::wildcard_imports,
    reason = "the parent module holds the shared imports and the other parts"
)]
use super::*;

/// Default issuer expected in tokens (`iss`).
#[cfg(feature = "paseto")]
pub(super) const DEFAULT_ISSUER: &str = "authentication-service";

/// Default audience expected in tokens (`aud`).
#[cfg(feature = "paseto")]
pub(super) const DEFAULT_AUDIENCE: &str = "main-x-service";

/// The process-wide token verifier, seeded by `init` at boot (or, if
/// `init` never ran — e.g. in unit tests — built lazily from the
/// environment on first use). Shared behind an `Arc` and read-only.
#[cfg(feature = "paseto")]
pub(super) static VERIFIER: OnceLock<Option<ReloadableVerifier>> = OnceLock::new();

/// The process-wide token verifier (see `VERIFIER` and the module
/// docs). Shared behind an `Arc` and read-only. `None` when not even an empty key set could be built, which is not
/// expected: every token is then refused, as with an empty key set.
#[cfg(feature = "paseto")]
#[must_use]
pub fn verifier() -> Option<&'static ReloadableVerifier> {
    VERIFIER
        .get_or_init(|| build_from_env().map(ReloadableVerifier::new))
        .as_ref()
}

/// Seed the process-wide `verifier` before the app serves traffic
/// (called from `App::after_routes`). When `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL` is
/// set (non-blank) the published key set is fetched over HTTP **once** —
/// no refresh loop — and, on success, wins over the
/// `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS` env key set; on fetch failure, or with the URL
/// unset/blank, the verifier is built from the environment exactly as
/// before, so the service always boots. Idempotent: a no-op when the
/// verifier is already built.
// `async` in every feature shape so `app.rs` has one call site; only the
// `paseto` half awaits (the key fetch).
pub async fn init() {
    #[cfg(feature = "paseto")]
    init_paseto().await;
    #[cfg(feature = "keycloak")]
    init_keycloak();
    super::oidc::init_oidc().await;
}

/// Seed the PASETO `verifier` (the `paseto` half of `init`).
#[cfg(feature = "paseto")]
pub(super) async fn init_paseto() {
    let Some(fallback) = build_from_env() else {
        tracing::error!(
            "auth: no PASETO verifier could be built; every PASETO token will be refused"
        );
        return;
    };
    let built = match std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        Some(url) => {
            let issuer = env_or("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", DEFAULT_ISSUER);
            let audience = env_or(
                "PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_AUDIENCE",
                DEFAULT_AUDIENCE,
            );
            fetch_or(url.trim(), &issuer, &audience, fallback).await
        }
        None => fallback,
    };
    // `store` rather than `set`: the holder may already exist (a lazy
    // `verifier()` call beat us here), and the boot-fetched key set
    // should win either way.
    if let Some(holder) = verifier() {
        holder.store(built);
    }
}

/// The process-wide Keycloak verifier, present only when
/// `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_URL` is set and valid.
#[cfg(feature = "keycloak")]
pub(super) static KEYCLOAK: OnceLock<authentication_verifier::keycloak::KeycloakVerifier> =
    OnceLock::new();

/// The Keycloak verifier, or `None` when Keycloak is not configured (or was
/// configured badly — see [`init_keycloak`]).
#[cfg(feature = "keycloak")]
#[must_use]
pub fn keycloak_verifier() -> Option<&'static authentication_verifier::keycloak::KeycloakVerifier> {
    KEYCLOAK.get()
}

/// Build the Keycloak verifier from `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_*`.
/// Fail-closed and non-fatal, like the PASETO key loaders: a missing URL
/// leaves Keycloak off; a malformed configuration logs an error and leaves
/// it off (Keycloak tokens are then rejected), and the service still boots.
/// Must run inside the Tokio runtime (discovery starts in the background).
#[cfg(feature = "keycloak")]
pub(super) fn init_keycloak() {
    use authentication_verifier::keycloak::{KeycloakSettings, KeycloakVerifier};
    if KEYCLOAK.get().is_some() {
        return;
    }
    match KeycloakSettings::from_env("PROJECT_PORTFOLIO_MANAGEMENT") {
        Ok(None) => {}
        Ok(Some(settings)) => {
            let issuer = settings.expected_issuer();
            match KeycloakVerifier::new(settings) {
                Ok(verifier) => {
                    let _ = KEYCLOAK.set(verifier);
                    tracing::info!(%issuer, "auth: Keycloak access tokens accepted");
                }
                Err(error) => {
                    tracing::error!(%error, "auth: Keycloak configuration rejected; Keycloak tokens will be refused");
                }
            }
        }
        Err(error) => {
            tracing::error!(%error, "auth: PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_* is invalid; Keycloak tokens will be refused");
        }
    }
}

/// Default key-set refresh interval (seconds) when
/// `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS` is unset. One
/// hour: rotation is infrequent, so a slow poll suffices.
#[cfg(feature = "paseto")]
pub(super) const KEY_REFRESH_DEFAULT_SECS: u64 = 3600;

/// Spawn the background loop that re-fetches the published key set from
/// `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL` and swaps it into the live
/// `verifier`, so **a key rotation needs no restart**.
///
/// A failed fetch **keeps the current key set** — a transient
/// auth-service outage must not lock every caller out. Interval from
/// `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS` (default
/// `KEY_REFRESH_DEFAULT_SECS`); `0` disables the loop. A no-op when
/// the URL is unset, since an env-supplied key set has nothing to
/// re-fetch.
pub fn spawn_key_refresh() {
    #[cfg(feature = "paseto")]
    spawn_paseto_key_refresh();
}

/// The `paseto` half of [`spawn_key_refresh`].
#[cfg(feature = "paseto")]
pub(super) fn spawn_paseto_key_refresh() {
    let Some(url) = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL")
        .ok()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
    else {
        return;
    };
    let secs = std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(KEY_REFRESH_DEFAULT_SECS);
    if secs == 0 {
        return;
    }
    let issuer = env_or("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", DEFAULT_ISSUER);
    let audience = env_or(
        "PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_AUDIENCE",
        DEFAULT_AUDIENCE,
    );
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(secs));
        ticker.tick().await; // the first tick is immediate — skip it
        loop {
            ticker.tick().await;
            match Verifier::from_paseto_keys_url(&url, &issuer, &audience).await {
                Ok(fetched) => {
                    tracing::info!(keys = fetched.key_count(), "refreshed PASETO key set");
                    if let Some(holder) = verifier() {
                        holder.store(fetched);
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "PASETO key-set refresh failed; keeping current keys");
                }
            }
        }
    });
    tracing::info!(secs, "polling the published key set for rotation");
}

/// Build a verifier by fetching the published key set from `url`
/// ([`Verifier::from_paseto_keys_url`]); on success the fetched key set
/// wins (`tracing::info!`), on any fetch/parse failure the given
/// `fallback` verifier is returned after a `tracing::warn!` — never a
/// panic, so the caller always boots. Pure dependency injection (URL,
/// issuer, audience and fallback are all passed in), so it is testable
/// against a local HTTP listener without touching the process global.
#[cfg(feature = "paseto")]
pub async fn fetch_or(url: &str, issuer: &str, audience: &str, fallback: Verifier) -> Verifier {
    crate::tls::install_provider(); // reqwest is built with `rustls-no-provider` (idempotent).
    match Verifier::from_paseto_keys_url(url, issuer, audience).await {
        Ok(fetched) => {
            tracing::info!(
                url,
                keys = fetched.key_count(),
                "PASETO key set fetched over HTTP; fetched key set wins over the env key set"
            );
            fetched
        }
        Err(error) => {
            tracing::warn!(
                url,
                %error,
                "PASETO key set fetch failed; falling back to the env-configured key set"
            );
            fallback
        }
    }
}

/// Read env var `name`, treating unset/blank as absent and falling back
/// to `default`. Used for the issuer/audience so a blank value doesn't
/// override the sensible default.
#[cfg(feature = "paseto")]
pub(super) fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

/// Build the process-wide [`Verifier`] from the environment: issuer,
/// audience, and the published key set. A missing/blank/unparseable key
/// set yields an empty key set (every token rejected) so the service still
/// boots without credentials configured.
#[cfg(feature = "paseto")]
pub(super) fn build_from_env() -> Option<Verifier> {
    let issuer = env_or("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", DEFAULT_ISSUER);
    let audience = env_or(
        "PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_AUDIENCE",
        DEFAULT_AUDIENCE,
    );
    let raw_keys = match crate::secret_file::read_env_or_file(
        "PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS",
        "PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE",
        |k| std::env::var(k).ok(),
    ) {
        Ok(value) => value,
        Err(refusal) => {
            tracing::error!(error = %refusal, "auth: invalid PASETO key configuration");
            return empty_verifier(&issuer, &audience);
        }
    };
    let keys = raw_keys
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
        .unwrap_or_else(|| serde_json::json!({ "keys": [] }));
    Verifier::from_paseto_keys_value(&keys, &issuer, &audience)
        .ok()
        .or_else(|| empty_verifier(&issuer, &audience))
}

/// A verifier with no keys: rejects every token until a real key set is
/// configured. An empty `keys` array parses, so `None` is not expected.
#[cfg(feature = "paseto")]
pub(super) fn empty_verifier(issuer: &str, audience: &str) -> Option<Verifier> {
    let empty = serde_json::json!({ "keys": [] });
    Verifier::from_paseto_keys_value(&empty, issuer, audience).ok()
}

/// Extract and verify the bearer token from request headers. Pure (the
/// verifier is passed in), so it is unit-testable without the global.
///
/// # Errors
///
/// `401` when the `Authorization` header is missing, is not a bearer
/// token, or the token fails PASETO signature / issuer / audience / expiry
/// verification.
#[cfg(feature = "paseto")]
pub fn bearer_claims(
    headers: &HeaderMap,
    verifier: &Verifier,
) -> Result<Claims, (StatusCode, String)> {
    let token = bearer_token(headers)?;
    verifier
        .verify(token)
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))
}

/// The bearer token from the `Authorization` header, trimmed.
///
/// # Errors
///
/// `401` when the header is missing or is not a bearer token.
pub(super) fn bearer_token(headers: &HeaderMap) -> Result<&str, (StatusCode, String)> {
    let header = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or((
            StatusCode::UNAUTHORIZED,
            "missing authorization header".to_string(),
        ))?;
    header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(str::trim)
        .ok_or((
            StatusCode::UNAUTHORIZED,
            "expected bearer token".to_string(),
        ))
}

#[cfg(all(test, feature = "paseto"))]
mod coverage_tests {
    use super::*;

    #[tokio::test]
    async fn environment_verifier_paths_run_in_fresh_child_processes() {
        const NAME: &str = "auth::verifier::coverage_tests::environment_verifier_paths_run_in_fresh_child_processes";
        if let Ok(case) = std::env::var("PPM_VERIFIER_TEST_CASE") {
            match case.as_str() {
                "default" => {
                    assert_eq!(env_or("PPM_MISSING_VALUE", "fallback"), "fallback");
                    assert_eq!(build_from_env().unwrap().key_count(), 0);
                    init_paseto().await;
                    spawn_paseto_key_refresh();
                }
                "blank" => {
                    assert_eq!(
                        env_or("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", "fallback"),
                        "fallback"
                    );
                    assert_eq!(build_from_env().unwrap().key_count(), 0);
                    spawn_paseto_key_refresh();
                }
                "invalid" => {
                    assert_eq!(
                        env_or("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", "fallback"),
                        "custom"
                    );
                    assert_eq!(build_from_env().unwrap().key_count(), 0);
                    spawn_paseto_key_refresh();
                }
                _ => unreachable!(),
            }
            return;
        }
        let executable = std::env::current_exe().unwrap();
        for case in ["default", "blank", "invalid"] {
            let mut child = std::process::Command::new(&executable);
            child
                .arg("--exact")
                .arg(NAME)
                .arg("--nocapture")
                .env("PPM_VERIFIER_TEST_CASE", case)
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_AUDIENCE");
            if case == "blank" {
                child
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", " ")
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL", " ");
            } else if case == "invalid" {
                child
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER", "custom")
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS", "not json")
                    .env(
                        "PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL",
                        "http://127.0.0.1:1/keys",
                    )
                    .env("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_REFRESH_SECS", "0");
            }
            assert!(child.status().unwrap().success(), "verifier child {case}");
        }
    }
}

/// Authenticate a request through every credential type this build
/// accepts, against the process-wide verifiers. A token beginning `v4.` is
/// a PASETO; a JWT from the configured OIDC issuer goes to [`super::oidc`]; anything else is offered to
/// Keycloak when configured. Each
/// path fails closed with `401`.
///
/// # Errors
///
/// `401` when the header is missing or not a bearer token, the token fails
/// verification, or no verifier in this build accepts its type.
// `async` for the Keycloak path (JWKS refresh); a PASETO-only build never awaits. An `allow`, not an
// `expect`: the lint fires in that build and not in an all-features one.
#[allow(clippy::unused_async)]
pub async fn request_claims(headers: &HeaderMap) -> Result<Claims, (StatusCode, String)> {
    let token = bearer_token(headers)?;
    // WW-1.12: a JWT whose (unverified) issuer is the configured OpenID Connect provider goes to that verifier,
    // which then checks everything, the issuer included. Any other non-PASETO token falls through to Keycloak.
    if !token.starts_with("v4.")
        && let Some(oidc) = super::oidc::oidc_verifier()
        && super::oidc::unverified_issuer(token).as_deref() == Some(oidc.issuer())
    {
        return oidc
            .verify(token)
            .await
            .map_err(|e| (StatusCode::UNAUTHORIZED, e));
    }
    #[cfg(feature = "keycloak")]
    if !token.starts_with("v4.")
        && let Some(keycloak) = keycloak_verifier()
    {
        return keycloak
            .verify(token)
            .await
            .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()));
    }
    #[cfg(feature = "paseto")]
    {
        verifier()
            .ok_or_else(|| {
                (
                    StatusCode::UNAUTHORIZED,
                    "no verifier is available".to_string(),
                )
            })?
            .current()
            .verify(token)
            .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))
    }
    #[cfg(not(feature = "paseto"))]
    {
        let _ = token;
        Err((
            StatusCode::UNAUTHORIZED,
            "no verifier accepts this credential".to_string(),
        ))
    }
}

#[cfg(all(test, feature = "paseto"))]
mod verifier_unit_tests {
    use super::*;

    #[tokio::test]
    async fn fetch_or_uses_remote_keys_on_ok_and_fallback_on_error() {
        use base64::Engine;
        let pub_bytes = ed25519_dalek::SigningKey::from_bytes(&[7; 32])
            .verifying_key()
            .to_bytes();
        let x = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(pub_bytes);
        let jwks = serde_json::json!({
            "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig", "kid": "k1", "x": x }]
        })
        .to_string();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let app = axum::Router::new()
            .route(
                "/ok",
                axum::routing::get(move || {
                    let body = jwks.clone();
                    async move { (StatusCode::OK, body) }
                }),
            )
            .route(
                "/err",
                axum::routing::get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
            );
        let srv = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let fallback = empty_verifier(DEFAULT_ISSUER, DEFAULT_AUDIENCE).unwrap();
        assert_eq!(fallback.key_count(), 0);
        let got_ok = fetch_or(
            &format!("http://127.0.0.1:{port}/ok"),
            DEFAULT_ISSUER,
            DEFAULT_AUDIENCE,
            empty_verifier(DEFAULT_ISSUER, DEFAULT_AUDIENCE).unwrap(),
        )
        .await;
        assert_eq!(got_ok.key_count(), 1);
        let got_err = fetch_or(
            &format!("http://127.0.0.1:{port}/err"),
            DEFAULT_ISSUER,
            DEFAULT_AUDIENCE,
            fallback,
        )
        .await;
        assert_eq!(got_err.key_count(), 0);
        srv.abort();
    }

    #[test]
    fn bearer_token_and_claims_refuse_missing_non_bearer_and_unknown_tokens() {
        let empty = empty_verifier(DEFAULT_ISSUER, DEFAULT_AUDIENCE).unwrap();
        let none = HeaderMap::new();
        let (code, msg) = bearer_token(&none).unwrap_err();
        assert_eq!(code, StatusCode::UNAUTHORIZED);
        assert_eq!(msg, "missing authorization header");
        assert_eq!(
            bearer_claims(&none, &empty).unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );

        let mut basic = HeaderMap::new();
        basic.insert(AUTHORIZATION, "Basic dXNlcjpwYXNz".parse().unwrap());
        let (code, msg) = bearer_token(&basic).unwrap_err();
        assert_eq!(code, StatusCode::UNAUTHORIZED);
        assert_eq!(msg, "expected bearer token");

        let mut lower = HeaderMap::new();
        lower.insert(
            AUTHORIZATION,
            "bearer   v4.public.not-a-real-token  ".parse().unwrap(),
        );
        assert_eq!(bearer_token(&lower).unwrap(), "v4.public.not-a-real-token");
        assert_eq!(
            bearer_claims(&lower, &empty).unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn unreadable_keys_file_request_claims_and_bad_keycloak_fail_closed_in_child_processes() {
        const NAME: &str = "auth::verifier::verifier_unit_tests::unreadable_keys_file_request_claims_and_bad_keycloak_fail_closed_in_child_processes";
        if let Ok(case) = std::env::var("PPM_VERIFIER_EXTRA_CASE") {
            match case.as_str() {
                "missing_file" => {
                    assert_eq!(build_from_env().unwrap().key_count(), 0);
                    let none = HeaderMap::new();
                    assert_eq!(
                        request_claims(&none).await.unwrap_err().0,
                        StatusCode::UNAUTHORIZED
                    );
                    let mut lower = HeaderMap::new();
                    lower.insert(
                        AUTHORIZATION,
                        "bearer v4.public.not-a-real-token".parse().unwrap(),
                    );
                    assert_eq!(
                        request_claims(&lower).await.unwrap_err().0,
                        StatusCode::UNAUTHORIZED
                    );
                }
                "keycloak_invalid" => {
                    init().await;
                    assert_eq!(verifier().unwrap().current().key_count(), 0);
                    #[cfg(feature = "keycloak")]
                    assert!(keycloak_verifier().is_none());
                }
                _ => unreachable!(),
            }
            return;
        }
        let executable = std::env::current_exe().unwrap();
        for case in ["missing_file", "keycloak_invalid"] {
            let mut child = std::process::Command::new(&executable);
            child
                .arg("--exact")
                .arg(NAME)
                .arg("--nocapture")
                .env("PPM_VERIFIER_EXTRA_CASE", case)
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_AUDIENCE")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_OIDC_AUDIENCES")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_URL")
                .env_remove("PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_REALM");
            if case == "missing_file" {
                child.env(
                    "PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE",
                    "/definitely/missing/paseto-keys.json",
                );
            } else {
                child.env("PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_URL", "not-a-url");
            }
            assert!(
                child.status().unwrap().success(),
                "verifier extra child {case}"
            );
        }
    }
}
