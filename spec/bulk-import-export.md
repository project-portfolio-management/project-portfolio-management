# Bulk import / export — design (T-8)

**Status: implemented 2026-10-03** (migrations `…_000017_bulk_jobs`, `…_000018_review_queue_items`; `domain/src/bulk.rs`, `src/controllers/bulk.rs`, `src/workers/bulk.rs`; tests in `tests/requests/bulk.rs`). The owner's open decisions in §12 were taken at their stated defaults — local-directory artifacts, 50 MiB / 100 000 rows, review queue used by import only, `full` export gated by the destructive right. Departures from the design as written are listed in *Implementation notes* at the end. It stands
in for the family document `agents/share/bulk-import-export.md`, which
`spec/13-tasks.md` T-8 and the API spec §9.8 / §10 cite but which is not
in this repository. If that document is later supplied, it wins on
anything it covers and this file is reconciled to it.

Scope: the one `plans` collection of
`project-portfolio-management-service-with-rust`. It unblocks T-28e's
scheduled report runs and T-28n's Jira / Asana import codec.

## 1. Goals and non-goals

Goals:

- Load and unload plans in bulk, asynchronously, without one bad row
  aborting the load, with counts that reconcile.
- Re-importing the same file is **idempotent**.
- Imports go through the same validators, matcher, events and audit as a
  single `POST /api/plans`. Bulk is never a back door.
- Every export is audited, including a zero-row one, and carries people
  references only under a gated profile.

