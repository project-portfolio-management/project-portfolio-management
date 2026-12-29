## 16. Open Questions

Open questions resolve into §13 tasks or §5–§12 amendments when
decisions are made. Matcher-internal questions migrate to the matcher
spec §16 once that crate is scaffolded.

- **OQ-1 — Validation status code.** Confirm `422` (not `400`) for a
  blank `name`, a malformed `EntityRef` / `parent_ref`, a containment
  cycle, a malformed deterministic identifier, a self-referencing /
  inverse-inconsistent relationship, and a malformed `in_language` —
  matching the family convention (person / place / care-pathway
  services resolved this to `422`). `400` stays for malformed bodies
  (JSON rejection). (Lean: `422`; feeds T-3 / T-9.)
- **OQ-2 — Duplicate-check scale strategy.** `check-duplicates` already
  uses Tantivy to retrieve candidates. At portfolio volumes, does it
  meet [NFR-2](07-non-functional-requirements.md), or would JSONB GIN
  pre-filtering on names and goal titles help? The PR-9 measurements
  cover the explicit check. Create-time detection (FR-11a) is separate.
- **OQ-3 — Sub-resource indexing & the JSONB boundary.** The thin
  record is pure JSONB; the sub-resources are relational. Confirm the
  index set (`tasks.status`, `tasks.assignee_ref`, `issues.severity`,
  `parent_pid`) and whether `goals` should ever be promoted out of
  `data.goals[]` into its own table if goal-level querying becomes hot
  (today it stays in the payload as the §5.3 bridge).
- **OQ-4 — `owner_org_id` / `parent_ref` identity.**
  `owner_org_id` is an `EntityRef` `organization:<id>`;
  `parent_ref` is an in-entity parent-plan `pid`. Should the service
  soft-validate that the org / parent plan exists (lazy
  verify-on-read for the org, like the link aggregator,
  cross-service-linking.md §5.1 (shared family guidance, not in this repository);
  a local `plans` lookup for the parent), or treat both as opaque
  optimistic references (no target call on the write path)? (Lean:
  opaque + optimistic for the org; soft-validate `parent_ref`
  locally since it is in this service's own `plans` table — this is
  also where the containment-cycle check runs.)
