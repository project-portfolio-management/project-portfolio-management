---
name: project-portfolio-management-skill
description: How to install, run and use Project Portfolio Management (a registry of plans with explainable duplicate matching, plus tasks, schedule, cost, resources and governance; Rust API, SvelteKit UI). Use when someone wants to run it, call its REST API, find duplicate plans, read portfolio views, or diagnose a startup or sign-in problem. Not for changing the code (see the maintainer skill).
---

# Using Project Portfolio Management

A REST service (Rust, PostgreSQL) and a web interface (SvelteKit) for one thing: a registry of **plans**. A plan is the one
recursive record: a portfolio, programme, project or anything else, with an optional `kind` label, and any plan may contain
any other. Around it sit tasks, schedule and critical path, earned value, costs, risks, issues, approvals, capacity and
portfolio views. A matching engine explains why two plans look like duplicates.

Read the repository's own text before answering from memory: `README.md`, `INSTALL.md`, `operations/runbook.md`, and
`spec/index.md` for what the product promises. If this skill and a document disagree, the document wins.

## Run it

Requirements: Podman with Compose (not Docker), or Rust 1.100.1 and PostgreSQL 19; Node 26 and pnpm for the interface.

```sh
# Real use: sign-in is ON. The service will not start without keys to verify tokens.
# Keep the three secrets and the name in a .env file beside compose.yaml: every later command needs them.
POSTGRES_PASSWORD='<long random>' PPM_REDIS_PASSWORD="$(openssl rand -hex 32)" PPM_CURSOR_KEY="$(openssl rand -hex 32)" PPM_DEPLOYMENT_ID=acme-example \
PPM_PASETO_KEYS_URL='https://auth.example.com/.well-known/paseto-keys' \
  podman compose up -d --build --wait
curl -fsS http://localhost:1241/_health/ready

# Looking around on your own machine only: sign-in OFF. Never expose this.
POSTGRES_PASSWORD=x PPM_REDIS_PASSWORD=x PPM_CURSOR_KEY="$(openssl rand -hex 32)" PPM_DEPLOYMENT_ID=try-out \
  podman compose --profile dev-insecure up -d --build --wait postgres migrate api-dev-insecure
curl -s http://localhost:1241/api/plans

# Interface (needs the API running)
cd project-portfolio-management-ui-with-svelte && cp .env.example .env && pnpm install && pnpm dev   # http://localhost:5173
```

- Sign-in is on by default, and `production` with it off is refused. Tokens come from PASETO keys or a Keycloak realm
  (which can broker Microsoft Entra ID): `operations/sign-in-with-entra.md`.
- A person is the token's `sub`, never the email.
- Production does not migrate on start: run the one-shot `migrate` job deliberately (`<service> db migrate`).
- The workforce-service bridge is off until `PROJECT_PORTFOLIO_MANAGEMENT_WORKER_SERVICE_URL` is set; capacity views say
  `unknown` rather than guess.

## Use the API

The complete route list is `project-portfolio-management-service-with-rust/api-routes.txt`; each route is documented in
`openapi.json` beside it and served at `/api-docs/openapi.json` (interactive: `/swagger-ui`). Do not guess a path: read those.

Where things are:

| Need | Look at |
|---|---|
| Plans, and everything about one plan (tasks, goals, risks, schedule, costs) | `/api/plans`, `/api/plans/{pid}/…` |
| Find or avoid duplicates | the search and duplicate-check routes under `/api/plans` |
| Portfolio views for a role | `/api/executive`, `/api/financials`, `/api/board`, `/api/risk`, `/api/at-a-glance`, `/api/director-packs` |
| Ideas, proposals, objectives, KPIs | `/api/ideas`, `/api/proposals`, `/api/objectives`, `/api/key-results`, `/api/kpis` |
| Capacity and people | `/api/capacity`, `/api/capacity-heatmap`, `/api/skill-pools`, `/api/timesheets` |
| Approvals and governance | `/api/approvals`, `/api/change-requests`, `/api/escalations`, `/api/documents` |
| The caller's own work | `/api/me/…` |
| Health and metrics | `/_health/live`, `/_health/ready`, `/_health/startup`, `/metrics.prom` (token needed) |

Send `Authorization: Bearer <token>` unless the service is in the sign-in-off dev profile.

## Things the product does, so do not "fix" them

- **Absent evidence is `null` with a reason, never zero.** An unknown figure stays unknown.
- **Money is integer minor units, per currency, and is never summed across currencies.**
- **A private plan reads as a plan that does not exist** to someone who may not read it (a `404`, same body): do not treat
  that as a bug or try to tell the two apart.
- `kind` is a label. It never decides matching.
- A duplicate match is advice with reasons; merging is a deliberate act and is audited.
- Welsh and other translations are machine-written until a speaker reviews them. Never call one reviewed.

## When it does not work

Start at `operations/runbook.md` (symptom list) and these probes: `GET /_health/ready` (`503` means the database, queue or
cache failed), `<service> doctor --config` (configuration as resolved), `<service> db status` (migrations).
`<service>` is `podman compose run --rm --no-deps api /app/project-portfolio-management`; without `--no-deps` Compose applies the
pending migrations first, even for a command that only looks.

- Will not start: no verification keys, or `production` with sign-in off. Say which, and show the log line.
- `401` everywhere: the token issuer or keys do not match the service's configuration.
- `404` on a plan you know exists: you may not be allowed to read it; ask an administrator rather than retrying.
- A probe on `/_ping`, `/_health` or `/_readiness` fails: those paths are gone; use `/_health/live|ready|startup`.

## Upgrading and backups

Deploy a release **tag**, never `latest`. Read the changelog entries between your version and the target (look for
Breaking and Changed) before you upgrade. Migrations only move forward; rollback is a restore.
See `operations/upgrade-and-migration.md`, `operations/backup-and-restore.md`, `operations/deployment.md`.

## Behave like this

- Say what you did not run. Never claim a command passed that you did not run.
- Quote the file or route you rely on. Keep secrets, tokens and personal data out of what you write down or send on.
- Do not change code or specs on a user's behalf unless asked; point to `CONTRIBUTING.md`, and for repository changes use
  the maintainer skill.
- Questions the specification does not answer are listed in `spec/16-open-questions.md`; say "undecided" rather than invent.
