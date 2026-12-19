//! Response caching on [`crate::cache`] (Redis in production).
//!
//! Correctness first: the privacy gates (`privacy_mw`, handling marks, break-glass) run in middleware
//! **before** the handler, so a cache hit has already passed them. Entries are keyed by caller and by
//! a write **epoch**: any successful non-read request anywhere replaces the epoch, which orphans every
//! entry at once. A short lifetime is the backstop for changes that bypass the API (retention purge,
//! direct database edits, the passing of a date). The epoch is read before the data, so a result
//! computed across a write is stored under the old epoch and never found again. If the cache is down
//! the answer is simply computed: caching never fails a request.

use std::time::Duration;

use crate::cache::Cache;
use axa::AppContext;
use axum::{extract::Request, extract::State, http::Method, middleware::Next, response::Response};
use uuid::Uuid;

/// Cache key of the current epoch; changing it orphans every entry written under the old one.
const EPOCH_KEY: &str = "epoch";
/// How long an entry lives even if nothing is written.
pub const TTL: Duration = Duration::from_secs(30);

/// The current epoch (created on first use).
pub async fn epoch(ctx: &AppContext) -> String {
    if let Ok(Some(e)) = Cache::of(ctx).get::<String>(EPOCH_KEY).await {
        return e;
    }
    let e = Uuid::new_v4().to_string();
    let _ = Cache::of(ctx)
        .insert_with_expiry(EPOCH_KEY, &e, Duration::from_hours(24))
        .await;
    e
}

/// Orphan every cached entry.
pub async fn bump(ctx: &AppContext) {
    let _ = Cache::of(ctx)
        .insert_with_expiry(
            EPOCH_KEY,
            &Uuid::new_v4().to_string(),
            Duration::from_hours(24),
        )
        .await;
}

/// The key, behind the deployment's prefix ([`crate::cache::prefix`]), for `what` asked by `caller` (their token subject, or `anonymous`).
#[must_use]
pub fn key(epoch: &str, caller: Option<&str>, what: &str) -> String {
    format!("r:{epoch}:{}:{what}", caller.unwrap_or("anonymous"))
}

/// Caller scope string for response-cache keys: binds the subject AND visibility-affecting
/// token attributes (`clearance`, `access`, `svc`) so a newly minted lower-privilege token
/// never reads a higher-privilege cached response across plans.
#[must_use]
pub fn caller_scope(caller: &crate::auth::MaybeAuthUser) -> String {
    let Some(claims) = caller.claims() else {
        return "anonymous".to_string();
    };
    let join = |k: &str| claims.attrs.get(k).map_or_default(|v| v.join(","));
    format!(
        "{}|c={}|a={}|s={}",
        claims.sub,
        join("clearance"),
        join("access"),
        join("svc")
    )
}

/// Whether a request of this method can have changed data.
#[must_use]
pub fn is_write(m: &Method) -> bool {
    !matches!(*m, Method::GET | Method::HEAD | Method::OPTIONS)
}

/// Middleware: after any successful write, replace the epoch.
pub async fn epoch_mw(State(ctx): State<AppContext>, req: Request, next: Next) -> Response {
    let write = is_write(req.method());
    let res = next.run(req).await;
    if write && !res.status().is_client_error() && !res.status().is_server_error() {
        bump(&ctx).await;
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_differ_by_epoch_and_by_caller() {
        let a = key("e1", Some("alice"), "cpm:p");
        assert_ne!(a, key("e2", Some("alice"), "cpm:p"));
        assert_ne!(a, key("e1", Some("bob"), "cpm:p"));
        assert_ne!(key("e1", None, "x"), key("e1", Some("anonymous2"), "x"));
        assert!(key("e1", None, "x").contains("anonymous"));
    }

    #[test]
    fn caller_scope_separates_privilege_and_clearance_levels() {
        let anon = crate::auth::MaybeAuthUser(None);
        assert_eq!(caller_scope(&anon), "anonymous");
        let make = |clearance: Option<&str>, access: Option<&str>| {
            let mut attrs = std::collections::BTreeMap::new();
            if let Some(c) = clearance {
                attrs.insert("clearance".into(), vec![c.into()]);
            }
            if let Some(a) = access {
                attrs.insert("access".into(), vec![a.into()]);
            }
            crate::auth::MaybeAuthUser(Some(authentication_verifier::Claims {
                sub: "u-1".into(),
                email: String::new(),
                name: String::new(),
                iss: "iss".into(),
                aud: "aud".into(),
                exp: 0,
                iat: 0,
                nbf: None,
                sid: String::new(),
                scope: Vec::new(),
                roles: Vec::new(),
                attrs,
            }))
        };
        let high = caller_scope(&make(Some("secret"), Some("admin")));
        let low = caller_scope(&make(Some("official"), Some("write")));
        assert_ne!(high, low);
    }

    #[test]
    fn only_reads_are_not_writes() {
        assert!(!is_write(&Method::GET) && !is_write(&Method::HEAD) && !is_write(&Method::OPTIONS));
        assert!(
            is_write(&Method::POST)
                && is_write(&Method::PUT)
                && is_write(&Method::DELETE)
                && is_write(&Method::PATCH)
        );
    }
}
