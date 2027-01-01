# Upgrade and migration guide

## How versions and migrations work

- A release is a tag `vX.Y.Z` (the API crate's version) and a container image
  with that tag in the registry; the release notes come from
  [`CHANGELOG.md`](../project-portfolio-management-service-with-rust/CHANGELOG.md).
  Deploy a **tag**, never `latest`, so a rollback is "deploy the previous tag".
  Take the tag from the changelog, not the highest number: `v0.4.0` (18 October 2026, marked withdrawn on GitHub) is older than `v0.1.0`, as the numbering started again; that version number is never reused.
- In the Compose stack the image comes from one of two places. **By default it is built from the checkout**, and it always has the same
  local name, so `git checkout` alone changes nothing: `podman compose build` must follow it. **Or it is a published one:** set
  `PPM_SERVICE_IMAGE=ghcr.io/project-portfolio-management/project-portfolio-management:X.Y.Z` in `.env` (no `v` in the image's tag) and,
  where the steps below build, pull the service and build only the rest. The database's and the interface's images are always built:

  ```sh
  podman compose pull api
  podman compose build postgres                    # with the interface: podman compose --profile ui build postgres ui
  ```

  Do not run `podman compose build` without names, or `up --build`, while `PPM_SERVICE_IMAGE` is set: it builds the service from your checkout
  and gives the result the registry's name, so you no longer know which one runs. Versions up to 0.3.1 do not read `PPM_SERVICE_IMAGE`: build those.
- The `compose.yaml` of the versions after 0.3.1 needs **Compose 2.24 or later** (`podman compose version`), for every command: an older one refuses the whole file, as
  it does not know the form of `env_file` in it. Check it before you check the new version out.
- The database schema is changed only by **migrations compiled into the binary**: SQL files, run by sqlx, which
  records each one in `_sqlx_migrations` with a checksum of its file (before the release that moved to sqlx,
  `sea-orm-migration` recorded them in `seaql_migrations`; see
  [Upgrading to sqlx migrations](#upgrading-to-sqlx-migrations)).
  Production does not migrate on start, on purpose: the service
  never changes the schema as a side effect of starting. You run the migration
  deliberately, as the one-shot `migrate` job in `compose.yaml`
  (`<service> db migrate`).
- Migrations are **forward-only in practice**. `db down` exists, but it removes
  structure (and the data in it) and is not a rollback plan, so it refuses to run
  outside `development` and `test`, as `db reset` and `db truncate` do. Rollback is
  a restore (below).
- Most migrations only add. The few that rewrite existing rows say so in the
  changelog (for example `m20261009_000049_oxford_spelling` renames the stored
  risk status `materialised` to `materialized`).

## Before you upgrade

1. **Read the changelog entries between your version and the target.** Look for
   **Breaking** and **Changed**. Recent examples that need action:
   - login enforcement is now **on by default** (set up a token verifier, or the
     service refuses to start);
   - `/metrics.prom` now needs a token (give the scraper one);
   - CORS is an allow-list (set `CORS_ORIGINS` if a browser app calls the API
     from another origin);
   - rate limits apply (raise them for a heavy integration, or put it behind a
     trusted proxy so clients are told apart);
   - the route `/api/prioritisation` is now `/api/prioritization`;
   - migration `m20261109_000109` (axa 0.9) makes the outbox a record that keeps
     every event and refuses changes: **stop every relay** (`EVENT_RELAY`) before it
     runs, and unset `EVENT_RETENTION_DAYS`. It **cannot be rolled back** with
     `db down`; to go back, restore the backup. Clients that retry a write under the
     same `Idempotency-Key` after a crash now get `409` for a day, not a minute;
   - axa 0.11 renames settings and health routes: follow
     [Upgrading to axa 0.11](#upgrading-to-axa-011) **before** the new image goes out;
   - axa 0.13 refuses a browser's cross-site write: read [Upgrading to axa 0.13](#upgrading-to-axa-013) if a browser on
     another origin writes to the API directly;
   - axa 0.14 adds a `tenant` column to the outbox in migration `20261115000114`, which **cannot be rolled back**:
     **stop every relay** (`EVENT_RELAY`) before it runs, and read [Upgrading to axa 0.14](#upgrading-to-axa-014);
   - axa 0.25 adds a column to the outbox in migration `20261206000123`: **stop every relay**, run `db migrate` before
     the new image's relay starts, and read [Upgrading to axa 0.25](#upgrading-to-axa-025);
   - axa 0.26 replaces two functions of the outbox in migration `20261219000133`: read
     [Upgrading to axa 0.26](#upgrading-to-axa-026);
   - axa 0.28 refuses some database addresses at the start, and replaces a function of the outbox in migration `20261225000147`:
     read [Upgrading to axa 0.28](#upgrading-to-axa-028) **before** the new image goes out;
   - migration `20261223000134` changes `director_packs` and `scheduled_job_runs`, and nobody can read or write them while it does: read
     [Scheduled work that is tried again](#scheduled-work-that-is-tried-again-au-138);
   - migration `20261223000135` builds two indexes on the audit trail, and writes wait while it does: read
     [Two indexes on the audit trail](#two-indexes-on-the-audit-trail-au-135) if yours has millions of rows;
   - migration `20261223000146` adds a column, a trigger and an index to `plans`, for the search index of each replica. Nobody can read or write plans while
     it runs: 0.06 seconds for 40,000 plans on a laptop. At the first start after it the service fills its search index once more, while it serves;
   - the service makes its search index again at its first start (AU-253). Until the fill ends, search and the duplicate check find only
     what it has filled so far. With `SEARCH_BOOT_REINDEX` off, run `task search_reindex` before the service starts. To go back to an
     older version, first delete everything in `SEARCH_INDEX_PATH`: it cannot write to the new index;
   - migration `20261223000145` builds three indexes on `plans`. Reads go on; every write to a plan waits until they are
     built (a `SHARE` lock). It took 0.13 seconds for 50,000 plans of 1.4 kB on a laptop. A write of a plan then costs more: for 20,000 plans of about 1 kB, 212 ms
     and not 149 to insert them, 159 to 179 ms and not 63 to 109 to update them all;
   - **`PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULED_RETENTION_APPLY=on` now deletes.** Until now `on` was read as off, so the scheduled
     `retention_purge` job only counted. It now removes records past their period, as it did for `true`, `yes` and `1`. This
     concerns you if `SCHEDULED_JOBS` names `retention_purge` and `SCHEDULER_MINUTES` is set. **Before the new version starts:**
     - to see what would go, run the task without `apply:true`. It deletes nothing, and prints for each table the period and how
       many records are past it (`matched`). The version you have now can do it too:

       ```sh
       podman compose run --rm --no-deps api /app/project-portfolio-management task retention_purge
       ```

     - to keep the dry run, set it to `off` or take the line out. To keep records longer, set their period
       (`RETENTION_<RULE>_DAYS`, in [Deployment](deployment.md)).

     What is deleted comes back only from a backup. A word that is neither on (`on`, `1`, `true`, `yes`) nor off (`off`, `0`,
     `false`, `no`) used to be a dry run and now **stops start-up**; the log names the setting;
   - where `PROJECT_PORTFOLIO_MANAGEMENT_REGISTER_REQUIRED` is on, committing a proposed booking
     (`POST …/allocations/{a_pid}/commit`) and giving a committed placeholder a person (`POST …/allocations/{a_pid}/resolve`) can now
     answer `422 register_incomplete`. The answer names the code and not the details. `GET /api/register-completeness` lists the
     programmes you can read and what is missing in each: complete them first. Bookings that are committed already stay as they are;
   - migrations move from `sea-orm-migration` to sqlx: the first `db migrate` copies the history, and from then
     on an older image must not run against the database: read
     [Upgrading to sqlx migrations](#upgrading-to-sqlx-migrations).
2. **Take a backup and check it restores** ([Backup and restore](backup-and-restore.md)):
   `scripts/backup.sh`, then `scripts/restore-test.sh`. Do not upgrade without a
   backup you have seen restore.
3. Check free disk space (the database grows during a migration that rewrites a table).
4. Note the current tag so you can go back.

## Upgrading to 0.5.0

From 0.4.4. Take the backup above first, and **run the migration before you start the new service**.

- **Database.** Migration `20261230000148` rebuilds the outbox's `axa_outbox_owed_line` index and replaces two guard
  functions. The relay of axa 0.31 does not connect to the older ones: the service starts, but the relay sends nothing
  until the migration has run. Allow time for the index on a large backlog. Check the unique indexes on `axa_queue`
  first; see axa's `help/upgrading-to-0.31`.
- **Search index.** It is made again and filled at the first start; the time on a large registry was not measured.
  Before going back to an older version, delete the index directory's contents.
- **Settings.** `EVENT_TRANSPORT` must be `memory` or `outbox`: any other value now stops the start. Load the new
  Prometheus alert rules (`PpmEventRelayNotRunning`). The images carry no health check: pass `--health-cmd` as in
  [the deployment guide](deployment.md).
- **Bulk import.** A row changes only the columns or keys it has; a stated empty value clears. A masked bulk export has
  no `lead_ref` column or key; a masked file exported by an earlier version still removes the lead of a plan with no
  owner, so export again. Extra CSV cells, unknown JSONL keys, a repeated CSV header, CR-only line ends, a query
  parameter the import does not have (`dry_run` above all) and a `pid` that names no live plan are refused.
  Placeholders such as `N/A` or `TBD` are no longer keys, so a row that has only those is treated as keyless. A key that
  differs from a plan's only in case (or, for codes, punctuation) is held for review; confirming a held row answers
  `409` when a plan has one of its keys.
- **Other API answers.** `GET /api/capacity/utilization?by=plan` answers a list, one figure for each plan, and
  `window_days` outside 1 to 366 is `422`. A second verdict step on a review, or a second promotion of a canvas item, is
  `409`. `PUT /api/capacity-commitments` keeps a `delivered_fte` or `note` that the body leaves out; send `null` to
  remove it. A cut CSV time report says so in `x-report-truncated` and in its file name.
- **Figures and jobs.** Smart Scores of plans linked to objectives change, and so may ranked queues, scenario drafts
  and frontier values. Critical marks on a schedule follow the link types, and may differ; the drum proposal's reason
  may name a later period; check-duplicates and a bulk import may report matches they did not before. A weekly digest run with a recipient it cannot address or tell now fails.

## Upgrade (Compose)

```sh
git fetch --tags && git checkout vX.Y.Z          # the version you chose
podman compose build                             # build it; with the interface: podman compose --profile ui build
podman compose run --rm migrate                  # apply the new migrations, then it exits
podman compose up -d --wait api                  # start the new version; with the interface: podman compose --profile ui up -d --wait
curl -fsS http://localhost:1241/_health/ready
podman compose exec api /app/project-portfolio-management --version # the version you chose
```

There is a short outage while the old container stops and the new one starts; a
migration that holds locks lengthens it. Plan a window.

Check the result:

```sh
podman compose run --rm --no-deps api /app/project-portfolio-management db status   # all migrations applied
podman compose logs --tail=50 api                                                  # no errors and no `refusing to start`
```

Then smoke-test as a real user: sign in, open the portfolio, open a plan, open a
chart page, upload and download a file. Watch the logs and the `429` and `5xx`
rates for the first hour.

## Gate reviews that may have been recorded as approved by mistake (AU-124)

Before December 2026, in any language but English, the decision box on a plan's governance page started blank, and a review
sent without touching it was recorded as approved. The language is not stored, so these reviews cannot be told apart for
certain. The query below only reads. It lists the approved reviews with no conditions and no approver, which is how the page
recorded them. Look at the ones dated before your upgrade, and ask the person named as actor what they meant. Approvals made
in English appear too, and an empty actor means that no matching audit entry was found. Nothing is repaired automatically:
record a new gate review with the right decision, and check the plan's stage.

```sql
BEGIN TRANSACTION READ ONLY;
SELECT g.decided_at, p.name AS plan, g.plan_pid, g.gate, a.actor,
       a.snapshot->>'from_stage' AS from_stage, a.snapshot->>'to_stage' AS to_stage, p.stage AS stage_now
FROM gate_reviews g
JOIN plans p ON p.pid = g.plan_pid
LEFT JOIN LATERAL (
  SELECT l.actor, l.snapshot
  FROM audit_logs l
  WHERE l.entity_pid = g.plan_pid
    AND l.action = 'gate_reviewed'
    AND l.snapshot->>'gate' = g.gate
    AND l.snapshot->>'decision' = g.decision
    AND l.created_at BETWEEN g.decided_at - interval '1 minute' AND g.decided_at + interval '1 minute'
  ORDER BY abs(extract(epoch FROM l.created_at - g.decided_at))
  LIMIT 1
) a ON true
WHERE g.decision = 'approved' AND g.conditions IS NULL AND g.approver_ref IS NULL AND p.deleted_at IS NULL
ORDER BY g.decided_at DESC;
COMMIT;
```

## Scheduled work that is tried again (AU-138)

Migration `20261223000134` takes an `ACCESS EXCLUSIVE` lock on `director_packs` (a constraint, which does not read the rows already
there) and on `scheduled_job_runs` (an empty column) and holds both until it ends: reads and writes of the two tables wait. The work
itself is short, as it rewrites no table and changes only the scheduled drafts whose origin was missing. What can take long is
the wait for the locks: a transaction that has read either table, a backup among them, holds the migration up, and every later
statement on the table queues behind it. Do not run it beside a backup. With `DB_STATEMENT_TIMEOUT_MS` set, the migration gives
up after that time and changes nothing; run it again.

Rolling it back takes the same lock on the same two tables, and drops `work_attempts` with the count of attempts under way.

## Two indexes on the audit trail (AU-135)

Migration `20261223000135` builds two indexes on `audit_logs`. It holds a `SHARE` lock on the table until both are built: reads go on,
and **every write that is audited, so nearly every write, waits**. On a laptop 1.5 million rows (1 GB) took 1 to 5 seconds, and the
indexes took 114 MB. With `DB_STATEMENT_TIMEOUT_MS` set, a write that waits longer than it is refused and changes nothing.

If your table is large and the service must keep writing, build them before the upgrade, in `psql`, one statement at a time and outside
a transaction:

```sql
CREATE INDEX CONCURRENTLY audit_logs_by_entity ON audit_logs (entity_pid, id DESC);
CREATE INDEX CONCURRENTLY audit_logs_by_action ON audit_logs (action, created_at);
SELECT indexrelid::regclass FROM pg_index WHERE NOT indisvalid;   -- must show neither
```

An index in the last answer was interrupted: `DROP INDEX` it and build it again, as the migration goes by the name alone. When both are
there it builds nothing.

Rolling it back (`db down`) drops both under an `ACCESS EXCLUSIVE` lock on `audit_logs`: it is quick once it has the lock, but it waits
for every transaction that has touched the table, and meanwhile nothing that reads or writes the audit trail goes on. To avoid the
wait, run `DROP INDEX CONCURRENTLY audit_logs_by_entity;` and the same for `audit_logs_by_action` in `psql` first.

## Upgrading to axa 0.11

The release that moves the service to axa 0.11 reads none of the old names below, and answers `404` on the old health
routes. Do these first, in every environment, then deploy. Each item names the old and new name.

1. **Rename the settings** in every `.env` file, `compose.yaml` override, Kubernetes `ConfigMap` or `Secret`, and CI
   job. The service **refuses to start** while an old name in the first three rows is set without its new one, and says
   which; nothing falls back to a default database.

   | Old | New | Left alone |
   |---|---|---|
   | `DATABASE_URL` | `DB_URL` | refuses to start, naming `DB_URL` |
   | `LOCO_ENV` | `APP_ENV` | ignored: the service runs as the build's environment unless `APP_ENV` is set |
   | `BODY_LIMIT_BYTES` | `HTTP_REQUEST_BODY_LIMIT_BYTE_COUNT` | refuses to start, naming the new name |
   | `HEADER_READ_TIMEOUT_SECONDS` | `HTTP_REQUEST_HEADER_READ_TIMEOUT_SECONDS` | refuses to start, naming the new name |
   | `HTTP_CSP` | `HTTP_CONTENT_SECURITY_POLICY` | nothing: this service sends its own policy and never read either |
   | `DATABASE_URL` for `scripts/backup.sh` and `scripts/restore-test.sh` | `DB_URL` | the script stops, naming `DB_URL` |
   | `RESTORED_DATABASE_URL` (set by `scripts/restore-test.sh -t`) | `RESTORED_DB_URL` | a `-t` command that reads the old name gets nothing |

   Check each environment before you deploy: `<service> check` with that environment's settings exits non-zero, naming
   the setting, if one is still old.
2. **Repoint every probe before upgrading.** Liveness on `/_ping` or `/_health` goes to `/_health/live`; readiness on
   `/_readiness` goes to `/_health/ready`; add a startup probe on `/_health/startup` if the service is slow to boot. The
   same for load balancers, uptime checks and any `--health-cmd` or Compose `healthcheck` you pass (the image
   carries none of its own; [health checks](deployment.md#health-checks)). The old routes answer `404`, or `401` with login on, so a probe left on one restarts the
   container again and again or never marks it ready. The new routes do not exist on the old version either, so repoint
   in the same change that deploys the new image (and back again if you roll back).
3. **Set `SHUTDOWN_DRAIN_SECONDS` on Kubernetes** (0 by default, which keeps the old behaviour): a little above the
   time the cluster takes to remove a pod from the Service. Readiness answers `503` `shutting_down` from the moment
   shutdown begins, and `terminationGracePeriodSeconds` must exceed the drain plus `SHUTDOWN_TIMEOUT_SECONDS`,
   and 22 seconds more with the event relay on.
4. **Count `5xx`, not `500`, in alerts.** A database that cannot serve for now (no free connection, a lost connection,
   a read-only, shutting-down or full server) answers `503` `unavailable` with `Retry-After: 5`. The shipped alert
   (`operations/prometheus/alerts.yml`) already counts `5..`.
5. **Expect the new response headers**: a response that sets a cookie is `no-store`, and credential headers are marked
   sensitive so no layer logs them. The service's own `cross-origin-opener-policy`, `cross-origin-resource-policy` and
   `permissions-policy` are unchanged, except that `permissions-policy` now also turns off `browsing-topics`.

No migration comes with the axa 0.11 change, so going back is redeploying the previous tag, with the old names and
probes restored.

## Upgrading to axa 0.13

The release that moves the service from axa 0.11 to 0.13 renames no setting and changes no route. Three things behave
differently:

1. **A browser's cross-site write is refused.** A `POST`, `PUT`, `PATCH` or `DELETE` that a browser marks
   `sec-fetch-site: cross-site`, or that carries an `origin` that is not the API's own host, is `403`, code
   `cross_site_write_refused` or `origin_mismatch`. A request with neither header passes, as from a server, a script
   or the UI's own proxy, which no longer passes those headers on. A browser page on another origin that writes to
   the API directly passes once that origin is in `PROJECT_PORTFOLIO_MANAGEMENT_CORS_ORIGINS`, as it must already be
   for the page to read the answer. Check your logs for writes that carry an `Origin` before you deploy.
2. **A compressed request body is decoded** (`gzip`, `deflate`, `br`, `zstd`), and the body limit counts the decoded
   bytes, so a small body that expands past `HTTP_REQUEST_BODY_LIMIT_BYTE_COUNT` is `413`. An encoding the service
   cannot decode is `415`.
3. **`DB_URL` may come from a file** named by `DB_URL_FILE`, as a mounted secret is. Setting both, or naming a file
   that cannot be read, stops the boot in every environment. Every database connection is named in
   `pg_stat_activity` (`DB_APPLICATION_NAME`, the database name by default).

No migration comes with the axa change, so going back is redeploying the previous tag. The same release carries
migrations `20261114000110` to `20261114000112` (RE-7, RE-1, RE-8), which add tables and columns only, each with a
down file.

## Upgrading the Compose stack: a name of its own (PR-4)

`compose.yaml` no longer calls every installation `local-stack`. Add `PPM_DEPLOYMENT_ID` to your `.env` **before any
`podman compose` command of this version**, or `migrate` and `api` refuse to start.

1. **See whether your database has a name.** `podman compose exec postgres psql -U ppm -d project_portfolio_management -c
   'SELECT deployment_id FROM deployment'` shows it. An error that there is no such table, or no row, means that it has none yet:
   it takes the name you set at the first start after the migrations, so check that setting by hand.
2. **If it is `local-stack`**, set `PPM_DEPLOYMENT_ID=local-stack` to go on as before, and finish the upgrade. With more than one installation,
   then [give each a name of its own](deployment.md#give-a-deployment-another-name).

### Background job worker runs by default (AU-212)

The service container image now starts with `start --all`, running the HTTP API and the PostgreSQL-backed job queue
worker in the same process. Earlier images ran `start` only, leaving bulk imports and exports in `queued` state.
Before upgrading to this image, inspect `bulk_jobs` for old `queued` rows, because the worker will execute them as
soon as the new container starts. Deployments that prefer separate replicas can override the command to `start` on
API replicas and `start --worker` on worker replicas.

### Moving PostgreSQL 19 from Alpine to Debian

The PostgreSQL 19 container image (`ci/postgres-tls/Containerfile`) now uses Debian 13 (glibc) and initializes fresh
clusters with PostgreSQL 19's builtin libc-independent `C.UTF-8` locale provider. Because Alpine (musl) and Debian
(glibc) sort text differently, the entrypoint refuses to start on an existing volume whose `LC_COLLATE` is a non-`C`
locale such as `en_US.utf8`.

1. On the previous release image, take a verified backup with `scripts/backup.sh`.
2. Stop the stack and create a fresh `postgres-data` volume (keep the old volume until verification passes).
3. Start the new `postgres` image and restore the backup into the fresh volume with `scripts/restore.sh`.
4. Confirm the service starts cleanly and passes `/_health/ready`.

## Upgrading the Compose stack: two secrets of their own (AG-21)

`compose.yaml` no longer makes the cursor key and the cache's password from `POSTGRES_PASSWORD`. Add both to your `.env`
**before any `podman compose` command of this version**, `run --rm migrate` included, which starts the cache first:

1. **`PPM_REDIS_PASSWORD`**: letters, digits and `_ . ~ -` only. The cache holds nothing that must be kept, so a new value is safe.
2. **`PPM_CURSOR_KEY`**: 32 characters or more. If you never set it, the key was `local-stack-cursor-key-` and your database
   password; a new one makes cursors already handed out answer `422`, so a client in the middle of a list starts again.
3. **`postgres`, `api` and `ui` now have CPU and memory limits** ([the deployment guide](deployment.md#first-start)). Set your own first
   if yours use more: look with `podman stats`.

## Keys in Redis carry the deployment's name (SA-21)

The service puts its `DEPLOYMENT_ID` into every key it writes to Redis. Nothing has to be moved: cached answers live 30 seconds and the old keys
expire by themselves. While replicas of the old and the new version run side by side, a change made through one can be missing from an
answer cached by the other for up to those 30 seconds.

Where the operator interface keeps its sessions in Redis (`OIDC_SESSION_STORE=redis`), give it `PPM_DEPLOYMENT_ID` too, in the same form. Everyone
signs in again once, so choose the moment, and change every replica together. In Compose the interface takes the name from the same
`.env` as the service, so with sessions in Redis this happens at the next `up`. The old sessions stay in Redis, tokens included, until
they end (`OIDC_SESSION_HOURS`), and signing out no longer removes them: delete the keys `ppm:sess:*` once the change is made. The keys of a name
you leave are `ppm:<name>:sess:*`. Without the setting its keys stay as they were. If your Redis user is limited
to some keys, `ppm:*` still covers all of them.

## Upgrading to axa 0.28

The release that moves the service from axa 0.27.1 to 0.28 renames no setting and changes no route. It is a security release.
**Check these before the new image goes out**, as neither `start` nor `db migrate` runs with either of them. They hold for every `APP_ENV` but
`development` and `test`. The service's `check` command with the deployment's settings shows both, and connects to nothing:

1. **A `DB_URL` without TLS must stay on this machine in every part.** It is refused if its address, its `host` or its
   `hostaddr` names another machine; a `hostaddr` is this machine only as `127.0.0.1` or `::1`. Where `sslmode` and `ssl-mode` are both
   given, or either is repeated, each must demand TLS (`require`, `verify-ca` or `verify-full`).
2. **`PGHOSTADDR` naming another machine** (anything but `127.0.0.1` or `::1`) is refused beside a local PostgreSQL `DB_URL` without TLS. Unset it, or demand TLS.

`DB_ALLOW_INSECURE=true` lets both through, as it did before for an address without TLS: do not set it to get past this, but for a network you trust.
The address in `compose.yaml` demands TLS and is not concerned.

And these are worth knowing:

- **Migration `20261225000147`** replaces the trigger function that lets a payload of the outbox be blanked only once its event is erased. A
  database role that may make temporary tables could get round it before. It rewrites no table, and either version of the service works
  with either version of the function, so nothing need stop for it. Run it in the same deployment: nothing at the start can tell that the old one
  is still there. Going back to the version before needs the backup, as for any migration ([Roll back](#roll-back)).
- **When the file of `DB_URL_FILE` cannot be read**, the message has the name of the setting and no longer the path.
- **In the log**, control characters in the errors that axa logs for a request are spaces.

## Upgrading to axa 0.26

The release that moves the service from axa 0.25.0 to 0.26.1 renames no setting and changes no route.

1. **Migration `20261219000133`** replaces the two trigger functions that keep `axa_outbox_owed`. It rewrites no table, and either
   version of the relay works with either version of the functions, so a relay need not stop for it. If you come from before axa 0.25,
   its own step to stop every relay still holds. Going back to the version before needs the backup, as for any migration
   ([Roll back](#roll-back)). If a database role other than the owner of these tables makes triggers with the two functions, grant it
   `EXECUTE` on them: the migration takes it from `PUBLIC`.
2. **The job queue adds `axa_schedule.ended_at` itself** when the service connects, so the database user needs the right to alter that
   table, as it needed to create it.
3. **A relay opens one database connection more**, for its heartbeat. Count it if the server's connections are nearly all taken.
4. **The `413` for a compressed request body** that is too large has the problem document as its body, with the code `payload_too_large`, as any
   other. The status is as before.
5. **An access policy may say `mask:<group>`** (authentication-verifier 0.10). This service has one masked view of a plan and no groups of
   fields, so any such obligation gives that view, and so does `Mask` in any case. The version before ignored both and showed the whole record.
6. **`ring`'s TLS provider is no longer linked.** Connections already used `aws-lc-rs`.

## Upgrading to axa 0.25

The release that moves the service from axa 0.24.1 to 0.25.0 renames no setting and changes no route or answer.

1. **Migrations `20261206000123` and `20261207000124`** add `axa_outbox_owed.sending_since` and recreate
   `axa_outbox_owed_line` on `(topic, key, tenant, id)`. **Stop every relay** (`EVENT_RELAY`), run
   `db migrate`, then start the new image. Without the column the new relay cannot connect, logs "cannot reach the
   outbox" and sends nothing. A relay of the old version sets no publishing mark.
2. **The job queue adds `axa_queue.safe_to_repeat` itself** when the service connects, so the database user needs the
   right to alter that table, as it needed to create it. A bulk job lost with its worker is still queued again or failed.
   A job queued before the upgrade is held in `needs_review` if its worker is lost.
3. **The database connection now uses `aws-lc-rs`** and offers the post-quantum hybrid key exchange.

## Upgrading to axa 0.24

The release that moves the service from axa 0.20 to 0.24.1 (through 0.21, 0.22 and 0.23) renames no setting of the
service's own, changes no route or answer, and adds no migration. `axa`, `axa-test` (0.15.1) and five axa crates
change: `axa-idempotency-key` 0.3.0, `axa-postgres-job-queue` 0.7.0, `axa-transactional-outbox` 0.4.1,
`axa-request-rate-limit` 0.3.4 and `axa-openapi-docs` 0.1.1. The job queue's and the outbox's tables are the same, so
the relay need not be stopped.

1. **axa refuses its own old setting names in production** (axa 0.21): `DATABASE_URL`, `BODY_LIMIT_BYTES`,
   `HEADER_READ_TIMEOUT_SECONDS`, `HTTP_CSP` and `LOCO_ENV`. The service already refused the first three in every
   environment when their new names are unset; `HTTP_CSP` and `LOCO_ENV` are new to the refusal. Run
   `service check` with the deploy configuration before deploying; elsewhere each is a warning it prints.
2. **A task's configuration leaves out the settings only a server reads** (axa 0.23, `config::LISTENER_ONLY`), so a
   setting such as `CORS_ALLOWED_ORIGINS` cannot stop `service task …`. `start` reads them as before.
3. **The job queue refuses a setting out of range** at connect where it held it to a limit (axa 0.22). The service
   uses the queue's defaults, which are in range.
4. **No request time limit is still the default**, now stated in the service's `Defaults`
   (`request_timeout_seconds: Some(0)`, axa 0.23); `REQUEST_TIMEOUT_SECONDS` still sets one.
5. **For developers**: `axa-test` names its Postgres template from a SHA-256 of the migrations (0.22), so each
   developer's template is built again once.

Going back is redeploying the previous tag; nothing is written that the old version cannot read.

## Upgrading to axa 0.20

The release that moves the service from axa 0.19 to 0.20 renames no setting, changes no route or answer, and adds no
migration. Only `axa` and `axa-test` (0.11) change.

1. **Zstd is behind axa's `zstd` feature, off by default.** The service does not enable it: no client of the service is
   known to send `content-encoding: zstd` bodies, and a browser that accepts Zstd also accepts Brotli and gzip, which
   are unchanged. A `zstd` request body is now a `415` problem, and a caller asking for `zstd` alone gets an
   uncompressed answer. A deployment whose clients send Zstd needs the feature turned on in `Cargo.toml` and a rebuild.

The same release carries migration `20261118000116` (a KPI's scorecard-template key), which adds one nullable column
with a check, with a down file; existing KPIs keep a null key.

## Upgrading to axa 0.19

The release that moves the service from axa 0.17 to 0.19 (through 0.18) renames no setting, changes no route or
answer, and adds no migration. Only `axa`, `axa-postgres-job-queue` (0.6.0) and `axa-test` change; the outbox,
idempotency and rate-limit crates are the same versions.

1. **The job queue's times are `jiff` values inside axa.** The queue stores times as before, on the database's clock in
   UTC, and still evaluates cron schedules in UTC, so its tables do not change and there is nothing to run by hand.
2. **axa no longer brings `chrono`** into the service: `croner` and axa's own `sqlx` features leave it out. The
   service still uses `chrono` itself until its own move to `jiff`.
3. **0.18's HTTP-client change does not apply**: the service does not enable axa's `http-client` feature, and
   `reqwest` is unchanged.

## Upgrading to axa 0.17

The release that moves the service from axa 0.15 to 0.17 (through 0.16) renames no setting, changes no route or
answer, and adds no migration:

1. **Rust 1.99 is the minimum** for the service and its migration crate (`rust-version`), as axa 0.17 needs it. The
   pinned toolchain is 1.100, so a build changes nothing; only a build on an older toolchain is refused. The matcher
   builds no axa crate; it was at 1.97 and is now 1.98 too, so every crate shares one minimum.
2. **The job queue listens for new jobs.** `Queue::connect` adds the `axa_queue_notify` trigger at boot, each statement
   safe to repeat, so there is nothing to run by hand, and an idle worker starts a queued job at once instead of at the
   next poll. The queue holds **one more connection** from its pool to listen: size `DB_MAX_CONNECTIONS` (20 by default) for it.
   A retry now waits a random time in the upper half of its backoff, and a job whose heartbeat cannot report stops
   before another worker may take it.
3. **`service health [--ready] [--port PORT]`** asks the server running on this machine for `/_health/live` or
   `/_health/ready` and exits non-zero unless it answers in 5 seconds, for an image with no `curl`. It connects to
   nothing else, so it is answered before the configuration is built.
4. **A trailing slash on a mounted path is a `308`** to the path without it (`/api/plans/` to `/api/plans`), keeping the
   method and body; a client that got a `404` for it now follows the redirect.
5. **An idempotent replay sends every value of a repeated header.** The outbox is unchanged
   (`axa-transactional-outbox` stays at 0.4.0), so the relay need not be stopped. The rate limit is the in-memory one,
   so 0.17's new keys for a shared limit do not apply.

## Upgrading to axa 0.15

The release that moves the service from axa 0.14 to 0.15 renames no setting, changes no route or answer, and adds
no migration of its own:

1. **The job queue has a `unique_key` column and an `axa_queue_unique` index, and `axa_schedule` has a `cron`
   column.** The service adds them itself at boot (`Queue::connect`, as for 0.14's `tenant`), each statement safe
   to repeat, so there is nothing to run by hand. The service queues no unique job and no cron schedule, so no job
   behaves differently.
2. **The outbox is unchanged** (`axa-transactional-outbox` stays at 0.4.0), so the relay need not be stopped.

The same release carries migration `20261116000115` (organization short names and names in other languages), which
adds two columns, with a down file.

## Upgrading to axa 0.14

The release that moves the service from axa 0.13 to 0.14 renames no setting and changes no route or answer. axa 0.14
adds tenants to its outbox and job queue, which this service, being single-tenant, does not use:

1. **The outbox has a `tenant` column** on `axa_outbox_events` and `axa_outbox_owed`, and a second form of
   `axa_outbox_fingerprint` that covers it. Migration `20261115000114` adds them: it runs the outbox crate's
   0.4.0 `SETUP_STATEMENTS`, each safe to repeat, so on the existing tables it adds only what is missing. The relay
   (`Outbox::connect_existing`) refuses tables without them, so **stop every relay before the migration runs** and
   start the new image's after. Events already written, and every event this service writes, have no tenant and keep
   their fingerprints. The migration **cannot be rolled back** (the outbox's tables refuse every change): to go back,
   restore the backup.
2. **The job queue has a `tenant` column**, which the service adds itself at boot (`Queue::connect`), with no
   migration.
3. **`HTTP_LOG_TENANT`** (no prefix, off by default) would add a `tenant` field to every request's log span. With it
   off, logs are as they were; there is no tenant to log here.

The same release carries migration `20261115000113` (product family colours), which adds a table only, with a down
file.

## Upgrading to sqlx migrations

The release that moves migrations from `sea-orm-migration` to sqlx changes no table, column, index, trigger or
row. Each old migration is now a SQL file holding exactly the statements it ran, frozen; what changes is where the
history is kept.

**Take a backup first, and check it restores** (`scripts/backup.sh`, then `scripts/restore-test.sh`). Then run the
`migrate` job as for any upgrade.

**What happens on the first `db migrate`** (or the first boot, in an environment that migrates at boot, which
production does not):

1. In one transaction, every migration recorded in `seaql_migrations` is copied into a new table,
   `_sqlx_migrations`, marked applied, with the checksum of its frozen file and the time SeaORM recorded. Nothing
   is run again. `seaql_migrations` is left as it is, and is never written again.
2. If `seaql_migrations` names a migration this binary does not know (the database was migrated by a newer
   version), the step **refuses** and changes nothing: the error names the migrations. Run the newer version, or
   restore the backup taken before it.
3. Then sqlx applies whatever is still pending, each migration in its own transaction, as before.

The copy happens once: when `_sqlx_migrations` already exists it is the history, and a second run changes nothing.
`db status` reads `seaql_migrations` on a database not yet copied, so it shows the same list before and after.

Check the result:

```sh
podman compose run --rm --no-deps api /app/project-portfolio-management db status       # every migration Applied
psql "$DB_URL" -Atc "select count(*), count(*) filter (where execution_time = 0) from _sqlx_migrations"
```

The second count is the migrations copied from `seaql_migrations` (they record no run time); any others were run
by sqlx.

**This is one-way.** An image from before this release reads only `seaql_migrations`. Once this release has
applied a new migration, or rolled one back with `db down` (in development or test), `seaql_migrations` no longer
says what the schema is, and an older image would run migrations against a schema that already has them, or skip
ones it lacks. **Going back to an older image needs the backup** taken before the upgrade (below). Until a new
migration has been released and applied, the schema is the same either way, but restore anyway rather than rely
on it.

`db down` refuses the same migrations as before (today only `m20261109_000109_axa_outbox_record`, with the same
reason), and rolls back the others with their frozen down files; it still runs only in development and test.
`db reset` drops both history tables with everything else and builds the schema with sqlx.

## Roll back

Go back to the previous version and, if the new version applied
migrations, **restore the backup you took before the upgrade**:

```sh
podman compose stop api                          # with the interface: podman compose --profile ui stop api ui
# Restore the pre-upgrade backup now (backup-and-restore.md, "Restore"), all but the step that starts the service.
# Do it before the checkout: it needs this version's scripts/restore.sh.
git checkout vX.Y.Z                              # the version you ran before
podman compose build                             # build it again: the local image is still the new version; with the interface: podman compose --profile ui build
podman compose up -d --wait api                  # with the interface: podman compose --profile ui up -d --wait
podman compose exec api /app/project-portfolio-management --version # the version you ran before
```

**Take the interface with you.** Its image has one local name for every version too, and `build` and `up` without `--profile ui` pass it over: the new
interface would go on running against the old service.

**Back to 0.3.1 or earlier, your settings need a file more.** The `compose.yaml` of those versions does not read `.env.service` and `.env.ui`, and says
nothing about it: every setting in them would be off, handling marks and the sign-in provider among them. Before the `up` above, put this in
`compose.override.yaml` beside `compose.yaml` (add it to the file if you have one), and leave out a service whose file you do not have:

```yaml
services:
  migrate:
    env_file: [.env.service]
  api:
    env_file: [.env.service]
  api-dev-insecure:
    env_file: [.env.service]
  ui:
    env_file: [.env.ui]
```

`podman compose config` then shows your settings under `api`; its output holds your secrets. Settings that the older version does not know do nothing in it.
You can leave the lines in when you upgrade again.

Without the build (or, with `PPM_SERVICE_IMAGE`, the earlier version's name in it), the new version starts again and migrates the restored
database again.

If the upgrade applied **no** migration (the changelog says so, and
`db status` showed nothing new), you can redeploy the previous tag without a restore. The release that moved to
sqlx migrations is the exception: going back across it needs the restore (see
[Upgrading to sqlx migrations](#upgrading-to-sqlx-migrations)).

Anything written after the backup is lost on a restore; export it first if it matters.

## Running a migration by hand

```sh
podman compose run --rm --no-deps api /app/project-portfolio-management db status    # what is applied; changes nothing
podman compose run --rm migrate                                                       # apply all pending
```

`--no-deps` matters: `api` depends on the `migrate` job, so without it the first command would apply them too.

If a migration fails, its transaction rolls back, so the
database is left at the last good version (each migration is its own transaction); read the error, fix the cause (for
example a duplicate that a new unique index rejects), and run it again. A
failure that leaves the schema half-changed is the case for a restore.

## Upgrading PostgreSQL itself

Major versions: dump with `scripts/backup.sh`, start the new server, restore
with `scripts/restore.sh`, then run `scripts/restore-test.sh` against it. Use
client tools of the **new** major version for the restore.

### PostgreSQL 18 to 19 in the Compose stack (December 2026)

The images moved to PostgreSQL 19 on 10 December 2026. A 19 server does not read what 18 wrote, so on the old volume the `postgres` container refuses to
start and says why. Upgrade with a backup, a **new volume**, and a restore. The old volume is not touched, so it is the way back until you delete it.
Its name is `project-portfolio-management_postgres-data` (`podman volume ls` shows it; the first part is another if you set `COMPOSE_PROJECT_NAME`).

**1. Back up, with the old version still checked out.** Stop the service first, so that nothing is written after the backup:

```sh
podman compose stop api ui
export DB_URL=postgresql://ppm:$POSTGRES_PASSWORD@localhost:5432/project_portfolio_management
export PG_DUMP="podman compose exec -T postgres pg_dump" PSQL="podman compose exec -T postgres psql"
export ARTIFACT_TAR_CMD="podman run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges --user 1000:1000 -v project-portfolio-management_ppm-artifacts:/artifacts:ro --entrypoint tar project-portfolio-management-postgres:local -C /artifacts -cz ."
scripts/backup.sh -o /backups
BEFORE=/backups/ppm-backup-...                             # the directory it printed
podman compose down                                        # never with -v, which deletes the volumes
```

**2. Give PostgreSQL 19 a volume of its own.** Put this in `compose.override.yaml`, which Compose reads by itself, and keep the file: it is how the
stack finds its database from now on.

```yaml
volumes:
  postgres-data:
    name: project-portfolio-management_postgres-data-19
```

**3. Start the new version's database and restore into it.** The uploaded files are on another volume and stay as they are, so only the database is restored
(`restore.sh` prints a note that the backup holds files too):

```sh
git checkout vX.Y.Z                                        # the new version
podman compose build                                       # with the interface: podman compose --profile ui build
podman compose up -d --wait postgres
export PG_RESTORE="podman compose exec -T postgres pg_restore" RESTORE_FROM_STDIN=1
unset ARTIFACT_UNTAR_CMD
scripts/restore.sh "$BEFORE" "$DB_URL"
```

**4. Compare, before the service starts,** as its migrations change the tables. This is also your first backup of the new database. It prints `same` when
every table has as many rows as before:

```sh
scripts/backup.sh -o /backups
AFTER=/backups/ppm-backup-...                              # the directory it printed
rows() { sed -n '/^--- rows per table/,$p' "$1/MANIFEST"; }
rows "$BEFORE" > before.txt; rows "$AFTER" > after.txt; diff before.txt after.txt && echo same
```

**5. Start the service** (`podman compose up -d --wait api`, or with the interface `podman compose --profile ui up -d --wait`) and use it for as long as you want a way back.

**6. Only then delete the old volume:** `podman volume rm project-portfolio-management_postgres-data`. Read the name twice: the new one ends in `-19`.

**To go back before step 6:** `podman compose down`, take the lines of step 2 out again, check out and build the old version, and start it, as in [Roll back](#roll-back), the interface and the settings file included. It has the
database as it was in step 1, without what was written since.

Rehearsed on 22 December 2026 on a small stack with 40 plans, the way back included. Not rehearsed: a large database.