Non-goals (this task): streaming ingestion, two-way sync, a connector
catalogue (refused in T-28), Parquet export (feature-gated, later),
importing sub-resources (tasks, budget lines — that is T-28n's codec).

## 2. The `bulk_jobs` table

One migration. Append-mostly; a job row is never deleted, only expired
artifacts.

| Column | Type | Notes |
|---|---|---|
| `id`, `pid`, `created_at`, `updated_at` | family standard | `pid` is the public `job_id` |
| `entity` | text | always `plans` here; kept so the table can be shared |
| `kind` | text | `import` \| `export` |
| `status` | text | `queued` → `running` → `completed` \| `completed_with_errors` \| `failed` |
| `format` | text | `jsonl` \| `csv` (`parquet` export-only, feature-gated) |
| `idempotency_key` | text, null | caller-supplied; **`UNIQUE (entity, kind, idempotency_key)`** so a retried `POST` returns the existing job |
| `requested_by` | text, null | token `sub` (a pid, never an email) |
| `params` | jsonb | import: `{on_keyless, owner_org_id?}`; export: `{masking_profile, include_soft_deleted, filter}` |
| `rows_total`, `rows_ok`, `rows_created`, `rows_updated`, `rows_unchanged`, `rows_queued_for_review`, `rows_failed` | bigint | **invariant:** `rows_total = rows_created + rows_updated + rows_unchanged + rows_queued_for_review + rows_failed` |
| `source_artifact`, `result_artifact`, `error_artifact` | text, null | artifact ids (§7) |
| `expires_at` | timestamptz, null | artifact TTL |
| `started_at`, `finished_at` | timestamptz, null | |
| `failure_reason` | text, null | set only for `failed` |

`completed_with_errors` means at least one row failed but the job ran to
the end; `failed` means the job itself could not run (unreadable file,
format mismatch, database unavailable) and `rows_*` may be partial.

## 3. Endpoints

All on the plans collection, under the blanket guard. Import is an
`Action::Destructive` (the verifier already classes "import" as a
destructive named POST); export is `Action::Read` plus the gates in §8.

```text
POST /api/plans/import         202 {job_id}    body: file + params; header Idempotency-Key
GET  /api/plans/import/{id}    status, counts, errors_url, review_url
POST /api/plans/export         202 {job_id}    body: params
GET  /api/plans/export/{id}    status, download_url, expires_at
GET  /api/plans/bulk-jobs      the caller's newest 200 jobs (an admin: everyone's); filter by kind, status
GET  /api/plans/bulk-jobs/{id}/errors   the per-row error report (§6)
```

The import's query parameters are `format` and `on_keyless`. Any other is `400`, and nothing is stored: a
`dry_run` that was passed over would write what its sender meant only to rehearse (AU-260). A dry run of this
import and a `dedupe_mode` are not built.

`POST` returns `202` after inserting the job row (and, for import,
storing the uploaded source), never after the work. A job carries what was
hidden from its caller, so a `POST` whose visibility lookup fails answers
`503` and stores neither a file nor a job (export AU-83, import AU-86). A repeated
`Idempotency-Key` returns the original `job_id` with `200`.

## 4. Execution

Work runs in an axa `BackgroundWorker` (Postgres-backed queue),
registered in `connect_workers` beside the placeholder `DownloadWorker`.
The worker claims a job by `UPDATE ... SET status='running' WHERE
status='queued'` (one winner), writing a fresh `claim_token`, processes rows,
writes counters in batches, then sets the terminal status. Each progress write
(every ten import rows, every export chunk) is a heartbeat that renews the lease
(`updated_at`) only while `status = 'running' AND claim_token` is still the
worker's; a heartbeat that finds the lease gone stops the job. The terminal and
failure writes carry the same condition (AU-90). A worker that dies leaves the job
`running`; a sweep re-queues, in one conditional `UPDATE … WHERE status =
'running' AND updated_at < cutoff RETURNING *` that also clears `claim_token`, a
job whose lease (default 10 min) has expired, so the old worker can write it no more.
Handing a job to the queue sets `dispatched_at`. A `queued` job without it (the
hand-off failed after the job row committed) is handed over again by a keyed
import replay, and the sweep hands over every `queued` job with no
`dispatched_at` or one waiting past the lease (`jobs_redispatched`); a second
hand-off is safe, as the claim has one winner (AU-93). Re-running is safe because each
row's outcome is recorded with the row's own writes, and a job that starts again
skips the rows already recorded (§5.2, AU-88).

## 5. The per-row import pipeline

For each row, in file order, independently (one failure never aborts):

1. **Decode** to a `Plan` (§9). A decode failure → error row (§6).
2. **Validate** with the same `validate(&plan)` the single create uses,
   plus the containment-cycle check. Failure → error row.
3. **Resolve the stable key**, in this order:
   1. `pid`, if supplied (absent, null or blank is "not supplied"; a supplied
      `pid` that is not a UUID is an error row, `decode` on `pid`, never a
      keyless row that would create a plan the file meant to update: AU-96);
   2. a **deterministic identifier** in `identifiers[]` (`JiraProjectKey`,
      `AsanaGid`, `TrelloBoardId`, `MsProjectId`, `GitHubProjectId`,
      `LinearId`, `Uri`, `Uuid`) — globally unique. **A placeholder is not a key** (AU-251): after NFKC, trimming and
      lowercasing, a value with no letter or digit (`-`, `#`), one that ends `://` (a scheme and no more), the all-zero
      UUID, or, with its spaces and any leading `#` removed, `n/a`, `n.a.`, `na`, `tbd`, `tbc`, `none`, `unknown`, `null`
      or `nil`. The same holds for `code` below. Such a row is keyless unless it has another
      key; the value is stored as written;
   3. `(owner_org_id, code)` — only when `owner_org_id` is present and is not a placeholder (as above), and
      same-owner only. A `code` without an owner is **not** a key, nor is one with
      no letter or digit, such as `--` (AU-44): such a row is keyless.
4. **Keyed row:** look up the existing plan.
   - found → compare; identical → `unchanged`; else `update_in_tx`
     (`updated`, honouring record-level ABAC on the stored `stage`, so a
     gate-locked plan is refused as an error row, not silently skipped);
   - not found → `create_in_tx` (`created`).
   - a supplied `pid` that names no live plan is an error row (`unknown_pid` on `pid`), and **no other key of the
     row is tried** (AU-261): the row neither creates a plan nor changes the one its identifier or code names. To
     load a file from another installation by those keys, take its `pid` column or keys out.

   **A row changes only what it states** (AU-250). Over a found plan, a row gives the values of the CSV columns it has
   a cell for, or of the keys of its JSONL object; every other field stays as stored (a row with fewer cells than the
   header states nothing about the columns it does not reach). A stated field that is empty is **cleared**: a blank
   CSV cell, a JSONL `null`, or `[]` for a list (`null` for a list is still a `decode` error). A **full** export
   states every field, so importing it unchanged changes nothing, with two exceptions older than this rule: an empty
   string in a text field such as `owner_org_name` comes back from CSV as none, and a `code` or `owner_org_id` stored
   with outer spaces comes back trimmed (§9). The default **masked** export does not name the lead, so importing it
   keeps the stored one (AU-252, §8). A row still has to carry `name`. A create takes
   the row as it is, and so does a row held for review.
5. **Keyless row:** run the normal duplicate detection
   (`SearchIndex::candidates` → matcher). No match → `create_in_tx`.
   A match above threshold → **`review_queue`** (§5.1), counted
   `queued_for_review`, never auto-merged. If the search index is
   unavailable the row is an error row (`search_unavailable`) — the same
   "do not guess" stance `check-duplicates` takes.
   **A keyed row that differs only in case (AU-262):** before a keyed row creates a plan, its keys are compared as
   the matcher compares them: an identifier value without regard to case, width or outer spaces, a code by its
   letters and digits. A row that shares such a key with a visible plan the matcher takes for it is held in the
   `review_queue`, whatever `on_keyless` says. It is never written over that plan: `keys_of` alone, as written,
   decides what is updated. Not seen: a key another writer gave an existing plan, or a plan restored, after the job
   first read the plans' keys.
   **Two imports at once (AU-174):** imports make plans one at a time. A row about to make one looks again inside
   its transaction, under that lock: for its keys (found → the row is handled as in step 4), or, keyless, for a
   plan of the same name (a match → `review_queue`), as the index learns of a plan only after its commit. A plan made
   at the same moment by a single `POST /api/plans`, or a keyless one under another name, is not seen.
6. **Events and audit are not bypassed:** create/update go through
   `streaming::create_in_tx` / `update_in_tx`, so the outbox event
   and the audit row are written exactly as for a single request, with
   the job's `requested_by` as actor and the job pid in the audit note.

### 5.1 `review_queue`

Does not exist yet; introduced by T-8 (second migration).

| Column | Notes |
|---|---|
| `pid`, timestamps | |
| `status` | `pending` \| `confirmed` \| `rejected` \| `auto_merged` (reserved) |
| `provenance` | `import` here; the existing intake/idea flows keep their own `provenance` strings and may adopt this table later |
| `candidate` | jsonb — the incoming `Plan`, as decoded |
| `matches` | jsonb — `[{pid, score, confidence}]` from the matcher |
| `job_pid`, `source_line` | where it came from |
| `resolved_by`, `resolved_at`, `resolution_pid` | set on confirm/reject |

Resolution endpoints (small, follow-on): `GET /api/plans/review-queue`,
`POST .../{pid}/confirm` (create as new, or merge into a named match via
the existing `merge_plans`), `POST .../{pid}/reject`. Reviewing is
`Action::Write`; confirming-as-merge is `Destructive`. The plan and the decision on the row are one transaction, and the
row is locked first: a row is decided once, and a second decision answers `409` (AU-110). A rejection writes its audit row
(`import_row_rejected`: the job and the line, not the candidate) in the same transaction (AU-159); a confirmation is on
record as the plan it creates. A confirmation looks again for the row's identifiers and owner code, as written, under the
lock imports make plans under, and answers `409` if a live plan has one: two held rows with one key do not make two plans
(AU-262). Such a row stays pending until it is rejected. A plan made by `POST /api/plans` at the same moment is not seen.

### 5.2 `bulk_job_rows`: what became of each row (AU-88)

A keyed row that creates or updates is idempotent (one held for review is queued again by each import), but a keyless row created with `on_keyless=create`
is not, and a job's counts and error report used to live only in the worker's
memory. So each row's outcome is a record, written in the **same transaction**
as the row's own writes (the plan, its event and its audit row; or the
review-queue item), or alone for a row that writes nothing (`unchanged`,
`failed`).

