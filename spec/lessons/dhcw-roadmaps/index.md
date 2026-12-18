# DHCW Roadmap Editor: lessons for this repository

Research date: 2026-11-14. Source: the repository
[DHCW-Digital-Health-and-Care-Wales/roadmaps-editor](https://github.com/DHCW-Digital-Health-and-Care-Wales/roadmaps-editor),
read at commit `cc81478` (2026-11-14). It has 72 commits, all from 10 to 14 November 2026. It is a static React 19 and
TypeScript app on GitHub Pages, MIT-licensed, copyright Digital Health and Care Wales. With it, DHCW Product Leads
edit the public Now / Next / Later roadmaps of their products.

**Sixth reading, 2026-12-07.** Head `00ea667`: 105 commits since the fifth. The API reached parity with the
spreadsheet, and agents deliver about 20 commits a day for one maintainer. New lessons 34 to 36 are in
[Sixth reading](#sixth-reading-2026-12-07); task ids RE-33 to RE-35 were assigned on 10 December, and the assessment is in
the audit of 7 December (`docs/audits/claude/2026-12-07-roadmaps.md`, removed after assessment on 10 December and kept in git history; its three lessons are RE-33 to RE-35).

**Fifth reading, 2026-12-02.** Head `45affea`: 27 commits since the fourth. The API grew its first product slices; the new
material for this repository is how it bounds database waits, checks its SQL routines, ends a hung test, keeps a public runbook
free of identifiers, and proves that a person chose a release. New lessons 28 to 33 are in
[Fifth reading](#fifth-reading-2026-12-02); the tasks are RE-27 to RE-31 and OQ-24.

**Fourth reading, 2026-11-30.** Head `d1257a9`: API-mode editor and sign-in, and a full-stack suite in CI. New lessons 26 and 27 are in
[Fourth reading](#fourth-reading-2026-11-30); the tasks are RE-26 and OQ-23.

**Third reading, 2026-11-29.** Head `5bddb272` (28 November): the API exists, with sign-in and route authorisation, and an identity
threat model. New lessons 20 to 25 are in [Third reading](#third-reading-2026-11-29); the tasks are RE-21 to RE-25.

**Second reading, 2026-11-23.** The repository was read again at `1da2008` (23 November): 302 commits, 230 of them
since the first reading, and renamed `roadmaps`. It is no longer only an editor. It is a pnpm workspace of the editor and
the public site, with a **PostgreSQL API designed but not yet built** (ADR-015 to ADR-020 accepted, 6 placeholder stories,
no `apps/api`). The new lessons, 12 to 19, are in [Second reading](#second-reading-2026-11-23); advice and tasks are in
[plan.md §94](../../../plan.md) and `RE-16` to `RE-20`. Lessons 1 to 11 are unchanged.

This file is a **map, not a transcription**. It covers what the editor does that bears on a portfolio service, what
this repository already has, and what to take. It follows the pattern of [brainitive lessons](../brainitive/index.md).
The decisions that came out of it are in [plan.md §88 to §92](../../../plan.md), and the tasks `RE-1` to `RE-14` are in
[tasks.md](../../../tasks.md).

**Licence.** MIT permits reuse with the notice kept. The stacks differ (React and Google Sheets there; Rust, PostgreSQL
and Svelte here), so in practice this repository takes ideas, and no code is copied.

**Evidence base.** Read: the README, `AGENTS.md`, the ADR index and ADR-008 and ADR-012 in full,
`docs/operations/replacing-google-sheets.md`, the Product Lead persona, the domain types `roadmap.ts`,
`roadmap-item.ts` and `roadmap-placement.ts`, the CI workflow, the head of `build/design-token-lint.ts`, the e2e
fixture header, and the file and backlog listings. **Not read:** most of the source, the unit tests, the public site
(a separate app, not in this repository), and the archived epics. Nothing was run. Every statement about behaviour
comes from the repository's own documents and types. The GitHub API refused metadata (the `nhs-wales` enterprise
enforces SAML), so the repository was read from a public `git clone`.

## What it is, and how it differs from this service

- **Two apps, one data source.** The editor is internal and used only by DHCW staff. A separate public site reads the
  same Google spreadsheet, rebuilds nightly at 02:00 UTC, and shows the published roadmaps. So **saving is
  publishing**, and the spreadsheet's format is a contract with the public site.
- **No backend.** The browser gets a Google token through Google Identity Services (token model, about an hour, kept
  in memory only) and calls the Sheets API directly. What a person can see is decided entirely by Google's sharing
  settings.
- **Sheets is temporary by design.** ADR-002 puts everything behind a `RoadmapRepository` port. The operations guide
  [replacing-google-sheets.md](https://github.com/DHCW-Digital-Health-and-Care-Wales/roadmaps-editor/blob/main/docs/operations/replacing-google-sheets.md)
  plans a **PostgreSQL-backed HTTP API** in its place, and lists the operations, error mapping, contract test and
  CORS that API needs.
- **Vocabulary trap.** Their "roadmap" is a **public product roadmap**: a short, outcome-worded list of what a
  product is doing now, next and later, written for health boards, Welsh Government and the public. This
  repository's "roadmap" (spec §15) is the project's own feature plan, and its `/roadmap` screen (NC-10) is an
  impact and effort matrix over ideas. Neither is the same as a task schedule or a Gantt chart. Tasks here call the
  new thing a **public product roadmap** throughout.

## Lessons

### 1. A roadmap item is not a task (take: RE-1)

An item has a title, a description, an **expected outcome** ("what changes, and for whom"), a phase, free tags,
the organizations the work is for, and details nested up to three levels. It also has a **placement**: one of three
horizons (Now, Next, Later) or one of three sections around them (Recently delivered, Delivered this year, Not
doing). An item with no recognised placement is "unplaced", and the public site skips it. An item should fit on one
phone-sized card; the editor does not enforce a limit.
*Here:* a product plan (`PlanKind::Product`) has tasks, milestones, goals and objectives, but no outcome-worded,
public-facing summary of direction. NC-10 places ideas on Now / Next / Later from ratings kept only in the browser's
`localStorage`, so they are not shared.

### 2. Publishing is one all-or-nothing change set, refused on a co-lead's change (take: RE-2)

Edits stay pending in memory until **Publish**. Then every pending change to one roadmap is written in one atomic
`batchUpdate`, or none is. Each pending edit keeps its **base value**, the field's value when it was first edited.
A refresh keeps pending edits on top of what was re-read, and a co-lead's change to the same field is shown beside
the Product Lead's and never overwritten. Before publishing, a dialog shows what will change. If the write's answer
is lost, the next read decides whether it landed. Text is stored exactly as typed and trimmed, never parsed as a
number, date or formula.
*Here:* `If-Match` exists on a few resources (goals, handover, the sandbox, and since AU-40 and RE-43 a task's and a plan's edit). There
is no multi-record change set with per-field bases and a preview.

### 3. Freshness is a stated rule, set only on purpose (take: RE-3)

A roadmap untouched for **six weeks** counts as stale (persona answer A7). `Last updated` is a calendar date that
publishing does **not** change, unless the Product Lead ticks "Mark as updated today". That way, fixing a typo does
not make an old roadmap look current.
*Here:* NC-4 has a status cadence, but there is no "reviewed on" date for a public statement, and no rule that keeps
an edit from refreshing it.

### 4. A published flag that the public reader obeys (take: RE-4)

A roadmap has `Enabled` (published or not), and its own publish and unpublish action (STY-035). The public site shows
only published roadmaps, from a fixed set of columns, and ignores columns it does not know. Each roadmap and each item
has a stable public id: the roadmap's URL slug, and an `Item ID` of eight random lower-case letters and digits that
starts with a letter.
*Here:* every read needs a token. Guest grants are per plan, and BR-9 (public share links) was judged risky and left
to the owner.

### 5. A port with a written contract (take: RE-5, only if wanted)

The repository port's doc comments are the contract, and a shared contract test runs against each adapter. The
replacement guide maps HTTP statuses to error kinds (401 unauthenticated, 403 forbidden, 404 not-found, 429
rate-limited, 5xx retryable, unparsable body invalid-response). It also says the API needs CORS from the Pages origin
with an `Authorization` header, and either accepts Google tokens or brings its own sign-in.
*Here:* this service is a PostgreSQL-backed HTTP API. Serving their port is a mapping exercise. It is also a decision
for DHCW and the owner, not something to build on speculation.

### 6. Bilingual fields, and never writing Welsh from English (take: RE-6)

Every display field is `LocalisedText` (English and Welsh). The editor writes English only and never writes a Welsh
cell. An item whose tags or details already hold Welsh **cannot have them edited**, because a changed English list
could no longer be paired with the Welsh. A publish that finds Welsh written since the item was read writes nothing.
The interface is in English and Welsh, typed so that a missing Welsh key or plural form fails the type check, and the
Welsh is marked machine-assisted until a fluent speaker reviews it.
*Here:* issues already carry a map of language to text (`src/issues.rs`), and the UI has 11 locales with a review
record. No stored content marks a translation as out of date when its source changes.

### 7. Reference lists defined once, linked by id, with drift shown (take: RE-7)

Families and categories each live in their own tab with an id, English and Welsh names and a colour. A roadmap links
to them by id, and also keeps copies of the names, because the public site reads the copies. A copy that differs from
the list is flagged **out of step**, with a "Make it match" action. A family not in the list is flagged too. There is
also a list of organizations: NHS Wales health boards by code, and `National` (All Wales) first. An unknown code is
kept as written, but not shown.
*Here:* `organizations` exist, but none has a short code or a "national" scope, and portfolios have no shared,
bilingual category list.

### 8. A persona with numbered owner answers (take: RE-12)

`docs/backlog/personas/product-lead.md` records who the user is, how long they have each week (30 minutes), their
devices and pain points. Each fact is tied to an owner answer, A1 to A13, and stories cite those answers ("A9, A10").
It also says what is still to be checked with real users.
*Here:* `spec/03-stakeholders-and-users.md` lists roles, with no numbered answers for stories to cite.

### 9. Tests that look at structure and refuse the outside world (take: RE-9, RE-10, RE-11)

- **Accessibility-tree snapshots** (34 `*.aria.yml` files) for each important state, in English and Welsh: start,
  empty, failed, expired, the publish dialog, a conflict review, the not-found page. *Here:* there are none; we use axe
  and text assertions.
- **A hermetic e2e page:** the only outside world is a fake Google Identity Services script and a fake Sheets API.
  Any request or WebSocket to another origin is blocked on the browser context, popups included, and fails the test,
  as do uncaught page errors and service workers. *Here:* the e2e fixtures stub `**/api/plans**` and some
  other routes, and an unstubbed request is not refused.
- **A design-token lint:** with Tailwind's defaults removed, ESLint rejects any colour, type size, radius, shadow or
  focus style that does not come from a token, and a fixture proves each rule's message. A contrast test checks the
  token pairs. *Here:* the UI forbids `style="…"` (the CSP blocks it), but nothing stops a raw colour in a class or
  stylesheet.

### 10. Pending work survives an expired session, and leaving asks first (take: RE-13)

A token that expires does not lose pending edits; **Reconnect** keeps them. Disconnect with edits pending asks:
keep them for the next connection, discard them, or cancel. Closing or reloading the tab asks first. Nothing pending
is written to browser storage. *Here:* the UI's long forms have not been checked against an expired session or a
closed tab.

### 11. Small working practices (take: RE-14, optional)

ADRs in Nygard format that are amended, never deleted, with each amendment dated in the header. Every story has a
UX analysis and HTML prototypes before code. Each pull request ends with a retro, and the lessons go into the agent
skills. A pull request template states what is written to the shared data source. *Here:* the spec plays the ADR's
role, and CHANGELOG entries state what was not done.

## Second reading, 2026-11-23

**What changed.** 230 commits since the first reading, from 7 October to 23 November (34 on 19 November and 41 on 22
November, the busiest days). By type: 38 `feat(roadmaps)`, 27 `docs(backlog)`, 23 `docs(retro)`, 11 `docs(agents)`,
10 `docs(analysis)`, 10 `test(e2e)`, and a few `ci`, `build`, `fix` and `chore`. The work that matters here is in three places: a **design for the database and the API** (the
accepted ADR-015 to ADR-020, 1,497 lines), a **workspace and CI move** (STY-085 to STY-088), and a **test-slimming run**
(CHO-036 to CHO-043). The repository's own records of the last are the best view of how it is delivered.

**Evidence base.** Read in full: ADR-015 (the database), and the decisions of ADR-016 to ADR-020; the delivery-run summary
for CHO-036 to CHO-042; the CHO-031 supply-chain commit; the EPC-022 and EPC-023 epics' status lines; the commit log. **Not
read:** the editor's source since 14 November, the public site, the 23 retro commits' text, or the identity analysis. **Not
run.** Nothing here describes running code for the API: `apps/` holds only the editor and the public site, and the API
stories (STY-090 to STY-094) are placeholders. These are designs, not behaviour, and they may change when built.

### 12. A change set, a snapshot and a change summary for every write (take: RE-18, assess first)

ADR-015 gives every write to a draft, a list or access one **change set**: who, when, its scope, its kind, a note, the
revision it was based on and produced, and a client-supplied key that makes a retry return the first result. A
**database function builds the snapshot itself** after the write, as one JSONB document with its schema version, so past
content is a read, never reconstructed from rows. Each change set also keeps a **change summary**, one row per field with its
old and new value, so "who changed what" and "who last changed this field" are queries. Triggers refuse a write to a working
table outside a completed change set, after its sign-off, or outside its scope; the application's role cannot update or
delete history. **Restoring writes forward** as a new change set. **Redaction** is the one exception: an audited procedure
replaces named content with `[redacted]` everywhere it is held and records who, when and why, never the content.
*Here:* `audit_logs` records the act, with an idempotency layer (`src/idempotency.rs`) and a tamper-evidence design (SA-7,
not built). It does not keep a past version of a plan to view, a per-field summary, or a restore. Erasure is a policy (WW-1.8),
not a redaction procedure across history. See RE-18.

### 13. A private scratch, a shared draft and a publication that pins a snapshot (take: none; compare with RE-2)

Unsaved edits live in a **private scratch on the server**, one per person per roadmap, visible to its owner alone, never
history, deleted on save, discard, end of assignment or expiry. Saving promotes it to the roadmap's **one shared draft** and
merges **field by field** against the snapshot of the save's base revision under the roadmap lock: a field the save changes
and nobody changed since is written; one changed since to another value is a conflict; a reorder has its own version.
A **publication pins a snapshot**, so unpublishing is a change set and the public read is of exactly what was published.
*Here:* RE-2 publishes one change set and refuses a co-lead's change (server-side, from the first reading). The scratch, the
merge by field and the pinned snapshot are finer than RE-2 and not taken: this service has no shared draft of a roadmap.

### 14. Forced row-level security, set per transaction, failing closed (take: nothing; one idea in RE-19)

Every tenant-owned table carries `tenant_id`, with `UNIQUE (tenant_id, id)` on parents and tenant-keyed foreign keys, and
**row-level security that is enabled and forced from the first migration**: the policy matches `current_setting('app.tenant_id',
true)` and reads nothing when it is unset. The tenant and the person are set **per transaction only** (`set_config(…, true)`),
so neither leaks through a pooled connection; views are `security_invoker`; the few `SECURITY DEFINER` functions pin their
`search_path`; forced RLS binds the migration role too. Tests run as the application's own role against a real PostgreSQL 18.
*Here:* this service is **one deployment per customer** (SA-1, SA-R13) and keeps tenancy out on purpose, so none of this is
taken as tenancy. The part that transfers is a backstop for **private plans**: today `HiddenScope` is applied in application
code; a forced policy keyed on a per-transaction setting would make a missed filter return nothing. Not a task now (RE-19
asks whether to try it on one table).

### 15. The API runs sign-in; sessions are server-side; invitations are single-use links (take: none)

The API is a confidential OpenID Connect client for a **fixed allow-list of issuers in code**; ID tokens are validated by a
maintained library; the mock provider can never be admitted in a deployed environment. A person is `(issuer, subject)`, never
matched by email; **a person record exists only after an invitation is redeemed**, a single-use link plus a matching verified
email that the admin copies and sends themselves. A session is an opaque 256-bit row in PostgreSQL behind a `__Host-`, `Secure`,
`HttpOnly`, `SameSite=Strict` cookie, ending after 60 minutes idle or 10 hours; every request re-reads the session and
refuses a disabled person. Security events go to the structured log, never the database, and carry IDs, never tokens or emails.
*Here:* this service takes bearer tokens from the organization's own identity provider and has no sessions, no invitations
and no browser cookie (SA-D2: OIDC only). The editor needs a server session because it has no gateway; this service does not.
Not taken.

### 16. Every route declares one policy; permissions are a catalogue in code; access is reviewed (take: RE-19, check)

ADR-019: the **permission catalogue is a typed enumeration in the API's code**; **every route declares exactly one policy**
(public; signed in; a tenant permission; a platform one) and a test fails a route that declares none; permission names are
referenced only through the enumeration (a lint); there are **three shipped roles**, and a tenant cannot edit roles yet; a
**tenant keeps at least one admin** (the API refuses to end the last); an **access review every six months** shows each
member's roles and last sign-in. **Platform operations** are one-command Cloud Run jobs only named people can run, and who ran
one comes from Cloud Audit Logs, not from the command line; there is **no operator web surface and no impersonation**.
*Here:* there is an ABAC layer and an access-review module (`access_review`), and support grants are planned (SA-4). The
two ideas worth checking, not checked in this reading: that a test fails a route with no declared policy, and that the last
administrator cannot be removed.

### 17. One origin, no CORS, edge rate limits, an OpenAPI document that CI keeps honest (take: RE-19)

ADR-020: the editor and the API **share one origin**, so the editor's endpoints send **no CORS headers at all**; a
state-changing request needs same-origin proof (`Sec-Fetch-Site: same-origin` or a matching `Origin`); rate limits live at the
edge (Cloud Armor), and an environment without the load balancer holds no real data. ADR-017: **the OpenAPI document is
committed and CI fails when it drifts from the code**; **every refusal is `{detail, code, params}` with a stable `code`**, and
the document lists every code, so the editor's adapter maps each. *Here:* the OpenAPI document is committed and checked, and
the service has its own rate limiter and a refusal shape; whether the codes are **enumerated in the document**
and a test fails a code the document omits is not checked. See RE-19.

### 18. A delivery that records itself, and tests that hold each rule once (take: RE-17, RE-20)

The repository is delivered by agents, one fresh agent and one pull request per item, and each run leaves a **delivery-run
record**: models used, review lanes and rounds, findings fixed and declined, timing, escapes found after review, rework,
human interventions, bot status and the retro outcome, with an "evidence limits" line saying what the record cannot show.
Each pull request ends in a **retro** whose lessons go into the agent skills (23 retro commits; for example "an item's stage
timings come from its progress log", and "observe an event-gated CI condition before merge", which followed DEF-031, a fix so that
the editor deploys from `main` again). The seven chores of CHO-014 then **slimmed the end-to-end suite so that each rule is asserted
once, at its lowest seam**: one spec's runs fell from 133 to 83 and its lines from 4,602 to 3,067, another from 128 to 60.
A standing owner rule (23 November) adds an axe scan to each page's brief. *Here:* the UI has about 615 Playwright tests and
a CI run takes about 45 minutes, with one Playwright job near 20 minutes; the first reading's RE-9 to RE-11 added structure
checks without asking where a rule is asserted twice. A flaky axe test on 23 November (a page scanned before its title
existed) is the cost of waiting for `networkidle` instead of for the thing the scan needs. See RE-17.

### 19. Supply-chain checks on every pull request (take: RE-16)

CHO-031: **GitHub's dependency-review action** and an **OSV-Scanner audit of every lockfile**, with a config file and
pnpm's release-age setting, run on every pull request; workflow files are linted with actionlint and zizmor; `main` is
protected by a ruleset applied to the whole workspace; hooks install on every fresh install (DEF-028). A retro from that run
holds that **a repository setting only the owner can turn on is an owner-only scenario** to be named in the story, not
discovered at merge. *Here:* `cargo deny`, `cargo machete`, gitleaks, zizmor, a two-day publish-age rule and a container
scan (SA-15, not built) exist; **dependency review and an OSV audit of the UI's and the matcher's lockfiles do not.** See RE-16.

### What the second reading says about the first

- **RE-5 and OQ-15 are settled by DHCW.** The first reading found a guide that planned a PostgreSQL API "to replace Google
  Sheets"; the project asked whether to offer this service as that API. DHCW has since accepted its own: Python 3.15,
  FastAPI, SQLAlchemy, a tenant-scoped schema, its own OpenAPI contract. The decision of 2026-11-16 (not offered, the path kept
  open) stands, and the path is now narrower: RE-5 stays as a **mapping and a one-time dry-run import** of the spreadsheet
  format, and is not extended into an adapter.
- **The vocabulary trap is unchanged**, and now there is a second reader: the editor's "tenant" is an NHS Wales organization,
  not a customer deployment in the sense of SA-R13.
- **None of the first reading's lessons were withdrawn.** Lesson 3 (freshness) and 6 (bilingual text that is never written
  from English) still hold; ADR-008's two-language rule is carried into ADR-015 as an English and a Welsh column per field.

### Not taken from the second reading

- **Multi-tenancy, a tenant on every row, tenant-scoped uniqueness and a platform job to create a tenant.** SA-1 and SA-R13
  chose one deployment per customer, and a census test keeps it so.
- **Server-side sessions, invitations and an Entra and Google sign-in in the API.** This service does not sign anyone in.
- **A private scratch and a field-level merge** (lesson 13). The service has no shared draft to merge.
- **Python, FastAPI and SQLAlchemy, Cloud SQL and Cloud Armor.** Other stack and hosting choices.
- **Treating the designs as evidence of behaviour.** They are accepted decisions, not running code.

## Third reading, 2026-11-29

**What changed.** About 30 commits from 25 to 28 November (head `5bddb272`, 28 November), after the second reading's `1da2008`.
The API is no longer only a design: `apps/api` now exists (FastAPI over PostgreSQL), with the deterministic seeder (STY-093), the
tenancy and access schema (STY-103), route authorisation (STY-105) and OIDC sign-in with server-side sessions (STY-106). Beside
the code: an identity threat model (STY-102, about 100 KB, with a sign-off gate), ADR-018 to ADR-020 amended three times, epics
EPC-024 to EPC-030 (tenancy and sign-in, members and invitations, the roadmaps API, the editor on the API, the public read API
and the Sheets migration, design tokens, organisation switching), accepted personas for the editor and the public reader, and
two retros that tighten the agent guides and the tests.

**Evidence base.** Read: the commit log and the messages and file lists of five commits (CHO-058's retro, the sleep ban, the
meta-test tightening, the retro rulebook change, STY-105's retro); the delivery run record for STY-105 and STY-106 (the
"Neon assessment"); the identity threat model's section 5 (accepted risks) and section 6 (open items); STY-114 and STY-104;
the guide `docs/operations/authoring-agent-instructions.md`. **Not read:** the API's source, the other 25 commits' diffs, the
ADR amendments in full, and the editor and public site. **Not run.** The model-lane figures are the delivery agent's own, checked
by its own assessment; they describe one run of two stories.

### 20. Fixed pauses are banned in tests; wait on the state (take: RE-21)

A test that sleeps 50 ms "and hopes" passes on a fast machine. DHCW rewrote the JWKS single-flight tests to wait until the
second caller is blocked on the cache's lock (an injected lock factory), made the editor's fake clock draw a view transition
when the test says so, and then banned the habit: Ruff refuses `time.sleep` and `asyncio.sleep`, and a shared ESLint rule of its
own (with its own test, covering helpers too) refuses timers, `waitForTimeout` and delays in mock handlers. A later review found
a rollover test whose fixed sleep let it pass without the overlap it tests, which is the failure the ban prevents.
*Here:* a count on 29 November: **249 uses of `networkidle`**, 4 `waitForTimeout` (one spec, `load-once.spec.ts`) and 4
`setTimeout` in the UI's tests, and sleeps in nine service test files (`wpm_bridge`, `trace_span_concurrency`, `fluvio_relay`,
`sqlx_layer`, `otlp_collector`, and `requests/` `event_outbox`, `governance`, `live`, `scheduled_jobs`). Some wait for a real
background worker and may be right; none has been judged. The same practice is what RE-17 found in the cutover axe test.

### 21. Every accepted risk is one row, with a bound and an owner's date (take: RE-23)

The threat model ends in a register: nine accepted residual risks (RR-01 to RR-09), each with the bounding controls and the owner's
sign-off and date, matched one to one with the ADR's consequences. The rule is that a risk not in the ADR is not accepted, and
accepting a new one amends the ADR first. Examples worth copying in kind: up to ten hours of access for a leaver whose session is
already open, bounded by a 60-minute idle and a 10-hour absolute limit and by removal that revokes at once; no multi-factor
evidence from the provider, relying on the provider's own policy; a stolen cookie replayed until the timeout.
*Here:* accepted risks are spread over `governance/dpia.md`, the supplier-assurance decisions (SA-D1 to SA-D4), OQ decisions and
RR-style notes in operations guides. A search found no single list of what the owner has knowingly accepted.

### 22. Access is confirmed on a clock, and the confirmation is recorded (take: RE-22, owner: OQ-22)

STY-114 (a placeholder, sequenced after members and invitations) asks a Tenant Admin to confirm or remove each member every six
months, because NHS Wales staff move between bodies and keep their account. It stores `last_reviewed_at` and the reviewer on the
membership, shows "due" on the members page, and writes each confirmation as an access change set.
*Here:* `GET /api/access-review` (built 2026-10-10) is a report, with a decision column in its CSV. A search found no record in
the service that a named person confirmed a grant on a date, and no "overdue" read. The report says who has access; it cannot say
that anyone looked.

### 23. Entra details that decide identity are settled by a spike before they are trusted (take: RE-24, check)

The threat model keeps three Entra items open and gates its second phase on them: which claim in an NHS Wales Entra ID token is
directory-controlled and so safe to match an invitation's email against; whether the confidential client proves itself by a
federated workload identity or a certificate, never a client secret; and whether the `acrs` claim for Conditional Access step-up
reaches the token. The spike may run only with a spike-only registration, the operators' own accounts and nothing persisted.
*Here:* identity is the token's `sub` (`src/auth/oidc.rs`, `claims_from`), which is the right key. Email is read only when
present and refused when not verified, and `operations/sign-in-with-entra.md` explains that Entra has no `email_verified` claim,
so Keycloak's "Trust email" is on for a single-tenant registration only. What a search did not find: a test or a sentence stating
that **no path joins a token to an existing person by email**, nor that `iss` is part of the key.

### 24. A delivery record that measures its review lanes, and a finding that fix commits cause regressions (take: RE-20, amended)

The run record for two stories names the policy, the models per role, every review task with its elapsed time, the accepted and
declined findings, escapes, rework, human interventions and what is unknown. Its assessment of one model as delivery agent and as
reviewer is useful for its method: 63 findings accepted on the delivery agent's own work, **five of them regressions that a fix
commit introduced** (a cited test that did not exist, a wiring test weakened by a refactor, an orphaned process that added about
20 seconds to every API test run), each caught only by a re-check or a final pass; the agent grading its own lanes erred in both
directions, so the owner had it re-read; each of six review lanes found something no other did; the added lanes cost 22% more
review wall clock; tokens and price were not reported, so cost is unknown. It also names its confounders (two stories, one epic,
no baseline from another agent).
*Here:* RE-20 asks for a record. This adds two rules to it: a fix is re-read by a reviewer who did not write it, and the agent that
delivered does not grade the review of its own work. Our models and lanes differ, so no figure is taken over.

### 25. A guide is a rulebook, not a record, and a test keeps it so (take: RE-25)

`authoring-agent-instructions.md` sets one test for any line in an agent guide: could a competent agent arrive at this by reading
the code, comments and documents the task already takes them through? If yes, it is left out. It lists what must not go in
(feature status, post-mortems, a delivery's history, story IDs and "(owner, date)" stamps, rules a check already enforces, file
listings, restatements of scripts) and assumes the answer to "should this retro edit a guide" is no. A test checks the root
guide's size, that no guide cites a record ID, that every `AGENTS.md` has a sibling `CLAUDE.md` that only imports it, and that
repo paths named in a guide exist. A retro that wants a new rule must say what it removes.
*Here:* the root guide is 10 KB, the service's 27 KB and the UI's 24 KB; the UI's was trimmed under 40 KB on 24 November, which
shows the pressure. A search found no test of the kind above. Which of our guides carry status narrative or task IDs is not
measured.

### What the third reading says about the first two

- **OQ-15 and RE-5 are unchanged.** The API is now built and the plan of 2026-11-16 (not offered, the path kept open) stands.
  RE-5's mapping and dry-run import stay as they are.
- **Lesson 16 (every route declares one policy) is now running code,** which makes RE-19(a) a better-defined check: STY-105 has
  a wiring test that a route with no policy fails at start-up, and a retro found that a refactor had weakened it once. Whatever
  we add must be proved to fail by planting the fault, as SA-2 was.
- **Lesson 12 (a change set and a snapshot) has a first implementation** in STY-103's access history. It still decides nothing for
  RE-18; OQ-17 remains the owner's.

### Not taken from the third reading

- **PostgreSQL roles, definer functions and a database that enforces a boundary between the API and a platform operator.** Other
  architecture; this service has one role and a census over `ctx.db`.
- **Server-side sessions, invitations, an operator command-line for tenants, retention windows for sign-in transactions and
  sessions.** The service signs no one in (lesson 15 stands). STY-110's open question, on a refusal code for an invitation sent
  to the wrong email, has no counterpart.
- **Reading test state through the ORM, and seeding rows with factories instead of SQL (CHO-055, CHO-058).** There is no ORM here,
  and a census already keeps database access in `src/db.rs`.
- **Comparing model lanes (a delivery agent, two correctness reviewers, two quality reviewers, a security reviewer) and the
  figures above.** They are one run of two stories on one team's tools.
- **The public site taking DHCW's design tokens (EPC-029) and the editor's organisation switcher (EPC-030).** Their brand and
  their multi-tenancy.

## Fourth reading, 2026-11-30

**What changed.** Six commits from 29 to 30 November (head `d1257a9`), after the third reading's `5bddb272`. Two features: the
editor's optional API mode (STY-107: a token-free `AuthClient`, a stub roadmap repository) and API sign-in with session expiry,
a workspace page and an account page (STY-109). One CI change (CHO-061): a full-stack end-to-end suite that runs the API-mode
editor against the real API and a freshly seeded database. Two retros, and a rewrite of the identity threat model's table
(TM-19 to TM-30).

**Evidence base.** Read: the commit log, the messages of CHO-061's and the retro's commits, the delivery notes' new paragraphs,
and the threat-model rows TM-19 to TM-30. **Not read:** the editor's or API's source, STY-109's backlog entry in full, and the
full-stack suite's specs. **Not run.** The two checks of this repository named below are from a text search, not a test.

### 26. One suite runs the two halves together (take: RE-26)

CHO-061's reason, in its own words: CI tested the editor's API mode against a fake API, and the API without the editor, never
the two together. A new suite runs the built editor against the real API, the local mock identity provider and a database that
a script makes, migrates and seeds afresh each run. It starts small (sign-in from a deep link, sign-out ending the session on
the API, three pages that say "Not available yet"), and each API-backed story extends it. The fake API is kept for states the
real one cannot reach on cue.
*Here:* the UI's Playwright specs stub the backend with `page.route`; the service's request tests never see the UI. A search of
`ci.yml` found no job that runs both; the container job builds and smoke-tests the service and has not been read for this.
A drift between the UI's client and the service's answers would pass both suites. `tests/unit/client-routes.test.ts` checks
paths and methods only, not bodies or types.

### 27. A shared browser is a threat, and a person check on each write answers it (take: OQ-23)

TM-24: user B signs in while user A's tab holds an open form, and the form submits as B. The answer is a person id on every
state-changing request, matched to the session's person, refused as `409 auth.person_mismatch` otherwise, and a tab that signs
itself out on the refusal and checks again on regaining focus. TM-25: after A signs out of the identity provider, B clicks A's
account; every sign-in start sends `prompt=select_account`. TM-26 is the unlocked device, accepted by assumption (the editor is an
office tool on own devices) with server limits of 60 minutes idle and 10 hours absolute.
*Here:* a text search of the UI and service source found no `select_account`, no person id on writes and no mismatch refusal;
the UI's session store has an idle timeout. Whether our operators share browsers is not recorded anywhere, so whether this is a
gap or an accepted assumption is the owner's (OQ-23).

### Not taken from the fourth reading

- **The base-path lesson (a new Playwright config's suite runs under CI's base path before review).** The UI is not served under a
  path prefix here. Revisit if it ever is.
- **Fake timers leave `setInterval` real by default (STY-107's retro).** A narrow Vitest note; check it when a spec uses an
  interval.
- **The editor's workspace and account pages, the person-switch UX, and the threat model's rows for retention purges (TM-30).**
  They belong to a service that signs people in; this one does not (lesson 15).

## Fifth reading, 2026-12-02

**What changed.** 27 commits from 30 November to 2 December (head `45affea`), after the fourth reading's `d1257a9`: 212 files.
Three API slices (STY-115 to STY-117: tenant families and categories, a roadmaps schema with change sets, the roadmaps list, and
the editor's API-mode list with a seeded full-stack journey, which is what RE-26 already took). Nine chores on the API and its
delivery (CHO-049 database waits, CHO-064 SQL routines, CHO-066 response constructors, CHO-067 local cookies, a hung-test limit, a
healthcheck interval, CI path filters, worktree clean-up, a retro-sizing rule). A hosting plan for Google Cloud (EPC-023, ADR-021)
and the first public runbook for it (CHO-068). Three dependency bumps. The identity threat model was rewritten and renumbered
(TM-24 to TM-26, which lesson 27 cites, still mean the same rows) and gained a residual-risk register (RR-nn), the counterpart of
`governance/accepted-risks.md`.

**Evidence base.** Read: the commit log and the full messages of CHO-049, CHO-064, CHO-066, CHO-067, the hung-test commit, the
healthcheck commit, CHO-062, CHO-027 and four retros; ADR-021 in full; the first 45 lines of the Google Cloud runbook; the
`consult-opus` skill; the first rows of the rewritten threat model. **Not read:** the API's source, ADR-017's wait matrix itself,
EPC-023's full design, the STY-115 to STY-117 stories, threat-model rows from TM-15 on. **Not run.** Every statement about this
repository below comes from a text search or from a file read, as named; none was tested.

### 28. Bound every wait the database can meet, and answer "busy" as 503 (take: RE-27)

CHO-049 sets, for every API connection, libpq's `tcp_user_timeout` (10 s) and TCP keepalives, and PostgreSQL's `statement_timeout`
(10 s) and `lock_timeout` (5 s) as session defaults. The purge runner keeps the network deadlines without the statement and lock
caps. A route's `OperationalError` or pool timeout answers `503 service.unavailable`, logged by codes and names only; any other
error stays `500`. `/ready` keeps its own thread for a frozen database process, which the deadlines do not bound. ADR-017 holds the
wait matrix, and the editor maps the new code to a retryable failure.
*Here:* a pool timeout, a closed pool and a connection error already answer `503` with `Retry-After: 5` (axa 0.11; a test in
`controllers/mod.rs`). The gap is the other waits. `axa` has `DB_STATEMENT_TIMEOUT_MS`, whose default is `0` (none), and a text
search of the service, its compose files, `operations/` and `spec/` found it set nowhere, so a slow statement or a lock wait is
unbounded. No `lock_timeout` setting was found, and whether `axa` offers one was not checked. What a cancelled statement
(SQLSTATE `57014`) answers here was not checked.

### 29. Put SQL routines where a checker can read them (take: RE-28, measure first)

CHO-064 moves 31 PL/pgSQL routines out of Python strings into one `.sql` file per migration revision, run as written, and builds
the database image with an exactly pinned `plpgsql_check`. A new integration test checks every routine with it inside a
rolled-back transaction. A tool fails a `.sql` file named for no revision. A migrated database's `pg_dump --schema-only` is
unchanged, which is the proof that nothing else moved.
*Here:* migrations are already plain frozen `.sql` files (no move is needed). A text search found 33 function names in 24 of them (a migrated database holds 35, all trigger functions), and
nothing checked a function body except the tests that happen to call it (RE-28 now does). The database image is `postgres:18-alpine` with TLS
(`ci/postgres-tls/Dockerfile`), not Debian with PGDG packages, so the extension would have to be built from source or the base
changed. Whether it builds on that image, and what it finds in the 33 functions, are the measurements RE-28 starts with.

### 30. A hung test must end, and say which one (take: RE-29)

The API's pytest runs now end a test still running after 120 s through the runner's own `faulthandler_timeout`, and under xdist
fail it by name; the raw sockets in one test get a 10 s timeout, so a silent server cannot orphan the process.
*Here:* `.config/nextest.toml` has `slow-timeout = { period = "30s" }` (120 s for the `db` profile), which only reports a slow test
and never stops it, and `ci.yml` sets `timeout-minutes` in two places, so a job without one can run to GitHub's 360-minute default.
The UI's Playwright tests have a 30 s limit and Vitest has its own default. The service is the gap.

### 31. A public runbook says what stays out, and a search enforces it (take: RE-30)

CHO-068 starts a Google Cloud hosting runbook in a public repository with a two-column table: what may appear (the order of steps,
the APIs and roles, the shape of a control, how to check it) against what is private only (project IDs and numbers, organisation
and folder IDs, service URLs before launch, OAuth client IDs, email addresses of who reaches or approves, thresholds, break-glass
steps, raw command output). Private values live in a private Terraform state bucket or secret, or in DHCW's private governance
record. Before a commit, a search runs over the changed files, the commit message and the pull request body for ten-digit numbers,
email addresses, `run.app`, `organizations/`, `folders/` and `billingAccounts/`, OAuth client-secret prefixes, and billing-account
shapes.
*Here:* this repository is **public** (`gh repo view`). CI's `secrets` job (gitleaks) finds credentials, not identifiers such as
an organisation id, a project number or an approver's address. A quick search of `operations/` and `governance/` for three of the
patterns (`.run.app`, `GOCSPX-`, `organizations/<digits>`) found no match; that is not a review. No hosting target is named in the
operations guides yet, which is the moment to set the rule, before the first runbook names one.

### 32. Where agents can push, a push is not proof that a person chose to release (take: OQ-24)

ADR-021's context: the repository is public and agent sessions hold the `main` ruleset's bypass credential, so neither a GitHub
approval nor a push to `main` alone proves a human chose to release. So deployments run in Google Cloud under accounts with no
keys, GitHub Actions runs CI only and holds no cloud credential, images are promoted by digest and never rebuilt, their build
provenance is verified first, and the owner approves each promotion in a gate in Google Cloud, independent of GitHub. The
approving account's separation from agent sessions is the named control.
*Here:* `release.yml` runs on any `v*.*.*` tag, has no `environment:` and so no required reviewer, and (PR-1) checks that `ci.yml`
passed for the tagged commit; then it builds and pushes the image to GHCR. Agent sessions here push to `main` and branches by the
rules of `AGENTS.md`. Branch protection on `main` is not set (owner). Whether an agent session can push a tag was not tried.
Whether a release needs an approval an agent cannot give is the owner's decision (OQ-24).

### 33. Size the response to the slip (take: RE-31)

The retro skill now says: a slip an existing check or the delivery's own review rounds caught the first time is a no-op; a new
check, guard or helper answers a slip that escaped them or recurred; a gap nothing has hit, which the retro recommends leaving,
stays in its comment or the pull request body and is not a record; a measurement joins an open question only if it could change
the recommended answer. The same week a check was added because a prose rule (keep merge state out of a record's status line)
had been missed four times, three of them reaching `main`.
*Here:* `AGENTS.md` rule 6 says lessons go into the agent files, with no measure of how large a response a slip deserves; the
agent files have only grown. The 2 December slip of this repository (a script that deleted 337 lines of `tasks.md`) was caught on
its first occurrence by the generated-status check in CI, one run after it reached `main`; by this rule it needs no new guard,
and it has none.

### Not taken from the fifth reading

- **Cloud Build, Cloud Deploy, Terraform and three Google Cloud projects (ADR-021's mechanics).** Specific to an organisation
  policy that denies external identity providers. This service names no cloud. The lessons that carry over are 31 and 32.
  Whether the GHCR image is promoted by digest, and whether provenance is verified, was not checked here.
- **Dropping `Secure` and `__Host-` from auth cookies on a local HTTP loopback (CHO-067): first not taken, then taken as an
  explicit opt-in (owner, 2026-12-02, RE-32).** Safari refuses `Secure` cookies over `http://localhost`, so local sign-in lost the
  transaction cookie. Here the UI's session and OIDC cookies are `__Host-` and `secure: true` always (`src/lib/server/session.ts`,
  `oidc-session.ts`), so a Safari developer over HTTP would meet the same failure; `ui-real` ran in Chromium and signed in. The
  owner's rule is narrower than a plain relaxation: allowed only when the environment is explicitly local, never by default, and
  with a separate opt-in; the UI spec §6.15 also requires an `http://` loopback origin and the port in the cookie names.
- **A second-opinion skill (`consult-opus`).** A fresh read-only subagent on the latest model is asked, per open decision, whether
  it agrees, and any new fact it claims is verified. This repository already has four reviewer agents and a rule that the agent
  that delivered does not grade its own review. A decision-time second opinion is a possible habit, not a task.
- **`start_interval` on a database healthcheck (idle CPU).** `compose.yaml` checks every 5 s for the life of the container.
  Support for `start_interval` under Podman was not checked; the saving is small. Not taken.
- **Explicit response constructors (CHO-066).** The service's responses are serde structs built field by field already.
- **Skipping app jobs for changes under `.agents/` and `.claude/` (CHO-062).** `ci.yml` has no path filters at all; whether they
  would save enough to be worth the fail-open risk was not measured.
- **The roadmap slices (STY-115 to STY-117).** DHCW building the API behind its editor: tenant-owned families and categories,
  a `roadmaps` table, change sets for each, and the editor's list of them. This service already has its own counterpart
  (RE-1 to RE-14: product roadmaps on a plan, items, one change set per publish), so there was nothing to add from the
  headline. The differences below were seen in the commit messages only and **not compared** with our tables: slugs reserved
  across retired roadmaps, Welsh allowed only beside English, forced row-level security per tenant, and `SECURITY DEFINER`
  routines that open and sign off a change set. The seeded journey is what RE-26 took.

## Sixth reading, 2026-12-07

**What changed.** 105 commits from 2 to 7 December (head `00ea667`), after the fifth reading's `45affea`: 763 files, +90,217
and −9,155 lines, as many as 30 commits a day. The API reached parity slices with the spreadsheet (STY-130 to STY-155):
organisations and tags, roadmap items, publications with forced row-level security, private scratches, a pure three-way merge,
and an atomic save that can also publish. The editor gained an API mode for each. Item details became one outline per language
(STY-151). The delivery machinery grew too: model lanes, one orchestrated session per story, delivery-run records with timings
and token counts, and `verify:gate`. The API is still run locally and in CI only. The assessment and the advice for DHCW are in
the audit of 7 December (`docs/audits/claude/2026-12-07-roadmaps.md`, removed after assessment on 10 December and kept in git history; its three lessons are RE-33 to RE-35).

**Evidence base.** Read: the commit log with line stats, the README diff, `AGENTS.md`, `.agents/lanes.md`, the `main` ruleset,
ADR-015's amendment index, the ADR-011 diff, the heads of `roadmap_merge.py`, `services/roadmap_save.py` and migration 0012,
the delivery run of 6 December, and DEF-053 and DEF-057 in full. **Not read:** most of the source, the tests, `infra/` and the
threat models. **Not run.** Every statement about this repository below comes from a text search or a file read, as named.

### 34. One fixture of merge cases, read by client and server (take: RE-34)

`roadmap_merge.py` imports no database or framework (import-linter holds it). One file,
`fixtures/roadmap-merge/vectors.json`, is read by both the Python merge and the editor's `planRoadmapPublish`. So the conflict the
editor previews and the verdict the API returns cannot drift apart silently.
*Here:* the PlanForm 409 rebase (AU-75, `b73ed5ff`) and RE-2's per-field publish conflicts are decided in the service and
presented by the UI, and each side has its own tests. A JSON file of (base, mine, theirs, expected) cases, read by a Rust test and
a Vitest test, would keep the two in step.

### 35. A timestamp taken under a lock is taken after the lock (take: RE-33, check first)

DEF-053: `publications.published_at` defaults to `now()`, which is the transaction's start time, but the roadmap lock is taken
later. A publish that waited for the lock therefore starts before the publication it supersedes, so the history lists them out of
order.
*Here:* `audit_logs.created_at` defaults to `CURRENT_TIMESTAMP`, which is also the transaction's start time
(`20220101000002_audit_logs.up.sql`). Two screens order by it (`controllers/engineering/agile.rs:150`,
`controllers/oversight.rs:705`). With the plan, goal and reparenting locks of `b73ed5ff`, a transaction that waited for a lock
can write an audit row stamped earlier than the row of the transaction it waited for. This is a source reading and has not been
reproduced. The check is whether any reader takes that order as the order of events. If one does, order by `id` or stamp with
`clock_timestamp()`.

### 36. A reviewer on a second vendor's model for security-relevant changes (take: RE-35, owner decision)

`.agents/lanes.md` runs one correctness reviewer on Claude Opus and a second on another vendor's model. In the publications run,
the slice's only P2 was caught by the other vendor's lane: a view keyed by roadmap id alone, so state could follow a tab across
tenants. The Opus lane missed it.
*Here:* the four reviewer agents in `.claude/agents/` run on one provider. For a change that touches authorisation or tenancy,
one more review on another provider's model is cheap, and the PR's *AI tools* record (`AGENTS.md` rule 6) already has a place
to report it.

### Not taken from the sixth reading

- **Private scratches with a shared draft and a publication history (ADR-015 *Editing*).** Our public roadmap has one
  `published` flag and a `reviewed_on` date, and nothing yet asks for more.
- **The orchestrator and the delivery-run template.** Lesson 24 (RE-20) already took the measurable part, and `AGENTS.md`
  rule 6 covers the record.
- **The model-lanes file.** It is worth revisiting only if lesson 36 is taken.
- **Spreadsheet contract changes.** STY-151's Welsh details agree with our dry run, which already drops a Welsh cell that lacks
  its source's shape (`dhcw_apply.rs`). CHO-077's white-space collapse applies to names in their API, and our import creates
  no family or organisation.

## Not taken

- **Google Sheets as the store, and Google Identity Services in the browser.** We are one service over PostgreSQL,
  behind the organization's own identity provider. Sheets access is also coarse: anyone who can edit the sheet can
  edit every roadmap.
- **No backend, and visibility decided by Google.** That stands against private plans, handling marks and audit.
- **Locking a field because it holds Welsh.** It is the right call for a spreadsheet the editor cannot reason about.
  With a database, the better rule is to keep the Welsh and mark it out of date (RE-6).
- **A nightly public rebuild as the publish step.** A published change here should be visible to the public reader
  at once, and the reader should carry an `ETag`.
- **React, shadcn and Base UI, TanStack Router with hash history.** Other stack choices.
- **Free-text "Product Lead" names on a public page.** This service holds people as references, not names. A public
  roadmap names a role or a team, never a person, unless the person agrees (RE-4).
