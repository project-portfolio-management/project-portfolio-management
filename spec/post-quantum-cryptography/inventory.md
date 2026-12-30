# Cryptography inventory

This project's inventory under [the guidance](index.md), made 2026-12-04. **No cryptographer, security officer or data
protection officer has reviewed it.** Nothing here makes the project, or a deployment of it, safe against a quantum
computer, and no document may say so (guidance rule 12). Requirements PQC-1 to PQC-7 are in the
[service specification](../../project-portfolio-management-service-with-rust/spec/index.md#post-quantum-key-exchange-pqc-n).

"Hybrid" is the key exchange `X25519MLKEM768`. Owner: *project* (a change in this repository), *upstream* (a library),
*deployer* (a setting or product this repository does not ship).

## Uses

| Use | Where | Algorithm and library | At risk | Hybrid today | Owner |
|---|---|---|---|---|---|
| Service to database | sqlx, built by axa with `tls-rustls-aws-lc-rs` | TLS, `rustls` with `aws-lc-rs` | Key exchange, now | Offered by the client (PQC-3); agreed where the server offers it | project |
| Database server | `ci/postgres-tls` (the Compose stack) | PostgreSQL 19, OpenSSL 3.5 or later | Key exchange, now | Offered (PQC-4); agreed with the service (PQC-3) | project; elsewhere deployer |
| Service to Redis (`rediss://`) | `src/cache.rs` | `rustls` with `aws-lc-rs` | Key exchange, now | Offered (PQC-2); the Compose Redis is plain TCP inside the stack's network | project; deployer |
| Service to mail relay (STARTTLS) | `src/email.rs`, `lettre` | the same | Key exchange, now | Offered (PQC-2) | project; deployer |
| Service to identity provider, webhooks, sinks, workforce service | `reqwest` | the same | Key exchange, now | Offered (PQC-2) | project; the peer decides |
| Service to telemetry collector | `opentelemetry-otlp`, no TLS feature | plain gRPC | Not encrypted at all | No | deployer (keep it on this machine or a private network) |
| Event relay to a Fluvio broker (the `fluvio` feature, off by default) | `src/relay.rs`, `FluvioConfig::with_tls` | rustls on `aws-lc-rs` with `prefer-post-quantum` (the `fluvio` crate's default features) when `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS` is `verified` or `anonymous`; plaintext only in development or when allowed by a setting (PQC-12, 10 December 2026) | Key exchange, now | Offered, not observed: no broker was run | project; deployer (the broker's TLS and its certificates) |
| Client to service and to UI | a reverse proxy; both serve plain HTTP | the proxy's TLS | Key exchange, now | The proxy's | deployer |
| UI server to identity provider, Redis, API | Node 26 `fetch` and `node:tls` | OpenSSL 3.5, default groups | Key exchange, now | Offered (PQC-6) | project; the peer decides |
| Browser to UI | the browser and the proxy | TLS | Key exchange, now | As both support it | deployer |
| iOS and Android apps to service and identity provider | `URLSession`, OkHttp | the operating system's TLS; no group is set in the apps | Key exchange, now | **Not tested** | upstream (the platforms) |
| SSH, VPN, remote administration, git push | outside the repository | | Key exchange, now | Not established | deployer; maintainers |
| Backups | `scripts/backup.sh`, gpg | AES-256 with a passphrase, or a gpg public key | With a passphrase: no. With an RSA or elliptic-curve recipient: **now** | | deployer chooses; use `BACKUP_PASSPHRASE_FILE` for long-lived backups |
| Data at rest | database, artifact volume | the platform's | No, unless its keys are wrapped with RSA or elliptic curves | | deployer |
| Sign-in tokens | `authentication-verifier`, `rusty_paseto`, `jsonwebtoken`; UI `demo-token.ts` | PASETO v4.public (Ed25519); OIDC RS, PS, ES, EdDSA | Later (forgery, not retrospective) | No post-quantum PASETO exists | upstream |
| TLS certificates | the proxy, the database, the peers | RSA or ECDSA (the Compose database: self-signed P-256) | Later | | deployer; upstream |
| Release image provenance, SBOM, git tags and commits | `.github/workflows/release.yml` | the CI platform's signatures | Later | | upstream (the platform) |
| Webhook signatures, list cursors, integrity MACs, record digests | `src/webhooks.rs`, `src/cursor.rs`, `integrity-mac`, `src/compliance/` | HMAC-SHA-256, SHA-256, SHA3-256 | No | | |
| Feed and other random tokens stored as a hash | service | SHA-256 | No | | |
| PKCE | UI `oidc.ts`, both apps | SHA-256 | No | | |
| Database password exchange | sqlx | SCRAM-SHA-256 | No | | |
| Redis password | `redis`, UI `resp.ts` | none of its own: `AUTH` sends the password, so only TLS protects it (the Compose Redis has no TLS) | As the connection's | As the connection's | deployer |

Passwords of people are not stored: sign-in is the identity provider's.

## Cryptographic crates

The crates in the service's and the matcher's lock files that do cryptography, or have a name that says they may.
`tests/crypto_inventory.rs` fails when a lock file holds a crate whose name matches its list of words and this page does
not name it (PQC-7). A name test misses the rest, so this list is not a proof of completeness: randomness (`rand`,
`getrandom`), key encodings (`pkcs8`, `spki`, `der`, `pem`) and key wiping (`zeroize`) are examples it does not
look for. The versions are the lock files'. A dependency of the UI or the apps is **not** checked by a test.

| Crates | Why they are here |
|---|---|
| `rustls`, `tokio-rustls`, `hyper-rustls`, `futures-rustls`, `rustls-pki-types`, `rustls-webpki`, `rustls-platform-verifier`, `rustls-platform-verifier-android`, `rustls-native-certs`, `rustls-pemfile`, `webpki-roots`, `webpki-root-certs`, `openssl-probe` | TLS and certificate roots (`openssl-probe` only finds the system's certificate files; no OpenSSL is linked) |
| `aws-lc-rs`, `aws-lc-sys` | The installed TLS provider (PQC-1) |
| `ring` | Chosen by libraries only (PQC-13), and for no TLS since `authentication-verifier` 0.10: signatures in `jsonwebtoken` (OIDC and Keycloak tokens); linked by `rusty_paseto`, whose v4.public signatures are `ed25519-dalek`'s |
| `authentication-verifier`, `axum-keycloak-auth`, `rusty_paseto`, `jsonwebtoken`, `signature`, `ed25519`, `ed25519-dalek`, `curve25519-dalek`, `curve25519-dalek-derive`, `fiat-crypto` | Token verification (and, in tests, minting) |
| `integrity-mac`, `hmac`, `hkdf`, `sha1`, `sha2`, `sha3`, `keccak`, `md-5`, `stringprep`, `digest`, `crypto-common`, `subtle` | Hashes, MACs and their traits; the database driver's password exchange (`md-5`, `stringprep`) |
| `chacha20`, `rand_chacha` | Random numbers |

## Signature and MAC agility (PQC-10)

Every signed or MACed value verified or emitted by the service names its version or algorithm and refuses unknown ones rather than falling back (guidance rules 6 and 8).

| Value | Format / identifier | Rotation | Unknown refused |
| --- | --- | --- | --- |
| Integrity MACs and outbound webhook signatures (`X-Mxi-Signature`, `X-Mxi-Signature-V2`, `audit_logs.mac`, record MACs) | `<scheme>.<key_id>:<hex>` (`d1.<key_id>:`, `integrity-mac`) | Active key + `PORTFOLIO_INTEGRITY_MAC_KEYS_RETIRED` | Unknown scheme or unknown `key_id` returns non-`Valid` |
| PASETO tokens (`authentication-verifier`) | Explicit `v4.public.` prefix + footer `kid` | Published Ed25519 key set | `v3.*`, `v4.local.*` and unknown `kid` refused (`401`) |
| OIDC / Keycloak JWTs (`src/auth/oidc.rs`) | JOSE header `alg` (allowlist of RS/PS/ES/`EdDSA`) + `kid` | JWKS fetch + refetch on unseen `kid` | `alg: "none"`, HS family, `oct` keys, unknown `kid` refused (`401`) |
| Pagination cursors (`src/cursor.rs`, `axa::cursor_pagination::CursorKey`) | Versioned HMAC token bound to query | Single active key by design (ephemeral pagination tokens; no `kid` rotation) | Foreign key or altered cursor prefix refused (`400`) |

## What is left

The work is in [`tasks.md`](../../tasks.md) (PQC-n). The open questions of the guidance, and the answers taken until
the maintainers say otherwise:

| Question | Answer taken |
|---|---|
| Which dates and rules apply | Not established; no contract is known to this repository |
| How long data stays secret | Not established. Plans, risks and people references may stay sensitive for years: treat recorded traffic as a risk |
| FIPS 140 validation | Not required, and not claimed: the `fips` features are off |
| Hybrid required or preferred | Preferred. Nothing refuses a peer without it |
| Tokens to ML-DSA | Wait until the token format and every verifier support it |
| Who reviews | Nobody yet |

## How to check and measure every hop (PQC-8)

Neither `reqwest`/`sqlx` (`rustls` behind high-level pools) nor Node 26 `fetch` exposes a per-connection negotiated
key-exchange group metric inside the application processes. Per-hop measurement therefore runs as a periodic active
check using OpenSSL 3.5 or later via `scripts/check-tls-group.sh` (which offers `X25519MLKEM768` alongside classical
fallbacks so it reports both agreement and the actual fallback version/group):

```sh
# Single hop:
scripts/check-tls-group.sh proxy.example.org:443
scripts/check-tls-group.sh db.example.org:5432 postgres
scripts/check-tls-group.sh mail.example.org:587 smtp

# Periodic deployment audit across every TLS hop (reverse proxy, PostgreSQL, Redis TLS, Fluvio TLS, IdP, webhooks, SMTP)
# exporting Prometheus textfile metrics (`ppm_tls_hop_hybrid_agreed` and `ppm_tls_hop_checked_timestamp_seconds`):
scripts/check-tls-group.sh --audit /etc/ppm/tls-hops.txt --prom-out /var/lib/node_exporter/textfile_collector/ppm_tls_hops.prom
```

A hop list contains one `host:port [protocol]` per line (`tls` default, `postgres` or `smtp` for STARTTLS). The script
checks what **each server** agrees with an OpenSSL 3.5+ client; client-side offers are verified separately by `PQC-2`
(a bare `rustls` client test, not `reqwest`/`redis`/`lettre` directly), `PQC-3`, and `PQC-6` unit/integration tests.
Live SMTP relays and production external peers are measured per deployment and were not observed in CI.
