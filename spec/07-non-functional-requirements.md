## 7. Non-Functional Requirements

Targets are for the worldwide governmental-portfolio deployment the
Main X Index aims at. What is built and measured versus still on the
roadmap is tracked in §13, §14, [`BENCHMARKS.md`](../BENCHMARKS.md) and
[`operations/deployment.md`](../operations/deployment.md).

- **NFR-1 — Scale.** Hundreds of thousands of plan records (every
  portfolio, project, product, and program across participating
  departments); each may own thousands of tasks and issues — hence the
  matchable/operational partition (§5.6), which keeps the high-volume
  sub-resources out of both the matcher payload and the cheap list/read
  projections. *(roadmap: `check-duplicates` must use search-blocked
  candidates rather than an in-memory scan — see OQ-2.)*
- **NFR-2 — Performance.** Read ≤ 5 ms p50; list ≤ 20 ms p50; pairwise
  match is pure CPU (no IO) and ≤ 1 ms; `check-duplicates` ≤ 500 ms p99
  at target volumes *(roadmap: requires candidate blocking via
  search)*. Sub-resource list endpoints paginate; timeline / burndown
  are computed within p99 ≤ 200 ms over a single plan's
  sub-resources.
- **NFR-3 — Availability.** Stateless app tier, horizontal scaling,
  PostgreSQL replication, health checks (`/_health/live`, `/_health/ready`, `/_health/startup`),
  graceful shutdown, non-root containers. See
  `agents/share/availability.md` (shared family guidance, not in this repository).
- **NFR-4 — i18n / locales.** Plan names, goal titles, keywords,
  and free-text are Unicode-correct end to end; the matcher folds with
  NFKC and **preserves diacritics** (never strips them). `in_language`
  records the plan's language. The operator UI is multilingual in ten
  locales ([locales](locales.md)). *(roadmap: cross-language linkage of the same initiative via `same_as` /
  deterministic identifiers.)*
- **NFR-4a — Locale directory names.** Every directory (or file stem) named
  for a locale uses the form `<language>-<region>`, lowercase and hyphenated:
  `en-001`, `cy-001`, `de-de`, `zh-cn`. `-001` is the UN M.49 code for "world"
  and stands for a language with no regional variant. **A bare two-letter
  directory (`locales/en/`) never exists**: a two-letter code is **not a locale at all**: no URL prefix and no
  forwarding (`/en/plans` is an ordinary unprefixed path, not a redirect to
  `/en-001/plans`), and no place on disk, so each locale has exactly one name. The supported set is
  `LOCALES` in `project-portfolio-management-ui-with-svelte/src/lib/locales.ts`;
  see [locales](locales.md).
  *(The public site and role guides under `locales/` use these `<language>-<region>`
  directory names; bare two-letter directories are refused.)*