| Column | Notes |
|---|---|
| `job_pid`, `row_number` | **`UNIQUE (job_pid, row_number)`**: a row is recorded once |
| `outcome` | `created` \| `updated` \| `unchanged` \| `queued_for_review` \| `failed` |
| `plan_pid` | the plan the row created, updated or matched; null otherwise |
| `row_errors` | jsonb: the row's error records (§6), which carry no source value |

- A job that starts again (its worker died and the sweep re-queued it) reads its
  records, puts the last plan they name into the search index again (the worker
  may have died between a commit and its indexing), skips every recorded row,
  and goes on from the first row with no record.
- A record is written only while the worker's `claim_token` is still the
  job's, and the job row is locked `FOR SHARE` until the row's transaction
  ends. A worker whose lease the sweep has taken therefore writes nothing more:
  its transaction rolls back and it stops, and the worker that holds the lease
  goes on. The sweep's reclaim waits for a row in flight to commit, so the next
  worker reads that row as recorded. A row found already recorded under a lease
  still held is left as recorded, and is not written again.
- Only the last plan an earlier run wrote is indexed again: rows are written
  and indexed one after another, so no earlier row can be owed.
- The terminal counts and the error report are read from these records, so they
  cover the whole file whichever run processed a row. A job that ends `failed`,
  or is cancelled while it waits to start again, keeps the counts of its
  recorded rows and has no error report; its `rows_omitted` is not known (the
  file was not read again) and stays 0.
