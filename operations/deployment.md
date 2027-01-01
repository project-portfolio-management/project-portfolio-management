# Deployment guide

The service is one container (the API) plus PostgreSQL. The browser front-end is
a separate Node application; this guide covers the API and its database, which
is what the root [`compose.yaml`](../compose.yaml) runs. Read
[Recovery objectives](recovery-objectives.md) before you rely on it.

## Prerequisites

- Podman with a Compose provider of version **2.24 or later** (`podman compose version`): `compose.yaml` uses a form of `env_file` that an older one refuses, for every
  service. Tried with Docker Compose 5.8; not with `podman-compose`, the Python program. The image is built from the checkout (`podman compose build`), or, with `PPM_SERVICE_IMAGE` set to a
  published image, pulled from a registry ([how versions work](upgrade-and-migration.md#how-versions-and-migrations-work)).
- A **token issuer**: login is enforced, so the API must be able to verify the
  bearer tokens your identity provider issues (PASETO keys from your
  authentication service, any OpenID Connect provider whose access tokens are signed JWTs, through `OIDC_ISSUER`, or a Keycloak realm; see
  [sign in with Microsoft Entra ID](sign-in-with-entra.md)). Without a key set
  the service **refuses to start**.
- PostgreSQL 19 (the Compose file builds `ci/postgres-tls/Containerfile` on the shared Debian 13 base from signed PGDG packages, non-root `70:70`, with TLS 1.3 and a self-signed certificate made on first start; the API uses `sslmode=require`, so the link is encrypted but the certificate is not checked. For a database outside the stack, use `sslmode=verify-full`).

## First start

```sh
git clone https://github.com/project-portfolio-management/project-portfolio-management.git
cd project-portfolio-management

cat > .env <<'ENV'
POSTGRES_PASSWORD=<a long random password>
PPM_REDIS_PASSWORD=<another: letters, digits and _ . ~ - only, for example from: openssl rand -hex 32>
PPM_CURSOR_KEY=<a third, 32 characters or more, for example from: openssl rand -hex 32>
PPM_DEPLOYMENT_ID=<your own name for this deployment, for example: acme-example>
PPM_PASETO_KEYS_URL=https://auth.example.com/.well-known/paseto-keys
ENV

podman compose up -d --build --wait
curl -fsS http://localhost:1241/_health/ready   # {"ok":true}
```

What starts: `postgres`; a one-shot `migrate` job that applies the migrations
compiled into the binary and exits; then `api` on port 1241, healthy when
`/_health/ready` answers (it pings the database, the queue and the cache). Without
`PPM_REDIS_PASSWORD` the `redis` container stops, is started again and stops again,
and says why in its log (`podman compose logs redis`); without `PPM_CURSOR_KEY` the
`migrate` job stops, once the cache is running; without `PPM_DEPLOYMENT_ID` it stops too, and names the setting.

`postgres` and `api` may each use 2 CPUs and 2 GB of memory, and `ui` 1 CPU and 512 MB. These are limits to start
from, not measured needs: set `PPM_POSTGRES_CPUS`, `PPM_POSTGRES_MEMORY`, `PPM_API_CPUS`, `PPM_API_MEMORY`,
`PPM_UI_CPUS` and `PPM_UI_MEMORY` to your own. A container that goes over its memory is stopped and started again, and a
number of CPUs above the machine's is refused.

**To try it without an identity provider** (your own machine only; login is OFF):

```sh
podman compose --profile dev-insecure up -d --build --wait postgres migrate api-dev-insecure
```

That profile is `APP_ENV=container-dev`, logs a loud warning at start, and
binds to `127.0.0.1`. The service refuses to run like that in `production`.

## Configuration

Everything is an environment variable (names start `PROJECT_PORTFOLIO_MANAGEMENT_`
unless shown). `compose.yaml` sets the essentials; the rest have defaults. This table and the ones under
[Rules and thresholds](#rules-and-thresholds) and [The web server and the log](#the-web-server-and-the-log) name every setting that the service reads,
its web framework's included (`scripts/check-settings-documented.py`).

### Settings in the Compose stack

`.env` holds what `compose.yaml` asks for by name (`POSTGRES_PASSWORD`, `PPM_…`, `SMTP_…`, `EMAIL_FROM`). Put every other setting in a file **`.env.service`** beside
`compose.yaml`, under its full name, and the containers of the service read it:

```sh
cat > .env.service <<'ENV'
TRUSTED_PROXIES=10.0.0.5
OTLP_ENDPOINT=
PROJECT_PORTFOLIO_MANAGEMENT_PSEUDONYM_SALT=<16 characters or more, for example from: openssl rand -hex 32>
PROJECT_PORTFOLIO_MANAGEMENT_HANDLING_MARKS='["OFFICIAL","OFFICIAL-SENSITIVE"]'
ENV
chmod 600 .env.service
podman compose up -d --wait api                              # starts api again with the new settings; if it does not start: podman compose logs api
```

- **A line with no value sets the empty string**, which is not always the same as no line: `OTLP_ENDPOINT=` turns the export off. Leave a setting out to
  get its default.
- Put JSON, and any value with a `$`, in single quotes.
- What `compose.yaml` sets itself wins over the file: the names above, `APP_ENV`, `PORT`, `DB_URL`, `REQUIRE_AUTH`, `ARTIFACT_DIR` and `SEARCH_INDEX_PATH`.
- A setting that names a **file** (`…_FILE`) needs the file inside the container: mount it in a `compose.override.yaml`, which Compose reads by itself:

  ```yaml
  services:
    api:
      volumes:
        - ./policy.json:/etc/ppm/policy.json:ro,z            # with PROJECT_PORTFOLIO_MANAGEMENT_ABAC_POLICY_FILE=/etc/ppm/policy.json
  ```

- The operator interface reads `.env.ui` the same way (its settings are in
  [`.env.example`](../project-portfolio-management-ui-with-svelte/.env.example)). Three of them `compose.yaml` sets itself, so in `.env.ui` they do nothing: `AUTH_API_URL`, the
  address of your token issuer, and `PPM_DEPLOYMENT_ID` go in `.env`; `PROJECT_PORTFOLIO_MANAGEMENT_API_URL` is always the stack's own service. The demonstration reads neither file.
- Git ignores `.env`, `.env.service` and `.env.ui`, and the image does not contain them. They hold secrets: keep a copy of them with your other secrets, not with the backups.

### Settings

| Purpose | Variable | Default / notes |
|---|---|---|
| Database | `DB_URL` (or `DB_URL_FILE`, a file holding it, since axa 0.13; not both) | `DATABASE_URL` until axa 0.11, which no longer reads it: the service refuses to start while `DATABASE_URL` is set without `DB_URL`. Required, with `sslmode=require`, `verify-ca` or `verify-full` unless the database is on this machine, or production refuses to start (it reads `PGHOSTADDR` for this too, and every `host` and `hostaddr` in the address); `DB_MIN_CONNECTIONS` (2), `DB_MAX_CONNECTIONS` (20), `DB_CONNECT_TIMEOUT` (5 s), `DB_IDLE_TIMEOUT` (10 min) |
| Stopping | `SHUTDOWN_TIMEOUT_SECONDS`, `SHUTDOWN_DRAIN_SECONDS` | `25` and `0`. Told to stop, the service keeps accepting for `SHUTDOWN_DRAIN_SECONDS` while `/_health/ready` answers `503` `shutting_down`, so a load balancer or Kubernetes takes it out first; then requests and jobs get `SHUTDOWN_TIMEOUT_SECONDS`, and those still running are cut off. On Kubernetes set the drain a little above the time the cluster takes to remove a pod, and keep `terminationGracePeriodSeconds` above drain plus timeout, and 22 seconds more with the event relay on (10 for its publish, 12 for webhook deliveries). Compose stops a container after 10 seconds unless `stop_grace_period` says otherwise |
| Slow clients | `HTTP_REQUEST_HEADER_READ_TIMEOUT_SECONDS` | `30`; a client that has not finished its headers by then is dropped. Was `HEADER_READ_TIMEOUT_SECONDS` until axa 0.11; the old name set alone refuses the start |
| Request size | `HTTP_REQUEST_BODY_LIMIT_BYTE_COUNT` | `2000000` (2 MB) for every route but the uploads and imports, which raise it to their own caps (`ATTACHMENT_MAX_BYTES` and the import limits). Was `BODY_LIMIT_BYTES` until axa 0.11; the old name set alone refuses the start |
| Environment | `APP_ENV` | `production` in the image; `container-dev` is the insecure profile. The Loco-era `LOCO_ENV` is not read and not checked |
| Response headers | none | the content security policy and permissions policy are this service's own (`http_security`); axa's `HTTP_CONTENT_SECURITY_POLICY` (was `HTTP_CSP`) and `HTTP_PERMISSIONS_POLICY` change nothing here. Every response is `cross-origin-opener-policy` and `cross-origin-resource-policy` `same-origin` |
| Listen | `PORT`, `BINDING` (no prefix) | `1241`; `BINDING` is the listen address, `0.0.0.0` in production and `localhost` otherwise. `HOST` (no prefix) is the service's own public URL, not the listen address. `start --port` and `--binding` override both. A `PROJECT_PORTFOLIO_MANAGEMENT_PORT` is not read |
| Login | `REQUIRE_AUTH` | **on**; only `false` turns it off, and production refuses that |
| Token keys | `PASETO_KEYS_URL`, `PASETO_KEYS` (or `PASETO_KEYS_FILE`, not both), `PASETO_KEYS_REFRESH_SECS`, `TOKEN_ISSUER`, `TOKEN_AUDIENCE` | keys are fetched at boot and refreshed; set one of URL, inline keys, or secret file |
| OpenID Connect tokens | `OIDC_ISSUER`, `OIDC_AUDIENCES`, `OIDC_ROLES_CLAIM` (`roles`; a dotted path such as `realm_access.roles` allowed), `OIDC_ROLE_MAP`, `OIDC_REQUIRE_VERIFIED_EMAIL` (`true`) | any provider with standard discovery (`{issuer}/.well-known/openid-configuration`) and a JWKS **whose access tokens are signed JWTs with an audience**, no build feature (WW-1.12). Some providers hand out opaque access tokens, or do so unless the sign-in asks for an API of yours: those are refused. Unset: off. HTTPS only (loopback excepted); the discovery `issuer` and each token's `iss` must equal `OIDC_ISSUER` exactly; one of `OIDC_AUDIENCES` (required) must be in `aud`; RS, PS, ES or EdDSA signatures only; keys refetched when a token names an unknown key id, at most once a minute. A role reaches ABAC only through the map. One issuer per deployment |
| Keycloak tokens | `KEYCLOAK_URL`, `KEYCLOAK_REALM`, `KEYCLOAK_AUDIENCES`, `KEYCLOAK_ROLE_MAP` or `KEYCLOAK_ROLE_MAP_FILE` (the file wins), `KEYCLOAK_REQUIRE_VERIFIED_EMAIL` (on) | needs a build with the `keycloak` feature, which the image has; see the Entra guide |
| Access policy | `ABAC_POLICY` or `ABAC_POLICY_FILE` | built-in default (read for any signed-in caller, `access=write` to write); a file is re-read without a restart |
| Deployment name | `DEPLOYMENT_ID` | **required in production**, or the service refuses to start: 1 to 63 lowercase letters, digits and hyphens, starting with a letter, for example `acme-example`. One name per customer ([One customer per deployment](#one-customer-per-deployment)). A malformed name is refused in every environment. `compose.yaml` takes it from `PPM_DEPLOYMENT_ID` and has no default |
| List cursors | `CURSOR_KEY` (or `CURSOR_KEY_FILE`, not both) | **required in production**, or the service refuses to start: at least 32 bytes of secret text, the same on every replica, for example `openssl rand -hex 32`. It signs the `?cursor=` in every list's `Link: rel="next"`, so a caller cannot make one up or move one to another list. Changing it makes cursors already handed out answer `422`, so a client in the middle of a list starts again. Development and test make a random one per process. In the Compose stack it is `PPM_CURSOR_KEY` (or mounted via `compose.secrets.yaml`) |
| Public roadmaps | `PUBLIC_ROADMAPS` (off), `PUBLIC_ROADMAPS_REVIEWED_ONLY` (off), `PUBLIC_ROADMAPS_NOINDEX` (off), `ROADMAP_STALE_DAYS` (42 calendar days) | **The one thing served with no token**, and supported as an opt-in (OQ-14). `on` opens `GET /api/public/roadmaps` and `/api/public/roadmaps/{slug}`: only roadmaps a person published, of live plans that are neither private nor marked above the lowest level, with a fixed list of fields that holds no person, plan id or internal id (spec FR-16e22). Off, both are `404`. Before turning it on, tell the people who write roadmaps that **roadmap text names a role or a team, never a person**, and holds nothing that may not be public: it is free text, and nothing checks it (DPIA risk 17). Responses may be cached for a minute, so unpublishing takes up to a minute to show in a cache that follows that ([Taking a public roadmap down urgently](roadmap-withdrawal.md) says what else can still show it). `REVIEWED_ONLY=on` leaves out translations whose source changed since they were made; `NOINDEX=on` asks search engines not to index the reader. The rate limiter applies as to every request |
| Browser access | `CORS_ORIGINS` | none (same-origin only); exact origins, comma-separated, no wildcard |
| Database waits | `DB_STATEMENT_TIMEOUT_MS` (no prefix; `0` is none, axa's default; the shipped Compose file sets `30000`, `PPM_DB_STATEMENT_TIMEOUT_MS`) | PostgreSQL cancels a statement that runs longer, on every connection the API opens, the scheduled jobs included; the request answers `500`. The migration runner is not stopped by it: a long migration, or the wait for another replica's, goes on; only its waits for a table another transaction holds are given up after the same time (run the migration again). A frozen database process is not bounded by it (the readiness probe has its own limit). No `lock_timeout` or TCP deadline is set (RE-27 did not find one in axa) |
| Behind a proxy | `TRUSTED_PROXIES` (no prefix), `HSTS` | list your proxy's address(es) so client addresses and HTTPS are believed; one list, read by axa, for both (`PPM_TRUSTED_PROXIES` in `compose.yaml`). `PROJECT_PORTFOLIO_MANAGEMENT_TRUSTED_PROXIES` still works alone, with a warning, and set to a different list the service refuses to start. `HSTS=proxy` (default) |
| Rate limits | `RATE_LIMIT` (on), `RATE_LIMIT_GENERAL_PER_MINUTE` (600), `RATE_LIMIT_GENERAL_BURST` (200), `RATE_LIMIT_EXPENSIVE_PER_MINUTE` (30), `RATE_LIMIT_EXPENSIVE_BURST` (10), `LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT` (20, no prefix), `RATE_LIMIT_FAILURES_PER_MINUTE` (6) | per process; each allows its burst per window of 60 × burst ÷ per-minute seconds (general 200 per 20 s, expensive 10 per 20 s). A client address with 20 `401`s is locked out until its window ends (200 s by default). `RATE_LIMIT_FAILURES_BURST`, the old name for the count, still works alone with a warning; set to a different count, the service refuses to start |
| Files | `ARTIFACT_DIR` | `/app/data/artifacts` (a volume in Compose); `ATTACHMENT_MAX_BYTES` (10 MiB); `BULK_MAX_BYTES`; `BULK_TTL_HOURS`; `REPORT_TTL_DAYS` (calendar days) |
| Search | `SEARCH_INDEX_PATH` | `/app/data/search-index`; `SEARCH_BOOT_REINDEX`; `SEARCH_FOLLOW_SECS` (15; `0` turns it off): how often the index looks for plans changed elsewhere |
| Events | `EVENT_TRANSPORT` (`memory`), `EVENT_RELAY`, `EVENT_RELAY_INTERVAL_SECS` (5) | `EVENT_TRANSPORT` is `memory` or `outbox`; any other word stops the service at start. With `memory`, a relay switched on or a webhook set does nothing, and the start logs an `error`. The durable outbox relay is opt-in. It relays from the outbox's record on connections of its own; run as many replicas as you like. Every event, its payload and every attempt are kept with no end date, as a record of what was disclosed: the tables refuse `UPDATE` and `DELETE`, and `EVENT_RETENTION_DAYS` no longer does anything (the relay warns if it is set; unset it). An event the broker refused ten times is left `failed`; once the cause is fixed, `project-portfolio-management task outbox_retry_failed` lists them, and with `apply:true by:<your id> reason:<code>` releases them all, each kept in the record with who and why. A running relay sets `ppm_event_outbox_rows{status}`, `ppm_event_outbox_oldest_owed_seconds` and `ppm_event_outbox_last_refresh_timestamp_seconds` in `/metrics.prom` every 30 s, and `ppm_event_relay_running` is `0` until a relay that is to start is relaying (alert on `0`; run `db migrate` before an upgraded relay): alert on `failed` above 0, on the oldest owed row passing a few minutes, and on the refresh going stale |
| Small-cell suppression | `MIN_GROUP_PEOPLE` (5, at least 2), `SUPPRESSION_FLOOR_MINUTES` (2400) | `GET /api/capacity/utilization`: a team or plan figure over fewer people is withheld, and a figure on less declared capacity is suppressed; the answer's `suppression` names the values used. Five is a common disclosure-control convention and 2400 one nominal week, not numbers any law sets; set them to what your data-protection officer or works council asks (WW-1.6) |
| Financial year | `FINANCIAL_YEAR_START_MONTH` (1, January) | the month the financial year starts in, for `GET /api/portfolio-money` and the director pack's funding section: 4 for April, 7 for July, 10 for October; unset is the calendar year, so no country's year is assumed (WW-1.5) |
| Working time | `MINUTES_PER_DAY` (480), `DEFAULT_WORKING_WEEK` (`1111100`, Monday first) | for planned hours (`GET /api/resource-plan/hours`): a plan's own calendar decides its working days and the organization's `POST /api/working-time` its day length; these fill in where neither is set (WW-1.4). A week such as Sunday to Thursday is `1111001` |
| Mail | `SMTP_HOST`, `SMTP_PORT`, `SMTP_USER`, `SMTP_PASSWORD` (or `SMTP_PASSWORD_FILE`, not both), `EMAIL_FROM` | for notifications; an optional bundled server is in [email with Stalwart](email-with-stalwart.md) |
| Telemetry | `OTLP_ENDPOINT`, `OTLP_SERVICE_NAME`, `RUST_LOG` (no prefix) | **`OTLP_ENDPOINT` unset means export ON to `http://localhost:4317`**; set it to the empty string to disable, or to your collector. A `PROJECT_PORTFOLIO_MANAGEMENT_OTLP_ENDPOINT` is not read, so setting that one to empty leaves export on |
| Workforce service | `WORKER_SERVICE_URL`, `WORKER_SKILLS_CACHE_TTL_SECONDS` (300) | unset: the bridge to the workforce service (WPM) is off and nothing is called. `https://`, or `http://` on loopback only; every call forwards the caller's own token. See the [WPM bridge tutorial](wpm-bridge.md) |
| Outbound targets | `OUTBOUND_STRICT` | off. `on` applies the same rule user-supplied notification destinations already get (`https`, a public address, no credentials, no `.internal` names) to the **operator-configured** webhook and worker URLs. Leave it off if those legitimately point at internal services |
| Data-subject requests | `PSEUDONYM_SALT` (or `PSEUDONYM_SALT_FILE`, not both), `ERASURE_POLICY` (`pseudonymise`) | the salt is a secret mixed into pseudonyms, **required in production**: at least 16 characters, or pseudonymising a person is refused (503) and nothing is changed. Outside production it may be left out, and then anyone who knows a person's identifier can recompute the pseudonym. Keep it unchanged: changing it changes later pseudonyms. `ERASURE_POLICY` is what `POST /api/admin/subjects/{ref}/erase` does: `pseudonymise`, or `delete` (the person's own rows deleted, every other reference made unlinkable; audit rows kept). Which one your law requires is your data-protection officer's decision (WW-1.8); any other value refuses the erasure (503) |
| Attachment scanning | `ATTACHMENT_SCAN_ADDR` | unset: no scan. `host:port` of a `clamd` (TCP): every upload is streamed to it before anything is stored; infected is refused, and an unreachable scanner **refuses uploads** (fail closed). Content checks (signature must match the declared type; programs refused) always run |
| Integrity key | `PORTFOLIO_INTEGRITY_MAC_KEY` or `PORTFOLIO_INTEGRITY_MAC_KEY_FILE` (no other prefix; the file wins), `PORTFOLIO_INTEGRITY_MAC_KEY_ID`, `PORTFOLIO_INTEGRITY_MAC_KEYS_RETIRED` | unset: no keyed digest is written, and verification counts the rows as `mac_absent`. 32 bytes or more in hexadecimal, for example `openssl rand -hex 32`; a key that cannot be used is logged as an error and the service starts without one. `…_KEY_ID` names the key in what is written. To change the key, give the new one a new id and list the old one in `…_KEYS_RETIRED` as `id:hex` (a comma between two), or the rows it signed can no longer be checked. It signs webhook deliveries too, under a key derived for that. Keep a copy apart from the database |
| Handling marks | `HANDLING_MARKS` | unset: off. A JSON array, lowest first, e.g. `["OFFICIAL","OFFICIAL-SENSITIVE"]` or `["公开","内部","秘密"]`: each code 1 to 40 letters or digits of any script, spaces, `-`, `_` or `/` (WW-1.11); a clearance must match a code exactly, in the same Unicode form. With it set, a plan above a caller's `clearance` attribute is invisible to them (administrators included), unmarked plans are the lowest level, and every plan response carries `X-Handling-Mark`. A malformed value stops the service at start. Changing the scheme later: a stored mark the new scheme does not list counts as the highest level, so rename codes with care |
| Retention | `project-portfolio-management task retention_purge` | a dry run unless `apply:true`; schedule it daily after reading the dry run. Covers read notifications, delivery logs, idempotency keys and trend snapshots. Each period is a setting, `RETENTION_<RULE>_DAYS` (`NOTIFICATIONS` 90, `WEBHOOK_LOG` 30, `SINK_LOG` 30, `IDEMPOTENCY_KEYS` 1, `INSIGHT_SNAPSHOTS` 1095, `ADOPTION_SNAPSHOTS` 1095 calendar days; 1 to 36 500), read by the task and the scheduled job; a value outside the range fails the run instead of purging by the default. The defaults are working choices, not periods a law sets (WW-1.7); see the [retention schedule](../governance/retention-schedule.md) |
| Failed events | `project-portfolio-management task outbox_retry_failed` | a dry run (the failed rows, with their last error) unless `apply:true`, which puts every failed row back to pending with its attempts reset. Run it by hand after fixing the cause, not on a schedule: a row that fails for a reason still there fails again |
| Withdrawn text in events | `project-portfolio-management task outbox_erase key:<pid> text:<words>` | a dry run (the record's events whose payload holds the text) unless `apply:true by:<who> reason:<code>`, which blanks those payloads, on record. By hand, as step 3 of withdrawing a mistaken entry ([free text](free-text.md)); an event already delivered stays with whoever received it |
| Export of everything | `project-portfolio-management task deployment_export dir:<new directory>` | by hand, when a customer leaves ([guide](exit.md)): every table (without five columns that may hold credentials) and stored file, unencrypted, private plans and rates among them |
| Unapplied approvals | `project-portfolio-management task reconcile_approvals` | once, after upgrading from a build before AU-22: a dry run (decided or withdrawn requests whose document version or process still waits) unless `apply:true`. Not for a schedule: nothing new gets stuck |
| Tolerance escalations | `project-portfolio-management task tolerance_escalations` | schedule daily: raises one escalation per red tolerance nobody has escalated (FR-54), as `system:tolerance-escalations`. Not run by the in-process ticker |
| Exception breaches | `project-portfolio-management task exception_breaches` | schedule every few minutes: tells the owner of each delivery exception not completed within its window, once (DP-3). Not run by the in-process ticker |
| Director packs | `project-portfolio-management task director_pack_schedule` | schedule daily, **or** set `SCHEDULER_MINUTES`, whose ticker drafts due packs too (DP-12). It only drafts; a person issues |
| Scheduled jobs | `SCHEDULED_JOBS` (with `SCHEDULER_MINUTES`) | off unless set. A comma-separated list of `tolerance_escalations`, `exception_breaches`, `retention_purge`, `threshold_sweep`, `exceptions_digest`: the service runs them itself instead of a cron, once across replicas (an advisory lock and a `scheduled_job_runs` row), each audited and counted in `scheduled_job_runs_total`. `exceptions_digest` tells the people in `PROJECT_PORTFOLIO_MANAGEMENT_DIGEST_RECIPIENTS` (`person:<user id>`, comma-separated): a run with an entry it cannot address fails; with none set it is `ok`, tells nobody and logs a warning. `retention_purge` is a dry run unless `SCHEDULED_RETENTION_APPLY` is `on` (or `1`, `true`, `yes`); any other word than those and `off`, `0`, `false`, `no` stops start-up. Do not also schedule the same job externally unless you want it twice. The digest's recipients are `DIGEST_RECIPIENTS` |
| Background loops | `SCHEDULER_MINUTES`, `SNAPSHOT_HOURS`, `FLOW_METRICS_SECS`, `SINKS_TICK_SECS` | each is off unless set (sinks tick on by default; `0` turns it off) |

### Rules and thresholds

These change how the service judges and calculates, not how it runs. Each has a default, so a deployment needs none of them. "Checked" means that a value it cannot use stops the service at start
([ranges](../project-portfolio-management-service-with-rust/spec/index.md)); any other falls back to the default, and most answers then say so.

| Setting | Default | What it does |
|---|---|---|
| `DEFAULT_MODULES` | `all` | the modules a new plan shows: a comma-separated list of `tasks`, `time`, `risks`, `financials`, `milestones`, `governance`, `roadmap`. Checked |
| `REGISTER_REQUIRED` | off | `on` refuses certain actions on a programme whose register entry is not complete. Checked |
| `WIP_LIMIT` | none | how many programmes may be in delivery at once; the next waits in the start queue (1 to 1000). Checked |
| `WIP_LIMITS` | none | a cap for each task status, for each plan's board: `{"in_progress": 3}`. Checked |
| `DEPLOYMENT_APPROVER` | none | who approves a move of a deployment's date: `person:<id>` or `role:<name>` |
| `CUTOVER_COSIGNERS` | `accountable_professional_lead,delivery_organization` | the roles that must sign a cutover |
| `EXCEPTION_WINDOW_HOURS` | 48 | how long the owner of a delivery exception has to complete it (1 to 720). Checked |
| `DEESCALATION_QUARTERS` | 2 | quarters in a row that must be met before oversight steps down (1 to 12) |
| `STALL_DAYS` | 30 | calendar days without a change after which a plan counts as stalled. Checked |
| `SMART_SCORE_WEIGHTS` | `{"roi":2500, "strategic_alignment":2000, "expert_review":1500, "risk":1500, "demand":1000, "priority":1000, "momentum":500}` | the weights of the Smart Score in hundredths of a per cent: every component, 10000 in all |
| `RISK_APPETITE` | none | `{"max_open_exposure": …, "max_item_exposure": …}`: above them the risk heatmap lists a breach |
| `HEATMAP_SHOW_PARTNERS` | off | `on` shows partner organizations by name on the capacity heatmap; off, it shows their sum. Checked |
| `CPM_FULL_MAX_TASKS` | 5000 | above this many tasks the full critical-path answer must be asked for (`?full=true`). Checked |
| `MAX_SCHEDULE_BASELINES` | 11 | the schedule baselines one plan may have; after that a new one is refused (`409`). Checked |
| `SCHEDULE_HEALTH_THRESHOLDS` | `{"missing_logic_pct":5, "lags_pct":5, "finish_to_start_min_pct":90, "hard_constraints_pct":5, "high_float_days":44, "high_float_pct":5, "high_duration_days":44, "high_duration_pct":5, "missed_tasks_pct":5, "cpli_min_milli":950, "bei_min_milli":950, "critical_path_test_days":600}` | the limits of the schedule health checks; give only those you change. Checked |
| `CCPM_ESTIMATE_RULE` | `explicit_only` | critical chain: `half_of_safe` takes half of the safe estimate where a task has no aggressive one. Checked |
| `BUFFER_RULE` | `cut_and_paste` | how a buffer is sized from the safety removed: or `root_sum_squares` |
| `RESOURCE_BUFFER_DAYS` | 2 | days of warning that a person must be ready (0 to 30) |
| `DRUM_BUFFER_DAYS` | 7 | calendar days between one project's use of the drum and the next project's (0 to 90) |
| `FEVER_LINES` | `{"green_amber":{"at_start":30,"at_end":70}, "amber_red":{"at_start":60,"at_end":100}}` | the two lines of the fever chart, in per cent of the buffer used, at the start and the end of the chain |
| `EV_THRESHOLDS` | `spi_cpi_amber=9500,spi_cpi_red=9000,tcpi_amber=10500,tcpi_red=12500` | where the earned-value lights change, in hundredths of a per cent; give only those you change |
| `EVM_AC_SOURCE` | `budget_lines` | where the director pack takes actual cost from: or `labour`, or `both`. With these two everyone who may read a pack sees each programme's summed labour cost. Checked |
| `EVM_BAC_THRESHOLDS` | none | JSON, currency to an amount in minor units (`{"GBP": 100000000}`): in the director pack a programme with a smaller budget is left out of the earned-value section |
| `FLOW_CLASSES` | from the workflow | JSON, task status to `value_adding`, `necessary_non_value_adding` or `unnecessary_non_value_adding`, for the time-based analysis. A status it does not name counts as unnecessary |
| `FLOW_INTENT` | none | the mix of work you mean to have, in hundredths of a per cent: `feature=6000,defect=1000,risk=1000,debt=2000` |
| `FLOW_METRICS_MAX_PLANS`, `FLOW_METRICS_MIN_TASKS` | 50, 5 | with `FLOW_METRICS_SECS`: the most plans that get a figure of their own in `/metrics.prom`, and the fewest tasks a plan's board needs for one |
| `EVENT_TOPIC` | `mxi.plan.events` | the topic that the event relay writes to on the broker |
| `SINKS_ALLOW_LOOPBACK` | unset | for the project's own tests: lets notification destinations be on this machine. Leave it out of a deployment |

### The web server and the log

These are the web framework's (axa's) and take no prefix. Leave them alone unless you have the need named. A value that cannot be read stops the service in production.

| Setting | Default | What it does |
|---|---|---|
| `KEEP_ALIVE_TIMEOUT_SECONDS` | 75 | how long an idle connection is kept; keep it above your load balancer's own idle time. `0`: for ever |
| `SEND_STALL_TIMEOUT_SECONDS` | 60 | how long a client that has stopped reading may hold up a response. `0`: for ever |
| `REQUEST_TIMEOUT_SECONDS` | 0 (none) | Time allowed for the handler to return a response. An established stream can continue. A timed-out write returns 504 and may have taken effect. Check before retrying |
| `MAX_CONNECTIONS` | 10000 | the connections open at once; more wait |
| `HTTP_COMPRESSION` | on in production | compresses responses; turn it off if your proxy does it |
| `LOG_LEVEL` | `info` in production | `off`, `error`, `warn`, `info`, `debug` or `trace`, for the service and its framework |
| `LOG_FORMAT` | `json` in production, else `compact` | or `pretty` |
| `LOG_FILTER` | none | a filter by module, such as `info,sqlx=warn`, instead of the level. `RUST_LOG` does the same |
| `LOG_ENABLE` | on | `false`: nothing on standard output |
| `HTTP_LOG_TENANT` | off | adds a tenant to each request's log line; this service has none |
| `WORKER_MODE` | `BackgroundQueue` | where jobs run: from the queue in the database. `BackgroundAsync` keeps them in the process, so a restart loses them; `ForegroundBlocking` is for tests |
| `DB_AUTO_MIGRATE` | off, on in `development` and `test` | `true` applies the pending migrations at every start, **and before a `task`**, so `--no-deps` no longer keeps a command from changing the database. Leave it out: migrate on purpose ([upgrade guide](upgrade-and-migration.md#how-versions-and-migrations-work)) |
| `DB_LOGGING` | off | logs every statement |
| `DB_APPLICATION_NAME` | the database's name | what `pg_stat_activity` calls the connections |
| `DB_READ_ONLY` | off | every write is refused by the database. Not tried with this service |
| `DB_ALLOW_INSECURE` | off | lets production use a remote database without TLS. Leave it out |
| `INTERNAL_PORT` | none | a second port for the health routes and `/metrics.prom`, which the main port then refuses: the Compose health check would fail. Not tried with this service |
| `PROXY_PROTOCOL_FROM` | none | load balancers that speak the PROXY protocol, by address; a connection from one of them without its header is closed. Not tried with this service |
| `CORS_ALLOWED_ORIGINS`, `HTTP_HSTS`, `HSTS_MAX_AGE_SECONDS` | none | change nothing: the service sends these headers itself (`CORS_ORIGINS` and `HSTS` above) |

### Commands

A `task` row is a command of the service binary: in the image, `podman compose run --rm --no-deps api
/app/project-portfolio-management task retention_purge`; from source, `cargo run -- task retention_purge`.

`podman compose run --rm --no-deps api /app/project-portfolio-management check`
prints the settings of the web server and the database connection as the service resolved them, without secrets, and fails on one it cannot use. It does not
look at the settings that start `PROJECT_PORTFOLIO_MANAGEMENT_`: the service checks those when it starts, and its log names the one it refuses.

**Always give `--no-deps` here.** Without it Compose runs the `migrate` job first, so a command that only looks changes the
database. It also means that Compose starts nothing else: a command that reads the database needs the stack running
(`podman compose up -d --wait postgres redis` starts only these two). To apply the migrations, name the job: `podman compose run --rm migrate`.

**The UI's two local-development settings are never set in a deployment.** `PPM_ENV=local` with `PPM_LOCAL_HTTP_COOKIES=true`
lets a Safari developer sign in over `http://localhost` by dropping `Secure` and the `__Host-` prefix from the UI's cookies
(UI spec §6.15, RE-32). They take effect only on an `http://` loopback address, so a deployment behind HTTPS ignores them (and
logs that it did); still, leave them unset. The deployed UI's cookies are always `__Host-`, `Secure` and `HttpOnly`.

## TLS and a reverse proxy

The service speaks plain HTTP; terminate TLS in front of it (a load balancer,
nginx, Caddy, or your platform's ingress). Then:

1. Set `TRUSTED_PROXIES` to the proxy's address range, so the real client
   address (for rate limiting) and the `https` scheme (for HSTS) are believed.
   A header from any other peer is ignored.
2. Have the proxy send `X-Forwarded-For` and `X-Forwarded-Proto`.
3. Publish only the proxy's port; do not expose 1241 and the database port to
   the internet. In Compose, remove the `ports:` entry for `postgres` (it has
   none by default) and bind the API to the proxy's network.
4. Probe `/_health/ready` from the load balancer. `/_health/live` is liveness only (it stays `200` with the database
   down). `/_ping`, `/_health` and `/_readiness`, axa 0.10's routes, are gone: a check still on one fails.

## Post-quantum key exchange

Traffic recorded today may be read once a large quantum computer exists. The hybrid key exchange `X25519MLKEM768` in TLS 1.3
addresses that for the connections that use it; [the inventory](../spec/post-quantum-cryptography/inventory.md) says
which do. It does not make a deployment quantum-safe, and nobody has reviewed it as such. What a deployer does:

1. **The proxy** that ends TLS for browsers, apps and API clients: use TLS 1.3 and a release that offers the hybrid by
   default (OpenSSL 3.5 or later), and do not pin a list of curves. A CDN may offer it to browsers and not to the origin.
2. **The database** (PostgreSQL 19, or 18, with OpenSSL 3.5 or later): set
   `ssl_groups = 'X25519MLKEM768:X25519:prime256v1'`; the default has no hybrid. The Compose stack does. The service's
   own database connection offers the hybrid (service spec PQC-3).
3. **Redis, the mail relay, the identity provider, webhook receivers:** the service offers the hybrid; each peer
   decides. Check each.
4. **The telemetry collector** is reached without TLS: keep it on this machine or a private network. **The Fluvio
   broker** (the `fluvio` feature) is reached over TLS that prefers the hybrid when
   `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS=verified` (with `…_FLUVIO_TLS_DOMAIN`, `…_FLUVIO_TLS_CA_CERT`, and the client's
   `…_FLUVIO_TLS_CERT` and `…_FLUVIO_TLS_KEY` files, as Fluvio's verified mode is mutual) or `anonymous` (encrypted, broker
   not authenticated). Outside development the relay refuses to start against a plaintext broker unless
   `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ALLOW_PLAINTEXT=1` (service spec PQC-12).
5. **SSH and VPN:** OpenSSH 10.0 or later on both ends prefers a hybrid.
6. **Backups** kept for years: encrypt with `BACKUP_PASSPHRASE_FILE` (AES-256), not an RSA or elliptic-curve gpg key.

Check a server, with OpenSSL 3.5 or later (`OPENSSL=` names another binary):

```sh
scripts/check-tls-group.sh portfolio.example:443
scripts/check-tls-group.sh db.example:5432 postgres
```

## Secret mounts (`_FILE`)

To keep passwords, URLs with credentials, cursor keys, and token key sets out of container environment variables, mount
them read-only via `compose.secrets.yaml` (keep `./secrets` mode `700` so other host users cannot traverse it, and
the files inside mode `644` so rootless Podman's mapped non-root container UIDs `70`, `999` and `1000` can read them):

```sh
podman compose -f compose.yaml -f compose.secrets.yaml up -d --build --wait
```

Both the service (`DB_URL_FILE`, `PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE`,
`PROJECT_PORTFOLIO_MANAGEMENT_CURSOR_KEY_FILE`, `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_FILE`,
`PROJECT_PORTFOLIO_MANAGEMENT_PSEUDONYM_SALT_FILE`, `SMTP_PASSWORD_FILE`, `PORTFOLIO_INTEGRITY_MAC_KEY_FILE`) and the
UI (`OIDC_CLIENT_SECRET_FILE`, `REDIS_URL_FILE`) read secret files and refuse to start if both the direct variable and
its `_FILE` pair are set, or if the file is empty or unreadable. See
[`spec/containerization-with-podman/index.md`](../spec/containerization-with-podman/index.md) and
[`operations/oci-registry-with-zot.md`](oci-registry-with-zot.md).

## Health checks

The published images, and those `scripts/container-build.sh` builds, carry **no health check**: they are OCI images,
whose format has no field for one, so the `HEALTHCHECK` line in each Containerfile is dropped. `compose.yaml` declares
its own. With `podman run`, pass the probe as a JSON array of the arguments (the service and web images have no
shell). Do not begin the array with `"CMD"`: Podman before 5.8 then splits the text on spaces, and the check always
fails. A single path, as for Redis, is run through that image's `/bin/sh`.

```sh
# API (compose.yaml probes /_health/ready instead: add "--ready")
--health-cmd '["/app/project-portfolio-management","health"]' --health-interval 30s --health-retries 3
# Web front-end
--health-cmd '["/usr/local/bin/node","-e","fetch(\"http://127.0.0.1:3000/\").then(r=>process.exit(r.status<500?0:1),()=>process.exit(1))"]' --health-interval 5s --health-retries 20
# Redis image (ci/redis)
--health-cmd '/usr/local/bin/redis-healthcheck.sh' --health-interval 5s --health-retries 20
```

## Persistence

The service container runs `start --all` by default (AU-212), serving HTTP requests **and** running the PostgreSQL-backed
job queue worker for bulk imports and exports in one process. Deployments that scale API and worker processes
separately can run `start` on API replicas and `start --worker` on worker replicas.

Three named volumes: `postgres-data`, `ppm-artifacts` (uploaded files; **back
it up**), and `ppm-search` (derived; safe to lose). Without `ARTIFACT_DIR` on a
volume, uploaded files would live in the container's temporary directory and
vanish on restart; the shipped `compose.yaml` and image set it up for you.

## Who encrypts what

The service encrypts nothing it stores. Each layer below has an owner; where the owner is you, nothing in this
repository does it for you (supplier assurance SA-R9, SA-9).

| What | Encrypted by | State as shipped |
| --- | --- | --- |
| Browser, app or API client to the service | **Your proxy** (TLS 1.2 or 1.3; see above) | The service speaks plain HTTP and sends `Strict-Transport-Security` once the proxy says the request came over `https` |
| Service to PostgreSQL | **The database's TLS** | In the Compose stack: on, `sslmode=require`, a self-signed certificate that is not checked. Outside it: use `sslmode=verify-full` |
| Service to Redis | **Your Redis and network** | The Compose stack uses `redis://` (no TLS) on the stack's private network, with a password of its own |
| Service to the identity provider, mail relay and webhook receivers | **TLS, per peer** | Offered by the service. A notification destination a user gives must be `https`; with `OUTBOUND_STRICT` on, so must the webhook and worker addresses you configure |
| Service to the telemetry collector | **Nobody** | Plain; keep the collector on the same machine or a private network |
| The database's files, uploaded files (`ppm-artifacts`) and the search index (`ppm-search`) | **Your host or storage** (disk or volume encryption) | Not encrypted by the stack. The search index holds plan text; uploaded files are stored as received |
| Backups | **`scripts/backup.sh`**, when you set `BACKUP_PASSPHRASE_FILE` (AES-256) or `BACKUP_GPG_RECIPIENT` | Off unless one is set. Set one for any backup that leaves the machine, and keep the key apart from the backup |
| Access tokens | **Nobody**: a token is signed, not encrypted | Its claims can be read by whoever holds it; TLS protects it in transit |
| The mobile apps' tokens | **The device** (the iOS Keychain; the Android Keystore) | On. The server settings are stored in the clear and hold no secret |

Three things that are sometimes taken for encryption and are not:

- **Handling marks** label and hide records by policy. A marked record is stored in the clear.
- **Masking** (the lead and owner fields in an export or a redacted view) changes what is shown, not what is stored.
- **The audit hashes and the integrity key** (`PORTFOLIO_INTEGRITY_MAC_KEY`) show that a row was not altered. They do
  not hide it.

Not built: column-level encryption, for per-person rates and costs or anything else. Whether to build it is an open
decision (SA-D3); it would add key management that you would run.

## One customer per deployment

A deployment serves **one customer organization**. It has its own database, its own artifact volume and its own
backups. No table has a tenant or customer column, and a test (`no_table_has_a_tenant_column`, SA-1) fails if a
migration adds one. The only tenant column is axa's outbox column, which this service always leaves empty. A supplier
hosting several customers runs one deployment for each, and never points two at the same database
([supplier assurance](../spec/supplier-assurance.md), SA-R1).

Each deployment has a name of its own, `DEPLOYMENT_ID` (`PPM_DEPLOYMENT_ID` in Compose). The first start writes it into
the database, and from then on a service with another name refuses that database before it migrates or writes
anything in it: the message begins `refusing to start:` and gives both names. Nothing can tell apart two deployments
that were given the same name, so keep a list of the names in use. A restored copy keeps the name of the original.

The name is also part of every key the service writes to Redis (`ppm:<name>:…`), and of every key of the operator interface's session store when
its own `PPM_DEPLOYMENT_ID` is set. Two deployments given one Redis by mistake then read nothing of each other, but a Redis user of one
can still read the keys of the other: give each deployment a Redis of its own, or a user that may touch only `ppm:<name>:*`.

### Give a deployment another name

The rename is for a customer who is called something else now, or a first start under a wrong name. Do not use it to
make a refusal go away: first make sure that `DB_URL` is the database you mean.

1. Stop `api` (every replica, and any scheduled task).
2. Leave `postgres` and `redis` running. Set the new name in `.env`, then rename, giving the old name as the refusal shows it.
   `--no-deps` is needed: without it Compose runs `migrate` first, which is refused under the new name.

   ```sh
   podman compose run --rm --no-deps api /app/project-portfolio-management \
     task deployment_rename old:acme-example new:acme-group
   ```

   It prints `deployment renamed: acme-example -> acme-group` and leaves an audit row. A wrong `old:` changes nothing.
3. Start `api`. One that still has the old name is refused. Start the operator interface again too: if its sessions are in Redis, everyone signs in
   again, and the sessions under the old name are yours to delete ([upgrade notes](upgrade-and-migration.md#keys-in-redis-carry-the-deployments-name-sa-21)).

## Outbound hosts

The service and the operator interface make no outbound connection of their own. Every host they reach is one an
operator names in a setting below. To show a buyer where data goes, for example that every host is in the UK or belongs
to the buyer (SA-R2), go through this list for your deployment. Names here are written in full, prefix included. A test
(`outbound_hosts`, SA-2) fails when the service or the operator interface reads a host setting this list does not name,
or when the list names a setting that nothing reads any more.

| Setting | Read by | What it reaches | Unset |
|---|---|---|---|
| `DB_URL` | service | PostgreSQL | required |
| `PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL`, `PROJECT_PORTFOLIO_MANAGEMENT_REDIS_URL_FILE` | service | Redis, the shared cache | required, except in development, test and `container-dev` (an in-process cache); set one or the other, not both |
| `SMTP_HOST` | service | the mail relay for notifications | `localhost` (port 1025 in development) |
| `OTLP_ENDPOINT` | service | the telemetry collector: traces, metrics and logs | **`http://localhost:4317`**; the empty string turns export off |
| `PROJECT_PORTFOLIO_MANAGEMENT_PASETO_KEYS_URL` | service | the authentication service's public keys | inline keys, or none |
| `PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER` | service | the OpenID Connect provider's discovery document and key set | off |
| `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_URL` | service, `keycloak` build only | the Keycloak realm's discovery document and key set | off |
| `PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL` | service | the workforce service (WPM), with the caller's token | off |
| `PROJECT_PORTFOLIO_MANAGEMENT_ATTACHMENT_SCAN_ADDR` | service | `clamd`, with the content of every upload | no scan |
| `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_ENDPOINT` | service, relay builds only | the event broker, with every relayed event | no broker |
| `PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS`, `PROJECT_PORTFOLIO_MANAGEMENT_WEBHOOKS_FILE` | service | each webhook's target URL, with the event | no webhooks |
| `PROJECT_PORTFOLIO_MANAGEMENT_API_URL` | operator interface | this service | `http://localhost:1241` |
| `AUTH_API_URL` | operator interface | the authentication service | `http://localhost:1241` |
| `OIDC_ISSUER` | operator interface | the OpenID Connect provider, for sign-in | off |
| `REDIS_URL` | operator interface | Redis, the session store, only with `OIDC_SESSION_STORE=redis` | sessions in memory |

These are named like hosts but are **not contacted**:

| Setting | Read by | Why it is not a connection |
|---|---|---|
| `DATABASE_URL` | service | the old name, not read; set alone, it refuses the start |
| `PROJECT_PORTFOLIO_MANAGEMENT_TOKEN_ISSUER` | service | the `iss` a token must carry, compared and never fetched |
| `CONTACTS_APP_URL`, `WORKFORCE_APP_URL` | operator interface | links shown to the reader's browser; the server does not call them |
| `PUBLIC_SITE_URL` | operator interface | the origin written into `sitemap.xml` and `robots.txt` |

**Destinations set by people, not settings.** A person can add notification destinations of their own
(`/api/me/notification-sinks`). Those are held to public `https` addresses with no credentials, but not to a region.
Where every destination must stay in one country, set `PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS=0`, and nothing is
delivered to them unless an administrator calls `POST /api/notification-sinks/dispatch`. Backups go wherever the operator's `backup.sh` destination points; no setting of the service names it.

## More than one instance

The service is designed for a single node today. Before running replicas:

- **Artifacts** must be on shared storage (or replaced by an object store), or
  a file uploaded through one replica is a `404` through another.
- **Rate limits** are per process, so each replica enforces its own share.
- **The search index** is local to each replica. Each looks every `SEARCH_FOLLOW_SECS` seconds (15) for the plans that others saved, so a
  plan saved through one replica can be missing from the search, and from the check for duplicates, of another for that long. Do not turn it off (`0`) with replicas.
- The scheduled loops would run on every replica; enable them on one.

## Kubernetes and Helm

No Helm chart is provided. The image runs under any OCI orchestrator: map
`/_health/live` to the liveness probe, `/_health/ready` to the readiness probe and `/_health/startup` to the startup probe
(it answers `503` `not_started` until the database has answered once), set `SHUTDOWN_DRAIN_SECONDS` as above, the
environment table above to a `ConfigMap` and `Secret`, `/app/data/artifacts`
to a `PersistentVolumeClaim`, and run the migration as a `Job` (or init
container) before rolling the Deployment. Write the chart when a cluster target
and its conventions are named.

## Verified

The image builds from a clean checkout, the secure stack starts and answers
`/_health/ready`, anonymous API calls and `/metrics.prom` are `401`, and the
security headers are present; production refuses to start with login off or with
no key set. See [Backup and restore](backup-and-restore.md) for the disaster exercise.
