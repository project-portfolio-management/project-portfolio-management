# Portfolio Service — Specification

> **Single source of truth** for this crate's internals. Code conforms
> to this spec. Behavioural change = spec + code + test in one PR. Live
> work queue is §13.
>
> Entity-wide contract: [portfolio entity spec](../../spec/index.md) (the API
> DTO **is** the matcher's `Plan` type; canonical domain model in its §5).
> Sibling matcher: [project-portfolio-management-matcher](../../project-portfolio-management-matcher-with-rust/spec/index.md).
> Sibling front-end: [project-portfolio-management-ui-with-svelte](../../project-portfolio-management-ui-with-svelte/spec/index.md).

## 1. Purpose and vision

A registry of **plan** records for the Main X Index family — and a
project-management tool. A *plan* is a matchable identity in one
recursive collection; its `kind` — **Portfolio**, **Project**,
**Product**, **Program**, **Practice**, **Process**, **Purpose**,
**Pathway**, or **Proposal** — is an **optional descriptive label** (a
display / grouping hint), not a required discriminator and not a separate
collection. The service has **two faces that share one record**: a
deduplicated, matchable identity registry (the thin `Plan` payload,
scored by the canonical project-portfolio-management-matcher) and a
project workspace (each plan *owns* operational sub-resources — goals,
tasks, issues — plus derived timeline / burndown views). All plans live
in **one collection and table**; any plan may contain any other plan via
a `parent_ref` to its parent (a recursive tree). Built on Axum and axa.

## 2. Scope

MVP: CRUD + Tantivy full-text/fuzzy/phonetic search + matching + record merge + audit log +
in-memory event streaming (durable-bus Phase 1) over **one recursive
`plans` collection** + the operational sub-resources (goals, tasks,
issues) on any plan + derived timeline / burndown read views +
cross-service entity links (write side) + collaborative review +
workflow automation + the set-and-forget scheduler + the Smart Score /
bird's-eye lifecycle views (§9.4a) + OpenAPI/Swagger + Prometheus
metrics + offline PASETO v4 public token verification (Ed25519,
published key) + blanket `/api/*` auth enforcement (on by default) +
payload validation. Matching is **kind-agnostic** — any two plans may
match; the `kind` label does not gate matching (§5/§9.2). `kind` is an
optional Portfolio / Project / Product / Program / Practice / Process /
Purpose / Pathway / Proposal label, and any plan may contain any other
plan via `parent_ref` (a self- or descendant-cycle is rejected `422`).
Tantivy full-text/fuzzy/phonetic search (§9.1) and search-blocked
`check-duplicates` candidates — landed. Field masking (`lead_ref`
dropped, `owner_org_id`/`owner_org_name` masked to their tail) + the
masked view + audited GDPR export, wired to the ABAC `mask` obligation
— landed (§13 2026-08-02); the thinnest privacy module in the family,
since most of a `Plan` is operational content, not personal data.
Beyond the MVP, the crate is also a **full project-management tool**:
the PPM governance / visibility / strategy phases (§9.9–§9.11), the
executive insight and oversight views (§9.12–§9.13), the
engineering-team core — task board, sprints, burndown, velocity,
standup, DevOps ingest (§9.14) — and row-level integrity verification
over `plans`/`audit_logs` (§9.15) have all landed.
Deferred (§13): the goals/issues
sub-resource tables + the derived
timeline view (tasks + sprints + burndown landed 2026-07-20),
front-end merge action, bulk import/export, gRPC, and
the deferred `posts` / `comments` / `members` collaboration
sub-resources. (The durable event bus's Phase 2 outbox + Phase 3
relay/retention, then its `FluvioSink` real-broker sink landed
2026-08-03, feature-gated and off by default — §13. The
paseto-keys-over-HTTP fetch at boot landed
2026-07-04 — `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL`, §9.6/§13.)
Token **issuance** is out of scope — provided by the central
authentication-service. Auth source of truth (supersedes the RS256-JWT
model):
`agents/share/authentication-sessions.md` (shared family guidance, not in this repository).

## 3. Stakeholders and users

Portfolio / programme managers and delivery teams curating plans and
working the boards; peer services (person / worker / organization /
authentication, and the cross-service link aggregator); the portfolio
front-end.

## 4. Glossary

- **plan** — the matchable identity record. The canonical Rust type is
  `Plan`, with an **optional** `kind` label (`Plan::new(name)` leaves
  `kind` `None`).
- **kind** — an optional `Portfolio` | `Project` | `Product` |
  `Program` | `Practice` | `Process` | `Purpose` | `Pathway` |
  `Proposal` descriptive / grouping label; it does **not** fix a
  collection and does **not** gate matching.
- **portfolio** — a plan whose `kind` label is `Portfolio`;
  conventionally an umbrella under which other plans sit, but only by
  `parent_ref`, not by a separate collection.
- **pid** — public UUID of a plan record.
- **data** — the full `Plan` payload stored as JSONB.
- **parent_ref** — the parent plan `pid` a plan may carry (the
  containment link); any plan may contain any other (a recursive tree);
  optional.
- **sub-resource** — operational data a plan owns (goal, task, issue),
  in its own table keyed by the parent plan `pid`; **not** part of the
  matcher payload (except goal **titles** via `data.goals[]`).
- **EntityRef** — `<entity_type>:<uuid>` URN naming a record in another
  service (lead / assignee / owner org).
- **derived view** — a read-only projection (timeline / burndown)
  computed from goals and tasks; never persisted as its own row.

## 5. Domain model

The API DTO is `project_portfolio_management_matcher::Plan` — the canonical model lives
in the [portfolio entity spec §5](../../spec/index.md). Matchable payload
(thin identity): optional `kind` label, `name`, `alternate_names`, `code`,
`owner_org_id`, `owner_org_name`, `lead_ref`, `parent_ref`, `status`,
`goals` (titles + optional target dates), `start_date`, `target_date`,
`keywords`, `tags`, `identifiers`, `same_as`, `in_language`,
`relationships`. **The high-volume operational data is deliberately
excluded from the payload** — tasks and issues live in their own tables
(§10) and are never fed to the matcher; goals are the one bridge (their
titles feed matching via `data.goals[]`).

> **Matching is kind-agnostic.** There is no kind gate: two plans may
> match regardless of their (optional) `kind` labels
> ([project-portfolio-management-matcher §1–§25](../../project-portfolio-management-matcher-with-rust/spec/index.md)).
> The matcher's `MatchBreakdown.kind_gate_blocked` remains only as a
> vestigial, always-`false` field. Containment is expressed with
> `parent_ref`, not with a collection boundary.
>
> **Partition rule — within-payload relationships vs cross-service
> links.** `relationships` inside the `Plan` payload are within-entity
> and **are** a matcher signal (Jaccard component). Cross-service links
> (§9.7) live only in `entity_links`, the `linked`/`unlinked` events, and
> the aggregator — they are **never** stored in the payload and **never**
> fed to the matcher. See
> cross-service linking §7.

## 6. Functional requirements

All plans live in **one collection** — `/api/plans` — with an identical
controller shape for every plan. A plan carries an **optional** `kind`
label (Portfolio / Project / Product / Program / Practice / Process /
Purpose / Pathway / Proposal) and an optional `parent_ref` → parent plan
pid; any plan may contain any other (a recursive tree), so containment
is expressed by `parent_ref`, never by a collection boundary.

1. `POST /api/plans` — create; `kind` is an **optional** label (accepted
   as sent, never server-stamped and never mismatched against a
   collection), `name` required, `identifiers` structurally checked per
   scheme (canonical UUID for `Uuid`; external PM-tool id shapes for
   `JiraProjectKey` / `AsanaGid` / `TrelloBoardId` / `MsProjectId` /
   `GitHubProjectId` / `LinearId`; URI shape for `Uri`; non-blank for
   the rest), `goals` titles non-blank, and `in_language` checked for
   BCP-47 syntax; when present, `parent_ref` must be a well-formed UUID
   **and** must not introduce a containment cycle (a plan may not be its
   own ancestor); `422` on any problem, **all reported together** — also
   enforced on update. Real-time duplicate detection on create returns
   `409 Conflict` with candidate matches (kind-agnostic) when duplicates
   are found. Rules in [`domain/src/validation.rs`](../domain/src/validation.rs).
   With `?modules_preset=personal`, the plan, module selection, audits and any outbox row commit together.
   Only then may the service publish creation and index the plan (AU-247).
2. `GET /api/plans` — list active (cap 100), `{pid, name}`. `GET
   /api/plans?parent={pid}` — roll up a plan's **direct children** (by
   denormalized `parent_pid`). `GET /api/plans/search?q=` —
   Tantivy full-text search over name, alternate names, owner org name,
   identifiers, keywords, tags, and goal titles (`?fuzzy=true` for typo
   tolerance, `?phonetic=true` for Soundex, `?kind=` to narrow to one
   exact kind label — an opt-in filter, never a matching gate; blank `q`
   → `400`, an unavailable index → `503`).
3. `GET /api/plans/{pid}` — return the stored `Plan`, with a weak `ETag` of it as the caller is shown it (masked or not).
4. `PUT /api/plans/{pid}` — replace the payload (`412`, nothing written, if `If-Match` was sent and the
   plan, compared under its row lock, is no longer as read, RE-43; `409` if the plan moved during the save itself; `422` if `name` is blank, or any `goals` /
   `identifiers` / `in_language` entry is malformed, or `parent_ref` is
   malformed or would form a cycle).
5. `DELETE /api/plans/{pid}` — soft-delete.
6. `POST /api/plans/match` — rank an explicit `{query, candidates}` set
   (no persistence). Candidates are scored regardless of their
   (optional) `kind` labels — there is no kind gate. The query, each
   candidate, and the body of check-duplicates (7) must pass create's field
   checks, else `422` naming the place, and a match takes at most 1000
   candidates (AU-45). A custom identifier scheme or relation name is capped
   like any other list entry.
7. `POST /api/plans/check-duplicates` — match a query against stored
   active plans; return those above threshold, ranked. The 200 candidates
   scored are the search index's first 200 **that the caller can see**: a
   hidden one takes no place (AU-58). It reads at most 2,000 candidates of each
   of the index's routes to find them, so a duplicate behind more hidden ones than
   that is not found, and the answer does not say so. A keyless row of a bulk import is checked the same way, against
   the first 50 candidates that are not private or marked out of the importer's reach, of at most 2,000 read from each route (AU-70). `POST
   /api/plans/deduplicate` — batch scan of active plans into the review
   queue (status `Pending`/`Confirmed`/`Rejected`/`AutoMerged`).
8. `POST /api/plans/merge` — fold a duplicate into **any** survivor
   (union payload fields, former-name alias put first, soft-delete the duplicate,
   `merge_records` history + transferred snapshot, `Replaces` link from
   survivor → duplicate (not built, AU-64; nor is re-homing), `Merged` event); `422` equal pids, `404`
   unknown, `409` while other plans, the survivor among them, are linked to the duplicate or its tasks (AU-113). The combined payload must pass create's field checks, else `422`
   naming the field and neither plan changes (AU-59): nothing is cut to fit, so
   the person shortens one plan and merges again. This includes a duplicate
   `name` over 512 characters, which is valid as a name and not as an
   alternate name. Merge is **not** scoped by kind or collection — any two
   plans may merge. The survivor keeps its own parent, else takes the duplicate's; one that is the survivor itself, the duplicate, or would close a loop is passed over, and with none left the survivor has no parent (AU-73, AU-82). A merge is one transaction (both plans, both audit rows, and under `outbox` both events), so a
   failed audit row fails the merge. An edit that changes the parent, a merge and a bulk-import update that changes it
   each check for a containment cycle and write while holding one lock (`plan_reparent`), so two at once cannot link
   plans into a loop; a merge also reads both plans again once it holds the lock (AU-75). The merge record is written
   in the same transaction, and one that cannot be written refuses the merge (AU-80). An edit that keeps the parent it read
   locks the plan and reads its parent again; a plan moved meanwhile answers `409`, and a bulk-import row that names the parent it read for it fails as `moved` (AU-80); a row that names no parent is applied and the new parent stays (AU-250). `GET /api/plans/merges/recent` — merge history.
9. Operational sub-resource CRUD on **any** plan (separate tables keyed
   by the parent plan `pid`):
- **Goals** — `…/plans/{pid}/goals` (also part of the matcher payload
  via `data.goals[]` mutation — the goals bridge).
- **Tasks** — `…/plans/{pid}/tasks` (`status` Todo/InProgress/
  InReview/Done/Blocked; `assignee_ref` EntityRef; `goal_id?`,
  `parent_task_id?`, `estimate`, `remaining`, `due_date`).
- **Issues** — `…/plans/{pid}/issues` (`kind` Bug/Risk/Blocker/
  Question/Improvement; `severity` Low/Med/High/Critical; `status`
  Open/InProgress/Resolved/Closed; `assignee_ref`). Full CRUD on each;
  every write audits + emits a `created`/`updated`/ `deleted` event
  scoped to the sub-resource and its parent plan. (Deferred §13: `posts`
  / `comments` / `members` collaboration sub-resources.)
10. Derived read views — `GET /api/plans/{pid}/timeline`
   (goals-with-target-date milestones + task date ranges → Gantt) and
   `GET /api/plans/{pid}/burndown` (remaining-vs-estimate over time from
   task estimate/remaining snapshots). Read-only projections; never
   persisted as their own row.
11. Cross-service links — `POST`/`GET`/`DELETE /api/plans/{pid}/links`
   (§9.7), emitting `linked` / `unlinked`.
12. `GET /api/plans/audit/recent` + `/{pid}/audit` — audit-log query;
   `GET /api/plans/events/recent` — in-memory event stream. Both leave out
   what is about, or names, a plan the caller may not see or a task of one. Each
   create/update/delete/merge (plan and sub-resource) writes an
   `audit_logs` row and publishes a `created`/`updated`/
   `deleted`/`merged` (and `linked`/`unlinked`) event. An audit write either
   fails the request (`?`, inside the write's transaction where there is one)
   or, where the write is kept regardless, goes through
   `AuditModel::record_or_log_on`, which logs the failure at error level and
   counts it in `audit_write_failed_total` (CQ-3); no audit error is discarded
   silently, and a unit test fails on a `record(..).await.ok()` or a
   `record_on(..).await.ok()`.
13. `GET /api/plans/whoami` — echo verified bearer-token claims (`401`
   without a valid token); proves offline PASETO verification.
14. `GET /api-docs/openapi.json` + `GET /swagger-ui` — OpenAPI 3
   document and a Swagger UI page rendering it. Request bodies and query
   parameters come from the types the handlers read (entity spec §9.7).
15. `GET /metrics.prom` — Prometheus metrics in text-exposition format
   (`Content-Type: text/plain; version=0.0.4`), mounted at the root (not
   under `/api`) and public under blanket auth enforcement so a scraper
   needs no token. Exposes plan CRUD/merge counters
   (`portfolio_plan_created_total` / `_updated_total` / `_deleted_total`
   / `_merged_total`) plus `http_requests_total`, counted for every answer by the outermost middleware (`trace_mw`),
   refusals included (OA-8). Its labels are bounded and carry no token, address or record id: `method` (a standard
   method or `OTHER`), `path` (the first two segments, such as `/api/plans`; `-` for a `401`, `403`, `404`, `405` or
   `429`, whose path a caller can make up) and `status`. Before 2026-12-11 it was registered but never counted, so the
   `PpmServerErrors` alert could not fire. `PpmAuthRefusals` fires when `401` and `403` are over a fifth of at least
   100 refusals in 15 minutes (`operations/prometheus/alerts.yml`).
16. Bulk import/export (deferred, §13) — async, job-based, on the axa
   queue worker: the five endpoints on the plans collection (§9.8).
   The uniform family contract (execution model, JSONL/CSV/Parquet
   codecs, upsert-by-stable-key + dedupe-to-review, per-row error
   report, export masking + audit) is fixed in
   [`agents/share/bulk-import-export.md`](../../spec/bulk-import-export.md);
   portfolio-specific bits are in §9.8 / §10.

## 7. Non-functional requirements

conventional; Postgres persistence; deterministic + probabilistic
matching via the embedded `project-portfolio-management-matcher` (`MatchingEngine::new(
MatchConfig::default())` in
[`src/controllers/plans.rs`](../src/controllers/plans.rs));
soft-delete with audit-friendly timestamps. One shared controller core
serves the single plans collection (`kind` is an optional label, not a
route discriminator), so there is no per-kind drift. Sub-resource tables
are sized for high-volume operational churn and are kept off the matcher
hot path (the matcher only ever sees the thin JSONB payload). The dedup
scan ranges over the plans collection's active rows with no kind gate.

**Allocator (10 December 2026).** The binary's global allocator is jemalloc (`tikv-jemallocator`) on every target but
MSVC, which keeps the system allocator; it replaced `mimalloc`, which only MUSL builds used, so the glibc image ran on
glibc's allocator until then. `GET /metrics.prom` reads jemalloc's figures at each scrape through `tikv-jemalloc-ctl`
(`src/allocator.rs`): `ppm_allocator_allocated_bytes` and `ppm_allocator_resident_bytes`. Checked by
`allocator::tests::jemalloc_answers_and_holds_at_least_what_it_handed_out` and
`metrics::tests::each_render_reads_the_allocator`. **Not measured:** memory or latency against the old allocator.

## 8. Architecture

`App` (`src/app.rs`) registers the single plan-collection controller
(one shared core) and the sub-resource controllers. One `plans` table
stores `pid` + denormalized `name` + the full `Plan` JSONB `data` + a
**nullable** `kind` column (the optional label) + a denormalized
`parent_pid` UUID (from `data.parent_ref`, for child roll-up queries);
the operational sub-resources live in their own tables keyed by the
parent plan `pid` (§10). Matching calls `project-portfolio-management-matcher` directly
on the deserialized payloads — **no adapter**, mirroring care-pathway —
with **no kind gate**, so any two plans may match. Cross-service
links use the hybrid topology
(cross-service linking §4):
the service writes its outbound edges locally and emits events; a
standalone aggregator builds the queryable graph.

**Where the code lives (root spec §8.3c).** This directory is a Cargo workspace of four crates: the service
(`src/`), its migrations (`migration/`), `project-portfolio-management-datetime` (`datetime/`, the dates, instants,
durations and IANA zones over `jiff`; see **Dates and times** below), and `project-portfolio-management-domain`
(`domain/`), which holds the pure rule modules (`cpm`, `evm`, `schedule_risk`, `cost_risk`, `leveling`, `tolerances`,
`prioritization`, `fever`, `buffers`, `ledger`, `mspdi`, `validation`, `tz`, and the rest: 121 modules). The layering
rule: the domain crate may not depend on the service, `axum`, `axa`, `sqlx` or `tokio`, and reads no `AppContext`; a
controller is wiring over a domain module. The service re-exports each domain module under its old name in
`src/lib.rs`, so `crate::cpm` and `project_portfolio_management::cpm` still resolve. Where this spec names a moved
module as `src/<module>.rs`, the file is now `domain/src/<module>.rs`. Its unit tests run with
`cargo nextest run --workspace --lib` (or `cargo nextest run -p project-portfolio-management-domain`); `cargo test` runs the same tests.

**Dates and times (17 November 2026).** Every date, instant, duration and zone is a type of the datetime crate, over
`jiff` 1.0 (the service moved from `chrono` and `chrono-tz`, which RUSTSEC-2026-0543 and -0555 declared unmaintained):
`Timestamp` (an instant in UTC), `OffsetDateTime` (an instant with a fixed offset: the `timestamptz` column type,
`models::_entities::DateTimeWithTimeZone`), `Date` (a calendar date), `Duration`, `Days`, `Months`, `Weekday` and
`Tz`. Both the service and the domain crate name them as `crate::datetime::…`; the domain crate uses the crate
without its `sqlx` feature, so it stays free of sqlx. The move changed nothing a client, a log reader or the database
can see, and these forms are requirements, pinned byte for byte by `src/datetime/golden.rs`:

- JSON writes an instant as RFC 3339 with `Z` for a zero offset (for both instant types) and the fraction in groups
  of three digits (`.123400`, never `.1234`); an offset to the minute. `to_rfc3339` writes `+00:00`. `Display` is
  `2026-10-30 09:15:00 UTC` for a `Timestamp` and `… +00:00` for an `OffsetDateTime`; `Debug` is `…Z` and `…+00:00`.
  A date is `YYYY-MM-DD`.
- A request body's instant is read leniently (a space or `t` for `T`, spaces between parts, unpadded fields, `UTC`
  or `Z`, an offset with or without its colon, U+2212 as minus); a query parameter's (`?as_of=` on `my-work`) strictly
  (two-digit fields, a colon in the offset); a date with unpadded fields and spaces around the dashes. The error
  messages (`premature end of input`, `input is out of range`, `input contains invalid characters`,
  `trailing input`) are the ones clients have always received.
- Month arithmetic clamps the day to the end of a shorter month; a duration moves a date by its whole days, toward
  zero; whole-unit counts of a duration truncate toward zero; unix counts round down before 1970.
- Zone names are matched exactly (`europe/london` is refused); zones come only from the database bundled into the
  binary (jiff's `TimeZoneDatabase::bundled()`), never `/usr/share/zoneinfo` or the process zone (doctrine LT-9,
  `domain/src/tz.rs`; `clippy.toml` bans jiff's system-zone and global-database calls).
- Postgres: `timestamptz` is written as microseconds (sub-microsecond digits dropped toward 2000, as before) and
  read back with offset zero; `date` as days.

What jiff cannot represent is the documented exception: a leap second (`:60`) is read as `:59`; a year outside
-9999..=9999, or an instant within about a day of those ends, is out of range (a far date such as `?to=9999-12-31`
saturates to the last instant); and the zone data are tzdb 2026f (jiff-tzdb) rather than 2025b (chrono-tz), so a
zone whose rules changed between those releases answers by the newer rules.

## 9. API surface

API URLs are version-free; a client selects the representation version
with the `Accepts-version` request header (default `1.0`) — see
`agents/share/api-versioning.md`.

Raw JSON under `/api/`. All plans live at `/api/plans`. `404` for
unknown `pid`; `422` for a validation failure (blank `name`, a malformed
`goals` / `identifiers` / `in_language` entry, or a malformed / cyclic
`parent_ref` — family convention, via `Error::CustomError(
StatusCode::UNPROCESSABLE_ENTITY, …)`, every problem in one body); `400`
for a malformed body; `409 Conflict` for a real-time create duplicate
(kind-agnostic).

### 9.1 Plan CRUD

| Method | Path | Purpose |
|---|---|---|
| POST | `/api/plans` | Create (`409` on duplicate) → `{pid, name}` |
| GET | `/api/plans` | List active (cap 100); `?parent={pid}` rolls up direct children |
| GET | `/api/plans/search?q=` | Tantivy full-text search (`?fuzzy=`, `?phonetic=`, `?kind=`) |
| GET | `/api/plans/{pid}` | Fetch the stored `Plan` (record-level ABAC; a `mask`-obligation allow returns the redacted view) |
| GET | `/api/plans/{pid}/masked` | The masked view: `lead_ref` dropped, `owner_org_id`/`owner_org_name` redacted |
| GET | `/api/plans/{pid}/export` | Data-subject access export (any law's right of access, §12.2a; audited; masked when the policy says so) |
| PUT | `/api/plans/{pid}` | Replace payload |
| DELETE | `/api/plans/{pid}` | Soft-delete |

`kind` is an optional descriptive label carried in the payload, never a
path segment; `parent_ref` (containment) is a payload field, denormalized
to `parent_pid` for the `?parent=` roll-up.

**An edit does not change the phase.** The phase is moved only by `PUT /api/plans/{pid}/phase`. Any other write of an
existing plan (`PUT`, bulk import, merge, goals, automation) keeps the row's phase in the payload, whatever it sends. A
row whose column is unset keeps the payload value it was stored with. Not covered: a create whose payload names a phase
leaves the column unset, and a write racing a phase move.

**A write from a masked view does not store the mask** (`PUT`, and a bulk import row that updates a plan). A redacted
`owner_org_id` or `owner_org_name` sent back as the mask shows it keeps the stored value. An absent or blank
`lead_ref` keeps the stored lead when the body carries a redacted owner, or when the caller (for a bulk row, whoever
asked for the import) is shown the masked record or may not read it; such a caller can set a new lead but cannot remove
one. An import job has no token, so the stages whose plans its requester reads in full are recorded with it when it is
queued; any other stage counts as redacted. Outer spaces around a redacted value are ignored (CSV cells are trimmed already). Any other value is stored
as sent. Not covered: a create; a redacted row that does not find its plan by `pid` or identifier; a body with no
redacted owner to recognise (no owner, or one too short to redact) sent by a caller who reads in full, which removes
the lead if it omits it (a bulk row removes it only by naming it empty: one without a `lead_ref` column or key keeps
the stored lead, and a masked bulk export carries neither, AU-252; the per-plan `/export` and `/masked` answers still
carry `lead_ref: null`, and sending one back still removes it); and a bulk row of a job queued before the stages were recorded.

### 9.2 Match / dedupe / merge

| Method | Path | Purpose |
|---|---|---|
| POST | `/api/plans/match` | Rank `{query, candidates}` (no persistence; kind-agnostic) |
| POST | `/api/plans/check-duplicates` | Match a query vs stored active plans |
| POST | `/api/plans/deduplicate` | Batch scan active plans → review queue |
| POST | `/api/plans/merge` | Merge a duplicate into any survivor (`422` equal pids or an invalid combined plan, `409` while other plans are linked to the duplicate, `404` unknown) |
| GET | `/api/plans/merges/recent` | Merge-history records |

Matching is **kind-agnostic** — there is no kind gate, so two plans may
match, dedupe, and merge regardless of their (optional) `kind` labels.

### 9.3 Sub-resources (keyed by the parent plan `pid`)

| Resource | Base path | Notable fields |
|---|---|---|
| Goals | `/api/plans/{pid}/goals` | the plan's `data.goals[]`, addressed by index: `GET`, `POST`, `PUT /{index}`, `DELETE /{index}` (and `POST /{index}/delete`) — `src/controllers/goals.rs` |
| Tasks | `/api/plans/{pid}/tasks` | title, assignee_ref, status, goal_id?, parent_task_id?, estimate, remaining, due_date, story_points — **landed 2026-07-20**, §9.14 |
| Issues | `/api/plans/{pid}/issues` | the issues register (IR-2, IR-3): `GET`, `POST`, `GET`/`PUT`/`DELETE /{issue_pid}`, `POST /from-risk/{risk_pid}`, `POST /from-task/{task_pid}`; `GET /api/issues` across plans — `src/controllers/issues.rs`, migration `m20261010_000050_issues` |

All three are built. Tasks (§9.14 has the full route list, incl. the
Kanban-move `PATCH` and WIP limits) support `POST` (create), `GET`
(list), `PUT /{sub_pid}` (update), `PATCH /{sub_pid}` (move) and
`DELETE /{sub_pid}` (soft-delete). Comments are the top-level
`/api/comments` collection; `posts` and `members` sub-resources are
not built. A comment's author edits or deletes it only while they can
still read its subject: both steps resolve the subject again, so an
author removed from a private plan gets `404` for their own comment, as
for anything else in it (2026-11-10; edit already did, delete did not).

### 9.4 Derived read views

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/plans/{pid}/timeline` | Goals-milestone + task date ranges → Gantt — **deferred, §13** |
| GET | `/api/plans/{pid}/burndown?sprint=` | Remaining-per-day from real `done_at` stamps only, no ideal line — **landed 2026-07-20**, §9.14 |

