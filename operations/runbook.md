# Runbook

For the person on call. Start with the quick reference, then find the symptom.

## Quick reference

| Thing | Where |
|---|---|
| Liveness | `GET /_health/live` (asks nothing; stays `200` with the database down) |
| Readiness | `GET /_health/ready` (`200` `{"ok":true}`; `503` when the database, queue or cache fails, and `503` `shutting_down` while the service stops) |
| Startup | `GET /_health/startup` (`503` `not_started` until the database has answered once, then `200` for good) |
| Old routes | `/_ping`, `/_health`, `/_readiness` are gone since axa 0.11 (`404`, or `401` with login on): a probe still on one fails |
| Metrics | `GET /metrics.prom` (needs a bearer token); flow gauges are `ppm_flow_*` |
| Alert rules | [`operations/prometheus/alerts.yml`](prometheus/alerts.yml), for Prometheus `rule_files:`; each alert names its next step |
| Logs | standard output, JSON in production (`podman compose logs api`) |
| Traces and metrics export | OTLP to `OTLP_ENDPOINT` |
| Version | `<service> --version`; the image tag |
| Configuration as resolved | `<service> check` (the web server's and the database's, without secrets; [what it leaves out](deployment.md#commands)) |
| Migration state | `<service> db status` |

`<service>` is `podman compose run --rm --no-deps api /app/project-portfolio-management`. Keep `--no-deps`: without it Compose
applies every pending migration before the command runs, even one that only looks. It starts nothing else either, so the database must be up.

## Symptoms

### The service will not start

The start-up gate prints a message beginning `refusing to start:`. Do what it says.

| Message | Cause | Fix |
|---|---|---|
| `authentication enforcement is off in the production environment` | `REQUIRE_AUTH=false` under `APP_ENV=production` | remove the opt-out; production never runs anonymously |
| `authentication enforcement is on but no token verifier is configured` | no `PASETO_KEYS`, `PASETO_KEYS_URL` or Keycloak settings | set one (see [Deployment](deployment.md)) |
| `axa 0.11 no longer reads DATABASE_URL (set DB_URL instead)` (or `BODY_LIMIT_BYTES`, `HEADER_READ_TIMEOUT_SECONDS`) | a setting under its axa 0.10 name | rename it as the message says ([Upgrade](upgrade-and-migration.md#upgrading-to-axa-011)) |
| `…DEPLOYMENT_ID is required in this environment` | the deployment has no name | set `PPM_DEPLOYMENT_ID` (Compose) or `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID` ([one customer per deployment](deployment.md#one-customer-per-deployment)) |
| `…DEPLOYMENT_ID is "a", but database … belongs to deployment "b"` | the wrong database, or the wrong name | check `DB_URL` first; only for a real change of name, [rename it](deployment.md#give-a-deployment-another-name) |
| `DB_URL is required in production` | no database URL | set `DB_URL` |
| `PoolTimedOut` / `Conn` | the database is unreachable or the URL is wrong | check `DB_URL`, the database, the network |
| `invalid settings:` or the name of a setting and its range | a value that the service cannot use | correct or remove the setting that the line names ([Configuration](deployment.md#configuration)) |

### Everyone gets `401`

Login is enforced. Most likely: the key set did not load or rotated, or the
issuer or audience differs. Check the logs at start (`auth:` lines); with
`PASETO_KEYS_URL`, check the URL answers from the container and that the keys
refresh (`PASETO_KEYS_REFRESH_SECS`). Check `TOKEN_ISSUER` and `TOKEN_AUDIENCE`
match what your issuer puts in tokens. A clock skew of more than a few minutes
between issuer and service also rejects tokens.

### One user gets `403`

Authenticated but not allowed: the access policy denied the action. The default
policy lets any signed-in caller read and requires `access=write` to write
(`access=admin` to delete or merge). Check the user's attributes at the issuer
(or the Keycloak role map) and `ABAC_POLICY_FILE`. The audit log records who did what.

### `429 Too Many Requests`

A rate limit tripped; the response says which and `Retry-After` how long. If a
single integration or office is hitting it:

1. Is the real client address visible? Behind a proxy, set `TRUSTED_PROXIES`;
   otherwise every user shares the proxy's address.
2. Raise the matching limit (`RATE_LIMIT_GENERAL_*`, `RATE_LIMIT_EXPENSIVE_*`).
3. Many `401`s from one address lock it out (`LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT`,
   20 by default) until its window ends: find what is sending bad tokens (an
   expired token in a script). A restart clears every lockout, as counts are per process.
   `client_address_lockouts_total` in `/metrics.prom` rises once per lockout.

### `503` (or `500`) on data routes while `/_health/live` is `200`

The database is unavailable or erroring; `/_health/live` is liveness only. Since axa 0.11 a database that cannot serve for now
(no free connection, a lost connection, a read-only, shutting-down or full server) answers `503` `unavailable` with
`Retry-After: 5`, not `500`, so an alert that counts only `500` misses it: count `5xx`. A statement that runs past
`DB_STATEMENT_TIMEOUT_MS` (30 s in the shipped Compose file; `0` means none) is cancelled and answers `500`, with
`canceling statement due to statement timeout` in the log: find the query, or raise the limit for a job that needs it. Check
`/_health/ready` (`503`), the database, connections (`DB_MAX_CONNECTIONS` vs the
server limit), and disk. The service recovers by itself when the database
returns (verified: after a database restart the next request succeeded).

### Slow

Check the database first (long queries, missing connections). The simulation
and scheduling endpoints (CPM, levelling, schedule/cost/joint risk) and the
imports and exports are the expensive ones; they are rate limited, and a very
large plan makes them slower. Look at the trace for the slow route.

### Search finds nothing or is stale

The index is derived. At start the service fills it, while it serves, when it is
empty and records exist or when it is not marked complete (the file `complete` in
`SEARCH_INDEX_PATH`): after a lost volume, or a rebuild that a restart
interrupted, a start is all that is needed. The first start of a version that
writes a number into this file fills an older index once.

After that it writes, every `SEARCH_FOLLOW_SECS` seconds (15), each plan that changed in the database and that it has not got: those saved
through another replica, and those whose own write to the index failed or was cut off by a crash. So a plan that is missing
for longer than that has a cause in the log, often a directory that cannot be written or a full disk:

- "the changes of plans did not reach the search index": it tries again at each look, from the same place, also after a restart;
- "the search index could not be filled": search lacks older plans until the fill, tried again at each look, has worked
  (with `SEARCH_FOLLOW_SECS=0`, at the next start);
- "the database is behind the search index": the service is connected to another database, or to an older copy, as after a failover that lost
  the last changes. It fills the index again by itself at the next look, or with `SEARCH_BOOT_REINDEX` off not at all. When the new server had already
  passed the old one's transactions by the time of the look, nothing shows it: after such a failover rebuild by hand.

To rebuild by hand, either way for each replica, as each has its own index:

- **stop the service**, run `<service> task search_reindex`, and start it. The
  command cannot open the index while the service runs;
- or, with little interruption, remove the file `complete` and restart. This
  replaces every plan's entry and takes out the deleted plans, but does not clear the index first.

### Uploads or downloads fail

`404` on a download: the file is not in `ARTIFACT_DIR` (a lost volume, or a
second replica without shared storage). `422` on upload: the type or size is not
allowed (`ATTACHMENT_MAX_BYTES`, the allow-list). Out of disk: grow the volume,
then check the database too.

### A browser app reports a CORS error

Add the app's exact origin to `CORS_ORIGINS` and restart. There is no wildcard
by design.

### Notifications or webhooks do not arrive

Check the sink's delivery log in the app, the SMTP settings (`SMTP_*`), and that
`SINKS_TICK_SECS` is not `0`. An email that stays `queued` in `GET /api/email-deliveries` was being sent when its sender
stopped; it is tried again after 5 minutes, five attempts in all, and then it is `failed`. When its person has removed the
destination meanwhile, it is `failed` at once and `last_error` says so. Webhook targets on loopback addresses are refused
unless `SINKS_ALLOW_LOOPBACK` is set (for testing only).

For the operator's webhook targets, an administrator reads `GET /api/webhook-deliveries?status=failed`. A row with `0` attempts was
never sent: too many deliveries were waiting (`webhook_deliveries_refused_total` in `/metrics.prom` counts these; a slow or dead
receiver is the usual cause), or the service stopped first. Mend the receiver, then send each again with
`POST /api/webhook-deliveries/{id}/redeliver`.

## Routine tasks

**Rotate the token keys.** Publish the new key set at the issuer (keep the old
one until tokens signed with it expire). With `PASETO_KEYS_URL` the service
re-fetches on its refresh interval; with inline `PASETO_KEYS`, update the
secret and restart.

**Change the access policy.** Edit `ABAC_POLICY_FILE`; it is re-read without a
restart. A malformed policy falls back to the built-in default (so a bad edit
cannot open the service), and logs why.

**Take a backup now / restore.** [Backup and restore](backup-and-restore.md).

**Upgrade or roll back.** [Upgrade and migration](upgrade-and-migration.md).

**Take a public roadmap down now.** [Taking a public roadmap down urgently](roadmap-withdrawal.md).

**Investigate an incident.** Preserve first: take a backup, copy the logs. Then
use the audit log (per plan and estate-wide for auditors) to see who changed
what; the compliance extract and evidence pack are in the app. To cut access
quickly: revoke the user at the issuer (their token expires), rotate the keys
for everyone, or block the address or path at the proxy.

## Escalation

Record: the time, the symptom, the request ids from the logs, what you changed.
If data may have been lost or exposed, follow your organization's incident and
personal-data-breach process (see the [information governance pack](../governance/README.md)).
