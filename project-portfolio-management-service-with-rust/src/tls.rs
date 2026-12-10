//! The TLS crypto provider for the connections this service opens (spec "Post-quantum key exchange", PQC-1).
//!
//! rustls takes one process-wide provider, and the first one installed stays. This service installs `aws-lc-rs` itself,
//! first: its default groups put the hybrid `X25519MLKEM768` first and keep the classical ones for old peers. Axa (0.25
//! on) would install the same family "unless one is installed already" ([`axa::tls`]); the call here keeps the choice
//! this service's own.
//!
//! The database connection does not take the installed provider: sqlx, built by axa with `tls-rustls-aws-lc-rs`, passes
//! `aws-lc-rs` to rustls itself, and offers the hybrid (PQC-3).

use rustls::crypto::{CryptoProvider, aws_lc_rs};

/// The provider this service installs: rustls's `aws-lc-rs` default, its groups unchanged (no list is pinned here).
#[must_use]
pub fn provider() -> CryptoProvider {
    aws_lc_rs::default_provider()
}

/// Install [`provider`] as the process's, unless one is installed already. Safe to call any number of times, from any
/// thread. Call it before anything that may open a connection, and use it in place of `axa::tls::install_provider`.
pub fn install_provider() {
    // An error means a provider is installed already: this one by an earlier call, or one a test installed first.
    let _ = provider().install_default();
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rustls::crypto::CryptoProvider;
    use rustls::pki_types::ServerName;
    use rustls::{ClientConfig, ClientConnection, NamedGroup, RootCertStore};

    use super::{install_provider, provider};

    /// The first bytes a client with `provider` sends: its `ClientHello`.
    fn client_hello(provider: CryptoProvider) -> Vec<u8> {
        let config = ClientConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_root_certificates(RootCertStore::empty())
            .with_no_client_auth();
        let name = ServerName::try_from("peer.invalid").expect("a name");
        let mut connection = ClientConnection::new(Arc::new(config), name).expect("a client");
        let mut bytes = Vec::new();
        while connection.wants_write() {
            connection.write_tls(&mut bytes).expect("written");
        }
        bytes
    }

    #[test]
    fn the_hybrid_is_preferred_and_a_classical_group_is_kept() {
        let groups: Vec<NamedGroup> = provider().kx_groups.iter().map(|g| g.name()).collect();
        assert_eq!(
            groups.first(),
            Some(&NamedGroup::X25519MLKEM768),
            "{groups:?}"
        );
        assert!(
            groups.contains(&NamedGroup::X25519),
            "old peers: {groups:?}"
        );
    }

    #[test]
    fn a_client_sends_a_hybrid_key_share() {
        // The hybrid's key share is 1,216 bytes (ML-KEM-768's 1,184 and X25519's 32); its entry in the ClientHello
        // is the group, 0x11EC, and that length, 0x04C0.
        let entry = [0x11, 0xEC, 0x04, 0xC0];
        let hello = client_hello(provider());
        assert!(hello.windows(4).any(|w| w == entry), "no hybrid key share");
        // The control: the same provider with the hybrid taken out (rustls 0.23.48 deprecated ring's provider, which
        // this test used before, and the crate is meant to leave the build: PQC-14).
        let mut classical = provider();
        classical
            .kx_groups
            .retain(|group| group.name() != NamedGroup::X25519MLKEM768);
        let without = client_hello(classical);
        assert!(
            !without.windows(4).any(|w| w == entry),
            "a provider without the hybrid offers no hybrid key share"
        );
    }

    /// The process-wide provider is set once, so this runs in a process of its own: under `cargo test` another
    /// test of this binary may have installed one already.
    #[test]
    fn installed_first_it_stays_when_axa_installs_after_it() {
        const CHILD: &str = "PPM_TLS_INSTALL_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let status = std::process::Command::new(std::env::current_exe().expect("this binary"))
                .args([
                    "--exact",
                    "tls::tests::installed_first_it_stays_when_axa_installs_after_it",
                ])
                .env(CHILD, "1")
                .status()
                .expect("the child runs");
            assert!(status.success(), "the child test failed");
            return;
        }
        install_provider();
        install_provider();
        axa::tls::install_provider();
        let installed = CryptoProvider::get_default().expect("installed");
        assert_eq!(
            installed.kx_groups.first().map(|g| g.name()),
            Some(NamedGroup::X25519MLKEM768)
        );
    }
}