### 9.4a Collaboration, automation, and prioritization

**Collaborative review** — delegate one idea / proposal / plan to the
right internal or external expert:

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/reviews` | Invite an expert; list invitations (`?subject_kind=&subject_pid=&reviewer=&status=&limit=&cursor=`, paged by signed cursor — root spec FR-46: `Link: rel="next"`, no total) |
| GET | `/api/reviews/consensus` | Aggregate verdict for one subject (`?subject_kind=&subject_pid=`) |
| POST | `/api/reviews/{pid}/respond` | Accept / decline |
| POST | `/api/reviews/{pid}/submit` | Verdict: `score` 0–100 (optional), `recommendation` advance/hold/reject, `comment` |
| DELETE | `/api/reviews/{pid}` | Withdraw an invitation (a submitted verdict cannot be withdrawn) |

A respond, submit or withdraw writes only if the review still has the status the request read: of two such requests
made together, the later is `409` and changes nothing, so a verdict is not replaced or withdrawn (AU-257).

Reviewers are `EntityRef` URNs (`person:` / `worker:` /
`organization:`) — **never raw email**; an outside expert is a record in
the person registry, so no contact detail is duplicated here.
`reviewer_scope` (`internal` / `external`) is stored explicitly, because
sharing with an outsider is a disclosure decision, never an inference.
The state machine is `invited → accepted → submitted`, with
`declined` / `expired` / `withdrawn` terminal: **only a reviewer who
accepted may submit**, so an unanswered invitation never becomes
evidence. Consensus reports a **strict** majority only (a tie or
plurality reports none), a `mean_score` of `null` until somebody scores,
and the count still **outstanding**. A review of a plan, or of a proposal
that became one, is hidden with that plan (`404`, and out of the list) from
everyone but the invited reviewer; inviting someone to review a plan the
caller cannot read gets the same `422` as a plan that does not exist.

**Assignees + notifications:**

| Method | Path | Purpose |
|---|---|---|
| POST | `/api/plans/{pid}/tasks/{t_pid}/assign` | Assign / unassign (`assignee_ref: null` unassigns); notifies the assignee |
| GET | `/api/assignees/workload` | Open work per assignee, busiest first, including the `unassigned` pile (`?plan=`) |
| GET | `/api/notifications` | The caller's own in-app inbox, or that of an organization they belong to (`?recipient=&unread=`); anyone else's is `403`, an administrator's token included |
| POST | `/api/notifications/{pid}/read` | Mark one of the caller's own read (idempotent); someone else's is `404` |

Notifications are **in-app only** — this service has no email or push
transport and does not pretend to.

**Workflow automation** — configure once, fires as work crosses the
board:

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/automations` | Configure / list rules (`?plan=&trigger=&enabled=`). A rule on one plan needs that plan to be readable (`404`); a rule on every plan needs an administrator (`403`), because it also runs on private plans. A hidden plan's rules, runs and scheduled actions are left out |
| POST | `/api/automations/{pid}/enable` · `/disable` | The off switch (keeps the rule and its history) |
| DELETE | `/api/automations/{pid}` | Soft-delete a rule |
| GET | `/api/automations/runs` | What actually fired (`?automation=&subject=&outcome=`) |

