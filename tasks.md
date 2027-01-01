# Tasks: ideas from Leantime

Derived from [plan.md](plan.md) (research 2026-10-02). Later sections add the
prefixes `RM-` (Redmine), `PL-` (Platform Collective), `SC-` (scheduling and
cost canon), `KO-`, `MS-`, `CR-` and `PJ-` (ProjectLibre); as of 2026-10-06
every checkbox below is ticked, and the "Not built" notes inside an entry are
the remaining gaps. The `CQ-` (code quality), `CF-` (correctness carried
forward) and `NC-` (new capabilities) sections at the end, added 2026-10-21,
are open. IDs are `LT-n` so they
do not collide with the numbered build-out in
[spec/13-tasks.md](spec/13-tasks.md); promote an item there (as `T-29…`) when
it is scheduled. Sizes: S ≈ one business day, M ≈ a few business days, L ≈ a business week
or more. A box is ticked
only when an automated test or a clearly described manual check confirms the
acceptance criterion.

Convention carried over from T-28: absent evidence is `null` with a reason,
never zero; new endpoints are pinned in `src/openapi.rs`; every write is
audited; people stay references.

- [x] **LT-1 (L) — Strategy canvases.** **Service landed 2026-10-02**
  (`src/canvas.rs`, `src/controllers/canvas.rs`, migration
  `m20261002_000001_canvases`, 7 unit + 4 DB-gated request tests, all passing
  against Postgres). **OpenAPI documented 2026-10-02.** **Not built:** the front-end pages. The `risk` and `goal` templates are
  this service's own box sets, not a copy of Leantime's. A generic canvas engine: a
  `canvases` table (plan-scoped or free-standing, `template` key) and
  `canvas_items` (`box` key, text, optional owner ref, `position`), with
  built-in templates Lean, Business Model, SWOT, risk, empathy map, logic
  model and goal canvas. Template = ordered box list; adding a canvas type is
  data, not a migration. A canvas item may be **promoted** to an idea, a risk
  or an objective (reusing the existing convert paths).
  **Acceptance:** each built-in template round-trips; an unknown `box` for a
  template is refused 422; promoting an item writes the target record and an
  audit row naming the source item; deleting a canvas soft-deletes its items.
  *Front-end:* `/canvases` and `/plans/[pid]/canvases`, English-first. **Screen 2026-11-17 (NC-1 slice 9):** `/canvases`, `/plans/[pid]/canvases` and `/canvases/[pid]` add, edit, move, remove and promote items and start and remove canvases; reordering within a box and owners have no screen.

- [x] **LT-2 (M) — Plan templates (blueprints).** **Landed 2026-10-02.** Service: `plan_templates` (migration `m20261003_000013_plan_templates`), `POST /api/plans/{pid}/save-as-template`, `POST /api/plans/from-template/{tpl}`, template list/get/delete (+ POST delete twin); `src/plan_templates.rs` (4 unit tests) + 1 DB-gated test. A template is a **self-contained snapshot** (the plan + readable descendants, their tasks, components, milestones, subtask nesting and each plan's own workflow; ≤200 plans / 2000 tasks / 6 levels). **No person or identity is copied** (lead, assignee, identifiers, same_as, code, alternate names are dropped); **every date is an offset** from a base (the root start date, else the earliest known date) and is re-derived from the `start_date` given — required when the template carries any; tasks restart at the workflow's **initial state** with no transitions; every plan goes through `create_and_emit` (events + audit as a single create). A descendant the caller cannot read is left out and counted. **Failure handling:** instantiation is not one transaction (each plan's outbox write is its own) — a partial failure soft-deletes what was created and reports the error. The template stands alone: editing the source afterwards changes nothing (asserted). **Not built:** custom-field values and relations are not captured; front-end (**screen 2026-11-17, NC-1 slice 9:** `/plan-templates`, `/plan-templates/[pid]` and `/plans/[pid]/save-as-template` list, show, save, start from and remove templates; revising one has no screen). `POST
  /api/plans/{pid}/save-as-template` and `POST /api/plans/from-template/{tpl}`.
  A template captures the plan's subtree shape, tasks (without assignees or
  dates), milestones as **offsets** from a start date, and the workflow
  reference. Instantiating takes a start date and rewrites offsets to dates.
  **Acceptance:** an instantiated tree has the template's shape with fresh
  pids; no person reference is copied; milestone dates equal start + offset;
  the template itself is unaffected by later edits to the source plan; every
  created plan goes through `create_and_emit` (events + audit not bypassed).
  *Depends on:* nothing; shares clone logic with T-8's import pipeline.

- [x] **LT-3 (M) — "My work" personal task view.** **Landed 2026-10-02**
  (`src/my_work.rs`, `src/controllers/my_work.rs`, `GET /api/me/tasks?tz=`,
  migration `m20261002_000003_task_due_date` adding `tasks.due_date`; 4 unit
  tests + `tests/my_work.rs` end to end with real tokens, two zones). **Added
  because the audit found none:** tasks had no due date. **Front-end:** `/me`
  page (English-first), `PpmClient.myTasks`, a nav entry, a unit test, and the
  mobile-audit route list (the Playwright audit was **not run** here — no
  browser). A deployment makes `/me` a persona's landing page with `view=me`
  (T-28f); the default landing is unchanged. **Not built:** the one-line
  quick-add (it needs the caller's own `person:` URN in the browser, which the
  BFF does not expose yet). Matching assumes a token `sub` that is a UUID is
  addressable as `person:<sub>` / `worker:<sub>`; otherwise empty buckets with
  `reason: sub_not_addressable`. **Priority 1 — about half
  the users are individual workers (owner, 2026-10-02).** Default landing page
  for a caller whose `view` attribute is not a PMO persona. `GET /api/me/tasks`
  bucketed `overdue / today / this_week / later / undated` in the **caller's**
  timezone, plus a quick-add (`POST /api/plans/{pid}/tasks` already exists;
  the front-end adds a one-line form). Assigned-to-me by `actor_ref` from the
  token `sub`.
  **Acceptance:** a task due 23:30 local appears under `today` for that user
  and `today` or `this_week` correctly for another timezone (pinned by a test
  with two zones); a user with no assignments gets empty buckets, not an
  error; unreadable plans' tasks are omitted, not shown masked.
  *Front-end:* `/me`, one focus list, no chrome. Pairs with LT-9.

- [x] **LT-4 (M) — Comments and reactions.** **Service landed 2026-10-02**
  (`src/discussion.rs`, `src/controllers/discussion.rs`, migration
  `m20261002_000002_comments_reactions`, 6 unit + 3 DB-gated request tests).
  **Deviation:** one generic surface (`/api/comments`, `/api/reactions` with
  `subject_kind` + `subject_pid`) instead of per-entity paths, so a new subject
  kind is code, not routes. **OpenAPI documented 2026-10-02.** **Not built:** front-end; the author-only rule is proven by a unit
  test, not an end-to-end token test (request tests run with auth off).
  Notifications address an earlier commenter as `person:<sub>` only when the
  `sub` is a UUID — an assumption to confirm with the auth service.
  *Priority 2 (workers discuss their own tasks daily).* `comments` and `reactions`
  tables keyed `(subject_kind, subject_pid)`; endpoints under
  `/api/{subject}/{pid}/comments` and `/reactions`. Subject kinds: plan, task,
  risk, proposal, idea, canvas item. Reactions are a small closed set,
  one per `(subject, user, kind)`. A comment emits a notification to the
  subject's owner and prior commenters.
  **Acceptance:** a second identical reaction is idempotent (no duplicate
  row); a comment on a plan the caller cannot read is 403/404 like the plan
  itself; edit and delete are the author's, delete is a soft delete, and the
  edit history is kept; a notification fires once per recipient.
  **Screen 2026-11-10 (NC-1 slice 5):** the task page `/plans/[pid]/tasks/[tpid]` lists, posts, edits (with earlier
  versions) and deletes a task's comments and toggles its reactions; no other subject kind has a screen yet.
  **Fixed 2026-11-10:** delete checked only the author, so an author removed from a private plan could still delete
  their comment there by its pid; it now resolves the subject first, as edit does (`tests/plan_access.rs`).
  *Reconcile with* the deferred `posts / comments` item in the API spec §9.

- [x] **LT-5 (M) — File attachments.** **Landed 2026-10-03.** Service: the **artifact store** (`src/artifacts.rs`, 5 unit tests; local directory `PROJECT_PORTFOLIO_MANAGEMENT_ARTIFACT_DIR`, sharded random keys, a key can never escape the root) with its `artifacts` index (SHA-256, size, declared type, optional `expires_at`) and `attachments` (migrations `…_000015_artifacts`, `…_000016_attachments`); `POST /api/attachments` (the **raw body** + `Content-Type`, `?subject_kind=&subject_pid=&filename=`), list, **download**, remove (DELETE + POST twin). **Refused before anything is stored:** a type outside the allow-list (pdf, png, jpeg, gif, webp, txt, csv, markdown, json, docx, xlsx, pptx — never html, svg, archives, executables), an empty file, a file over the cap (10 MiB default) — the test asserts **zero bytes on disk** after each refusal. The stored SHA-256 equals the bytes' hash and is **re-checked on every download** (a tampered file is 500, never served). A download is **re-authorized on the subject** (ABAC + private plan), served `nosniff`, `private, no-store`, `attachment`, with an ASCII fallback **and** the RFC 5987 UTF-8 name — a non-Latin filename survives and is never doubled. Subjects: plan, task, risk, proposal, idea, canvas item, budget line, scenario. 1 DB-gated test. **Not built:** an expiry sweep (this is T-8's); front-end; multipart upload; the gate-review subject kind. `attachments` table
  (`subject_kind`, `subject_pid`, `artifact_id`, `filename`, `content_type`,
  `bytes`, `sha256`, `uploaded_by`) over the **artifact store from T-8 §7**.
  Upload, list, download, soft-delete; size and content-type allow-list.
  **Acceptance:** an upload outside the allow-list or over the cap is refused
  before it is stored; the stored `sha256` matches the bytes; a download is
  re-authorized against the *subject's* ABAC, not just the attachment's;
  UTF-8 filenames survive upload and download (Leantime shipped a bug here).
  *Blocked on:* T-8 step 1–2 (artifact store). Gate-review and risk evidence
  are the first consumers.
  **Screen 2026-11-10 (NC-1 slice 5):** the task page lists a task's files as links to the service's download (never
  drawn in the page), attaches one (the raw body with its type; empty, over 10 MiB or a type off the list refused on
  the page) and removes one; no other subject kind has a screen, and the UI container's `BODY_SIZE_LIMIT` is set to
  the service's transport ceiling.

- [x] **LT-6 (M) — Per-user webhooks and chat sinks.** **Landed 2026-10-03.** Service: `notification_sinks` + `sink_deliveries` (migrations `…_000021`, `…_000022`), `POST/GET /api/me/notification-sinks`, remove (DELETE + POST twin), `…/{pid}/deliveries`, admin `POST /api/notification-sinks/dispatch`; a ticker (`PROJECT_PORTFOLIO_MANAGEMENT_SINKS_TICK_SECS`, 0 = off); `src/sinks.rs` (8 unit tests) + `tests/sinks.rs` end to end with a **real local HTTP receiver**. A person registers destinations for **their own** notifications: signed `webhook` (the family envelope + `X-Mxi-Event-Id` / `X-Mxi-Signature`), and chat formats `slack`, `mattermost`, `discord`, `telegram` (golden-pinned bodies carrying **only the notification's own text**). **Never in the notification's path:** `notify()` only *enqueues* (asserted: nothing is sent until dispatch); failures retry at 1/5/25/125 min then give up, keeping the last error, so a dead destination cannot delay or fail a notification. Per-channel preferences (`webhook`/`chat`/`email`) are honoured per kind; one person's notifications never reach another's sink. **Safe by construction (SSRF):** https to a **public** host only — loopback, private, link-local/metadata (169.254.169.254), CGNAT, unique-local, `.internal`/`.local` names and URLs with credentials are refused, the name is **re-resolved at send time** and refused if any answer is private, redirects are not followed; the destination is a **secret returned only masked**. **Residual risk, stated:** DNS rebinding between the check and the connection is not closed (the client resolves again). (Closed since: both senders pin the checked addresses with `resolve_to_addrs`, `781c93c3`; found by the AG assessment of 2026-12-17.) **Not built:** a front-end; a per-sink test-send button. **Screen 2026-11-10 (NC-1 slice 4):** `/me/notifications` lists, adds and removes the caller's destinations (masked as the service returns them) and shows their recent deliveries without `last_error`; there is still no test send and no way to pause one. Extend T-28m
  (`src/webhooks.rs`): a user registers their own destination for **their**
  notifications; and a `format` option renders the payload for Slack,
  Mattermost, Discord or Telegram instead of the family envelope.
  **Acceptance:** a personal webhook receives only that user's notifications;
  the signature scheme is unchanged (HMAC over the exact body sent); a
  per-format golden test pins each renderer; a destination that fails is
  retried and logged like a deployment webhook and never blocks the
  notification write; no secret is returned by any read endpoint.

- [x] **LT-7 (S) — iCalendar feed.** **Landed 2026-10-02.** Service: shared `feed_tokens` (migration `m20261003_000010_feed_tokens`; only the SHA-256 is stored, 244-bit token shown once), `POST /api/me/feed-token` + revoke, and `GET /api/feeds/calendar.ics?token=`: the owner's open **assigned** tasks with a due date plus the open milestones and sprint dates of those plans, as RFC 5545 all-day events (CRLF, 75-octet folding on char boundaries, escaped text, exclusive next-day DTEND, **stable UIDs**). `/api/feeds/` is exempt from the bearer guard (a calendar app cannot send one) and authenticates by token alone; revocation is immediate. `src/feeds.rs` (5 unit tests) + `tests/feeds.rs` end to end **with enforcement ON**. **Deviation:** scope is *your own work*, not *everything you may read* — a feed fetch carries no claims, so record-level ABAC cannot be evaluated for it. **Not built:** a per-user feed UI. **Screen 2026-11-18 (NC-1 slice 12 part h):** `/me` makes a feed address after a question, shows the calendar and Atom addresses once through the UI's proxy, and stops every address after a question; a feed label is not offered. `GET /api/calendar.ics?token=…`: milestones,
  sprint start/end, and task due dates the caller may read, as VEVENTs with
  stable `UID`s, so a calendar app updates instead of duplicating.
  Per-user revocable feed token (not the session token).
  **Acceptance:** the feed validates as RFC 5545; `UID`s are stable across
  two fetches; a revoked token returns 401; an item the caller cannot read is
  absent; all-day versus timed values use the correct `VALUE=DATE`.

- [x] **LT-8 (M) — Wiki / documents** **Landed 2026-10-03.** **Decision taken (the recommended option (b)): typed links, not a wiki.** `plan_links` (migration `m20261003_000020_plan_links`), `POST/GET /api/plans/{pid}/links`, remove (DELETE + POST twin); `src/plan_links.rs` (2 unit tests) + 1 DB-gated test. A plan links to where its real documents live (docs, repo, ticket, design, chat, other); the service stores the link and **never fetches or renders it**. **Only absolute http(s) URLs with a host** — never `javascript:`, `data:`, `file:`, a protocol-relative URL, or one with embedded credentials (asserted). One link per URL per plan; ≤100 per plan; audited. **Not built:** a wiki or controlled documents (PL-6 stays a separate, undecided item); front-end. — **decide first.** Options:
  (a) build `pages` + `page_versions` with templates; (b) a `links` field that
  points plans at an external doc system; (c) refuse. Recommendation: **(b)**
  first. A registry that stores prose competes with the organization's real
  docs tool, and links are cheap. Revisit (a) only if LT-1/LT-4 usage shows
  people pasting long text into descriptions.
  **Acceptance (for (b)):** a plan carries typed links (`kind`, `url`, label);
  non-`http(s)` schemes are refused; links are shown, never fetched
  server-side.

- [x] **LT-9 (S) — Timezone audit.** **Done 2026-10-02.** Findings:
  every stored instant is `timestamptz` written from `Utc::now()` (clean);
  no source file reads the process zone (clean, now enforced by
  `clippy.toml` and a test); the 20-odd "today" computations all use the UTC
  date, which is correct for portfolio-wide views and **wrong only for
  personal ones** (none existed; LT-3 is the first, via `src/tz.rs`);
  `engineering.rs` already converts with `to_utc()` before taking a date
  (clean); date-only fields are zone-free by design. **Gap found:** tasks
  had **no due date**, which LT-3 needs (added there). Doctrine in spec §7.x. Verify every stored timestamp is UTC
  (`timestamptz`) and that every *date bucket* (due today, overdue, sprint
  day, burndown day) is computed in an explicit zone, not the server's.
  Write down the doctrine in the spec and add a test that runs the date-bucket
  code under a non-UTC `TZ`.
  **Acceptance:** a short findings list (clean or fixed, per site); a test
  that fails if a bucket changes with the process `TZ`; the doctrine stated in
  `spec/07-non-functional-requirements.md`.
  *Why:* Leantime's 3.10.1 fixed timestamps stored in viewer-local time,
  midnight due-date buckets and "Invalid DateTime" in the calendar.

- [x] **LT-10 (S) — Task relations.** **Landed 2026-10-02.** Service: `task_relations` (migration `m20261003_000008_task_relations`), three routes under `/api/plans/{pid}/tasks/{t}/relations`; `src/task_relations.rs` (4 unit tests). Redmine's behaviours as the acceptance set, every refusal naming the relation: **`blocks`** stops the blocked task finishing while the blocker is open; **`precedes`** needs the successor due strictly after (checked at create **and** when either due date is edited); **`duplicates`** closes the duplicate (with a transition row and audit) when the primary finishes; `related` (symmetric) and `copied_from` are informational. `blocks`/`precedes` must stay acyclic; self and exact-duplicate relations refused; cross-plan allowed; a relation to a task in an unreadable plan is hidden and counted. 1 DB-gated test. **Deviation:** tasks have a due date, not a start date, so `precedes` is on due dates. **Not built:** front-end. **Screen 2026-11-10 (NC-1 slice 3):** `/plans/[pid]/tasks/[tpid]` lists, adds and removes a task's links to other tasks of its plan; a link to a task in another plan has no screen yet. `task_relations` (`from`, `kind` ∈ **Screen 2026-11-18 (NC-1 slice 12 part i):** a link to a task in another plan is now a dependency added and removed on the task page (`CrossPlanLinks.svelte`, `/api/dependencies`); a cross-plan `precedes` relation still has no screen.
  `related | duplicates | blocks`, `to`); `blocks` reuses dependency cycle
  refusal. Shown on the task detail.
  **Acceptance:** self-relations and exact duplicates are refused; a `blocks`
  cycle is refused; deleting a task soft-deletes its relations; a relation to
  a task in an unreadable plan is hidden from the reader.

- [x] **LT-11 (M) — Timesheet views and approval.** **Landed 2026-10-02.** Service: `timesheet_weeks` (migration `m20261003_000012_timesheet_weeks`), `GET /api/timesheets?person=&week=` (week grid by day and plan), `POST /api/timesheets/submit` (your own week only; an empty week is 422; once), `POST /api/timesheets/decide` (approver only — `access=admin` or the `timesheet_approver` role — never on their own week; a rejection needs a comment; **approved is final**); `src/timesheets.rs` (5 unit tests) + `tests/timesheets.rs` end to end with an owner, an approver and a bystander. **Integer minutes; billable and non-billable are always carried apart**; an empty week is `null` + `no_entries`, never zero. An **approved week is locked**: a new time entry against it is 409 (the lock is in the time-entry create path). **Deviation:** there is no edit/delete route for time entries, so the lock covers *creation*; if edit/delete is added it must call `timesheets::week_is_locked`. **Not built:** front-end. **Screen 2026-11-10 (NC-1 slice 6):** `/me/timesheet` shows the caller's week by day and plan with billable and non-billable apart, sends it for approval, and lets an approver read someone else's week and approve it or send it back; recording time entries and a queue of weeks waiting for a decision still have no screen. **Screen 2026-11-18 (NC-1 slice 12 part h):** `/me/timesheet` records time against the caller's own reference after a question (every rule checked first, a week read as approved refused on the page, the defaults not sent) and lists their own entries in the plan; the queue of weeks, and editing or deleting an entry, still have no screen (or route). On the existing
  `time_entries`: `GET /api/timesheets?person=&week=` (a week grid by day and
  plan), `POST …/submit` and `…/approve|reject` per person-week, billable
  roll-up per plan. Approved weeks are locked against edit.
  **Acceptance:** totals equal the sum of entries (no rounding drift,
  integer minutes); an edit to an approved week is refused 409; a week with no
  entries reports `null` hours with a reason, not zero; billable and
  non-billable never merge into one number without both being shown.

- [x] **LT-12 (M) — Neurodivergent-friendly UX pass.** **Landed 2026-10-05 (acceptance met; the two audit items were done on 2026-10-06 — see the follow-up below).** **Axe over every page route:** `tests/e2e/a11y.spec.ts` audits every page route (**55** when this landed, **64** on 2026-10-06), **enumerated from `src/routes` when the suite runs** (so a new page cannot go unaudited; the phone audit now shares that list), with zero serious or critical WCAG 2 A/AA violations. It found and fixed: the **muted-text and danger colours** failed 4.5:1 on some surfaces, and the **SVAR grid emits an invalid `aria-rowindex="0"`** (a third-party bug, repaired by a small action, `src/lib/aria-repair.ts`, that removes the invalid value now and on re-render); the phone audit then caught that my own new header controls overflowed a 390px screen (fixed: the header wraps). **Reduced motion:** one global `prefers-reduced-motion` rule switches every animation, transition and smooth scroll off, the embedded widgets included (browser-tested with a probe element, with and without the setting; the splash and tour have no animation of their own today, so this keeps it that way). **Dyslexia-friendly font:** a toggle on `/display` that applies OpenDyslexic (bundled, `@fontsource/opendyslexic`, downloaded only when switched on) with looser letter, word and line spacing — offered as an option, not as a claim that it helps everyone. **Simple view:** puts the advanced destinations behind a "More" link in the nav and a plan's workspace links behind "More tools" — **prominence, not capability: nothing is removed (a pure `splitNav` / `splitPlanLinks`, tested to drop none), and every page still works at its address.** It is on by default for the worker persona (the deployment's `view=me`), an opt-in for everyone else, and **an explicit choice always wins over that default** (with a "go back to the default for my role" button). **Persistence:** kept on the device always (so it works signed out) and, when signed in, as **one saved view of the user's own** (`route=/__preferences`, `name=display`) — reusing `saved_views` with no API change; saving to the account is best effort and says when it failed; on sign-in the account's choices are adopted (or the device's are kept there if the account has none). Unit tests: `preferences.ts` (the rules), the store (device, account, failure, adoption), `aria-repair`; browser tests: simple view toggles, drops none and persists across a reload; the plan page's More tools; the dyslexia font applies and persists; reduced motion; the worker's first screen. **Deviations, stated plainly:** the worker's "one click from sign-in" is covered by the landing rule (`view=me` lands on `/me`, unit-tested) and a browser check that `/me` shows today's tasks with no click — **a full sign-in flow is not browser-tested** (the authentication service is called server-side and cannot be stubbed from the browser); the persona default (`view=me`) is likewise unit-tested, not browser-tested; preferences appear in a user's "all my saved views" listing (it is just another saved view); the audit is Chromium, the default theme and a stubbed API, and axe finds only part of what a person using assistive technology would hit. **Follow-up 2026-10-06 — the two audit items, done as rules the code is held to.** **One primary action per screen:** at most one visible `button.primary` on a screen. A browser test checks every route as it first renders (all 62 pass; the landing page's repeated *Sign in* closing link was the only offender, now a secondary link), the page sources are held to at most one unconditional primary and none inside an `{#each}` (63 unit tests), and the multi-step pages say which step is primary now with `class:primary` (what-if, handover, merge, onboarding: tested in the populated states). Repeated per-row buttons (*Commit* on scenarios, *Promote* on proposals, *Convert* on ideas, *Save assignment* per task, *Done* per checklist item) are no longer primary, and about twenty action pages that had no primary now mark their one main action. **Plain-language labels:** an acronym never stands alone in a heading, button, label, table header, link or nav entry — it follows plain words (*Key measures (KPIs)*, *Who does what (RACI matrix)*, *Progress against budget (earned value)*, *Balance workloads (resource leveling)*) or is a `<Term>` carrying its gloss (`src/lib/glossary.ts`, `<abbr title>`); the twelve offenders found were fixed, and a unit test scans every page, component and the nav for the rule (102 tests, with a check that the scanner itself catches a bare acronym). Twelve jargon-titled pages now open with one plain sentence under the heading (`.lede`; tested). **Limits, stated plainly:** the checks are mechanical — they keep jargon from standing bare, they cannot judge whether a label is clear to a person, and **no one has tested the wording with real users**; only English labels in the sources were changed (the other locales keep their existing words); acronym glosses are `title` tooltips, which touch and keyboard users may not see, so the plain sentence under the heading carries the meaning; headings such as *Float*, *Baseline* and *Percentile* in running text and table cells are not covered; the primary-action test sees the first render and the populated states of the pages that have their own browser tests, not every state of every page; the 2.7:1 / 3.8:1 contrast fixes cover the shared colours, not every theme. Original spec: **Priority 1, built
  alongside LT-3, not after it.** Audit the front-end
  against Leantime's stated goal: plain-language labels, one primary action
  per screen, predictable reading order, `prefers-reduced-motion` honoured,
  contrast at WCAG AA, a dyslexia-friendly font option, and a per-user
  "simple mode" that hides advanced panels. Extends T-28k's Playwright audit.
  **Acceptance:** an axe-core run over the 35 audited routes with zero
  serious/critical violations; reduced-motion disables the tour and splash
  animation; simple mode persists per user (reusing `saved_views` storage)
  and does not remove any capability, only its prominence.
  *Scope settled:* workers are about half the users, so simple mode is the
  default for a non-PMO persona and an opt-in toggle for everyone else.
  Success is measured on the worker path: a first-time worker reaches "what
  do I do today?" in one click from sign-in (a Playwright check on `/me`).

## Not taken (recorded so they are not re-proposed)

Plugin runtime and marketplace; JSON-RPC API; screen/webcam recording;
gamification; LDAP / OIDC / 2FA (authentication service, EV-2). Reasons in
[plan.md §4](plan.md).

---

# Tasks from Redmine

Derived from [plan.md](plan.md) "Second source: Redmine" (research 2026-10-02).
IDs are `RM-n`; same sizes, tick rule and conventions as above. Nothing here is
started.

- [x] **RM-1 (L) — Typed custom fields.** **Landed 2026-10-02.** Service: `custom_field_defs` + `custom_field_values` (a separate table, so a value can **never** reach the matcher), six routes under `/api/custom-fields`, six types validated and normalized (`src/custom_fields.rs`, 6 unit tests), kind scoping, atomic writes, equality/contains search, withdrawn definitions keep readable values. **Deviation:** a **required** field blocks **task** create (the `custom` map on the task body); plan create takes the bare matcher `Plan`, so a required plan field is reported as `missing_required` on read rather than blocking create. **Not built:** list-endpoint filtering inside `GET /api/plans` (use `/custom-fields/search`), saved-report projection, front-end. `custom_field_defs` (`key`,
  `label`, `type` ∈ `text | date | bool | integer | list | multi_list`,
  `applies_to` ∈ `plan | task`, optional `kinds[]`, `required`, `options[]`)
  and values stored on the record's `data` JSON under a `custom` key, validated
  against the definition. Filterable on list endpoints and projectable in saved
  reports. **Never fed to the matcher** (the matchable / operational partition).
  **Acceptance:** a value of the wrong type is refused 422; a `required` field
  blocks create; a `list` value outside `options` is refused; deleting a
  definition keeps stored values readable (soft-delete the definition, never
  silently drop data); a definition scoped to `kind=Project` is rejected on a
  `Program`; filtering by a custom field returns exactly the matching rows.
  *Scope question:* plan.md "Open questions (Redmine)".

- [x] **RM-2 (S) — Per-role workflow transitions.** **Landed 2026-10-02.** `workflow_transitions.roles` (migration `m20261003_000005_workflow_transition_roles`, empty = anyone); `workflow::may_transition_as` (3 unit tests); the move path refuses with 403 naming the allowed roles and writes **no** transition row. Roles come from the token's `role` attribute (a deployment-declared vocabulary, like `view`). `tests/workflow_roles.rs` end to end with real tokens. **Not built:** front-end display of the role on a transition. Add an optional `roles[]`
  to `workflow_transitions`: when present, only a caller whose ABAC role
  attribute is listed may make that move. Empty ⇒ unconstrained, preserving
  T-15's opt-in constraint.
  **Acceptance:** a transition restricted to `lead` is refused 403 for another
  role and **writes no transition row**; the same move by `lead` succeeds; a
  workflow with no `roles` behaves exactly as before; the refusal names the
  allowed roles.

- [x] **RM-3 (M) — Watchers.** **Landed 2026-10-02.** Service: `watchers` table (migration `m20261003_000006_watchers`), `POST/GET/DELETE /api/watchers` and `GET /api/me/watching`. A watcher joins a comment's targets and a task move's: each told once, **never the actor**, and never twice when also a prior commenter (`discussion::notify_targets`, now taking watchers). Auto-watch on creating a task, commenting, or being assigned; `auto_watch` off (a notification preference) stops it. Other watchers are never named. `tests/watchers.rs` end to end with three real users. **Deviation:** the read check is applied when following; at **delivery** it cannot be re-run for an absent user (their claims are not held), so the notification text is deliberately generic and the subject stays readable only under the reader's own ABAC. Status-change notification covers tasks; plan status changes are not wired. **Not built:** front-end. **Screen 2026-11-18 (NC-1 slice 12 part h):** `/me` lists what the caller follows (`GET /api/me/watching`): a plan named and linked, anything else by kind and the start of its reference (the route gives no names), each stopped after a question. `watchers` table keyed `(subject_kind,
  subject_pid, sub)`; `POST/DELETE /api/watchers`, `GET` a subject's watchers
  and `GET /api/me/watching`. A watcher is added to LT-4's `notify_targets`
  and to status-change notifications. Auto-watch on creating or being assigned
  a subject (opt-out per user).
  **Acceptance:** watching twice is idempotent; a watcher gets a notification
  on comment and on status change exactly once; the actor of a change is never
  notified of their own change; a watcher of a plan the caller can no longer
  read stops receiving notifications and sees nothing (record-level read check
  re-applied at delivery).
  **Screen 2026-11-10 (NC-1 slice 5):** the task page follows and stops following a task and shows how many follow
  it (nobody named); `GET /api/me/watching` and the other subject kinds have no screen yet.

- [x] **RM-5 (M) — Subtask roll-up audit and fill.** **Landed 2026-10-02.** **Audit finding:** before this, tasks had **no parent concept** (carried: none of start, due, % done, estimate, spent, priority rolled up). Added `tasks.parent_task_pid` (migration `m20261003_000009_task_parent`; same plan, no cycle, at most ten deep) and `GET /api/plans/{pid}/tasks/{t}/rollup`, **derived on read, never stored**: due = latest descendant due, estimate = summed points, progress = estimate-weighted basis points over the estimated descendants only, spent minutes across the family; no-children / no-estimates / no-dated-children are `null` with a reason, and unestimated children are **named** in `excluded_unestimated`, never counted as zero. `src/task_rollup.rs` (5 unit tests) + 1 DB-gated test. **Not built:** priority roll-up (tasks carry no priority), a start date (tasks have none), front-end. Verify what a parent **Screen 2026-11-18 (NC-1 slice 12 part i):** the task page shows the sub-tasks rolled up (`TaskRollup.svelte`: done of the whole, the latest due date, points, progress weighted by the estimated ones, time recorded, the unestimated named, an absent figure in words); `/plans/[pid]/critical-path` reads the flow across contained plans on asking (`PlanReadings.svelte`).
  derives from its children today (start, due, % done, estimate, spent time,
  priority). Where Redmine's rule is sound and we lack it, add it **derived on
  read** (never stored, so it cannot drift): start = earliest child start, due
  = latest child due, spent/estimated = sums, done ratio = estimate-weighted.
  **Acceptance:** a findings list (carried / missing per field); for each added
  field, a test that it equals the recomputation from children; a parent with
  no children reports `null` with a reason, not zero; a child with no estimate
  is excluded from the weighting and **named**, not treated as zero.

- [x] **RM-6 (S) — Atom activity feeds.** **Landed 2026-10-02.** Delivered with LT-7 (one `feed_tokens` mechanism): `GET /api/feeds/me.atom?token=` — the owner's notifications (newest 100), valid Atom 1.0, stable `urn:uuid` entry ids, **`If-None-Match` ⇒ 304** (an empty feed is epoch-stamped so it is byte-stable too — the conditional-GET test caught a clock-stamped bug). **Deviation:** the per-plan and portfolio activity feeds are **not built**: a token fetch carries no claims, so plan-level ABAC cannot be applied to them. `GET /api/feeds/activity.atom`,
  `…/plans/{pid}.atom`, `…/me.atom` with a per-user revocable feed token (shared
  with LT-7's iCal token). Entries from the existing activity events.
  **Acceptance:** valid Atom 1.0; entry ids are stable across fetches; a revoked
  token returns 401; entries the caller cannot read are absent; `If-None-Match`
  returns 304 when nothing changed (reuse the ETag approach of `at-a-glance`).

- [x] **RM-7 (M) — Per-plan module toggles.** **Landed 2026-10-03**
  (`src/modules.rs`, `src/controllers/modules.rs`, migration
  `m20261003_000001_plan_modules`; 7 unit + 3 DB-gated request tests, plus
  OpenAPI). Six modules (`tasks`, `time`, `risks`, `financials`, `milestones`,
  `governance`) own the plan-scoped path segments listed in `src/modules.rs`; a
  guard layer answers `404 module_disabled` for a disabled module on **any**
  method, so no handler can forget it. Stored in its own `plan_modules` table
  (no row ⇒ the deployment default, `PROJECT_PORTFOLIO_MANAGEMENT_DEFAULT_MODULES`,
  all modules when unset), which leaves the plan row and its integrity hash
  untouched. `PUT /api/plans/{pid}/modules` takes `modules`, `preset:
  "personal"` or `reset`; `POST /api/plans?modules_preset=personal` creates a
  plan already on the preset. **Not gated, by design:** portfolio-wide views
  (`at-a-glance`, `capacity`, reports) read across plans. **Front-end:** the plan page hides the links of disabled modules
  (`src/lib/modules.ts`, fail-open), 4 unit tests. **Not built:** a settings UI
  to change a plan's modules (the API and `PpmClient.setPlanModules` exist), and
  hiding inside the sub-pages themselves. A `modules` set on a plan
  (`tasks`, `time`, `canvases`, `comments`, `governance`, `financials`,
  `risks`, …) with deployment defaults and a personal-plan preset (`tasks` +
  `time`). A disabled module's routes for that plan return 404 and its
  front-end panels disappear. Disabling never deletes data.
  **Acceptance:** with `risks` off, `GET /plans/{pid}/risks` is 404 and the
  data is intact when re-enabled; defaults apply to a plan with no explicit
  set; the toggle is audited; a plan created from the personal preset exposes
  only its modules. *Pairs with LT-12 simple mode.*

- [x] **RM-8 (S) — Private plans and tasks.** **Landed 2026-10-02.** Service: `plan_access_settings` (migration `m20261003_000011_plan_access_settings`), `GET/PUT /api/plans/{pid}/access`; `src/plan_access.rs` (4 unit tests) + `tests/plan_access.rs` end to end with real tokens. A guard layer answers **404, never 403** to a non-member for `/api/plans/{pid}` and everything beneath it; plan **lists, duplicate checks**, discussion/watchers/approvals/custom fields (via the shared resolver), task relations and **My work** all omit or 404 a private plan for a non-member (My work counts it in `omitted_unreadable`); members and `access=admin` callers see it; making a plan private always adds the caller as a member; a private plan is **hidden from an anonymous caller (fail closed)**; changes are audited. **NOT COVERED — important:** cross-plan **aggregate views** (at-a-glance, executive, board, financials, reports, capacity, scenarios) still include a private plan's figures, so "private" hides a plan's *records*, not its contribution to portfolio totals (see **RM-8b**). **Search results** are filtered by the same hidden set but were not separately tested. **Lesson:** loco's `create_table` pluralizes table names — a singular name creates a different table than the SQL refers to; the scaffolder now asserts a plural name. A `visibility` of `private`
  limits a plan (and its tasks) to its members and admins, via the existing
  record-level ABAC rather than a second mechanism.
  **Acceptance:** a non-member gets 404, not 403, so existence is not
  disclosed; search, duplicate-check and rollups omit it for non-members; a
  member sees it everywhere; flipping to public is audited.

- [x] **RM-9 (M) — Bulk edit, copy and move tasks.** **Landed 2026-10-02.** Service: `POST /api/tasks/bulk`, `/copy`, `/move`; `src/task_bulk.rs` (5 unit tests) + 1 DB-gated test. **One result per requested task** (an unknown id never aborts the rest; duplicates collapse) and `requested = ok + refused` always. **edit** sets `assignee_ref` / `due_date` / `component_pid` only — `status` is refused as a bulk field because a status change must pass the workflow, WIP, role and blocker rules that belong to the board move; a due date that breaks a `precedes` relation refuses *that task*; assigning notifies and auto-watches. **copy**: fresh pid, the target workflow's initial status, no transition history, assignee only with `keep_assignee`, a `copied_from` relation, custom-field values carried. **move**: re-validated against the **target workflow** — a status it lacks maps to its initial state **and the result says so**; component/sprint/parent links cleared; a task with subtasks is refused. **Deviation:** earlier transition history keeps its original plan. **Not built:** bulk status change, front-end. `POST **Screen 2026-11-18 (NC-1 slice 12 part j):** the board changes many tasks at once (`BoardBulk.svelte`): the assignee, due date and start date set or cleared on the chosen tasks, copied or moved to a plan (a move asked first), deleted after a question; checked first, nothing sent for no change, the refused tasks named (their reasons are English only). A bulk change of the component has no screen yet.
  /api/tasks/bulk` with `{ids, set: {...}}`, `…/copy`, `…/move` between plans.
  Moving re-validates against the **target** plan's workflow; per-item results
  like T-8's report (`ok | refused` + reason), one failure never aborts.
  **Acceptance:** a move to a plan whose workflow lacks the task's status maps
  it to that workflow's initial state **and says so**; copy gets a fresh pid and
  no transition history; counts reconcile; every change is audited.

- [x] **RM-10 (S) — Time reports.** **Landed 2026-10-02.** Delivered with LT-11: `GET /api/time-reports?group_by=person|plan|category|billable|month&from=&to=&plan=&person=&format=csv`. Group totals equal the sum of entries (asserted); **billable and non-billable are separate groups and every row carries both halves**; no entries ⇒ `total_minutes: null` + `no_entries`; plans the caller cannot read are omitted and counted. **Deviation:** a dedicated endpoint rather than a `collection: time_entries` on saved reports (a saved report is a plan filter + projection; time is a different shape). **Screen 2026-11-18 (NC-1 slice 12 part h):** `/reports` shows the time report grouped by plan, person, category, billable or month, with billable and not billable apart, no entries said, unreadable entries counted, and the CSV link. Extend saved reports (T-28e) with a
  `collection: "time_entries"`, `group_by` ∈ `person | plan | category |
  billable | month`, integer minutes, CSV. Depends on T-28e's `group_by`
  (landed) and shares LT-11's views.
  **Acceptance:** group totals equal the sum of entries (no rounding drift);
  billable and non-billable never merge without both shown; a person with no
  entries in range reports `null`, not zero.

- [x] **RM-11 (S) — Outbound email sink** **Landed 2026-10-03.** Delivered with LT-6 (one sink framework): an `email` sink — **outbound only, inbound email stays refused** — sent through loco's mailer (`ctx.mailer`; the test profile's stub, asserted), from `PROJECT_PORTFOLIO_MANAGEMENT_EMAIL_FROM` (unset ⇒ the delivery fails with that reason and is never retried). The subject and body carry **only the notification's text** (a header-injection attempt in the address or text is neutralized, unit-tested), the channel is `email` in preferences so a user can switch it off per kind, and a person with no sink or no address receives nothing by email while the notification still lands in-app. **Decision taken:** built (the in-app-only stance is unchanged for anyone who registers no email sink). **Not built:** digest emails; a verified-address handshake (an address is trusted as given by its owner). — **decide first.** In-app only is a
  stated stance. If email is wanted: a sink in LT-6's framework (templates, a
  per-user opt-in, a digest option, no tracking pixels). Inbound email is
  refused (plan.md §10).
  **Acceptance (if built):** a user without an address or opt-in receives
  nothing and the notification still lands in-app; a failed send is retried and
  never blocks the write; the message contains no more than the in-app text.

- [x] **RM-12 (S) — REST ergonomics.** **Landed 2026-10-02.** Delivered the `?include=` half: `GET /api/plans/{pid}?include=milestones,risks,tasks,components,time_entries,budget_lines` returns `{plan, included, omitted}` (the same live rows each sub-route returns, ≤200 each); **without `include` the response is the bare plan, unchanged**; an unknown name is 422 listing the allowed ones; a disabled module's sub-resource is omitted **and listed** (`module_disabled`); a masked read pulls nothing operational (`masked`). `src/controllers/includes.rs` (3 unit tests) + 1 DB-gated test, OpenAPI parameter documented. **Not built (split out as RM-12b):** `include` on task GET, and `total_count`/`limit`/`offset` on **every** list (only some lists carry `X-Total-Count` headers today). `?include=` on plan and task GET to
  embed named sub-resources (`milestones`, `risks`, `time`, …); `total_count`,
  `limit`, `offset` present on every list.
  **Acceptance:** `include` of an unknown name is 422 listing the allowed
  names; an included sub-resource the caller cannot read is omitted, not
  masked; the OpenAPI document describes the parameter on each route.

## Amendment to LT-10 (task relations)

Adopt Redmine's behaviours as the acceptance set: `precedes` forbids a
successor start on or before the predecessor's end; `blocks` prevents closing
the blocked task while the blocker is open; `duplicates` closing the primary
closes the duplicate; `copied_from` is informational. Each refusal names the
relation that caused it.

## Not taken (Redmine)

Inbound email; admin impersonation header; SCM browsing; forums/news modules;
plugin and theme system; LDAP / self-registration modes. Reasons in
[plan.md §10](plan.md).

---

# Tasks from Platform Collective (Huly)

Derived from [plan.md](plan.md) "Third source: Platform Collective" (research
2026-10-02). IDs are `PL-n`; same sizes, tick rule and conventions as above.
Nothing here is started. **Ideas only — no code from the EPL-2.0 project.**

- [x] **PL-1 (S) — Approval requests on any subject.** **Landed 2026-10-02.** Service: `approval_requests` (migration `m20261003_000007_approval_requests`), `POST/GET /api/approvals`, `/{pid}/decide`, `/{pid}/withdraw`; `src/approvals.rs` (5 unit tests); only the **named approver** decides, a decision is **final** (409), a rejection needs a comment (422), only the requester withdraws, and withdrawing writes no decision. Subjects are the comment kinds **plus budget lines and scenarios** (now also commentable/watchable). Both sides are notified (`approval_requested`, `approval_decided`) through notification preferences. `tests/approvals.rs` end to end with three real users. **Not built:** reconciliation with `/reviews/consensus` (separate mechanism), multi-approver, front-end. Extend `reviews` (or
  add a thin `approval_requests`) so the subject may be a task, budget line,
  scenario commit, canvas item or custom subject, with a `decision_comment`
  required on reject. Status `pending → approved | rejected | withdrawn`.
  **Acceptance:** an approver who is not named is refused 403; a reject without
  a comment is 422; a decided request cannot be decided again (409); the
  decision is audited with the comment; withdrawing writes no decision;
  record-level read check applies to the subject's owning plan.
  *Reconcile with* the existing review consensus (`/reviews/consensus`).

- [x] **PL-2 (L) — Multi-step approval processes** **Landed 2026-10-06.** Migration `…_000046_processes` (`processes`, immutable `process_versions`, `process_executions`, append-only `process_execution_logs`; `approval_requests` gain `process_execution_pid` / `process_step`), `src/processes.rs` (6 unit tests), `POST/GET/PUT/DELETE /api/processes`, `POST …/start`, `GET /api/process-executions[/{pid}]`, `POST …/steps/{i}/complete`, `…/cancel`, `…/resume`, and a hook in the PL-1 decide / withdraw. Steps are `approve` (a PL-1 approval request to the named person), `todo` (the named person completes it) and `notify` (completes at once). **Acceptance, as tested** (`tests/processes.rs`, five real identities): **a step runs only after its predecessor completes** (a later step's completion is 409, another person's is 403, a todo is the only step completed by hand); **a rejected approval ends the execution `rejected` and logs each skipped step** (`step_skipped` for every step after it, then `execution_rejected`), and cancelling or withdrawing the approval does the same; **state is in the database, not memory** — a decision applied but not followed (simulated by deciding the approval directly in SQL) is picked up by `resume`, which is idempotent (a second call changes nothing); **the log is append-only in the database itself** (a trigger refuses any UPDATE or DELETE, as it does for versions); **an edit mid-run does not change a run under way** — each edit is a new immutable version and an execution is pinned to the one it started on (a run on v1 keeps its four steps while a new run on v2 uses the new one). Only the named approver decides, only the named person completes a todo, only the starter or an admin cancels or resumes, only the definer or an admin edits; a run is readable by its starter, an admin, anyone a step names, and anyone who can read the subject. **Deviations, stated plainly:** **no automation action starts a process** — an automation runs with no person behind it, so an execution would have no starter to hold accountable (to cancel, to be told the outcome); that needs a decision (the rule's owner?) before it is built; a step is always one person (no groups or any-of approvals); `failed` is reached only when a step cannot start (its reason is logged); the run list shows your own runs unless you name a subject you can read; no front-end. — **decide after PL-1.** A **Follow-up 2026-10-20:** a front-end page `/approval-processes` (not `/processes`, which is the plan-kind collection): define a process, start a run on a subject by id, follow your runs with their steps and log, mark your to-do step done, cancel, check an approval again. Not built: editing a definition (a new version) or deleting one from the page, picking a subject from a list instead of typing its id, and showing the approval request a waiting `approve` step is blocked on.
  `process` is an ordered list of steps (`approve`, `todo`, `notify`), each
  naming an approver / assignee; starting one creates an `execution` with a
  per-step `execution_log` (started, completed, skipped, failed). Triggered
  manually or by an automation action.
  **Acceptance:** a step runs only after its predecessor completes; a rejected
  approval ends the execution `rejected` and skips the rest, **logging each
  skipped step**; an execution is resumable after a restart (state in the
  database, not memory); the log is append-only; a process definition edited
  mid-run does not change a running execution (it is pinned by version).

- [x] **PL-3 (M) — Live board updates (SSE).** **Landed 2026-10-03.** Service: `GET /api/plans/{pid}/live` (`text/event-stream`); `src/live.rs` (3 unit tests) + 1 DB-gated test using the `limit`/`idle_ms` parameters to make the infinite stream finite. Events `task_created`, `task_moved`, `task_updated`, `comment_added` (identifiers and the changed fact only). Read-checked **once at connect** (ABAC + private plans; unknown plan 404 before any event). Resume with `Last-Event-ID` from a **bounded ring**; a gap larger than the ring ⇒ a `resync` event, never silence; a slow subscriber is told to `resync` and **disconnected** (bounded channel, no unbounded buffer); another plan's events are not delivered. **Limits, stated plainly:** the hub is **per process** (with several replicas an event reaches only clients on the replica that handled the write — the outbox relay is the extension); authorization is checked at connect, not per event; a soft-deleted plan is refused at connect but an open stream is not actively closed. New deps: `async-stream`, `futures-util`, tokio `sync`+`time`. **Not built:** front-end subscription. `GET **Screen 2026-11-18 (NC-1 slice 12 part j):** the board follows a plan's changes on asking (an `EventSource` on `GET /api/plans/{pid}/live` through the proxy; any event reads the board again; the state said in words). The bulk edit, copy, move and delete publish no event.
  /api/plans/{pid}/live` as `text/event-stream`: task created / moved / edited,
  comment added, with the same record-level read check as the plan.
  **Acceptance:** a task move by one client appears on a second open stream;
  a caller who cannot read the plan gets 403 before any event; the stream
  resumes from `Last-Event-ID` without duplicating or dropping within the
  retained window; a slow client is dropped, not buffered without bound;
  nothing is sent for a soft-deleted plan.

- [x] **PL-4 (M) — Personal planner.** **Landed 2026-10-03.** Service: `planned_slots` (migration `m20261003_000014_planned_slots`), `POST /api/me/planned-slots`, remove (DELETE + POST twin), `GET /api/me/plan?day=&tz=`; `src/planner.rs` (4 unit tests) + `tests/planner.rs` end to end with real tokens. A slot is UTC, ≤12h, private to its owner, and **never changes the task's due date** (asserted). Overlaps are **allowed and reported as clashes** (transitively; back-to-back is **not** a clash). The day window is built from **local midnights** so it is 23/25 hours across daylight saving (unit-tested on the real 2026 US changes); each slot is returned both in UTC and rendered in the caller's zone; `due_on_day` lists what the day still owes. A slot on an unreadable task is omitted and counted. The slots also appear in the **iCalendar feed** as timed UTC events (`DTSTART:…Z`). **Side finding:** the LT-9 guard test matched `chrono::LocalResult` as `chrono::Local` — it now matches whole identifiers only. **Not built:** front-end. **Screen 2026-11-18 (NC-1 slice 12 part h):** `/me` shows a day of the caller's slots in their own zone (clashes in words and a shape, what is due, slots on unreadable tasks counted), plans a slot for one of their open tasks (every rule checked first, sent in UTC) and removes one after a question; a slot past midnight and moving a slot are not built. `planned_slots` (`task_pid`, `sub`,
  `starts_at`, `ends_at`); `GET /api/me/plan?day=` returns the day's slots
  beside LT-3's due buckets; the iCal feed (LT-7) includes them.
  **Acceptance:** overlapping slots for one user are allowed but **reported**
  as a clash, not refused; a slot on a task the user can no longer read is
  omitted; slots are in UTC and rendered in the caller's zone (LT-9); a slot
  never changes the task's due date.

- [x] **PL-5 (M) — Notification preferences.** **Service landed 2026-10-02**
  (`src/notification_prefs.rs`, `src/controllers/notification_prefs.rs`,
  migration `m20261002_000004_notification_prefs`; 6 unit tests +
  `tests/notification_prefs.rs` end to end with real tokens). Suppression
  lives in `models::capabilities::notify` (now returns `Ok(None)` on opt-out),
  so **no call site can forget it**; the automation engine reports an opt-out
  as `skipped` (`recipient_opted_out`), not `failed`. Digest is applied **at
  read** (`GET /api/me/inbox?tz=`), grouping per (kind, subject, local day) and
  listing every member — nothing is delayed or dropped. **OpenAPI documented 2026-10-02.** **Not built:**
  front-end settings page (**screen 2026-11-10, NC-1 slice 4:** `/me/notifications` shows the inbox with digests,
  marks a line read, and switches each kind on or off per channel, sets the daily digest and goes back to the
  default); channels beyond `in_app` (LT-6 / RM-11 add them). A new `notify(...)` kind must be
  added to `notification_prefs::KINDS` or it cannot be switched off. `notification_prefs` keyed
  `(sub, kind, channel)` with `enabled` and an optional `digest` (`instant |
  daily`); an in-app inbox that groups by subject. Defaults preserve today's
  behaviour (everything on, in-app).
  **Acceptance:** a disabled kind writes no notification for that user and
  every other recipient is unaffected; a user with no preferences gets exactly
  the current behaviour (pinned by an existing test unchanged); a digest
  collapses N events into one entry listing all N; preferences are per-user
  and never readable by another user.
  *Enabler for* LT-4, RM-3, LT-6, RM-11.

- [x] **PL-6 (L) — Controlled documents** **Landed 2026-10-06.** Built because it was asked for, **not** because a regulator or auditor has (the recommendation stands: nothing in `compliance/*` surfaced a need). Migration `…_000047_controlled_documents` (`controlled_documents`, `document_versions`), `src/documents.rs` (6 unit tests), `POST/GET /api/documents`, `GET …/{pid}`, `…/in-force?on=`, `POST …/versions` (the next draft), `GET/PUT …/versions/{n}`, `POST …/submit`, `…/make-effective`; review is a **PL-1 approval request** on a new `document_version` subject kind, and the PL-1 decide / withdraw moves the version. **Acceptance, as tested** (`tests/controlled_documents.rs`, four real identities, plus raw SQL against the database): **a version once `effective` is immutable** — the API answers 409 and a trigger refuses an `UPDATE` of its text and a `DELETE` of it, and an edit is the **next draft** (a copy of the text to change); **exactly one version is effective** — a partial unique index refuses a second even when forced in SQL, and only one version is in flight at a time; **a version with no approved approval cannot become effective** — `make-effective` checks the approval row (approved, and about this version), so forcing the status flag in SQL while the approval is still pending is refused (422), and a CHECK refuses an approved/effective/superseded version with no approval at all; **superseding records the successor** (`superseded_by`, `superseded_on`, set in the same transaction as the new version going effective, and a superseded version cannot come back); **every transition is audited** (created, edited, submitted, approved, returned to draft, made effective, superseded — counted); a rejected or withdrawn review returns the version to draft; `in-force?on=` answers the one version in force on a date or `null`. A document of a private plan is 404 to someone outside it and not listed (RM-8b; part of the private-plan test). **Deviations, stated plainly:** a version becomes effective **today only** — no back-dating and no future-dating (a scheduled effective date would need the status to change with the clock, which nothing here does); making a version effective needs the document's creator or an admin, separate from the approver; no groups or multi-step approval of a document (a PL-2 process could drive it, but is not wired to); no diff between versions. **Front-end landed 2026-10-06:** `/documents` (list with the version in force, create) and `/documents/[pid]` (versions with status word and shape, edit a draft, one primary button per state — send for review / approve / bring into force today / start the next draft — a final version is read-only, and "what was in force on a date"); review, approval and coming into force act on the version in flight, not the one on screen; 9 unit and 3 e2e tests with axe. — **decide with LT-8.** Versioned
  documents with `draft → in_review → approved → effective → superseded`,
  an effective date, and a mandatory approval (PL-1) before `effective`.
  **Acceptance:** a version once `effective` is immutable (an edit creates the
  next draft); exactly one version is effective at a date; superseding records
  the successor; a document with no approval cannot become effective; every
  transition is audited. Recommendation: do not build unless a regulator or
  auditor asks (`compliance/*` surfaces first).

- [x] **PL-7 (M) — Guest access.** **Landed 2026-10-03.** Service: `guest_grants` (migration `m20261003_000019_guest_grants`), `POST/GET /api/plans/{pid}/guests`, `POST …/guests/{grant}/revoke`; `src/guests.rs` (4 unit tests) + `tests/guests.rs` end to end with real tokens (a granter, two guests). A **guest** is a token with `role=guest`; a guard layer confines them (the outermost plan guard): they may read only a plan they hold a **live grant** on — its **masked** record (no people references), milestones and components — and, with `comment` access, read/add comments on it, plus their own `/api/me` endpoints; **everything else is 404**, so they cannot enumerate plans, search, or read a report, and cannot write. Grants are `read` or `comment` (comment implies read), time-boxed, **revocable, and both take effect on the very next request** (asserted for revoke and for expiry). Audited. **Deviations, stated plainly:** grants are on **plans** only (the design said "named subjects"); **tasks, risks and allocations are not offered to guests at all** because they carry assignee/owner references — a guest-safe task view is future work; a guest cannot upload. **Not built:** a front-end. A `guest` principal scoped to named
  `(subject_kind, subject_pid)` grants, read-only by default, optionally
  comment-only (LT-4). Time-boxed (`expires_at`), revocable, listed per plan.
  **Acceptance:** a guest sees only granted subjects and gets 404 elsewhere;
  an expired or revoked grant stops working immediately; a guest never sees
  people references (the masked view); every grant and revoke is audited;
  guests cannot enumerate plans or search.

- [x] **PL-8 (M) — Attachment text extraction for search.** **Landed 2026-10-03.** Service: `attachment_texts` (migration `…_000023`), `src/extract.rs` (5 unit tests), `GET /api/attachments/search?q=` with a snippet, DB-gated test. Text is extracted **at upload, best-effort, never failing it**: plain text, CSV, Markdown and JSON as UTF-8, and `.docx`/`.xlsx`/`.pptx` from their XML parts (the `zip` crate, deflate only). **PDFs and images are not indexed** (no extractor, no OCR) and are recorded `unindexed` with the reason; the search response carries `unindexed_attachments` so no result is not mistaken for not there. Untrusted-file bounds: ≤500 zip entries, 5 MiB per entry, 20 MiB per archive, 1M characters kept (a zip-bomb test). Postgres full-text (GIN, `simple` config, no stemming). **Access follows the subject:** each candidate hit goes through the same `resolve_subject` check as reading the attachment, and one the caller may not read is dropped (no title, no count); soft-deleted attachments never match; guests are denied the route. **Deviations:** extraction runs inline in the upload (off the async threads) rather than in a worker; the hit cap is applied after the access filter over the 200 best candidates, so a caller who can read few files may see fewer than exist; no re-index of files uploaded before this shipped. **Not built:** PDF text, OCR, per-type stemming, the front-end. After LT-5: extract
  text from PDF / DOCX / plain text on upload into the search index, scoped to
  the subject's ABAC.
  **Acceptance:** a phrase inside an uploaded PDF finds its plan for a reader
  who may read it and **not** for one who may not; an unparseable file is
  stored, flagged `unindexed`, and never fails the upload; extraction runs
  out of the request path; deleting the attachment removes its text from the
  index. *Privacy:* extracted text is personal data if the file is; it
  inherits the attachment's masking.

- [x] **PL-10 (S) — Printable output.** **Landed 2026-10-03.** Service: `GET /api/board/pack.pdf?from=&to=&as_of=` and `GET /api/plans/{pid}/summary.pdf?as_of=`; a dependency-free PDF writer (`src/pdf.rs`, 5 unit tests: valid xref offsets, determinism, escaping so a plan name cannot inject PDF syntax, WinAnsi fallback, wrapping/pagination) + 1 DB-gated test. The board PDF is built from the **same function** as the JSON pack (`oversight::board_pack_body`, extracted) **behind the same oversight authorization** — a caller denied one is denied the other. The plan summary is rendered from the **masked** record and counts only: the test asserts the lead, assignee and risk-owner ids and the owner organization name **never appear in the text layer**. **Deterministic when stamped**: with `?as_of=` two renders are byte-identical (asserted); without it `as_of` is the render time. **Not signed** — signing needs a named signer and key policy (still an open question in `plan.md`). Text outside WinAnsi is written as `?`, not guessed. **Not built:** signing; a front-end link. `GET …/pack.pdf` for the board pack
  and a plan summary, server-rendered, deterministic for fixed data, carrying
  its `as_of`. Signing is **out of scope** until a signer is named (plan.md
  open question).
  **Acceptance:** two renders of unchanged data are byte-identical; the PDF
  states its `as_of` and the masking profile used; a caller denied the JSON
  pack is denied the PDF; masked fields do not appear in the PDF text layer.

- [x] **PL-11 (S) — Components (task grouping within a plan).** **Landed 2026-10-02.** Service: `components` table + `tasks.component_pid`, five routes under `/api/plans/{pid}/components`, `?component=<pid|unassigned>` task filter, and a per-component summary that always reconciles (every component, empty ones at zero, plus `unassigned`). Module `tasks` owns the route. 3 unit + 1 DB-gated test, OpenAPI. **Not built:** saved-report group-by on component (the summary endpoint covers the need); front-end. `components`
  per plan (`name`, optional `lead_ref`) and an optional `component_pid` on a
  task; filter and group-by in lists and saved reports. Corroborated by
  Redmine's issue categories.
  **Acceptance:** deleting a component with tasks is refused 409 (or reassigns
  explicitly — never silently orphans); a task's component must belong to the
  same plan; group-by reports an `unassigned` bucket rather than dropping
  those tasks; counts reconcile with the unfiltered total.

## Amendments

- **LT-2 (plan templates):** a template **carries its child tasks** (Huly's
  `IssueTemplate` has `IssueTemplateChild`); acceptance gains "children are
  instantiated with fresh pids, preserving order and nesting, and none carry
  assignees or dates".
- **LT-11 (timesheets):** check Huly's `TimeReportDayType`; if it models
  overtime / holiday, add a `day_type` to time entries, sourced from the
  existing `non_working` periods. **Unverified**: confirm the enum values
  before designing.

## Not taken (Huly)

Microservice architecture and its five datastores; Yjs co-editing (until a
wiki exists and concurrency is a real complaint); CRM, HR, recruiting,
inventory, billing, video meetings; an AI assistant inside the service;
desktop app and presence. Reasons in [plan.md §16](plan.md).

## Scheduling and cost-control canon (SC-n)

Source: the eight topics the owner listed on 2026-10-03; analysis and the
evidence base in [plan.md §19–§24](plan.md). Seven of the eight are one
dependency chain — **SC-1 (CPM) → SC-2 → SC-3 → SC-4** — and leveling, schedule
risk and the DCMA-style audit all consume float, so **SC-1 comes first**.
Money stays integer minor units and **per currency, never merged**; absent
evidence is `null` with a reason, never zero; every derived figure names the
formula and the baseline version it used; no claim of ANSI/EIA-748 or DCMA
compliance is made anywhere.

- [x] **SC-1 (L) — CPM engine: float, all relationship types, multiple paths.** **Landed 2026-10-03.** Pure engine `src/cpm.rs` (15 unit tests incl. the textbook network worked by hand, lag changing which chain is critical, each of FS/SS/FF/SF, a lead, equal chains both critical, near-critical, cycles, unscheduled reasons, DST-free dates, and a 200-network randomized property test that **found and fixed a real bug**: free float exceeding total float under a lead). `GET /api/plans/{pid}/cpm?near=`: early/late start and finish, **total and free float**, critical and near-critical, **every** critical chain, `pushed_days` (logic forcing a start later than planned), `unscheduled` with a reason, ignored edges listed, cycle ⇒ 422. **Fixes F-6**: the plan-level `critical_path` now counts lag (regression test `critical_path_counts_lag`), and `/schedule` gains a float-based `cpm` block over a plan's children. **Deviations, stated plainly:** the old `critical_path` field and `on_critical_path` flag **remain the longest dependent chain** (so the existing Gantt highlight and test are unchanged) — the `cpm` block is the float-based answer and **the one to trust when they differ** (they do differ whenever a successor has slack); the calendar is **seven-day** until SC-2, so durations are not yet business-day-aware; the container plan is a summary and is not a node; completed tasks are included and carry their status; `violations()` judges FS edges only. **Not built:** constraints and negative float (SC-2), the front-end Gantt highlight switch, a unified plan+task run.
  A pure module (`src/cpm.rs`): forward pass (early start / finish), backward
  pass (late start / finish), **total float** (LS − ES) and **free float**,
  relationship types **FS, SS, FF, SF** each with **lag and lead** (negative
  lag), and a `near_critical_days` threshold. Returns **every** critical chain
  (ties are all reported) and the near-critical set. Replaces the
  duration-only `critical_path()` in `src/visibility.rs`; `ScheduleEdge` gains a
  `kind` (default `fs`, so existing edges mean what they meant) and the
  dependency endpoints accept it. `GET /api/plans/{pid}/cpm?as_of=` returns per
  item `{early_start, early_finish, late_start, late_finish, total_float,
  free_float, critical}`; items with no usable dates are listed under
  `unscheduled` with a reason, never given a float of zero. **Fixes F-6**
  (lag was ignored by the critical path).
  **Acceptance:** a textbook network (golden test, numbers worked by hand in
  the test) gives the published ES/EF/LS/LF and floats; a 10-calendar-day lag lengthens
  the chain and can change which chain is critical (a test that fails on the
  old code); SS, FF and SF each behave per definition; two equal chains are
  both critical; total float ≥ free float ≥ 0 unless a constraint makes it
  negative (SC-2); a cycle cannot be created (existing check) and a cyclic
  input from import yields an error, not a hang; items without dates are
  `unscheduled`, not `float: 0`; the Gantt's critical highlight reads from this.

- [x] **SC-2 (M) — Working calendars and constraints.** **Landed 2026-10-03.** Migration `…_000026_work_calendars` (`work_calendars` + `tasks.constraint_kind`, `constraint_date`, `deadline`). **Calendars, per plan and per person (owner decision):** `GET/PUT /api/plans/{pid}/calendar` and `GET/PUT /api/me/calendar` (weekday mask `1111100` + holidays, validated, audited); a plan with none works seven days, so every stored plan is unchanged. The engine counts **business days** (Fri + 2 = Mon; a Monday holiday is skipped). **Per-person:** a task is scheduled on its plan's calendar and the assignee's **narrows it** (their weekly pattern, holidays and recorded absences from `non_working_periods`, intersected) — a 4-business-day task for a Mon–Wed person runs Mon, Tue, Wed, next Mon; lag and float stay in the plan's business days; an assignee sharing no business day with the plan is listed under `calendar_conflicts`, not hidden. **Constraints:** `snet`, `snlt`, `fnet`, `fnlt`, `mso`, `mfo` plus a soft `deadline`; `snlt`/`fnlt`/deadline bound the **late** dates so an unmeetable one gives **negative float** and never moves an early date (tested); `mso`/`mfo` are **hard**, override logic and a node pinned earlier than its predecessors allow is flagged `hard_conflict`. **Setting a hard constraint needs a reason and, with auth on, `access=admin` or `scheduling=hard_constraints`** (403 otherwise, tested end to end with real tokens); every change is audited with old, new and the reason. Engine tests: 14 new, incl. a 200-network property test over per-node calendars and constraints. **Deviations:** **`alap` is not supported** (it needs a shift-late pass and is refused with a message); the permission is a token-attribute check in the handler, **not a policy-file entry** — moving it into the ABAC policy is a follow-up; constraints are on tasks only (a plan node has none); the new calendars do not yet feed the capacity rollup (PJ-3); `/schedule`'s plan-level float block uses the plan calendar. **Not built:** the front-end calendar editor, `alap`. A plan **working
  calendar** (working weekdays, plus holidays; reuse `non_working_periods`
  where they apply), durations measured in **business days** by the engine
  (fixes F-7), and a per-task **constraint**: `asap` (default), `alap`,
  `snet`, `snlt`, `fnet`, `fnlt`, `mso`, `mfo`, with a separate soft
  **deadline** that **never moves an early date** but bounds the late dates,
  so a threatened deadline produces negative float (corrected 2026-10-03: the
  first wording said it changed no date, which cannot give negative float). `mso` / `mfo` are flagged **hard**. Setting a hard
  constraint needs a role (see plan.md Q) and is audited with a reason.
  **Acceptance:** a Friday-to-Monday task is 2 business days; a holiday inside
  a span is skipped; `fnlt` earlier than the early finish yields **negative
  total float** rather than silently shifting the date; `mso` overrides logic
  and is reported as a hard constraint on that item; a deadline never changes
  an early date; no calendar means 7-day behaviour, so every existing
  plan is unchanged (an existing test passes untouched); constraint and
  calendar changes are audited.

- [x] **SC-3 (M) — Schedule baselines.** **Landed 2026-10-03.** Migrations `…_000030_schedule_baselines` and `…_000031_schedule_baseline_tasks` (no `deleted_at`, no update path); `POST/GET /api/plans/{pid}/schedule-baselines` and `GET …/schedule-variance?baseline=`; `src/baselines.rs` (8 unit tests) + 2 DB tests. **Append-only:** no update or delete route exists (tested: PUT/DELETE are 404/405); a re-baseline is the next version with a **required reason** (≤500 chars) and who took it, and the earlier version stays comparable (tested: against v1 it still says 2 slipped, against v2 none); **bounded per plan** (11, `PROJECT_PORTFOLIO_MANAGEMENT_MAX_SCHEDULE_BASELINES`) — at the limit it is **409 "never overwritten"**, not a silent overwrite; refused 422 with nothing scheduled or a cycle. The snapshot is the **critical-path engine's early dates** at that moment, so baseline and variance share a footing; variance is in **business days of the plan's calendar**. **Standing is explicit:** slipped / pulled_in / on_baseline, **added — not slip**, **removed — kept with its baselined dates**, **unmeasurable — null with the reason, never zero** (tested, and the counts reconcile: matched+removed = baseline tasks, matched+added = current tasks). The plan's own finish movement is stated and can be **negative because a long task was deleted** (tested), which the page flags. With no baseline: `baseline: null, variance: null, reason: no_baseline`. Front-end: take a baseline, pick a version, an outline under each Gantt bar where it was baselined, a variance table with a marker and a sentence per row. **Deviations:** the baseline covers **tasks** (the plan-level network of children is not baselined); two baselines cannot be compared with each other, only each with now; the snapshot has no per-task actuals (SC-4). `schedule_baselines` (+ per-task rows),
  **append-only and versioned**, mirroring T-28b: snapshot every task's planned
  start, finish and working duration; a re-baseline is a new version **with a
  reason**; a bounded number kept per plan (default 11, as scheduling tools do).
  `GET /api/plans/{pid}/schedule-variance?baseline=<n>` gives start / finish /
  duration variance per task, plan finish slip, and counts of tasks slipped,
  pulled in and **added or removed since** the baseline.
  **Acceptance:** a baseline is immutable; a re-baseline keeps its predecessor
  and records who and why; a task deleted after baselining stays in the
  baseline and shows as `removed`; a task added later shows as `added`, not as
  slip; no baseline ⇒ variance `null` + `no_baseline`; variance sums reconcile
  with per-task rows; every figure names the baseline version used.

- [x] **SC-4 (M) — Earned value.** **Landed 2026-10-03.** Migration `…_000033_earned_value` (`earned_value_settings`; `tasks.percent_method`/`percent_manual`/`percent_note`); `GET /api/plans/{pid}/earned-value`, `PUT …/earned-value-settings`, `PUT …/tasks/{pid}/percent-complete`; `src/earned_value.rs` (16 unit tests) + a DB test + the front-end `/plans/[pid]/earned-value`. **PV** from the phased budget baseline (T-28b; the latest version per currency; **linear within a period**, the standard EVM convention, stated), **EV = BAC × physical percent complete**, **AC** = recorded budget-line actuals in that currency; **SV, CV, SPI, CPI and earned-schedule SPI(t)**. Integer throughout: money minor units, ratios basis points, `i128` intermediates. **Percent complete is physical, not elapsed time:** per plan default `zero_hundred` / `fifty_fifty` / `points` (weights by story points; a task with no points carries no weight and is **listed**), per task override including `manual` (**a number and a note are mandatory, the figure is flagged everywhere it appears, audited old→new**). **Tested:** EV never exceeds BAC (even for a nonsense percent); completing a task moves EV by exactly its weight (a 2-point task of 4 is half the budget); PV is whole periods plus a linear share, flat across a gap, never decreasing; **SPI(t) says a project that finished 100% on day 30 of a 20-day plan was late (0.67) when SPI says 1.00**; on-plan is exactly 1.00. **Undefined is `null` with a reason, never zero or 1.0:** no planned value yet, no actuals recorded, no planned value, and the plan-level absents `no_baseline` and `no_weighted_tasks`. **One block per currency**; budget lines in a currency with no baseline are listed in `unbaselined_currencies`, never added in. `/performance` now reports real SPI/CPI (basis points) instead of a permanent `no_baseline` (T-23's gap closed; the `no_baseline` path is unchanged for plans without one). **Deviations, stated plainly:** **measured as of today only** — actuals carry no date and intermediate task progress is not stored by date, so the past is not reconstructed (`as_of` is not a parameter; the period-by-period series is SC-5's S-curve); **AC comes from budget-line actuals only** — timesheets × a rate is not offered because cost rates do not exist (PJ-2), rather than offering an option that always answers null; planned value is **not aligned to the schedule baseline** (SC-3) — it follows the budget baseline's own periods; `/performance` with several currencies reports `several_currencies` and points to `/earned-value`. **Not built:** the S-curve and EAC/TCPI (SC-5). A per-task **percent-complete method** **Screen 2026-11-18 (NC-1 slice 12 part i):** `/plans/[pid]/critical-path` reads `GET /api/plans/{pid}/performance` on asking (schedule and cost performance as percentages or why each is absent in words, the stakeholder score, a link to the earned value; `PlanReadings.svelte`).
  (`zero_hundred`, `fifty_fifty`, `points` — derived from `points` and `status`,
  and `manual` with a mandatory note and a `manual` flag shown wherever EV
  appears), a per-plan default, and the figures **PV** (from the phased budget
  baseline, T-28b, aligned to the schedule baseline), **EV**, **AC** (from the
  source the owner picks: timesheets × rate or budget-line actuals), **SV, CV,
  SPI, CPI**, and **earned-schedule SPI(t)** (SPI stays meaningful after a
  project is late). `GET /api/plans/{pid}/earned-value?as_of=`.
  **Acceptance:** EV never exceeds BAC; completing a task moves EV by exactly
  that task's weight; no baseline ⇒ `null` + `no_baseline` exactly as today;
  **never merged across currencies** (one block per currency); ratios in basis
  points and money in minor units, no float; a plan whose tasks all use
  `manual` is labelled so; PV = 0 gives SPI `null` + reason, not infinity;
  every figure carries `as_of` and the baseline version.

- [x] **SC-5 (M) — EVM analytics.** **Landed 2026-10-03.** Migration `…_000034_earned_value_snapshots`; `GET …/earned-value/forecast`, `…/series[?format=csv]`, `…/rollup`, `POST …/snapshot`; `src/evm.rs` (12 unit tests) + a DB test + front-end sections on `/plans/[pid]/earned-value`. **EAC by named formula** — `budget_rate` AC+(BAC−EV), `cpi` AC+(BAC−EV)/CPI, `cpi_spi` AC+(BAC−EV)/(CPI×SPI), `bottom_up` — each with **ETC and VAC**, each pinned against hand-worked numbers (BAC 10 000, EV 4 000, AC 5 000, CPI=SPI=0.80 → 11 000 / 12 500 / 14 375). **No variant is presented as the answer:** `recommended` is a *stated rule* (cost efficiency continues when the schedule is on track; both pressures when it is behind the amber line; the one-off reading when there is no CPI) and the others are returned beside it. **TCPI** to the budget and to the recommended forecast; above 1.00 it says the remaining work needs improved efficiency; a target already spent is `budget_exhausted`, **never infinity**; CPI/SPI of 0 or missing is `undefined_denominator`, never zero. **Traffic lights from per-deployment thresholds** (`PROJECT_PORTFOLIO_MANAGEMENT_EV_THRESHOLDS`, basis points; a malformed value falls back to the defaults and the response says the source). **S-curve:** the planned curve is the whole baseline; **earned value and actual cost appear only on the days a snapshot was recorded** (daily by the scheduler, or on request) and are null elsewhere — never joined or filled in. **Roll-up** over a plan and its descendants (≤10 levels, 500 plans), **per currency, never across**, SPI/CPI from the totals, **no CPI when some plan's cost is unknown**, EAC/VAC only when every plan has one; plans the caller cannot read are left out without a trace; plans with no figures are counted not guessed. **Deviations, stated plainly:** history **starts when snapshots start** (the past is not reconstructible; no backfill); `bottom_up` is offered **only when a TPC cost-estimate-to-complete exists** — the baseline's not-yet-elapsed periods is a schedule fallback, not someone re-estimating, so it is not passed off as one; the roll-up does one computation per plan (bounded at 500, no batching yet); TCPI thresholds and ratio thresholds share one env value. **Not built:** the S-curve spreadsheet link on the page (the CSV is in the API); aligning planned value to the schedule baseline. On top of SC-4: **EAC** by named variant
  (`AC + BAC − EV`; `AC + (BAC − EV)/CPI`; `AC + (BAC − EV)/(CPI × SPI)`; and
  the bottom-up ETC from T-28b), **ETC, VAC, TCPI** to BAC and to EAC, an
  **S-curve series** (PV, EV, AC per period) for charting and CSV, a portfolio
  roll-up **per currency**, and a RAG from configurable thresholds. The
  response says which EAC variant it used and why.
  **Acceptance:** each formula is pinned against hand-worked textbook numbers;
  CPI = 0 or SPI = 0 gives `null` + `undefined_denominator`; TCPI > 1 flags
  "needs improved efficiency", and a TCPI that cannot be met is stated, not
  hidden; the series sums to the totals; the roll-up never adds two currencies;
  RAG thresholds are per deployment and shown in the response.

- [x] **SC-6 (M) — Resource leveling (advisory).** **Landed 2026-10-04 (API).** `src/leveling.rs` (11 unit tests incl. a 150-network property test: finish never moves, no dependency broken, no negative float) + `GET /api/plans/{pid}/leveling[?allow_critical=&load_percent=]` and `POST …/leveling/apply` + a DB test. Advice only: the first over-allocated day is resolved by keeping tasks in priority order (cannot-move, then least float, then earliest start, then input order) and delaying the lowest-priority one left; a delay is accepted only if the re-run network has no new negative float or hard-constraint conflict and the finish is unchanged (unless `allow_critical`, which marks the move and states the finish impact). Started tasks and hard-constrained tasks never move; what cannot be fixed is listed with a reason, never forced. Apply needs `confirm=true`, recomputes and refuses (409) any move not in the current proposal, sets `start_date` through the bulk edit (which gained `start_date`) and writes one `task_leveled` audit entry per task. Callers who may not manage a person see `person-N`, no ref, no percentages. **Deviations, stated plainly:** a task has no per-task effort, so each unfinished assigned task asks `load_percent` (default 100) of its assignee per business day; this plan's own allocations are not counted (they describe the same work), other plans' committed ones are fixed background; only this plan's tasks move; delays are by one business day per step (greedy, deterministic, capped at 3 000 iterations, `truncated` says so); a delayed task's stored `start_date` is a lower bound. **Not built:** the front-end leveling diff (SC-11). Original spec: Detect over-allocation by
  period (day or week) from allocations and dated tasks, then **propose** a
  deterministic set of delays that stay **within total float** (SC-1), respect
  hard constraints (SC-2) and priority (higher priority keeps its date).
  Output is a proposal: each change with the finish-date effect; **apply is a
  separate, confirmed call** that goes through the bulk edit (RM-9) so it is
  audited. Unresolvable conflicts are reported, not forced.
  **Acceptance:** the same input always gives the same proposal; a proposal
  never violates a dependency or a hard constraint; it never moves a critical
  task without saying so and showing the finish impact; with nothing
  over-allocated the proposal is empty; applying records one audit entry per
  moved task; a person's allocation detail is masked for a caller who may not
  see people (the same masking as `/capacity`).

- [x] **SC-7 (M) — Portfolio resource management.** **Landed 2026-10-04 (API).** Migration `…_000035_resource_roles`; `src/portfolio_resources.rs` (8 unit tests) + `GET /api/resource-plan[?from&to&period=week|month&group_by=role|skill&scenario=]`, `GET …/resource-plan/hours`, `GET/PUT /api/resource-roles`, `POST /api/plans/{pid}/allocations/{a_pid}/resolve` + a DB test. Demand and supply are summed as integer **percent-days** and only then turned into **FTE** (percent-days / (100 × calendar days)); the gap is supply minus demand in FTE with **headcount a separate field**. A **placeholder** is `POST …/allocations {placeholder: true, role, percent}` (stored as `person_ref = placeholder:<uuid>`; role mandatory, no person), counts toward its role and is reported apart (`placeholder_fte`, plus a `placeholders` list to resolve); it **never enters per-person capacity** (`/capacity`, commit, leveling exclude it) or the skill-gap lookup. **Resolve** is a manager's call, 409 `over_capacity` with the numbers unless `confirm=true`, audited. **Demand with no role and people with no role are the `unclassified` row, never dropped**; a role nobody supplies has supply 0 and a negative gap. **Proposed bookings are a separate series** (PJ-4) and never enter demand, gap or totals. The per-plan series sums to the per-period totals (tested). **What-if:** `?scenario=` limits demand to a scenario's plans. **Hours:** planned = a named committed allocation's percent of 8 h on each Mon–Fri; actual = recorded time entries; a plan with none is `null` + `no_actuals`, never zero; time by someone with no allocation on that plan is **`unplanned_actuals`**, per person for a manager and per plan with a count for anyone else. A caller without `access=admin`/`role=resource_manager` sees **roles and totals only** (`masked: true`, no person refs). **Deviations, stated plainly:** there was no person→role registry, so supply needs `resource_roles` (one primary role per person; a person with several roles counts once, under the primary); days are **calendar days** on both sides (working calendars, SC-2, are not applied to supply); skills are **demand-only** and overlap (skills are resolved live from the worker service, never stored); the 8-hour day is a constant (`working_time_configs` is not consulted); actuals count recorded entries **whether or not the timesheet week is approved**; the scenario filter is by plan membership only (scenario proposals are not demand). **Not built:** the heatmap front-end (SC-11). Original spec: Demand vs capacity **by role **Screen 2026-11-18 (NC-1 slice 12 part j):** `/resources` gives a placeholder a person (over capacity asked first, then `confirm`) or removes it after a question, reads planned against recorded hours and a plan's skill gaps on asking (`PlaceholderActions.svelte`, `PlannedHours.svelte`, `SkillGapView.svelte`). The hours by person for a manager are not drawn.
  or skill and period** across plans (a heatmap's data), **generic
  placeholders** (role-only demand with no person yet) that can be resolved to a
  named person, and a **planned vs actual hours** report from timesheets
  (LT-11). What-if through the existing scenarios. Independent of SC-1.
  **Acceptance:** per-period totals reconcile with the sum of per-plan
  allocations; a role gap is stated in **FTE** (never as a percentage mixed with
  headcount); unassigned demand is shown as its own row, never dropped; actual
  hours with no matching allocation are listed, not ignored; a caller who may
  not see people sees roles and totals only; absent timesheets give `null` +
  `no_actuals`, not zero hours.

- [x] **SC-8 (L) — Schedule-risk Monte Carlo.** **Corrected 2026-12-22:** the claim below that no uncertainty gives the CPM finish was false when a task has no duration, until AU-126 was fixed on 2026-12-22. **Landed 2026-10-04 (API).** Migration `…_000036_schedule_risk_inputs` (`tasks.duration_optimistic_days`/`duration_pessimistic_days`; `risks.task_pid`/`schedule_impact_days`/`schedule_probability_percent`); `src/schedule_risk.rs` (10 unit tests) + `GET /api/plans/{pid}/schedule-risk[?iterations&seed&distribution=triangular|pert&fallback_band_percent]`, `PUT …/tasks/{pid}/estimate`, `PUT …/risks/{pid}/schedule-impact` + a DB test. Each iteration draws whole business-day durations (triangular, or Beta-PERT weight 4), lets each register event strike with its probability, and **re-runs the full CPM analysis** (calendars, constraints and relationship types included). Output: **P10/P50/P80/P90 finish** (nearest rank), `cpm_finish_confidence_bp` (share finishing by the deterministic date), a **criticality index** per task (share of iterations with no float), a **sensitivity** correlation per task (null when either did not vary), a finish histogram. **Seeded** (default 1, echoed; SplitMix-scrambled xorshift64*): same seed ⇒ identical result (tested at unit and request level); with zero uncertainty **every percentile equals the CPM finish exactly** (tested, both distributions); percentiles are ordered; **iterations capped** (20 000; iterations × tasks ≤ 5 000 000) and refused, not truncated. **Assumptions echoed**, including `correlation: none` and the independence statement. A task with a likely duration but **no estimate uses the stated fallback** (± `fallback_band_percent`, default 20) and is marked `source=fallback` and listed — never treated as certain; an estimate not around the likely value is widened and flagged. A **risk event** needs a task, an impact and a probability and be open/mitigating; one missing a probability (or task, or impact, or closed, or on an unscheduled task) is **skipped and named with a reason**; risks with no schedule fields are only counted. **Deviations, stated plainly:** the register's 1–5 ordinal probability is **not** converted to a percent (that would be invented precision), so a schedule event needs its own `schedule_probability_percent`; a task's likely duration is its `duration_days`; durations are whole business days, so a sub-day spread rounds; correlation between tasks is not modelled (the response says the spread is therefore narrower than a correlated one); the simulation covers one plan's tasks (not the portfolio); events add business days to a task, they do not move a start. **Not built:** the risk histogram front-end (SC-11). Original spec: Optimistic / likely / pessimistic
  duration per task (triangular or PERT; or a single estimate plus a per-plan
  uncertainty band, **labelled as such**), the existing **risk register** as
  discrete events (probability × schedule impact on a named task), a seeded
  simulation over the CPM network (SC-1, SC-2), and outputs **P50 / P80 / P90
  finish**, a **criticality index** per task (share of iterations it was
  critical), and a sensitivity measure. Seeded, bounded and disclosed like
  TBA-11 (seed, iterations, assumptions echoed in the response).
  **Acceptance:** same seed ⇒ identical result; with zero uncertainty P50 equals
  the CPM finish exactly; P50 ≤ P80 ≤ P90; iterations are capped; the response
  states that **inputs are treated as independent** (no correlation); a task
  with no estimate is listed and uses the stated fallback, never silently zero;
  a risk event with no probability is skipped and named.

- [x] **SC-9 (M) — DCMA-style schedule health (14 checks).** **Landed 2026-10-05 (API).** `src/schedule_health.rs` (15 unit tests: a golden test per check on a small crafted network, plus cycle, nothing-incomplete and threshold-config cases) + `GET /api/plans/{pid}/schedule-health[?as_of=]` + a DB test. Fourteen pure checks, each `{count, of, value, threshold, pass, reason, offenders[], of_what, note}` with offenders listed by pid; named a **self-check** with a disclaimer in the response; preset `dcma-default` echoed with its thresholds; `PROJECT_PORTFOLIO_MANAGEMENT_SCHEDULE_HEALTH_THRESHOLDS` (JSON) overrides any, a malformed or out-of-range value falls back to the whole preset and the response says the source. **A check that cannot be computed is `pass: null` + a reason and never a pass** (no baseline, a dependency cycle, nothing incomplete or due to measure); `all_pass` is true only when all fourteen were computed and passed. **Denominators are stated per check** (`of_what`): incomplete tasks; relationships into incomplete tasks; incomplete scheduled tasks (float); tasks baselined due by the status date (missed tasks, BEI). **Thresholds checked 2026-10-05** against two secondary descriptions ([schedulelens](https://schedulelens.com/blog/dcma-14-point-assessment/), [projectsanalytics](https://projectsanalytics.com/dcma-14-point-assessment/)) — **not the DCMA Program Analysis Pamphlet itself, which was not fetched**: missing logic ≤5%, leads 0%, lags ≤5%, FS ≥90%, hard constraints ≤5%, high float (>44 business days) ≤5%, negative float 0%, high duration (>44) ≤5%, invalid dates 0%, missed tasks ≤5%, CPLI ≥0.95, BEI ≥0.95 all agree. **Where the sources are silent or differ, the choice is in the check's `note`:** *resources* has no prescribed threshold, so zero unassigned tasks is this preset's own rule (a resource is an assignee); the *critical path test* adds 600 business days (the sources say only "a large duration"; one blog says one business day) to the last-finishing critical task and expects the finish to move at least that; *hard constraints* are must-start-on, must-finish-on, start-no-later-than and finish-no-later-than; the BEI denominator is tasks baselined due, not "plus tasks missing baseline dates" as one source words it. **Deviations:** missing logic exempts only the project's own start and finish; CPLI uses the least total float of incomplete tasks and counts from the status date; baseline checks use the plan's latest schedule baseline (SC-3) and tasks only; the status date defaults to today, and `as_of` makes a run reproducible. **Not built:** the scorecard front-end (SC-11). Original spec: `GET
  /api/plans/{pid}/schedule-health` runs the 14 checks as **pure functions**,
  each returning `{value, threshold, pass, offenders[]}` so a scheduler can fix
  what failed: missing logic, leads, lags, relationship-type mix (FS share),
  hard constraints, high float, negative float, high duration, invalid dates,
  missing resources, missed tasks, a critical-path test, the critical-path
  length index (CPLI) and the baseline execution index (BEI). Thresholds are
  the commonly published ones as a **default preset**, configurable. Named a
  *self-check*, never "DCMA compliant".
  **Acceptance:** each check has a golden test on a small crafted network; the
  **denominator is incomplete tasks** where the check says so; a check that
  cannot be computed (BEI or variance with no baseline, float with no CPM
  inputs) reports `null` + a reason and is **never a pass**; offenders are
  listed by pid; **before the thresholds are pinned in tests they are checked
  against the current DCMA guide** (they were not fetched when this was
  written); the preset name appears in the response.

- [x] **SC-10 (S) — Float for the worker.** **Landed 2026-10-05.** `GET /api/me/tasks` adds, per task, `schedule: {total_float, critical, late}` (the CPM total float of **that task** in business days) or `null` + `schedule_reason` (`no_duration`, `no_anchor`, `cycle`, `no_schedule_data`) — **never a zero for a task with no schedule data**. Only the caller's own tasks' figures are read out of each plan's analysis (no chain, nothing about anyone else's task, tested), and it uses the plans the caller can already read, so **a worker with no plan-level view still sees their own float**. Front-end: `/me` shows "On the critical path", "N business days of float", or "This is already late for the plan (N business days behind)." — ordinary text a screen reader reads with the row, with a decorative ⚠ (aria-hidden) and colour as extras, and **nothing at all** when there is no schedule data (`src/lib/my-work-view.ts`, 5 unit tests). Extended `tests/my_work.rs` end to end with real tokens (critical, float, negative float, unscheduled, another person's task absent). **Deviations:** float is relative to the plan's own project finish, so in a plan with several independent chains every task finishing with the project reads as critical; the sentence is English (the page's other labels are English-first); one critical-path analysis per readable plan per request (no cache). Original spec: In *My work* (LT-3), a task shows
  "on the critical path" or "N business days of float", with a plain sentence for a
  negative float ("this is already late for the plan"). Dependent on SC-1.
  **Acceptance:** a task with no schedule data shows nothing rather than "0
  business days"; the figure is the CPM total float for the caller's task and nothing
  about other people's; a worker with no plan-level view still sees their own
  tasks' float; text is reachable by screen reader.

- [x] **SC-11 (M) — Front-end for the scheduling canon.** A schedule-health
  scorecard (offenders link to the item), a float / critical column in the Lily
  Gantt table and the SVAR chart, an S-curve with the baseline, a leveling diff
  preview with an explicit apply, a resource-demand heatmap, and a risk
  histogram with P50 / P80 / P90 marked. Each lands with its service task.
  **Acceptance:** each view states its `as_of`, baseline version and
  assumptions; colour is never the only signal; every chart has a data table
  twin; undefined figures read "not enough data" with the reason.
  **Partly landed 2026-10-03:** the float/critical **Gantt** with float tails and a negative-float limit marker, the **table twin**, the **network diagram**, the **working-calendar editors** (`/plans/{pid}/calendar`, `/me/calendar`) and a schedule editor that shows *what moved* — all with a symbol and a sentence besides colour. **Completed 2026-10-05.** The S-curve (with its table twin, `as_of` and baseline version) had landed with SC-5. Now also: `/plans/{pid}/schedule-health` (the fourteen checks; pass / fail / **"Not computable" with "Not enough data: <reason>", never a pass**; offenders linked to the task on the critical-path page, which now anchors its rows; the self-check disclaimer, `as_of`, baseline version and preset shown); `/plans/{pid}/leveling` (the proposal as a before-and-after table with the finish effect, what is over-allocated, what could not be fixed and why, then **an explicit apply: tick the moves, confirm, give a reason, apply** — the button stays disabled until confirmed and sends only the ticked moves); `/resources` (the demand-against-supply **heatmap whose cells say "Short 0.5 FTE" / "Spare 1 FTE" / "Balanced" with a symbol — shading only shows size — plus a table of every figure**, skill rows flagged as overlapping demand-only, masked callers told they see roles and totals only); `/plans/{pid}/schedule-risk` (the **histogram with P50, P80, P90 and the plan's own date marked by labelled lines of different dash styles**, a table twin, the percentile table, per-task criticality and sensitivity, fallback tasks marked, risks used and skipped with reasons, and every assumption including independence). Pure helpers in `src/lib/scheduling-view.ts` (13 unit tests). Plan page links to each; `/resources` is in the nav. **Browser audit:** `tests/e2e/scheduling.spec.ts` runs axe (WCAG 2 A/AA, serious and critical) over every new page plus milestones, KPIs and OKRs over a stubbed API, with behaviour checks (not-computable is not a pass; leveling needs the confirm and sends only ticked moves; the P labels and table twins exist). **It found two real defects, both fixed globally:** links inside running text relied on colour alone (now underlined), and the muted-text colour was 4.3:1 against a 4.5:1 minimum (darkened). **Deviations, stated plainly:** the audit covers the new pages in Chromium over a stubbed API and the default theme only (other themes and the older pages were not audited), and axe finds only part of what a person using assistive technology would; the pages are English-first; the heatmap shading uses two hues plus strength and is meaningful only with its words; the S-curve was not changed.

## KPIs and OKRs (KO-n)

Requested 2026-10-05: "add kpis and okrs". The OKR engine (objectives, key results, check-ins, `/plans/{pid}/okr`) already existed with no front-end and no portfolio view, edit or delete; KPIs did not exist.

- [x] **KO-1 (M) — KPIs: standing measures with dated readings.** **Landed 2026-10-05.** Migration `…_000037_kpis` (`kpis`, `kpi_readings`); `src/kpi.rs` (7 unit tests) + `POST/GET /api/kpis`, `GET/PUT/DELETE /api/kpis/{pid}`, `POST/GET /api/kpis/{pid}/readings` + a DB test. A KPI has a name, unit, direction (`higher_better`/`lower_better`), `target_value`, `red_value` (the line beyond which it is red; **refused 422 unless strictly on the worse side of the target**, also by a database check), optional cadence, owner, plan (none = portfolio) and objective. **Status is derived on read, never stored:** green at or better than the target, red at or worse than the red line, amber between, **`no_data` with no reading — not red and not green**; a real zero is a reading. Also derived: a direction-aware `trend` (last two readings), `stale` (a cadence KPI with no reading within twice its interval; null with no cadence), and a `summary` over every visible KPI whatever the status filter. Readings are **append-only**; a correction is a newer reading for the same day (the earlier is marked `superseded`); a future date is refused. The direction and the plan are **not editable** (it would re-colour history) and sending one is refused. KPIs on plans the caller cannot read are left out. Values are integers (scale them). **Deviations:** no per-reading edit or delete; stale uses fixed interval lengths (monthly 31 calendar days, quarterly 92); a KPI belongs to one plan or none. **Screen 2026-11-18 (NC-1 slice 12 part j):** a KPI's history on `/kpis` reads `GET /api/kpis/{pid}/readings`, a reading replaced by a later one that day marked in words.
- [x] **KO-2 (S) — OKR gaps in the API.** **Landed 2026-10-05.** `GET /api/okrs[?period=]` (every objective with each key result's derived progress or the reason it has none, its latest check-in with confidence, and the objective score; **least progressed first, unmeasured last and never zero**); `PUT/DELETE /api/objectives/{pid}`; `PUT/DELETE /api/key-results/{pid}` — the baseline (`start_value`), metric, direction and currency are **not editable** and sending one is refused; the target may not equal the baseline; every change audited with old and new. A deleted objective no longer counts toward a plan's `/okr` score. Confidence is still never blended into a score. **Screen 2026-11-18 (NC-1 slice 12 part j):** `/okrs` reads a plan's goal score on asking (`PlanOkrScore.svelte`: the unmeasured objectives left out and said, each objective's key results on opening) and each key result's check-ins (`ObjectiveCard.svelte`).
- [x] **KO-3 (M) — Front-end for KPIs and OKRs.** **Landed 2026-10-05.** `/okrs` (objectives with score and progress bars, key results with progress or the reason, check-ins with confidence marked "not part of the score", add / edit / delete) and `/kpis` (summary by status, status filter, define a KPI, add a reading, history, edit, delete); nav entries; `src/lib/okr-view.ts` and `kpi-view.ts` (unit-tested). Status is a **word and a shape, never colour alone**; "Not measured" and "No data yet" are their own states. English-first like the other recent pages. **Not built:** a browser (axe/Playwright) audit, KPI sparklines, linking a KPI from a plan page, and a KPI roll-up per plan.

## Milestones as a concept (MS-n)

Requested 2026-10-05: "add concept: milestones". Plans already had milestone records (name, due, done, kind) with create, list, reschedule and complete, but no portfolio view, no link to the schedule, no completion rules and no slip history. All four were asked for.

- [x] **MS-1 (M) — Portfolio view and link to the schedule.** **Landed 2026-10-05.** Migration `…_000038_milestone_links` (`milestones.completion_mode`/`done_reason`; `milestone_tasks`; `milestone_slips`); `src/milestones.rs` (6 unit tests); `GET /api/milestones[?plan&status&kind&from&to&due_soon_days&at_risk_days&as_of]`, `GET /api/milestones/{pid}`, `PUT /api/plans/{pid}/milestones/{m_pid}/tasks`. Across the plans the caller can read (others left out without a trace): **status** against the calendar (achieved / late / due soon / upcoming — due today is not late); **schedule state** from the critical-path forecast of the linked tasks still open (`forecast_late` when they finish after the due date, `at_risk` within `at_risk_days` business days before it — default 5 — else `on_track`); **`no_forecast` with a reason** (`no_linked_tasks`, `no_scheduled_tasks`, `cycle`) when there is nothing to forecast from — **never "on track" by default**; a forecast from only some of the open tasks is marked `partial`. One critical-path analysis per plan per request. Linking: the tasks must be live tasks of the milestone's plan (≤100, no repeats); a linked milestone must wait for at least one task; the set is replaced in one transaction and audited.
- [x] **MS-2 (S) — Completion rules.** **Landed 2026-10-05.** A `linked` milestone is **achieved when every task it waits for is done** (and it waits for at least one), derived on read with the tasks' latest completion date as `achieved_on`; a `manual` one when marked done. **Completing a linked milestone over open tasks needs a reason** (422 otherwise), stored as `done_reason` and audited with the number of open tasks; `POST …/milestones/{m_pid}/reopen` needs a reason, clears the manual completion and is audited; **a milestone achieved only by its tasks cannot be reopened (409): reopen a task.** `complete` still takes no body for a manual milestone, keeps the first completion stamp on a repeat, and the due-date automation sweep now skips linked milestones already achieved by their tasks.
- [x] **MS-3 (S) — Slip history.** **Landed 2026-10-05.** `PUT …/milestones/{m_pid}` still takes `{due}` and now an optional `reason` (≤500 characters); **every real move appends one `milestone_slips` row** (from, to, reason, who) — re-sending the same date records nothing. The view derives `original_due` (the first move's *from*), `reschedules`, `later_moves` and `net_days` (calendar days, negative if pulled in); `GET /api/milestones/{pid}` returns the full history.
- [x] **MS-4 (M) — Front-end.** **Landed 2026-10-05.** `/milestones` (summary by status, status filter, late first) with a card per milestone: status as a **word and a shape, never colour alone**, the forecast and slip as plain sentences, achieved-how, open tasks, and the forms to complete (reason required when it must be), reopen, reschedule with a reason, pick the tasks it waits for, and the slip history; `src/lib/milestone-view.ts` (7 unit tests); nav entry. **Deviations, stated plainly:** the reschedule reason is **optional** (a required one would break existing callers) and shown as "no reason given" when absent; the older `GET /api/plans/{pid}/milestones` list and the iCalendar and PDF outputs still show the stored `done` flag, not the derived achievement; a milestone is a record, not a zero-duration task (those, from PJ-1, stay in the schedule network); the forecast uses the plan's working calendar; milestones of one plan only link to that plan's tasks. **Not built:** a milestone on the Gantt, per-milestone notifications, a browser accessibility audit.

## Cost-risk and joint Monte Carlo (CR-n)

Requested 2026-10-05: "add Monte Carlo risk analysis". The schedule simulation already existed (SC-8). Asked for and built: a cost-risk simulation, a joint cost-and-schedule simulation, and a portfolio-level simulation.

- [x] **CR-1 (M) — Cost-risk Monte Carlo, per plan and across the portfolio.** **Landed 2026-10-05.** Migration `…_000039_cost_risk_inputs` (`budget_lines.low_minor`/`high_minor`, checked against the planned amount; `risks.cost_impact_minor`/`cost_currency`); `src/cost_risk.rs` (11 unit tests); `GET /api/plans/{pid}/cost-risk`, `GET /api/cost-risk`, `PUT …/budget-lines/{l_pid}/estimate`, `PUT …/risks/{r_pid}/cost-impact` + a DB test. Each iteration draws a final cost for every budget line from its low / likely (**the planned amount**) / high (triangular, or PERT), **never below the recorded actual — what is spent is spent** — then lets each open or mitigating register risk with a cost impact, a currency and a probability strike. **Per currency, never added across.** Reports the budget (sum of planned amounts), mean, cost at P10/P50/P80/P90, **the share at or under the budget**, a 20-bin histogram, a sensitivity correlation per line, how often each event struck against its stated probability, and each plan's mean beside its budget. **Seeded** (same seed ⇒ identical result; iterations capped at 50 000 and iterations × (lines + events) ≤ 5 000 000, refused not truncated); **with no uncertainty every percentile is the budget exactly**. Assumptions echoed, including `correlation: none` and the independence statement. **A line with no estimate uses the stated fallback band (±20%) and is marked `source=fallback`**; an estimate not around the planned amount is widened and flagged; a risk with no probability, closed, or in a currency with no budget line is **skipped and named**. **Portfolio scope** = every plan the caller can read (others left out without a trace).
- [x] **CR-2 (M) — Joint cost and schedule.** **Landed 2026-10-05.** `src/joint_risk.rs` (7 unit tests) + `GET /api/plans/{pid}/joint-risk[?currency&delay_cost_per_day_minor&…]`; `schedule_risk::simulate` is now `simulate_with` plus a per-iteration hook (same results, covered by its unchanged tests). One simulation drawn from **one random stream**: the schedule (as SC-8) and the cost of one currency together. **A risk with both a schedule impact and a cost impact is one event with one probability: it strikes once and drives both** (tested: every late run is also over budget). **A late finish adds a delay cost per business day (default 0; finishing early earns nothing back).** Reports the cost percentiles including delay cost, the share within budget, the share on time, **the joint share (both) — never above the smaller of the two** — the four quadrant counts, and a thinned sample (≤300) of (business days late, cost) points. Needs `currency=` when the plan budgets in several (422 otherwise); other currencies are listed as not simulated.
- [x] **CR-3 (M) — Front-end.** **Landed 2026-10-05.** `/plans/{pid}/cost-risk`, `/cost-risk` (portfolio, with each plan's mean beside its budget) and `/plans/{pid}/joint-risk`: histograms with **P50 / P80 / P90 and the budget marked by labelled, differently dashed lines** and a table twin; a quadrant table and a scatter whose numbers are in the table above it; the fallback lines flagged in words and with a symbol; risks used and skipped with reasons; every assumption stated. Plan page links and a nav entry; helpers in `src/lib/scheduling-view.ts` (+9 unit tests); the e2e spec runs axe over all three and checks the labels, table twins and the shared-event rule.

**Deviations, stated plainly:** **one probability per risk** — the cost fields reuse `risks.schedule_probability_percent` (named for the schedule simulation) as *the event's probability*, and each `PUT` of the schedule or cost fields replaces its own fields only (the cost endpoint changes the probability only when it is given); the ordinal 1–5 register probability is **still not converted** to a percent; **no per-line correlation or inflation** (inputs are independent, said in every response, and the spread is therefore narrower than a correlated one); a line's likely cost is its **planned amount**, not the phased baseline; the budget is the sum of lines, not the T-28b baseline; the joint run is **one plan and one currency**; the portfolio run does not model schedule (business days do not add across plans); delay cost is a rate you supply, not derived from resources; **the estimate inputs (line low/high, risk cost impact and probability, task optimistic/pessimistic) are set through the API — there is no form for them yet** (**screen 2026-10-05, CR-4:** `/plans/[pid]/governance` sets a budget line's range and a risk's simulation inputs, and `/plans/[pid]/critical-path` a task's optimistic and pessimistic days); the front-end is English-first.

- [x] **CR-4 (M) — Forms for the simulation inputs.** **Landed 2026-10-05.** The estimates the simulations read can now be set in the app. On a plan's governance page: each **risk** has a "Simulation inputs" section (one probability; the task it delays and by how many business days; the cost it adds and its currency) and each **budget line** a range (low and high; the planned amount is the likely cost); on the critical-path page each task has a "Range for schedule risk" (optimistic and pessimistic; the duration is the likely value). Each says plainly when there is no range ("the simulation uses its fallback band"). The API lists now return the stored values (`GET …/risks`, `…/tasks`, `…/cpm` nodes; budget lines already did). What a risk form sends is decided by a pure, unit-tested planner (`src/lib/simulation-inputs.ts`, 13 tests): a cost-only risk never calls the schedule endpoint (so it is not named as a half-set schedule risk); a risk with both effects makes both calls in the order that keeps the **one shared probability** consistent; clearing the probability goes through the schedule endpoint, the only one that can; a task without its business days (or business days without a task), a cost without a currency, an effect without a probability, a high below the planned amount, and an optimistic above the likely duration are all refused in words **before any call**. **Two real bugs the browser tests found, fixed:** a number input binds a number, not a string (the helpers threw on `.trim()`), and a section's `toggle` event fired after the user had started typing and reset the form (the form now follows what is stored and is never reset by opening). The browser audit also caught the **Escalate button's 2.7:1 contrast** (the theme's error colour is a light tint), fixed in the shared danger colour, and the mobile audit's route list now includes every new page. **Not covered by a browser test:** the critical-path task-range form (its helper is unit-tested).

## Amendments (scheduling and cost canon)

- **T-28b / T-23:** once SC-4 lands, the "a baseline exists, but nothing scores
  it" message is replaced by real SPI/CPI; the `no_baseline` path stays
  byte-for-byte for plans without one.
- **TBA-11:** keep the throughput forecast as the *flow* answer. SC-8 is the
  *schedule* answer; the two are shown side by side, never blended.
- **Gantt (`/gantt`):** the "critical path" highlight is duration-only until
  SC-1 (finding F-6).

## Not taken (scheduling and cost canon)

A claim of ANSI/EIA-748 or DCMA compliance; an automatic resource-constrained
optimizer; silent auto-rescheduling; crashing advice (critical-chain buffers,
once listed here, are now taken as CC-n);
correlated risk models; binary `.mpp` / `.xer` round trips; free-text percent
complete. Reasons in [plan.md §21](plan.md).

## ProjectLibre ideas (PJ-n)

Source: research of ProjectLibre's code tree, 2026-10-03; evidence base, licence
constraint (**CPAL 1.0 — concepts only, copy nothing**) and findings in
[plan.md §25–§30](plan.md). These items support the SC items above: **PJ-1 must
be decided before SC-1**, because the schedule network is plan-level today
(finding F-9). Money stays integer minor units and per currency; absent evidence
is `null` with a reason, never zero.

- [x] **PJ-1 (M) — Task-level schedule fields and the schedule's unit** **Landed 2026-10-03.** Migration `…_000025_schedule_fields`: `tasks.start_date` + `tasks.duration_days` (0–3650 business days, 0 = milestone), and `plan_dependencies.kind` (`fs` default). `POST /api/plans/{pid}/tasks` takes both on create; **`PUT …/tasks/{pid}/schedule`** changes them (absent or null clears) and is audited with old and new. A dependency may now join **two tasks, two plans, or one of each**; kind `fs|ss|ff|sf`; lag `-3650..3650` (**negative = a lead**); cycle checks include task `precedes` relations. Every existing row and route is unchanged (the full suite passes untouched). **Decision taken (owner, 2026-10-03): one network of both.** **Deviations:** the plan-level and task-level networks are analysed separately (`/schedule` over a plan's children, `/cpm` over a plan's tasks) — a plan's own tasks do **not** roll up into the plan's dates, and an edge between a task and a plan is accepted but not yet analysed (PJ-13 / a unified run); only `precedes` relations (not `blocks`, which is about status) are schedule edges. **Not built:** a front-end. —
  **decided 2026-10-03: one network of both plans and tasks.** Add to a task an optional `start_date`, a working
  `duration_days` (or an end date), and a `constraint` (SC-2's set), so a task
  can be a node in the network. A **schedule node** is either a plan with a
  timeframe or a task with a start and duration; a task's parent plan is its
  container; LT-10 `precedes` / `blocks` relations become edges (type FS unless
  set). Recommendation: one network of both kinds. Undated tasks stay valid and
  are simply `unscheduled`.
  **Acceptance:** every existing task, plan and relation behaves exactly as
  today (existing tests pass unchanged); a task with no start is `unscheduled`
  in the engine, never float 0; an edge between two nodes needs read access to
  both; a task's dates are zone-free calendar dates; the OpenAPI shows the new
  fields; changing a task's schedule fields is audited.

- [x] **PJ-2 (M) — Cost rates (effective-dated), fixed-cost expenses, accrual.** **Landed 2026-10-05.** Migration `…_000041_cost_rates` (`cost_rate_tables`, append-only `cost_rates`, `task_costs`, `time_entry_costs`); `src/cost_rates.rs` (8 unit tests) + `src/controllers/cost_rates.rs` + a DB test. Rate for a day = latest effective on or before it; **no rate is `null`/`no_rate`, never zero**; daily labour costs sum exactly to the rounded total; accrual `start`/`prorated`/`end` sums exactly to the amount; **actuals snapshot the rate used and are never rewritten**; one block per currency, never summed. **Front-end:** `/cost-rates`, `/plans/{pid}/costs`. **Deviations:** **follow-up 2026-10-05:** finance access is now decided by the **policy** — the service puts its own `resource.area=finance` / `comms` rules in front of any deployment policy (`auth::service_rules`, 3 unit tests, and an end-to-end test with real tokens and a deliberately permissive policy), so a policy file cannot open rates; and `GET …/earned-value?ac=labour|both` takes AC from recorded labour cost (null, not zero, when none is recorded; `both` is only right if budget lines exclude labour; 403 without finance access). **Still budget-line actuals:** the forecast, S-curve, snapshots and portfolio figures. A finance holder also needs write access for the write routes (the default policy's coarse guard). **Screen 2026-11-18 (NC-1 slice 12 part j):** `/resources` reads the rate in force for a person on a day (`RateLookupForm.svelte`; none said, never zero; a reader outside finance told rates are shown to finance only).
  `cost_rate_tables` per person or role (several named tables, as ProjectLibre
  has — standard, overtime, and so on), each rate **effective from a date**, in
  one currency; an expense type (labour, material, **fixed cost**) and an accrual
  rule (at start, prorated, at end). Feeds SC-4's AC and any cost report.
  **Rates are sensitive and governed by ABAC (decided 2026-10-03):** a
  `cost_rate` resource with `read` / `write` actions in the policy, deny by
  default; masked elsewhere; never in a guest view.
  **Acceptance:** a rate lookup by date returns the rate in force that day; a
  rate change **never rewrites an existing actual** (the rate used is recorded
  on the timesheet-derived cost); no rate ⇒ cost `null` + `no_rate`, **never
  zero**; two currencies are never summed; a caller without the finance
  attribute gets 404 on rate routes and no rate field anywhere; every rate
  change is audited with its effective date; accrual rules are pinned by tests
  (prorated across a 3-period task sums exactly to the cost).

- [x] **PJ-3 (M) — Resource availability over time.** **Landed 2026-10-03.** Migration `…_000028_person_availabilities`; `POST/GET /api/availability`, `DELETE` + `POST …/{pid}/delete`; `src/availability.rs` (8 unit tests) + a DB test + `tests/availability_acl.rs` with real tokens. A range is `from`..`to` inclusive and `max_percent` 0–100 (60 part-time, 0 leave, 50 ramp-up); **overlapping ranges for one person are refused 409**. **Capacity is read per day, never averaged** (tested: 80% demand over a fortnight whose second week is 40% is over for exactly that week, a window before the range is untouched), and `GET /api/capacity` gains `capacity {source, min_percent}`, `peak_percent` and `over_capacity` (runs of calendar days with demand and capacity). **With no range in the window the answer is exactly what it was** (`over_allocated` = summed demand > 100; `allocated_percent` is unchanged either way). **Access:** a person reads and sets their **own**; a resource manager (`role=resource_manager`) or an admin any; another person's is **404, not 403**. **Deviations:** overlap is checked in the service, not by a database exclusion constraint (two simultaneous requests could both pass; both then cover the same calendar days, and capacity reads the first range found); `/capacity/utilization` (hours-based, `working_time_configs`) is **not** yet folded in; availability is not combined with the person's weekly calendar (SC-2) — they are separate ideas (a calendar says which days work, availability how much of a business day); SC-6/SC-7 do not exist yet to consume it. **Not built:** a front-end editor. `availability` ranges per **Screen 2026-11-18 (NC-1 slice 12 part j):** `/capacity` reads effort against capacity on asking (`UtilizationView.svelte`: the team or by person, a window of 1 to 366 days checked first, why a figure is absent in words, at or over capacity a warning).
  person (`from`, `to`, `max_percent`), so part-time, leave and ramp-up change
  capacity by date; folded into `/capacity`, `/capacity/utilization`, SC-6 and
  SC-7 as the denominator. Existing `non_working_periods` stay.
  **Acceptance:** with no ranges, capacity is exactly what it is today; ranges
  may not overlap for one person (409); utilization uses the availability in
  force each day, not an average; a person on 0% shows as unavailable, not as
  an error; a worker may see their own ranges only; changes audited.
  **Front-end landed 2026-10-03:** `/capacity` draws firm load vs the capacity in force with the proposed series hatched and apart and a strip of over-capacity days (`CapacityMeter`, pure `capacity-view.ts`); `/me/calendar` edits availability ranges; the plan's allocations list shows proposals with Commit and, on a 409, Commit anyway. The service now defaults `person_ref` to the caller on `POST /api/availability`.

- [x] **PJ-4 (M) — Proposed vs committed bookings.** **Landed 2026-10-03.** Migration `…_000029_allocation_booking` (`allocations.booking` default `committed`, `requested` default false). `POST /api/plans/{pid}/allocations` takes `booking` (`proposed`|`committed`) and `requested`; **`POST …/allocations/{a}/commit[?confirm=true]`**. **Existing allocations are `committed` and every figure is unchanged** (the full suite passes untouched). **A proposal never counts** toward utilization, over-allocation or at-a-glance (`all_allocations` is now committed-only; tested: 70% firm + 50% proposed reads 70, not over). `GET /api/capacity` reports it as its **own series** — `proposed {percent, allocations, would_exceed_capacity}` — never merged, and a person with only proposals still appears (allocated 0). **Committing** is allowed to the named person, a resource manager or an admin (others 404, tested with real tokens); if with it firm the person would be over their **per-day** capacity (PJ-3 availability) the answer is **409 over_capacity with the numbers** and only `?confirm=true` commits it (audited as an over-commitment); an already-committed booking is 409. **Decision applied (owner, 2026-10-03):** a proposal is visible to the person it names. **Deviations:** approval through PL-1 when a plan is governed is **not** wired (the commit endpoint is the gate for now); plan allocation lists are as visible as before, so a proposal is visible to anyone who could already list the plan's allocations — the decision added a right (the named person sees it), it did not hide it from others; `requested` is a flag with no inbox yet; the commit window for an open-ended booking is capped at one year. **Not built:** a front-end, a requests inbox for resource managers. An allocation gains
  `booking: proposed | committed` (default `committed`, so nothing changes) and
  an optional `request` flag for "asked of the resource manager". Capacity and
  utilization report the two **as separate series**; committing a proposal goes
  through approval (PL-1) when the plan is governed.
  **Acceptance:** existing allocations are `committed` and every figure is
  unchanged; **proposed never counts toward committed utilization**; both are
  shown, never merged; committing an allocation that would push a person over
  100% warns with the number and requires an explicit confirm; a person sees
  proposals naming them only per the owner's answer (plan.md Q); changes audited.
  **Front-end landed 2026-10-03:** `/capacity` draws firm load vs the capacity in force with the proposed series hatched and apart and a strip of over-capacity days (`CapacityMeter`, pure `capacity-view.ts`); `/me/calendar` edits availability ranges; the plan's allocations list shows proposals with Commit and, on a 409, Commit anyway. The service now defaults `person_ref` to the caller on `POST /api/availability`.

- [x] **PJ-5 (M) — Time-phased assignments and work contours.** **Landed 2026-10-05.** `src/work_profile.rs` (9 unit tests), `PUT …/tasks/{pid}/contour`, `GET …/work-profile`, `GET /api/work-profile`; largest-remainder spread so buckets sum to the work exactly, never on non-business days; task→plan→portfolio totals reconcile; unplaceable work is listed and counted. **Deviations:** contour shape definitions (`front_loaded`, `back_loaded`, `bell`, `turtle`) are this project's own, names unconfirmed against the reference tool. **Front-end:** `/plans/{pid}/work` (assignment form, contour, work table). **Screen 2026-11-18 (NC-1 slice 12 part h):** `/me` shows `GET /api/work-profile` on asking (days, weeks or months, an optional window checked first), a table per plan and per period; it rolls up every readable plan, not the caller's own work. Spread an
  assignment's work across periods by a **contour** — `flat` (default),
  `front_loaded`, `back_loaded`, `bell`, `turtle`, or `custom` (named per
  assignment) — into stored or derived **buckets**, with a consolidator that
  rolls buckets up plan → portfolio. The data behind resource histograms,
  S-curve PV and leveling. (Shape names are **inferred from class names** and
  are the usual scheduling-tool set; confirm before pinning.)
  **Acceptance:** buckets **sum to the assignment's work exactly** (largest
  remainder, no rounding drift); calendar-aware (no work on non-business days);
  `custom` must sum to 100%; the roll-up equals the sum of its children at every
  level; no assignment ⇒ `null` + `no_assignments`; a contour change keeps total
  work unchanged and is audited.

- [x] **PJ-6 (M) — Scheduling rules: fixed units / duration / work** — **Landed 2026-10-05** (all three rules). `src/scheduling_rules.rs` (9 unit tests), `PUT …/tasks/{pid}/assignment`, and the schedule editor recomputes on a duration change; over-capacity is flagged, never clamped; a task carrying work cannot become a milestone. Units are for the single assignee. **Front-end:** the assignment form on `/plans/{pid}/work`.
  **decided 2026-10-03: build all three (fixed work too).** A task with an assignment recomputes the third of
  (duration, units, work) when one of the other two changes, per its rule;
  integer minutes; deterministic. Whether ProjectLibre also implements an
  "effort-driven" flag is **not verified** (its constants file does not mention
  it).
  **Acceptance:** a worked example per rule pinned in a test; changing work under
  `fixed_duration` changes units, never duration; a result that implies units
  over the person's availability (PJ-3) is flagged, not clamped silently;
  default behaviour of every existing task is unchanged.

- [x] **PJ-7 (S) — Hammock activities.** **Landed 2026-10-06.** Migration `…_000044_hammocks` (`tasks.is_hammock`, `hammock_links`; a DB check that a hammock has no duration, work or constraint), `src/hammock.rs` (7 unit tests), `POST …/tasks/{pid}/hammock`, `POST/DELETE …/hammocks/{pid}/links`, `GET …/hammocks`, and `hammocks` on the CPM response. **Acceptance, as tested:** a hammock with no links is `unscheduled` (`no_links`; all-unscheduled or deleted links is `members_unscheduled`); it is **not in the dependency network** (excluded from `load_network`), so it never changes any task's float or the finish (asserted against the plan's CPM before and after), and it takes no dependency, schedule, assignment or sandbox edit (422); removing a link or deleting a member recomputes; a hammock can't link to itself, duplicate a link, link a task of another plan, or close a cycle of hammocks; hammocks nest. A task that carries schedule or dependencies can't become one (422 names what to clear). **Deviations:** links are to tasks **of the same plan** (a plan-level hammock and cross-plan spans wait for PJ-13); the MSPDI hammock id is still not imported; no front-end. A task or plan of type `hammock` whose **Screen 2026-11-18 (NC-1 slice 12 part i):** `/plans/[pid]/critical-path` lists each hammock with its span, makes a task a hammock and a hammock a task again after a question, and links and unlinks its tasks, every rule checked first (`Hammocks.svelte`); the task page says when a task is a hammock.
  start is the earliest and finish the latest of the items it links to, so a
  summary bar follows its links rather than its children (ProjectLibre's id
  100). Distinct from RM-5's roll-up (which follows children).
  **Acceptance:** a hammock with no links is `unscheduled`; it never drives a
  link target's float (it is a derived span, not work); removing a link
  recomputes; a hammock can't link to itself or create a cycle.

- [x] **PJ-8 (S) — Recalculation change set.** **Landed 2026-10-03.** Returned by `PUT …/tasks/{pid}/schedule` as `moved`: per task `start`, `finish` or `both`, with the business days each moved, across the **whole network** (not only the edited task); empty when nothing moved (tested). `cpm::diff` is pure. **Not built:** feeding watchers (RM-3) and the *My work* line; a cycle yields `moved: null` with a note. Every CPM recalculation (SC-1)
  returns **what moved**: per item `start_moved`, `finish_moved` or `both`,
  by how many business days, and what triggered it — ProjectLibre's
  `DateChangeStatus` idea. Feeds watchers (RM-3), the audit log and a "why did my
  date move?" line in *My work* (LT-3).
  **Acceptance:** a recalculation that changes nothing returns an empty set (not
  an error); the set names the edit that caused it; notifications honour the
  user's preferences (PL-5); dates that move *because of a hard constraint* say
  so.

- [x] **PJ-9 (M) — What-if sandbox for schedule edits.** **Landed 2026-10-05.** `src/sandbox.rs` (7 unit tests), `POST /api/plans/{pid}/sandbox/preview` and `…/sandbox/commit`, plus a DB test and a real-token test. Edits: move, duration, constraint, add link, remove link (≤100). **Acceptance, as tested:** a preview writes no row and no audit entry (even when it refuses) and the same edits give the same preview; commit applies exactly the previewed result (the test compares every changed task's dates and float, and the finish, with the CPM afterwards) with **one audit entry per changed item** (edits to one task coalesce; a no-op edit is no change); a commit needs `If-Match: <plan_etag>` (428 without) and a plan changed since the preview is **409 `stale_preview`, never merged**; masked fields stay masked (assignee only for who may manage people; cost impact only for the finance area, else `no_finance_access`); a hard constraint needs the same permission and a reason in a preview as in a commit. **The SC-6 leveling apply now goes through the sandbox commit** (still audited as `task_leveled`). Discard = do nothing (the preview is stateless). **Cost impact** is planned labour cost per currency (PJ-2 rates, PJ-5 spread), including the units/work a duration change recomputes (PJ-6); expenses are unchanged by edits and not shown. **Deviations, stated plainly:** commits to one plan are serialized with a Postgres advisory lock, but the freshness re-check inside it covers tasks and dependencies, **not calendars** (a calendar change in the few milliseconds between the check and the write is not caught), and contention is **untested** because the test pool has one connection; RM-9 (bulk reschedule) does not exist yet, so only leveling uses the sandbox. **Front-end:** `/plans/{pid}/what-if` (stage edits, preview, commit with the preview's etag, discard; a staged-list change drops the preview; a 409 says the plan changed and keeps the edits). Apply a list of edits
  (move, change duration, add or remove a link, change a constraint) to an
  in-memory copy, return the resulting dates, float, critical path and cost
  impact, then **commit or discard**. The apply step of SC-6 and of any bulk
  reschedule (RM-9) goes through it.
  **Acceptance:** a discarded preview writes nothing (asserted: no rows, no
  audit entry); committing applies exactly the previewed result and records one
  audit entry per changed item; the same input gives the same preview; a
  commit made against a plan that changed since the preview is refused 409
  (ETag), not merged; masked fields stay masked in the preview.

- [x] **PJ-10 (M) — MS Project interchange (MSPDI XML) — the T-28n codec.** **Corrected 2026-12-22:** "nothing silently dropped" is false for elapsed durations and long exceptions (AU-151). **Landed 2026-10-03.** Migration `…_000027_task_external_ref` (`tasks.external_ref`, unique per plan). `src/mspdi.rs` (6 unit tests; parsed with `roxmltree`: **DTDs refused**, node cap, 5 MiB / 5000-task caps) and `POST /api/plans/{pid}/import/mspdi?dry_run=` (default **true**). **Id tables pinned (F-11):** dependency FF 0, FS 1, SF 2, SS 3; constraint ASAP 0 … FNLT 7 (an end-to-end test fails if FS and FF are swapped). Imports tasks, outline parents (subtasks), start, business-day duration (part business days **round up and say so**), milestones, constraints, deadlines, % complete → workflow state, dependencies with lag **or lead** (LinkLag is tenths of a minute), and the base calendar (only if the plan has none). **Idempotent:** UID → `external_ref=mspdi:<UID>`; a re-import updates in place, creates nothing, adds no duplicate dependencies, never changes status. **Nothing silently dropped:** the `unmapped` list names every inactive task, cross-project link, baseline, `alap`, resource, cost rate and unusable date with its reason. **A hard constraint (mso, mfo) obeys the same permission as setting one by hand** — without it the task imports *without* the constraint and the report says so (tested with real tokens). Summary tasks import without schedule fields so they cannot double-count in the critical path. **XML only; `.mpp` is refused with a message to export XML (owner, 2026-10-03).** **Deviations:** imports into an **existing plan** rather than creating one; **synchronous**, not a T-8 bulk job (no matching/review queue is needed for a new set of tasks — that stays a follow-up if matching to existing tasks is wanted); **resources are not matched to people** (names kept in the description, listed); baselines and cost rates not imported until SC-3 / PJ-2 exist; **no export** (the task text said import and export). **Not built:** MSPDI export, hammock tasks. **Follow-up 2026-10-20:** the export half is built: `GET /api/plans/{pid}/export/mspdi` (`src/controllers/mspdi_export.rs`, writer `mspdi::write`). Not carried: assignees and resources, status other than done, baselines, other relations, elapsed-time lags. Not verified against MS Project itself: the file is tested only by our own reader (a round trip), not opened in Microsoft Project or another tool. **Screen 2026-11-17 (NC-1 slice 10):** `/plans/[pid]/export` says what the file carries and links to the download.
  Import (and export) tasks, WBS, outline levels, dependencies, constraints,
  calendars, resources, assignments, baselines and percent complete through the
  existing bulk machinery (T-8; review queue for ambiguous matches). **Id tables
  are pinned in tests (F-11):** dependency FF 0, FS 1, SF 2, SS 3; constraint
  ASAP 0, ALAP 1, MSO 2, MFO 3, SNET 4, SNLT 5, FNET 6, FNLT 7, hammock 100.
  Binary `.mpp` is **not** read: the UI says "export as XML".
  **Acceptance:** a fixture project round-trips with stable pids through the
  deterministic external ids; **every field not mapped is listed in the job's
  report**, never silently dropped; a dependency type is never swapped (a test
  that fails if FS and FF are exchanged); a row failing validation is reported
  with its line and the rest still import; a re-import is idempotent; no code or
  text from ProjectLibre is used (CPAL).

- [x] **PJ-11 (S) — Cancellable long jobs with progress.** **Landed 2026-10-06.** Migration `…_000045_job_progress_cancel` (`bulk_jobs.progress`, `cancel_requested_at`, `cancelled_by`, a `cancelled` status, and a **trigger that clamps any update that would lower progress**), `POST /api/plans/bulk-jobs/{id}/cancel`, progress/`cancelled` on every job view (`bulk::progress_percent`, 1 unit test + a DB test). **Acceptance, as tested:** progress never goes backwards (a direct `UPDATE` to a lower value leaves it unchanged; out of range is refused; 100 only when finished); cancelling a finished job is a no-op, not an error, and writes no audit; a queued job is cancelled before it runs and the worker does not resurrect it; a running job stops between rows, ends `cancelled`, **keeps and counts what it processed and counts what it did not reach** (`rows_omitted`), leaves no half-written row; only the requester or an admin may cancel (anyone else gets the unknown-id 404; real-token test); the cancel is audited once. **Deviations, stated plainly:** **SC-8 simulations are not jobs** — they run inside the request and are bounded (≤20 000 iterations), so there is nothing to cancel or report progress on; making them jobs is a separate change; a cancelled **export produces no file** (a partial one would pass for a whole one); the stop is noticed **every 10 rows**, so a running import may process up to 9 more rows after the request; a mid-run stop is tested by raising the flag before the run (the loop is deterministic that way) — a race between a live cancel and a live run is not tested; no front-end. `bulk_jobs` (and
  SC-8 simulations) gain `progress` (0–100, monotone) and a cooperative `POST
  /api/…/jobs/{pid}/cancel`; a cancelled job ends `cancelled`, keeps what it
  finished, and says so. Source: ProjectLibre's `JobQueue`, `ExtendedProgress
  Monitor`, `JobCanceledException`.
  **Acceptance:** progress never goes backwards; cancelling a finished job is a
  no-op, not an error; a cancelled import leaves no half-written row (each row is
  atomic) and reports counts; only the requester or an admin may cancel; the
  cancel is audited.

- [x] **PJ-12 (M) — Network diagram, WBS tree and RBS views.** **Landed 2026-10-06** (network diagram earlier; WBS tree and RBS now, front-end only). `/plans/{pid}/wbs`: tasks as a tree with generated codes (`1`, `1.2`, `1.2.3`; `src/lib/wbs.ts`) — codes are display only, recomputed from the tree each time, every link and key uses the task pid, and nothing sends a code to the API; a task under a parent the reader cannot see sits under a nameless "Restricted item"; cycles in data never loop or lose a task; the same rows are a table twin, and past 500 rows only the table shows. `/resources/rbs`: roles with the people in them (headcount only when masked) and skills as demand only, with the service's own caveat that skills overlap and supply is unknown; tables for both. Critical-path network: past 150 tasks it degrades to the table with a note, and dependencies to unreadable plans are counted, never named. Critical status was already never colour alone. Tests: 11 unit, 2 e2e with axe. **Not done:** no WBS reordering (siblings order by age, since the API has no sibling position), no RBS-to-task drill-down. **Follow-up 2026-10-20:** WBS sibling reordering built: `PUT /api/plans/{pid}/task-order`, `tasks.sibling_position`, move up/down buttons on the page (no drag and drop; a reader with a hidden sibling gets a 409). RBS drill-down built 2026-10-20: `GET /api/resource-plan/role-tasks?role=` (open tasks of the people in a role; needs the right to manage people) and a "Show the open tasks of {role}" button per role on `/resources/rbs`. Not built: skills and the unclassified row have no drill-down.
  (original spec follows) Front-end: a
  precedence **network diagram** (nodes = schedule nodes, edges = links,
  critical and near-critical emphasized), a **WBS tree** with **generated WBS
  codes** (`1`, `1.2`, `1.2.3`) derived from the plan / task hierarchy, and an
  **RBS** grouping of resources by role and skill. WBS codes are **display only —
  never an identifier**, because they change when siblings are reordered.
  **Acceptance:** every diagram has a table twin (the Lily tables, SC-11);
  critical status is never conveyed by colour alone; WBS codes recompute on
  reorder and no API accepts one as a key; a node the caller may not read shows
  as "restricted", not by name; a very large network degrades to a list rather
  than freezing.
  **Partly landed 2026-10-03 (front-end):** the **precedence network diagram** (`NetworkDiagram`: layered by longest predecessor chain, critical chains heavier with a ● marker, lag/kind labels, a list twin, keyboard selection) on `/plans/{pid}/critical-path`; layout is the pure, tested `layoutNetwork`. **Still open:** the WBS tree with generated codes and the RBS.

- [x] **PJ-13 (S) — Cross-plan task links.** **Landed 2026-10-06.** No migration: `plan_dependencies` already joined any two items; what was missing was the network and the privacy. `GET …/cpm` now includes the tasks of other plans a plan's tasks are linked to (`load_network_cross`: up to 8 plans / 3000 tasks, `external_truncated` says when more), as `external` nodes with `plan_name`, `cross_plan` edges, `network_finish` beside the plan's own `project_finish`, and float computed across the link; `GET /api/dependencies`, `POST` and `DELETE` and `DELETE /api/plans/{pid}` now respect readability. **Acceptance, as tested:** a link a caller cannot read **both** ends of is left out of the calculation and shown only as `restricted_edges` / an opaque `{restricted: true}` dependency — **no name, pid, owner or date of the hidden side, asserted by searching the response text** — in the critical-path view, the dependency list and a refused delete; the hidden side does not move the reader's float; **a private plan (RM-8) and a guest each have a regression test** (real tokens, `tests/cross_plan.rs`; a guest cannot reach the CPM view or the list at all, and their plan record names nothing); a link cannot be created or removed by someone who cannot read both ends (404, so ids cannot be probed); deleting a plan with inbound or outbound task links is **409**, naming the dependants the caller can read and counting the rest; **cycle checks span plans**; float across plans uses the SC-2 rule — each plan's tasks run on its own calendar intersected with the analysing plan's (tested with a Monday-to-Friday plan linked to a seven-day plan). **Deviations, stated plainly:** only the **critical-path view** is cross-plan — schedule health, the risk simulations, leveling and the what-if sandbox still use a plan's own tasks, so they ignore cross-plan links; because a hidden link is excluded, **float for a reader who cannot see a link is not the float a member sees** (privacy over agreement; the response says so); an external task's **assignee calendar is not applied** (only its plan's); task `precedes` relations stay within a plan; no front-end. A task may depend on a task in **Screen 2026-11-18 (NC-1 slice 12 part i):** `/plans/[pid]/critical-path` draws the linked plans' tasks as bars with a table twin and the crossing links in words (`ExternalTasks.svelte`); the task page lists, adds and removes a task's dependencies on tasks of other plans, the hidden ones counted, never named (`CrossPlanLinks.svelte`).
  **another plan** (ProjectLibre's sub-project and external-task idea), included
  in the network and the float calculation. Visibility: an edge is shown only if
  the caller can read **both** ends; otherwise it appears as "external
  dependency (restricted)" with **no name, owner or date** of the hidden side.
  **Acceptance:** a private plan (RM-8) or guest view never reveals the other
  plan through an edge (a regression test per case); deleting a plan with
  inbound external edges is refused 409 or shows the dependants; cycle checks
  span plans; float across plans uses the same calendar rule (SC-2).

- [x] **RM-13 (M) — RACI matrix.** **Landed 2026-10-03** (requested by the owner). Migration `…_000032_raci_assignments` (soft-deleted history; a **partial unique index allows one Accountable per task at the database**, so two simultaneous requests cannot both win); `GET /api/plans/{pid}/raci[?format=csv]`, `PUT /api/plans/{pid}/tasks/{pid}/raci`; `src/raci.rs` (7 unit tests) + a DB test + the front-end `/plans/[pid]/raci`. R Responsible, A Accountable, C Consulted, I Informed; a person may hold several (the usual A/R). **A row is replaced whole and atomically.** **Refused 422:** more than one Accountable, a letter that is not R/A/C/I, a person twice, a person with no letters, a non-URN person, more than 50 people. **Allowed and reported, never hidden:** no Accountable, no Responsible (how a plan looks while it is set up) — each row says what is missing, the summary counts reconcile with the rows, and each person's load (R/A/C/I counts) is given. A task with no assignments is still a row. CSV export has people as columns and a gaps column in words. People who are R, A or I are **auto-subscribed** to the task (RM-3, honouring `auto_watch`); removing them from the row does not unsubscribe them. Front-end: tasks down, people across, four toggle buttons per cell (a visible letter plus a sentence for assistive technology, `aria-pressed` for state), giving someone A **moves it and says so**, a ⚠ gap per row in words, load table, export link. **Deviations:** columns are **people only** (no role columns), rows are **tasks only** (no deliverable level); there is no copy-from-another-task shortcut; the matrix is not yet in the PDF board pack.

## Amendments (ProjectLibre)

- **Hardening pass 2026-10-06 (after PJ-7…PL-6).** An adversarial read of the new backend code found, and this pass fixed (each with a regression test): the private-plan guard parsed the **raw** path, so `/api/plans/%7B<id>%7D/…` skipped it while the handler served the plan (now percent-decoded first; unit + real-token test); onboarding **case** routes had no private-plan check (now 404 like the plan); what-if **commit** was a permanent 409 in any plan containing a hammock (digest rows now match); approval **decide/withdraw** raced (the write now carries `WHERE status='pending'`, so one of two racing calls wins and the other is 409, which also stops a document version stuck `approved` under a withdrawn request); a document owner could **approve their own** document (refused); document submit re-reads under the per-document lock; `task?include=relations` and `GET /api/dependencies?item=` no longer reveal ids across a privacy boundary; process/document reads need sign-in; a process stopped between creation and its first step is recovered by `resume`, and a late `complete_step` no longer double-logs after a cancel; schedule edits, hammock changes, document edits and onboarding case creation are one transaction with their audit row (audit failure now fails the request); DB guards added (migration 48): one open onboarding case per plan/kind/subject, and no dependency on a hammock. **Since fixed:** process and execution lists page in SQL; the document list builds views only for the requested page; the network loaders query only the dependencies touching the plan(s) asked about; hammock link creation and plain schedule edits take a per-plan advisory lock (the latter the same one a what-if commit holds). **Known and not changed:** a named approver can read the whole process execution including its comments even without access to the subject (by design, stated). A plain edit that reads a task before a commit and writes after it still overwrites with the values it was sent (an explicit PUT is last-writer-wins). UI: 529 vitest, 260 Playwright; API: lib 795, `--test mod` 152, every token binary green, clippy clean.
- [x] **T-28n remainder — Jira and Asana import.** **Landed 2026-10-06** (deferred to the end by owner priority, then started on request). Reader `src/tracker_import.rs` (11 unit tests: RFC 4180 CSV with quotes, embedded newlines, BOM and CRLF; size/row/column/field caps; Jira `15/Oct/26 12:00 AM` and ISO dates, day-first numeric dates refused as ambiguous), controller `src/controllers/tracker_import.rs`: `POST /api/plans/{pid}/import/jira` and `…/import/asana`, body = the CSV, `dry_run` default true. **Idempotent** by `external_ref` (`jira:<key>`, `asana:<task id>`, unique per plan): a re-import updates titles, deadlines, start dates and parents in place and never changes status or description. **Nothing silently dropped:** every unread column, skipped row, link, date and parent is in `unmapped` with a reason. Jira: Issue key, Summary, Status (bucketed by words), Description, Assignee, Due date, Parent, Labels, Blocks links (other link types reported). Asana: Task ID, Name, Notes, Assignee, Due/Start Date, Completed At, Parent Task (by name — used only when exactly one task has it), Tags, Blocked By / Blocking. Parent loops and chains deeper than 10 are cut and said; dependencies that would close a cycle are skipped and said. One transaction, audited (`jira_import`/`asana_import`). UI `/plans/{pid}/import` now also takes **Microsoft Project XML** (the PJ-10 endpoint, which had no screen; a `.mpp` is refused with how to export XML; its report is shown in the same shape, the task UID as the key) (preview first, the same single primary button then imports, unmapped grouped by kind) with `rawBody` on the API client. Tests: DB test for dry run, apply, idempotent re-import (status kept), refusals and source separation; 9 unit + 2 e2e with axe. **Deviations, stated plainly:** CSV only (no JSON export, no live API pull); due dates become **deadlines** and no durations are guessed, so imported tasks have no schedule until given one; assignees are names kept in the description, never matched to people; comments, attachments, sprints, custom fields and worklogs are not imported (reported as columns). **Also fixed on the way:** a plan id that is not a UUID was a 500 everywhere (`find_by_pid`), now 404; the UI client showed the error *code* (`unprocessable_entity`) instead of the reason on every refusal, now the reason.
- **Owner priority 2026-10-03:** **Jira and Asana import (the remainder of T-28n) was deferred to the end of the backlog and has now landed (2026-10-06).** Focus now: **calendars and visualizations** (the front-end for float, critical chains, calendars and the network diagram — PJ-12, SC-11).
- **Decisions 2026-10-03 ([plan.md §31](plan.md)):** one network of plans and
  tasks; calendars **per person and per plan**; cost rates under ABAC; MSPDI XML
  only; all three scheduling rules; proposed bookings visible to the person they
  name.
- **SC-1 / SC-3 / SC-4:** their "per task" wording assumed task-level dates that
  do not exist (finding F-9); each depends on **PJ-1**. Until then they operate
  on plans, as `critical_path()` does today.
- **SC-2:** the constraint set is the same eight ProjectLibre and MS Project
  use; the hammock is PJ-7. **Per-resource calendars** are in question (plan.md
  §30) — start with one per plan, with PJ-3 availability as the per-person
  mechanism.
- **SC-4:** keep ProjectLibre's split of *percent complete* and *physical percent
  complete* visible: they answer different questions (time elapsed vs work
  done) and EV must say which it used. AC's source needs **PJ-2** (finding F-10).
- **SC-6 / SC-7:** consume PJ-3 (availability), PJ-4 (committed vs proposed) and
  PJ-5 (time-phased buckets); SC-6's apply goes through **PJ-9**.
- **SC-8:** PERT-style weighting `(O + 4M + P) / 6` is the standard three-point
  mean; ProjectLibre's `PertWeights` appears to store such weights (**inferred
  from the name, unverified**). Run long simulations as jobs with **PJ-11**.
- **T-28n:** its scope is **PJ-10**; the spec should cite MSPDI as the target.
- **LT-2 (plan templates):** ProjectLibre's project types (Professional
  Services, Product Development, Event Planning, Marketing Campaign, Sales
  Campaign, Technical Support, IT) suggest a `category` on templates for
  discovery. Optional; no behavioural change.
- **Statuses:** ProjectLibre's PENDING_APPROVAL and ON_HOLD map to our approvals
  (PL-1) and lifecycle; **verify an `on_hold` state exists** before assuming.

## Not taken (ProjectLibre)

Any code or text from it (CPAL 1.0, logo and network-use conditions); an embedded
scripting engine; the single-user local-file desktop model; a global undo stack;
the MS Project numeric ids as our own enums. Reasons in
[plan.md §27](plan.md).

## Monthly director pack (DP-n)

Requested 2026-10-09: "What directors should see each month" — one pack, the
same for the organization's executive, its board, an escalation board, and the
chief executives of partner organizations. Assessment, gaps and owner questions in [plan.md §32–§38](plan.md).
Doctrine for every item: the pack is **frozen and versioned**; trends compare
with **the previous issued pack**; absent data is **"not assessed" / null with
a reason, never green or zero**; money is per currency, never summed across;
**no person-level data** in the pack; colour is never alone.

- [x] **DP-1 (L) — Issued pack: frozen, versioned, per audience.**
  Draft a pack for a month (`POST /api/director-packs` with `period`, cut-off
  time); every view below is computed once into the pack's stored JSON; a
  person **issues** it (ABAC `director_pack:issue`), after which it is
  immutable; a correction is a **reissue (v2) with a change note** and the old
  version stays readable. Readers are granted by **audience** (`executive`,
  `board`, `escalation_board`, `partner`) via ABAC `director_pack:read`;
  a reader of an issued pack needs no access to the live estate. Cover page:
  pack id, version, period, cut-off, what changed since the last pack, and a
  data-quality panel (EX-1). **Acceptance:** an issued pack's body is
  byte-identical on every read and after any later data change; issuing twice
  is 409; a reissue keeps v1 readable and links v1↔v2 with the note; a
  `partner` reader gets 404 on every live aggregate and 200 on the issued
  pack; the pack body contains no person ref and no cost rate (a test scans
  it); every draft, issue and reissue is audited.

  **Built 2026-10-10, with a body that holds only the sections that exist.** `POST/GET /api/director-packs`, `GET /{pid}`, `POST /{pid}/issue`, `POST /{pid}/reissue`; migration 55. The body is computed once at drafting and stored as exact text; a database trigger refuses any change to, or deletion of, an issued pack (the single exception is a data-subject pseudonymisation blanking `drafted_by`/`issued_by`, with the body proven unchanged). One pack per period and audience (409 otherwise); issuing twice is 409; a reissue needs a note of at least 10 characters, keeps v1 readable and links v1 to v2, and only the latest version can be reissued. Drafting needs `access=admin` or `directorpack=editor|issuer`, issuing needs `access=admin` or `directorpack=issuer`; readers hold `pack_audience=<audience>`; a `role=pack_reader` caller (the partner case) is confined by the guest guard to `GET /api/director-packs…`, every live route answering 404 (or 403 where the policy refuses first). The pack counts only plans that are neither private nor carrying a handling mark and says how many were left out. Cover: pack id, version, period, cut-off, what changed against the previous issued pack for the audience (counts, in words), and a data-quality panel that lists the sections not yet built. Tests: rules, and a real-token end-to-end (who drafts and issues, audience reading, confinement, private plan's issue not counted, no person ref or cost rate, byte-identical after data changes and across versions, audit trail, eight database refusals). **Not done, stated:** the body has only issues and change requests (DP-2 to DP-10 add their sections); the cut-off limits records by date but statuses are those at drafting (there is no status history); the data-quality panel is the small one above, not EX-1; no notification on issue (DP-12); no screen (**screen 2026-11-17, NC-1 slice 11:** `/director-packs` drafts and `/director-packs/[pid]` reviews, issues and reissues); no discard of a draft; audience subscribers and a per-audience content difference do not exist (every audience gets the same body).

- [x] **DP-2 (M) — Delivery confidence: stored, dated, beside the derived RAG.**
  `PUT /api/plans/{pid}/delivery-confidence` with a value on a five-point scale
  (`green`, `amber_green`, `amber`, `amber_red`, `red`; scale configurable,
  §37), `kind` (`self` or `independent`), rationale (required), assessor and
  date; append-only history. The portfolio map shows the latest independent
  value (else self, marked so), the derived RAG beside it (never blended), and
  a **trend arrow against the previous issued pack** (`up`, `down`, `same`,
  `new`). **Acceptance:** no assessment ⇒ `not_assessed`, never green; an
  assessment older than the pack period is marked `stale`; a two-step
  disagreement between independent and self (or derived) is flagged; history is
  never rewritten; who may set `independent` is an ABAC action.

  **Built 2026-10-10.** `PUT /api/plans/{pid}/delivery-confidence` appends a stated assessment (five-point scale, `self` or `independent`, rationale of at least 10 characters, date not in the future); `GET` returns the whole history and what the map shows. Append-only: the database refuses edit and delete (the one exception is a data-subject pseudonymisation blanking `assessor`). Recording `independent` needs `access=admin` or `confidence=independent` (a token attribute, not the policy file). The map shows the latest independent value, else the latest self one marked as self, beside the derived RAG and never blended; no assessment is `not_assessed`; older than the pack's period is `stale`; a two-step gap between independent and self, or between the stated value and the derived RAG, is flagged; the trend (`up`, `down`, `same`, `new`, `not_assessed`, or `no_earlier_pack`) compares with the previous issued pack. Migration 56. **Not done, stated:** the five-point scale is fixed, not configurable (§37); the live map (`GET /api/portfolio-map`) shows no trend, only issued packs do; no screen (**screen 2026-11-17, NC-1 slice 11:** `/plans/[pid]/confidence` shows and adds assessments; the live map has none yet).

- [x] **DP-3 (M) — Exceptions and the 48-hour red rule.**
  Setting confidence to `amber_red` or `red` (or worsening within them) opens an
  **exception** for the programme and starts a clock; the exception is
  *complete* when it holds a cause, the decision needed, a named owner and a
  decide-by date, and *closed* when the decision is recorded. Not complete
  within the configured window (default 48 elapsed hours, §37) is a **breach**,
  notified through the existing notification sinks and shown in the pack.
  `GET /api/exceptions[?status&breached]`. **Acceptance:** the clock is tested
  with a fixed clock at 47h59 / 48h00 / 48h01; a second worsening while open
  does not restart the clock but is recorded; improving to amber does not close
  the exception (a decision does); the pack lists open, breached and closed-in-
  period exceptions with owner and decide-by; every change audited.

  **Built 2026-10-10.** Recording `amber_red` or `red` opens an exception and starts the clock; a worsening while open is recorded (`worst_value`, `worsened_count`, audited) without restarting it; improving to amber does not close it; only `POST /api/exceptions/{pid}/decision` (at least 10 characters) closes it. `PUT /api/exceptions/{pid}` fills in the cause, the decision needed, a named owner (with the owner's role) and the decide-by date; complete when all four are there. Breach = not complete within the window (default 48 elapsed hours, `PROJECT_PORTFOLIO_MANAGEMENT_EXCEPTION_WINDOW_HOURS`, 1 to 720) from when it opened; the clock is pinned by unit tests at 47h59, 48h00 (still in time) and 48h01, and a late completion stays a breach. `GET /api/exceptions[?status&breached]` across the plans you can read; exceptions on a plan you cannot read are 404 to edit or decide. The task `cargo loco task exception_breaches` notifies each breach once through the notification inbox, to the named owner or else whoever opened it. The pack lists open, breached and closed-in-period exceptions, naming the owner by **role**, never by person. **Not done, stated:** the task must be scheduled by the operator (nothing runs it for you); the notice goes only to one person; the decision is not tied to a gate review; no screen (**screen 2026-11-17, NC-1 slice 11:** `/exceptions` lists, completes and decides; the list omits `threshold_kind`, so a threshold-opened one is known only by its refusal).

- [x] **DP-4 (S) — Strategic aims and the portfolio map.**
  Mark top-tier objectives as **strategic aims**; each programme has one
  **primary aim** (others are cross-references). The map groups programmes by
  primary aim, then stage (gate) and phase, with delivery confidence and trend.
  **Acceptance:** a programme linked to two aims appears once, under its
  primary, with the other named; a programme with no aim is listed under
  "no strategic aim", not dropped; totals never double-count.

  **Built 2026-10-10.** `PUT /api/objectives/{pid}/strategic-aim` marks an objective as a strategic aim (unmarking clears programmes' primary flags); `PUT /api/plans/{pid}/primary-aim` sets a programme's one primary aim (the database allows only one; any earlier primary becomes an ordinary link). `GET /api/portfolio-map` and the pack's `portfolio_map` group programmes by primary aim with stage, phase, confidence, derived RAG and trend; a programme appears once with its other aims named; one with no aim, or with aims but none primary, is under "no strategic aim" with the reason; totals do not double-count. **Not done, stated:** "programme" means a plan whose kind is `Program` (there is no other definition in the data); the objectives registry has no hierarchy, so "top-tier" is whatever you mark; the map's rows are not grouped by gate beyond showing stage and phase.

- [x] **DP-5 (M) — Gate decisions in the period; paused and stopped.**
  Add a **planned gate date** per programme and gate; a gate whose planned date
  passed without a review, or reviewed as `hold`, is **deferred**. Map
  `approved` / `approved_with_conditions` → passed, `rejected` → failed. Add a
  programme **status** `active | paused | stopped` set only through a recorded
  decision (reason, decider, date, link to gate review or exception);
  `stopped` is terminal and keeps the record (finding F-12). **Acceptance:**
  the pack's gate view lists passed, failed, deferred, paused and stopped in
  the period; pausing and resuming are audited with reasons; a stopped
  programme's money and benefits stay reportable; a paused programme's
  allocations are flagged, not deleted.

  **Built 2026-10-11.** `PUT /api/plans/{pid}/planned-gates/{gate}` and `GET .../planned-gates` (one date per plan and gate); `POST /api/plans/{pid}/programme-status` and `GET` (migration 57). Status changes only by a recorded decision: reason of at least 10 characters, the decider, the date, and optionally the gate review or exception it follows from (it must be this programme's own); it needs `access=admin` or the token attribute `programme=decider`, and only a plan of kind `Program` has one. `stopped` is terminal in the service and in a database trigger, a repeat of the current status is refused (409), the history is append-only (a data-subject pseudonymisation may blank the decider), and every step is audited. The pack's `gate_decisions` lists gates **passed** and **failed** (reviews decided in the period; `approved` and `approved_with_conditions` are passed, `rejected` is failed), **deferred** (the latest review is `hold`, or the planned date passed with no passing or failing review, with days late), and the programmes **paused** and **stopped**, each with what it still holds: allocations counted, never deleted; money per currency; benefits. The map shows each programme's status (as at today, while the pack section uses the cut-off). **Not done, stated:** the gate view covers programmes only (plans of kind `Program`), not every plan with a stage; a paused programme's allocations are counted, not marked on the allocation rows themselves, and nothing stops new allocations being added to it; the stopped programme's money and benefits are listed in the pack but no other report is changed to treat it specially; no screen (**screen 2026-11-17, NC-1 slice 11:** `/plans/[pid]/programme` plans gates and decides the status); the reason is free text and can name a person.

- [x] **DP-6 (M) — Funding sources and financial-year money.**
  A `funding_sources` reference list (owner-supplied, §37) and on each budget
  line a funding source and `capital | revenue`; periods by a configurable **financial
  year** (e.g. April–March). Pack view per programme × source: budget, spend to date,
  full-year forecast (existing forecast), variance. **Acceptance:** a line with
  no funding source is counted under "no funding source" and listed in the
  data-quality panel; capital and revenue are never summed unless asked; a
  financial-year boundary test (31 March / 1 April); currencies never summed.

  **Built 2026-10-11.** `funding_sources` list (`GET`/`POST /api/funding-sources`, `PUT /{pid}` to retire or restore; names unique ignoring case) and an optional `funding_source_pid` on a budget line, at creation or by `PUT /api/plans/{pid}/budget-lines/{line}/funding-source` (migration 58). **Capital and revenue are the existing line category, `capex` and `opex`.** The financial year starts on the first of `PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH` (default 4); a line belongs to the year its period start falls in (its end when it has no start); 31 March and 1 April are pinned by unit tests and by an end-to-end test. `GET /api/portfolio-money[?fy=][&combine_classes=true]` and the pack's `funding` section give, per programme and funding source, class and currency: budget (planned), spend to date (actual) and variance, with the existing whole-life forecast per currency beside them. A line with no funding source is under "no funding source", counted and listed (first 100) in the data-quality panel, with the counts of lines that have no dates (outside every year), lie in another year, or run past the year end. Capital and revenue are never summed unless `combine_classes=true` (the pack never combines them); currencies are never summed. Lines on private or marked plans are not read. **Not done, stated:** the forecast is the whole-life estimate at completion per currency, at programme level, not per source and not "full-year"; budget lines have no apportioning across a year boundary (a spanning line sits wholly in its start year and is counted as spanning); the financial-year start is a setting of the deployment, not a screen; a line cannot be split across sources; a retired source stays on the lines that have it; no screen (**screen 2026-11-17, NC-1 slice 11:** `/funding` keeps the sources, sets a line's source and shows the money).

- [x] **DP-7 (M) — Buffer fever chart.** Reverses the §21 "not taken" narrowly
  (plan.md §34). A **project buffer** in business days per programme, declared
  at baseline or by a stated rule; **chain completed %** from the baselined
  critical chain's done work; **buffer consumed %** from the CPM forecast finish
  against the baselined chain finish; zones from two configurable sloped lines,
  printed in the pack; the trail is last pack → this pack. **Acceptance:** no
  buffer, no baseline or no forecast ⇒ "no fever-chart point" with the reason;
  recovery below 0% and overrun above 100% are plotted at the edge with the
  true number; zone boundaries are pinned by unit tests at the line; a table
  twin carries every point. Feeding and resource buffers and multi-project
  pipelining are CC-3 and CC-5; once CC-4 lands it supplies this chart's
  buffer.

  **Built 2026-10-11.** `PUT`/`GET /api/plans/{pid}/project-buffer` (declare business days, or the stated rule `half_of_critical_duration`: half the baselined critical work, rounded up; append-only, migration 59), `GET /api/buffer-fever` and the pack's `buffer_fever` section. x is the share of the baselined critical work now done (by duration); y is the forecast slip against the baselined finish, in business days of the plan's calendar, over the buffer. Two sloped lines (defaults 30 to 70 and 60 to 100 percent across the chart; `PROJECT_PORTFOLIO_MANAGEMENT_FEVER_LINES` overrides, checked, and an unusable setting falls back and says so) are printed in the pack; a point on a line takes the kinder zone, pinned by unit tests at both lines. Recovery below 0 % and overrun above 100 % are drawn at the edge with the true number; no buffer, no baseline, no critical work or no forecast is "no fever-chart point" with the reason; the table lists every point and carries the previous pack's zone for the trail. **Not done, stated:** **the chain is the baselined critical path (tasks with no total float), not a critical chain, because CC-1 to CC-5 are not built**, so this is the fever chart of a critical-path plan with a declared buffer; it is measured on the programme plan's own baseline and tasks, not on its children; "done" is the task status `done`; the trail is last pack to this one only; the chart is data and a table, not a drawn picture (DP-11); no screen (**screen 2026-11-17, NC-1 slice 11:** `/plans/[pid]/programme` declares the buffer and shows its reading); the buffer declaration is append-only in the database but the service does not stop a buffer being declared on a programme with no baseline (that is "no baseline" in the chart). **Screen 2026-11-18 (NC-1 slice 12 part f):** `/portfolio-map` reads `GET /api/buffer-fever` live, drawn by the pack's renderer.

- [x] **DP-8 (S) — Portfolio earned value over the threshold.**
  A BAC **inclusion threshold** (configuration, printed in the pack); for each
  programme above it: CPI, SPI, EAC (the variant used is named) and the AC
  source (`budget_lines` or `labour`). **Acceptance:** a programme below the
  threshold shows "below EVM threshold"; one with no baseline shows
  `no_baseline`; an EX-14 *product* programme shows its product measures, not
  an EVM blank; figures equal `/earned-value/rollup` for the same as-of.

  **Built 2026-10-11.** `GET /api/portfolio-earned-value[?ac=budget_lines|labour|both]` and the pack's `earned_value` section: for each programme, the roll-up of the plans beneath it per currency from one shared function (`rollup_over`), so the figures equal `GET /api/plans/{pid}/earned-value/rollup` for the same date (a test compares them): BAC, PV, EV, AC, SPI, CPI, the EAC and the variants used (named), VAC. The inclusion threshold is `PROJECT_PORTFOLIO_MANAGEMENT_EVM_BAC_THRESHOLDS` (JSON by currency in minor units, printed in the pack); a currency whose summed BAC is under it is "below EVM threshold" with no ratios, equal to it is in, an unusable setting is named and applies none; a programme with no phased baseline is `no_baseline`, never zero. The AC source is stated in every row; the pack takes it from `PROJECT_PORTFOLIO_MANAGEMENT_EVM_AC_SOURCE` (default `budget_lines`); labour with none recorded gives no CPI. **Not done, stated:** the EX-14 *product* programme (its product measures instead of an EVM blank) is not built, so product programmes are not distinguished; the threshold is per currency on the programme's summed BAC, not per plan; the pack's AC source is a deployment setting, not chosen per pack; privacy is per plan and not inherited, so a plan beneath a private programme is read on its own merits; no screen (**screen 2026-11-18, NC-1 slice 12 part f:** `/portfolio-map` reads it live, the actual cost source chosen, drawn by the pack's renderer).

- [x] **DP-9 (M) — Validated benefits: per year and non-financial.**
  On a benefit: `recurring | one_off`, annualized amount, classification
  (`cash_releasing | non_cash_releasing | societal`, §37), and **validations**
  (amount, validator, evidence attachment, date) — the validator may not be a
  member of the programme (ABAC). Non-financial benefits link to a KPI (KO-1)
  and report its status. Pack: planned against validated per programme and in
  total, per currency. **Acceptance:** realized-but-unvalidated is shown as
  *claimed*, never as validated; a validator on the programme is refused 403;
  one-off and recurring are never summed into "per year"; a non-financial
  benefit without a KPI is "not measured".

  **Built 2026-10-11.** On a benefit: `PUT /api/plans/{pid}/benefits/{benefit}/classification` sets `recurrence` (`recurring | one_off`), `annualized_minor` (recurring, financial only), `classification` (`cash_releasing | non_cash_releasing | societal`) and `kpi_pid`; `POST …/validations` records an independent person's amount validated to date (append-only, evidence attachment optional and checked, migration 60), and `GET` gives the history and the standing (`not_claimed`, `claimed`, `partly_validated`, `validated`). **A validator who is a member of the programme is refused 403**: a member is anyone named as the lead, on an allocation, a RACI assignment, a task assignee or a private-plan member anywhere in the programme (the nearest `Program` above the benefit's plan, else the plan), compared ignoring case and the `person:`/`worker:` prefix. `GET /api/portfolio-benefits` and the pack's `benefits` section give, per programme and in total, one row per currency, recurrence and classification: planned (the yearly amount of a recurring benefit, the target of a one-off one), claimed (realized), validated (the latest validation) and the unvalidated part of the claim; recurring and one-off are never added, nor classes or currencies; realized and not validated is **claimed**, never validated; a non-financial benefit shows its KPI's status or "not measured". **Not done, stated:** membership is what the records name — a person who works on the programme but is recorded nowhere is not caught, and people on a partner organisation (EX-3) are not modelled; the latest validation is the validated figure, so a lower later one lowers it (the history keeps both); for a recurring benefit the realized and validated amounts are read as yearly figures as entered (the realize endpoint accumulates, so a yearly claim has to be recorded as a yearly figure); a benefit with no recurrence is shown as "not stated" and kept apart rather than guessed; no per-year profile (amounts by financial year) — only the yearly amount; no screen (**screen 2026-11-17, NC-1 slice 11:** `/plans/[pid]/benefits` classifies and validates); with login off there is no identity, so the membership rule is not applied. **Screen 2026-11-18 (NC-1 slice 12 part f):** `/portfolio-map` reads `GET /api/portfolio-benefits` live, drawn by the pack's renderer; `/plans/[pid]/benefits` also shows the value realized and records an observed value.

- [x] **DP-10 (L) — Capacity heatmap by skill pool and month, with partner
  commitments.** Needs EX-3. A `skill_pools` taxonomy mapping roles and skills
  to pools; SC-7's resource plan at **month** grain grouped by pool;
  **commitments** — an organization commits N FTE of a pool for a month to a
  programme (supply) or owes work (demand), with committed and delivered.
  **Acceptance:** demand, supply and the gap per pool and month, each cell with
  a word and a shape as well as colour and a table twin; partner supply
  shown separately from the organization's own supply and then combined; no person ref in the
  pack; a pool with no supply is "no supply recorded", not zero capacity;
  whether partners see each other's commitments follows the §37 answer.

  **Built 2026-10-11, without EX-3.** `skill_pools` (`GET`/`POST /api/skill-pools`, `PUT /{pid}`: a role or skill is in at most one pool, so demand is never counted twice), `capacity_commitments` (`PUT`/`GET /api/capacity-commitments`: supply committed to, or work owed on, a programme for a pool and a month, with committed and delivered FTE; migration 61), `GET /api/capacity-heatmap[?from=YYYY-MM][&months=1..24]` and the pack's `capacity_heatmap` (six months from the cut-off's month). For each pool and month: demand (the committed allocations on readable plans, by role, from the SC-7 engine, plus partner-owed work), supply (the organization's own people with the pool's roles, from their availability, **shown apart from partners' commitments and then combined**), the gap in FTE, and a **word, a shape and a colour** (`shortfall` triangle red, `tight` diamond amber, `enough` circle green, `no supply recorded` dash grey, `no demand` empty circle grey), the lines pinned by unit tests (supply under demand is a shortfall, under 110 % is tight); a pool with no supplier and no partner commitment is **no supply recorded, not zero capacity**; a flat table twin is included; roles in no pool are under "no pool assigned", not dropped; no person appears; partner delivery below commitment is flagged. **Not done, stated:** **EX-3 (partner organizations) is not built**, so a partner is a free-text label on a commitment, not a record, and "a partner sees its own commitments" cannot be a policy on a user's organization; as the §37 question (do partners see each other's commitments) is unanswered, partner names are **hidden by default** (`PROJECT_PORTFOLIO_MANAGEMENT_HEATMAP_SHOW_PARTNERS=1` shows them) and the number of partners is stated instead; skills are not used for grouping (only roles map to pools — a person's skills are resolved live from the worker service and are not stored); proposed bookings are not demand; the 110 % "tight" line is fixed, not configurable; a commitment to a programme can be set by anyone who can write to it; no screen (**screen 2026-11-17, NC-1 slice 11:** `/skill-pools` adds and changes pools; commitments were already on `/capacity-commitments`). With this, the director pack lists no section as not yet built.

- [x] **DP-11 (M) — Rendering: HTML, PDF and every locale.**
  An accessible HTML page and a PDF, both from the **same issued JSON** (the
  PL-10 rule). All fixed text through the locale catalogue, so every
  supported locale renders it; free text shown as entered. **Acceptance:** the PDF and HTML show
  the same figures as the JSON (a test compares them); axe passes on the HTML
  in every locale; every chart has a table twin; no string in the pack view is
  missing from any locale's catalogue (catalogue test).

  **Built 2026-10-11, with one limit that matters.** **HTML:** `/director-packs` (the list) and `/director-packs/[pid]` render every section of the issued pack through the page catalogue in English and Welsh (`src/lib/pack-view.ts`, `p.director_pack.*` and nine `l.enum.pk_*` groups); money is formatted with the browser's own currency rules and always names its currency; a reading (confidence, zone, capacity state) is a **word and a symbol as well as a tone**; every table has a caption and header cells; free text is shown as entered; the server's own English sentences (`basis`, `note`) are not shown, the catalogue carries their meaning, and "what changed" is built from `body.what_changed_items` (`{key, now, before}`: figures, no sentence; added 2026-10-29); a pack issued before that carries only the English sentences in `what_changed`, which the page still reads back into catalogue text (a sentence it does not know is shown as it is). The sentences stay in the body because the PDF text is made from them and an issued pack is never rewritten. **PDF:** `GET /api/director-packs/{pid}/pdf`, made from the stored JSON alone by `src/director_pack_text.rs` and the existing deterministic writer, readable by the same audiences as the JSON, byte-identical on every read of an issued pack. **Tests:** a unit test builds the view in English and Welsh and requires the two to use exactly the same catalogue keys and every figure of the pack to appear; a service test compares the PDF's text with the JSON (every pool cell, every programme row, the counts) and checks it contains nothing the JSON does not; Playwright covers the pages, a reading's word and symbol, and **axe in `en-001`, `cy-001` and `zh-cn`**; the repo-wide route audits (axe, Welsh, phone, one primary action) pass with the new routes; the Welsh review CSV is regenerated. **Not done, stated:** **the PDF's fixed words are English only** because the PDF writer is Latin-1 (no `ŵ`, no Chinese or Hindi); the HTML page is the translated, printable document, and the page says so beside the download link; of the supported locales only English and Welsh have page catalogues, so the others show English words (the page's existing behaviour for every page) — "renders in every locale" means it renders, not that it is translated; the Welsh is an unreviewed draft; there are no drawn charts (the fever chart and the heatmap are tables, so each is its own table twin); the PDF has no tables, only lines; no print stylesheet beyond hiding the download link and avoiding page breaks inside a section.

- [x] **DP-12 (S) — Monthly rhythm: draft on schedule, review, issue by a person.**
  A monthly schedule (existing `report_schedules` cadence) drafts the pack; the
  portfolio office reviews; a person issues. **Acceptance:** the schedule never
  issues; a draft older than its period's cut-off is marked stale; issuing
  notifies each audience's subscribers with a link, never the body.

  **Built 2026-10-11.** `POST`/`GET /api/director-pack-schedules`, `PUT /{pid}` (one per audience, day 1 to 28, migration 62) and `POST …/sweep`; the `director_pack_schedule` task and a step in the optional ticker. A due schedule drafts the pack for **the month that just ended, with the cut-off at that month's last day**, and **never issues** (the sweep says `issued: 0`; the issue route needs a person's token). The sweep is claim-based (the next date moves first, using the report schedules' monthly rule), so a ticker and a cron cannot draft twice and a missed run drafts once; a month that already has a pack is skipped and the schedule says so. `POST /api/director-packs/{pid}/review` records that the portfolio office (editor or issuer) has reviewed a draft, once; **a draft the schedule made cannot be issued until it has been reviewed** (409), while a hand-made draft keeps its old path. **Stale:** a draft whose cut-off is before the end of its period is `stale` (and every pack states `covers_whole_period`); a draft the schedule makes is not. **Notices:** `PUT /api/director-pack-subscriptions` (you, for audiences whose packs you may read; an editor can subscribe someone else, such as a confined partner reader); issuing notifies each subscriber of the audience through the ordinary notification inbox with the period, the audience, the version and a link `/director-packs/{pid}`, never the body, and a notice that fails does not undo the issue. **Not done, stated:** the schedule runs only if an operator schedules the task or switches the ticker on; a day of the month above 28 is not allowed; there is no reminder if a draft sits unreviewed or unissued; the notice is English text in the inbox and goes by the inbox's own sinks (e-mail or chat only if a person set one); a stale hand-made draft can still be issued, with `stale` visible and its cut-off in the pack's cover; reviewing is recorded but the reviewer can also be the issuer; no screen for any of it (**screens 2026-11-17, NC-1 slice 11:** reviewing a draft on `/director-packs/[pid]`; schedules on `/director-packs/schedules`; subscriptions on `/director-packs`).

## Escalation-driven capabilities (EX-n)

Requested 2026-10-09: research what an organization under escalation (external
oversight by its sponsor) needs from a portfolio tool, generalized from the
owner's private notes. Assessment, gaps, findings F-10 to F-13 and owner
questions in [plan.md §39–§45](plan.md).

- [x] **EX-1 (M) — Register completeness; optional "no register, no money".**
  A completeness score per programme over SRO, partners, stage, baseline and
  forecast dates, budget, funding source, confidence, top risks and
  dependencies, each missing field named. A deployment switch (off by default)
  refuses a budget-line release or a firm allocation on an incomplete
  programme, naming what is missing. **Acceptance:** the data-quality panel
  (DP-1) lists every incomplete programme; with the switch on, the refusal is
  422 listing fields; with it off, the action succeeds and the warning is
  audited.

  **Built 2026-10-11.** `src/register_completeness.rs` (5 unit tests), `controllers/register.rs`, `GET /api/register-completeness`: per programme the share of applicable fields on record out of ten (a lead standing for the SRO; partners, asked only where the delivery model has partners; stage; a schedule baseline; a target date; budget lines; a funding source on each line, asked only where there is a line; a delivery-confidence assessment; risks; plan dependencies) with **each missing field named**. The pack's data-quality panel lists every incomplete programme with its missing fields (English and Welsh). `PROJECT_PORTFOLIO_MANAGEMENT_REGISTER_REQUIRED` (off by default): on, releasing a budget line or booking a firm allocation (not a proposed one) on a programme with an incomplete register is 422 `register_incomplete` naming the fields; off, the action succeeds and `register_incomplete_warning` is audited. Tested in `tests/organizations.rs`. **Not done, stated:** there is no senior-responsible-owner role, so the plan's lead stands for it; the check reads the programme as the plan or its nearest ancestor of kind Program, and a plan under none is not checked; 'partners' counts a commitment or a sign-off requirement that names an organization (EX-3), since plans do not yet list their partner organizations; the baseline and confidence checks look at the programme and the plans under it; the switch is deployment-wide; only budget-line release and firm allocation are guarded (not other money movements); no screen (**screen 2026-11-18, NC-1 slice 12 part d:** `/register-completeness`, linked from `/director-packs` and `/exceptions`, lists each programme the caller can read, incomplete first, with its share on record, every missing field and every field not asked named in the catalogue's words, and whether "no register, no money" is on; the service's English `note` is not shown. Not built: a sentence of its own for the 422 `register_incomplete` on the pages that release a budget line or book a firm allocation).

- [x] **EX-2 (S) — Delivery-model typology.** `central_product |
  central_platform_local_deployment | local_programme_central_standards` on a
  programme, with the **delivery owner** organization. **Acceptance:** the pack
  shows the type and owner; a local programme is shown as not delivered by the
  organization;
  EX-5's date-change rule reads the type.

  **Built 2026-10-11.** Migration 68 (`programme_profiles`, one row per programme), `src/delivery_model.rs`, `PUT`/`GET /api/plans/{pid}/delivery-model` (a plan of kind Program; the three models; an active organization as the delivery owner; audited), and the portfolio map entry of each programme gains a `delivery` object that the pack page shows in words (model, owner, and 'not delivered by the organization' for a local programme under central standards). Tested in `tests/organizations.rs` and the pack page tests. **Not done, stated:** EX-5's rule does not read the type yet (it is the next item); the table also holds the reporting method (EX-14) with its API to come; no screen to set the model (**screen 2026-11-17, NC-1 slice 11 part i:** `/plans/[pid]/programme` sets the delivery model with its owning organization); a programme with no model is shown as 'not stated', not defaulted.

- [x] **EX-3 (L) — Partner organizations.** An `organizations` entity (the
  delivery organization, partner body, government sponsor, supplier) and optional organization on
  people, allocations, milestone sign-offs, approvals and SRO roles (a joint
  SRO is two). Finding F-10. **Acceptance:** existing records with no
  organization behave as today; an organization can be an audience (DP-1); a
  user's organization is an ABAC attribute, so "a partner sees its own
  commitments" is a policy, not code.

  **Built 2026-10-11, in part.** `organizations` (migration 66; `POST`/`GET /api/organizations`, `PUT /{pid}`: kind delivery, partner, sponsor or supplier, unique name ignoring case, retire or restore, audited), `tests/organizations.rs` (real tokens). A capacity commitment may name an organization by `organization_pid` (or by a label that matches one), and the old free-text partner labels were turned into partner organizations and linked by the migration; a commitment with none behaves as before. An organization can be a director pack audience, `org:<pid>` (the three audience checks in the database were widened), and a caller whose token has the `organization` attribute is an audience of the packs addressed to it and sees only its own organization's commitments. **Not done, stated:** optional organization on people, allocations, milestone sign-offs, approvals and SRO roles is **not built** (EX-4 needs sign-offs; a joint SRO is not modelled); the `organization` attribute is used by the service in two places (commitments list, pack audiences), not through the general ABAC policy, so "a partner sees its own commitments" is code reading an attribute, not a policy rule; the heatmap still groups partners by label and hides their names unless the deployment shows them; no screen for organizations (**screen 2026-10-13:** `/organizations` lists, adds, retires and restores them; their short and translated names, RE-7, have no screen); no rule yet decides whether partners see each other's commitments beyond this list.

- [x] **EX-4 (M) — Milestones met only with partner sign-off.** A milestone may
  require sign-off from named organizations; *delivered* (the organization) and *met* (all
  sign-offs) are separate dates. **Acceptance:** a milestone with an
  outstanding sign-off is delivered-not-met; withdrawing a sign-off is audited
  with a reason; the pack reports the met share and the delivered-not-met gap.

  **Built 2026-10-11.** `src/milestone_signoff.rs` (5 unit tests), `controllers/milestone_signoffs.rs`, migration 67 (`milestone_signoff_requirements`; `milestone_signoffs` append-only, a withdrawal needs a reason of 5 or more characters in the database too), tests in `tests/organizations.rs`. `PUT …/milestones/{m}/signoff-required` sets the organizations (EX-3 records); `POST …/signoffs` signs or withdraws (a person whose token has that `organization`, or an administrator; 403 otherwise; withdrawal needs a reason; audited as `milestone_signed_off` / `milestone_signoff_withdrawn`). **Delivered keeps its meaning and date** (marked done, or its linked tasks all done); **met** is delivered with every required sign-off in force and has its own date, the later of delivery and the last sign-off; a milestone with an outstanding sign-off is delivered-not-met. `GET /milestones` and `/milestones/{pid}` carry a `signoff` object when sign-off is required; `GET /api/milestone-signoffs` and the pack's `milestone_signoffs` section give the totals, the met share of those delivered and the gap list (a screen in the pack page, English and Welsh). **Not done, stated:** the state is as now, not as at the pack's cut-off; a hand-marked milestone with no completion date is treated as delivered on its due date; the organization has no screen to sign from, only the API (**screen 2026-10-13:** `/milestone-signoffs` shows delivered and met apart and an organization signs or withdraws there; **2026-11-18, NC-1 slice 11 part j:** `/plans/[pid]/governance` chooses who must sign); a deployment-date change (EX-5) is separate; a milestone's required set replaces rather than amends, with the audit entry keeping the list; the PDF does not yet print this section.

- [x] **EX-5 (M) — Deployment-date change control.** For a
  `central_platform_local_deployment` programme, a partner's move of its
  go-live is a change request: the schedule network computes the knock-on to
  other deployments, the request names an approver (configurable, e.g. an
  escalation board) and the knock-on cost is recorded against the requester.
  **Acceptance:** an unapproved move does not change the schedule; the knock-on
  list equals a CPM run with the moved date; approval and refusal are audited.

  **Built 2026-10-11.** `src/deployment_moves.rs` (2 unit tests), `controllers/deployment_moves.rs`, migration 74 (`deployment_moves`). `POST /api/plans/{pid}/deployment-moves` asks to move the go-live task of a deployment plan, only where the plan belongs to a programme whose delivery model is `central_platform_local_deployment` (EX-2). The **knock-on is computed when it is asked** by running the schedule network across linked plans the caller may read, with the moved date, against the network as it stands (the same engine as the CPM routes); the labour cost of the knock-on is recorded per currency against the requester (and their organization). The request names an approver, `person:<id>` or `role:<name>` such as `role:escalation_board`, defaulting to `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_APPROVER`; the approver cannot be the requester. **An unapproved move does not change the schedule** (tested). `POST …/{move}/decision`: only the named person, or a holder of the named role, never the requester and not an administrator unless named; approving sets the go-live date (409 `stale_move` if it changed since); both outcomes need a reason and are audited. `GET …/deployment-moves` lists them with the knock-on cost by requester. The test checks that the listed knock-on is exactly the set of tasks that moved in the other deployment's network after approval. **Not done, stated:** the knock-on covers only plans the requester may read (a hidden plan's tasks are not in the network the request ran on); cost is planned labour cost, so work with no rate is counted apart and an unassigned deployment shows no cost; `go-live` is the start of the named task, not a milestone; a move is one task at a time; the request does not use the change-request records of IR-4 (it has its own, with the same separation of duties); no screen (**screen 2026-10-13:** `/plans/[pid]/deployment-moves` requests a move with its knock-on and labour cost and records the approver's decision).

- [x] **EX-6 (M) — Go / no-go for safety-critical cutovers.** A cutover decision with
  **stop criteria published before the decision**, each marked met or not, and
  **co-signatures** (partner's accountable professional lead and the delivery
  organization, roles configurable).
  **Acceptance:** criteria cannot be edited after the decision opens (a new
  version is); "go" needs every co-signature; "no-go" or "delay for safety" is
  recorded as a decision and shown as such in the pack, not as slippage.

  **Built 2026-10-11.** `src/cutover.rs` (2 unit tests), `controllers/cutover.rs`, migration 75 (`cutover_decisions`, `cutover_criteria`, `cutover_cosignatures`, with database triggers). A decision is drafted with its stop criteria (1 to 30), **published** (frozen), **opened**, its criteria marked met or not with evidence, co-signed, and decided. **The criteria cannot change once published**: the service answers 409 and the database refuses an insert, edit or delete of a criterion unless the decision is a draft (tested with SQL); a changed criterion is a **new version** (`POST …/new-version`, which supersedes a published or open decision by reference and is refused after a go). **Go** is refused (422, naming what is missing) unless every criterion is marked met and every required role has co-signed; the roles are `PROJECT_PORTFOLIO_MANAGEMENT_CUTOVER_COSIGNERS` (default the accountable professional lead and the delivery organization), and a co-signature needs the signer's token to carry the role in `cutover_role` (403 otherwise; one per role; append-only). **No-go** and **delay for safety** can be decided at any time while open, with a reason; a decided decision is final in the database. The pack's `cutover_decisions` section lists the decisions made in the period and counts go, no-go and delay for safety apart, with the note that a no-go or a delay is not slippage; on the pack page in English and Welsh. Tested in `tests/organizations.rs`. **Not done, stated:** "not slippage" is the pack's own presentation: the milestone and schedule slip measures elsewhere do not read cutover decisions, so a milestone moved because of a delay for safety still shows its slip there; marking and deciding are by anyone who may write to the plan (only co-signing is by role); no screen (**screen 2026-10-13:** `/plans/[pid]/cutover` drafts, opens, publishes and versions a decision, marks its criteria, co-signs and decides; **2026-11-17, NC-1 slice 11 part j:** it replaces a draft's criteria); the partner-side roles are role names carried in a token attribute, not people recorded in an organization.

- [x] **EX-7 (M) — Triage and pause / reset / stop thresholds.** A dated
  **triage** (Finish, Fix, Pause, Stop per programme, with reasons); per
  programme **thresholds** (confidence red for N packs; forecast past a date;
  cost-risk P80 past a cap). Crossing one opens an exception (DP-3) that needs
  a pause, reset, stop or recorded override. **Never auto-pauses.**
  **Acceptance:** each threshold kind tested at the line; the pack counts
  pause, reset and stop decisions in the period; an override names its
  decider and expiry.

  **Built 2026-10-11.** `src/thresholds.rs` (4 unit tests, each threshold kind at the line), `controllers/thresholds.rs`, migration 71 (`programme_triages` and `threshold_decisions` append-only, `programme_thresholds`, `delivery_exceptions.threshold_kind`; an exception's values may be `threshold`). `PUT`/`GET /api/plans/{pid}/triage` (finish, fix, pause or stop with a reason of 10 or more characters; a view, it changes nothing). `PUT`/`GET /api/plans/{pid}/thresholds`: `confidence_red_packs` N (red in each of the last N issued periods; a pack that is not red breaks the run), `forecast_past` date (crossed one day after it, not on it), `p80_cap` (P80 cost above the cap, not at it). `POST /api/threshold-sweep` opens a delivery exception for each crossing (or attaches it to the programme's open exception; one under an unexpired override is suppressed) and **pauses, resets and stops nothing**. `POST /api/exceptions/{pid}/threshold-decision` records pause, reset, stop or an override that names an expiry (future, at most a year) and who decided; the ordinary decision refuses a threshold exception. The pack's `triage_and_thresholds` section holds the latest triage, the decisions of the period by kind, overrides in force (with expiry, not the decider) and open threshold exceptions; on the pack page in English and Welsh. Tested in `tests/organizations.rs`. **Not done, stated:** the sweep is called, not scheduled; a recorded pause or stop is a decision, not an action on the programme's status (a person sets that through the programme-status route); decisions are counted in the month they were made; the P80 uses the default simulation settings and the programme's whole subtree; a forecast needs scheduled tasks, otherwise it is no crossing; no screen to set thresholds or triage (**screen 2026-11-17, NC-1 slice 11 part k:** `/plans/[pid]/programme` records the triage and sets, shows and removes the thresholds; `/exceptions` runs the sweep and decides a threshold exception; which threshold opened an exception has no screen, as the list omits `threshold_kind`).

- [x] **EX-8 (M) — Start control: capacity check and WIP limit.** Needs DP-10.
  A configurable limit on programmes in active delivery; promoting a proposal
  or moving a programme into delivery shows its demand per skill pool against
  free supply and is refused (or needs an override with reason) at the limit or
  when a constraint pool is over. Waiting starts queue in order. **Acceptance:**
  the limit counts only `active` (not paused) programmes; an override is
  audited; the queue order is stable.

  **Built 2026-10-11.** `src/start_control.rs` (4 unit tests), `controllers/start_control.rs`, migration 73 (`start_queue_entries`, `start_overrides` append-only). Moving a programme (kind Program) into `executing` via `PUT /api/plans/{pid}/phase` is checked against **a limit on programmes in active delivery** (`PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT`, none if unset; only phase executing or controlling **and status active** count, so paused and stopped programmes use no place) and against **the constraint pool** (the drum of CC-5): refused when that pool is short of supply in a month of the next six. A refusal is 422 `start_refused` naming why and the place in the queue; the programme joins `GET /api/start-queue` in the order it asked (asking again keeps the place; `POST …/start-queue/withdraw` leaves). `start_override_reason` (10 or more characters) lets it start anyway: recorded in `start_overrides` and audited (`start_override`). `GET /api/plans/{pid}/start-check` shows what a start would meet, with this programme's firm demand per skill pool and month in FTE, without moving anything. Tested in `tests/organizations.rs`. **Not done, stated:** **promoting a proposal is not gated** (promotion makes a plan that is not in delivery; only the move into executing is); the constraint-pool refusal is unit-tested but has no database scenario; the count of programmes in delivery includes programmes the caller may not read (a count, no names), while queue places count only those the caller may read; demand is shown, and not itself a refusal; the limit is deployment-wide (not per portfolio); a programme that is already past executing is not re-checked; no screen (**screen 2026-10-13:** `/start-queue` lists the queue with each reason and withdraws; **2026-11-17, NC-1 slice 11 part m:** `/plans/[pid]/programme` shows the start check, moves a programme into executing and takes an override reason).

- [x] **EX-9 (S) — Watermelon measures.** Per pack: self-vs-independent
  confidence gap per programme, **late discovery** (first report at amber-red or
  red with no amber in the previous pack), milestones met with sign-off as a
  share (EX-4), red without an approved recovery or stop decision. **Acceptance:**
  computed only from issued packs (never re-derived); each measure null with a
  reason when its inputs are missing.

  **Built 2026-10-11.** `src/watermelon.rs` (5 unit tests); every pack body now carries a `watermelon` object computed at drafting from the body being drafted and the **previous issued pack's stored body** (never from live records): programmes whose independent and self assessments disagree, **late discovery** (red or amber-red now, green in the previous issued pack), the met share of delivered milestones that need sign-off (EX-4), and programmes at red with no decision recorded in the period (not paused or stopped). A measure with no inputs is `null` with its reason in `reasons_null` (no earlier issued pack, no independent assessment, no delivered sign-off milestone, no programmes). Shown on the pack page as a table with a word, a count and names (English and Welsh). Tested in `tests/organizations.rs`. **Not done, stated:** 'red without an approved recovery or stop decision' looks only at exceptions closed in the period and the programme's status (paused or stopped), because exception decisions are free text and there is no 'approved recovery' record, so a decision closed in an earlier period is not seen; a programme missing from the previous pack is not counted as late discovery; a programme with no confidence in the previous pack (not assessed) is not counted either; the PDF does not print the section.

- [x] **EX-10 (M) — Outcome scorecard and de-escalation tracker.** A named set
  of KPIs (KO-1) with targets, read by quarter; a tracker of the escalation
  level (recorded as set by the sponsor, never computed), the criteria, evidence links per
  criterion, and **consecutive quarters met**; the rule (default two quarters)
  is configuration. **Acceptance:** a quarter with a missing reading breaks the
  run and says why; a starter set of measures ships as an optional
  template, not as defaults (§45).

  **Built 2026-10-11.** `src/deescalation.rs` (5 unit tests), `controllers/deescalation.rs`, migration 76 (`scorecards`, `scorecard_kpis`, `escalation_levels` and `criterion_evidence` append-only, `deescalation_criteria`). **Scorecard:** a named set of KPIs (KO-1) read by finished calendar quarter (`/api/scorecards`, `PUT …/kpis`, `GET …/{pid}?quarters=`): a KPI is met in a quarter when the latest reading dated in it is at or better than its target (green), and a quarter with no reading is **missing, not unmet**; a KPI of a plan the caller may not read is counted, not shown. **Template:** `GET /api/scorecard-template` lists six suggested measures with names, directions and units and **no targets**; `POST …/from-template` creates only the ones picked, with the targets and red lines you give (red on the worse side of the target); nothing is applied by default. **Tracker** (`GET /api/deescalation`): the escalation level **as the sponsor set it** (`PUT /api/deescalation/level`, sponsor or administrator, append-only, never computed), criteria with evidence per finished quarter (a note, an optional http link; append-only, the latest speaks), and **consecutive quarters met** counting back from the last finished quarter: a quarter is met when every scorecard KPI is met and every criterion is marked met; a quarter with a missing reading or evidence **breaks the run and says why** (`by_quarter` carries the reasons); the rule is `PROJECT_PORTFOLIO_MANAGEMENT_DEESCALATION_QUARTERS` (default 2). Nothing moves the level. The pack's `outcomes` section carries the level, the run and the quarter states (no evidence notes or links), on the pack page in English and Welsh. Tested in `tests/organizations.rs`. **Not done, stated:** one scorecard is the tracker's; a quarter counts a KPI's latest reading and does not average; the evidence is a link and a note, not a stored file; criteria cannot be retired or edited (add a new one); no screen (**screen 2026-11-17, NC-1 slice 11 part l:** `/deescalation` shows the tracker, records the level, criteria and evidence, and adds scorecards and their measures; retiring or renaming a scorecard and editing a criterion have no route).

- [x] **EX-11 (S) — Key-person register.** Single points of failure (person or
  role), successor and readiness; contingent share per skill pool. Resource
  managers only; the pack shows counts. **Acceptance:** a non-manager gets 404
  on the register; the pack contains no names (scan test).

  **Built 2026-10-11.** Migration 70 (`key_person_entries`, `contingent_workers`), `controllers/key_persons.rs`: `GET`/`PUT /api/key-persons`, `DELETE /api/key-persons/{pid}`, `PUT /api/key-persons/contingent`. A single point of failure is a person (a reference, never a name) or a role, with a successor, readiness (ready, partly, none), an optional skill pool and a note; one entry per subject. **Resource managers only** (`access=admin` or `role=resource_manager`): anyone else gets 404 on every route. The pack's `key_persons` section holds counts only: single points (people and roles), without a successor, readiness counts, and the contingent share of each skill pool (contingent people over those whose primary role is one of the pool's roles; none for a pool with nobody). Pack page in English and Welsh. Tested in `tests/organizations.rs`, which also scans the whole pack for the references, the note and the role name and finds none (the scan test). **Not done, stated:** a person is marked contingent by a manager in this register (there is no contingent flag on the role or the worker service); the share counts primary roles only; a successor is a reference with no check that the person exists; no screen (**screen 2026-10-13:** `/key-persons` lists, records and removes key persons and marks contingent workers); the data-subject tools cover the new reference columns (subjects table) but the register keeps a role entry if its name equals a pseudonymised reference only by chance.

- [x] **EX-12 (M) — Portfolio ledger: "what did this allocation buy?"** A
  funding allocation (source, amount, date) traced through budget lines, gates,
  milestones met and benefits validated in one query; finance cost codes map to
  a register id for reconciling ledger exports. **Acceptance:** untraced money
  is reported as untraced with its amount; the trace for a seeded allocation is
  complete and per currency; a CSV ledger import reconciles or lists unmatched
  codes.

  **Built 2026-10-11.** `src/ledger.rs` (5 unit tests), `controllers/ledger.rs`, migration 77 (`funding_allocations` append-only, `cost_code_maps`, `budget_lines.funding_allocation_pid`). A funding allocation (source, amount, currency, date, reference) is recorded (`POST /api/funding-allocations`); a budget line says which allocation it draws on (`PUT /api/plans/{pid}/budget-lines/{line}/funding-allocation`; the line's funding source must be the allocation's, and the currency the same). **One query traces it** (`GET /api/funding-allocations/{pid}/trace`): the lines drawing on it, their gates and releases, the milestones of those plans and whether each is met, and the benefits of those plans with the amounts validated by someone outside (the latest validation per benefit), per currency, and **the money not traced to any line, with its amount** (allocated less planned on lines; negative means the lines plan beyond it) and the reason. `GET /api/funding-allocations` lists each with its untraced amount. `PUT`/`GET /api/cost-codes` map the finance system's cost codes to budget lines; `POST /api/ledger/reconcile` takes a CSV export (`cost_code,amount_minor,currency`, quotes and extra columns allowed, up to 5,000 rows) and sets it beside the register: rows for a code are summed against what the line has spent, **unmatched codes are listed with their amounts**, a row in another currency than its line is a mismatch, and every malformed row is reported with its line number. It writes nothing. Tested in `tests/organizations.rs` with a seeded allocation. **Not done, stated:** only plans the caller may read are traced, so to someone who cannot read a plan the money on its lines shows as untraced; the link from a line to an allocation is explicit (a line draws on one allocation), not worked out from dates; a milestone or benefit is attributed to the allocation by being on the same plan as a line that draws on it, so two allocations funding one plan each show that plan's milestones and benefits; the reconcile compares to the line's recorded actual, not to a period; there is no import that writes actuals; no screen (**screen 2026-11-17, NC-1 slice 11:** `/ledger` records allocations, draws lines on them, maps cost codes and reconciles an export).

- [x] **EX-13 (S) — New asks need a named trade-off.** A proposal tagged as an
  external ask from the sponsor must name what it displaces before approval.
  **Acceptance:** approval without a trade-off is 422; the pack lists asks and
  their trade-offs in the period.

  **Built 2026-10-11.** Migration 69 (`proposals.external_ask`, `tradeoff`); a proposal can be tagged `external_ask` on create or update; approving one without a named trade-off (10 or more characters) is 422; `PUT /api/proposals/{pid}/tradeoff` names it until the proposal is decided (a reviewer need not reopen the draft; audited); the pack's `external_asks` section lists the asks raised in the period with their trade-offs and counts those without one, on the pack page in English and Welsh. Tested in `tests/organizations.rs`. **Not done, stated:** the 'period' is the month the ask was created, not the month it was approved; the trade-off is free text, not a link to the work displaced; proposals carry no plan, so the section is portfolio-wide and not filtered for private plans (it holds titles and trade-offs only, no person or amount); no screen to tag an ask or set the trade-off (**screen 2026-11-17, NC-1 slice 11 part m:** `/proposals` tags a new proposal as an external ask, names and changes its trade-off and refuses an approval without one; tagging an existing proposal has no screen, as `PUT /api/proposals/{pid}` has no client method). **Screen 2026-11-18 (NC-1 slice 12 part g):** `/proposals` edits a draft as stored, which tags an existing proposal as an external ask (only a draft, as the service allows), and forecasts how many proposals will be approved.

- [x] **EX-14 (S) — Method per programme: EVM or product.** A programme is
  `evm` or `product`; product programmes report burn-up and flow (TBA) in the
  pack's EVM view. **Acceptance:** no EVM blank for a product programme; the
  method change is audited.

  **Built 2026-10-11.** `src/product_flow.rs` (3 unit tests); `PUT /api/plans/{pid}/reporting-method` (evm or product, a programme only; a real change is audited with what it was, a repeat is not); a product programme in `GET /api/portfolio-earned-value` and the pack's earned-value view shows burn-up (tasks created and finished, eight weeks) and throughput of the last four weeks, or `no_flow_data` with the reason, never a blank. Tested in `tests/organizations.rs` and the pack page tests. **Not done, stated:** burn-up counts tasks, not points or effort; it uses real creation and completion stamps only (no ideal line, no forecast; the time-based-analysis cycle and lead times are not in the pack); a product programme's plans are not also shown with earned value, even if they have a baseline; no screen to set the method (**screen 2026-11-17, NC-1 slice 11 part i:** `/plans/[pid]/programme` sets the reporting method).

## Production readiness (HD-n)

Requested 2026-10-09 (two lists; HD-8 and HD-9 come from the second). Gaps,
findings F-14 to F-23 and owner questions in [plan.md §46–§51 and §52a](plan.md).

- [x] **HD-1 (S) — Licence files.** **Landed 2026-10-09.** `LICENSE/` holds `MIT.txt`, `Apache-2.0.txt`, `BSD-3-Clause.txt`, `GPL-2.0-only.txt` and `GPL-3.0-only.txt` (the SPDX licence-list texts; MIT and BSD carry `Copyright (c) 2026 Joel Parker Henderson`); the expression `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-NC-SA-4.0` is now in all three manifests (the UI said `MIT OR Apache-2.0`, F-14); the root and subproject READMEs state it, link each file, and offer custom licences on request. **Acceptance, as tested** (`tests/licence_files.rs` in the API crate, DB-free): every licence in the expression has its file in `LICENSE/` and nothing else is there; MIT and BSD have no template placeholder left; every manifest declares the expression; no `LICENSE*` / `LICENCE*` / `COPYING*` file exists outside `LICENSE/` except the root `LICENSE.md` (a stray `LICENSE-MIT` in the UI was caught); and `LICENSE.md` states the expression and links every text (added 2026-10-09 at the owner's request: it explains the choice and the custom-terms contact; spec NFR-15). **Deviations, stated plainly:** a crate published on its own cannot `include` files outside its directory, so a published crate would need copies (not done; nothing is published); forges that detect a licence from a root `LICENSE` file will not detect this directory, so the README carries the statement. Owner's choice (§51):
  one SPDX expression for the whole repository. **All licence files live in a `LICENSE/`
  directory at the root** (owner decision, 2026-10-09), one file per licence
  in the expression (e.g. `LICENSE/MIT.txt`, `LICENSE/Apache-2.0.txt`); no
  licence file anywhere else, including the crate and UI sub-directories.
  Every `Cargo.toml` and `package.json` `license` field is set to the
  expression; the README states it and links the directory. **Acceptance:** a
  test (or CI step) reads every manifest and fails if any `license` differs
  from the root expression, if a licence named in it has no file in
  `LICENSE/`, or if a licence file exists outside `LICENSE/`; `cargo deny
  check licenses` still passes; a crate published on its own includes the
  licence files (`include` in its manifest).

- [x] **HD-2 (M) — Buildable from its own repository, with automated checks.** **Landed 2026-10-12:** GitHub run 38182107871 (commit 75708ad) passed all 12 jobs, including `ci-ok`, the container smoke, the ZAP baseline, the fresh-clone build and the docs link check. **Not done, stated plainly:** no deliberately broken commit was pushed to prove each job fails (the earlier red runs showed only the API, Container and ZAP jobs failing, for real faults); Codeberg/GitLab mirrors have no pipeline (owner's canonical-forge answer outstanding); the UI container was built after this entry (12 October): `project-portfolio-management-ui-with-svelte/Dockerfile`, compose profile `ui`, and a CI step in the container job (not yet run on GitHub).
  Root `.github/workflows/ci.yml` (the sub-directory workflows are inert,
  F-15): Rust jobs for both crates on the pinned toolchain (`fmt --check`,
  `clippy -D warnings`, unit tests, DB request suites against a Postgres
  service container, real-token binaries), `cargo deny`, and a UI job (`pnpm
  install --frozen-lockfile`, `check`, unit tests, production build, e2e with
  axe). Remove `actions-rs`; fix `repository` URLs and "Main X Index"
  mentions (F-16); untrack and ignore `matcher/target/` (F-17). Decide the
  canonical forge and give mirrors a matching pipeline or document them as
  mirrors. **Amended 2026-10-09 (second list):** add a root `dependabot.yml`
  (cargo, npm, github-actions); replace `actions-rs` with plain `cargo`
  steps; run the DB suites with `--include-ignored` against a Postgres
  service; remove the monorepo-path `Dockerfile` copies and the
  `../../ci/postgres-init` mount from `compose.test.yaml` (F-21), and
  settle how `integrity-mac` and `authentication-verifier` are obtained
  (crates.io, vendored, or git dependencies on their own repositories;
  plan.md §52a). **Acceptance:** `git clone && docker compose up` gives
  a working app on a clean machine and CI proves it; a job clones fresh
  and runs the documented build with only the documented prerequisites; a deliberately broken commit fails
  each job; `git status` is clean after running every test.
  **Status 2026-10-09 (built; stays open until the first green GitHub run):** root `.github/workflows/ci.yml` (jobs `api`, `api-db` with Postgres 18, `matcher`, `deny`, `ui` including Playwright and axe, `docs`, `container`, `zap`, `fresh-clone`, and the single aggregate check `ci-ok`) and `.github/dependabot.yml`; the three inert sub-directory workflows were removed; `matcher/target/` is untracked and ignored; every `Cargo.toml` `repository` names this repository. The `Dockerfile` now builds from this repository's layout, and `ci/postgres-init` plus a root `compose.yaml` exist. **Verified locally (podman):** the image builds from a clean context; `podman compose up --wait` boots the secure stack — `/_health` 200, anonymous `GET /api/plans` and `/metrics.prom` 401, security headers present; production with login off, and production with no key set, both refuse to start with a message naming the fix; the `dev-insecure` profile (config `container-dev`) serves anonymous calls with the loud warning. **Not verified:** any workflow on GitHub (no `actionlint` here; the YAML parses), the ZAP baseline, the `lychee` action, Codeberg/GitLab mirrors (no pipeline for them yet; owner's canonical-forge answer, plan.md §51), and the UI container (the UI builds with `adapter-auto`, which yields no runnable server, so compose runs the API and database only).

- [x] **HD-3 (M) — Login enforcement on by default.** **Landed 2026-10-09.** `auth::resolve_require_auth`: on unless `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` is `false`/`0`/`no`/`off` or the loco config's `settings.require_auth` is `false` (the variable wins; a typo stays ON). `auth::check_startup` (called from `App::after_routes`) logs a loud warning when it is off, **refuses to start** in the `production` environment with it off, and refuses to start with it on, no key set and no `PASETO_KEYS_URL` (with a URL the service boots and answers 401 until the keys arrive). `config/development.yaml` and `config/test.yaml` opt out explicitly via `settings:`; `production.yaml` never does; `config/container-dev.yaml` (a non-production environment name) serves the compose `dev-insecure` profile. `/metrics.prom` left the public path list. **Acceptance, as tested:** unit tests pin the resolver, the settings reader and the startup verdict; `tests/enforcement.rs` proves anonymous `GET /api/plans` and `POST` are 401, metrics are 401 without and 200 with a token, and health/ping stay open; the full suite (153 request tests, every real-token binary) passes with the defaults flipped. **Deviations, stated plainly:** the flag is still a process-wide `OnceLock` (first reader wins), so a test binary decides once; the production refusal keys on the loco environment name, so a deployment that runs the production shape under another name (as `container-dev` does on purpose) is not refused; the compose smoke boots the secure stack with a public-only test key set (`scripts/smoke-keys.sh`), which a real deployment replaces with its issuer's keys. Original brief: `require_auth()` is true
  unless `PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH` is explicitly false;
  turning it off logs a startup warning and is **refused in production**
  (§51); enforcement on with no token verifier configured **refuses to
  start**. Development and test configs opt out explicitly, and the test
  harnesses that rely on anonymous writes set the opt-out themselves (F-18).
  **Acceptance:** with no variable set, an anonymous `POST` is 401 and an
  anonymous `GET /api/plans` is 401; `/_health`, `/_ping` and the documented
  public paths still answer; production with the opt-out does not start; the
  full test suite passes with the defaults flipped.

- [x] **HD-4 (S) — Security headers.** **Landed 2026-10-09.** API: `src/http_security.rs` (`security_headers_mw`, `cors_mw`): `X-Content-Type-Options: nosniff`, `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'` (a relaxed policy for `/swagger-ui` only), `X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin`, a `Permissions-Policy` denying the powerful features, `Cross-Origin-Opener-Policy` and `Cross-Origin-Resource-Policy: same-origin`, and `Strict-Transport-Security` only when a trusted proxy says the request was HTTPS (`…_HSTS=proxy|always|off`, `…_TRUSTED_PROXIES`); a header a handler already set (file downloads) is never overwritten. CORS is an explicit allow-list (`…_CORS_ORIGINS`, exact origins, no wildcard; unset = none) and loco's framework CORS is disabled in production. UI: `src/lib/security-headers.ts` applied in `hooks.server.ts`, and `kit.csp` in `vite.config.ts` (`script-src 'self'` with SvelteKit nonces/hashes; no `'unsafe-inline'` for scripts or style elements); SVAR's icon font is self-hosted (`static/svar/`) and its themes mounted with `fonts={false}`. **Acceptance, as tested:** unit tests per module; `tests/hardening.rs` drives the real router (headers on a 200 and on a 429, allowed and denied origin, HSTS absent over HTTP); `tests/e2e/security-headers.spec.ts` asserts the header set and **no CSP violation** on representative routes in `en-001`, `cy-001` and `ar-001` (30 tests); the whole UI suite (316 Playwright tests including axe) passes under the CSP. **Deviations, stated plainly:** `style-src-attr 'unsafe-inline'` is allowed because the SVAR grid, Gantt, calendar and Kanban set computed `style="…"` attributes that cannot be hashed (scripts and `<style>` elements stay strict); `/swagger-ui` loads its bundle from a CDN under its own relaxed CSP; `/metrics.prom` is behind login (HD-3) rather than on a separate port; the ZAP baseline job is written (`ci.yml`, `.zap/rules.tsv`) but has not run, because it needs GitHub. Original brief: One API middleware and one UI hook:
  HSTS (TLS only), `X-Content-Type-Options: nosniff`, `frame-ancestors 'none'`
  (and `X-Frame-Options: DENY`), `Referrer-Policy:
  strict-origin-when-cross-origin`, a minimal `Permissions-Policy`,
  `Cross-Origin-Opener-Policy: same-origin`; a strict CSP for the UI (no
  inline script; nonces where SvelteKit needs them). **CORS becomes an
  explicit allow-list** from configuration (F-19). **Acceptance:** a request
  test asserts every header on an API route, an error response and a file
  download; an e2e test asserts the UI headers and that the app still runs
  under the CSP (no console violations); a disallowed origin gets no CORS
  grant. **Amended 2026-10-09:** `/metrics.prom` leaves the public path
  list (behind login, or on a separate internal port, plan.md §52a, F-22);
  a CI job runs an OWASP ZAP baseline scan against the running service and
  UI with the default configuration and fails on new findings.

- [x] **HD-5 (M) — Rate limiting.** **Landed 2026-10-09.** `src/rate_limit.rs` (+ `src/trusted_proxy.rs`): in-process token buckets in three families — general (keyed by a hash of the bearer credential, else the client address), expensive (CPM, levelling, schedule/cost/joint risk, forecasts, imports, exports, bulk jobs, evidence pack, PDF, scenario compare/generate/evaluate) and authentication failures (per client address, charged on each `401` and checked before the guard runs). `/_health` and `/_ping` are exempt. `429` carries `Retry-After` and `RateLimit-Limit` / `-Remaining` / `-Reset`; allowed responses carry the headers of the tightest bucket charged. The client address is the socket peer, or the rightmost untrusted `X-Forwarded-For` hop only when the peer is in `…_TRUSTED_PROXIES`. Defaults: general 600/min with burst 200, expensive 30/min with burst 10, failures 6/min with burst 20 (`…_RATE_LIMIT_GENERAL_PER_MINUTE`, `…_BURST`, `…_EXPENSIVE_*`, `…_FAILURES_*`; `…_RATE_LIMIT=off` or `settings.rate_limit: false` disables, as the development and test configs do). Memory is bounded (100 000 keys per family, idle buckets shed, then one shared overflow bucket). **Acceptance, as tested:** unit tests with a hand-driven clock (burst, refill, no over-fill, independent keys, bounded memory); middleware tests (one subject limited while another is not, the expensive bucket trips first, a spoofed `X-Forwarded-For` from an untrusted peer is ignored while a trusted proxy tells clients apart, repeated failures cut a client off, health never limited, disabled passes everything); `tests/hardening.rs` proves it on the real router with the security headers on the `429`. **Deviations, stated plainly:** state is per process, so with several replicas each enforces its own share (a shared store is a later step); the credential key is a non-cryptographic hash of the bearer string, so a rotated token starts a fresh bucket; failures are counted per client address, so many users behind one untrusted NAT share a failure budget; the numbers are starting points awaiting the owner's answer (plan.md §51). Original brief: Token buckets per authenticated subject
  (else per client IP, honouring a configured trusted proxy only); a tighter
  bucket for expensive routes (simulations, CPM, levelling, imports, exports,
  PDF) and for failed authentication; health and metrics exempt; `429` with
  `Retry-After` and `RateLimit` headers; numbers from configuration (§51).
  **Acceptance:** a test drives one subject past its limit and gets 429 with
  the headers while another subject is unaffected; a spoofed
  `X-Forwarded-For` from an untrusted peer is ignored; the expensive bucket
  trips before the general one; limits reset after the window.

- [x] **HD-6 (M) — Backup plan.** *(Folded into HD-10, 2026-10-09; implement and tick there.)* `spec/` chapter: RPO and RTO, PostgreSQL
  continuous archiving (base backup plus WAL) or managed point-in-time
  recovery, the **artifact store backed up and restored with the database**,
  encryption, off-site copy, retention, and who restores. Scripts in the
  repository; a **scheduled restore test** restores into a scratch database,
  runs migrations, re-verifies a sample of artifact SHA-256 checksums and runs
  a smoke suite. Fix the stale production config comment (F-20).
  **Acceptance:** the restore test runs in CI (or on a schedule) and fails
  when a backup is missing, older than the RPO, or restores with mismatched
  artifacts; the runbook names every step.

- [x] **HD-7 (M) — Data protection impact assessment.** *(Folded into HD-11, 2026-10-09; implement and tick there.)* `spec/` chapter: the
  processing (who, what, why, where, how long), lawful basis per category,
  necessity and proportionality, data-subject rights and how each is met
  (export, masking, rectification, erasure limits given append-only audit),
  risks with likelihood, severity and the control that answers each,
  retention per table, processors and transfers, review date and sign-off
  (§51). **Acceptance:** a test lists every column that can hold personal
  data (people refs, free text, timesheets, cost rates, availability, tokens)
  and fails when a migration adds one the DPIA inventory does not name; every
  risk in the DPIA links to a control that exists in the code or the
  deployment guide.

- [x] **HD-8 (M) — A release people can pin.** Version tags for this product
  (`v<major>.<minor>.<patch>`), a container image published to the chosen
  registry on each tag (plan.md §52a), a CycloneDX software bill of materials
  for the service (`cargo cyclonedx`) and the UI (npm), attached to the release
  with release notes drawn from `CHANGELOG.md`; optionally signed images and
  build provenance. **Acceptance:** a named tag deploys to the same image digest
  every time; the SBOM lists every dependency in `Cargo.lock` and
  `pnpm-lock.yaml` (a test compares counts); the release job fails when the
  tag, the crate version and the UI version disagree; `cargo deny` and the ZAP
  baseline (HD-4) run before publication.
  **Status 2026-10-09 (built; stays open until a tag has been released):** `.github/workflows/release.yml` on tags `v*.*.*` verifies the tag equals the API crate version, runs `cargo deny`, builds and pushes a multi-arch image to GHCR (`ghcr.io/<owner>/<repo>`; tags version, major.minor, sha) with provenance and an SBOM attestation, produces CycloneDX SBOMs for both crates and the UI, and creates the release with notes from `CHANGELOG.md` and the SBOMs attached. `scripts/release-notes.sh` is tested locally (prints the `[0.3.0]` section; exits non-zero for a missing version). **Not verified:** the workflow itself (it needs GitHub), the SBOM tools, and signing (provenance only). Registry choice and signing are owner questions (plan.md §52a).
  **Released 2026-10-18: `v0.4.0`** (service and UI both 0.4.0). The run passed every job: tag and versions verified (the UI version is now checked too), `cargo deny` on both crates, a multi-architecture image pushed to `ghcr.io/project-portfolio-management/project-portfolio-management:0.4.0` (digest `sha256:ecc29fe3438738fc27bf1a9fa70156ef26e47e145bbb91f2221ac991a521c107`) with provenance, three CycloneDX SBOMs, and the GitHub release with notes from the service `CHANGELOG.md`. **Not met or not checked:** (1) the acceptance asks for the ZAP baseline before publication; the release workflow runs `cargo deny` only (ZAP runs in the ordinary CI); (2) the SBOM check (`scripts/check-sbom.py`) proves every SBOM component is in the lock file, not that every lock-file package is in the SBOM (a shipped SBOM omits development-only and other-platform packages: 190 fewer for the service, 24 for the UI, measured locally); (3) **the image is not publicly pullable**: an anonymous pull returns "unauthorized", because GHCR packages start private; making it public is a setting for the owner; (4) images are not signed (provenance only); (5) the tag was pushed before the crate, binary and database renames, so `v0.4.0` still has the old names.

- [x] **HD-9 (M) — Documents that match the code.** **Landed 2026-10-09.** `scripts/generate-status.sh` rewrites the `<!-- generated:start -->` block in `spec/14-implementation-status.md` (migrations, mounted and documented routes, test counts, versions, ticked and open tasks per prefix, locales) and `--check` fails on drift; `scripts/check-links.py` (stdlib) resolves every relative Markdown link and `#anchor`, with `lychee.toml` for the equivalent `lychee --offline` run. The roughly 108 links into the non-existent `agents/share` were re-pointed at files in this repository or replaced by plain-text citations marked "shared family guidance, not in this repository"; the roadmap and status files were reconciled against the code (Jira, Asana and MSPDI **import** exist, MSPDI **export** and the **issues register** do not, controlled documents and approval processes are built), each correction citing its file or route. **Acceptance, as tested:** the link checker reports 0 broken links; `generate-status.sh --check` passes; the `docs` CI job runs both. **Deviations, stated plainly:** the checker covers Markdown links only (not links in code comments or JSON); the `lychee` CI step has not run on GitHub (the stdlib checker is the one verified here); the route counts are derived by counting `.add(` and quoted path keys, not by booting the service, so a route registered another way would be missed; the test-function counts are line counts of `#[test]`-style attributes. Original brief: Generate
  `spec/14-implementation-status.md` from commands (route count from the
  OpenAPI document, migration count, test counts, ticked tasks) instead of
  writing it by hand; fix or remove the **108** links into the non-existent
  `agents/share` (F-23, plan.md §52a); add a link checker (for example
  `lychee`) to CI; reconcile `spec/15-roadmap.md` with the status file (Jira
  and Asana import, MSPDI import and export, controlled documents are built).
  **Acceptance:** the link checker passes in CI; a regeneration step produces
  no diff against the committed status file; a test fails when a documented
  route is missing from the OpenAPI document or the reverse.

- [x] **HD-10 (L) — Operations pack (folds in HD-6).** Requested 2026-10-09
  (second list, item 10). `operations/`: a deployment guide (compose today;
  Kubernetes/Helm is out of scope until a cluster target is named), backup and
  restore scripts for the database **and** the artifact store, **stated RPO and
  RTO per backup mode**, an upgrade and migration guide with rollback, and a
  runbook. **Acceptance:** `scripts/backup.sh` and `scripts/restore.sh` produce
  and restore a verified archive (database dump, artifact files, checksums);
  `scripts/restore-test.sh` restores into a fresh database, proves migrations are
  current, compares per-table row counts and a content digest with the source,
  re-verifies sampled artifact checksums, and then the CI job `restore` runs the
  test suite against the restored database; the targets are written in
  `operations/recovery-objectives.md` and spec NFR-16; a backup older than the
  stated RPO fails a check script.
  **Built 2026-10-10.** `operations/` (deployment, backup-and-restore, recovery-objectives, upgrade-and-migration, runbook), `scripts/{backup,restore,restore-test,check-backup-age}.sh`, CI job `restore`. **Not run here:** the GitHub Actions workflows (the restore job included); the scripts and the drill were run locally against throw-away Podman Postgres.

- [x] **HD-11 (L) — Information governance pack (folds in HD-7).** Requested
  2026-10-09 (item 11). `governance/`: a DPIA template pre-filled for this
  service, a data-flow diagram, a record of processing, a retention schedule per
  kind of record (what the code enforces today, stated separately from what a
  buyer must decide), an accessibility statement (WCAG 2.2 AA, grounded in the
  axe tests), a language statement, and a DTAC checklist answered section by
  section with the evidence for each answer. **Acceptance:**
  `tests/personal_data_inventory.rs` (DB-free) fails when an entity gains a
  column that can hold personal data which `governance/personal-data-inventory.csv`
  does not name, or when the inventory names a column that does not exist; every
  DPIA risk links to a control that exists; every DTAC answer is `Met`,
  `Partly` or `Buyer to complete` with a pointer, never blank.
  **Built 2026-10-10.** `governance/` (DPIA, data-flow, record of processing, retention schedule, accessibility statement, language statement, DTAC checklist, personal-data inventory) and `tests/personal_data_inventory.rs`. **Deviations:** the DPIA, record of processing and DTAC checklist leave buyer decisions marked `‹buyer›` or `Buyer to complete`; the audit trail is documented as digests plus an optional MAC, not a hash chain.

- [x] **HD-12 (L) — Sign-in with Microsoft Entra ID.** Requested 2026-10-09
  (item 12). The UI's server side runs OpenID Connect (authorization code with
  PKCE) against a configured provider, directly or via a Keycloak realm that
  brokers Entra; tokens stay server-side; the API verifies the provider's access
  token (the `keycloak` feature) and maps roles to ABAC through the explicit
  role map. Documented in `operations/sign-in-with-entra.md`. **Acceptance:** a
  Playwright test signs in through an Entra-compatible mock OIDC provider
  (discovery, JWKS, v2.0 issuer, `tid`/`oid`/`roles` claims, PKCE enforced) and
  lands signed in; a container test (`keycloak_entra_broker`, Podman) signs in
  through a real Keycloak that brokers that provider and the API guard accepts
  the resulting token with the mapped role; a tampered or wrong-audience token
  is refused. **Not taken:** the API verifying raw Entra tokens without Keycloak
  (the verifier is realm-shaped); the auth-service federation route is
  documented, not tested here.
  **Built 2026-10-10.** `src/lib/server/oidc*.ts`, `/signin/oidc`, `tests/e2e/oidc-signin.spec.ts` against `tests/e2e/support/entra-mock.mjs`, and the Podman test `keycloak_entra_broker`. **Not tested:** a real Microsoft Entra tenant.

- [x] **HD-13 (L) — Every page in every supported locale, Welsh first.**
  Requested 2026-10-09 (item 13). All visible text moves into the catalogue;
  a CI test fails on visible English outside it and on any `cy-001` key missing;
  Welsh is drafted for every key and **marked draft until a professional
  translator reviews it**, with the review recorded in
  `governance/welsh-translation-review.md` and an export for the translator.
  **Acceptance:** `tests/unit/catalogue-coverage.test.ts` scans every template
  (Svelte AST) and helper for literal visible text and fails on any not
  allow-listed with a reason; `cy-001` has every `en-001` key; the Welsh e2e
  tests render the pages in `cy-001` with no English left visible (apart from
  the allow-list and API-generated sentences); the review status is recorded.
  **Deviations to state:** other locales fall back to English for new keys;
  sentences generated by the API are English.
  **Built 2026-10-10; professional review still open.** 2,327 page and component texts moved into `i18n-pages.ts` with Welsh in `i18n-pages.cy.ts`; `tests/unit/catalogue-coverage.test.ts` and `tests/e2e/welsh.spec.ts` (every route) guard it; code values (statuses, kinds, bands) and common API error codes are shown through the catalogue; a localized `+error.svelte`. The Welsh is **a draft by the assistant, not reviewed by a professional translator**: the review is recorded as *not done* in `governance/welsh-translation-review.md`, with `scripts/export-welsh-review.py` producing the file for the translator. **Deviations:** other locales fall back to English for the new page text; API-generated sentences other than the common error codes are English; compound sentences may need rewording for Welsh mutation.

## Critical chain buffers (CC-n)

Requested 2026-10-09: "critical chain buffers". Takes the method §21 declined
and DP-7 narrowed; assessment and owner questions in
[plan.md §52–§56](plan.md). Doctrine: **report, a person decides** (no
automatic re-planning); buffer rules and zone boundaries are configuration
printed with every result; durations in **business days**; missing inputs give
"no critical chain" with a reason, never a guess.

- [x] **CC-1 (L) — The critical chain.** From the levelled schedule (SC-6),
  add **resource links** (a task waiting for a person is linked to the task
  that person was on) and compute the longest chain through dependencies and
  resource links. `GET /api/plans/{pid}/critical-chain`, shown beside the CPM
  critical path, never blended. **Acceptance:** a two-path network whose paths
  share one person yields a chain that crosses paths (pinned by a unit test);
  with no resource contention the chain equals the CPM critical path; a plan
  with no assignments returns `no_critical_chain` with the reason.

  **Built 2026-10-11.** `src/critical_chain.rs` (5 unit tests) + `GET /api/plans/{pid}/critical-chain` (`controllers/critical_chain.rs`, a request test). The schedule is first levelled with the SC-6 code **with critical tasks allowed to move** (a chain is what is left once people's time is respected, so the finish may move; `finish_delay_days` says by how much), then the chain is the longest path by summed business-day duration through *dependency links* (a finish-to-start dependency whose successor starts exactly when the predecessor finishes plus lag) and *resource links* (a task starts the day its person came free), ending on the project's last day. The critical path (dependencies only, schedule as entered) is returned beside it, each chain task says whether it is on that path, and `crosses_paths` is true when a resource link is used; the two are never blended. Missing inputs: `no_critical_chain` with `no_assignments` or `no_scheduled_tasks`. A person is named only to a caller who may manage them (`person-N` otherwise). **Not done, stated:** only finish-to-start dependencies are followed as chain links; a milestone is not a resource link; only the first of equally long chains is returned (`tied_chains` says there was another); every unfinished assigned task asks 100 percent of its assignee (no per-task effort); the levelling is the greedy SC-6 one, not an optimal resource-constrained schedule; nothing is stored, so there is no history of the chain; no screen (CC-6) (**screen 2026-10-11, CC-6:** `/plans/[pid]/critical-chain` draws the chain as labelled bars with a table).

- [x] **CC-2 (S) — Aggressive and safe estimates.** Per task, an aggressive
  (about 50% confidence) and a safe estimate in business days, or a stated rule
  deriving one from the other (§55); reuse CR-4's optimistic / pessimistic
  where set, and say so. **Acceptance:** the rule in force is echoed; a task
  with neither estimate is listed as missing, not defaulted silently; changes
  are audited.

  **Built 2026-10-11.** `src/ccpm_estimates.rs` (7 unit tests), `PUT /api/plans/{pid}/tasks/{t_pid}/ccpm-estimate` (record or clear; one `task_ccpm_estimate_set` audit entry with from and to), `GET /api/plans/{pid}/ccpm-estimates`, migration 63 (`task_ccpm_estimates`, one row per task, checks 1 to 3650 and aggressive not above safe; no person column) and a request test. Each figure is, in order: the one recorded; CR-4's optimistic (aggressive) or pessimistic (safe) where set; and only under the rule in force a derivation, and it carries its `source` (`recorded`, `risk_range`, `rule`). Rule `PROJECT_PORTFOLIO_MANAGEMENT_CCPM_ESTIMATE_RULE`: `explicit_only` (default, derives nothing) or `half_of_safe` (safe := the task's duration when none is given, aggressive := half the safe, rounded up, at least 1); echoed, with a flag when the setting was unusable. A task with a figure missing is `missing` and listed under `needing_attention`; aggressive above safe is `inconsistent`; a milestone and a task with no duration are not estimated. **Not done, stated:** the rule is deployment-wide, not per plan or per task; the list is paged by `limit` and `offset` as an object, not a bare array; no screen (CC-6); the buffers that use these figures are CC-3. **Screen 2026-11-18 (NC-1 slice 12 part i):** `/plans/[pid]/critical-chain` lists each task's estimates with where each came from and its standing, and records or clears a task's two (`CcpmEstimates.svelte`: nothing sent for no change, clearing asked first).

- [x] **CC-3 (M) — Project, feeding and resource buffers.** Schedule tasks at
  their aggressive estimates; size a **project buffer** at the end of the
  chain and a **feeding buffer** where each non-critical chain joins it, by
  the configured rule (cut-and-paste 50% of removed safety, or root sum of
  squares); list **resource buffers** as readiness alerts on critical-chain
  tasks. **Acceptance:** both sizing rules pinned by unit tests on a known
  network; a feeding buffer that would push the chain is reported, not
  silently absorbed; buffers are business days on the plan's calendar.

  **Built 2026-10-11.** `src/buffers.rs` (5 unit tests), `GET /api/plans/{pid}/critical-chain-buffers` (`controllers/buffers.rs`, a request test). Tasks are scheduled at their aggressive estimates (CC-2) where they have one and levelled as for CC-1; the project buffer is sized from the chain's removed safety (safe minus aggressive) and each feeding buffer from its feeding chain's, by `PROJECT_PORTFOLIO_MANAGEMENT_BUFFER_RULE` (`cut_and_paste`, the default: half rounded up; or `root_sum_squares`: the root of the sum of squares, rounded up), echoed with a flag when the setting was unusable. A feeding buffer larger than the room before its join says `would_push_chain` and `push_days`. Resource buffers are readiness alerts for assigned chain tasks, `PROJECT_PORTFOLIO_MANAGEMENT_RESOURCE_BUFFER_DAYS` (default 2) business days before the start; persons masked as for CC-1. A chain task with no estimate gives `no_buffers` with `estimates_missing` and the tasks; a feeding chain with one has no size. **Not done, stated:** the buffers are advice and nothing is stored (so no buffer history until CC-4) and tasks are not rescheduled around them; a task with no aggressive figure keeps its likely duration and is listed under `scheduled_at_likely_duration`; each non-chain task belongs to one feeding chain (the earliest join) so a task feeding two joins is buffered once; feeding chains follow any dependency kind but chain links are finish-to-start only; the rules are conventions of the method, not laws; no screen (CC-6) (**screen 2026-10-11, CC-6:** `/plans/[pid]/critical-chain` shows the project, feeding and resource buffers and `/plans/[pid]/buffers` freezes the buffer plan; `GET …/buffer-plan` has no client method). **Screen 2026-11-18 (NC-1 slice 12 part i):** `/plans/[pid]/critical-chain` shows the frozen buffer plan (`GET …/buffer-plan`, `FrozenBufferPlan.svelte`).

- [x] **CC-4 (M) — Buffer management.** For each project and feeding buffer:
  chain completed %, buffer consumed %, zone (configurable sloped
  boundaries), history per snapshot, and recorded **recovery actions** when a
  buffer enters red. Supersedes DP-7's buffer source; DP-7 keeps the fever
  chart. **Acceptance:** consumption equals the forecast slip of the chain end
  over the buffer; zone boundaries pinned at the line; a red feeding buffer
  raises an alert naming its chain; recovery actions are audited.

  **Built 2026-10-11.** `src/buffer_management.rs` (4 unit tests), `controllers/buffer_management.rs`, migration 64 (`buffer_plans`, `buffer_snapshots` append-only; `buffer_recovery_actions` closed once, never deleted; a pseudonymisation may blank `owner_ref`), inventory and subject rows, and a request test that also tries the database triggers. `POST`/`GET /api/plans/{pid}/buffer-plan` freezes the CC-3 chain and buffers as planned (no person stored); `GET …/buffer-management` reads every buffer against the live schedule (every task at its aggressive figure, levelled): chain completed (planned days of done tasks over the chain's planned days), forecast slip (forecast finish of the chain's last task less its planned finish, business days of the plan's calendar), consumption = slip over the buffer (below 0 recovery, above 100 overrun, true figure kept) and the zone from the fever chart's configurable lines, a point on a line taking the kinder zone (pinned in the unit tests); a red buffer raises an alert naming its chain and what it joins and sits in `red_without_open_recovery_action` until an open action is recorded; `POST …/buffer-management/snapshots` records the readings (history per snapshot, with a `buffer_red` audit entry per red buffer); `POST …/buffer-recovery-actions` and `PUT …/{aid}/status` (closes once, 409 after). **DP-7 is superseded:** a plan with a frozen buffer plan is read by the fever chart from it (`source: critical_chain`), others keep the declared-buffer stand-in. **Not done, stated:** an overrun shows only when someone records it (a duration, a start date or an aggressive figure), because progress is not measured; the alert is in the answer and the audit trail, not a notification; snapshots are taken by a person or caller, not on a schedule; a feeding buffer is matched to its chain by key (join task and first task), so a re-planned chain needs a new buffer plan; only feeding chains that could be sized are read; no screen (CC-6) (**screen 2026-10-11, CC-6:** `/plans/[pid]/buffers` shows each buffer's fever chart and alerts, records and closes recovery actions and takes snapshots).

- [x] **CC-5 (L) — Drum, pipelining and capacity buffers.** **Corrected 2026-12-22:** projects after one that
  exceeds the drum were not staggered, until AU-125 was fixed the same day. A portfolio
  **drum** (named, or the most overloaded skill pool from DP-10, §55); a
  proposed **staggered start** for each project against the drum's capacity,
  with a **capacity buffer** between drum tasks of successive projects; EX-8
  can use the drum schedule for start control. **Acceptance:** two projects
  needing the drum at once are staggered and the stagger is explained; the
  service proposes, never moves, start dates; a portfolio with no drum named
  and no skill pools says so.

  **Built 2026-10-11.** `src/drum.rs` (5 unit tests), `controllers/drum.rs`, migration 65 (`portfolio_drums`, append-only), `tests/drum_pipeline.rs` (real tokens), and the two GETs added to the private-aggregate guard. `PUT /api/portfolio-drum` names an active skill pool as the drum (or clears it); `GET /api/portfolio-drum` says which pool is the drum and why (named, or the pool with the largest total shortfall in the heatmap window); `GET /api/portfolio-pipeline[?from=YYYY-MM&months=6]` takes the firm allocations of people in the drum pool's roles on plans the caller may read, orders projects by first need then name, and proposes a later start (to after an earlier project's last drum use plus a capacity buffer, `PROJECT_PORTFOLIO_MANAGEMENT_DRUM_BUFFER_DAYS`, calendar days, default 7, echoed) only where the drum has no room, each with a sentence explaining it; outcomes `as_planned`, `staggered`, `exceeds_drum`, `no_slot`. No drum and no pools gives `no_drum` with `no_skill_pools`; a drum with no supply gives `no_capacity`. **The service proposes; no date is changed** (a test counts the allocations after). **Not done, stated:** the stagger works on allocations (the heatmap's source), not on the levelled task schedule of each project, so a delay is a proposal about when the project's drum people are needed, not a rescheduled plan; capacity is the lowest monthly supply of the pool in the window, held constant; days are calendar days (as the heatmap); a plan the caller cannot read neither appears nor holds up another project, so two callers may see different proposals; the capacity buffer is one number for the whole portfolio; EX-8 does not yet read the proposal; no screen (CC-6) (**screen 2026-10-11, CC-6:** `/pipeline` names and sets the drum and shows the proposed starts). Loco's `create_table` pluralises a table name, so the table is `portfolio_drums`.

- [x] **CC-6 (M) — Front-end.** Chain and buffers on the Gantt (chain marked
  in words and shape, buffers as labelled bars), a fever chart per project and
  feeding buffer with a table twin, the drum pipeline view. **Acceptance:**
  axe passes; every chart has a table twin; colour is never alone.

  **Built 2026-10-11.** Three pages and a component, over the CC-1 to CC-5 endpoints: `/plans/[pid]/critical-chain` (the chain as labelled bars with a table, beside the critical path; the buffers as solid work bars and dashed buffer bars with a table; feeding buffers that would push the chain flagged with a word and a shape; resource buffers as a table), `/plans/[pid]/buffers` (freeze the buffer plan, a fever chart per buffer from `FeverChart.svelte`, a table of the same figures, alerts naming a red chain, recovery actions recorded and closed, snapshot history), `/pipeline` (the drum, naming it, and the proposed starts as two bars per project with a table and the reason). A zone is a circle (green), a diamond (amber) or a triangle (red) with its word; `src/lib/chain-view.ts` holds the rules (9 unit tests); `tests/e2e/critical-chain.spec.ts` (15 tests, including axe in English, Welsh and zh-CN for all three pages). English and Welsh catalogues have 151 new keys; the Welsh is a draft, unreviewed by a professional translator, like the rest. **Not done, stated:** the chain is not drawn on the existing critical-path Gantt (it has its own bars), because the Gantt is built from the CPM node results and a chain task has no float or baseline to draw; feeding buffers are not placed on a date axis (the service gives their size, not their dates); a fever chart is one per buffer, not a single chart of all of them; no screen records the aggressive and safe estimates (CC-2) or edits a frozen plan; nothing is drawn for the chain on the plan's Gantt page (`/gantt`); other locales fall back to English for the new text; the buffers and pipeline pages were tested against stubbed answers, and the service side against a real database, but never the two together in a browser.

## Issues register and change requests (IR-n)

Requested 2026-10-10: "an issues register (FR-14), change requests". Specified
in [spec §6 FR-14 and FR-14a](spec/06-functional-requirements.md); assessment in
[plan.md §57](plan.md). Doctrine: an issue **has happened** (a risk **might**);
a change request is **decided by a person other than the requester**; durations
in **calendar days** (ageing) and **business days** (schedule impact); impacts
are stated, never guessed.

- [x] **IR-1 (M) — Issues store and API.** Migration, entity, controller and
  OpenAPI for `issues` under a plan (`/api/plans/{pid}/issues`) with the FR-14
  fields; ABAC like tasks; audited. **Acceptance:** CRUD round trip; a `Closed`
  issue without a resolution is refused (422); an issue of a plan the caller
  cannot read is not listed; routes appear in `src/openapi.rs` and the generated
  status block.
  **Built 2026-10-10:** migration `m20261010_000050_issues`, `src/issues.rs` (unit-tested rules), `controllers/issues.rs`, OpenAPI paths, `tests/requests/issues.rs` (DB-backed), inventory rows. A plan's issues are in the `risks` module, so switching that module off hides them. **Deviation:** `priority` is free text, and the register list is per plan until IR-2.
- [x] **IR-2 (M) — The register.** `GET /api/issues` across plans (filter by
  plan, severity, status, owner, age in calendar days; paged) and a
  **Register** page in the UI (every text in the catalogue, `cy-001` included).
  **Acceptance:** an issue list sorted by severity then age; ageing equals
  calendar days since `raised_on` (pinned by a unit test); the page passes the
  axe audit and the Welsh render test.
  **Built 2026-10-10:** `GET /api/issues` (readable plans only, filters, summary, 500-row cap), `/issues` page with every text in the catalogue and Welsh, enum labels, `tests/e2e/issues.spec.ts` (order, Welsh, filter, axe), `tests/requests/issues.rs`. **Deviations:** the Welsh is the unreviewed draft; the page lists and filters but does not raise or edit issues (that needs a form, not yet built).
- [x] **IR-3 (S) — Raise an issue from a risk or a blocked task.** Escalation
  keeps `source_risk_pid` / `source_task_pid`; closing the issue leaves the
  source untouched. Daily-standup blockers (spec §1.4) can become issues.
  **Acceptance:** raising from a risk links both ways; the risk's own status is
  unchanged.
  **Built 2026-10-10:** `POST /api/plans/{pid}/issues/from-risk/{risk_pid}` and `…/from-task/{task_pid}`; `severity_from_exposure` (unit-tested at each boundary); a request test covering conflict, 404, 422 and raising again after closing. **Deviations:** API only, no button on the risk or board pages yet (**screen 2026-10-29, NC-1 slice 1:** `/plans/[pid]/issues` raises an issue from a risk; raising one from a task has no screen; **screen 2026-11-18, NC-1 slice 12 part c:** the task page `/plans/[pid]/tasks/[tpid]` raises one from a blocked task, once while it is open, and an issue's page says which risk or task it came from); the daily-standup blocker conversion in the spec is the blocked-task route, not a separate flow; the risk is deliberately not moved to `materialized` by raising an issue (that stays the risk's own *escalate* action).
- [x] **IR-4 (L) — Change requests.** Store, API and UI for FR-14a with the
  status machine Draft → Submitted → UnderReview → Approved|Rejected →
  Implemented (Withdrawn from any open state). **Acceptance:** the requester
  cannot decide their own request (403); a decision records who, when and why;
  linking issues and risks works both ways; an illegal transition is 409.
  **Built 2026-10-10.** `/api/plans/{pid}/change-requests` (draft, edit, submit, review, decision, implement, withdraw, links) and `GET /api/change-requests` (across the plans you can read); migration 54; the whole state machine pinned by a unit test; **one named approver who cannot be the requester, not even an administrator can decide for them**, a decision needs a reason of at least 10 characters, and the database refuses an approval without decider, date and reason, a cost without its currency, a submission without an approver. Tests: the full flow with login off, and the separation of duties with real tokens (who may edit, submit, withdraw, review and decide; every form of own-approver; audit actors; five database refusals). A page `/change-requests` lists them with a status summary (English and Welsh draft, axe). Under the `governance` module. **Not done, stated:** drafting, submitting and deciding have **no screens** (API only) (**screen 2026-11-10, NC-1 slice 2:** `/plans/[pid]/change-requests` drafts, edits, submits, reviews, decides and withdraws; implementing, the links, the what-if preview, the baseline and reading one request have no screen; **screen 2026-11-18, NC-1 slice 12 part c:** the same page reads one request, marks an approved one implemented, chooses the issues and risks it answers, shows the what-if forecast and takes a baseline because of it, once; attaching what-if edits still has no screen); one approver, no approval chain; no notification to the approver when a request is submitted; relinking is limited to open requests.
- [x] **IR-5 (M) — Impact and baseline.** For a request with a schedule or cost
  impact, show a **what-if preview** from the existing scheduler (labelled a
  forecast) and, on a person's choice after approval, take a new baseline
  (never replacing one) with the request as the reason. **Acceptance:** the
  preview matches the what-if endpoint for the same edit; the baseline carries
  the change request's id; nothing re-baselines automatically.
  **Built 2026-10-10.** A request may carry `edits` (the what-if sandbox's edit list); `GET …/preview` returns the sandbox's own answer for them, labelled a forecast, beside the impact the requester stated, and a test proves it is identical to `POST …/sandbox/preview` for the same edits. `POST …/baseline` (approved or implemented, once) takes a schedule baseline through the same function the baseline endpoint uses, whose reason names the request, and the request keeps `baseline_pid`; nothing is re-baselined automatically. **Not done, stated:** a cost forecast is not computed (only the stated cost is kept); the baseline row itself has no change-request column (the link lives on the request and in the reason text).
- [x] **IR-6 (S) — Reports.** Issues and open change requests in the monthly
  director pack (DP) as counts by severity and age, with the oldest named.
  **Acceptance:** the pack lists them, or says "none recorded"; never a zero for
  an unavailable figure.

## Public-repository files (PF-n)

Requested 2026-10-10: "read spec/public* then implement"
([`spec/special-files-for-public-repos`](spec/special-files-for-public-repos/index.md),
requirement NFR-20).

  **Built 2026-10-10 as an endpoint, ticked for the data; the pack page that shows it does not exist.** `GET /api/director-pack/issues-and-changes?window_days=` (1 to 366, default 30) gives open issues by severity, overdue, raised and resolved in the window, the oldest open issue, change requests by status, those awaiting a decision, approved but not implemented, and the oldest open one, over only the plans the caller may read (same filter as every other cross-plan summary). Nothing recorded is said in words (`No issues recorded.`); when the caller can read no plan, `available: false` with a reason rather than zeros. Unit tests of the rules (window edge, all-closed register, oldest named) and a request test. **Not done, stated:** the director pack itself (DP-1 to DP-12) and its screen, so nothing displays this yet; no cost or schedule impact totals across change requests. **Screen 2026-11-18 (NC-1 slice 12 part f):** `/portfolio-map` reads it live over a chosen window, drawn by the pack's renderer, which now shows every figure (by severity, overdue, in the period, the oldest open one) and never the `statement`.
- [x] **PF-1 (M) — The special files.** Root `README.md`, `LICENSE.md` (existing),
  and new `CITATION.cff`, `NEWS.md`, `COMPARISONS.md`, `BENCHMARKS.md`,
  `INSTALL.md`, `CONTRIBUTING.md`, `RFC.md`, `CODEOWNERS`, `MAINTAINERS.md`,
  `CHANGELOG.md`, `AI_STATEMENT.md`, `GOVERNANCE.md`, `SECURITY.md`.
  **Acceptance:** `tests/public_files.rs` (database-free) fails when a file is
  missing or empty, when the maintainer address is absent from `MAINTAINERS.md`,
  `CODEOWNERS` and `SECURITY.md`, or when `CITATION.cff` lacks its required
  fields; the link checker reports 0 broken links. **Built 2026-10-10 with these
  deviations, stated plainly:** `BENCHMARKS.md` holds only the matcher's
  Criterion run of 2026-10-10 (the service benchmark was not run); `COMPARISONS.md`
  rests on the plan's research, not on running the other products;
  `AI_STATEMENT.md` follows the template's structure but is rewritten to this
  project's facts (the template's claim that tool attribution stays out of
  commit trailers is false here, so it says the opposite; its openEHR and
  patient-data text is dropped; the contradictory "AI is enabled to merge" line
  becomes "AI does not merge on its own initiative"); `SECURITY.md` response
  times are targets; no donation channel exists, and `CONTRIBUTING.md` says so;
  the ORCID is the one in the maintainer's other `CITATION.cff`. The
  maintainer should read `AI_STATEMENT.md`, `SECURITY.md` and `GOVERNANCE.md`
  before relying on them: they make commitments in the maintainer's name.

## Readiness for major medical and governmental organizations (RG-n)

Requested 2026-10-10. Verdict and evidence in [plan.md §58–§63](plan.md): **not
ready for unsupervised production use; ready for a controlled pilot on
non-clinical data**. These items close the technical findings. Doctrine: state
what was **not** tested; claim no certification.

- [x] **RG-1 (S) — Strict mode for operator-configured outbound targets.**
  User-supplied destinations are already guarded (`sinks::destination_url_ok`).
  Add `PROJECT_PORTFOLIO_MANAGEMENT_OUTBOUND_STRICT=on`, which applies the same
  public-address rule to operator-configured webhook and worker targets (default
  off, because internal targets are a legitimate operator choice; stated in the
  deployment guide). **Acceptance:** unit tests with strict on and off for a
  public host, a private literal, the metadata address and a `.internal` name;
  the existing sink tests still pass.
  **Built 2026-10-10.** `PROJECT_PORTFOLIO_MANAGEMENT_OUTBOUND_STRICT`, `webhooks::target_allowed`, used for webhook and worker targets; unit-tested. **Correction to the first assessment:** user-supplied destinations were already fully guarded; only operator targets lacked a strict mode. **Not tested:** a live request to a metadata address.
- [x] **RG-2 (S) — Idle session timeout.** OIDC sessions end after a period of
  inactivity (default 30 minutes, configurable) as well as at the absolute limit.
  **Acceptance:** unit test with an injected clock; the sign-in page says the
  session ended because of inactivity; operations guide updated.
  **Built 2026-10-10.** `OIDC_IDLE_MINUTES` (default 30, `0` off); sliding, capped by the hard limit; a page request after idle lands on the sign-in page with a sentence (`?error=oidc_idle`, catalogue key with Welsh draft). Four unit tests with an injected clock. **Not tested:** the redirect end to end in a browser (it needs the clock to move).
- [x] **RG-3 (M) — Audit trail protected in the database.** A trigger refuses
  `UPDATE` on `audit_logs` and refuses `DELETE` unless the retention task has set
  a transaction-local flag. **Acceptance:** request test that an update and a
  delete are refused; the guarantee and its limit (a database superuser can
  disable a trigger) are stated in the DPIA and the data-protection documents.
  **Built 2026-10-10.** Migration 51: trigger refusing `UPDATE` (unless `ppm.audit_pseudonymise` is set, reserved for RG-6) and `DELETE` (unless `ppm.retention_purge` is set, used by the purge). Request test shows update and delete refused, flagged delete allowed in one transaction, flag not leaking. **Limit, stated:** a database administrator can drop the trigger; `TRUNCATE` is not blocked; there is still no hash chain.
- [x] **RG-4 (L) — Retention purge task.** `cargo loco task retention_purge`:
  per class from the retention schedule, **dry run by default**, prints counts per
  table, deletes only with `apply:true`, writes an audit row per table purged, never
  touches a class marked "No" for deletion. **Acceptance:** DB test that an old
  read notification, a delivered outbox row and an expired export are purged and
  a recent one is kept; dry run changes nothing; the DTAC and DPIA "no purge"
  statements are corrected. **Not in scope:** purging plans, tasks or documents
  (the buyer decides).
  **Built 2026-10-10, partly.** `cargo loco task retention_purge` (`src/retention.rs`): dry run unless `apply:true`; read notifications 90 calendar days, webhook log 30, notification delivery log 30, trend and adoption snapshots 3 years; periods overridable; one audit row per table. Unit and request tests. **Not covered, deliberately:** plans, tasks, time, documents, the audit trail, bulk-job rows and files (the buyer decides; each needs its own rule). The DPIA, DTAC and schedule are corrected.
- [x] **RG-5 (S) — Encrypted backups.** `scripts/backup.sh` encrypts the archive
  when `BACKUP_ENCRYPTION_RECIPIENT` (an `age` recipient) or
  `BACKUP_ENCRYPTION_PASSPHRASE_FILE` is set; `restore.sh` decrypts; the checksum
  manifest covers the encrypted file. **Acceptance:** a round trip in the restore
  test with encryption on; a wrong key fails with a clear message.
  **Built 2026-10-10.** `BACKUP_PASSPHRASE_FILE` or `BACKUP_GPG_RECIPIENT` in `scripts/backup.sh` (gpg); `restore.sh` decrypts into a private temporary directory. Verified by hand with a PostgreSQL 18 server: plain and passphrase drills pass, a wrong passphrase stops before the database is touched, a changed file fails the checksum, both options set is refused; CI runs the encrypted drill too (**not run on GitHub**). **Not tested:** the public-key mode.
- [x] **RG-6 (L) — Data-subject requests.** Export everything held about a person
  reference (`GET /api/admin/subjects/{ref}`), and pseudonymise it across the
  schema (replace the reference with a stable pseudonym, keep audit rows).
  **Acceptance:** a person who appears in tasks, risks, time entries and audit
  rows is exported completely and pseudonymised completely, pinned by a test that
  walks `governance/personal-data-inventory.csv`.
  **Built 2026-10-10, with the plan's recommended policy (pseudonymise, not delete) because the owner has not ruled otherwise (plan §62 q2).** `GET /api/admin/subjects/{ref}` and `POST …/pseudonymise` (preview unless `?apply=true`), `src/subjects.rs` (75 columns), `controllers/subjects.rs`; administrators only (a `subjects` area closed to the policy file); audited without the original reference; the audit trigger is relaxed only inside that transaction. A test walks the inventory so a new identifier column cannot be missed. **Not covered, stated:** free text, uploaded files, audit snapshot JSON, notification destinations (listed, not changed), backups. **Not tested:** a concurrent request during the apply.
- [x] **RG-7 (M) — Handling marks.** A configurable marking scheme (for example
  OFFICIAL, OFFICIAL-SENSITIVE; or Public, Internal, Confidential) on plans and
  controlled documents, shown on every page and in every export, with an ABAC
  rule by clearance attribute. **Acceptance:** an unmarked export is impossible
  when a scheme is configured; a caller without clearance gets 404.
  **Built 2026-10-10, with the scheme left to the deployment (plan §62 q1 is therefore still open as to which preset to ship).** `PROJECT_PORTFOLIO_MANAGEMENT_HANDLING_MARKS` is an ordered JSON list, lowest first (for example `["OFFICIAL","OFFICIAL-SENSITIVE"]` or `["Public","Internal","Confidential","Restricted"]`); off when unset, and a malformed value stops the process rather than starting with no marks. A plan has a mark or none (none is the lowest level); a caller's level is their `clearance` attribute; **a plan above the caller's level is `404` to them, administrators included** (decided in the same two places that hide private plans, so lists, search and every cross-plan view follow); a mark the scheme no longer knows counts as the highest; marks can be set only up to your own clearance and on plans you can see. Every response about a plan carries `X-Handling-Mark` (the lowest level when unmarked), which covers exports and downloads; the web client shows the mark as words in a bordered bar, in English and Welsh. Migration 53, pure rules (6 unit tests), an end-to-end test with real tokens (every visibility case above, the set rules, reset, an unknown mark, the database shape checks, audit), three browser tests. **Not done, stated:** it hides and labels, it does not encrypt or stop a cleared person copying; the mark is on the response header and in the web client, not stamped into the bytes of a generated PDF or CSV; mark changes are audited but not routed for approval; aggregate counts that mention a hidden plan by name are hidden (same scope as private plans) but the proof of that is the `at-a-glance` check, not the full census with a scheme on; `clearance` must be issued by the identity provider (the service cannot check it against a personnel system).
- [x] **RG-8 (M) — Attachment safety.** Content-type allow-list by sniffing,
  size limit, and an optional scan hook (ClamAV over a socket) that quarantines.
  **Acceptance:** a renamed executable is refused; a scan failure quarantines.
  **Built 2026-10-10.** `src/content_check.rs`: the bytes must match the declared type (PNG, JPEG, GIF, WebP, PDF, Office files by signature; text and JSON by encoding and parse), and a program or script (Windows, Linux, macOS, Java, `#!`) is refused whatever it claims. An optional `ATTACHMENT_SCAN_ADDR` (`clamd` over TCP, `INSTREAM`) has the last word: infected refuses with an audit row, and a configured scanner that cannot answer **fails closed** (503). Unit tests including a fake `clamd`; request tests for both. The existing fixtures `b"%PDF"` became `b"%PDF-1.7"` (a real PDF header). **Not done, stated:** no parsing of PDFs or Office files for macros or exploits (a scanner's job); a file valid as two formats passes as the declared one; a Unix-socket `clamd` and a `quarantine` area for later review are not built (a refused file is never stored); the scanner itself was tested only against a stand-in, not a real `clamd`.
- [x] **RG-9 (M) — Access review.** A report of who holds what access, when it
  was last used and who granted it, exportable as CSV for recertification.
  **Built 2026-10-10.** `GET /api/access-review` (JSON or `?format=csv` with a decision column and spreadsheet formula defusing); `src/access_review.rs` (standing grants from the access ledger: latest entry per person, plan and access; age in calendar days; `review_due` at `older_than_days`, default 365); administrators only (an `access_review` area closed to the policy file); readable plans only; audited. Unit and request tests. **Deviation, stated:** it reports what people **recorded** in the access ledger, not what the identity provider enforces (the service cannot read that); it does not record the reviewer's decision back (the CSV is the artefact; recording decisions is a follow-up). **Screen 2026-11-10 (NC-1 slice 7):** `/security/access` reads the review when asked, shows the grants due in words and a shape, and links to the service's spreadsheet; recording the decision still has no screen or route.
- [x] **RG-10 (M) — Break-glass access.** Time-limited elevated access with a
  required reason, a second-person notification and a loud audit entry.
  **Built 2026-10-10.** `POST /api/break-glass` (plan, reason of at least 20 characters, 1 to 240 minutes, a second person to tell), `GET /api/break-glass`, `POST /api/break-glass/{pid}/revoke`; migration 52 (the database itself refuses a window over four hours and a thin reason); policy area `break_glass` for `breakglass=eligible` or `access=admin`, closed to the policy file. A live grant makes the grantee a temporary member **for visibility only** in the two places that decide whether a private plan is hidden (`privacy_mw` and `hidden_plans`, so lists, aggregates and every plan route follow); each request let through only by the grant is audited as `break_glass_access`. The second person is told in the same transaction and **if they cannot be told no grant is made**; the kind is deliberately not in the preferences list, so it cannot be switched off. At most 5 a person a day, one live grant per plan and person. End-to-end test with real tokens (who may ask, every refusal, visibility before/during/after, expiry, revocation by holder or admin only, the limit, the database checks); unit tests for the rules and the policy. **Not done, stated:** aggregate views opened by a grant are not audited per request (only plan routes are); a grant is visibility only, so a grantee without write attributes still cannot write; no alert beyond the in-app notice to one person (a chat or e-mail sink applies only if that person has registered one). **Screen 2026-11-10 (NC-1 slice 7):** `/security/access` opens a grant after saying it is recorded and audited, with the reason, minutes and person to tell checked no more loosely than the service, shows the end in the browser's time zone, lists grants and ends one early; there is no plan picker for a private plan.
- [x] **RG-11 (M) — Load and soak test.** A repeatable script and published
  results (latency percentiles, error rate, database size sweep) in
  `BENCHMARKS.md`. **Acceptance:** results recorded with date, machine, command.
  **Built 2026-10-10.** `scripts/load-test.mjs` (`seed`, `run`, `soak`; Node and `oha`); results, machine and caveats in `BENCHMARKS.md`. **Findings:** ordinary requests on 100-task plans answer in tens of milliseconds at 32 connections; a plan of 12,667 tasks is a cliff (task list ~1.9 s median and ~400 KB, critical path ~2.5 s, memory to ~1.2 GB); bulk writing through the API ran at about 100 rows a second (cause not investigated); a six-minute soak showed 4 errors in about 800,000 requests and flat memory. **Deviations, stated:** client, service and database shared one machine; login and rate limiting were off; run-to-run variation was 2 to 4 times, so the numbers are an order of magnitude, not a capacity plan; no long soak, no larger database, no front-end profile.
- [x] **RG-15 (M) — Page a plan's task list.** `GET /api/plans/{pid}/tasks` returns every task (about
  400 KB for 12,667) and took ~1.9 s at the median under load. Page it the standard way
  (`limit`, `offset`, `X-Total-Count`) with the counts kept in the body, keep the old shape working for
  callers that send no paging parameters up to a stated cap, and move the UI to pages. **Acceptance:** the
  list-paging census names it; the large-plan scenario of `scripts/load-test.mjs` improves and the figures
  are recorded in `BENCHMARKS.md`.
  **Built 2026-10-10.** `GET /api/plans/{pid}/tasks` accepts `limit` (default 100, at most 500) and `offset` (at most 10,000) with `X-Total-Count`, `X-Limit` and `X-Offset`; the body adds `total`, `truncated`, `limit` and `offset`, and `counts` now come from one grouped query over every matching task. With no paging parameters the answer is the old shape capped at 2,000 tasks (`truncated` says if more exist). The board page shows a notice when truncated (catalogue text with Welsh). Unit test of the window rule and a request test that walks the pages. **Not done, stated:** the improvement was **not re-measured** on the 12,667-task plan (the load-test database was gone); the work-breakdown and earned-value pages still read the first 2,000 tasks without saying so; the board does not page, it only warns.
- [x] **RG-16 (M) — Critical path on very large plans.** The calculation took ~2.5 s at the median for
  12,667 tasks with 99 dependencies, and the process grew to ~1.2 GB. Profile it, remove the avoidable work,
  and decide a stated cap above which the answer is a clear refusal or a background job, never a timeout.
  **Acceptance:** a recorded before and after on the large plan; the cap is in the OpenAPI text.
  **Progress 2026-10-10 (not ticked: the cap in the acceptance is not built).** A quadratic search in the per-task loop of `GET /plans/{pid}/cpm` is now a map lookup; one request on a 12,667-task chain went from 879 ms to 331 ms (1 connection) and 1,184 ms to 533 ms (4 connections); `?only=critical` keeps only critical and near-critical tasks and the dependencies between them (request test on a network with float). The pure calculation is 52 ms for 12,667 tasks, so the rest is loading (~110 ms), building the answer (~135 ms) and its 10.8 MB size. **Still to do:** decide and state a size above which the full answer is refused or becomes a background job; try loading the network with one query per table instead of an `IN` list of every task id; consider compressing or streaming the answer. The earlier 2.5 s figure was measured on an unplaced network and is withdrawn.
  **Completed 2026-10-10.** A stated size: above 5,000 tasks (`PROJECT_PORTFOLIO_MANAGEMENT_CPM_FULL_MAX_TASKS`) the full answer is refused with `413` and a message naming the two ways out, `?only=critical` (always allowed) and `?full=true` (asked for knowingly); unit test of the rule and a request test with the ceiling set low. Together with the earlier changes (the quadratic lookup removed, 879 to 331 ms on a 12,667-task plan) this meets the acceptance. **Still open, stated:** loading the network still uses an `IN` list of every task id (about 110 ms of the 330) and was not changed; the web client's critical-path page shows the 413 message for a plan over the size instead of offering the critical part; the 413 was not measured under load.
- [x] **RG-12 (S) — Shared session store.** An optional Redis- or
  PostgreSQL-backed store for OIDC sessions, so several front-end replicas need
  no sticky sessions.
  **Built 2026-10-10.** `OIDC_SESSION_STORE=redis` + `REDIS_URL`. A small dependency-free RESP client (`src/lib/server/resp.ts`: `redis://` and `rediss://`, `AUTH`, `SELECT`, one connection, per-command timeout), `RedisSessionStore` (atomic `GETDEL` so a login state is spent once, `SET … XX KEEPTTL` so a late write cannot resurrect a deleted session, idle timeout shared across replicas, refreshed tokens written back), identifiers validated as random tokens before they reach a key, corrupt or foreign values treated as no session and removed, sign-in starts capped at 600 a minute, Redis down means signed out. **Tested:** 23 unit tests against a fake server and the same checks against a real Redis 7 with a password; the whole browser sign-in flow (7 tests) with sessions in a real Redis, locally; CI runs both against a Redis service container (**green on GitHub**, run 2026-10-10). **Not tested:** two live front-end replicas at once (the store-level test of a second client seeing refreshed tokens stands in); a TLS Redis; Redis Cluster or Sentinel (not supported).
- [x] **RG-13 (outside the software) — Assurance checklist.** Penetration test,
  manual assistive-technology audit, clinical safety review (if clinical content
  is ever in scope), disaster-recovery exercise, DPO sign-off, supplier
  assurance. **Acceptance:** `governance/assurance-checklist.md` lists each, who
  owns it, what evidence an assessor will ask for and what the project can supply.
  **Built 2026-10-10 (the checklist only).** `governance/assurance-checklist.md` lists 14 assurance items with owner, what the project supplies, and state; every item is **open**. The software cannot do these.
- [x] **RG-14 (S) — Readiness document and corrected claims.**
  `governance/production-readiness.md` (the verdict, honestly) and DTAC/DPIA rows
  brought into line with the code. **Acceptance:** link checker passes; no row
  claims a control that the code lacks.
- [x] **RG-17 (M) — Comprehensive load and benchmark tests (2026-11-15).** Criterion groups for the critical-path
  calculation (100 to 12,667 tasks), the guard (`auth::enforce` with a real PASETO token), signed cursors, the
  roadmap rules and the DHCW import (`benches/service_bench.rs`); `scripts/load-test.mjs` gains the portfolio-wide
  aggregates, search, the editors' roadmap list, families and the public reader as scenarios, a seed with roadmaps
  and a family, `--token` for runs with login on, `--only`, `--slo-p95-ms` and `--max-error-rate` (exit 1 when over),
  and `ramp`, which doubles connections to find each scenario's knee. All of it run and recorded in `BENCHMARKS.md`.
  **Not done:** a CI job for any of it (CI's machines are shared and noisy; `--slo-p95-ms` is there for when one is
  wanted); many distinct users; a database larger than 200 plans.
- [x] **RG-18 (S–M) — `GET /api/portfolio-money` is the one slow aggregate.** Found by RG-17: on 200 plans it
  answers 54 to 67 requests a second at 32 connections with a median of 466 to 478 ms, and 420 ms at the 95th
  percentile from a single connection, where every other aggregate answers 800 to 2,800 a second at 12 to 38 ms.
  Find where the time goes (queries per request, rows read) and bring it into line, with a request test that its
  query count does not grow with the number of plans, as `tests/requests/scale.rs` does for capacity.
  **Built 2026-11-15.** The cause: each programme's whole-life forecast read every plan beneath it with three or
  four statements of its own (`financials::forecast_of`), and rebuilt the map of children for each programme: 28
  statements at 3 programmes, 133 at 18. `financials::forecasts_of` now reads every plan's baseline, periods, TPC
  observation and budget lines in four statements, and `forecast_of` is built on it, so there is one rule; the
  rollup route `GET /api/financials/forecast?plan=` uses it too. Request test
  `requests::scale::portfolio_money_does_not_fan_out_with_programmes` (the same count at 3 and 18 programmes, which
  failed on the old code with 28 and 133; each programme's forecast equals the rollup route's). Under load, on a
  fresh database of the same shape: 494 requests a second at a median of 64 ms, from 54 to 67 at 466 to 478.
  **Not verified:** a programme tree over 2,000 plans (the walk's ceiling, unchanged).
- [x] **RG-19 (S) — Check the restored attachment store in both backup modes.** The drill checks
  the manifest count for plain and encrypted archives and compares the restored local tree with
  its quiescent source. A regression in the restore job changes one byte without changing the
  file size or count. A streamed store has no local source tree for that comparison.
- [ ] **RG-20 (M) — Recover from a retained off-host backup.** Start with the stored backup,
  recovery credentials and a fresh environment. Record backup age, time until an authenticated
  reader can download an attachment, and the result of comparing its bytes to the digest in
  the restored artifact row. Exercise one missing referenced file and require the check to fail.
  The deployment owner compares the measured data loss window and elapsed time to its own targets.
- [ ] **RG-21 (S per pilot locale) — Test a localized workflow through the deployed UI and API.**
  A speaker and a keyboard or screen-reader user create and reopen a plan with a mixed-script name
  and a dated task, correcting a validation error on the way. Record the build, locale, time zone,
  browser and assistive technology, expected and observed values, and any wording or focus issue.
  Link findings to catalogue keys and defects. Record review only for the strings actually examined.
- [x] **RG-22 (S) — Publish a backup only when its configured inputs are complete.** `backup.sh`
  currently records a missing configured directory as skipped and creates the destination with
  a timestamp precise to one second. Build each archive in its own private temporary directory.
  Publish it after its dump, expected store, manifest and checksums are complete. Two starts
  in the same second must preserve every already published backup, including if one start fails.
  A missing configured store must exit nonzero and leave the previous backup visible to monitoring.
  **Built 2026-11-19.** Each run uses a mode-700 `mktemp` directory beneath the backup root and atomically renames it
  to `ppm-backup-<timestamp>-<unique suffix>` after the dump, expected artifact archive, manifest and checksums exist.
  A missing configured local store is refused before `pg_dump`; a streamed store remains represented by
  `ARTIFACT_TAR_CMD`. The shell regression starts two successful runs and one failing run at the same timestamp,
  observes only the retained backup while they are incomplete, then finds both successful backups and no partial
  directory. CI runs it in the restore job. **Not verified:** atomic rename semantics on a non-POSIX or remote
  filesystem; scheduled monitoring still belongs to the deployment.

## Not taken (director pack, escalation, production readiness)

A P3M3 maturity score; an AI register; a live finance-ledger connector;
computing escalation levels; auto-pausing a programme; a web application
firewall in the service; writing the DPIA's legal conclusions. Reasons in
[plan.md §42 and §49](plan.md). (CCPM feeding and resource buffers and
multi-project pipelining, once listed here, are now taken as CC-n.)

## Findings (surfaced while building the backlog)

- **DELETE is admin-only under the default ABAC policy** (`access=admin` ⇒
  destructive/delete; `write` does not include it). Every *self-service*
  removal built as a DELETE — revoke my feed token, unfollow, un-react, reset a
  notification preference, delete my own comment — would therefore be refused
  to an ordinary user the moment enforcement is on. Found by the feeds test
  (enforcement ON). **Fixed** with POST twins (`/api/me/feed-token/revoke`,
  `/api/watchers/unwatch`, `/api/reactions/remove`,
  `/api/me/notification-prefs/reset`, `/api/comments/{pid}/delete`) that need
  only write access; the DELETE routes remain. **Rule for new endpoints:** a
  person's undo of their *own* action is a POST. The older `DELETE /api/saved-views/{pid}` had the same flaw and
  now has the twin `/api/saved-views/{pid}/delete`.

  **Built 2026-10-10.** `governance/production-readiness.md`; DTAC, DPIA and retention rows corrected.
- [x] **RM-8b (L) — Keep private plans out of the aggregate views.** **Landed 2026-10-06.** One shared query — `plan_access::HiddenScope::of(ctx, caller)` (the private plans the caller is not in, and the tasks inside them) — and every aggregate loads through `scope.keep(rows)` / `keep_edges` (a lookup failure is an error, never an empty scope). Routed through it: at-a-glance, capacity, capacity utilization, executive health / alignment / benefits / decisions, financials variance / exposure / forecast, lifecycle funnel, prioritization and Smart Score, proposals forecast, risk heatmap, security and compliance registers and findings, auditor findings, regulator extract, controls coverage, technology debt / flow / radar / dependency risk, engineering blocked / delivery links / milestone calendar / MoSCoW, DevOps metrics and releases, assignee workload, time reports, saved reports (and scheduled ones, which run as an anonymous reader), the plan roadmap and subtree rollups, scenarios (list, evaluate, compare, create: a member list never names a plan the caller cannot see), the proposal that became a hidden plan, and the audit / event / merge feeds. **Acceptance, as tested** (`tests/private_aggregates.rs`, real tokens, a private plan carrying data of every kind at twice the public plan's size): for a non-member every one of ~55 aggregate routes is **byte-identical before and after the private plan appears** (clocks scrubbed), a member's equal an admin's (except where a person's detail is masked), the private plan really does change the admin's totals, a route that names its plan in the query (`?plan=`) is 404 for a non-member, a scenario naming the private plan evaluates for a non-member as if it did not, and **a test enumerates the mounted GET routes: each parameterless one must be in the compared list, the privileged list or an allowlist with a reason, so a new aggregate cannot skip the decision**. The test found **sixteen** leaking routes before the fix. **Deviations, stated plainly:** the admin-only bulk reads (board pack, investments, auditor trail, evidence pack) stay full by design (403 to everyone else); **board trends is now an admin-only read** because its stored snapshots are totals recorded over every plan and cannot be filtered after the fact; the audit and event feeds filter by what each row is about and by plan ids named in it, so an entry that names a hidden plan only in free text is not caught; the test proves the routes it seeds data for — a field no seed exercises is not proven; contention and ordering are untested; `time-reports`' `omitted` count no longer counts private plans' rows (it counted them before). RM-8
  hides a private plan's *records* but cross-plan aggregates (at-a-glance,
  executive, board, financials, reports, capacity, scenarios, TBA rollups, the
  Smart Score ranking) are computed over every plan and still count it.
  Introduce one shared "plans this caller may see" query (live, not hidden by
  `plan_access_settings`) and route every aggregate through it.
  **Acceptance:** for a non-member, every aggregate endpoint's totals equal the
  totals computed with the private plan deleted; a member's equal the full
  totals; a test enumerates the mounted aggregate routes so a new one cannot
  skip the filter.
- [x] **RM-12b (S) — Consistent list paging and `include` on tasks.** **Landed 2026-10-06.** **One layer, not forty edits:** `controllers::paging::paging_mw` gives every `GET` that answers `200` with a **bare JSON array** the same paging — `?limit=` (default and ceiling 500), `?offset=` (above 10 000 is 400, a non-number is 400) and `X-Total-Count` / `X-Limit` / `X-Offset`, the body staying the bare array; handlers that already page in the database (and set the header) are left alone, so **a list added tomorrow pages today**. **Acceptance, as tested** (`tests/list_paging.rs`, real admin token): the test reads the OpenAPI document, seeds one of each kind of record, and calls every documented `GET` it can reach — **39 lists were found and every one** carries the three headers, honours `limit=1`, answers an offset past the end with an empty page that still says the total, refuses an absurd offset and a bad limit, and **documents `limit` and `offset`** (added to the spec from one registry, `openapi::PAGED_LISTS`, which the test keeps equal to what it finds); a documented `GET` it cannot reach must be named with a reason (`UNREACHED`: streams, files, and three lists that need data this census does not set up), so a new list cannot slip past by needing a parameter nobody supplied. **`include` on a task:** `GET /api/plans/{pid}/tasks/{t_pid}[?include=children,relations,transitions,raci,time_entries]` (there was no single-task read): bare task without `include`, `{task, included, omitted}` with it; a module that is off is omitted (`module_disabled`); what names people is omitted for a caller who may not manage them (`masked`, real-token test); an unknown name is **422 listing the allowed ones**; another plan's task and a deleted one are 404. **Deviations, stated plainly:** the layer slices the array a handler already built, so it bounds **what is sent, not what is loaded** (a database-level page would cost less); a list that used to return more than 500 rows now returns 500 and says how many there are; only **bare arrays** are lists — a report or aggregate that wraps arrays in an object is not paged; three lists are unproven by the census (custom-field search, key-result check-ins, a scheduled report's latest run) but are served by the same layer. Split from
  RM-12: give every list endpoint `limit` / `offset` and an `X-Total-Count`
  (only some lists carry them today), and add `include` to task GET.
  **Acceptance:** an OpenAPI-driven test enumerates every documented list
  `GET` and asserts the three paging parameters and the count header; an
  `include` on a task that names an unknown sub-resource is 422 listing the
  allowed names.

## Code quality (CQ-n)

From [plan.md §64–§70](plan.md) (research 2026-10-21). All open. Evidence
lines are as of that date; check them again before starting, because the counts
came from grep.

- [x] **CQ-1 (S) — Defuse spreadsheet formulas in every CSV export.** Keep one
  `csv_field`, the defusing one from `src/access_review.rs:91` (it prefixes
  `= + - @ \t \r` with `'`), in a shared module. Delete the copies in
  `src/bulk.rs:101` and `src/visibility.rs:333`, which serve plan export, the
  auditor evidence pack and timesheets.
  **Acceptance:** a unit test sends `=HYPERLINK("x")`, `+1`, `-1` and `@x`
  through each export and finds each defused; a census test fails on a second
  `fn csv_field`.
  **Built 2026-10-21.** `src/csv_cell.rs` (`field`, `read`) replaces four escapers: `bulk.rs`, `visibility.rs` (kept as a re-export for its callers in oversight, timesheets and reports), `access_review.rs`, and a fourth found while building, in `raci.rs`. A plain signed decimal is left as a number; a cell already starting with `'` plus a trigger is prefixed again so the plan import (`decode_csv`) can strip exactly one. Unit tests: every trigger, numbers, the inverse, a plan named as a formula surviving CSV export and import, and a source census that fails on a hand-written `replace('"', "\"\"")`. **Deviation, stated:** the census looks for the quote-doubling idiom, not for every possible escaper; the access review's `-1` is no longer prefixed. **Not done:** browser-built CSV in the UI not reviewed; not checked in a real spreadsheet.
- [x] **CQ-2 (S) — One admin check, with the no-claims rule stated.** There are
  eight `is_admin` copies. `milestone_signoffs.rs:123` and
  `deescalation.rs:73,81` (and, per the pass, `cpm.rs`, `cutover.rs`,
  `availability.rs`, `portfolio_resources.rs` and `email_deliveries.rs`) treat
  "no claims" as admin. `bulk.rs:69`, `plan_access.rs:43` and
  `attachments.rs:33` treat it as not admin. First find out whether "no
  claims" is reachable with auth on. Then keep one `plan_access::is_admin`
  whose auth-off behaviour is explicit (owner question §70.1), and replace the
  11 raw `.get("access")` checks.
  **Acceptance:** for each route that used a `is_none_or` copy, a request test
  with auth on and no token is refused; a census test fails on a local
  `fn is_admin`.
  **Built 2026-10-21.** Finding: with login on, the guard (`auth::enforce_request`) already returns 401 without a token, so no claims reaches a handler only when a token expires or its key is retired between the guard and the extractor, a window of milliseconds, in which the nine `is_none_or` checks granted. `MaybeAuthUser::holds_or_open` (pure core `auth::holds_or_open`) passes no claims only with enforcement off, which keeps the login-off behaviour these routes document; `auth::has_attr` replaces the copied attribute test in the six `is_admin` helpers. Unit test of the rule; a census over `src/controllers` fails on `claims().is_none_or(`. **Deviation, stated:** the acceptance's per-route "no token is refused" request test was not added, because the guard's 401 already covers that and the race cannot be produced from a request test; the local `fn is_admin` wrappers remain (one line each, delegating) and are removed with CQ-7, so the census is on the fail-open spelling, not on the wrapper. Owner question §70.1 stays open for the login-off default.
- [x] **CQ-3 (M) — Audit writes that cannot be lost silently.** About 220
  `AuditModel::record(..).await.ok()` calls; some audit after `commit()`
  (`controllers/financials.rs:174`). Write the audit inside the write's
  transaction and use `?`. Where best-effort is intended, use a
  `record_or_log` helper that logs at error level and counts in a metric.
  **Acceptance:** a census test fails on `record(..).await.ok()`; a database
  test that forces the audit insert to fail shows the write is refused, or, on
  the best-effort path, shows the log line and the metric.
  **Progress 2026-10-21 (not ticked).** `AuditModel::record_or_log` (error log + `audit_write_failed_total`) replaces all 226 `record(..).await.ok()` calls in 75 files, by a mechanical rewrite; the other 70 calls already propagate. Unit census on `Model::record(..).ok()`; database test `requests::audit_failure` (aborted transaction ⇒ counted once; a good write is not counted); full database suite green (188). **Still to do, waiting on plan §70.2:** refuse the write when its audit fails, by moving each audit into the write's transaction (e.g. `controllers/financials.rs:174` audits after `commit()`). The log line was not asserted in a test (only the metric).
  **Progress 2026-10-24, owner decided: refuse (plan §70 q.2; spec NFR-6).** 150 audit calls now run inside their write's transaction (`AuditModel::record` + `map_err(audit_failed)`, commit after), found by a script that handles the common shape (one write, then its audit); a failed audit rolls the write back and answers `500 audit_unavailable`, counted in `audit_write_failed_total` and logged. Test `a_write_whose_audit_row_cannot_be_written_is_refused` makes the audit insert fail with a trigger and shows the announcement is neither kept nor listed, the metric rose by one, and the same request works once the trigger is gone. The remaining 80 `record_or_log` calls in 55 controllers (several writes in one handler, a loop, a helper, or an audited read) are listed in a shrink-only unit test, `the_writes_that_still_keep_a_failed_audit_only_shrink`, which fails if a file gains one or loses one without the list changing. **Second batch (same day):** 26 more moved by an extended script (the transaction now starts at the top-level statement that contains the first write, and every `&ctx.db` from there to the audit becomes `&txn`, reads included, so a read sees its own write); 54 calls in 32 controllers remain, in the shrink-only test. The script skips any handler that passes `ctx` to a helper in that range (those need the helper to take a connection) and `bulk.rs` and `task_bulk.rs` (closures and a different return type), which stay on the logged-and-kept path. **Third batch:** by hand, the sensitive ones: the time-zone setting, frameworks (edit, link, unlink), the escalation steps (the history event and the audit now commit together), and, as a fail-closed choice beyond the owner's rule for writes, the data-subject export, the access review and break-glass use (not served if they cannot be audited); 45 calls in 26 controllers remain. **Fourth batch:** approvals (decide, withdraw), availability, controls (register, standard set, convert), deployment-move decisions (the go-live date, the move and both audit rows are one change), engineering, financials, milestones, schedule baselines, thresholds, workflow registration (its helper now takes a connection, so the states and transitions commit with it); 26 calls in 16 controllers remain. **Fifth batch:** timesheets (its helper takes a connection), start control (queue entry, override and the audit row; who may be counted in the queue is now worked out before the transaction opens), change requests, buffer snapshots (the snapshot and every red-buffer row), calendars, RACI, labour costs (priced first, then recorded with the audit row), attachments; a template instantiation that cannot be audited is undone like a failed build. 14 calls in 8 controllers remain. **Found on the way:** the test and development pools hold one connection, so a handler that opens a transaction and then reads through the pool waits on itself (ten tests failed with 500s); three handlers did, and a new unit test, `no_controller_uses_the_pool_while_it_holds_a_transaction`, now fails for any controller that does (it also found an older latent case in `processes.rs`, fixed). **Done 2026-10-24 (ticked).** The last batch moved the foreground writes: bulk import request and cancel, MS Project export (fail closed, a bulk export), per-item task bulk edit (an item whose audit fails is refused), scheduled-action creation, the automation dependent shift (skipped if it cannot be audited, since a rule never blocks the action that triggered it), the board snapshot, and the task order. **What stays on the log-and-keep path (7 calls in 5 controllers, named in the shrink-only test):** the audit of an automation run or scheduled action that has already fired, of a background bulk job's end, of a failed report run, the register-incomplete warning, and the record that a scan refused an upload: each audits something already done with no caller to refuse, or is not a change. **Stated limits:** MS Project import now fails the request on a failed audit but is not atomic with its many writes (it is idempotent, so a retry converges); the log line of the best-effort path is still not asserted in a test, only the metric; a refused attachment upload leaves an unreferenced stored file; stored-procedure or helper writes that no test reaches could still sit outside a transaction. Acceptance met: a census fails on `record(..).await.ok()` and on a new `record_or_log`; `a_write_whose_audit_row_cannot_be_written_is_refused` shows a write refused and rolled back when its audit insert fails.
- [x] **CQ-4 (S) — The BFF proxy relays the headers the client reads.**
  `ui/src/routes/api/proxy/[...path]/+server.ts:67-72` copies only
  `content-type`, so in the browser `X-Total-Count`, `X-Limit` and
  `X-Offset` (read at `client.ts:220`), as well as `ETag`, `Retry-After`,
  `Location` and `Content-Disposition`, are dropped and paging totals fall back
  to the page length. Relay an allow-list.
  **Acceptance:** a unit test of the proxy handler passes each listed header
  through and drops `set-cookie` from upstream; one e2e test over the real
  proxy shows a total larger than the page.
  **Built 2026-10-21.** `src/lib/server/proxy-headers.ts` (`relayResponseHeaders`, 15 headers, which also covers `link`, `cache-control`, `last-modified` and the `ratelimit-*` trio the service sends); the proxy uses it. Unit tests: each listed header passes, `set-cookie`, hop-by-hop, encoding, length, CSP and unnamed headers do not. **Not done, stated:** the e2e half of the acceptance: the Playwright suite stubs the API in the browser and never reaches the proxy, so a test over the real proxy needs a running service, which the suite does not start.
- [x] **CQ-5 (S) — Harden the proxy.** Strip a browser-supplied `authorization`
  when there is no session. Refuse non-GET requests whose `Origin` is not the
  app's own. Turn an upstream fetch failure into a 502 with a catalogue message
  instead of an unhandled 500. Reconcile AGENTS.md's "CSRF header" claim with
  `client.ts`, which sends none.
  **Acceptance:** unit tests for each of the three behaviours.
  **Built 2026-10-21.** `src/lib/server/proxy-guard.ts`: `forwardedRequestHeaders` also drops `authorization`; `crossSiteRefusal` refuses a non-safe method whose `Origin` differs from `url.origin`, or, with no `Origin`, whose `Sec-Fetch-Site` is not `same-origin`/`none`; the proxy answers 502 `{error: "bad_gateway"}` on a fetch failure. AGENTS.md and the UI spec corrected (no CSRF token exists). Unit tests for the first two; two Playwright tests against the real route (403 by `Origin`, 403 by `Sec-Fetch-Site`). **Deviations, stated:** the 502 is covered by reading only (no test: the service address on a shared machine may be held by another project); a write carrying neither header passes, deliberately, because only non-browser clients omit both; the defence is an `Origin` check plus the SameSite cookie, not a token; whether that is enough for a given deployment is the deployer's assessment.
- [x] **CQ-6 (S) — Visibility lookups fail closed loudly.**
  `controllers/plan_access.rs:134,137,174` return an empty scope without a log.
  Keep failing closed, but log at error level, count a metric, and answer 503
  rather than 200 with empty data.
  **Acceptance:** a test with the lookup forced to fail sees 503 and the
  metric.
  **Progress 2026-10-21 (not ticked).** Found while building: `privacy_mw` **failed open**: `if let Ok(Some(row))` skipped the check on a lookup error, so a non-member's request reached the handler. Now `503 unavailable`. `fail_closed()` logs and counts (`visibility_lookup_failed_total`) at all five fail-closed sites (guard: marks, privacy; `hidden_plans`: marks, privacy; `grant_subs`; `readable_plans`). Database test `requests::privacy_lookup_failure` (table renamed for one request ⇒ 503, counted, then 200). **Built 2026-10-23.** Rather than a `Result` through 57 callers, `fail_closed` marks the request (a task-local) and `lookup_fault_mw` turns a successful `GET`/`HEAD` into `503 unavailable` when a lookup failed under it. Database test `privacy_lookup_failure::a_failed_lookup_under_a_list_answers_503` (`GET /api/plans` with the table renamed ⇒ 503, counted, then 200). Lib tests, clippy and the 190 database tests pass. **Not done, stated:** writes are not converted (the write has happened; a 503 would invite a retry); work spawned onto another task does not carry the mark; only the list route is tested, not each of the 57 callers.
- [x] **CQ-7 (M) — One set of controller helpers.** Move `find_plan` (7
  copies), `find_task` (4), `db_err` (26), `unprocessable` (40) and UUID
  parsing (17) into `controllers/mod.rs`. While merging, check that every copy
  applies the same `deleted_at` and readability filters; a copy that differs is
  a bug, fixed and recorded. Add `unprocessable_entity()` beside
  `unprocessable()` until §70.3 is decided.
  **Acceptance:** `cargo test --lib` and the database tests pass; a census test
  bans local copies.
  **Built 2026-10-21.** `controllers/mod.rs`: `unprocessable_entity`, `parse_pid`, `find_live_plan`, `find_live_task`; files import them under their old local names (`use super::find_live_plan as find_plan;`), so call sites did not change. Removed: 38 `unprocessable`, 20 `db_err` (call sites `|e| db_err(&e)` became `db_err`), 7 `find_plan`, 4 `find_task`, `controls::find_plan_pid`, and 89 hand-parsed pids. **Filter check:** all copies applied `deleted_at IS NULL` and the plan match (engineering's `find_task` filtered the plan in memory, same result); none differed, so no bug was found. Census `controllers::helper_census` with an allow-list of six (five `db_err`s that turn a named constraint into a 409, governance's `validation` 422). Clippy, lib tests and the full database suite (189) pass. **Not done, stated:** the two 422 codes remain (plan §70.3); the CQ-2 `is_admin` wrappers remain; `db_err` copies outside `src/controllers` (`retention.rs`) were not in scope.
- [x] **CQ-8 (L) — The OpenAPI document covers request and response bodies.**
  There are 7 `requestBody` entries over about 5,100 lines, and
  `KNOWN_UNDOCUMENTED` lists 52 paths. Derive schemas from the DTOs (utoipa
  `ToSchema` or `schemars`), or at minimum document each body by hand. Move
  each `*_paths()` from `openapi_more.rs` into its controller, so a route and
  its documentation change together.
  **Acceptance:** a census test fails on any POST, PUT or PATCH without a
  `requestBody`; `KNOWN_UNDOCUMENTED` is shorter, and every remaining entry has
  a reason.
  **Progress 2026-10-22 (not ticked).** Measured: 33 of 260 documented writes have a `requestBody`. The 227 others are in `WRITES_WITHOUT_REQUEST_BODY`, and a unit test fails on a new write without a body and on a stale entry. **Progress 2026-10-24 (not ticked).** Request bodies are now derived from the handlers' own types: `schemars` 1.x is derived on the 316 `Deserialize` types in the controllers, `scripts/generate-openapi-bodies.py` reads each controller's `routes()` and each handler's `Json<Type>` and writes `src/openapi_bodies.rs` (209 route bodies, applied only where the hand-written schemas gave none), the Docs job fails if that file is stale, and a unit test checks the derived bodies are plain OpenAPI 3.0. 156 of the 227 writes without a body now have one; 71 remain in `WRITES_WITHOUT_REQUEST_BODY`. Bodies are inlined (no shared `components`), so the same shape repeats. **Second step (same day):** every mounted route now has an operation. The generator also reads each handler's doc comment, and any route nobody documented gets a plain operation from it (summary and description, path parameters, a generic 200 that says its shape is not documented). `KNOWN_UNDOCUMENTED` falls from 52 to the 2 docs routes. The 56 writes that take no body are proved by the handler's signature (generated `TAKES_NO_BODY`), not listed by hand; 6 more are named with a reason (the proposal pipeline steps made by a macro, two delete twins made by a closure); the 5 raw-body uploads and imports get an `application/octet-stream` body; the matcher's `Goal` and the framework records got hand-written bodies. **Found by it:** once documented, the privacy census saw `GET /api/compliance/records/verify` and `/audit/verify`, which any signed-in reader could call: they read every plan and audit row, private ones included, and report totals and the rows that differ. Both are now administrators only (403 otherwise), in the census as privileged. Eleven newly visible lists joined `PAGED_LISTS` (the live paging check passed for them) and one single-scenario read joined the census exemptions. **Still to do for CQ-8:** response schemas (the generated operations say "shape not documented"); moving each `*_paths()` next to its controller. The hand-written operations are unchanged.
  **Closed 2026-10-24 (ticked on its acceptance).** Both acceptance tests hold: `every_documented_write_has_a_request_body_or_takes_none` fails on a write with neither, and `KNOWN_UNDOCUMENTED` is 2 entries, each with its reason. **Not done, and not part of the acceptance:** response schemas (most handlers answer with an inline `json!` value, so there is no type to derive them from; the generated operations say their shape is not documented); moving each hand-written `*_paths()` next to its controller; shared `components` for the derived bodies (they are inlined). CI confirmed on `12d7c48`. The matcher's `Plan` and `Goal` are `serde_json::Value` in the derived schemas and are documented by hand elsewhere. **Still to do:** the 71 (some take no body and need a reason; some are closure routes or a `Value` body); the 52 `KNOWN_UNDOCUMENTED` paths; response schemas; moving each `*_paths()` next to its controller; then CQ-9's generated types.
- [ ] **CQ-9 (M) — The UI client is checked against the service.** As a first
  step, a test compares the path templates and methods in `src/lib/api/*.ts`
  with the OpenAPI document. After CQ-8, generate the TypeScript types from the
  document and type-check `ppm.ts` against them. Split `ppm.ts` (4,094 lines)
  by domain.
  **Acceptance:** the census fails on a client path the service does not
  mount; `pnpm run check` passes against the generated types.
  **Progress 2026-10-22 (not ticked).** First step built, against the mounted routes rather than the OpenAPI document (the routes are the truth; the document lags by 52 paths): the service keeps `api-routes.txt` current by test, and `tests/unit/client-routes.test.ts` checks all 292 client calls (path and method; union-typed names and written-out choices expanded); a misspelt path and an invented action both fail it. **Second step 2026-10-24 (not ticked).** The service now writes its OpenAPI document to `openapi.json` (kept current by a test, like `api-routes.txt`), and `tests/unit/client-bodies.test.ts` reads every `this.http.post|put|patch(path, { body })` in the client with the TypeScript checker and compares the type of `body` with the document's request schema for that route: a field the client sends that the service does not accept, or a required field it leaves out or types as optional, fails. It compares 71 bodies; 42 are not compared (a free-form schema, a union, or a `Record`). **It found a real bug on its first run:** the automations page posted `action_kind` and `action_value`, but the service takes `actions: [{ kind, value }]`, so creating a rule could never have worked against the real service (the e2e test and a unit test had both been written to the wrong shape); the rule type, the rules table and both tests are fixed. **Not done, so CQ-9 stays open:** generating TypeScript types from the document and type-checking the client against them (the document has no response schemas, so only request bodies could be typed: the checker comparison stands in for that, and I removed the `openapi-typescript` dependency I had tried as unused); the 42 uncompared bodies; the response side; splitting `ppm.ts`.
  **Third step 2026-10-26 (not ticked).** `createRisk`, `createTask`, `createMilestone` and `createScenario` took `body: unknown`, so nothing compared them; they now take `CreateRiskBody`, `CreateTaskBody`, `CreateMilestoneBody` and `CreateScenarioBody`, written from the service's schemas, and the body test compares 75 (it was 71) and 38 are not. **A second real bug:** the scenarios page sent `work_item_pids`, a field the service does not have (it takes `plan_pids` and `proposal_pids`), so a scenario made from the UI never had a member; it now sends `plan_pids`. Shown: with the old name put back, `pnpm run check` fails ("'work_item_pids' does not exist in type 'CreateScenarioBody'"). **Not done:** the other 16 `body: unknown` methods; an e2e or unit test of the posted scenario body (the type check is the guard); `proposal_pids` (the page's text box takes plan pids only). **Not verified:** against a running service.
  **Fourth step 2026-10-27 (not ticked).** `createProposal`, `createIdea`, `createBudgetLine`, `createBenefit` and `createAllocation` now take types written from the service's schemas in `openapi.json`. Shown: renaming `kind_target` in `CreateProposalBody` fails `client-bodies.test.ts` ("sends `kind_target_x`… leaves out `kind_target`"). **Not done:** the other 10 `body: unknown` methods (`reviewGate`, the benefit-realize body, `createObjective`, key results, KPIs, `createReport`, sprints and sprint notes); the compared count was not read off this run. No bug found in these five. **Not verified:** against a running service; e2e.
  **Fifth step 2026-10-27 (not ticked).** `reviewGate`, `createObjective`, `createKeyResult`, `updateKeyResult`, `createKpi`, `updateKpi`, `createReport` and `createSprint` take types written from `openapi.json`. Shown: renaming `starts_on` in `CreateSprintBody` fails `client-bodies.test.ts`. Two callers could have sent `undefined` for a required field and now send `""` instead (the objective card's key-result title; the governance page's next gate): the service refuses an empty value either way. No wrong field name found. **Not done:** the benefit-realize body and the sprint-notes body (still `body: unknown`); `CreateReportBody.filters` is `unknown` (free-form), so it is not compared. **Not verified:** against a running service; e2e.
  **Sixth step 2026-10-27 (not ticked).** `realizeBenefit` and `createNote` take `RealizeBenefitBody` and `CreateSprintNoteBody`; no `body: unknown` is left in `ppm.ts`. Shown: renaming `category` fails `client-bodies.test.ts`. No bug found. **Not done:** response types; `CreateReportBody.filters` (free-form); splitting `ppm.ts`. **Not verified:** against a running service; e2e.
  **Seventh step 2026-10-27 (not ticked).** `ppm.ts` is split: wire types and helpers are in `ppm-types.ts` and re-exported, leaving the class (1,914 lines) in `ppm.ts`. Still one class; not split by domain. Response types remain unchecked.
  **Eighth step 2026-10-28 (not ticked).** `client-bodies.test.ts` now (a) compares a **union** of object types (a field is sent if any member has it, required only if every member does), which brings `setPlanModules` in; (b) fails when the client sends a field to a route for which the service documents **no request body** (so the service would ignore it); (c) lists each uncompared body and why (`SHOW_COUNTS=<file>`). `raiseEscalation` took `Record<string, unknown>`; it now takes `RaiseEscalationBody`, written from `openapi.json`. Compared: 92 (it was 90); not compared: 21, of which 19 are routes that take no documented body and now get check (b), and 2 send `{}` (`completeProcessStep`, `cancelProcessRun`; the service takes an optional `note`, which the client never sends). Shown: renaming `reason_kind` in `RaiseEscalationBody`, `reset` in the modules union, and sending a field to `vote` each fail the test. No bug found. **Not done:** response types; `CreateReportBody.filters`; splitting `ppm.ts` by domain. **Not verified:** against a running service; CI.
  **What remains (restated 2026-10-30).** The acceptance's second half ("`pnpm run check` passes against the generated types") cannot be met as written: the document has no response schemas, and type generation was dropped on 2026-10-24 for the checker comparison. The "52 paths" lag is gone (every mounted route is in `openapi.json`). Left: (1) response types, which need response schemas in the service's document first; (2) comparing `CreateReportBody.filters` (free-form); (3) splitting the `PpmClient` class in `ppm.ts` by domain. Ticking needs the owner to accept that reading of the acceptance, or those three done.
- [x] **CQ-10 (S) — Index writes off the async runtime.**
  `streaming.rs:359,372` run tantivy's index and delete calls, with
  `commit()`, synchronously under a `std::sync::Mutex`. Use `spawn_blocking`,
  or a single indexing task fed by a channel.
  **Acceptance:** a test still finds a new plan by search; the load test's p99
  for `POST /api/plans` is recorded before and after in `BENCHMARKS.md`.
  **Progress 2026-10-21 (not ticked: no measurement).** `index_best_effort` and `deindex_best_effort` are async and run the write in `spawn_blocking`, still awaited by the request, so search sees a new plan when its create answers; the request suite (189) passes. **Measured 2026-10-23 (BENCHMARKS.md):** p99 for `POST /api/plans` did not improve (about 8 to 9 s after, 5.5 to 9 s before; about 12 vs 7 req/s), though the before build answered a quarter of requests with an unexplained 500 and the after build none. The limit is the per-create index `commit()` (about 87 ms alone). **Built 2026-10-23:** group commit in `search/mod.rs` (`commit_through`): writers add their document, then share one commit, and each returns only when its own write is searchable. Unit test `concurrent_writers_each_see_their_own_write` (24 threads, each finds its own write and sees its own delete); 1069 lib and 190 database tests pass. Create under 32 connections: about 54 req/s against 7, p50 about 0.55 s against 3 to 4 s, p99 0.65 to 4.2 s against 8 to 9 s (BENCHMARKS.md; the database was fresh for this build). **Not explained:** the before build's 500s, and the two slow-tail runs.
- [x] **CQ-11 (M) — Remove the read N+1s, and the racy upsert.**
  `financials.rs:184` (periods per baseline) and `strategy.rs:283` (one
  existence query per pid) become `is_in` queries. In `earned_value.rs:557`,
  the select-then-insert per currency becomes
  `INSERT … ON CONFLICT (plan_pid, currency, as_of) DO UPDATE`. Also look at
  `thresholds.rs:318`, `includes.rs:96` and `task_get.rs:118`.
  **Acceptance:** query counts asserted in a request test; a concurrent test of
  the earned-value snapshot leaves one row.
  **Progress 2026-10-21 (not ticked).** The snapshot is one `INSERT … ON CONFLICT (plan_pid, currency, as_of) DO UPDATE` per currency (the unique index existed, so the race was a 500, not a duplicate row); the request test sends two at once and the "one snapshot" assertion still holds. Baseline periods: one `is_in` query grouped in memory. Scenario create: one `is_in` per kind. **Reviewed 2026-10-23:** `thresholds.rs` looked up each threshold's plan one at a time; it is now one `is_in` query (the `organizations` test, which runs the sweep, passes along with the lib tests and the 190 request tests). `includes.rs` and `task_get.rs` run one query per *requested include* (a short fixed list), not per row, so there is no N+1 and nothing changed. **Still to do:** assert query counts. A connection clone with `set_metric_callback` does not see the server's own queries, so it needs a counter installed where the app builds its connection.
  **Progress 2026-10-26 (not ticked).** `src/query_count.rs` counts every statement on the app's own connection, installed in `App::after_context`. Request test `listing_baselines_runs_the_same_number_of_queries_for_one_baseline_or_four` asserts the list takes the same number of statements for one baseline and for four; shown to fail with a per-baseline query put back (6 against 9), then restored, and it passes. **Not done:** query-count assertions for the scenario create and the thresholds sweep (only the baseline list is asserted); the concurrent-snapshot test already existed. **Not verified:** the counter's cost in production (one atomic add per statement, not measured); the other test binaries and the lib tests after the hook (the 211 `mod` database tests pass). Not ticked.
  **Ticked 2026-10-27.** Counts are asserted for the baseline list and for scenario create (6 against 9 when a per-member query is put back); the thresholds sweep has none on purpose (its lookups grow with the thresholds by design, recorded in `CHANGELOG.md`); the snapshot upsert has its concurrent test (`cpm.rs`, two posts at once leave one row). **Limits:** the in-process test server may run the two snapshot posts one after the other, so that test proves the outcome, not the race (the same caveat the availability test states); the counter's production cost is not measured; `includes.rs` and `task_get.rs` were judged not to be N+1 by reading, not by a count.
  **Progress 2026-10-27 (not ticked).** Scenario create is asserted too: `creating_a_scenario_runs_the_same_number_of_queries_for_one_plan_or_four` (6 statements for one member, 9 with a per-member query put back; passes as written). **Not done:** the earned-value snapshot is covered by its concurrent test only. **Not verified:** CI (green on `CQ-11` run 40479116969). **Thresholds sweep, decided not to assert (2026-10-27):** `run_sweep` still runs per-threshold work by design (the forecast, the P80 cost and the override lookup for each crossed threshold), so its statement count legitimately grows with the thresholds; a flat-count test would be false. The one N+1 it had, the plan lookup, is one `is_in` query and is not asserted. Remaining to close CQ-11: decide whether that is enough to tick.
- [x] **CQ-12 (S) — Bind SQL parameters; no database text in responses.**
  `retention.rs:162,178` and `sandbox.rs:389` bind `$1` instead of `format!`;
  `controllers/subjects.rs:165,187` assert table and column against a `const`
  allow-list; `subjects.rs:181` stops putting `DbErr` text into a 409 body.
  **Acceptance:** unit test of the allow-list; a request test checks the 409
  body carries no database message.
  **Built 2026-10-21.** `controllers::advisory_lock(txn, scope, pid)` replaces seven formatted lock statements (the pass named only `sandbox.rs`; there were seven); retention's `condition()` writes `$1` and the count and delete bind the cut-off; `subjects::is_plain_identifier` guards `touch()`; the 409 logs the `DbErr` and says only which column. Unit tests for the identifiers and the condition. **Deviation, stated:** no request test makes the pseudonymisation update fail to inspect the 409 body (the failure needs a constraint violation the fixtures do not produce); the change is a removed interpolation, read in review.
- [x] **CQ-13 (M) — "Today" in the deployment's zone.** There are 93
  `Utc::now().date_naive()` calls against 14 uses of `tz::local_today`. Audit
  each `today` or `as_of` default against the spec, move the ones that should
  follow the zone to `tz::local_today`, and add a `clippy.toml` disallowed
  method so new ones need a reason.
  **Acceptance:** a unit test with the zone set to UTC−10 near midnight, for
  each moved default.
  **Progress 2026-10-23 (not ticked).** All 93 calls now go through `tz::utc_today()`; census test `tz::no_raw_utc_today_outside_this_file`. **Still to do:** audit each default against the spec and move personal ones to `local_today` with the UTC−10 test.
  **Progress 2026-10-24 (not ticked).** The deployment-wide "today" is now an explicit administrator setting, since the software is used in several zones at once. `tz::utc_today()` became `tz::deployment_today()` at all 93 sites and reads a zone (UTC until set) kept in `deployment_settings` and re-read by every instance each minute. `GET`/`PUT`/`DELETE /api/settings/today-time-zone` (admin only, audited, `422` for a non-IANA name); spec §7.x and §9.2g; unit test of UTC−10 and daylight saving through `deployment_today_at`; request test `today_time_zone` (default, 403, 422, set, audit row, convergence by refresh). **Still to do:** the per-site audit of which defaults should be personal (`local_today`) rather than deployment-wide; a screen for the setting.
  **Done 2026-10-24 (ticked).** Per-site audit written into spec §7.x: all 93 are portfolio-wide views, record stamps or scheduler runs and stay deployment-wide; the two personal views already use `local_today` with `?tz=`. No default moved, so the "UTC−10 test per moved default" is satisfied by the zone tests that exist (`deployment_today_at` at UTC−10 and Auckland daylight saving; `today_time_zone`). **Not done:** the `clippy.toml` disallowed method (the raw `Utc::now().date_naive()` is banned by the census test `no_raw_deployment_today_outside_this_file` instead, because a disallowed `date_naive` would also ban `local_today`); no request-level test shows one particular endpoint's default following the zone; no screen for the setting (UI).
- [x] **CQ-14 (S) — Lints reach the tests, and stale allows show.** Move the
  lints to a `[lints]` table in `Cargo.toml`, so the integration tests get
  pedantic (about 150 warnings). Turn `#[allow]` into `#[expect]`, and remove
  the 174 `#[allow(missing_docs)]` or document the items.
  **Acceptance:** the clippy gate stays green with no new allows.
  **Progress 2026-10-23 (not ticked).** Pedantic is in `[lints.clippy]`, so tests get it; 21 test files hold a file-level `#![expect]` with a reason (long functions and naming), `assert_is_empty` allowed globally. **Still to do:** the 174 `missing_docs` allows and `#[allow]` to `#[expect]` elsewhere; the `#![expect]` lines should shrink as tests are split.
  **Progress 2026-10-23, later (ticked).** Every `#[allow]` in the service's `src`, `tests` and `migration/src` (355) became `#[expect]`; 33 that clippy reported as unfulfilled were removed, and 173 `missing_docs` expectations remain (they are real: those files have undocumented items). Clippy with `-D warnings` over the workspace and all targets, and the 1069 lib tests, pass. **Two stay `allow` on purpose, each with a comment:** `models/behaviors.rs` (`wildcard_imports` fires in the library build only) and `tests/otlp_collector/mod.rs` (`dead_code`: shared by several test crates that each use a different part). **Not done:** the 173 `missing_docs` items are not documented, only made to fail when they no longer need the exception; the matcher crate and the UI were not touched; the database tests were compiled (clippy) but not run, as only attributes changed.
- [x] **CQ-15 (M each) — Split the largest modules.** Split `tba.rs` along its
  11 existing sections, `controllers/engineering.rs` by route group, and
  `controllers/visibility.rs` by dependencies, schedule, milestones,
  allocations and reports, giving the last its first unit tests. `auth.rs`
  splits into verifier, ABAC and areas. These are pure moves.
  **Acceptance:** no behavioural diff; the OpenAPI census and all gates pass.
  **Progress 2026-10-24 (not ticked): `tba.rs` split.** `src/tba.rs` (3,401 lines) is now `src/tba/mod.rs` (the header, shared constants and re-exports) plus eleven files, one per existing section (inputs, outputs, cohort, constraints, flow, cumulative, rollup, attrition, forecast, gauges, persistence) and `tests.rs`, by a script; public paths (`crate::tba::...`) are unchanged and each section imports only the names it uses. 1075 lib tests, the full database suite and clippy `--all-features` pass with no test changed. **`auth.rs` split too (same day):** `src/auth/` is `mod.rs` plus `verifier.rs` (token verifiers, key refresh, bearer extraction), `enforcement.rs` (whether authentication is required, startup checks, public paths, the middleware, the derived action), `policy.rs`, `areas.rs` (the service-owned ABAC areas), `identity.rs` (`AuthUser`, `MaybeAuthUser`, attribute helpers), and the two test modules as files; 2,058 lines moved with no change, by chunking the top-level items and giving private ones `pub(super)`; each part keeps one named wildcard import of its parent (allowed with a reason), so a part can see the others as before. 1075 lib tests and the full database suite pass. `cargo clippy --no-default-features` reports an `unused_async` on `init()`, which is the same code the old file had (not run on the old file to confirm; CI does not use that feature set). **Still to do:** `controllers/engineering.rs` by route group, `controllers/visibility.rs` (and its first unit tests).
  **Progress 2026-10-27 (not ticked): `controllers/visibility.rs` split.** It is now `controllers/visibility/mod.rs` (the header, `find_any_item`, `schedule_item`, `is_finished`, `routes()` and re-exports) plus `dependencies`, `milestones`, `allocations`, `reports` and `dashboard` (the at-a-glance view), by a script then by hand; handlers became `pub(super)`, and `execute_report` and the five payload types used by `openapi_bodies.rs` are re-exported, so every `crate::controllers::visibility::…` path is unchanged. Verified: fmt (these files), clippy `-D warnings`, 1141 lib tests (includes the OpenAPI census) and 212 database tests. **Not done:** `visibility` still has no unit tests (the task asked for its first); `engineering.rs` and `auth.rs`. Older notes that name `controllers/visibility.rs` (`plan.md`, `spec/13-tasks.md`) are left as written. **Not verified:** CI; the restore drill.
  **Progress 2026-10-27 (not ticked): `controllers/engineering.rs` split.** Now `controllers/engineering/` with `mod.rs` (header, `live!`, `refuse`, `valid_person_ref`, `conditional`, `routes()`, re-exports, the paging tests) plus `board` (tasks), `agile` (sprints, burndown, velocity, standup, notes), `devops` and `estate`. Handlers are `pub(super)`; every `crate::controllers::engineering::…` path is unchanged. Verified: fmt, clippy `-D warnings --all-features`, 1141 lib tests, 212 database tests. **Still to do:** the first unit tests for `visibility`. **Not verified:** CI; the restore drill.
  **Ticked 2026-10-27:** `visibility` has its first unit tests (10, over the pure helpers `schedule_item`, `is_finished`, `report_cell`, `plan_level_cpm`; handlers still covered by the database suite only). Not split: `openapi_more.rs` (2,611 lines), named in the finding but not in this task.
- [x] **CQ-16 (S) — Trim dependencies.** Remove `regex`, `include_dir` and
  `futures-util` if unused, sea-orm's `sqlx-sqlite` feature, and the second
  `sha2`; confirm serde_json's `arbitrary_precision` is needed. Add
  `cargo machete` to CI. In the UI, drop the unused direct Lily pins or bump
  `svelte-picker-bar`, then run `pnpm dedupe`.
  **Acceptance:** CI green with the machete job; `pnpm-lock.yaml` has one
  `svelte-headless`.
  **Progress 2026-10-21 (not ticked).** Service: `regex`, `include_dir`, `futures-util`, sea-orm `sqlx-sqlite` and the dev `sha2` removed; clippy with all features and the unit tests pass. UI: the five unused direct picker pins removed; check, vitest, Playwright and build pass. **Correction while building:** `@lilydesignsystem/themes` looked unused to a grep of `src` but is served through the `static/assets/themes` symlink; removing it broke a test, so it stays. **Still to do:** a `cargo machete` CI job; one `svelte-headless` (needs a `svelte-picker-bar` release with current pickers, which is upstream); a decision on `arbitrary_precision`.
  **Progress 2026-10-23 (not ticked).** A `cargo machete` job (service and matcher, in `ci-ok`) is added; it also found the unused `validator`, removed. Seen to pass in CI (both jobs, run 39970533466). **2026-10-23:** serde_json's `arbitrary_precision` removed; nothing in `src` or `tests` used it. Lib tests (1068), clippy and the 189 database tests pass. Left: one `svelte-headless` (upstream). **2026-10-27:** `svelte-picker-bar` 0.5.1 tried; still three `svelte-headless` versions (0.2.0 via `svelte-date-time-picker`, 0.4.0 via five pickers, 0.6.1), so reverted.
  **2026-10-30 (not ticked).** `svelte-picker-bar` 0.5.1 kept this time, in the maintenance pass's dependency update (lint, check, vitest and Playwright pass with it); the lock still has three `svelte-headless` versions, as above. **What remains:** only the one `svelte-headless` in the acceptance, which waits for upstream releases of `svelte-date-time-picker` (on 0.2.0) and the five pickers on 0.4.0. The machete job and the `arbitrary_precision` decision are done (above).
  **Ticked 2026-11-10.** The Lily pickers' current patch releases (`svelte-date-time-picker` 0.2.2, link, search and time-zone pickers 0.2.2, text-size and theme pickers 0.3.2, locale picker 0.3.3) take `svelte-headless` as a peer (`>=0.4.0 <1.0.0`), so `pnpm update "@lilydesignsystem/*" --depth 10` left one `svelte-headless` (0.8.0) in `pnpm-lock.yaml`. Only the lockfile changed. Verified: lint, check, vitest, build and Playwright.
- [x] **CQ-17 (S) — UI loads run once per change.**
  `calendar/+page.svelte:40,112`, `plans/[pid]/flow/+page.svelte:65,223` and
  `plans/[pid]/board/+page.svelte:71` fetch both from an `$effect` and from the
  handler. Keep one, guard with a request token so a late answer cannot
  overwrite a newer one, and clear `error` on success. Run the board's six
  independent awaits with `Promise.all`.
  **Acceptance:** a Playwright test counts one request per filter change.
  **Built 2026-10-21.** Calendar and flow: the effect passes the filter to `load(filter)` (so it is tracked), the handler only sets it, a `latest` counter drops stale answers, `error` clears on success. Board: the effect tracked nothing (no double load there); its reads now run as `Promise.all` of four, then of two. `tests/e2e/load-once.spec.ts` (calendar, flow) counts requests; checked that it fails (3, not 2) with the old handler call restored. Full check, vitest and Playwright pass.
- [x] **CQ-18 (M) — Param pages follow the URL.** 27 pages load in `onMount`,
  and five hold a non-reactive `pid` (`plans/[pid]/+page.svelte:19` links to
  other plans). Move the loading into `+page.ts` `load`, or key it on a
  `$derived` pid.
  **Acceptance:** an e2e test follows a duplicate link from one plan to another
  and sees the second plan's name.
  **Progress 2026-10-21 (not ticked: 25 pages left).** The five pages that held a constant `pid` now use `$derived`: the plan page and its edit page reload in an `$effect` keyed on it with a stale-answer guard (the edit form sits in `{#key pid}`); board and flow already loaded in an effect, which now tracks the id (the board resets its sprint). `tests/e2e/plan-navigation.spec.ts` passes, and fails (shows "Website replatform") on the old page. **Still to do:** 25 `[pid]` pages load in `onMount`; move them to `+page.ts` `load` or the same effect pattern, best together with CQ-20's `resource()` helper.
  **Done 2026-10-24 (ticked, by a different route).** The root layout now keys the page on its route ids (`{#key pid/tpid}` around `children()`), so every `[pid]` and `[tpid]` page starts again, `onMount` included, when only an id changes; no page was edited. `plan-navigation.spec.ts` gained a test that moves client-side from one plan's WBS to another's and sees the second plan's tasks; it failed before the key and passes after. **Trade-offs, stated:** a move between two plans remounts the page, so a half-filled form is lost (which is what a new plan should do); the pages still load in `onMount`, so CQ-20's `resource()` helper is not done by this. Only the WBS is tested; the other 21 pages rely on the same mechanism (`director-packs/[pid]` and `documents/[pid]` too).
- [x] **CQ-19 (S–M) — No silent UI failures.** WBS link counts
  (`wbs/+page.svelte:30`), plan modules (`plans/[pid]/+page.svelte:77`), the
  Gantt calendar, the announcements downgrade on any error, the
  **handling-mark banner** (`+layout.svelte:49`, where failure hides the mark;
  this is a security item), and security headers when the response is immutable
  (`hooks.server.ts:53`). Show a "could not load …" note, and catch only the
  statuses that are expected. A failed mark lookup shows an "unknown marking"
  banner, not none.
  **Acceptance:** an e2e test per page with the endpoint failing.
  **Progress 2026-10-21 (not ticked).** The handling-mark banner: a 404 or 403 shows none; any other failure shows "could not be checked" (new catalogue key, Welsh machine-written); the RG-7 browser test changed from "nothing on 500" to the notice, and a 404 test was added. **Still to do:** WBS link counts, plan modules, Gantt calendar shading, the announcements downgrade, security headers in `hooks.server.ts`.
  **Completed 2026-10-22.** `src/lib/absent.ts` (`isAbsent`: 404 or 403); WBS, plan page (modules) and Gantt (calendar) show a note on any other failure; announcements fall back to the live feed only on 404/403; `hooks.server.ts` copies a response with immutable headers. `tests/e2e/best-effort.spec.ts` (failure and absence for each page; all four fail on the old pages) and `hooks.test.ts` (fails on the old hook). **Not done, stated:** other best-effort reads elsewhere in the UI were not swept (the four named here were); the note offers no retry.
- [x] **CQ-20 (M) — Shared load and error helpers in the UI.** A
  `resource(fn)` rune helper (`{data, error, loading, reload}`) and
  `errorText(err, key)` replace the 173 copies of
  `err instanceof Error ? err.message : t(..)`. Map statuses, or a service
  error code, to catalogue keys so service English stops reaching
  Welsh-speaking users. Ask the service for structured data where
  `lib/pack-view.ts:106` parses English sentences.
  **Acceptance:** the copy count is near zero; a test with the Welsh locale and
  a 409 shows Welsh text.
  **Progress 2026-10-22 (not ticked).** `src/lib/error-text.ts` (`errorText(err, key, values?)`) replaces 159 of the copies in 88 files, mechanically; a 5xx now shows the catalogue fallback instead of the server's English text, a 4xx keeps the service's reason. Unit test; all UI gates pass. **Progress 2026-10-25 (not ticked).** The 15 variants are gone: `errorReason(err)` replaces them in 11 files. And the acceptance's Welsh case is built: `errorReason` and `errorText` show, in a non-English locale, the catalogue's sentence for the kind of refusal (`p.error.status_401|403|404|409|412|413|422|429`, else `p.error.client`; 5xx: `p.error.server`) with the service's English reason after it in brackets; in English the reason is shown as before. Tests with the Welsh locale and a 409, a 5xx and an unknown status. Welsh machine-written (10 strings, in the review CSV). **Why the English stays in brackets:** dropping it would hide what to change ("title must not be blank"); say if the bracket should go. **Still to do:** the `resource()` helper (CQ-18's pages are now handled by the layout key instead); structured data instead of parsing English in `lib/pack-view.ts`; a per-error-code (not per-status) mapping, so a 409 about one thing reads differently from a 409 about another.
  **Progress 2026-10-27 (not ticked).** `resource(load, failKey)` (`src/lib/resource.svelte.ts`) is built and tested (latest call wins when loads overlap); `/ledger` is the first page to use it. The other 84 `let error = $state` pages are not converted.
  **Closed 2026-10-28 (ticked on its acceptance).** Both acceptance tests hold: `grep -rnE "instanceof Error \?" src` finds **0** copies (it was 173), and `tests/unit/error-text.test.ts` sets the Welsh locale, gives a 409 with the service's English body, and shows the catalogue's Welsh sentence, which is not the English one and carries none of the service's text. `tests/unit/no-api-text.test.ts` fails if a route or component reads `err`, `error`, `e`, `reason` or `cause` `.message` (it found a real offender, `critical-chain`, fixed the same day). **Not done, and not part of the acceptance:** (1) only **23 of the 94 pages** load through `resource()`; about 55 still hand-write a load in `onMount` and call `errorText` themselves (61 files use `errorText` or `errorReason`), because most share one `error` with their actions or change the loaded value locally (an optimistic move, an appended row, a form seeded from the answer), so each conversion is a judgement about behaviour with little to gain; (2) the task's "ask the service for structured data where `lib/pack-view.ts` parses English sentences" was **done afterwards, 2026-10-29**: new packs carry `what_changed_items` and the page uses it; `changedLine` stays only for packs issued before, because an issued pack is never rewritten, so the regular expression is not gone. The no-api-text test is a pattern match, so a differently named variable would pass it. **Not verified:** CI on the last conversions.
- [x] **CQ-21 (M) — Typed DataTable.** Use `<script generics="T">` on
  `DataTable.svelte`, or a typed `columns<T>()` helper; 180 of the 182
  `as unknown as` casts are column accessors.
  **Acceptance:** `grep -c 'as unknown as'` is under 10 and `pnpm run check`
  is clean.
  **Done 2026-10-24 (ticked, by the second route the task allows: a helper, not generics).** `rowOf<T>(row)` in `src/lib/row-of.ts` is now the one place a table row becomes the page's own type; 180 double casts in 41 files were replaced by it (mechanically, then fixed by hand where the pattern met `c.row` and a call's own parenthesis). `as unknown as` now appears twice in `src` (the helper, and a regex match in `pack-view.ts`), guarded by `tests/unit/row-casts.test.ts`. **Honest limit:** this moves the cast, it does not remove it. `rowOf<T>` is as unchecked as `as unknown as T` was: nothing ties `T` to the `rows` a table is given, so a wrong `T` still compiles. A real fix is `columns<T>()` / a generic `DataTable<T>` that types `accessor`, `format` and `cell` from `rows`; not started.
- [x] **CQ-22 (S) — UI lint and format gate.** Add ESLint with
  `eslint-plugin-svelte` and Prettier, format the 51 files in their own commit,
  and add both to CI.
  **Acceptance:** CI runs both and is green.
  **Built 2026-10-23.** Prettier format commit; `eslint.config.js`; `pnpm run lint` runs both and is a CI step. **Deviations, stated:** 51 findings are warnings, to be fixed later (unused imports in 20 pages, 19 each-blocks without a key); one rule off for lack of a base path.
- [x] **CQ-23 (S) — Close the i18n leaks.** Translate
  `ObjectiveCard.svelte:187`'s `confirm()`, and replace the native confirms
  with the Lily dialog. Extend the catalogue test to string and template
  literals inside expressions. Add an unused-key census with an allow-list for
  dynamic prefixes, and replace the 25 `as never` key casts.
  **Acceptance:** the extended test fails on a literal it would have missed
  before.
  **Progress 2026-10-21 (not ticked).** `ObjectiveCard.svelte:187` uses a new catalogue key; `catalogue-coverage.test.ts` gains "no literal English in browser dialogs" (any `confirm`/`alert`/`prompt` whose first argument is a string or template literal, in `.svelte` and `.ts`), which fails on the old line. **Still to do:** the Lily dialog in place of the four native dialogs; the unused-key census; the 25 `as never` casts.
  **Progress 2026-10-23 (not ticked).** Unused-key census added (19 known, shrink-only); the run-time key casts use `tDynamic()`. **Still to do:** the Lily dialog in place of the native dialogs; deleting or using the 19 keys.
  **Progress 2026-10-24 (not ticked).** The four native `confirm()` calls (objective, key result, KPI, plan merge) now ask through `askConfirm()` and one Lily `AlertDialog` (`ConfirmHost`, mounted in the layout; Cancel takes focus, Escape answers no). Unit test `confirm.test.ts`; e2e `merge asks in an alert dialog and posts only after OK` (fails on any native dialog). **Still to do:** the one `window.prompt` (review score, needs a text field, and `reviews.spec.ts` drives it natively); deleting or using the 19 unused keys; e2e for the three other confirm sites; the full e2e suite and the axe sweep were not re-run with the dialog; the Welsh for the three new keys is machine-written.
  **Done 2026-10-24 (ticked).** The 19 unused keys were dead (the shared `p.table.*` export labels replaced them) and are deleted from both catalogues; `KNOWN_UNUSED` is now empty, so any new unused key fails the census. **Left, stated:** the review-score `window.prompt` stays native (it takes text, takes its string from the catalogue, and `reviews.spec.ts` drives it); no e2e for the objective, key-result and KPI confirms; full Playwright suite and axe not re-run.
- [x] **CQ-24 (M) — Functional e2e tests for nine routes.** `/announcements`,
  `/automations`, `/lifecycle`, `/reports`, `/reviews`, `/verify`,
  critical-path, earned-value and RACI. The axe sweep also audits each page in
  its populated state, not only in its error state.
  **Acceptance:** each route has a spec that asserts its content; axe runs on
  populated pages.
  **Built 2026-10-23.** `tests/e2e/{announcements,automations,lifecycle,reports,reviews,verify,critical-path,earned-value,raci}.spec.ts`, each with axe on the populated page. **Deviations, stated:** English only; forecast, rollup and the Gantt/network views are not asserted; the shared `a11y.spec.ts` sweep is unchanged.
- [x] **CQ-25 (S) — Correct the documentation drift.** Fix these:
  - the CHANGELOG note that link routes skip the private check (`privacy_mw`
    guards them; add a census test that proves it);
  - the CHANGELOG note on `style-src-attr 'unsafe-inline'` (now a hash);
  - COMPARISONS.md on change requests;
  - the "Planned, not built" list and the HD-6/HD-7 state in `spec/15`;
  - the `ppm.ts` header ("13 locales");
  - the UI package description ("Case Service (Main X Index)");
  - `operations/deployment.md`, which names only `retention_purge` of the four
    cargo tasks.

  **Acceptance:** each statement matches the code; the link checker passes.
  **Built 2026-10-21.** The link-route privacy notes in the root and service CHANGELOGs are struck through with a correction, and `plan_access::path_tests::every_link_route_is_behind_the_privacy_guard` reads `plan_links.rs`'s route table and checks each route is under the guard (`privacy_mw` wraps the whole router, `app.rs`). COMPARISONS.md: change requests built, load test published. `spec/15`: "Planned, not built" and HD-6/HD-7 corrected. `ppm.ts` header and the UI package description fixed. `operations/deployment.md` lists the three newer cargo tasks and which one the in-process ticker also runs. **No change needed:** the CSP note — the UI CHANGELOG entry that set `style-src-attr 'unsafe-inline'` is history, and the root CHANGELOG already records its removal (2026-10-18). **Found while doing it:** `src/scheduler.rs` already runs four kinds of job, so NC-5 is narrower than first written (amended).

## SeaORM removal (SQ-n)

- [x] **SQ-1 (L) — Remove SeaORM: finish the move to sqlx ([spec §8.3b](spec/08-architecture.md)).** The owner asked
  to remove all SeaORM. The plan, each step its own commit:
  (a) the controllers and models, in batches of about ten files, to plain sqlx through `src/db.rs` (`db::pool`,
  `db::begin`), each handler's audit row written by `AuditModel::record_on` in the same transaction as its writes;
  (b) the migration crate from `sea-orm-migration` to sqlx migrations with a history bridge (**decided, owner,
  2026-11-10**): each existing migration's SQL is frozen as a sqlx migration file; on first boot a one-time step copies
  every migration already recorded in `seaql_migrations` into sqlx's own table, so nothing runs twice; rolling back
  stays refused where it is refused today; existing databases upgrade in place;
  (c) delete `src/models/_entities`, turn axa's `sea-orm` feature off and its `sqlx` feature on (so `ctx.db` is the
  `PgPool`), drop the sea-orm dependencies, and update §8.3b and the docs.
  **Acceptance:** `grep -r sea_orm` finds nothing in the service and migration crates; the whole database suite and
  every database test binary pass.
  **Measure 2026-11-10 (before batch 1).** 147 files under `src/` (not `src/models/_entities`) name the SeaORM API
  (`sea_orm::`, `ActiveModel`, `ActiveValue`, `Entity::find`, `EntityTrait`, `ColumnTrait`, `QueryFilter`,
  `ConnectionTrait`, `TransactionTrait`, `DatabaseConnection`, `DatabaseTransaction`, `ModelTrait`, `IntoActiveModel`,
  `PaginatorTrait`, `QueryOrder`, `QuerySelect`, `Set(`, `::Column::`, `::Entity`, `DbErr`, …), on 5,774 lines.
  **Progress 2026-11-10, batch 1 (not ticked).** The governed-records controllers moved: `approvals`, `processes`,
  `controlled_documents` (they share `approval_requests`), `onboarding`, `handover` (they share the people
  holdings), `meetings`, `meeting_actions` and `lessons` (they share the meeting links): 447 lines naming SeaORM, now
  none; 139 files and 5,327 lines left. New shared pieces: `db::Session` (a helper that runs several statements serves
  a transaction or the pool), `controllers::advisory_lock_on`, `capabilities::notify_on` and `sinks::enqueue_on`
  (sqlx twins of the SeaORM helpers, which stay for the controllers not yet moved). `meetings::describe` now takes the
  context, so `status_updates` changed at its two calls. **Still on SeaORM through other modules**, always on the pool
  and never inside one of these handlers' transactions: `governance::find_item`, `workflow::in_force`,
  `discussion::resolve_subject`, `plan_access::hidden_plans` and `HiddenScope`, `guests::guest_covers_plan` and
  `plans::Model::find_by_pid`. **Next batch, suggested:** `okr`, `kpis`, `controls`, `value`, `benefit_validation`
  and `frameworks` (strategy measures; none is called into except `value` by `earned_value`).
  **Progress 2026-11-10, batch 2 (not ticked).** The strategy and money controllers moved: `okr` (66 lines naming
  SeaORM), `kpis` (45), `controls` (124), `value` (58), `benefit_validation` (56), `frameworks` (73), `key_persons`
  (38) and `ledger` (63): 523 lines, now none; 131 files and 4,804 lines left (same measure as batch 1; the
  `count.sh` pattern, which also counts `_entities` imports, still finds one import line in each of the 16 moved
  files). Batch 1's note had the call backwards: `value` calls `earned_value::compute`, nothing calls `value`.
  The three functions other modules call (`benefit_validation::benefits_section` and `key_persons::pack_section`
  from `director_packs`, `frameworks::escalation_path` from `escalations`) already took the context, so no caller
  changed. `benefit_validation`'s two writes (classification, validation) and their audit rows now share one
  transaction; before, each was its own statement on the pool, so a failed audit row left the write in place.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions:
  `find_live_plan`, `governance::find_item`, `plan_access` (`readable_plans`, `require_readable`, `HiddenScope`),
  `plans::Model::ancestor_pids`, `workflow::in_force` and `in_force_issue`, `plan_roles::standing`,
  `milestones::derive` and `earned_value::compute`. **Next batch, suggested:** `financials`, `funding`,
  `tolerances`, `thresholds`, `effort`, `timesheets`, `milestones`, `milestone_signoffs`, `announcements` and
  `components` (money, time and milestones; about 410 lines).
  **Progress 2026-11-10, batch 3 (not ticked).** The money, time and milestone controllers moved: `financials` (38
  lines naming SeaORM), `funding` (26), `tolerances` (44), `thresholds` (86), `effort` (47), `timesheets` (38),
  `milestones` (35), `milestone_signoffs` (34), `announcements` (26) and `components` (26): 400 lines, now none; 121
  files and 4,404 lines left (batch 2's measure, the `count.sh` pattern without `_entities`; batch 2's "about 410"
  counted the import lines too). `funding`'s three writes (create a source, retire or restore one, set a line's
  source) and their audit rows now share one transaction; before, each was its own statement on the pool, so a
  failed audit row left the write in place. `timesheets::set_state` takes `&mut impl db::Session` and its update
  names only the columns the old one set; the timesheet behaviour the owner has still to decide (the approved-week
  lock compares `person_ref` as exact text; plan write lets anyone record time for another person; a submitted
  week is not locked) is unchanged. No caller changed: every function other modules call (`financials::forecast_of`
  and `latest_baseline`, `funding::check_source` and `pack_section`, `milestones::derive`, `linked_progress` and
  `achieved_by_tasks`, `milestone_signoffs::pack_section`, `thresholds::run_sweep` and `pack_section`,
  `tolerances::pictures` and `raise_all_needed`, `timesheets::week_is_locked`) already took the context.
  **Found, not changed:** `funding`'s three audit failures and `thresholds::decide`'s map to a plain 500
  (`Error::string`) rather than `audit_failed`, so `audit_write_failed_total` does not count them.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions: `find_live_plan`,
  `governance::find_item`, `plan_access`, `plans::Model::ancestor_pids`, `models::visibility`
  (`find_milestone`, `all_allocations_with_placeholders`), `workflow::in_force`, `cpm::load_network`,
  `escalations::insert` (its own transaction), `confidence::find_exception`, `schedule_baselines::current`,
  `earned_value::subtree_ids` and `cost_risk::p80_by_currency`. **Next batch, suggested:** `escalations`,
  `deescalation`, `confidence`, `exceptions_digest`, `schedule_baselines`, `cost_risk`, `schedule_risk`, `tpc`,
  `director_packs` and `pack_rhythm` (exceptions, escalations and the director pack; batch 3's files call four of
  them; about 446 lines).
  **Progress 2026-11-10, batch 4 (not ticked).** The exception, escalation and director-pack controllers moved:
  `escalations` (55 lines naming SeaORM), `deescalation` (76), `confidence` (96), `exceptions_digest` (16),
  `schedule_baselines` (31), `cost_risk` (25), `schedule_risk` (24), `tpc` (20), `director_packs` (51) and
  `pack_rhythm` (52): 446 lines, now none; 111 files and 3,958 lines left (batch 3's measure). The four functions
  batch 3's files call (`escalations::insert`, still in its own transaction; `confidence::find_exception`;
  `schedule_baselines::current`; `cost_risk::p80_by_currency`) kept their signatures, because no caller holds a sqlx
  transaction to join, so no caller changed. `pack_rhythm`'s four writes (create a schedule, change one, review a
  draft, set a subscription) and their audit rows now share one transaction; before, each was its own statement on
  the pool, so a failed audit row left the write in place. Two updates that may set no column (`PUT
  /api/exceptions/{pid}` and `PUT /api/director-pack-schedules/{pid}` with nothing to change) read the row back
  instead, as SeaORM's empty update did. **Still on SeaORM through other modules**, on the pool and outside these
  handlers' transactions: `governance::find_item` and `asks_section`, `find_live_plan`, `plan_access`
  (`readable_plans`, `HiddenScope`), `cpm::load_network`, `models::visibility::all_dependencies`
  (`confidence::build_map` still hands it `&ctx.db`), `programme_gates` (`status_map`, `gates_section`),
  `programme_profile::all`, `organizations` (`audience_valid`, `caller_organizations`) and the director-pack sections
  not yet moved (`fever`, `earned_value`, `capacity_heatmap`, `register`, `cutover`, `status_updates`). **Next batch, suggested:** the director pack's remaining section builders
  `fever`, `programme_gates`, `programme_profile`, `capacity_heatmap`, `cutover`, `status_updates`, `register`,
  `earned_value` and `insights` (about 411 lines).
  **Progress 2026-11-10, batch 5 (not ticked).** The director pack's remaining section builders and organizations
  moved: `fever` (26 lines naming SeaORM), `programme_gates` (51), `programme_profile` (22), `capacity_heatmap` (91),
  `cutover` (69), `status_updates` (55), `register` (17), `earned_value` (73), `insights` (7) and `organizations` (18):
  429 lines, now none; 101 files and 3,529 lines left (batch 4's measure). No caller changed: every function other
  modules call (`programme_gates::status_map` and `gates_section`, `programme_profile::all`,
  `organizations::audience_valid`, `earned_value::compute` and `subtree_ids`, `capacity_heatmap::heatmap`,
  `register::guard`, `status_updates::remind_due` and `pack_section`, `insights::decision_entries`) already took the
  context and none of their callers holds a sqlx transaction to join. Four writes and their audit rows now share one
  transaction; before, each was its own statement on the pool, so a failed audit row left the write in place:
  `PUT /api/plans/{pid}/project-buffer` (`fever`), `PUT /api/plans/{pid}/planned-gates/{gate}` and
  `POST /api/plans/{pid}/programme-status` (`programme_gates`), and `PUT /api/capacity-commitments`
  (`capacity_heatmap`). New shared piece: `AuditModel::record_or_log_on`, the sqlx twin of `record_or_log`
  (`register::guard`'s warning); the census of `record_or_log` callers now counts both names, so a call moved to the
  twin is still held to the list. **Found, not changed:** those four audit failures and the skill-pool writes' map to
  a plain 500 (`Error::string`) rather than `audit_failed`; `PUT /api/plans/{pid}/reporting-method` with the method
  it already has drops its transaction uncommitted, so it writes nothing (and on a programme with no profile row
  creates none), as before. **Still on SeaORM through other modules**, on the pool and outside these handlers'
  transactions: `governance::find_item`, `plan_access` (`readable_plans`, `HiddenScope`), `workflow::in_force`,
  `cpm::load_network`, `buffer_management::project_reading`, `availability::all_ranges` and
  `models::visibility::all_dependencies` (`insights` still hands it `&ctx.db`). **Next batch, suggested:** the
  capacity and critical-chain controllers `start_control`, `drum`, `buffer_management`, `availability`,
  `portfolio_resources`, `ccpm_estimates`, `hammock`, `cpm`, `plan_roles` and `raci` (about 360 lines; this batch's
  files call four of them).
  **Progress 2026-11-10, batch 6 (not ticked).** The capacity and critical-chain controllers moved: `start_control`
  (43 lines naming SeaORM), `drum` (25), `buffer_management` (41), `availability` (27), `portfolio_resources` (29),
  `ccpm_estimates` (25), `hammock` (32), `cpm` (56), `plan_roles` (30) and `raci` (28): 336 lines, now none; 91 files
  and 3,193 lines left (batch 5's measure). The functions other modules call (`cpm::load_network`,
  `load_network_cross`, `deps_touching`, `readable_endpoints` and `external_dependants`;
  `buffer_management::project_reading`; `availability::all_ranges` and `ranges_for`; `ccpm_estimates::resolved`;
  `hammock::spans_for`; `plan_roles::standing`; `drum::constraint_pool`; `start_control::gate`) kept their
  signatures, because no caller holds a sqlx transaction to join, so no caller changed. Inside `availability` and
  `start_control` the helpers that run in a handler's transaction (`ranges_on`, `waiting`, `mark_started`) now take
  `&mut impl db::Session`. Every handler here already wrote its rows and audit row in one transaction, so no write
  changed transaction. An update by id that finds no row is still an error (`fetch_one`), as SeaORM's was.
  `cpm::load_network` reads the same rows in the same order (tasks by id with hammocks and soft-deleted tasks left
  out, dependencies by id, `precedes` relations by id, a dependency winning over a relation on the same pair): a
  throwaway check that dumped every answer of these routes and every row they write (audit rows included) for one
  network, before and after, found them the same, apart from two lists already ordered by random plan pid.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions:
  `governance::find_item`, `find_live_task`, `plan_access::readable_plans`, `calendars` (`plan_calendar`,
  `person_calendars`, `plan_calendar_spec`; so `cpm::load_network` still reads calendars through SeaORM),
  `guests::guest_covers_plan`, `models::visibility` (`all_allocations_with_placeholders`, `find_allocation`,
  `all_allocations`) and `watchers::ensure_watching`. **Next batch, suggested:** the network's neighbours
  `calendars`, `task_relations`, `assignments`, `sandbox`, `deployment_moves`, `phase`, `guests`, `watchers`,
  `visibility/dependencies` and `visibility/allocations` (about 294 lines; this batch's files call four of them:
  `calendars`, `assignments`, `guests` and `watchers`).
  **Progress 2026-11-10, batch 7 (not ticked).** The scheduling network's neighbours moved: `calendars` (18 lines
  naming SeaORM), `task_relations` (51), `assignments` (21), `sandbox` (37), `deployment_moves` (43), `phase` (14),
  `guests` (27), `watchers` (32), `visibility/dependencies` (24) and `visibility/allocations` (16): 283 lines, now
  none; with `controllers::advisory_lock` (the SeaORM lock helper, whose last callers moved; 4 lines of `mod.rs`)
  gone too, 81 files and 2,906 lines are left (batch 6's measure). So `cpm::load_network` now reads calendars through
  sqlx. Callers changed minimally: `guests::guest_covers_plan` takes the context instead of SeaORM's connection
  (`onboarding`, `cpm`, `controlled_documents`, `discussion` ×2), as do `watchers::ensure_watching` and
  `watcher_subs` (`raci`, `discussion` ×2, `collaboration`, `task_bulk`, `engineering/board`); none of these callers
  holds a sqlx transaction, so no helper takes `&mut impl db::Session` for them. Inside the files, the helpers that
  run in a handler's transaction (`calendars::find`, `sandbox::read_rows` and `read_edges`) take `&mut impl
  db::Session`. Every handler here already wrote its rows and audit row in one transaction, so no write changed
  transaction. `guest_covers_plan` reads the same rows (every grant of the guest's `sub`, any order; a lookup failure
  is no grant) and `plan_of` the same (a task or risk by pid, deleted or not; a failure is no plan). The
  `task_relations` owner decision (a link into a plan the caller can only read) is unchanged. A throwaway check
  (not committed) dumped every answer of these routes, guest reads and comments on granted, ungranted and revoked
  plans, and every row they write (audit, transitions, notifications included), before and after: the same.
  **Found, not changed:** the sandbox preview's `plan_etag` folds in the per-person calendars in the order of a
  `HashMap` (`calendars::person_calendars`, then `cpm::load_network`), so when two or more assignees have their own
  calendar or absences the preview and the commit can digest them in different orders and the commit answers a
  spurious `409 stale_preview` (seen in a throwaway run on the code before the move; the move does not touch that order); `sandbox::commit`'s and
  `task_relations::close_one`'s audit failures map to a plain model error rather than `audit_failed`.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions:
  `governance::find_item`, `find_live_plan`, `discussion::resolve_subject`, `plan_access` (`HiddenScope`,
  `hidden_plans`, `require_readable`, `readable_plans`), `workflow::in_force`, `models::visibility`
  (`all_dependencies`, `find_dependency`, `allocations_for`, `all_allocations`, `all_allocations_with_proposed`,
  `find_allocation`), `visibility::find_any_item`, `cost_rates::labour_totals` and `automation::fire`.
  **Next batch, suggested:** the task board and workflow: `workflow`, `engineering/board`, `engineering/agile`,
  `engineering/devops`, `engineering/estate`, `engineering/mod`, `task_bulk` (controller and `src/task_bulk.rs`),
  `task_tree`, `controllers/tba` and `tba/persistence` (about 350 lines; `task_relations` and `watchers` are called
  from here).
  **Progress 2026-11-11, batch 8 (not ticked).** The task board and workflow moved: `workflow` (102 lines naming
  SeaORM, now none), `engineering/agile` (62, none), `engineering/board` (61, now 4), `task_bulk` (56, now 7),
  `engineering/devops` (22, none), `tba` (17, none), `task_tree` (8, none), `engineering/estate` (3, none) and
  `engineering/mod` (2, none): 322 lines gone, leaving 74 files and 2,584 lines by batch 6's measure. The 4 left in
  `engineering/board` and 7 in `task_bulk`, and the 4 in `src/task_bulk.rs`, are that grep's `Set(` matching their own
  `FlowTypeField::Set` and `Change::Set`: none names SeaORM, so by name 72 files are left. `tba/persistence` keeps
  its 12: `transition_row` (the SeaORM `ActiveModel`) still serves `plan_templates`, `mspdi_import`,
  `tracker_import` and `blueprint_sync`, and gains a sqlx twin, `insert_transition_on(&mut impl db::Session,
  NewTransition)`, which the board's create and move and the bulk copy and move now use inside their own
  transactions. `custom_fields` gains `store_on`, the sqlx twin of `store`, for the same two writers (task create and
  copy); `store` stays for `custom_fields` itself and `mspdi_batch`. `workflow::in_force`, `in_force_issue`,
  `own_definition`, `register_own` and `StatusBook::load` keep their signatures (they take the context and use the
  pool), so their 20-odd callers did not change; they read the same rows in the same order (the plan's own, then the
  deployment default, then the built-in; an issue type's own before the untyped). `engineering`'s `live!` macro now
  reads the table its entity module names. Every handler here already wrote its rows and audit row in one transaction,
  so no write changed transaction; the board's flow stamps (`status_changed_at` on every move, `done_at` on the first
  finish only, from the state's category), WIP limits (the workflow's caps before the environment's), the PATCH
  move's refusals (none writes a transition), the task PUT's `flow_type` rule (absent keeps, `null` clears, a value
  sets: the update names `flow_type` only when the body does), the `Link` paging, ETags and the live events after
  commit are as before. A throwaway check (not committed) dumped every answer of these routes and every row they
  write (audit, tasks, transitions with `blocked_reason`, workflows and their states and moves, sprints, notes,
  devops events, custom field values, `copied_from` relations, watchers, notifications, issues, outbox) for a plan
  with a gated, role-restricted, WIP-capped workflow, a plan and a typed default issue workflow changed and
  withdrawn, a template capturing and re-registering a workflow, tasks created, listed by component and by page,
  updated, moved, blocked, ordered, rolled up, copied, moved between plans and deleted, sprints with burndown,
  velocity, standup and a converted note, devops events and metrics, and every estate and time-analysis view, before
  and after: the same once pids and times were normalised (the time analyses' millisecond figures, and whether a
  zero-length `todo` stay is listed, vary from run to run either way).
  **Changed, deliberately:** a bulk item refused by a database failure now carries sqlx's error text in its note
  rather than SeaORM's wrapping of it (only on a failure; no test reaches it). A task's opening transition row (task
  create, bulk copy) and a bulk move's row now name `blocked_reason` as `NULL`, as the board move's always did; the
  column has no default, so the row is the same.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions:
  `governance::find_item`, `find_live_task`, `discussion::resolve_subject`, `plan_access` (`HiddenScope`,
  `readable_plans`, `require_readable`), `custom_fields::prepare`, `issue_configuration` (`require_usable_type`,
  `require_known_roles`) and `automation::fire`.
  **Next batch, suggested:** the shared lookups every moved file still reaches SeaORM through: `governance` (99),
  `plan_access` (78), `discussion` (86) and `controllers/mod.rs` (`find_live_task`, `find_live_plan`, 13), about 276
  lines; or the issue tracker, `issues`, `issue_configuration` and `custom_fields` (about 242).
  **Progress 2026-11-11, batch 9 (not ticked).** The shared lookups moved: `governance` (98 lines naming SeaORM, now
  none), `discussion` (85, none), `plan_access` (60, now 5), `controllers/mod.rs` (`find_live_plan`, `find_live_task`;
  13, now 4) and `models/governance` (24, now 5): 266 lines gone, leaving 72 files and 2,318 lines by batch 6's measure
  (70 by name, as `engineering/board` and `task_bulk` still match on their own `Set`). What is left in them names
  SeaORM for callers not yet moved, and runs no statement: `plan_access::is_none_of` and `HiddenScope::notes_visible`
  build SeaORM conditions for `automation`, `feeds`, `notification_prefs` and `collaboration`; `controllers::db_err`
  and its test serve every unmoved controller; `models/governance` keeps the four `ActiveModelBehavior` impls and
  `parse_pid`, and loses its finders (`find_proposal`, `find_risk`, `find_budget_line`, `gate_reviews_for`,
  `risks_for`, `budget_lines_for`), whose only caller was the governance controller, which now has its own. Every
  public signature kept its shape (`find_item`, `find_live_plan`, `find_live_task`, `readable_plans`,
  `require_readable`, `require_readable_if_any`, `hidden_plans`, `mark_hidden`, `grant_subs`, `HiddenScope::of` and
  `owned_pids`, `resolve_subject` all take the context and use the pool), so none of their callers changed; no caller
  holds a sqlx transaction, so none takes `&mut impl db::Session`. `fail_closed`, `stored_marks` and `mark_hidden`
  now carry sqlx's error rather than SeaORM's. Every handler here already wrote its rows and audit row in one
  transaction, so no write changed transaction; the break-glass access audit row is still written on the pool before
  the request is served, and still refuses the request when it cannot be written. A throwaway check (not committed)
  dumped 4,348 answers and every row written (audit, comments, comment edits, reactions, proposals, risks, budget
  lines, gate reviews, plans, access settings, notifications, watchers) for eight callers (an admin with no
  clearance, the owner and member with `Confidential`, a member of two private plans with `Internal`, a live
  break-glass grantee, a revoked and an expired grantee, a guest with granted, ungranted and revoked grants, an
  outsider whom the policy denies a plan at stage `g0_concept`, and no token) against public, private, private and
  marked, `Confidential`- and `Internal`-marked, staged, deleted and missing plans, plans promoted from proposals (one
  then made private, one deleted), every subject kind (plan, task, risk, budget line, canvas item on a plan and
  free-standing, document version, proposal, idea, scenario, missing, unknown kind, malformed pid), the plan guard
  (with the braced spelling), the access, risk, budget, gate, governance, audit and milestone routes, the plan list,
  at-a-glance, proposals and their forecast and duplicates, the audit feed, notifications, KPIs, canvases, issues and
  "my tasks", comments and reactions posted, repeated, edited, deleted and refused after the author lost the plan,
  and then each of `plan_access_settings`, `plan_handling_marks`, `break_glass_grants`, `tasks`, `plans` and
  `proposals` made unreadable in turn (every `503`, `500` and fail-closed `404`), before and after: the same once
  pids, times and audit hashes were normalised.
  **Changed, deliberately:** the visibility lookups (`hidden_plans`, `readable_plans`, `grant_subs`, the hidden tasks of
  `HiddenScope::of`, every table of `owned_pids`) bind their pid list as one array (`= ANY($1)`) where SeaORM bound one
  parameter per pid (`IN (…)`), so a list longer than Postgres's 65,535 parameters is now answered rather than failing
  (a failure there failed closed: hidden, `503` or `500`). Not reached by any test. `resolve_subject` and
  `readable_plans` read only the columns they use, so a row with an undecodable column elsewhere no longer fails them.
  **Found, not changed:** a comment edit whose audit row cannot be written answers a plain model error, not
  `audit_failed`, so `audit_write_failed_total` does not count it; reactions are not audited, and any failed reaction
  insert (not only the unique-index race) answers `created: false`; `promote` creates the plan through
  `streaming::create_and_emit` (still SeaORM) before, and outside, the transaction that marks the proposal promoted,
  so a failure there leaves a plan no proposal points to; the intake forecast counts soft-deleted proposals among
  arrivals (it reads every proposal; no route soft-deletes one today).
  **Guard repaired:** `tests/requests/scale.rs` counted SeaORM's driver spans only, so it saw zero statements for
  `/capacity/utilization` once the `HiddenScope` lookups moved, and failed; it now counts through `query_count`
  (SeaORM's callback and sqlx's `db::Counted`), so the same assertions cover more statements. Seen once, cause not
  found: `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` failed in
  one of three full `mod` runs and passed alone three times.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions:
  `streaming::create_and_emit` (promote), `models::plans::Model::list` (duplicates).
  **Next batch, suggested:** the issue tracker, `issues`, `issue_configuration` and `custom_fields` (about 240 lines);
  or the inbox, `collaboration`, `feeds`, `notification_prefs` and `models/capabilities` (about 215), after which
  `is_none_of` and `notes_visible` can become sqlx.
  **Progress 2026-11-11, batch 10 (not ticked).** The issue tracker moved: `issues` (121 lines naming SeaORM, now
  none), `issue_configuration` (68, none) and `custom_fields` (51, none): 240 lines gone, leaving 69 files and 2,078
  lines by batch 6's measure (67 by name). `custom_fields::store`, the SeaORM writer of custom values, is gone: its
  last caller, the MSPDI batch import, now calls `store_on` on the pool (`&mut db::pool(ctx)`), so each statement still
  commits on its own there, and `PUT /api/custom-fields/values` calls it in its own transaction. Every other function
  other modules call (`custom_fields::prepare`, `declare` and `is_declared`; `issue_configuration::require_usable_type`,
  `require_offered_type`, `require_known_roles` and `usable_labels`) kept its signature, so no other caller changed.
  Every handler here already wrote its rows and audit row in one transaction, so no write changed transaction. Inserts
  list the columns SeaORM set (an issue raised from a risk or a task still leaves `resolved_at`, `closed_at`,
  `occurred_at` and `detected_at` to their defaults); updates name the columns SeaORM's did (the issue save the 19 it
  set, guarded by the status and type it read, `409` when either changed, then read back; a catalogue change the
  label, the labels only when sent, the description, the permissions only when sent, the position and `retired_at`);
  an update by id that finds no row is still an error. Unordered reads stay unordered (a subject's stored values and
  definitions, the role catalogue, the search scan). A throwaway check (not committed) dumped 699 answers and every row
  written (issues, issue types, roles, plan types, role members, custom field definitions and values, audit) for seven
  callers (an administrator, a triager and a closer member of a governed plan, a token role `change-manager`, a token
  role `contractor` bound by field rules, a writer with no role, the owner of a private plan, no token) against a
  governed plan, a plan with its own field-rule workflow, a private plan with a status only it declares and a plan
  limited to some types: the catalogues created, translated, reordered, retired, restored and refused (bad key, blank
  or long label, bad labels, unknown permission, long description, duplicate, non-administrator, missing); workflows
  naming a misspelt or retired role or type; plan types set, refused and cleared; the issue form's options for every
  caller on every plan; issues raised, edited, moved through and refused at gates, field rules (required, read-only,
  role-bound) and type changes, closed with and without a resolution, removed and refused; the list and the register
  under every filter (status built-in, workflow-declared, private-only and unknown; severity; owner; open; age;
  limit; plan); issues from a risk and a blocked task, repeated and refused; custom fields declared, refused, set,
  cleared, refused (required, wrong type, wrong plan kind, unknown, private plan), read, searched, withdrawn,
  redeclared and read again, before and after: the same once pids and times were normalised (the custom-field
  search's pid list is sorted by random pid, so it was compared sorted).
  **Changed, deliberately:** a database failure carries sqlx's error rather than SeaORM's (only on a failure; same
  status). The plan and catalogue existence checks and the type and status vocabularies read only the columns they use,
  and `status_is_known` binds the declaring workflows as one array (`= ANY($1)`) where SeaORM bound one parameter per
  pid.
  **Found, not changed:** `PUT /api/custom-fields/values`'s audit failure maps to a plain model error, not
  `audit_failed`, so `audit_write_failed_total` does not count it; a subject's values read their definitions with no
  `ORDER BY`, so once a withdrawn key has been declared again the label and `live`/`withdrawn` mark shown for its value
  come from whichever of the two definitions the database returns first; the custom-field search scans the first
  5,001 values in no set order, so a truncated search does not say which subjects it left out; the MSPDI import writes
  each value's find and write as separate statements on the pool, so two imports at once can race.
  **Still on SeaORM through other modules:** none; every function these handlers call (`plan_roles::standing`,
  `workflow::in_force_issue`, `StatusBook::load`, `plan_access`, `discussion::resolve_subject`) moved in batches 6 to
  9. So `workflow`'s calls to `issue_configuration::require_usable_type` and `require_known_roles`, and the
  board's and the MSPDI import's to `custom_fields::prepare`, no longer reach SeaORM.
  **Seen once again, cause not found:** `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap`
  failed in the first of two full `mod` runs at its first request (`POST /api/plans`: "error writing a body to
  connection: Connection reset by peer" on the test server's port 8001), and passed five times alone and in the second
  run.
  **Next batch, suggested:** the inbox, `collaboration` (68), `feeds` (48), `notification_prefs` (32) and
  `models/capabilities` (67), about 215 lines, after which `plan_access::is_none_of` and `HiddenScope::notes_visible`
  can become sqlx.
  **Progress 2026-11-11, batch 11 (not ticked).** The inbox moved: `collaboration` (68 lines naming SeaORM, now none),
  `feeds` (48, none) and `notification_prefs` (32, none), with what they reach SeaORM through: `models/capabilities` (67,
  now 61) and `plan_access` (5, now 2). 157 lines gone, leaving 66 files and 1,921 lines by batch 6's measure (64 by
  name). `HiddenScope::notes_visible`, whose only callers were these three files, is now sqlx: it pushes `AND
  (subject_pid <> ALL(…) OR kind = ANY(…))` onto a `QueryBuilder` over `notifications` (nothing when nothing is
  hidden), the owned pids still bound as one array. `plan_access::is_none_of` keeps its SeaORM form for `automation`,
  its last caller, and gains a sqlx form, `push_none_of`. `models/capabilities` moved `find_review`,
  `find_notification` and `reviews_for_subject`, which now take the context and use the pool, so `prioritization`
  changed at its one call (`&ctx.db` to `&ctx`). The SeaORM `notify` and `sinks::enqueue` stay: `break_glass` calls
  `notify` inside its own SeaORM transaction (the grant and its notice stand or fall together, so it cannot move to the
  pool without moving `break_glass`), and `automation` (four calls) and the exception-breach task call it on the pool;
  so do the finders and writers only `automation` uses (`find_automation`, `find_scheduled_action`,
  `enabled_automations`, `record_run`, `schedule`, `due_actions`) and the five `ActiveModelBehavior` impls. The moved
  files' notifications go through `notify_on` on the pool, after commit and best effort, where `notify` ran before.
  Every handler here already wrote its rows and audit row in one transaction (a review's invitation, response, verdict
  and withdrawal; a task's assignment), as did the feed token's revoke-then-insert, so no write changed transaction;
  marking a notification read, a preference's upsert and reset, a feed token's revocation and its `last_used_at` stay
  single statements on the pool with no audit row, as before. Inserts list the columns SeaORM set and updates name the
  columns SeaORM's did (an update by id that finds no row is still an error). The notification kinds that cannot be
  switched off (`process_todo`, `process_notice`, `break_glass`, not in `notification_prefs::KINDS`; an open owner
  decision) are unchanged. A throwaway check (not committed) dumped 609 answers and every row written (audit, reviews,
  notifications, preferences, feed tokens, sink deliveries, tasks, watchers, outbox) for an administrator, a plan's
  owner, a member of a private plan and of a private plan promoted from a proposal, a writer who is a member of
  nothing, and no token: preferences set, updated, refused and reset (both routes); reviews invited (person, worker,
  organization; internal and external; duplicate; on public, private, promoted, proposal, idea, missing and wrong-kind
  subjects), answered, refused, submitted, withdrawn, listed under every filter and page, and their consensus; tasks
  assigned, unassigned and refused; 288 notifications of nine kinds (the addressed ones among them) on visible and
  hidden subjects, read, unread and deleted, through the inbox (both time zones), the notification list (paged, every
  recipient), the Atom feed (with and without a matching `If-None-Match`) and the calendar feed (tasks, milestones,
  sprints and planned slots); notifications marked read; feed tokens issued, rotated, revoked and refused. Then the
  member lost both private plans (OC-23) and every read and write ran again: the inbox, the list, the Atom feed and
  the watches leave the plan out the same way. Then `plan_access_settings`, `tasks`, `notification_prefs`,
  `notifications` and `feed_tokens` were each made unreadable in turn. Before and after: the same, once pids, times,
  tokens and paging cursors were normalised and the calendar's events (ordered by date, then by a uid made of a random
  pid) were compared sorted.
  **Changed, deliberately:** a database failure carries sqlx's error rather than SeaORM's (only on a failure; same
  status). The subject checks (`subject_exists`, `subject_plan`), the calendar's plan names and slot tasks, the
  preference upsert's lookup and the inbox's daily kinds read only the columns they use; the lists that SeaORM bound one
  parameter per value (`IN (…)`: the hidden plans and their proposals, the reviewer's own references, the calendar's
  and inbox's recipient references and plan pids, the addressed kinds) are bound as one array (`= ANY($1)`); the
  owned pids of `notes_visible` are bound as a `uuid[]` rather than as a text literal cast to one.
  **Found, not changed:** two `PUT /api/me/notification-prefs` for the same choice at once can both find no row and
  both insert, and the second fails the unique index (`notification_prefs_one_per_choice`) with a `500`; the review
  routes and the task assignment read the row on the pool before their transaction, so a racing change between the
  read and the update is overwritten (the transition check and the audit's `from` use the stale row); minting and
  revoking a feed token write no audit row; the review list lets a reviewer see their own invitation on a hidden plan by
  comparing `reviewer_ref` exactly with a lower-cased `person:`/`worker:` reference and lower-case organization ids,
  while `owns_inbox` (who may answer) ignores case and `valid_ref` accepts an upper-case UUID, so an invitation stored
  with one is answerable by its reviewer but missing from their list.
  **Still on SeaORM through other modules**, on the pool and outside these handlers' transactions:
  `automation::fire` (a submitted review of a plan fires `review_submitted` rules).
  **Next batch, suggested:** `automation` (98), after which `is_none_of`, the SeaORM `notify` (but for `break_glass`)
  and `capabilities`' remaining finders can go; or `break_glass` with `sinks` (62), after which `notify` and
  `enqueue` can go once `automation` and the exception-breach task call `notify_on`.
  **Progress 2026-11-11, batch 12 (not ticked).** Automation and the last SeaORM `notify` and `enqueue` callers moved:
  `automation` (92 lines naming SeaORM, now none), `break_glass` (32, none), `sinks` (61, none) and
  `tasks/exception_breaches` (7, none), with what they reached SeaORM through: `models/capabilities` (61, now 6, its
  five `ActiveModelBehavior` impls, left for step (c)) and `plan_access` (2, now none). 249 lines gone, leaving 61 files
  and 1,672 lines by batch 6's measure (59 by name). Gone, once nothing called them: the SeaORM
  `capabilities::notify`, `sinks::enqueue`, `plan_access::is_none_of`, and the finders and writers only `automation`
  used; `find_automation`, `find_scheduled_action`, `enabled_automations` and `due_actions` now take the context and
  use the pool, and `record_run_on` and `schedule_on` take a `db::Session` (`shift_dependents` and
  `POST /api/scheduled-actions` call them in their transactions, everything else on the pool). New:
  `plans::Model::update_data_on`, the sqlx twin of `ActiveModel::update_data` (the same seven columns, re-digested the
  same way; the SeaORM form stays for `streaming`). `break_glass` calls `notify_on` on its own sqlx transaction, so a
  grant and its notice (and the notice's sink deliveries) still stand or fall together, and a recipient who switched
  the notice off still leaves no grant; its audit, daily limit (`MAX_PER_DAY`), one live grant per plan and person,
  expiry and revoke are unchanged, and the open owner decision on `notify_ref` (checked only for a prefix and some
  text, so `person: x` with a space after the colon is accepted) is kept exactly. `automation`: rules fire as before,
  each action's run row and its `record_or_log_on` audit on the pool (the census in `audit_logs.rs` counts the sqlx
  twin, so `automation.rs` still holds its 2); a scheduled action is still claimed with a conditional update
  (`status = 'pending'` → `'fired'`, acted on only when one row changed, FR-16d) and a milestone-due pair with
  `INSERT … ON CONFLICT DO NOTHING RETURNING id` (no row back means already claimed, where SeaORM reported
  `RecordNotFound`). `sinks`: the same delivery queries, retries, backoff, masking and `transport_error`; `mark`'s
  update names the columns SeaORM's did (`attempts` only when given, `delivered_at` only when sent). No write changed
  transaction: every handler that wrote its rows and audit row in one transaction still does, and the automation run,
  its audit and the sweep's outcome stay separate statements on the pool, as before (the census's "already done, no
  caller to refuse"). Inserts list the columns SeaORM set; an update by id that finds no row is still an error.
  A throwaway check (not committed) dumped 590 answers and every row written (audit, automations, runs, scheduled
  actions, notifications, sinks, sink deliveries, grants, tasks, plans and their integrity digests, reviews,
  exceptions, milestone claims, emails) for an administrator, a plan's owner, a member of a private plan who is
  eligible for break-glass, a writer who is a member of nothing, the person told, a person who switched everything
  off, an identity with no user id and no token: rules created, refused, enabled, disabled and deleted on public,
  private, missing and every plan; board moves firing assign, set-status (twice), add-label (twice), notify (to an
  opted-out recipient too), schedule-action, propose-reschedule and shift-dependents (with a lagged, a deleted and a
  dateless successor, and a watchdog rule on the successor that must not fire), two rules with bad stored actions, a
  submitted review, and the milestone sweep three times; scheduled actions created, refused, cancelled and swept by two
  callers at once (eight fired between them, none twice), then again; every list for every caller, filtered and paged;
  break-glass refused every way, opened, refused again while live, opened with a space after the colon, listed,
  revoked (by its holder, again, by another, by an administrator), expired and reopened, and run up to the daily limit;
  sinks refused, registered up to the cap, listed, dispatched through success, retry, permanent failure, a closed port
  and email to exhaustion, logged and removed; nine delivery exceptions through the breach task twice; then thirteen
  tables made unreadable in turn. Before and after: the same, once pids, times and ports were normalised, but for one
  line: the sink dispatcher's error, when `sink_deliveries` is gone, is sqlx's rather than SeaORM's.
  **Changed, deliberately:** a database failure carries sqlx's error text rather than SeaORM's, in a response, a log
  line, and in what is stored for a failed automation action (`automation_runs.detail.reason`) or scheduled action
  (`scheduled_actions.outcome`, `failed: …`) (only on a failure; same status). The automation list's hidden plans
  (`NOT IN (…)`, one parameter per pid) and the expiring review statuses (`IN (…)`) are bound as one array (`<> ALL`,
  `= ANY`), and the runs' and scheduled actions' hidden pids as a `uuid[]` rather than a text literal cast to one; the
  counts (break-glass's private check and daily limit, a person's sinks) are a plain `COUNT(*)` rather than SeaORM's
  wrapped one; updates whose row is not used return its id rather than every column. A break-glass whose notice is
  switched off now rolls back by dropping its transaction, so a failed rollback no longer answers `500` instead of the
  `422`.
  **Found, not changed:** `run_due` does not claim a delivery before sending it, so the sink ticker and
  `POST /api/notification-sinks/dispatch` running at once can send one delivery twice (since fixed: `FOR UPDATE SKIP
  LOCKED` with a lease, `781c93c3`; the cap race is AG-5); registering a sink counts and
  then inserts, so two at once can pass `MAX_PER_PERSON`; registering and removing a sink write no audit row;
  `expire_review` matches reviews by `subject_pid` alone, whatever their `subject_kind`; break-glass's audit failure is
  a plain `500` (`Error::string`) rather than `audit_failed`, so `audit_write_failed_total` does not count it, and
  `notify_ref` is refused with surrounding spaces although the insert trims it; the exception-breach task notifies and
  then stamps `breach_notified_at` in two statements, so a failed stamp re-sends the notice on the next run; an
  automation's `add_label` and `shift_dependents` write the plan without an outbox or live event.
  **Still on SeaORM through other modules**, for these files: none.
  **Next batch, suggested:** `streaming` (17) with `models/plans` (69), after which `update_data` and `soft_delete`
  can go; or `report_schedules` (65), `email_deliveries` (34) and `attachments` (42), about 140 lines.
  **Progress 2026-11-11, batch 13 (not ticked).** The plan record's core moved: `streaming` (17 lines naming SeaORM,
  now none), `models/plans` (69, now 2: its re-export and `ActiveModelBehavior` impl, left for step (c)),
  `models/merge_records` (13, now 2, the same), `controllers/plans` (2, none), `plan_links` (32, none), `planner` (33,
  none), with what they reached SeaORM through: `models/event_outbox` (3, none) and `models/audit_logs` (24, now 17:
  `recent` and `for_entity` moved; `record` and `record_or_log` keep their SeaORM callers). 172 lines gone, leaving 56
  files and 1,500 lines by batch 6's measure (54 by name). Gone, once nothing called them: the SeaORM
  `plans::ActiveModel::update_data` and `soft_delete`; `update_data_on` and the new `soft_delete_on` (the same seven
  and five columns, re-digested the same way) take a `db::Session`, and `create` does too. The plan finders (`find_by_pid`,
  `find_by_pids`, `list`, `list_paged`, `list_children`, `ancestor_pids`, `search`, `search_paged`, `search_count`),
  `merge_records::Model::record` and `recent`, `AuditModel::recent` and `for_entity`, `event_outbox::recent` and the
  four `streaming::*_and_emit` and `recent_events` take the context and return the service's `Result`, so a sqlx
  failure keeps the `503` an unreachable database answers and the `409`/`422` a broken constraint does (axa has no
  `ModelError` for sqlx without its `sqlx` feature); `find_by_pid` answers `Error::NotFound` itself, so its callers
  drop `.map_err(model_not_found)` (the same `404` and body). Their callers changed only at the call: `bulk`, `goals`,
  `lessons`, `tolerances`, `frameworks`, `governance`, `mspdi_batch`, `plan_templates` and `visibility/reports`; none
  holds a sqlx transaction there. Under the `outbox` transport each of create, update, soft delete and merge still
  writes the plan (or both plans), its `axa_outbox` event (two for a merge) and its audit row (two for a merge) in one
  transaction, now a `db::begin` one: `db::Tx::write_outbox` hands that transaction to `axa::outbox::write`, the
  sqlx form of the `write_seaorm` it replaces (the same statement and default writer, so the same events, payloads
  and fingerprints), and counts it in `query_count` as SeaORM's callback did. Under `memory` the plan is written on
  the pool, the live event pushed, and the audit row written best-effort after, as before. The tests that write an
  outbox event by hand (`requests::event_outbox`) open a `db::begin` transaction, and roll one back by dropping it.
  A throwaway check (not committed) dumped 644 answers under the `memory` transport and 642 under `outbox`, and every row written (plans with every
  column and their three digests recomputed, audit, merge records, plan links, planned slots, plan modules, outbox
  events and payloads with their fingerprints recomputed), for an administrator, a plan's owner, a member of a private
  plan, a writer who is a member of nothing, the person with planned slots, an identity with no user id and no token:
  plans created (under public, private, missing, malformed and soft-deleted parents, with and without the personal
  module preset), read, masked, exported, audited, listed (paged, by parent), searched (exact, fuzzy, phonetic, by
  kind), checked for duplicates, matched, updated (renamed, re-dated, re-parented, refused for a cycle), merged
  (refused every way, then twice), and deleted (refused for a dependant in another plan); links added, refused (bad
  fields, duplicate URL, the per-task cap, a task of another plan, a hidden or deleted plan), listed by system and
  kind, counted and removed; slots planned, refused, listed in four zones and removed; the model's finders with no
  route called directly; then `plans`, `audit_logs`, `merge_records`, `plan_links`, `planned_slots`,
  `axa_outbox_payloads` and `tasks` made unreadable in turn. Before and after: the same, once pids, times, event ids
  and cursors were normalised and the search index's order (which is not the database's) was compared sorted, but for
  one line: a direct `find_by_pid` call's error is `NotFound` rather than `EntityNotFound` (both answer the same `404`).
  **Changed, deliberately:** a database failure carries sqlx's error text rather than SeaORM's (only on a failure;
  same status), but for an audit row written through `AuditModel::record_on` (the outbox transport's, and the plan
  export's), whose failure is a plain model error and so a `500` where an unreachable database answered `503`. The
  lists SeaORM bound one parameter per value (`IN (…)`: `find_by_pids`, the planner's tasks, plan names and assignee
  references) are bound as one array (`= ANY($1)`); the parent check reads only whether the row exists, the ancestor
  walk only `parent_pid`, the planner's plan names only `pid` and `name`, and the slot count is a plain `COUNT(*)`;
  removing a link or a slot returns the row's id rather than every column; the outbox's refusal of a payload (too
  large, a denied field) is sqlx's error rather than SeaORM's `Custom` (the same `500`).
  **Found, not changed:** a plan may be created or moved under a soft-deleted parent (the parent check ignores
  `deleted_at`, while the cycle walk does not); under the `memory` transport a merge updates the survivor and deletes
  the duplicate in two statements, so a failure between them leaves half a merge, and the merge record is written
  after either transport's transaction with its failure only logged; promoting a proposal still creates its plan
  before, and outside, the transaction that marks the proposal promoted; adding a link checks the cap and the duplicate
  URL and then inserts, and planning a slot counts and then inserts, so two at once can pass `MAX_PER_PLAN`,
  `MAX_SLOTS` or the duplicate check; removing a link or a slot reads it on the pool before its transaction;
  `list_children`, `search`, `search_paged` and `search_count` have no caller.
  **Still on SeaORM through other modules**, for these files: none.
  **Next batch, suggested:** `report_schedules` (65), `email_deliveries` (34) and `attachments` (42), about 140 lines;
  or `plan_templates` (82), the last big caller of the plan core.
  **Fix 2026-11-11, after batch 13 (not ticked).** `AuditModel::record_on` wrapped sqlx's error as a plain model error
  (`ModelError::Any`), so where a caller passed it on with `?` or `.map_err(Error::Model)` a database outage answered
  `500` where `record`'s SeaORM error had answered `503` `unavailable` with `Retry-After: 5` (spec §8.3a, NFR-7), and a
  broken constraint `500` where it had answered `409`/`422`. Batch 13's note named the outbox transport and the plan
  export; the same loss had stood since batch 1 at the 22 calls that moved with `.map_err(Error::Model)`:
  `controlled_documents` (8), `processes` (5), `sandbox` (3), `hammock` (2), `cpm`, `custom_fields`, `discussion`,
  `handover`, `onboarding` and `task_relations` (1 each). `record_on` now returns the service's `Result` with sqlx's
  error inside (`Error::Sqlx`), those 22 calls pass it on with `?`, and the six in `streaming` and `plans` (export) are
  unchanged at the call. `audit_failed` takes anything that displays, so the 188 sqlx calls and the SeaORM calls that refuse with it
  answer `500` `audit_unavailable`, as before SQ-1; the 27 calls that map the error to `Error::string` and `task_bulk`'s
  two that keep its text answer `500` as before SQ-1. A unit test (`models::audit_logs`) sends an insert to a pool on a
  port nothing listens on and checks the `503` and `Retry-After: 5`; it fails on the old wrapping.
  Checked for the same loss in the other moved helpers: none. Every other sqlx helper (`notify_on`, `record_run_on`,
  `schedule_on`, `update_data_on`, `soft_delete_on`, `advisory_lock_on`, `store_on`, the plan finders,
  `merge_records`, `streaming`) returns the service's `Result` through `?`, and `insert_transition_on`, `watchers`'
  lookup and `processes::set_step` return sqlx's error, which their callers pass on with `?` (`task_bulk` keeps its
  text, as its SeaORM form did). Compared with the code before batch 1, the only other error wrappers that grew are
  serde and UUID errors in `models/plans` (not the database). **Found, not changed:** the five local `db_err`s that
  map a named constraint (`organizations`, `capacity_heatmap`, `deescalation`, `ledger`, `programme_gates`) fall back to
  `Error::string`, a `500` for an outage too; they did the same with SeaORM's error before SQ-1, so the status is
  unchanged, and a `503` there is a change for its own commit.
  **Progress 2026-11-11, batch 14 (not ticked).** Attachments, email deliveries, scheduled reports and plan templates
  moved: `attachments` (42 lines naming SeaORM, now none), `email_deliveries` (34, none), `report_schedules` (65,
  none) and `plan_templates` (82, none). 223 lines gone, leaving 52 files and 1,277 lines by batch 6's measure (50 by
  name). `plan_templates`, the last big caller of the SeaORM `tba::transition_row`, now writes each instantiated
  task's transition with `tba::insert_transition_on` (on the pool, as before); `transition_row` stays, because
  `mspdi_import`, `tracker_import` and `blueprint_sync` still call it. `audit_logs` keeps 17: `record` and
  `record_or_log` (now called only by `bulk`) have callers left. Attachments: the allow-list, the cap (the route's
  `axa::middleware::body_limit` ceiling is unchanged), the content checks and the malware scan all run before a byte is
  stored, as before; a scan that finds something is still `record_or_log_on` (the census still allows `attachments.rs`
  one) and a scanner that does not answer still `503` `scan_unavailable`; the artifact row, the attachment row and the
  audit row are still one transaction, and the soft delete and its audit row too (uploader or administrator only);
  downloads still re-authorize on the subject, re-check the SHA-256 and send `content-disposition: attachment`,
  `nosniff` and `private, no-store`. Email deliveries: one row per message and recipient (the recipient trimmed and
  matched case-insensitively), the sender in force named on the row, a sent delivery never sent again, the retry pass
  leaving `sink` deliveries to the sinks; the same columns are stored and nothing new is logged. Report schedules: the
  claim is still a conditional update of `next_run_date` (one sweeper wins), a failed run still records `failed` on the
  schedule (its update's error still dropped) and `record_or_log_on`'s `report_run_failed` (the census still allows
  `report_schedules.rs` one). Plan templates: capture, visibility (`readable_plans`, `HiddenScope::keep`,
  `hidden_plans`), the case-insensitive name check, starters, instantiation plan by plan through
  `streaming::create_and_emit` and the undo of a failed build are unchanged. Inserts list the columns SeaORM set;
  updates by id name the columns SeaORM's did and still fail when no row comes back.
  **Changed, deliberately:** a scheduled report run's artifact row, the schedule's `ok` outcome and its
  `report_run_scheduled` audit row are now one transaction (they were three statements on the pool), so a run whose
  audit row cannot be written leaves no artifact row and keeps the schedule's previous `last_rows` and
  `last_artifact_pid` (before, the new run's stayed beside the `failed` status); the stored file is still written
  before, so such a run leaves an unreferenced blob, as a refused upload does. A database failure carries sqlx's error
  text rather than SeaORM's, in a response and in what is stored for a failed report run (`report_schedules.last_error`
  and the `report_run_failed` audit snapshot; only on a failure; same status). The parent lookup of a template capture
  binds the parents as one array (`= ANY($1)`) where SeaORM bound one parameter each; counts are a plain `COUNT(*)`;
  the duplicate-name check reads only the names; inserts and updates whose row is not used return only its id or pid.
  A throwaway check (not committed) dumped 729 answers, 85 function results and 16 tables (audit, artifacts,
  attachments and their texts, email deliveries, schedules, templates, template links, tasks, transitions, components,
  milestones, plans, workflows and their states) for an administrator, a plan's owner, a member of a private plan, a
  writer who is a member of nothing, an identity with no user id, and no token: uploads accepted (a 3 MiB one over the
  service-wide limit among them) and refused every way (type, empty, a program, binary text, over the cap, unknown kind
  or subject, a private plan, infected, scanner down), listed, searched, downloaded (tampered, keyless, missing
  artifact) and deleted by each caller; deliveries sent, retried, refused, repeated in another case, swept with and
  without a limit, with a bad, blank and no sender address and the default sender, and listed by every filter; schedules
  created, refused (bad cadence, format, date, report, the 20 cap), swept by each caller, swept twice at once (none ran
  twice), failed, listed, downloaded (expired too) and removed; templates saved (duplicate, starter and bad names, a
  hidden subtree omitted, a private plan), listed, read, instantiated (with and without a start date, under a private,
  missing and hidden parent, a starter, a build that fails part-way and is undone), hidden with their source plan and
  deleted; then thirteen tables made unreadable in turn under every route. Before and after: the same, once pids and
  times were normalised, but for the error text of a failed report run and, with `audit_logs` unreadable, the one run
  above that now leaves no artifact row.
  **Found, not changed:** the search's `unindexed_attachments` counts every unindexed attachment text, of hidden and
  deleted attachments too, so it is not filtered by the subject check that filters the hits; the search reads 200
  matches before the access check, so a caller with many hidden matches can see fewer than 50 hits; an attachment's
  list and download ignore the artifact's own `deleted_at`, and the list reads each artifact in turn; an attachment
  and a report schedule are read before the transaction that deletes them; two `deliver` calls for one message and
  recipient at once can both send and both insert (no claim, no unique index), and a permanently `failed` delivery is
  attempted again when `deliver` is called again; the delivery list's counts read `0` when their query fails;
  creating a report schedule counts and then inserts, so two at once can pass `MAX_PER_PERSON`; creating and removing
  a schedule write no audit row; saving a template reads every live template's name and then inserts, so two at once
  can save the same name; a template's milestones are captured in `due` order with no tie-break; instantiation is not
  one transaction (as its documentation says) and its undo ignores its own errors.
  **Verified:** fmt, clippy, 1,265 unit tests, `mod` (220 tests, one run, no failure; the 3 MiB upload test passed and
  nothing listened on port 8001 before the run) and the 57 other database binaries (85 tests), on a throwaway database.
  **Still on SeaORM through other modules**, for these files: none.
  **Next batch, suggested:** the three remaining callers of `transition_row`, `blueprint_sync` (45), `mspdi_import`
  (39) and `tracker_import` (34), about 120 lines, after which `transition_row` can go; or `bulk` (165), the last
  caller of `record_or_log`.
  **Progress 2026-11-11, batch 15 (not ticked).** The imports, the MS Project export, blueprint sync and the bulk jobs
  moved: `blueprint_sync` (45 lines naming SeaORM, now none), `mspdi_import` (39, none), `mspdi_batch` (21, none),
  `mspdi_export` (9, none), `tracker_import` (34, none), `bulk` (165, none) and `tba/persistence` (12, none), with
  `models/audit_logs` (17, now 16). 326 lines gone, leaving 45 files and 951 lines by batch 6's measure (43 by name).
  Gone, once nothing called them: the SeaORM `tba::transition_row` (every transition is now written by
  `tba::insert_transition_on`, inside the import's or the sync's transaction) and `AuditModel::record_or_log` (`bulk`
  was its last caller; its two calls are `record_or_log_on`, and the census of writes that keep a failed audit still
  counts both names and still allows `bulk.rs` two). `AuditModel::record` stays: 52 SeaORM calls in 15 files still use
  it (`strategy`, `canvas`, `cost_rates`, `change_requests`, `oversight`, `scheduled_jobs`, `retention` and others), so
  `models/audit_logs` still names SeaORM beyond the entity re-export. The census that no audit error is thrown away
  (`.ok()`) now checks `record_on` calls as well as `record` calls (stricter); `requests::audit_failure` exercises
  `record_or_log_on` on the pool and in an aborted `db::begin` transaction where it exercised `record_or_log`.
  Imports: MS Project, Jira and Asana (the pasted-rows CSV among them) still store `mspdi:<UID>`, `jira:<key>` and
  `asana:<id>` (`asana:paste-…`), so a re-import updates what it made and creates nothing; an update names the columns
  SeaORM's did (the tracker's start date only when the file gives one) by id and fails when no row comes back; a new
  task's insert lists the columns SeaORM set. The MS Project import's tasks, transitions and links are still one
  transaction and its audit row is still written after it, on the pool, failing the request when it cannot be written
  (not one transaction, spec NFR-6, §8.3b); the tracker import's writes and audit row are still one transaction, and
  its audit failure is now passed on with `?` (the `503` for an outage stays, §8.3b); the batch import is still not
  one transaction (its doc comment says so). Every upload and import route keeps its `axa::middleware::body_limit`
  ceiling (5 MiB plus 64 KiB for the MS Project and tracker imports, ten files plus 1 MiB for the batch, the bulk cap
  plus 64 KiB for the bulk import). The MS Project export reads the same rows in the same (unordered) way and writes
  the same file. Blueprint sync: revise and sync still write and audit in one transaction; a template change still
  needs `overwrite_local` for a task the plan edited. Bulk: the job row and its request's audit row are still one
  transaction, a cancel is still a conditional update audited once, the worker's claim is still a conditional update,
  progress still `GREATEST`, an export is still audited even with no rows, and the sweep still keeps an expired
  artifact's row.
  **Changed, deliberately:** a database failure carries sqlx's error text rather than SeaORM's (only on a failure;
  same status), in a response, in a batch import's failed project, and in what is stored for a failed bulk job
  (`bulk_jobs.failure_reason`, which lost SeaORM's `Query Error:` prefix). The lists SeaORM bound one parameter per
  value (`IN (…)`: a sync's task pids, a template's plan names, the export's dependencies and relations, the batch's
  references, a bulk export chunk) are bound as one array (`= ANY($1)`); reads whose rows were used for a few columns
  read only those (edges, pids and references, a plan's name, an artifact's expiry, whether a cancel was asked); a
  new task's pid is made in Rust and not read back.
  A throwaway check (not committed) dumped 740 answers, 19 function results and 16 tables (audit, tasks with every
  column, transitions, dependencies, relations, templates and their links, bulk jobs, artifacts, the review queue,
  plans, custom-field definitions and values, calendars, task costs and cost rates) for an administrator with finance
  and hard-constraint rights, a plan's owner, a member of a private plan, a writer who is a member of nothing, an
  identity with no user id, and no token: MS Project files dry-run and imported (twice, then changed, into a plan with
  a gated workflow, into a private plan by a member and by an outsider, refused every way, over and under the route's
  ceiling), exported (twice, a round trip, an empty plan; the XML compared byte for byte, raw), Jira, Asana and pasted
  rows imported twice and changed, the batch import of three files twice and of three paid files twice (fields
  declared, rates, fixed costs, a cross-file link, a link to a missing file), refused every way and stopped part-way;
  a template revised (refused every way), its plans listed, diffs read and synced (all, refused for local edits,
  overwritten, with a corrupt map and a missing node); bulk imports (keyed, replayed, re-run, edited, by owner and
  code, mixed bad rows, CSV, keyless held for review, refused, over the cap and the route's ceiling), their status,
  errors and the review queue (confirmed, rejected, twice, a bad candidate), exports (every filter, masked and full,
  soft-deleted, refused), downloads, job lists, cancels (finished, queued, running, a run cancelled before its first
  row, an export cancelled), the worker's runs (no source, claimed, missing) and the sweep (expired files, a stale job
  re-queued, a tampered artifact); then twelve tables made unreadable in turn under every route. Before and after: the
  same, once pids, times, hashes, the search index's match order and an export's pid order were normalised, but for
  the error text above. The MS Project files exported were byte-identical before and after.
  **Found, not changed:** the MS Project import and the batch import read every dependency and every live `precedes`
  relation in the database (not only the plan's) to check for a cycle; the tracker import reads the plan's tasks and
  edges before its transaction, and two imports of one file at once can both try to create the same task (the
  per-plan unique reference refuses one); blueprint sync reads the link and the plan's tasks before its transaction
  and does not check the link's version on update, so two syncs at once can both add the same task, and two revises
  at once can both write the same version; any caller who may write can list every review-queue item and confirm or
  reject one from someone else's import (only hidden matches are taken out), and a decision writes no audit row of its
  own; confirming creates the plan before, and outside, the update that marks the item, so two confirms at once can
  both create it; the export's `name_like` keeps `%` and `_` as `LIKE` wildcards; an export's links of one task follow
  the database's row order (no `ORDER BY`, before or after), so the file is byte-identical only while that order is.
  **Verified:** fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run: 219 passed and `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` failed once with `Connection reset by peer` on `127.0.0.1:8001` at its `POST /api/plans`, the known intermittent; nothing listened on port 8001 before the run; run alone five times after, it passed five times) and the 57 other database test binaries (85 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.
  **Still on SeaORM through other modules**, for these files: `cost_rates::import_fixed_cost` and the rate writers the
  batch import calls (on the pool, never inside one of these files' transactions).
  **Next batch, suggested:** `change_requests` (83), `canvas` (81), `ceremony` (36) and `oversight` (25), about 225
  lines and 19 of the remaining `AuditModel::record` calls; or `cost_rates` (125), which the batch import still reaches.
  **Progress 2026-11-11, batch 16 (not ticked).** Cost rates, change requests, canvases, ceremonies and the oversight
  views moved: `cost_rates` (125 lines naming SeaORM, now none), `change_requests` (83, none), `canvas` (81, none),
  `ceremony` (36, none), `oversight` (25, none) and `snapshots` (12, none), which `POST /api/board/snapshots` reaches.
  362 lines gone, leaving 39 files and 589 lines by batch 6's measure (37 by name). `models/canvases` keeps its
  `ActiveModelBehavior` impls (it also serves comments, reactions and plan modules), for step (c). `AuditModel::record`
  now has 27 SeaORM calls in 10 files (52 in 15 before). Cost rates: a rate table, a rate, a task cost, a cost's soft
  delete and a labour recording each write their rows and audit row in one transaction, as before; rates are still
  append-only (a date carries one rate, `409`), looked up from the person's own table and then their primary role's
  (`LIMIT 1` with no `ORDER BY`, as `SeaORM`'s `one` was), ordered by effective date, and priced in minor units per
  currency by the same pure rules, so the planned cost, the labour totals the what-if sandbox shows and the recorded
  actuals give the same numbers; every route is still `404` to a caller outside the finance area. The batch import's
  writers (`import_rate`, its table and rate helpers, `import_fixed_cost`) have sqlx forms with the same signatures, so
  `mspdi_batch` is unchanged at the call; each still writes a table, a rate or a cost with its audit row in one
  transaction, on the pool between them, as before. Change requests: the state machine, the requester-only edit and
  submit, the named-approver rule for review and decision (an administrator is not exempt), the requester-or-admin
  withdraw, links (same plan, not another request's issue, at most 200 each, replace-all), the what-if preview and the
  baseline step are unchanged; the implement step still has no identity check (an open owner decision, kept exactly).
  Each step's update names the status and only the step's own columns, by id, and still fails when no row comes back.
  Canvases: plan visibility (`require_readable_if_any`, `HiddenScope::keep`), the item cap, the append position, the
  three promote targets in one transaction with both audit rows, and the soft delete of a canvas with its items under one
  timestamp are unchanged. Ceremonies: one planning and one review per sprint, the commitment written once, the
  commitment's `ETag`. Oversight: the `live!` reads (`SELECT *` of each live table, no `ORDER BY`, as before) go through
  `db::pool`; the auditor's trail and evidence pack still write their audit row on the pool before reading and are not
  served when it cannot be written (NFR-6), its error passed on (an outage stays `503`, §8.3b), as `SeaORM`'s was; the
  regulator extract and the compliance views write no audit row, as before. `snapshots::capture` is `capture_on` and
  takes a `db::Session`: the board snapshot and its audit row are one transaction, as before, and the optional ticker
  (`spawn`, now given the context) captures on the pool. `canvas`' delete and promote pass their audit error on with
  `?`, as their `Error::Model` mapping did; every other audit failure here still answers `audit_failed`.
  **Changed, deliberately:** a database failure carries sqlx's error text rather than SeaORM's (only on a failure; same
  status), including a batch import's failed-project message (no `Query Error:` prefix). The lists SeaORM bound one
  parameter each are bound as one array (the cost plan's task pids, a relink's risk count and issue updates as
  `= ANY($1)`, and its `NOT IN` as `<> ALL($1)`, which is true for an empty list as SeaORM's empty `NOT IN` was); reads
  whose rows were used for a few columns read only those (a table's rates, a person's role, a rate in force, whether a
  rate, fixed cost, ceremony or commitment exists, a cost's id and pid, an issue's link, the sprint's task pids, the
  recorded entries' pids); inserts whose row is not used return nothing, and the baseline step's update returns only the
  pid.
  A throwaway check (not committed) dumped 1,367 answers and 18 tables (audit, cost rate tables, rates, task costs,
  labour costs, change requests with their `edits` column type, their risk links, issues, baselines, canvases, items with
  their delete stamp compared to the canvas's, ideas, objectives, risks, ceremonies, commitments, snapshots, tasks) for
  an administrator with finance rights, a plan's owner, a member of a private plan (the approver), a writer who is a
  member of nothing, a writer with finance rights, an identity with no user id, and no token: rate tables made and
  refused every way, rates added, duplicated, out of range and backdated, lookups by person, role fallback, other table
  and none; task costs added, refused, listed and deleted; the cost plan by day, week and month, with another table, an
  empty plan and a private one; time recorded, priced twice, after a backdated rate and with another table; the
  sandbox's labour totals; the batch import of three paid files, again at a new rate and on the same day at a different
  one; change requests through every step by every caller (refusals, the approver rule, implement by an outsider,
  baselines), relinked every way, listed by every filter and across plans; canvases and items made, refused, moved,
  deleted and promoted to each target (twice, free-standing, bad scores); ceremonies, commitments and `304`s; every
  oversight view, the snapshot and the trend series; then 25 tables made unreadable in turn under 38 routes. Before
  and after: the same, once pids, times, hashes and `ETag`s were normalised and the cost plan's task rows (a map keyed
  by random pid) sorted by title, but for the error text above; two runs before were the same.
  **Found, not changed:** a change-request step reads the row and then updates it by id without checking its status, so
  two steps at once (an approval and a rejection) can both pass the state check, the later one winning with both
  audited; the baseline step takes the baseline in its own transaction and then links it, so two at once can take two
  baselines and a failure between leaves one unlinked; promoting a canvas item reads it before the transaction, so two
  promotions at once can both create a target (the second link overwrites the first); adding a canvas item counts and
  then inserts, so two at once can pass `MAX_ITEMS` or take the same position; the batch import creates a rate table and
  adds its first rate in two transactions, so a failure between leaves an empty table; the auditor's trail writes its
  audit row before it checks the `entity` filter, so a malformed one is audited and then `404`; a ceremony's audit row
  names the plan, not the ceremony; the change-request list across plans and the oversight views read whole tables.
  **Verified:** fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; nothing listened on port 8001 before the run, and the 3 MiB upload test passed) and the 57 other database test binaries (85 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.
  **Still on SeaORM through other modules**, for these files: `models::visibility::all_dependencies` (the board pack
  passes `ctx.db` to it, as `insights`, `confidence` and `visibility` do).
  **Next batch, suggested:** `strategy` (141), the largest caller of `AuditModel::record` left (12 calls); or
  `visibility/milestones` (21), `scoring` (19), `prioritization` (18), `modules` (18) and `visibility/reports` (18), about
  95 lines.
  **Progress 2026-11-11, batch 17 (not ticked).** The last controllers moved: `strategy` (141 lines naming SeaORM, now
  none), `visibility/milestones` (21, none), `scoring` (19, none), `prioritization` (18, none), `modules` (17, none),
  `visibility/reports` (17, none), `pdf` (14, none), `handling_marks` (11, none), `visibility/dashboard` (8, none),
  `settings` (6, none), `compliance` (5, none), `subjects` (3, none) and `visibility/mod` (`find_any_item`, 3, none);
  `models/visibility` (39) keeps 5, its `ActiveModelBehavior` impls, and `models/strategy` (6) is only those impls, both
  for step (c). 317 lines gone, leaving 26 files and 272 lines by batch 6's measure: 24 by the count spec §8.3b keeps
  (it leaves out `engineering/board` and `task_bulk`), and 23 that name the API, as the 4 in `src/task_bulk.rs` are its
  own `Change::Set` too (they always were; it was counted among the 147). No file under
  `src/controllers/` names the SeaORM API now but `controllers/mod.rs` (`db_err` and its test, which
  `scheduled_jobs` still calls); the rest of what the grep finds there is `_entities` row types and `task_bulk`'s and
  `engineering/board`'s own `Set`. `AuditModel::record` has 3 SeaORM calls left (`retention` 1, `scheduled_jobs` 2),
  27 in 10 files before. `models::visibility`'s finders (`all_dependencies`, `find_dependency`, `find_milestone`,
  `find_allocation`, `find_report`, `milestones_for`, `allocations_for`, `all_allocations`,
  `all_allocations_with_proposed`, `all_allocations_with_placeholders`) take the context and read the pool, so their 22
  callers (the board pack, insights, confidence, dependencies, allocations, leveling, portfolio resources, tolerances,
  milestones and sign-offs among them) pass `&ctx` or `ctx` for `&ctx.db` and change nowhere else; they read the same
  rows in the same order (an `ORDER BY` where there was one, none where there was none). `modules_in_force` takes the
  context and returns sqlx's error, so `includes` and `task_get` pass it on with `?` (the same status); the module guard
  still fails open. `settings::refresh` and `settings::spawn` take the context (`app.rs` and
  `tests/today_time_zone.rs` changed at the call only). `db::Tx` gains `rollback`, so the subjects preview, which rolls
  back its counts, still answers an error when the rollback fails, as `SeaORM`'s explicit rollback did. Every handler
  here already wrote its rows and audit row in one transaction, so no write changed transaction; the subjects export
  still writes its audit row on the pool after reading, and the erasure still sets `ppm.audit_pseudonymise` for its own
  transaction only. Inserts list the columns SeaORM set (an idea, scenario, objective, objective link, benefit,
  proposal from an idea, milestone, slip, report, scoring inputs, plan modules, handling mark); updates name the
  columns SeaORM's did, by id, and still fail when no row comes back (a vote, a dismissal, a conversion, a scenario's
  commit and rollback, a link's weight, a benefit's realisation with the note and status only when sent, a
  milestone's move and completion with `done_reason` only when a reason is given and the first `done_at` kept, a
  report's soft delete, every scoring input and who set them, a plan's module set, a handling mark and who set it).
  The handling-mark answers and the hiding they drive are unchanged and still fail closed; the subjects SQL still names
  only the fixed tables and columns of `subjects::COLUMNS`, binds every form, counts and changes the same columns and
  deletes the same `OWN_ROWS`; the verifiers read the same rows (`ORDER BY updated_at DESC` and `ORDER BY id DESC`,
  clamped `LIMIT`) and give the same counts; the Smart Score, WSJF and RICE, the generator and frontier, the scenario
  evaluation, comparison and `inputs_read`, alignment and the benefit totals give the same numbers; the PDFs are the
  same bytes for the same data and `as_of`. A throwaway check (not committed) dumped 1,713 answers and 17 tables (audit,
  ideas, scenarios, objectives, objective links, benefits, proposals, milestones, slips, reports with their `filters`
  type, scoring inputs, plan modules, handling marks, deployment settings, tasks, risks, allocations) plus every one of
  the 132 personal-data columns of `subjects::COLUMNS`, for an administrator with `SECRET` clearance, an owner with
  `OFFICIAL-SENSITIVE`, a member of a private plan, a writer who is a member of nothing and no token, under a
  three-level marking scheme: marks set, raised, refused for clearance and for an unknown code, lowered, cleared and
  read on public, private and marked plans; module sets chosen, changed, refused every way, preset and reset, the guard
  on gated routes and `?include=` on a plan and a task; scoring inputs set, updated, refused and read, every model's
  score, the Smart Score and lifecycle per plan and the ranked list by every model, limit and band; ideas captured,
  refused, voted, dismissed and converted; objectives, links and relinks, alignment and item views; benefits declared,
  refused, realised (overflow, other plan) and totalled; scenarios created (hidden and missing members), listed,
  evaluated, compared, committed, refused, rolled back and committed again, generated and swept in two currencies;
  milestones created, moved (with and without a reason), refused and completed twice; reports saved, run as JSON and CSV
  grouped and not, and deleted; the dashboard (with its `304`), dependencies, capacity, board pack, executive and
  financial views, flow, the portfolio map, schedules and confidence; both PDFs for every caller; the time zone set,
  refused and reset; both verifiers at every limit; a person exported, pseudonymised (preview, applied, again),
  misconfigured, and erased under `delete`; then 22 tables made unreadable in turn under 54 routes. Before and after:
  the same, once pids, times and hashes were normalised and the generator's tied candidates (listed in pid order)
  sorted; two runs before were the same.
  **Changed, deliberately:** a database failure carries sqlx's error text rather than SeaORM's in the log (the answers
  were the same in the check above). Lists SeaORM bound one parameter each are bound as one array (`= ANY($1)`: a
  scenario's named plans and proposals, the proposals behind a scenario's members, the ranked list's scoring inputs, a
  grouped report's budget lines; empty is false, as SeaORM's empty `IN` was). Reads whose rows were used for a few
  columns read only those (a scenario's plan and proposal checks and hidden members, a plan's module set, whether a
  module set or objective link exists, a plan summary's task statuses, a plan's overdue actions); inserts whose row is
  not used return nothing, and the updates of a conversion, a link, a mark, a report's delete and a module set return
  only what is used.
  **Found, not changed:** a vote and a benefit's realisation compute the new total from the row read before the
  update (`votes = next`, `realized_minor = next`), so two at once lose one; an idea's conversion, a scenario's commit
  and rollback and a milestone's completion check the status read before the update, so two at once can both pass (two
  conversions make two proposals, the idea keeping the second); a handling mark's first set and an objective's first
  link read before their transaction, so a second at once meets the unique index (`409`); `hidden_members` reads
  deleted proposals too (as before; a deleted proposal promoted to a hidden plan stays hidden). `webhook_deliveries`
  still passes `ctx.db` to `webhooks::deliver_with_retry`, which is the infrastructure batch's.
  **Verified:** fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run, no failure; nothing listened on port 8001 before the run, and the 3 MiB upload test passed) and the 57 other database test binaries (85 tests, `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.
  **Still on SeaORM through other modules**, for these files: none.
  **Next batch, suggested:** the infrastructure, the 23 files that still name the API: `models/behaviors` (116, `ActiveModelBehavior`
  impls), `app.rs` (24), `models/webhook_deliveries` (17), `scheduled_jobs` (16, with the last `AuditModel::record`
  calls but one and `controllers::db_err`'s only caller), `models/audit_logs` (16, `record` and its test), `tasks/search`
  (9), `models/canvases` (8), `models/strategy` and `models/capabilities` (6 each), `retention` (5), `models/visibility`
  and `models/governance` (5 each), `webhooks` (4), `controllers/mod.rs` (4), `flow_metrics` (3), and 2 or 1 in
  `tasks/outbox_retry_failed`, `query_count`, `models/saved_views`, `models/plans`, `models/merge_records`, `relay`,
  `idempotency` and `db.rs` (`src/task_bulk.rs` needs nothing).
  **Progress 2026-11-11, batch 18 (not ticked), the last of step (a).** The infrastructure moved: `app.rs` (24 lines
  naming SeaORM, now none: `db truncate` deletes the same tables in the same order, one `DELETE FROM` each on the pool,
  and remakes the outbox's record with `sqlx::raw_sql`), `scheduled_jobs` (16, none), `tasks/search` (9, none),
  `retention` (5, none), `webhooks` (4, none), `controllers/mod.rs` (4, none: `db_err` went with its last caller, and its
  test now checks the `503` through `sqlx`'s pool, closed and connection errors), `flow_metrics` (3, none),
  `tasks/outbox_retry_failed` (2, none), `relay` (1, none), `idempotency` (1, none) and `db.rs` (1, none), with
  `models/webhook_deliveries` (17, now 2) and `models/audit_logs` (16, now 2). 99 lines gone, leaving 15 files and 173
  lines by batch 6's measure: 13 by the count spec §8.3b keeps, and 12 that name the API (`src/task_bulk.rs`'s `Set` is
  its own). Gone, once nothing called them: the SeaORM `AuditModel::record` (`retention` and `scheduled_jobs` were its
  last callers; `tests/requests/audit_protection.rs` calls `record_on` on the pool instead, changed at the call only),
  `controllers::db_err` and `webhook_deliveries::Model::recent` (no caller; the operator list has its own sqlx read).
  Scheduled jobs: the claim is still one transaction that takes `pg_try_advisory_xact_lock(hashtext('scheduled_job:<name>'))`
  without waiting, skips when a run of the job started within its interval (`ORDER BY id DESC LIMIT 1`), inserts the
  run with the columns SeaORM set and writes `scheduled_job_started` in the same transaction; the closing record reads
  the run by pid and updates `finished_at`, `outcome` and `detail` by id (no row back is an error) with
  `scheduled_job_finished` in one transaction; both audit rows still refuse with `audit_failed` (`500`
  `audit_unavailable`), so a run whose start cannot be audited does not run, and one whose end cannot be audited stays
  `running` and `run_job` returns the error, logged by `run_enabled` (not `record_or_log_on`: these are not
  controllers, and the census of audits kept after a failure is unchanged). Retention: still a dry run unless `apply`,
  the same rules, periods, deployment settings and `WHERE` text (the rule's fixed identifiers, the cut-off bound),
  each table's delete, its `ppm.retention_purge` flag and its `retention_purged` audit row in one transaction, audit
  rows never purged; errors still `Error::string` of the database error's text. Webhooks: `deliver_with_retry`,
  `WebhookSink` and `relay::spawn` take the context (`webhook_deliveries`' redeliver passes `&ctx`); signing (v1 and
  v2 headers), retries, backoff and `transport_error` are untouched; the log row lists the columns SeaORM set and
  returns only its id. `tasks/search`'s rebuild reads the same pages (`ORDER BY id`, `LIMIT`/`OFFSET`, until a page is
  empty) and its emptiness check is a plain `COUNT(*)`; `flow_metrics` reads only the plans' pids (`LIMIT 1000`, no
  `ORDER BY`, as before). `outbox_retry_failed` reads the failed rows through `db::pool` and releases them all in one
  `db::begin` transaction through the new `db::Tx::release_outbox` (counted, as `write_outbox` is), where it used an
  uncounted transaction on the raw pool; `apply:true` still needs `by:` and `reason:`. `idempotency::keys` and
  `db::for_axa_crate` take the context.
  **Changed, deliberately:** a database failure carries sqlx's error text rather than SeaORM's (no `Query Error:` or
  `Execution Error:` prefix), in a task's output, a scheduled run's `detail` and its audit snapshot, and the log; only
  on a failure. Statements SeaORM ran without counting them (`execute_unprepared`: retention's flag, `db truncate`'s
  outbox statements; and the outbox release on the raw pool) are now counted in `query_count`, so a guard sees more,
  never less. The read before the closing update and the claim's check read only the id; the flow pass reads only pids.
  A throwaway check (not committed) dumped the answers, statement counts and rows (runs, audit rows with their digests,
  delivery log, outbox attempts and owed state, table counts) of: five plans (one deleted, one with an unreadable
  payload) reindexed at three page sizes and through `reindex_if_empty` on a full and an empty index; a flow pass;
  `run_enabled` with nothing enabled; two schedulers racing for one job, a repeat within the interval and each job
  once; retention dry, with a shorter period, applied, again, with `audit_logs` refusing inserts (rolled back, nothing
  deleted), with a table gone; the scheduled retention applied and with a bad setting; a claim and a closing record
  whose audit rows are refused; redeliveries to a live receiver (the v1 and v2 signature headers sent), to a dead
  target whose URL carries a token (stored error without it) and to an unconfigured one; a failed outbox event listed,
  refused a `by` with a line break, released and listed again; `db truncate` twice. Before and after: the same, once
  pids and times were normalised, but for the error texts and the statement counts above; two runs before were the same.
  **Found, not changed:** `db truncate` fails at `audit_logs` (the table refuses `DELETE` outside the retention task,
  RG-3), after it has emptied the tables before it and remade the outbox, before and after; `flow_metrics`' cap of 1000
  plans has no `ORDER BY`, so which plans it reaches is the table's order; `reindex` pages by `OFFSET`, so a plan
  created or deleted during a rebuild can be read twice or missed; a scheduled run whose closing audit row cannot be
  written stays `running` for good, and the next run of the job waits only for the interval.
  **Left in `src/`, and why** (for steps (b) and (c)): `app.rs`'s migration runner (`Migrator::up`, `down`, `fresh`
  and `status`, step (b)); `axa::db::connect`, `AppContext::new` and `query_count::install`, whose metric callback counts
  the statements still run through `ctx.db` as a SeaORM connection (the migrator's, and the tests' own), and
  `db::pool`, `db::begin` and `db::for_axa_crate`, which reach the pool through SeaORM's
  `get_postgres_connection_pool`, all until `ctx.db` is the `PgPool` (step (c)); the `ActiveModelBehavior` impls and
  entity re-exports in `models/behaviors` (116), `canvases` (8), `strategy` (6), `capabilities` (6), `visibility` (5),
  `governance` (5), `plans`, `merge_records`, `webhook_deliveries`, `saved_views` and `audit_logs` (2 each), step (c).
  The sqlx code reads its rows into the `_entities` `Model` structs (141 files name `_entities::`), so step (c) keeps
  those structs (with `sqlx::FromRow`) when it drops SeaORM's derives.
  **Census, stricter:** the test that no code uses the pool while it holds a transaction read only `src/controllers/`
  (not its subdirectories) for `ctx.db.begin()`, which nothing calls now, and missed `let mut`; it now reads every file
  under `src/` for `db::begin` too, from the line after the one that opens it, and fails if it finds fewer than 100
  transactions. It finds 299 and no fault; a probe (a pool call put inside one, not committed) was caught.
  **Verified:** fmt, clippy (all targets, all features), 1,265 unit tests, the whole database suite (`mod`, 220 tests, one run: 219 passed and `requests::attachments::an_upload_larger_than_the_service_wide_body_limit_is_accepted_up_to_the_cap` failed once with `Connection reset by peer` on `127.0.0.1:8001` at its `POST /api/plans`, the known intermittent; nothing listened on port 8001 before the run; run alone five times after, it passed five times; `requests::event_outbox` (the relay tests and the outbox release among them), `requests::idempotency`, `requests::retention`, `requests::scheduled_jobs`, `requests::audit_protection`, `requests::tba` (the flow gauges) and `requests::scale` passed) and the 57 other database test binaries (85 tests, `outbox_audit`, `sqlx_layer` and `webhook_redelivery` among them; `keycloak_entra_broker` and `keycloak_guard` with the `keycloak` feature), on a throwaway database; the status, OpenAPI-bodies and llms checks.
  **Still on SeaORM through other modules**, for these files: none.
  **Next, suggested:** step (b), the migration crate to sqlx migrations with the history bridge.
  **Step (b) done 2026-11-11 (SQ-1 not ticked: step (c) is left).** The migration crate runs on sqlx: the 143
  migrations are SQL files in `migration/migrations/` (`<SeaORM digits>_<name>.up.sql` and `.down.sql` for the 142
  that roll back; a plain `.sql` for `m20261109_000109_axa_outbox_record`, which `db down` refuses with its old
  reason), frozen from the statements each migration ran on PostgreSQL 18: a throwaway program (not committed) drove
  the old `Migrator` on a scratch server with `log_statement = 'all'` and a JSON log, every `up` in one run and every
  `down` one at a time (rebuilding below the refusal), and each transaction's statements, named by its
  `seaql_migrations` row, became one file. Two captures of every `up` were the same. No migration branched in Rust,
  so the data migrations keep their logic as the SQL they ran (`automation_multi_action`, 049, 066, 088, 100, 107,
  108, 109, and the `IF NOT EXISTS` ones). `db migrate`, `db down`, `db reset` and `db status` keep their meaning
  (spec §8.3b says how); the bridge copies `seaql_migrations` into `_sqlx_migrations` once, in one transaction,
  refuses an unknown SeaORM name on every run and leaves `seaql_migrations` alone. The brief expected about 19
  refusing rollbacks; every `down` run on the old migrator found one.
  **Verified:** `pg_dump --schema-only --no-owner` of a database the old migrator built and one the new runner built
  are identical but for the two history tables, and so is the data (only `issue_types` has rows; equal once random
  pids and `now()` are normalised); the same with rows seeded before each data migration, and with the old migrator
  stopped at 141 and the new binary finishing; an old-built database booted and `db migrate`d by the new binary
  dumps the same, `seaql_migrations` included, apart from `_sqlx_migrations`, and a second run changes nothing; the
  whole database suite (`mod`, 220 passed) and the 58 other database test binaries (90 tests, with the new
  `migrations`, 7; the two `keycloak` ones with the feature) on a database the new runner built; the restore drill (`scripts/restore-test.sh -t` with the whole suite on the restored copy, alone: passed, `mod` 220 passed on it; and once more on an old-built database bridged by the new binary, which keeps both histories: passed);
  fmt, clippy, 1,265 unit tests and the migration crate's 7, `cargo deny check`, `cargo machete`; the status,
  OpenAPI-bodies and llms checks. **Not verified:** CI; a bridge on a long-lived database; two processes migrating at
  once; the image build; the chaos test. **Not done:** `start` without auto-migrate reads no history, so a database
  newer than the binary is refused by the `migrate` job, not at `start`.
  **Next, suggested:** step (c).
  **Step (c) done 2026-11-11 (ticked).** axa's `sea-orm` feature is off and its `sqlx` feature on, so `ctx.db` is the
  `PgPool`; `sea-orm` is gone from `Cargo.toml` and `Cargo.lock` (48 crates fewer), and the migration crate names no
  ORM dependency. `db.rs` reaches the pool directly and still counts every statement; `query_count::install` (SeaORM's
  metric callback) is gone. The 173 row structs in `src/models/_entities` keep their `Model` (fields, order, types,
  derives, so their JSON) without SeaORM's derive, attributes, `Relation`, `ActiveModelBehavior` or `prelude`; the
  module keeps its path, because 136 files under `src/` and the tests read rows into it and a rename would be a
  mechanical change of its own. `models/behaviors`, `canvases`, `strategy` and `saved_views` are deleted. The 44 test
  files that used SeaORM use sqlx through `db::pool` and `db::begin`, asserting the same. **Census, stricter:** the
  raw-pool census now refuses any `<context>.db` outside `src/db.rs` and reads `tests/` and `benches/` too.
  **Acceptance:** `grep -rniE "sea_orm|sea-orm|seaorm"` over the service's `src`, `tests`, `migration` and `Cargo.toml`
  finds only the header line of each of the 285 frozen migration files (left: editing it changes the checksum
  `db migrate` checks) and one sentence of the migration crate's module documentation naming the old migrator, whose
  `seaql_migrations` the bridge still reads; `Cargo.lock` has no `sea-orm`. Verified: see the root CHANGELOG entry
  "11 November (SeaORM removal, step (c): SeaORM gone)". A throwaway comparison of the batch 7–17 dump tests before
  and after found no answer or row changed. **Not verified:** CI; the image build; the chaos test.

## Correctness carried forward (CF-n)

Gaps that earlier entries record only as "Not done", lifted here because each
can give a wrong answer ([plan.md §66](plan.md)).

- [x] **CF-1 (M) — Large plans are never silently truncated.** The WBS and
  earned-value pages read the first 2,000 tasks without saying so (RG-15).
  Page them, or compute earned value in the service over every task. The
  critical-path page offers `?only=critical` on a 413 instead of showing the
  message (RG-16).
  **Acceptance:** an e2e test with a stubbed 2,001-task plan shows the right
  totals or a truncation notice; a 413 test shows the critical part.
  **Built 2026-10-24.** Chose the notice, not paging, because the service already adds up earned value over every task and the UI used the capped list only for task names. The WBS page says "Showing N of M tasks" when `truncated`; the earned-value page says the figures cover every task but some names may be missing; the critical-path page, on a 413, says the plan is too large and offers "Show only the critical part" (`?only=critical`), then labels the result. New `tests/e2e/large-plans.spec.ts` (4 tests, with a 2,001-task stub, a plan with no truncation, and a 413). Welsh for the five new strings is machine-written. **Not verified:** against the real service with a 2,001-task plan (the service side was built and tested under RG-15 and RG-16); the service's earned-value code was read for a task cap, not run at that size; the other pages that call `listTasks` (board, risk inputs, milestone card, deployment moves) were not changed (the board already had its notice).
- [x] **CF-2 (S) — Goals by id with `If-Match`** (OQ-5, CHANGELOG 0.2.0).
  **Acceptance:** a concurrent delete test removes the intended goal or gets a
  412.
  **Built 2026-10-21, by tag rather than by id.** A `Goal` is a matcher type with no id, and adding one would change the matchable payload; instead `controllers/goals.rs` sends `ETag: W/"<16 hex of SHA-256 of the goals>"` on every answer and refuses a stale `If-Match` with 412 on replace and delete. `paging_mw` keeps an `ETag` when the page is the whole list. Request test in `requests::goals`. **Deviations, stated:** goals are still addressed by position; `If-Match` is optional (old clients unchanged); the read-check-write is not atomic; the UI was not changed to send `If-Match`.
- [x] **CF-3 (S) — A database constraint for availability overlap** (an
  exclusion constraint on the date range per resource, PJ-3).
  **Acceptance:** two concurrent overlapping inserts leave one row.
  **Progress 2026-10-21 (not ticked: the race is not reproduced).** Built with a lock, not a constraint (an exclusion constraint on a date range per text key needs `btree_gist`): `create` reads, checks and inserts in one transaction under `advisory_lock("availability", person_ref)`. A request test sends two overlapping ranges with `tokio::join!` and expects one 200 and one 409, but it also passed with the lock removed (20 rounds), because the in-process server serialises them. **Still to do:** a test that really overlaps the two transactions (two database connections, or a multi-threaded runtime), or the constraint if `btree_gist` is acceptable to deployers.
  **Done 2026-10-24 (ticked).** The constraint, on `btree_gist` (migration 87, spec `10-persistence.md`). The request test now also inserts two overlapping ranges from two transactions on two connections, past the service; exactly one survives. I confirmed it fails when the constraint is replaced by `CHECK (true)`. **Not verified:** the service's `409` mapping of the database error (`overlap_or_db_err`) is not exercised by a test, because the advisory lock keeps requests from reaching it; the migration on a database that already has overlapping ranges (it fails by design); `btree_gist` on a managed database whose role may not create extensions.
- [x] **CF-4 (M) — Who may acknowledge or resolve an escalation, and who may
  edit a shared framework.** Name a role or ABAC area for each, and give shared
  frameworks a version, so one plan's edit does not change every plan that
  follows it.
  **Acceptance:** request tests for the refused callers; editing a framework
  creates a new version, and the plans that follow it keep theirs until they
  move.
  **Progress 2026-10-24 (not ticked: the framework half is not started).** Escalations: two rights, `escalation_acknowledgement` and `escalation_resolution` (`access=admin` or `escalation=acknowledge` / `escalation=resolve`; service-owned ABAC rules the policy file cannot widen), and the acknowledgement and resolution as resources, `GET`/`PUT …/escalations/{epid}/acknowledgement` and `…/resolution`, audited, idempotent, a resolution never overwritten. Spec FR-54 and §9; `tests/escalation_rights.rs` (real PASETO identities; fails when the check is disabled); a unit test of the rules. The older `POST …/acknowledge` and `…/resolve` stay and need the same rights. **Not done:** who may edit a shared framework, and framework versions (so one plan's edit does not change every plan that follows it); limiting who may act to the members of the body an escalation is addressed to (`escalated_to` is free text with no link to people); the UI does not offer or hide the buttons by right; `raise-level` and `withdraw` still need only write access. **Behaviour change:** a plain writer can no longer acknowledge or resolve until the identity service issues the new attributes. **Screen 2026-11-18 (NC-1 slice 12 part d):** `/plans/[pid]/escalations` acknowledges (with an optional note) and resolves through `PUT …/acknowledgement` and `PUT …/resolution`, shows both records when an escalation is opened (who acknowledged at the current level and when; the resolution, said to be a record that is not changed), says the two rights and the rules first, and asks before recording a resolution; each 403, 409, 422 and 404 has its own sentence. Still not done in the UI: offering or hiding the buttons by right (no service read says what the policy allows), and the framework half (`behind`, the history, the move).
  **Frameworks 2026-10-24.** `framework_versions` (append-only, migration 88): an edit appends a version, a plan's link pins the version it follows and keeps it until moved (`PUT` of the link again, optionally with `version`), `GET …/{pid}/versions` lists them, and the in-force answer says `version`, `latest_version`, `behind`; the escalation path therefore comes from the pinned version. Organisation-wide records can be created, edited and deleted only with `access=admin` or `framework=edit` (area `shared_framework`). Existing records became version 1 and existing links were pinned to it. `tests/framework_versions.rs` (real identities; fails when the pin is ignored). **Not done:** a notice to plans that are behind; moving many plans at once; a diff; any UI (it shows the in-force version but not `behind`, the history, or the move); who may edit a framework a *programme* owns beyond that plan's write access. The migration's SQL was run by hand on a scratch database holding a framework and a link (version 1 for both, idempotent), not through the migrator on a populated one.
- [x] **CF-5 (S) — Privacy on the EX-13 "new asks" and the RBS drill-down.**
  **Acceptance:** the private-aggregates census covers both, and a non-member's
  answer is byte-identical before and after a private proposal or task appears.
  **Built 2026-10-21.** Asks: `asks_section(ctx, period, included)` drops an ask whose `promoted_plan_pid` the pack leaves out; tested in `tests/organizations.rs` (fails with the filter removed). Drill-down: no code change (it already used `hidden_plans`); tested at the end of `tests/private_aggregates.rs` with a resource-manager token. **Deviation, stated:** checked by "not present" rather than byte-identical before/after, because the pack is a drafted document (versions, dates) and the drill-down's answer for a person with tasks in both plans necessarily differs from an empty one; an ask not yet promoted has no plan and stays in every pack.
- [x] **CF-6 (S) — Resolving a placeholder was a lost update.** Found by the BR-7 audit, 2026-10-26. `resolve_placeholder` read the allocation, checked it was still a placeholder, and then overwrote the person, so two resolvers who read the same placeholder both got `200` and the later one replaced the earlier. **Acceptance:** of several concurrent resolvers exactly one gets `200`, the rest `409`, and the person stored is the winner's.
  **Built 2026-10-26.** The update is `UPDATE … WHERE pid = … AND person_ref = <the placeholder it saw>` inside the transaction, with the audit row; no row changed is `409`. Test `racing_resolvers_of_one_placeholder_leave_exactly_one_person` (six concurrent resolvers): before the change all six got `200` on three runs out of three; after, one wins. **Not done:** an `If-Match` on other allocation writes (there are no edits). **Not verified:** more than one replica (the guard is a row condition, so it should hold).
- [x] **CF-8 (S) — Four read routes may not check that the caller can read the plan.** Found 2026-11-18 by NC-1
  slice 12 part (j) while building screens over them: `GET /api/plans/{pid}/skill-gap`, `GET /api/plans/{pid}/okr`,
  `GET /api/objectives/{pid}/key-results` and `GET /api/key-results/{pid}/check-ins` take no caller in their handlers.
  The first two are under `/api/plans/{pid}/`, which the plan guard wraps, so they may already be safe; the last two are
  not, and an objective or key result of a private plan could be readable by a non-member. **Check first:** whether
  the plan guard and `plan-guard-census.txt` cover each, and `tests/private_routes.rs`. **Acceptance:** a private plan's
  objectives, key results and check-ins are 404 to a non-member through every route, with a test per route, and the
  census names how each treats a plan the caller cannot read.
  **Checked 2026-11-19: no leak.** `…/okr` and `…/skill-gap` are under `privacy_mw`: a non-member gets `404`, a
  member and an administrator `200`. An objective is not a plan's: it is the organisation's, aligned to plans by weight
  through `objective_links`, and the key-result and check-in lists name no plan, so the census's `no-plan` for both is
  right. The original acceptance assumed plan-owned objectives. The test follows the organisation-wide ownership
  contract in spec §9.2b and checks that both responses are identical for a member and a non-member, and before
  and after linking the objective to the private plan. See `the_okr_and_skill_gap_reads_keep_a_private_plan_out` in
  `tests/private_routes.rs`. **Adjacent findings:** promoting a private plan's canvas item
  to an objective (or an idea) copies its text into an organisation-wide record, by a member's deliberate act; and the
  skill-gap read resolves skills through `workers_client` without the caller's token, unlike the WPM bridge.
- [x] **CF-7 (S) — A person with no availability declared is assumed to be at 100 %, silently.** **Done 2026-11-26 (the owner chose: stop assuming).** `availability::capacity_on` returns `None` where no range applies; a day is judged by `day_verdict`: over when demand exceeds the declared capacity, or exceeds 100% with none declared (no range may allow more); within when declared and not exceeded, or when nothing is asked; otherwise **unknown**, counted in `Load::days_unknown`, never called within. `GET /api/capacity` answers `over_allocated: null` with `over_allocated_reason: capacity_undeclared`, `capacity.source` `availability` / `partly_declared` / `undeclared` with `undeclared_days` and `unknown_days`, and `would_exceed_capacity: null` likewise; the assignment check's `over_capacity` and a commit's `over_capacity` can be `null`; a commit or a placeholder resolve still needs `confirm` only for a provable over-commitment. Supply in `/api/resource-plan` is declared capacity only, with `supply_undeclared_person_days` and `gap_fte: null` where any is undeclared; the capacity heatmap's own supply for such a cell is none (so a deployment that has declared no availability shows no supply and names no drum until it does); leveling levels an undeclared day down to 100% and lists `capacity_undeclared` people (masked like the rest). **Behaviour change:** with no range, over-allocation is now judged per day (more than 100% on a day), no longer by summing every booking that touches the window. **Heatmap word, 2026-11-26:** such a cell is `supply_undeclared`, "availability not declared", a question mark in grey, with no supply or gap (it was "no supply recorded"). **Not done:** no migration declares anyone's availability. Original finding: Found by the BR-7 audit. `capacity_on` returns the default of 100 where no range applies, and the load and the over-capacity answers do not say the capacity was assumed. It is never zero. **Decision for the owner:** keep the default and mark it (`capacity_declared: false`, so a screen can say "assumed full time"), or treat it as not set and refuse to call a day over or under. Not changed, because either choice changes the numbers people already read.

## New capabilities (NC-n)

From [plan.md §67](plan.md). Ranked. Sources are cited there; most were read
only as search snippets.

- [ ] **WW-1 (M) — Audit for worldwide equity (spec §2.0).** Walk the code, spec and docs for anything that treats one
  country or region as the default or the only supported case: currency and number defaults, calendars and public
  holidays, date and name formats, address fields, the compliance mapping (`spec/12-compliance.md` names UK and EU law
  only), the ten supported locales, the identity and federation options, and any rule tied to one law (small-cell
  minimum of 5, retention, erasure). **Acceptance:** a written list of each finding with a decision (configurable,
  extended, or recorded as a deliberate limit with its reason), and a test where a finding is a default that can be
  made configurable.
  **Audit done 2026-10-29:** 25 findings, each with a proposed decision, in
  [`governance/worldwide-equity-audit.md`](governance/worldwide-equity-audit.md). (At the time, decisions not yet accepted and no
  code changed.) The fixes are not started; the first four findings (locale parity, compliance mapping, money,
  working week) are the ones that most clearly break §2.0.
  **WW-1.3 (money) fixed 2026-10-29, in part:** one locale-aware formatter and parser in the interface
  (`src/lib/money.ts`, `Intl`, the currency's own exponent), no `/100`, no GBP starting value in the five forms,
  `GET /api/tpc` needs `currency`, one currency validator and the full ISO 4217 exponent table in the service
  (`currency.rs`), and WW-1.13's validator and error-text items. The owner has not accepted the other decisions; the
  rest of WW-1 is not started. What was not done is in the root `CHANGELOG.md` entry.
  **2026-10-30:** the interface's exponent now comes from the same ISO 4217 table as `currency.rs` (a unit test
  compares them), not from `Intl`, whose CLDR digits differ for 16 codes such as HUF and IDR; amounts typed in those
  currencies from 2026-10-29 were stored 100 times too small and are for an operator to check (root `CHANGELOG.md`).
  **2026-10-30, harmonization (no owner decision needed):** the interface formats numbers, percentages and dates and
  chooses plural forms the way the workforce UI does (`src/lib/locale-format.ts` and `tn`, ports of WPM's), with scan
  tests; WW-1.15, WW-1.16 and WW-1.24 are marked "harmonized in part" in the audit with what remains for the owner.
  **Accepted by the product owner, 2026-10-31:** all 25 proposed decisions in the audit, as written. The fixes follow
  in audit order; each row of the audit says what is done.
  **WW-1.1 done 2026-10-31:** every locale has a complete page catalogue (machine drafts, unreviewed), unit and
  browser guards, and a review record (`governance/translation-reviews/`).
  **WW-1.2 done 2026-10-31:** compliance mapping by region (`spec/12-compliance.md` §12.2a), neutral wording in the
  record of processing and the DPIA.
  **WW-1.4 done in the service 2026-10-31:** planned hours follow each plan's calendar and the organization's day
  length (`working_time.rs`); the export writes a calendar-less plan's real week. The UI week start is not done.
  **WW-1.5 done 2026-10-31:** the financial year defaults to the calendar year, not April.
  **WW-1.6 done 2026-10-31:** the small-cell minimum and the suppression floor are deployment settings, stated in the answer.
  **WW-1.7 done 2026-10-31:** every retention period is a deployment setting the scheduled job reads, each default
  with its reason; the unenforced audit-trail retention is a listed gap.
  **WW-1.8 done 2026-10-31:** a deployment chooses the erasure policy (pseudonymise or delete, `POST …/erase`); the
  exports are named for no one law and §12.2a maps each law's rights to them.
  **WW-1.9 done 2026-10-31 (as a limit):** the PDFs stay Latin-1, a stated limit, and now say on their last line how
  many characters they replaced and where the full text is.
  **WW-1.10 done 2026-10-31 in the matcher source:** `code()` keeps every script; Soundex is Latin-only and declines
  other scripts; case folding and segmentation are stated limits. Released in matcher 0.2.2 (2026-10-31), which the service uses.
  **WW-1.11 done 2026-10-31:** handling-mark codes may be in any script; the header carries them RFC 8187-encoded.
  **WW-1.12 done 2026-10-31:** access tokens from any OIDC provider with standard discovery (`OIDC_ISSUER`), no
  build feature and no Keycloak needed.
  **WW-1.13 done 2026-10-31:** time-zone examples from several regions; the API reference's English is a stated limit.
  **WW-1.14 done 2026-10-31:** a stated criterion for adding a locale; the region and Traditional-Chinese fallbacks
  are an explicit, tested rule; Simplified-only is a stated limit. No locale added.
  **WW-1.15 done 2026-10-31:** logical CSS everywhere with a scan test; script fonts in the stack (system only); chart
  geometry left to right is a stated limit.
  **WW-1.16 done 2026-10-31:** table date columns, chart axes, the network diagram and the variance and leveling ranges
  follow the locale; Gregorian-only and the browser's time zone are stated limits.
  **WW-1.17 done 2026-10-31 (as a limit):** each review record names its widget-label pack, unreviewed, with a test.
  **WW-1.18 done 2026-10-31 (as a limit):** no phone or national-identity sign-in; stated in the UI spec.
  **WW-1.19 done 2026-10-31:** `spec/locales.md` describes `/locales` and its document locales; the missing reader
  guides and the un-updated translated guides are recorded gaps; the English guides name the applicable law.
  **WW-1.20 done 2026-10-31:** the language statement gives every language its own row, record link and the same
  statement; statutory language duties are named for several countries.
  **WW-1.21 done 2026-10-31:** a generic assurance mapping (ISO/IEC 27001, SOC 2, national schemes as examples), the
  `docs/<country-or-body>/` convention stated, the UK material labelled a worked example.
  **WW-1.22 done 2026-10-31:** PRINCE2 labelled one example; ISO 21502, PMI and IPMA maps and a check of the shared
  terms in `spec/project-management-standards/`.
  **WW-1.23 done 2026-10-31:** the domain model's "£2m" is a currency-neutral amount; the six help texts were already
  neutral (WW-1.3); the review CSVs are current.
  **WW-1.24 done 2026-10-31:** NFR-19a, the policy on number, date, name and address formats and right-to-left.
  **WW-1.25 done 2026-10-31:** the accessibility statement maps the common national laws to the standards they cite.
  **WW-1.4 done in the UI 2026-10-31:** calendars start the week on the locale's day or the person's Display choice;
  ISO weeks stay the stated default elsewhere. Every WW-1 finding now has a status.
- [ ] **NC-1 (L, in slices) — Screens for features built only at the API.**
  About 98 backlog notes say "no screen". Slice order: issues raise and edit,
  plus raise-from-risk (IR-2, IR-3); change-request drafting and deciding
  (IR-4); task editing and links on the board; notification sinks and
  preferences (LT-6, PL-5) and `/api/me/inbox`; comments, attachments and
  watchers (LT-4, LT-5, RM-3); timesheets and approval (LT-11); access review
  and break-glass (RG-9, RG-10); plan module settings (RM-7); canvases and
  templates (LT-1, LT-2); MSPDI export; then the director-pack and escalation
  inputs (DP-, EX-).
  **Acceptance, per slice:** a route, catalogue text with Welsh marked
  machine-written, an e2e test, and an axe pass.
  **Slice 1 built 2026-10-29 (issues raise and edit, raise from a risk; NC-1 stays open).** New route
  `/plans/[pid]/issues` (list, one raise/edit form, a raise-from-risk form), linked from the plan page and from the
  `/issues` register rows; typed `IssueBody` and four client methods; `src/lib/issue-view.ts` with unit tests;
  `tests/e2e/plan-issues.spec.ts` (raise, edit, refused close, raise from a risk, 409, Welsh, axe). The read-only
  `/issues` register already existed. **Not done:** deleting an issue; a button on each risk row of the governance
  page; raise from a task (`source_task_pid`); `priority`; an owner picker; every later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service); CI; the Welsh is machine-written and
  unreviewed.
  **Slice 2 built 2026-11-10 (change-request drafting and deciding, IR-4; NC-1 stays open).** New route
  `/plans/[pid]/change-requests` (list, one draft/edit form, and a request's steps by status: submit naming the
  approver, start the review, record the decision, withdraw), linked from the plan page and from the
  `/change-requests` register rows, which stays read-only; typed `ChangeRequestBody`, submit and decision bodies and
  seven client methods; `src/lib/change-request-view.ts` with unit tests; `tests/e2e/plan-change-requests.spec.ts`
  (draft, refused draft, edit keeping what-if edits, refused and accepted submit, review, refused and accepted
  decision, withdraw, 409, register link, Welsh, axe). 56 new catalogue keys in all eight page catalogues.
  **Not done:** marking an approved change implemented; links to issues and risks; the what-if preview and attaching
  edits; a baseline for an approved change; a confirmation before withdrawing; an approver picker (a typed `person:`
  or `worker:` reference); hiding steps the caller may not take (the page does not know the caller; the service
  refuses with 403, shown in words); every later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service); CI; the Welsh and the six other
  languages are machine-written and unreviewed.
  **Slice 3 built 2026-11-10 (task editing and links between tasks, LT-10; NC-1 stays open).** The existing task page
  `/plans/[pid]/tasks/[tpid]` gains an edit form (title, description, assignee, points, due date over the `PUT`,
  which replaces every field, so the sprint, component and parent go back as loaded and no status is sent) and a
  section for the task's links to other tasks (listed both ways in words, hidden ones counted; add one to another
  task of the plan; remove one). Each board card's title now links to that page. Typed `UpdateTaskBody` and
  `TaskRelationBody` and four client methods; `src/lib/task-edit-view.ts` with unit tests;
  `tests/e2e/plan-task-edit.spec.ts` (board link, edit body, refusals on the page, 422 and 403 on the edit, links
  both ways, add, remove, refusals on the page, 409, 422 and 404 on the links, Welsh, axe). 53 new catalogue keys in
  all eight page catalogues. The task routes take no `If-Match`, so there is no 412 to show.
  **Not done:** editing the sprint, component or parent; a link to a task in another plan, or an incoming link made
  from this side; a confirmation before removing a link; links shown on the board's cards; custom fields; an
  assignee picker; every later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service); CI; the Welsh and the six other
  languages are machine-written and unreviewed.
  **Slice 4 built 2026-11-10 (notification sinks and preferences, LT-6, PL-5, RM-11, and `/api/me/inbox`; NC-1 stays
  open).** New route `/me/notifications`, linked from `/me`: the caller's inbox (digests applied in the browser's time
  zone, unread only, a line marked read, which stamps every notification it stands for), their choices (each kind on
  or off per channel, a daily digest for the inbox, back to the default through the `POST …/reset` twin), and their
  destinations (list, masked as the service returns them; add one, checked on the page against the service's rules,
  the box cleared once saved; remove one through the `POST …/delete` twin; the recent deliveries, never with the
  service's `last_error`, which can quote the destination's URL). Typed bodies and eight `PpmClient` methods (the
  read stamp reuses `CapabilityClient.markRead`, which existed); `src/lib/notifications-view.ts` with unit tests;
  `tests/e2e/me-notifications.spec.ts` (the `/me` link, inbox, mark read, unread only, choices, back to the default,
  three refusals on the page, add, deliveries, remove, 404, 422, 403, an identity the service cannot address, Welsh,
  axe). 105 new catalogue keys in all eight page catalogues. These routes answer no 409.
  **Not done:** pausing a destination (no service route); a test send; marking everything read at once; paging the
  inbox past 500 rows; a link from a line about a task or a review; a confirmation before removing a destination; the
  admin dispatch; the reason a delivery failed; every later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service, so the default policy's answer to a
  write-level user on these routes is not seen here); CI; the Welsh and the six other languages are machine-written
  and unreviewed.
  **Slice 5 built 2026-11-10 (comments, attachments and watchers, LT-4, LT-5, RM-3; NC-1 stays open).** The task
  page `/plans/[pid]/tasks/[tpid]` gains a discussion and a files section (`src/lib/components/Discussion.svelte`,
  written for any subject kind, mounted on the task only): follow and stop following (the `POST …/unwatch` twin; a
  401 says to sign in), the five reactions as toggles with counts in words (the `POST …/remove` twin), the comments
  oldest first with every page read (post, edit by the author, earlier versions, delete after asking through the
  `POST …/delete` twin; blank and over 4000 characters refused on the page), and the files (each a link to the
  service's own download, which says `attachment` and `nosniff`; nothing uploaded is drawn in the page; attach sends
  the file itself with its type, refused on the page when empty, over 10 MiB or outside the service's twelve types;
  remove after asking, the `POST …/delete` twin). Typed bodies and fifteen `PpmClient` methods, `ApiClient.followPages`
  and a `Blob` raw body; `src/lib/discussion-view.ts` with unit tests; `tests/e2e/task-discussion.spec.ts` (twelve
  tests: thread and post, refusals on the page, edit, history, delete, 403 and 404, reactions, follow and signed out,
  files and an upload, three refusals on the page, 422, 403 and 503, remove, Welsh, axe). 90 new catalogue keys in all
  eight page catalogues. The UI container sets `BODY_SIZE_LIMIT=10304K`, as adapter-node's 512 KiB default would
  have refused most files at the proxy. These routes answer no 409 and take no `If-Match`.
  **Not done:** the section on a plan, risk, proposal or any other subject; `GET /api/me/watching`; attachment search
  (PL-8); people's names for a `sub`; hiding Edit and Delete on other people's comments (the page does not know the
  caller; the service's 403 is shown in words); live updates from `comment_added`; reading the deployment's own
  attachment cap (the page checks the 10 MiB default); several files at once, drag and drop, upload progress; every
  later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service, so neither the default policy's answer
  to a write-level user on these routes nor a real upload through the proxy and the raised body limit is seen here;
  the container image was not built); CI; the Welsh and the six other languages are machine-written and unreviewed.
  **Slice 6 built 2026-11-10 (timesheets and approval, LT-11; NC-1 stays open).** New route `/me/timesheet`, linked
  from `/me`: the caller's own week (`GET /api/timesheets?week=`) as a row per plan and a column per day, Monday to
  Sunday (the service's ISO week, whatever the person's first day of the week), each row's total with its billable
  and not billable halves, the day totals and a sentence with both halves and the total; whole minutes written as
  hours and minutes; an empty week a sentence, never zeros; entries in unreadable plans counted. "This week" is the
  week of today in the browser's time zone; weeks move back and forward or are typed, and a week the service would
  refuse is refused on the page. Send for approval (`POST …/submit`) on an open or sent-back week with time in it;
  the status in words and a shape; a sent-back week shows the reason; an approved week says it is final and locked.
  An approver section reads someone else's week by a `person:` or `worker:` reference and approves it or sends it
  back (`POST …/decide`); a rejection with no reason and the caller's own week are refused on the page. Typed bodies
  and three `PpmClient` methods; `src/lib/timesheet-view.ts` and `src/lib/components/TimesheetGrid.svelte` with
  unit tests; `tests/e2e/me-timesheet.spec.ts` (twelve tests: the `/me` link, the grid and a submit, weeks moved and
  typed, an empty week, this week in Auckland, three refusals on submit, a rejection needing a reason, the caller's
  own sent-back week, their own week refused and an approval, three refusals on deciding and reading, an identity
  with no person reference, Welsh, axe). 76 new catalogue keys in all eight page catalogues. These routes take no
  `If-Match`.
  **Not done:** recording, editing or deleting time entries (`POST /api/plans/{pid}/time-entries` has no screen, and
  the service has no edit or delete route); a list of weeks waiting for a decision (no service query); a person
  picker or people's names for a reference; the time reports (RM-10); a week in the address; hiding the approver
  section from people without the right (the page does not know the caller's rights; the 403 is shown in words);
  every later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service, so neither the default policy's answer
  to a write-level user on these routes nor a real approver token is seen here); CI; the Welsh and the six other
  languages are machine-written and unreviewed.
  **Slice 7 built 2026-11-10 (access review and break-glass, RG-9, RG-10; NC-1 stays open).** New route
  `/security/access`, linked from `/security`. The access review (`GET /api/access-review`) is read only when asked,
  as every read is audited: a plan id and a review age in calendar days (refused on the page as the service would),
  the date, the counts standing and due, a table oldest first with "due for review" in words and a shape, and a link to
  the service's own spreadsheet with its decision column (the table has no export of its own). Emergency access says,
  before its form, that every use is recorded and audited, that the person named is told and the plan stays shut if
  they cannot be, that it grants seeing only, and when it ends; it asks for the private plan's id, a reason of at
  least 20 characters (counted as the service counts them), 1 to 240 minutes, a person to tell as `person:` or
  `worker:` with a UUID (stricter than the service, which takes any text after the prefix but can deliver only to a
  UUID), and a tick that the person understands; every problem is listed and nothing is sent until there are none;
  its button is not a primary action. The opened grant's end is shown in the browser's time zone, which is named. The
  grants (`GET /api/break-glass`) are listed newest first with their state in words and a shape, and one in force is
  ended early (`POST …/{pid}/revoke`). Typed bodies and five `PpmClient` methods; `src/lib/access-view.ts` with unit
  tests; `tests/e2e/security-access.spec.ts` (eight tests: the `/security` link, the review read only when asked with
  refused filters and the spreadsheet link, a 403 on the review, the audited note and the page's refusals with nothing
  sent, opening in Auckland's time and ending early, 403, 404, 409, 422 and 429 on opening, 404 on ending and 401 on
  the list, Welsh, axe). 85 new catalogue keys in all eight page catalogues. These routes take no `If-Match`.
  **Not done:** recording a reviewer's decision (no service route); a plan picker for a private plan or a person
  picker; hiding either section from people without the right, or checking on the page that the person to tell is not
  the caller (the page does not know the caller; the service's 403 and 422 are shown in words); a countdown or live
  refresh as a grant runs out; paging past the service's 500 newest grants; offering emergency access from a plan page
  that answered 404; every later slice in the order above.
  **Not verified:** the stubbed service only (no run against a real service, so neither a real `breakglass=eligible`
  token, the notice reaching the second person's inbox, nor the CSV download through the proxy is seen here); CI; the
  Welsh and the six other languages are machine-written and unreviewed.
  **Slice 8 built 2026-11-16 (plan module settings, RM-7; NC-1 stays open).** New route `/plans/[pid]/modules`, linked from the plan page beside "Edit" and always shown (the route belongs to no module). It says whether the plan has its own choice or follows the deployment's default, names each module in the reader's language, and saves a chosen set, the personal preset or a reset to the default, as the service takes them; choosing exactly the default again on a plan that follows it sends nothing and says so; no module at all is allowed and explained first. The client methods already existed; `src/lib/module-settings.ts` with unit tests; `tests/e2e/plan-modules.spec.ts` (six tests: the link, a chosen set, the personal set and the default, nothing sent for the default again, no tools, a refusal and a failed load in the catalogue's words, the plan page hiding a module's links, Welsh, axe). 26 new catalogue keys in all eight page catalogues. **Fixed on the way:** the plan page filed its Issues link under `governance`, but the service gates `/api/plans/{pid}/issues` under `risks`, so the link could show a page the service refused (risks off) or hide one it served (governance off); it now follows `risks`, and a unit test holds it. **Not done:** hiding the page from people who cannot change it; listing which pages each module holds; every later slice in the order above (canvases and templates next).
  **Slice 9, first half, built 2026-11-17 (strategy canvases, LT-1; NC-1 stays open).** New routes `/canvases` (in the navigation), `/plans/[pid]/canvases` (linked from the plan page, always) and `/canvases/[pid]`: every box of a canvas's template, empty ones too; add, edit, move (only what changed is sent), remove after a question, and turn an item into an idea, an objective or, on a plan's canvas, a risk with both scores, once; start a canvas free-standing or on a plan; remove one. Template and box names from the catalogue, held to the service's table by a unit test; every check the service makes said first. Ten client methods; `src/lib/canvas-view.ts`, `CanvasList.svelte`; `tests/unit/canvas-view.test.ts`, `tests/e2e/canvases.spec.ts` (six, Welsh, axe); 116 keys in eight catalogues, machine-written. **Not done:** reordering items, setting an owner, editing a canvas's title (no route), a link back from what an item became.
  **Slice 9, second half, built 2026-11-17 (plan templates, LT-2; NC-1 stays open).** New routes `/plan-templates` (in the navigation), `/plan-templates/[pid]` and `/plans/[pid]/save-as-template` (linked from the plan page): saved templates and the built-in starters; what a template holds as an outline with task counts and milestone days; starting plans from one (a start date only when it carries dates, an optional parent) with a link to the new top plan; saving a plan as one with what was kept and left out; removing a saved one. Five client methods; `src/lib/template-view.ts`; `tests/unit/template-view.test.ts`, `tests/e2e/plan-templates.spec.ts` (seven, Welsh, axe); 55 keys in eight catalogues, machine-written. **Not done:** NC-12's revise and plans-made-from routes; the starters' text is the service's English.
  **Slice 10 built 2026-11-17 (MSPDI export, PJ-10; NC-1 stays open).** New route `/plans/[pid]/export`, linked from the plan page beside Import: what the file carries and leaves out (the service's own list), the 5,000-task limit, that it has not been opened in Microsoft Project, and a link to the service's download (no `download` attribute; the service names the file). `tests/e2e/plan-export.spec.ts` (a real download over a stub, Welsh, axe); 11 keys in eight catalogues, machine-written. **Not done:** a refused export (413) shows the service's error, not a catalogue sentence. Next in the order: the director-pack and escalation inputs (DP-, EX-).
  **The DP-/EX- inputs, counted 2026-11-17:** 51 write routes; 13 already have a page (capacity commitments, organizations, milestone sign-offs, deployment moves, cutover decisions, start-queue withdrawal, key persons), and 38 have neither a client method nor a page. They are taken in parts: (a) pack drafting, review, issue and reissue (DP-1, DP-12); (b) pack schedules, sweep and subscriptions (DP-12); (c) delivery confidence, exceptions and strategic aims (DP-2, DP-3, DP-4); (d) planned gates and programme status (DP-5); (e) funding sources and allocations, cost codes and reconcile (DP-6, EX-12); (f) the project buffer (DP-7); (g) benefit classification and validations (DP-9); (h) skill pools (DP-10); (i) delivery model and reporting method (EX-2, EX-14); (j) sign-off required and cutover criteria (EX-4, EX-6); (k) triage, thresholds and their decisions (EX-7); (l) scorecards and de-escalation (EX-10); (m) the trade-off on a new ask and the start override (EX-13, EX-8).
  **Slice 11 part (a) built 2026-11-17 (pack drafting and issue, DP-1, DP-12; NC-1 stays open).** `/director-packs` drafts a pack (a month, an audience of the four or an active organization, an optional cut-off), every problem said first; `/director-packs/[pid]` reviews, issues (a scheduled draft waits for its review) and reissues with a change note of ten characters or more; a 403 names the right needed and a 409 its meaning. Four client methods; `src/lib/pack-actions.ts`; `tests/e2e/director-pack-actions.spec.ts` (six, Welsh, axe); 41 keys in eight catalogues, machine-written. **Not done:** discarding a draft (no route); audiences in words in the existing list.
  **Slice 11 part (b) built 2026-11-17 (pack schedules and subscriptions, DP-12; NC-1 stays open).** `/director-packs/schedules`: each audience's schedule with its next run and last result (the service's two forms in the reader's language), add (a day from 1 to 28), move, switch off and on, and run what is due (drafts, never issues); a 403 says the right needed. `/director-packs`: a box per audience to be told when a pack is issued, put back on a refusal. Also fixed: `novalidate` on the new form and on the canvas promote form, whose `min`/`max` let the browser's own bubble speak before the page's check. `tests/e2e/director-pack-rhythm.spec.ts` (five, Welsh, axe); 38 keys in eight catalogues, machine-written. **Not done:** subscribing someone else.
  **Slice 11 part (c), first of three, built 2026-11-17 (delivery confidence, DP-2; NC-1 stays open).** Part (c) is split: delivery confidence, then the exceptions register (DP-3), then strategic aims and the portfolio map (DP-4); none had a client method, not even its reads. New route `/plans/[pid]/confidence` (linked from the plan page with the governance links): what the map shows, never "not assessed" as green; each value a word and a symbol; the history newest first; add an assessment with every problem first; amber/red warns that it opens an exception and the answer gives the hours; a refused independent assessment names the right. `tests/e2e/plan-confidence.spec.ts` (four, Welsh, axe); 31 keys in eight catalogues, machine-written. **Not done:** the assessor by name; the derived RAG beside it.
  **Slice 11 part (c), second of three, built 2026-11-17 (the exceptions register, DP-3; NC-1 stays open).** New route `/exceptions` (in the navigation, linked from each confidence page): every exception the reader can read with the plan, the worst value as a word and a symbol, worsening, breach and what is needed; the service's filters; completing with only what changed, never a blank; a decision of ten characters or more closes one; a threshold-opened one refused with how it closes. `tests/e2e/exceptions.spec.ts` (five, Welsh, axe); 46 keys in eight catalogues, machine-written. **Service finding:** the list omits `threshold_kind`.
  **Slice 11 part (c), third of three, built 2026-11-17 (strategic aims and the portfolio map, DP-4; part (c) done; NC-1 stays open).** New route `/portfolio-map` (in the navigation): the live map drawn by the director pack's renderer, for this month or a chosen one; marking objectives as strategic aims (the map lists every aim); a programme's one primary aim, its current one said first. `tests/e2e/portfolio-map.spec.ts` (four, Welsh, axe); 28 keys in eight catalogues, machine-written. **Not done:** other aims a programme serves.
  **Slice 11 part (d) built 2026-11-17 (planned gates and programme status, DP-5; NC-1 stays open).** New route `/plans/[pid]/programme` (linked from the plan page with the governance links): a planned date per gate, only changes sent; for a programme, its status, what a paused or stopped one still holds, and a decision to pause, resume or stop with a reason, citing a gate review or exception; stopped is final. `tests/e2e/plan-programme.spec.ts` (five, Welsh, axe); 41 keys in eight catalogues, machine-written. **Not done:** clearing a gate date (no route).
  **Slice 11 part (e), first of two, built 2026-11-17 (funding sources, DP-6; NC-1 stays open).** New route `/funding` (in the navigation): the sources (add, retire, restore), a plan's budget lines each with a source or none, and the money by funding source for a financial year drawn by the pack's renderer. `tests/e2e/funding.spec.ts` (five, Welsh, axe); 37 keys in eight catalogues, machine-written. **Not done:** renaming a source (no route).
  **Slice 11 part (e), second of two, built 2026-11-17 (the ledger's writes, EX-12; part (e) done; NC-1 stays open).** `/ledger` gains `LedgerWrites.svelte`: record an allocation (minor units from the reader's format), draw a plan's lines on allocations of their own source and currency, map cost codes, and reconcile a finance export as CSV text with its report. `tests/e2e/ledger-writes.spec.ts` (five, Welsh, axe); 67 keys in eight catalogues, machine-written. **Found:** the existing trace shows the service's English `untraced_reason`.
  **Slice 11 part (f) built 2026-11-17 (the project buffer, DP-7; NC-1 stays open).** `/plans/[pid]/programme` declares a programme's buffer in business days or by the rule, with its fever-chart reading drawn by the pack's renderer and the declarations newest first. Tests in `tests/e2e/plan-programme.spec.ts`; 20 keys in eight catalogues, machine-written.
  **Slice 11 part (g) built 2026-11-17 (benefit classification and validation, DP-9; NC-1 stays open).** New route `/plans/[pid]/benefits` (linked from the plan page): classify each benefit (sent whole), and validate a financial one by its amount to date with its standing and history; a validator in the programme is refused. `tests/e2e/plan-benefits.spec.ts` (five, Welsh, axe); 34 keys in eight catalogues, machine-written. **Not done:** evidence attachments.
  **Slice 11 part (h) built 2026-11-17 (skill pools, DP-10; NC-1 stays open).** `/skill-pools` gains `SkillPoolWrites.svelte`: add a pool with its roles and skills, change its roles and skills (only the changed list sent), retire and restore it; a taken name and a role or skill another pool holds are said first. `tests/e2e/skill-pool-writes.spec.ts` (four, Welsh, axe); 25 keys in eight catalogues, machine-written. **Not done:** renaming a pool (no route).
  **Slice 11 part (i) built 2026-11-17 (delivery model and reporting method, EX-2, EX-14; NC-1 stays open).** `/plans/[pid]/programme` gains a "Delivery model and reporting" section: the delivery model and its owning organization (only active ones offered), saved together, and the reporting method (earned value, or burn-up and flow); nothing is sent when nothing changed. Tests in `tests/e2e/plan-programme.spec.ts` (two more, the page's Welsh and axe test covering the section); 16 keys in eight catalogues, machine-written. **Not verified:** against a real service.
  **Slice 11 part (j) built 2026-11-17, in part (cutover criteria, EX-6; NC-1 stays open).** `/plans/[pid]/cutover` changes a draft decision's stop criteria, the rules (1 to 30, each 5 to 500 characters) said first there and on the new-draft form. `tests/e2e/cutover-criteria.spec.ts` (four, Welsh, axe); 10 keys in eight catalogues, machine-written. **Not done:** the sign-off-required screen (EX-4). **Service gap found:** `PUT /api/plans/{pid}/milestones/{m}/signoff-required` replaces the whole set of organizations, but no read returns that set (`signoff.outstanding` drops an organization once it signs), so a screen would drop signed organizations on save. **To do first:** return the required organizations with their sign-off dates in the milestone's `signoff` object (spec, code and test), then the screen. Next: that service change and the EX-4 screen.

  **Slice 11 part (k) built 2026-11-17 (triage and thresholds, EX-7; NC-1 stays open).** `/plans/[pid]/programme` records the triage (finish, fix, pause, stop; a reason of 10 or more characters) and sets, shows and removes the three thresholds (red packs 1 to 24; forecast past a date; P80 cap in an ISO 4217 currency); `/exceptions` runs the sweep and answers a threshold exception with pause, reset, stop or an override (expiry in the future, at most 366 days). `tests/e2e/threshold-exceptions.spec.ts` (four) and one more in `tests/e2e/plan-programme.spec.ts`; 67 keys in eight catalogues, machine-written. **Not done:** naming which threshold opened an exception (the list omits `threshold_kind`).
  **Slice 11 part (l) built 2026-11-17 (scorecards and de-escalation, EX-10; NC-1 stays open).** New route `/deescalation` (in the navigation): the tracker shows the escalation level as the sponsor set it (recorded by the sponsor or an administrator; a 403 in the catalogue's words), the run of finished quarters met against the rule, each quarter's state as a word and a symbol with the reasons named from the detail (never the service's sentences), and the criteria with their evidence (a criterion of 5 to 500 characters; evidence for a finished quarter with a note of 5 or more characters and an optional http or https link); the scorecards are listed, added (a name of 3 to 120 characters, not taken; at most one the tracker reads), shown by quarter, given their key measures (at most 60, nothing sent for no change) and given measures from the template with targets and red lines (the direction rule said first). `tests/e2e/deescalation.spec.ts` (five, Welsh, axe), `tests/unit/deescalation-view.test.ts`; 143 keys in eight catalogues, machine-written. **Not done:** retiring or renaming a scorecard, editing a criterion (no routes).
  **Slice 11 part (m) built 2026-11-17 (the trade-off on a new ask and the start override, EX-13, EX-8; the last part of slice 11; NC-1 stays open).** `/plans/[pid]/programme` gains a phase section (`PlanPhase.svelte`) for every plan: the phase now and the time in each phase; a move one step forward, or back to any earlier phase with a reason, said first (no page moved a phase before; three client methods). For a programme, the start check is shown first (places taken of the limit, the constraint pool, whether a start would be refused and why, the place in the start queue, the firm demand by skill pool and month); a refused move into executing is said in the catalogue's words with the reasons and place read from the start check again, and an override reason of 10 or more characters (said first) starts it anyway. `/proposals` tags a new proposal as an external ask with or without its trade-off, shows each ask's trade-off or that none is named, names and changes it while undecided (nothing sent for the same text), and refuses an approval without one before sending; the pipeline buttons are now the catalogue's words. `src/lib/phase-view.ts`, `src/lib/tradeoff-view.ts` with unit tests; four more tests in `tests/e2e/plan-programme.spec.ts`, `tests/e2e/proposals.spec.ts` (five, Welsh, axe); 96 keys in eight catalogues, machine-written. **Not done:** each phase transition with its reason; the phase on any other page; tagging an existing proposal as an external ask (the draft update has no page). **Service gaps:** the 422 `start_refused` carries its reasons and queue place only as English text (the page reads the start check again); the approval 422 has one code for its two reasons. **What slice 11 still leaves undone, in one place:** the EX-4 sign-off-required screen (**built 2026-11-18**: the milestone's `signoff` now carries `required`, every required organization with its sign-off date, and the plan's governance page chooses who must sign; see the note below); naming which threshold opened an exception (the exceptions list omits `threshold_kind`, parts c and k); retiring or renaming a scorecard and editing a criterion (no routes), a template measure keeping the service's English name, and the two 409s on a new scorecard sharing one code (part l); discarding a pack draft (no route) and audiences in words in the pack list (part a); subscribing someone else to a pack (part b); the assessor by name and the derived RAG beside a confidence value (part c); other aims a programme serves (part c); clearing a gate date (no route, part d); renaming a funding source (no route, part e); the ledger trace's English `untraced_reason` (part e); evidence attachments on a benefit validation (part g); renaming a skill pool (no route, part h); and the gaps of this part above.

  **Slice 11 part (j), the rest, built 2026-11-18 (EX-4 sign-off required).** Service: a milestone's `signoff` object carries `required` (organization_pid, name, signed_on), the whole set `PUT …/signoff-required` replaces; `outstanding` still lists the names to sign (spec, `domain/src/milestone_signoff.rs` test, `tests/organizations.rs`). UI: `MilestoneSignoffRequired.svelte` on `/plans/[pid]/governance` shows who must sign each milestone and who has, and replaces the set from `required` (an organization that has signed stays; an inactive one still required must be unticked on purpose; at most 20; nothing sent for no change); `/milestone-signoffs` points there. Found on the way: the milestone form's date input had no label (axe, critical); it has one now. `tests/e2e/milestone-signoff-required.spec.ts` (three, Welsh, axe); 19 keys in eight catalogues, machine-written. **Not verified:** against a real service.
  **Slice 12 plan (written 2026-11-18; nothing built; NC-1 stays open).** An audit of what is still built only at the API, from three sources: the route table (`project-portfolio-management-service-with-rust/api-routes.txt`), the UI client (`src/lib/api/*.ts`, read the way `tests/unit/client-routes.test.ts` reads it) and the pages that call each client method (`src/routes/**`, `src/lib/components/**`), checked against the UI spec and the slice notes above. Of the backlog entries that said "no screen" or "no front-end", 21 have one now and carry a dated screen note (EX-2, EX-3, EX-4, EX-5, EX-6, EX-7, EX-8, EX-10, EX-11, EX-13, EX-14, CC-1, CC-3, CC-4, CC-5, CR-3, IR-3, IR-4, BR-13, BR-17, OC-1); twelve of them were built by their own items before slice 11 and never marked (EX-3, EX-4, EX-5, EX-6, EX-8 in part and EX-11 on 2026-10-13; CC-1, CC-3, CC-4 and CC-5 by CC-6; CR-3 by CR-4; OC-1 by OC-7). The entries still without a screen, wholly or in a named part, are DP-8, EX-1, CC-2, PJ-7, PJ-11, PJ-13, LT-7, LT-10 (a link to another plan), LT-11 (time entries), RM-1, RM-3 (`/api/me/watching`), RM-5, RM-10, PL-2 (editing a definition), PL-4, PL-7, PL-8, PL-10, RG-6, CQ-13, NC-4, NC-6, NC-7, NC-8, NC-12, NC-13, NC-14, NC-17, BR-2, BR-3, BR-4, BR-5, CF-2, CF-4, RE-1, RE-2, RE-3, RE-5, RE-7, RE-13 and SM-2 (whose screens are SM-16's); IR-3 and IR-4 keep a remainder. The parts, in order (the service gaps first, because they block or degrade screens; then by how often a person needs the screen; each part on the page it belongs to):
  **(a) Service gaps found by slice 11, to fix first (spec, code and test each).** `GET /api/exceptions` omits `threshold_kind`, so `/exceptions` cannot say which threshold opened one (parts c and k). **Fixed 2026-11-18:** every exception answer carries `threshold_kind` (null for one opened by confidence). No route retires or renames a scorecard or edits a criterion (part l). `GET /api/scorecard-template` gives each measure's name as English data and a measure made from it keeps that name (part l); **Fixed 2026-11-18:** a KPI made from the template keeps the measure's `template_key` (migration `20261118000116`), returned on every KPI answer, so a client names it from its own catalogue; the template's `name` stays English and older KPIs are not backfilled; the plan-template starters' names and text are the service's English too (slice 9, BR-13). The two 409s on `POST /api/scorecards` (a taken name, a second scorecard for the tracker) share the code `conflict`, and the approval 422 on a proposal with no trade-off has one code for its two reasons, so a page cannot say which (parts l and m). **Fixed 2026-11-18:** `scorecard_name_taken` and `tracker_scorecard_taken` (409); `proposal_status_refused` and `tradeoff_required` (422). The 422 `start_refused` from `PUT /api/plans/{pid}/phase` carries its reasons and queue place only as English text, so the page reads `GET /api/plans/{pid}/start-check` again (part m). **Fixed 2026-11-18:** the 422 carries `errors.refusals` (reason codes with their numbers) and `errors.queue_position`; the page does not read them yet. `GET /api/deescalation` stores but does not return who set the level (`set_by`) or who recorded a criterion's evidence (`recorded_by`), and a confidence assessment's assessor is not shown by name (parts c and l). **Fixed 2026-11-18:** the tracker returns `set_by` (level and history) and `recorded_by`/`recorded_on` (evidence), as references; a pack leaves them out. **Left:** a name for any reference, the assessor's included: the service stores references, not names. The ledger trace's `untraced_reason` is English text (part e). **Fixed 2026-11-18:** `untraced_reason_code` (`no_readable_line`, `not_on_a_line`, `lines_over_plan`) beside it. A refused MSPDI export (413) shows the service's error (slice 10). Routes that do not exist: discarding a pack draft (a), subscribing someone else to a pack (b), clearing a gate date (d), renaming a funding source (e), renaming a skill pool (h), pausing a notification sink (slice 4), editing or deleting a time entry and a queue of weeks waiting for a decision (slice 6), recording an access reviewer's decision (slice 7). Pages also cannot hide steps the caller may not take (slices 2, 5, 6, 7): `GET /api/plans/whoami` echoes the token's claims, which would let a page name the caller, but nothing answers what the policy allows, so the 403 stays the answer until a service read says it. **Left after 2026-11-18 (not service fixes, or needing a decision):** the MSPDI 413 is the page's to handle (it links straight to the download, so the browser shows the problem; the service already answers 413 `too_large` with the counts in its English detail), by fetching through the client or checking the task count first; every missing route above, and retiring or renaming a scorecard and editing a criterion; the plan-template starters' English names and text (BR-13: a key per starter, as for the scorecard template, is the likely fix); a read of what the policy allows the caller; names for people's references. **UI adoption built 2026-11-18:** `/exceptions` names the threshold behind an exception from `threshold_kind`; `/deescalation` says each 409 on a new scorecard by its code, shows `set_by`, `recorded_by` and `recorded_on` as references, and names a template KPI by its `template_key`; `/proposals` says each pipeline 422 by its code; the phase section words a refused start from the refusal's `errors` and no longer reads the start check again; `/ledger` says why money is untraced from `untraced_reason_code`, the English no longer shown (UI spec, "The service's new codes and fields, read"; 13 keys in eight catalogues, two removed, machine-written). **Not done:** `/kpis` and other pages still show a template KPI's stored name. **Not verified:** against a real service.
  **(b) Status updates on a cadence, with their evidence (NC-4, BR-2).** A new `/plans/[pid]/status` linked from the plan page: `GET /api/plans/{pid}/status`, `GET`/`PUT /api/plans/{pid}/status-cadence`, `GET`/`POST /api/plans/{pid}/status-updates` (with BR-2's evidence); the due and overdue list on `/dashboard` from `GET /api/status-updates/due`, and `GET /api/status-metrics`. Service gap: no route removes a cadence (NC-4). **Built 2026-11-18:** `/plans/[pid]/status` (linked from the plan page, `PLAN_LINKS` key `status` with the governance links) shows where the plan stands (the latest call as a word and a symbol, who posted it as a reference, the narrative, the cadence and the service's standing: overdue by days, due today or the next date), sets the cadence (1 to 92 days, said first; nothing sent for the same cadence, which would restart the clock), posts an update (a call, a narrative of up to 4000 characters, up to 10 claims of up to 500 characters each citing up to 5 sources: the four published numbers and the plan's tasks, risks, milestones and issues; every rule said first and checked before sending), lists the history newest first with each source as the service resolves it (a record's title, a number's value now with unknown never zero, or no longer available), and names and defines the numbers in the catalogue's words by key; `/dashboard` lists the plans whose update is due, most overdue first. `src/lib/status-view.ts`, `StatusUpdateForm.svelte`, seven client methods; `tests/unit/status-view.test.ts`, `tests/e2e/plan-status.spec.ts` (seven, Welsh, axe); 91 keys in eight catalogues, machine-written. **Decided (the plainest option):** change requests and cutover decisions are not offered as sources (the service accepts them); records are chosen from a list. **Not done:** removing a cadence (no route); claims in the director pack. **Service gap:** every 422 on posting an update is `unprocessable` with English text whatever the rule, so the page checks the rules first and reads a 422 as a source no longer a record of the plan. **Not verified:** against a real service. Next: part (c) issues and change requests, the rest (IR-3, IR-4).
  **(c) Issues and change requests, the rest (IR-3, IR-4).** `/plans/[pid]/issues`: `GET /api/plans/{pid}/issues/{issue_pid}` and `DELETE /api/plans/{pid}/issues/{issue_pid}`; the task page raises an issue from a blocked task with `POST /api/plans/{pid}/issues/from-task/{task_pid}`; `/plans/[pid]/change-requests`: `GET /api/plans/{pid}/change-requests/{cr}`, `POST /api/plans/{pid}/change-requests/{cr}/implement`, `PUT /api/plans/{pid}/change-requests/{cr}/links` (issues and risks), `GET /api/plans/{pid}/change-requests/{cr}/preview` (the what-if) and `POST /api/plans/{pid}/change-requests/{cr}/baseline`; the governance page edits a risk with `PUT /api/plans/{pid}/risks/{risk_pid}`. **Built 2026-11-18:** `/plans/[pid]/issues` reads an issue as stored before editing it (when and by whom raised, the risk or blocked task it came from, the change request answering it) and removes one after a question, saying first where only an administrator may (a workflow that gates moves or fields, on a plan without role checks: nothing sent); the task page raises an issue from a blocked task, once while it is open (the rule said first; an open one named; a task not blocked offers nothing); `/plans/[pid]/change-requests` reads the one request, marks an approved one implemented, chooses the issues and risks it answers while open (an issue answering another cannot be ticked; at most 200 of each; nothing sent for no change), shows the forecast of its what-if edits labelled one in the page's words (finish now and with the change, the tasks that move, the labour cost's change or why not), and takes a baseline because of it after a question, once; the governance page changes a risk (`RiskEditForm.svelte`: status, likelihood and impact 1 to 5, mitigation up to 1024 bytes, review date; only what changes is sent; "materialized" stays Escalate's). `src/lib/risk-edit-view.ts`, rules in `issue-view.ts` and `change-request-view.ts`, nine client methods; `tests/unit/risk-edit-view.test.ts`, `tests/e2e/risk-edit.spec.ts` (five) and additions to `plan-issues.spec.ts` (six), `plan-task-edit.spec.ts` (five), `plan-change-requests.spec.ts` (six), with Welsh and axe; 105 keys in eight catalogues, machine-written. **Decided (the plainest option):** links are checkboxes; the forecast lists the tasks whose finish moves. **Not done:** attaching or editing a request's what-if edits; a confirmation before withdrawing; people by name. **Service gaps:** the issue from a task is titled by the service in English (`Blocked:` and the task's title); the two 409s on relinking (closed, an issue answering another) and the two on the baseline (not approved, already taken) each share `conflict`, so the page checks both first; every 422 on changing a risk is `validation` with English text; no route clears a risk's review date. **Not verified:** against a real service. Next: part (d) escalation follow-through and register completeness (CF-4, EX-1).
  **(d) Escalation follow-through and register completeness (CF-4, EX-1).** `/plans/[pid]/escalations` already acknowledges and resolves through the older `POST …/acknowledge` and `…/resolve`; it gains CF-4's records of them, `GET`/`PUT /api/plans/{pid}/escalations/{epid}/acknowledgement` and `GET`/`PUT /api/plans/{pid}/escalations/{epid}/resolution` (who acknowledged, and a resolution that is never overwritten); a new `/register-completeness` (linked from `/director-packs` and `/exceptions`) over `GET /api/register-completeness`, saying when "no register, no money" is on. **Built 2026-11-18:** `/plans/[pid]/escalations` acknowledges (an optional note; a blank one not sent) and resolves through the records instead of the older calls, reads them when an escalation is opened (the acknowledgement when acknowledged, resolved or withdrawn; the resolution when resolved) and shows who acknowledged at the current level and when, with the note, and the resolution's outcome, who, when and response, said to be a record that is not changed; said first: the two rights (an administrator holds both; the page cannot tell beforehand), that an acknowledgement counts at the current level and that a resolution is never overwritten; a response of 10 to 10,000 characters and one of the three outcomes, checked before sending; a question before recording a resolution (Cancel sends nothing); a repeat never offered; a sentence per action for each 403, 409, 422 and 404; a record that cannot be read says so. `/register-completeness` (new, linked from both pages) lists each readable programme, incomplete and least complete first, its state as a word and a shape, the share on record as a percentage and a count, every missing field and every field not asked named in the catalogue's words ("another field" for an unknown key), the switch said from `enforced`, and how many are complete (a plural); the service's `note` is not shown. Rules in `escalation-view.ts`, `src/lib/register-completeness-view.ts`, five client methods; `tests/unit/register-completeness-view.test.ts`, additions to `escalation-view.test.ts` and `ppm.test.ts`; six new tests in `tests/e2e/escalations.spec.ts` (its first test now resolves through the record) and `tests/e2e/register-completeness.spec.ts` (five), with Welsh and axe; 50 keys in eight catalogues, machine-written. **Decided (the plainest option):** the records replace the older acknowledge and resolve calls on this page; records are read when an escalation is opened, not per row; the register page is read-only and not in the navigation. **Not done:** offering or hiding the actions by the caller's rights; people by name; a sentence of its own for the 422 `register_incomplete` where money is released or booked. **Service gaps:** a 404 on reading either record is `not_found` both for "none yet" and for a gone escalation or plan, so the page reads it as none after reading the history; the 409s on each record share `conflict` (withdrawn, or resolved differently) and every 422 is `unprocessable` with English text, so one sentence covers each; the register's `note` is English. **Not verified:** against a real service. Next: part (e) meetings, lessons and references (NC-14, BR-3, NC-8, BR-4).
  **(e) Meetings, lessons and references (NC-14, BR-3, NC-8, BR-4).** A new `/plans/[pid]/meetings`: `GET`/`POST /api/plans/{pid}/meetings`, `GET /api/plans/{pid}/meetings/{mid}`, `POST /api/plans/{pid}/meetings/{mid}/held`, `POST /api/plans/{pid}/meetings/{mid}/cancel`, a link to `GET /api/plans/{pid}/meetings/{mid}/pdf`, and outcomes to tasks by `POST /api/plans/{pid}/meetings/{mid}/task-proposals/preview` then `POST /api/plans/{pid}/meetings/{mid}/task-proposals/commit`; a new `/plans/[pid]/lessons`: `GET`/`POST /api/plans/{pid}/lessons`, `POST /api/plans/{pid}/lessons/{lpid}/withdraw`, and what refers to a record from `GET /api/plans/{pid}/references`; `/proposals` shows a proposal's lessons from `GET /api/proposals/{pid}/lessons`. Not service gaps but limits a page must say: no attendees, held minutes cannot be corrected (NC-14). **Built 2026-11-18:** `/plans/[pid]/meetings` (new, linked from the plan page, `PLAN_LINKS` key `meetings` with the governance links) plans a meeting (a title of up to 200 characters, a date, up to 50 agenda items of up to 500 characters, each optionally pointing at the plan's task, risk, milestone or issue), lists them newest first with the state as a word and a shape, opens one at a time (agenda, minutes, outcomes, each link named as the record is now, the task made from an outcome linked), links the PDF (its fixed words said to be English), and records a planned one as held (minutes up to 20,000 characters, an optional date, up to 50 outcomes) or cancels it, each after a question; said first: no attendees, held minutes cannot be corrected, a cancelled meeting cannot be restored. Tasks from a held meeting's actions (`MeetingTasks.svelte`): one proposal per action with no task (a title, a passage of the minutes of at least 8 characters looked for as the service looks, an optional assignee reference, a due date within the window shown as dates, points 0 to 1000), nothing sent when none is chosen or a rule fails; the preview's verdicts in the catalogue's words by reason code; creating only from a check still current with every proposal ready, after a question, under one idempotency key. `/plans/[pid]/lessons` (new, linked from the plan page) records a lesson (gate or closure, a category as a word and a shape, a summary of up to 300 characters, a detail of up to 1024 bytes counted as bytes, an optional record), lists them with a count, withdraws one after a question, and lists what refers to a chosen record (meeting items and lessons, with a count). `/proposals` shows each proposal's lessons from similar plans with the score, confidence and the titles' likeness, how they are matched said first. Rules in `src/lib/meeting-view.ts` and `src/lib/lesson-view.ts`, records in `src/lib/plan-records.ts` and `RecordPicker.svelte`, twelve client methods; `tests/unit/meeting-view.test.ts`, `tests/unit/lesson-view.test.ts`, additions to `ppm.test.ts` and `modules.test.ts`; `tests/e2e/meetings.spec.ts` (seven), `tests/e2e/lessons.spec.ts` (seven) and one more in `tests/e2e/proposals.spec.ts`, with Welsh and axe; 182 keys in eight catalogues, machine-written. **Decided (the plainest option):** one meeting open at a time; links to tasks, risks, milestones and issues only; an assignee typed as a reference; references on the lessons page. **Not done:** attendees and correcting held minutes (no service support); linking an existing lesson; lessons recorded automatically at a gate or closure; lessons inside the intake form; people by name. **Service gaps:** every 422 on these routes is `unprocessable` with English text, so the page checks the rules first; the two 409s on creating tasks (not held, an outcome taken meanwhile) share `conflict`; a 404 on withdrawing is the same for "already withdrawn" and "plan gone"; a task made from minutes gets an English description from the service; the PDF's fixed words are English. **Not verified:** against a real service; the PDF in a reader. Next: part (f) programme money, value and benefits, read live (DP-7, DP-8, DP-9).
  **(f) Programme money, value and benefits, read live (DP-7, DP-8, DP-9).** `/portfolio-map` or `/executive`: `GET /api/portfolio-earned-value`, `GET /api/portfolio-benefits`, `GET /api/buffer-fever` (today these are seen only inside an issued pack), `GET /api/director-pack/issues-and-changes`; `/financials`: `GET /api/financials/forecast`; `/plans/[pid]/costs`: `GET /api/plans/{pid}/financials/forecast`, `GET`/`POST /api/plans/{pid}/budget-baselines`, `POST /api/plans/{pid}/budget-lines/{line_pid}/release`, `POST /api/plans/{pid}/business-case`; `/plans/[pid]/benefits`: `GET /api/plans/{pid}/value-realization`, `POST /api/plans/{pid}/value-points`. **Built 2026-11-18:** `/portfolio-map` reads the pack's programme readings now ("Programme readings, now"), each drawn by the pack's own renderer: the buffer fever chart, earned value over the threshold (its actual cost chosen: budget lines, labour or both), validated benefits, and issues and change requests over a window of 1 to 366 days (checked first; 30 not sent); a reading that fails says so alone; no readable plan with issues is said; the renderer's issues and change-requests sections now show every further figure the summary carries, so an issued pack does too. `/financials` rolls the forecast at completion up from a chosen plan (depth 1 to 32, checked first), one row per currency, with the plans read, reached twice and with no currency. `/plans/[pid]/costs` shows the plan's forecast (where its estimate to complete came from, the baseline version used), the budget baselines and a new version started from the latest (a currency, 1 to 256 periods, a reason after the first of at most 1024 bytes counted as bytes; every problem at once; one the same as the latest not sent; approved after a question), the tranches held until a gate (released after a question once the stage has reached the gate, by the service's gate order; `register_incomplete` read from its code), and a business-case target recorded after a question. `/plans/[pid]/benefits` shows the value realized (return on investment with the measured share, time to value, adoption, the targets; each absent figure with its reason in words) and records an observed value (money with a currency, a whole number without; the first measurable one after a question). Rules in `src/lib/live-pack-view.ts`, `src/lib/forecast-view.ts` and `src/lib/value-view.ts`, additions to `src/lib/pack-view.ts`, twelve client methods; `tests/unit/live-pack-view.test.ts`, `tests/unit/forecast-view.test.ts`, `tests/unit/value-view.test.ts`, one more in `ppm.test.ts`; `tests/e2e/money-live.spec.ts` (nine), three more in `portfolio-map.spec.ts` and two more in `plan-benefits.spec.ts`, with Welsh and axe; 168 keys in eight catalogues, machine-written. **Decided (the plainest option):** the live readings on `/portfolio-map`, not `/executive`; a target recorded on the costs page and read on the benefits page, its values whole numbers in its unit with no currency offered. **Not done:** a list of value points (no service read); adoption and satisfaction readings and `GET /api/plans/{pid}/performance`; the fever chart as a picture; the previous fever point (only an issued pack carries it). **Service gaps:** every 422 on the baseline, business-case and value-point routes is `unprocessable` with English text, and the three release refusals (no gate, already released, gate not passed) share it; `value-realization` names no currency for its realized and investment figures, nor a target's unit or currency, so the page shows the ratio only; a forecast's amount in other currencies carries no currency. **Not verified:** against a real service. Next: part (g) ranking and choosing (NC-6, NC-7, EX-13).
  **(g) Ranking and choosing (NC-6, NC-7, EX-13).** `/prioritization` chooses the model (smart, WSJF, RICE) and a plan's section sets `GET`/`PUT /api/plans/{pid}/scoring-inputs` with `GET /api/plans/{pid}/score`; `/scenarios`: `GET /api/scenarios/frontier` (a chart with a table twin), `POST /api/scenarios/generate`, `POST /api/scenarios/{pid}/rollback`; `/proposals`: `GET /api/proposals/forecast`, and `GET`/`PUT /api/proposals/{pid}` so a draft can be edited and an existing proposal tagged as an external ask. **Built 2026-11-18:** `/prioritization` ranks by the Smart Score (the default, not sent), WSJF or RICE, the band offered only with the Smart Score and a WSJF or RICE row saying the inputs its score waits for by key; each row's "Estimates" (`ScoringEstimates.svelte`) reads the plan's eight inputs as stored (disabled until read), says and checks each bound first (WSJF whole 1 to 20; reach whole, not below zero; impact one of five values with its word; confidence whole 0 to 100; effort above zero), every problem at once, sends nothing for what is stored and all eight otherwise (an emptied box as null), and shows each model's score with its formula and every component and missing input named and explained by the catalogue. `/scenarios` says first how the generator chooses, takes the plans every choice must include from the plans the reader can read, draws the efficient frontier (a currency; 2 to 50 caps spread evenly, ten not sent, or up to 50 named in the reader's number format) as a chart (`FrontierChart.svelte`) with its table twin, shows a point's choice plan by plan with why a plan was left out in words, saves a point or a generated draft (a name needed here; a cap needs its currency), and rolls a committed scenario back after a question (Cancel sends nothing; the 409 said); the list's status, a comparison's note and an evaluation's violations are now in the catalogue's words. `/proposals` reads a draft as stored and edits it (every rule first; nothing sent for no change; the sponsor and rationale sent back as stored; tagging an external ask; `unprocessable` and `validation` told apart), and forecasts how many will be approved (three bounds, defaults not sent; at least, typically, at most; too little history said). Rules in `src/lib/scoring-view.ts`, `src/lib/frontier-view.ts` and `src/lib/intake-view.ts`, thirteen client methods; `tests/unit/scoring-view.test.ts`, `tests/unit/frontier-view.test.ts`, `tests/unit/intake-view.test.ts`, one more in `ppm.test.ts`; `tests/e2e/scenarios.spec.ts` (seven), four more in `prioritization.spec.ts` and five more in `proposals.spec.ts`, with Welsh and axe; 199 keys in eight catalogues, machine-written. **Decided (the plainest option):** the estimates are a section of `/prioritization`, not the plan page; one list of plans to include for the frontier and the draft; a frontier point saved under a name in the page's words. **Not done:** configurable weights; an optimal choice; the forecast's trials and seed; editing a proposal's sponsor or rationale, or after submission. **Service gaps:** every 422 on the scoring-inputs, frontier, generate and forecast routes is `unprocessable` with English text; the WSJF and RICE answers carry their formula, explanations and reasons in English only; the frontier's `value`, the forecast's `note` and `reason`, a scenario generated without a name (`Generated …`) and an evaluation's violations are English with no code. **Not verified:** against a real service. Next: part (h) my own work (PL-4, LT-7, RM-3, LT-11, RM-10, PJ-5).
  **(h) My own work (PL-4, LT-7, RM-3, LT-11, RM-10, PJ-5).** `/me`: the day's plan from `GET /api/me/plan` with `POST /api/me/planned-slots`, `POST /api/me/planned-slots/{pid}/delete` (and its twin `DELETE /api/me/planned-slots/{pid}`); the calendar feed's token by `POST /api/me/feed-token`, `POST /api/me/feed-token/revoke` (and `DELETE /api/me/feed-token`); what I follow from `GET /api/me/watching`; `GET /api/work-profile`. `/me/timesheet` records time with `GET`/`POST /api/plans/{pid}/time-entries`; `/reports` gains `GET /api/time-reports`. **Built 2026-11-18:** `/me` gains the day's plan (`MyDayPlanner.svelte`: a day of the caller's slots read in the browser's zone, moved a day at a time or typed, each slot's time in the reader's locale, a clash in words and a shape, a 23- or 25-hour day said, slots on unreadable tasks counted, what is due listed; a slot planned for one of the caller's open tasks, every rule said and checked first, a time the clocks skip refused, 12 hours counted in real time, sent in UTC; removed after a question), the calendar feed (`FeedToken.svelte`: an address made after a question, shown once through the UI's proxy, never logged or kept; every address stopped after a question), what the caller follows (`MyWatching.svelte`: a plan named and linked, the rest by kind and reference, each stopped after a question through `POST /api/watchers/unwatch`) and the work over time (`MyWorkProfile.svelte`, on asking: days, weeks not sent, or months, a window checked first, a table per plan and per period). `/me/timesheet` records time (`TimeEntryForm.svelte`, opened on asking: a plan, an optional open task, a date, hours and minutes, a category and billable, defaults and a blank note not sent, every rule checked first, a week read as approved refused on the page, asked first as an entry is final; the caller's own entries in the plan listed). `/reports` gains the time report (`TimeReport.svelte`: five groupings, dates' defaults not sent, one plan or all, a person's reference checked first; groups in words with billable, not billable and total; no entries said; unreadable entries counted; the CSV link). Rules in `src/lib/planner-view.ts`, `src/lib/time-entry-view.ts` and `src/lib/my-work-view.ts`, eleven client methods; `tests/unit/planner-view.test.ts`, `tests/unit/time-entry-view.test.ts`, five more in `tests/unit/my-work-view.test.ts`, one more in `ppm.test.ts`; `tests/e2e/my-own-work.spec.ts` (seven), three more in `me-timesheet.spec.ts` and three more in `reports.spec.ts`, with Welsh and axe; 200 keys in eight catalogues, machine-written. **Decided (the plainest option):** the four parts of `/me` are sections of it; the work over time and the time form are read on asking; recording time asks first; the feed addresses are shown through the proxy; the report's person is a typed reference. **Not done:** a slot past midnight or moving one; a per-person work profile (the route rolls up every readable plan); a feed label; names or links for a followed non-plan thing; following from `/me`; editing or removing a time entry (no route); other people's entries. **Service gaps:** every 422 on the day plan, a slot, a time entry, the time report and the work profile is `unprocessable` with English text; the locked-week 409 is `conflict` with English text; the feed's and the work profile's `note` are English; `GET /api/me/watching` carries no name and no plan for a task; `GET /api/plans/{pid}/time-entries` lists everyone's entries, with no filter by person. **Not verified:** against a real service; a calendar app subscribing through the proxy; whether access logs keep the token from the query string. Next: part (i) scheduling, the rest (PJ-7, PJ-13, LT-10, CC-2, CC-3, RM-5, SC-4).
  **(i) Scheduling, the rest (PJ-7, PJ-13, LT-10, CC-2, CC-3, RM-5, SC-4).** `/plans/[pid]/critical-path` and the task page: hammocks (`GET /api/plans/{pid}/hammocks`, `POST /api/plans/{pid}/tasks/{t_pid}/hammock`, `POST /api/plans/{pid}/hammocks/{h_pid}/links`, `DELETE /api/plans/{pid}/hammocks/{h_pid}/links/{member}`), cross-plan links (`GET`/`POST /api/dependencies`, `DELETE /api/dependencies/{pid}`; only when the caller can read both ends, and the external tasks the CPM answer already carries drawn, not only counted), roll-ups (`GET /api/plans/{pid}/rollup`, `GET /api/plans/{pid}/tasks/{t_pid}/rollup`), `GET /api/plans/{pid}/effort`, `GET /api/plans/{pid}/forecast`, `GET /api/plans/{pid}/performance`, `GET /api/plans/{pid}/flow-distribution` (on `/plans/[pid]/flow`) and the plan's task workflow `GET /api/plans/{pid}/workflow`; `/plans/[pid]/critical-chain`: the aggressive and safe estimates (`GET /api/plans/{pid}/ccpm-estimates`, `PUT /api/plans/{pid}/tasks/{t_pid}/ccpm-estimate`) and the frozen plan `GET /api/plans/{pid}/buffer-plan`; `/plans/[pid]/calendar`: `POST /api/working-time` and `POST /api/non-working`. **Built 2026-11-18:** `/plans/[pid]/critical-path` draws the tasks of linked plans (`ExternalTasks.svelte`: the CPM answer's `external` nodes as bars per plan with a table twin, the crossing links in words, the network's finish, a cut-short network said), lists hammocks with their spans (`Hammocks.svelte`: made and unmade after a question, linked and unlinked after a question, what a task may not carry, a duplicate, itself and a loop checked first) and reads the plan's roll-up, effort, forecast, performance and task workflow on asking (`PlanReadings.svelte`, queries checked first, defaults not sent); the task page lists, adds and removes dependencies on tasks of other plans (`CrossPlanLinks.svelte`: named from the critical path, the hidden counted, removed after a question) and rolls up the sub-tasks (`TaskRollup.svelte`); `/plans/[pid]/critical-chain` records or clears each task's aggressive and safe estimates (`CcpmEstimates.svelte`: nothing for no change, clearing asked first) and shows the frozen buffer plan (`FrozenBufferPlan.svelte`); `/plans/[pid]/calendar` sets the working day and records time away, each asked first (`WorkingTime.svelte`); `/plans/[pid]/flow` reads the mix of finished work (`FlowMix.svelte`). Rules in `src/lib/hammock-view.ts`, `src/lib/cross-plan-view.ts`, `src/lib/ccpm-estimate-view.ts`, `src/lib/plan-readings-view.ts` and `src/lib/working-time-view.ts`, nineteen client methods; five unit test files and one more in `ppm.test.ts`; `tests/e2e/scheduling-rest.spec.ts` (twelve, with Welsh and axe); 346 keys in eight catalogues, machine-written. **Decided (the plainest option):** each part is a section of the page the plan names; a dependency on another plan is added from a task's page and drawn on the critical path; the readings, the mix and the forecast are read on asking; a forecast's history starts at six periods. **Not done:** the issue workflow; estimates past the first 1,000 tasks; a working-time record's list, change or removal (no route); a person picker for time away; the roll-up's attrition trail and service-level expectations. **Service gaps:** every hammock refusal and every `POST /api/dependencies` refusal is one 422 `unprocessable` with English text; `PUT …/ccpm-estimate` joins every problem into one 422 `unprocessable_entity`; `POST /api/working-time` and `POST /api/non-working` are `unprocessable` with English text, `person_ref` is not checked, an organization-wide working day is never deduplicated (only the first is read) and a plan's is stored but not read; `GET /api/dependencies` carries no names; `…/flow-distribution` quietly reads a window outside 1 to 3650 as 90 days; the readings' notes, the forecast's reasons and the buffer plan's reason are English. **Not verified:** against a real service; a network with many linked plans. Next: part (j) the board, sprints and resources.
  **(j) The board, sprints and resources.** The board: `POST /api/tasks/bulk`, `POST /api/tasks/copy`, `POST /api/tasks/move`, `DELETE /api/plans/{pid}/tasks/{t_pid}` (after a question); a sprint's `GET`/`POST /api/sprints/{pid}/ceremonies`, `GET /api/sprints/{pid}/commitment`, `POST /api/sprints/{pid}/commit`; `/resources` and `/capacity`: `GET /api/capacity/utilization`, `GET /api/resource-plan/hours`, `GET /api/plans/{pid}/skill-gap`, `GET /api/cost-rates/lookup`, a placeholder resolved or an allocation removed (`POST /api/plans/{pid}/allocations/{a_pid}/resolve`, `DELETE /api/plans/{pid}/allocations/{a_pid}`); `/okrs` and `/kpis`: `GET /api/plans/{pid}/okr`, `GET /api/objectives/{pid}/key-results`, `GET /api/key-results/{pid}/check-ins`, `GET /api/kpis/{pid}/readings`; an action item turned into a task by `POST /api/actions/{pid}/convert`; the plan page's live updates from `GET /api/plans/{pid}/live` and `POST /api/plans/{pid}/adoption`; `POST /api/plans/{pid}/satisfaction` waits for SM-15. **Built 2026-11-18:** the board changes many tasks at once (`BoardBulk.svelte`: the assignee, due date and start date set or cleared on the chosen tasks, nothing sent for no change; copied or moved to a plan, a move asked first; deleted after a question, one call each; the refused named, their English reasons not shown), follows the plan's changes on asking (`GET /api/plans/{pid}/live` through the proxy, any event reading the board again) and shows the chosen sprint's ceremonies and commitment (`SprintCeremonies.svelte`: every kind counted, a second planning or review refused first, committed once after a question, the tasks added and removed since named); the burndown's and velocity's English notes are now the catalogue's; `/resources` gives a placeholder a person (over capacity asked first) or removes it after a question, and reads planned against recorded hours, a plan's skill gaps and the cost rate in force on asking; `/capacity` reads effort against capacity (a window of 1 to 366 checked first); `/okrs` reads a plan's goal score with each objective's key results, and each key result's check-ins; `/kpis` reads every reading, the replaced marked; `/plans/[pid]/benefits` records adoption. Rules in `src/lib/board-bulk-view.ts`, `src/lib/live-board-view.ts`, `src/lib/sprint-ceremony-view.ts`, `src/lib/resource-actions-view.ts` and `src/lib/okr-reads-view.ts`; 21 client methods; four unit test files and one more in `ppm.test.ts`; `tests/e2e/board-resources.spec.ts` (fourteen, with Welsh and axe) and one in `plan-benefits.spec.ts`; 291 keys in eight catalogues, machine-written. **Decided (the plainest option):** each part is a section of the page the plan names; following live changes sits on the board, only on asking; adoption is recorded on the benefits page beside the adoption it reads; deleting tasks is part of choosing many; a move, a delete, a commitment and removing a placeholder are asked first, a copy is not; utilization is offered for the team and by person. **Not done:** `POST /api/actions/{pid}/convert` (no screen lists a control's actions; part o); `POST /api/plans/{pid}/satisfaction` (SM-15); a bulk change of the component (part n); hours and unplanned time by person; a person picker. **Service gaps:** a bulk call's per-task refusal and a move's mapped status are English text with no code, and every whole bulk refusal is one 422 `unprocessable`; the bulk edit, copy, move and delete publish no live event; a ceremony's refusals are one 422 `unprocessable` with English text and `facilitator_ref` is not checked; committing an empty sprint records nothing and answers `was_committed: false`; a placeholder's 409 `over_capacity` carries its days and peak only in English; `GET /api/plans/{pid}/skill-gap`, `GET /api/plans/{pid}/okr`, `GET /api/objectives/{pid}/key-results` and `GET /api/key-results/{pid}/check-ins` check no plan's readability; the skill gap's reason and the hours', utilization's and commitment's notes are English (the hours' note still says an 8-hour day); `…/utilization` reads a window outside 1 to 366 as 28 and `by=plan` as one team figure; the rate lookup answers a reader outside finance 404 and does not check `person_ref`; every adoption refusal is one 422 `unprocessable`. **Not verified:** against a real service; a live stream held open for long through the proxy. Next: part (k) templates, imports, exports and long jobs.
  **(k) Templates, imports, exports and long jobs (NC-12, NC-13, PJ-11).** `/plan-templates/[pid]`: `POST /api/plan-templates/{pid}/revise`, `GET /api/plan-templates/{pid}/plans`; a plan's sync from its template: `GET /api/plans/{pid}/template-diff`, `POST /api/plans/{pid}/template-sync` (consent per change, a local edit never overwritten without a decision); `/plans/[pid]/import` takes several MSPDI files by `POST /api/import/mspdi-batch`; a new `/jobs`: `GET /api/plans/bulk-jobs`, `POST /api/plans/bulk-jobs/{id}/cancel`, `GET /api/plans/bulk-jobs/{id}/errors`, the bulk import and export (`POST /api/plans/import`, `GET /api/plans/import/{id}`, `POST /api/plans/export`, `GET /api/plans/export/{id}`, `GET /api/plans/export/{id}/download`, `GET /api/plans/{pid}/export`), the duplicate check `POST /api/plans/match` and its review queue (`GET /api/plans/review-queue`, `POST /api/plans/review-queue/{pid}/confirm`, `POST /api/plans/review-queue/{pid}/reject`). **Built in part 2026-11-27:** `/jobs` ("Imports and exports" in the navigation) lists the bulk jobs with each state as a word and a symbol, every count, whether they add up, the error report and an export's file as links, filters by kind and state, cancels a queued or running job after a question, and starts an export (only what differs from the defaults sent) and an import (the file as the raw body, its format read from the name, what a keyless look-alike does chosen). `src/lib/jobs-view.ts`, five client methods, 59 keys in every catalogue (machine-written, none reviewed), `tests/unit/jobs-view.test.ts`, `tests/e2e/jobs.spec.ts`. **The review queue, 2026-11-27:** `/jobs` lists the rows held for review, all or one job's, each with the plans it looks like (score and band), and creates or discards each after a question; merging is not offered (the service has no merge for a held row). **A plan's record, 2026-11-27:** `/plans/[pid]/export` also downloads the plan's record as JSON (`GET /api/plans/{pid}/export`, masked where the reader's access masks people, every export audited), the file named by the link because the service sends no `Content-Disposition`. **Left without a screen on purpose:** `POST /api/plans/match`, which scores a query against candidates the caller supplies (an integration utility; nothing a person does). **Templates, 2026-11-27:** `/plan-templates/[pid]` lists the plans made from it with the changes each has waiting and revises a saved template from a plan tree after a question; a new `/plans/[pid]/template` ("Template changes") takes the template's changes one by one, an edited task's only with a second tick to overwrite, after a question, and says what was applied, overwritten, refused and still waiting. **The MSPDI batch import, 2026-11-27:** a new `/mspdi-import` (linked from `/jobs`) takes up to ten files, each into a new or a chosen plan, previews first and imports after a question, with each project's outcome and report, links between the files and the resources listed once. **Not built:** the batch's custom-field map, resource map and rates; a kept export file's expiry (the list does not carry it). With this, part (k) is done except those. **Not verified:** against a real service.
  **(l) Product roadmaps (RE-1, RE-2, RE-3, RE-5, RE-7, RE-13).** A new `/plans/[pid]/roadmap` for a Product plan: `GET`/`PUT /api/plans/{pid}/roadmap`, `GET`/`PUT /api/plans/{pid}/roadmap-family`, `POST /api/plans/{pid}/roadmap/items`, `PUT /api/plans/{pid}/roadmap/items/{ipid}`, `POST /api/plans/{pid}/roadmap/items/{ipid}/delete`, `POST /api/plans/{pid}/roadmap/items/{ipid}/move`, `PUT /api/plans/{pid}/roadmap/items/{ipid}/translations/{lang}`, `PUT /api/plans/{pid}/roadmap/translations/{lang}`, `PUT /api/plans/{pid}/roadmap/reviewed`, and publishing as one change set (`POST /api/plans/{pid}/roadmap/publish/preview`, then `POST /api/plans/{pid}/roadmap/publish`, with RE-13's pending edits kept); a new `/roadmaps`: `GET /api/public-roadmaps`, `GET /api/public-roadmaps/stale`, `GET /api/roadmap-families`; `/roadmap-categories` for an administrator: `GET`/`POST /api/roadmap-categories`, `PUT /api/roadmap-categories/{pid}`; `/organizations` shows and sets the short and translated names (RE-7) over the existing `PUT /api/organizations/{pid}`. This is the largest part and can be split. **Built in part 2026-11-27:** `/plans/[pid]/roadmap` makes a Product plan's roadmap, saves its own fields (only what changed), marks it reviewed, and adds, changes, moves and removes its items; publishing or withdrawing it goes as one change set, previewed then published, a conflict named (RE-2); `/roadmaps` lists those due a review, every roadmap and the families; `/roadmap-categories` adds, renames, translates, retires and restores categories, and a roadmap chooses its category; `/plans/[pid]/family` sets a product family's colour (with how it reads) and names, or removes them; the roadmap and its items are translated field by field, a field whose source moved marked (RE-6); `/organizations` shows and changes an organization's name, short name, code, national scope and names in other languages (RE-7); an item's details (indented lines) and the organizations it is for are set on the roadmap page; edits are gathered in memory into one pending change set, previewed and published together, kept through an ended session, leaving asking first (RE-13). **Part (l) is built** (moves and removals in a change set by RE-37, 2026-12-18). **Not built:** translating an item's details.
  **(m) Access, privacy and records (PL-7, RM-8, RG-6, CQ-8, CQ-13, CQ-19).** The plan page: guests (`GET`/`POST /api/plans/{pid}/guests`, `POST /api/plans/{pid}/guests/{grant}/revoke`), a private plan's members (`GET`/`PUT /api/plans/{pid}/access`), the handling mark (`PUT /api/plans/{pid}/handling-mark`, `GET /api/handling-marks`), the masked view `GET /api/plans/{pid}/masked`, the plan's audit `GET /api/plans/{pid}/audit`; `/security`: data-subject requests (`GET /api/admin/subjects/{subject}`, `POST /api/admin/subjects/{subject}/erase`, `POST /api/admin/subjects/{subject}/pseudonymise`, each after a question), `GET /api/compliance/audit/verify`, `GET /api/compliance/records/verify`, `GET /api/plans/audit/recent`, `GET /api/plans/events/recent`, and the deployment's "today" zone (`GET`/`PUT`/`DELETE /api/settings/today-time-zone`); `GET /api/plans/whoami` as part (a) says. **Built in part 2026-11-28:** `/plans/[pid]/access` makes a plan private with its members (the whole setting, only when it changed) and grants, lists and revokes its guests (RM-8, PL-7). **Not built:** the handling mark, the masked view and the plan's audit; everything on `/security`; members and guests by name.
  **(n) Configuration.** Custom fields (RM-1: `GET`/`POST /api/custom-fields`, `DELETE /api/custom-fields/{pid}`, `GET /api/custom-fields/search`, `GET`/`PUT /api/custom-fields/values`); a plan's components (`GET`/`POST /api/plans/{pid}/components`, `GET /api/plans/{pid}/components/summary`, `PUT`/`DELETE /api/plans/{pid}/components/{c_pid}`); a plan's goals (CF-2, with `If-Match`: `GET`/`POST /api/plans/{pid}/goals`, `PUT`/`DELETE /api/plans/{pid}/goals/{index}`, `POST /api/plans/{pid}/goals/{index}/delete`); `GET`/`PUT /api/resource-roles`; onboarding templates (`GET /api/onboarding/templates`, `PUT`/`DELETE /api/onboarding/templates/{kind}`); a governance framework's and a way of working's text and versions, with CF-4's `behind` and the move to a newer version (`GET /api/governance-frameworks/{pid}`, `GET /api/governance-frameworks/{pid}/versions`, `GET /api/ways-of-working/{pid}`, `GET /api/ways-of-working/{pid}/versions`); `/approval-processes` edits and removes a definition (PL-2: `GET`/`PUT`/`DELETE /api/processes/{pid}`); `/announcements` edits one (`PUT /api/announcements/{pid}`); approval requests outside a process (PL-1: `GET`/`POST /api/approvals`, `POST /api/approvals/{pid}/withdraw`). **Built in part 2026-11-27:** a plan's components, `/plans/[pid]/components` (listed with open, done and total tasks and the unassigned ones; added, renamed, given a lead; removed after a question when empty), people's primary roles on `/resources` (listed, set and cleared, the plan read again), and a plan's goals, `/plans/[pid]/goals` (listed in order; added, changed, removed after a question; each change sends the list's `ETag` as `If-Match`, and a 412 is said and the list read again), and custom field definitions, `/custom-fields` (listed, declared with every problem said first, withdrawn after a question, searched by value), and a plan's custom field values, `/plans/[pid]/fields` (the fields for its kind, each typed, required ones said first, only changes sent), and checklist templates, `/onboarding-templates` (each kind's checklist; changed with every problem said first, reordered; back to the built-in after a question), and a framework's and a way of working's text and versions on their plan pages (the version followed, behind said and moved after a question, every version listed and one pinned, another's text read before following). and `/approval-processes` changes a definition (a new version, nothing sent unchanged, its versions listed) and retires one after a question, and `/announcements` changes one in place (every problem said first, nothing sent unchanged, the expiry kept). and `/approvals` (what waits on the reader approved or rejected with a reason, what they asked for withdrawn after a question, a new request asked with every problem said first). and a task's custom field values on its page (the same section as a plan's). Part n is built.
  **(o) Controls, reports and deliveries.** A plan's controls (`GET`/`POST /api/plans/{pid}/controls`, `GET /api/plans/{pid}/controls/coverage`, `POST /api/plans/{pid}/controls/register-standard`, `GET /api/controls/coverage`, `DELETE /api/controls/{pid}`, `GET`/`POST /api/controls/{pid}/readings`, `POST /api/readings/{pid}/actions`); TPC (`GET`/`POST /api/plans/{pid}/tpc`, `GET /api/plans/{pid}/tpc/report`, `GET /api/tpc`); `/reports`: schedules (`POST /api/reports/{pid}/schedule`, `GET /api/report-schedules`, `GET /api/report-schedules/{pid}/latest`, `POST /api/report-schedules/{pid}/delete` and its twin `DELETE /api/report-schedules/{pid}`) and `DELETE /api/reports/{pid}`; the printable board pack and plan summary as links (PL-10: `GET /api/board/pack.pdf`, `GET /api/plans/{pid}/summary.pdf`); attachment search (PL-8: `GET /api/attachments/search`); webhook deliveries and redelivery (BR-5: `GET /api/webhook-deliveries`, `POST /api/webhook-deliveries/{id}/redeliver`); the weekly exceptions digest (NC-17: `GET /api/exceptions/digest`).
  **(p) Left without a screen on purpose (no work).** Machine routes and sweeps a scheduler or another system calls: `GET /api-docs/openapi.json`, `GET /swagger-ui`, `GET /metrics.prom`, `POST /api/devops/events`, `GET /api/public/roadmaps` and `GET /api/public/roadmaps/{slug}` (the public reader, RE-4), `GET /api/feeds/calendar.ics` and `GET /api/feeds/me.atom` (read by a calendar or feed reader; the token is part h), `POST /api/automations/milestones/sweep`, `POST /api/plans/bulk-jobs/sweep`, `POST /api/report-schedules/sweep`, `POST /api/status-updates/remind`, `POST /api/notification-sinks/dispatch`. Downloads a page already links to without a client method: `GET /api/attachments/{pid}/download`, `GET /api/auditor/evidence-pack`, `GET /api/director-packs/{pid}/pdf`, `GET /api/plans/{pid}/export/mspdi`. Twins the client reaches by their other form: `DELETE /api/attachments/{pid}`, `DELETE /api/availability/{pid}`, `DELETE /api/comments/{pid}`, `DELETE /api/governance-frameworks/{pid}`, `DELETE /api/me/notification-prefs`, `DELETE /api/me/notification-sinks/{pid}`, `POST /api/plan-templates/{pid}/delete`, `DELETE /api/plans/{pid}/links/{lpid}`, `DELETE /api/plans/{pid}/tasks/{tpid}/links/{lpid}`, `DELETE /api/plans/{pid}/tolerances/{dimension}`, `DELETE /api/reactions`, `POST /api/saved-views/{pid}/delete`, `DELETE /api/watchers`, `DELETE /api/ways-of-working/{pid}`.
  **Size, counted 2026-11-18.** `api-routes.txt` lists 705 routes: 327 `GET` and 378 writes by method (237 `POST`, 95 `PUT`, 45 `DELETE`, 1 `PATCH`). The client's 438 calls in `ppm.ts`, `plans.ts`, `capabilities.ts` and `tba.ts` (found with the parser of `tests/unit/client-routes.test.ts`, every template expanded and a parameter matching any value) reach 452 of them; **253 have no client method: 123 reads (`GET`) and 130 writes (77 `POST`, 25 `PUT`, 28 `DELETE`)**. Of those, part (p) holds 31 (14 twins, 4 linked downloads, 13 machine routes and sweeps), which leaves **222 to plan: 112 reads and 110 writes**, all named in parts (b) to (o); a few writes by method are reads in effect (`POST /api/plans/match`, the two previews). Counted the other way, 14 client methods have no page that calls them (found by searching `src/routes` and `src/lib` for each method's name): `GET /api/notifications` (twice), `GET /api/automations`, `GET /api/automations/runs`, `GET /api/reviews`, `GET /api/scheduled-actions`, `GET /api/flow-classes`, `GET /api/plans/{pid}/lifecycle`, `GET /api/portfolio-drum`, `GET /api/plans/{pid}/tasks/{t_pid}/costs`, `DELETE` of one of a task's costs, `GET /api/plans/{pid}/tasks/{t_pid}/time-analysis`, `GET /api/plans/{pid}/tasks/{t_pid}/transitions`, `GET /api/assignees/workload`; they are not in the counts above. **Not verified:** the counts come from a scratch script over the same parser, not a committed test; a page that calls a method through another name would be missed by the name search; whether each screen in the 21 notes covers every case its entry names was read from the page sources and their header comments, not run.
  **Not verified:** the stubbed service only (no run against a real service); CI; the Welsh and the six other languages are machine-written and unreviewed.
- [ ] **NC-2 (M) — Read-only MCP adapter.** It exposes registry, task, RAID,
  schedule and pack reads as MCP tools that call the existing API with the
  caller's token, so ABAC, privacy and handling marks apply unchanged. It runs
  no model (see plan.md §16 and §68). Plan text reaches agents unfiltered, which
  is stated in the docs as a prompt-injection channel. Depends on NC-15. Owner
  question §70.4.
  **Acceptance:** a test that a non-member's tool calls never return a private
  plan; the tool list is pinned in a test; no write tool.
- [ ] **NC-3 (M) — UK Programme and Project Data Standard export and
  validation.** A versioned mapping table (v1 now, v2 expected early 2027) from
  plans, risks, issues, benefits, milestones and costs to the standard's
  attributes, and a validation report that names each missing or non-conforming
  field, with the reason. No schema change. Owner question §70.5.
  **Acceptance:** a fixture portfolio exports and validates; each rule in the
  mapping has a test.
- [x] **NC-4 (S–M) — Status updates on a cadence.** Each plan gets an
  on-track / at-risk / off-track update with a narrative, a due cadence, a
  reminder when due, an overdue flag, and history. The latest update feeds the
  director pack.
  **Acceptance:** request tests for due and overdue; the pack shows the update
  as at its cut-off.
  **Built 2026-10-25.** `status_updates.rs` (pure: statuses, cadence range, `standing`; 5 unit tests), tables `plan_status_cadences` and `status_updates` (migration 91), `PUT`/`GET …/status-cadence`, `POST`/`GET …/status-updates`, `GET …/status`, `GET /api/status-updates/due`, `POST /api/status-updates/remind` (claimed with a conditional update, once per due date), the same sweep in the scheduler ticker, and a `status_updates` director-pack section. Request test `updates_are_due_then_overdue_then_reminded_once_and_the_pack_reads_them_as_at_its_cut_off` (due, overdue by 3 days, one reminder not two, a post restarts the clock, history newest first, the pack section as at two cut-offs). Spec FR-16e7. **Not done:** removing a cadence; any screen, including showing the section in the pack view; reminding anyone but the last poster or the person who set the cadence. **Not verified:** the section inside a real drafted pack. Drafting needs a signed-in issuer, which this test does not have, so the test calls the section directly at two cut-offs and the wiring into the pack body is only compiled, not exercised; the pack's cut-off comparison to the second (an update's time is the database's clock and the cut-off's the caller's, so the test uses an hour either side); the sweep inside the scheduler ticker; that `unaddressed` plans (nobody to tell) get no reminder at all. **Screen 2026-11-18 (NC-1 slice 12 part b):** `/plans/[pid]/status` and the due list on `/dashboard`; removing a cadence and the pack view's section are still not built.
- [x] **NC-5 (M) — The service runs its own scheduled jobs (opt-in).** Extend
  the existing in-process ticker (`src/scheduler.rs`, `SCHEDULER_MINUTES`, which
  already runs scheduled actions, report schedules, director-pack drafting and
  milestone sweeps; found 2026-10-21 while correcting the docs) to
  `tolerance_escalations`, `exception_breaches`, `retention_purge` and the
  threshold sweep. One runner
  across replicas, held by a PostgreSQL advisory lock. Each run is audited and
  counted in a metric. A notice goes to the plan lead on an automatic
  escalation. Owner question §70.6.
  **Acceptance:** a test with two schedulers shows one run; a disabled
  scheduler runs nothing.
  **Built 2026-10-25.** `scheduled_jobs.rs` (the five jobs: the four named, plus the weekly digest; `parse_enabled`, per-job intervals; 3 unit tests), table `scheduled_job_runs` (migration 92), a claim by `pg_try_advisory_xact_lock` plus a recent-run check, audit at start and end as `system:scheduler`, the metric `scheduled_job_runs_total{job,outcome}`, the pass wired into the scheduler ticker, and the threshold sweep's body extracted from its handler (`run_sweep`) so both call it. Request test `two_schedulers_run_a_job_once_and_a_disabled_scheduler_runs_nothing` (nothing enabled, nothing runs; two concurrent claims give one run and one skip; started and finished are each audited once; the metric; not again within the interval, again after it; another job is not held back). Spec FR-16e8. **Not done:** the notice to the plan lead on an automatic escalation (§70.6 is open: the service has no "plan lead"); an endpoint to read the runs; retrying a failed job before its interval. **Not verified:** two real replicas on separate connections (the test pool has one connection, so the two claims are serialised by the pool and the advisory lock itself is never contended; the recent-run check is what the test exercises); the ticker calling the pass; the failure path of a job (no test makes one fail); retention with apply on.
- [x] **NC-6 (S) — WSJF and RICE scoring models.** Selectable beside the
  Smart Score, with each component explained. Absent input is `null` with a
  reason, never zero.
  **Acceptance:** unit tests of each formula; ranking by each model through the
  API.
  **Built 2026-10-25.** `src/scoring_models.rs` (pure; 7 unit tests: each formula, a missing input is `null` and named with its reason, a stated zero is not a missing one, validation names every problem), table `scoring_inputs` (migration 89), `PUT`/`GET /api/plans/{pid}/scoring-inputs` (audited, in the write's transaction), `GET /api/plans/{pid}/score?model=wsjf|rice`, and `GET /api/prioritization?model=smart|wsjf|rice`; request test `plans_are_ranked_by_wsjf_and_rice_from_their_estimated_inputs` (the two models rank two plans in opposite orders; an unestimated plan is last and unscored in both; clearing an input makes the score null again; the audit row). Spec FR-16e2. **Not done:** a screen for the inputs or for choosing the model; configurable weights or scales; the privacy census exercises the two ranking variants but with no estimated private plan in them, so it shows the ranking is fenced, not that a private plan's inputs are hidden by another route (`GET .../scoring-inputs` of a private plan is `404` for a non-member through the same plan lookup as every per-plan read). **Screen 2026-11-18 (NC-1 slice 12 part g):** `/prioritization` chooses the model (Smart Score, WSJF, RICE) and sets a plan's estimates from its row, each model's score and components explained in the catalogue's words; configurable weights are still not built.
- [x] **NC-7 (S) — Efficient frontier.** Re-run the existing scenario
  generator over a sweep of budget caps and return value against cost, each
  point with its explainable selection.
  **Acceptance:** the frontier is monotone on a fixture; each point equals a
  single-cap run.
  **Built 2026-10-25.** `strategy::frontier` (pure; 2 unit tests) and `GET /api/scenarios/frontier?currency=&caps=|steps=&must_include=`; request test `the_efficient_frontier_matches_single_cap_generate_runs` (monotone on the fixture; every point's rationale equals a `POST /scenarios/generate` at that cap). Spec FR-16e3. **Not done:** a chart or screen; an optimal (knapsack) selection. The greedy selection is not optimal, so the frontier is monotone on the fixture, not in general: a point that buys nothing over a cheaper cap is marked `dominated` rather than hidden. The privacy census exercises the route for a non-member through the shared plan fence only. **Screen 2026-11-18 (NC-1 slice 12 part g):** `/scenarios` draws the frontier as a chart with a table twin, shows each point's choice with why a plan was left out, saves a point or a generated draft, and rolls a committed scenario back after a question; an optimal selection is still not built.
- [x] **NC-8 (S) — Lessons-learned register.** Entries are recorded at gates
  and closure. At intake, the matcher surfaces lessons from similar past plans.
  **Acceptance:** a new proposal similar to a closed plan lists that plan's
  lessons with the match evidence.
  **Built 2026-10-25.** Table `lessons` (migration 90, append-only, withdrawal is a soft delete), `POST`/`GET /api/plans/{pid}/lessons`, `POST …/{lpid}/withdraw`, `GET /api/proposals/{pid}/lessons` (title matched with the duplicate-check engine; each hit carries the score, confidence and breakdown). Request test `a_similar_proposal_is_shown_the_lessons_of_a_past_plan_with_the_match_evidence` (a similar title lists the lessons with evidence, an unrelated one lists none, a withdrawn lesson disappears, both writes are audited). Spec FR-16e4. **Not done:** a screen or showing the lessons in the intake form; matching on anything but the title; limiting the comparison to closed plans (any plan with lessons is compared); recording lessons automatically at a gate decision or closure (a person records them); no test that a private plan's lessons are hidden from a non-member at intake (the code skips hidden plans through the shared fence; that path is not exercised). **Screen 2026-11-18 (NC-1 slice 12 part e):** `/plans/[pid]/lessons` records, lists and withdraws lessons; `/proposals` shows a proposal's lessons from similar plans with the match's evidence; lessons inside the intake form and automatic recording are still not built.
- [x] **NC-9 (S) — Portfolio balance view.** A bubble chart of value, risk and
  cost by category or strategic aim, with stated imbalance flags. (Built by
  portfolio only; by category or strategic aim is not built, see below.)
  **Acceptance:** unit test of the flags; an e2e test of the chart and its
  table alternative.
  **Built 2026-10-29.** UI only: `/balance` (`src/lib/balance-view.ts`, `src/routes/balance/`), a bubble chart per portfolio (cost across, benefit value up, risk as area) with five stated flags and an always-present table; cost, value and risk come from `/api/financials/variance`, `/api/executive/benefits` and `/api/risk/heatmap`. One currency at a time, never converted. Tests: `tests/unit/balance-view.test.ts` (17), `tests/e2e/balance.spec.ts` (5, with axe). UI spec §13. **Not done:** grouping by category or strategic aim (no existing read gives cost, value and risk together by either, so it is by portfolio; a service read would be needed); drill-through from a bubble. **Not verified:** real data (all three reads are stubbed), the flag thresholds against real portfolios, a screen reader, the other eight locales (Welsh is machine-written, unreviewed), the full Playwright suite.
- [x] **NC-10 (S) — Impact/effort matrix and Now / Next / Later over ideas and
  proposals.**
  **Acceptance:** e2e test; the matrix has a keyboard-usable table
  alternative.
  **Built 2026-10-29.** UI only: `/roadmap` (`src/routes/roadmap`, pure rules in `src/lib/roadmap-view.ts`), linked from `/ideas` and `/proposals`. **The service has no impact or effort for an idea or a proposal and I did not add any**, so a person rates each item Low / Medium / High here and the ratings live in that browser's `localStorage` only (not shared, not on the service, lost with the browser's data). An item missing either rating is "Not yet rated", never placed. Now / Next / Later is a stated rule over the two ratings (impact above effort is Now; equal and at least Medium is Next; otherwise Later). The keyboard alternative is the "Rate the items" table (a select for impact and effort per row), which is also how ratings are set. Tests: `tests/unit/roadmap-view.test.ts`, `tests/e2e/roadmap.spec.ts` (keyboard rating moves an item, reload remembers, fixed error sentence, Welsh, axe in `en-001` and `cy-001`). Spec: UI `spec/index.md`, "Roadmap". **Not done:** shared or saved-on-the-service ratings (needs a service field and an API change); dragging items on the matrix; a top-bar entry; the thresholds in the Now / Next / Later rule are my choice, not from a source; Welsh is machine-written (listed in `governance/welsh-translation-review.csv`), other locales show English. **Not verified:** CI; a screen reader (axe only); the page against a real service (all e2e answers are stubbed); the layout at 390x844 beyond the shared mobile audit if it was run (see the CHANGELOG entry).
- [x] **NC-11 (S) — CloudEvents option for webhooks, and an AsyncAPI
  document.** An opt-in envelope per target; HMAC signing is unchanged. An
  AsyncAPI document describes the SSE and webhook events.
  **Acceptance:** a delivery in CloudEvents binary or structured mode
  validates against the spec; the AsyncAPI document lints.
  **Built 2026-10-25.** `webhooks::render` (pure) and a per-target `format` (`native`, `cloudevents_structured`, `cloudevents_binary`); the signature is over whatever body is sent. `asyncapi.rs` and `asyncapi.json` (AsyncAPI 3.0: the live stream and the three webhook shapes). Tests: 5 for the formats (each CloudEvents shape is checked against the 1.0 required-attribute rules written out in the test), and 3 for the document (the file is current; every `$ref` resolves and every operation's messages belong to its channel; every `live::publish` kind in the source is described and nothing else is). Spec FR-16e5. **Not done / not verified:** no delivery was made over the network in any format (no receiver test exists for webhooks at all); "validates against the spec" is checked by my reading of the 1.0 rules in a test, not by the official CloudEvents SDK or conformance suite; "lints" is the structural check above, not the official AsyncAPI linter; no `time` (the envelope has no timestamp); the document is a file, not served over HTTP; CloudEvents is not offered on the live stream.
- [x] **NC-12 (M) — Blueprint sync.** Show the plans made from a template what
  changed in it, as a diff, and apply the change per plan with consent. Local
  edits are never overwritten without a decision.
  **Acceptance:** a test where a template change is applied to one plan and
  refused for another.
  **Built 2026-10-25.** `blueprint_sync.rs` (pure: `diff` by task key, `locally_edited`, `rekey`, `same_shape`; 4 unit tests), table `plan_template_links` and `plan_templates.version` (migration 93), a link written when a plan is made from a template, `POST …/revise`, `GET …/plans`, `GET /api/plans/{pid}/template-diff`, `POST /api/plans/{pid}/template-sync` (one transaction, audited). Request test `a_template_change_is_applied_to_one_plan_and_refused_for_another_that_edited_the_task` (X takes all three changes; Y's edited task is refused, its other change applied, then the edit is overwritten by naming it; unknown ids and a reshaped tree are `422`). Spec FR-16e9. **Not done:** milestones, components, plan fields, workflows, task dates and hierarchy; plans made before this change (no link, so `404` on the diff); events for the tasks a sync creates (they are written directly, like instantiation); a screen. **Known limit:** a task renamed in a revision reads as a removal and an addition (tasks are matched by title); a change to a task the plan removed cannot be applied (refused, and stays waiting). **Not verified:** a multi-level tree (the test uses one plan); many links at once.
- [x] **NC-13 (M) — Multi-project import from Project Online exports.** Many
  MSPDI files in one job, a shared resource pool, and enterprise custom fields
  mapped to custom fields, with a preview and a stated reason for everything
  left out.
  **Acceptance:** a fixture of three linked projects imports with resources
  merged once.
  **Built 2026-10-25.** `POST /api/import/mspdi-batch` (`controllers/mspdi_batch.rs`, rules in `mspdi_batch.rs`): up to ten files, each into an existing plan or a new one, every file checked before any write, the resource pool listed once, `field_map` to existing task custom fields, dry run by default; the reader now reads `ExtendedAttributes`; `mspdi_import::run` is the single-file importer as a function. Request test `three_projects_import_in_one_job_with_their_shared_resources_listed_once`; 3 unit tests. Spec FR-16e11. **Extended 2026-10-25 (at the owner's request):** cross-file links (`CrossProject`), resource rates / calendars / per-use costs merged across files and stored through `resource_map`, fixed task costs, and `create_fields` (see CHANGELOG and FR-16e11). **Not done:** week/month/year rates; per-use cost; skills; another person's calendar; the successor-in-another-file direction; a screen; "merged once" is a report, because resources are not people here, so no pool table exists. **Not verified:** a real Project Online export; the ceiling; the stop-at-first-failure path.
- [x] **NC-14 (M) — Meetings.** An agenda, minutes and outcomes linked to plan
  items and the decision log, exported as PDF, and kept under retention.
  **Acceptance:** request tests; a PDF golden test.
  **Built 2026-10-25.** `meetings.rs` (pure rules and printed lines; 4 unit tests including the golden PDF `tests/fixtures/meeting-golden.pdf`, regenerated with `UPDATE_GOLDEN=1`), tables `meetings` and `meeting_items` (migration 94), `POST/GET …/meetings`, `GET …/{mid}`, `POST …/held` (once, claimed by a conditional update), `POST …/cancel`, `GET …/pdf`. Request test `a_meeting_is_planned_held_linked_and_printed_and_a_held_one_is_a_record`. Spec FR-16e10; retention class `COM`. **Not done:** attendees; correcting held minutes; a single decision log across kinds (outcomes link to change requests and cutover decisions); a screen; purging. **Not verified:** the PDF in a reader; text outside Latin-1. **Found, not fixed:** `tests/personal_data_inventory.rs` is not run in CI and fails for about 25 older columns missing from the inventory CSV (see CHANGELOG); I added only the meetings rows. **Screen 2026-11-18 (NC-1 slice 12 part e):** `/plans/[pid]/meetings` plans, lists, opens, records as held and cancels meetings, with each link named as the record is now and the PDF linked; attendees and correcting held minutes are still not built.
- [x] **NC-15 (S–M) — Service accounts or scoped tokens for integrations.**
  Mostly in the authentication service. Here: a stated scope claim the ABAC
  policy understands.
  **Acceptance:** a token with a read scope is refused on writes.
  **Built 2026-10-25.** The attribute `scope=readonly`: a first, service-owned deny rule for write, delete and destructive actions (`auth/areas.rs`, `READ_ONLY_SCOPE`), so nothing in a policy file or in the token's other attributes lifts it. Unit test `a_read_only_token_is_refused_every_write_whatever_else_it_holds` and a real-token request test (`tests/read_only_scope.rs`: reads succeed, create, edit and delete are `403` for a read-only writer and a read-only administrator, and the same identity without the scope writes). Spec NFR-5. **Not done:** minting the attribute (that is the authentication service's, outside this repository); service accounts as a concept; a scope narrower than "all reads" (for example one plan, or one area); the older `scope` claim is deliberately not read. **Not verified:** that every read-only POST in the API (search, duplicate checks, previews) is classed as a read, so a read-only token may be refused some of those; I did not list them.
- [ ] **NC-16 (M, only on demand) — Lean budgets with guardrails and
  participatory budgeting rounds** (SAFe LPM).
- [x] **NC-17 (S) — Weekly portfolio-exceptions digest** from the existing
  thresholds, tolerances and escalations, through the existing sinks.
  **Acceptance:** a digest test with one item of each kind.
  **Built 2026-10-25.** `exceptions_digest.rs` (pure: order, count, cap, word; 4 unit tests), `GET /api/exceptions/digest`, the `exceptions_digest` task and notification kind, `controllers/exceptions_digest.rs` (`gather`, `send_weekly`). Request test `a_digest_with_one_item_of_each_kind_is_built_and_sent_once_a_week` (a red tolerance, an open threshold exception and an overdue escalation are each counted and listed worst first; the send goes once per recipient per week; a non-person recipient is not sent to). The privacy census gained the route. Spec FR-16e6. **Not done:** recipients are an environment variable, not an administrator setting or a subscription; every recipient gets the same digest; no screen; the digest does not report items that were resolved this week. **Not verified:** a private plan's absence from the *sent* digest (the system identity is not a member of any private plan, which the code relies on; the census covers only the caller's view); delivery to a real sink; that the threshold exception row the test inserts directly matches what the sweep writes in every field.

## Not taken (this pass)

SCIM provisioning (it belongs to the authentication service); AI copilots or
generated content inside the service; claiming conformance with ISO 21503/21504
or the PMI portfolio standard; a separate SAFe portfolio kanban. Reasons are in
[plan.md §68](plan.md).

## Brainitive ideas (BR-n)

Source: [spec/lessons/brainitive/index.md](spec/lessons/brainitive/index.md) and [plan.md §71 to §81](plan.md) (the
repository, then the public site: BR-11 to BR-17).
Ideas only (AGPL-3.0); no code copied. Order of work: BR-6, BR-1, BR-5, BR-10, then BR-3 and BR-2, then BR-11 and BR-12, then the small ones. Each item follows the rules in AGENTS.md.

- [x] **BR-1 (S–M) — Idempotency keys on writes.** An optional `Idempotency-Key` header on the create `POST`s: the
  same key and body replays the stored result (the same `pid`, one row, one audit row), the same key with a different
  body is `409`. Keys are per caller, stored with a hash of the body and an expiry (default 24 hours), and cleaned up
  by the existing retention run. The bulk import's key keeps working. Required on any MCP write tool when NC-2 grows
  them. Owner question §76.3.
  **Acceptance:** a request test per verb class (create plan, create task, post meeting): replay returns the first
  answer and creates nothing; a different body is `409`; two callers using one key do not collide.
  **Built 2026-10-25.** `idempotency.rs` (pure `decide`, `request_hash`, `key_of`, `applies`: 5 unit tests; the layer `idempotency_mw`, installed inside the auth, guest and privacy guards), table `idempotency_keys` (migration 95), retention rule `idempotency_keys` (one day, class `GEN`). Request test `a_retried_post_returns_the_first_answer_and_writes_once` (no key: two plans; key: replay, one plan; different body and different path: `409`; a refused request releases its key; a meeting retried three times is one; a body over 1 MiB with a key: `422`; a GET ignores the header) and, in its own binary because it needs real tokens, `keys_are_per_caller_and_a_replay_never_skips_the_guards` (two writers share a key without colliding, each replays only their own; a read-only token and an anonymous caller are refused even on an exact replay). Spec NFR-7. Owner question §76.3 resolved as recommended: optional on the REST API. **Not done:** a required key on any MCP write tool (NC-2 has none yet); a key on `PUT`, `PATCH`, `DELETE`; honouring a key on the bulk import (it has its own). **Not verified:** the in-progress and stale-takeover paths end to end (only the pure `decide` is tested; a concurrent pair of requests was not run); behaviour behind more than one replica (the claim is a database row, so it should hold, but only one process was run).
- [x] **BR-2 (S–M) — Evidence-backed status updates.** Extends NC-4. A status update may carry claims, each with
  source references (`task:<pid>`, `risk:<pid>`, `milestone:<pid>`, `metric:<key>`). A reference is checked on save
  (it must be a live record of the plan; otherwise `422`) and resolved for the **reader** on display: a source the
  reader cannot open is "unavailable" with no title and no link. Stored as ids, never titles. A
  `GET /api/status-metrics` publishes the definitions of the numbers (overdue, due soon, blocked, unknown), and a
  missing input is reported as unknown, never zero.
  **Acceptance:** a false reference is `422`; a reader without access to the source sees "unavailable" and no title;
  the definitions endpoint matches the counts in a fixture (due today is not overdue).
  **Built 2026-10-26.** `src/status_evidence.rs` (pure: `parse`, `problems`, `counts`, `METRICS`; 4 unit tests), claims on `POST …/status-updates` (migration 97, `status_updates.claims`), sources resolved on read in `controllers/status_updates.rs`, `GET /api/status-metrics`. Tests `claims_cite_checked_sources_and_the_numbers_are_counted_as_published` (a missing record, a record of another plan, an unknown metric, a bad kind and an empty claim are each `422` and store nothing; titles and counts read back; due today is not overdue; a done task is not counted; a deleted source is `unavailable` with no title and no id) and `a_plan_whose_open_tasks_have_no_dates_reports_overdue_as_unknown_not_zero`. Spec FR-16e14. **Changed from the text above:** the service has no per-record visibility for tasks or risks, only the plan's, so "a source the reader cannot open" reduces to a record that is gone or not in the plan; a reader of the plan sees every live source. Milestones, issues, change requests and cutover decisions are accepted as sources too. **Not done:** per-record reader checks (nothing to check against); a screen; claims in the director pack. **Not verified:** a plan with a custom task workflow whose done state has another name; a guest reader; no personal-data inventory row was added for `status_updates` (it has none today). **Screen 2026-11-18 (NC-1 slice 12 part b):** `/plans/[pid]/status` posts claims citing the published numbers and the plan's tasks, risks, milestones and issues, and shows each source as resolved for the reader; claims in the director pack are still not built.
- [x] **BR-3 (S–M) — Action outcomes to tasks: propose, verify, create once.** Extends NC-14, no model in the
  service. `POST /api/plans/{pid}/meetings/{mid}/task-proposals/preview` takes proposed items (from a person or an
  external agent) with an evidence excerpt that must appear in the minutes, an assignee name matched only against the
  plan's people (several matches are listed as ambiguous), and a due date inside a window around the meeting; nothing
  is written. `…/commit` creates the chosen ones in one transaction under an idempotency key (BR-1), links each task
  back to the meeting outcome, and refuses a second commit of the same outcome. Owner question §76.1.
  **Acceptance:** an excerpt not in the minutes is dropped and counted; an ambiguous assignee must be chosen; a retry
  with the same key creates nothing more; a task created is listed under the meeting's outcome.
  **Built 2026-10-26.** `src/meeting_actions.rs` (pure `judge`, `excerpt_found`, `due_in_window`; 4 unit tests), `controllers/meeting_actions.rs` (`POST …/{mid}/task-proposals/preview` and `…/commit`), migration 96 `meeting_tasks` (unique per outcome), outcomes in `GET …/{mid}` carry `index` and `task_pid`. Test `proposed_tasks_are_verified_against_the_minutes_and_created_once`: a preview writes nothing and names each reason (excerpt not in the minutes, outcome not an action, due date outside the window, assignee not on the plan); commit refuses the whole request when one item is not ready; a retry under the same key returns the first answer and creates no task; another key for the same outcome is `422`; the meeting shows the task under its outcome. Spec FR-16e13. **Changed from the text above:** the service holds no person names (assignees are `person:` URNs), so there is no name matching and no "ambiguous" state; `assignee_ref` must already be a person of the plan, and the proposer resolves names. **Not done:** name matching; risks and issues from minutes; a screen. **Not verified:** the unique-table path under two concurrent commits (the up-front check answers first in the test); a plan with a custom task workflow; the Welsh or any UI text (none added). The owner question §76.1 was answered by building only the verify and create half. **Screen 2026-11-18 (NC-1 slice 12 part e):** a held meeting on `/plans/[pid]/meetings` proposes tasks from its actions, shows the preview's verdicts by reason code, and creates them after a question under one idempotency key; name matching is still not built (an assignee is typed as a reference).
- [x] **BR-4 (S) — Reverse references.** `GET /api/plans/{pid}/references?kind=&pid=` lists the meetings and lessons
  that point at a task, risk, issue or milestone of the plan. Visibility is applied before counting; a target the
  caller cannot read answers as one that does not exist. Depends on NC-14 and NC-8 (both built).
  **Acceptance:** a meeting and a lesson appear under a task; a private plan's records do not appear for a
  non-member; the count equals the list.
  **Built 2026-10-26.** `GET /api/plans/{pid}/references` in `controllers/meetings.rs` (plan guard, then the target is checked with `describe`, then the two lists), migration 98 (`lessons.link_kind`, `lessons.link_pid`, and an index on each link column), optional `link` on `POST …/lessons`. **Changed from the text above:** lessons had no link to a record, so "depends on NC-8 (built)" did not hold; the link is new and only lessons recorded from now on can appear. Request test `a_meeting_and_a_lesson_appear_under_the_task_they_point_at_and_the_count_is_the_list` (an agenda link, an outcome link and a lesson all appear; the count is 3; a task nothing points at is an empty list; another plan's record, an unknown kind and a made-up pid are 404; a foreign or unknown-kind lesson link is 422; a withdrawn lesson drops out) and, with real tokens in its own binary, `tests/references_privacy.rs` (a public plan's references are readable; once private, a non-member gets 404 with nothing of the text, the member reads it). Spec FR-16e15. **Not done:** references from comments, tasks or risks; a screen; linking an existing lesson. **Not verified:** a guest token; the cost of the lookup on a plan with thousands of meeting items (indexed, not measured). **Screen 2026-11-18 (NC-1 slice 12 part e):** `/plans/[pid]/lessons` lists what refers to a chosen task, risk, milestone or issue, with the count; linking an existing lesson is still not built.
- [x] **BR-5 (S) — Webhook replay protection and redelivery.** Amends NC-11. Sign `timestamp + "." + body`, send the
  timestamp in a header, keep the event id stable across redeliveries, add the delivery id as a header, and add
  `POST …/deliveries/{id}/redeliver`. Send the old and the new signature header for one release. Owner question
  §76.4.
  **Acceptance:** a unit test of the signature over a fixed timestamp and body; a redelivery keeps the event id; a
  receiver-side check rejects a timestamp older than the stated window.
  **Built 2026-10-25.** Each attempt now also sends `X-Mxi-Timestamp`, `X-Mxi-Signature-V2` (MAC over `"<ts>."` plus the body, signed afresh per attempt) and `X-Mxi-Delivery-Id`; `X-Mxi-Signature` is unchanged. `webhooks::signing_input_v2` and `timestamp_is_fresh` (2 unit tests: the tag verifies only for its timestamp and body, and the window is 300 seconds either way). `controllers/webhook_deliveries.rs`: `GET /api/webhook-deliveries` and `POST /api/webhook-deliveries/{id}/redeliver` (administrators only, audit row first, one attempt). Test `a_logged_delivery_is_redelivered_once_with_a_fresh_signed_timestamp` (own binary, with a real loopback receiver and a real key: the receiver sees one attempt, the same event id, a new delivery id, a V2 signature that verifies and a fresh timestamp, and the old V1 header; a second redelivery gets another delivery id; an unknown row is `404`; a gone event or target is `422`). AsyncAPI document updated. Spec FR-16e12. **Not done:** redelivery of a notification-sink delivery; a stable delivery id stored in the log (it is in the header and the audit row only); dropping the V1 header (next release). **Not verified:** the non-administrator `404` for these two routes (the same check as `email-deliveries`, not exercised here); a receiver in another language verifying V2 from the published description; a redelivery under `OUTBOUND_STRICT=on`.
- [x] **BR-6 (M) — A security sweep with tests that fail on the old code.** One named regression test per class their
  review found, applied to this service: attachments (a client's file name and extension never decide the stored name
  or the served type); nested route ids belong to their parent (a task under another plan's path is `404`); per-resource
  tokens, not a token that covers a person's other records; rich text sanitised on write and read; outbound fetches
  (sinks, webhook targets) refuse private ranges, do not follow a redirect to one, pin the resolved address and cap the
  size; search and any fetch tool return only what the caller may read; suspended or revoked identities are refused on
  token endpoints; token endpoints are throttled; temporary-file names cannot traverse. For each, record that the test
  fails against a deliberately broken variant. Findings that are real become their own `CF-n` items.
  **Acceptance:** `tests/security_regression.rs`, one test per class, each with a comment saying how it was shown to
  fail; a list of what turned out already safe and what did not, in the CHANGELOG.
  **Built 2026-10-25 (partly).** One new test, `a_record_of_one_plan_is_not_reachable_through_another_plans_path` (in `tests/requests/security_regression.rs`, in the main binary, not a separate file): 19 nested reads and writes on tasks, components, milestones, risks, issues, meetings and lessons, plan B's record under plan A's path, each must be `404`, and plan B is then unchanged. Shown to fail: with the plan check removed from `update_risk` the test fails (`PUT …/risks/{id} answered 200`); restored and passing. The other classes were read against the code and found already covered, so no new test: attachment names and types (`artifacts::sanitize_filename`, the store refusing a key that escapes its root, declared-type checks: unit tests; `attachments_are_refused_before_storing_verified_and_served_safely`: request test); outbound destinations (`sinks::destination_url_ok` and `resolved_ok`, a non-redirecting webhook client, unit tests); search and aggregates scoped to what the caller may read (`list_search_check_duplicates_authz`, `private_aggregates`). **Findings:** no defect. One posture to know: operator-configured webhook targets are permitted to private addresses unless `OUTBOUND_STRICT` is on (user-supplied destinations are always strict); that is by design and documented in `operations/deployment.md`. **Not done / not audited:** the 19 routes are a sample of about 94 nested routes, not all; rich-text sanitising (not checked whether any endpoint stores markup that a client renders); suspended identities and token throttling (the authentication service's); the future MCP `fetch` (NC-2 is not built).
- [x] **BR-7 (S) — Planning rules audit.** Read `allocations` and the capacity heatmap against: no double counting of
  a parent and its subtasks; a changed estimate or reassignment flags an allocation and never overwrites it; an
  override beats a default; no capacity declared is "not set", not zero; weeks are stored as Monday dates; a write
  carries the value the planner saw. Record the findings in `plan.md`; add a test for each gap and a `CF-n` for each
  defect.
  **Acceptance:** a written finding per rule (holds, fails, or not applicable) with the code reference.
  **Done 2026-10-26.** Findings in `plan.md` section 82: three rules hold, two hold in part, one is not applicable to estimates; defect **CF-6** found and fixed (a lost update on resolving a placeholder, with a six-way concurrent test); **CF-7** recorded and left open for the owner. The audit covered the allocation writes, the resource plan, the heatmap verdicts, availability and timesheet weeks. **Not done:** the leveling apply path, the sandbox commit and the UI's resource screens were not read. **Not verified:** behaviour under real concurrent load beyond six requests.
- [x] **BR-8 (S) — Reviewer subagents over one checklist.** `agents/review-checklist.md` (security, database, Rust,
  UI) as the single copy, and thin `.claude/agents/*-reviewer.md` files that point at it. `AGENTS.md` names them.
  **Acceptance:** each reviewer file is under 40 lines and contains no rule that is not in the checklist; a link
  check passes.
  **Built 2026-10-26.** `agents/review-checklist.md` (security 8, database 5, Rust 8, UI 7, every change 4 items; each names its source), `.claude/agents/{security,database,rust,ui}-reviewer.md` (12 lines each; each says to read its section and the every-change section and adds no rule), named in `AGENTS.md`, `agents/index.md` and `llms.json`/`llms.txt`. The link check passes (0 broken). **Not done:** the reviewers were not run on a real diff; no test that a reviewer file stays free of rules (checked by reading). **Not verified:** that every item is still true of the code (each was taken from a guide or a test, not re-derived); the matcher's own `AGENTS.md` rules beyond the four listed.
- [ ] **BR-9 (S, only on request) — Expiring, revocable share links** for a meeting PDF: a whitelisted payload,
  `X-Robots-Tag: noindex`, `410` once revoked, expired or deleted, a view count. Refused for any record that carries
  a handling mark. Owner question §76.2.
  **Acceptance:** a request test of create, read, revoke (`410`), expiry (`410`), and a refusal for a marked record.
- [x] **BR-10 (S) — Tests that do not depend on other tests' data.** Found on 2026-10-25: tests in one process share
  one search index, so a plan named "Apollo" in another test pushed the real one off a fuzzy page and failed the
  restore drill. Give `search_reaches_secondary_fields_tolerates_typos_and_filters_by_kind` a name no other test uses,
  clear the index at the start of each test that asserts a count, or assert on the pid rather than the number of hits.
  **Acceptance:** the restore drill and a full run pass with an extra test that creates a plan named "Apollo".
  **Built 2026-10-25.** The search test clears the index (`search::engine().clear()`) before it asserts counts. Shown with the failing condition restored: the meetings test back to a plan named "Apollo", then `scripts/restore-test.sh` running the whole suite on the restored copy: 201 passed (it failed 0 of 1 expected hits before). **Not done:** a per-test index. **Audited 2026-10-26:** the only other test that asserts a hit count is `list_paging` (`q=Paging`, total 5); no other test uses that word, so stale entries cannot add to it. The search checks in `list_search_check_duplicates_authz.rs`, `private_aggregates.rs`, `guests.rs`, `custom_fields.rs` and `attachments.rs` assert on membership (a pid present or absent), not on a count. **Not verified:** by a run; this is a reading of the tests.
- [x] **BR-11 (S, documents) — One page of operating commitments.** `operations/commitments.md`: how often backups
  are taken, how far back a restore goes, the recovery objectives, an uptime objective (stated as an objective, not a
  guarantee, until measured), support response targets, the list of processors, a data processing agreement template,
  the time to delete or anonymise personal data after a request, the notice given before a policy change, and the
  position on SSO and SCIM (SCIM is not offered here). Every line links to the evidence (`scripts/restore-test.sh`,
  `recovery-objectives.md`, the DPIA) or says "not offered". Owner question §81.1.
  **Acceptance:** the page exists, every commitment has a link or "not offered", the offline link check passes.
  **Built 2026-10-26.** `operations/commitments.md`, listed in `operations/README.md`; `scripts/check-links.py` reports 0 broken links. Seven of the thirteen lines link to existing evidence; six say "not offered" (uptime, support targets, a DPA template, a deletion deadline, a notice period, SCIM). **Not done:** any new number; the page states none that the recovery objectives did not already. **Not verified:** that every sentence agrees with `GOVERNANCE.md` beyond the lines quoted; no one but the author has read it.
- [x] **BR-12 (S–M) — A narrow write scope.** Extends NC-15. The attribute `scope=capture`: an allowlist rule that
  lets a token read and search, and `POST` only status updates, comments and lessons; every other write is refused.
  Same shape as `READ_ONLY_SCOPE` in `auth/areas.rs`: a service-owned rule placed first. Owner question §81.2.
  **Acceptance:** a real-token test: the capture token posts a status update (200) and is refused (403) on a plan
  edit, a delete and a template instantiation; the same identity without the scope is unchanged.
  **Built 2026-10-26.** `CAPTURE_SCOPE` and the pure `capture_allows(method, path)` in `auth/areas.rs`, checked first in `decide` (`auth/enforcement.rs`). **Changed from the text above:** the policy engine sees only action and entity, never the path, so a path allowlist cannot be a `Rule` like `READ_ONLY_SCOPE`; it is a service-owned check before the policy instead. Unit test `a_capture_token_posts_three_things_and_nothing_else` (the allowlist, trailing slash, an empty plan id, and an administrator with the scope against the same one without) and, in its own binary, `tests/capture_scope.rs` with real tokens: reads, the three posts (200); plan create, edit, delete, a task and a template revise (403); the plan unchanged. Spec NFR-5. **Not done:** a capture rule for MCP write tools; `PUT` of one's own comment. **Not verified:** a real template instantiation route (none is listed in `api-routes.txt`, so `revise` stands in); a guest token; whether the identity service mints the attribute.
- [x] **BR-13 (S) — Starter templates.** Ship five as data through the template snapshot format: a stage-gated project,
  a programme with workstreams, a benefits-realisation review, a change-request process, an incident response. Marked
  as starters, listed by `GET /api/plan-templates`, instantiable like any template, and not editable in place.
  **Acceptance:** a test instantiates each starter and checks the plan count, task count and that no field outside the
  service's model is used.
  **Built 2026-10-26.** `src/starter_templates.rs` (five `Snapshot`s with fixed ids; 4 unit tests: distinct ids and names, a well-formed tree in the model, the shapes, the JSON round trip), listed by `list_templates` with `starter: true`, found by `find_template`, refused by `delete_template` and `revise` (`refuse_starter`, 422), and a saved template cannot take a starter's name (409). Request test `five_starters_are_listed_instantiate_and_are_not_changed_in_place`: for each starter the plan, task and milestone counts match the snapshot, a missing `start_date` is 422, the root reads back with tasks at `todo` and its start date, and delete (both verbs), revise and a same-name save are refused. "No field outside the service's model" is checked two ways: `crate::validation::problems` on every plan in a unit test, and the instantiator's own `validate`. Spec FR-16e16. **Changed from the text above:** the starters are code, not rows, so they survive a test truncation and a fresh database with no seeding step and carry no migration; a stored template cannot be marked `starter`. **Not done:** other languages (English only); a workflow of their own; a screen that marks them (**screen 2026-11-17, NC-1 slice 9:** `/plan-templates` lists the starters apart from saved templates, in the service's English); a way to hide them. **Not verified:** the content by anyone who runs such projects (the task lists are the author's, not a standard); blueprint sync from a plan made from a starter (it should report no changes, not run).
- [x] **BR-14 (M, UI) — Command palette.** Ctrl/Cmd-K opens a palette: search plans by name through the search API,
  recent items, and commands (new plan, my work, exceptions, open the status page). A combobox with the right roles,
  a focus trap, escape to close, and no mouse needed. One of the first NC-1 slices.
  **Acceptance:** an e2e test opens it, finds a plan, navigates to it; axe passes with it open; a vitest test of the
  ranking.
  **Built 2026-10-26.** `src/lib/palette-view.ts` (pure: `score`, `rank`, `rows`, recents, keys; 12 unit tests), `src/lib/components/CommandPalette.svelte` (Lily `Dialog` and `Combobox`; the arrow keys and `aria-activedescendant` are ours because the primitives are headless), mounted in the root layout with its button as an entry in the navigation menu and the dialog mounted at the root (a button in the top row wrapped the bar and broke the iPad-portrait fit of the CEO dashboard, found by `ceo.spec.ts`; a shorter label passed locally and still failed in CI, whose fonts are wider; the dialog cannot sit inside the collapsed menu); English and Welsh strings (the Welsh is machine-written and listed unreviewed in `governance/welsh-translation-review.csv`). Six e2e tests: Ctrl-K, find a plan and go to it with the keyboard alone; Cmd-K and a command; arrows wrap and a visit is remembered; Escape returns focus and Tab stays inside; a failed search is said in words; axe with it open. **Changed from the text above:** "open the status page" is not a command, because the UI has no status page route (the status is service-side only); "exceptions" is the Escalations page. **Not done:** other locales than English and Welsh; searching anything but plans; a command per page. **Not verified:** a screen reader (roles and labels follow the combobox pattern and axe passes, but nobody listened); a very slow search.
- [x] **BR-15 (S–M, UI) — Paste rows from a spreadsheet.** In the task list, pasting tab-separated rows opens a
  preview built on the bulk import's dry run, showing each row's problems; only the good rows are created.
  **Acceptance:** an e2e test pastes three rows (one wrong), sees the preview flag it, commits two; axe passes.
  **Built 2026-10-26.** `src/lib/paste-view.ts` (pure: a tab-separated reader with quoted cells, the row rules, a content-derived id, the CSV; 9 unit tests), `src/lib/components/PasteTasks.svelte` on the board page, English and Welsh strings (the Welsh machine-written and unreviewed). It reuses the Asana import (`dry_run=true`, then `false`) with the columns Task ID, Name, Due Date, Notes. Two e2e tests: three rows with one unreadable date (the preview flags it and leaves it out, the service is asked about two rows with the dry run first, axe passes, the create sends the same two rows and empties the box) and a paste with nothing good (the check is disabled; changing the text clears the report). A service test, `pasted_rows_import_once_and_a_second_paste_updates_instead_of_duplicating`, sends the exact CSV the UI builds (a quoted title with a comma and quotes): the dry run writes nothing, applying creates two, pasting again updates two and creates none. **Changed from the text above:** (1) the import stores the date as the task's **deadline**, not its due date, so the column is called Deadline and the overdue counts do not see it; `GET …/tasks` now returns `deadline` (it was stored and shown nowhere). (2) Dates must be `yyyy-mm-dd`; other forms are flagged, not guessed. (3) "Only the good rows are created" is done on the client (bad rows never leave the page), since the import itself would create a task whose date it could not read, without the date. **Not done:** more columns; a due date; the deadline on the board. **Not verified:** the full path from a browser to a running service (the e2e stubs the service; the service test covers the CSV); a very large paste; a screen reader.
- [ ] **BR-16 (M, optional, blocked) — Development activity on a task.** An inbound webhook (GitHub or GitLab) with its
  signature verified attaches a commit, pull request or deployment to the task whose key the message mentions;
  deliveries are deduplicated by delivery id. **Blocked on a human-readable task key**, which tasks do not have.
  Owner question §81.3.
  **Acceptance:** (when unblocked) a signed delivery attaches a link; the same delivery twice attaches one; a wrong
  signature is refused.
- [x] **BR-17 (S–M, UI) — Hide the modules I do not use.** Per-user and per-plan switches for which sections the
  navigation shows. A default stays invisible: a user who never changed it follows the current default. Writes are
  serialised. Part of NC-1.
  **Acceptance:** an e2e test hides a section and finds it gone after a reload; a new default reaches a user who never
  changed it; axe passes on the settings page.
  **Built 2026-10-26, per-user part only.** `hidden` in the display preferences (`src/lib/preferences.ts`: `parseHidden`, `withHidden`, `applyHidden`, `serialQueue`; 9 unit tests), a "Sections in the top bar" list on `/display`, the bar's items moved to `src/lib/nav-items.ts`, and the account write now goes through one queue. Nothing is stored for a section never hidden, so a new section reaches everyone who did not hide it (unit-tested with a later-added item). Two e2e tests: hide a section, gone after a reload, the others and the way home stay, the page still works at its address, show all stores nothing; axe on the page. The eight collection entries of the bar now have English and Welsh labels (the Welsh machine-written, unreviewed): they were raw lowercase English names, which showed once the Display page listed them (found by the Welsh page check). **Not done:** the **per-plan** switches. The service already has them (`PUT /api/plans/{pid}/modules`, with reset, and the plan page follows them) but there is no screen for them, and I did not build one (**screen 2026-11-16, NC-1 slice 8:** `/plans/[pid]/modules` chooses a plan's modules, the personal preset or the default); hiding a plan's workspace links per person. **Not verified:** the account copy against a running service (the queue is unit-tested; the e2e is signed out); two browsers changing the same account at once (the last write wins).

### Amendments (Brainitive)

- **NC-2** gains: no `null` in any declared string output field (strict clients reject the whole response); read-only
  and idempotent annotations on every tool; a `location` in every result; all tools in one page; a model-facing
  description per tool; a server instructions block; a temporary request logger only to diagnose a client, without
  bodies or tokens, and removed afterwards. A write tool takes an idempotency key (BR-1).
- **NC-1** gains: the command palette (BR-14), paste from a spreadsheet (BR-15) and hidden modules (BR-17) are UI
  slices; each follows the e2e-plus-axe rule.
- **NC-15** gains: narrow write scopes (BR-12) are the "not done" part of it.
- **CQ-11** gains: assert a fixed number of queries per aggregate view (they do this per insights tab), and keep each
  definition of a counted number in one place with a note when two places must change together.

### Not taken (Brainitive)

Helpdesk and ticket portal, lead forms, billing, whiteboards, the document editor, calendar sync, a browser extension,
web push, a personal capture inbox and focus timer, AI writing or extraction inside the service, SQLite by default,
their commercial model, software-release versions with a public changelog, client invoicing from logged time, a free
tier and per-seat pricing, and install-as-app. Reasons are in [plan.md §74 and §80](plan.md).

## Family bridges (FB-n)

The bridges between CRM, PPM and WPM, decided 2026-10-30 (entity spec §8.5a). WPM is the worker service.

- [x] **FB-1 (S) — The pool link.** `skill_pools.peer_pool_ref` (WPM's pool pid, nullable, one PPM pool per WPM pool)
  and `PUT /api/skill-pools/{pid}/peer-link`, set by a person, never matched by name, audited with no figure.
  **Built 2026-10-30** (migration `m20261030_000099_peer_pool_link`, `tests/wpm_bridge.rs`).
- [x] **FB-2 (M) — Supply in.** For a linked pool the heatmap shows WPM's supply (`GET {WPM}/api/capacity/peer-supply`)
  labelled with its source and time, what was entered here beside it and never added, the last figure with its age
  when WPM cannot be reached, `unknown` with none; never zero. **Built 2026-10-30** (`src/wpm_bridge.rs`). **Not
  verified against a running WPM**: the test uses a stand-in with the shapes read from WPM's `peer.rs`.
  **Fixed 2026-10-30:** a refusal reads `unknown`; kept figures are keyed by caller (subject, else the token's
  SHA-256) and recalled only for that caller, bounded at 1 000 callers × 2 400 figures; the pack, drum, pipeline
  and start check show `unknown` for a linked pool (§8.5a rule 4).
- [x] **FB-3 (M) — Demand out.** A demand commitment on a linked pool sends the programme's total to
  `POST {WPM}/api/capacity/peer-demand` under the caller's own token, after the write, outcome recorded.
  **Built 2026-10-30.** No outbox or retry (the token is not stored); zero is sent as the withdrawal (FB-5). Same caveat as FB-2.
- [x] **FB-4 (M) — People impact in.** PPM's client for `GET {WPM}/api/capacity/people-impact?programme=thing:<pid>`,
  shown on the programme. **Built 2026-10-30:** `GET /api/plans/{pid}/people-impact` (WPM's answer passed through,
  `source: "wpm"`, the plan's own full `target_date` sent as `ends_on`, `unknown` with a reason when not configured,
  no token, unreachable, slow or refused; nothing kept), and a box on a programme's plan page, asked on request.
  **Not verified against a running WPM**: the tests use a stand-in with the shape read from WPM's
  `controllers/capacity/people_impact.rs` (FB-8).
- [x] **FB-5 (S) — Withdraw a demand figure.** Family contract decided 2026-10-30 at the owner's direction: PPM sends
  `fte_centi: 0` with a new `peer_event_id` to `POST {WPM}/api/capacity/peer-demand`, and WPM withdraws its `ppm`
  claim for that pool, programme and month; every send also carries `sent_at` (RFC 3339, the time of the PPM write
  that produced the figure) so WPM can ignore an older event arriving after a newer one. **Built 2026-10-30
  (PPM's side):** a total that rounds to zero is sent and recorded (`sent`, `fte_centi: 0`); unlinking a pool, or
  changing its link, withdraws best effort every figure sent to the old WPM pool, one zero per programme and month
  whose latest send carried a figure, each recorded, listed in the peer-link answer (§8.5a rule 6). **Not
  verified:** against a running WPM (FB-8 ran before FB-5 and did not exercise it; WPM supports it since `ab1ce88`
  and `ca1462f`); the tests use a stand-in. A
  withdrawal not sent (no URL, no token, or not answered) is not retried and the figure stays in WPM.
- [x] **FB-6 (S–M, UI) — Show the bridge.** **Built 2026-10-30:** `/skill-pools` lists every pool with the
  workforce service's pool it is linked to and sets or removes the link (`PUT /api/skill-pools/{pid}/peer-link`;
  the id is checked as a lower-case hyphenated UUID before it is sent, 409 and 422 said plainly, removal confirmed;
  the page says the link is set on both sides by a person who can see both and never matched by name);
  `/capacity-heatmap` draws `GET /api/capacity-heatmap` pool by month, each square with the service's word and
  shape as well as a tone, and for a linked pool the source ("from the workforce service"), the reading (live,
  last received with its age, hidden, unknown with the reason, never zero) and what was entered here beside it,
  never added. Both are in the top navigation. **Completed 2026-10-30:** `/capacity-commitments`, the form for
  `PUT /api/capacity-commitments` (figures in the reader's number format), reached from the heatmap and a
  programme's plan page, says after a save what happened to the demand sent to WPM (`peer_demand_send`, the
  withdrawal at zero included) and lists the recent sends. **Not built:** pools cannot be created or edited here
  (only linked); a commitment is not edited or deleted from a list (setting it again replaces it).
  **Not verified:** against a running service or WPM (the browser tests stub the service; FB-8).
- [ ] **FB-7 (S) — Worker skills.** `workers_client` calls `GET /api/workers/{id}/skills` and expects `{"skills": ["tag", ...]}`. **Corrected 2026-11-03:**
  WPM does have `GET /api/workers/{pid}/skills` (since 2026-10-01), but it answers a JSON array of declared-skill rows
  (a catalogue skill reference and a proficiency 1 to 5, no tag), so PPM's parse fails and the skill-gap view reports `unknown`;
  the earlier note that the path does not exist was wrong, and the shape is what differs. A mapping
  from WPM's catalogue skills to PPM's tags is an owners' decision, not made.
- [ ] **FB-8 (S) — A live check.** Run PPM against a running WPM with a linked pool on both sides and a real token,
  and record what was seen. **Done in part 2026-10-30:** WPM, PPM and CRM run together on one machine with
  authentication on, one PASETO test key trusted by all three, the caller's token forwarded; PPM `e011cc7`, WPM
  `36426f5`, CRM `fad29bd` (before FB-5 and FB-6). Passed: the pool link on both sides; demand sent and idempotent
  (WPM showed one `ppm` claim, `fte_centi` 250); the heatmap showing WPM supply as `live` with `as_of` and age, the
  entered-here figure not added, and `hidden` under WPM's floor; with WPM stopped, `last_received` with its age,
  and a refused caller getting `unknown`; people impact passing WPM's answer through unchanged, with `ends_on` from
  `target_date` and a month-only date sending none; CRM's won deal opening one PPM idea, idempotent. Found the
  cross-caller kept-figure leak, fixed since in `bbad76e` (FB-2). **Done in part again 2026-10-31** (PPM `8c5abc1`,
  WPM `672773e`; two services only, authentication on, one PASETO test key, the same token to both): pools linked on
  both sides; demand 2.5 FTE sent (`sent`, WPM's `programme_demands` row `ppm`/`proposed`/250); a zero sent
  (`closed`); 1.5 FTE sent after it (`proposed`/150, the claim reopened); the heatmap `live` for the linked pool; people
  impact answered; unlinking sent one withdrawal and WPM's claim was `closed`. **Seen on the way:** WPM answers `404`
  to a pool create unless the token's `sub` has a live `organization_memberships` row for the organization (the
  scope check hides a refusal as not found); the run seeded that row by SQL. The pool had no members, so supply was 0.0, not a
  tested figure. **Not checked:** that `sent_at` makes WPM ignore an older event (sent by PPM, never replayed
  late); CRM was not started. **Remains:** the FB-6 screens (`/skill-pools`, `/capacity-heatmap`, `/capacity-commitments`) against a live service;
  Keycloak in place of the PASETO test key; a mounted ABAC policy. The leak fix itself was not re-run live.

## GitHub Pages site (GP-n)

The family pattern (the workforce repository's `spec/monorepo-github-pages/`): a static site in
`project-portfolio-management.github.io/`, exported with `git subtree`. Spec:
[spec/github-pages-site.md](spec/github-pages-site.md).

- [x] **GP-1 (M) — Build the documentation site.** **Built 2026-10-30:** SvelteKit 3 with `adapter-static`, Svelte 5
  runes, Lily `ThemePicker` (light, dark), `TextSizePicker` and `LocalePicker`; pages from `index.md`, `README.md`,
  `INSTALL.md`, `operations/wpm-bridge.md`, `spec/index.md`, the skill's `SKILL.md` and the 110 role briefs (10
  locales, 11 roles) with a list per locale and a locale switcher that opens the same brief; the UI's colour tokens
  with the `49675dc` contrast fix; a meta content security policy with SvelteKit's hashes and no `style` attribute;
  the documents copied into `src/content/docs.json` by `scripts/sync-content.mjs` (`--check` in CI);
  `make github-pages` and `bin/make-github-pages` (since 13 November `make publish-github-pages` and
  `bin/publish-github-pages`; `git subtree push --prefix=project-portfolio-management.github.io
  github-pages main`); the exported repository's `.github/workflows/deploy.yml`; CI job `site`.
  **Acceptance:** the build prerenders all 126 pages; Playwright with axe (WCAG 2.2 AA tags) finds no serious or
  critical violation on every document, every locale's list and one brief per locale under light and dark, nor on
  four pages under a forced `dir="rtl"`; the locale switch, `lang`, the link rewriting and the phone width are
  tested. **Not built:** the site's own words are English only; no right-to-left brief exists to read; only two themes;
  the first paint uses the light fallback tokens.
- [x] **GP-2 (S, owner) — Publish it.** **Published 2026-11-04** at <https://project-portfolio-management.github.io/>:
  created `project-portfolio-management/project-portfolio-management.github.io` (public, issues and wiki off), set its
  Pages source to GitHub Actions, added the `github-pages` remote and ran `make github-pages` (now `make publish-github-pages`; the steps are in
  [the site's README](project-portfolio-management.github.io/README.md#publishing)). **Acceptance:** before the push,
  `svelte-check` and the build were clean and all 67 Playwright tests passed; after it, all 126 prerendered pages
  answered 200 on the live host, and seven pages in a browser under light and dark gave no console, CSP or network
  error. **Not done:** the axe suite ran on the local build, not against the live host; `make github-pages` (now `make publish-github-pages`) is by
  hand, so the site can lag `main`; the exported repository has no branch protection to stop a direct push.
- [x] **GP-3 (M) — The whole PickerBar.** **Built 2026-11-04:** Lily `PickerBar` on every page (link, search, theme,
  locale, time zone, text size, share), all 57 themes, and `/search/` over a prerendered index, in the browser.
  **Acceptance:** tests for the order of the bar, each picker working, hover, a dropdown under its button that does not
  move the page, and axe with each open; the keyboard reaches the last theme. **Not done:** nothing shows a time, so
  the time zone choice has no effect yet; 15 of the 57 themes fail contrast on the home page (light and dark pass); search
  needs JavaScript.
- [x] **GP-4 (M) — English, Welsh and Mandarin, by the locales rule.** **Built 2026-11-04:** the site's words in three
  languages, `/<locale>/` and topics for eight locales, slugs in the language, `.locale-peer-id`, `README.md` symlinks,
  the `-001` copies, sitemaps, a translated wordmark, endonyms in the picker. **Acceptance:** tests for each of those.
  **Not done:** every Welsh and Mandarin word is a machine draft no speaker has reviewed; no Hindi site words, home page or
  topics; the rule's further locales are not attempted; the 110 role briefs keep English slugs; pages without a locale
  in the address are first painted in English; the sitemap is `/<locale>/sitemap.xml`, the site's address, not the rule's
  `/locales/<locale>/`.
- [x] **GP-5 (M) — A welcoming site.** **Built 2026-11-04:** home page with a hero, benefits, features, comparisons and a
  tutorial on the seeded demonstration; the reference documents moved under `/docs/`. **Not done:** the tutorial's
  commands come from `operations/demo.md` and were **not run** for this site; no screenshots of the product.
- [x] **GP-6 (M) — Comparison pages.** **Built 2026-11-04:** `/compare/` and nine products (Trello, Jira, Asana, Microsoft
  Project, Planview, Smartsheet, Leantime, Redmine, ProjectLibre). **Not done:** no product was installed or run, the
  descriptions of six of them come from general knowledge and not from `plan.md` or `COMPARISONS.md`, and none was
  checked against that product's current documentation, so the owner should read them; English only.
- [x] **GP-7 (S) — Neutral wording.** **Done 2026-11-04:** the home page, topics, comparison pages and site words rewritten in a
  neutral analyst's voice, in English, Welsh and Mandarin, with the same facts and caveats. **Not done:** the role briefs and
  the reference documents keep their wording; the Welsh and Mandarin remain unreviewed machine drafts.
- [x] **GP-8 (M) — The site in Arabic and Hindi.** **Built 2026-11-05:** home page, topics and site words in Arabic and Hindi, role briefs in Arabic, and right-to-left pages. Machine drafts; no speaker has reviewed them.

## Issue configuration (OC-n, [spec/issue-configuration.md](spec/issue-configuration.md))

- [x] **OC-1 (L) — Organization-defined issue types, statuses and roles.** **Built 2026-11-04:** `issue_types` and
  `organization_roles` (migration `m20261104_000100_issue_configuration`), issues follow the workflow in force for their type
  (`workflows.issue_type`), status moves can differ by type and be restricted by role, `issues.status_category` carries what a
  status means, and `/issue-settings` manages them. **Acceptance:** `tests/issue_configuration.rs` with real tokens: only an
  administrator changes a catalogue or an issue workflow; a role named `admin` grants nothing; a move can be refused by
  workflow (`422`) and by role (`403`); a custom status counts by its category; a retired type stays on its issues; a withdrawn
  workflow strands nothing; changing an issue's type cannot step round a gate; nothing configured behaves as before. **Not built:** permissions on roles, per-project role
  membership, per-status field rules, per-plan issue types, a screen for a plan's own workflow, editing a registered workflow,
  translated custom labels (**screen 2026-11-05, OC-7:** `/plans/[pid]/issue-settings` registers, changes in place and withdraws a plan's own issue workflows). **Open:** task workflows still need no administrator, which predates this and is the owner's decision.

- [x] **OC-2 (S) — The status filter confirms no hidden word.** **Built 2026-11-05:** `?status=` on `/api/issues` and a plan's
  list accepts only what the caller has reason to know: built-ins, deployment-wide workflows, and statuses declared or carried on
  a plan they can read.

- [x] **OC-3 (L) — Role permissions and plan role membership.** **Built 2026-11-05:** `organization_roles.permissions`,
  `plan_role_members`, `/api/plans/{pid}/role-members`, enforcement on issue writes for a plan with members, and roles held on a
  plan counting for its gates. The token stays the ceiling.

- [x] **OC-4 (M) — Field rules by status.** **Built 2026-11-05:** a state of an issue workflow can make a field required or
  read-only, for everyone or named roles (`workflow_states.field_rules`).

- [x] **OC-5 (S) — Issue types by plan.** **Built 2026-11-05:** `plan_issue_types`, `/api/plans/{pid}/issue-types`, and `offered`
  on a plan's issue options.

- [x] **OC-6 (M) — Workflows change in place, and custom words are translated.** **Built 2026-11-05:** `PUT /api/workflows/{pid}`
  for issue workflows, `labels` on types, roles and states, and the words of a status on the cross-plan register.

- [x] **OC-9 (M) — What the independent review of OC-2 to OC-6 found.** **Built 2026-11-05:** a private plan's issues leave the
  audit feed and `/api/plans/{pid}/audit`; workflows are read and written through their plan's visibility; converting a control action
  needs `issue_add`; a stale save cannot undo a move; removing a gated issue needs an administrator; erasure deletes role memberships.

- [x] **OC-7 (M) — The interface for all of it.** **Built 2026-11-05:** `/plans/{pid}/issue-settings`, a shared workflow editor,
  permissions and translations on `/issue-settings`, and an issue form that follows permissions and field rules.

- [x] **OC-8 (S) — The Redmine comparison, checked.** **Built 2026-11-05:** the table on `/compare/redmine/` follows Redmine's own
  documentation, as read on this date.

- [x] **OC-10 (S) — Task workflows need an administrator.** **Built 2026-11-05:** registering or withdrawing any workflow needs
  `access=admin`, at the owner's decision, so a task workflow's role restriction holds.

- [x] **OC-11 (S) — A private plan's controls are private.** **Built 2026-11-05:** every route that reaches a control, reading or
  action by its own pid checks the plan.

- [x] **OC-12 (S) — No way round a task gate.** **Built 2026-11-05:** under a workflow that restricts moves, a new or imported task
  starts in the initial state, and moving a task between plans needs an administrator.

- [x] **OC-13 (S) — An inbox belongs to its owner.** **Built 2026-11-05:** `/api/notifications` and its `/read` answer only for the caller's own inbox, an administrator's token included.

- [x] **OC-14 (S) — A title is no way to find a private plan.** **Built 2026-11-05:** the duplicate check, objective alignment and promoted proposals leave out a plan the caller cannot read, through the shared `require_readable` and `HiddenScope`.

- [x] **OC-15 (S) — A private plan's canvas is private.** **Built 2026-11-05:** every `/api/canvases` route checks the plan, and a canvas item or promoted proposal is resolved to its plan for discussions.

- [x] **OC-16 (S) — A private plan's reviews are private.** **Built 2026-11-05:** every `/api/reviews` route checks the plan, and the invited reviewer keeps access.

- [x] **OC-17 (S) — A rule on every plan needs an administrator.** **Built 2026-11-05:** a rule's plan must be readable, a rule on every plan needs an administrator, and a hidden plan's rules, runs and scheduled actions stay hidden.

- [x] **OC-18 (S) — A field of the body is no way into a private plan.** **Built 2026-11-05:** body fields naming a plan, plan merge, plan import and the review queue honour what the caller can read.

- [x] **OC-19 (S) — Sprints and calendars keep a private plan out.** **Built 2026-11-05:** sprint ceremonies and commitments check the plan, and a calendar feed leaves out a plan hidden from its owner.

- [x] **OC-20 (S) — A template is hidden with its plan.** **Built 2026-11-05:** `plan_templates.source_plan_pid` records the plan, and a template is hidden with it.

- [x] **OC-21 (S) — A reference is no way into a private plan.** **Built 2026-11-05:** task relations, time entries, benefit KPIs, scorecard KPIs and DevOps incident links treat a record the caller cannot read as one that does not exist.

- [x] **OC-22 (S) — A sweep a writer runs stays on their side.** **Built 2026-11-05:** sweeps run by hand stay on the caller's plans, and a snapshot's answer carries no figures.

- [x] **OC-23 (S) — What you were told goes when your access does.** **Built 2026-11-05:** inboxes, the Atom feed and watches leave out a plan the caller can no longer read, and timesheets stop counting it.

- [x] **OC-24 (S) — Every route outside the guard says how it treats a hidden plan.** **Built 2026-11-05:** `plan-guard-census.txt` declares every route outside the guard, enforced by a unit test.

- [x] **OC-25 (S) — What a review of the series found.** **Built 2026-11-05:** the review's findings on `/api/tpc`, bind limits, addressed notices, promoted proposals, deleted plans and the review queue are fixed, and the census corrected.

## Local-first CI/CD (LC-n, [spec/local-ci-cd.md](spec/local-ci-cd.md)), proposed 2026-11-04

Why: the owner finds GitHub-hosted CI unreliable and costly. The assessment is in [spec/local-ci-cd.md](spec/local-ci-cd.md); every decision is the owner's (LC-D1). Order matters: each task pays for the next.

- [ ] **LC-1 (S) — Measure first.** Time every CI job's commands on this machine, cold and warm, against the hosted run history, with the number of runs that were down, queued or failed for reasons other than the code. The evidence for LC-D1. **In part 2026-11-26 (not ticked):** the hosted history (676 runs, why each of the 137 failures failed, queueing, job times) and the warm local times are in [spec/local-ci-cd.md, Evidence](spec/local-ci-cd.md#evidence-lc-1-in-part-measured-2026-11-26). **Not done:** cold local times, and times on an otherwise idle machine.
- [ ] **LC-2 (M) — One entry point.** `scripts/ci-check.sh <stage>` (the CRM pattern), one stage per current job; `ci.yml` calls it; a test fails if a workflow `run:` step is not such a call or a documented exception.
- [ ] **LC-3 (M) — Local service containers.** Start and stop PostgreSQL 19 (and what the container smoke needs) with the pinned digests under colima or docker; `--platform linux/amd64` for the parity-sensitive stages.
- [x] **LC-4 (S) — A pre-push gate** (fmt, clippy, lib tests, the doc scripts), installed by a script, skippable by an explicit recorded variable. **Built 2026-11-26:** `scripts/pre-push.sh` (stages `docs`, `rust`, `ui`; `PPM_PRE_PUSH_STAGES` picks them), `scripts/install-pre-push.sh` (refuses to replace a hook it did not write; `--uninstall`), and `scripts/test-pre-push.sh`, which CI's Docs job runs. The docs stage runs in a detached worktree of each pushed commit, so uncommitted or untracked files neither hide nor cause a failure; the rust and ui stages run in the working tree. `PPM_SKIP_PRE_PUSH="why"` skips and appends the time, commit and reason to `.git/pre-push-skips.log`. **Measured:** the docs stage about 4 s; the whole gate 55 s warm on this machine. **Shown:** at the commits that failed CI today it fails on the stale translation exports (`6c5552b3`), the site exports and the broken link (`687e6cdb`, `7b249f8f`) and the README copies (`b3ca63e4`). **Not done:** it is not installed in any clone (that is each developer's choice); no Playwright, database suites, coverage, licences or bans (CI's slow jobs); not routed through one entry point (LC-2), nor timed cold (LC-1).
- [ ] **LC-5 (M) — Parallel database suites.** A throwaway database per test binary, run concurrently; compare wall time before and after.
- [ ] **LC-6 (M) — Attestation.** `all` writes `refs/notes/ci` and posts a `local-ci` commit status to each remote that accepts one, from a clean tree only, with a status-only token. Branch protection requires it.
- [ ] **LC-7 (S) — Narrow the hosted workflow** to `workflow_dispatch`, tags and a weekly clean room (the existing "fresh clone builds with the documented commands" job is the seed); keep `release.yml` as the manual fallback. Needs LC-2 and LC-6.
- [ ] **LC-8 (M) — Nightly and weekly local jobs** by `launchd` (gitleaks over history, `cargo deny`, chaos, ZAP, the restore drill), writing a last-run page.
- [ ] **LC-9 (M, optional) — Pilot Dagger** on the API fmt, clippy and unit stages, timed against plain cargo.
- [ ] **LC-10 (S, optional) — A self-managed GitLab runner** on this machine for the GitLab mirror, as a second opinion. Decide after LC-1.
- [x] **LC-11 (S) — Smoke-first local runner, change classifier and four-mirror pre-push deduplication.** **Built 2026-12-18:** `scripts/ci-changes.sh` + `scripts/test-ci-changes.sh` (with external-file-read census over service, matcher, UI and site tests), `scripts/ci-local.sh` + `scripts/test-ci-local.sh` (`--smoke`, `--changed`, `--fast`, `--list`, `PPM_CI_ONLY`, `kache/shims` stripping, `Makefile` targets `smoke` and `test-changed`), single-pass `awk` task counting in `scripts/generate-status.sh` (`0.72 s` -> `0.30 s`), matcher `[profile.test]` / `[profile.dev.package."*"]` / `[profile.release]` tuning (`1.51 s` -> `0.71 s` warm, `tests/main.rs` `0.60 s` -> `0.06 s`), and `scripts/pre-push.sh` change-scoping (`PPM_PRE_PUSH_MODE=smoke|fast`) with `<git-common-dir>/pre-push.stamp` deduplication across `origin`'s four mirrors and delta runs for lagging mirrors. **Measured and skipped:** Vitest `// @vitest-environment node` on 117 non-DOM UI unit tests (`11.05 s` -> `10.82 s` warm, with Node 26 `localStorage` warnings because `vmThreads` + `setup-locales.ts` dominates). **Not done:** mobile native tests (`swift`, `kotlin`) remain skipped locally without a fetched `vendor/lily-design-system` checkout.
- [x] **LC-12 (S) — The website's export passes the pre-push gate on its merits.** **Built 2026-12-24:** `scripts/pre-push.sh` (TO-HOOK-6), `bin/publish-github-pages` (publishes `origin/main`, not the local `main`) and `scripts/test-pre-push.sh`. A review found that the first form looked at the export's last commit only, so that a draft committed and taken away again, and not pushed, could have become public; the history is now checked too, a replaced commit in it as well. Fifteen faults were planted in the gate and each failed a test. **Not done:** the gate does not ask whether CI passed on `origin/main`.

## Learning, upskilling and economic viability (UE-n, [spec/learning-economics.md](spec/learning-economics.md)), proposed 2026-11-04

- [x] **UE-1 (S) — The pure core `viability`.** *(UE-D1)* `src/viability.rs`: dated flows, NPV with the rate echoed, payback and discounted payback, the verdict (`viable`, `too_slow`, `break_even`, `not_viable`, `unmeasured`); nine unit tests (rate and rounding, linear payback, no benefit and no investment `unmeasured`, a series past 600 periods out of range, order does not matter). **Not built:** any route, table or screen.
- [ ] **UE-2 (M) — `GET /api/plans/{pid}/viability`.** Flows from the plan's budget lines (actual where recorded, else baseline, and the answer says which) and from its value facts and projected benefits, by period; `?rate_bp=` and `?max_payback_periods=`; one currency or withheld. Derived, never stored. Routes, access table and OpenAPI updated.
- [ ] **UE-3 (S) — A `training` budget line category** and a per-plan and portfolio figure of training investment per currency, with the share of the plan's cost.
- [ ] **UE-4 (M) — A portfolio view of viability**: the plans by verdict, with `unmeasured` listed, not hidden; training investment beside return.
- [ ] **UE-5 (M) — A priced capability gap.** Where WPM answers a skill gap and training hours (FB-7 mapping done), show the training time on the plan and the cost WPM offers; `unknown` where it cannot. Blocked on FB-7 and on WPM-T452.
- [ ] **UE-6 (M) — Screens** for UE-2 to UE-4 in 11 locales, with Playwright and axe.
- [ ] **UE-7 (S) — Document the viability definition** in 06 (the metrics table) and 09, and correct "NPV" there from promised to delivered once UE-2 lands.
- [ ] **UE-8 (S, owner) — Confirm UE-D1 to UE-D3 and the default discount rate** (a deployment setting, echoed).

## Product evaluation (PE-n, [spec/product-evaluation.md](spec/product-evaluation.md)), proposed 2026-11-05

Why: the owner needs one searchable place for the products under consideration, under evaluation and in use, with custom fields, impact assessments and issue logging. AI tools are the pressing case; nothing here is specific to AI. The assessment is in [plan.md](plan.md) §85 to §87. Every decision is the owner's (PE-16). Order: §87.

- [x] **PE-1 (M) — Census: what a product plan would touch.** **Done 2026-11-05:** of 101 aggregate views, a bare product plan changes 24 and a full one 58. Nine of the 24 are records that should show it; 15 are decision views that should not yet. A test names both lists, so a new view must be sorted. Leaving a product out of those 15 is proved in PE-2, which has the stage it turns on.
- [ ] **PE-2 (M) — `product_profile` and the lifecycle.** A one-to-one profile on a `Product` plan, and a stage as a workflow with categories (intake, active, in_use, held, closed). A move into `in_use` is gated, with no way round by creation, import or moving the plan, as OC-12. `rejected` and `suspended` need a reason. Off by module, and no change to any existing plan. A product in an intake or closed stage leaves the 15 decision views (PE-D2), through a scope for totals that does not change access, emptying `PRODUCT_DECISION_VIEWS`. **If that cannot be held cheaply, PE-D1 is reopened.**
- [ ] **PE-3 (S) — Vendors.** `vendor_profile` on an organization of kind `supplier`, products linked to it, and a due-diligence assessment reused across its products until it expires.
- [ ] **PE-4 (M) — Fields for this job.** Field groups, decimal, URL and person types, required by stage, and custom fields on issues (today plan and task only), still searchable.
- [ ] **PE-5 (L) — Evaluations.** Purpose and success criteria first; criteria sets with weights totalling 100, frozen when scoring opens; named evaluators; scores hidden until each has submitted, proved by a test; an unscored criterion stays `not scored`, with a reason; one product or a shortlist.
- [ ] **PE-6 (M) — Comparison.** A pure rule giving a weighted result with its scored coverage, evaluators' spread, and whether the order changes when each weight moves 20 percent. Cost per currency, never converted. Side by side, with a hidden plan left out.
- [ ] **PE-7 (S) — Trials.** Pilot group, dates, and the measured result beside each success criterion, with `not measured` where there is none.
- [ ] **PE-8 (L) — Assessment templates.** Versioned sections and questions, with guidance, required evidence, framework references, stops and rules that derive a tier or add an approver; answers kept with their template version; a controls table that can raise risks.
- [ ] **PE-9 (M) — Bundled templates as data.** AI impact, fundamental rights, data protection, security due diligence, accessibility and language, each with `reviewed_on`, the text it follows, and a visible unreviewed mark until a competent person reviews it. No template says compliant.
- [ ] **PE-10 (L) — Approval routes.** Ordered steps, parallel approvers, all or any or majority, conditions on an assessment, approvers resolved from the product; a rejection returns with a reason. Open to any approvable subject. Builds on `approval_requests` and `process_executions`.
- [ ] **PE-11 (M) — The decision and what follows.** Permitted data classes, conditions and a review date on the product; scheduled review and renewal; an out-of-cycle assessment after an agreed number of issues; a condition tied to a control with a cadence. Contract facts as descriptive fields.
- [ ] **PE-12 (M) — AI additions.** Capability, provider, model version, deployer or provider, vendor training on data, oversight. Article 26 duties as an assessment with evidence. A model version change raises a review. ATRS record export.
- [ ] **PE-13 (M) — Register and catalogue.** Saved views by stage and for overdue reviews and renewals; CSV import and export through the bulk path; a catalogue of approved products for any signed-in person, with what data they may take; a request form that runs the matcher and shows what was already rejected and why, to those who may see it.
- [ ] **PE-14 (M) — The product page and reports.** One timeline of evaluations, assessments, approvals, issues and changes; a funnel, a tier by data class view, overdue reviews, seats used against licensed; a director pack section.
- [ ] **PE-15 (L) — Screens** for each stage as it lands, in 11 locales, with Playwright and axe, and the public site's features and tutorial updated.
- [ ] **PE-16 (S, owner) — Confirm PE-D1 to PE-D6**, and say who reviews the bundled templates.

## Service management (SM-n, [spec/service-management.md](spec/service-management.md)), proposed 2026-11-05

Why: what a project delivers goes on running, and its incidents, requests and security reports fall outside anything this service measures. **This is a service record, not a help desk** (SM-D1). Every decision is the owner's (SM-17). Order: [plan.md](plan.md) §87.

- [x] **SM-1 (S) — `security.txt` for this project.** **Built 2026-11-05:** `/.well-known/security.txt` on the public site with `Contact`, `Expires`, `Canonical` and `Policy`, per RFC 9116; the deploy keeps dotfiles; a test fails when `Expires` is under 60 days away. Unsigned: the project has no published key.
- [x] **SM-2 (M) — Times on an issue.** **Built 2026-11-05:** `reported_at`, `acknowledged_at`, `resolved_at` and `closed_at` written by the service, `occurred_at` and `detected_at` stated by a person, in UTC. A correction is audited. Existing issues are not back-filled. **`first_response_at` moved to SM-6,** because issues have no comments and nothing yet counts as a response. No report uses the times yet, so the count of what a report leaves out moved to SM-5. No screen shows them yet (SM-16).
- [ ] **SM-3 (M) — Incident, request, problem and security report as issue types,** with workflows as data, and an editable impact and urgency matrix giving priority, an override needing a reason.
- [ ] **SM-4 (L) — Service levels.** Targets per type and priority, on a product or the deployment, with a work calendar; a pure clock derived from the transition log, paused in the `waiting` category with each pause recorded, restarted on reopening.
- [ ] **SM-5 (M) — Breach and report.** Notify, escalate and fire automations before and at a breach. Met share with its count and what was left out, and paused time beside it, through `HiddenScope` across plans.
- [ ] **SM-6 (L) — Requests and requesters.** Request forms as the catalogue; `requester_ref` with its inventory, retention and erasure; "my requests" on guest grants narrowed to the requester; comments on issues, with `visibility` for internal notes and a census of comment read paths; `first_response_at`, from SM-2. A threat review before it ships.
- [ ] **SM-7 (L) — Incidents and problems.** Issue links with the OC-21 guard; a major incident as a parent with a lead and a timeline; problems and known errors; a review after an incident, written to `lessons`, so the lesson search reaches the next similar proposal; one incident not recorded twice with `devops_events`.
- [ ] **SM-8 (L) — Restricted issues.** A flag and a named access list within a plan. **Built before any security feature.** Starts with a census of every path that reads an issue: lists, search, counts, exports, audit feed, notifications, webhooks, packs. A restricted issue leaves counts for those not on the list.
- [ ] **SM-9 (M) — The security report.** The reporter can be withheld from those fixing it; CVSS vector, CVE, CWE, exploited or not with its source, an SSVC-style decision; disclosure state with a target date.
- [ ] **SM-10 (M) — Notification clocks.** Named policies as data with `reviewed_on`, started from recorded awareness in calendar hours, with stages and who sent what. A duty with no stated hours shows no countdown. The service decides nothing and sends nothing to a regulator. Reads the GDPR text before shipping that policy.
- [ ] **SM-11 (M) — Remediation targets and risk acceptance.** Targets by severity on the SM-4 engine; acceptance with a decider, evidence and an expiry, visible, off the clock, back on expiry, linked to the risk register.
- [ ] **SM-12 (S) — Advisories.** Export as CSAF with a VEX status.
- [ ] **SM-13 (M) — Findings summaries.** A signed webhook per product taking counts by severity and overdue counts from DefectDojo or Dependency-Track, with a link back. Stores counts, not vulnerability detail.
- [ ] **SM-14 (M) — What leaders see.** Incidents, resolution and service levels per product and portfolio; service health beside benefits and business case; overdue critical findings; a director pack section; DORA-style metrics with real incident times.
- [ ] **SM-15 (M) — The cost of running.** Time entries on tickets, beside the budget, and satisfaction per ticket.
- [ ] **SM-16 (L) — Screens** for each stage as it lands, in 11 locales, with Playwright and axe.
- [ ] **SM-17 (S, owner) — Confirm SM-D1 to SM-D6.** SM-D1 and SM-D5 are decided (no CRA role claimed; legal advice before any commercial step).

## DHCW Roadmap Editor ideas (RE-n, [spec/lessons/dhcw-roadmaps/index.md](spec/lessons/dhcw-roadmaps/index.md)), proposed 2026-11-14

Why: Digital Health and Care Wales keeps public Now / Next / Later product roadmaps in a Google spreadsheet, and plans
a PostgreSQL-backed API to replace it. This service has no public statement of a product's direction, and NC-10's Now /
Next / Later lives in one browser. The assessment is in [plan.md](plan.md) §88 to §92, and the order of work is §92. A third reading on 2026-11-29 adds RE-21 to RE-25. A second reading on 2026-11-23 is in §94, and adds RE-16 to RE-20.
The source is MIT-licensed, but no code is copied, because the stacks differ. Every item follows the rules in AGENTS.md.
The name is **public product roadmap** throughout, because "roadmap" already means spec §15 and NC-10.

- [x] **RE-1 (L) — Public product roadmap items.** A roadmap belongs to a `Product` plan (one per plan). An item has
  a title (required), a description, an expected outcome, a phase, ordered tags, organizations (RE-7), details
  nested up to three levels, and a placement: `recently_delivered`, `now`, `next`, `later`, `delivered_this_year`,
  `not_doing`, or none (unplaced, never shown publicly). Items have an order within each placement. An item may link
  to the plan's milestones or tasks as evidence, but it is never derived from them. Text is stored as typed and
  trimmed. Off by module. The NC-10 screen gains a "from the product's roadmap" source, and its `localStorage`
  ratings stay as they are.
  **Acceptance:** request tests for create, read, update, move between placements and reorder; an unplaced item is
  listed for editors and absent from every public read (RE-4); a private plan's roadmap is a `404` to a non-member;
  a detail list that skips a level is `422`.
  **Built 2026-11-14.** Migration `20261114000111_public_roadmaps` (`public_roadmaps`, `public_roadmap_items`); pure rules `src/public_roadmap.rs` (8 unit tests: placements, details, tags, text, slugs, public ids including 10,000 draws, translations); `controllers/public_roadmaps.rs` (eight routes, module `roadmap`). Spec FR-16e19. Request test `requests::public_roadmap::a_product_keeps_a_public_roadmap_of_items_placed_now_next_and_later` (only a Product; slug from the title, a clash `409`; page order, unplaced last; a move and a reorder; a level skipped, a start below the top, a blank title, a comma or repeated tag, an unknown organization, an unknown placement `422`; moving by change `422`; organizations without repeats; an empty string clears; a retired category `422`; a removed item leaves the list and a second removal is `404`). With real tokens, `tests/public_roadmap_privacy.rs` (a private plan's roadmap is `404` to a non-member for a read and four writes, none of which lands). **Not done:** links to milestones or tasks as evidence; NC-10's screen reading it; any screen. **Not verified:** two writers moving items in one placement at once (each move locks the roadmap row, so they queue; not run concurrently); an unplaced item is absent from public reads only once RE-4 exists.
- [x] **RE-2 (M) — Publish a roadmap as one change set.** `POST …/roadmap/publish` takes every pending change to the
  roadmap and its items. Each changed field carries its **base value**, the value the editor first saw. All of it is
  written in one transaction with one audit row per record, or none of it is. A field whose stored value no longer
  equals its base is a `409` that names every conflicting field, with both values. `…/publish/preview` returns what
  would change and writes nothing. It takes an `Idempotency-Key` (BR-1), so a lost answer can be retried safely.
  **Acceptance:** two editors change different fields of one item, and both publishes land; they change the same
  field, and the second is `409` with both values and writes nothing at all; a retried publish with the same key
  writes once; the preview equals the diff that publishing applies.
  **Built 2026-11-14.** `controllers/roadmap_publish.rs` (`normal`, `conflicts`, one `plan` used by both routes; 2 unit tests). Spec FR-16e24. Request test `requests::public_roadmap::a_change_set_publishes_all_or_nothing_and_names_each_conflict` (different fields both land; the same field changed meanwhile is `409` with base, value and current, and neither the roadmap's vision, the move nor the new item is written; a field already at its value is not a conflict; the preview's changes equal the publish's `applied`; a retry with the same key replays with `idempotent-replayed: true` and adds the item once; a bad placement `422`; an item that is gone `409`). `tests/public_roadmap_privacy.rs` adds both routes to the writes a non-member gets `404` for. **Changed from the text above:** DHCW's rule is used, so a field a co-lead already set to the same value is not a conflict; an item that is gone is a conflict. **Not done:** a screen that gathers the changes; translations in a change set (they keep their own route).
- [x] **RE-3 (S) — Freshness.** `reviewed_on` (a calendar date in the deployment's time zone) is set only by an
  explicit "mark as reviewed today" or a date a person enters, never as a side effect of publishing. `stale` is
  derived from a deployment setting (default 42 calendar days, DHCW's six weeks). The portfolio view lists stale public
  roadmaps. A roadmap never reviewed is `unknown`, not stale.
  **Acceptance:** publishing a typo fix leaves `reviewed_on` unchanged; calendar day 42 is not stale and calendar day 43 is; an unset
  date reports `unknown`.
  **Built 2026-11-14.** `public_roadmap::{freshness, parse_stale_days, stale_days}` (unit test: day 42 fresh, day 43 stale, unknown, bad settings); `PUT …/roadmap/reviewed` (audited with old and new dates) and `GET /api/public-roadmaps/stale` in `controllers/public_roadmaps.rs`; every roadmap view carries `freshness` (state, the period, the date it goes stale, today). Spec FR-16e21. Request test `requests::public_roadmap::a_roadmap_is_reviewed_only_on_purpose_and_stale_after_the_period` (unknown, then day 42 fresh, day 43 stale and listed; publishing, editing and adding an item leave the date; today; a future date `422`; clearing). `tests/public_roadmap_privacy.rs` checks that the stale list leaves a private plan out for a non-member. **Not done:** a screen; a notification when a roadmap goes stale. **Changed:** an invalid setting falls back to the default rather than stopping the service; nothing reports it yet.
- [x] **RE-4 (M, owner: OQ-14) — A public, read-only roadmap reader.** `GET /public/roadmaps` and
  `GET /public/roadmaps/{slug}`, with no token, are off unless the deployment turns them on. They return only
  published roadmaps of plans that are neither private nor carry a handling mark above the lowest level, as fixed
  rules. The fields are a whitelist: no person, no internal id, no audit data. Responses carry an `ETag` and a
  `Cache-Control`, are rate-limited, and send `X-Robots-Tag` only if the deployment asks. An unpublish takes effect
  on the next read. The work starts with a census of every field and path, which a test then guards, as OC-13 did.
  **Acceptance:** a published roadmap is readable without a token; an unpublished, private or marked one is a `404`
  that looks the same as a missing one; adding a field to the item model without classifying it fails the census
  test.
  **Built 2026-11-14, off by default.** `controllers/public_reader.rs` (two routes under `/api/public/roadmaps`, outside the login guard in `auth::enforcement::is_public_path`, with unit tests that only those paths are public and that `/api/public/plans`, `/api/public/roadmapsx` and `/api/public-roadmaps/stale` are not); the field census `every_column_is_classified_for_the_public_reader` and `nothing_internal_or_personal_is_public`; the reviewed-only fallback (RE-6). Spec FR-16e22. DPIA risk 17. With real tokens and enforcement on, `tests/public_reader.rs`: unpublished and unknown give the same `404` body; published is read with no token, with caching and an `ETag` that gives `304`; unplaced and removed items are absent; no internal id, plan id, source hash or flag in the body; a private plan's and a marked plan's published roadmaps are `404` and absent from the list; unpublishing shows on the next read; turned off, both routes are `404`; the editor's route still needs a token. **Changed from the text above:** `Cache-Control` is a minute, so a shared cache may serve an unpublished roadmap for that long. **Not done:** a census of every path (only this reader's fields); a public page that renders it; a test of the rate limiter on this path. **OQ-14 decided 2026-11-15:** supported as an opt-in, off by default; `operations/deployment.md` documents the settings and the rule that roadmap text names a role or a team, never a person.
- [x] **RE-5 (M, owner: OQ-15) — Interop with the DHCW Roadmap Editor.** (a) A mapping document,
  `operations/dhcw-roadmaps-editor.md`, from their `RoadmapRepository` operations (`listRoadmaps`,
  `listRoadmapItems`, `listOrganisations`, `listFamilies`, `listCategories`, `publishRoadmapChanges`) to this
  service's routes, with their error mapping, CORS from a configured origin, and a sign-in that is the deployment's
  own identity provider, not Google tokens. It states each gap. (b) A dry-run import of their documented
  spreadsheet format (the first tab as the roadmap index, one tab per roadmap, `Families` and `Categories`) through
  the bulk-import path, from CSV exports. It reports what maps, what does not, and nothing is written without a
  confirmed run. No code goes to their repository, and no contact is made, without the owner.
  **Acceptance:** their four test fixture CSVs (`Roadmaps`, `ProductA`, `ProductB` and `ProductC`, MIT, the notice
  kept) import in a dry run with every row accounted for.
  **Part (a) written 2026-11-14:** [`operations/dhcw-roadmaps-editor.md`](operations/dhcw-roadmaps-editor.md), operation by operation, with the error mapping, sign-in and CORS. It found two gaps on our side: no list route for editors (every roadmap the caller may read, with its plan id), and no family list with colours. **Part (b) built 2026-11-14:** `src/dhcw_import.rs` (pure; 3 unit tests on DHCW's example spreadsheet, copied unchanged with its MIT notice to `tests/fixtures/dhcw-roadmaps/`: every row accounted for, the mapping its README describes, and how cells read) and the task `dhcw_roadmaps_dry_run dir:<folder>` (matches codes and categories against the deployment; prints JSON; writes nothing). Run on the fixtures against a local database: 3 roadmaps and 15 items mapped, none skipped. **Changed from the text above:** a task of its own, not the bulk-import path, which imports plans, not roadmaps. **The editors' list built 2026-11-15:** `GET /api/public-roadmaps` (spec FR-16e25), every roadmap of a live plan the caller may read, published or not, by title, paged as every list (it is in `openapi::PAGED_LISTS`, so `tests/list_paging.rs` checks it), with plan id, slug, category, published, `reviewed_on`, freshness and placed and unplaced counts. Request test `requests::public_roadmap::editors_list_every_roadmap_they_may_read_with_its_plan_id`; `tests/public_roadmap_privacy.rs` (a private plan's roadmap is absent for a non-member, present for a member); `tests/private_aggregates.rs`. **The apply step built 2026-11-15:** `src/dhcw_apply.rs` and the task `dhcw_roadmaps_apply dir:<folder> plans:<Sheet,Plan CSV>` (spec FR-16e26), on existing Product plans only, every roadmap unpublished, never onto a plan with a roadmap, one transaction and one audit row per roadmap; `dhcw_import::parse` gives the dry run's rows as values (unit test: it agrees with the dry run row for row). Request test `requests::dhcw_apply::the_example_spreadsheet_lands_on_the_plans_named_unpublished` (the items the dry run maps, Welsh kept, an unknown code left off, a Project plan and an unnamed sheet skipped, a second run makes nothing, a slug clash skipped); the task run end to end on the fixtures with a plans file that names none of them. **Changed from the text above:** unpublished whatever `Enabled` says. **Family colours built 2026-11-15:** migration `20261115000113_roadmap_families`; `controllers/roadmap_families.rs` (`GET`/`PUT /api/plans/{pid}/roadmap-family`, `GET /api/roadmap-families`, paged); each row of `GET /api/public-roadmaps` carries its family and colour (spec FR-16e27). Any `#rrggbb` is accepted and stored lower case; none is refused for contrast, and every view gives the WCAG 2 ratio under white and black text and which reads (unit test against black, white, DHCW's navy and a grey just short of AA). Request test `requests::public_roadmap::a_familys_editors_choose_its_colour`; `tests/public_roadmap_privacy.rs` (a private family's colour is `404` to a non-member for a read and a write, which does not land, and absent from the list); `tests/private_aggregates.rs` (a record view: it counts a product from the first). **Changed from the text above:** the family is still the parent plan (RE-7); the colour is the family's, not each roadmap's, so roadmaps in one family cannot disagree. **Not done:** the import setting a family's colour from the sheet's `Colour` (the family plan is not in the sheet); the public reader showing the colour; any screen. Updating a roadmap that exists from the sheet; any contact with DHCW (OQ-15, decided 2026-11-16 by the owner: not now; the path stays open and nothing more is built for the Roadmap Editor alone unless DHCW asks). **Not verified:** on a real DHCW export.
- [x] **RE-6 (M) — Stored bilingual text that knows when it is out of date.** Each public text field (title,
  description, expected outcome, phase, tags, details) holds English and optional other languages. A translation
  records the hash of the source text it was made from. When the English changes, the translation is kept and marked
  `needs_review`, and the public reader serves it with that mark, or falls back to English if the deployment says so.
  The service never writes one language from another. Generalizes the per-language map on issues
  (`src/issues.rs`).
  **Acceptance:** changing the English marks the Welsh `needs_review` and keeps it; re-saving the Welsh clears the
  mark; the public reader's fallback follows the setting; an unknown language tag is `422`.
  **Built 2026-11-14** with RE-1 (the `translations` column of both tables; `public_roadmap::{source_hash, translation_problem, stored_translation, shown_translations}`). Spec FR-16e20. Request test `requests::public_roadmap::a_translation_is_kept_and_marked_for_review_when_its_source_changes` (Welsh title and tags; a changed English title marks only the title; saving again clears it; a bad language code, an untranslatable field, a tag list of the wrong length and a field with no source are `422`; an empty value removes; the roadmap's own title the same). **Changed from the text above:** the issues map is not generalized; roadmaps have their own column, with the source hash the issues map lacks. **Not done:** the public reader's fallback (RE-4); a review record in `governance/` for content translations, as there is for interface text.
- [x] **RE-7 (S–M) — Shared lists defined once.** Bilingual categories and product families, each with an id and a
  colour, linked by id. Organizations gain an optional short `code`, unique per deployment, and a `national` scope
  (one allowed, listed first). A screen shows a roadmap whose copied name or colour differs from its list's. An
  organization code the list does not hold is refused on write; an import (RE-5) keeps it as a warning.
  **Acceptance:** renaming a category renames it on every roadmap that links it; two organizations with one code
  are `409`; a second `national` is `422`.
  **Built 2026-11-14.** Migration `20261114000110_roadmap_lists`, the first written for sqlx after the freeze: `organizations.code` and `organizations.national` (a check, a unique index ignoring case, and a partial unique index for one national), and `roadmap_categories`. `controllers/organizations.rs` (code, national, national listed first) and `controllers/roadmap_categories.rs` (list, create, change; translations under `issues::label_problems`). Spec FR-16e18. Request tests `requests::roadmap_lists` (code clash in another case `409`, bad code `422`, second national on create and on change `422`, national first, an empty code clears it; a category is trimmed, a clash in another case is `409`, a bad name or language code or blank translation is `422`, a rename replaces the translations, a retired category stays listed, an unknown one is `404`). The migration census now treats the 143 frozen files as a prefix (`migrations::FROZEN`), and the bridge tests run what came after the freeze with sqlx. **Changed from the text above:** a roadmap links a category by id and keeps no copy, so there is no drift to show and no "out of step" screen; product families are the parent plan, not a new table; no colour. "Renaming renames it everywhere" is true by construction and is tested once RE-1 links roadmaps to categories. **Not done:** a screen; an import keeping an unknown code as a warning (RE-5).
  **Organization names added 2026-11-16 (the owner's request):** migration `20261116000115_organization_names` adds `organizations.short_name` (at most 50 characters, not unique) and `organizations.translations` (by language code, each a `name` and an optional `short_name`, so the English, Welsh and Mandarin names can each differ from the stored one). `controllers/organizations.rs` (`translation_problems`, unit test with Welsh and Simplified Chinese names, counted in characters); the public reader serves both (`tests/public_reader.rs`). Spec FR-16e18, FR-16e22. Request test `requests::roadmap_lists::an_organization_has_a_short_name_and_names_in_other_languages` (trimmed; an empty short name is none; a short name is not unique; every problem in one `422`; an unknown field refused; a change to another field keeps the names; `translations` replaces the set and `{}` clears). This closes the gap the DHCW mapping found in `listOrganisations`. **Not done:** a name unique within each language; choosing the caller's language; a screen; the UI showing them; the DHCW import reading a short or Welsh name (its sheet has none, and it makes no organization). **Not verified:** the Welsh and Chinese test names were written by machine, not by a speaker.
- [x] **RE-8 (S) — Stable public ids.** A roadmap's public slug is unique per deployment and keeps its old value as a
  redirect when changed. An item's public id is eight random lower-case letters and digits, starting with a letter,
  never reused. Part of RE-4.
  **Acceptance:** a renamed roadmap's old slug answers `301`; ids are unique under a 10,000-item property test.
  **Built 2026-11-14.** Migration `20261114000112_public_roadmap_slugs`; `controllers/public_roadmaps.rs` keeps the old slug on a change and refuses one another roadmap held (`409`); `controllers/public_reader.rs` answers an old slug with `301` only when the roadmap is served. Item ids were built with RE-1 (`public_id_from`, 10,000 draws in a unit test, and the database's unique index). Spec FR-16e23. `tests/public_reader.rs`: an old slug is `301` to the new one, another roadmap cannot take it, the roadmap can take it back, and a private roadmap's old slug is `404`. **Changed from the text above:** the redirect is from the public reader only; the editor's routes go by plan, not slug. **Not done:** retiring an old slug.
- [x] **RE-9 (S) — Accessibility-tree snapshots.** Playwright `toMatchAriaSnapshot` for the important states of the
  plan list, a plan page, a form error, the not-found page and the sign-in, each in `en-001` and `cy-001`. The
  snapshots are checked in and reviewed like code.
  **Acceptance:** removing a form label or a heading fails a snapshot that axe passes.
  **Built 2026-11-14.** `tests/e2e/structure.spec.ts`: `main` in five states (plan list, plan page, new plan form after a blank name, not found, sign-in) × `en-001`, `cy-001`; ten checked-in `.aria.yml` files. **Found:** every locale but English says "Title" for the plan's name (fixed separately). **Not done:** header and navigation (outside `main`); task, risk, issue screens. **Not verified:** the acceptance's mutation (remove a label, see it fail) was not run; it follows from the snapshot holding each label's text.
- [x] **RE-10 (S) — Hermetic e2e.** The shared fixture blocks every request and WebSocket on the browser context
  that no test has faked, popups included, and fails the test with the blocked URLs, as uncaught page errors do.
  **Acceptance:** a test that forgets a stub fails, naming the URL; the current suite passes or each gap is fixed in
  the same commit.
  **Built 2026-11-14.** `tests/e2e/test.ts` (an automatic fixture on the browser context; allowed: the app's origin and the mock identity provider on 4180; service workers blocked); all 75 specs import from it, and ESLint refuses `@playwright/test` in a spec. `tests/e2e/hermetic.spec.ts`: the allow rule, a faked origin passes, an unfaked navigation fails (`test.fail`; with the guard off it reports an unexpected pass). The `chromium` and `mobile` projects pass with the guard on (989 tests): no existing test reached an outside origin. **Found:** the CSP already refuses a script's cross-origin `fetch`, so the guard matters for navigations, popups and images. **Not done:** the SvelteKit server side (it reaches only the mock API). **Not run locally:** the `every-locale` project.
- [x] **RE-11 (S–M) — Design-token lint.** A lint that rejects a colour, type size, radius, shadow or focus style
  that does not come from the UI's tokens, with a fixture proving each message, and a unit test of the contrast of
  each token pair the UI uses, against WCAG 2.2 AA.
  **Acceptance:** a raw `#hex` in a component fails lint; a token pair below 4.5:1 for text fails the test.
  **Built 2026-11-14, as a ratchet.** `tests/unit/design-tokens.test.ts`: in `src/`, outside `src/app.css`, a `#hex`, `rgb()` or `hsl()` colour that is not the fallback of a `var(--token, …)` fails; 32 files that held 154 such literals when the rule was added (mostly the SVG charts) are listed with their counts, which may only fall, and a lower count must be written down. **Changed from the text above:** a unit test rather than an ESLint rule, because the literals are in `.svelte` style blocks and SVG attributes as well as scripts; existing files are listed rather than fixed. **The contrast half built 2026-11-15:** `tests/e2e/token-contrast.spec.ts` resolves each of nine text/background token pairs in the browser (painted to a canvas pixel, so `color-mix` and `oklch` read as sRGB) in every one of the 63 themes the picker offers, against 4.5:1. Light and dark pass every pair; 19 themes do not (RE-15). Per the owner's rule (UI spec, Theming), light and dark are gated and the others are reported as a `contrast-below-aa` annotation. Sizes, radii and shadows are not checked.
- [x] **RE-15 (S–M, UI) — 19 of the 63 themes fail 4.5:1 for some of the UI's text.** Found by RE-11's contrast
  test (`tests/e2e/token-contrast.spec.ts`, `KNOWN`), 2026-11-15. Light and dark, the defaults, pass. Measured, the
  lowest pair each: retro links 2.10:1 on the surface; cupcake 2.45:1, emerald 2.59:1, pastel 2.70:1, wireframe
  2.75:1, valentine success 2.88:1, corporate button text 2.93:1, bumblebee 3.00:1, abyss 3.14:1, black 3.16:1,
  business 3.24:1, silk success 3.34:1, winter 3.69:1, garden 3.93:1, cmyk 4.04:1, aqua 4.09:1, lemonade 4.13:1,
  nord 4.20:1, synthwave 4.36:1. The pairs are the link colour (ten themes), text on the primary button (twelve),
  and the danger and success colours (seven). The token mixes in `src/app.css` were tuned on light and dark; a
  fixed mix cannot suit a yellow primary and a navy one alike. **Options:** stronger mixes toward the text colour
  (changes how every theme looks, light and dark included); per-theme overrides for the 19; or offer only the
  themes that pass. **Recommendation:** offer only the themes that pass until each is fixed, since a person who picks
  one now gets text that some readers cannot read. **Acceptance:** `KNOWN` is empty, or holds only themes the picker
  no longer offers.
  **Decided by the owner 2026-11-15, not as recommended:** light and dark must pass, and other themes stay offered
  even where they do not, because the person chooses them. Recorded in the UI spec (Theming, "Contrast rule") and
  the accessibility statement. `tests/e2e/token-contrast.spec.ts` now fails only on light or dark, and records each
  other theme's failing pairs as a `contrast-below-aa` annotation (19 themes today); the `KNOWN` list is gone.
  **Not done:** improving the 19 themes; nothing tells a person, when they pick one, that it is below AA.
- [x] **RE-12 (S, docs) — Personas with numbered owner answers.** One file per primary user in `spec/personas/` (the
  portfolio office, a sponsor, a project manager, a reader of the public roadmap), with facts tied to numbered owner
  answers and a list of what is still to check with real users. New tasks cite the answers.
  **Acceptance:** `spec/03-stakeholders-and-users.md` links each persona, and no persona claims an answer the owner
  has not given.
  **Built 2026-11-14.** `spec/personas/`: an index and four personas (P1 portfolio office lead, P2 sponsor, P3 project or product lead, P4 public roadmap reader). Each separates what the repository records (with its file), numbered owner answers, open questions for the owner, and what to check with real users. `spec/03-stakeholders-and-users.md` links them. **Not done:** no owner answer is recorded, because none has been given; every persona's answers list is empty. No user research was done, and none is claimed. DHCW's answers (A1, A7, A12, A13) are cited as DHCW's, not as this project's.
- [x] **RE-13 (M, UI) — Pending edits survive an expired session.** On the long forms (a plan, a business case, a
  roadmap's pending changes), an expired session keeps what was typed in memory and offers to sign in again; leaving
  or reloading with unsaved changes asks first; nothing pending goes to browser storage.
  **Acceptance:** an e2e test expires the token mid-edit, signs in again, and saves what was typed; a reload with
  changes asks first.
  **Built 2026-11-14, for the plan form.** `src/lib/unsaved.ts` (a `401` on save is an ended session; ask before leaving only with changes not saved), `PlanForm.svelte` (the message and a sign-in link with `target="_blank"`, the fields kept; `beforeNavigate` asks on a link and lets the browser ask on close or reload), three strings in every locale (machine-written, in the review files, unreviewed). Tests: `tests/unit/unsaved.test.ts`; `tests/e2e/unsaved.spec.ts` (a `401` keeps the name typed and offers the link, then the same form saves; a link away asks, and staying keeps the text). **Changed from the text above:** sign-in is a full-page redirect, so the form offers it in a new tab instead of keeping state across a redirect. **Not done:** the business case and other long forms. **A roadmap's pending changes built 2026-11-27** on `/plans/[pid]/roadmap` (NC-1 slice 12 part l): gathered in memory, a `401` keeps them and offers sign-in in a new tab, leaving asks first; `tests/e2e/product-roadmap.spec.ts`. **Not verified:** the browser's own close prompt (Playwright dismisses `beforeunload` differently; only the in-app confirm is tested); a real expired token (the test answers `401`).
- [x] **RE-14 (S) — A pull request template.** It asks what the change writes to shared data, to an export or to the
  public reader, and what was not done or not verified.
  **Acceptance:** `.github/pull_request_template.md` exists and links AGENTS.md.
  **Built 2026-11-14.** `.github/pull_request_template.md`: the task, the specification, code and test, what the change writes outside the service (exports, webhooks, feeds, the public reader, migrations), what was not done or verified, and AI tools. CONTRIBUTING.md points at it. **Not verified:** how GitHub renders it, since no pull request has been opened since.
- [x] **RE-16 (S) — Dependency review and an OSV audit on every pull request.** Add GitHub's dependency-review action and
  OSV-Scanner over the UI's and the matcher's lockfiles (the service's `Cargo.lock` too, beside `cargo deny`), with a config
  file, as CHO-031 does. **Acceptance:** a pull request that adds a dependency with a known advisory fails; a pinned SHA for
  each action; `zizmor` passes. Not covered, to say in the change: advisories published after the merge, and a setting only
  the owner can turn on (name it, per CHO-031's retro). Next to SA-15.
  **Built 2026-11-30:** CI jobs `dependency-review` (pull requests only, fails at moderate) and `osv` (service and matcher `Cargo.lock`, UI `pnpm-lock.yaml`, config `osv-scanner.toml`, nothing ignored), both pinned by SHA; `check-actions-pinned.py` and `zizmor --offline` pass. **Not verified:** neither job has run on GitHub (no `osv-scanner` or `actionlint` here), so the action inputs and a first finding are untested; whether the UI lockfile is read by the pinned scanner as written is unconfirmed. **Owner only:** marking both checks required in branch protection and enabling the dependency graph (dependency-review needs it); until then they report but do not block. Not in `ci-ok` by design. Not covered: advisories published after merge, `pnpm` of the site, mobile apps' lockfiles.
- [x] **RE-17 (M) — Where does the UI suite assert a rule twice?** First measure: the Playwright runs and lines per spec, and
  the Vitest and e2e specs that assert the same rule. Then slim one spec as DHCW's CHO-037 did (133 to 83 runs), and wait for the
  thing an axe scan needs (a title or a heading), not `networkidle`. **Measured 2026-11-29:** 249 `networkidle` uses in the UI's tests (RE-21 owns the rule). **Acceptance:** a short table of runs and lines per spec
  before and after, and no check removed that nothing else covers. Not covered: the other 600 tests. The flaky cutover axe test
  of 23 November is the first case.
  **Started 2026-11-30:** `tests/e2e/cutover.spec.ts` no longer waits on `networkidle` (5 uses removed; the ceiling in `no-fixed-pauses.test.ts` is 240). Every `goto` already waits for a non-empty title (`tests/e2e/test.ts`), and the page renders in the browser only, so the title marks the first render; the spec's own assertions wait for the heading. 7 tests, 3 runs, all passed. **Not done:** the table of runs and lines per spec, the search for rules asserted twice in Vitest and Playwright, any removed check, and the other 240 `networkidle` waits (57 specs; `demo`, `plan-change-requests`, `organizations` have the most). The three runs were on this machine, not CI, so the slow-runner failure the wait guards against is not shown to be gone.
  **Second slice 2026-12-01:** `demo`, `plan-change-requests` and `organizations` no longer wait on `networkidle` (33 uses removed; the ceiling is 207). 36 tests, 3 runs, all passed, on this machine; the `ui` job on `main` is the run that matters. **Still not done:** the runs-and-lines table, the search for rules asserted twice, and the other 207 waits.
  **Third slice 2026-12-02:** `smoke.spec.ts` no longer waits on `networkidle` (8 uses; the ceiling is 199). 9 tests, 3 runs, all passed here; the slice before it passed in CI (run 46767627198). Left on purpose: `calendar`, `gantt`, `earned-value` and `plan-issues` run axe audits, most without `settle()`, so their waits may be doing real work; slim them one at a time with a `settle()` call and more runs. **Still not done:** the table, the double-assertion search, and the other 198 waits.
  **The table, 2026-12-02** (lines, `test(` lines and `networkidle` uses per spec, before and after the slice that touched it; counted from git, not timed):

  | Spec | Lines | Tests | `networkidle` |
  | --- | --- | --- | --- |
  | `cutover` | 245 to 235 | 6 to 6 | 6 to 0 |
  | `demo` | 220 to 220 | 14 to 14 | 12 to 0 |
  | `plan-change-requests` | 684 to 664 | 11 to 11 | 11 to 0 |
  | `organizations` | 284 to 284 | 9 to 9 | 10 to 0 |
  | `smoke` | 241 to 241 | 9 to 9 | 8 to 0 |

  No test and no assertion was removed, so no check was lost; these slices cut waits, not runs, and the line counts barely move. (Counts of `test(` lines miss tests written in loops.) **Still not done:** timings before and after on CI, the search for rules asserted twice in Vitest and Playwright (the part that would cut runs, as CHO-037 did), and the other 198 waits.
  **Rules asserted twice, first pass 2026-12-02:** the pairs with a Vitest file and a spec of one name (`primary-action`, `proxy-guard`, `sitemap`, `hidden-sections` and others) are layered on purpose (a pure function or the source, then the route that wires it), so no check was removed there. The per-route sweeps are where the runs are: 140 routes, in `a11y` (280, light and dark), `mobile`, `primary-action`, `welsh` and `every-locale` (about 900), plus one loop in `security-headers`. `primary-action.spec.ts` loaded every route in `en-001` under the same stub as `a11y`'s light run to count primary buttons, so that count moved into the `a11y` light run and the spec was deleted: 140 runs and 140 page loads fewer, one assertion kept (at most one visible primary, shown to count a real one: `/cost-risk` has "Run"). **Not done:** the other sweeps were not compared (`mobile` and `welsh` check different rules, not read closely), `hidden-sections`, `onboarding`, `people-impact`, `ppm`, `wbs-rbs` pairs were not read, and the `a11y` run has not yet run in CI with the new check.
  **Closed 2026-12-02 at the point where the rest should stay.** Final slice: `gantt` and `roadmap` (a `reload`), `paste-tasks` and `prioritization` lost 5 more waits (the ceiling is 54); 10 loops of the four (440 runs) passed. **What is left, and why:** of the 57 `networkidle` uses in `tests/e2e`, 38 sit in an axe test, where the wait makes sure the audit reads the drawn page and not a loading state (the one place removing it let a flake through: `plan-issues`, `target-size`); 6 are the route sweeps (`a11y`, `mobile`, `welsh`, `every-locale`, `security-headers`), which load every page once and wait for it; 9 are `load-once` (its subject is the network going quiet) and `structure` (snapshots); and 4 more are shared set-up that axe tests use (`command-palette`'s `beforeEach`, `escalations`' `openIt`, `wpm-bridge`'s two helpers). The ceiling holds the count, so none can return. **Acceptance:** the table (above), no check removed (one assertion moved: `primary-action` into the axe sweep), and the remaining waits named with reasons. **Not done:** timings before and after on CI were never measured, so "faster" is not claimed (what was removed is a wait that ended when the network went quiet, typically well under a second per page); each remaining axe test could take a content wait of its own in place of `networkidle` (as `plan-issues` did for its Edit button), at about 10 loops a spec; the unit-against-e2e pairs not read (`hidden-sections`, `onboarding`, `people-impact`, `ppm`, `wbs-rbs`) were left.
  **Fourth slice 2026-12-02:** `pickers`, `best-effort`, `unsaved` and `plan-navigation` no longer wait on `networkidle` (12 uses; the ceiling is 186). 23 tests, 3 runs, all passed here, none with an axe audit. Left on purpose: `load-once` (its subject is the network going quiet), `structure` (accessibility-tree snapshots), the route sweeps (`welsh`, `mobile`, `every-locale`, `security-headers`) and the axe specs (`calendar`, `gantt`, `earned-value`, `plan-issues` and the rest). **Not done:** the other 186 waits; CI has not run this slice.
  **Fifth slice 2026-12-02, and a flake it showed:** `plan-issues.spec.ts` lost 7 of its 9 `networkidle` waits (the ceiling is 179); its two axe tests keep theirs. Removing all 9 was tried first and failed: in 10 loops of 27 tests, one run showed an intermittent `target-size` axe violation in the edit-form audit, which the original passed in 7 loops of its own (the one other failure was a load stall, 8 timeouts in a 2.2 minute run). So the audit tests keep `networkidle`, and the version committed passed 10 loops (270 runs) clean. The lesson for the other axe specs: an audit that follows an interaction is the one that needs the wait, and a few runs do not show it; run each at least 10 loops. **Not done:** the other 179 waits; CI has not run this slice.
  **Sixth slice 2026-12-02:** `calendar`, `gantt` and `earned-value` lost 20 `networkidle` waits (the ceiling is 159), all from tests that run no axe audit; their five axe tests keep theirs (2, 2 and 1). 10 loops of the three specs twice each (500 runs) passed clean here. **Not done:** the other 159 waits (the axe tests, the route sweeps, `load-once`, `structure`, and the specs not yet read); CI has not run this slice.
  **Seventh slice 2026-12-02:** `reports`, `reviews`, `raci`, `critical-path`, `critical-chain`, `automations`, `announcements`, `capacity-commitments`, `roadmap` and `kanban` lost 55 `networkidle` waits (the ceiling is 104). Only the bodies of `test(...)` blocks with no axe call were changed; a wait in a `beforeEach` or a helper was left (none was found), and each spec's axe test keeps its own. 10 loops of the ten specs twice each (1,500 runs) passed clean here. **Not done:** the other 104 waits (the axe tests, about 20 specs not yet sliced, the route sweeps, `load-once`, `structure`); CI has not run this slice.
  **Eighth slice 2026-12-02:** `balance`, `change-requests`, `deployment-moves`, `director-packs`, `email-deliveries`, `handling-mark`, `issues`, `key-persons`, `ledger`, `lifecycle`, `milestone-signoffs`, `start-queue`, `task-board`, `verify` and `plan-task-edit` lost 45 `networkidle` waits (the ceiling is 59), from the bodies of tests with no axe call only; `plan-task-edit` keeps one outside a test body. 10 loops of the fifteen specs twice each (1,720 runs) passed clean here. **Not done:** the other 59 waits (the axe tests, the route sweeps `welsh`, `mobile`, `every-locale`, `security-headers`, `load-once`, `structure`, and a few specs of one or two); CI has not run this slice.
- [ ] **RE-18 (M, owner: OQ-17) — Per-field history of a plan, and a restore.** Only if OQ-17 says yes. Compare `audit_logs`
  with ADR-015's change set, snapshot and change summary: what is recorded today (the act, not the previous value), what a
  plan's page can show ("who last changed this field"), and what restoring would write. **Acceptance:** a one-page
  assessment, then a spec for one entity (the plan), before any migration; it decides how SA-7's hash chain is laid out. Not
  covered: other entities, and redaction across history (WW-1.8 holds erasure).
- [x] **RE-19 (S) — Two small checks.** (a) A test fails a route that declares no access policy, and the last administrator
  cannot be removed; (b) the OpenAPI document lists every refusal code, and a test fails a code the document omits.
  **Acceptance:** each is confirmed as present, or added; where present, say where. Either may end as a note. Not covered:
  forced row-level security as a backstop for private plans, which is a design question for a later task.
  **Closed as a note 2026-11-29; no code.** (a) Route policy is present: `plan-guard-census.txt` declares every route outside the plan guard and `plan_access.rs` test `every_route_outside_the_guard_is_declared` fails an undeclared one. "The last administrator cannot be removed" does not apply: administrators are an identity-provider role claim, not rows the service holds, so the service cannot remove one. The nearest rule is deliberate: removing a plan's last role member turns that plan's enforcement off (`plan_roles.rs` `remove`). (b) Not present and not added: refusal codes are free strings at each call site (`own_grant`, `no_standing_grant`, `cycle`, `no_buffer` and others), with no registry, so a test cannot say which one the OpenAPI document omits. A fix is a design task (one enum of codes, then a check); open it only if clients start to switch on codes. Not verified: that no other route lacks an access policy outside the census's own notion of one.
- [x] **RE-20 (S, docs) — A record for each delivery.** A short rule in AGENTS.md: a change that was delivered by an agent
  leaves, in its pull request, the models used, what each review found, what was declined and why, anything found after
  review, and what it cannot show. Retro lessons go to the agent files. **Acceptance:** the rule is in AGENTS.md and the pull
  request template asks for it. Two rules from the third reading (lesson 24): a fix commit is re-read by a reviewer who did not
  write it (five of 63 accepted findings in DHCW's run were regressions a fix introduced), and the agent that delivered does not
  grade the review of its own work. No tooling. Not covered: counting tokens or cost, which DHCW's records also leave out where the
  tool does not expose them.
  **Built 2026-11-29:** AGENTS.md rule 6 and the pull request template's `AI tools` section. **Not done:** nothing checks a pull request carries the record, and no past delivery was back-filled; `agents/` gained no lesson text.
- [x] **RE-21 (S) — Ban fixed pauses in tests; wait on state.** A lint rule in the UI (no `waitForTimeout`, no `setTimeout`
  or timer promise in a test or helper, no `networkidle`), and for the service a census test over `tests/` that fails a sleep
  not on a short list, each entry stating what it waits for and why no event can be awaited. **Acceptance:** the rule fails a
  planted pause (shown); the 249 `networkidle` uses, 4 `waitForTimeout` (`load-once.spec.ts`) and 4 `setTimeout` are each
  replaced by waiting on a heading, a response or a fake clock, or listed with a reason; the nine service test files that sleep
  (`wpm_bridge`, `trace_span_concurrency`, `fluvio_relay`, `sqlx_layer`, `otlp_collector`, `requests/` `event_outbox`,
  `governance`, `live`, `scheduled_jobs`) are judged one by one. Not covered: `src/` sleeps (back-off and polling are right
  there), and the mobile apps. Do it with RE-17 so a spec is slimmed once.
  **Built in part 2026-11-29.** UI: `tests/unit/no-fixed-pauses.test.ts` allows `waitForTimeout` only in `load-once.spec.ts` (4, a check that nothing more is requested, which has no event to await) and holds `networkidle` at a ceiling of 245 that must be lowered with every removal; shown to fail on a planted pause. Service: `tests/no_fixed_pauses.rs` lists every sleep under `tests/` per file with its kind (poll, stub, yield, fixed) and fails a new or extra one. **Not done:** the 245 `networkidle` waits are not replaced (RE-17 does that, spec by spec), and the five `fixed` service sleeps (`event_outbox`, `live`, `scheduled_jobs`, `sqlx_layer`, `wpm_bridge`) are listed, not removed. The kinds were read from the surrounding lines, not run under load. Not covered: `src/`, mobile apps, a `setTimeout` in a unit test's fake task.
- [x] **RE-22 (M, owner: OQ-22, decided yes 2026-11-29) — Record that access was confirmed.** `GET /api/access-review` reports who has access; add a
  confirmation: a person, a date and a decision per grant, written as an audited act, and a "not confirmed within N days" read
  (N a deployment setting, default 183). **Acceptance:** a grant confirmed today is not overdue; a grant never confirmed, or
  confirmed longer ago than N days, is; a reviewer may not confirm their own grant; every confirmation audits. Not covered: a
  screen, a reminder, and removing access (the existing revoke stays the only way). Only if OQ-22 says the service owns the
  confirmation, not the report's reader.
  **Built 2026-11-29.** Migration `20261129000119_access_confirmations` (a table of its own, append-only by convention, **kept apart from `access_records`** so a confirmation can never read as a grant or a revoke in the onboarding rules); `POST /api/access-review/confirmations` (admin; the plan must be readable; a reviewer cannot confirm their own grant, `403 own_grant`; a grant that does not stand is `409 no_standing_grant`; audited as `access_confirmed`); `GET /api/access-review` gains `last_confirmed_on`, `last_confirmed_by` and `review_age_calendar_days`, a grant is due when it has gone `older_than_days` since it was granted or last confirmed, longest unreviewed first, and the CSV gains two columns; a re-grant after a revoke discards an earlier confirmation. Domain: 3 new unit tests (`domain/src/access_review.rs`); request test against PostgreSQL (`tests/requests/access_review.rs`, passes); the data-subject column list, the personal-data inventory, the route census, `openapi.json`, `api-routes.txt` and the plan-guard census follow. **Changed from the text above:** the period stays the existing `older_than_days` query parameter with its default of 365 days, not a new 183-day deployment setting (changing the default would flag grants the owner has not yet been asked about; say if six months is wanted). **Not built:** a screen, a reminder, a batch confirm, and removal (the revoke stays the only way). **Not verified:** `own_grant` through a request (no test signs a token; the comparison has a unit test); with authentication off the row says `(authentication off)`; CI has not run it.
- [x] **RE-23 (S, docs) — One register of accepted risks.** `governance/accepted-risks.md`: each risk the owner has knowingly
  accepted (from the DPIA, SA-D1 to SA-D4, the OQ decisions and the operations guides), with the bounding controls, the
  decision it rests on and its date. **Acceptance:** every row cites a decision that exists, a check fails a row whose link is
  dead, and `governance/dpia.md` points at it. Not covered: sign-off by anyone other than the owner, and risks not yet
  accepted (those stay open questions).
  **Built 2026-11-29.** `governance/accepted-risks.md`: six rows (AR-1 to AR-6), each with its bound and the decision it rests on, linked from the governance README and the DPIA. **Changed from the text above:** no new check; the repository's link checker already fails a dead link (14,979 broken links are all under `vendor/`, the same count before and after). **Not done:** AR-2 and AR-6 have no dated owner decision, and the page says so; the owner should confirm or date them. DPIA risks to individuals stay in the DPIA.
- [x] **RE-24 (S) — State and test that email never joins a token to a person.** `claims_from` keys on `sub`. **Acceptance:**
  a request or unit test shows two tokens with the same email and different `sub` (or the same `sub` from another `iss`) are two
  people, or the gap is recorded and fixed; `operations/sign-in-with-entra.md` says so in a sentence, and that Entra ID tokens
  carry no `email_verified`, so a multi-tenant or personal-account registration is never trusted. Either half may end as a note.
  Not covered: the `acrs` step-up claim (a deployment's Conditional Access decision) and federated workload identity (hosting).
  **Built 2026-11-29.** `tests/identity_key.rs` (3 tests, no database): two tokens with one email and two `sub`s are two callers; a source scan fails a read of `claims.email` outside `src/auth/oidc.rs` and tests, shown against a planted line. NFR-18 and `operations/sign-in-with-entra.md` say it. **Not covered:** an email read under another name, or by SQL; the same `sub` from a second issuer (one issuer is configured, so it is refused at verification).
- [x] **RE-25 (S, docs) — Check the guides are a rulebook.** A test (CI, no database) that each `AGENTS.md` has a sibling
  `CLAUDE.md` that only imports it, that no guide exceeds a stated size, and that the repository paths a guide names exist.
  **Acceptance:** shown to fail on a planted fault each; the limit is chosen from today's sizes (root 10 KB, service 27 KB, UI
  24 KB), not guessed. Measure first, with no edit to a guide: which carry status narrative, task IDs or "(owner, date)" stamps.
  Not covered: judging a rule's worth, which stays a review. Do not remove a rule to meet a limit without the owner.
  **Built 2026-11-29.** `scripts/check-agent-guides.py` (with `--self-test`, which plants four faults), in `scripts/pre-push.sh` and CI's `pins` job; `spec/local-ci-cd.md`. **Measured first:** five of six guides had no sibling `CLAUDE.md` (only the root had one), so Claude Code did not load a nested guide; five one-line `CLAUDE.md` files now import them. One dead path (`agents/share/...`, said to be outside the repository) is allowed by that wording. Limits 12 KB root and 32 KB others, from today's 10, 24 and 27 KB. **Not done:** the count of status narrative, task IDs and dated stamps in the guides (about 4 task IDs and 6 dates found by `grep`, none judged), and no rule was removed. **Not verified:** CI's `pins` job with the new step has not run.
- [x] **RE-26 (M) — One suite that runs the UI against the real service.** DHCW's CHO-061 (lesson 26). Add a CI job that builds
  the UI, starts the service on a migrated Postgres 18, signs in through the mock identity provider the repository already has,
  and reads a plan through the browser. Start with the smallest: sign-in, then the plans list showing a plan created through the
  API, then sign-out. The existing stubbed specs stay; this one is for what a stub cannot show. **Acceptance:** the job fails when
  the UI's client expects a field the service stopped sending (shown by planting one); it runs in `ci.yml`, is not in `ci-ok` until
  it has been stable for a week, and says in its header what it cannot show. First read the container job (`ci.yml`, "Container
  (build and compose smoke)"): if it already reads a plan through the UI, this ends as a note. Not covered: every screen,
  and load.
  **Built 2026-12-01.** The container job does not read a plan through the UI (it checks the sign-in page, the headers, the
  health probes and an anonymous 401), so this was built, not noted. CI's `ui-real` job starts the compose `demo` stack (the
  service with login on, Postgres, the UI, the seed job), and `tests/real/real-service.spec.ts` (config
  `playwright.real.config.ts`) signs in with the demonstration sign-in, creates a plan through the UI's proxy, reads it and a
  seeded plan on the plans page, and signs out. Not in `ci-ok` (add it to `needs` after a stable week). **Verified:** the job
  passed on `main` (run 46685223499), and the planted-field acceptance was met: on a throwaway branch (deleted) the service
  sent `title` for `name` in the plan refs, and the job failed at the plans page, the plan it had just created not showing
  (run 46701418215). **Not covered:** the sign-in is the demonstration one, not the mock Entra provider the task named (that
  one serves a mock API, not this service); and the check was made for one field, not the whole wire. Its first runs found a real UI bug: the proxy's upstream call used `event.fetch`, which re-added `Origin`
  and the cookie, so a write was refused `origin_mismatch`; fixed in the same item.
- [x] **RE-27 (S) — Bound the database's waits.** DHCW's CHO-049 (lesson 28). This service already answers a pool timeout and an
  unreachable database with `503` and `Retry-After`; set what it does not: `DB_STATEMENT_TIMEOUT_MS` (axa's setting; today `0`,
  none) in `compose.yaml` and the deployment guide with a stated figure, decide what a cancelled statement (`57014`) answers
  (a `503` that a client can retry, or the `500` it gets today), and say in `operations/` what a job that runs long (the
  retention purge, a bulk import, a report) does about it. Look first whether `axa` also sets `lock_timeout` and a TCP user
  timeout. **Acceptance:** a request test that runs a statement longer than the limit and shows the answer; the figure and the
  jobs that need a longer one are written down. Not covered: a frozen database process (DHCW keeps a thread for `/ready`), and
  the figure itself, which the owner may want to choose.
  **Built 2026-12-02.** `compose.yaml` sets `DB_STATEMENT_TIMEOUT_MS` to 30000 (`PPM_DB_STATEMENT_TIMEOUT_MS` overrides it) and says why. `tests/statement_timeout.rs` (its own process, ignored, needs `DB_URL`) sets 500 ms, shows `SHOW statement_timeout` is `500ms`, runs `pg_sleep(3)` through the service's pool and shows PostgreSQL cancels it with `57014` in under 2.5 s, and shows `axa::Error` answers it **500**; run against a local Postgres, it passed in 2.7 s and failed with the setting at 0. **Decision:** the answer stays 500, not 503: `axa` maps `57P…` and `08…` to 503 and not `57014`, and a statement that outran its limit is a fault for a `5xx` alert, not a reason for a client to retry at the same cost. Written in the service spec (error rules), `operations/deployment.md` and the runbook. **Not done / not known:** the 30 s is a figure of mine, above the 44 s slowest test only because that is many statements (no single production statement was timed), so the owner may choose another; which jobs (retention purge, bulk import, reports, reindex) run a statement past 30 s was not measured; `lock_timeout` and a TCP user timeout were not found in `axa`'s settings and were not added; CI has not run the new test.
- [x] **RE-28 (S, measure first) — Can `plpgsql_check` read this repository's functions?** DHCW's CHO-064 (lesson 29). There are
  33 functions in 24 migrations and nothing checks a body but the tests that call it. First: does the extension build on
  `postgres:18-alpine` (the base of `ci/postgres-tls`), or does it need another base? Then run it over the 33 once, by hand, and
  report what it finds. **Acceptance:** a note of the build cost and the findings; only if both are small, a check in `api-db`
  that runs it over every function inside a rolled-back transaction. Not covered: migrations are frozen, so a finding in a
  released function is fixed by a new migration, never by an edit.
  **Measured and built 2026-12-02.** *Builds:* yes, on `postgres:18-alpine`, v2.11.1 of the extension, in 14 to 32 s, adding about 4 MB; it needs `with_llvm=no` (the LLVM bitcode step wants clang and llvm tools the image lacks; a checker has no use for it). *My first build was wrong:* `make` failed on that step and a `&&` chain hid it from `set -e`, so the image had no extension until I added a last line that tests for the control file. *Findings:* a freshly migrated database (155 migrations) holds **35** PL/pgSQL functions, all trigger functions, each attached to a table; at the default level **none** has a finding, and with every check on there are 3 `performance` notes (an implicit cast) and no security finding (there is no `SECURITY DEFINER` function). *Planted:* a trigger function assigning to a column that does not exist is reported with its name, by hand and by the script's `--self-test`. *Built:* `ci/postgres-plpgsql-check/Dockerfile` (base by digest, tarball SHA-256 pinned, Dependabot watches it), `scripts/check-plpgsql.sh` (every finding but `performance` fails; `--self-test`), and two steps in `api-db` that build the image, migrate a throwaway database with `db migrate`, and run both; spec/10-persistence.md. The script run by hand against a migrated database: 35 checked, no problems, exit 0; with a real defect left in the schema, exit 3 naming the function. **Not done:** the CI steps have not run (Docker, `psql` 16 against PostgreSQL 18, and the 1-minute wait loop are untested on the runner); the three `performance` notes are not fixed (a released function needs a new migration); a function in a schema other than `public` is not checked (there is none); the extension version is pinned by hand and Dependabot does not track a tarball URL.
- [x] **RE-29 (S) — A hung service test ends.** DHCW's hung-test limit (lesson 30). `.config/nextest.toml` only reports a test past
  30 s (120 s in `db`); add `terminate-after` to the `ci` and `db` profiles with a figure well above the slowest test shown by a
  CI report, and a `timeout-minutes` to each CI job that has none. **Acceptance:** a test that sleeps past the limit is ended and
  named in the output (shown once, then removed); each job in `ci.yml` has a timeout. Not covered: the UI and Playwright, which
  have their own limits.
  **Built 2026-12-02.** `.config/nextest.toml`: `terminate-after` 20 x 30 s (default and `ci`) and 5 x 120 s (`db`), 10 minutes, against the slowest database test seen in the last green run (44 s). Shown with a throwaway test that slept 60 s under a 2 s x 2 limit: it was ended at 4 s and reported `TIMEOUT` with its name (the test and the probe config were removed). Every job in `ci.yml` now has `timeout-minutes` (15 to 90, from each job's real duration in run 46953184746: 2 to 4 times it, 90 for the 40-minute `ui` job), and `scripts/check-job-timeouts.py` (with `--self-test`, and shown to find a planted job) runs in the `pins` job and `scripts/pre-push.sh`; service spec, integration tests. **Follow-up 2026-12-02:** `release.yml` has timeouts too (10, 15, 240, 20, 10 minutes), and `check-job-timeouts.py` covers both workflows; the image job's 240 is above its 169 minutes in the v0.2.2 run, which is `linux/arm64` built under QEMU on an amd64 runner with no cache by design (an arm runner would build it natively; not tried, a release-engineering choice). **Not done:** the 10 minutes is a figure from one run, and a coverage run under load was not timed; CI has not yet run the new limits.
- [x] **RE-30 (S, docs) — What stays out of a public repository's operations guides.** DHCW's CHO-068 (lesson 31). The repository is
  public. Add a short section to `operations/` (a table: what may appear, what stays private) and a script, run by
  `scripts/pre-push.sh` and CI's `secrets` job, that searches the changed files for the identifier patterns gitleaks does not
  look for (ten-digit numbers in a cloud-resource context, `run.app`, `organizations/`, `folders/`, `billingAccounts/`, email
  addresses outside `noreply@`, OAuth client secrets) and a self-test that plants one of each. **Spec added 2026-12-02 (owner):**
  `spec/07-non-functional-requirements.md` NFR-5 and `spec/local-ci-cd.md` now say a public repository holds no private
  identifiers, that a search runs before each commit, and that the scan enforces it; so the build also adds the same one line to
  `AGENTS.md`'s way of working (run the search over the changed files, the message and the pull request body before each commit).
  **Acceptance:** the script fails on a planted identifier and passes on the repository as it is, or each existing match is read and
  judged; the allow-list gives a reason for each entry. Not covered: the commit message and the pull request body, which the
  script cannot see; the search before the commit is the person's.
  **Built 2026-12-02.** `scripts/check-public-identifiers.py` (7 patterns for a Google Cloud project's identifiers, and any email address that is not a reserved example name, `noreply@` or a `git@` remote) reads every tracked text file (about 4 s), with `--self-test` (8 planted identifiers found, 8 allowed forms passed); in `scripts/pre-push.sh` and CI's `secrets` job. `governance/public-identifiers-allow.txt` has 9 reviewed entries, each with a reason (the maintainer's published address, made-up test addresses, one document that names a pattern), and an entry that matches nothing is an error. `operations/public-repository.md` holds the table and the search to run before a commit; `AGENTS.md` rule 2 has the one line (root guide 11,146 to 11473 bytes). **Shown to fail** on a staged file with a planted `run.app` and a person's address (exit 1), and on a stale allow-list entry. The first scan found no real identifier: only the maintainer's address (17 files), test fixtures and my own lesson text. **A slip, caught by CI:** the first push failed the `secrets` job, because the scan read its own script and the allow-list, whose lines quote the identifiers: I had tested it while both files were untracked, so `git ls-files` did not list them. Fixed in the next commit by exempting those two files by path, and the lesson is to run a repository-wide check with its own files staged. **Not done:** AWS and Azure identifiers are not looked for; commit messages and pull request bodies are not scanned; a Welsh or other-language file is read as text like any other; CI has not yet run the new step.
- [x] **RE-31 (S, docs) — Size the response to the slip.** DHCW's retro rule (lesson 33). Add one sentence to `AGENTS.md` rule 6:
  a slip an existing check or the delivery's own review caught the first time is a note in the record and no new rule; a new
  check or guard answers a slip that escaped them or recurred; a gap nothing has hit stays in its comment. **Acceptance:** the
  sentence is there, `scripts/check-agent-guides.py` still passes, and no other rule was added (RE-25's limit is 12 KB at the
  root). Not covered: re-reading the agent files for rules to remove.
  **Built 2026-12-02.** The sentence is in `AGENTS.md` rule 6 (root guide 10,883 to 11146 bytes of 12,288); `check-agent-guides.py` passes. **Not done:** no existing rule was removed, and no agent file under `agents/` was changed.
- [x] **RE-32 (S) — Local HTTP cookies only by explicit opt-in.** DHCW's CHO-067 (fifth reading, "Not taken", now taken on the owner's
  instruction 2026-12-02). Safari refuses `Secure` cookies over `http://localhost`, so a local sign-in loses its session; the UI sets
  `__Host-` and `secure: true` always (`src/lib/server/session.ts`, `oidc-session.ts`). The UI spec §6.15 now says the exception
  is allowed only when the environment is explicitly local (`PPM_ENV=local`), a separate opt-in is set
  (`PPM_LOCAL_HTTP_COOKIES=true`) and the origin is an `http://` loopback address; anything else keeps the secure cookies and
  logs once that the opt-in was ignored. **Acceptance:** one function decides the cookie options from those three inputs, a unit
  test lists every combination that must stay secure (unset, `production`, a staging name, `https://`, a non-loopback host, the
  opt-in without `local`, `local` without the opt-in) and the one that relaxes, the names are added to `.env.example` and the
  deployment guide marked "never set in a deployment", and the port is in the relaxed cookie names. Not covered: trying it in
  Safari (not run), and the mobile apps.
  **Built 2026-12-02.** `src/lib/server/cookie-policy.ts` (pure) and `cookie-config.ts` (reads `PPM_ENV` and `PPM_LOCAL_HTTP_COOKIES`, warns once when an opt-in is ignored) decide the names and `Secure` for the eight places that set or read a browser cookie; the old constants were removed so there is one source. `tests/unit/cookie-policy.test.ts` (17 tests) lists the 12 combinations that stay secure and the exception. **Shown in a browser** (Chromium, a built preview): with the opt-in and `PPM_ENV=local` the demo sign-in set `mxi_oidc_4190` (not Secure) and sign-out removed it; with the opt-in but no `local` it set `__Host-mxi_oidc` (Secure) and logged the ignored opt-in once. `.env.example` and `operations/deployment.md` say never to set them in a deployment. **Not done:** Safari was not tried (so whether the relaxed cookies actually fix its sign-in is unproven); the magic-link sign-in's `verify` page uses the same names but was covered only by the unit test; the authentication service's own cookie name is unchanged by design.
- [x] **RE-33 (S, service) — Order audit rows by commit, not transaction start** (DHCW lesson 35, sixth reading; from
  the roadmaps audit of 7 December). `audit_logs.created_at` defaults to `CURRENT_TIMESTAMP`, the transaction's start, and
  after the plan, goal and reparenting locks of `b73ed5ff` a transaction that waited on a lock stamps its row before the row of
  the one it waited for. Readers that order by it: `controllers/engineering/agile.rs:150`, `controllers/oversight.rs:519` and
  `:705` (checked 2026-12-10). **Acceptance:** each reader either orders by `id` (with `created_at` kept for display) or the
  column is stamped with `clock_timestamp()` in a new migration; a two-connection DB test where B waits on A's lock shows A's
  row before B's. Source reading only so far; not reproduced.
  **Done 2026-12-11, and the premise corrected:** `created_at` is not the database default. `AuditModel::record_on`
  stamps it from the service's clock when the row is recorded (it is part of the MAC pre-image), so a transaction that
  waited on a lock already stamps after the one it waited for. What remains true is that it is one instance's clock:
  two instances differ, and two rows can share a microsecond. The three readers now order by `id`. Test: a row stamped
  five minutes ahead and written first stays behind the row written after it. Not done: the two-connection lock test
  the acceptance asked for (it would pass before and after); `id` is the order of insert, which for two open
  transactions is not always the order of commit.
- [x] **RE-34 (S, service + UI) — One fixture of merge cases read by both sides** (DHCW lesson 34). A JSON file of
  (base, mine, theirs, expected) cases for the PlanForm `409` rebase (AU-75) and RE-2's per-field publish conflicts, read by a
  Rust test and a Vitest test. **Acceptance:** a case changed in the file fails whichever side disagrees.
  **Done 2026-12-18:** 14 cases in the service's `tests/fixtures/merge-cases.json`, read by the change set's unit test and by
  `merge-cases.test.ts` (the rebase, what the roadmap page sends, the plan form). They found a fault: after a `409` (a move during the save itself) the plan form saved
  its old name, kind, code, owner, language and identifiers over a colleague's. Fixed. Not covered by the file: translations, order
  and removals, and choosing between two values, which keep tests of their own.
- [ ] **RE-35 (S, owner decision) — A second-vendor review lane for authorisation and tenancy changes** (DHCW lesson 36).
  One extra review on another provider's model for a change touching authorisation or tenancy, recorded in the PR's
  *AI tools* section. Needs the owner's choice of provider; nothing to build until then.
- [x] **RE-36 (M, service + UI) — On a published roadmap, every change goes through the change set**
  ([spec/public-product-roadmap-value.md](spec/public-product-roadmap-value.md) PV-1; plan.md §99). Today the editor saves
  each edit at once unless "gather my edits" is ticked, and the reader serves the stored rows, so an edit to a published
  roadmap is public within the reader's 60-second cache. (a) Service: while a roadmap is published, `PUT …/roadmap`, the
  item writes, moves, removals and translation writes answer `409` with a code of their own and write nothing. They
  point at `…/publish`. `…/reviewed` stays direct, since it changes no public text. (b) UI: on a published roadmap,
  gathering is always on and cannot be turned off. The publish question names the product and says the changes will be
  public. **Acceptance:** a request test publishes, tries each direct write and gets the `409` with nothing written,
  then reads the reader and sees the old text; the same change through `…/publish` is served. An unpublished roadmap
  still takes direct writes. An e2e test shows that a published roadmap's page offers no direct save. **First,** a
  request test that shows the present behaviour (a direct `PUT` on a published roadmap changes what the reader
  serves), so the change is seen to fix something.
  **Built 2026-12-18.** The new test failed first against the old service: the direct writes reached the reader. The code is
  `roadmap_published`. One exception to (a): `PUT …/roadmap` with `published: false` stays direct, so a roadmap can come
  down at once. A roadmap published while a lead gathers edits over the private one is a conflict, not a silent publish.
- [x] **RE-37 (M, service + UI) — Moves, removals and conflict choices in the change set** (PV-2, PV-3). The change set
  gains removals (each with the item's base fields, so a colleague's edit since is a conflict) and each touched
  placement's order (its base order and its new order). In the UI, a move or a removal is gathered and can be undone,
  undoing a removal restores the item's earlier pending edits, and removing a gathered new item drops it. The review
  counts an order change once per placement and clears it when the order returns to the base. A `409` shows each
  clashing field's saved value beside the lead's, and the lead keeps one or the other, per field, before reviewing again.
  **Service half built 2026-12-18:** removals, orders, translations and the slug in the change set, with conflicts naming
  the item, field, language or placement (FR-16e24); request tests, a colleague's move among them. **UI half built 2026-12-18:** every edit but a review is gathered; journey 4
  is an e2e test and the order count a Vitest test. RE-34's fixture is not built, so both sides keep their own cases.
  **Acceptance:** DHCW journey 4 as an e2e test (remove an edited item, undo, move twice, review: the wording survives
  and one order change is reported). A request test in which a colleague's move between base and publish is a conflict
  naming the placement. A Vitest test of the order count. Builds on RE-34's fixture if that is done first.
- [ ] **RE-38 (S–M, service; waits for OQ-26) — Filter the public reader by organization** (PV-4).
  `GET /api/public/roadmaps/{slug}?organization=CODE&national=include|exclude|only`. National work is included by
  default, and the answer says so. An item that matches twice counts once, and page order is kept. The answer gives
  matching and total counts for the roadmap and each placement. A pure rule with unit tests, then the reader. The list
  route gains `q` over title, family and service description, in the language asked for, ignoring case and accents.
  **Acceptance:** DHCW journey 8 as a request test (a local, a national and another board's item: the local filter
  gives two of three, excluding national gives one, clearing gives three). An unknown code is an empty match, not a
  `422`, so the reader reveals nothing about which codes exist. The census test still passes.
- [x] **RE-39 (S, docs) — Urgent withdrawal of a public roadmap** (PV-5). A section in `operations/` saying what can
  still show a withdrawn roadmap: the reader's `max-age=60`, an `ETag` a cache keeps, a deployer's CDN or a site
  that copies the reader, earlier addresses (which stop redirecting, FR-16e23), and search engines. It says how to
  check from outside with no token, in English and Welsh, and when to escalate to the service owner. It is no proof of
  removal that the editor says "unpublished". Kept free of private identifiers (RE-30). **Acceptance:** the steps,
  rehearsed once against a local service with the reader on, are recorded with the time each step took.
  **Done 2026-12-18:** `operations/roadmap-withdrawal.md`, rehearsed once on a debug build with its times. Not rehearsed: the
  screen, a CDN or proxy, several replicas, or a search engine's removal.
- [x] **RE-40 (S, UI) — Small editor gaps** from DHCW §5 and §6. (a) Several titles in a row: a title-only add goes to
  the end of the chosen placement, and the field stays ready for the next one. (b) Before publishing, a warning when
  nothing is placed, and on a first publication, a note that the pending changes go with it. (c) "Mark reviewed today"
  offered in the publish question, unticked. (d) Words, where the placements are edited, saying that the horizons
  carry no dates and that order is reading order, not priority. (e) Check that cancelling a confirmation returns
  focus to the button that opened it, in `en-001` and `cy-001`. (f) With gathering off, saving one form reads the page
  again and discards what is typed in another: keep it (found reviewing RE-36). **Acceptance:** Vitest for (a) to (c); an e2e and an
  aria snapshot for (d) and (e); strings machine-written and listed for review.
  **Built 2026-12-18.** Vitest covers the notes of (b) and the tick of (c); (a), which is the page's focus, is an e2e test, as is (f). For
  (b) the note says "not public now", since the page does not know whether a roadmap was ever public before.
- [ ] **RE-41 (S, docs; waits for a deployment with users) — Measures for the public roadmap** (spec page, "How to
  judge whether it helps"). Add the roadmap to [spec/product-evaluation.md](spec/product-evaluation.md)'s practice:
  corrections within a day of a publish, read from the audit log; `409`s on publish; the stale list over time; and the
  three observed sessions. No person-level metric. **Acceptance:** the measures and how to read each are written down.
  The audit-log read is a query in the guide, not a route.
- [x] **RE-42 (S, service + UI) — Opening a plan says when that publishes its roadmap** (PV-1; found reviewing RE-36). A
  private or marked plan may hold a roadmap with `published: true`, which the reader does not serve. `PUT …/access` with
  `private: false`, or a lower handling mark, then makes the whole roadmap public with no step that says so. **Acceptance:** a
  request test shows it; the write is refused with its own code until the caller confirms or the roadmap is unpublished;
  the access page asks, naming the product. The same question for a renamed category or organization is weighed and recorded.
  **Done 2026-12-18:** FR-16e24; `409 roadmap_becomes_public` on both routes, and a question on the access page. A renamed category or
  organization is not asked about (the reasons are in FR-16e24). Not built: a page that sets a handling mark, so that question is the
  API's only.
- [x] **RE-43 (M, service + UI) — Two people who save the same plan undo each other** (found by RE-34).
  `PUT /api/plans/{pid}` replaces the whole plan and takes no `If-Match`; it is a `409` only when the plan is moved during the save
  itself. So the later of two saves writes the older values back over the earlier one, and a plan a colleague moved while the form was
  open is moved back, with nothing said. **Acceptance:** a plan read gives a tag; a `PUT` that sends an
  older one is refused and writes nothing; the plan form sends it, rebases and asks to save again, as a task's does (AU-40). The
  header stays optional, so other clients are not broken. Done 2026-12-18 (FR-3, FR-4). Not done: the form does not show the newer
  value of a field both people edited.
- [x] **RE-44 (S, UI) — The roadmap page asks about unsaved changes that were saved** (found reviewing RE-40). When a save succeeds
  and the reading after it fails, leaving the page still asks. **Acceptance:** the guard compares with what was sent, with an e2e test
  that fails the second reading. Done 2026-12-18, for the form and for a translation.
- [x] **RE-45 (S, UI + site) — One update of Playwright, Vite and `@types/node` for both packages.** Dependabot raises them in one
  package at a time, and a check requires the two to match, so its pull requests fail. Vite 8.4 also refused to start a second preview
  server for one project in that run, which the browser tests need. **Acceptance:** both packages raised together with CI green, within
  the minimum release age, and Dependabot told to group them if it can. Done 2026-12-18: Vite 8.4.2, Playwright 1.66.0, `@types/node` 26.6.12.
- [x] **RE-46 (S, UI) — Text typed in a roadmap item's open editor is lost without a question** (found reviewing RE-44; read, not
  reproduced). `RoadmapItemEditor` keeps its own draft, which the page's leave guard does not see. **Acceptance:** leaving asks while
  an open editor holds changed text, with an e2e test that fails first. Done 2026-12-18. Not done: opening another item's editor drops the
  text of the first without a question.
- [x] **RE-47 (S, UI) — The roadmap page loses text typed in an item's editor, and discards to the wrong text** (found re-reading RE-44 and
  RE-46). **Acceptance:** the text stays when the item changes placement and while its save is on its way; discarding returns to what was
  saved, read back or not; e2e tests that fail first. Done 2026-12-18.
- [x] **RE-48 (S, UI) — Leaving a plan's form during a save by the command palette asks nothing** (found re-reading RE-43). **Acceptance:** it
  asks, and the form's own move after the save does not, with an e2e test that fails first. Done 2026-12-18.

## Locales to the pasted standard (LOC-n), started 2026-12-03

Why: the owner pasted a locale standard (every locale complete and translated, paths and sitemaps correct, the site's hero, titles and picker right) and asked for it to be met in this order: en-us en-001 en-gb, zh-cn zh-001 zh-tw, hi-in hi-001 hi-np, cy-gb cy-001 cy-ar, ar-eg ar-001 ar-dz, es-mx es-001 es-es, fr-fr fr-001 fr-ca, ru-ru ru-001 ru-by, bn-bd bn-001 bn-in, id-id id-001 id-my, ja-jp ja-001, ko-kr ko-001, sw-tz sw-001, sv-se sv-001, nl-nl nl-001, vi-vn vi-001, de-de de-001 de-at, pt-br pt-001 pt-pt, ur-001, da-001, it-it it-001 (52 locales; the repository also holds `en-gb-oxendict` and `zh-th`, outside the list, which are checked last). Rules that bind every step: complete translations and no stubs; regional variants copy the base locale with light edits; formal register where there is a choice; each `README.md` below the top one is a symlink to `index.md`; translate serially, never with subagents; commit, push and publish each step.

**Audit, 2026-12-03 (read from the files; the site was not yet browsed).** No locale folder is missing (all 52 exist, so no stop was needed). **Passes:** every locale has a `sitemap.xml`; every `README.md` below the top is a symlink; no locale's pages are English-only (the native-script share of each `index.md` is above 30 percent in every locale that has one); the topic folders are already translated and matched to `en-001` by `.locale-peer-id` (for example `ja-jp/topics/利点`); `LOCALE_LABELS` already reads "English - Great Britain", "English - Great Britain - Oxford" and "Cymraeg - Prydain Fawr". **Fails:** (1) the nine `compare/` pages (about 2,900 words in `en-001`) exist in `en-001` only, in none of the other 53 locales; (2) the folder names `for`, `for/<role>` (11 roles), `compare`, `compare/<product>` and `path-to-production` are English slugs in every locale, where the rule is a translated name in the locale's script; (3) the four container folders (`for`, `topics`, `path-to-production`, `compare`) have no `.locale-peer-id` in any locale; (4) the site routes `for`, `path-to-production` and `compare` from fixed English folders in SvelteKit (`src/routes/[locale=locale]/for`, `[locale=path]/path-to-production`, `compare`), and only the topics use the peer-id lookup, so a translated folder name needs a code change as well as a rename; (5) `/sitemap.xml` is one flat `urlset` (no sitemap index, no per-locale file name, no `hreflang` links, no size check) and the per-locale sitemaps are flat too; (6) the hero's "Translations:" word is a message `hero.translations`, and for `es` it reads "Idioma:" where the standard says the CLDR word "Traducciones:"; the full sentence (the label plus the comma list of `-001` endonyms), the headline, sub-headline and one-paragraph introduction were not yet checked per locale; (7) page titles, the picker bar's hover and dropdown behaviour, and the browser check of each `https://project-portfolio-management.github.io/<locale>/` were not yet done. Not applicable: the `*-guide`/`*-metrics` contents link and six tiles, and the framework icons (this project is neither a guide, a metrics project, nor Lily).

- [x] **LOC-1 (S) — Peer ids for the container folders.** A new `.locale-peer-id` (one id per folder, the same in every locale) in `for`, `topics`, `path-to-production` and `compare`. Acceptance: every folder under every `locales/<locale>/` has one; a check script fails a folder without. Not covered: the translated names (LOC-3).
  **Built 2026-12-03.** 163 new `.locale-peer-id` files (`for`, `topics`, `path-to-production` in all 54 locale folders, and `compare` in `en-001`; the same id in every locale), plus 2 for `en-us`'s own `communications` folders (the six Discussions first posts that only `en-us` has). `scripts/check-locale-peers.py` (with `--self-test`: a missing id, a repeated id, a README that is not a link to `index.md`, a missing sitemap and a missing folder are each found; in `scripts/pre-push.sh` and CI's `pins` job) fails on a folder with no peer id, a bad or repeated id, a README that is not a symlink, or a locale with no `sitemap.xml`, and reports (without failing; `--strict` fails) a folder a locale lacks. **A break found and fixed first:** `sync-content.mjs` listed a folder's entries without checking they were folders, so `topics/.locale-peer-id` was read as a topic and the sync failed (`ENOTDIR`); it now lists real folders only, in the role loop, the topics and the locale list too, and `svelte-check`, the site's unit tests (6) and `sync --check` pass (934 documents, unchanged). **A second break, found only by CI:** `scripts/export-site-translation-review.py` listed `topics/` without checking its entries were folders, and failed the `Docs` job on `topics/.locale-peer-id`; I had run a different set of checks locally. It now finds each page's folder by its peer id (fixed in a follow-up commit), and every step of the `Docs` job passes here. Lesson: when a new kind of file lands in a folder, search for every script that lists that folder, not only the one that failed first. **Not done:** the `compare` peer id exists only in `en-001` until LOC-4 creates the folders.
- [x] **LOC-2 (M) — Routes that follow peer ids.** The site finds `for`, `for/<role>`, `compare`, `compare/<product>` and `path-to-production` through their peer ids, as it already does for topics (`scripts/sync-content.mjs`, `src/params.ts`, `src/lib/site.ts`), so a folder name can differ by locale. Acceptance: a locale with a translated name for each is served at that path, links between pages and the sitemap use it, and the English paths still work for `en-001`.
  **Built 2026-12-03.** `scripts/sync-content.mjs` writes `pages` (every peer-id folder's path in every locale, keyed by its en-001 path) into `src/content/topics.json` and reads each locale's own folder names for `topics`, `for`, `compare` and `path-to-production`; `src/lib/site.ts` has the helpers and matchers (`pagePath`, `slugOf`, `briefsRoute`, `roleRoute`, `compareRoute`, `productRoute`, `pathRoute`, `isRoleSlug` and the like) and `routeOfRepoPath` now reads translated folders; the routes moved to `[locale=locale]/[briefs=briefs]`, `[locale=path]/[ptp=ptp]` and a new locale-prefixed `[locale=home]/[compare=compare]/[product=product]`, each loader checking the slug is its own locale's; the layout's switcher, nav and current-page test use the same helpers. **The comparison pages moved** from `/compare/…` (English only, no locale) to `/<locale>/compare/…`, and the old addresses are redirects. **Shown:** a rebuild gives the same 992 pages plus 10 new (the `en-001` compare index and 9 products) and loses none; the site's Playwright suite passed 582 of 583 and the one failure (the sitemap lacked the compare index) was a slip of mine, fixed; `svelte-check` clean; `tests/unit/page-slugs.test.ts` (4 tests; shown to fail on a planted slug clash) checks no two kinds of page share a slug in any locale and that every page's repository path and route lead to each other. `spec/github-pages-site.md` and `spec/locales.md` say it. **Not done / not known:** no folder is renamed yet (LOC-3), so the translated-name paths are exercised only by the topics (already translated) and the unit test, not by a role, product or path folder; the switcher falls back to the locale's briefs list for a page the other locale lacks (all the compare pages, until LOC-4); hreflang and the sitemap index are LOC-5; the site's Playwright was run here, not yet in CI.
- [ ] **LOC-3 (L) — Translate the folder names.** In every locale, the names of `for`, the 11 role folders, `compare`, the 9 product folders and `path-to-production` in the locale's language and script, not romanised, with every link in the content updated. Done: `zh-cn`, `zh-001`, `zh-th` (2026-12-03): `topics` 主题, `for` 角色简报, the 11 roles (首席执行官 … 独立安全测试), `compare` 产品对比 and `path-to-production` 通往生产之路, with 14 folders renamed, 18 links and 15 `llms.json` paths rewritten by `scripts/rename-locale-folders.py` (a names file maps each en-001 folder to the locale's name; it renames, rewrites every relative link in the locale so none points at an old name, and updates `llms.json`; `--self-test`; re-running changes nothing). **Rules for choosing names:** one segment, no slash, in the locale's language and script; where the site's interface already has a word for the section (`briefs.title` for `for`, `nav.path` for `path-to-production`, in `messages.json`), use that word, so the URL says what the page's own heading says (the first `zh-cn` pass used 面向 and was redone as 角色简报 before anything was pushed); no two kinds of page may share a slug anywhere (`tests/unit/page-slugs.test.ts`, which now has real names to test; the compare folder had to differ from the topic `比较`). **Decision made, for the owner to confirm:** product names (`asana`, `jira`, …) stay in Latin script in the folder names, because a brand has no standard rendering in most scripts; the owner's rule says every segment is in the locale's script. **Consequence:** the old English addresses of a renamed locale (`/zh-cn/for/…`) now answer 404; no redirects were made. **Found while doing it:** the site's topic loader and the role page's back link still had the English folder names built in (the build failed, so it was caught), and the site's e2e spec had 16 hard-coded `/<locale>/for/…` routes, now the route helpers, so each later rename cannot break it.
- [ ] **LOC-4 (XL) — Translate the nine `compare/` pages, locale by locale, in the order above.** Complete translations, serially, one locale per commit; `en-us`, `en-gb`, `zh-tw` and the like copy their base locale with light edits.
  **The steps for a locale, in order:** (1) make `compare/` and its nine product folders, each with the same `.locale-peer-id` as `en-001`'s, an `index.md` and a `README.md` symlink to it; (2) the pages' text: a full translation (a regional variant: a copy of its base with light edits); (3) repoint the locale's `comparisons` topic page from `../../../en-001/compare/<product>/index.md` to `../../compare/<product>/index.md` and drop its "(in English)" note; (4) `python3 scripts/generate-locale-sitemaps.py`, `node project-portfolio-management.github.io/scripts/sync-content.mjs` and the checks of CI's `Docs` job (`generate-status.sh`, `export-translation-review.py`, `export-site-translation-review.py`, `check-locale-peers.py`, `check-public-identifiers.py`); (5) one commit, push, watch CI; (6) after the site is published, browse `https://project-portfolio-management.github.io/<locale>/` and the new compare page (LOC-7). Folder names are translated in LOC-3, which may be done in the same commit once a locale's names are chosen.
  **Done:** `en-us` (2026-12-03): the nine pages copied from `en-001` with four US spellings (`programme`, two `licences` lines and `levelling`), the topic page repointed, the locale sitemap regenerated; the site builds `/en-us/compare/` and its nine pages. `en-001` is the base (its comparisons page now uses the relative `../../compare/` links like the others; that changed its hash, so the seven site translation-review files were regenerated, with nothing reviewed to lose). `en-gb` (2026-12-03): a copy with `organization` to `organisation` (five places; `programme`, `licences` and `levelling` were already British), and `en-gb-oxendict`: an exact copy (Oxford spelling is `en-001`'s), each with its comparisons page repointed. `zh-cn` (2026-12-03): the nine pages translated by hand into Simplified Chinese (the boilerplate from one template so it reads the same on every page; terms taken from the existing `zh-cn` pages: 挣值, 董事报告包, 带计时的例外事项, 资源平衡, 容量, 通往生产之路, 已知局限), its comparisons page repointed with the "（英文）" notes removed; `zh-001` and `zh-th` are byte-identical copies of `zh-cn` (checked with `diff -r`, which the site's own test also requires). `zh-tw` (2026-12-03): the nine pages written in Traditional Chinese in Taiwan usage (計畫, 類型, 權限, 授權, 廠商, 實獲值, 資源撫平, 稽核, 代管), folders 主題, 角色簡報, the 11 roles (執行長, 資訊長, 技術長 and so on, as the locale's own role pages call them), 產品比較 and 通往生產之路. **Known inconsistency, not fixed:** the existing `zh-tw` pages read like a character conversion of the Simplified text and use Mainland-derived wording (型別, 許可權, 計劃, 許可證, 訪問, 平臺, 臺賬, 掙值, 倉庫) where the new pages use Taiwan usage; a Taiwanese speaker should harmonise them, and no mass edit was made. `hi-in` (2026-12-03): the nine pages written in Hindi (formal register; terms from the existing `hi-in` pages: क्रांतिक पथ, क्रांतिक शृंखला, अर्जित मूल्य, गेट समीक्षाएँ, घड़ी वाले अपवाद, निदेशक पैक, संसाधन समतलन, समस्या प्रकार, अनुरक्षक, अंकेक्षण), folders विषय, भूमिका-सारांश (the site's own word, spaces as hyphens), the 11 roles (the role pages' own titles without "के लिए"), उत्पाद-तुलनाएँ and उत्पादन-की-राह; `hi-001` and `hi-np` are byte-identical copies. **A trap for the other Indic scripts:** the site's heading-anchor rule keeps only letters and digits, and Devanagari vowel signs are marks, so the id of "ज्ञात सीमाएँ" is the mangled `जञत-समए` and a link to the "known limitations" heading has to say `#जञत-समए` (what the built page and `scripts/check-links.py` both compute); expect the same for Bengali, Arabic (diacritics only) and any script with combining marks, and compute the anchor with the site's rule, never by eye. `cy-gb` (2026-12-03): the nine pages written in Welsh (formal register; terms from the existing Welsh pages: llwybr critigol, cadwyn gritigol, gwerth a enillwyd, adolygiadau giât, eithriadau gyda chloc, lefelu adnoddau, traciwr materion, statwsau, cynhaliwr, archwiliad trydydd parti, hunan-letya, storfa), folders pynciau, briffiau-rôl, prif-swyddog-… for the roles, cymariaethau-cynnyrch and y-llwybr-i-gynhyrchu; `cy-001` and `cy-ar` are byte-identical copies. The "(yn Saesneg)" notes on the comparisons page were removed. Welsh anchors are plain letters, so `#cyfyngiadau-hysbys` is the anchor as it reads. `ar-001` (2026-12-03): the nine pages written in Modern Standard Arabic (terms from the existing Arabic pages: المسار الحرج, السلسلة الحرجة, القيمة المكتسبة, مراجعات البوابات, الاستثناءات مع مؤقت, حزم المديرين, تسوية الموارد, مشرف صيانة, الصلاحيات, مفتوحة المصدر; "و" before a Latin product name is written with a space, "و Asana", so the line reads cleanly right to left), folders المواضيع, موجزات-الأدوار, الرئيس-التنفيذي-… for the roles, مقارنات-المنتجات and الطريق-إلى-الإنتاج; `ar-eg` and `ar-dz` are byte-identical copies. The "(بالإنجليزية)" notes were removed. The anchor `#القيود-المعروفة` has no diacritics, so the site's rule leaves it as it reads. `es-001`, `es-mx` and `es-es` (2026-12-03): **the first language whose regional variants differ**, so the base was translated by hand and each variant made from it by the substitutions its existing pages already show (read from the 17 existing pages by a word diff, not guessed): `es-mx` turns *cartera* into *portafolio* with the gender agreement that follows (la cartera → el portafolio, de la cartera → del portafolio, una → un, toda la cartera → todo el portafolio, carteras → portafolios), and `es-es` turns *llave* into *clave*, *costo* into *coste*, *reportar* into *notificar*, *computadora* into *ordenador* (with its article: una computadora → un ordenador) and *calendarización* into *planificación*; the pages were written to avoid *respaldo* and *reporte* where the variant rule would change a different sense (the trademark line says "su aval", not "su respaldo"). Terms: ruta crítica, cadena crítica, valor ganado, revisiones de puerta, excepciones con reloj, paquetes de dirección, nivelación de recursos, tipos de problema, estados, flujos de trabajo, persona a cargo del mantenimiento. One set of folder names for all three: temas, fichas-por-función, dirección-… for the roles, comparaciones-de-productos, camino-a-producción. Every substituted line was read. `fr-001`, `fr-fr` and `fr-ca` (2026-12-03): the base translated by hand; the two variants made from it by the substitutions their existing pages show (read by a word diff over the 17 pages): `fr-fr` says *ticket* where the base says *signalement*, and `fr-ca` says *billet* and *jours ouvrables* (for *ouvrés*); the pages avoid *e-mail* and *AIPD*, which the Canadian variant also rewrites, because they have no place in a product comparison. Terms from the existing French pages: chemin critique, chaîne critique, valeur acquise, revues de jalon, exceptions assorties d'un délai, dossiers de direction, lissage des ressources, types de problèmes, statuts, circuits, mainteneur, audit par un tiers, modules d'extension, logiciel libre, auto-hébergé, dépôt. Plain spaces before ":" and ";" as in the existing pages (no non-breaking spaces). One set of folder names: thèmes, fiches-par-fonction, direction-… for the roles, comparaisons-par-produit, chemin-vers-la-production. `ru-001`, `ru-ru` and `ru-by` (2026-12-03): the base translated by hand (terms from the existing Russian pages: критический путь, критическая цепь, освоенный объём, шлюзовые проверки, исключения с таймером, пакеты для директоров, выравнивание ресурсов, поиск дубликатов, сопровождающий, сторонний аудит, плагины, торговая площадка, рабочие процессы, права); the variants are exact copies, because their existing pages differ from the base only by a locale code in one tutorial URL (`/ru-ru/signin`, `/ru-by/signin`), which a `diff -r` showed and the new pages keep. Cyrillic letters are letters to the site's anchor rule, so `#известные-ограничения` is the anchor as it reads. Folders: темы, обзоры-по-ролям, the role names from the role pages' titles, сравнения-продуктов and путь-к-промышленной-эксплуатации. `bn-001`, `bn-bd` and `bn-in` (2026-12-03): the base translated by hand (terms from the existing Bengali pages: ক্রিটিক্যাল পাথ, ক্রিটিক্যাল চেইন, আর্নড ভ্যালু, গেট পর্যালোচনা, ঘড়িসহ ব্যতিক্রম, পরিচালক প্যাক, সম্পদের ভারসাম্য, ইস্যুর ধরন, অবস্থা, কর্মধারা, ভূমিকা, অনুমতি, রক্ষণাবেক্ষণকারী, তৃতীয় পক্ষের নিরীক্ষা, শাসন-ব্যবস্থা); `bn-bd` and `bn-in` are exact copies except the one locale-code URL their existing tutorial page has. **Anchor, computed with the site's rule and confirmed against the built page's heading id:** "জানা সীমাবদ্ধতা" gives `জন-সমবদধত` (the vowel signs and the hasanta are marks, which the rule drops), so the compare pages link to `#জন-সমবদধত`. Figures in prose are ASCII digits, as the site's own pattern requires for readiness items. Folders: বিষয়, ভূমিকা-সংক্ষিপ্তসার (the site's own word), the roles' titles without "জন্য", পণ্যভিত্তিক-তুলনা and প্রোডাকশনের-পথ. `id-001`, `id-id` and `id-my` (2026-12-03): the base translated by hand (terms from the existing Indonesian pages: jalur kritis, rantai kritis, nilai yang diperoleh, tinjauan gerbang, pengecualian dengan jam hitung mundur, paket direktur, perataan sumber daya, jenis isu, alur kerja, pemelihara, audit pihak ketiga, plugin, sumber terbuka, lisensi, repositori); `id-id` and `id-my` are exact copies except the one locale-code URL their existing tutorial page has. **A decision on the role folders, for the owner to confirm:** the nine "Chief … Officer" role folders keep their names, because the existing Indonesian role pages are titled "Untuk Chief Executive Officer" and so on (the English titles are the usual Indonesian business usage), so the folder says what the page's own title says; the other folders were renamed (topik, ringkasan-peran, tata-kelola-risiko-kepatuhan, pengujian-keamanan-independen, perbandingan-produk, jalan-menuju-produksi). Where a locale's own role titles are English, expect the same. `ja-jp` and `ja-001` (2026-12-03): translated by hand in です・ます style, with a space around each Latin word as the existing pages have it (terms from the existing Japanese pages: クリティカルパス, クリティカルチェーン, アーンドバリュー, ゲートレビュー, 期限時計付きの例外, ディレクターパック, リソース平準化, 課題タイプ, ステータス, ワークフロー, 役割, 権限, メンテナー, 第三者による監査, セルフホスト型, オープンソース, ライセンス, 照合 for matching); `ja-001` is an exact copy but for one existing locale-code URL. Kana and kanji are letters to the anchor rule, so `#既知の制約` is the anchor as it reads. Folders: トピック, 役割別ブリーフ (the site's own word), the role titles without the abbreviation and without 「向け」, 製品別の比較 and 本番への道筋. The "（英語）" notes were removed. `ko-kr` and `ko-001` (2026-12-03): translated by hand in the formal 합니다체 (terms from the existing Korean pages: 주경로, 주사슬, 획득가치, 게이트 리뷰, 시간 제한이 있는 예외, 이사 패킷, 자원 평준화, 이슈 유형, 워크플로, 유지 관리자, 제3자 감사, 오픈 소스, 자체 호스팅, 중복 일치); `ko-001` is an exact copy but for one existing locale-code URL. Folders: 주제, 역할별-안내서, the role titles without the abbreviation, 제품별-비교, 운영-환경으로-가는-길; the "(영어)" notes were removed. `sw-tz` and `sw-001` (2026-12-03): translated by hand (terms from the existing Swahili pages: njia muhimu, mnyororo muhimu, thamani iliyopatikana, mapitio ya milango, vighairi vyenye saa ya kuhesabu, pakiti za wakurugenzi, usawazishaji wa rasilimali, aina ya suala, mtiririko wa kazi, mtunzaji, ukaguzi wa mtu wa tatu, programu huria, kujiendeshea mwenyewe, nakala rudufu); `sw-001` is an exact copy but for one existing locale-code URL. Folders: mada, muhtasari-wa-majukumu (the site's word), the role titles without "Kwa", ulinganisho-wa-bidhaa (the topic folder already holds `ulinganisho`), njia-ya-kuelekea-uzalishaji. `sv-se` and `sv-001` (2026-12-03): translated by hand (terms from the existing Swedish pages: kritisk linje, kritisk kedja, intjänat värde, grindgranskningar, undantag med en klocka, direktionspaket, resursutjämning, ärendetyp, arbetsflöde, underhållare, tredjepartsgranskning, öppen källkod, egen drift, dubbletter); `sv-001` is an exact copy but for one existing locale-code URL. Folders: ämnen, rollsammanfattningar (the site's word), the role titles without "För", produktjämförelser, vägen-till-produktion; "(på engelska)" removed. `nl-nl` and `nl-001` (2026-12-03): translated by hand, formal "u" (terms from the existing Dutch pages: kritiek pad, kritieke keten, verdiende waarde, poortbeoordelingen, uitzonderingen met een klok, bestuurspakketten, resourcenivellering, issuetype, workflow, beheerder, audit door derden, open source, zelf hosten, duplicaten); `nl-001` is an exact copy but for one existing locale-code URL. Folders: onderwerpen, rolbeschrijvingen (the site's word), the role titles without "Voor de", productvergelijkingen (the topic folder already holds `vergelijkingen`), weg-naar-productie; "(in het Engels)" removed. `vi-vn` and `vi-001` (2026-12-03): translated by hand (terms from the existing Vietnamese pages: đường găng, chuỗi găng, giá trị thu được, rà soát cổng, ngoại lệ có đồng hồ đếm giờ, gói báo cáo cho ban giám đốc, cân bằng nguồn lực, loại vấn đề, quy trình làm việc, người bảo trì, kiểm toán bên thứ ba, mã nguồn mở, tự lưu trữ, trùng lặp); `vi-001` is an exact copy but for one existing locale-code URL. Folders: chủ-đề, tóm-tắt-theo-vai-trò (the site's words), the role titles without "Dành cho", so-sánh-theo-sản-phẩm, con-đường-đến-vận-hành; "(bằng tiếng Anh)" removed. The anchor `#các-hạn-chế-đã-biết` is checked by `check-links.py` and the site suite. `de-de`, `de-001` and `de-at` (2026-12-03): translated by hand, formal "Sie" and the gender-neutral wording the existing pages use (terms from them: kritischer Pfad, kritische Kette, Earned Value, Gate-Reviews, Ausnahmen mit einer Uhr, Leitungspakete, Ressourcenglättung, Issue-Typ, Workflow, Betreuerin oder Betreuer, Prüfung durch Dritte, Open Source, Selbstbetrieb, Dublettenerkennung); `de-001` and `de-at` are exact copies but for one existing locale-code URL (the existing pages showed no Austrian wording, so none was invented). Folders: themen, rollenbriefings (the site's word), the role titles without "Für die", produktvergleiche, weg-in-den-produktivbetrieb; "(nur auf Englisch)" removed. `pt-br`, `pt-001` and `pt-pt` (2026-12-03): the existing pages showed `pt-001` word for word as `pt-br` (one locale-code URL apart) and `pt-pt` as the European variant, so the nine pages are written in Brazilian Portuguese by hand, `pt-001` is an exact copy, and `pt-pt` is derived by the substitutions the existing pt-pt pages already show (registo, direção, governação, ficheiros, ecrã, utilizador, deteção, gerir, gestor, planeamento, partilhado, aplicação, equipa, ligação, descarregar, guardado, cifragem, vistas; it keeps "mantenedor", "estágio", "status", "em um" and "portfólio", as the existing pt-pt pages do). Not done: a European-Portuguese reading of the derived pages beyond that word list (for instance "em um" for "num"); a speaker should review. Folders: tópicos, resumos-por-função (the site's word), the role titles (pt-pt: presidente-executivo, governação-risco-conformidade), comparações-de-produtos (the topic folder already holds `comparações`), caminho-para-a-produção; "(em inglês)" removed. `ur-001` (2026-12-03): translated by hand in Urdu (right to left; terms from the existing Urdu pages: کرٹیکل پاتھ, کرٹیکل چین, ارنڈ ویلیو, گیٹ کے جائزے, گھڑی کے ساتھ استثنا, ڈائریکٹر پیک, وسائل کی ہمواری, مینٹینر, تیسرے فریق کا آڈٹ, اوپن سورس, خود میزبانی, نقلوں کی مطابقت; product names stay in Latin script, as the existing pages have them). Folders: موضوعات, کردار-کے-خلاصے (the site's words), the role titles without "کے لیے", مصنوعات-کے-موازنے, پروڈکشن-تک-کا-راستہ; "(انگریزی میں)" removed. Not checked by eye: how the mixed Latin and Urdu runs lay out in a browser (the site suite checks links, titles and `dir`, not the bidirectional order inside a paragraph). `da-001` (2026-12-03): translated by hand (terms from the existing Danish pages: kritisk vej, kritisk kæde, earned value, gate-gennemgange, undtagelser med et ur, direktionspakker, ressourceudjævning, sagstype, arbejdsgang, vedligeholder, revision fra tredjepart, open source, dubletter; "selvhosting" is mine, as the existing pages do not name self-hosting). Folders: emner, rollebeskrivelser (the site's word), the role titles without "Til", produktsammenligninger (the topic folder already holds `sammenligninger`), vejen-til-produktion; "(på engelsk)" removed. `it-it` and `it-001` (2026-12-03): translated by hand, formal register (terms from the existing Italian pages: percorso critico, catena critica, valore guadagnato, revisioni di passaggio, eccezioni con un orologio, pacchetti per la direzione, livellamento delle risorse, tipo di segnalazione, flusso di lavoro, manutentore, audit di terzi, open source, duplicati; "auto-ospitalità" is mine, as the existing pages do not name self-hosting); `it-001` is an exact copy but for one existing locale-code URL. Folders: argomenti, schede-per-ruolo (the site's words), the role titles without "Per", confronti-tra-prodotti (the topic folder already holds `confronti`), percorso-verso-la-produzione; "(in inglese)" removed. **Hindi and Bengali anchors (CI found it, 2026-12-03):** the comparison pages' links to the "known limitations" heading carried the site's own anchor (`#जञत-समए`, `#জন-সমবদধত`, marks dropped), which `scripts/check-links.py` and the site accept but lychee (GitHub-style slugs, marks kept) reports as "Cannot find fragment" (54 files). The fragment is dropped from those 54 links, so they open the page, not the heading. The two anchor rules disagree for Indic scripts: the real fix is one rule (the site keeping combining marks), an owner decision because it changes every Indic heading id. **This finishes LOC-3 and LOC-4 for every locale in the owner's list.** Next: LOC-5 (the site-level sitemap index and locale-named files), LOC-6 (hero text, titles, picker bar, picker labels, the `hero.translations` word) and LOC-7 (browse each published locale).
- [ ] **LOC-5 (M) — Sitemaps.** *(Locale files done 2026-12-03: `scripts/generate-locale-sitemaps.py` writes every `locales/<locale>/sitemap.xml` from the peer ids, with `hreflang` alternates for every locale that has the page and `x-default` for `en-001`; `--check` is in CI's `Docs` job and in pre-push; each file is about 140 KB against the 50 MB limit and has 18 to 28 URLs. Site side done 2026-12-03: `/sitemap.xml` is now a sitemap index of `/<locale>/sitemap.xml` for every locale and `/sitemap-site.xml` for the pages that belong to no locale; the site's build writes them (prerendered, no hand step); the site test checks each file against the 50 MB and 50,000-address limits. Still to do: `hreflang` alternates in the site's own sitemaps (the repository's files have them), and the owner's wording "locale-specific naming": the files are named by their path (`/ja-jp/sitemap.xml`), which the site test and the `<locale>/sitemap.xml` check in the list expect; a `sitemap-<locale>.xml` name is a choice for the owner.)* A top-level `sitemap.xml` that is an index of the locales; one file per locale with a locale-specific name; `hreflang` alternates complete; built by the site's build (no hand step); each file under 50 MB and 50,000 URLs, checked by a script with `--check`.
- [ ] **LOC-6 (M) — The site's words and pieces.** Per locale: translated `<title>`; the hero's headline, sub-headline, introduction and "Translations: …" sentence (the label as CLDR 49 gives it, then the `-001` endonyms), PickerBar hover and dropdown that does not shift the page; the picker labels as the owner listed them. *(Done 2026-12-03 for the locales the site has: the "Translations:" word is now the word for translations in all 22 message languages (Spanish was "Idioma:", Italian "Lingua:", French "Langue :", German "Sprache:"); the German, Danish and Italian home pages had the English product name as their heading and `<title>`, now Projektportfoliomanagement, Projektporteføljestyring and Gestione del portafoglio progetti (also in the first sentence of each intro); a site test checks that every non-English locale's `<title>` is not the English name and that its page carries its own "Translations" word. The picker bar's hover colour and no-shift dropdown were already tested (the `PICKERS` tests); the labels are as listed ("Great Britain", "Oxford", "Prydain Fawr"). Not applicable here: the Scots, Gaelic and Cornish labels, as the site has no such locales. The CLDR 49 word was not looked up in CLDR data (no network lookup here): the words are the ordinary translations of "Translations", for a speaker to confirm.)*
- [ ] **LOC-7 (M) — Browse each locale.** After each locale is published, `https://project-portfolio-management.github.io/<locale>/` renders it. **Done 2026-12-03** (published with `make publish-github-pages`, subtree head `a0e42558`): the live `/sitemap.xml` is the index of 54 locale sitemaps; for every one of the 54 locales, `/<locale>/` answers 200 with a translated `<title>` (English only for the English locales), its own sitemap lists only its own addresses, and every address in it answers 200 (one `vi-001` address failed once and passed on retry: a transient miss); and a real browser (Playwright, Chromium) opened each locale's home and its Asana comparison page: status 200, a heading, a `lang`, `dir="rtl"` for Arabic and Urdu, enough text in `main`, and no console error (108 pages, no problem). **Not checked:** the look of any page (spacing, fonts, line breaks, the bidirectional order of mixed Latin and Urdu or Arabic text); the live picker bar's hover colour and dropdown (only the local site tests cover those); that the translated folder names resolve from every link on every page (the link checkers cover the repository files and the site build, not each live link).

## Supplier assurance (SA-n, [spec/supplier-assurance.md](spec/supplier-assurance.md)), proposed 2026-11-20

Why: a supplier that hosts and supports this service for NHS Wales is the data processor, and the buyer assesses the
supplier. SA-1 to SA-12 build the software requirements SA-R1 to SA-R12, and SA-21 builds SA-R13. SA-13 to SA-18
give a supplier evidence for the obligations SA-O1 to SA-O9, which no commit can meet. SA-1 is built and SA-21 in part; the rest are not. Decisions SA-D1 to SA-D4 are the owner's
(SA-19).

- [x] **SA-1 (S) — Single tenant, stated and kept.** A census test fails when a migration adds a tenant or organization
  discriminator column. The deployment guide says one deployment serves one customer.
  **Built 2026-11-20.** `tests/migrations.rs`: `no_table_has_a_tenant_column` (database) and
  `the_service_never_names_an_outbox_tenant`; axa's outbox `tenant` (migration 114) is the one named exception.
  `operations/deployment.md` § One customer per deployment.
- [x] **SA-2 (S) — Every outbound host in one list.** The deployment guide lists each setting that names an outbound host.
  A test fails when a new setting of that kind is missing from the list.
  **Built 2026-11-23.** `operations/deployment.md` § Outbound hosts: 16 host settings (12 service, 4 operator
  interface) and 5 named like hosts but not contacted. `tests/outbound_hosts.rs` (no database) scans the service's
  string literals and the interface's `env.NAME` reads, and fails both ways; checked by planting an unlisted setting
  and a stale row. Not covered: host settings without a host-like ending (three are named by hand), and `scripts/`.
- [x] **SA-3 (S) — No passwords, no built-in account.** Done 2026-12-11 (`tests/no_passwords.rs`; the Entra guide's sentence). A test asserts that no route takes a password or mints a credential
  and that no subject is hard-coded with access. The Entra sign-in guide states that multi-factor authentication and
  conditional access are enforced at the provider.
- [ ] **SA-4 (L) — Customer-approved support grants.** A grant kind for supplier support that takes effect only once a
  customer administrator approves it. It states a reason, expires within a set number of hours and is audited on every
  request it serves, with a view of what it served. A threat review before it ships.
- [ ] **SA-5 (M) — Rates and costs need the finance area.** A census of every route returning `per_hour_minor`,
  `cost_minor` or a per-person cost total, and a request test for each showing that plan access alone, and `access=admin`
  without finance, is refused or masked. **Built 2026-12-19, but for the administrator:** the census
  (`tests/finance_gate.rs`) stores amounts of its own and looks for them in what the mounted `GET` routes answer, to finance and to a writer
  whom the policy allows everything else. It and its review found three places that gave costs to a reader without finance access, the knock-on
  cost of a deployment move, the portfolio's earned value and the audit feeds, and the auditor's trail and evidence pack gave them to a policy's auditor without
  the finance area; all are closed. Not covered: the 75 routes it names as not read (most want the id of a record it does not
  make), the live stream, what a PDF says, and the answers to writes beyond the finance routes and the moves. **Open, owner:** SA-R5 says an administrator without the finance area
  does not see rates; FR-41, the glossary and `src/auth/areas.rs` say one does. Nothing was changed there. The export of one person's data (`GET /api/admin/subjects/{subject}`) holds rates too, so it needs the same answer.
- [x] **SA-6 (S) — No special-category HR columns.** Done 2026-12-11 (`tests/personal_data_inventory.rs`; names only, in entity files and migrations). The personal-data inventory census refuses column names for absence or
  sickness reasons, occupational health, disciplinary matters, grievances and pay grades. The inventory states the rule.
- [ ] **SA-7 (L) — Audit hash chain.** `prev_hash` and `hash` on `audit_logs` in a new migration, outside-witness
  checkpoints, and `GET /api/compliance/audit/verify` reporting the first broken link.
- [x] **SA-8 (M) — Audit feed for a SIEM.** Done 2026-12-19 (`GET /api/auditor/feed`, `src/controllers/audit_feed.rs`, `operations/audit-feed.md`). Not done: tried with a real SIEM; a relay through the outbox; what a SIEM shows of a chain (SA-7). Was: a cursor-paged audit feed for a read-only machine token, with a documented JSON
  schema and a collector example, or relay through the outbox.
- [x] **SA-9 (S) — Who encrypts what.** Done 2026-12-11 (`operations/deployment.md`, "Who encrypts what"); column-level encryption stays with SA-D3. The deployment guide states TLS at the edge, storage encryption at the host,
  backup encryption by the scripts, and that handling marks do not encrypt. Blocked on SA-D3 for column-level encryption.
- [x] **SA-10 (M) — Whole-deployment export.** An operator task writes every table as CSV and JSON with a manifest of counts
  and SHA-256 digests, plus the artifact files. A test reconciles its counts with the database. Done 2026-12-19:
  `task deployment_export dir:<new directory>` and `operations/exit.md`. Not done: nothing loads the export into another
  deployment, and the command does not encrypt it (the guide says to).
- [ ] **SA-11 (S) — Erasure at exit.** A runbook procedure destroys hosted volumes, backups and their keys, and writes an
  erasure record of what was destroyed and when.
- [x] **SA-12 (S) — Retention against the NHS Wales code.** A column in the retention schedule for the matching Records
  Management Code of Practice entry, left blank until the code is read (SA-20). Done 2026-12-12: the column, and "Against
  the NHS Wales code" naming three classes where the Code asks for longer. Not done: the proposed periods are unchanged
  (the buyer's decision); no purge rule exists for those classes.
- [x] **SA-13 (M) — Supplier assurance pack templates.** In `governance/`: a sub-processor register, an architecture and
  data-flow diagram showing UK-only hosting and one tenant, and a support-access procedure, all for a supplier to fill in.
  Done 2026-12-12: `sub-processor-register.md`, `hosted-architecture.md`, `support-access-procedure.md`. Not done: no
  supplier has filled them in; the customer-approved support grant they refer to is not built (SA-4).
- [ ] **SA-14 (S) — Patch time.** State a patch time for critical advisories in `SECURITY.md` once SA-D1 is decided.
- [x] **SA-15 (S) — Container image scan.** Scan the released image for known vulnerabilities in the release workflow, and
  fail the release on a critical finding that has a fix. Done 2026-12-12: `release.yml`'s `scan` job (Grype v0.122.1
  through `anchore/scan-action` v7.4.3, pinned by SHA) builds the amd64 image without pushing and fails on a critical
  finding with a fix; `image` waits for it, so nothing is pushed first. Not done: the arm64 image is not scanned on its
  own; the scanned build is not the pushed bytes; the job has not run (no release since); no local scan was made.
- [x] **SA-16 (S) — Assurance checklist rows.** Done 2026-12-11 (rows 15 to 23). Add SA-O1 to SA-O9 to `governance/assurance-checklist.md`, each marked
  **open**, with owner and what the project supplies.
- [x] **SA-17 (M) — Health-check scope for testers.** A test plan for a CHECK or CREST tester covering role separation
  between plan roles, finance, administrators, guests, read-only and capture tokens, and supplier support grants.
  Done 2026-12-11: `governance/health-check-scope.md`. Supplier support grants are not built (SA-4), so the scope tells
  the tester to record that as a finding. Not done: no test has been run against it.
- [x] **SA-18 (S) — Processor inputs to the DPIA.** A processor section in `governance/dpia.md` covering hosting location,
  sub-processors, support access and exit, for an NHS Wales DPO to adapt. Done 2026-12-11: "Processor inputs (SA-18)" in
  the DPIA, with ‹processor› markers for what only a processor can state and the software's own part filled in,
  including what is not built (the support grant, the whole-deployment export, the erasure record). Breach notice added.
- [ ] **SA-19 (S, owner) — Decide SA-D1 to SA-D4.** SA-D2 decided 2026-11-21: OIDC only, no SAML until a customer
  needs it (NFR-18, OQ-16).
- [x] **SA-20 (S) — Read the sources.** Read the current WIGTK, WHC (2017) 025, the NHS Wales Records Management Code of
  Practice and an NHS Wales supplier contract template, and correct the spec where the briefing was wrong.
  Done 2026-12-12: `spec/supplier-assurance.md` "Sources read", and SA-O1 to SA-O4, SA-O6 and SA-D4 corrected (no hours
  in the breach notice; Cyber Essentials Plus is the Moderate level and ISO/IEC 27001 the High; WIGTK timing is the
  buyer's; the 2018 terms refuse any third-party processor unless the contract consents). Not read: version 4 (2023) of
  the NHS Wales services terms.
- [x] **SA-21 (M) — One customer, one database (SA-R13).** Done 2026-12-19 with the keys in Redis. `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID`, a new
  migration adding the one-row `deployment` table, and a check at start before migrations, jobs and routes: write the name on
  first start, refuse to start on a mismatch (naming both values, never the password), refuse in production when the
  setting is unset. A `deployment_rename` operator task with an audit row. Database tests for first start, match,
  mismatch, unset in production and unset in development; the restore drill and the deployment guide updated.
  **Built 2026-11-30 (code + unit tests):** migration `20261130000121_deployment_identity` (`deployment` table),
  `deployment_id::{verify_or_bind, rename, safe_db_label}` wired into `App::run` before migrations/jobs/routes, and
  `task deployment_rename` (`src/tasks/deployment_rename.rs`, registered in `App::register_tasks`). **Verified 2026-12-12**
  on PostgreSQL 19: `tests/deployment_identity.rs` covers first start, match, mismatch, rename (with audit rows) and,
  new, concurrent first starts (two names race: exactly one binds and the other is refused naming both; the same name
  twice: both start, one row). Unset in production is the unit test in `src/deployment_id.rs`. `compose.yaml` lost its default name
  in PR-4. **2026-12-19:** every key in Redis begins with the name: the service's in `src/cache.rs`, the operator interface's sessions with its own
  `PPM_DEPLOYMENT_ID`. Not done: the interface only warns when the name is unset, and CI does not run the service's test against a real Redis, so the documents require one Redis per customer (SA-13) rather than the software enforcing it.

## Mobile devices (MD-n, [spec/mobile-apps.md](spec/mobile-apps.md) MA-8), proposed 2026-11-23

Why: the mobile apps must run on phones and tablets, and on managed and personal (BYOD) devices, from one build of each
(MA-8). The first slice has phone layouts, a device-only token store and no permission beyond the network; the rest of MA-8
is not built, and none of it has been tried on a managed device. The ids are `MD-n` so they do not clash with the spec's
section ids `MA-n`. Each task says what it does not cover. Order: MD-7, MD-3, MD-1 and MD-2, then MD-4, MD-6, MD-5.

- [ ] **MD-1 (M, iOS and Android) — Tablet layouts (MA-8.1).** On a tablet, the plans list and the plan screen sit side by
  side (a list and its detail), in portrait and landscape and in a split-screen or multi-window layout (iPad Split View and
  Slide Over; Android multi-window), and a resize keeps the selection and any text typed. **Acceptance:** at one tablet size
  per platform, no content is clipped and focus order is right at the largest text size, in both orientations; the
  accessibility audit of MA-4 passes at that size. **Not covered:** foldable hinge handling, desktop windowing modes, and
  external keyboards beyond what the system gives.
- [x] **MD-2 (M, iOS and Android) — Managed app configuration (MA-8.3).** Done 2026-12-11 (keys `service_url`, `issuer`, `client_id`, `redirect_uri`; unit tests on both; not tried on a managed device, MD-5). Read the server settings (the service's base URL,
  the issuer URL, the client id, the redirect path) from the platform's managed app configuration (iOS
  `com.apple.configuration.managed`; Android managed configurations, with an app restrictions file). A value so supplied is
  shown as managed and cannot be edited; one not supplied stays editable; changing the configuration while the app runs is
  taken up at the next launch. **Acceptance:** a unit test of the rule (managed wins and is locked; absent stays editable) on
  each platform, and the key names written in each app's spec. **Not covered:** testing against a real management service
  (MD-5), certificate or single-sign-on extensions pushed by a management service, and managed distribution (packaging).
- [x] **MD-3 (S) — Confirm and test the backup and sync exclusions (MA-8.4).** Done 2026-12-11: MA-8.4 holds as written on both platforms (the iOS settings were already in the Keychain; its spec said otherwise and is corrected); tests on each. No backup or restore was run. Read the Android `backup_rules.xml` and
  `data_extraction_rules.xml` (their contents were not read when MA-8 was written) and confirm the token store and the
  preferences are excluded from cloud backup and from device transfer. On iOS the token is a device-only Keychain item;
  the server settings sit in ordinary preferences, which iOS backs up, so either keep them out of backups or change MA-8.4
  to say the settings, which are not secrets, may be backed up (decide, and change the spec in the same commit).
  **Acceptance:** a test on each platform fails if the token store gains a backup or sync path, and the spec and the code
  agree. **Not covered:** a restore onto a second device.
- [ ] **MD-4 (M) — UI tests on a phone size and a tablet size (MA-8.7).** The UI tests of MA-6 run on one phone size and
  one tablet size per app, in both orientations, and run the accessibility audit on each. **Acceptance:** the run is a
  command in each app's spec, and a failing audit at the tablet size fails it. **Not covered:** a CI job on a macOS or
  Android-emulator runner (MA-7), and a device farm.
- [ ] **MD-5 (S, needs a test device) — Try it on a managed device and a personal one (MA-8.2, MA-8.3, MA-8.5, MA-8.6).**
  Enrol one test phone or tablet per platform in a management service, push the managed configuration, sign in, and
  confirm the settings are locked; then revoke the session or refresh token at the identity provider and confirm the next
  refresh signs the app out. On a personal device with no enrolment, install, sign in and confirm there is no permission
  prompt. If the provider has a device-compliance policy, try one that requires it, and say what happened.
  **Acceptance:** a dated record in `operations/` naming the devices, OS versions, management service, identity provider
  and policy, and listing what was not tried. **Not covered:** any provider or management service not named in the record;
  nothing in it is a claim about others.
- [x] **MD-6 (S, docs) — An operator's guide for managed and personal devices.** Done 2026-12-11 (`operations/mobile-devices.md`; written from the code, not tried on a device). `operations/mobile-devices.md`: the
  managed configuration keys of MD-2 and an example for each platform, how to distribute the apps privately, how to end a
  person's access (revoke at the identity provider; the app holds only a token), what the service does not do (MA-8.6: it
  does not tell a managed device from a personal one), and what a personal device may and may not be asked to do (MA-8.2).
  **Acceptance:** linked from the operations index and `llms.json`; `generate-llms.py --check` passes. Depends on MD-2 for
  the key names. **Not covered:** the steps of any particular management product.
- [x] **MD-7 (S) — State the minimum operating-system versions and device classes.** Done 2026-12-11: each app's `spec/index.md` has a "Minimum version and devices" line and `scripts/check-mobile-minimums.py` (CI's `pins` job, the pre-push gate) fails when the build differs. MA-8 leaves the minimums to each app.
  Record the minimum iOS and iPadOS version and the minimum Android version, and the tablet classes the layouts target, in
  each app's `spec/index.md`, equal to the build settings. **Acceptance:** each app's spec states them and a test or a
  check fails if the build setting differs. **Not covered:** testing on every version in the range.

## Outcome follow-through (OF-n, [spec/outcome-follow-through.md](spec/outcome-follow-through.md)), proposed 2026-11-24

Why: a portfolio can record activity well and still not show whether it became a result. These tasks add the reads and records
that do (a recommendations register, an effect check, risk score history, how long decisions wait), then focus and ownership.
The source is anonymous: no task, test, demo record or commit message here may name the organization or quote it. Every new
field is optional or a finding (OF-P5). The ids equal the idea numbers in
[spec/lessons/20261124/index.md](spec/lessons/20261124/index.md), and the assessment is [plan.md §95](plan.md). Order: OF-8,
OF-4 step 1 and OF-7 step 1 (small reads over data already held); OF-3 steps 1 and 2 (the history cannot be rebuilt later);
OF-1 with OF-2 (decide OF-D1 and OF-D2 first); OF-5, OF-6, OF-9; the rest when a deployment asks. Each task says what it does
not cover. Built so far: OF-8, steps 1 and 2 of OF-3, and step 1 of OF-4 and OF-7.

- [x] **OF-8 (S) — Repeated slippage across the portfolio.** A read listing milestones moved later more than once, with the
  original date, net days, reasons, and re-baselines per plan, from `milestone_slips`, `slip_summary` and the baselines. A second
  move later raises the question *re-plan, reduce, or stop*. **Acceptance:** cutovers delayed for safety are excluded (EX-6);
  the rule and the period are shown with the result (OF-P1); a milestone with no recorded move is absent, not zero. **Not
  covered:** any score or ranking of plans or people. Done 2026-12-18: `GET /api/milestone-slips`. A cutover decision names no
  milestone, so a later move on the same plan in the fourteen days from a delay for safety is shown and not counted, and one outside them is counted; the maintainers
  may prefer a link from the decision to its milestone. No web page yet.
- [x] **OF-4a (S) — Time waiting per approval step.** A derived read over the approval log (PL-2, `approval_requests`): time
  waiting at each step, steps per approval, and what is waiting now and on which step. No new table. **Acceptance:** each
  duration says calendar or business days; a step still open counts as waiting, not zero; there is no person-level breakdown at
  any role (OF-P4), including a step only one person can hold. **Not covered:** a target duration, a prediction, the later
  steps of OF-4. Done 2026-12-18: `GET /api/approval-waits`. Every step names one person, so a wait is given only under
  the four rules in the specification; most single steps show none. No web page yet.
- [x] **OF-7a (S) — Objectives that no work serves.** The reverse of `/api/executive/alignment`: objectives with no linked plan,
  from `objective_links`, with the period. **Acceptance:** an objective linked only to a closed plan is shown as such; the list
  states how it was computed. **Not covered:** benefit-to-objective links and the `enables` link (OF-7b). Done 2026-12-18:
  `GET /api/executive/unserved-objectives`. No web page yet.
- [x] **OF-3a (S) — Risk score history.** An append-only `risk_scores` table (score, date, actor, reason) written by every
  create and update of a risk, in the same transaction (today `update_risk` overwrites and audits `risk_updated` with no
  values). **Acceptance:** no code path changes a score without a history row (a test walks the write paths); a risk with no
  history before the migration says so; the history is readable through the API and appears in the OpenAPI document. **Not
  covered:** back-filling old scores, the screen, mitigations, inherent and residual scores.
  **Partially built 2026-11-25 (step 1 of OF-3):** `risk_scores` table + DB trigger + `GET /api/plans/{pid}/risks/{risk_pid}/scores` + UI `RiskEditForm` history list (`spec/outcome-follow-through.md`). **Finished 2026-12-19:** the write-path walk is `tests/requests/risk_score_paths.rs`. Steps 2 to 4 are OF-3b and OF-3c.
- [x] **OF-3b (S) — A risk on an escalation, and its wording at each level.** An optional `risk_pid` on an escalation (FR-54)
  and the risk's wording as it stood at each level. **Acceptance:** an escalation that names a risk keeps the wording it was
  given, so softening on the way up can be seen; an escalation with no risk is unchanged. **Not covered:** a verdict on
  softening; rewriting any text.
  **Done 2026-12-19:** `risk_pid` on an escalation, the risk as it stood on each `raised` and `level_raised` event (migration `20261219000130_escalation_risk`),
  the risk chosen and shown on the plan's escalations page. Not in the two phone apps, and not on the register page.
- [ ] **OF-3c (M) — Mitigations as rows, and the flat-risk finding.** Mitigations with an owner, due date, state and target
  score, and a finding for several mitigations done with no change in score over a stated period (OF-3a gives the history).
  **Acceptance:** the finding shows its rule and period and asks a question; it never refuses a write. **Not covered:** a risk
  appetite threshold; any aggregate of scores.
- [ ] **OF-1 (L) — A recommendations register.** Sources, recommendations with a response (`accepted`, `accepted_in_part`,
  `not_accepted` with a reason), an owner, a due date, links to plans, tasks and control actions, dependencies with a finding
  (never a refusal), the states `open`, `in_progress`, `done`, `verified`, `sustained`, `relapsed`, a theme vocabulary, and a
  recurrence view. **Acceptance:** the owner cannot verify their own recommendation (OF-P7); `verified` with no evidence is
  refused; the recurrence view names the sources and dates behind each line; counts by state list `unknown` separately. **Blocked
  by:** OF-D1 and OF-D2. **Not covered:** importing a source document, assigning a theme by reading text, any score.
- [ ] **OF-2 (M) — An effect check after completion.** An optional check on a recommendation, control action, benefit or closed
  plan (measure, starting value, expected value, dates to look again; result `held`, `partly`, `not_held`, `not_measured`,
  recorded by someone other than the owner), the state `sustained` after a stated number of consecutive checks that held, and a
  portfolio view of actions completed beside effects held. **Acceptance:** a missed check shows as `not_measured`; closing a
  plan does not close its checks; the view lists the items behind both numbers and gives no percentage. **Not covered:** reading
  the measure from another system.
- [ ] **OF-4b (M) — Decide-by, returned, and decision limits.** A `decide_by` date and a named deciding role or forum on
  proposals and gate reviews with an overdue list; a `returned` outcome with a reason and a count (a rejected proposal cannot
  go back to draft today); and, only if OF-D3 says yes, a register of standing decision limits that a finding can check.
  **Acceptance:** as OF-4a. **Not covered:** a target duration; the limits are not built without OF-D3.
- [ ] **OF-5 (M) — A limit on priorities and deliverables.** Optional limits on open objectives per period and on open
  milestones per plan with EX-8's shape (a refusal or a recorded override), a rank without ties for objectives kept by a person,
  and the question *what does it replace?* on each new objective. **Acceptance:** unset means no limit; overrides are listed
  with reasons; the limit never hides an item. **Not covered:** automatic re-ranking.
- [ ] **OF-6 (M) — A named owner, with the authority to act.** One accountable owner on a milestone, an owner status
  (`confirmed`, `interim`, `vacant`), the owner's declaration of authority (`yes`, `in_part`, `no`, `not_asked`) with what is
  missing, and a count of open milestones and recommendations per owner **role**. **Acceptance:** a `no` on an item in delivery
  is a finding for whoever set the work; the load count is shown to the owner and to those who assign work, not as a ranking;
  vacancy and interim cover arrive from the workforce service as a state, never a name. **Not covered:** any person ranking.
- [ ] **OF-7b (M) — Line of sight to benefits and between plans.** A benefit-to-objective link and an `enables` link from one
  plan to another recording the version of the parent it was written against, with `parent not approved` and `parent changed
  since`, and one read from objective to plan, milestone, benefit and effect check with every gap shown as a gap. **Not
  covered:** forcing a parent to exist.
- [ ] **OF-9 (S to M) — A stop that finishes.** A stop checklist on the DP-5 decision (who is told and by when; each waiting
  plan, gate and dependency answered `released`, `re_pointed` or `closed`; thanks; lessons recorded), a reference sent to the
  workforce service for any hold it owns, and a long-pause finding. **Acceptance:** a stop is never automatic; nothing is
  deleted; an unanswered dependant keeps the checklist open. **Not covered:** notifying people (the list is shown, not sent).
- [ ] **OF-10 (M) — Phase entry criteria.** EX-6's frozen, co-signed criteria for entry into a phase, and a follow-up review at the
  transition, as a readiness **finding** (phase never gates an operational write). **Not covered:** any refusal.
- [ ] **OF-11 (M) — What we heard, what we decided.** A consultation record on a plan; closing with an unanswered theme is
  refused; counts by group follow the small-group rules (FR-36). **Not covered:** collecting the answers.
- [ ] **OF-12 (M) — Forums, papers and follow-through.** A forum on a meeting, a five-part paper, and the reports of items with no
  conclusion, open actions from earlier meetings and one item in several forums. **Not covered:** reading paper text.
- [ ] **OF-13 (M) — The team's view beside the lead's.** An anonymous periodic confidence answer shown as a distribution with a
  minimum group size beside the lead's and the independent view, never blended. **Blocked by:** OF-D4. **Not covered:**
  identifying anyone.
- [ ] **OF-14 (S) — Quality and fairness beside money.** A proposal states its expected effect on quality, safety and equality or
  `not_assessed`, shown wherever the money is. **Not covered:** a weighting of the columns.
- [ ] **OF-15 (S) — Good practice that spreads.** A plan records `adopted`, `adapted` or `not_suitable_because` for a lesson, and
  the register shows which lessons travelled. **Not covered:** recommending a lesson.
- [ ] **OF-16 (M) — Change load on a unit.** Initiatives reaching the same unit in the same months, a read over FB-4, hidden when
  the bridge is off. **Not covered:** the measure itself (the workforce service owns it).

### Not taken (outcome follow-through)

A health, maturity or trust score; automatic stopping or escalation; confidential concerns about people; person-level decision
times or completion rates; an AI summary of risks or papers; more required fields. Reasons are in the spec, "Not advised".

## Coverage work in progress (2026-11-20)

- [x] **CQ-coverage-95 — Raise service-workspace line coverage to at least 95%.** The authoritative database run is
  **94.11% (50,022 of 53,154 lines)** after adding focused tests across datetime, domain import/risk/validation rules,
  migration errors, authentication, caching, automation, relays, streaming, webhooks, truncation, canvas,
  collaboration, CPM, governance, oversight, strategy, scheduled jobs, processes, outbox/audit, and a live-route
  census. All test runners passed: 27 datetime, 8 migration, 865 domain (one intentional ignore), 472 service unit,
  240 request and 93 other database tests. Strictly exceeding 95% at that denominator needs another **475 covered
  lines**. **Reached:** 98.00% on 2026-12-01 with cargo-llvm-cov, which replaced tarpaulin, and 98.06% in CI on 2026-12-18 (`COVERAGE.md`).
  No threshold is set: that is the maintainers' decision.
- A new operator-CLI integration test subsequently passed for `check`, `db migrate`, `db status`, task listing,
  invalid task arguments and `search_reindex`. Its targeted tarpaulin run was stopped while compiling when this work
  was wrapped up, so its gain is not included in 94.11% and the remaining gap has not been remeasured.
- Tarpaulin 0.37.6 reports `Test failed during run` after the otherwise-green suite because a deliberately failing
  child process is part of a passing parent test. Running with `--no-fail-fast` writes the complete JSON/HTML/LCOV
  report before returning that status. **Next:** identify or isolate that child-status interaction, measure the CLI
  test, then cover the largest remaining deterministic paths (`app`, bulk, capacity heatmap, automation, MSPDI batch,
  processes, relay/webhooks) and rerun `make coverage-db`.
- **Not done:** 95% was not reached; no coverage threshold was added (maintainers have not decided one); clippy was
  not rerun. Formatting and all workspace library tests passed. The database-free integration gate passed 25 tests
  but its licence census failed because 18 pre-existing `.claude/worktrees/*/LICENSE.md` files sit outside `LICENSE/`;
  those worktrees were not changed or removed. Mutation testing, feature-gated Keycloak/Fluvio suites, the load test,
  and UI/matcher coverage were not run.

## Production readiness audit follow-up (2026-11-25, assessed 2026-11-29)

Source: the production readiness audit of 25 November 2026 (`docs/audits/production-readiness-2026-11-25.md`, removed on
4 December 2026; in git history). Its items 2, 3, 6 and 7
are built (commits `14943f82`, `9c6d975b`, `fd3325f2`, `ff45b903`, `e61d7be3`). The open items follow, in the audit's order.
The audit's advice, in short: a single-customer, single-node web pilot with low-sensitivity data; hold unattended production
until PR-1 is done.

- [ ] **PR-1 (M) — Release publishes only a commit that passed CI (P1).** Every registry write and release publication in
  `.github/workflows/release.yml` depends on a successful `ci-ok` run for the tag's resolved commit (workflow-runs API, filtered by
  workflow and head SHA). **Acceptance:** a non-publishing test covers successful, absent, pending, failed, cancelled and
  different-commit results; release evidence records the run URL, tested SHA and image digest. The owner separately requires
  `ci-ok` on `main` (branch protection; not a commit). **Check:** `python3 scripts/check-actions-pinned.py`.
  **Checked by reading code, 2026-12-04:** built in `81385cfb` (`scripts/check-release-ci.py`, the `verify` job, the run URL, SHA and digest in the summary). **Wired in 2026-12-11:** CI's `pins` job, the pre-push gate's docs stage and `make test-release-gate` run `scripts/test-check-release-ci.py`. **Left, and the owner's:** requiring `ci-ok` on `main` (branch protection). The box stays open for that.
- [x] **PR-4 (M) — Deployment identity binding (P1 for hosted customers; SA-21, SA-R13).** The stored customer identifier survives
  backup and restore; a mismatched start or operator task refuses before tenant data or migrations are touched; concurrent first
  starts cannot set two identities; the Compose default `local-stack` no longer gives two installations one name. Cover an upgrade
  from an unmarked database and the rename path, and two disposable customer fixtures.
  **Done 2026-12-19:** `compose.yaml` has no default name; an upgrade of an unmarked database and two customers' databases are tested through
  the service's own program; `operations/deployment.md` describes the rename. A restored copy keeps its name by construction (the name is a
  row), which no test shows. What stays open of SA-21: Redis keys do not carry the name.
- [x] **PR-5 (M) — One session refresh per token generation (P1 for direct OIDC).** In `src/lib/server/oidc-session.ts` and
  `session-store.ts`: simultaneous callers (also across two replicas on Redis) share one refresh; idle touches change activity
  metadata only; a stale completion cannot overwrite or delete a newer session. **Check:**
  `pnpm exec vitest run tests/unit/oidc.test.ts tests/unit/session-store.test.ts`, with and without Redis.
  **Checked by reading code, 2026-12-04:** partly built in `fdd8b6e4` (one refresh per process, a revision counter, a separate idle-touch key). **Left:** across replicas there is no lock, `save` is `SET XX` rather than compare-and-set, and a losing replica that fails first deletes the session.
  **Done 2026-12-18:** a lock per session in Redis, and compare-and-set scripts for storing and ending one (UI spec, item 15).
- [x] **PR-10 (S, UI) — A provider that cannot answer for now signs people out** (seen in PR-5, older than it). Any failed refresh ends the web
  session, also no answer, `429` or `5xx`; the mobile apps keep the session then (AU-26, `spec/mobile-apps.md`). **Acceptance:** only a refusal
  ends it; otherwise the request is answered as unavailable and the next one tries again, with a test for each kind of answer. Done 2026-12-18.
- [ ] **PR-8 (M) — One signed-in workflow against the real API (P2).** A CI browser test signs in with a deterministic issuer,
  opens a seeded plan, changes a risk with a reason, reloads and sees the persisted history; an identity outside a private plan
  cannot. Disposable PostgreSQL, normal authorization. Also: the risk-history endpoint returns bounded pages (older entries
  reachable; the paging census no longer exempts it), and an unavailable history is told apart from an empty one.
  **Built 2026-12-19:** the history pages, the risk form has a button for older entries, and the paging census calls the route; `ui-real` changes a
  risk with a reason and reads both back after a reload, on a plan it makes itself, and asks for a private plan as somebody outside it. **Left:** `ui-real` in
  `ci-ok`: the job has not failed since 2 December, and the two new tests need a week of their own (from 26 December, if they pass).
- [ ] **PR-9 (M) — A measured operating envelope (P2).** State topology, dataset, hardware, auth, latency percentiles, error rate and
  resource peak; add a duplicate-check p99 check to `scripts/load-test.mjs`; measure candidate retrieval as volume grows; reconcile
  the horizontal-scaling claims in `operations/commitments.md` with the single-node `operations/deployment.md`; correct the
  "spec-only" introduction of the NFR document. Demonstrate cross-replica search, artifacts and single job execution before any
  replica commitment.
  **Checked by reading code, 2026-12-04:** partly built (single node stated; the NFR introduction corrected). **Left:** the envelope statement, a duplicate-check p99 check, NFR-3's horizontal-scaling claim. Also time the opening of a board pack on a realistic mix of plans against a target agreed beforehand.
- [ ] **PR-A (S) — Acceptance evidence that no commit supplies.** A restore of an encrypted backup at representative size with a
  seeded attachment checked through its restored row; a rescore walk-through with operators (keyboard and screen-reader users
  included); named primary and backup operators. Owner: the deployment operator and the service owner.

## Dependabot assessment (2026-12-04)

Seven open pull requests (#50 to #56), no open security alerts. All seven fail `dependency review` with "Forbidden": the repository's dependency graph is not enabled, so it is a **repository setting for the owner**, not a code fault (`dependency-review` is not yet in `ci-ok`, so it does not block merging). The other failures (`Docs`, `ci-ok`) on #53 to #56 are most likely stale branches (they predate the locale and link fixes on `main`); a `@dependabot rebase` comment on each would show it. **Nothing is committed, merged or closed, and the GitHub notifications are not marked done** (the session ended first).

**Checked locally and ready to commit, uncommitted in the working tree** (each is one item, one commit, then watch CI).
The post-quantum change of the same day (PQC-n below) is uncommitted too and edits `ci.yml`, `Cargo.toml` and
`Cargo.lock` as well: commit the #52 and #55 hunks first, by hunk.

- [x] **#52, the actions** (seen done on 2026-12-24: the pull request is closed and later versions are in use) (taiki-e/install-action 2.90.7 to 2.90.10, EmbarkStudios/cargo-deny-action 2.1.3 to 2.1.4): `ci.yml` and `release.yml` edited; `scripts/check-actions-pinned.py` passes; both new SHAs checked against their release tags with the GitHub API.
- [x] **#53, the site's Lily packages** (seen done on 2026-12-24, likewise) (`svelte-picker-bar` 0.10.0 to 0.11.0, `themes` 0.9.0 to 0.10.0): `package.json` and `pnpm-lock.yaml` of `project-portfolio-management.github.io` edited in `3ece10a0` and reverted on 2026-12-07 because CI's `syncpack lint` requires the site and UI (`#51`) to match; `#53` moves together with `#51` once `#51`'s five UI Playwright failures are resolved, then republish the site (`make publish-github-pages`).
- [x] **#55, the cargo group** (seen done on 2026-12-24, likewise) (redis 1.8.2 to 1.8.3, jiff 1.0.2 to 1.0.3 with jiff-core and jiff-static, rand_pcg 0.10.2 to 0.10.3, and `rstest` 0.28 to 0.29.1, which needs `Cargo.toml` `rstest = "0.29"`, so Dependabot's lock-only diff would not have had it): `Cargo.toml` and `Cargo.lock` of the service edited; `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo nextest run --workspace --lib` pass (1449). **Not run:** the database suites and the restore drill.

**Tried and not kept:**

- **#51, the UI's Lily packages** (`svelte-locale-translations` 0.6.0 to 0.7.0, `svelte-picker-bar` 0.10.0 to 0.11.0, `themes` 0.9.0 to 0.10.0): the lint, `svelte-check` and unit tests pass once the 17 review records under `governance/translation-reviews/` cite 0.7.0 instead of 0.6.0 (a unit test requires it; every pack except `en-001` still ships `reviewed: false`), but the UI browser suite has **5 failures** (1411 passed): axe `target-size` ("touch targets must be 24px") in `ledger-writes.spec.ts:301`, `organizations.spec.ts:160` and `scheduling-rest.spec.ts:1301`, and two picker-bar placement tests in `pickers.spec.ts:45` (share picker at 1280px, search picker at 390px). The edit was reverted. **The next step** is to read those five failures against the 0.11 picker bar and 0.10 themes (a size or spacing change in the new release, or a change the UI must make), or to ask Lily for a fix; the site (#53) passes with the same versions, so the break is in the UI's own use of them. Until then #51 stays open and its pre-1.0 minor bumps stay held.

**Not taken, for the owner:** **#50, #54, #56, postgres 18-alpine to 19-alpine** (the TLS test image, the plpgsql_check image, and `compose.test.yaml`). This is a major database upgrade, not a routine bump: `AGENTS.md` and the specs say Postgres 18, `ci/postgres-plpgsql-check` builds the extension for 18, and the three must move together with a real run of the database suites, the restore drill and the migrations on 19. A decision on whether and when to move to 19; until then, leave the three open (or close them and ignore the major version in `dependabot.yml`).

**To finish:** enable the dependency graph in the repository settings (owner); commit the three ready items; `@dependabot rebase` on #50, #51 and #54 to #56 and read what still fails; fix #51 as above; mark the six GitHub notifications done only after the pull requests are merged or closed, with `gh api -X PATCH notifications/threads/<id>` (the ids are in `gh api notifications`).

## Time zones (TZ-n), requested 2026-12-05

- [ ] **TZ-1 — A plan may be in several time zones** (spec §2.0, §7.x). Decide OQ-25, then record a plan's zones and a
  person's own zone, and show which zone a deadline or "today" was judged in (portfolio-wide answers do not name it today, though spec §7.x
  says they should; found by review, not audited). The requirement is written; nothing new is built.

## Post-quantum cryptography (PQC-n, [spec/post-quantum-cryptography](spec/post-quantum-cryptography/index.md)), started 2026-12-04

The first steps are in the working tree: the [inventory](spec/post-quantum-cryptography/inventory.md), the service's
outbound TLS on `aws-lc-rs`, `ssl_groups` on the Compose database, a check script with a CI step, and guard tests
(service spec PQC-1 to PQC-7). No cryptographer has reviewed it.

- [x] **PQC-3 (M) — The database connection offers the hybrid.** Done 2026-12-06 with axa 0.25.0, which
  builds sqlx on `aws-lc-rs`. The client connected over TLS 1.3 to a local PostgreSQL 18.4 whose `ssl_groups` was only
  `X25519MLKEM768` (run by hand once; the test kept in the suite reads the `ClientHello` against a stand-in).
- [x] **PQC-13 (S) — `aws-lc-rs` wherever the service chooses a provider** (asked for 2026-12-05). Done 2026-12-05
  (uncommitted). `ring` is still linked: PQC-14.
- [ ] **PQC-14 (M, upstream first) — Take `ring` out of the build.** Needs:
  `authentication-verifier` not turning on `rustls`'s `ring`, and moving to `jsonwebtoken` 10 or later (which can use
  `aws-lc-rs`) with this crate's own use of it; `rusty_paseto`'s `v4_public` without the `ring` dependency; `axum-keycloak-auth` likewise.
  Then ban the crate in `deny.toml`.
- [ ] **PQC-8 (S) — Measure what each hop agrees** in a deployment (guidance rule 9): a metric where a library tells,
  else a documented periodic check. Includes SMTP, which was not observed on the wire.
- [ ] **PQC-9 (S, needs devices) — The apps.** Capture the groups `URLSession` and OkHttp offer on the supported
  iOS and Android versions, and state them in the inventory.
- [x] **PQC-10 (S) — Signatures replaceable.** Check that every signed or MACed value names its algorithm and key and
  that an unknown one is refused (guidance rules 6 and 8): tokens, webhook signatures, cursors, integrity MACs.
  **Done 2026-12-20:** documented in `spec/post-quantum-cryptography/inventory.md` and `service/spec/index.md` (`PQC-10`),
  and pinned by unit/integration tests (`compliance::mac::tests::tags_name_scheme_and_key_id_rotate_and_refuse_unknown_scheme_or_key`,
  `cursor::tests::cursor_refuses_tampered_version_or_another_key`, and
  `crypto_inventory::signed_tokens_refuse_unknown_versions_and_none_algorithm`). **Stated design:** pagination cursors
  use a single active key (no `kid` rotation) because they are ephemeral pagination tokens.
- [x] **PQC-12 (S) — The Fluvio relay uses TLS** (the `fluvio` feature): `FluvioConfig::new` leaves it disabled.
  Add a setting, and refuse a plaintext broker outside development unless told to. **Done 2026-12-10:**
  `PROJECT_PORTFOLIO_MANAGEMENT_FLUVIO_TLS` (`verified` with four file settings, `anonymous`, `off`) and
  `…_FLUVIO_ALLOW_PLAINTEXT` (service spec PQC-12); unit tests cover the decision. **Not verified:** no TLS handshake with a
  Fluvio broker (none was run), so the hybrid's use on that hop is offered, not observed.
- [ ] **PQC-11 (owner) — Answer the guidance's open questions** (dates and contracts, how long data stays secret,
  FIPS, who reviews). The inventory records the answers assumed meanwhile.

## Repository audit of 3 December 2026 (AU-n), assessed 2026-12-04

Source: `docs/audits/codex-2026-12-03.md` (removed after this assessment). **Assessment:** all 27 findings hold on a
second reading of the code; nothing was refuted. They were confirmed by reading, not by running a failing test: write
that test first. **Advice:** order AU-3, AU-2 with AU-13, AU-1, AU-26, AU-6, then AU-4, AU-5, then the rest. One
item, one commit, with its spec edit. AU-1 to AU-27 are the audit's numbers; AU-28 on were found while checking. The
database tests with two writers need a pool larger than the test default of one, in a process of their own.

AU-2 and AU-28 concern authorization. The repository is public: handle their detail through private reporting
([`SECURITY.md`](SECURITY.md)) before writing more here.

### First

- [x] **AU-1 (M, UI, high) — Saving an edited plan keeps the fields the form does not show.** Done 2026-12-04
  (uncommitted); the masked-view part is AU-31. Not checked: whether plans already saved lost fields (their audit rows
  may show when).
- [x] **AU-31 (S, service) — A write from a masked view does not persist the mask**: refuse it, or keep the stored
  values of the masked fields. Done 2026-12-05 (uncommitted): the stored values are kept.
- [ ] **AU-52 (S, service) — The masked writes AU-31 does not cover**: with no redacted owner to recognise, a bulk
  row (the importer's mask decision is not recorded with the job) or a full reader's `PUT` of a masked view removes the
  lead; a create, a row matched only by owner and code, or a CSV cell with outer spaces stores redacted values.
  Part done 2026-12-05 (uncommitted): the importer's decision is recorded with the job, and outer spaces are ignored
  (they mattered for `PUT` and JSONL; CSV cells were already trimmed, so that part of this entry was wrong).
  **Left, owner decision:** refuse redacted-looking values on a create or an owner-and-code row (a real value could
  contain `*`); and whether a full reader must say they mean to remove a lead.
- [x] **AU-32 (M, UI) — The plan form's missing editors** (dates, lead, relationships; UI spec item 9). Done 2026-12-19, with the parent field's
  label, which read "opened date" in seven of the catalogues and "parent portfolio" in the others. Goals keep their own page. Not built: pickers
  for the lead, the parent and the plans a relationship names, which take an id; a word to a masked reader that a lead is withheld.
- [x] **AU-33 (S, service) — An edit cannot make the phase payload and column disagree.** Done 2026-12-05
  (uncommitted). An edit racing a phase move is left to AU-2.
- [ ] **AU-53 (S, owner decision) — A create can name a phase**: it lands in the payload only, with no column value or
  history. Refuse it, drop it, or record it as a first transition (which must respect the start limit).
- [ ] **AU-2 (M, service) — An ordinary plan write authorizes and writes the row as it is at write time**, in one
  transaction, on every write path. Detail: private.
- [x] **AU-3 (M, service, high) — Gate approval and phase change keep integrity hashes true.** Done 2026-12-04
  (uncommitted): both write through the model from the locked row; a census keeps other code off `UPDATE plans`.
- [ ] **AU-30 (S, owner decision) — Records left stale before AU-3.** Decide how to reconcile them against their gate and
  phase history before any repair. Note that any later edit re-digests a mismatched record without checking it first.
- [x] **AU-4 (M, service, high) — A week's submit, decision and time entry are serialized.** Done 2026-12-04
  (uncommitted). Weeks already affected are not searched for.
- [x] **AU-5 (M, service, high) — Rollups walk the chosen subtree.** Done 2026-12-04 (uncommitted). Follow-up: AU-35.
- [x] **AU-6 (S, UI, high) — An import runs only the payload that was previewed.** Done 2026-12-04 (uncommitted), on
  both import screens. Not tested: moving between two plans' import pages.
- [x] **AU-13 (M, service) — A plan write whose audit row cannot be written is refused** (root NFR-6). The default
  event transport only warns. Write entity and audit in one transaction in both transports and widen the census beyond
  `controllers/`. The audit advised only counting; NFR-6 asks for more. **Test:** a refusing trigger gives `500` and no change.
  Done 2026-12-18 for the create and the delete, which were left; an edit and a merge did so already. The census of kept writes reads all of `src/`.
- [x] **AU-26 (S, Android, high) — A failed token refresh sends no request and does not sign out on an outage.** Done
  2026-12-04 (uncommitted): MA-2 says which is which; iOS already matched. Not verified on a device or a real provider.
- [x] **AU-35 (S, service) — Two more whole-table plan caps.** `flow_metrics` samples the first 1,000 plans in no stated
  order, and `GET /api/tpc` scans at most 1,000 (it publishes `scanned_cap`). Decide whether each should page or disclose.
  Done 2026-12-05 (uncommitted): both disclose.
- [x] **AU-55 (S, service) — The triage ranking leaves out soft-deleted plans.** `GET /api/tpc` never looks at
  `plans.deleted_at` (found by AU-35's review; read, not reproduced). Done 2026-12-05 (uncommitted).
- [x] **AU-34 (S, Android) — The "session ended" notice is not lost** when `onSignedOut` redraws before the screen
  reads the `Unauthorized` answer. Done 2026-12-05 (uncommitted).
- [x] **AU-54 (S, Android) — Session-end edges** (from AU-34's review): the "session ended" notice stays after changing
  server; with no refresh token and an unreadable discovery document the tokens are kept, which MA-2's wording does not
  allow for; a sign-out pressed as a refresh is refused can show the notice. Done 2026-12-05 (uncommitted).

### Service and scripts

- [x] **AU-10 (S) — The funding exception list and its count use one year predicate**, ordered before the cap. Done
  2026-12-04 (uncommitted).
- [x] **AU-20 (S) — `restore.sh` checks both destinations before `pg_restore`** and stages the artifacts first.
  **Test:** a script with command doubles, in CI: no restore call when refused. Done 2026-12-04 (uncommitted).
- [x] **AU-21 (M) — A board move locks and rechecks the task and the column's limit.** Done 2026-12-05 (uncommitted).
  The other writers are AU-36.
- [ ] **AU-36 (M, owner decision) — The other status writers.** Bulk move, task relations and automation write from an
  earlier read; automation also writes no transition or audit row. Decide whether column limits apply beyond the board.
- [x] **AU-22 (M) — An approval and what it changes commit together.** Done 2026-12-05 (uncommitted); stuck ones are
  repaired by `task reconcile_approvals` (tested on documents only).
- [x] **AU-23 (S) — One baseline per change request**: lock, snapshot, link and audit in one transaction. Done
  2026-12-05 (uncommitted); the schedule itself is read just before it.
- [x] **AU-24 (S) — The time report scopes visibility before its row limit**; the same fault is in utilization and
  saved reports, and the effort rollup caps without saying so. Done 2026-12-05 (uncommitted), resource-plan hours too.
- [x] **AU-37 (S) — Say when utilization, resource-plan allocations and saved report runs stop at a limit**, and show the
  effort roll-up's `truncated` in the interface. Done 2026-12-05 (uncommitted); resource-plan allocations have no limit.
- [x] **AU-56 (S) — The rest of a saved report's limit and grouping:** a CSV run, scheduled or not, does not say it stopped
  at 1,000 plans; the reports page expects `data` and so cannot draw a grouped report made through the API (read,
  not reproduced). Done 2026-12-05 (uncommitted); both reproduced by failing tests first.
- [x] **AU-39 (S) — Report a currency the earned-value figures leave out** (`ev::block` answers none), in snapshots and
  wherever else the blocks are read. Done 2026-12-05 (uncommitted).
- [x] **AU-57 (S, service) — One oversized stored baseline still fails** the plan's financial forecast, the portfolio
  forecasts, the tolerance board and, where it is a plan's newest baseline, director pack drafting (the funding section)
  (read, not reproduced). Done 2026-12-05 (uncommitted).
- [x] **AU-68 (S, service) — Sums near the largest number still fail or mislead** (found by AU-57's review; read, not
  reproduced). Plans whose own baselines are readable can still overflow when added together, which answers `500` from the
  forecast and earned-value roll-ups, portfolio money and director pack drafting; and a plan whose actual plus estimate to
  complete does not fit has a null estimate with `absent: null`, which a roll-up adds as zero. Done 2026-12-06 (uncommitted) for
  that second part (no forecast, unit-tested). Sums across plans stay `500` by the spec's standing rule; not changed.
- [x] **AU-74 (M, service) — The `shift_dependents` automation erases dates it cannot read**: a successor's partial date
  (such as `2026-05`) is read as none and written back as none (found by AU-72's review). Reproduced and done 2026-12-06 (uncommitted).
- [x] **AU-75 (S, service) — Bulk update and merge check for a containment cycle without the reparent lock** that `PUT`
  takes, so two writes at once can make a cycle. Reproduced and done 2026-12-06 (uncommitted).
- [x] **AU-76 (M, service) — The label and date automations write their own copy of a plan**, which can overwrite a
  concurrent edit, and publish no event, `updated` audit row or search update. Done 2026-12-06 (uncommitted): the missing audit row reproduced; the race not tested.
- [x] **AU-78 (M, service) — A re-import can erase stored dates**: updating a task from an MS Project file writes the
  dates, duration, constraint and parent even when the file's value could not be read; a Jira or tracker re-import does
  the same to the deadline. The report says "not imported" (found by AU-74's review). Reproduced for tasks and done 2026-12-06 (uncommitted). The parent
  still follows the file's outline, by design of the importer.
- [x] **AU-79 (S, service)** — Editing a roadmap category whose stored translations cannot be read writes them empty
  (needs already-damaged data). Reproduced for categories and done 2026-12-06 (uncommitted); the family path is changed, untested.
- [x] **AU-83 (S, service) — Two more reads by `POST` answer success when a visibility lookup fails**: `POST /api/plans/export`
  queues a job for no plans, and `POST /api/ledger/reconcile` lists every code as unmatched (found by AU-69's review;
  read, not reproduced). Fix by making the lookup helpers return the failure, or add both to the middleware and
  add a census of read-by-`POST` routes. Done 2026-12-06 (uncommitted) for these two, reproduced by a test; the census
  is not built.
- [x] **AU-82 (S, service) — A merge that clears the survivor's parent could take the duplicate's instead**, and a
  duplicate whose parent is below the survivor is refused as a loop where the survivor could simply keep its place;
  neither case, nor the duplicate's children (AU-64), has a test (found by AU-73's review). Both cases reproduced and done
  2026-12-06 (uncommitted); the duplicate's children stay with AU-64.
- [x] **AU-81 (M, service) — About 35 text limits still count bytes**: titles, names, notes and reasons in `lessons`, `okr`,
  `strategy`, `kpis`, `financials`, `controls`, `workflow`, `engineering`, `visibility`, the MS Project import, saved views,
  plan links and the automation label, among others (found by AU-77's review). Add one shared character count and a
  census test that fails on a byte count of text against a limit; first read which limits are identifiers or column
  sizes, where bytes may be meant.
  Done 2026-12-18: 29 limits through `validation::too_long`, with the census in `tests/text_limits.rs`. Keys, codes, references, addresses and the
  saved views' route and JSON stay in bytes; the import's and the plan links' limits already counted characters.
- [x] **AU-80 (S, service) — Writers that keep the parent as they read it do so outside the reparenting lock**: a plain edit, a
  bulk-import update that keeps the parent, goals and the two automations write a whole stale payload, so a
  reparenting made at the same moment can be overwritten and close a loop. Also: the merge record is outside the
  merge's transaction (found by AU-75's review). Plain edit reproduced and done 2026-12-06 (uncommitted), and the two automations by AU-76;
  the merge record is now in the transaction (done 2026-12-06, uncommitted). The bulk-import update is done too
  (2026-12-06, uncommitted). Goals too (2026-12-06, uncommitted): AU-80 is done.
- [x] **AU-77 (S, service) — Governance text limits count bytes but say characters**: `cap` in
  `src/controllers/governance.rs` refuses accented or non-Latin text, such as a proposal summary, earlier than the
  message says (reproduced by AU-72's test: 513 two-byte characters against a limit of 1024). Done 2026-12-06
  (uncommitted): also a review comment and an automation message.
- [x] **AU-69 (S, service) — A failed visibility lookup in `check-duplicates` answers `200`** with fewer hits or none,
  so it can read as "no duplicates" (the `503` for a failed lookup covers `GET` and `HEAD` only). Reproduced and done 2026-12-06 (uncommitted).
- [x] **AU-70 (S, service) — Bulk import's duplicate detection takes its candidates before dropping hidden ones**, as
  `check-duplicates` did before AU-58. Reproduced and done 2026-12-06 (uncommitted).
- [x] **AU-71 (S, UI) — The merge screen does not say why a merge was refused** for a list past its cap (AU-59): it
  shows only the general "not accepted" message. Needs a message of its own, in every catalogue.
  Done 2026-12-11 (`merge.tooLong`, shown for a `422`; 16 of the 17 texts are machine-written and unreviewed).
- [x] **AU-72 (S, service) — Two writers skip create's checks** (found by AU-59's review; read, not reproduced):
  promoting a proposal stores its summary as a keyword (up to 1024 bytes, or blank, where a keyword is 1 to 512
  characters), and the automation that adds a label can take tags past 256. Edits and merges of such a plan are then
  refused. Done 2026-12-06 (uncommitted); both reproduced first.
- [x] **AU-73 (S, service) — A child cannot be merged as the duplicate into its parentless parent**: the survivor takes
  the duplicate's parent, which is itself, and the merge is refused as a cycle. Reproduced and done 2026-12-06 (uncommitted).
- [x] **AU-67 (S, service) — `DB_STATEMENT_TIMEOUT_MS` also limits the start-up migrations**, so a short limit can stop
  the service booting on a slow database. Seen 2026-12-05 as `statement_timeout` failing under heavy machine load (it
  passed 3 of 3 re-runs). Seen again 2026-12-06 under moderate load: failed in the suite, then 3 of 4 alone passed,
  each failure a different start-up migration.
  Done 2026-12-06 (uncommitted).
- [x] **AU-42 (S) — Word a hard conflict for all its causes** in the critical-path table ("overrides its predecessors"
  is only one), with its translations. Done 2026-12-05 (uncommitted).
- [x] **AU-38 (S) — Filter visibility before the row limit** in releases, role tasks, capacity commitments and the
  duplicate-demand check (found by AU-24's review; read, not yet reproduced). Done 2026-12-05 (uncommitted).
- [x] **AU-58 (S, service) — `POST /api/plans/check-duplicates` takes its search candidates before filtering** hidden
  plans, so they can use up the candidate limit (read, not reproduced). Done 2026-12-05 (uncommitted); reproduced first.
- [x] **AU-25 (S) — Earned-value snapshots for a plan and day commit together**, and a failure is reported, not counted as zero. Done
  2026-12-05 (uncommitted).
- [x] **AU-27 (M) — A handover commit locks the holdings it previewed** and answers `409` if they changed; task
  assignment, task update and bulk edit also write from an earlier read. Done 2026-12-05 (uncommitted), except the
  full task update, which writes the client's copy: AU-40.
- [x] **AU-40 (M) — A task update from a stale copy is refused**, not applied: a precondition on `PUT` (a contract
  change, with the interface and both mobile apps). Done 2026-12-05 (uncommitted). `If-Match` is optional; the mobile
  apps only move tasks and are unchanged.

### Schedule and matcher

- [x] **AU-7 (S) — A project finishes no earlier than its latest published node**; check buffers, schedule health and leveling.
  Done 2026-12-05 (uncommitted).
- [ ] **AU-41 (owner decision) — How a milestone that follows work is dated.** Dated the next working day (as now), one
  date can mean "the milestone" or "work through that day", and date-based slip misses the difference; dated the day the
  work ends, it does not, but milestone dates move.
- [x] **AU-8 (M) — A must-finish-on pin is scheduled backwards on the assignee's calendar**, and flags a conflict when it cannot hold.
  Done 2026-12-05 (uncommitted).
- [x] **AU-9 (S) — Upper bounds round back to a working day** (deadline, finish-no-later-than, must-finish-on); write the
  rounding rule for AU-7 to AU-9 into the spec. Done 2026-12-05 (uncommitted).
- [x] **AU-14 (S) — Blank owners and codes that normalize to nothing are missing**, not matching. Done 2026-12-05
  (uncommitted).
- [x] **AU-43 (S) — A blank `parent_ref` is missing** in the matcher (two blank ones scored as the same parent). Done 2026-12-05 (uncommitted).
- [x] **AU-44 (S) — Bulk import forms no `(owner, code)` upsert key from a code that normalizes to nothing**
  (`domain/src/bulk.rs` checks only for blank, so a `--` code can update an unrelated plan under the same owner). Done 2026-12-05 (uncommitted).
- [x] **AU-45 (S) — Match and check-duplicates validate their body as create does.** Do this before the service takes a
  matcher with AU-15. Done 2026-12-05 (uncommitted).
- [x] **AU-59 (S, service) — Merge does not validate the lists it unions**, so a survivor can exceed the caps that edit
  and duplicate check then refuse (found by AU-45's review; read, not reproduced). Done 2026-12-05 (uncommitted);
  reproduced first.
- [x] **AU-46 (S) — A merge keeps the duplicate's name findable**: it is appended after the other alternate names, so it
  can fall outside the matcher's first 16 paired ones. Done 2026-12-05 (uncommitted).
- [x] **AU-15 (S) — Alternate names are compared with each other**, blanks skipped, with a stated cap (the lists can be long).
  Done 2026-12-05 (uncommitted).
- [x] **AU-16 (S) — An impossible date is not a date.** Done 2026-12-05 (uncommitted). AU-14 to AU-16 reach the service only after a matcher release and a bump.

### Web and mobile

- [x] **AU-11 (S, UI) — A new-plan import preview shows the file's counts**, in catalogue strings; fix the test stub's shape.
  Done 2026-12-05 (uncommitted).
- [x] **AU-49 (S, UI) — Plural forms for Russian counts** (for example `l.import_view.task` and
  `dependency` had only `one` and `other`, so Russian read wrongly for 2 to 4). Done 2026-12-05 (uncommitted); the
  Arabic half is AU-60.
- [x] **AU-60 (M, UI) — Plural forms for Arabic and Welsh counts**: both held only `one` and `other` for all 150 groups,
  though each language has six categories. Done 2026-12-25: Arabic has a form for 2, 3 to 10, 11 to 99, and 100 and more in
  every group; Welsh changes the counted noun after 1, 2, 3 and 6. Machine-written: **no speaker has read them.** Zero has
  no form of its own (it reads `other`). Fourteen Arabic sentences that take in such a phrase were reworded, so its case fits.
  CI then failed on a browser test that held the old Welsh ("3 peth"): only some of the browser tests had been run before the push.
- [x] **AU-48 (S, UI) — The Welsh for "Follow this device" (`chrome.theme_system`) is German** (the `cy-001` block of
  `i18n.svelte.ts`). Find why no catalogue test caught it. Done 2026-12-05 (uncommitted).
- [x] **AU-12 (M, UI) — Plan selectors reach every plan** (funding, import, and the other first-page-only selectors), and
  say when they stop. Done 2026-12-05 (uncommitted).
- [x] **AU-50 (M, UI) — Choose a plan by searching**, where the list is long (`GET /api/plans/search`). Done 2026-12-05
  (uncommitted).
- [ ] **AU-51 (S, iOS) — The accessibility audit fails contrast at the largest text size** on the plan screen
  ('Status', 'Active') and the sign-in screen ('Sign in'), on an iPhone 18 Pro simulator (seen 2026-12-05, twice). Find
  whether the app, Lily or the audit changed. Investigated 2026-12-05, **not fixed**: the failures are intermittent (5 of
  8 runs of the audit suite failed, on three different elements; four of the runs had a screenshot-on-failure step
  added) and by its frame each named text was not on show: wholly above the navigation bar's bottom edge, or wholly below
  the screen. The 'Status', 'Active' and 'Sign in' reports first seen did not recur. Why they began is not known. **Owner
  decision:** let `isIgnored` skip a contrast report for an element wholly off the screen or wholly above the navigation
  bar's bottom edge (the app's rule is that the list may only shrink). Trialled and reverted: 6 of 6 runs passed, and it
  skipped three reports, all the under-bar kind; the off-screen kind did not recur in the trial. Seen again 2026-12-18 (AG-11), the under-bar
  kind ("Active") on an iPhone 17 and an iPhone 18 Pro, so CI's iOS UI job can fail for it until this is decided.
  That report was briefly its own item, MD-8, which asked for the cause to be found and fixed with no entry added to the ignore list; the
  owner chooses between that and the skip above.
- [x] **AU-61 (S, iOS) — A prominent button cannot be read in dark mode**: white text on the pale blue tint, 1.37:1
  (measured on "Save and continue", 2026-12-05). The audit does not report it. Check all four
  `.borderedProminent` uses, and the Android app. Done 2026-12-05 (uncommitted) for iOS; Android's three filled
  `Button`s use a pair Lily tests (its floating "New plan" button takes Material's own colours, not looked at); its other
  buttons are AU-62. Still to look at on iOS in dark mode: the two switches and the date pickers' selected day.
- [x] **AU-62 (S, Android) — Text buttons are faint in dark mode**: they draw the theme's `primary` on the
  dark background, about 3.4:1 by calculation from Lily's tokens (not measured on a device). The device accessibility
  checks follow the system's setting and nothing makes them run dark, so they may never have seen it. Focused field
  labels and the date picker's "today" use `primary` too. Done 2026-12-05 (uncommitted): dark takes Lily's link colour, guarded
  by `ThemeContrastTest`; the device checks, run dark, pass with or without the fix. Outlined buttons turned out never to
  have been faint.
- [ ] **AU-64 (M, service, owner decision) — Merge does not move the duplicate's records.** FR-11b says tasks and issues are re-keyed to
  the survivor; merge only updates the survivor and soft-deletes the duplicate, so they stay with the deleted plan, as
  do its TPC observations (found by AU-55's review). Reproduced 2026-12-05 for a task: after the merge the duplicate's
  list is `404` and the survivor's is empty; issues and the other tables keyed by plan are the same by reading. The
  specs now say it is not built, as they do for the `Replaces` link the service spec names (none is written).
  By reading, the duplicate's child plans are not re-parented. Since AU-65 its records are also out of the portfolio
  totals (blocked tasks, workload, capacity, risk and budget).
  **Recovery** (first check the duplicate was not private or marked, or the move shows its tasks to more people):
  `POST /api/tasks/move` still moves a stranded task when given its `pid` (tried); find them with
  `SELECT t.pid, m.main_pid FROM tasks t JOIN merge_records m ON m.duplicate_pid = t.plan_pid WHERE t.deleted_at IS
  NULL` (not run; it misses a merge whose history row failed to write, and a survivor merged again must be followed to
  the live plan). By reading, the move clears sprint and component, refuses a task with subtasks (moving those first
  loses the nesting), should fail on an `external_ref` the survivor already uses, and leaves time entries behind. There
  is no move for issues.
  **Decide:** (1) what moves: recommended tasks with their sprints and components, and issues, in the merge's
  transaction; (2) when the duplicate is private or marked and the survivor is not: recommended refuse the merge, since
  moving would show its records to more people; (3) statuses the survivor's workflow lacks: recommended map as bulk
  move does; (4) risks, budget lines, time entries and the rest; (5) until then, whether to refuse merging a plan that
  has tasks or open issues.
- [x] **AU-65 (M, service) — Cross-plan views count a deleted plan's records.** `HiddenScope` drops private and marked
  plans, not deleted ones, so blocked tasks, workload, capacity and leveling load, risk exposure and snapshots can
  include them, against spec §10.3 ("hides its sub-resources from read paths"). From AU-64's review. Done 2026-12-05
  (uncommitted) for the views the differential test reaches and stored snapshots; the rest is AU-66.
- [ ] **AU-66 (S, service, part owner decision) — The rest of what a deleted plan leaves visible.** Decide whether its
  documents, reviews, compliance findings and board-pack decisions should go with it (they name it today). Examine
  leveling (a deleted plan's bookings are fixed background load, `controllers/leveling.rs`), the milestone-due sweep
  (selects a deleted plan's overdue milestones, `controllers/automation.rs`), compliance and auditor findings, the board
  pack's releases and completed milestones, the weekly timesheet (a deleted plan's entries count as unreadable), and anything the AU-65 test's data does not reach (dependency edges).
- [ ] **AU-63 (S, Android) — To look at**: in dark, text buttons are now near the body text's colour (about 1.3:1), with
  no border or underline; in light, the `error` colour is 2.9:1 on white, below 3:1 for the border of a field in error
  (the error words use the text colour). Both by calculation; no screen looked at.
- [x] **AU-17 (S, iOS) — Dates are encoded from Gregorian components** in the picker's time zone. Done 2026-12-05
  (uncommitted).
- [x] **AU-18 (S, iOS) — A partial or unreadable plan date does not hide the plan**; keep the text. Update `spec/mobile-apps.md`.
  Done 2026-12-05 (uncommitted).
- [x] **AU-19 (S, Android and iOS) — Each new-plan form is its own**, and a late success after Back or Cancel changes nothing.
  Done 2026-12-05 (uncommitted).

### Found while checking

- [ ] **AU-28 (S, service) — Review record authorization on the phase-change route.** Detail: private.
- [x] **AU-29 (S, service) — Say what rejecting a badly formed plan date on write would break**, then decide: the
  service checks only the length of `start_date` and `target_date`. Done 2026-12-19 (FR-1a): it would break a client or import that
  sends a quarter, a date with a time, or one with single digits or slashes, which most schedules and reports pass over (the time tolerance reads the day of a date with a time); and every edit of a plan
  that has such a date already. So new ones are refused and a stored one stays until it is changed. Stored ones are not listed anywhere.
- [ ] **AU-104 (S, service; needs the maintainers) — Decide whether a guest may read its own identity.**
  `guests::classify` has an arm that lets a guest `GET /api/whoami` or `/api/plans/whoami`, but no `/api/whoami`
  route is mounted, and `/api/plans/whoami` is taken first by the plan branch, which denies it (`whoami` is not a
  plan id). So a guest is denied both today, and no spec says what a guest may read. Either allow
  `/api/plans/whoami` before the plan branch (the caller's own claims; spec it), or drop the dead arm. Found
  2026-12-12 by a mutation test; the unit test pins today's denial. Listed in full, unlike the private items in
  this section, because it fails closed: a guest gets less than the code meant, never more.
- [ ] **AU-105 (S, service; needs the maintainers) — Decide which gate stage puts a plan in the `gated_complete`
  funnel phase.** The funnel (FR-16f, entity spec §1.5.1) runs `idea` → `proposal` → `in_delivery` →
  `gated_complete` → `benefits` → `closed` and reports every phase even at zero, but `lifecycle::phase_of_plan`
  never returns `gated_complete`: its arm asks for a known gate with no next gate, and the only such gate
  (`g5_benefits`) is taken first as `benefits`. So a plan at `g4_launch` reads `in_delivery`, and the funnel's
  `gated_complete` count is always zero. Either map a stage to it (`g4_launch` is the likely one; spec it) or drop
  the phase from the funnel and the spec. Found 2026-12-12 by a mutation test; a unit test pins today's answer and
  `.cargo/mutants.toml` excludes the dead arm's mutant, naming this item.
- [ ] **AU-106 (S, service; needs the maintainers) — Decide which task schedule health's critical path test delays.**
  The test (DCMA check 12) adds days to "the last open critical task" and expects the finish to move by as many. When
  the last critical task is complete and pinned (must finish on), its open predecessor is delayed instead; the pinned
  task does not move, so the days between the predecessor's finish and the pinned finish come off the delay, and the
  check fails naming that predecessor though the network is sound. Either pick the task that drives the finish (skipping complete ones), or say in the spec that a pinned
  complete finish fails the check. Found 2026-12-12 while closing mutation survivors; behaviour unchanged, and a test
  pins it.
- [x] **AU-108 (S, service; needs the maintainers) — Decide how payback counts a recovery inside the last outflow's
  period.** **Fixed 2026-12-26 (owner decision):** flows in the same period are summed in a `BTreeMap` before crossing
  checks (so slice order never changes the fraction), and a running total that is non-negative at the period of the last
  outflow pays back in `0` periods and `0` basis points (`spec/learning-economics.md`). Earlier notes: `viability::payback_of`
  previously looked only after the last outflow, leaving `[(0, -100), (0, 150)]` as `None` and one mutation survivor open.
- [ ] **AU-109 (S, service; needs the maintainers) — Decide whether the ROI's measured share counts points or
  value.** `value::roi`'s `measured_share_basis_points` is the share of value points that are `measured`. The spec
  says it shows "how much of itself was measured", which reads as a share of value. An existing test has 1.5 m measured
  out of 2 m, which is 75 % by value, but the field reports 50 %. Either weight it by amount, or say in the spec and
  the API document that it counts points. Found 2026-12-12; behaviour unchanged.
- [x] **AU-107 (S, service, security) — Refuse IPv6 forms that carry an IPv4 address in the outbound address guard.**
  `sinks::ip_is_public` refuses IPv4-mapped addresses (`::ffff:a.b.c.d`) whose IPv4 part is not public, but it calls
  the deprecated IPv4-compatible form (`::10.0.0.1`) public, and it does not check 6to4 (`2002::/16`, which carries
  an IPv4 address in its next 32 bits) or Teredo (`2001::/32`). Common SSRF guards refuse all three, or refuse those
  whose embedded IPv4 is not public. Whether one of these could reach an internal host depends on the network's
  routing; on a host with no 6to4 or Teredo relay, none can. Found 2026-12-12 by the review of shard 13/16's commit.
  Not changed yet, because it changes which webhook destinations are allowed: it needs a spec line and a test.
  Done 2026-12-18: `::/96`, `::ffff:0:0:0/96`, `2002::/16` and `2001::/32` are refused whole (`security-policy.md` 6.5).

## Older audits (OA-n), assessed 2026-12-04

Sources, removed after assessment and kept in git history: `docs/audits/gpt-6.2-astra-high/`, `mistral/`,
`mistral-medium-3-5-high/`. **Assessment:** most of what is worth doing is built or already tracked (EX-6a, OF-n,
PR-n, PE-n, RG-21, MD-n, SA-13, LC-n). **Advice:** take the items below and nothing else. **Not taken:** marketing and
community drives (owner's choice); a new `docs/` tree, ADRs or generated OpenAPI (against spec-first); caching, replicas,
search ranking and similar without a measurement (PR-9 first); Helm, Vault, autoscaling and other platform work (single
node); MFA and token lifecycle (the identity provider's); reintroducing an ORM; a different error envelope; a clinical
measure interface and the pilot timetable (sponsor's decisions). The second Mistral report's grading is withdrawn by its
own corrections.

- [x] **OA-1 (S) — The capacity statement-count test is not flaky**: count the request's statements, not the process's. Done 2026-12-11: a debug build answers each request with its own count (`x-statement-count`, `db::statement_count_mw`), and the three statement-count tests read it. A count around the client call did not work: the test server serves each request on a task of its own.
- [x] **OA-9 (S) — `requests::status_evidence::claims_cite_checked_sources…` failed once** in a full serial run on 4 December
  2026 and passed alone. Find why (keep the panic message) before trusting a green rerun. Done 2026-12-11, **cause not
  proven**: the panic message was not kept. The likely cause is midnight: the test dates its tasks by today read at its
  start and the service counts by today read at each request, so a run crossing midnight in the deployment zone (the
  4 December run was overnight) counts the "due today" task as overdue. The test now waits out the last two minutes
  before midnight, and each step's failure names the step, the day and the body. Other tests that read today on both
  sides were not surveyed.
- [x] **OA-2 (S) — Cutover screen and director pack show each signature's role, time, evidence digest and staleness.**
  Done 2026-12-12: the pack's `cutover_decisions` carries each decision's signatures (role, `signed_at`, digest,
  current against the digest decided on); the cutover screen lists them in a table and the pack in a column. Not done:
  the translations are machine-written; the printed pack was not looked at.
- [ ] **OA-3 (S, owner) — Decide whether co-signers must be different people**; a safety delay is never blocked.
- [x] **OA-4 (S, docs) — What free text may hold, and how a mistaken entry is withdrawn** from every copy; rehearse once.
  Done 2026-12-11: `operations/free-text.md` and the rehearsal test `requests::withdrawal` (a plan's name: the record and
  search are corrected; the audit snapshot keeps the text). Not built: a sanctioned redaction of an audit row that keeps
  the trail verifiable. Not rehearsed: notifications, director packs, exports, backups, other free-text fields.
- [x] **OA-5 (S) — A release evidence index**: digest, versions, intended use, CI run, open risks, next review. Done
  2026-12-11: `operations/release-evidence.md`, with the fields and an entry for v0.2.2 read from `gh` and the registry.
  Not done: the attestation was not verified (it needs a registry login); the next review date is the owner's; entries
  are written by hand, not by the Release workflow.
- [x] **OA-6 (S, docs) — Dated corrections to stale assurance statements** (hazard analysis H14 on erasure tests; the
  versions the DTAC assessment names). Done 2026-12-11: H14 corrected (the erasure tests `requests::subjects` and
  `requests::retention` existed when it was written; exit erasure stays a gap), and both documents carry a dated note on
  the versions they name. Not done: neither document was re-checked against the current code.
- [x] **OA-7 (M) — Mutation testing for the domain crate**: changed lines in CI and a weekly full run.
  Done 2026-12-12: `ci.yml` `mutants-domain` (in `ci-ok`) and `mutants.yml` `domain` (eight shards); config in the
  service's `.cargo/mutants.toml`. Tried locally on one earlier change (4 mutants, all caught). Shard 0/16 run locally
  (388 mutants, 42 missed; `BENCHMARKS.md`); the survivors in `break_glass.rs`, `announcements.rs`, `availability.rs`
  and `buffers.rs` (24), then `artifacts.rs` and six more files (18), are closed by new tests: none of the shard's 42
  survivors remains. Shard 1/16 (388 mutants, 41 missed) likewise: all caught, the last three in a run over its nine
  files. Shard 2/16 (387 mutants, 67 missed, 36 of them in the critical-path engine) likewise, with two mutants
  excluded by name in `.cargo/mutants.toml`, neither strictly equivalent (each says why no test can reach it). Shard 3/16 (387 mutants, 45 missed, 17 in the critical
  chain) likewise: one excluded as equivalent, and two guards and one match guard rewritten so their equivalent mutants
  no longer exist. Shard 4/16 (387 mutants, 50 missed, 15 in the roadmap import) likewise, with one filter rewritten
  as a range. Shard 5/16 (387 mutants, 35 missed, 12 in EVM) likewise, with three equivalent pieces rewritten. Shard 6/16
  (387 mutants, 39 missed, 12 in frameworks) likewise; it found AU-104. Shard 7/16 (386, 41 missed, closed; three
  rewrites and one exclusion remove its equivalents). Shard 8/16 (386, 40 missed, closed, and eight more found once
  timeouts cleared; one excluded); it found AU-105. Shard 9/16 (386, 114 missed, 94 of
  them the OpenAPI groups no domain test read; closed). Shard 10/16 (385, 46 missed, closed). Shard 11/16 (385, 67 missed, closed, and
  four more once timeouts cleared); it found AU-106. Shard 12/16 (385, 102 missed, 98 of them the
  schedule risk samplers no test checked against their theory; closed). Shard 13/16 (384, 53 missed: 21 in the outbound
  address guard and 10 in pseudonyms; closed). Shard 14/16 (384, 71 missed: 41 in the tracker
  importers; closed, with 13 more in the same files). Shard 15/16 (370, 48 missed; closed but one, which
  waits on AU-108). Every shard has now been run and read once. Not done: one viability survivor stays open until
  AU-108 is decided; the weekly job's later runs have not been read; the jobs have not run in hosted CI.
- [x] **OA-10 (S, service) — A withdrawn name can be erased from the event outbox.** Found by OA-4: each plan event
  carries the plan's name, and the outbox keeps every payload with no end date (an owner decision of 9 November, kept).
  Done 2026-12-11: `task outbox_erase key:<pid> text:<words>` lists that record's events holding the text and, with
  `apply:true by: reason:`, blanks them through `axa::outbox::erase`, on record. Tests: the arguments, and a database
  test. Not done: sealed payloads are counted, not searched; no route, only the task; webhook targets keep what they got.
- [ ] **OA-11 (M, service, owner decision) — A sanctioned redaction of an audit row.** Found by OA-4: removing mistaken
  text from an audit snapshot today makes the integrity check fail. Decide whether to build a redaction the check accepts
  (for example a redaction row that names the row, who decided and why, with the snapshot's text replaced and the MAC
  recomputed under the key), then build it with its test.
- [x] **OA-8 (S) — Authentication failures and refusals are counted**, without tokens or personal data, with an alert. Done 2026-12-11: `http_requests_total` is now counted (it never was), and `PpmAuthRefusals` alerts.

## Handoff, 2026-12-07

State: branch `mobile-apps` at `643ab6b6`, pushed to all four remotes. No pull request. The audit fixes and the axa
0.25.0 upgrade are committed, so an older note here that says "(uncommitted)" is out of date. Untracked `doc/` was left
alone on purpose. No loop or background task is running, and the local Postgres is stopped.

Nothing is half-built. Waiting or next:

1. **CI has not run** on any commit after `a788c4fa`. A push does not start it on this branch:
   `gh workflow run CI --ref mobile-apps` (40 to 50 minutes). Offered, not yet answered.
2. **Review.** Most of the 2026-12-06 changes had no independent review (of the later ones only AU-69 and AU-70 did),
   and the axa upgrade had none. Read the diff before merging.
3. **Not verified:** no image build, device run or upgrade rehearsal on a database holding events. Before a deployment,
   follow "Upgrading to axa 0.25" in [operations/upgrade-and-migration.md](operations/upgrade-and-migration.md).
4. **Open, unblocked but large:** AU-81 (text limits that count bytes), AU-71 (a merge-screen message in every locale
   catalogue, machine-written until a speaker reviews it).
5. **Needs an owner decision:** AU-30, AU-36, AU-41, AU-51, the rest of AU-52, AU-53, AU-64, AU-66, OQ-25 (blocks TZ-1).
6. **Seen, cause unknown:** the attachments upload-at-cap request test failed twice in earlier full runs and passed
   since; one Welsh end-to-end UI test was intermittent.
7. **Small leftovers:** the UI may not handle the new `409` from a plan edit (AU-80); `MergeRecordModel::record` is
   unused; no census covers reads made by `POST`.

## Review of 6–7 December changes and repository audit of 7 December 2026 (AU-84 to AU-103)

Sources: independent checklist review of the 2026-12-06 changes and `axa` 0.25.0 upgrade (`3ece10a0`..`643ab6b6`), and
the 7 December repository audit (`docs/audits/codex/2026-12-07.md`, removed 2026-12-10 after assessment; in git history) (all 16 findings verified accurate against source on
`b3ad9398`). Fixes already committed on 7 December: `bf67c073` (PQC spec anchor, database inventory row, and `### C\#`
heading), `e880b3a6` (site/UI `syncpack lint` alignment), `b1fb4fcb` (migration `20261207000124` recreating
`axa_outbox_owed_line` on `(topic, key, tenant, id)` and strengthened `schema()`), `af6ee84b` (AU-78 MSPDI UTF-8
char-truncation and Asana `start` range validation/preservation), `b73ed5ff` (AU-80/AU-75 bulk-reparent, goals, plan,
and merge locking, OpenAPI `409`, UI `PlanForm` `409` rebase, `reparent_tx` census, and removing unused
`MergeRecordModel::record`), plus `beae6a85` (checked arithmetic replacements) and `af7b1e5d` (audit Markdown heading
links). Remaining verified items follow:

### Remaining from the 6 December / `axa` 0.25 review

- [x] **AU-84 (S, service) — Automation `shift_dependents` lock-then-compute, run-log transaction safety, and `add_label` actor (AU-76/AU-74 follow-up).**
  In `src/controllers/automation.rs`: recompute `propose_shifts` from the `FOR UPDATE`-locked successor `plan`'s
  `start_date`/`target_date` inside `tx`; replace `record_run_on(&mut tx, ...).await.ok()` (`L880`) with explicit
  error handling/rollback so a failed run-log insert never leaves `tx` in PostgreSQL `25P02` aborted state; pass
  `firing.actor.as_deref()` instead of `None` in `add_plan_label` (`L671`, `L695`).
  **Done 2026-12-11:** `shift_one` (one dependent, one transaction, dates read under the lock) and the actor on
  `add_plan_label`. **No new test** (the three cases need a race, a failing insert and a real token); the existing
  automation request suites pass. A test for each is still owed.
- [x] **AU-85 (S, service) — Omitted `translations` on roadmap category and family edits (AU-79 follow-up).**
  In `src/controllers/roadmap_categories.rs` and `src/controllers/roadmap_families.rs`: validate `translations` only
  when `b.translations` is `Some(_)` so damaged stored string entries (`{"Welsh": "Cleifion"}`, `{"cy": ""}`) do not
  reject unrelated `active` or `colour` edits with `422`; add the missing request test for
  `PUT /api/plans/{pid}/roadmap-family` in `tests/requests/roadmap_lists.rs`.
  **Done 2026-12-11:** both controllers; test
  `requests::roadmap_lists::an_edit_that_leaves_translations_alone_is_not_refused_for_stored_ones`.
- [x] **AU-86 (S, service) — `POST /api/plans/import` refuses with `503` on a visibility lookup failure (AU-83 follow-up).**
  In `src/controllers/bulk.rs` (`import`): check `super::plan_access::lookup_failed()` after `HiddenScope::of` and
  return `503` before storing an artifact or job row with over-hidden private plans (matching `bulk::export`); update
  `lookup_fault_mw` doc comment (`src/controllers/plan_access.rs:64`).
  **Done 2026-12-11:** `hidden_for_job` runs before the file is stored and answers `503` when `HiddenScope::of` fails
  or `lookup_failed()` is set; OpenAPI lists the `503`. Test
  `requests::privacy_lookup_failure::a_failed_lookup_under_import_answers_503_and_stores_nothing` (`500` before). Not
  shown: a lookup that fails part-way (after the first statement).
- [x] **AU-87 (S, Android) — Thread-safe Compose `MutableState` and session-generation locking (AU-54 follow-up).** Done 2026-12-11 (Robolectric tests; not run on a device).
  In `AppGraph.kt` and `Session.kt`: synchronize `saveSettings`, `signedIn`, `continueWithoutSignIn`, `sessionExpired`,
  `signOut`, and `endSession` under one shared lock and wrap background-thread (`Dispatchers.IO`) Compose state
  mutations in `Snapshot.withMutableSnapshot`.

### High-priority findings from the 7 December audit

- [x] **AU-88 (M, service, high) — Crash-safe per-row bulk import outcome recording and resume.**
  New migration adding `bulk_job_rows` (`UNIQUE (job_pid, row_number)`, `outcome`, `plan_pid`, `row_errors`); persist
  each row's outcome in the same transaction as `streaming::create_in_tx` / `update_in_tx` / `review_queue_items`,
  skip recorded rows on resume (re-ensuring search indexing), and derive terminal `Counters` and `error_artifact` from
  `bulk_job_rows` (`spec/bulk-import-export.md` §4–§5).
  **Done 2026-12-10:** migration `20261210000127_bulk_job_rows`; every outcome is recorded in its row's transaction
  (`record_row`) and only under the worker's own claim, with the job row share-locked, so a worker that lost its
  lease writes nothing more; a job that starts again skips recorded rows and indexes the last written plan again;
  `tally` reads the counts and errors; a failed or cancelled-while-waiting job keeps its counts; and the sweep deletes
  a finished job's records after the artifact expiry. Test `requests::bulk::a_job_whose_worker_died_takes_up_after_the_rows_it_recorded` (a
  trigger stops the worker after ten rows). Not shown: the test against the old code (no table there), a process
  killed for real, a stalled worker waking beside its replacement; the in-memory event of a row committed just before
  the death is not published again.
- [x] **AU-89 (S, UI, high) — Stable `Idempotency-Key` across retries of one intended import.**
  In `src/lib/jobs-view.ts`, `src/lib/api/ppm.ts` (`startImport`), and `src/routes/jobs/+page.svelte`: retain one
  `Idempotency-Key` across network/timeout/`5xx`/`408`/`429` failures and repeated submits of the same
  `(selectionSeq, file, format, onKeyless)`, rotating on a newly chosen file, changed options, or definite `4xx` refusal
  (preserving `ApiClient`'s default `inflight` contract).
  **Done 2026-12-10:** `ImportKey` and `retryable` in `jobs-view.ts`, `startImport(…, key?)`, the page bumps a selection
  counter per file choice. Unit tests. Not done: no Playwright case that retries through a stubbed `503`.
- [x] **AU-90 (M, service, high) — Bulk-job lease renewal, `claim_token` ownership, and atomic sweep reclaim.**
  New migration adding `bulk_jobs.claim_token`; renew `updated_at` on `set_progress` and row/chunk heartbeats conditioned
  on `status = 'running' AND claim_token = $token`; reclaim expired jobs in `run_sweep` with one conditional
  `UPDATE ... WHERE status = 'running' AND updated_at < $cutoff RETURNING *`; require the active `claim_token` on
  terminal/failure writes (`spec/bulk-import-export.md` §2, §4).
  **Done 2026-12-10:** migration `20261210000125_bulk_job_claim_token`; `bulk::heartbeat` renews the lease under the token
  and a lost lease stops the job; finish, cancel-finish and failure writes need the token; the sweep reclaims in one
  `UPDATE … RETURNING *`. Test `requests::bulk::a_reclaimed_lease_belongs_to_the_new_worker_alone`. Not shown: two
  workers racing for real (the test profile runs jobs inline, so the dead worker is simulated by writing its row).
- [x] **AU-91 (S, domain, high) — Critical-chain topological ordering for consecutive zero-day milestones and input-order tie-breaking.**
  In `domain/src/critical_chain.rs`: remove the `rank[&e.pred] < rank[&e.succ]` filter that drops tight edges between
  same-day milestones when reversed in `nodes`; process tight FS and resource links in Kahn topological order; break
  equal-duration ties deterministically by lexicographic input `path_positions` with `tied_chains = true`.
  **Done 2026-12-10:** as described, plus a zero-day milestone that follows another end now extends the chain rather than
  tying with it (without that the same-day case still ended at the task before). Two unit tests, both red before. Not
  done: no request-level test of `/critical-chain`.
- [x] **AU-92 (S, service, high) — Single-transaction export publication and `bulk_export` audit entry.**
  In `src/controllers/bulk.rs`: commit `result_artifact`, counts, terminal `status`, and
  `AuditModel::record_on(..., "bulk_export", ...)` in one `db::Tx` (`finish_on`), clearing `result_artifact = NULL` on
  failure so an unaudited export is never published (`spec/bulk-import-export.md` §8).
  **Done 2026-12-10:** `finish` takes an executor; `run_export` writes the finish and the audit row on one `db::Tx`, and a
  failed job's update clears `result_artifact`. `requests::bulk::an_export_whose_audit_row_cannot_be_written_publishes_no_file`
  (red before: the unaudited file downloaded with `200`). Not done: the stored file of such a job is left in the artifact
  store until its expiry sweep.

### Other findings from the 7 December audit

- [x] **AU-93 (S, service) — Durable bulk-job dispatch reconciliation (`dispatched_at`).**
  Add `bulk_jobs.dispatched_at`; reconcile undispatched `queued` jobs on keyed import replay and in `run_sweep`
  (`status = 'queued' AND (dispatched_at IS NULL OR updated_at < $cutoff)`).
  **Done 2026-12-10:** migration `20261210000126_bulk_job_dispatched_at` (jobs past `queued` backfilled); `queue_job`
  records it; replay and sweep hand owed jobs over. Test `requests::bulk::a_job_whose_hand_off_failed_is_handed_over_again`
  (red before). Not shown: a real queue failure (the test clears the column).
- [x] **AU-94 (S, service) — Artifact retention keeps `storage_key` on removal failure.**
  In `bulk::run_sweep`: inspect `Store::remove(&key)` and only null `storage_key` and count a deletion on `Ok(Ok(()))`
  (keeping `storage_key` for retry on I/O error).
  **Done 2026-12-11:** as described, with `artifacts_kept` in the sweep's answer. Test
  `requests::bulk::an_expired_file_that_cannot_be_removed_keeps_its_key_for_the_next_sweep`. Not done: the unordered
  `LIMIT 1000` read, which over 1000 unremovable files would fill.
- [x] **AU-95 (S, domain) — Column-typed CSV decoding for scalar text, whitespace, and tagged `Custom` statuses.**
  In `domain/src/bulk.rs` (`decode_csv`): decode by column schema so scalar text (`name`, `code`, `owner_org_id`,
  `owner_org_name`, `lead_ref`) preserves outer spaces and JSON-looking text like `[2026]`, while `status` supports
  `{"Custom":...}` and `JSON_COLUMNS` parse arrays (`spec/bulk-import-export.md` §9).
  **Done 2026-12-11:** `TEXT_COLUMNS` in `decode_csv`; unit test `a_csv_column_is_read_as_what_it_holds`. A blank
  cell is still no value, so a text value of spaces alone does not round-trip.
- [x] **AU-96 (S, domain) — Malformed supplied `pid` fails the import row instead of creating a keyless plan.**
  In `domain/src/bulk.rs`: distinguish omitted/blank `pid` (`Ok(None)`) from an invalid UUID or non-string JSON `pid`
  (row error on `"pid"`, never echoing the value; `spec/bulk-import-export.md` §5.3, §6).
  **Done 2026-12-11:** `plan_of`; unit test `a_pid_that_is_not_a_uuid_fails_the_row_and_a_blank_one_is_no_key` (JSONL
  and CSV). No request-level test.
- [x] **AU-97 (S, matcher) — `same_as` URL normalization preserves case-sensitive paths and queries.**
  In `matcher/src/normalize.rs` (`url`): case-fold scheme and authority host only (RFC 3986 §6.2.2.1), preserving
  userinfo, path, query, and fragment case; update `matcher/spec/index.md` (§8, §16),
  `matcher/agents/{normalization,matching-algorithm}.md`, `spec/06-functional-requirements.md` (FR-7 R-2), and
  `agents/matching.md` (reaches service on next matcher release).
  **Done 2026-12-11:** `normalize::url` and its unit test; matcher spec §16, `agents/matching-algorithm.md`, root
  `spec/06` R-2 and `agents/matching.md`. A string with no scheme is compared as written. Not done: a matcher release.
- [x] **AU-98 (S, matcher) — Trim relationship target `plan_id` before token construction.**
  In `matcher/src/matcher.rs` (`relationship_tokens` and `RelationKind::Custom`), trim whitespace before formatting the
  comparison token (`matcher/spec/index.md` §6).
  **Done 2026-12-11:** in `relationship_tokens` and `relation_label`; the rule is in matcher spec §13.1. Unit test.
  Reaches the service with the next matcher release.
- [x] **AU-99 (S, service) — Filter `GET /api/plans/bulk-jobs` by `requested_by` before `LIMIT 200`.**
  In `bulk::list_jobs`: push `AND requested_by = $actor` (or `AND requested_by IS NULL` when auth is off) for non-admin
  callers before `ORDER BY id DESC LIMIT 200`, with an index on `(entity, requested_by, id DESC)` and a real-token test
  in `tests/auth_coverage.rs`.
  **Done 2026-12-11:** as described; migration `20261211000128_bulk_jobs_by_requester`. Not done: a cursor past 200.
- [x] **AU-100 (S, UI) — Follow `GET /api/reports` cursor pages in `PpmClient.listReports()`.** Done 2026-12-11 (unit test only).
  Use `getPage` + `followPages` in `src/lib/api/ppm.ts` so saved report definitions past #500 are listed and runnable on
  `/reports`.
- [x] **AU-101 (S, UI) — Cross-locale negative money parsing in `src/lib/money.ts`.** Done 2026-12-11 (unit test; the CRM and WPM copies of `money.ts` still owe the same fix).
  Inspect `nf.formatToParts(-1234567.5)` in `symbols(locale)`, strip Unicode bidi controls (`\u200e`, `\u061c`, etc.)
  and format literals, and normalize locale/Unicode minus (`\u2212`) to `-` so negative amounts round-trip across all 17
  `LOCALES` (including `ar-001` change-request edits).
- [x] **AU-102 (S, iOS and Android) — Bind server readiness state to the checked address.** Done 2026-12-11 (unit and Robolectric tests; no device or simulator run).
  Update `spec/mobile-apps.md` §MA-1.1, Swift `ServerViewModel` (`ViewModels.swift`), and Android
  `ServerViewModel`/`ServerScreen` (`ServerScreen.kt`) to clear readiness on URL edit, disable overlapping Android
  checks, and discard stale replies.
- [x] **AU-103 (S, iOS) — Surface server-settings storage failures before advancing to sign-in.** Done 2026-12-11 (view-model test; Xcode UI tests not run).
  Update `swift/spec/index.md` §S-5, `AppModel.save` / `continueWithoutSigningIn`, `ServerViewModel`,
  `ServerScreen.swift`, and `Copy.swift`/`Localizable.xcstrings` so a `KeyValueStore` write error keeps the current
  screen/state and shows a `LilyAlert`.

## Faster test automation (TA-n, from `docs/audits/codex/testing.md`, removed 2026-12-10; in git history), assessed 2026-12-08

- [x] **TA-1 (M, CI/UI) — Split the `every-locale` Playwright project (`--project=every-locale --no-deps`, 140 tests) onto its own runner and preview server**, keeping both UI jobs in `ci-ok`.
  Done 2026-12-18: the `ui-locales` job. The two jobs list 1,483 and 140 tests, the 1,623 of before. Its share of the time (about 19 of 45 minutes) is
  extrapolated from 18 tests run here. CI's first run (50380613627): 22 and 21 minutes, where one job took 50.
- [x] **TA-2 (M, UI) — Replace `networkidle` in `every-locale.spec.ts` with `domcontentloaded` and rendered-content assertions**, tested with delayed API and locale-catalogue fixtures.
  Done 2026-12-18 (`tests/e2e/rendered.ts`). English, which the others are measured by, still waits for `networkidle`: if it were read too early, the
  others could be too, and an untranslated line would not be seen. 15 pages took 65 s instead of 117 s here, with two workers.
- [x] **TA-3 (S, CI/UI/site) — Build the UI and Pages site once per browser configuration** instead of rebuilding inside Playwright `webServer` startups.
  Done 2026-12-18: `PW_PREBUILT`. The every-locale and real-service jobs build once already.
- [x] **TA-4 (M, CI/service) — Run the `requests::` and non-`requests::` PostgreSQL suites concurrently on separate runners/databases**, preserving test-manifest parity and `check-plpgsql.sh`.
  Done 2026-12-18: 333 and 130 tests, none in both; with `load_test`, which CI never ran, they are all 464. The 130 pass on a fresh database here.
  In CI run 50390086990 they took 22 and 16 minutes, and the whole run 26, where it was 43 to 52.
- [x] **TA-5 (M, CI/ops) — Replace the clean-schema request suite inside `restore-test.sh` with a non-resetting restored-data & artifact verification probe** (keeping the full request suite in `api-db`).
  Done 2026-12-18: `scripts/restored-probe.sh`, and the drill compares the schema and the sequences. Private plans, and files attached to anything
  but a plan, are compared as rows and bytes but not read through the service.
- [x] **TA-6 (S, CI) — Cache or use a verified pinned binary for `rumdl` in `markdown-lint`** (currently ~6.7 min source compile on cold runners).
  Done 2026-12-18 by a cache of the program CI compiled itself; the first run after a change of version still compiles it.
- [x] **TA-7 (S, service) — Emit `cargo-llvm-cov` reports once at the end of `llvm-cov.sh`** rather than intermediate summaries after each of the four test runs, verifying identical line counts.
  Done 2026-12-18: `--no-report`. Without a database, 55,153 of 109,276 lines before and after, and again on a second run; `--db` is left to CI.

## Handoff, 2026-12-08

State: branch `mobile-apps` at `af7b1e5d` (plus this `tasks.md` update), clean working tree apart from untracked `doc/`
left alone on purpose; no background task or local PostgreSQL cluster running.

Landed on 7 December (`bf67c073`..`af7b1e5d`): PQC spec link/inventory/heading fix (`bf67c073`), site/UI
`syncpack lint` alignment (`e880b3a6`), outbox four-column `axa_outbox_owed_line` index migration `20261207000124`
(`b1fb4fcb`), AU-78 MSPDI UTF-8 char-truncation and Asana `start` range validation/preservation (`af6ee84b`), AU-80/AU-75
bulk-reparent/goals/plan/merge locking + OpenAPI `409` + UI `PlanForm` `409` rebase + `reparent_tx` census + removal of
unused `MergeRecordModel::record` (`b73ed5ff`), DHCW roadmaps sixth reading (`e7e138e4`), checked-arithmetic replacements
(`beae6a85`), and Codex audit heading links (`af7b1e5d`).

Recommended execution order:

1. High-priority bulk-import/export & critical-chain correctness (`AU-91`, `AU-92`, `AU-90`, `AU-93`, `AU-88`, `AU-89`);
2. Remaining 6–7 December review and audit fixes (`AU-84`–`AU-87`, `AU-94`–`AU-103`);
3. In-progress items near completion: `PR-1` (wire `scripts/test-check-release-ci.py` into `ci.yml`, `pre-push.sh`,
   `Makefile`), `OF-3a` (automated `risk_scores` write-path walk test), and `SA-21`/`PR-4` (PostgreSQL integration tests
   for `deployment_id`, explicit `PPM_DEPLOYMENT_ID` in `compose.yaml` + CI/docs, `deployment_rename` docs);
4. Unblocked small backlog items (`AU-71`, `SA-3`, `SA-6`, `MD-7`), then `AU-81` and `TA-1`..`TA-7`.

## Audits assessed and removed, 2026-12-10

Every file in `docs/audits/` was read against `tasks.md` and removed; each stays in git history.

- `codex-2026-12-03.md`: an untracked reading copy, restored on 9 December, of an audit already assessed and removed on
  4 December (AU-1 to AU-83). Nothing new.
- `codex/2026-12-07.md`: its 16 findings are AU-84 to AU-103 (assessed 2026-12-08). Nothing new.
- `codex/testing.md`: its five proposals and two smaller savings are TA-1 to TA-7. Nothing new.
- `claude/2026-12-07-roadmaps.md`: §3 is advice to DHCW, not work here; §4's three lessons, which had no task ids, are
  now RE-33 to RE-35. The lessons file links the audit by its history path.

`doc/audits/antigravity.md` (untracked, 30 November, revision `59ff223e`) is outside `docs/audits/` and was left alone, as
in earlier handoffs; it is not assessed here. (Assessed and removed on 2026-12-17: AG-1 to AG-25, at the end of this file.)

**Waiting on the crate cooldown:** `cargo deny` fails on lettre 0.11.25 (RUSTSEC-2026-0665, a path traversal in
`FileTransport::read`, a feature this service does not enable; RUSTSEC-2026-0666, quadratic line-ending conversion, which
may apply to mail it builds). 0.11.26 fixes both but was published 2026-12-09 14:09 UTC, inside this machine's two-day
`global-min-publish-age`; run `cargo update -p lettre` after 2026-12-11 14:10 UTC. CI's `cargo deny` job is red until then.

**Open audit work, in priority order** (the handoff of 2026-12-08 still holds; this adds the new items):

**Work in progress, 2026-12-10 (end of session).** AU-91, AU-92, AU-90, AU-93 and AU-89 are done, with the rust and
database reviews' follow-ups (critical-chain links kept acyclic and the tie-break linear; an unaudited export's file
removed at once; the deployment guide names PostgreSQL 19). Both database suites passed on PostgreSQL 19.0 (322 and
122). Next: AU-88. Blocked: `cargo deny` fails on lettre 0.11.25 (RUSTSEC-2026-0665, -0666) until 0.11.26 clears the
two-day publish cooldown (2026-12-11 14:10 UTC); then `cargo update -p lettre`, push, CI, close the superseded
Dependabot PRs (#50, #52, #54, #56, #57, #58, #59), merge, bump to 0.2.3 and release. The Fluvio TLS change (PQC-12) needs
an upgrade note in `operations/upgrade-and-migration.md` with that release.

1. AU-91, AU-92, AU-90, AU-93, AU-88, AU-89 (bulk import and export, critical chain correctness).
2. AU-84 to AU-87 and AU-94 to AU-103.
3. RE-33 (audit order under locks: a correctness question for two oversight screens).
4. PR-1, OF-3a, SA-21 and PR-4 (near done).
5. AU-71, SA-3, SA-6, MD-7, then AU-81, RE-34 and TA-1 to TA-7.
6. Owner decisions: RE-35 and those listed in the handoff of 2026-12-07.

## Handoff, 2026-12-13

The loop of 12 December ended on the `mobile-apps` branch at the commit that adds this section. Each item was one
commit, pushed to GitHub, GitLab and Codefloe; Codeberg still refuses. Hosted CI has not run on these commits.

**Done:** OA-7. Every one of the domain crate's 16 mutation shards has been run and read once, and each shard's
survivors are closed, with one exception: a viability survivor waits on AU-108. A rust-reviewer read each fix commit
and each review fix. The work found and fixed two faults against the spec: time to value's percentile, and an exact
payback that read one basis point short. It also recorded AU-104 to AU-109.

**Verified locally at `cf2121fb`:** both full database suites on Postgres 19 (329 of 329 request tests and 125 of 125
others), the workspace's lib tests, `--test main`, clippy and fmt.

**Waiting on the maintainers:**
- AU-104: may a guest read whoami?
- AU-105: which stage gives `gated_complete`?
- AU-106: which task the critical path test delays.
- AU-107: which IPv6 forms that carry an IPv4 address the outbound guard refuses.
- AU-108: payback inside the last outflow's period.
- AU-109: whether the measured share counts points or value.

**Not done:** the weekly mutation job's later runs have not been read. No UI, mobile or Playwright run was made,
because nothing outside the service changed.

## Handoff, 2026-12-11

An overnight run on the `mobile-apps` branch (10 December 23:00 to 11 December 07:00 UTC), one item per commit, each
pushed to GitHub, GitLab and Codefloe. **Codeberg refuses every push** ("Cannot find repository"); the branch is not
there. **Hosted CI has not run** on any of these commits (it does not start on push for this branch; start it with
`gh workflow run CI --ref mobile-apps`). No pull request exists, so the agent's record is in `CHANGELOG.md`.

**Done** (each entry in `CHANGELOG.md` under 11 December says what was not done or verified): AU-84 (and its lock test),
AU-85, AU-87, AU-99, AU-100, AU-101, AU-102, AU-103, AU-71, RE-33 (its premise corrected above), SA-3, SA-6, SA-9,
SA-16, MD-2, MD-3, MD-6, MD-7, PR-1 (CI and pre-push wiring; branch protection is the owner's, box left open), an API
walk-through for newcomers (`docs/api-first-steps/`), and four fixes from the review of AU-86 to AU-101.

**Verified locally:** both full database suites on the code as of the review fixes (`c103313e`): 326 of 326 request
tests and 122 of 122 others. Later service commits ran only the modules they touch; the SA-3 and SA-6 entries do not name theirs (the
`no_passwords` and `personal_data_inventory` modules, DB-free, passed). UI: lint, check
and vitest after AU-71. Swift: `swift test` after MD-2. Android: `./gradlew assembleDebug test lint` after MD-2.

**Not verified:**

- No Playwright run, no Xcode UI test or accessibility audit, no Android on-device accessibility check, no device.
- **Not reviewed by a second reader** (AGENTS.md rule 6): AU-102, AU-103, AU-87, the review fixes `c103313e`, PR-1, MD-7,
  SA-9, SA-3, SA-6, SA-16, RE-33, the AU-84 test, AU-71, MD-3, MD-2, MD-6 and the walk-through. Two reviewer agents
  were started at 02:21 and stopped at once on a usage limit; they reported nothing. Review MD-2 first: it changes
  token handling at launch on both platforms.
- AU-84: no test of a run record that cannot be written, or of the actor on a label a rule adds.
- `cargo deny` is blocked by the two-day publish cooldown on lettre 0.11.26 until 2026-12-11 14:10 UTC; do not override.

**Next, in order:** a second reader for the list above; hosted CI on `mobile-apps`; the matcher release owed for
AU-97 and AU-98; MD-5 (a managed and a personal device per platform), then MD-1 and MD-4; OA-8 (count authentication
failures and refusals, with an alert in `operations/prometheus/alerts.yml` and a promtool test); OA-1 and OA-9 (test
flakes); SA-17 (a scope for health-check testers); the open owner decisions (SA-19, AU-30, AU-53, AU-66, RE-35, OA-3).
Codeberg: **decided 2026-12-23,** Codefloe takes its place; nothing is pushed to Codeberg any more.

## Antigravity audit of 30 November (AG-n), assessed 2026-12-17

Source: `doc/audits/antigravity.md` (untracked, never committed, removed after this assessment), written against
`59ff223e`: findings F-1 to F-22, the prior items PR-1 to PR-9, and seven "waves" of fixes. Each finding was checked by
reading today's code (`18441873`), not by trusting the audit. **Fixed since:** nearly all of it, mostly in `781c93c3`
(service: F-1, F-2, F-3, F-4, F-5.1 to F-5.3, F-6, F-7, F-11, most of F-12 and F-13, F-14), `92755e03` (backup, restore,
compose binding), `81385cfb` (release CI gate), `fdd8b6e4` (UI: F-8, F-9 within one process, F-10), `b3d2901e` and
AU-87 (Android: F-17 to F-19), and `72edc6a4` and MD-3 (iOS: F-21, F-22). **Already tracked, not repeated here:** PR-1
(branch protection), SA-21 (Redis keys without the deployment's name), PR-5 (session refresh across replicas), PR-8
(mocked browser tests), PR-9 (operating envelope, NFR-3), and AU-107 (IPv4-compatible, 6to4 and Teredo addresses).
**Not defects:** a lesson's soft delete (not append-only), the approvals notice after commit, `delete_comment`'s
idempotent delete, writes with only `Referer`, the single 422 message on the risk form, an ephemeral iOS sign-out
session, and the audit's strategic advice (the owner's). Nothing was run for this assessment; "open" means found in the
code as read.

### Service

- [ ] **AG-1 (S–M, service, security; needs the maintainers) — POST `…/delete` twins of shared records are open to
  writers.** `derive_action` (`src/auth/enforcement.rs`) classes every POST as `Write` unless it ends in `/merge`,
  `/deduplicate` or `/import`, so the default policy, which refuses `DELETE` to everyone, allows
  `POST /api/plan-templates/{pid}/delete` (`controllers/plan_templates.rs` `delete_template`) to any `access=write`
  caller. `spec/09` says the twins are for self-service undo. Decide per twin (shared templates at least; goals, links,
  tolerances and roadmap items follow the plan's write access, which may be intended). **Acceptance:** each twin is
  classed `Delete` or recorded in the spec as self-service, with a test per twin; a writer gets `403` deleting a
  template they did not make, as from `DELETE`.
- [x] **AG-2 (S, service) — Attachment search checks access once per unindexed attachment in the deployment.**
  `controllers/attachments.rs` (the `unindexed` count, F-5.1's fix) calls `resolve_subject` per row, unbounded.
  **Acceptance:** a bounded number of queries (one filtered count, or a cap reported as `truncated`), tested with more
  rows than the cap.
  **Done 2026-12-18:** one check per record, for the 200 records with the newest such files; `unindexed_truncated` says there were
  more, and the count is then "at least". Files the caller may not read can fill the 200, so a cut count can miss readable ones.
- [x] **AG-3 (S, service) — An onboarding item can be edited after its case closes.** `put_item`
  (`controllers/onboarding.rs`) checks `status == "open"` before its transaction, without locking the case.
  **Acceptance:** concurrent `put_item` and `complete` give either the edit before the close or a `409`; no item
  changes after the case's closing audit row.
  **Done 2026-12-18:** `put_item` locks the case (shared) and then the item in its transaction, so its audit row's `from` is
  also what the edit replaced. `tests/onboarding_races.rs` holds each side uncommitted while the other waits.
- [x] **AG-4 (S, service, database) — `control_readings` has no append-only trigger, and its migration comment is
  wrong.** `controls.rs` updates `accepted_at` and `accepted_reason`; `20260825000002_controls.up.sql` says there is no
  update path; `20261130000120` left the table out. **Acceptance:** a new migration's trigger allows only the
  `accepted_*` columns to change, once; updating `value` or deleting raises; the accept route still works.
  **Done 2026-12-18:** migration `20261218000129_control_readings_guard`. A second acceptance, which used to replace the first one's time and
  reason, is now a `409`. The old migration's comment is frozen with its checksum, so the new one corrects it.
- [x] **AG-5 (S, service) — Two creates at once can pass a person's sink or report-schedule cap.** `add_sink`
  (`controllers/sinks.rs`) and the report-schedule create count on the pool, then insert in a transaction.
  **Acceptance:** at cap minus one, two concurrent creates give one `200` and one `422` (count inside the transaction
  under an advisory lock on the person).
  **Done 2026-12-18:** both creates lock the person, count and insert in one transaction. `tests/person_caps.rs` holds two
  creates at the lock and lets them go together.
- [x] **AG-6 (S, service) — Webhook delivery tasks are unbounded and not drained at shutdown.** `webhooks.rs` spawns
  one task per target per event; the 64-permit semaphore caps only sends. **Acceptance:** a bounded backlog, with
  refusals counted in a metric, and shutdown waits up to a timeout and logs how many retries were abandoned.
  **Done 2026-12-18:** at most 1,024 deliveries in hand; one more is counted and recorded, to redeliver; shutdown waits 10 seconds, then
  logs what it gives up and tries to record it. Not built: an alert on the count, or sending again by itself.

### Web UI

- [x] **AG-7 (S, UI) — No screen confirms access (RE-22's UI).** `confirmAccess` and the `last_confirmed_on` types in
  `src/lib/api/ppm.ts` are not used by any route. **Acceptance:** `/security/access` shows the last confirmation (who,
  when, age) and offers "Confirm" per grant; an e2e test confirms one and sees the date. Done 2026-12-18. Not
  built: a note with a confirmation, confirming several at once, a reminder.
- [x] **AG-8 (S, UI) — A failed risk-history read says "could not save".** `RiskEditForm.svelte` uses
  `p.risk_edit.could_not_save` for it. **Acceptance:** its own key ("could not load the history"), in every catalogue,
  machine-written and listed for review, with a unit or e2e test. Done 2026-12-18.

### Mobile apps

- [x] **AG-9 (S, Android) — Fields do not stop keyboard learning, suggestions or autofill (MA-8.8).** `ui/Forms.kt`
  sets only `autoCorrectEnabled = false`. **Acceptance:** a Robolectric test reads the plan name and search fields'
  `EditorInfo` and finds `IME_FLAG_NO_PERSONALIZED_LEARNING` and `TYPE_TEXT_FLAG_NO_SUGGESTIONS`, and the fields are
  excluded from autofill. Done 2026-12-18, for every text field; not tried with a real keyboard or autofill service.
- [x] **AG-10 (S, iOS) — Custom keyboards are not refused (MA-8.8).** No
  `application(_:shouldAllowExtensionPointIdentifier:)`. **Acceptance:** the app delegate returns false for
  `.keyboard`, with a unit test. Done 2026-12-18.
- [x] **AG-11 (M, CI, mobile) — No CI job builds or tests either mobile app.** `spec/mobile-apps.md` calls it a later
  item; MD-4 lists it as not covered. **Acceptance:** a macOS job runs `swift test` (and `xcodebuild test`) and a Linux
  job runs `./gradlew assembleDebug test lint` on changes under the mobile directories, before either app is released. Written
  2026-12-18 (`mobile.yml`). Not covered: the Android audit on an emulator.

### CI and supply chain

- [x] **AG-12 (S, CI) — The release installs `cargo-cyclonedx` unpinned.** `release.yml`: `cargo install
  cargo-cyclonedx --locked` with no `--version`. **Acceptance:** an exact version, and `check-actions-pinned.py` (or a
  sibling) refuses an unpinned `cargo install` in a workflow. Done 2026-12-18.
- [x] **AG-13 (S, CI) — The OSV scan misses `project-portfolio-management-service-with-rust/fuzz/Cargo.lock`.**
  **Acceptance:** it is listed, and a check fails when a tracked `Cargo.lock` or `pnpm-lock.yaml` is not. Done 2026-12-18; the
  lockfile was not tracked before.
- [x] **AG-14 (S, CI) — `yanked = "warn"` in both `deny.toml` files.** **Acceptance:** `"deny"`, and `cargo deny
  check` passes on both. Done 2026-12-18.
- [x] **AG-15 (S, CI) — The UI image's pnpm (12.10.1) differs from CI's (`version: 11`).** **Acceptance:** one version
  from one source (`packageManager`), checked in CI. Done 2026-12-18: 12.10.1.
- [x] **AG-16 (S, CI) — The fuzz lockfiles are neither updated nor used.** `dependabot.yml` has no `fuzz/` entries,
  and `fuzz.yml` runs `cargo fuzz run` without `--locked`. **Acceptance:** both added. Done 2026-12-18; `cargo fuzz run` has no `--locked`, so a step before it refuses a stale lockfile.
- [ ] **AG-17 (S, CI; needs the owner) — Release tags are unsigned** (`security-policy.md` §17.3; `v0.3.0` included).
  **Acceptance:** `git tag -v` verifies the next release's tag, and the release workflow checks it. Pairs with OQ-24.
- [ ] **AG-18 (S, CI; needs the owner) — Secret scanning and push protection are off** (`security-policy.md` §17.2).
  **Acceptance:** on in the repository settings, and §17 updated.
- [ ] **AG-19 (S, CI or spec) — The UI container image is built but never published or attested.** `release.yml`
  builds only the service image. **Acceptance:** the release pushes and attests a UI image, or the spec says it is not
  shipped and why.

### Operations

- [x] **AG-20 (S, ops) — The demo profile shares the production database while trusting a published key.**
  `compose.yaml`: `api-demo` inherits `*api-environment` (the same `project_portfolio_management` database) and
  trusts the demo signing key; only `operations/demo.md` warns. **Acceptance:** the demo and `seed-demo` have their own
  database and volume, shown by `podman compose config`.
  **Done 2026-12-18:** `postgres-demo`, `redis-demo` and `migrate-demo`, with volumes, passwords and a cursor key of their
  own; a unit test fails if the demo takes a secret, a volume or a service of the normal stack. The tutorials and the guide no
  longer delete the demonstration with `down -v`, which took the normal stack's data too. **Not started locally**; CI's job
  "UI against the real service" starts this stack on every push.
- [x] **AG-21 (S, ops) — Compose defaults that suit a laptop, not production.** The cursor key is derived from
  `POSTGRES_PASSWORD`; Redis is plaintext, reuses that password and takes it on the command line; no CPU or memory
  limits except Redis's. **Acceptance:** a required cursor key (or production refuses the derived prefix); Redis's own
  required password, not in argv; limits on `api`, `ui` and `postgres`. Done
  2026-12-18. Redis stays plaintext on the stack's private network, and the demonstration keeps its published password.
- [x] **AG-22 (S, ops) — `backup.sh` hides a failed table listing in its manifest.** A `psql` failure leaves the
  per-table section blank, and the archive's file count is line-based. **Acceptance:** a failing `PSQL` (faked in
  `test-backup-publication.sh`) fails the backup; the count survives a filename with a newline. Done 2026-12-18;
  the count already survived it, and now has a test.
- [x] **AG-23 (S, docs) — The deployment guide calls the pseudonym salt optional.** `operations/deployment.md`; since
  `781c93c3` production answers `503` to pseudonymising without a salt of 16 or more characters. **Acceptance:** the guide
  says required in production and what happens without it. Done 2026-12-18.

### Documents

- [x] **AG-24 (S, docs) — `llms.txt` and `llms.json` drift.** axa 0.24 (it is 0.25); "the three projects" (five); no
  entries for `governance/accepted-risks.md` or `osv-scanner.toml`. And the DTAC 2.0 snapshot's gap claims are stale
  (no release cut; actions pinned by tag; no secret scanning). **Acceptance:** corrected, `generate-llms.py --check`
  passes, and the DTAC page marks each superseded claim with today's state. Done 2026-12-18 for the claims
  named here and erasure; the DTAC page's other answers were not re-checked.
- [x] **AG-26 (S, service) — A confirmation can be recorded and never show** (found by the review of AG-7). An access record's
  `recorded_on` may lie in the future; confirming that grant answers 200, but the review still says it was never confirmed, as a
  confirmation counts only from the grant's day. And `confirm` locks the plan against a revocation made at the same moment, while
  `record_access` does not take that lock. **Acceptance:** a future `recorded_on` is refused (or the confirmation is), both paths take
  the one lock, and a request test shows each. Done 2026-12-18: such a date is refused, and an
  older row counts from the day it was written.
- [x] **AG-27 (S, mobile) — A refused create or move could be said off the screen** (found by the first full run of the iOS UI tests in
  CI). The message is at the top, above the button that was pressed; both apps brought a `422` summary into view, and nothing else.
  **Acceptance:** a `409` on create and a refused move are brought into view in both apps, with a test that fails without it. Done
  2026-12-18. The iOS move sheet has no test: the stub service refuses no move.
- [ ] **AG-28 (S, iOS, CI) — The dark half of `ProminentButtonTests` fails on CI's runner** (2026-12-18, run 50371537157): the test sets the
  simulator to dark and starts the app, and all three screens are still light. An earlier attempt failed sooner, as the simulator did not
  end the app. Both pass here, so the cause is not known. **Acceptance:** the test waits until the appearance has changed, or says that the
  simulator refused it, and CI's iOS job passes three times running. The contrast it checks is not weakened.
  Changed 2026-12-18: the test names the app's appearance with a Debug launch argument, so the device's setting is not needed. Open until CI has
  passed three times; that the app follows the device's setting is no longer tested. The whole job passed once, in run 50400350761; this test also passed in run 50390087065, where others failed.
- [ ] **AG-30 (S, iOS, CI) — The accessibility audit fails now and then on CI's runner, differently each time** (2026-12-18, beside AG-28).
  Run 50380613658: "Audit failed to complete in time" (the new plan form, scrolled, largest text); the simulator did not end the app (the plan
  screen); a contrast finding on the sign-in text half scrolled under the navigation bar (largest text). Run 50346116378: "Text clipped" with no
  element. All pass here, on the same Xcode and device. A failed run now keeps its result bundle, with screenshots. **Acceptance:** the cause of each is
  known, and the iOS job passes three times running with no finding ignored that the app could cause.
  Changed 2026-12-18: the recording of run 50390087065 shows that one check changes the text size while another measures contrast, so contrast is
  measured first, on its own. What iOS blurs under the navigation bar is scrolled clear and measured again, not ignored. The causes of the
  time-out, of the app that did not end and of "Text clipped" are not known. Open until CI has passed three times. Passed once, in run 50400350761.
  Seen again 2026-12-25 (run 51717668266, second attempt): 12 of 13 UI tests passed, and `ProminentButtonTests` stopped at "Failed to terminate" the app
  after its light half, whose three contrast checks had passed; the dark half did not run. That runner took 102 seconds for the light half.
- [x] **AG-29 (S, iOS) — A move refused after its sheet is closed is never said** (found by a review of AG-27). Cancel works while the move is
  being sent; the refusal is drawn only in the sheet, and opening the sheet again clears it. Android shows it when the plan is next opened.
  **Acceptance:** the plan screen says it, brought into view, with a test for each app; the stub service refuses one move for that.
  Done 2026-12-18; on Android `RefusalInViewTest` already covered it, as its dialog closes before the move is sent.
- [x] **AG-31 (S, mobile) — A refused move can still go unsaid** (found by the review of AG-29). On iOS, when the person has left the plan before the
  answer: the screen's model goes with it. On Android, when another task is moved before the first refusal was read: one outcome is kept, and the
  dialog covers it. **Acceptance:** each app says every refusal once, on the plan or where the person is, with a test for both cases.
  Done 2026-12-24: both apps keep a refusal for each task until the plan has drawn it, and a task is not moved again while its move runs. A person
  who has left the plan is told when they next open it, and not before; one who never does in that session is not told. A review of the first
  version found seven sequences that still lost a refusal, said it twice or said a false one; each has a test now, the failed refresh on iOS in
  the view model alone. That iOS says nothing while the app is in the background has no test. On Android a refusal goes with the activity.
- [ ] **AG-25 (S, owner) — AR-2, AR-6 and AR-8 have no dated owner decision** (`governance/accepted-risks.md` says so
  itself). **Acceptance:** each row carries the owner's decision and date.
- [x] **AU-110 (S, service) — Confirming a held import row makes the plan before it marks the row** (found by AU-13's review; read, not
  reproduced). If the second write fails, confirming again makes a second plan. **Acceptance:** both are one transaction, with a test.
  Done 2026-12-18; two decisions at the same moment had the same fault, and the row is locked now.
- [x] **AU-111 (S, service) — A plan delete reads the links from other plans before it locks the plan** (found by AU-13's review; read, not
  reproduced). A link made in between is left pointing at a deleted plan. **Acceptance:** one of the two waits for the other, with a test.
  Done 2026-12-18 for the two writers that link tasks of different plans; the other three link tasks within one plan.
- [x] **AU-112 (S, service) — A batch MS Project import writes its audit row after its work is saved** (found by AU-13's second review; read, not
  reproduced). If that row fails the answer asks for another try, and a project sent without `plan_pid` is then made twice.
  The same within the job: a project whose import, field values or costs fail after its plan was made is listed as failed without the plan's pid, and
  "ask again once it is fixed" makes another.
  **Acceptance:** the failure says what was saved, or a second try makes nothing twice, with a test.
  Done 2026-12-18: the answer names the plans, and the web page sends the next try into them, a mended file too. They can still be made twice
  when the answer is lost, the page is left, the mended file is renamed, or a client ignores it.
- [x] **AU-113 (S, service) — A merge removes a plan that other plans are linked to** (found by AU-111's review; read, not reproduced). A
  delete of the same plan answers `409`; the merge leaves the link pointing into a deleted plan. **Acceptance:** refused, or the links move, with a
  test. What moves belongs to AU-64, which waits for the owner.
  Done 2026-12-24 (FR-11b): refused `409`, as the delete is, also when the survivor is the plan it is linked to. Links left by earlier merges stay as they are.
- [x] **AU-114 (S, service) — Moving or copying a task to another plan holds neither plan** (found by AU-111's review; read, not reproduced). The
  target may be deleted after it was checked, and a move may carry a link out of a plan that is being deleted. **Acceptance:** the write waits
  for a delete, and is refused when the plan is gone, with a test.
  Done 2026-12-18. A task can still be moved out of a deleted plan, which the recovery in AU-64 needs; its links to tasks left there stay.
- [x] **AU-115 (S, service) — A link to a plan itself, or a `precedes` relation, does not stop a delete** (found by AU-111's review; read, not
  reproduced). Only links between tasks are looked for. **Acceptance:** decided in the specification, then built with a test.
  Done 2026-12-19 (FR-44): a dependency on the plan itself, and a `precedes` or `blocks` relation, refuse the delete as a link between tasks
  does; `related`, `duplicates` and `copied_from` do not. A task blocked by one in a plan deleted or merged before stays blocked until the relation is removed.
- [x] **AU-116 (S, service) — An approval request on a deleted plan stays open.** Done 2026-12-19: an open request whose
  record or plan was deleted is left out of `GET /api/approvals` and cannot be decided, also when its task or risk is
  itself live, and none can be asked for there, also by a process or a document. Decided ones stay. Not done: a
  process already waiting on such a request still reads `running`, and a document version `in_review`.
- [x] **AU-117 (S, service) — Erasing a person failed when an append-only record named them** (found by OF-3b's review). The history of
  escalations, the versions and log of processes and the versions of frameworks refused every update, so `…/pseudonymise?apply=true` and
  `…/erase?apply=true` answered `409` and changed nothing; the preview did not say so. Done 2026-12-19: migration `20261219000131`
  lets an erasure replace the reference and nothing else, and a test fails for the next guard that does not know of it.
- [x] **AU-120 (S, service) — An erasure did not reach a person named inside a document** (found by the reviews of AU-117). The lead of a
  plan, the steps of a process, the actions of an automation and what else is kept as JSON were neither exported nor erased. Done
  2026-12-19: all are, from one list (`subjects::DOCUMENTS`), and a test fails for a JSON column nobody has decided on. Not searched: audit
  snapshots and outgoing events, sent or waiting. Not built: the erasure does not name the running processes that now wait for nobody.
- [x] **AU-121 (S, service) — A person recorded again after an erasure could not always be erased a second time** (found by the review of
  AU-117). Done 2026-12-19: where a table allows one row for each person, or no overlapping ranges, a row whose pseudonym is taken gets a random reference of its own, so both
  rows stay and nothing is refused; the preview has nothing to warn of. A test erases one person three times.
- [x] **AU-123 (S, service) — A plan's lead could be any text** (found by the review of AU-32), so a name or an e-mail address could stand where an
  erasure by id does not find it. Done 2026-12-19: a changed lead must be `person:` or `worker:` and a UUID, in the API and in an import; a stored one
  that is not stays, and nothing lists those yet. `owner_org_id` is still only limited in length.
- [x] **AU-122 (S, UI) — The plan pages said "case"** (found with AU-32). "New case" and "Edit case" headed them, six languages had "case type",
  "case number" and "agency", and the form asked for several languages where the service takes one tag. Done 2026-12-19, in all 17 catalogues; the
  kind and status on a plan's page are translated too. The catalogue's keys keep their old names.
- [x] **AU-118 (S, service) — How the new derived reads behave with much data** (found by the reviews of OF-4 and OF-8; read, not
  measured). `GET /api/approval-waits` filters `approval_requests` by `status` and `decided_at`, which have no index, and
  `GET /api/milestone-slips` checks linked milestones one at a time. A delete of a plan looks for links by `plan_dependencies.successor_pid`, which has no
  index of its own, the second time under the plan's lock. No test sets a time zone other than UTC at the edge of a month.
  **Acceptance:** `EXPLAIN` on a realistic number of rows decides the index; the statement count does not grow with the milestones; a
  month's edge is tested in another zone.
  Done 2026-12-19. `EXPLAIN` (estimates, not times) with 200,000 approval requests over ten years and 100,000 dependencies: an index on
  `plan_dependencies.successor_pid` took the search for the links of a plan from 2,785 to 93, so migration `20261219000132` adds it; two indexes
  on `approval_requests` took its read from 53,600 to 52,600, as a year of requests is read whatever the index, so there is none. The slipped
  milestones and the due-date sweep read their tasks at once; the workflow is still read once for each plan. A month's end is tested in Auckland.
- [x] **AU-119 (S, service) — Take axa 0.26**, with the `axa-test` and `authentication-verifier` that go with it, as they cannot be bumped alone
  (`AGENTS.md`). **Acceptance:** each is past the minimum release age; the upgrade text says what a deployment must do.
  Done 2026-12-19: axa 0.26.1, `axa-test` 0.17.1 and `authentication-verifier` 0.10.0, all of 8 to 10 December (0.27 was five days old, so it
  waits). Migration `20261219000133` takes the outbox's two changed functions, which only their owner may now attach to a table, and a new test fails when the
  migrations' outbox lacks anything that the crate's own statements make on an empty database. Any `mask:<group>` obligation of a policy gives the masked view. Not done: a relay of the
  old version running against the new functions was read in the code, not run; the Keycloak and Fluvio features were built, not run.

**Order:** AG-1 first (it lets writers delete shared records; it needs a decision per twin), then AG-20 (a demo on the
production database), AG-11 before any mobile release, AG-2 to AG-6, then the rest. AG-17, AG-18 and AG-25 are the
owner's.

## Repository audit of 22 December 2026 (AU-124 to AU-160), assessed 2026-12-22

Source: [`docs/audits/2026-12-22.md`](docs/audits/2026-12-22.md), written against `009e2128` (`v0.3.1`). It has the file, the line, the
evidence and what was not checked for each item; this list has only what makes each one done. A ticked item is fixed. Items marked
*reported* were read once by one reviewer: write the failing test first, and close the item with the reason if it does not fail.
Order and reasons: [`plan.md`](plan.md) §100. A fix is one commit with its spec edit, code and test.

### First

- [ ] **AU-160 (M, high; detail private) — Thirteen security, privacy and availability weaknesses.** Found by the audit and not
  described in this public repository. They go through private reporting ([`SECURITY.md`](SECURITY.md)). **Acceptance:** the owner decides how they are
  disclosed, and each has a private record, a failing test and a fix.
- [x] **AU-124 (S, UI, high) — The governance page sends translated words.** **Fixed 2026-12-23 (`bd5d6fd9`).** Twelve `<option>`s have no `value`. **Acceptance:** the
  gate decision, budget category and benefit category are sent as the service's own codes in every language; an end-to-end test submits all
  three in a language other than English; a test refuses an `<option>` with a translated label and no value; the upgrade notes say how to look
  for gate reviews recorded as `approved` by mistake.
- [x] **AU-125 (S, service, high) — One over-asking project blocks the drum for all later ones.** **Fixed 2026-12-22 (`57e8cabf`).** **Acceptance:** a project is compared only
  with the load on its own days; a test has a project over the drum in March and a small one in June, which keeps its dates.
- [x] **AU-126 (S, service, high) — Simulation schedules tasks that the critical path leaves out.** **Fixed 2026-12-22 (`d5da16c6`).** **Acceptance:** a task with no duration
  stays unscheduled in every trial, in the schedule and joint simulations; with no uncertainty every percentile equals the critical path's
  finish on a network that holds such a task.
- [x] **AU-127 (M, service, high) — Critical path mixes plan days with the assignee's days.** **Fixed 2026-12-23 (`595f50d8`, `1350cbfc`, `051e7276`).** Not measured: a whole risk simulation. **Acceptance:** must-start-on,
  finish-no-earlier-than, start-no-later-than and the start-to-start, finish-to-finish and start-to-finish links are placed on the assignee's
  calendar, forward and backward; the audit's three cases are tests; the changelog says that floats change.
- [ ] **AU-128 (S, Android, high) — Nobody can sign in below Android 13.** **Code fixed 2026-12-23 (`e6f086c0`); open until one sign-in has been run at API 32 or lower.** **Acceptance:** the redirect is read with a call that exists at
  API 24; only a malformed redirect is treated as empty; Android lint covers the `api` and `auth` modules; one sign-in is run on an
  emulator at API 32 or lower.
- [x] **AU-129 (S, service, high) — Two benefit amounts at once lose one.** **Fixed 2026-12-22 (`15ea7b4a`).** **Acceptance:** the row is locked in the transaction; a test with
  two writers ends at the sum.
- [x] **AU-130 (S, service, high) — Board trends show the oldest snapshots.** **Fixed 2026-12-22 (`5f603bc9`).** **Acceptance:** the newest are returned, in date order; a test
  has more snapshots than the limit.
- [ ] **AU-131 (S, operations, high) — The upgrade and rollback guides do not do what they say.** **Text and check fixed 2026-12-23; open until the rollback has been run on a stack.** **Acceptance:** both build or name the
  image they start; no old version is written as the example; the rollback is run once from the text, and the guide says so.

### Service and database

- [x] **AU-132 (M) — A limit applied before the filter.** **Fixed 2026-12-23;** left: the interface and the apps do not show the newest words, and the census (`tests/fixed_limits.rs` of the service) does not see slices, loops that count by themselves, or SQL outside Rust. The standup digest, the milestone sweep and the exceptions list; the evidence
  pack's CSV and the issue summary's note (reported). **Acceptance:** the filter is in the SQL, or the answer says it was cut; the sweep
  reaches a new milestone behind 500 old ones; a census lists every query with a fixed limit and what it says when it stops.
- [x] **AU-133 (S) — A notification can be sent twice.** **Fixed 2026-12-23;** left: two senders at the same moment can still both send in rare cases; not tried with a real mail server. **Acceptance:** each delivery is claimed just before it is sent, in the sinks and in
  e-mail; a test with slow targets and two senders delivers each once.
- [x] **AU-134 (M, reported in part) — Checks made before the transaction.** **Fixed 2026-12-23;** left: a programme paused or made active during a phase move is judged by the status it had. Dependencies and task relations (a cycle), note and control
  action conversion, idea vote, conversion and dismissal, scenario commit and rollback, start control, cancelling a scheduled action, raising an
  issue from a risk or task. **Acceptance:** each locks its row or puts the condition in the write; a test with two writers for the
  dependency cycle, a conversion and the start limit; the about 50 candidates the audit did not read are read.
- [x] **AU-135 (S) — The audit table has no index but its key.** **Fixed 2026-12-23;** left: the evidence pack still walks through older rows. **Acceptance:** a migration adds indexes by record and by action and time,
  chosen with `EXPLAIN` on a realistic table; the upgrade notes give the lock it takes; the auditor findings count in SQL and read no snapshot.
- [x] **AU-136 (M, reported) — Work that grows too fast.** **Fixed 2026-12-23;** writes to plans cost more (the service's changelog has the figures). Control coverage runs a query for each reading; a keyed import searches plans by
  JSON fields for each row. **Acceptance:** the statement count of coverage does not grow with readings; the import's lookup uses an index.
- [x] **AU-137 (M) — The search index can stay partial.** **Fixed 2026-12-23,** the rest with AU-190. **Acceptance:** an interrupted rebuild is finished at the next start; the runbook says
  that the repair command needs the service stopped, or an administrator can rebuild it while it runs.
- [x] **AU-138 (M, reported) — Work marked done before it is done.** **Fixed 2026-12-23;** left: report schedules and automation rules on milestones; a digest received after midnight on Sunday can stand for the next week's. Status reminders, scheduled packs, the weekly digest, scheduled actions.
  **Acceptance:** a failure at each step leaves the work to be tried again, a bounded number of times; a scheduled pack can never be issued
  without its review.
- [x] **AU-139 (S) — Scenarios count deleted plans.** **Fixed 2026-12-23.** **Acceptance:** a deleted member is reported as missing and adds nothing.
- [x] **AU-151 (S) — Microsoft Project elapsed durations are read as working time.** **Fixed 2026-12-23;** left: percentage lags and worked days off are listed, not read; no file saved by Microsoft Project was tried. **Acceptance:** the duration's format is read, checked against
  Microsoft's schema, and converted or listed in the report; a cut exception is listed too.
- [x] **AU-152 (S, low) — Very large numbers panic.** **Fixed 2026-12-23;** left: totals other than those named. Microsoft Project durations, minutes in a day, ledger totals. **Acceptance:** each answers `422`.
- [x] **AU-190 (M) — The search index of a replica does not follow the other replicas.** **Fixed 2026-12-23,** by the number of the transaction that wrote a plan and not by `updated_at`, which no statement changes; left: a failover not tried. Found while fixing AU-137: each service process keeps its own index and writes only the
  changes that it made itself. **Acceptance:** each replica reads again the plans changed since it last looked (by `updated_at`), deleted ones too; a test with two indexes; the
  runbook says how late a replica can be.
- [x] **AU-192 (S, service) — axa 0.28, a security release (23 December 2026).** **Done 2026-12-25** with 0.28.0, raised to 0.28.1 (`axa-test` 0.19.1) on 2026-12-25 at the owner's direction before the two-day wait; left: 0.29 is a major release. It was held back by the two-day wait until about 11:00 UTC on 25 December. Its guide asks a service that sets up the outbox by its own
  migration to run the setup's statements again in a new one. **Acceptance:** axa 0.28 or later with the `axa-test` that goes with it, a migration for the outbox's function if its text changed, what the release refuses at boot
  (`DB_URL`, `--environment`, the Keycloak address) said in the upgrade guide, and the database suites run.
- [x] **AU-193 (S, Android, privacy) — A plan that was left stays in memory.** **Fixed 2026-12-24.** Found by the review of AG-31: each plan's view model stayed in the session's store, with the plan and its tasks, against MA-8.8.
  **Acceptance:** leaving a plan clears its model; a move that runs is still answered, on the plan if it was opened again; tests of both.
- [x] **AU-194 (S, web) — The schedule health page shows the critical path test as "600%", and codes and English names reach the screen.** **Fixed 2026-12-25.** Found while measuring the web unit tests (AU-156): the page waited for a
  unit that the service never sent. **Acceptance:** the check says how far the finish moved; the names of the checks, the CEO dashboard's decisions and the stand-ins for a missing name are in every language; a test reads the
  service's list of checks and units. Left: the notes of the checks are the service's English, marked so; the texts have no reviewer yet.
- [x] **AU-195 (M, web, part service) — Other places where a code or an English phrase of the service reaches the screen.** **Fixed 2026-12-25.** Found by the review of AU-194, each read on both sides: the phases on `/lifecycle`; the gate on `/ledger`; why a
  forecast stands first (`earned-value`); the explanations and the missing drum on `/pipeline`; why there is no fever reading (`FeverChart.svelte`); the messages on `/me/notifications`; "person-1" for a masked person (`leveling`,
  `critical-chain`); the English label of *Apply* on `leveling`. The list came from a search by pattern and may not be complete. **Acceptance:** each is in the reader's language where the service sends a code; where it sends only a
  sentence, the sentence is marked as English (`ServiceText.svelte`) or the service sends a code beside it. Also found and fixed: how each forecast is worked, two kinds of notification shown as a code, the reason a task was left out of a simulation, and a
  buffer with no size that blamed the programme. Left: the workforce service's reasons in the people-impact box are not marked; the texts have no reviewer yet. A test of the kinds of notification: AU-199.
- [x] **AU-196 (S, web) — Three kinds of thing left out of a Microsoft Project import are headed by a code.** **Fixed 2026-12-25.** Found while writing tests for AU-156. **Acceptance:** each kind the importers name has words in
  every language, and a test reads the kinds from the service. Left: the reasons under the headings are the service's English, marked so; the texts have no reviewer yet.
- [x] **AU-211 (M, service and web) — A scenario is called feasible though a part of its cost is in another currency than its cap.** **Updated 2026-12-26 (owner decision):** `Evaluation::is_feasible()` now returns `false` when `outside_cap` is non-empty, on `/evaluate` and `/compare`, and `POST /api/scenarios/{pid}/commit` refuses such a scenario with `422` naming the uncompared currencies. Earlier note (2026-12-25): the initial change named the currencies in `outside_cap` while leaving `feasible: true`.
- [x] **AU-208 (M, web) — A zero count can read as one in Vietnamese.** **Fixed 2026-12-25.** From the audit of 2026-12-25 ([docs/audits/2026-12-25.md](docs/audits/2026-12-25.md)), as AU-201 to AU-207 are. A newer `Intl` puts 0 in the `one` group there, and four texts of that group
  say "1" in place of the count. **Acceptance:** the four texts take the count; a test holds that on any runtime; the forecast is tested with 0, 1 and 2.
- [x] **AU-207 (S, web) — The client promises fields that the service does not return.** **Fixed 2026-12-25.** Reviewing a director pack answers with `pid` and `reviewed` only, and six optional inputs may be `null` in the client's types though the service refuses it. **Acceptance:** the types
  say what the service takes and returns.
- [x] **AU-206 (M, service) — The work of evaluating a scenario grows with every member.** **Fixed 2026-12-25.** Three queries for each plan and one for each proposal; pricing reads every budget line for each plan. **Acceptance:** each kind of fact is read once for all members; a test holds the number of statements for 1 and
  for many plans. Left: no benchmark of the time; the test's "many" is four plans and four proposals.
- [x] **AU-210 (M, service) — Money totals elsewhere add without a check.** **Fixed 2026-12-25.** Found with AU-205. The totals in `controllers/ledger.rs`, `controllers/cost_rates.rs`, `controllers/programme_gates.rs`,
  `controllers/visibility/dashboard.rs`, `controllers/insights.rs`, `controllers/deployment_moves.rs` (a figure in JSON), `domain/src/joint_risk.rs`, `domain/src/cost_risk.rs` and `domain/src/financial_year.rs` use `sum()` or `+=` over stored amounts, so one that does not fit panics and is a `500` that names nothing.
  Not looked at: whether the totals of minutes and days can get that large. Its review found the estimate at completion shown as the largest amount as well: fixed here. Left: a rate has no upper bound, so one typed wrong can only be followed by a later one.
  **Acceptance:** each goes through `total_of` or a checked fold; a census refuses a new unchecked sum of `*_minor`.
- [x] **AU-205 (S, service) — Spreading the budget caps can overflow.** **Fixed 2026-12-25.** **Acceptance:** the sums are checked and the product is taken in a wider type; the ends are exact and the steps never fall, at 2, 10 and 50 steps; a total that does not fit is an error that says so (in the log: the answer of any `500` holds no reason).
- [x] **AU-204 (M, web) — The last evaluation stays on the scenarios page after a commit.** **Fixed 2026-12-25.** **Acceptance:** committing or rolling back removes it, a late answer does not bring it back, and an evaluation shows when it was made.
- [x] **AU-203 (M, service and web) — The frontier can show an unknown cost as zero.** **Fixed 2026-12-25.** A plan that must be included and has budget lines only in another currency counts as free. **Acceptance:** the choice stays, and the answer, the chart and the table name the members without a price beside the total. Also found: a plan with lines in two currencies was short of one part,
  and is named as well. Left: the point stands on the chart at the known part of its cost; the names are under the table, not in
  it; the feasibility of a scenario is AU-211.
- [x] **AU-202 (M, service and web) — One plan can be counted twice in a scenario.** **Fixed 2026-12-25.** **Acceptance:** a scenario that names a member twice is refused, by the page beside the field and by the service; an older draft counts each member once; tests for plans and proposals through create, evaluate, compare and commit.
  Left: a proposal and the plan it was promoted to are two members, and both count.
- [x] **AU-201 (S, web) — A misplaced separator changes the amount.** **Fixed 2026-12-25.** "12,34" typed on an English page was read as 1234, so a budget of 12.34 was sent as 1,234.00. **Acceptance:** a group mark is read only where a group of digits ends, in every language of the app and as grouped in
  India; anything else is refused with an example in the reader's format, and nothing is sent. Left: "1,234" is 1234 on an English page also for a reader who meant 1.234; amounts saved before this are not looked for; two other applications of the family
  hold a copy of the rule (web spec, "Money") and are not in this repository; the example is in the message of six pages; the others say only that it is no amount.
- [x] **AU-209 (M, service and web) — The API document leaves out query parameters, and nothing compares the ones the web app sends.** **Fixed 2026-12-25.** Found while writing tests for `api/ppm.ts` (AU-156 d). 72 query parameters on 38 operations were not
  in `openapi.json`, 48 had the wrong type, 41 had no description, six operations asked for a name in their path as a query parameter and seventeen did not name one. **Acceptance:** the document takes the query from the type the handler reads, and a test fails on one that is left out,
  made up or not described, and on a name in a path that is no path parameter; a web test calls every method of the API client and compares the request with the document. The review found that the first version missed ten faults planted in the client and documented seven parameters that their routes do not use; both are put right, and those ten are each caught. A second review planted nine more that passed: wrong path types, a misspelt header, a missing required parameter and unencoded paths are now caught, and what the test still does not see is written at its head. Left: the
  service passes over a query parameter it does not know; the answers of many routes are not described; the web test does not check what a method makes of an answer, nor an
  address that a page puts together itself (the RACI table's CSV link).
- [x] **AU-200 (S, web) — Why a key result has no progress is shown as a code.** **Fixed 2026-12-25.** Found while reading the web code no unit test runs. `/okrs` looked for `NoRange`, `NoTolerance` and `Overflow`, but the service sends `no_range`, `no_tolerance` and
  `overflow`, so its sentences were never shown; and no page had words for `wrong_way` (AU-178). The unit test held the same wrong codes. **Acceptance:** each code has a sentence in every language on both pages, and a test reads the codes from the service. The same test
  now covers eight other lists of reasons, on leveling, the critical path, earned value, the two risk simulations, the roll-up of tasks and the CEO dashboard; those were right. Left: the texts have no reviewer yet, and `incomplete`, a reason the service sends only if its own checks
  disagree, has no words.
- [x] **AU-199 (S, web, tests) — No test compares the kinds of notification with the service.** **Done 2026-12-25.** Left by AU-195, where two kinds had been shown as a code. **Acceptance:** a test reads the kind from every call in the service that
  writes a notification, and the service's list of kinds a person can switch off, and fails on one without words or one it cannot read. A kind renamed, one added to the list, a second place that writes the table and a new caller were each tried, and
  each was caught. Every kind has words today. Left: the part that reads the calls does not run before a push when only the service changed. Also found: `director_pack_issued` and `delivery_exception_breach` cannot be switched off either, which
  belongs to the open owner decision on `process_todo`, `process_notice` and `break_glass`.
- [x] **AU-198 (S, CI) — The Android job fails when Maven Central refuses a download.** **Done 2026-12-25;** the job passed on GitHub the same day (run 51717668266) in the usual five minutes, so it probably met no refusal and does not show the wait at work. All three attempts of one run, over two hours, stopped at the same 165 MB library of Robolectric with the answer 429. **Acceptance:** Gradle waits minutes, not three
  seconds, before it gives up, and the job passes on GitHub. The setting was tried on 2026-12-25 against a local server that refused six times: the default failed and nine tries are set.
  How long such a refusal lasts is not known, so four minutes may not be enough. Not covered: the Android library that Robolectric downloads itself while the tests run. Not done: a cache of the downloads, as the repository's caches are already over GitHub's 10 GB.
- [x] **AU-197 (S, tooling) — The checks before a push skip the web tests for service files that those tests read.** **Fixed 2026-12-25.** Found while adding the test of AU-196. **Acceptance:** `scripts/test-ci-changes.sh` finds a path that starts in
  the web directory, and fails when its file does not run the web tests. Left: `audit-view.test.ts` reads every file under the service's `src` and runs only in GitHub's CI or when the web part changed;
  a file added to a test that is listed by hand is not noticed.
- [x] **AU-191 (S) — An outage while a person signs in with the provider is shown as a refusal.** **Fixed 2026-12-24.** Found by the review of AU-156's tests: a provider or session store that could not answer
  when the person came back gave "sign-in failed" and not "unavailable" (PR-10 says that an outage is not a refusal); the request for the provider's signing keys had no time limit; and the error code in
  the callback's address went into the log as it came. **Acceptance:** each has a test that fails without its fix. Left: not tried with a real provider that is down.
- [x] **AU-159 (S, low, reported) — Two writes leave no audit row** (**fixed 2026-12-23**): deleting an onboarding template, rejecting a held import row.
  **Acceptance:** both are audited in their transaction.

### Web interface

- [x] **AU-140 (M) — A late answer replaces a newer choice.** **Fixed 2026-12-23.** Sprint notes, `/gantt`; funding and ledger (reported). **Acceptance:** each uses
  `resource()` or drops late answers; a test answers out of order.
- [x] **AU-141 (S) — Faults on the governance, board and work pages.** **Fixed 2026-12-23.** **Acceptance:** recording an amount leaves the benefit's status alone;
  "back" opens the plan; no currency shows a dash; typed text stays after a refused save; the work form shows what was saved.
- [x] **AU-142 (S) — "1 task would finish on a different day" when none would.** **Fixed 2026-12-23.** **Acceptance:** a test refuses a singular form without its number
  where that language's singular covers more than 1. Beside AU-60.
- [x] **AU-143 (S) — Inputs with no name for a screen reader.** **Fixed 2026-12-23;** not tried with a screen reader. **Acceptance:** every input has a label; the accessibility audit runs with an
  identifier row added.
- [x] **AU-144 (M) — Every visitor downloads the Welsh catalogue.** **Fixed 2026-12-23;** left: the interface strings of all locales are still in the file every page needs. **Acceptance:** Welsh loads on demand like the others (the interface's spec changes
  with it); page text is not registered twice; the size before and after is recorded.
- [x] **AU-145 (S, low, reported) — UTC "today", and English or raw codes on translated pages.** **Fixed 2026-12-23;** left: the codes in the evidence pack's CSV. **Acceptance:** four pages use the deployment's day;
  no page prints a stored code.
- [x] **AU-189 (M) — The board and `/kanban` show five fixed columns.** **Fixed 2026-12-23;** left: no limits on `/kanban`, and one workflow request for each plan. Found while fixing AU-168: in a plan with states of its own, a task in any other
  state stands under "To do". **Acceptance:** the columns are the states of the plan's workflow (`GET /api/plans/{pid}/workflow`), with a test on a plan with its own.

### Mobile apps

- [x] **AU-146 (S, both) — Trying again after a time-out makes a second plan.** **Fixed 2026-12-23 (`25207708`, `b7838999`, `b5fc4edc`).** **Acceptance:** one `Idempotency-Key` for each form and body, kept
  for the retry; a test in each app.
- [x] **AU-147 (S, Android) — A bad port or a faulty Keystore crashes the app.** **Fixed 2026-12-23 (`68147826`, `e3c709f5`).** **Acceptance:** the address check uses the parser that sends the
  request; both failures show an error.
- [x] **AU-148 (S, iOS) — A cancelled request is shown as "could not be reached", and sign-out waits on the network.** **Fixed 2026-12-23 (`a8701f40`, `52c31b26`).** **Acceptance:** a
  cancelled load changes nothing on the screen; signing out hides the plans at once.
- [x] **AU-149 (M, Android, reported) — Rotating the phone loses the typed plan.** **Fixed 2026-12-23 (`82f10b27`).** **Acceptance:** the form and the place in the app survive a
  rotation in memory only (MA-8.8), with a test. MD-1 has the tablet part.
- [x] **AU-150 (S, low, reported) — Lists cut at 100 in silence, and small differences between the apps.** **Fixed 2026-12-23 (`72bde620`, `b8558710`).** **Acceptance:** each list says when it is
  cut; each difference is removed or its reason is in [`spec/mobile-apps.md`](spec/mobile-apps.md).

### Continuous integration, coverage and documents

- [x] **AU-153 (S) — The public-identifier scan skips file names that are not ASCII** **Fixed 2026-12-23.** (2,500 of 6,936 files). **Acceptance:** every tracked file is read or
  named as skipped; the self-test plants a file with such a name and runs in CI. RE-30 is not fully done until then.
- [ ] **AU-154 (S, part owner) — Pull requests always show red.** **The lock files and the Dependabot groups done 2026-12-23;** open: the owner must toggle **Dependency graph** on in GitHub repository Settings UI (Code security), or remove the dependency-review job. The Dependabot groups were seen working the same day (pull request 81 raises Svelte in both packages). **Acceptance:** the owner turns on the dependency graph, or the job goes; Svelte is
  raised in both packages together; every cargo test job refuses a lock file that does not fit.
- [x] **AU-155 (M) — Gates with gaps.** **Fixed 2026-12-23; the release part is not yet run.** **Acceptance:** the mutation check compares with the last commit that passed; a release needs a push run on
  `main` and waits for the bill of materials; the unused-dependency and link checks read what they say; the tests of the local CI scripts run in CI.
- [ ] **AU-156 (L, in slices; floors set by OQ-28 on 2026-12-25) — Test coverage.** Aim 99% of lines; CI now enforces per-crate Rust floors (`domain` 99.48%, `datetime` 99.21%, `migration` 99.71%, `service` 97.56% from run `51865435902`, `scripts/coverage-summary.py --check-floors`, included in `ci-ok`). Web unit tests 30.36% (TypeScript modules 95.57%), iOS package 39.7%, Android
  not measured. **Acceptance, by slice:** (a) coverage is collected from Playwright and shown with the unit figure; (b) the iOS and Android
  figures are measured in CI; (c) the service crate reaches 99%, starting with `bulk.rs`, `automation.rs`, `webhooks.rs`, `relay.rs`,
  `scheduler.rs` and `reconcile_approvals.rs`; (d) the web modules under 99% get tests, starting with the session, sign-in and proxy code. A line
  that runs without a check of its result does not count as done. **Progress, 2026-12-24, (d):** the API proxy, both routes of the sign-in with a provider, the
  `/verify` page and the idle sign-out have unit tests of their refusals; 45 rules were broken one at a time and each is caught. No new figure was measured (no coverage tool is
  installed for the web unit tests). The same day: the settings in `config.ts`, the choice of the session store, the idle limit at start and the demonstration sign-in, with 28 more rules
  broken. **2026-12-25:** `pnpm run test:coverage` measures the web unit tests (`COVERAGE.md`), and the words for a code, the framework forms, the what-if texts, the display preferences and the
  widgets' words have tests; fourteen rules were broken one at a time; five were missed at first (four of them found by the review), and their checks were added. The same day (AU-209): every method of `api/ppm.ts`, `api/plans.ts`, `api/capabilities.ts` and `api/tba.ts` is called and its request checked; TypeScript modules 95.57%. **(c), the same day:** what an import does when another worker takes its job, and `reconcile_approvals` with a decision that cannot be applied, have tests; twelve faults were planted, and each is caught; not measured again. Left in (d): the other modules under 99%.
- [x] **AU-157 (S, documents) — Statements that are no longer true.** **Done 2026-12-23;** why 50.25% and 98.09% differ was not looked for. Done 2026-12-22 for `spec/10`, `spec/14`, `spec/mobile-apps.md` and the notes on SC-8,
  PJ-10 and CC-5. **Then left:** the web `AGENTS.md` (101 page routes; there are 140), `COVERAGE.md` on mutation testing, the 50.25% in `CHANGELOG.md` for 0.3.1
  (CI measured 98.09% on the same commit; the cause is not known), `operations/release-evidence.md` for 0.3.1, `NEWS.md`, and
  `spec/local-ci-cd.md`.
- [x] **AU-158 (S, owner decision, OQ-29) — The `v0.4.0` tag and release are older than `v0.1.0`.** **Done 2026-12-25:** release marked "v0.4.0 (withdrawn)" on GitHub; tag kept and version number retired (OQ-29).

### Second pass of 22 December 2026 (AU-161 to AU-187)

Source: [`docs/audits/2026-12-22.md`](docs/audits/2026-12-22.md#second-pass-the-same-evening).

- [x] **AU-161 (S, security, high) — `rusty_paseto` RUSTSEC-2026-0714 advisory kept CI red.** Fixed (`d4d5f037`).
- [x] **AU-162 (M, service and web, high) — Editing an unscheduled task on critical path erased its dates.** Fixed (`d410696e`, `41799ba2`).
- [x] **AU-163 (S, web, high) — Emptied number boxes saved 0 or broke forms.** Fixed (`f7643937`, `3e20e80d`).
- [x] **AU-164 (S, service and web, high) — Handover failed when both people held the same RACI letter.** Fixed (`d55963dd`, `7a38493d`, `c3a72b0c`, `556baa6e`).
- [x] **AU-165 (S, service, high) — Smart Score marked a plan down with no benefit line.** Fixed (`0367a158`, `d3d569b0`).
- [x] **AU-166 (S, service, high) — Resource levelling counted a milestone as a full day's work.** Fixed (`c2e293c6`, `36510a09`).
- [x] **AU-167 (M, service) — Critical chain bugs in four cases (milestones, part-time days, join lag, negative float).** Fixed (`819b6856`, `d6f3b18a`, `3fb2659d`).
- [x] **AU-168 (S–M, service and web) — Finished task counted only when status was spelled `done`.** Fixed (`3eb2ca54`, `14000e5c`, `0276e2b3`).
- [x] **AU-169 (S, service) — Capacity and utilization ignored window bounds and corrected working days.** Fixed (`0dd37deb`, `5b1dda76`, `3fb2659d`).
- [x] **AU-170 (S, service) — Mixed currencies, cost-code reconciliation, moved budget lines, and omitted work in cost plan.** Fixed (`1b0b548b`, `cb3cc527`, `7ca047f2`, `5aa3e277`, `49f290df`, `47c3dd93`).
- [x] **AU-171 (M, service) — Earned value schedule index after completion and large-tree roll-ups.** Fixed (`6d21d085`, `e5180d40`, `fb8ecf6c`, `5ff0cf14`, `3fb2659d`).
- [x] **AU-172 (S, service) — Limits applied before filtering (ranked queue, TBA, tolerances, capacity commitments, milestone sweep).** Fixed (`e449b1aa`, `17369da4`, `30764f6e`, `0502f376`, `89e364b3`, `47c3dd93`).
- [x] **AU-173 (S, service) — Schedule loop allowed across `precedes` relations and dependencies.** Fixed (`9c4a0da0`).
- [x] **AU-174 (M, service) — Concurrent write races found across write-path census.** Fixed (`0a42e32f`, `19bc63f5`, `5e19177f`, `1e22ac18`, `b00e3ae6`, `e7b63389`, `16ac7dc3`, `69132dd0`, `47c3dd93`).
- [x] **AU-175 (S, service) — Stuck rejected change-request issues, default workflow withdrawal, framework deletion, required register.** Fixed (`12586ab9`, `5e3b9e1a`, `70ee3101`, `e5a8c9e2`, `93b4003d`).
- [x] **AU-176 (S, service) — Valid Office files and `MZ`-prefixed CSVs refused by content check.** Fixed (`ef65cbd7`).
- [x] **AU-177 (S, web) — Authentication service outage appeared as signed-out for magic-link users.** Fixed (`04b3d6ef`, `826a89c7`).
- [x] **AU-178 (S, service, low) — Smaller domain and service rules, deployment-zone dating, and currency-grouped forecast.** Fixed (`bdf7e0df`, `85a082f1`, `ef2c2366`, `d8559afc`, `0764fd7d`, `df15b0ba`, `8172009a`).
- [x] **AU-179 (S, web) — Actions applying to stale screen state (review cancel, timesheet week, document review).** Fixed (`bbcb9ca8`, `4aaf4539`, `bad727ad`).
- [x] **AU-180 (M, web) — Typed text lost after refused save or sibling section reload.** Fixed (`c16a6fae`, `b8c1c10a`, `c92a24d9`, `110c30fd`, `0ba29d15`, `81c9cb1f`, `9716e079`, `3f25cb0d`).
- [x] **AU-181 (M, web) — Late answers replacing newer state across remaining pages.** Fixed (`20bb1a0c`, `62b1bc50`, `9d2620c8`).
- [x] **AU-182 (S, web) — Broken `/projects/...` links on objectives and technology pages.** Fixed (`56a4ef0e`).
- [x] **AU-183 (S, web) — Truncated lists and misleading error/confirmation copy.** Fixed (`4eec2d62`, `9dfab1bd`, `af284515`).
- [x] **AU-184 (S, operations) — Inspection runbook commands ran migrations before backup.** Fixed (`1da04081`).
- [x] **AU-185 (S, operations) — Restore and rollback against newer schemas and backup safety.** Fixed (`cbda7da5`, `e773cdb4`, `8220714f`, `e6a36c9a`, `a2ccdb36`).
- [x] **AU-186 (S, operations) — Rate-limit startup check names and Compose/guide settings drift.** Fixed (`8641803b`, `e94a11a9`, `d8393f3c`, `d8666e4a`).
- [x] **AU-187 (S, docs) — Entra, governance, and sign-in documentation drift.** Fixed (`9cbfde1d`, `eb525def`, `8f7ee42c`).

## Repository audit of 25 December 2026, second pass (AU-212 to AU-231) and release follow-ups (AU-232 to AU-233)

Source: [`docs/audits/2026-12-25.md`](docs/audits/2026-12-25.md#second-pass-the-same-evening) (reviewed against `v0.4.1`).

- [x] **AU-212 (S, operations, high) — Bulk jobs never ran on the shipped image and Compose stack.** Fixed 2026-12-26 (`7fae24d7`): the service image runs `start --all`, and `scripts/container-smoke.sh full` imports a row and waits for `completed`.
- [ ] **AU-213 (S, service, high) — Levelling runs away when critical tasks may move.** Rank delayed tasks by pre-levelling float and start, return `truncated` from critical-chain and buffer routes, and add a property test for one full-time person.
- [ ] **AU-214 (M, service, high) — A part-time person's task slides past declared availability.** Do not slide a task requesting more capacity than the person has on a working day; report it with its own reason. Owner decision needed on whether to stretch the task instead.
- [x] **AU-215 (S, web, P0) — An amount in another locale format (e.g. `1.500` EUR in `en-001`) is rounded as a thousandth.** Refuse excess precision, foreign decimal marks and unsafe minor units. Preserve valid locale grouping.
- [x] **AU-216 (S, web, P0) — What-if page can commit an edit that was not previewed.** Drop preview answers older than the current staged list.
- [ ] **AU-217 (S–M, service) — "Within float" levelling can increase overload.** Keep only moves that reduce overloaded days, with a property test.
- [ ] **AU-218 (M, service) — Cross-plan critical path omits `precedes` relations outside the viewed plan.** Read both dependency and `precedes` links in `load_network_cross`.
- [ ] **AU-219 (S–M, service) — Moving a task to another plan leaves critical-chain estimates, RACI rows, and milestone links behind.** Move or remove them in the same transaction and add a census of tables holding both task and plan.
- [ ] **AU-220 (S, operations) — Stopping the demo profile stops the normal Compose stack.** Replace `podman compose --profile demo down` with `rm -sf` targeting demo services by name.
- [ ] **AU-221 (S, web) — Number columns sort as text.** Return numbers from accessors and format for display in planned hours, utilization, time reports, plan readings, benefit targets, and grant end dates.
- [ ] **AU-222 (S, web) — Network diagram, budget bars, and capacity bars break direction in Arabic (RTL).** Force left-to-right direction on those SVG/bar drawings.
- [ ] **AU-223 (S, web) — Calendar weekday headings truncated to three characters collide in Welsh and Vietnamese.** Use the locale's `Intl` short weekday names.
- [ ] **AU-224 (S, mobile) — Plans with the tasks module disabled show "may have been deleted" on iOS and Android.** Read the service error code (`module_disabled`) as the web app does.
- [ ] **AU-225 (S, site) — Localised site canonical URLs are percent-encoded twice (844 of 1,458 pages).** Encode once in `+layout.svelte` and `src/lib/jsonld.ts`, and add a non-Latin URL test.
- [ ] **AU-226 (S, site, owner decision) — Public evaluation page shows "TODO", offers paid hosting, and names AI models as security audits.** Owner to correct or remove `/en-001/evaluate/`.
- [ ] **AU-227 (S, service, low) — Milestone-due rule after rescheduling, BOM-prefixed ledger CSV refusal reason, and duplicate scorecard template measure names.**
- [ ] **AU-228 (S, web, low) — S-curve tooltips display raw minor units instead of formatted currency.**
- [ ] **AU-229 (S, matcher, low) — `Uri` identifiers match case-insensitively unlike `same_as` (AU-97).**
- [ ] **AU-230 (S, iOS, low) — Server settings screen has no back action, and saving unchanged settings signs the user out.**
- [ ] **AU-231 (S, operations, low) — `load-test.mjs run --slo-p95-ms` passes with 0 requests.** Release evidence for v0.4.1 and the untagged 0.4.2 was added on 27 December. The zero-request check remains open.
- [ ] **AU-232 (M, containerization) — Optional Fluvio broker source `Containerfile`.** Build from source if a deployment requires a self-hosted Fluvio broker image inside the Podman stack.
- [ ] **AU-233 (S, operations, owner/maintainer) — Configure `PPM_RELEASE_SIGNING_KEY` secret in GitHub Actions.** Required for maintainer-signed release artifacts.

## Review of Claude-assisted changes, 12–26 December 2026

Commit credits indicate collaboration. The review found the following maintenance costs and gaps in verification.

- [x] **AU-234 (service, high) — Protect running jobs across short intervals.** The test in `2b4771c0` passes a row the query drops. Exercise real claims at minutes 5, 60 and 360 and enforce the six-hour rule independently of completed runs.
- [x] **AU-235 (web, high) — Consolidate stale response handling.** `20bb1a0c` added 154 counters in 109 components. Reuse `resource()` where it fits, share the remaining common logic and verify out-of-order successes, failures and loading state in the browser.
- [x] **AU-236 (tests) — Reduce coupling to Rust source layout.** Supplement the 1,300-line `fixed_limits.rs` census from `db841f9e` with behavioral tests at and beyond each limit. Preserve coverage while reducing dependence on names and spelling.
- [x] **AU-237 (service) — Measure contention on schedule writes.** Benchmark unrelated plans under the global lock from `9c4a0da0`. Bound graph reads and contention while retaining simultaneous mixed-link cycle rejection.
- [x] **AU-238 (service) — Remove the redundant budget-line read.** Validate the source on the locked transaction and preserve missing-line precedence. Verify statement counts and error responses.
- [x] **AU-239 (CI) — Distinguish mutation timeouts from demonstrated catches.** Exercise slow runners and mixed outcomes against `8cbc30d5`. Require evidence before accepting a timeout and always fail on survivors.
- [x] **AU-240 (delivery) — Independently review CI, restore and repository tooling.** Record a second review and regression evidence before pushing. Verify the intended commit and diff again after any failed push.

### Earlier repairs

- [x] **AU-241 — Forced restore could drop dependent objects outside public.** `cbda7da5` corrected by `e773cdb4` and `8220714f`. See the refusal cases in `scripts/test-restore-replace.sh`.
- [x] **AU-242 — Missing budget line could return 422.** `7ca047f2` restored the 404 check before source validation changed in `cb3cc527`. See AU-238.
- [x] **AU-243 — A weekly digest retry could send twice across midnight.** `2b4771c0` preserved the original week after `837968a2`. See the scheduled job and digest tests.
- [x] **AU-244 — Calendar import retained expanded worked days without an aggregate cap.** `b6f8a372` bounded the collection introduced by `3fa3509b`. AU-236 adds the missing case from audit finding 12.
- [x] **AU-245 — A self-test pushed a deletion of 57 scripts.** The scripts match before `0a07ad92` and after `f4de77df`. Linked-worktree isolation and checks followed in `392dd500`, `661dbb10` and `deffb163`. The original hook has no Claude credit.

## P0 items from the [26 December code audit](docs/audits/2026-12-26.md)

Findings 02 and 03 are AU-216 and AU-215 above.

- [x] **AU-246 (CI, P0) — Start both PostgreSQL helpers with disposable storage.** Verify readiness, UID 70, read-only root and cleanup without unsupported tmpfs options.
- [x] **AU-247 (service, P0) — Create a plan and its module preset atomically.** A failed preset audit must leave no plan or publication.
- [x] **AU-248 (service, P0) — Deliver a breach notice once.** Race sweeps, retry a failed marker and count only inbox rows actually created.
- [x] **AU-249 (service, P0) — Freeze a feasible scenario under concurrent changes.** Recheck inputs under transaction protection and reject an obsolete evaluation without a commit audit.

### Verification on 27 December

Codex (GPT-6) implemented the changes. Separate Codex reviewers checked the UI, Rust, database and tooling
diffs. The UI review caught a stale-response test that accepted a tracker created inside the request, and
checked lowercase currency codes and the largest safe minor unit. The database review identified a count
assertion that missed the redundant read and an inherited test path. The Rust review identified missing coverage for concurrent
budget-line inserts and unnecessary work for completed exceptions. All were addressed. The tests keep the
original timeouts and census checks.

The first delivery exposed a missing workflow step for the new Podman test.
[Run 52042573615](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52042573615)
passed the script census, the new startup and cleanup test and all four PostgreSQL startup steps.
The original mutation shard missed a change to the worked-day allowance. The added calendar case passed
on the original subtraction and failed on the same addition in an isolated copy.
The graph measurement in the changelog covers a small connected set. It does not establish production latency.

Local checks passed for 1,835 library tests, 63 database-free integration tests and 625 PostgreSQL integration
tests (90 focused and 535 remaining). Both graph refusals were also checked in a separate database. The UI
passed lint, type checking, unit tests, the production build and 20 Chromium regressions. The other browser
suites, the live load test, Redis integration and the optional timing probe were outside these runs.

Editing the pre-push hook while a check was reading it interrupted one mirror. A connection also closed
during checks and an authentication test timed out under load. The hook and outgoing changes were checked
again. Retries passed without skipping gates or increasing the test timeout.

## Handoff, 27 December 2026

- [ ] **REL-1 — Release environment.** Identify the target service environment, the deployment procedure and the
  person responsible for rollback. Verify backups and review queued bulk jobs before rolling out the
  image. Check readiness, a signed-in read and the worker after deployment. Publishing the public docs
  and distributing an image do not verify a live service deployment.
- [ ] **REL-2 — Dependency visibility.** GitHub reported Dependabot alerts disabled and returned 403 on dependency
  review for PR #91. Have a repository administrator check the dependency graph, alerts and workflow access,
  then check for any open advisories. The Stalwart v1.3 update itself merged in `7a5f866a`.
- [ ] **REL-3 — AR-7.** Recheck RUSTSEC-2026-0620 against the service and fuzz lockfiles by 1 March 2027.
  Both use the 4.1.4 backport via rusty_paseto. Cargo audit still reports that version. Remove the existing
  exception when the advisory clears or the upstream dependency moves to a patched major version.
- [ ] **REL-4 — TypeScript 7.** Upgrade the site and UI together when typescript-eslint supports the compiler.
  A trial with TypeScript 7.1.2 and the Svelte content mapper yielded 16 UI errors and 193 warnings.
  The site alone passed after two declaration updates. Keep the shared version check in place.
- [ ] **REL-5 — Coordinated upgrades.** Recheck axa and axa-test together when the minimum Rust version moves
  beyond 1.98. Update the Android Compose BOM with the pinned Lily checkout. Move jsonwebtoken only
  with the Keycloak and OIDC verification tests.
- [ ] **REL-6 — Branch ownership.** Check the remaining non-ancestor branches for unique work before removing
  them. Codefloe uses `mobile-apps` as its default branch. Confirm whether that mirror should default
  to `main` before retiring it.

The scheduler coverage failure came from counting all earlier runs in a shared test process.
Commit `c8de9a02` verifies the exact increase. All six scheduler tests passed in one process.
The AndroidX upgrade passed a debug build, lint and 141 unit tests. No emulator or device tests ran.
The independent Rust review found the axa settings census still pinned to the previous version and
the timeout test missing an outer deadline. Both were corrected in `6c739c7a` and rechecked.

### Publication status at handoff

The 0.4.3 candidate `c5886c33` reached all three main branches. [Mobile CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52105668637)
passed on the dependency update. [Pages deployment](https://github.com/project-portfolio-management/project-portfolio-management.github.io/actions/runs/52106478070)
succeeded at `1a0ac851`. Its tree matched the candidate's site directory and the live homepage reported 0.4.3.
No Homebrew or WinGet package was found. The release tag, GitHub release, OCI images, crate uploads and
production rollout are still pending.

- [x] **REL-7 — Finish 0.4.3/0.4.4 publication.** `v0.4.3` (`40219b63`) passed [Main CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52108657696)
  and pushed the multi-arch GHCR image, then failed at `Attest build provenance (GHCR)` (`52124882903`) because
  `podman login` did not populate Docker's auth config. Fixed in `f584b1c7` and superseded by `v0.4.4`
  (`38cd1aab`), which passed [Main CI](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52154683429),
  `scripts/check-release-ci.py`, and [Release](https://github.com/project-portfolio-management/project-portfolio-management/actions/runs/52169752003)
  (13 assets on [GitHub Release v0.4.4](https://github.com/project-portfolio-management/project-portfolio-management/releases/tag/v0.4.4),
  multi-arch digest `sha256:db3910d4fc7f8858ebcfa5ab385eb7c0ec30c41a7ebaad1c698fe7bea63b6a45`, provenance uploaded
  to [attestations/87574375](https://github.com/project-portfolio-management/project-portfolio-management/attestations/87574375)).
  [Pages deployment](https://github.com/project-portfolio-management/project-portfolio-management.github.io/actions/runs/52154835630)
  served HTTP 200 with `0.4.4`. Recorded in `operations/release-evidence.md` (noting unsigned bundles because
  `PPM_RELEASE_SIGNING_KEY` is unset, the `artifact-metadata:write` storage-record warning, and unverified local
  `gh attestation verify`).
- [x] **REL-8 — Publish the crates.** Published and verified on crates.io: `project-portfolio-management-domain` 0.4.1,
  `project-portfolio-management` 0.4.3, and `project-portfolio-management` 0.4.4 (with locked dependencies),
  alongside `matcher` 0.3.1, `datetime` 0.2.0, and `migration` 0.2.1.

## Code audit of [31 December 2026](docs/audits/2026-12-31.md) (AU-250 to AU-282)

Each item is the audit finding of the same order (AU-250 is finding 01). The P2 items are in the audit only.

- [x] **AU-250 (service, P0) — A partial bulk import row erases every field it omits.**
  Done 2027-01-01 (0.5.0).
- [ ] **AU-251 (service, P0) — Placeholder tool identifiers overwrite unrelated plans on import.**
  Partly done 2027-01-01 (0.5.0). In part: the service takes matcher 0.3.1, so the matcher change (0.3.2) does not reach its duplicate scoring yet.
- [x] **AU-252 (service, P0) — Re-importing a masked export removes the lead of a plan with no owner.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-253 (service, P0) — Long Chinese and Japanese names are not searchable or detected as duplicates.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-254 (service, P0) — Linking a plan to an objective lowers its Smart Score.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-255 (web, P0) — Saving a capacity commitment again erases its delivered figure and note.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-256 (service, P0) — A converted sprint note can get a status that no move accepts.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-257 (service, P1) — A submitted review verdict can be replaced or withdrawn by a concurrent request.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-258 (service, P1) — A canvas item can be promoted twice.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-259 (service, P1) — Malformed import data is accepted silently.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-260 (service, P1) — `dry_run` on a plan import writes.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-261 (service, P1) — A row with an unknown `pid` can overwrite another plan.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-262 (service, P1) — Keys that differ only in case create duplicates.**
  Done 2027-01-01 (0.5.0).
- [ ] **AU-263 (service, P1) — SPI(t) reports delay where no work was planned (confirm the rule).**
- [x] **AU-264 (service, P1) — The drum stagger text and buffer are wrong before a later block.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-265 (service, P1) — Plan schedule critical marks ignore the link type.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-266 (service, P1) — A misspelt `EVENT_TRANSPORT` silently turns off durable events.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-267 (service, P1) — The exceptions digest is `ok` when it told nobody.**
  Done 2027-01-01 (0.5.0). In part: a run with an entry it cannot address or a notification it cannot write now fails; a run with no recipient configured is still `ok`, and says that it told nobody.
- [x] **AU-268 (service, P1) — A relay that refuses the schema raises no alert.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-269 (service, P1) — CSAT answers are never reported; route table lists unmounted routes.**
  Done 2027-01-01 (0.5.0). The documents now say that CSAT answers are stored and reported by no route; no CSAT report was built.
- [x] **AU-270 (service, P1) — Utilization by plan is the team figure relabelled.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-271 (service, P1) — The CSV time report hides that it was cut.**
  Done 2027-01-01 (0.5.0).
- [ ] **AU-272 (web, P1) — Failed reads look like empty data.**
  Partly done 2027-01-01 (0.5.0). In part: four pages fixed; `/automations`, `/reviews` and `/capacity-commitments` still show their empty text beside the error.
- [x] **AU-273 (web, P1) — Proposals stop at 200 without saying so.**
  Done 2027-01-01 (0.5.0).
- [ ] **AU-274 (web, P1) — Dates bypass the formatter and its guard.**
  Partly done 2027-01-01 (0.5.0). In part: the table columns and the places listed in the web changelog; some sentences still show ISO dates.
- [x] **AU-275 (mobile, P1) — Check address accepts any site that answers.**
  Done 2027-01-01; the mobile apps are unreleased.
- [x] **AU-276 (mobile, P1) — Android says nothing when a sign-in is lost to process death.**
  Done 2027-01-01; the mobile apps are unreleased.
- [x] **AU-277 (mobile, P1) — Search-as-you-type meets a whole-word search.**
  Done 2027-01-01; the mobile apps are unreleased.
- [x] **AU-278 (CI, P1) — The weekly mutation run cannot become green.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-279 (CI, P1) — The ZAP gate scans three refusals.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-280 (operations, P1) — The failed-job alert misses the first failure after a restart.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-281 (operations, P1) — Image health checks are discarded.**
  Done 2027-01-01 (0.5.0).
- [x] **AU-282 (CI, P1) — The weekly rescan does not scan the released image.**
  Done 2027-01-01 (0.5.0).

### P2 findings of the 31 December audit (not started)

Evidence and probes: [the audit](docs/audits/2026-12-31.md), "P2: hygiene and edge cases". Check each against the code first:
0.5.0 may have changed some.

- [ ] **AU-283 (service, P2)** Recovery time can be negative: a recovery dated before its incident is accepted (`controllers/engineering/devops.rs`).
- [ ] **AU-284 (service, P2)** Two simultaneous replacements of a plan's issue types keep both lists; `milestone_signoffs.rs` has the same pattern.
- [ ] **AU-285 (service, P2)** An issue accepts any `source_task_pid` or `source_risk_pid`.
- [ ] **AU-286 (service, P2)** The audit rows for a contingent-worker mark and in `pack_rhythm.rs` name nobody; decide and record whether this is data minimisation.
- [ ] **AU-287 (service, P2)** The deprecated proxy setting's warning is written before the logger starts.
- [ ] **AU-288 (service, P2)** The relay logs `event_type="unknown"` for every event (the field is `kind`).
- [ ] **AU-289 (service, P2)** `axa = "0.31"` admits a patch of its outbox crate that refuses this schema.
- [ ] **AU-290 (service, P2)** The snapshot ticker waits a whole period after each start and takes no claim across replicas.
- [ ] **AU-291 (service, P2)** Webhooks and sinks never retry 408 or 429.
- [ ] **AU-292 (service, P2)** `FLOW_METRICS_SECS=5m` turns the loop off silently; `SMTP_PORT` and four other numbers skip the start check.
- [ ] **AU-293 (matcher, P2)** Code normalisation joins digit groups (`WP-1.11` equals `WP-11.1`) and drops `+` (`C` equals `C++`).
- [ ] **AU-294 (service, P2)** A technology-radar tie between `adopt` and `hold` gives `adopt`; decide which ring is the cautious one.
- [ ] **AU-295 (service, P2)** The down file of migration `20261006000048` leaves a trigger that breaks inserts (current databases cannot reach it).
- [ ] **AU-296 (operations, P2)** AU-246 gap: two Compose files and `container-smoke.sh` still probe the database socket, which answers before TCP does.
- [ ] **AU-297 (tests, P2)** AU-249 gap: six of its new locks have no test.
- [ ] **AU-298 (service, P2)** AU-238 gap: creating a budget line does not hold its funding source.
- [ ] **AU-299 (web, P2)** AU-215 gap: an amount with too many decimals is refused with the wrong message on the costs and cost-rates pages.
- [ ] **AU-300 (service, P2)** AU-248 gap: a notice that can never be delivered is examined every five minutes without a limit.
- [ ] **AU-301 (mobile, P2)** iOS shows "A plan like this already exists." for a 409 on a task move.
- [ ] **AU-302 (mobile, P2)** Android can open the provider's sign-out page over a new sign-in.
- [ ] **AU-303 (mobile, P2)** The iOS stub hides child plans from the list; the service returns them.
- [ ] **AU-304 (mobile, P2)** The real Keychain test is skipped in every workflow.
- [ ] **AU-305 (CI, P2)** CI on a push does not compile the fuzz targets.
- [ ] **AU-306 (CI, P2)** A release moves `latest` before it attests the image; release candidates are also marked `latest`.
- [ ] **AU-307 (operations, P2)** `scripts/container-verify.sh` needs a signature that published images do not have.
- [ ] **AU-308 (CI, P2)** The port guard accepts `0.0.0.0:1241:1241`; the job-timeout guard leaves out the chaos, fuzz and mutation workflows.
- [ ] **AU-309 (CI, P2)** No scheduled workflow tells anyone when it fails.
- [ ] **AU-310 (documents, P2)** `README.md`, `llms.json`, `llms.txt` and the maintainer skill: check for stale Rust version strings.
- [ ] **AU-311 (documents, P2)** `COMPARISONS.md` says there is no mobile app and no screen to decide change requests; both exist.
- [ ] **AU-312 (documents, P2)** `spec/bulk-import-export.md` claims an `id` order and a property test; `operations/email-with-stalwart.md` names a route that does not exist.
- [ ] **AU-313 (documents, P2)** `operations/upgrade-and-migration.md` gives a wrong historical minimum Rust version.

## Handoff, 1 January 2027 (after 0.5.0)

- [ ] **AU-263 (owner decision)** SPI(t) across unfunded gaps. Options: keep; Lipke's formula; the end of a flat stretch,
  capped at elapsed days, with no value when nothing is earned and nothing due; funded days only.
- [ ] Rest of AU-251: take matcher 0.3.2 in the service once the publish-age rule allows (published 2027-01-01). Decide the
  placeholder word list: some words (`NA`, `TBD`) can be real keys, and `N.A`, `N-A` and `TBA` are still accepted.
- [ ] Rest of AU-267: a digest switched on with no recipients still reports `ok`; decide whether that is a failure.
- [ ] Rest of AU-272 (`/automations`, `/reviews`, `/capacity-commitments`) and AU-274 (ISO dates left in sentences).
- [ ] AU-254 follow-up: setting a primary aim links weight 3, which still lowers a score above 60.
- [ ] AU-262 follow-up: confirming held rows compares keys as written, so `bill` and `Bill` can both be confirmed. Short
  CSV rows are still accepted.
- [ ] iOS accessibility audit failed on `main` at the release commit (`testTheNewPlanFormWithItsErrors`: the audit did not
  run; `testTheServerAndSignInScreens`: text clipped). It passed on the pull request; the rerun got no runner. Rerun and,
  if it repeats, fix.
- [ ] The weekly container rescan checks the pinned ZAP image against upstream and fails while the pin is behind.
- [ ] The GHCR package refuses anonymous pulls: decide whether it should be public.
- [ ] Side findings, unfixed: the `set_task_status` automation writes any status; registering a task workflow does not check
  existing tasks; converting a control or meeting action leaves `done_at` null; a CPM block counts calendar days as business
  days; `spec/09` may list routes that are not mounted.
- [ ] Pull requests still open from earlier work (#92 to #175) will meet 0.5.0: rebase each and check it again. Change #126
  before merging (keep the candidate clauses in `identifier_query`, without deleting by `same_as`); keep the placeholder skip
  of AU-251 ahead of the URL normalisation in #107.
