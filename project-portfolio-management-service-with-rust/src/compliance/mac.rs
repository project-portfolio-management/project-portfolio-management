//! Keyed integrity: this crate's binding to the shared
//! [`integrity_mac`] crate.
//!
//! The cryptography, key sourcing, HKDF domain separation, zeroization,
//! and placeholder refusal all live in `integrity/integrity-mac-rust-crate`
//! — one audited implementation rather than one copy per service. See
//! that crate's module docs for what the MAC defends against and why the
//! separation is per (service, domain).
//!
//! What stays here is the part that is genuinely local:
//!
//! - **`Domain`**, this service's own set of MAC purposes. It is an
//!   enum rather than a bare string so every call site stays
//!   exhaustively checked by the compiler; the shared crate takes a
//!   `&str` because the set differs per service and an enum there would
//!   have to know all of them.
//! - **The process key set**, loaded once from this service's own
//!   environment variables.
//!
//! ## Absent key
//!
//! No key configured means **no MAC is written**, and rows carrying one
//! are reported as *unverifiable* rather than as mismatches. This
//! matches how the digests treat rows that predate them: adopting the
//! control must not produce a wall of false accusations, and "I cannot
//! check this" is a different statement from "this is wrong". Both are
//! reported; neither is silently rounded to "verified".

use std::sync::OnceLock;

use integrity_mac::{KeyConfig, KeySet};

pub use integrity_mac::{Assessment, MacVerdict, assess_key_hex, generate_key, write_key_file};

/// This service's identity and environment-variable family.
///
/// The service name is bound into every derived subkey, so this
/// service's tags cannot verify against a sibling's rows even when a
/// deployment shares one root key across a cluster.
pub(crate) const CONFIG: KeyConfig = KeyConfig::new(env!("CARGO_PKG_NAME"), "PORTFOLIO");

/// Environment variable holding the active MAC **root** key, hex-encoded.
pub const KEY_ENV: &str = "PORTFOLIO_INTEGRITY_MAC_KEY";

/// Environment variable naming a **file** whose contents are the
/// hex-encoded root key. Takes precedence over [`KEY_ENV`]; a mounted
/// secret beats an environment variable that every child process
/// inherits and every crash dump records.
pub const KEY_FILE_ENV: &str = "PORTFOLIO_INTEGRITY_MAC_KEY_FILE";

/// Environment variable naming the active key, for the stored prefix.
pub const KEY_ID_ENV: &str = "PORTFOLIO_INTEGRITY_MAC_KEY_ID";

/// Environment variable holding retired keys still needed for
/// verification, as `id:hex` pairs separated by commas.
pub const RETIRED_KEYS_ENV: &str = "PORTFOLIO_INTEGRITY_MAC_KEYS_RETIRED";

/// Minimum root-key length in bytes.
pub const MIN_KEY_LEN: usize = integrity_mac::MIN_KEY_LEN;

/// The purposes that must not share a key.
///
/// Each derives a distinct subkey, so a tag produced for one can never
/// verify as another — regardless of whether their pre-images collide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    /// Per-row audit integrity.
    ///
    /// Named `audit-row` rather than `audit-chain`: this service MACs
    /// each audit row individually and has no chain linking them, so
    /// borrowing the chain's domain label would imply a control that is
    /// not here.
    AuditRow,
    /// Row-level record content integrity.
    Record,
    /// Outbound webhook delivery signing (`agents/share/event-bus.md`
    /// §12, repo `tasks.md` EV-3, this crate's own T-28m).
    ///
    /// A receiver never holds this service's **root** key — it holds
    /// only this domain's derived subkey, computed offline from the
    /// root key plus the published HKDF `info` string
    /// (`KeyConfig::info("webhook")`). Deriving it under its own domain
    /// means handing it to an external receiver cannot be turned into a
    /// forged `audit-row` or `record` tag — see the shared crate's
    /// module docs ("Domain separation").
    Webhook,
}

impl Domain {
    /// The domain label passed to the shared crate.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AuditRow => "audit-row",
            Self::Record => "record",
            Self::Webhook => "webhook",
        }
    }

    /// Every domain, so the key set derives them all at load time rather
    /// than on first use.
    pub(crate) const ALL: [&'static str; 3] = ["audit-row", "record", "webhook"];
}