- **OQ-5 — Goal as payload field vs sub-resource — write authority.**
  Goals are both a payload field and a CRUD sub-resource (§5.3). When a
  goal is edited via the sub-resource endpoint and the plan is
  also `PUT` wholesale, which write wins? (Lean: last-writer-wins on
  `data.goals[]`, both transactional; document the merge so a
  concurrent goal add isn't lost — confirm in T-4.)
- **OQ-6 — Open-enum `Custom` arms vs free string.** `PlanStatus`
  / `GoalStatus` carry a `Custom(String)` arm; `PlanKind` does
  **not** (it is a closed set of labels). `status` and the optional
  `kind` label are never scored, so their arms raise no matching
  question; for `GoalStatus`, is the open arm ever used in matching
  (goal *titles* are scored, not goal status, so the answer is no —
  confirm in T-2)?
- **OQ-7 — Cross-department duplicate threshold.** Two departments
  chartering the "same" initiative under different names, owner orgs, and
  codes will score mainly on name + goals. Is the default threshold
  (0.85) right for portfolio dedup, or should the entity ship a tuned
  preset? (Lean: start at family default; tune from real data.)
- **OQ-8 — Sub-resource volume vs the matcher boundary.** Confirm the
  partition holds under load: a plan with thousands of tasks /
  issues must not bloat the matchable `data` (it does not — they are
  separate tables, §5.6 / §10.1), and `goals[]` must stay bounded.
  Should the spec cap `goals[]` length to keep the match input small?
  (Lean: soft cap with a warning; revisit with data.) **Sharpened
  2026-08-25 by the OKR engine (§5.9.2):** the pressure on `goals[]` is
  now lower, not higher, because the volume an OKR practice generates —
  key results and dated check-ins — lives in its own tables. What rides
  in the payload is still one line per objective. The open part is
  whether an objective *title* set large enough to matter for Jaccard
  scoring is reachable in practice.
- **OQ-9 — Cross-label near-duplicates (kind gate removed).** With the
  kind gate gone (§5.5), two plans labelled `Project` and `Product`
  that describe the "same" initiative now **match directly** on their
  shared signals — the cross-label case this question once worried
  about is handled by kind-agnostic matching itself. Remaining nuance:
  when the labels genuinely mean *different* things (a product vs the
  project that builds it), should an operator preset down-weight or an
  operator disambiguate at review time? (Lean: rely on the other
  signals + the review queue; no label-based penalty — confirm with
  real data.)
- **OQ-10 — Is a product a plan?** A tool that nobody funds is not funded work, yet the plan record carries everything an evaluation needs, including the plan guard. (**Decided 2026-11-05:** a plan, subject to the census in PE-1. PE-D1.)
- **OQ-11 — Service record or help desk?** (**Decided 2026-11-05:** a service record, fed by a service desk where there is one. SM-D1.)
- **OQ-12 — Who reviews bundled assessment templates?** They touch legal wording. (**Decided 2026-11-05:** they ship as drafts, marked unreviewed, as translations do. PE-D5. No reviewer is named yet.)
- **OQ-13 — This project's role under the EU Cyber Resilience Act.** A legal question, not answered here. (**Decided 2026-11-05:** no role claimed, as nothing commercial is planned; revisit with legal advice before any commercial step. SM-D5.)
- **OQ-14 — Should the service serve anything without a token?** A public product roadmap (RE-4) is written for
  health boards, government and the public, and DHCW publishes theirs on a public site. Today every read needs a
  token, and public share links (BR-9) were declined. (Lean: yes, but only as an opt-in public reader of roadmaps a
  person published, from plans that are neither private nor marked, with a whitelisted set of fields that names no
  person, and a census test in front of it.)
  (**Built 2026-11-14 as the lean says, off by default** (RE-4). **Decided 2026-11-15 by the owner:** supported as
  an opt-in. It stays off by default; a deployment that wants public roadmaps turns it on, and the deployment guide
  documents it as supported, with the rule that roadmap text names a role or a team, never a person. This is a
  position on what the project supports, not a review of a deployment: it does not change DPIA risk 17, and a
  deployment that turns the reader on still owns that risk.)
- **OQ-15 — Offer this service as the API the DHCW Roadmap Editor plans?** Its guide plans a PostgreSQL-backed HTTP API
  to replace Google Sheets behind one port ([lessons](lessons/dhcw-roadmaps/index.md)). (Lean: write the mapping
  and a dry-run import (RE-5), and leave any approach to DHCW to the owner. Do not shape the data model to their
  spreadsheet beyond what RE-1 needs anyway.)
  (**Decided 2026-11-16 by the owner: not now, and the path stays open.** Nothing is offered to DHCW. The mapping
  ([`operations/dhcw-roadmaps-editor.md`](../operations/dhcw-roadmaps-editor.md)), the dry run and the apply step
  stay as interop features of this service, kept working by their tests. Nothing more is built for the Roadmap
  Editor alone unless DHCW asks; a change that is useful without them, such as organization short names and names in
  other languages (FR-16e18), is judged on its own. Revisit when DHCW asks, or when the owner chooses to offer it.)
  (**Update 2026-11-23, from a second reading of DHCW's repository:** DHCW has accepted a design for its own API, a Python
  FastAPI service over PostgreSQL with its own OpenAPI contract (ADR-015 to ADR-020), though it is not yet built. The
  question is therefore answered from their side as well. The mapping and the dry-run import stay as they are, and nothing
  is added toward an adapter. [Lessons](lessons/dhcw-roadmaps/index.md), "Second reading".)
- **OQ-16 — SAML 2.0 sign-in?** NHS Wales and other public bodies may run identity providers that offer SAML, and a
  procurement briefing lists it (SA-D2). The service verifies OIDC tokens only (NFR-18).
  (**Decided 2026-11-21 by the owner: stay OIDC-only, not SAML, until a customer needs it.** Nothing SAML is built,
  directly or as a bridge in the service. A SAML-only provider reaches the service through a broker the deployer
  runs, such as a Keycloak realm. Revisit when a customer needs SAML and cannot broker it.)
- **OQ-17 — How much history of a plan must a deployment keep and show?** Today `audit_logs` records the act (who did
  what, to which entity, and when), and `schedule_baselines` freeze a schedule. DHCW's design for its roadmap database keeps,
  for every write, a snapshot of the whole roadmap and a change summary of each field's old and new value, so "who last
  changed this field" and "show it as it was" are queries, and a restore writes forward ([lessons](lessons/dhcw-roadmaps/index.md),
  lesson 12). Does a portfolio office need that for a plan, and for which fields? (Lean: ask the owner before building;
  start with a read-only "who last changed this" for a plan's own fields, and decide the audit hash chain (SA-7) with it. This
  is `RE-18`, and a non-answer leaves SA-7 as it is.)
