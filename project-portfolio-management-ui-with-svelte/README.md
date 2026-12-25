# project-portfolio-management-ui-with-svelte

Operator UI for the [Portfolio Service](../project-portfolio-management-service-with-rust):
plan **identity CRUD + matching + merge** over **one recursive
`/api/plans` collection**, plus the **project-management workspace**
(Kanban task board, governance, schedule) and a wide set of oversight /
executive views.

SvelteKit 3 · Svelte 5 (runes) · TypeScript strict · SPA · Lily Design
System (DataGrid, KanbanBoard, GanttChart, CalendarView, pickers) · Lily Svelte Headless · 17-locale i18n · full
theme catalogue.

> **Status: implemented (v0.3.2), verified 2026-12-23.** `pnpm run check`
> is 0 errors / 0 warnings and the vitest suite passes. There are 101 page
> routes (2026-11-04). Test, API-route and locale counts are in the entity spec's [§14 generated block](../spec/14-implementation-status.md). The live work queue is [`spec/index.md`](spec/index.md) §13;
> the repo-level backlog is [`../tasks.md`](../tasks.md). Contributor
> conventions are in [`AGENTS.md`](AGENTS.md).

## Plans

The entity is a single recursive **plan** collection: every record is a
plan under `/api/plans`, with one REST collection / list / CRUD, and
matching runs across the whole collection (it is **not** gated by kind).
A plan carries an **optional** `kind` descriptive label (Portfolio /
Project / Product / Program / Practice / Process / Purpose / Pathway /
Proposal) and an optional `parent_ref` to another plan
— any plan may contain any other, so a plan detail page rolls up its
children.

| Concept | Value |
|---|---|
| Endpoint base | `/api/plans` |
| Record type | `Plan` (matcher DTO as JSONB) |
| `kind` | optional label: `Portfolio` / `Project` / `Product` / `Program` / `Practice` / `Process` / `Purpose` / `Pathway` / `Proposal` |
| `parent_ref` | optional pid of the containing plan |

## Routes

Every plan route lives under the static `plans/` directory.

