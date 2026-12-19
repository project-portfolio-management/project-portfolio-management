# Portfolio Entity — Living Specification

> **Source of truth — for the cross-subproject contract.** This >
> document is the canonical artefact for the **portfolio entity as a >
> whole**: how the trio composes (front-end → service REST API → >
> embedded matcher), the DTO contract (the API DTO **is** the >
> matcher's `Plan` type, persisted as JSONB), shared invariants, > the
> partition between the thin matchable `Plan` record and the >
> high-volume operational sub-resources (goals, tasks, issues), the >
> optional `kind` label (Portfolio, Project, Product, Program, Practice,
> Process, Purpose, Pathway, Proposal) and its > single recursive
> `/api/plans` collection, general `parent_ref` > containment, and
> entity-wide goals. Each subproject's own `spec/` remains the single
> source of > truth **for that subproject's internals**. When this spec
> and a > crate spec disagree about crate internals, the crate spec
> wins; when > they disagree about the integration contract, this spec
> wins. Open a > task in the repo-root tasks.md (older T-n items: §13) to bring the loser in line — do not
> silently rewrite > either spec. > > **§5 is the canonical domain
> model.** This entity-level spec owns > the canonical `Plan` domain
> model, the optional `PlanKind` label, > recursive `parent_ref`
> containment, and the sub-resource partition; > the matcher and service
> crate specs reference §5 rather than > redefining it. > > **Three-part
> PRs.** A behavioural change is one PR: spec edit + code > edit + test
> edit. See
> [`agents/spec-driven-development.md`](../agents/spec-driven-development.md).

Subproject specs:

- [project-portfolio-management-service-with-rust/spec](../project-portfolio-management-service-with-rust/spec/index.md) — registry service + project-management tool (§1–§18)
- [project-portfolio-management-matcher-with-rust/spec](../project-portfolio-management-matcher-with-rust/spec/index.md) — matching library (§1–§25)
- [project-portfolio-management-ui-with-svelte/spec](../project-portfolio-management-ui-with-svelte/spec/index.md) — operator UI (§1–§18)

For shared infrastructure (technology stack, observability,
compliance), see the shared family guidance (`AGENTS.md` and `agents/share/*`, not in
this repository). For entity-level agent
reference (subproject map, models, matching, REST, testing), see
[`agents/`](../agents/).

## Table of contents

1. [Purpose and Vision](01-purpose-and-vision.md)
2. [Scope](02-scope.md)
3. [Stakeholders and Users](03-stakeholders-and-users.md)
4. [Glossary](04-glossary.md)
5. [Domain Model](05-domain-model.md)
6. [Functional Requirements](06-functional-requirements.md)
7. [Non-Functional Requirements](07-non-functional-requirements.md)
8. [Architecture](08-architecture.md)
9. [API Surface](09-api-surface.md)
10. [Persistence](10-persistence.md)
11. [Testing Strategy](11-testing-strategy.md)
12. [Compliance](12-compliance.md)
13. [Tasks](13-tasks.md)
14. [Implementation Status](14-implementation-status.md)
15. [Roadmap](15-roadmap.md)
16. [Open Questions](16-open-questions.md)
17. [References](17-references.md)
18. [Change Control](18-change-control.md)

## Cross-cutting sections

Topics that span several numbered chapters at once and are therefore
kept whole rather than split across them:

- [Locales](locales.md) — how a locale is named (`<language>-<region>`,
  never a bare two-letter code), the ten supported locales, the URL
  prefix, how a locale is chosen for a bare URL (remembered choice,
  then the browser's language, then `en-001`), and how that differs
  from a plan's `in_language`. Spans §5, §7 and §9.
- [Time-based analysis (TBA)](time-based-analysis.md) — the time
  dimension of delivery: the task transition log, cycle versus lead
  time, flow efficiency, rework and first-pass yield, cycle-time
  percentiles and the service level expectation, aging WIP, constraint
  ranking, and queueing-theory flow. Spans §5, §9, §10 and §12.
- [Mobile apps (MA)](mobile-apps.md) — the iOS (Swift, SwiftUI) and Android (Kotlin, Jetpack Compose) apps on Lily:
  the first slice's screens and service calls, OIDC sign-in with PKCE in the system browser, error handling,
  accessibility, and how the unreleased Lily libraries are fetched. Spans §7, §8 and §9.
- [Project management standards](project-management-standards/index.md) — ISO 21502, PMI (PMBOK 7) and IPMA
  (ICB4) mapped onto the service, and which of its terms are one method's (WW-1.22).
- [PRINCE2](prince2/index.md) — one example method, of UK-government origin
  (PRINCE2 7): its seven principles, practices and processes
  mapped onto what this entity already provides and what it would have
  to build, plus **the vocabulary trap** — a PRINCE2 management stage is
  a *fourth* ordered sequence, not the gate stage and not the project
  phase.
- [Brainitive lessons](lessons/brainitive/index.md) — what an open-source team workspace and its MCP server
  teach about retry-safe writes, evidence-backed status, webhook signing and security sweeps (ideas only; AGPL-3.0)
- [Personas](personas/index.md) — the portfolio office lead, the sponsor, the project or product lead and the
  reader of a public product roadmap, with numbered owner answers (none yet) and open questions (RE-12)
- [DHCW Roadmap Editor lessons](lessons/dhcw-roadmaps/index.md) — what a Welsh health body's editor for
  public Now / Next / Later product roadmaps teaches about change sets, freshness, bilingual text and public readers
  (ideas only; MIT)
- [Total Project Control](total-project-control/index.md) — Devaux's
  DIPP, expected monetary value and cost estimate to complete: is the
  value still to come worth the money still to spend? Implemented in
  `domain/src/tpc.rs`.
- [Flow Framework metrics](flow-framework-metrics/index.md) — the five
  value-stream metrics (Flow Time, Velocity, Efficiency, Load,
  Distribution) and their source. Four are delivered under TBA
  vocabulary; **Flow Distribution** — the mix of feature / defect /
  risk / debt work — is the new one. Committed in §1.6.
- [Organization-defined issue types, statuses and roles](issue-configuration.md) — Redmine's trackers, statuses, roles and
  workflow matrix, built on the custom workflows. A role here grants nothing (OC-1).
- [GitHub Pages site](github-pages-site.md) — the public site in
  `project-portfolio-management.github.io/` (SvelteKit, Lily's PickerBar, the UI's colour tokens): home, benefits,
  features, comparisons, tutorial and reference pages, the content copy, locale and direction, the meta content
  security policy, the tests and the `git subtree` publish (GP-1 to GP-6).
- [Special files for public repos](special-files-for-public-repos/index.md) —
  the standard top-level files of a public project (README, LICENSE, CITATION,
  NEWS, COMPARISONS, BENCHMARKS, INSTALL, CONTRIBUTING, RFC, CODEOWNERS,
  MAINTAINERS, CHANGELOG, AI_STATEMENT, GOVERNANCE, SECURITY), with a template
  for the AI statement. Requirement NFR-20.
- [Licenses](licenses/index.md) — the licence options and the SPDX expression.

## Where to look for what

- **Task status:** the repo-root [`tasks.md`](../tasks.md) is
  authoritative (LT / RM / PL / SC / KO / MS / CR / PJ series);
  [§13](13-tasks.md) holds only the older T-n build-out and points to it.
- **What is delivered, and what is not:** [§14](14-implementation-status.md).
- **Routes and persistence:** [§9](09-api-surface.md) and
  [§10](10-persistence.md); the service's own `spec/` and the mounted
  routes win on crate internals (see above).
- **Bulk import / export:** [bulk-import-export.md](bulk-import-export.md).
- **Local-first CI/CD (proposed):** [local-ci-cd.md](local-ci-cd.md).
- **Test and local CI optimization (`LC-4`, `LC-11`):** [tests/optimizations/index.md](tests/optimizations/index.md).
- **Learning, upskilling and economic viability (proposed):** [learning-economics.md](learning-economics.md).
- **Product evaluation (proposed):** [product-evaluation.md](product-evaluation.md).
- **Service management and security reporting (proposed):** [service-management.md](service-management.md).
- **Supplier assurance for a managed, hosted deployment (proposed; NHS Wales first):** [supplier-assurance.md](supplier-assurance.md).
- **Outcome follow-through, from activity to results (proposed):** [outcome-follow-through.md](outcome-follow-through.md).
- **Public product roadmap: what readers and leads need (proposed):** [public-product-roadmap-value.md](public-product-roadmap-value.md).