- **OQ-18 — Is the recommendations register part of this service?** The advice is yes, because the work that answers a
  recommendation (plans, tasks, control actions) is here; the alternative is a generic link to a register kept elsewhere
  ([spec/outcome-follow-through.md](outcome-follow-through.md) `OF-D1`, task `OF-1`). Blocks `OF-1`.
- **OQ-19 — Who may verify a recommendation?** An independent role, as confidence is independent, or any named person who is
  not the owner (`OF-D2`). Both refuse the owner. (Lean: an independent role where one is configured, otherwise any other
  person.) Blocks `OF-1` and `OF-2`.
- **OQ-20 — Are standing decision limits wanted?** A register of limits per kind and value makes "decided two levels above its
  limit" checkable, but it is worth only if it is kept up to date (`OF-D3`, `OF-4b`). (Lean: not until a deployment will
  maintain them.)
- **OQ-21 — Is an anonymous team view of confidence wanted at all?** Small teams may see nothing, because the minimum group size
  hides them (`OF-D4`, `OF-13`). (Lean: ask a deployment first; it is the most sensitive of the sixteen ideas.)
- **OQ-22 — Does the service own the confirmation that someone reviewed access?** `GET /api/access-review` reports who has
  access, with a decision column in a CSV that is kept elsewhere. DHCW's STY-114 records, per membership, who confirmed it and when,
  and shows what is overdue after six months. The alternative is that the report stays a report and the organization records
  confirmations in its own system. (Lean: yes, small: a person, a date and a decision per grant, and an overdue read; no
  reminder and no screen at first. That is `RE-22`. A no leaves the report as it is.)
  (**Decided 2026-11-29 by the owner: yes.** Built as `RE-22`: `access_confirmations`, `POST /api/access-review/confirmations`.)
- **OQ-23 — Are operators' browsers ever shared?** DHCW's threat model names two cases: user B signs in while user A's tab holds an
  open form and the form submits as B (TM-24), and B clicks A's account after A signed out of the identity provider (TM-25). Their
  answer is a person id on every write, refused on a mismatch, and `prompt=select_account` on each sign-in. Here the sign-in
  start sends no `prompt` and a write carries no person id; the UI has an idle timeout. If operators use their own devices, say
  so and it becomes an accepted risk (the next number in `governance/accepted-risks.md`); if a workstation is shared, a task is
  needed. (Lean: own devices, accepted, with `prompt=select_account` added anyway, as it costs one parameter. Asked 2026-11-30.)
