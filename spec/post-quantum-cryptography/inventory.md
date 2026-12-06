# Cryptography inventory

This project's inventory under [the guidance](index.md), made 2026-12-04. **No cryptographer, security officer or data
protection officer has reviewed it.** Nothing here makes the project, or a deployment of it, safe against a quantum
computer, and no document may say so (guidance rule 12). Requirements PQC-1 to PQC-7 are in the
[service specification](../../project-portfolio-management-service-with-rust/spec/index.md#post-quantum-key-exchange-pqc-1-to-pqc-7).

"Hybrid" is the key exchange `X25519MLKEM768`. Owner: *project* (a change in this repository), *upstream* (a library),
*deployer* (a setting or product this repository does not ship).

## Uses

| Use | Where | Algorithm and library | At risk | Hybrid today | Owner |
|---|---|---|---|---|---|
| Service to database | sqlx, built by axa with `tls-rustls-ring-webpki` | TLS, `rustls` with `ring` | Key exchange, now | **No** (PQC-3) | upstream (axa), then project |
| Database server | `ci/postgres-tls` (the Compose stack) | PostgreSQL 18, OpenSSL 3.5 | Key exchange, now | Offered (PQC-4); the service does not take it | project; elsewhere deployer |
| Service to Redis (`rediss://`) | `src/cache.rs` | `rustls` with `aws-lc-rs` | Key exchange, now | Offered (PQC-2); the Compose Redis is plain TCP inside the stack's network | project; deployer |
| Service to mail relay (STARTTLS) | `src/email.rs`, `lettre` | the same | Key exchange, now | Offered (PQC-2) | project; deployer |
| Service to identity provider, webhooks, sinks, workforce service | `reqwest` | the same | Key exchange, now | Offered (PQC-2) | project; the peer decides |
| Service to telemetry collector | `opentelemetry-otlp`, no TLS feature | plain gRPC | Not encrypted at all | No | deployer (keep it on this machine or a private network) |
| Event relay to a Fluvio broker (the `fluvio` feature, off by default) | `src/relay.rs`, `FluvioConfig::new` | **no TLS**: the client's default is disabled, so event payloads travel in clear | Not encrypted at all | No | project (PQC-12); deployer (a private network) |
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
| `ring` | Chosen by libraries only (PQC-13): sqlx's TLS provider as axa builds it (PQC-3); `axa` and `authentication-verifier` turn on `rustls`'s; signatures in `jsonwebtoken` (OIDC and Keycloak tokens); linked by `rusty_paseto`, whose v4.public signatures are `ed25519-dalek`'s; with the `keycloak` feature, `axum-keycloak-auth`'s `reqwest` 0.12 |
| `authentication-verifier`, `axum-keycloak-auth`, `rusty_paseto`, `jsonwebtoken`, `signature`, `ed25519`, `ed25519-dalek`, `curve25519-dalek`, `curve25519-dalek-derive`, `fiat-crypto` | Token verification (and, in tests, minting) |
| `integrity-mac`, `hmac`, `hkdf`, `sha1`, `sha2`, `sha3`, `keccak`, `md-5`, `stringprep`, `digest`, `crypto-common`, `subtle` | Hashes, MACs and their traits; the database driver's password exchange (`md-5`, `stringprep`) |
| `chacha20`, `rand_chacha` | Random numbers |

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

## How to check a hop

`scripts/check-tls-group.sh host:port` (or `host:port postgres`, `host:port smtp`) with OpenSSL 3.5 or later says
whether **that server** agrees the hybrid. It does not say what a client offers.