Triggers: `task_moved` (with optional `from_status` / `to_status`;
unset = any column), `review_submitted`, `plan_stage_changed`. Actions:
`assign`, `add_label`, `notify`, `schedule_action`, `set_task_status`.
Three invariants: an action's shape is validated at **write** time (a
malformed rule can never fail silently at fire time); a rule **never
breaks the operator's action** (a failure is a `failed` run, not an
undo); and actions are applied **without re-entering the engine**, so
automations cannot cascade. `add_label` on a plan already holding 256 tags or more, and not the label, is a `failed` run and adds
nothing (AU-72). `add_label` and `shift_dependents` read the plan under a lock and write it as an edit does: an
edit made meanwhile is kept, and the change is audited as `updated`, published and indexed (AU-76). A shift is worked
out from the dates the dependent has once its row is held, so an edit committed since the rule fired is moved by the
slip, not written over; the shift, its run record and its audit row are one transaction (AU-84). `shift_dependents` writes only the dates it can move: a partial date (a month, a year) or an
absent one stays as it is, and a successor with neither date readable is not written, counted as moved or given a run of its own (it stays
in the action run's `shifts`, with no proposed dates) (AU-74). A rule scoped to a plan never fires on
another plan; a rule constraining a status the trigger does not carry
fails closed.

**Set and forget** — the deadline queue:

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/scheduled-actions` | Queue a deadline (`notify` / `expire_review`, `in_days` 1–365); list (`?status=&subject=&overdue=`) |
| POST | `/api/scheduled-actions/sweep` | Fire everything due |
| DELETE | `/api/scheduled-actions/{pid}` | Cancel a pending deadline |

The sweep **claims** each due row with a conditional update
(`pending → fired`) and only acts when it won the claim, so two
concurrent sweeps — or the optional in-process ticker
(`PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES`, default off) racing
the endpoint — cannot double-fire a deadline. Each sweep is capped and
reports whether it hit the cap.

**Data-driven prioritization + bird's-eye visibility** (derived; no new
tables):

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/plans/{pid}/smart-score` | One plan's Smart Score **with its full breakdown** |
| GET | `/api/prioritization` | Ranked queue, highest first (`?limit=&band=`) |
| GET | `/api/lifecycle` | The challenge funnel: live + stalled per phase |
| GET | `/api/plans/{pid}/lifecycle` | Phase, next gate, readiness checklist, review consensus |

The **Smart Score** is a renormalized weighted average over seven
components — `roi` (25 %), `strategic_alignment` (20 %),
`expert_review` (15 %), `risk` (15 %, inverted), `demand` (10 %),
`priority` (10 %, from the `moscow:<band>` tag), `momentum` (5 %) —
tunable via `PROJECT_PORTFOLIO_MANAGEMENT_SMART_SCORE_WEIGHTS` (a
complete map summing to 10 000 basis points; anything else is warned
about and ignored wholesale). `strategic_alignment` is the weight of the
plan's heaviest objective link over the greatest weight a link takes
(`strategy::MAX_OBJECTIVE_WEIGHT`, 5), so weight 1 is 0.2 and weight 5 is 1.0
(AU-254). A link of weight 5 therefore never lowers a score. A lighter link
counts as weaker alignment and can lower one, as a low review score can; so
can the weight 3 that setting a primary aim gives an unlinked plan.
**Absent evidence is absent, not zero**:
a missing component is dropped, the rest renormalize, every gap is
named in `missing`, and `coverage` reports how much of the weight had
data behind it. No evidence at all ⇒ `score: null` and band `unscored`,
which sorts **last** in the ranked queue rather than as a zero. The queue scores
every plan the caller may read; `limit` only cuts the answer (at most 500 rows). ROI is
computed **only** when a plan has a benefit in money that has brought something in (or is recorded as realized or missed), has spent something,
and its benefit and budget lines are all in one
currency — the family forbids FX conversion, so mixed-currency money is
reported as no ROI evidence rather than silently summed.

**Readiness** is a checklist, not a verdict: five fixed checks
(`gate_journey_open`, `no_severe_open_risks`, `reviews_answered`,
`no_overdue_actions`, `nothing_blocked`) are always all reported with
the count behind each, and `ready` is simply "no check failed". The
funnel reports every phase even at zero, and items whose phase cannot be
resolved are counted separately rather than absorbed.

**Canvas item promotion** (`POST /api/canvases/{pid}/items/{item_pid}/promote`,
to an idea, risk or objective): an item is promoted once. The write requires an
item that is still live and unpromoted, so of two promotions made together one
is `409` and leaves no target and no audit row, and an item deleted meanwhile is
`409` too (AU-258).

### 9.5 Audit / events / docs / metrics

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/plans/audit/recent` · `/{pid}/audit` | Audit-log query; rows about rates and costs for finance access only (SA-5) |
| GET | `/api/plans/events/recent` | In-memory event stream |
| GET | `/api/plans/whoami` | Verified bearer-token claims (`401` without one) |
| GET | `/api-docs/openapi.json` · `/swagger-ui` | OpenAPI 3 doc + Swagger UI |
| GET | `/metrics.prom` | Prometheus metrics (root path; needs a token) |

### 9.6 Auth

Every route may carry `Authorization: Bearer <token>` (a PASETO v4 public
token, verified offline against the auth-service's published Ed25519 key);
handlers take `MaybeAuthUser` to stamp the audit `actor`. Leads,
assignees, and owners are user / org identities from the
authentication-service and the index. Blanket `/api/*` enforcement is
wired (an `after_routes` middleware calling `auth::enforce`) and **on by
default**: only an explicit `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=false`
(`0`/`no`/`off`) or a development profile of `APP_ENV` turns it
off (`development.yaml` and `test.yaml` do; the environment variable wins). The
service **refuses to start** when the environment (`APP_ENV`) is `production` and
enforcement is off, and when enforcement is on with no token verifier. When
on, any `/api/*` route without a valid token is `401`; the public paths
`/_health/live`, `/_health/ready`, `/_health/startup`, `/api-docs/openapi.json`, `/swagger-ui*` and the calendar
feeds stay open (via `src/auth/enforcement.rs::is_public_path`); `/metrics.prom` needs a
token. **A handler never reads missing claims as a pass while enforcement is
on** (CQ-2): a route that lets anyone act with login off asks
`MaybeAuthUser::holds_or_open`, which passes no claims only when enforcement is
off, so a token that expires (or whose key is retired) between the guard and the
handler is refused rather than treated as an administrator. Keys/issuer/audience come from
`PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL` (optional URL of the auth-service's published
key set, e.g. `https://auth…/.well-known/paseto-keys`; set ⇒ fetched over
HTTP **once at boot** in `App::after_routes` via `auth::init` /
`Verifier::from_paseto_keys_url` — on success the fetched key set wins
over `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS`, on failure the service logs a warning and
falls back to the env path, so it always boots; no refresh loop — a
rotation-triggered refetch is a future item, §16) /
`PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS` (the auth-service's published Ed25519 public-key
set; absent ⇒ empty key set, all tokens rejected) / `PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER`
(default `authentication-service`) / `PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_AUDIENCE` (default
`main-x-service`). **Any OIDC provider (WW-1.12).** With `PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER` set (no build feature), a
bearer that is not a PASETO and whose `iss` is that issuer is verified by `auth/oidc.rs`: discovery and JWKS from the
issuer (HTTPS, loopback excepted; the document's `issuer` must equal it), RS/PS/ES/EdDSA only (never `none` or HS, and
never an `oct` key), `iss`, one of `OIDC_AUDIENCES` in `aud`, `exp` required, `nbf` honoured, 60 s leeway, a verified
email when one is present, and roles from `OIDC_ROLES_CLAIM` mapped by `OIDC_ROLE_MAP` only. Keys are refetched for an
unknown key id at most once a minute. A configured issuer satisfies the start-up gate. Other non-PASETO tokens go to
Keycloak when that feature is built. Not audited: the external `authentication-verifier` crate.
Auth source of truth (supersedes the RS256-JWT model):
`agents/share/authentication-sessions.md`;
blanket-enforcement contract: `agents/share/jwt-enforcement.md`.

**Authorization (ABAC).** Inside the same guard — so only when
`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` is on — a verified token is authorized by
**attribute-based access control** per
`agents/share/authorization-attributes.md`:
the request's action is derived from the HTTP method plus this crate's
destructive named POSTs (`auth::DESTRUCTIVE_POST_SUFFIXES` — `/merge`,
`/deduplicate`, `/import`), matched on path suffix so the corresponding
POST on the plans collection is `Destructive` rather than `Write`
(a `/links` DELETE is covered by the `DELETE`⇒`Delete` rule). The shared
engine in `authentication-verifier` 0.3 evaluates the policy over the
token's `attrs` claim, first-match-wins. Configure with
`PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY` (inline JSON) or `PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY_FILE`
(path); unset or unparsable ⇒ warn-log + the built-in default policy (any
authenticated subject reads; `access=write` writes; `access=admin` adds
DELETE/merge/deduplicate/import; `svc=true` does everything). `401` =
missing/bad credential; `403` = valid credential, policy denied (the body
names the deciding rule). This supersedes the earlier per-crate roles/RBAC
sketch. An allow whose `obligations` hold `mask`, or `mask:<group>` for any group, gives the masked view: there is one such
view and no groups of fields (`auth::masks`).

### 9.7 Cross-service entity links (write side)

Per cross-service linking,
the Portfolio Service originates outbound cross-service edges from a plan
(or a goal / task / issue) to records in **any** index entity (case /
course / place / person / worker / organization / …). Edges are stored in
a dedicated `entity_links` table (§10), **separate** from the
within-payload `relationships` and **never** read by the matcher (the
partition rule, §5).

| Method | Path | Purpose |
|---|---|---|
| POST | `/api/plans/{pid}/links` | Create / upsert an outbound edge; emits `linked` |
| GET | `/api/plans/{pid}/links` | List this plan's outbound edges |
| DELETE | `/api/plans/{pid}/links/{id}` | Soft-delete an edge; emits `unlinked` |

The write is **optimistic** — it stores the assertion and emits an event;
it does **not** call the target service. Verification status is the
aggregator's concern (it sees both ends).

### 9.8 Bulk import/export

Design in [`spec/bulk-import-export.md`](../../spec/bulk-import-export.md). Built: the endpoints below
(`src/controllers/bulk.rs`), plus `POST /api/plans/bulk-jobs/{id}/cancel`, `GET /api/plans/bulk-jobs/{id}/errors`,
`POST /api/plans/bulk-jobs/sweep` and `GET /api/plans/export/{id}/download`; the per-plan importers
(`POST /api/plans/{pid}/import/mspdi|jira|asana`, `POST /api/import/mspdi-batch`) are listed in [`api-routes.txt`](../api-routes.txt).
A re-import updates the tasks it made before. A date, duration, constraint or deadline the file **gives** and that is
not imported (not understood, out of range, as-late-as-possible, a constraint type without the date it needs, or a
hard constraint the caller may not set) leaves the stored value, and is reported; one the file does not give is
cleared as before (a tracker's start date excepted, which is kept). A task's parent always follows the file's outline
(AU-78). **Elapsed time in an MS Project file is not working time (AU-151).** The `DurationFormat` codes 4, 6, 8, 10, 12, 20
and, for estimates, 36, 38, 40, 42, 44 and 52 are elapsed, by Microsoft's schema. Such a duration, in days of 24 hours rounded up, becomes the
working days from the task's start in the file's calendar (at least one; with no start, the same share of a week rounded up),
and an elapsed lag becomes the same share of a week. Each is listed in `unmapped`. A lag in percent (`LagFormat` 19, 20, 51 and 52) is not supported, as the schema does not say how
its number is written: the link has no lag and is listed. **A calendar exception takes off the days it falls on.** Its `Type`,
`Period`, `DaysOfWeek`, `Month`, `MonthDay`, `MonthItem` and `MonthPosition` are read by Microsoft's schema, and it ends after its
`Occurrences` when `EnteredByOccurrences` is 1. One whose days the file does not settle (an unknown type; a day that not every month
has; every second week, month or year when its period does not begin on such a day) takes no day off. Listed in `unmapped` are that
one, one of more than 367 days, of which the first 367 are read, one whose `Occurrences` is not the number of days found, and
a day that the week or another exception has off and that is worked (`DayWorking` 1), which is not supported and stays off. Tests: `domain/src/mspdi.rs`,
`domain/src/mspdi_exceptions.rs`.

The five uniform endpoints on the plans collection
([`agents/share/bulk-import-export.md`](../../spec/bulk-import-export.md) §4):

```text
POST /api/plans/import         202 {job_id}   ?format, on_keyless; any other parameter (dry_run) is 400 (AU-260)
GET  /api/plans/import/{id}     status + counts + errors_url + review_url
POST /api/plans/export         202 {job_id}
GET  /api/plans/export/{id}     status + download_url
GET  /api/plans/bulk-jobs       list (filter by kind/status)
```

**Stable upsert key** = a deterministic external PM identifier
(`JiraProjectKey` / `AsanaGid` / `TrelloBoardId` / `MsProjectId` /
`GitHubProjectId` / `LinearId` / `Uri` / `Uuid`) or owner-scoped `code`
(with `owner_org_id`, same-owner only; a code with no letter or digit is none, AU-44) or `pid` (a placeholder such as
`N/A` or `-` is no key, as identifier, owner or code, AU-251; root spec §5), each found by an index
(AU-136; root spec §10); keyless rows run the
normal duplicate detection → review queue (`provenance = import`),
kind-agnostic. A row that finds its plan changes only the columns or keys it
has; one it has and leaves empty clears the field (AU-250; root spec §5). A JSONL key that is no column, and a CSV row with more cells
than its header, fail their row; a CSV header that names a column twice, or a
CR with no LF, fails the job; a byte order mark is ignored (AU-259; root spec
§9). A row whose `pid` names no live plan fails with `unknown_pid`, and its other keys are not tried (AU-261; root spec §5).
A keyed row that found no plan, but shares an identifier or owner code with one as the matcher compares them (case, for one), is held for review rather than created (AU-262; root spec §5).
CSV flattens every repeated/nested field to a
JSON-in-cell. **Every CSV the service writes defuses formulas** (CQ-1,
`src/csv_cell.rs`): a cell starting with `=`, `+`, `-`, `@`, a tab or a
carriage return is prefixed with `'`, except a plain signed decimal number;
a cell already starting with `'` and one of those (or another `'`) is
prefixed too, and the plan import strips exactly that one `'`, so an
exported plan re-imports unchanged. Export is business/ops data (light masking) but **lead /
assignee / person refs are personal data**, so any export carrying them
is audited (even zero-row).

### 9.9 Governance (PPM Phase A)

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/proposals` | Intake a plan candidate; list (draft→submitted→in_review→approved/rejected→promoted). Text limits count characters, not bytes (AU-77), as do the review comment and the automation message |
| GET / PUT | `/api/proposals/{pid}` | Fetch / edit a proposal |
| POST | `/api/proposals/{pid}/submit` · `/review` · `/approve` · `/reject` | Pipeline transitions |
| POST | `/api/proposals/{pid}/promote` | Mint the plan (`create_in_tx`, `provenance=intake`); it passes create's checks, so a blank or over-512-character summary is not made a keyword (AU-72) |
| GET | `/api/proposals/{pid}/duplicates` | Matcher-backed duplicate-demand check vs live plans + sibling proposals |
| POST / GET | `/api/plans/{pid}/gate-reviews` | Strictly-ordered g0–g5 stage gates |
| POST / GET | `/api/plans/{pid}/risks` | 1–5×1–5 exposure-ranked risks |
| PUT | `/api/plans/{pid}/risks/{risk_pid}` | Edit the supplied fields of a live risk on this plan. Concurrent edits to different fields both take effect. |
| POST | `/api/plans/{pid}/risks/{risk_pid}/escalate` | Escalate an open or mitigating risk |
| POST / GET | `/api/plans/{pid}/budget-lines` | ISO-4217 minor-unit planned/actual/variance |
| POST | `/api/plans/{pid}/budget-lines/{line_pid}/actual` · `/release` | Accumulate actual; release a stage-gated tranche |
| GET | `/api/plans/{pid}/governance` | Per-plan governance summary |

A risk edit validates the resulting probability and impact against the latest committed row.
The edit, its audit entry and any score-history entry commit together. A mitigation-only edit
preserves a concurrent rescore and its original attribution.

Record-level ABAC (`auth::plan_resource_attrs` exposes `resource.stage`)
gates plan `PUT` and gate-review `POST`, so gate-locking is policy, not
code. Landed 2026-07-18 (T-PPM-A, §13).

### 9.10 Visibility (PPM Phase B)

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/dependencies` | Plan-to-plan dependencies (self/duplicate/cycle refused) |
| DELETE | `/api/dependencies/{pid}` | Remove a dependency |
| GET | `/api/plans/{pid}/schedule` | Violations + `cpm` block + the critical marks taken from it (AU-265) + undated members |
| POST / GET | `/api/plans/{pid}/milestones` | Milestones with overdue flags |
| POST | `/api/plans/{pid}/milestones/{m_pid}/complete` | Mark complete (`done_at` stamped) |
| POST / GET | `/api/plans/{pid}/allocations` | Per-person allocation |
| DELETE | `/api/plans/{pid}/allocations/{a_pid}` | Remove an allocation |
| GET | `/api/capacity` | Per-person rollup, judged per day against declared availability: `over_allocated` is `true`, `false`, or `null` with `over_allocated_reason: capacity_undeclared` when no day is over and some day with demand has no range (CF-7; nothing is assumed) |
| POST / GET | `/api/reports` | Saved report definitions |
| DELETE | `/api/reports/{pid}` | Remove a saved report |
| GET | `/api/reports/{pid}/run?format=json\|csv` | Run synchronously (row cap 1000; RFC-4180 CSV) |
| GET | `/api/at-a-glance` | ETag-conditional dashboard: per-kind RAG/stage rollups + site tiles |

Landed 2026-07-18 (T-PPM-B, §13). Scheduled report runs are built
(`src/controllers/report_schedules.rs`, `tests/report_schedules.rs`).

**Attachment search** (`GET /api/attachments/search?q=`, PL-8) gives up to 50 hits the caller may read, from the best 1,000.
`unindexed_attachments` counts the files with no text that the caller may read, among the 200 records with the newest such files;
`unindexed_truncated` is true when there were more records, readable or not (AG-2).

### 9.10a The workforce-service bridge (FB-1 to FB-6)

| Method | Path | Purpose |
|---|---|---|
| PUT | `/api/skill-pools/{pid}/peer-link` | Link a skill pool to the workforce service's pool (`peer_pool_ref`, a UUID) or clear it (`null`); clearing or changing it withdraws every figure sent to the old pool (`peer_demand_withdrawals`, FB-5) |
| GET | `/api/skill-pools` | Each pool with its `peer_pool_ref` (`null` when not linked) |
| GET | `/api/capacity-heatmap` | For a linked pool: WPM's supply with its source, time and status; what was entered here beside it, never added |
| PUT | `/api/capacity-commitments` | Sets a commitment (rules below). For a demand commitment on a linked pool: also sends the programme's total to WPM with `sent_at` (`peer_demand_send`); a total of zero is sent as `fte_centi: 0`, the withdrawal (FB-5) |
| GET | `/api/capacity-commitments` | Each demand commitment on a linked pool, or with a send recorded, carries `peer_demand_send` `{outcome, detail, fte_centi, peer_event_id, at}` (`null` on a linked pool with none) |
| GET | `/api/plans/{pid}/people-impact` | WPM's people impact for the plan (`?months=1..36`), passed through with `source: "wpm"`, or `unknown` with a reason (FB-4) |

There is one commitment per pool, programme, organization, kind and month. Setting it again replaces
`committed_fte`. A `delivered_fte` or `note` left out of the body keeps what is stored; `null` removes it, and so does a
blank `note` (AU-255). On the first save, left out means not recorded.

The rules (one owner per fact, the caller's own token, stub-first, zero sent as the withdrawal) are the entity spec's §8.5a.
The base URL is `PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL` (unset or empty: stub mode, nothing is called). It
must be `https://`, or `http://` to `localhost`, `127.0.0.1` or `::1`; with `PROJECT_PORTFOLIO_MANAGEMENT_OUTBOUND_STRICT`
on it must also resolve to a public address. Any other URL gives the reading `unreachable` with that reason.
The screens are the UI spec's `/skill-pools`, `/capacity-heatmap`, `/capacity-commitments` and the people-impact box
on `/plans/{pid}` (FB-6).
Supply figures received are kept in process **by caller** (subject, else the SHA-256 of the token; never the
token), recalled only for that caller when WPM cannot be reached, bounded at 1 000 callers × 2 400 figures
(`KEPT_CALLERS_MAX`, `KEPT_FIGURES_PER_CALLER_MAX`); the views that make no call (director pack, drum, pipeline,
start check) show `unknown` for a linked pool (§8.5a rule 4).
Code: `src/wpm_bridge.rs` (rules and the three calls), `src/controllers/capacity_heatmap.rs`,
`src/controllers/people_impact.rs`, migration `m20261030_000099_peer_pool_link`. Test: `tests/wpm_bridge.rs` (a stand-in WPM on a local port).

### 9.11 Strategy (PPM Phase C)

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/ideas` | Capture ideas |
| POST | `/api/ideas/{pid}/vote` · `/dismiss` · `/convert` | Vote; dismiss; convert to a draft proposal (`provenance=idea`) |
| POST / GET | `/api/scenarios` | What-if scenarios over live budgets/risks/alignment. A member named twice in a list is a `422`; an older draft that has one counts it once (AU-202) |
| GET | `/api/scenarios/{pid}/evaluate` | Evaluate (infeasible commits refused). A member that was deleted adds nothing, is named in `missing_members` and is a violation (AU-139). The cap is compared with the cost in its own currency; `outside_cap` names the other currencies there is a cost in, which makes the scenario infeasible and refuses commit with `422` (AU-211). The number of statements does not grow with the members (AU-206) |
| POST | `/api/scenarios/{pid}/commit` | Commit; the evaluation snapshot is audited |
| GET | `/api/scenarios/compare?a=&b=` | Two live evaluations side by side (per-currency deltas) |
| POST / GET | `/api/objectives` | The OKR registry |
| GET | `/api/objectives/{pid}/alignment` | Per-objective alignment rollup; a plan that is deleted, or that the caller cannot read, is in neither the items nor `total_weight` |
| POST / GET | `/api/plans/{pid}/objectives` | Weighted plan↔objective links |
| PUT | `/api/plans/{pid}/primary-aim` | The plan's one primary aim, `{objective_pid}`: a live objective marked as a strategic aim, else `422` |
| POST / GET | `/api/plans/{pid}/benefits` | Financial (minor-unit) or non-financial benefit targets |
| POST | `/api/plans/{pid}/benefits/{b_pid}/realize` | Accumulate realized value, under the benefit's row lock so that amounts recorded at the same moment all count; per-currency ROI vs budget actuals |

Landed 2026-07-18 (T-PPM-C, §13). With Phases A/B/C landed, the full PPM
catalogue is delivered service-side.

### 9.12 Executive insights (read-only, derived)

Seven ETag-conditional views (`as_of` watermark, mirroring
`/at-a-glance`), deriving from existing tables:

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/executive/health` | Per-portfolio RAG briefing |
| GET | `/api/executive/decisions` | Gate reviews + scenario commits + decided proposals + merges, newest first |
| GET | `/api/executive/benefits` | Per-portfolio per-currency target vs realized |
| GET | `/api/executive/alignment` | Per-kind aligned/unaligned spend via `objective_links` |
| GET | `/api/executive/unserved-objectives` | Objectives with no plan linked, or only closed ones, over the plans the caller can read (`period`; OF-7) |
| GET | `/api/financials/variance` | Minor-unit variance by kind/category/portfolio, one row per currency (no FX) |
| GET | `/api/financials/exposure` | Per-currency estate totals + held (gated) amounts |
| GET | `/api/technology/dependency-risk` | Top fan-out, cross-portfolio edges, RAG-red-predecessor edges |
| GET | `/api/technology/radar` | `tech:<name>[:<ring>]` tag convention, majority-ring vote |
| GET | `/api/technology/debt` | `risks.category` exposure-sorted register |
| GET | `/api/technology/flow` | Delivery-flow throughput/month + median lead time in calendar days |

Landed 2026-07-19 (§13). Currencies are never summed across lines.

### 9.13 Oversight (board / auditor / compliance / CRO / CISO / regulator)

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/board/pack` | Period-scoped decisions/realizations/completions/releases + as-of-now health |
| GET | `/api/board/investments` | Investment rollup |
| POST | `/api/board/snapshots` | Capture an estate snapshot (also `src/snapshots.rs::spawn`, an optional ticker, `PROJECT_PORTFOLIO_MANAGEMENT_SNAPSHOT_HOURS`, default off) |
| GET | `/api/board/trends` | The latest stored snapshots, oldest first (`?limit=`, default 100, at most 500); `truncated` says older ones are left out (no interpolated history) |
| GET | `/api/auditor/trail` | Filterable audit explorer + integrity stats; without finance access a row about a rate or a cost has its snapshot and digests withheld |
| GET | `/api/auditor/feed` | Every audit row after an id, oldest first, for a collector (SA-8): `access=admin` or `audit=feed`, a read-only token included; `409` for an id no row has yet; withheld as in the trail. A page ends before an id that an open transaction may still fill (`waiting`); the read is audited unless the page holds only such records |
| GET | `/api/auditor/evidence-pack` | JSON/CSV, capped 2000 rows, and says when it was cut; withheld as in the trail |
| GET | `/api/auditor/findings` | Segregation-of-duties over recorded audit actors only; counted in the database, no snapshot read (AU-135) |
| GET | `/api/compliance/register` · `/findings` | Category register + rule-disclosed conformance checks |
| GET | `/api/risk/heatmap` | Probability×impact cells, posture, declared appetite (`PROJECT_PORTFOLIO_MANAGEMENT_RISK_APPETITE`) |
| GET | `/api/security/register` | + disclosed no-security-risk-at-late-stage heuristic |
| GET | `/api/regulator/extract` | Deliberately coarse; honours the ABAC `mask` obligation (withholds names) |

Landed 2026-07-19/20 (§13); one new table (`insight_snapshots`). Persona
gating (board vs auditor vs regulator, …) is ABAC policy configuration
(`dept=board|audit|…`), not new code. **Note**: this
`/api/compliance/{register,findings}` regulatory-conformance register is
distinct from the row-level integrity `/api/compliance/{records,audit}/verify`
endpoints (§9.15) — the two happen to share the `compliance` path segment
for unrelated reasons.

### 9.14 Engineering-team features (tasks, sprints, DevOps)

| Method | Path | Purpose |
|---|---|---|
| POST / GET | `/api/plans/{pid}/tasks` | Create / list Kanban tasks (story points 0–100) |
| PUT | `/api/plans/{pid}/tasks/{t_pid}` | Update (never changes status — flow stamps stay true). The task list, a single task and the answers of create, update and move carry `edit_tag`, a digest of the fields this writes (a plan read with `?include=tasks` does not); sent as `If-Match`, a task changed since is refused with `412` and nothing written (the row is locked for the comparison). Optional: without it the write goes ahead |
| PATCH | `/api/plans/{pid}/tasks/{t_pid}` | Move (board column change; `status_changed_at` stamped; first `done` entry stamps `done_at`; `PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS` caps enforced, `422` on a full column) |
| DELETE | `/api/plans/{pid}/tasks/{t_pid}` | Soft-delete |
| POST / GET | `/api/plans/{pid}/sprints` | Time-boxed sprints (`ends_on >= starts_on`) |
| GET | `/api/plans/{pid}/burndown?sprint=` | Remaining-per-day from real `done_at` stamps only — no ideal line |
| GET | `/api/plans/{pid}/velocity` | Per-sprint done counts + point sums (never compare across teams/plans) |
| POST / GET | `/api/plans/{pid}/sprints/{s_pid}/notes` | Retro (`went_well`/`improve`/`action`) + feedback; `action`/`feedback` convertible once into a task, in the workflow's initial state |
| GET | `/api/plans/{pid}/standup` | Audit-derived last-24h digest; `risks_raised_estate_wide` counts every plan the caller may see |
| POST | `/api/devops/events` | Ingest deploy / incident / recovery |
| GET | `/api/devops/metrics` | DORA-style, derived only from ingested events |
| GET | `/api/devops/releases` | Deploy-event release register |
| GET | `/api/engineering/blocked` | Blocked-task aging |
| GET | `/api/engineering/moscow` | `moscow:<band>` tag convention rollup |
| GET | `/api/engineering/delivery-links` | External-tracker identifiers + untracked list |
| GET | `/api/engineering/milestone-calendar` | Milestone kinds: milestone/demo/release/checkpoint |

Landed 2026-07-20 (§13, "the operational core" + "moderate fits");
migrations `…_000001_engineering` + `…_000002_engineering_moderate`.
Tasks and sprints are operational data — **never** fed to the matcher
(§5 partition rule). The `goals` and `issues` sub-resources (§9.3) and
the `/{pid}/timeline` view (§9.4) remain deferred.

### 9.15 Integrity verification (`src/compliance/`)

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/compliance/records/verify?limit=` | Recomputes each plan's SHA-256 + SHA3-256 digests and a keyed HMAC-SHA256 MAC over the same pre-image; names any row that differs |
| GET | `/api/compliance/audit/verify?limit=` | Recomputes each `audit_logs` row's MAC; names any row whose content was altered |

Landed 2026-07-27/28. `limit` defaults 1000, capped 10 000
(`VERIFY_MAX_LIMIT` — an unbounded scan is a CPU DoS, the SEC-M1
bound-every-input invariant). Both endpoints sit under the blanket
`/api/*` guard (§9.6); as reads, the default policy admits any
authenticated caller. **The digests are unkeyed** (their pre-image
format is published here), so they catch careless modification; **the
MAC is what defends against a deliberate edit**, and is written only
when `PORTFOLIO_INTEGRITY_MAC_KEY` (or `..._KEY_FILE`) is configured —
unset ⇒ rows report `mac_absent`, never a false mismatch. This crate has
**no hash chain** (unlike person/worker/care-pathway/case): a MAC proves
a row's content is unchanged since written, and says nothing about a row
deleted wholesale.

## 10. Persistence

PostgreSQL via sqlx, with no ORM (root spec §8.3b); the migrations are frozen SQL files run by sqlx. `auto_migrate`
on in development. **The migration runner has no `statement_timeout`** (AU-67): `DB_STATEMENT_TIMEOUT_MS`, or a
`statement_timeout` the database sets for the role, does not stop a long migration or the wait for another process's.
Where there was a limit and no `lock_timeout`, it becomes the runner's `lock_timeout` once it holds the migration
lock, so a migration waiting for a busy table still gives up. Other limits (a `lock_timeout` or
`transaction_timeout` set on the database) still apply. The runner's connection is closed afterwards, not pooled
(`tests/migrations.rs`). Tables / migrations:

- `m20220101_000001_plans` — the single plan row table: `id` serial PK,
  `pid` UUID unique, `name` (denormalized from `data.name`), `data`
  JSONB (full `Plan`), a **nullable** `kind` column (the optional
  label), a denormalized `parent_pid` UUID column (from
  `data.parent_ref`, for parent roll-up queries; nullable), `active`
  bool, `deleted_at` timestamptz null.
- `m20220101_000002_audit_logs` — the CRUD audit trail (carries the
  optional `kind` of the affected plan).
- `m20220101_000003_merge_records` — record-merge history + snapshot.
- `m20220101_000004_tasks` / `…_goals` / `…_issues` — operational
  sub-resource tables, each keyed by the parent plan `pid`, with their
  own `pid`, soft-delete, and created/updated timestamps. **Excluded
  from the matcher payload** (goal titles bridge in via `data.goals[]`
  on the parent row).
- `m20220101_000005_entity_links` — the cross-service link write side
  (§9.7), separate from the within-payload `relationships`, per
  cross-service linking
  §4.1.
- `m20260722_000001_capabilities` — the collaboration / automation
  tables: `reviews` (one subject delegated to one expert; partial
  unique index keeps one **live** invitation per subject+reviewer),
  `automations` + `automation_runs` (the rules and the append-only log
  of what each firing did), `scheduled_actions` (the set-and-forget
  queue, claimed atomically so a deadline fires exactly once), and
  `notifications` (the in-app inbox those two write into). **No Smart
  Score table**: the score is derived on read from rows the service
  already stores, so it cannot drift from the evidence it summarizes.
- `bulk_jobs` (deferred, §13) — the shared bulk-job table
  ([`agents/share/bulk-import-export.md`](../../spec/bulk-import-export.md)
  §3, `UNIQUE (entity, kind, idempotency_key)`).
- `review_queue` — duplicate-review items (`Pending` / `Confirmed` /
  `Rejected` / `AutoMerged`, `provenance`) over the plans collection.

## 11. Testing strategy

DB-free tests: `tests/matching.rs` (matcher embedding + JSON round-trip +
kind-agnostic scoring: two plans match on content regardless of their
`kind` labels), the `src/validation.rs` unit tests
(UUID / PM-tool-id / URI identifier shapes, blank goal titles, BCP-47
`in_language` syntax, `parent_ref` UUID shape + containment-cycle
rejection), the `src/auth.rs`
unit tests (mint a real PASETO v4 public token + matching Ed25519 key
in-process, then assert valid → claims and missing / non-bearer / expired /
tampered / empty-verifier → `401`; plus `parse_bool` and `enforce` —
off+no-token → `Ok`, on+public → `Ok`, on+protected+{no/valid/expired/
tampered} → `401`/`Ok`), the `src/merge.rs` unit tests (former-name alias,
scalar fallback, list union, transferred snapshot, `is_self_merge`
equal-pid pin, any-two-plans merge with no kind scoping), the `escape_like`
unit test, the `src/metrics.rs` unit tests (rendered text carries every
plan metric name + `# HELP`/`# TYPE` preamble + content type), and the
derived-view unit tests (timeline ordering, burndown remaining-vs-estimate
from snapshots). Request-level tests (`tests/requests/plans.rs`, axa
testing harness) cover CRUD + match + dedupe + merge over the plans
collection, the `tasks` sub-resource CRUD + Kanban move + the burndown
view (`goals`/`issues` and `/timeline` remain deferred, §13),
unknown-pid `404` on GET / PUT / DELETE (and the merge `404`),
the `409` real-time create duplicate, the kind-agnostic matching
(a plan matches a plan of any/other kind label), the `parent_ref`
containment-cycle `422`, the `?parent=` child roll-up, the audit/event
trail, `whoami` (no token → `401`), blanket enforcement (with
`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=1`
in-test: un-authed `GET /api/plans` → `401`, public
`GET /api-docs/openapi.json` → `200`; `#[serial]`), and OpenAPI/Swagger —
these need Postgres, so they are `#[ignore]`-gated; run with
`cargo test -- --ignored` and a `DB_URL`.

Every integration suite is a module of one test binary, `tests/main.rs`
(`autotests = false`; until 2026-11-17 each `tests/*.rs` was a binary of
its own). CI runs them with cargo-nextest (`.config/nextest.toml`; a process per test, so the process-wide state below
cannot leak between tests): `cargo nextest run --test main` the database-free tests;
`cargo nextest run --profile db --test main --run-ignored only -E 'test(/^requests::/)'` the request suites; and
`... -E 'not test(/^requests::/) and not test(/^load_test::/)'` the rest. The `db` profile holds the whole binary to one
test at a time, because the suites share one database; `cargo test --test main -- --ignored --test-threads=1` is
the libtest equivalent and still works. **A hung test ends (RE-29):** a test still running after 10 minutes (30 s x 20,
120 s x 5 in `db`) is terminated, reported `TIMEOUT` by name, and fails the run; the slowest test seen in CI is 44 s. Every job in
`ci.yml` and `release.yml` also has a `timeout-minutes`, which `scripts/check-job-timeouts.py` (pre-push and the `pins` job) enforces. A test that
sets an environment variable or other process-wide state (the auth
posture, the ABAC policy, the mark scheme, the MAC key, the event
transport, a global `tracing` subscriber: each read once per process)
starts with `axa_test::own_process!();` and so runs alone in a fresh process of
the same executable, which fails unless that process ran and passed
exactly that one test (`axa_test::own_process!`, wrapped in `tests/main.rs`).

## 12. Compliance

Plans are business / operational data (no patient data), so the
default posture is light masking. However, **lead / assignee / member /
person refs are personal data** — leads, assignees, and owners are user
identities — so any read or export that surfaces them is audited, and
data-subject obligations under the applicable law (root `spec/12-compliance.md` §12.2a) apply to those people. The `entity_links`
edges follow the cross-service linking §10
governance for whatever target entity they reference. Honour the family
HIPAA/NHS/GDPR posture for audit and access controls.

## 13. Tasks (live work queue)

- [x] **KC-1: optional Keycloak bearer acceptance; PASETO as a feature
      (2026-09-29).** `paseto` (default) and `keycloak` (off) cargo
      features; `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_*` configuration;
      `request_claims` / `enforce_request`; `tests/keycloak_guard.rs`.
      Verifier side: `authentication-verifier` KC-1.

- [x] **SEC-PPM-1 (M) Record-level ABAC on `list` / `search` /
  `check-duplicates`, matching the single-record `GET /{pid}` path.**
  *(resolved 2026-09-05.)* `agents/share/security.md` invariant 5 states
  masking "is not a single-record-GET feature — it must hold on `list`
  / `search` / `check-duplicates` ... paths too", and `case-service`
  closed exactly this gap for itself as SEC-G2/G3. Portfolio's own
  single-record `get_one` calls `crate::auth::authorize_record` with
  the `caller: MaybeAuthUser` extractor and honours the `mask`
  obligation (§9.6, `controllers/plans.rs`), but `list`, `search`, and
  `check_duplicates` took **no** `caller` parameter at all and never
  called `authorize_record` or the masking helper.
  **Correction to the original framing:** this task as written asked
  for the `mask` **obligation** (`lead_ref`/`owner_org_id`/
  `owner_org_name` redaction) on these three endpoints, mirroring
  `GET /{pid}`. That framing does not fit the code: `PlanRef`/
  `ScoredRef` (the response shapes for `list`/`search`/
  `check-duplicates`) carry only `{pid, name}` /
  `{pid, name, score, confidence, is_match}` — they never held
  `lead_ref`/`owner_org_id`/`owner_org_name` to begin with, so there
  was nothing for a `mask` obligation to redact on them (the same
  family-wide DTO-shape finding care-pathway-service's twin task
  CP-T2 made — checked case-service too, and its analogous
  `CaseRef`/`ScoredRef` are equally thin). The actual, provable gap is
  **authorization filtering**, not field redaction: a caller whose
  direct read a `deny` rule blocks (e.g. a `resource.stage`-gated rule,
  PPM-3) must not still see that plan's pid + name via the collection
  endpoints.
  **Resolution:** a new `readable_refs` helper
  (`src/controllers/plans.rs`) filters `list`/`search` rows through
  `authorize_record` (keyed on each row's own `stage` column, no
  `to_plan()` parse needed), omitting a denied row from the response
  rather than erroring the whole call; `check_duplicates` (which took
  no caller/auth parameter before this change) gained a `MaybeAuthUser`
  extractor and applies the identical per-candidate filter before
  scoring a hit into the response. With
  enforcement explicitly off (development and tests) or no
  configured deny rule, `authorize_record` never denies, so this is a
  no-op — unchanged behaviour for every existing deployment.
  **Acceptance (met):** a DB-gated test
  (`tests/list_search_check_duplicates_authz.rs`) advances one plan
  through gate 0 (`POST /{pid}/gate-reviews`, setting
  `resource.stage = "g0_concept"`) and leaves a second plan ungated; a
  policy denying read on `resource.stage = "g0_concept"` for
  `dept=outsider` proves that caller's `list`, `search`, and
  `check-duplicates` all omit the gated plan (confirmed by a control
  assertion that the direct `GET /{pid}` is itself `403`), while still
  surfacing the ungated plan, and that an unrestricted caller sees both
  everywhere — the omission is scoped to the denied caller/record
  pair, not a blanket regression. Verified green against a real
  Postgres (`scripts/ci-check.sh test-db …`), plus `cargo test --lib`
  (368, unchanged count — the fix needed no new unit test, only the
  new request-level suite), `cargo fmt --check`, and `cargo clippy
  --all-targets -- -D warnings`, all clean.

- [x] **SEC-PPM-2 (S) Audit the oversight bulk-read/export endpoints.**
  `GET /api/auditor/evidence-pack` bundles a period's decisions plus up
  to 2000 audit rows (JSON or CSV) — a bulk export of governance/audit
  content structurally identical to the class `case-service`'s SEC-G1
  ("authorize + audit the governed bulk-links read") and
  `agents/share/bulk-import-export.md` §8 ("Every export is audited")
  both close — but the handler never writes an `audit_logs` row for
  the act of exporting it; it only **reads** the existing audit table
  to build the response — *(verified:
  `grep -n "fn evidence_pack" -A 25 src/controllers/oversight.rs`
  shows a `SELECT`-only query against `audit_logs::Entity`, no
  `audit_logs::ActiveModel`/insert call anywhere in the function or in
  `auditor_trail`, its sibling raw-audit-explorer endpoint)*. Add an
  audit write (actor, `from`/`to` window, `format`) on both
  `evidence_pack` and `auditor_trail`, gating delivery on the write
  succeeding — the same posture `case-service`'s bulk export uses
  (SEC-B8). Three-part change: spec §9.13/§13 +
  `src/controllers/oversight.rs` + a DB-gated request test.
  **Resolution (2026-09-05):** both handlers now take `caller:
  MaybeAuthUser` (already imported in this file, used elsewhere —
  a no-op auth change, it does not enforce anything by itself) and
  call `AuditModel::record(&ctx.db, Uuid::nil(), "oversight_…", 
  caller.actor(), Some(snapshot))` before assembling the response —
  `"oversight_evidence_pack_exported"` (snapshot: `from`/`to`/`format`)
  and `"oversight_auditor_trail_read"` (snapshot: `from`/`to` plus the
  actor/action/entity/limit filters). `entity_pid` is `Uuid::nil()`,
  matching the family convention for an estate-wide action naming no
  single entity (see e.g. care-pathway's/case's `disclosure::
  record_access` calls for a FHIR search). The write is awaited and
  its error propagated via `?` — a real DB error surfaces as `500`
  (`503` `unavailable` with `Retry-After: 5` when the database cannot serve for now, since axa 0.11; **a statement
  past `DB_STATEMENT_TIMEOUT_MS` is cancelled by PostgreSQL (`57014`) and answers `500`, because `axa` maps `57P…` and `08…` to
  `503` and not `57014`: a statement that outran its limit is a fault to see in a `5xx` alert, not a reason to ask a client to
  retry at the same cost, RE-27, `tests/statement_timeout.rs`**)
  before either endpoint constructs a body, so a failed audit write
  never ships alongside a delivered response. `auditor_trail`'s query
  struct carries no `format` (the endpoint always returns JSON), so
  only `evidence_pack`'s snapshot names one, exactly as the endpoint
  itself distinguishes `json`/`csv`. Two new DB-gated tests
  (`tests/requests/oversight.rs`) call each endpoint once and then read
  `GET /api/plans/audit/recent`, asserting the expected `action` is
  present with the expected snapshot fields. **Acceptance:** a DB-gated test proves calling either endpoint writes
  exactly one new `audit_logs` row naming the actor and the requested
  window/format, and that a write failure prevents the response from
  being returned.

- [x] **SEC-PPM-3 (S) Gate the oversight bulk-read endpoints as a
  privileged (`destructive`-tier) read, not just the blanket guard.**
  *(resolved 2026-09-06.)* `evidence_pack`, `auditor_trail`,
  `board_pack`, and `board_investments` relied solely on the coarse
  `/api/*` blanket guard — *(verified: two of the four,
  `evidence_pack`/`auditor_trail`, already took a `caller:
  MaybeAuthUser` parameter for the SEC-PPM-2 audit-actor stamp, but
  none of the four called `authorize_record`; `board_pack`/
  `board_investments` had no `caller` parameter at all.)* Under the
  built-in default ABAC policy every authenticated caller can read
  (`agents/share/authorization-attributes.md` §5), so any signed-in
  caller — not just `svc`/`admin` — could pull the full audit trail /
  board investment register. `case-service` gates its analogous
  bulk-links dump at `Action::Destructive` (SEC-G1: "default policy
  admits only `svc`/`admin`").
  - **Resolved.** A shared `authorize_oversight_read` helper (mirroring
    case-service's `authorize_bulk`) calls `authorize_record(&caller,
    Action::Destructive, …)` and maps a denial to `403`; called as the
    first statement in all four handlers (`board_pack`/
    `board_investments` gained a `caller: MaybeAuthUser` parameter to
    carry it). A no-op when `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH`
    is off, per the family's activation-gate convention.
  - `tests/enforcement.rs`'s existing `enforcement_on_gates_the_real_router`
    (the process-wide activation proof, its own test binary since
    `require_auth`/`policy`/`verifier` are `OnceLock`s) gained new
    assertions: all four oversight paths return `403` for a
    plain-read-tier token and `200` for both an `access=admin` and a
    `svc=true` token, with enforcement on. Verified against a real
    Postgres (`scripts/test-db.sh up` +
    `scripts/ci-check.sh test-db`) — the whole DB-gated suite green,
    including this test.
  - **Acceptance met:** a DB-gated test proves a plain-`read`-tier
    caller gets `403` from all four endpoints while an `access=admin`
    or `svc=true` caller succeeds, with enforcement on. `cargo test
    --lib` 368/368; `cargo clippy --all-targets -- -D warnings` /
    `cargo fmt --check` clean.

- [x] **2026-09-02 — PRO-H12 slice 7 of 7 (the last): OpenTelemetry
  OTLP export.** This crate carried no `src/observability` module at
  all before this change. Added it as a port of case-service's slice 6
  (repo `tasks.md` PRO-H12) — `src/observability.rs` (real OTLP/gRPC
  span + metric export, on by default at `OTLP_ENDPOINT`, disabled by
  setting it to the empty string), `App::init_logger`/`on_shutdown`
  wired in `src/app.rs`, and `observability::trace_mw` layered as the
  outermost middleware in `after_routes` — this crate's **only**
  router-construction surface, confirmed (not assumed) by grepping
  `src/`/`tests/` for a second `Router::new()`/`create_router`: the
  one hit is a unit test for the auth middleware, not an app-level
  router. No `otlp-test-tonic` rename was needed (this crate declares
  no `tonic` dependency of its own), and — unlike care-pathway/case —
  this crate carries no IEC 62304 SOUP register, so no
  `compliance/soup.tsv` bookkeeping was needed either: the simplest of
  the four ports. See
  `agents/share/rust-tracing-opentelemetry-stack.md`
  for the full rollout status. Verified: `cargo fmt --check`, `cargo
  clippy --all-targets -D warnings`, `cargo deny check`, `cargo bench
  --no-run`, and the MSRV check (`cargo +1.96 check --all-targets`)
  all clean; `cargo test --lib` 361/361 (was 353, +8 new
  `src/observability.rs` unit tests); `cargo test --test otlp_export
  --test otlp_middleware` 4/4 (real protobuf crossing a real
  in-process gRPC socket). **This closes PRO-H12**: every entity
  registry in the family now exports real OTLP/gRPC traces and
  metrics.
- [x] **2026-08-21 — FUZZ-2: cargo-fuzz harness for the request-path
  logic.** Three coverage-guided targets over the pure, total code that
  faces the network: `validate_json` (bytes → `serde_json` → `Plan` →
  `validation::problems`), `validate_built` (the validator driven from
  raw bytes, so the fuzzer controls array cardinality directly rather
  than having to learn JSON first), and `merge_plans` (the merge fold over
  two arbitrary payloads). Invariants pinned: never-panic; validation is
  deterministic and its **problem report is bounded** independent of
  payload size (the generalization of SEC-M8, which the unit tests pin
  only for one hand-written payload); merge keeps the survivor's
  `name` and is **absorbing**, so a retried merge cannot inflate
  the record. The sub-crate declares an empty `[workspace]` table
  because this crate is a workspace root, and no `rust-version` because
  cargo-fuzz is nightly-only. Verified: all three build and run clean,
  and the bounded-report assertion was confirmed live by lowering its
  ceiling until it fired.
- [x] **2026-08-21 — SEC-M8b: the `422` report is bounded, not just the
  work.** `validation::problems` reported an over-long array's
  cardinality violation once and then still walked every entry, so a
  payload with ten thousand blank/malformed entries returned ten thousand
  problem strings in one `422` body — a small request buying a large
  response. Thirteen per-entry loops across `problems` and
  `push_size_cap_problems` were involved, which is why the cap is a
  named helper rather than thirteen inline `.take(…)` calls. Every per-entry loop now walks the new `inspected()`
  helper (at most `MAX_ARRAY_LEN` entries, index preserved): the
  cardinality problem already rejects the payload, so inspecting the tail
  decides nothing, and bounding the **report** is the same input-bounding
  rule as bounding the work (SEC-M1). Named rather than inlined so a loop
  added later without it reads as different. Pinned by a test, which was
  confirmed to fail without the cap. Case was the reference
  (repo `tasks.md` SEC-M8/SEC-M8b).
- [x] **2026-08-20 — Search writer held for the process; Criterion
  benchmarks; declared MSRV.** `SearchEngine::index_plan` (and the
  delete/clear paths) built a **new Tantivy `IndexWriter` per call**.
  That allocates the whole 50 MB `WRITER_HEAP_MB` arena and spawns merge
  threads on construction, so every create / update / merge /
  soft-delete paid it synchronously on the request path — ~155 ms per
  indexed document, measured against a fresh index. It was also a
  concurrency hazard: an `IndexWriter` holds the index directory's
  exclusive lock, so taking and releasing it per call left two
  simultaneous writes able to collide on it. The engine now holds one
  `Mutex<IndexWriter>` created in `new()` (~78 ms per document; the
  remainder is the durable `commit()` plus reader `reload()` that
  read-after-write indexing inherently costs — see repo `tasks.md`
  PERF-2 for the open design question). Found by `benches/service_bench.rs`,
  new in the same pass: validation, merge, and search groups over the
  CPU-bound halves of a request, compiled in CI by the new
  `scripts/ci-check.sh bench` stage. `Cargo.toml` also declares
  `rust-version = "1.95"` — the repository's current-stable-minus-three
  floor (`spec/rust-msrv-n-minus-2/index.md`), enforced by
  `scripts/ci-check.sh msrv`.
- [x] **2026-08-05 — Pagination on the five operational sub-resource
  lists (repo tasks.md PG-1, closing the sub-bullet left open on
  2026-08-01).** `automations`, automation runs, the deadline queue,
  delegations (`/api/reviews`), and one inbox (`/api/notifications`)
  now take `?limit=`/`?offset=` and report `X-Total-Count`/`X-Limit`/
  `X-Offset`, exactly like `GET /api/plans` (§9.1, 2026-08-01) — same
  clamp (500), same out-of-bound-offset `400` (10 000), same
  default-reproduces-the-old-cap rule (`LIST_CAP` = 200 stays the
  default page size on all five). The `Page`/`with_page_headers`
  mechanics were promoted out of `controllers/plans.rs` into a new
  `controllers::pagination` module so five more call sites share one
  implementation instead of copying it a fifth and sixth time;
  `controllers/plans.rs` itself now imports from there too (no
  behavioural change, confirmed by its own unchanged pagination test).
  The deadline queue (`GET /api/scheduled-actions`) keeps its
  soonest-first `due_at` order under paging — a page is a contiguous
  slice of that order, not a reshuffled one, pinned by a dedicated
  assertion. *Verified:* 42 DB-gated (2 new: `automation_lists_are_paginated`,
  `collaboration_lists_are_paginated`) + 1 masking + 1 enforcement + 1
  outbox-audit green vs Postgres 18; 205 lib tests; fmt + clippy clean.
  Front-end: see the sibling `project-portfolio-management-ui-with-svelte`
  `spec/index.md` §13 for the consuming-route changes.
- [x] **2026-08-02 — Privacy: field masking + GDPR export (repo
  tasks.md P-4, as P-1/organization; lower sensitivity).** The
  thinnest privacy module of the four in the family, by design: most
  of a `Plan` (`name`, `code`, `goals`, `status`, dates, `identifiers`,
  `tags`, `relationships`, `parent_ref`) is operational content the
  registry and the project-management tooling exist to serve up, not
  personal data. Two things are: `lead_ref` (the plan lead, a
  `person:`/`worker:` `EntityRef` — the most directly personal field on
  a `Plan`, so **dropped entirely** rather than partially shown — a
  partial UUID has no "still recognizable" value when the plan is
  already identified by `name`/`code`) and `owner_org_id` /
  `owner_org_name` (the sponsoring organization — institutional,
  masked to its tail like organization's `telephone`/`email` and
  care-pathway's `provider_name`/`provider_id`). `src/privacy.rs`:
  `mask_plan` + `export_plan`. `GET /{pid}` (previously **unguarded** —
  no caller, no ABAC check at all) now honours the `mask` obligation via
  the existing `auth::authorize_record` + `auth::plan_resource_attrs`
  (PPM-3's `stage` attribute, unchanged); new `GET /{pid}/masked` and
  `GET /{pid}/export` (§9.1). The export is audited via the plain
  `AuditModel::record` (this crate has no HIPAA-style disclosure module,
  unlike case/care-pathway — matching organization's posture instead).
  The end-to-end obligation proof (`tests/masking.rs`) is its own test
  binary from the start, avoiding the `OnceLock`-sharing mistake made
  and fixed in case's P-3.
  *Verified:* 40 DB-gated request-suite + 1 dedicated masking binary +
  1 enforcement + 1 outbox-audit green vs Postgres 18; 205 lib tests;
  fmt + clippy clean.
- [x] **2026-08-02 — Tantivy full-text/fuzzy/phonetic search (repo
  tasks.md S-4).** Transfers the care-pathway/case Tantivy pattern
  (S-2/S-3) whole: `src/search/index.rs` (`PlanIndexSchema`/`PlanIndex`
  — `pid` STORED; `name`/`alternate_names`/`name_phonetic`/
  `identifiers`/`keywords`/`tags`/`goals`/`owner_org_name` TEXT;
  `code`/`owner_org_id`/`kind`/`status`/`active` STRING exact-match) and
  `src/search/mod.rs` (`SearchEngine`: `search_page`, `candidates`).
  Replaces the Postgres `ILIKE` name search (`GET /search?q=`, now
  `?fuzzy=`/`?phonetic=` too, true `X-Total-Count` from Tantivy's
  `Count` collector) and the capped 1000-row `check-duplicates` scan
  (now blocked on up to 200 fuzzy-name/phonetic/exact-identifier
  candidates). Indexing is wired into `streaming.rs`'s `*_and_emit` seam
  (best-effort, after commit); `tasks/search.rs` adds the
  `search_reindex` CLI task plus a boot-time rebuild when the index is empty or not complete (AU-137). Both
  endpoints answer `503` (never silent-empty) when the index is down.
  **`kind` is indexed and filterable on search (`?kind=`) but is
  deliberately never applied to `candidates`** — the embedded matcher's
  own golden rule is that no two plans are excluded from matching by
  kind, and gating dedup by kind would silently reintroduce the
  per-kind collection boundary the data model unification removed (see
  AGENTS.md golden rule 5). `search::tests::candidates_ignore_kind` +
  `kind_filter_narrows_search_but_is_optional` pin both halves of that
  distinction, and a DB-gated test confirms it end to end.
  *Verified:* 38 DB-gated + 1 enforcement + 1 outbox-audit green vs
  Postgres 18; 199 lib tests; fmt + clippy clean.
- [x] **2026-07-22 — Collaboration / automation / prioritization
  capabilities (§9.4a).** Migration `m20260722_000001_capabilities`
  (`reviews`, `automations`, `automation_runs`, `scheduled_actions`,
  `notifications`); four pure rule modules (`collaboration.rs`,
  `automation.rs`, `prioritization.rs`, `lifecycle.rs`) with 56 DB-free
  unit tests; three controllers (`collaboration`, `automation`,
  `prioritization`); the engine fires from `move_task` and from a
  submitted plan review; the optional sweep ticker
  (`PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULER_MINUTES`, default off) in
  `src/scheduler.rs`; OpenAPI + a doc test; six `#[ignore]`d request
  tests. Every mutation audits. **Not built:** email / push transport
  (notifications are in-app only), a `votes` component on the Smart
  Score (a plan does not link back to its originating idea), and
  record-level ABAC on the new endpoints — they sit behind the blanket
  guard only.
- [x] **2026-07-22 — Accept the five new `kind` labels.**
  `parse_kind_label` maps `practice`/`process`/`purpose`/`pathway`/
  `proposal` (and their plurals) to the matcher's new `PlanKind`
  variants; the OpenAPI `Plan.kind` enum and the `kind_target` /
  `collection` validation messages list them. Matching stays
  kind-agnostic. The `Proposal` *label* is unrelated to the
  `proposals` intake resource (§9.4).
- [x] **2026-07-20 — Unify the four "work item" kinds into one recursive
  `plan`.** The former Portfolio / Project / Product / Program
  collections are unified into a **single** matchable entity, the
  **plan**: the type is `Plan` (was `WorkItem`), the table is `plans`
  (was per-kind tables),
  and the DTO is `project_portfolio_management_matcher::Plan` stored as
  JSONB. `kind` becomes `Option<PlanKind>` — an **optional** descriptive
  label that neither gates matching nor fixes a collection; the
  matcher's hard kind gate is **removed** (any two plans may match /
  dedupe / merge). The four REST collections collapse to **one**
  `/api/plans` collection (CRUD + match + check-duplicates + merge +
  audit/events + whoami, and all sub-resources moved under
  `/api/plans/{pid}/…`); `GET /api/plans?parent={pid}` rolls up a plan's
  direct children (was the per-portfolio roll-up), and `GET
  /api/plans/{pid}/schedule` is no longer restricted to a Portfolio-kind
  plan. Containment generalizes from `portfolio_ref` (portfolio→child
  only) to `parent_ref` (any plan may contain any other, a recursive
  tree); the service adds a containment **cycle check** returning `422`.
  The denormalized column is `parent_pid` (was `portfolio_pid`) and the
  `kind` column is nullable. Merge proposals carry an optional
  `kind_target` label (blank = none). Builds and tests green.
- [x] loco boot + the single `plans` table/migration + a shared CRUD
  controller core with `422` validation (blank `name`; UUID / PM-tool-id
  / URI `identifiers` shapes; blank goal titles; BCP-47 `in_language`
  syntax; `parent_ref` UUID + containment-cycle check — all problems
  reported together) + real-time create duplicate detection (`409`,
  kind-agnostic). Implemented: `controllers/plans.rs` + `validation.rs`
  + `migration/…_000001_plans`.
- [x] **SEC-M1 — input-size caps in `src/validation.rs`** (2026-07-13).
  Bound every scalar text field (`MAX_TEXT_LEN = 1024` characters, not bytes: AU-81), every
  array (`MAX_ARRAY_LEN = 256` entries), and every string entry inside
  an array (`MAX_ITEM_LEN = 512` chars, incl. `goals[i].title` /
  `identifiers[i].value` / `relationships[i].plan_id`) → `422`, before
  store/match, to close the matcher's `O(n·m)` CPU/memory DoS vector
  (amplified by check-duplicates). `kind` is an enum, not capped.
- [x] Matching — embed `project-portfolio-management-matcher`
  (`MatchingEngine::new( MatchConfig::default())`); `POST /match`, `POST
  /check-duplicates` (blocked on the Tantivy index since 2026-08-02, §9.2).
  Matching is **kind-agnostic** — no kind gate, so any
  two plans may match regardless of their optional `kind` labels; covered
  in `tests/matching.rs`.
  - [ ] `POST /deduplicate` (batch scan → review queue) — not wired; no
    `review_queue` table exists yet for this crate.
- [x] Name search — `GET /search?q=` Tantivy full-text/fuzzy/phonetic
  search (§9.1, §13 2026-08-02), replacing the earlier Postgres `ILIKE`.
- [x] Operational sub-resources — `tasks` / `goals` / `issues` tables +
  CRUD controllers, each keyed by the parent plan `pid`, audited,
  emitting scoped events. **`tasks` landed 2026-07-20** (§9.14 —
  `controllers/engineering.rs`, incl. the Kanban `PATCH` move + WIP
  limits + story points).
  - [ ] `goals` / `issues` — not wired (`posts` / `comments` / `members`
    also deferred).
- [x] Derived views — `GET /{pid}/timeline` (Gantt) + `/{pid}/burndown`
  from task estimate/remaining snapshots; pure projection logic + unit
  tests. **`burndown` landed 2026-07-20** (§9.14 — honest, real
  `done_at`-stamps-only derivation, no ideal line).
  - [ ] `/{pid}/timeline` (Gantt) — not wired.
- [x] Record merge — `POST /merge` (union fields, former-name
  alias, soft-delete, `merge_records` history + snapshot, `Replaces`
  link, `Merged` event); merge any two plans (no kind scoping);
  `/merges/recent`; pure `src/merge.rs`. Implemented and tested.
- [x] Event streaming + audit log on CRUD (plan + sub-resources) —
  `audit_logs` table + a row per write, in the write's own transaction
  (root NFR-6, AU-13); in-memory event stream; `/audit/recent`, `/{pid}/audit`, `/events/recent`. **Phase 1**
  of the durable event bus (canonical versioned `Envelope` +
  `EventPublisher` seam + `InMemoryPublisher` ring buffer; frozen
  `EventView` projection); Phase 2 (transactional outbox) + Phase 3
  (relay + retention) are landed below; the Fluvio broker sink is the
  remaining infra-gated follow-up, designed in
  `agents/share/event-bus.md`. -
  [x] **Durable event bus — Phase 3 (relay + retention).**
  `src/relay.rs`: the `EventSink` trait (the bus seam), a working
  no-broker **`LoggingSink`** default, `drain_once` (`unpublished` →
  `sink.send` → `mark_published`, at-least-once, per-pid order preserved
  on a send failure), and `purge_published` (retention — **enforced**:
  deletes `published_at < now() - INTERVAL '<n> days'`). A background
  loop (`relay::spawn`, started in `App::after_routes`) ticks every
  `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY_INTERVAL_SECS` (default 5,
  floored at 1) and purges every N ticks using
  `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RETENTION_DAYS` (default 7) —
  **gated by `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT=outbox` AND
  `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_RELAY`** (truthy
  `1`/`true`/`yes`/`on`), so it is a no-op by default. Tests: DB-free
  `LoggingSink`/capturing-sink send + config defaults; the drain/ack
  seams (`unpublished`/`mark_published`) are DB-gated via the outbox
  suite.
- [x] **Durable event bus on `axa-outbox` (2026-11-07).** The outbox
  is `axa_outbox`, written with `axa::outbox::write` (sqlx; `write_seaorm` until SQ-1) on the
  handler's transaction (`models::event_outbox::write`), and the relay is
  `axa::outbox::Outbox::run` with the `EventSink` as its publisher, so the
  claim (`FOR UPDATE SKIP LOCKED`), per-record order, recovery of a dead
  relay's claims, retry with a doubling wait, `failed` after ten attempts
  and the sweep of sent rows are the crate's. `drain_once`,
  `purge_published` and the `event_outbox` entity are gone. Every sink
  error counts as an outage; `FluvioSink` now waits for the broker's
  acknowledgement. Tests: `requests::event_outbox` (atomic write,
  rollback, the relay holding rows while the sink is down, then
  sending each once, in order, a row out of attempts kept as `failed`,
  and a dead relay's claim taken back and sent, or left `failed` as
  abandoned when it had no attempts left), `outbox_audit`,
  `webhook_redelivery`.
- [x] **A misspelt event transport is refused (AU-266, 2027-01-01).**
  `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT` is `memory` or `outbox`
  (any case); any other word stops start-up and names the setting, where it
  read as `memory` and turned off durable events and webhooks. A server that
  starts with the relay switch on or webhook targets set under `memory` logs
  an `error` that neither will run; under `outbox` with targets set and the
  relay switch off it logs a `warn` that this process sends no webhook, as
  another may. Tests: `settings::tests`, `relay::tests`.
- [x] **The outbox in `/metrics.prom` (2026-11-09).** While the relay
  runs it reads `axa::outbox::Outbox::stats` every 30 seconds and sets
  `ppm_event_outbox_rows{status}` (`pending`, `claimed`, `held`, `failed`, `tampered`),
  `ppm_event_outbox_oldest_owed_seconds` and
  `ppm_event_outbox_last_refresh_timestamp_seconds`. With no relay the
  family is absent, never a `0` nobody measured. Alert on `failed` above
  zero, on the oldest owed row growing, and on the refresh going stale.
  Counts only, as every scraper can read them. Tests: `metrics` (absent until
  published, then the three series) and `requests::event_outbox` (a
  running relay publishes a `failed` row's count).
- [x] **A relay that is not running is seen (AU-268, 2027-01-01).** Where
  a relay is to start, `ppm_event_relay_running` is `0` until it has its
  outbox and its sink and `1` once it relays; it is `0` too where the relay
  would not start (a Fluvio endpoint in a build without `fluvio`, or refused
  TLS settings), and absent where no relay is to start. A relay that refuses
  the outbox's schema therefore stays at `0`; only the relay refuses it, and
  readiness does not change. `PpmEventRelayNotRunning` alerts per process
  after 5 minutes at `0`. Tests: `metrics`, `tests/migrations.rs` (the older
  guards, then the migrations), `alerts.test.yml`.
- [x] **`task outbox_retry_failed` (2026-11-09).** Lists the outbox's
  `failed` events (count, and the first 50 with topic, kind, attempts and
  the last attempt's code) and changes nothing, unless `apply:true` with
  `by:<who>` and `reason:<code>`, which releases every one
  (`axa::outbox::release`) in one transaction, each kept in the record as
  a `released` attempt naming who and why. `apply:true` without both is
  refused, as is any other argument. Decided for production in the task
  census. Tests: `tasks::outbox_retry_failed` (the arguments) and
  `requests::event_outbox` (a dry run lists a failed event and leaves it;
  applied, it is released on record and sent once).
- [x] **`task outbox_erase` (2026-12-11, OA-10).** Lists one record's
  (`key:<pid>`) outbox events with a string value in the payload that holds
  `text:<words>` (at least three characters, exactly as written; keys are not
  searched) and changes nothing, unless `apply:true` with `by:<who>` and
  `reason:<code>`, which blanks each payload (`axa::outbox::erase`) in one
  transaction, each kept in the record as an `erased` attempt naming who
  and why, with one `outbox_erased` audit row naming the events (never the
  text). Sealed payloads are counted, not
  searched. For withdrawing text that should never have been typed
  (`operations/free-text.md`); decided for production in the task census.
  Tests: `tasks::outbox_erase` (the arguments) and `requests::event_outbox`
  (a dry run lists and leaves; applied, only the events holding the text are
  blank, on record, and another record's events are kept).
- [x] **The outbox is a record: `axa` 0.9 (2026-11-09).** `axa-outbox`
  0.2 keeps every event, its payload and every attempt, only ever inserted
  (`axa_outbox_events`, `axa_outbox_payloads`, `axa_outbox_attempts`);
  the sweep of sent rows is gone, and `EVENT_RETENTION_DAYS` does nothing
  (the relay warns when it is set). Owner decision: keep every event,
  payloads included, with no end date. Migration 109 makes the tables and
  imports `axa_outbox`; it cannot be rolled back. The relay passes
  `decide::deliver_all` and `record::nothing`, so it applies no policy and
  writes no audit row of its own; a sink error is kept on the attempt only
  as the code `sink_unavailable`, its text logged. `/events/recent` and
  webhook redelivery read the record; a redelivery of an erased payload is
  `422`. `/metrics.prom` adds `held` and `tampered` to
  `ppm_event_outbox_rows`. `db truncate` drops and remakes the event record, as it
  refuses `DELETE`, and deletes the audit record only in a transaction carrying
  the audit guard's retention authorization. `axa-idempotency` 0.2 holds a lost run's key for its
  whole day (NFR-7); `axa-worker` 0.2 makes `axa_job_acts` when the queue
  connects. Tests: `requests::event_outbox` (each state reached as a relay
  reaches it: delivered, failed by a hung publish, released with who and
  why, a dead relay's claim lost and resent or abandoned),
  `outbox_audit`, `webhook_redelivery`, `personal_data_inventory`.
- [x] **Durable event bus — Phase 3, `FluvioSink` (BUS-3, following
  BUS-1's case-service reference).** *(done 2026-08-03)* The real-broker
  `impl EventSink`, behind this crate's own `fluvio` Cargo feature (off
  by default — the dependency tree and boot behaviour of a default build
  are unchanged). One producer per topic
  (`fluvio::Fluvio::connect_with_config` + `topic_producer`, held for
  the sink's lifetime), partitioned by record `pid` per §7. Config:
  `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT` (the broker's SC
  address; unset ⇒ `LoggingSink`, unchanged default behaviour) and
  `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TOPIC` (default `mxi.plan.events`
  — the `plan` streaming-entity token, per `src/streaming.rs::ENTITY`,
  not the `portfolio` token `src/auth.rs` uses for ABAC action naming).
  **No silent fallback**: an endpoint configured **without** the
  `fluvio` feature refuses to start the relay at all (logged at
  `error`), rather than a `LoggingSink` masquerade that would mark
  outbox rows `published_at` without ever reaching the broker the
  operator asked for — the same shape as the family's artifact-store "no
  fallback on an explicit backend choice" rule
  (`agents/share/bulk-import-export.md` §12). The initial connection
  retries indefinitely rather than falling back, for the same reason.
  `compose.fluvio.yaml` + `Containerfile.fluvio-cli` provision a local
  SC+SPU broker (`PPM_FLUVIO_IMAGE`, no Docker Hub default,
  `mxi-project-portfolio-management-fluvio-*` container names) for opt-in manual runs; **not** wired into any
  automated CI stage. Tests: `cargo build`/`clippy --all-targets -D
  warnings`/`fmt --check` clean under both default features and
  `--features fluvio` (the real `fluvio` 0.50 API compiling is the
  actual verification of correct usage); `tests/fluvio_relay.rs` is a
  `#![cfg(feature = "fluvio")]`-gated, `#[ignore]`d round-trip (enqueue →
  `FluvioSink` → `drain_once` → assert `published_at`) with its run
  command documented inline — it needs a live broker, which no automated
  run in this repo stands up, so it is verified by compiling under the
  feature, not by an actual execution (same posture as person's
  `s3_round_trip_against_a_live_endpoint`, BLK-4, and case's
  `fluvio_relay_publishes_an_outbox_row_to_a_real_topic`, BUS-1). This
  crate has no `compliance/soup.tsv` (unlike case), so no SOUP register
  update was needed. BUS-2 (link-graph Fluvio consumer) and the
  remaining BUS-3 legs (rolling `FluvioSink` to the other entity
  services) remain.
  (`agents/share/event-bus.md` §5,
  §7, §8).
- [ ] Cross-service links — `m20220101_000005_entity_links` migration +
  `POST`/`GET`/`DELETE /api/plans/{pid}/links`; emit `linked` /
  `unlinked`; optimistic write (no cross-service call); never a matcher
  signal. Contract:
  `agents/share/cross-service-linking.md`.
- [x] OpenAPI/Swagger — `src/openapi.rs` (utoipa) served at
  `/api-docs/openapi.json` + `/swagger-ui` by `controllers/docs.rs`
  (covers the full surface, incl. the PPM phases / insights / oversight
  / engineering tags — not just the plans collection).
- [x] Prometheus metrics — `GET /metrics.prom` (root path, `text/plain;
  version=0.0.4`); process-wide `OnceLock` registry in `src/metrics.rs`
  (plan CRUD/merge counters + `http_requests_total`); public under
  blanket auth enforcement.
- [x] Offline PASETO v4 public verification (`authentication-verifier`);
  `src/auth.rs` per
  `agents/share/authentication-sessions.md`
  (supersedes the RS256-JWT model). `src/auth.rs` embeds
  `authentication-verifier` (a PASETO v4.public verifier); offline
  Ed25519 verification via a process-wide `Verifier` (env-configured
  keys/issuer/audience); `AuthUser`/`MaybeAuthUser` extractors;
  `/whoami` protected; audit `actor` from the token.
- [x] Blanket `/api/*` enforcement — `auth::enforce(require_auth, path,
  headers, verifier)` + an `after_routes` layer, gated per-request by
  `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH`. Wired and tested; **on by
  default** since 2026-10-09 (HD-3; it was off under the family's
  activation-gate convention) — a deployment opts OUT explicitly, and
  production refuses to. Public paths stay open. Family contract: `agents/share/jwt-enforcement.md`. -
  [x] paseto-keys-over-HTTP fetch at boot — done 2026-07-04.
  `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL` set (non-blank) ⇒
  `auth::init` (called from `App::after_routes`, before serving) fetches
  the published key set once via `Verifier::from_paseto_keys_url`
  (verifier `fetch` feature); success ⇒ fetched key set wins over
  `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS` (`tracing::info!`), failure
  ⇒ `tracing::warn!` + fall back to the env path (the service always
  boots); unset/blank ⇒ prior behaviour unchanged. No refresh loop
  (rotation-triggered refetch → §16). Tests: a `#[tokio::test]` local
  ephemeral-port HTTP listener proves the fetch-built verifier accepts a
  token signed by the served key, and a fast-failing URL
  (`http://127.0.0.1:1/`) proves fallback without panic.
- [x] Privacy — masking of lead / assignee / person refs on read +
  export; GDPR obligations for those people. **Done 2026-08-02** — see
  the dated entry near the top of this section (`src/privacy.rs`,
  `GET /{pid}/masked`, `GET /{pid}/export`).
- [x] **Integrity verification (2026-07-27/28) — not previously tracked
  here.** `src/compliance/` (`mac.rs` binding the shared `integrity-mac`
  crate, `record_integrity.rs` over `plans`, `audit_integrity.rs` over
  `audit_logs`); `GET /api/compliance/records/verify` and
  `GET /api/compliance/audit/verify` (§9.15). Default off without
  `PORTFOLIO_INTEGRITY_MAC_KEY[_FILE]` (rows report `mac_absent`, never
  a false mismatch). No hash chain (unlike person/worker/care-pathway/
  case) — a MAC proves content integrity, not non-deletion.
  **Every write of a covered field writes the integrity values with it**
  (AU-3, 2026-12-04): gate approval changes `stage` and phase change
  rewrites `data`, each from the row locked in its transaction, and only
  `src/models/plans.rs` holds an `UPDATE plans` statement (a census of that
  text in `src/`). Writers that start from an earlier read can still leave
  them stale (AU-2). Phase change checks the
  move again under that lock. Rows left stale before this are still
  reported as mismatched; nothing rewrites them. This landed
  alongside the same-day integrity rollout across every remaining entity
  service but had no `spec/13`/`spec/14`/`AGENTS.md` entry until this
  pass.
- [ ] Bulk import/export — `bulk_jobs` migration + the five endpoints on
  the plans collection (§9.8); `bg_pg` worker draining `queued → running
  → completed | completed_with_errors
  | failed`; JSONL/CSV/Parquet codecs (CSV JSON-in-cell flattening;
  Parquet export-only, feature-gated); per-row pipeline reusing
  `src/validation.rs` + the matcher + the review queue (upsert by
  external PM id / owner-scoped `code` / `pid`; keyless → dedupe →
  review, `provenance = import`, kind-agnostic); per-row error report;
  export masking + audit (lead/person refs personal data). Uniform
  contract:
  [`agents/share/bulk-import-export.md`](../../spec/bulk-import-export.md).
- [ ] Collaboration sub-resources (deferred) — `posts` / `comments` /
  `members` tables + CRUD, mirroring the plan template's collaboration
  tier, if/when prioritized.
- [x] Tantivy full-text/fuzzy/phonetic search over the JSONB payload
  (§13 2026-08-02).
- [x] **Fix: fresh-Postgres `db migrate` failed in the `event_outbox`
  migration (2026-07-18).** The loco `create_table` helper pluralizes
  table names (`cruet::to_plural`: `event_outbox` → `event_outboxes`),
  so the migration's own index DDL (`ON event_outbox`) failed and
  rolled the whole fresh migrate back — no tables were ever created.
  The migration is now explicit SQL creating exactly `event_outbox`
  (matching the `event_outbox` row struct), `IF NOT EXISTS`-guarded; same
  migration name (the old form could never have applied anywhere).
  Found and fixed family-wide from the patient-flow implementation
  round; verified by a live fresh-database migrate. Every other table
  this crate creates via the helper is already plural (no-op).
- [x] **T-PPM-A — Governance core (PPM-1/3/10/12; spec
  `../spec/15-roadmap.md`), delivered 2026-07-18.** Migration
  `…_000005_governance` (`proposals`, `gate_reviews`, `risks`,
  `budget_lines`, + operational `plans.stage`); pure rules in
  `src/governance.rs` (proposal pipeline state machine, strictly
  ordered g0–g5 gates, 1–5×1–5 risk exposure, ISO-4217 shape,
  overflow-safe minor-unit money — all DB-free unit-tested);
  `controllers/governance.rs` (intake pipeline
  draft→submitted→in_review→approved/rejected→promoted with the
  promote step minting the plan via `create_and_emit` and
  `provenance=intake` audit; matcher-backed duplicate-demand check
  over live plans + sibling proposals; gate reviews advancing
  `stage`; risks with exposure-ranked list + escalate; budget lines
  with per-currency planned/actual/variance and accumulate-actual;
  the per-plan `/governance` summary). Record-level ABAC:
  `auth::plan_resource_attrs` exposes `resource.stage` and
  `auth::authorize_record` gates plan `PUT` + gate-review
  `POST`, so gate-locking is policy. OpenAPI `governance` tag; every
  mutation audited. Tests: 4 pure-rule unit tests + 5 DB-gated
  request tests (`tests/requests/governance.rs`), all green vs
  Postgres 18. Events for governance mutations ride the audit trail
  only for now — envelope kinds for them arrive with the Phase-B
  dashboard work.
- [x] **T-PPM-B — Visibility (PPM-6/7/8/9; spec
  `../spec/15-roadmap.md`), delivered 2026-07-18.** Migration
  `…_000006_visibility` (`plan_dependencies`, `milestones`,
  `allocations`, `report_definitions`); pure rules in
  `src/visibility.rs` (flexible-date parsing `YYYY[-MM[-DD]]`,
  DFS cycle detection, finish-start violation checks with lag (the
  longest-chain critical path it also held was removed by AU-265:
  the marks now come from `src/cpm.rs`), the documented RAG
  heuristic, window-overlap capacity sums, RFC-4180 CSV escaping —
  7 DB-free unit tests); `controllers/visibility/` (dependencies
  with self/duplicate/cycle refusal; `GET
  /plans/{pid}/schedule` with violations + critical path +
  undated members; milestones with overdue flags; allocations +
  `GET /capacity` per-person rollup flagging > 100 %; saved reports
  run synchronously as JSON or CSV, row cap 1000; the
  ETag-conditional `GET /at-a-glance` dashboard with per-kind
  RAG / stage rollups and site tiles). 5 DB-gated request tests,
  green vs Postgres 18. Scheduled/artifact report runs await the
  family bulk machinery (roadmap).
- [x] **T-PPM-C — Strategy (PPM-2/4/5/11; spec
  `../spec/15-roadmap.md`), delivered 2026-07-18.** Migration
  `…_000007_strategy` (`ideas`, `scenarios`, `objectives`,
  `objective_links`, `benefits`); pure rules in `src/strategy.rs`
  (scenario evaluation over prepared member facts — per-currency
  saturating sums, cap + must-include violations; ROI in basis
  points with the zero-cost guard; OKR weight bounds — 3 DB-free
  unit tests); `controllers/strategy.rs` (the idea funnel:
  capture / vote / dismiss / convert-to-draft-proposal with
  `provenance=idea`; scenarios evaluated over live budgets, risks,
  and alignment with **infeasible commits refused** and the
  evaluation snapshot audited on commit; the OKR registry with
  weighted per-pair-upserting plan mappings and per-kind
  alignment rollups; benefits with financial minor-unit targets or
  non-financial notes, accumulate-realize, and per-currency ROI
  against recorded budget actuals). 4 DB-gated request tests, green
  vs Postgres 18. The full PPM catalogue (Phases A+B+C) is now
  delivered service-side.
- [x] **2026-07-19 — Executive insight areas (CEO / CFO / CTO).**
  Seven read-only derived views over existing tables (no new
  migrations), each ETag-conditional with `as_of` (mirroring
  `/at-a-glance`): `GET /api/executive/health` (per-portfolio RAG
  briefing — worst-member status, overdue milestones, escalated risks,
  exposure, overrun currencies, staleness), `GET
  /api/executive/decisions` (gate reviews + scenario commits + decided
  proposals + merges, newest first), `GET /api/executive/benefits`
  (per-portfolio per-currency target vs realized; ratio only with a
  positive target), `GET /api/financials/variance` (minor-unit
  variance by kind / category / portfolio, one row per currency,
  no FX), `GET /api/financials/exposure` (per-currency estate totals,
  deliberately no cross-currency sum), `GET
  /api/technology/dependency-risk` (top fan-out, cross-portfolio
  edges, RAG-red-predecessor edges), `GET /api/technology/radar`
  (tag convention `tech:<name>[:<ring>]`, majority ring vote, cautious
  tie-break). Pure derivations in `src/insights.rs` (unit-tested);
  controller `src/controllers/insights.rs`; OpenAPI paths added.
  **Acceptance:** insights unit tests + the seeded seven-view request
  round-trip (incl. ETag 304 replay) green — full `--ignored` suite
  24/24 vs Postgres 18; clippy pedantic clean. Front-end `/executive`,
  `/financials`, `/technology` consume the views.
- [x] **2026-07-19 — Executive moderate fits.** Five follow-ups to the
  insight areas, one migration (`m20260719_000002_insight_columns`, all
  columns nullable so existing rows keep their behaviour):
  **stage-gated funding tranches** — `budget_lines.gate` +
  `released_at`; a gated line is HELD (actuals `422`) until the plan's
  stage reaches the gate and `POST
  /{plans}/{pid}/budget-lines/{line_pid}/release` succeeds
  (`rules::gate_reached`, fail-closed; audit `budget_line_released`;
  `financials/exposure` reports `held_minor` per currency);
  **technical-debt register** — `risks.category`
  (`delivery`/`tech_debt`/`compliance`/`security`/`other`, validated;
  absent reads `delivery`) + `GET /api/technology/debt`
  (exposure-sorted register); **delivery-flow metrics** —
  `milestones.done_at` stamped on complete + `GET /api/technology/flow`
  (throughput/month, median lead time in calendar days; pre-stamp completions counted
  but never timed); **strategic-alignment coverage** — `GET
  /api/executive/alignment` (per-kind aligned/unaligned via
  `objective_links`, unaligned spend per currency, plans ranked by
  largest single-currency planned — disclosed heuristic, currencies
  never summed); **scenario comparison** — `GET
  /api/scenarios/compare?a=&b=` (two live evaluations side-by-side,
  per-currency deltas b−a, exposure/alignment deltas). The capex/opex
  split needed no work: `BUDGET_CATEGORIES` is already the closed
  `{capex, opex}` set and `financials/variance` already rolls up
  by category. **Acceptance:** `gate_reached` unit pins; the seeded
  moderate-fits request round-trip (held→release→actual lifecycle,
  held_minor drop, debt filter, flow timing, alignment flip, compare
  deltas) green — full `--ignored` suite 25/25 vs Postgres 18; clippy
  pedantic clean; FE svelte-check 0, vitest 45, Playwright 12.
- [x] **2026-07-19/20 — Oversight areas (board / auditor / compliance /
  CRO / CISO / regulator).** Thirteen endpoints in
  `controllers/oversight.rs`, one new table
  (`m20260719_000003_insight_snapshots`): `GET /api/board/pack`
  (period-scoped decisions / realizations / completions / releases +
  as-of-now health), `GET /api/board/investments`, `POST
  /api/board/snapshots` + `GET /api/board/trends` (stored estate
  snapshots only — no interpolated history; optional env-gated ticker
  `PROJECT_PORTFOLIO_MANAGEMENT_SNAPSHOT_HOURS`, default off), `GET
  /api/auditor/trail` (filterable explorer + integrity stats; rows in the order
  written, by `id`, as the evidence pack and the stand-up read are: `created_at` is
  the recording instance's clock, shown and filtered on but not sorted by, RE-33), `GET
  /api/auditor/findings` (segregation-of-duties over recorded audit
  actors only — never cross-identifier-space), `GET
  /api/auditor/evidence-pack` (JSON/CSV, capped 2000), `GET
  /api/compliance/{register,findings}` (category register +
  rule-disclosed conformance checks), `GET /api/risk/heatmap`
  (probability×impact cells, posture, 25%-disclosed concentration,
  hygiene, declared appetite via
  `PROJECT_PORTFOLIO_MANAGEMENT_RISK_APPETITE` or an honest absence),
  `GET /api/security/register` (+ the disclosed
  no-security-risk-at-late-stage heuristic), `GET
  /api/regulator/extract` (deliberately coarse; honours the ABAC
  `mask` obligation by withholding names). Persona gating = ABAC
  policy configuration (`dept=board|audit|…`), not new code.
  **Acceptance:** heatmap/appetite unit pins; the seeded oversight
  request round-trip green — full `--ignored` suite 26/26 vs Postgres
  18; clippy pedantic clean; FE `/board` `/auditor` `/compliance`
  `/risk` `/security` `/regulator` pages with svelte-check 0, vitest
  45, Playwright 18.
- [x] **2026-07-20 — Engineering-team features (the §13 operational
  core).** Migration `m20260720_000001_engineering` (`tasks` +
  `sprints` tables, `milestones.kind`): the **tasks** sub-resource
  (CRUD + the PATCH board move; `status_changed_at` stamped per move,
  first entry into `done` stamps `done_at` and keeps it; PUT refuses
  status changes so flow stamps stay true; statuses
  todo/in_progress/in_review/done/blocked; `task_created`/`task_moved`
  audits with from→to snapshots), **sprints** (time-boxed;
  `ends_on >= starts_on`) + the honest **burndown**
  (`GET .../burndown?sprint=` — remaining per day from real `done_at`
  stamps only, derivation served, no ideal line), the **standup
  digest** (`GET .../standup` — audit-derived last-24h), and the
  estate views `GET /api/engineering/{blocked,moscow,delivery-links,
  milestone-calendar}` (blocked aging; `moscow:<band>` tag convention
  with untagged counted never guessed; external-tracker identifiers +
  untracked list; milestone kinds milestone/demo/release/checkpoint).
  Tasks/sprints are operational data — never fed to the matcher (the
  §5 partition rule). Timeline view and issues/goals tables remain
  deferred. **Acceptance:** pure burndown/MoSCoW unit pins; the seeded
  engineering request round-trip green first run — full `--ignored`
  suite 27/27 vs Postgres 18; clippy pedantic clean; FE board page
  (drag-to-move Kanban + burndown + standup), `/calendar`,
  `/engineering` with svelte-check 0, vitest 45, Playwright 21.
- [x] **2026-07-20 — Engineering moderate fits.** Migration
  `m20260720_000002_engineering_moderate`: **story points** on tasks
  (0–100, validated; team-local) + `GET .../velocity` (per-sprint done
  counts + point sums from real `done_at` stamps; the served note says
  never to compare across teams/plans); **WIP limits** via
  `PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMITS` JSON (per-status caps per
  plan board; a move into a full capped column is `422`; unset ⇒ no
  caps, fail-open by design and disclosed; moves on one plan's board take turns, and the task and the column are
  read under that lock, so a move whose task meanwhile took a third status is `409`, and one whose task left the plan
  or was removed is `404` (AU-21, 2026-12-05)); **sprint notes** (retro +
  RAD feedback log: `went_well` / `improve` / `action` / `feedback`,
  with `action`/`feedback` convertible once into a task, which
  starts in the initial state of the task workflow in force (stamped done if that state is a done one), its opening
  transition committed with it (AU-256) —
  `sprint_note_converted` audit); **`DevOps` event ingest** (`POST
  /api/devops/events`: deploy requires environment, recovery must
  reference its incident, incidents may declare `caused_by_deploy_pid`)
  + `GET /api/devops/metrics` (DORA-style, **derived only from
  ingested events**: deploys per month/environment, incidents, MTTR
  over linked incident→recovery pairs with unresolved counted never
  timed, change-failure over declared-cause incidents only) + `GET
  /api/devops/releases` (the deploy-event release register).
  **Acceptance:** WIP-limit parse pins; the seeded moderate round-trip
  + the env-gated WIP-limit request test green — full `--ignored`
  suite 29/29 vs Postgres 18; clippy pedantic clean; FE board gains
  points/velocity/retro-notes, `/engineering` gains the `DevOps`
  metrics + releases; svelte-check 0, vitest 45, Playwright 21.

- [x] **Doc drift: stale MSRV 1.95 / N-3 reference (2026-09-06).** An
  earlier entry above said `rust-version = "1.95"` and "current stable
  minus three," matching the repository's MSRV policy at the time it
  was written (even though it already linked to
  `spec/rust-msrv-n-minus-2/index.md`, an inconsistency in the entry
  itself). The policy has since tightened to **N-2**, and `Cargo.toml`
  already declares `rust-version = "1.96"` — the entry above is left
  as-written (it is a dated record of what was true then) rather than
  edited to claim a value it never actually set; this entry is the
  correction, matching the pattern already used for `CHANGELOG.md`'s
  equivalent fix. No behaviour change; `Cargo.toml`, `ci/msrv.txt`, and
  `scripts/ci-check.sh msrv` all already agreed on 1.96 before this
  entry — only the prose here was stale.

## 14. Implementation status

**Implemented (MVP v0.1.0 + PPM Phases A/B/C; see §13 for the
delivered-task detail).** The crate builds and tests green: one REST
collection (`/api/plans`) over one `plans` table with a nullable `kind`
label and a `parent_pid` containment column — CRUD + Tantivy full-text/
fuzzy/phonetic search (`kind` is a search filter, never a matching gate) +
kind-agnostic matching (embedded matcher, no kind gate) + real-time
create duplicate detection + record merge + payload validation (`422`,
incl. `parent_ref` containment-cycle check) + audit log +
durable-outbox events (Phase 2 outbox + Phase 3 relay/retention,
default-off via `PROJECT_PORTFOLIO_MANAGEMENT_EVENT_TRANSPORT=memory`)
+ offline PASETO v4.public verification with the blanket ABAC guard
(on by default; opt out via `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH=false`) + OpenAPI
/ Swagger + Prometheus, plus the three PPM phases (Governance:
proposals / gate reviews / risks / budget lines; Visibility:
dependencies / schedule / milestones / allocations / capacity / reports
/ at-a-glance; Strategy: ideas / scenarios / objectives / benefits) and
the engineering core (tasks / sprints / burndown / standup / DevOps),
plus the executive insight areas (§9.12), the oversight areas — board /
auditor / compliance-register / risk-heatmap / security / regulator
(§9.13) — collaboration / automation / prioritization (§9.4a), field
masking + audited GDPR export wired to the ABAC `mask` obligation
(§13, 2026-08-02), and row-level integrity verification (§9.15,
2026-07-27/28, default off without a configured MAC key).
Still open (§13): the remaining operational sub-resources (goals /
issues) + the derived timeline view, `deduplicate` + review
queue, cross-service `entity_links`, bulk import/export,
and the collaboration sub-resources, gRPC. The durable event bus's
`FluvioSink` real-broker sink landed 2026-08-03 (BUS-3, following
BUS-1's case-service reference; feature-gated, off by default). The
canonical `Plan` domain model is owned by the
[portfolio entity spec §5](../../spec/index.md); this crate spec
references it.

## 15. Roadmap

`0.1.0` (unreleased) target: the CRUD + matching MVP over the single
plans collection, then `ILIKE` search (since replaced by Tantivy,
2026-08-02) + audit + in-memory streaming, then
the operational sub-resources (goals / tasks / issues) + derived views +
record merge + cross-service links + OpenAPI/Swagger + Prometheus +
offline PASETO v4 public verification + blanket `/api/*` enforcement (auth
source of truth, superseding the RS256-JWT model:
`agents/share/authentication-sessions.md`),
then field masking + audited GDPR export wired to the ABAC `mask`
obligation (2026-08-02; §13).
Next (deferred, §13):
front-end merge action, bulk import/export, the `posts` / `comments` /
`members` collaboration sub-resources, gRPC. (Done since: the durable
event bus's Phase 2 outbox + Phase 3 relay/retention, then its
`FluvioSink` real-broker sink (BUS-3, following BUS-1's case-service
reference, 2026-08-03); the
paseto-keys-over-HTTP fetch at boot, 2026-07-04 —
`PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL`, fetched key set wins, env fallback.)

## 16. Open questions

- ~~Normalize goals / tasks into a search index once Tantivy lands, or
  keep ILIKE-on-name only?~~ RESOLVED (2026-08-02): landed — goal titles
  are indexed (§13); tasks are not (a plan's tasks are operational detail,
  not identity signal, and are not part of the matcher payload either).
- Should `deduplicate` auto-merge above `auto_merge_threshold`, or always
  route to the review queue?
- Burndown snapshot cadence — on every task write, or a periodic `bg_pg`
  snapshot job?
- Should a plan's child roll-up be served only as `GET /api/plans?parent={pid}`
  (its direct children by `parent_pid`), or additionally as a recursive
  descendant walk (`…/{pid}/descendants`) once traversal-depth limits are
  fixed?
- Key-set refresh: the boot-time paseto-keys fetch is once-only — add a
  rotation-triggered refetch (e.g. on `UnknownKid`) or a periodic
  refresh loop?

## 17. References

- The [portfolio entity spec](../../spec/index.md) (canonical model §5);
  the [project-portfolio-management-matcher spec](../../project-portfolio-management-matcher-with-rust/spec/index.md);
  Axum and axa; cross-service linking;
  [bulk import/export](../../spec/bulk-import-export.md);
  event bus.

## 18. Change control

Update this spec with any behavioural change; bump `CHANGELOG.md`. When
the integration contract changes, also update the
[portfolio entity spec](../../spec/index.md).

## Working time (WW-1.4)

Planned hours (`GET /api/resource-plan/hours`) are a committed allocation's percent of a working day on each working
day of the window. Which days work is the plan's own calendar (`PUT /api/plans/{pid}/calendar`: weekday mask and
holidays); a plan with none uses the deployment's `PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_WORKING_WEEK` (default
`1111100`, Monday first). The day's length is the plan's own `POST /api/working-time` `minutes_per_day`
(`scope_ref` `plan:<pid>`), else the organization's (no `scope_ref`), else
`PROJECT_PORTFOLIO_MANAGEMENT_MINUTES_PER_DAY` (default 480). Both defaults are stated defaults, not a rule about any
country's week. The MS Project export writes the calendar the plan is scheduled on: its own, or every day when it has
none. Limits: `scheduling_rules.rs` keeps 480 minutes per business day for work = duration × units; ISO 8601 weeks
(Monday first) are the API's week buckets.

**One working time per scope (AU-169, 2026-12-23).** A second `POST /api/working-time` for the organization, or for the
same plan, is a correction: it retires the one before it in the same transaction, and both are in the audit log. Any
other `scope_ref` is `422`, since nothing reads it; a plan the caller cannot read is `404`. Two left for the
organization by an earlier version are read as the later one.

**What an absence takes off (AU-169).** `GET /api/capacity/utilization` covers `window_days` days, the last of them
today, for effort and absences alike. A person's absences take off `declared × working days away ÷ working days in the
window`: only days in the window, only working days, each once however many absences cover it. Leave booked for next
month takes nothing off this month, and someone away for the whole window has no capacity (`all_non_working`), whatever
its length. Working days are the plan's own calendar when `plan_pid` is given, else the deployment's working week. A
person away on none of the window's working days is not listed for it; one who is away is listed even where no working time is
declared, as `no_declared_capacity` (2026-12-23). A person's own calendar is not read: declared
capacity is the same for everyone in the answer.

**By plan (AU-270).** `by=plan` answers `utilization` as a list, one group figure for each plan with effort in the
window that the caller may read, in plan order, each with its `plan_pid` and `people_counted`. A plan's figure is over
the people who recorded effort on that plan: their whole declared capacity on that plan's working time, less their
absences on that plan's calendar, against the effort recorded on that plan. A person on several plans is in each
denominator, so the figures do not add up to the team's. Each is withheld as `small_group` or `below_floor` as a team's
is. Somebody away who recorded nothing on a plan is not in its figure. The top-level `people_counted` counts the people
across the listed plans. `omitted_unreadable` counts only the plans refused by the readability check made after the entries
are read; private, hidden and deleted plans are left out of the read itself and are not counted. `window_days` is 28 when absent; outside 1 to 366
it is `422`.

## Financial year (WW-1.5)

The financial year starts on the first of `PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH` (1 to 12). Unset,
it is the calendar year (January), the same default as the contact relationship service's organization fiscal year
(CRM-T171); until 2026-10-31 it was April. A year that starts in January is labelled `2026`, any other `2026/27`.

In `GET /api/portfolio-money` and the director pack, `listed_lines_with_no_funding_source` and the count
`lines_with_no_funding_source` use one rule, the line's placement in the financial year. The list holds the earliest
100 by period start (end when it has no start); the count is not capped (AU-10, 2026-12-04).

## Small-cell suppression (WW-1.6)

`GET /api/capacity/utilization` withholds a team or plan figure over fewer than
`PROJECT_PORTFOLIO_MANAGEMENT_MIN_GROUP_PEOPLE` people (default 5, at least 2) and suppresses a figure on less than
`PROJECT_PORTFOLIO_MANAGEMENT_SUPPRESSION_FLOOR_MINUTES` of declared capacity (default 2400, one nominal week). The
defaults are working rules (five is a common statistical-disclosure convention), not a threshold any law sets; the
answer's `suppression` object names the two values used.

## Retention periods (WW-1.7)

Each retention-purge rule's period is a deployment setting, `PROJECT_PORTFOLIO_MANAGEMENT_RETENTION_<RULE>_DAYS`
(1 to 36 500 calendar days), read by `task retention_purge` (where a `<rule>_days:` argument wins) and by the
scheduled `retention_purge` job, which before 2026-10-31 always used the defaults. A value outside the range fails the
run; it never purges by the default instead. Each default states its reason (`Rule::basis`); none is a period a law
sets. The audit trail (`AUD`, proposed 6 years) is not purged by any rule: the rows are kept, so the period is policy
only, a known gap in `governance/retention-schedule.md`.

## Erasure policy (WW-1.8)

`POST /api/admin/subjects/{subject}/erase` (administrators only, a preview unless `?apply=true`, one transaction)
applies the deployment's `PROJECT_PORTFOLIO_MANAGEMENT_ERASURE_POLICY`: `pseudonymise` (unset; the stable salted
pseudonym of `.../pseudonymise`) or `delete`: the rows that exist only for the person (`subjects::OWN_ROWS`) are deleted
and every other reference, the audit trail's actor included, becomes a random version-8 UUID that is neither returned
nor recorded, so the records are no longer known to be one person's. Shared records and audit rows are never deleted.
Any other value answers `503` and changes nothing. `.../pseudonymise` keeps its fixed policy. Both also replace the
person inside stored documents (AU-120): the lead in a plan's `data`, with new integrity digests, and any reference in the JSON
columns of `subjects::DOCUMENTS`; an export lists each place. A `person:` or `worker:` reference counts anywhere in one, a bare id only
under a key that holds a reference. `DOCUMENTS_EXCLUDED` gives the reason for every other JSON column. The process runs the person
started are locked first and then the plans led, as a decision on an approval takes them. A process or an automation that named the person then asks nobody; a running process keeps its version,
so it is cancelled and started again. Where a table allows one row for
each person, or no two ranges of theirs that overlap (availability), and an earlier erasure left the pseudonym there, the row gets a random reference of its own (AU-121): no row is lost, the
erasure is not refused, and the two are no longer known to be one person's. The export routes are
named for no one law (§12.2a of the root spec maps each law's right to them).

## Printed documents and scripts (WW-1.9, a stated limit)

The PDFs (`/api/board/pack.pdf`, `/api/plans/{pid}/summary.pdf`, `/api/director-packs/{pid}/pdf`, the meeting PDF)
come from `pdf.rs`, which embeds no font and carries Latin-1 only; the fixed words are English. Any other character is
written as `?` and the PDF's last line then says how many were replaced and that the record's JSON and the interface's
translated view carry the full text, which a reader prints. Embedding a Unicode font with shaping and right-to-left
layout is not done: it is the named limit, and the HTML view is the route for every other script.

## Search and matching across scripts (WW-1.10, limits)

The search index tokenizes on any non-alphanumeric character with Unicode's default lower-casing (`search/index.rs`,
`search/mod.rs` `tokenize`), and keeps a token of any length (AU-253: the index's default tokenizer dropped one of 40
bytes or more, so a Chinese name of 14 characters was neither found nor a duplicate candidate). There is no word
segmentation for Chinese, Japanese or Thai: a run of such text is one token, so the search finds it by the whole run (a
fuzzy search allows two edits), not by a word inside it. Duplicate candidates have a second route for Han, kana, Thai,
Lao, Khmer and Myanmar text: a stored plan whose names hold at least half of the pairs of adjacent characters of one of
the query's names or alternate names (`name_grams`). The candidates are, first, the plans that hold every word of one of
the query's identifier values; then those that the fuzzy, phonetic and identifier-word routes find together, with every
fourth place for the next plan the pairs find. So of the places that no identifier takes, a quarter is the pairs' (50 of
the 200 that check-duplicates scores, 12 of the 50 of a bulk import row), from the beginning of the list, and a route
with no more plans leaves its places to the other. Hidden plans are taken out of each route before
the places are shared, so they take none (AU-58, AU-70). Search does not use the pairs. There is no locale-aware case folding
(Turkish `İ`/`ı`). The index's phonetic
field uses the matcher's Soundex, which is Latin script only. These are stated limits. The matcher's Unicode `code()`
and Latin-only Soundex (matcher spec §8 and §9, 2026-10-31) are not yet in the released crate this service depends on
(0.2.1).

## Handling marks in any script (WW-1.11)

A handling-mark code is 1 to 40 letters or digits of **any script** (`char::is_alphanumeric`), spaces, `-`, `_` or
`/`; before 2026-10-31 only ASCII letters and digits were allowed. Two codes that differ only in case are one code
twice and refused. Codes and clearances are compared exactly as written (no Unicode normalization: a clearance in
another normal form than the scheme counts as the lowest level). `X-Handling-Mark` carries an ASCII mark as is and any
other as the RFC 8187 extended value `UTF-8''` + percent-encoded UTF-8.

## Examples and the API reference's language (WW-1.13)

Error and reference text that gives an example time zone names several regions (`Asia/Kolkata`, `America/Sao_Paulo`,
`Africa/Lagos`, `Pacific/Auckland`), not one country's. The Swagger UI page (`/swagger-ui`) declares `lang="en"`
because its labels and the whole `OpenAPI` document are English: the API reference is English only, a stated limit
(the operator interface is translated; the API's machine fields are language-neutral codes).

## Milestone sign-off by partner organizations (EX-4)

A milestone may require sign-off from named organizations (`PUT /api/plans/{pid}/milestones/{m}/signoff-required`,
which **replaces** the set; at most 20, each active; an empty list clears it). *Delivered* (the delivery organization
says it is done) and *met* (delivered, with every required organization's sign-off in force) are separate dates; a
milestone with a sign-off outstanding is delivered-not-met. `POST …/signoffs` signs or withdraws (a withdrawal needs a
reason). A milestone's `signoff` object (on `GET /api/milestones` and `GET /api/milestone-signoffs`) carries `state`,
`delivered_on`, `met_on`, `outstanding` (the names still to sign) and, since 2026-11-18, **`required`**: every required
organization (`organization_pid`, `name`, `signed_on`, null while outstanding), in the stored order. `outstanding`
drops an organization once it signs, so a client that replaced the set from it would drop that organization; `required`
is the set to show and keep. Tests: `domain/src/milestone_signoff.rs`
(`the_required_set_is_kept_whole_signed_or_not`), `tests/organizations.rs`.

## How long approvals wait (OF-4, step 1)

`GET /api/approval-waits`: the open approval requests by step, and the usual wait of those decided in the last twelve whole months, over records the caller can read. The
plan of each record is found as `resolve_subject` finds it. The rules that keep a wait from being one person's, and the shape, are in
the entity spec, `spec/outcome-follow-through.md` OF-4. Code: `domain/src/approvals.rs` (`usual_wait`, `wait_period`), `src/controllers/approval_waits.rs`; tests:
`tests/approvals.rs`.

## Milestones that slip repeatedly (OF-8)

`GET /api/milestone-slips` (`plan`, `from`, `to`) lists the milestones not yet achieved, in plans the caller can read, that were moved later at least
twice. The rule, its period and its limits are in the entity spec, `spec/outcome-follow-through.md` OF-8, and in the answer. Moving a milestone's date reads
the date it has under a lock, so each move is recorded once. Code: `domain/src/milestones.rs` (`move_count`), `src/controllers/milestone_slips.rs`;
tests: `tests/requests/milestone_slips.rs`, `tests/reparent_lock.rs`.

## Cutover signatures attest to their evidence (EX-6a, from the healthcare audit, finding 1)

A co-signature on a cutover decision (EX-6) attests to the criteria **as marked when it was given**.

- **Evidence digest.** Each co-signature stores `evidence_digest`: SHA-256 (hex) over every criterion's position,
  met mark and evidence text at signing. Marking a criterion again changes the digest, so earlier signatures stop
  counting toward a **go**; the roles sign again. Signatures stay append-only (the old one is history); one
  signature per decision, role and digest. A signature given before this rule has no digest and never counts.
- **Frozen roles.** `POST …/open` stores the required roles (`required_roles`) on the decision. The view, the
  co-signing and the decision read that list, not the deployment's current setting, so a later configuration change
  cannot alter an old pack. A decision opened earlier falls back to the current setting.
- **One consistent revision.** Marking, co-signing and deciding lock the decision row, re-read the criteria and
  signatures inside the transaction, and refuse unless it is still open. A go is validated against the digest it
  commits; `decided_evidence_digest` records it.
- **Visible.** Each signature in the decision view shows `signed_at`, `evidence_digest` and `current` (whether it
  matches the present marks; null for a signature given before digests were kept, which never counts); the decision
  shows `evidence_digest`. A go refused for stale signatures says which
  roles ("co-signatures out of date, the evidence changed since: …").
- **In the director pack (OA-2).** Each decided cutover in `cutover_decisions` carries `decided_evidence_digest` and
  `signatures`, oldest first: `role`, `signed_at`, `evidence_digest` and `current` (whether it is the digest the
  decision was taken on; null when either is missing). The operator screen lists the same per signature in a table
  (role, time, the first 12 characters of the digest, current or stale, in words and a symbol), and the pack shows
  them in the cutover table's last column. Tests: `tests/organizations.rs` (four signatures, two stale),
  `tests/unit/cutover-view.test.ts`, `tests/unit/pack-view.test.ts`, `tests/e2e/cutover.spec.ts`.
- **A safety delay or no-go** needs no signatures and is never blocked by any of this.

Not done: a rule that signers be different people (the board may require it; the role attribute is the only check),
and a revision history of the evidence text itself beyond the audit log's `cutover_criterion_marked`. Tests:
`domain/src/cutover.rs`, `tests/organizations.rs` (EX-6).

## Codes and fields a screen reads (NC-1 slice 12, part a)

Each refusal a screen must tell apart has its own machine `code` (the problem's `code` member), keeping its HTTP status
and its English `detail`; each fact a screen must show is a field, not only English text. Fixed on 2026-11-18:

- **Which threshold opened an exception.** Every delivery exception the service answers with (`GET /api/exceptions`,
  `PUT /api/exceptions/{pid}`, `POST /api/exceptions/{pid}/decision`, and the `exception` of
  `PUT /api/plans/{pid}/delivery-confidence`) carries `threshold_kind`: `confidence_red_packs`, `forecast_past` or
  `p80_cap` for one a threshold opened or joined (EX-7), null for one opened by delivery confidence alone. Tests:
  `tests/organizations.rs` (both kinds in the list), `tests/delivery_confidence.rs` (null).
- **Two refusals, two codes.** `POST /api/scorecards` answers 409 `scorecard_name_taken` when the name is taken
  (ignoring case) and 409 `tracker_scorecard_taken` when another scorecard is already the one the de-escalation tracker
  reads; both were `conflict`. A proposal pipeline step (`submit`, `review`, `approve`, `reject`, `promote`) on a
  proposal in the wrong status answers 422 `proposal_status_refused`, and approving an external ask with no named
  trade-off (absent, or under 10 characters once trimmed; `domain/src/governance.rs` `needs_named_tradeoff`) answers 422
  `tradeoff_required`; both were `unprocessable`. Tests: `only_an_external_ask_needs_a_named_tradeoff` (domain),
  `tests/organizations.rs` (all four codes).
- **Why a start was refused, as fields.** The 422 `start_refused` from `PUT /api/plans/{pid}/phase` (EX-8) keeps its
  English `detail` and gains the problem's `errors` member: `{ "refusals": [...], "queue_position": n }`, each refusal
  tagged by `reason` with its numbers (`limit_reached` with `in_delivery` and `limit`; `constraint_pool_over` with
  `pool` and `months`), the shapes `GET /api/plans/{pid}/start-check` gives (`domain/src/start_control.rs`
  `refused_errors`). The place counts only the queued programmes the caller may read, as the `detail` does. Tests:
  `a_refusal_carries_its_reason_as_a_code_and_its_numbers` (domain), `tests/organizations.rs`.
- **Who set the level and who recorded the evidence.** `GET /api/deescalation` (EX-10) returns `set_by` on `level` and
  on each `level_history` entry, and `recorded_by` and `recorded_on` on each criterion's quarter (null where nothing is
  recorded). They are references to people as stored (the token subject), not names; the personal-data inventory
  lists `escalation_levels.set_by` and `criterion_evidence.recorded_by` (class `identifier`, retention `AUD`), and the
  data-subject tools cover them. The same tracker inside a director pack leaves all three people fields out, as it
  leaves out the evidence notes and links: a pack names no one. Test: `tests/organizations.rs` (the tracker shows them;
  the pack's `outcomes` holds neither subject).
- **A template measure keeps its key.** `GET /api/scorecard-template` gives each measure's `name` as the service's
  English and a stable `key`. A KPI made by `POST /api/scorecards/{pid}/from-template` is stored under that English name
  and, since migration `20261118000116_kpi_template_key`, keeps the key in `kpis.template_key` (null for a KPI made any
  other way; a lower-case key of letters, digits and `_`, at most 80, checked by the database). It is returned as
  `template_key` wherever the KPI is (`GET /api/kpis`, `GET /api/kpis/{pid}`, `GET /api/scorecards/{pid}`, the
  tracker's `kpis`), so a client names the measure from its own catalogue in the reader's language. The stored name
  is not translated and stays as made: a KPI renamed by `PUT /api/kpis/{pid}` keeps its key, and a client that shows
  the catalogue's name for a key ignores that rename. Tests:
  `the_template_has_no_targets_and_every_direction_is_valid` (domain: every key fits the check),
  `tests/organizations.rs`.
- **Why money is untraced, as a code.** The ledger trace (`GET /api/funding-allocations/{pid}/trace`, EX-12) keeps
  `money.untraced_reason` (English) and adds `money.untraced_reason_code`: `no_readable_line` (no budget line the caller
  may read draws on the allocation), `not_on_a_line` (allocated but planned on no line) or `lines_over_plan` (the lines
  plan more than was allocated); both are null when every unit is traced (`domain/src/ledger.rs` `untraced_reason`).
  Tests: `untraced_money_says_why_as_a_code` (domain), `tests/organizations.rs`.
- **A ledger row is matched by budget line.** Cost codes mapped to one line are taken together, since the register holds
  one figure for the line; the answer names them all (AU-170). Test: `two_codes_on_one_line_reconcile_together` (domain).
- **What a request decides holds when it writes** (AU-134, AU-174). A check that decides a write is made in the write's
  transaction, on a locked row or as a condition of the write; the second of two requests at the same moment gets the
  answer it would get a moment later. Imports of plans: `spec/bulk-import-export.md` §5; bookings: FR-16e17. Tests:
  `tests/decided_once.rs`. So:
  - a sprint note and a control action convert once, an idea is converted or dismissed once, and every vote counts;
  - a scenario is committed only as a draft and with the members that were evaluated, each still there, and rolled back
    only as committed. The commit locks the draft, member plans and proposals, and the budget, risk and alignment
    rows used in the evaluation through its audit. Inserts take `FOR KEY SHARE` on their plan, compatible with other inserts
    and blocked by the commit’s `FOR UPDATE` (AU-249). A scheduled action that fired is not
    cancelled; a source (a risk, a blocked task) has one open issue;
  - a programme takes its place in delivery (the limit, EX-8) in the transaction that moves its phase, one start at a time.
    When the last place went to another programme since the check, or the programme is in another phase than the one that was
    checked, the check is made again, which refuses and queues it. An override, its audit row and the end of the wait are
    written with the move, or not at all.
  - A change writes only the fields it was sent: a canvas item, an issue type and an organisation role keep what another
    request gave the other fields. A plan has one open exception, one live escalation of a tolerance however it is
    raised (by hand: `409`), each standard control once; a threshold run opens no exception while an override is in force,
    also one recorded during the run; a person has one live feed token; a step of a process begins once.
  - The parent of a task, its due date against a `precedes` relation, and the order of the tasks under a parent are checked
    on the tasks as they are at the write. A new `precedes` relation is checked on the due dates of both tasks with their
    rows held. A due date takes the lock on the schedule's links only when it changes and the task has such a relation.
  - An import of tasks (MS Project, Jira, Asana) reads the tasks it changes, and sets parents, under the lock that a change
    of a parent takes. A parent in a Jira or Asana file that would put a task under itself, through parents set in the plan,
    is left out and named in `unmapped`; the task keeps the parent it has.
  - A framework edited twice has two new versions, and one that a plan has begun to follow is not deleted. The audit row of a
    plan that follows another names the one it followed until then.
- **The order of locks** (AU-134, AU-174). A transaction takes the locks it needs in this order, so that no two wait for
  each other; it need not take them all. Inside it, only its own handle is used (the pool may have one connection).
  1. The advisory lock on its subject, `<scope>:<key>`. Of the scopes that lead to tasks or links a transaction takes one:
     `plan-import`, `plan_reparent`, `sandbox` (the schedule of a plan), `task_board` (its columns) or `task-tree` (which task
     is under which, and their order).
  2. The rows of plans, by `id`; then the rows of tasks, by `id`. What changes several tasks locks all of them before it
     changes the first (`task_tree::hold_tasks`).
  3. The locks that count or compare across plans, after the rows: `programme-start` (after the plan), `availability` (after
     the booking), `task-relations`.
  4. `schedule-links:all` stays exclusive for due-date changes. Link writers take it shared and lock the
     buckets of their endpoints and downstream nodes in ascending order (AU-237). They re-read the reachable graph
     under those locks, refusing a changed scope with 409. Unrelated links can proceed concurrently. Bucket
     collisions only serialize extra work. Only newly created rows may be locked after the graph.

  Test: `whatever_changes_several_tasks_takes_them_in_one_order` (`tests/decided_once.rs`).
- **A limit cuts the answer, after the filters, and the answer says so** (AU-132, AU-172):
  - the stand-up reads the plan's own task events of the last 24 hours, at most the 500 latest (`truncated`);
  - the milestone sweep takes the 500 longest due among those a rule has yet to fire on, and `capped` says that there are
    more; one that fired, that no rule matches or that its tasks achieved takes no place;
  - `GET /api/exceptions` reads every exception that matches and lists 1,000, newest first (`matching`, `truncated`); the
    longest open are the last to be left out;
  - the evidence pack holds the 2,000 oldest audit rows of its window (`truncated`; a CSV says it in the header
    `x-report-truncated` and in its file name);
  - `GET /api/time-reports` reads 20,000 entries; as CSV it says a cut in the header `x-report-truncated` and the file
    name `time-report-truncated.csv`, and the entries left out as unreadable in `x-report-omitted-unreadable` (AU-271);
  - `GET /api/capacity-commitments` filters first and cuts after: it keeps the 1,000 latest months, oldest first (`truncated`);
  - `GET /api/tolerances` and the weekly digest measure at most 200 plans, only plans that have a tolerance, their own or
    inherited; the digest says when more have one (`plans_not_measured`, and a sentence in the message);
  - the flow, ageing and forecast answers read at most 1,000 unfinished tasks of a plan and its 1,000 last finished, told
    apart by the category of their state (a reopened task is unfinished), and carry `board`: `tasks`, `tasks_read`,
    `truncated`;
  - the issue register's summary counts within the `plan` and `owner` filters, whatever the others;
  - a bare list has no field for it, so it sends the header `x-list-truncated: true`, on each of its pages: ideas, proposals,
    what a proposal is like (its duplicates and its lessons), approvals, bulk jobs, the review queue, dependencies, a plan's
    time entries and a sink's deliveries. So does the calendar feed. Without the header nothing was left out;
  - an object says it in `truncated`, or in a field beside the list that was cut (`snapshots_truncated`,
    `artifacts_capped`, `overdue_reviews_total`); `?include=` names the sets that were cut in
    `truncated`;
  - a sweep is `capped` when more are due than it takes, not when it took as many as it may;
  - the flow distribution counts the work done in its window, whatever was done before it, and the calendar feed the tasks
    that its owner may see;
  - a schedule simulation gives the earliest 400 finish dates of its histogram (`histogram_truncated`), the forecast of a programme in the money
    view and the director pack stops looking beneath once it has found 2,000 plans (`truncated`), and a project that finds no slot at the drum says whether
    every start was tried or the first 400.
  - for proposals, what a proposal is like (its duplicates and its lessons), the change requests of all plans, releases, a task's relations and the
    calendar feed, the limit is of the rows that the caller may see, and so is the word.

  `tests/fixed_limits.rs` reads the Rust source of the service and of the domain crate, all but the tests in it, and finds in each function: a `LIMIT` or
  `FETCH FIRST` in a statement other than of one row, `row_number() OVER`, `.take`, `.truncate`, `cut`, `.split_off`, the first of `.chunks`, and an
  `if` or `while` that stops at the length of a list. Each has a line with what its answer says; a new one fails until it has one. It does not see a
  limit written some other way: a slice, a loop that counts by itself or over a range, SQL outside the Rust source, another crate.
  Tests: `tests/requests/limits_after_filters.rs`, `tests/limits_signed_in.rs`,
  `the_commitments_list_filters_first_and_cuts_after`.
- **Money is added up with a check.** Amounts are 64-bit minor units, so two that each fit need not fit together. A total over stored amounts that does not fit is a
  `500` whose reason and figure are in the log, never a panic, a wrapped figure or the largest amount in its place. In the earned-value forecast and roll-up, an estimate at completion that does not fit is
  absent with `too_large`, with its ETC and VAC, and the forecast does not add up the baseline's periods to come. Cost risk and joint risk refuse with `422` before the run when the
  lines and risks of a currency, with their band, can come to more than half of the range, naming the currency; a P80 threshold is stopped only by amounts in its own. Recording labour lists an entry whose cost does not fit
  (`too_large`) and records the others, as neither a rate nor an entry can be corrected afterwards. A
  comparison (the budget's part of a colour) is made in 128 bits and needs no total (AU-205, AU-210). `tests/money_totals.rs` reads the Rust source and refuses `.sum()`, `.reduce(…)`, `+=` and `-=` in a
  statement that names an amount (`…_minor`) and does not count in an `i128`, and a SQL `SUM(…)` of one; what it does not see is written at its head. Tests: `tests/large_totals.rs`.
- **Funding source changes (AU-238).** Lock the live budget line once, then check the new source in the same
  transaction. A missing line returns 404 even for a missing or inactive source. An existing line with an
  invalid source returns 422 and retains its allocation.
- **A line draws only on an allocation of its own source.** `PUT …/budget-lines/{line}/funding-source` to another source
  takes the line off its allocation in the same transaction; the answer (`left_allocation_pid`) and the audit row name the
  one it left. A line that an earlier version left on another source's allocation does not count there (AU-170). Test:
  `a_line_that_changes_its_source_leaves_the_old_allocation`.
- **A decision is made once.** A threshold decision closes its exception only while that is open, and a programme's status
  is read under the lock that writes it, so the second of two at the same moment is `409` (AU-174). Test:
  `tests/programme_gates.rs`.
- **A notification is sent by one sender.** A delivery to a sink, and an email, is claimed for 5 minutes in one statement
  just before it is sent, by the database's clock, so slow destinations and several replicas do not send one twice. A webhook or chat send, its name
  lookup included, may take 30 seconds and an email 120. An email that is being sent is `queued` in `GET
  /api/email-deliveries`, and each claim counts as an attempt. A sender that stops between a send and its record, or a send
  cut off by its limit, leaves the delivery to be tried again: at least once, not exactly once (AU-133). The number of the
  attempt marks the claim: a sender whose claim ran out records a failure only while nobody has claimed the delivery
  since, and otherwise what the other recorded stands. A success is a fact and is recorded also then, over a wait or a giving up,
  unless the delivery is `sent` already or was `skipped` because its sink is gone. So a sender that stops has used an attempt, and a delivery whose fifth
  attempt stopped is `failed`. A delivery that is closed without being sent, as when its owner removed the sink, closes its
  email too. Tests: `tests/sinks.rs` (`two_senders_and_a_slow_target_deliver_each_notification_once`,
  `a_lost_claim_records_nothing_and_a_stopped_sender_has_used_an_attempt`,
  `an_email_left_by_a_stopped_sender_is_closed_with_its_delivery`, `a_late_success_is_recorded_unless_the_sink_is_gone`,
  `an_email_sent_late_is_recorded_with_its_delivery`), `tests/requests/email.rs`
  (`two_senders_and_a_slow_server_send_each_email_once`,
  `a_sender_that_lost_its_claim_does_not_undo_what_the_next_one_recorded`,
  `a_late_success_is_recorded_over_a_failure_of_the_next_sender`).
- **Scheduled work is done when it is done.** A status reminder, a scheduled director pack and a scheduled action are claimed
  in `work_attempts`, which counts the attempt first, and mark themselves done in the transaction that writes what they make,
  so a failure at any step leaves them to be tried again: after 1, 5, 25 and 125 minutes, five attempts in all, a stopped
  process included. Then the reminder is audited as `status_update_reminder_failed`, the pack's schedule moves to its next
  month and says so in `last_result`, and the action is `fired` with an outcome that starts `failed:`. The number of the
  attempt marks the claim, as for a notification: a failure that comes after the claim ran out changes nothing for the one
  that took over. A pack that is finished after the month was given up on, whatever the last attempt said, is kept,
  unless the month has a pack by then. That a sweep closed the month is read from the schedule's `last_run_on`, not from its text. A pack that fails is logged. A scheduled job that
  fails (the weekly digest among them) runs again within its interval after the same waits, five runs in all; one still
  `running` after 6 hours counts as failed. Every claim checks for active runs across all six hours, even for
  five-minute and hourly jobs. Completed runs count only within their own interval (AU-234). The digest is written for each recipient by itself, under a lock
  for that recipient from the look for this week's to the write, and a run that is tried again keeps the week of its first run
  (`scheduled_job_runs.first_started_at`; AU-138). The `exceptions_digest` task goes by the day it runs. A digest run
  with a recipient it cannot address is a failed run, so it is tried again and counted as failed, and the task exits
  with an error; one with no recipient configured is `ok` and says so (FR-16e6; AU-267). Tests:
  `tests/weekly_digest.rs`,
  `tests/requests/unfinished_work.rs`, `tests/pack_rhythm.rs` (`a_late_draft_is_kept_whatever_the_last_attempt_said`), `scheduled_jobs::tests`.
- **A scheduled pack is never issued without its review.** Its origin is stored with it, and the database refuses the issue as
  the route does (`director_packs_reviewed_first`, migration `20261223000134`; AU-138). Test: as above.
- **The search index says when it is complete, and up to where.** The file `complete` in the index directory is written at the end of a
  rebuild and removed at its beginning, and holds the number of the database transaction before which the index has every change. A
  start fills the index when the file is missing or holds no number, when that number is ahead of the database (it is another database), or when
  the index is empty while plans exist. It does not clear it first, so an interrupted rebuild is finished; a deleted plan is
  taken out. While it is filled, a plan changed meanwhile is read again, and one created after the fill began is left to its own
  write, so a fill ends however many plans are being created. Plans are read by id, a page after the last id of the
  page before, and each page is one commit on the blocking pool, so the service answers and ordinary writes go on. The `search_reindex`
  task clears it first and needs the service stopped, as the service holds the index (AU-137). Tests: `tests/requests/search_reindex.rs`.
- **An index of another shape is made again.** Opening an index whose fields or tokenizer are not those of the running version removes
  the `complete` file and makes an empty index in its place, so the start fills it; until then search and the duplicate check find only
  what is written meanwhile. It is not done while another process holds the index for writing, and it replaces only Tantivy's own files
  (AU-253). With `SEARCH_BOOT_REINDEX` off, run `search_reindex`. Tests: `search/mod.rs`.
- **The search index follows every change of a plan, whoever made it.** A trigger gives each plan the number of the transaction that last
  wrote it (`plans.changed_in`, migration `20261223000146`). A start, and then every `SEARCH_FOLLOW_SECS` seconds a look, writes to the index each plan
  changed since the look before: one saved, changed or deleted through another replica, and one whose own write to this index failed or
  was cut off by a crash. A look begins at the oldest transaction that was still under way at the look before, so one that commits late is not passed over; after an
  error the next begins at the same place. It ends with the changes made before it began, so that it ends however many are being made. A plan that a request of this replica wrote is read once more,
  as its text can be older than what a look had written meanwhile. A write that failed is never taken for done: the index writer that met the error is let go with all it had not committed, every caller
  whose write went with it gets an error, and the next write opens another. An index that is not complete is filled at a look too, if the fill at the start failed; one that turns out to be ahead of the database while the service runs is marked not complete and filled. So a replica finds a plan that another saved at most that many seconds, and the time of the look, after it was
  saved; a transaction left open delays only its own changes. A stop before that look can leave the older text until the plan changes again or the index is filled. With `SEARCH_FOLLOW_SECS=0` only a start catches up, and with `SEARCH_BOOT_REINDEX` off too, nothing does. The number means nothing
  on another server, so a restore still clears the index (AU-190). Tests: as above.
- **The audit trail is read through an index, and counted where it is.** `audit_logs` has an index by record and one by action and
  time. `GET /api/auditor/findings` counts the rows with no actor in the database and reads only the decisions its rules compare,
  without their snapshots. What a caller may not see is left out by the same rule as elsewhere (`HiddenScope::audit_visible` in the
  database, `HiddenScope::mentions` on the snapshots, which are read 5,000 at a time and only when something is hidden from the
  caller; AU-135). Tests: `tests/migrations.rs`, `tests/private_aggregates.rs`.
- **A number too large to compute with is refused, not a panic.** A duration, a lag or a `MinutesPerDay` (at most 1440) of a Microsoft
  Project file, and a ledger file whose amounts for one cost code do not total or do not compare with the register, answer `422`
  naming the task and the element, or the cost code (AU-152). Tests: `domain/src/mspdi.rs`, `domain/src/ledger.rs`,
  `tests/requests/coverage_wave2.rs`, `tests/requests/coverage_gaps.rs`.
- **What an attachment must look like.** An Office file is a ZIP file with `[Content_Types].xml` anywhere in it; text may
  start with the letters `MZ`, but is refused with a NUL in it, as every program is (AU-176). Tests: `content_check`.

## Figures: bounds and fallbacks (FIG-1 to FIG-3, from `spec/rust-checked-arithmetic`)

This declares the overflow behaviour of the service's totals (RCA-DECL-1, RCA-DECL-4). Code writes each as `checked_*`
plus `unwrap_or(bound)` and cites the rule; none wraps, saturates silently or panics (RCA-INT-4).

- **FIG-1. Withdrawn, in part (RCA-DECL-6, RCA-P-10).** A total of money in minor units, minutes or milliseconds that
  would leave its type's range means its inputs were out of range: that is invalid data, so it is an error or an
  "unknown", never a bound. This section named `MAX` and `MIN` as the answer; that was a defect, and it is being
  removed site by site. Done: the work-limit guards of the three risk simulations (a product past `usize` is over the
  cap and refused), the ticker periods (too large: no ticker, said aloud), the reindex offset (past `i64`: no further
  page), the search page end (error), the body-limit ceilings (the cap itself), the cumulative-flow step (ends at the
  window's end), idea votes and baseline version (`422`), `milli_of_centi` (`None`, unknown; a negative supply is `None` too, entity spec §8.5a), the effort roll-up (`effort::totals` is `None` when a total does not fit, and `GET /api/plans/{pid}/effort` answers `500` rather than a bound), and the budget variance (`insights::variance_by_currency` and `group_report` are `None` when a total or a difference does not fit; the executive, board-pack, regulator, grouped-report and snapshot routes answer `500`, `controllers::or_overflow`), the plan forecast, which is `None` too when the actual cost and the estimate to complete do not add (AU-68), and roll-up (`financials::forecast`, `rollup_forecast`, `remaining_planned_minor`), the baseline's budget at completion (`earned_value::bac`; `block` is `None` for it) and the portfolio earned-value totals (`evm::add`), each answering `500` in its routes, and the earned-value controller's actual-cost, labour and estimate-at-completion sums, the benefit grouping (`benefit_validation::group`) the transformation ROI (`value::roi`, and its investment and realized sums), and the scenarios (`strategy::evaluate_scenario`, `generate_scenario` and `frontier`, and the comparison's planned delta), whose amounts, exposure and alignment totals are `None` when they do not fit. The oversight and insights benefit totals (targets, realized amounts) and the tolerances baseline total answer `500` when they do not fit. The capacity heatmap's cell reading (`capacity_heatmap::verdict`, `linked_verdict`; demand, supply and gap), the plan-phase durations (`phase::durations`) and the payback crossing (`viability`) are `None` when a figure does not fit, and their routes answer `500`. **Time analysis (`tba`):** every stored time (a task's created and done time, each transition, and the as-of time) must lie in `0..=MAX_EPOCH_MS` (1970 to 2100); `check_times` refuses the board with a `500` otherwise (RCA-IN-1, RCA-IN-6), so spans and their sums inside `tba` fit an `i64` (RCA-EXC-2, cited at each site). `history_window` and `throughput_history` are `None` and empty for a window past an `i64`; the forecasts report a `reason` for a history or period count out of range; the period, cumulative-flow window and absence-minute products answer `500`. **Team and group utilization** (`effort::utilization`, `team_utilization`, `group_utilization`) are `None` when a sum or `declared − non-working` does not fit, and the utilization route answers `500`. No site reports a bound on overflow any more; `domain/src/figures.rs` (`Figure::total_*`) is deleted.
- **FIG-2. A count taken from a smaller count.** A remaining or dropped count that would be negative is `0`, written
  `checked_sub(..).unwrap_or(NAMED_ZERO)` with the constant citing this rule: the plans dropped when fewer are eligible than
  the cap (`NONE_DROPPED`), the rows of a CSV with no lines (`NO_ROWS`), open work and a sprint's remaining work when more
  items are done than were counted (`NO_OPEN_WORK`, `NOTHING_REMAINING`; the burndown test asserts it), and the highest
  handling level of an empty scheme (`LOWEST_LEVEL`, which `init` makes unreachable). `status_updates` and `tba::percentile`
  treat a negative as inconsistent (a `500` and `None`), since it cannot happen when the inputs agree.
- **FIG-3. A supplied figure outside its range is refused (RCA-IN-2, RCA-IN-5).** A query or body figure that is
  absent takes its stated default (RCA-IN-3); one that is supplied outside its range is `422` naming the figure and the
  range, never moved to a bound and never replaced by the default. The ranges: `limit` 1 to 500 (default 100) on
  `GET /api/email-deliveries` and `GET /api/webhook-deliveries`; `limit` 1 to 10 000 (default `VERIFY_DEFAULT_LIMIT`) on
  the two `compliance/.../verify` endpoints; `limit` 1 to 500 (default 200) on the issue register; `limit` 1 to 200
  (default 50) on announcements; `review_days` 1 to 365 (default 90); `months` 1 to 24 (default 6 on technology flow, 3
  on DevOps metrics); `trials` 1 to `MAX_TRIALS` on the forecasts; break-glass `minutes` 1 to 240 (default 60). A
  `limit` or `months` of `0` used to be raised to 1, and one above the maximum lowered to it.

Tests: `a_total_past_the_range_is_at_the_bound_on_its_side`, `a_total_inside_the_range_is_exact`,
`a_count_taken_from_a_smaller_count_is_zero` (domain `figures`); `an_absent_figure_is_its_default_and_an_out_of_range_one_is_refused` (`controllers::within`), `the_limit_is_refused_outside_its_range`, `trials_outside_their_range_are_refused_not_moved_to_a_bound`, `expires_at` in `break_glass`, and `tests/requests/oversight.rs` (`review_days`, database-gated).

## Settings: valid ranges (SET-1, from `spec/rust-checked-arithmetic` RCA-IN-4)

Each numeric environment setting below is a whole number in its range. Absent, or blank (declared here to mean absent),
it takes the default its reader states. Supplied outside its range, or not a whole number, the service does not start,
and the error names the setting and its range (`src/settings.rs` `validate`, called by `App::context`); it is never
replaced by the default, the nearest bound or "off". `0` where the range starts at `0` means the feature is off.

| Setting (`PROJECT_PORTFOLIO_MANAGEMENT_` …) | Range | Absent |
| --- | --- | --- |
| `WORKER_SKILLS_CACHE_TTL_SECONDS` | 0 to 604 800 | 300 |
| `EVENT_RELAY_INTERVAL_SECS` | 1 to 86 400 | 5 |
| `RATE_LIMIT_GENERAL_PER_MINUTE`, `RATE_LIMIT_GENERAL_BURST`, `RATE_LIMIT_EXPENSIVE_PER_MINUTE`, `RATE_LIMIT_EXPENSIVE_BURST`, `RATE_LIMIT_FAILURES_PER_MINUTE` | 1 to 1 000 000 | 600, 200, 30, 10, 6 |
| `PASETO_KEYS_REFRESH_SECS` | 0 to 604 800 | the reader's default |
| `CPM_FULL_MAX_TASKS` | 1 to 10 000 000 | 5 000 |
| `BULK_MAX_BYTES`, `ATTACHMENT_MAX_BYTES` | 1 to 4 294 967 296 | 50 MiB, 10 MiB |
| `BULK_TTL_HOURS` | 1 to 8 760 | 24 |
| `REPORT_TTL_DAYS`, `STALL_DAYS` | 1 to 3 650 | 30, the reader's default |
| `MAX_SCHEDULE_BASELINES` | 1 to 10 000 | the reader's default |
| `SINKS_TICK_SECS` | 0 to 86 400 | 5 |
| `SEARCH_FOLLOW_SECS` | 0 to 86 400 | 15 |
| `EXCEPTION_WINDOW_HOURS` | 1 to 720 | the reader's default |
| `SNAPSHOT_HOURS` | 0 to 8 760 | 0 (off) |
| `SCHEDULER_MINUTES` | 0 to 525 600 | off |
| `MINUTES_PER_DAY` | 1 to 1 440 | 480 |
| `WIP_LIMIT` | 1 to 1 000 | no limit |
| `SUPPRESSION_FLOOR_MINUTES` | 0 to 100 000 | 2 400 |
| `MIN_GROUP_PEOPLE` | 2 to 1 000 | 5 |

Some settings are words or patterns, not numbers, and follow the same rule (`src/settings.rs`, `CHOICES`): absent or blank takes the reader's
default; any other value that is not one of its words stops start-up and names the setting.

| Setting (`PROJECT_PORTFOLIO_MANAGEMENT_` …) | Valid values | Absent |
| --- | --- | --- |
| `DEFAULT_WORKING_WEEK` | seven `0`/`1` characters, Monday first, at least one `1` | `1111100` |
| `CCPM_ESTIMATE_RULE` | `explicit_only` or `half_of_safe`, exactly | `explicit_only` |
| `REGISTER_REQUIRED` | `on`, `1`, `true`, `yes` (on) or `off`, `0`, `false`, `no` (off), any case | off |
| `WIP_LIMITS` | a JSON object of task status to a whole-number cap of at least 1, for example `{"in_progress": 3}`; an unknown status is refused | no caps |
| `EVENT_RELAY`, `HEATMAP_SHOW_PARTNERS`, `PUBLIC_ROADMAPS`, `PUBLIC_ROADMAPS_REVIEWED_ONLY`, `PUBLIC_ROADMAPS_NOINDEX`, `SCHEDULED_RETENTION_APPLY` | the on/off words of `REGISTER_REQUIRED` | off |
| `EVM_AC_SOURCE` | `budget_lines`, `labour` or `both`; with the last two a director pack shows everyone who may read it the summed labour cost of each programme, and keeps it | `budget_lines` |
| `SCHEDULE_HEALTH_THRESHOLDS` | a JSON object whose fields, if present, are whole numbers inside their ranges | the preset |
| `DEFAULT_MODULES` | `all`, or a comma-separated list of known module names | every module |
| `ERASURE_POLICY` | `pseudonymise` or `delete`, any case | `pseudonymise` |
| `EVENT_TRANSPORT` | `memory` or `outbox`, any case | `memory` |

The ranges are the implementer's, chosen wide so no working deployment is refused (RCA-DECL-3: they need the
maintainers' review). A value that used to be accepted and is now refused: `BULK_TTL_HOURS=0` (was raised to 1),
`SCHEDULER_MINUTES=hourly` (was "off, with a warning"), and anything above a maximum; likewise `MINUTES_PER_DAY=0` or `1441` (was the default 480), `WIP_LIMIT=0` or `abc` (was "no limit", with a flag), `MIN_GROUP_PEOPLE=1` (was 5) and a `SUPPRESSION_FLOOR_MINUTES` outside its range (was 2 400). A word setting that used to be replaced and is now refused: `REGISTER_REQUIRED=maybe` (was off), `CCPM_ESTIMATE_RULE=Half_Of_Safe` (was `explicit_only`, flagged), a `DEFAULT_WORKING_WEEK` that is not a valid mask (was `1111100`). `WIP_LIMITS=in_progress=3` or a cap of 0 or an unknown status (was "no limits", silently). Also now refused: `EVM_AC_SOURCE=ledger` (was `budget_lines`), a `SCHEDULE_HEALTH_THRESHOLDS` that is not valid (was the whole preset, flagged on the page), an unknown name in `DEFAULT_MODULES` (was every module) and an `ERASURE_POLICY` that is neither word (it already failed on first use; now at start). Six on/off flags that read a typo as off are checked too (`EVENT_RELAY=enabled` was off). `REQUIRE_AUTH` is left as it is: it reads any unrecognised word as on, by design, and is documented so. `RETENTION_*` already refuses a bad period. Not audited: whether any other environment variable the service reads (outside this list) still falls back on an invalid value. Tests:
`an_invalid_setting_is_refused_by_name_and_an_absent_one_is_not` (`settings`).

**The simulations' generator (RCA-EXC-3).** `schedule_risk::Rng`, shared by the schedule, cost and joint risk simulations, is
PCG-XSL-RR 128/64 from the `rand_pcg` crate, seeded with `seed_from_u64`; the workspace's own code no longer wraps. A
given `seed` still gives the same stream on every run, but not the stream it gave before this change, so a simulation
re-run with an old seed gives slightly different percentiles. A uniform draw lies strictly between 0 and 1
(`(k + 0.5) / 2^52` for 52 random bits `k`), so an event with a probability of 1 always strikes; since 2026-12-12
(when the draw could be exactly 1 before), every seed's stream differs once more from the one it gave before.
`schedule_risk::tests::a_unit_draw_is_strictly_between_zero_and_one_at_both_extremes`.

## Post-quantum key exchange (PQC-n)

The risk is traffic recorded now and read later, so key exchange comes first
([guidance](../../spec/post-quantum-cryptography/index.md); every use is in the
[inventory](../../spec/post-quantum-cryptography/inventory.md)). The hybrid `X25519MLKEM768` is **preferred, never
required**: no peer is refused for lacking it. No document says the project is quantum-safe or compliant with anything.

| Id | Requirement | Checked by |
| --- | --- | --- |
| PQC-1 | The service installs rustls's `aws-lc-rs` provider (`src/tls.rs`) as the process's before anything opens a connection, first thing in `main` and again in `App::context`. Its default groups are taken unchanged. No source in `src/`, `tests/` or `benches/` calls `axa::tls::install_provider`: the choice is this service's own. | `tls::tests`, `crypto_inventory::the_service_installs_its_own_provider_not_axas` |
| PQC-2 | The TLS clients that take the process's provider (`reqwest`: identity provider, webhooks, sinks, the workforce service; `redis` over `rediss://`; `lettre`) therefore offer the hybrid first and keep the classical groups. | `tls::tests::a_client_sends_a_hybrid_key_share` checks the provider on a bare rustls client; **no test drives `reqwest`, `redis` or `lettre`** (their sources were read; `rediss://` and the key fetch were observed by hand, SMTP not) |
| PQC-3 | The database client offers the hybrid: axa (0.25 on) builds sqlx with `tls-rustls-aws-lc-rs`, and this crate's `rustls` turns on `prefer-post-quantum`. The server must offer the group too (PQC-4). | `crypto_inventory::the_database_client_offers_a_hybrid_key_share` (a stand-in server reads the `ClientHello`; no handshake is completed) |
| PQC-4 | The Compose stack's PostgreSQL sets `ssl_groups = X25519MLKEM768:X25519:prime256v1`; the default of PostgreSQL 18 and 19 has no hybrid. A database elsewhere is the deployer's to set ([deployment](../../operations/deployment.md#post-quantum-key-exchange)). | CI's container job (`scripts/check-tls-group.sh` against the database) |
| PQC-5 | `scripts/check-tls-group.sh` says whether a server agrees the hybrid, and refuses to answer with an openssl that cannot ask. | the same CI step |
| PQC-6 | The UI server takes Node's default groups, which offer the hybrid; no source pins a list. | UI `tls-groups.test.ts` |
| PQC-7 | A crate in the service's or matcher's lock file whose name matches the test's words, and that the inventory does not name, fails the tests. A cryptographic crate with another name passes unseen. | `crypto_inventory::every_cryptographic_crate_is_in_the_inventory` |
| PQC-10 | Every signed or MACed value emitted or verified by the service carries an explicit version or algorithm identifier (and key id where multi-key rotation is supported) and refuses unrecognized algorithms, schemes or key ids rather than falling back. Pagination cursors hold a single active key by design (ephemeral tokens). | `compliance::mac::tests::tags_name_scheme_and_key_id_rotate_and_refuse_unknown_scheme_or_key`, `cursor::tests::cursor_refuses_tampered_version_or_another_key`, `crypto_inventory::signed_tokens_refuse_unknown_versions_and_none_algorithm` |
| PQC-12 | The event relay reaches a Fluvio broker over TLS when `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS` is `verified` (the broker's certificate checked against `…_FLUVIO_TLS_CA_CERT` for `…_FLUVIO_TLS_DOMAIN`, with the client's `…_FLUVIO_TLS_CERT` and `…_FLUVIO_TLS_KEY`) or `anonymous`. Unset or `off` is plaintext, which outside development, test and `container-dev` refuses to start the relay unless `…_FLUVIO_ALLOW_PLAINTEXT` is on; an unknown value or a missing `verified` file setting also refuses, naming the setting. | `relay::tests::a_plaintext_broker_is_refused_outside_development_unless_allowed`, `relay::tests::verified_tls_names_each_missing_file_and_anonymous_needs_none` (the decision only; no handshake with a broker was run) |
| PQC-13 | Where this service chooses a cryptography provider it chooses `aws-lc-rs`: `rustls`, `lettre` and the test-only `testcontainers`. **`ring` is still linked and still used**, because libraries choose it (the inventory says which), and this crate cannot turn that off. | `crypto_inventory::the_service_selects_ring_nowhere_itself` (reads this crate's manifest only) |

**Not built:** a metric of the group each connection agreed (guidance rule 9): neither sqlx, `redis`, `lettre` nor
`reqwest` tells the service. Signatures (tokens, certificates, releases) are unchanged.

## Critical marks on the plan schedule (PPM-6, AU-265, 2027-01-01)

`GET /api/plans/{pid}/schedule` marks `on_critical_path` on the children that its own `cpm` block calls `critical` (total
float zero or less) and lists them in `critical_path`, by early start and then as the children are listed. Each link's type
(`fs`, `ss`, `ff`, `sf`) and lag, the planned start and the plan's calendar are therefore read as `cpm` reads them. The list
is the set of critical items and need not be one chain: `cpm.critical_chains` has the chains. The plan the schedule is of
is a summary and is never marked, a child without both dates is not marked, and with a dependency cycle nothing is marked.
`violations` still judges finish-to-start links only. Checked by
`controllers::visibility::dependencies::tests::the_marks_read_the_link_type` and
`requests::visibility::the_schedule_marks_follow_the_link_type`.

## Critical chain ordering (CC-1, AU-91, 2026-12-10)

The critical chain (`domain/src/critical_chain.rs`) follows its dependency and resource links in a topological order of
the links themselves, so a link between two milestones on the same day is followed whichever is listed first. Of equally
long chains, the one whose tasks' input positions, from the first, sort first is returned, and `tied_chains` is set; the
order of the edges does not change the answer. A zero-day milestone that another end of the project links to extends the
chain rather than tying with it. A tight dependency that a lead makes run backwards in (start, finish) is no link, so the
links stay acyclic; equal chains are compared by walking their paths only on a tie, so memory stays linear in the tasks. Checked by `critical_chain::tests::same_day_milestones_keep_their_link_whichever_is_listed_first`
and `…::equally_long_chains_break_the_tie_by_input_order_whatever_the_edge_order` (both failed before).

**Days off, milestones, room and negative float (AU-167, 2026-12-23).**

- A task is held by an earlier one when it starts on **its own person's** first day at work from the moment the earlier one
  lets it go. A part-time person's days off between two of their tasks are therefore no gap, for a dependency and for a
  resource link; a day they did work and did not use is one ("Schedule dates", below).
- A **milestone** holds no work, so its removed safety is 0 and it never counts as a task lacking an estimate, on the chain or
  on a feeding chain (CC-2 refuses an estimate for one).
- The **room** before a feeding chain joins is the days its last task can slip before the link that joins them pushes the
  chain: the link's kind and its lag count, so a finish-to-start link with five days of lag leaves five days less. It slips to a day **its own person** works: for someone
  who works Monday to Wednesday and ends on Wednesday, a chain task on Monday leaves no room. The room is the task's free float, were
  that link the only one (2026-12-23).
- The stand-in chain of a declared buffer (DP-7) is the baselined work with **no float or less**: work already short of a date
  is the most critical. This is read from the stored baseline, so an existing baseline gives the new figure too.

Checked by `critical_chain::tests::a_part_time_persons_days_off_do_not_break_a_resource_link`,
`buffers::tests::the_room_before_a_join_counts_the_links_lag_and_kind`, `…::the_room_before_a_join_leaves_out_days_the_feeders_person_does_not_work` and two database tests in `tests/requests/cpm.rs`.

## The drum's capacity buffer (CC-5, AU-264, 2027-01-01)

A project that the drum cannot carry on its own dates is proposed to start later. At the proposed dates, no day on which
it uses the drum is within the capacity buffer (`PROJECT_PORTFOLIO_MANAGEMENT_DRUM_BUFFER_DAYS` calendar days) of a day
on which the projects already placed leave no room for it. This holds **before and after** each use of the drum, so a gap
between two uses is taken only if it holds the project with the buffer on each side. Uses that the drum can carry at the
same time need no buffer. The explanation names the project and the end date of the use that the start follows:
"after {project}'s drum use that ends on {date}, plus a {n}-day capacity buffer". That need not be the project's last use.
Where that project was itself moved, the date is not one it is booked for, and the sentence says "{project}'s proposed
drum use".

A project that the drum carries on its own dates keeps them and is asked for no buffer, so it may sit next to another
use. The starts tried are those that put the project's **first** use after the end of a placed use plus the buffer; for a
project with several uses an earlier start may exist and is not found. Checked by
`drum::tests::the_buffer_is_kept_before_a_later_use_of_the_drum_too` and the other drum tests from there to the end of the module.

## Earned-value snapshots (SC-5, AU-25, 2026-12-05)

`POST …/earned-value/snapshot` and the scheduler's pass (live plans only) record a plan's figures for the day, one row per
currency. A plan's currencies **commit together** or not at all. A plan that cannot be recorded does not stop the
pass: the others are recorded, and the pass then fails, counting the plans left out and naming the first 10. A later pass
the **same day** tries them again; a day that passes unrecorded is lost.

**A currency with no figures is named** (AU-39, 2026-12-05). A budget baseline whose periods total more than a 64-bit
integer holds is refused (`422`). A baselined currency whose figures cannot be worked out (one stored earlier, or with no
periods) has no block; the figures, forecast, S-curve and snapshot answers list it in `unreadable_currencies`, the
roll-up counts `plans_with_a_currency_left_out`, performance answers `unreadable_baseline`, the director pack and its text say it, and the series CSV keeps an empty
row for the currency. The daily pass records the plan's other currencies and fails naming it, **once**: a plan with any
row for the day is not tried again that day.

**Nor does it fail other views** (AU-57, 2026-12-05). Where a stored baseline's periods cannot be totalled and no
cost-to-complete in its currency gives the estimate, a plan's forecast answers `absent: unreadable_baseline` with no
estimate; the forecast roll-up and a director pack's whole-life forecast leave that plan out of their rows and count it
(`unreadable_baseline`, `plans_with_an_unreadable_baseline`). The cost tolerance of such a plan is `unknown` with that
reason, with or without a cost-to-complete.

**SPI(t) stops when the work is finished** (AU-171, 2026-12-23). `spi_t` is earned schedule ÷ actual time. While work is
left the actual time runs to the day asked for. Once every weighted task is complete it runs to the day the last of them
was finished, in the deployment's zone, so the index keeps the value it had on that day. A task's day is that of its last
logged move from an unfinished state to a finished one. `spi_t` is null, `finish_date_unknown`, where no day is known: a task is complete only
by a person's percent, or it was made finished (by an import, by hand, as a copy or from a template) or put into a finished first state by a move to a
plan that does not declare its state. The day of that import or move is not the day the work was finished. Where the work was finished before
the baseline starts, `spi_t` is null, `finished_before_baseline`. Planned value, SPI and CPI do not change.
Two cases use the task's own stamps. An automation moves a task without a line in the log: `status_changed_at` is its day. A task that was
already finished when the log of moves began has `done_at`, and **an import from before then cannot be told from a real finish**: nothing
recorded which it was, so the day of the import still counts for it (`earned_value::tests::a_finish_is_a_move_into_a_finished_state_and_not_an_import`). This is the earned-schedule rule that at completion the actual time is the actual duration.

**A roll-up says what it leaves out** (AU-171). `GET …/earned-value/rollup`, `GET /api/portfolio-earned-value` and the
director pack count a plan's tree at any depth, up to 500 plans that the reader may see. Past that, `truncated` is true and
`plans_not_counted` is how many more there are; the pack's text says it too. The plans counted are the plan itself and the
earliest created. The cost threshold sweep (P80) reads the whole tree. Where that is more
budget lines and cost risks than one simulation reads (5,000,000 ÷ 5,000 iterations = 1,000), that threshold alone is `not_computed`, with the
reason and `crossed` null; the others are still checked, and the scheduled job says how many were not computed (2026-12-23;
`requests::scheduled_jobs::a_threshold_too_large_to_simulate_does_not_stop_the_sweep`).

## The register and a firm booking (AU-175, 2026-12-23)

With `REGISTER_REQUIRED` on, a plan in a programme whose register is incomplete takes no firm booking
(`422 register_incomplete`). One rule judges each way to one (`register::guard_booking`): a booking that is made committed, a proposed one that is committed, and a
committed placeholder that gets a person. A proposed booking and a proposed placeholder are not checked. Someone who may not commit a booking
gets `404` before the register is looked at. To a commit or a resolve the answer names the code and not the details: its `detail`
is "the register of the programme is incomplete" for every caller. With the setting off the booking goes ahead and the warning is audited,
once for each step.

**Not checked:** a plan that has a firm booking already can be moved under a programme whose register is incomplete, and nothing is refused or audited for it. A plan gets
another parent in several ways (an edit, an import, a merge, a template), and a register can also become incomplete after the booking.

## Smaller rules (AU-178, 2026-12-23)

- **Amounts in several other currencies have no sum.** `GET /api/plans/{pid}/financials/forecast` lists the actual cost in each currency but
  its own under `excluded_other_currencies`. `excluded_other_currency_minor` is that amount where there is one such currency, 0 where there is
  none, and null where there are more.
- **A joint risk run never fails on a large delay cost.** Means are added up in an `i128`; a delay cost that does not fit an `i64` in one
  iteration is `422`.
- **A stored instant is dated in the zone that defines "today".** Where a route compares an instant with a date, or puts it in a month, it
  takes the calendar date in the deployment's time zone (`tz::deployment_date`), not the UTC date: when a milestone was achieved, the day a
  task was done (burndown, schedule health), when work was finished and tasks were made (earned value), the day a gate was decided, the month of a
  deployment, a finished milestone and an external ask, and the cut-off of a director pack. The first month of the capacity heatmap and the
  current month of the confidence history and the portfolio map are that zone's too. A scheduled pack is cut off at the last second of its month
  there. A census in `domain/src/tz.rs` refuses `.date_naive()` in the controllers. A second one finds each day that is made an instant as a day in
  UTC (`and_utc`), in the service and the domain crate, and names one: the window of the oversight views, which is in UTC by design.
- **A partner that has not reported is not short.** `partner_delivery_short` in the capacity heatmap compares what was delivered with what was
  committed where a delivery is recorded. `partner_supply_unreported_fte` is the rest of what partners committed; null with no partner supply.
- **The weak `ETag` of a view leaves out its own `as_of`** (`controllers::etag_of`), so a page that did not change is answered `304`.
- **A reaction is a repeat only when it is there already.** Any other failure to store it is an error.

## Schedule dates: the project finish (AU-7, 2026-12-05)

A task's published finish is its last working day; a milestone's is the day it falls on, which for one following other
work is the **next** working day. The project's published finish is the **latest published node finish**, so it is
never earlier than a final milestone. Leveling (its finish delay and its refusal to move the finish), the
schedule-health checks and the schedule-risk delay and on-time share judge the end of the work by business-day
**position**, not by that date. A buffered finish counts its days from the chain's published finish.

**Stated limit:** one date can stand for two positions (a milestone dated at the start of a day, work running through
it). Measures that compare **dates** (schedule slip against a baseline or target, baseline variance, the fever chart,
what-if and critical-chain finishes, schedule-risk percentiles) do not see a day of work that ends on a final
milestone's own date, and leveling allowed to move critical work can report one day's delay between two equal dates
(AU-41).

**Dates on days nobody works (AU-9, 2026-12-05).** In the plan's calendar, a **lower** bound (start date,
start-no-earlier-than, finish-no-earlier-than) rounds **forward** to the next working day. An **upper** bound (deadline,
finish-no-later-than, start-no-later-than, must-finish-on) rounds **back** to the last working day on or before it, so
work that can only follow that day shows negative float. Must-finish-on pins the work to end on that day, and is scheduled
**backwards** from it on the calendar the work runs on (an assignee's own, where they have one; AU-8). Work that cannot
end there (a day the assignee does not work, or a predecessor or earlier start that pushes past it) is flagged
`hard_conflict`; the pin still places it, ending on the date, or on the assignee's last working day before it. A
finish-to-finish or start-to-finish link is judged by where the work ends, not where it starts. A
must-start-on date rounds forward, as a start does. Late dates of work on an assignee's own calendar are placed backwards
on that calendar too, and so is every other bound (AU-127, below); where no day of theirs ends by the bound (it falls before their first working day, or is the
calendar's first day, 1970-01-05), the work is placed on the plan's calendar instead, ending on the bound, and its float shows how far short it falls (2026-12-12;
`cpm::tests::a_deadline_before_the_own_calendars_first_day_falls_back_to_the_plan_calendar`).

**Whose days (AU-127, 2026-12-23).** Work on an assignee's own calendar takes that many of **their** days, so the days
between its start and its finish are never counted in the plan's. A limit on the start and a limit on the finish are kept
apart, each is placed from its own end on the calendar the work runs on, and the tighter placement stands:

| Limit | Holds | Placed |
| --- | --- | --- |
| Start date, start-no-earlier-than, finish-to-start and start-to-start into the task | its first day, from below | their first day on or after it, then forwards |
| Finish-no-earlier-than, finish-to-finish and start-to-finish into the task | its last day, from below | ending on their first day on or after it, then backwards |
| Start-no-later-than, start-to-start and start-to-finish out of the task | its first day, from above | their last day on or before it, then forwards |
| Finish-no-later-than, must-finish-on, deadline, the project's finish, finish-to-start and finish-to-finish out of the task | its last day, from above | ending on their last day on or before it, then backwards |
| Must-start-on | its first day, both ways | their first day on or after it, early and late alike |

Each constraint keeps the meaning its name has in Microsoft Project and in PMI's scheduling terms: the no-earlier kinds move early dates, the no-later kinds
only late ones, and the two musts pin the work over its links. So a network without a no-later or must constraint or a
deadline has no negative float, and no free float above total float. Lag and float are counted in the plan's business
days; both floats are how far the **start** can slip, to a day the assignee works. A pin is a `hard_conflict` with
another limit only when the work, on their days, lands before it: it starts before a limit on the start, or ends before one on the finish. The day
the pin names is not what is compared (2026-12-23; `cpm::tests::a_pin_that_lands_after_a_later_start_limit_is_no_conflict`). A critical chain runs over a link when
the link alone puts the successor where it is, so days off between the two tasks do not break it. Checked against a
day-by-day search on random networks: `cpm::tests::every_placement_agrees_with_a_day_by_day_search`.

### Delivery exception notices (AU-248)

For each open breach, lock and recheck the exception, then write the inbox entry, all queued deliveries and
`breach_notified_at` together. A failed write leaves the notice eligible for retry. Count only new inbox entries.
A missing recipient or a disabled in-app preference creates no entry or marker. A later sweep can notify an
eligible recipient while the exception remains open. Sending to an external sink remains asynchronous.

### Fixed list boundaries (AU-236)

For ideas, proposals, bulk jobs, review queues, dependencies and time entries, the cap applies across pages.
Every page carries `x-list-truncated: true` only when more matching rows exist beyond the cap.
At the cap, clients can follow the next links to read every row without a truncation warning.

The newest 50 buffer snapshots, the first 1,000 expired files in a sweep and the first 2,400 positive demand
figures on unlink follow the same boundary rule for their respective truncation fields.