- **OQ-24 — Must a release be approved by a person an agent session cannot be?** DHCW's ADR-021 starts from the fact that the
  repository is public and agent sessions hold the `main` ruleset's bypass credential, so neither a GitHub approval nor a push
  to `main` proves a person chose to release; their approval sits in Google Cloud, with the approver's account kept from agents.
  Here `release.yml` builds and pushes the image to GHCR on any `v*.*.*` tag, has no `environment:` and so no required reviewer,
  and only checks that CI passed for the commit (PR-1). Agent sessions push branches and `main` under `AGENTS.md`; whether one can
  push a tag was not tried, and branch protection on `main` is not set (owner). Options: (a) a GitHub Environment `release` with
  you as the required reviewer, which an agent session cannot approve if it does not hold your account; (b) tags only from you
  (a tag-protection rule, signed tags); (c) accept the risk (the next number in `governance/accepted-risks.md`), since the
  image is not yet deployed to anything that matters. (Lean: (a), one setting and one job line; asked 2026-12-02.)
- **OQ-25 — How does a plan record its time zones?** A plan may be in several (§7.x). To decide: whether the zones are
  listed on the plan, derived from its people and working calendars, or both; whether one of them may be marked as the
  zone its deadlines are judged in, instead of the deployment's; and how working hours that do not overlap affect
  scheduling and meeting times. A nomad worker's zone is personal data and may reveal their whereabouts. (Lean: a list of
  IANA names on the plan, in the service's own records and never used as matching evidence; one optional deadline zone,
  falling back to the deployment's; no tracking of a person's location, only a zone they set themselves.)
- **OQ-26 — Does this project ship a public roadmap page?** The reader (FR-16e22) serves JSON with no token, off by
  default. DHCW's readers search, filter by organization, share a filtered view and read in Welsh on a phone. Either
  this project ships a page that does that, or a deployer's own site reads the API (P4's open question 1). A page is
  a new public surface with its own accessibility, language and security work. An API alone leaves each deployer to get the
  national-work rules right. (Lean: the API first, with RE-38's filter and counts so the rules live in one place; a
  page only when a deployment asks.) Decides RE-38 and the reader-facing journeys in
  [public-product-roadmap-value.md](public-product-roadmap-value.md). Asked 2026-12-17.
- **OQ-27 — May a public roadmap name a contact?** DHCW shows a public product lead, chosen for readers and granting
  no access, as part of accountability. plan.md §92 recommended naming no person. (Lean: an optional free-text
  `public_contact` of at most 200 characters, edited and published like the vision, classified public in the reader's
  census, with the editor recommending a role, a team or a shared mailbox. Never a person reference, never derived from
  the plan's lead. Not built until answered.) Asked 2026-12-17.
- **OQ-28 — Is 99% test coverage a gate, a floor or an aim?** [`COVERAGE.md`](../COVERAGE.md) sets no threshold and leaves it to the
  maintainers. The service crate is at 97.44% of lines and needs about 1,200 more to reach 99%; the web interface's unit tests are at
  28.49%, without its browser tests. Options: (a) a gate at 99%, which blocks every merge until it is reached; (b) a floor for each crate at its
  last measured figure, which can only rise, with 99% as the aim; (c) no threshold, as now. (Lean: (b). A gate at 99% rewards tests that run a line
  and check nothing.) Decides AU-156. Asked 2026-12-22.
  (**Decided 2026-12-25 by the owner: (b).** 99% of lines is the aim; no Rust crate may fall below its last measured CI figure (`domain` 99.48%, `datetime` 99.21%, `migration` 99.71%, `service` 97.56%; CI run `51865435902`, `scripts/coverage-summary.py --check-floors`). Floors can only rise.)
- **OQ-29 — What happens to the `v0.4.0` tag and release?** They date from 18 October 2026, before the project was renumbered to 0.1.0, and are
  older than every later release, so anything that picks the highest version picks the oldest. Options: (a) mark the release as withdrawn and
  keep the tag; (b) delete both, which breaks anyone who pinned them; (c) leave them, and skip 0.4.0 when the version gets there. (Lean: (a)
  with (c)'s skip.) Decides AU-158. Asked 2026-12-22.
  (**Decided 2026-12-25 by the owner: (a) with (c)'s skip.** Marked on GitHub as "v0.4.0 (withdrawn)"; the tag stays so nothing pinned breaks, and the version number is never reused. Closes AU-158.)