| Route | Purpose |
|---|---|
| `/` | Landing — links into Plans |
| `/dashboard` | PPM dashboard — site tiles + RAG / stage rollups |
| `/plans` | Plan index (Lily DataGrid with a filter box; selecting a row opens the detail) |
| `/plans/new` | Create |
| `/plans/[pid]` | Detail + edit / delete / check-duplicates |
| `/plans/[pid]/edit` | Edit |
| `/plans/merge` | Fold a confirmed-duplicate plan into a survivor, with an optional preview and a recent-merge history table |
| `/plans/[pid]/board` | Per-plan task Kanban + sprints + honest burndown + standup digest |
| `/plans/[pid]/governance` | Governance panel — stage / risk posture / budget variance, gate journey, risks, budget lines, benefits + ROI, OKR mappings, milestones, allocations |
| `/plans/[pid]/schedule` | Plan schedule — child timeframes, critical-path badges, finish-start violations |
| `/ceo` | One-screen CEO dashboard (six tiles); fits 1080x810 and 810x1080 without scrolling |
| `/announcements` | Announcement feed |
| `/me`, `/me/calendar` | My work (today's tasks) and my calendar |
| `/kpis`, `/okrs`, `/milestones` | Key measures, goals and key results, milestones (late first) |
| `/cost-rates` | Cost rates (effective-dated; finance area only) |
| `/cost-risk` | Portfolio cost-risk Monte Carlo |
| `/resources`, `/resources/rbs` | Role demand vs supply; resource breakdown (roles, people, skills) |
| `/display` | Display preferences: simple view, dyslexia font |
| `/tour` | Guided tour |
| `/plans/[pid]/work` | Work and assignments, contours, scheduling rules |
| `/plans/[pid]/costs` | Plan costs |
| `/plans/[pid]/what-if` | What-if schedule sandbox: preview, then commit |
| `/plans/[pid]/wbs` | Work breakdown tree with generated codes (table twin past 500 rows) |
| `/plans/[pid]/onboarding`, `/plans/[pid]/handover` | Onboarding and offboarding checklists; handover of work |
| `/plans/[pid]/{critical-path,earned-value,raci,leveling,schedule-health,schedule-risk,cost-risk,joint-risk,flow,calendar}` | Scheduling canon: critical path network, earned value, RACI, leveling, schedule health, schedule and cost risk, flow metrics, working calendar |
| `/auditor`, `/compliance`, `/regulator`, `/risk`, `/security`, `/engineering`, `/board`, `/calendar`, `/automations`, `/reviews`, `/prioritization`, `/lifecycle` | Oversight, governance and workflow views (see `src/routes`) |
| `/executive` | CEO area: portfolio-health briefing (server-derived RAG), decision log, benefits realization |
| `/financials` | CFO area: budget variance (category / kind / plan) + per-currency exposure — minor units, no FX |
| `/technology` | CTO area: technology radar (`tech:` tags) + dependency-risk lens (fan-out, red predecessors) |
| `/gantt` | Schedule Gantt (Lily GanttChart) — the selected plan's dated child plans as task bars, dependencies as a text summary per task, critical path in colour and words, zoom and CSV/Excel export (read-only) |
| `/capacity` | Resource capacity — per-person rollup over a window; over-allocation flagged |
| `/capacity-heatmap` | Demand and supply by skill pool and month; a linked pool's supply from the workforce service, with its reading and what was entered here beside it (FB-6) |
| `/skill-pools` | Skill pools and their link to the workforce service's pool: set or remove it (FB-6) |
| `/capacity-commitments` | Set a capacity commitment (supply or demand) and see what was sent to the workforce service (FB-6, FB-5) |
| `/ideas` | Idea board — capture, vote, dismiss, convert to a draft proposal |
| `/objectives` | OKR objectives registry + per-objective alignment rollups |
| `/proposals` | Work-intake board — proposal pipeline (draft → … → promoted) + duplicate-demand checks + promote-to-plan |
| `/reports` | Saved reports — definitions, synchronous runs, CSV download |
| `/scenarios` | Scenario planning — what-if candidate portfolios, evaluate, commit |
| `/onboarding` | Operator onboarding — a role-by-role first-hour walkthrough (executive, PMO, resource manager), each step linking the page it lands on |
| `/signin` | Magic-link sign-in (BFF flow) |
| `/verify` | Magic-link verification landing page |

## Layout & chrome

Global navigation is a full-width **top navigation bar** with a
**leftmost hamburger** toggle (no left sidebar; main content is
full-width). The nav has a single **Plans** destination (no collection
switcher). The chrome area carries:

- a **theme selector** (`lily-design-system-svelte-theme-picker`) —
  selecting a theme restyles the whole site (full shared catalogue);
- a **locale selector** (`lily-design-system-svelte-locale-picker`) —
  17 locales (`ar-001`, `bn-001`, `cy-001`, `de-001`, `de-de`, `en-001`, `es-001`,
  `fr-001`, `hi-001`, `id-001`, `ja-001`, `ko-001`, `pt-001`, `ru-001`, `vi-001`, `zh-001`, `zh-cn`; `LOCALES` in `src/lib/locales.ts`).
  Pages live under a locale prefix (`/cy-001/plans`); a two-letter prefix such
  as `/en/plans` is not a locale and is not forwarded. Only `ar-001` renders
  RTL;
- a session affordance: **Sign in** leads to this app's own `/signin` +
  `/verify` magic-link pages (BFF), which establish a server-side
  session and set an httpOnly `__Host-mxi_session` cookie. The browser
  holds no token — this app's SvelteKit server acts as a BFF, exchanging
  the session for a short-lived PASETO v4.public token and calling the
  service through the same-origin `/api/proxy` route. See
  `agents/share/authentication-sessions.md` (shared family guidance, not in this repository)
  (RS256/JWKS not used).

## Prerequisites

- Node 26 (`engines.node` is `=26`) and pnpm
- A running [Portfolio Service](../project-portfolio-management-service-with-rust)
- Published `@lilydesignsystem/*` packages (installed from npm via `pnpm`)

## Quick start

```bash
cp .env.example .env     # PROJECT_PORTFOLIO_MANAGEMENT_API_URL=http://localhost:1241
pnpm install
pnpm dev                 # http://localhost:5173
```

## Configuration

Both vars are read **server-side only** (`src/lib/server/config.ts`) by
the BFF proxy and the auth exchange — the browser never sees them.

| Var | Default | Purpose |
|---|---|---|
| `PROJECT_PORTFOLIO_MANAGEMENT_API_URL` | `http://localhost:1241` | Portfolio service REST base URL, forwarded to by `src/routes/api/proxy/[...path]`. |
| `AUTH_API_URL` | `http://localhost:1241` | Authentication service base URL (BFF-side magic-link + session→PASETO exchange, `src/lib/server/auth.ts`). |
| `PUBLIC_OIDC_SIGNIN_ENABLED` | unset | Set to `true` to show the opt-in "Sign in with SSO" link on `/signin` (OIDC via the auth service; `/signin/sso` is a 404 otherwise). |

## How it works

The plan record body **is** the `project_portfolio_management_matcher::Plan`
shape (name, code, owner org, status, timeframe, goals, keywords, tags,
relationships, identifiers, sameAs, an **optional** `kind` label, and an
optional `parent_ref`). The form edits these; `check-duplicates` posts the
current record and lists stored matches **across the whole collection**
with their score and confidence **across the whole collection** (matching
is **not** gated by `kind`). The standalone `/plans/merge` page folds a
confirmed duplicate into a survivor (`POST /api/plans/merge`) and shows a
recent-merge history table (`GET /api/plans/merges/recent`).

**Not yet built**, per [`spec/index.md`](spec/index.md) §13: a
per-plan audit timeline (`GET /api/plans/{pid}/audit`), a recent-activity
feed (`GET /api/plans/events/recent`), a per-component match-score
breakdown visual, and a child-plan roll-up on the detail page
(`GET /api/plans?parent={pid}`). The roll-up has a repository method
(`listPage()`'s `parent` scope) that no page calls; the others have no
repository method, type or UI element yet. The one partial exception is name search:
`PlanRepository.search()` wraps `GET /api/plans/search?q=` and is called by
`/search` and the command palette.

A plan is also a **project-management workspace**: its operational
sub-resources (goals, tasks, issues) live in the service under
`/api/plans/{pid}/…` and are **not** part of the matching surface (except
goal titles). The governance and schedule views (and the top-level Gantt /
dashboard / capacity views) consume those and the PPM endpoints.

## Testing

```bash
pnpm run check         # svelte-check (strict, 0 errors / 0 warnings)
pnpm run build
npx vitest run         # unit suite (tests/unit, jsdom)
pnpm run test:coverage # the same with line coverage (../COVERAGE.md)
pkill -f 'vite preview'   # clear a stale preview server first
npx playwright test    # e2e (tests/e2e): builds, serves `vite preview` on :4173
npx playwright test --project=mobile   # 390x844 audit of every route
```

Playwright specs stub the backend with `page.route`, so no running service is
needed. `tests/e2e/a11y.spec.ts` runs an axe audit over every page route
(enumerated from `src/routes`); `tests/e2e/ceo.spec.ts` checks the CEO
dashboard at 1080x810 and 810x1080.

## Licence

Licence is any of these, or contact us for custom licence options.

* [MIT](https://opensource.org/license/mit) ([SPDX: MIT](https://spdx.org/licenses/MIT.html)), text in [`../LICENSES/mit/index.md`](../LICENSES/mit/index.md)
* [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) ([SPDX: Apache-2.0](https://spdx.org/licenses/Apache-2.0.html)), text in [`../LICENSES/apache-2.0/index.md`](../LICENSES/apache-2.0/index.md)
* [GNU General Public License v2.0](https://www.gnu.org/licenses/old-licenses/gpl-2.0-standalone.html) ([SPDX: GPL-2.0-only](https://spdx.org/licenses/GPL-2.0-only.html)), text in [`../LICENSES/gpl-2.0-only/index.md`](../LICENSES/gpl-2.0-only/index.md)
* [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0-standalone.html) ([SPDX: GPL-3.0-only](https://spdx.org/licenses/GPL-3.0-only.html)), text in [`../LICENSES/gpl-3.0-only/index.md`](../LICENSES/gpl-3.0-only/index.md)
* [BSD 3-Clause License](https://opensource.org/license/bsd-3-clause) ([SPDX: BSD-3-Clause](https://spdx.org/licenses/BSD-3-Clause.html)), text in [`../LICENSES/bsd-3-clause/index.md`](../LICENSES/bsd-3-clause/index.md)
* [UK Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/) ([SPDX: OGL-UK-3.0](https://spdx.org/licenses/OGL-UK-3.0.html)), text in [`../LICENSES/ogl-uk-3.0/index.md`](../LICENSES/ogl-uk-3.0/index.md)
* [Creative Commons Attribution Share Alike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/) ([SPDX: CC-BY-SA-4.0](https://spdx.org/licenses/CC-BY-SA-4.0.html)), text in [`../LICENSES/cc-by-sa-4.0/index.md`](../LICENSES/cc-by-sa-4.0/index.md)

SPDX expression: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`.