- The sweep deletes the records of a job that finished longer ago than the
  artifact TTL (`job_rows_deleted`); the counts stay on the job row.

## 6. The per-row error report

Downloadable as CSV or JSONL, one record per failed row:

`row_number, source_line, field, code, message`

- `row_number` is the 1-based ordinal among data rows; `source_line` is
  the physical line (they differ for multi-line CSV cells and for the
  CSV header).
- `code` is a stable machine string (`decode`, `validation`, `cycle`,
  `forbidden`, `search_unavailable`, `unmapped_field`, `conflict`,
  `unknown_pid`, `not_found`, `moved`, `internal`);
  `message` is for people. `field` may be empty for a whole-row failure.
- A row can produce several records (one per bad field).
- Counts reconcile (§2 invariant); a test asserts it.
- The report contains **no** source values beyond the offending field
  name, so it can be shared without leaking people references.

## 7. Artifacts and retention

Uploaded sources, exports and error reports are stored as **artifacts**
under a configurable directory (`PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR`),
addressed by id, with a TTL (`..._BULK_TTL_HOURS`, default 24) after which
a sweep deletes the file and nulls the column; the job row remains. The column
is nulled only once the file is gone: a removal that fails keeps it, is counted
`artifacts_kept`, and is tried again by the next sweep (AU-94).
Downloads are authenticated and re-checked against the caller's right to
read the job. This is the "artifact store" T-28e's scheduled runs reuse.

## 8. Export

Params: `masking_profile` (`masked` default | `full`), `include_soft_deleted`
(default `false`), and an optional filter (the same fields the saved
reports filter on: `kind`, `stage`, `status`, `name_like`).

- **Masked** (default) applies `privacy::mask_plan`: `lead_ref` dropped,
  owner organization fields partially hidden. Operational content is never
  masked. The file does not name the lead at all (no CSV column, no JSONL key),
  and **an import row that does not name `lead_ref` keeps the stored lead**
  (AU-252), whoever asks, so importing a masked bulk export removes none. The per-plan
  `GET /api/plans/{pid}/export` and `/masked` answers are not bulk files: they still carry `lead_ref: null`, and a
  row or edit made from one removes the lead. To remove a
  lead by import, name it as empty: `"lead_ref": null`, or a `lead_ref` column
  with a blank cell. That takes a caller who reads the plan in full, and a row
  that does not carry the owner still redacted (a redacted owner keeps the lead);
  a `full` export gives such a row. A masked file exported before this rule
  carries `lead_ref: null` or a blank cell, and still removes the lead of a plan
  with no owner: export it again.
- **`full`** requires `Action::Destructive` on the caller, because it
  carries people references (personal data).
- **`include_soft_deleted=true`** requires the same gate.
- Record-level ABAC applies per row: a plan the caller may not read is
  **omitted**, as `list`/`search` do (SEC-PPM-1), and counted
  `rows_omitted` in the job so a shortfall is explained.
- **Every export is audited** — a row in `audit_logs` per job with the
  profile, flags, filter and row count, **even when zero rows match**.
  This is the acceptance case the task names. The job's result file is
  published (its `result_artifact` and terminal status) in the same
  transaction as that audit row, so an export whose audit row could not be
  written is `failed` with no file to download (AU-92); a failed job never
  keeps a `result_artifact`, and the file such an export wrote is removed at
  once rather than at its expiry (a commit that fails is left to the expiry
  sweep, as it may have landed).
- Row order is `id` ascending, so two exports of unchanged data are
  byte-identical.

## 9. Codecs

- **JSONL** — one `Plan` JSON object per line; the lossless reference
  format. Round-trips exactly (a property test pins it).