- **NFR-5 — Security.** TLS at the edge; SSO via the central
  the authentication entity (a separate service) — the service
  verifies PASETO v4 public tokens offline against the auth-service's
  published Ed25519 key
  (`agents/share/authentication-sessions.md` (shared family guidance, not in this repository),
  supersedes the RS256-JWT model); leads / assignees are user
  identities resolved by `EntityRef`; no secrets in code or images.
  **A public repository holds no private identifiers (RE-30).** This repository is public. Its documents, scripts, tests,
  commit messages and pull request descriptions hold no private identifier: no cloud project ID or number; no organisation,
  folder or billing-account ID; no hosting address before launch (`run.app` and custom domains alike); no OAuth client ID or
  secret; no email address of a person who reaches, approves or is alerted by a deployment (a `noreply@` address and the public
  commit trailers are the only email addresses allowed); and no rate-limit or firewall threshold, break-glass step, or raw
  output from a private environment. What may be written is the order of steps, the APIs and roles a design needs, the shape
  of a control and how to check it. Private values live outside the repository (a private state store, a secret manager or the
  operator's own record). **Before each commit,** a search for these patterns is run over the changed files, the commit message
  and the pull request body, and every match that is not a placeholder is moved to the private store. **A scan enforces it:**
  `scripts/check-public-identifiers.py`, with a `--self-test` that plants one of each pattern, runs in `scripts/pre-push.sh` and
  in CI's `secrets` job over every tracked text file (a change cannot add what the scan would not see) and fails on a match that
  is not allowed by rule (reserved example names, `noreply@`, `git@` remotes) or by an entry in
  `governance/public-identifiers-allow.txt`, which must give a reason, and which is an error when an entry matches nothing.
  `operations/public-repository.md` is the guide. It does not read commit messages or pull request bodies, so the search before the commit is still the person's.
  It complements gitleaks, which finds credentials, not identifiers.
  **Read-only tokens (NC-15).** A token whose attributes include `scope=readonly` can read what its other attributes
  let it read and is refused (`403`) every write, delete and destructive action, however much else it holds, an
  administrator included; the service puts this rule first, so a policy file cannot lift it. It is for an
  integration: the identity service mints the attribute. It decides from the attribute, not from the older `scope`
  claim, which the family treats as deprecated for authorization. A `POST` that only reads is a write to this rule
  unless the route is classed as a read.
  **Capture tokens (BR-12).** A token whose attributes include `scope=capture` can read and search what its other
  attributes let it read, and may `POST` only `/api/plans/{pid}/status-updates`, `/api/plans/{pid}/lessons` and
  `/api/comments`; every other write, edit, delete or destructive request is `403`, an administrator included. The
  check is service-owned and runs before the policy, so a policy file cannot widen it; the policy still applies after
  it, so the scope only narrows. A `POST` that only reads is refused unless listed here.
- **NFR-6 — Auditability.** Soft delete with audit-friendly
  timestamps; full audit log (who/what/when, old + new JSON) and event
  streaming on every CRUD **and sub-resource write** per
  `agents/share/auditability.md` (shared family guidance, not in this repository).
  A durable event bus is roadmap (§15).
  **When a write's audit row cannot be written, the write is refused.** The audit row is written in the
  same database transaction as the change it records, and if it cannot be written the transaction rolls back,
  the caller gets a `5xx`, and nothing of the change remains: there is no change without its audit row. (Owner
  decision, plan §70 question 2.) A **read** that is audited because it exposes
  something sensitive (a data-subject export, the access review, a request served by a break-glass grant) is
  treated the same way: if its audit row cannot be written it is not served. (The service's choice, going
  further than the owner's rule for writes: an unrecorded export or break-glass use is the case an audit trail
  exists for.) Any other audited read is answered, and the failure is logged at error level and counted in
  `audit_write_failed_total`, which an operator should alert on. An audit outage therefore stops writes and those
  reads; that is the intended trade. **Status:** built, with named exceptions. A plan's own create, edit, delete and merge follow it under either event transport (AU-13); the event is published after the commit. Audits of something already done with no caller to refuse (an
  automation run or scheduled action that has fired, a background job's end, a failed report run), the
  register-incomplete warning and the record of a refused upload are logged and counted, not refused; a census test
  names them and keeps that list from growing. MS Project import fails the request on a failed audit but is not one
  transaction (it is idempotent).
- **NFR-7 — Observability.** Structured tracing (`tracing` +
  `tracing-subscriber`, JSON logs in production); OTLP traces /
  metrics / logs *(roadmap)* per
  `agents/share/observability.md` (shared family guidance, not in this repository).
  **Alert rules ship with the service:** `operations/prometheus/alerts.yml` alerts on audit rows not written,
  visibility lookups failing closed, five or more lockouts in 15 minutes, more than 5% of requests answering `5xx`
  for 10 minutes, a failed scheduled job, a process whose event relay was to start and has not started within
  5 minutes, and, while a relay runs, failed outbox rows, an event owed for over
  5 minutes and outbox counts not refreshed for 2 minutes. A unit test fails if a rule names a metric the service
  does not register, and CI runs `promtool check rules` and the rules' own unit tests. Thresholds are starting
  points, not measured. The scrape itself (`up`), the database and the broker are not covered.
- **NFR-8 — Determinism and explainability.** Matching is a pure,
  total, deterministic function — no clocks, RNGs, IO, or panics in
  the matcher library; every score carries a breakdown an auditor can
  replay. Date-proximity scoring is computed from the records' declared
  dates, never from "now".
- **NFR-9 — Quality gates.** Green `cargo test`,
  `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`
  (both crates); `pnpm run check` strict 0/0 and production build
  (front-end).
- **NFR-10 — Spelling.** English text uses **Oxford English Dictionary
  spelling** (Oxford spelling): British spelling with **`-ize`** endings, so
  "organization", "prioritization", "utilization", "recognize", "materialized";
  but "analyse", "colour", "programme", "licence" (noun), "centre". This holds
  everywhere — prose, specs, comments, identifiers, routes, JSON keys and
  stored values (e.g. the risk status `materialized`, the route
  `/api/prioritization`). The only exceptions are proper names and published
  titles quoted as published, and text in a locale other than English.
- **NFR-11 — Durations in days.** Every duration phrased in days says
  immediately which kind: **"calendar days"** or **"business days"** — never
  a bare "days" ("5 business days", "within 30 calendar days"). This applies
  to prose, specs, comments, API descriptions, UI text and error messages. A
  field or parameter that holds a count of days names its unit in its
  documentation the same way.
- **NFR-12 — Secure by default.** Login enforcement on `/api/*` is **on**
  unless it is explicitly turned off
  (`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=false`, or
  `APP_ENV` of `development`, `test` or `container-dev`). The service
  **refuses to start** when enforcement is off and `APP_ENV` is anything but
  `development`, `test` or `container-dev`, so a misspelt or new name fails closed, and when enforcement is on with no token verifier and no
  key URL; turning it off logs a loud warning. Only the three health probes (`/_health/live`, `/_health/ready`,
  `/_health/startup`), the OpenAPI documents, Swagger UI and the per-user calendar feeds are public;
  `/metrics.prom` needs a token.
- **NFR-13 — Security headers and CORS.** Every API response carries
  `X-Content-Type-Options: nosniff`, a restrictive `Content-Security-Policy`
  (`default-src 'none'; frame-ancestors 'none'`), `X-Frame-Options: DENY`,
  `Referrer-Policy`, `Permissions-Policy`, `Cross-Origin-Opener-Policy` and
  `Cross-Origin-Resource-Policy`, and `Strict-Transport-Security` only over
  TLS. The front-end sets the same set and a strict CSP (no `'unsafe-inline'`
  for scripts or style elements). CORS is an **explicit allow-list** of exact
  origins; with none configured, only same-origin callers are served.
- **NFR-13a — Dynamic scan (AU-279).** On every CI run the `zap` job scans the running stack passively with OWASP ZAP:
  the API from its OpenAPI document, signed in with a test token made for the run, and the web client as a visitor who
  is not signed in. A finding that `.zap/rules.tsv` does not list, with its reason, fails the job. So does a scan in
  which too few URLs answer `200`: a scan of refusals proves nothing. So does a successful response under `/api/`
  (but not `/api/public/`) whose `Cache-Control` has `public`, or a `max-age` or `s-maxage` above zero, and no
  `no-store`. No active attack is made.
- **NFR-14 — Rate limiting.** Requests are rate limited per caller (credential,
  else client address): a general limit and a tighter one for expensive routes. Each allows its burst in a fixed window
  as long as its per-minute rate takes to earn that burst, counted by `axa-ratelimit`, so a client can send up to twice
  the burst across the end of a window. A client address that earns `LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT` failed
  authentications (`401`, 20 by default) is **locked out**, refused before the auth guard runs, until its window ends
  (as long as `…_RATE_LIMIT_FAILURES_PER_MINUTE`, 6 by default, takes to earn the count: 200 s). Only a `401` counts.
  The lockout is `axa-ratelimit`'s; the old name for the count, `…_RATE_LIMIT_FAILURES_BURST`, is still read alone,
  with a warning, and the service refuses to start if the two names give different counts. Each lockout is counted
  once, on its first refusal, in `client_address_lockouts_total`, and logged without the address; a refusal of the general or the
  expensive limit is not a lockout and is not counted there.
  A refusal is `429` with `Retry-After` and `RateLimit-*` headers. Health, ping and readiness are exempt. The client
  address honours `X-Forwarded-For` only from configured trusted proxies, and an IPv6 address counts by its `/64`.
  State is per process.
- **NFR-15 — Licence.** The repository is offered under any one of MIT,
  Apache-2.0, BSD-3-Clause, GPL-2.0-only or GPL-3.0-only, or custom terms by
  arrangement; every manifest declares the one SPDX expression
  `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. The
  licence texts live in the root **`LICENSES/`** directory, one
  `LICENSES/<lowercase-spdx-id>/index.md` per licence, and nowhere else. A root **`LICENSE.md`** explains the choice, states
  the expression, links each text and says how to ask for custom terms; it is
  the only licence-related file outside `LICENSES/`. A test keeps the manifests,
  `LICENSES/` and `LICENSE.md` consistent.
- **NFR-16 — Operations pack and recovery targets.** The repository ships what
  an operator needs: a deployment guide (compose today), backup and restore
  scripts for the database **and** the artifact store, an upgrade and migration
  guide, and a runbook. **Recovery targets are written down**: recovery point
  objective (RPO) and recovery time objective (RTO), stated per backup mode,
  with the scripts' own guarantee distinguished from what point-in-time
  recovery adds. A restore is **tested automatically**: a CI job restores a
  `pg_dump` into a fresh database, checks its schema, sequences and rows against
  the source and reads its plans and their files through the service. A restore that will be refused for the artifacts
  does not touch the database: the destination is checked and the archive unpacked into a staging directory inside
  it first, and the old files are replaced only after the database restore succeeds (AU-20, 2026-12-04). For
  `ARTIFACT_UNTAR_CMD` the archive is checked beforehand, and `ARTIFACT_FIND_CMD` says whether the store is empty: without `-f` a store
  that is not empty, or cannot be looked at, is refused, and with `-f` it is emptied only after the database restore; if an old file is left then, the restore
  fails and says so. A backup that lies inside the store is refused, and so are `-a` and `ARTIFACT_UNTAR_CMD` together (AU-185). **A restore goes into an empty database**: anything that somebody made in the target, in any schema or in none, is
  named and the restore refused. Told to replace (`-f`), it replaces the whole `public` schema, where the service keeps everything it has, so it works over
  a database that a newer release has changed, and it names the tables that the backup does not have; anything outside `public` is still named and
  refused, even when the backup holds it too. In both cases default privileges may be there, and an extension that the backup has and that keeps no
  tables. All of it is one transaction, with no other drops, so a clash, a failure or a signal leaves the database as it was, and a restore that ends early says
  in what state it leaves the database and the files (AU-185, `scripts/test-restore-replace.sh`, `scripts/test-restore-refusal.sh`). The drill may drop or report a retained scratch database only after its
  own `CREATE DATABASE` succeeds. A backup failure or name collision leaves existing databases intact.
  For both plain and encrypted backups the drill extracts an archived
  artifact store into a scratch directory and checks its file count against the manifest.
  For a local store it also compares paths and file contents against the quiescent source.
  For a store supplied by `ARTIFACT_TAR_CMD`, only the archive and count are available to the drill.
  A configured store that yielded no archive fails the drill. A database-only drill is valid
  when no store was configured. A backup is assembled in a private directory on the destination
  filesystem and renamed to its public, uniquely suffixed name only after the dump, expected artifact
  archive, manifest and checksums are complete. Before encryption and publication, the backup script
  verifies gzip integrity and reads the tar member list for each artifact archive. A valid archive
  with zero files is accepted. An unreadable archive fails the backup even if its producer exited
  successfully. A configured local artifact directory that is missing
  refuses the run before the dump. Concurrent runs in the same second publish separate backups, and a
  failed run removes only its own private directory. The age monitor compares elapsed seconds with
  the configured whole-hour limit. The exact limit passes and the first second beyond it fails.
  The newest backup must have exactly one `created_epoch` entry containing a non-negative decimal
  Unix timestamp no later than the monitoring clock. RG-20 proposes a separate deployment exercise using
  a retained off-host backup and a downloaded attachment's recorded digest.
- **NFR-17 — Information governance pack.** The repository ships documents a
  buyer's information governance lead can adapt rather than write from scratch:
  a data protection impact assessment (DPIA) template pre-filled with what this
  service does, a data-flow diagram, a record of processing, a retention
  schedule per kind of record, an accessibility statement (WCAG 2.2 AA), a
  language statement, and answers to the Digital Technology Assessment Criteria
  (DTAC) as a checklist. A test lists every column that can hold personal data
  and fails when a migration adds one the pack's inventory does not name.
- **NFR-18 — Sign-in with an external OIDC provider.** A deployment can offer
  sign-in through Microsoft Entra ID (or any OpenID Connect provider): the
  front-end's server side runs the authorization-code flow with PKCE against an
  OIDC provider (directly, or a Keycloak realm that brokers Entra), keeps tokens
  server-side, and calls the API with the provider's access token, which the API
  verifies: a Keycloak realm's (the `keycloak` build feature), or, with no feature,
  a signed JWT from **any** provider that publishes standard OIDC discovery and a
  key set (`PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER`, WW-1.12), so a national,
  sector or institutional federation need not be brokered through Keycloak. The
  set of accepted providers names no product and no country. Roles or groups reach ABAC only through an explicit map. The path
  is documented and covered by an end-to-end test that signs in through an
  Entra-compatible provider. **OpenID Connect only** (decided by the owner 2026-11-21, SA-D2): the service and its
  front-end speak OIDC and nothing else. SAML 2.0 is not built, neither directly nor as a bridge inside the service.
  An identity provider that offers only SAML reaches the service through a broker the deployer runs, such as a
  Keycloak realm. Revisit when a customer needs SAML and cannot broker it.
  **A person is the token's `sub`, never its email** (RE-24): the email is carried for display and audit, and no source outside
  `src/auth/oidc.rs` reads it to choose or join a person. `tests/identity_key.rs` fails a read of it.
- **NFR-19 — Every page in every supported locale.** All text a person reads on
  a page comes from the locale catalogue (`i18n.svelte.ts`), none is hard-coded
  in English, and **every supported locale is complete** (WW-1.1, accepted
  2026-10-31; until then only Welsh was): every English key has an entry in
  each locale. A CI test fails when a template or helper holds visible English
  text outside the catalogue, when a locale lacks a key or a placeholder, or
  when a page shows a line of English in another locale. Each locale has a
  review record (`governance/translation-reviews/`, Welsh in
  `governance/welsh-translation-review.md`). Translations are reviewed by a
  speaker or a professional translator and the review is recorded; until then
  they are marked machine draft. Text that the API itself generates (derived sentences
  in responses) is not part of the catalogue and is listed as a limitation.
- **NFR-19a — Formats follow the reader's locale (WW-1.24).** Every number, percentage, amount and date a person
  reads is formatted for the page's locale through one module (the UI's `locale-format.ts` and `money.ts`): grouping
  and decimal marks, the locale's percent form, a currency's own number of decimals, the locale's date order and month
  names, civil dates in UTC and timestamps in the reader's zone; numbers typed into a form are read in the same
  locale. A count picks its plural form with `Intl.PluralRules`, never `n === 1`. Layout uses logical CSS, so a
  right-to-left locale mirrors the page; an arrow meaning "becomes" points along the writing direction. **Names** are
  free text, shown as entered: no field splits a given name from a family name, orders them, or checks their
  characters, and people are opaque references, so no name format is assumed. **Addresses** and phone numbers are not
  stored by this product (`spec/02-scope.md` §2.0; the workforce service holds them), so it imposes no address format.
  Scan tests enforce the first three (`locale-format.test.ts`, `plurals.test.ts`, `logical-css.test.ts`). **Stated
  limits:** Gregorian calendar only; the API's own text, exports' column names and the PDFs are English and ISO; Welsh
  and other catalogues hold only the `one` and `other` plural forms; about 30 catalogue strings still put "%" after a
  number placeholder; chart geometry runs left to right.
- **NFR-20 — Public-repository files.** The repository root carries the
  standard files of a public project, listed in
  [`special-files-for-public-repos`](special-files-for-public-repos/index.md):
  `README.md`, `LICENSE.md` (with SPDX information), `CITATION.cff`, `NEWS.md`,
  `COMPARISONS.md`, `BENCHMARKS.md`, `INSTALL.md`, `CONTRIBUTING.md`, `RFC.md`,
  `CODEOWNERS`, `MAINTAINERS.md` (Joel Parker Henderson as sole maintainer),
  `CHANGELOG.md`, `AI_STATEMENT.md`, `GOVERNANCE.md` and `SECURITY.md`. They
  state facts the repository can support: a benchmark page holds only numbers
  from a recorded run; a comparison says what was and was not read; the AI
  statement describes the practice as it is (including that commits made in AI
  sessions carry a `Co-Authored-By` trailer). A test fails when one is missing or
  empty, when the maintainer or owner address is absent from the files that need
  it, or when the citation file lacks its required fields.
- **NFR-21 — Controls for regulated buyers.** A deployment can meet the common
  expectations of a health or government buyer: an **idle session timeout**
  (default 30 minutes, configurable); an **audit trail the database refuses to
  change or delete** except through the retention task; a **retention purge**
  that is a dry run unless told otherwise and audits what it removes; **backups
  that can be encrypted**, with a restore drill that proves they decrypt; an
  optional **strict mode for operator-configured outbound targets**; an
  **access review** report for recertification, with a record that a named reviewer confirmed each grant (never their own) and a "not confirmed within N days" read (RE-22); **break-glass access** to private plans (time-limited, reasoned,
  witnessed and audited); configurable **handling marks** that hide a plan from
  anyone below its level; **attachment content checks** with an
  optional virus-scan hook that fails closed; and an
  administrator-only **data-subject tool** that exports everything held about a
  person reference and erases it across the schema, audit trail included, under the
  deployment's policy: pseudonymise (the default) or delete the person's own rows and
  make every other reference unlinkable (WW-1.8; audit rows are never deleted). The limits
  are stated where the controls are: a database administrator can disable the
  trigger; the purge covers only the records whose deletion is unambiguous. The
  item-by-item estimate is the [path to production](../locales/en-001/path-to-production/index.md), with its evidence in
  [`governance/production-readiness.md`](../governance/production-readiness.md).

### 7.x Time and time zones

Doctrine (LT-9, `domain/src/tz.rs`): **store UTC** (`timestamptz`, from `Timestamp::now()`);
a `date` is a **calendar date with no zone**; **the server never reads its own
zone** (jiff's `TimeZone::system`, `ZonedDateTime::now` and its global database are
banned by `clippy.toml` and by a unit test, and zones come only from the database
bundled into the binary, so any process `TZ` or host zone files yield identical
answers); **portfolio-wide views use the
deployment's "today" zone**, an explicit administrator setting (IANA name,
default `UTC`) so that people in many zones at once all see one answer, and
the answer says which zone it used; **personal views take an explicit IANA
zone** per request (`?tz=`), and fixed offsets are refused because they cannot
follow daylight saving.

The setting is `GET`/`PUT`/`DELETE /api/settings/today-time-zone`. Anyone
signed in may read it; only `access=admin` may change it (`403` otherwise); a
name that is not an IANA zone is `422`; every change is audited with the
before and after. It is stored in `deployment_settings` and every service
instance re-reads it within a minute, so a change reaches all instances
without a restart. Until an administrator sets it, "today" is the UTC date,
exactly as before. It changes which calendar day a portfolio-wide default or
"overdue" test means; it never moves a stored date or instant.

**A plan in several time zones (requirement, 2026-12-05).** A plan of any kind
may span several zones at once (§2.0): for example a global company, a worldwide
nonprofit, a multinational agency, or people who move as they work. The product
must therefore:

- let a plan have more than one zone, none being assumed from the server's own
  zone, the viewer's or the plan owner's (the deployment's "today" zone is an
  administrator's explicit setting, not an assumption);
- let a person's zone differ from the plan's and from their colleagues', and
  change over time;
- say which zone a "today", a deadline or a time of day was judged in, wherever
  the answer depends on it;
- keep one answer for a shared view, whoever reads it, and keep stored instants
  in UTC and calendar dates without a zone.

**Today only part of this holds, and none of the per-plan part is built.**
Instants are stored in UTC, dates carry no zone, portfolio-wide views use the one
deployment zone and some personal views take `?tz=`. No plan, person or working
calendar records a zone, so a plan's zones cannot be listed, shown or used in
scheduling. The doctrine above says a portfolio-wide answer names the zone it
used; a review found no such field outside the setting itself and the personal
views, so that part is largely unbuilt too. How to record a plan's zones is open
(OQ-25, task TZ-1).

Audit of every use of "today" (CQ-13, 2026-10-24): the 93 `deployment_today()` calls are of three
kinds, and all are deployment-wide on purpose. (1) *Views and defaults over the portfolio* (earned
value `as_of`, thresholds, tolerances, KPIs, oversight, visibility, insights, de-escalation quarter
windows, the time report's `to`, the effort window). Two people in different zones must read one
answer, so these follow the administrator's zone. (2) *Dates stamped on a record* (`decided_on`,
`signed_on`, `declared_on`, `taken_on`, `closed_on`, `requested_on`, `acted_on` and similar). A stored
date must not depend on which viewer's zone made the request, so it is the deployment date. (3) *The
schedulers* (`pack_rhythm::run_due`), which run with no caller at all. The only per-person days are
`GET /api/me/tasks` and the notification digest, which already take the caller's zone (`?tz=`).
No default was moved. A report that wants a person's own day passes `from`/`to` explicitly.

- **NFR-7 — Retry-safe writes (BR-1).** A `POST` may carry `Idempotency-Key: <1 to 255 visible ASCII characters>`,
  kept by `axa-idempotency` in the table `axa_idempotency`. The same key with the same request (method, path, query,
  body) returns the **first answer** again (its status, body and the headers `Content-Type`, `Location`, `ETag`,
  `Link`, `Cache-Control`, `Content-Disposition`, `Content-Language` and `Last-Modified`; header
  `Idempotent-Replayed: true`) and writes nothing a second time. A key that is blank, has a space or another invisible
  character, is over 255 bytes or is sent twice is `400` `idempotency_key_invalid`: a key is never trimmed or cut, as
  two keys cut to one would share an answer. The same key with a different request is `422` `idempotency_key_reused`;
  the same key while the first request is still running is `409` `idempotency_in_progress`, with a `Retry-After` of
  as long as the first has run so far, rounded up, from 1 second to the end of its lease.
  Keys are **per caller** (the token's subject; with enforcement off, requests with no token are `anonymous` and share
  one namespace; with it on, a request with a key and no caller is `401` `idempotency_no_caller` and is not run). The
  layer sits inside the authentication, guest and privacy guards, so a replay is decided only for a caller those
  guards let through. A `2xx` or `3xx` answer is kept; a `4xx` or `5xx` releases the key so the corrected request can
  run. An answer that ran and could not be kept (over 1 MiB, or a stream) reaches its caller, and a retry under its key
  is `409` `idempotency_answer_not_kept` rather than a second run. A key is kept one day (retention rule
  `idempotency_keys`, class `GEN`). A running request reports in every 8 hours (a third of the day); a
  request lost to a crash, a hang-up, a panic or a timeout may have done its work, so it **holds its key for the whole
  day** and a retry under that key is `409` `idempotency_in_progress` until the key expires: the write never runs twice
  under one key (`axa-idempotency` 0.2). A client that has checked the write did not happen sends a new key. A store
  that fails after the work, or fails to free a key after a `4xx` or `5xx`, holds the key for the day too. A request body over 1 MiB with a key is `413`
  `idempotency_body_too_large`. `POST /api/plans/import` keeps its own key semantics (it returns the original job). If
  the store cannot be reached the request is **not run** (`503` `idempotency_unavailable`), never run unprotected.
  The answer is stored after the handler commits, in a separate transaction, so a crash between the two leaves the
  key held: the retry is `409` until the key expires, never a second run. Not built: a required key (it is optional everywhere); keys on `PUT`, `PATCH` and
  `DELETE` (already safe to repeat).