/// The process key set, loaded once.
///
/// A configuration error disables MAC writing and is logged; it does not
/// prevent boot, matching the ABAC-policy and PASETO-key loaders. The
/// consequence is visible rather than silent: `mac_absent` climbs in
/// every verification report, which is the signal that the key never
/// loaded.
fn keys() -> &'static KeySet {
    static KEYS: OnceLock<KeySet> = OnceLock::new();
    KEYS.get_or_init(|| load_keys(|name| std::env::var(name).ok()))
}

/// The key set from the four settings, read through `lookup`, with what is wrong logged (never the key itself).
fn load_keys(lookup: impl Fn(&str) -> Option<String>) -> KeySet {
    let source = integrity_mac::resolve_root_key(
        lookup(KEY_ENV).as_deref(),
        lookup(KEY_FILE_ENV).as_deref(),
    );
    if let Some(warning) = &source.warning {
        tracing::warn!("{warning}");
    }
    if let Some(error) = &source.error {
        tracing::error!("{error}; integrity MACs disabled");
    }
    if let Some(raw) = &source.key {
        let assessment = assess_key_hex(raw);
        if !assessment.is_usable() {
            // The assessment names the problem, never the key.
            tracing::error!(
                "MAC root key rejected: {}; integrity MACs disabled",
                assessment.describe()
            );
        }
    } else if source.error.is_none() {
        tracing::info!(
            "no {KEY_ENV} or {KEY_FILE_ENV} configured; integrity MACs are not being written"
        );
    }
    KeySet::load_with_domains(
        &CONFIG,
        source.key.as_deref(),
        lookup(RETIRED_KEYS_ENV).as_deref(),
        lookup(KEY_ID_ENV).as_deref(),
        &Domain::ALL,
    )
}

/// Whether a key is configured, so MACs are being written.
#[must_use]
pub fn is_enabled() -> bool {
    keys().is_enabled()
}

/// The active key id, when one is configured.
#[must_use]
pub fn active_key_id() -> Option<&'static str> {
    keys().active_key_id()
}

/// The prefix new MACs are written with: `"<scheme>.<key id>:"`.
#[must_use]
pub fn active_prefix() -> Option<String> {
    keys().active_prefix()
}

/// Compute the stored MAC for a pre-image.
///
/// `None` when no key is configured — the caller stores `NULL`, and
/// verification reports [`MacVerdict::Absent`].
#[must_use]
pub fn tag(domain: Domain, preimage: &[u8]) -> Option<String> {
    keys().tag(domain.as_str(), preimage)
}