- **CSV** — RFC-4180 (reusing `rules::csv_field`); header row required.
  Scalar fields are columns, each read as what it holds (AU-95): a text column
  (`name`, `owner_org_name`, `lead_ref`) is taken as
  written, outer spaces kept and JSON-looking text such as `[2026]` left as
  text; the natural key's columns (`code`, `owner_org_id`) are text too, never
  read as JSON, but trimmed, since a row is matched by the trimmed key; any other scalar cell is trimmed, and a `status` cell may be a tagged
  value such as `{"Custom":"Paused"}`; a blank cell is no value (over a found plan it clears that field, §5). **Every repeated or nested field**
  (`alternate_names`, `goals`, `keywords`, `tags`, `identifiers`,
  `same_as`, `relationships`) is one cell of **compact JSON**, so CSV is
  also lossless. Unknown columns are an `unmapped_field` error record per
  row (reported, never dropped silently), not a job failure.
- **Malformed input is refused, never read as something else** (AU-259). A key
  of a JSONL object that is no column is an `unmapped_field` error for that
  row. A CSV row with more cells than the header (an unquoted comma shifts the
  values) is a `decode` error for that row. A CSV header that names a column
  twice (blank names aside), or a carriage return outside quotes with no line
  feed after it (other than another CR or the end of the file), fails the job:
  nothing is read. A leading UTF-8 byte order mark is ignored in both formats.
  Not refused: a CSV row with fewer cells than the header; a key the plan format
  does not have inside a nested value; a key written twice in one JSONL object,
  of which the last is read.
- **Parquet** — export only, behind a cargo feature, later.

Format is chosen by the `format` param, falling back to the upload's
extension; a mismatch between declared and detected format fails the job.

## 10. Verifiable acceptance

Integration tests (Postgres, in the existing DB-gated suite):

1. **Idempotent re-import** — import a keyed file twice: the second job
   is all `unchanged`; plan count and audit-row count do not grow.
2. **Per-row error report** — a file with a bad row among good ones
   completes `completed_with_errors`; good rows land; the report names
   `row_number`, `source_line`, `field`, `code`; counts reconcile.
3. **Keyless dedupe → review** — a keyless row matching an existing plan
   lands in `review_queue` with `provenance = import`, no plan created.
4. **Masked vs full export** of a plan with a lead and owner org: masked
   hides them; `full` shows them and is refused without the gate.
5. **Zero-row export audited** — an export matching nothing still writes
   its audit record.
6. Plus: `Idempotency-Key` replay returns the same job; an unreadable
   plan is omitted and counted; a gate-locked plan update is an error
   row; the lease sweep re-queues a stale `running` job.
7. **A job whose worker died repeats no row** — an import of keyless rows
   is stopped after ten rows, re-queued by the sweep and finished by a second
   run: every plan exists once, and the counts and error report are those of
   the whole file (AU-88).

## 11. Delivery order

1. `bulk_jobs` migration, entity, pure `domain/src/bulk.rs` (codecs, row state
   machine, counters) with unit tests — no I/O.
2. Export (simplest end-to-end: job → worker → artifact → download).
3. Import without review (keyed upsert + error report).
4. `review_queue` migration + keyless path + resolution endpoints.
5. Artifact TTL sweep; OpenAPI entries; spec §9.8 / §10 updated from
   "deferred" to landed.

## 12. Open decisions for the owner

- **Artifact storage:** local directory (assumed above) vs object store.
  A directory is enough for a single-node deployment; a multi-node one
  needs shared storage or an object store.
- **Upload size cap** and row cap per job (suggest 50 MB / 100 000 rows).
- **Review-queue adoption** by the existing intake/idea `provenance`
  flows, or keep them separate.
- **Export `full` gate:** `Destructive` (assumed) or a dedicated
  attribute.

## Implementation notes (what differs from the design above)

- **`review_queue` is `review_queue_items`.** loco's `create_table` pluralizes
  table names; a singular name creates a different table than the SQL refers to.
- **Authorization is evaluated when the job is requested**, not in the worker
  (a background worker holds no claims). An export stores the plans the caller
  may read; `full` masking and soft-deleted rows need the destructive right.
- **Record-level stage policy is not applied per imported row** — an import is a
  destructive action at the guard instead. A gate-locked plan updated by an
  import is therefore *not* an error row, unlike the design's test 6.
- **Review resolution** offers `confirm` (create it) and `reject` (discard it);
  *merge into a match* is not implemented — reject, then use the merge endpoint.
- **Export filters** are `kind` and `name_like` (the design said the report
  filters; those are plans-collection reports).
- **The sweep** (`POST /api/plans/bulk-jobs/sweep`, admin) also re-queues
  `running` jobs older than a ten-minute lease; there is no ticker yet.
- **Not built:** Parquet export; multipart upload (the file is the raw body);
  a front-end.