/// Check a stored MAC against a pre-image.
#[must_use]
pub fn verify(domain: Domain, stored: Option<&str>, preimage: &[u8]) -> MacVerdict {
    keys().verify(domain.as_str(), stored, preimage)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every domain has a distinct label, since the label *is* the
    /// separation — two domains sharing one would silently share a key.
    #[test]
    fn every_domain_has_a_distinct_label() {
        let labels: Vec<&str> = [Domain::AuditRow, Domain::Record, Domain::Webhook]
            .iter()
            .map(|d| d.as_str())
            .collect();
        let mut unique = labels.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(labels.len(), unique.len(), "duplicate domain label");
    }

    /// `ALL` covers every variant, so the key set pre-derives each one.
    /// A variant missing here still works — the shared crate derives on
    /// demand — but pays an HKDF per call, and the omission would be
    /// invisible without this.
    #[test]
    fn keys_load_from_each_source_and_refuse_what_is_unusable() {
        let key = generate_key().unwrap();
        let settings = |pairs: Vec<(&'static str, String)>| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| v.clone())
            }
        };
        // Nothing configured: off, quietly.
        assert!(!load_keys(|_| None).is_enabled());
        // An inline key, with an id: on, under that id.
        let inline = load_keys(settings(vec![
            (KEY_ENV, key.clone()),
            (KEY_ID_ENV, "k2".to_string()),
        ]));
        assert!(inline.is_enabled());
        assert_eq!(inline.active_key_id(), Some("k2"));
        // A key too short to use: off.
        assert!(!load_keys(settings(vec![(KEY_ENV, "abcd".to_string())])).is_enabled());
        // A key file that cannot be read: off, even with an inline key beside it.
        let missing = load_keys(settings(vec![
            (KEY_ENV, key.clone()),
            (KEY_FILE_ENV, "/definitely/not/a/key".to_string()),
        ]));
        assert!(!missing.is_enabled());
        // A readable key file beside an inline key: the file wins (with a warning).
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("key");
        std::fs::write(&file, &key).unwrap();
        let from_file = load_keys(settings(vec![
            (KEY_ENV, "ignored".to_string()),
            (KEY_FILE_ENV, file.to_string_lossy().to_string()),
        ]));
        assert!(from_file.is_enabled());
    }

    #[test]
    fn the_process_keys_answer_consistently() {
        // Whatever this process was started with, the three readers agree with each other.
        assert_eq!(is_enabled(), active_key_id().is_some());
        assert_eq!(is_enabled(), active_prefix().is_some());
        assert_eq!(is_enabled(), tag(Domain::Record, b"x").is_some());
    }

    #[test]
    fn all_lists_every_domain() {
        for domain in [Domain::AuditRow, Domain::Record, Domain::Webhook] {
            assert!(
                Domain::ALL.contains(&domain.as_str()),
                "{domain:?} missing from Domain::ALL"
            );
        }
        assert_eq!(Domain::ALL.len(), 3);
    }

    /// A tag computed under `Webhook` never verifies under `Record` or
    /// `AuditRow`, even over the identical bytes — pins the cross-domain
    /// non-transfer property this whole enum exists to guarantee, for
    /// the specific domain a webhook receiver is handed a subkey for.
    #[test]
    fn webhook_tag_does_not_verify_under_another_domain() {
        let config = super::CONFIG;
        let keys = integrity_mac::KeySet::load_with_domains(
            &config,
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),
            None,
            None,
            &Domain::ALL,
        );
        let preimage = b"the exact webhook request body bytes";
        let tag = keys.tag(Domain::Webhook.as_str(), preimage).unwrap();
        assert!(matches!(
            keys.verify(Domain::Record.as_str(), Some(&tag), preimage),
            integrity_mac::MacVerdict::Invalid
        ));
    }

    /// PQC-10: MAC tags carry scheme and key id, retired keys still verify, and unknown schemes or key ids are refused.
    #[test]
    fn tags_name_scheme_and_key_id_rotate_and_refuse_unknown_scheme_or_key() {
        let old_key = "0123456789abcdef1032547698badcfe0f1e2d3c4b5a69788796a5b4c3d2e1f0";
        let active_key = "fedcba9876543210f0e1d2c3b4a5968778695a4b3c2d1e0f123456789abcdef0";
        let preimage = b"pqc-10 agility check";
        let old_keys = KeySet::load_with_domains(
            &super::CONFIG,
            Some(old_key),
            None,
            Some("k1"),
            &Domain::ALL,
        );
        let old_tag = old_keys.tag(Domain::Record.as_str(), preimage).unwrap();
        assert!(old_tag.starts_with("d1.k1:"), "got {old_tag}");

        let retired = format!("k1:{old_key}");
        let rotated = KeySet::load_with_domains(
            &super::CONFIG,
            Some(active_key),
            Some(&retired),
            Some("k2"),
            &Domain::ALL,
        );
        let new_tag = rotated.tag(Domain::Record.as_str(), preimage).unwrap();
        assert!(new_tag.starts_with("d1.k2:"), "got {new_tag}");
        assert!(matches!(
            rotated.verify(Domain::Record.as_str(), Some(&old_tag), preimage),
            MacVerdict::Valid
        ));
        let (_, hex) = new_tag.split_once(':').unwrap();
        for bad in [format!("d2.k2:{hex}"), format!("d1.unknown:{hex}")] {
            assert!(
                !matches!(
                    rotated.verify(Domain::Record.as_str(), Some(&bad), preimage),
                    MacVerdict::Valid
                ),
                "unexpectedly accepted {bad}"
            );
        }
    }
}
