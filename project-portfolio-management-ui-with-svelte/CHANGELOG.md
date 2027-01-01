# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> See also: [spec/index.md](./spec/index.md), [README.md](./README.md), [AGENTS.md](./AGENTS.md).

## [Unreleased]

## [0.5.0] - 2027-01-01

Released with service 0.5.0.

### Fixed

- `/capacity-commitments`: saving a commitment again no longer erases its delivered figure or note (AU-255, with the
  service change that keeps what the body leaves out). New boxes "Remove the saved delivered figure" and "Remove the
  saved note" remove them on purpose; a tick is dropped when the pool, programme, organization, kind or month
  changes. The delivered and note boxes are now emptied after every successful save, so what was typed for one
  commitment is not sent for the next. The page still does not load or show the saved commitment. The new and changed
  strings are machine-written and not reviewed; checked in Chromium only, against a stubbed service.

- A read that failed no longer looks like empty data on four pages (AU-272). `/plans/[pid]/work` keeps the alert when
  the work profile is not read (the page used to clear it) and says "no scheduled tasks" only after the tasks were read.
  `/ledger` says when the cost codes, the funding sources or the plan list were not read, instead of "No cost code is
  mapped yet" or an empty chooser. `/gantt` says when the plans or a schedule were not read, including on a dropped
  connection, where it said "No plans yet."; a schedule with only undated items now lists them as "undated" and no longer
  says "No plans yet." (before or after that list). `/plans/[pid]/critical-chain` says when the buffers were not read.
  The messages are strings the app already had, so they name the area and not always the exact list (the ledger page's
  two say "Could not load the ledger"). **Not changed:** `/automations`, `/reviews` and `/capacity-commitments` still
  show their empty text beside the error, and other pages were not re-checked. Checked in Chromium only, against a
  stubbed service.

- `/proposals` and `/roadmap` say when the proposals list stops at 200 (AU-273); on `/roadmap` the note, and the one
  for ideas, now names which list it is. As for ideas, the page counts the rows: exactly 200 proposals also say "There
  may be more", and the service's `x-list-truncated` header is still not passed to the browser. The table's filter
  searches only the rows loaded. The status filter on `/proposals` asks for the newest 200 of one status, so it can
  reach some older proposals; those older than the newest 200 of their own status are still not reachable there, and
  `/roadmap` has no such filter. No new strings. Checked in Chromium only, against a stubbed service.

- Dates and times no longer appear as the service sends them in these places (AU-274). A table column of timestamps with no formatting of its own now
  shows a date and time in the page's locale and the reader's time zone, which covers `/automations`, `/auditor`,
  `/engineering`, `/board` and `/email-deliveries` (which showed UTC without saying so). The board pack's window,
  the approval and escalation logs, milestone, KPI, calendar, capacity and CEO-dashboard dates, the S-curve and Gantt
  captions, the network diagram's spoken labels, the over-capacity sentences and the issue lists' due dates use the
  shared formatter too. The scan test now finds these forms. Tables show times to the minute; the exact value is still
  in an export, except that the email deliveries' export now holds the full ISO instant instead of a cut UTC one. No
  time-zone name is shown, as elsewhere in the app.
- **Not covered:** the scan reads one line at a time, so a date passed on a line of its own or as a function's argument
  is not seen, and some still show as ISO: for example the levelling move and project-finish sentences, the
  critical-path Gantt's bar labels, the milestone "later than the original date" sentence, the assignment over-capacity
  sentence, the KPI read-aloud summary, document "since" labels and the director pack's tables. Months shown as `2026-10` are unchanged. Checked in
  Chromium only, against a stubbed service.

- The container serves the built assets with `X-Content-Type-Options: nosniff`, as it does the pages (AU-279).
- The `locale` cookie is `HttpOnly`: no page script reads it.

- The image has no health check, and never had one: the OCI build drops `HEALTHCHECK` (AU-281). Pass
  `--health-cmd` as in `operations/deployment.md`. The Containerfile's probe now quotes its URL with double quotes, so
  that the documented command can be the same argument for argument.

- **The proxy passes on what a CSV says it left out (AU-271):** `x-report-truncated` (also sent by saved report runs
  and the evidence pack) and `x-report-omitted-unreadable`. No page text changed: a cut time report downloads as
  `time-report-truncated.csv` and the page already says both on screen. Not tested in a browser.

## [0.4.4] - 2026-12-27

Version alignment with service `0.4.4` to supersede `v0.4.3` after fixing GHCR provenance-attestation credentials in
`release.yml`. Application code is unchanged from `0.4.3`.

Non-English translations (including Lily widget-label packs) remain machine-written drafts pending speaker review.
Focused browser checks in `0.4.3` covered Chromium only.

## [0.4.3] - 2026-12-27

- The ledger checks currency precision and rejects unsafe minor-unit amounts.
- Changing a what-if edit invalidates the previous preview before a commit can be made.
- The shared request tracker keeps stale replies from replacing newer results.

The operator UI and docs site stay on TypeScript 6.0.3. The trial with TypeScript 7.1.2 failed
the UI type check and fell outside the supported ESLint peer range. The focused browser checks
covered Chromium only.

## [0.4.2] - 2026-12-26

Released together with the service `0.4.2` (`domain` `0.4.0`).

### Changed — dependencies and Lily 0.x `messages` prop migration

- Updated npm dependencies (including `svelte` 5.63.0, `@sveltejs/kit` 3.7.0, `@playwright/test` 1.66.1, `vite` 8.4.6,
  `@fontsource/opendyslexic` 6.0.0, `@sveltia/i18n` 1.6.1, and `@lilydesignsystem/*`). `typescript` stays at `6.0.3`.
- Migrated `PickerBar`, `GanttChart`, `CalendarView`, and `KanbanBoard` call sites from `labels` to `messages`.
- Updated `governance/translation-reviews/` records to reference `@lilydesignsystem/svelte-locale-translations` 0.11.0.

### Not done / not verified

- Non-English translations (including Lily widget-label packs) remain machine-written drafts pending speaker review.
- `linux/amd64` native container builds and smoke tests were not run on this `arm64` host.

### Changed — scenarios with costs outside the cap currency are not feasible (AU-211, 2026-12-26)

- Aligned the scenarios specification and browser test with the service change: a scenario with `outside_cap`
  currencies is no longer marked `feasible`, and `POST /api/scenarios/{pid}/commit` now refuses it with `422`.

### Changed — rootless Podman `FROM scratch` OCI image and `*_FILE` secret mounts (2026-12-25)

- Replaced `Dockerfile` with `Containerfile` building a minimal `FROM scratch` Node 26 runtime (485 MB, 143 MB
  `.oci.tar`, `USER 1000:1000`, exact `ldd`-resolved libraries including `libatomic1`, CA certs, zoneinfo, minimal
  `/etc/{passwd,group,nsswitch.conf}`, sliced `/var/lib/dpkg/status`, and embedded CycloneDX 1.5 SBOM).
- Added `src/lib/server/secret-file.ts` and declared `OIDC_CLIENT_SECRET_FILE` and `REDIS_URL_FILE` in `src/env.ts`
  (refusing when both `NAME` and `NAME_FILE` are set), with unit tests in `tests/unit/server-settings.test.ts`.
- Verified: `prettier`, `eslint --max-warnings 0`, `svelte-check`, 184/184 Vitest files (2,383 passed, 7 skipped),
  rootless Podman build, hardened smoke test (CSP `frame-ancestors`, anonymous proxy `401`), Syft/Grype scan (310
  packages: `deb` + `npm`, 0 blocking findings), and `--network=none` offline rebuild.
- Not verified here: `linux/amd64` native build/smoke (host is `arm64`) and hosted CI workflow execution.

## [0.4.1] - 2026-12-25

The scenarios page shows costs outside the cap currency and clears stale evaluations after a commit or rollback.
The new translations still need speaker review.

### Added — a scenario names the currencies its cap was not compared with (AU-211, 2026-12-25)

- Beside "feasible", the scenarios page says which currencies there is a cost in that the cap was not compared with. A comparison has them as a row, and so do its copies and exports.
- Not done: such a scenario is still called feasible. No speaker has reviewed the sentence, in any language, and a screen reader was not tried.

### Added — words for amounts that are too large (AU-210, 2026-12-25)

- The earned-value page says that an estimate is too large to work out, and recording labour says how many entries were not recorded because their cost is too large. The new texts are machine-written and unreviewed.

### Changed — the client's types say what the service takes and returns (AU-207, 2026-12-25)

- Reviewing a director pack answers with `pid` and `reviewed`, and the client said that it was the pack. Six fields that have a default (`external_ask`, `tags`, and `person_ref`, `placeholder`, `requested` and `skills_required` of a booking) may be left out and are not `null`, which the service refuses. No page sent one or read a missing field.
- The test of the request bodies fails on a field that may be `null` in the client's type and not in the API document.
- Not done: no test compares the types of the answers, and the bodies nested in others are not compared.

### Fixed — a count of zero could read as one in Vietnamese (AU-208, 2026-12-25)

- The button that creates pasted tasks and the three sentences of a change request's forecast say the number they are given, in every language, where they held a literal 1. A newer browser takes the form for one in Vietnamese for 0, so "1 task would finish on a different day" was shown when none would.
- The test no longer asks the runtime which languages do so. Arabic says the number in brackets after its word for one, as it does for two.
- Not done: which browsers do this was not looked into. The changed texts read as before for 1, but in Arabic; no speaker has reviewed them.

### Fixed — a scenario's old evaluation stayed after a commit or a rollback (AU-204, 2026-12-25)

- Committing or rolling back a scenario takes its evaluation off the page, and the comparison it is in, also when it is refused or its answer is lost. The page says that a scenario is committed. An answer that was asked for before and comes after is not shown, nor is an older one after a newer.
- An evaluation and a comparison say when they were worked out.
- Not done: a change made elsewhere, to a budget line for example, is not noticed; the time is what tells. No speaker has reviewed the two new sentences, in any language; a screen reader was not tried, nor a real service.

### Fixed — the frontier showed an unknown cost as zero (AU-203, 2026-12-25)

- A cost that does not hold every budget line is written "at least £10.00" on the chart, in its table and in the choice. A sentence under the table and under the choice names the plans with budget lines in another currency, ten at most and then how many more. Before, a plan that had to be included and was budgeted only in another currency looked free.
- 2 new texts in 14 languages, machine-written; no speaker has reviewed them. Not done: nothing is converted, the place of such a point on the chart is that of the known part, and with an older service, which does not say so, a cost stands as before.

### Fixed — a member pasted twice into a scenario was counted twice (AU-202, 2026-12-25)

- The scenarios page names the members that were given more than once, beside the field, and sends nothing. An id in capitals is the same id. One new text in 14 languages, machine-written; no speaker has reviewed it.

### Fixed — a misplaced separator multiplied an amount by 100 (AU-201, 2026-12-25)

- **"12,34" typed on an English page was read as 1234**, and "12.34" on a German one, so a budget of 12.34 was sent as 1,234.00. A group mark, a space or an apostrophe is now read only where a group of three digits ends (or groups as written in India). Anything else is refused and nothing is sent. The same holds for every other number typed in the app.
- The message on the governance, scenarios, proposals, expenses, cost rates and joint risk pages shows an amount as the reader's language writes it. The 14 translations are machine-written; no speaker has reviewed them.
- Not done: "1,234" on an English page is still 1234, as it cannot be told from a decimal with three places. Amounts that were saved wrongly before this are not found or changed.

### Fixed — seven filters were put into an address as they were (AU-209, 2026-12-25)

- The API client encodes the status, date, kind, sprint and id that eight of its methods put into a query and twenty into a path. The pages pass only words from a list, dates and ids from the service there, so nobody can have met a wrong answer. Not done: some ids that other methods put into a path are still not encoded.
- The two cost-only runs no longer take a currency and a cost of delay, which only the joint run reads. No page gave them.
- A new test, `client-queries.test.ts`, calls all 618 methods of the API clients with arguments made from their types, and compares method, path, query names, types and listed words with the service's `openapi.json`. It then changes one argument at a time, and fails if the request does not change, or changes under another name. Not covered: a method that calls another documented route than its name says, an argument left out because it is 0, what a method makes of the answer, a word that the document does not list, and an address that a page puts together itself. The head of the test lists the rest.

### Fixed — Arabic and Welsh counts had two forms each (AU-60, 2026-12-25)

- Arabic showed its form for 3 to 10 for every count but 1. Each of the 150 counted texts now has a form for 2, for 3 to 10, for 11 to 99, and for 100 and more.
- Welsh changes the first letter of the counted noun after 1, 2, 3 and 6 ("2 dasg", "6 thasg") in the 97 texts where it does.
- The new forms are machine-written; no speaker has reviewed them. 0 reads the form for 100 and more, and fourteen Arabic sentences that take in a count phrase were reworded so that its case fits.

### Fixed — why a key result has no progress was shown as a code (AU-200, 2026-12-25)

- `/okrs` looked for other codes than the service sends, so it showed "Not measurable (no_range)." in place of its sentence. `wrong_way`, a target that goes against the chosen direction, had no words on `/okrs` or in the plan's list of key results.
- A test reads the codes from the service for this and eight other lists of reasons, which were right.
- 2 new texts in 14 languages, machine-written; no speaker has reviewed them.

### Added — the coverage of the unit tests can be measured (AU-156, 2026-12-25)

- `pnpm run test:coverage` counts every file under `src`; the figures are in the repository's `COVERAGE.md`. It adds one development dependency, `@vitest/coverage-v8`. CI does not run it, and no threshold is set.
- Unit tests of the words for a code in every language, the framework forms, the what-if texts, the display preferences and the widgets' words. They do not show that a translation is right.

### Fixed — three kinds of thing left out of a Microsoft Project import were shown as codes (AU-196, 2026-12-25)

- The report of an import headed its groups with `task`, `duration` and `baseline` in every language. They are "Tasks skipped or with a shortened title", "Durations converted or rounded" and "Baselines not imported".
  A test reads the kinds from the service's importers, so a new one without words fails it.
- 3 new texts in 14 languages, machine-written; no speaker has reviewed them. Not done: the reasons under each heading are still the service's English, marked as English.

### Fixed — more codes and English of the service in front of the reader (AU-195, 2026-12-25)

- In the reader's language now: the phases on `/lifecycle`, the gate of a line on `/ledger` (it read `g2_definition`), how each forecast is worked and why one stands first on the earned value page, why there is no drum on `/pipeline`, why a buffer has no
  reading, why a task was left out of a schedule simulation, a person the reader may not see ("person-1"), and the label of the *Apply* boxes on the leveling page.
- Two kinds of notification were shown as a code in the inbox, `director_pack_issued` and `delivery_exception_breach`. Both have words.
- A feeding buffer that has no size said that "no project buffer is declared for this programme". It says that the buffer has no size.
- Marked as English for a screen reader, as the service sends no code: the reasons on `/pipeline`, the messages of the inbox (but not a rule's or a reminder's, or a process step's title, which a person may have written), and why a plan's end was not sent to the workforce service.
- 23 new texts in 14 languages, and two Russian sentences written again, as the hidden person's name did not fit their grammar. **They are machine-written and no speaker has reviewed them.**
- Not done: those sentences are still English, and a title or a reason quoted in an inbox message is read as English with it. The reasons from the workforce service on a plan's people-impact box are English too and are not marked, as they
  stand inside a sentence; nor are an inbox message inside the name of its *Mark read* button, or the service's own words for a rule or a reminder that has no message. No test reads the kinds of notification from the service, so a new
  kind can again be shown as a code.

### Fixed — the critical path test of the schedule health was shown as a percentage (AU-194, 2026-12-25)

- **On every plan with a critical path the check said "600% (600 of 600 one critical task)".** It says now how far the finish moved ("A delay of 600 business days moved the finish by 600 business days"), and what it is held to. The page waited for a
  unit, `result`, that the service never sent. The verdict beside it (pass or fail) was right.
- The names of the fourteen checks, and what each counts, are in the reader's language; they were in English everywhere. A share is in the reader's number format ("33,3 %" in German).
- The CEO dashboard showed a decision's code (`approved_with_conditions`) and "(unassigned)" in every language. Both are in words. So is "(untitled)" on the critical path's bars and diagram, though the service gives every task a title.
- 20 new texts, and the sentences on how far the finish moved and has to move written again, in 14 languages. **They are machine-written and no speaker has reviewed them.**
- Not done: other pages still show codes or English of the service (AU-195 lists them). The notes under the checks are still the service's English, marked as English. Two tables of reasons for a skipped risk hold the word "incomplete" in English; the service has a reason for every risk it skips, so
  it should not be seen. Arabic has one word for a decision that is approved and one that is committed; that is for a speaker to decide.

### Added — unit tests of the web server's settings (AU-156, 2026-12-24)

- `tests/unit/server-settings.test.ts` checks what the server makes of its environment: when the provider, Redis and the demonstration are on, the lengths of a session, what stops the start, and what it warns
  of. It also covers the demonstration sign-in and its token. 28 rules were broken one at a time, and each is caught. No behaviour changed.
- Not done: the web modules outside the session, sign-in and proxy code, and no coverage figure was measured.

### Fixed — an outage while signing in with the provider is not shown as a refusal (AU-191, 2026-12-24)

- When the provider or the session store cannot answer as the person comes back, or the provider names a fault of its own, the sign-in page says that sign-in is unavailable and to try later.
  Before, it said that the sign-in failed.
- The request for the provider's signing keys has the same time limit as the other calls to it (10 seconds). It had none.
- The error code in the address of the callback is logged only when it is lowercase letters and underscores, as anyone can write that address.
- The log says why when a sign-in cannot start; it said nothing. The table of faults in `operations/sign-in-with-entra.md` names the new lines.
- Not done: not tried with a real provider that is down, and no browser test covers it. The sentence is an existing one; nothing new is translated.

### Added — unit tests of the sign-in routes and the API proxy (AU-156, 2026-12-24)

- `tests/unit/oidc-routes.test.ts` calls the two routes of the sign-in with a provider as SvelteKit does and checks each refusal: nothing is stored, no cookie is left, no token is logged and
  the link cannot be used again. `proxy-route`, `verify` and `hooks` have tests of what is sent on, what is refused, the session cookie and the idle sign-out. No behaviour changed.
- Checked by breaking 45 rules one at a time. A reviewer found 19 more that were not caught; most of those are among the 45. Not tested: which session is used when a browser holds both kinds,
  and that the idle limit is set at start. Not done: `config.ts`, the choice of the session store and the demonstration sign-in have no such
  tests, and no coverage figure was measured.

### Added — the merge page says why a linked duplicate is refused (AU-113, 2026-12-24)

- The service refuses to merge a plan that other plans are linked to (`409`). `/plans/merge` says so in a sentence of its own (`merge.linked`), in every catalogue, and to
  remove those links first. The translations are machine-written and unreviewed. It does not name the plans; only the service's own English text does. No browser test covers it.

### Changed — dependency updates (2026-12-24)

- SvelteKit 3.5.3, Svelte 5.61.1, Vite 8.4.4, Prettier 3.10.3 and typescript-eslint 8.76.0. Checked here: lint, types, unit tests and the build; the browser tests
  run in CI.

## [0.3.2] - 2026-12-24

### Fixed — the forecast page names the actual cost in each other currency (AU-178, 2026-12-23)

- The service sends `null` for `excluded_other_currency_minor` when actual cost is in more than one other currency, and lists each in
  `excluded_other_currencies`. The type said a number, and lacked the list. Both are right now.
- `/plans/[pid]/costs` said that cost in another currency is not added in. It now gives the amount in each of them too.
- Not done: no new sentence was written, so nothing new is translated. The amounts are not shown on `/financials`, whose answer does not have them.

### Fixed — the test of where the service cuts a list reads the limits by name (AU-132, 2026-12-23)

- The service now names the limits of ideas, bulk jobs, held rows and approvals (`IDEAS_LISTED` and so on). `tests/unit/list-stops.test.ts` looked for the old
  text and failed. It reads the names now, and that the rows are cut there. The numbers are the same.
- Not done: the pages still judge by the length of the list, so a list of exactly that many rows says that it stops there. They do not read the
  service's new header `x-list-truncated`.

### Changed — a return's realized value and investment can be `null` (AU-170, 2026-12-23)

- The type of `transformation_roi` says that `realized_minor` and `investment_minor` can be `null`, as the service answers. No page shows
  the two, so nothing changes on the screen.
- Not done: the browser tests were not run for this.

### Fixed — calls to the authentication service always end in time (AU-177, 2026-12-23)

- The time limit on a call to the authentication service, or to the provider of the direct sign-in, was lost when Node collected garbage, so a service that did not answer kept a
  page waiting. The server holds the limit itself. A test runs all the calls against a server that never answers, with the garbage collector running.
- Using a sign-in link has 15 seconds, as asking for one has: a link works only once, and a slow answer used it up.
- Too many requests for a link say so; the page said that the sign-in service could not be reached.
- Not done: a request that has been given up on may stay open on the server until the other side closes it, or Node's own limit ends it. Not verified: a real authentication
  service that is slow.

### Fixed — an outage of the authentication service no longer looks like being signed out (AU-177, 2026-12-23)

- For a person who signed in with an emailed link, a fault in the authentication service read as "not signed in", and no connection to it gave an
  error page. Now the page opens with a notice that sign-in is unavailable, its requests answer `503` with the code `sign_in_unavailable`, and they
  say the same sentence. The notice goes at the next page once the service is back. It is also shown when the session store is away.
- The service has 5 seconds to answer, and 15 to send a sign-in link. Most calls had no limit before.
- The sign-in form and the page an emailed link opens tell an outage from a wrong address or link.
- The end-to-end tests name an address for the authentication service where nothing listens, so they never ask one that runs on the same machine.
- The new sentence is machine-written in every language but English, and not reviewed.
- Not done: the notice does not go by itself while a person stays on one page. A page that shows a message of its own for a failed load keeps it.
- Not verified: a real authentication service that fails or is slow. The tests use answers made for them and an address where nothing listens.

### Fixed — the governance page sends codes, not translated words (AU-124, 2026-12-22)

- In every language but English, the gate decision, the budget category and the benefit category were sent as translated words. The service
  refused them, or recorded the default: a gate decision left as it stood was recorded as approved while the box was blank. Each choice now
  sends the service's code, and each form starts on a real one.
- Not done: gate reviews already recorded this way are not found or changed. In English the labels are still the bare codes, such as
  `approved_with_conditions`.

### Fixed — an emptied number box is sent as nothing, and a 0 as 0 (AU-163, 2026-12-22)

- On the critical path page an emptied duration or estimate was saved as 0 days, which made the task a milestone. A plan's escalation could not be
  raised once a level had been typed. The emptied age filter on the issues page, the emptied near-critical days, and an emptied seed or band on
  the four risk simulations sent the word `null`. An OKR check-in at 0% confidence was saved as not given. All read their boxes through one
  helper now. The days before a scheduled action, on the automations page, can no longer be left empty, which sent 0.
- Not done: durations already saved as 0 this way are not found or changed.

### Fixed — editing a task that is not scheduled keeps what is stored (AU-162, 2026-12-22)

- On the critical path page the form was blank for a task listed as not scheduled, so giving it a duration erased its stored start, constraint
  and deadline. The form now shows what is stored and sends it back. The range for schedule risk can be saved for such a task when it has a duration.
- It needs a service that sends those fields for unscheduled tasks. With an older one both forms are off and a sentence says why, as a save would
  erase what the page cannot see. The sentence is machine-written in the other languages and not reviewed.

### Fixed — late answers and answers nobody gave (AU-179, 2026-12-22)

- Reviews: cancelling the score question sends nothing. It used to send a final verdict with no score.
- My timesheet: changing week clears both grids, the decision and the note at once, and a late answer is dropped. The old week's grid used to stay
  under the new week's heading, with its buttons.
- Documents: *Send for review* saves changed text first and stops if saving fails; opening another version asks before typed text is lost; a version
  that cannot be read says so.
- Handover, change requests and merge: an answer for an input changed since is dropped, changing an id clears the merge preview, and a dropped
  connection on the merge page shows a message.
- Not done: leaving a document's page with unsaved text is not guarded. The new question is machine-written in the other languages and not reviewed.

### Fixed — links to plans from objectives and technology (AU-182, 2026-12-22)

- The plans under an objective, and those with the most dependents on the technology page, linked to a path made from the plan's kind
  (`/projects/…`), which is no page. They open the plan now. A test refuses such a path anywhere.
- The test reads the first part of each path only.

### Fixed — a refused save keeps what was typed (AU-180, first part, 2026-12-22)

- Ideas and scenarios emptied the form even when the service refused it. The text stays now, and the form is emptied only once it is saved.
- Not done: the risk, allocation and other small forms on a plan's governance page have the same fault.

### Fixed — a document's text while something is on its way (AU-179, follow-up, 2026-12-23)

- Text typed while another version was loading was replaced when it arrived; the page asks first now. Choosing the version on the screen gives up the one on its way.
- Text typed while *Save draft* was running was replaced by the stored text; it stays now. The boxes are read-only while a draft is sent for review.
- A late failure is no longer shown over another version, and a late answer no longer hides a newer failure.

### Fixed — a linked plan's task is not edited from this plan's critical path (AU-162, follow-up, 2026-12-23)

- Both forms are off for a task of another plan, scheduled or not, and a sentence says why. A save answered 404. The sentence is machine-written in the other languages.
- Not done, and now said in the specification: a change someone else makes after the task was chosen is overwritten without a warning.

### Fixed — four more number boxes that could be sent empty (AU-163, follow-up, 2026-12-23)

- On a plan's governance page an emptied probability, impact, objective weight or allocation percentage was sent as `null` to a service that needs a
  number. The box is asked for now. On the leveling page an emptied load is left out, so the service uses its own default.
- The test that reads every component also refuses `Number(…)` of a box that may be empty, and one handed to the service's client as it stands. The specification says what
  it does not see. The simulations, the near-critical limit and the automations delay have browser tests.

### Added — the board says when older snapshots are left out (AU-130, 2026-12-23)

- `/board` shows a sentence when the service marks its trends as cut (`truncated`). It is machine-written in the other languages. Not run against the real service.

### Fixed — a handover says which roles are removed, not moved (AU-164, 2026-12-23)

- A role the new person already has on the same task is removed by the service. The preview marks it and does not count it as moving, and the result says it.
- Two sentences are machine-written in the other languages. Not run against the real service.

### Fixed — a handover that was done is not said to have failed (2026-12-23)

- Editing *From* or *To* while a handover was running made the page say that it could not commit, although the work had moved.

### Fixed — a version sent for review is no longer shown as a draft (2026-12-23)

- Opening another version while a draft was being sent, and then going back or failing to read it, left the sent draft on the screen with its boxes and *Save draft*. It is read again now.

### Fixed — two quick saves of a document no longer put back older text (2026-12-23)

- *Save draft*, *Send for review* and the other steps are off while one of them runs, until the page has read the text again.

### Fixed — the heading above the critical chains (2026-12-23)

- On a plan's critical path it read "{count} critical chains{more}." and now reads "Critical chains". The heading is machine-written in the other languages.

### Fixed — what `.env.example` says about `OIDC_ISSUER` (AU-187, 2026-12-23)

- It said that the API verifies a Keycloak realm's tokens only. The API takes any OpenID Connect provider's
  (`PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER`), if its access tokens are signed JWTs with an audience; an opaque one is refused.
- It says that in the Compose stack `AUTH_API_URL` goes in `.env`, as `compose.yaml` overrides `.env.ui`.
- In the Compose stack the interface now reads its settings from `.env.ui`, which needs Compose 2.24 (AU-186). Not verified: `.env.ui` with a running interface.
- Text only in this project. Not done: a sign-in with Microsoft Entra ID without Keycloak was not tried.

### Fixed — a late answer no longer replaces a newer one, on any page (AU-140, AU-181, 2026-12-23)

- On about 100 pages and components an answer that came late could be shown under a newer choice: another sprint's notes on the board, another
  plan's chart on `/gantt`, another plan's score on `/prioritization`, another plan's lines on `/funding` and in the ledger forms. A late failure
  could also hide a newer success. All of them drop it now.
- Asking for the detail of two rows quickly could lose the first row's answer (reports, scenarios, proposals, objectives, approval runs, roles, benefits). Both stay.
- After a time entry was recorded, a list that could not be read again said that the time was not recorded. It says now that the list could not be read.
- A new test reads every component and refuses a load without the guard. Not done: answers to writes are not checked, and loads that run
  once as the page opens are left as they are, as nothing newer can exist. Four pages have a browser test; the others are covered by the reading test only.

### Fixed — saving one part of a page keeps what is typed in the rest (AU-180, 2026-12-23)

- On a plan's governance, benefits, tolerances, access, programme, goals, meetings and issue settings pages, and on `/issue-settings`, `/kpis` and
  `/okrs`, saving one form read the page again and put the stored values back in the others. What is typed there stays now.
- The small forms on the governance page emptied themselves also when the service had refused them. They keep the text until it is saved.
- Removing a goal closed the edit of another one. The edit stays open, on the same goal.
- Not done: the edit of a goal still closes, with its text, when someone else changed the same goal meanwhile. Not run against the real service.

### Fixed — faults on the governance, board and work pages (AU-141, 2026-12-23)

- Recording an amount for a benefit also set it to "on track", even one marked as missed. It leaves the status alone now.
- A benefit with no currency showed "null 0". It shows a dash, and no longer offers a box that did nothing.
- "Back to the work item" went to the list of plans. It opens the plan.
- A new task, sprint or note on the board was lost when the service refused it. The text comes back.
- After a save, the assignment form on the work page kept the old duration, units or hours. It shows the new ones.
- Not done: there is no place on the governance page to change a benefit's status. Not run against the real service.

### Fixed — "1 task" is no longer said when there is none (AU-142, 2026-12-23)

- In French, Portuguese, Hindi and Bengali the singular is also used for 0, and four texts had a written 1: a change request that moved no task said
  that one task would finish on a different day. They show the number now.
- A test refuses a singular without its number in a language where the singular covers more than 1.
- The changed texts are machine-written and not reviewed.

### Fixed — every box has a name that a screen reader says (AU-143, 2026-12-23)

- The list of identifier schemes on the plan form had no name. Twenty boxes had only a placeholder: an identifier's value, and those on a plan's governance page and the ideas,
  objectives, reports and scenarios pages. All have a name now. *Remove* on an identifier row says which one it removes.
- A test reads every component and refuses a box without a name. The accessibility audit also runs with an identifier row added.
- Not done: these names are not shown on the page once something is typed. Not tried with a screen reader. Six texts are machine-written in the other languages.

### Fixed — four pages count days where the deployment is, not in UTC (AU-145, first part, 2026-12-23)

- The evidence form of the de-escalation tracker, a threshold override's expiry, the capacity commitment form's first month and the date of a schedule-risk run used the UTC date.
  They now ask the service for its day. Near midnight the old date refused evidence for a quarter that had finished, and let an override through that the service then refused.
- A test refuses the UTC date worked out by hand in a component.
- Not done: the ledger's allocation date and a confidence assessment's date are still checked by the reader's own day before they are sent; the service decides by the deployment's.
  Not tried against a real service.

### Fixed — pages show words, not stored codes (AU-145, second part, 2026-12-23)

- About seventy places showed the service's code in every language: gates, decisions, benefit states and categories, review states, milestone kinds, findings, the calendar in use and
  more, on 30 pages and in 6 components. They show a word from the catalogue now. In English, "in_progress", "OnHold", "cost_saving" and "approved_with_conditions" are "in progress",
  "On hold", "cost saving" and "approved with conditions".
- The identifier schemes on a plan have names ("Jira project key"). Three headings on the financial page and two measures on the flow page were English in every language.
- The findings on the auditor and compliance pages say which plan, record or person they are about.
- A test reads every component and refuses a code shown as it is.
- Not done: the action names in the audit trail and the detail of an automation's run are still codes. 75 texts are machine-written in the other languages, not reviewed.
  Not run against the real service.

### Fixed — the service's English sentences are marked as English (AU-145, third part, 2026-12-23)

- About forty notes on how a figure was worked out are written by the service, in English only. They are marked as English now, on 20 pages and in 2 components, so a screen reader reads them
  with an English voice and they run from left to right on an Arabic page.
- A test refuses such a note without the mark, for the fields that hold nothing else.
- Not done: the notes are not translated. The note in the caption of the cumulative flow table, and the reasons inside a sentence of the people-impact box and of a refused leveling run, are not marked.
  Not tried with a screen reader.

### Fixed — a list that was cut says so, and three wrong answers (AU-183, 2026-12-23)

- The kanban board, the email deliveries, the ideas (on the roadmap too), the jobs with their held rows, the approvals, and ten choosers of a plan's tasks stopped at a number of rows without a word.
  They say where they stop. The email deliveries page shows up to 500 instead of 100.
- The costs page said "you do not have access" when the plan's tasks tool was off. It shows the costs, and says that no expense can be put on a task.
- A type retired after a plan chose it made every later save of the plan's types fail. It is named, and the next save takes it off.
- One click deleted a plan. The page asks first.
- Not done: the rows after the cut cannot be read on these pages, and a list as long as the cut says "there may be more" even when it is whole. Not run against the real service. Four texts are machine-written in the other languages, not reviewed.

### Fixed — a finished task is known by what its state means, and the flow chart draws every state (AU-168 in the interface, 2026-12-23)

- The time entry form and the deployment moves page left out only tasks in the state spelled `done`, so a plan with its own states was offered its finished tasks. They ask the plan's workflow now.
- The cumulative flow chart drew only the five built-in states: a plan with its own had an empty chart under a full total. It draws the plan's states, by their own names. With more
  than five, each band is all the states of one meaning, and the table shows each state.
- A test refuses a component that compares a state with the word `done`.
- Not done: the board and `/kanban` still have the five built-in columns, and put a task in another state under "To do". Not run against the real service. One text is machine-written in
  the other languages, not reviewed.

### Fixed — a form sends what it held when it was sent (AU-145, follow-up, 2026-12-23)

- A decision on a threshold exception and evidence for coming down ask for the deployment's day first, and read parts of the form after that. A choice changed
  meanwhile was sent instead, a cancelled decision was sent all the same, and evidence went to the criterion chosen since.
- A placeholder that would put a person over capacity was given to the person typed since, not to the one the question named.
- The programme status said the decision chosen since, not the one recorded.
- These forms empty only the boxes that still hold what was sent.
- Not done: many other forms still empty their boxes when a save has worked, also when more was typed while it was on its way. Not run against the real service.

### Fixed — a review's majority is said in words (AU-145, follow-up, 2026-12-23)

- The consensus line on the reviews page showed the code ("majority: advance") in every language. It says the word for it now, the same as the button.
- The test that refuses stored codes knows this name too. It still sees only the names in its list.

### Fixed — one subject's review figures no longer stand under another (AU-181, follow-up, 2026-12-23)

- On the reviews page the consensus stayed when another subject was chosen, and for good when the other one's could not be read. It shows only while the form names
  its subject, and goes when it cannot be read again.
- On the jobs page the held rows of every import stayed under "Showing the rows held by one import" until the answer came, or for good when it failed.
- The specification said that every page clears what it showed for the old choice at once. It says now where that holds.
- Not done: a list narrowed by a filter still keeps its old rows, with the error above them, when the new ones cannot be read.

### Fixed — a finding shows everything the service sends with it (AU-145, follow-up, 2026-12-23)

- On the compliance page a gate approved with no approver showed only a dash. It names the gate and the review now, and an old risk its review date.
- On the auditor page a merge with no reason showed only the person, and a proposal decided by its own author no longer said the decision. They name the two records, and the
  proposal and the decision.
- Not done: the service does not say which plan such a gate approval belongs to, so the page cannot either. 6 texts are machine-written in the other languages, not
  reviewed. Not run against the real service.

### Fixed — a renamed state keeps its own name in the flow chart (AU-168 in the interface, follow-up, 2026-12-23)

- A deployment's default workflow may rename a built-in state. The cumulative flow chart and the task workflow on the critical path page showed the built-in word all the same, as only a plan's own
  workflow was believed. They compare the label now. A state left as it was is said in the reader's language, also in a plan's own workflow.
- Not done: the critical path page says "the built-in task workflow" for the deployment's default too, as the service does not say which of the two is in force. Not run against the real service.

### Fixed — text typed during a save, and a note for another sprint (AU-141, follow-up, 2026-12-23)

- On a plan's governance page a new risk, budget line, benefit, milestone or allocation emptied its boxes when it was saved, also of text typed meanwhile. That text stays now.
- On the board a note or a task that the service refused came back under the sprint chosen since, where it could be sent for the wrong one. It comes back with its own sprint.
- Not done: the refused text is not shown until its sprint is chosen again; the page says that the action failed. Not run against the real service.

### Fixed — a question closes when its page is left (AU-183, follow-up, 2026-12-23)

- "Delete the plan …?" stayed open after the browser's Back button, over another plan, and OK then deleted the plan it named. Every such question in the interface closes now when another page
  is opened, and nothing is done.

### Fixed — a typed amount keeps its currency (AU-180, follow-up, 2026-12-23)

- When someone else had changed the currency of a risk's cost or of a programme's cost cap, the next reading of the page put their currency beside the amount typed here. The two count as one
  field now, and so do a risk's delay and its task: if one was typed in, both stay, and the line above the form says what is stored.
- Not done: a KPI's target and its unit are still separate fields. Not run against the real service.

### Fixed — four words (AU-143, AU-145, follow-up, 2026-12-23)

- The box for an amount spent and its "+" button had one name. The button is "Add to the spending on …" now, and a test refuses a button with the name of a box in the same component.
- A budget line's class was "capital" in the table and "capex" in the list to choose from. It is "capital" or "revenue" in both, as on the other pages.
- The Welsh and Hindi names of the box for an identifier's scheme used the word for a plan. They say "system" now.
- The new and changed texts are machine-written in the other languages, not reviewed.

### Fixed — a cut list of risks, milestones or issues says so too (AU-183, follow-up, 2026-12-23)

- The choosers of a plan's records (meetings, lessons, status updates) said when the tasks were cut, not when the risks, milestones or issues were. Each kind that was cut has its own line
  now: "Risks: the list stops at 500. There may be more."
- The same note stands with the risks and milestones on the governance page, the issues and the choice of a risk on the issues page, the issues and risks of a change request, and the choice of
  a risk for an escalation. A test refuses a component that shows these records without it.
- The jobs page said twice that its held rows stop at 500; it says it once.
- Not done: the rest of a cut list still cannot be read in these places, and other plain lists in the interface have not been gone through. The new text is machine-written in the other
  languages, not reviewed. Not run against the real service.

### Fixed — the audit trail and the runs of an automation are in words, and two dates (AU-145, the rest, 2026-12-23)

- The auditor page showed each action as its code (`budget_line_released`). It says "Budget line: released" now, in the reader's language, and the
  filter is a list of the actions by their words. It used to be a box that only took the exact code. On a phone the list is no wider than the screen.
- The automations page showed what a run did as the stored record, with its field names. It is a short text now. The limits of the lights on the earned value page
  were shown the same way, and are said in words too.
- The date of an allocation on the ledger, and of a confidence assessment, was checked against the reader's own day. The deployment's day is used, as
  the service does.
- About 290 new texts are machine-written in the other languages and not reviewed.
- Not done: a test reads the action names from the service's source, but not a name the service holds in a variable. The CSV of the evidence pack
  that the service writes still holds codes. Not run against a real service.

### Added — what a figure leaves out is said (AU-132, AU-139, AU-170, AU-172, AU-174, 2026-12-23)

- The service sends these, and no page showed them. The planned costs name assigned work that has no day to be priced on. The what-if and a deployment
  move say how much of it there is; a move whose cost nobody could work out said "no labour cost change".
- The return on investment shows the value and the cost behind it, in their currency, and how many value points are not money. Its reasons name all
  the money, not only the budget lines, and "no value recorded" is no longer said when there is value that is not money.
- The flow page, the delivery forecast, the flow of contained plans, the stand-up, the exceptions, a programme's page and the capacity commitments say when
  not everything was read.
- A scenario says which constraints it breaks, a deleted member among them, also in a comparison. A budget line says when it leaves its allocation. An import
  says in words that the plan's own parents left a parent out; the service's other reasons are marked as English.
- Nothing to do: the tolerances page said already that not every plan was measured. The weekly digest is read by no page.
- Not done: a deleted member is shown by the start of its id, as the service sends no name. The preview of an import does not say which parents will be left
  out, as the service does not. The texts are machine-written in the other languages and not reviewed. Not run against a real service.

### Fixed — a form empties only what was sent, on every page (AU-180, 2026-12-23)

- A form can be typed in while its save is on its way. About sixty pages and components then emptied every box, so what was typed meanwhile was lost
  unseen. Every form now empties only the boxes that still hold what was sent, as the governance page did already.
- An issue, a change request, an issue workflow and an organization's names stay open on their record when more was typed. Before, the form was emptied.
- A refused change of many tasks on the board, and a task the service refused to make a hammock, keep their form. Both were emptied. An edit staged on the
  what-if page while others are being committed is no longer dropped.
- A test reads every component and refuses the old shape. Nine places drop a choice on purpose, each with its reason in the test.
- Not done: an editor inside a list still closes after its save, with what was typed while that save was on its way. The test does not see a box
  without `bind:`. Four forms were tried in a browser with a late or refused answer (an issue, a status update, many tasks, an organization's names); the others
  were changed the same way and only read by the test.

### Fixed — Svelte is raised here and in the site together (AU-154, 2026-12-23)

- Dependabot refreshed a pull request only in the directories it touched. One that changed packages of this project alone raised Svelte here and not in the
  site, and the version check refused it. The packages that both hold are now a group of their own, and a test keeps the list right.
- No version was raised, and the days a release must be out are as they were.
- Not done or not verified: only a run on GitHub shows what Dependabot does with the file. A package that needs a newer Svelte or Vite can now come in
  another pull request than Svelte or Vite, and then waits for it. The local change-scoped checks do not run this test when only the
  configuration or the site changed; CI does.

### Fixed — a form filled again or closed after its save keeps what was typed (AU-180, review, 2026-12-23)

- Proposals: the answer to a saved draft that came once another draft was open filled that one with the first draft's text, so the next save renamed
  the first. It is dropped from the form now.
- Forms filled from the stored record after a save lost what was typed meanwhile, although the entry below said that every form keeps it: draft
  proposals, estimates for the scoring models and the critical chain, budget baselines, the status cadence, a task, custom fields, the days of the pack
  schedules, a scorecard's KPIs, and what a change request answers. Ticks not yet saved there were also lost with any other step of the request.
- Editors inside a list (goals, components, announcements, categories, comments, canvas items, exceptions, processes, checklists, required
  sign-offs, pool links, percent complete, frameworks) stay open on their record when more was typed during the save.
- A new issue workflow or framework typed in while it is made is changed by the next press. It was made a second time, or refused.
- Tasks of the board that could not be deleted, or were refused, stay chosen. A new category that was refused keeps its translations. Removing an issue
  that is already gone no longer empties the form of another. An external ask keeps its tick while its trade-off is typed again.
- A notice names what was saved, not what the box holds by then (links, scorecards, skill pools, escalations, trade-offs, timesheets).
- The test of emptied forms sees these shapes too. It does not see a box without a `bind:`, nor whether the form is kept on the right record.
- Not done: in a form that adds a record, what was typed meanwhile stays, and the next press adds another. Browser tests cover most of these forms;
  the critical chain, scorecards, processes, sign-offs, percent complete, pool links and timesheet decisions have the source test only. Not tried
  against a real service.

### Fixed — a labour cost with work left out is not zero (AU-170, review, 2026-12-23)

- A deployment move whose work has a rate table with no rate in force said "£0.00"; it says "not known" now. So do the what-if page, the forecast of a change
  request and the total beside each requester.
- Work that had no rate before a change was never shown, so a move from unrated to rated days read as a cost with no warning. The page says how much
  was left out before and after, and that the two are not alike.
- Not done: a move's stored figures hold the change only, so a priced part that did not change is also called not known. The new texts are
  machine-written in the other languages and not reviewed. Not tried against a real service.

### Fixed — a chosen action, a committed scenario and the rows of the planned cost (AU-145, AU-139, review, 2026-12-23)

- Auditor: an action this version has no words for went from the list of choices when no row was left, so the box was blank while the filter still applied. The
  chosen one stays.
- Scenarios: one that was committed before a member was deleted said that it "cannot be committed". It says only that the member is gone and in no figure.
- A plan's costs: the rows "Labour", "Expenses" and "Total" were English in every language.
- Not done: the new texts are machine-written in the other languages and not reviewed. Not tried against a real service.

### Fixed — the boards have the states of the plan's workflow as their columns (AU-189, 2026-12-23)

- The board of a plan and `/kanban` had five fixed columns, and a task in any other state stood under "To do". The columns are the plan's own states now, by their own names. A task
  left in a state its workflow does not declare has a column of its own, which says so and takes no other task.
- A card moves, by its menu or by dragging, only where the workflow lets it. The board shows a state's limit, does not offer one that is full, and says when it holds more.
- `/kanban` spans several plans. Each state of each plan has a column, once, in the order not started, being worked on, waiting, finished. Where the plans differ, a column names its plans, and
  a task moves only to a state of its own plan.
- When a plan's states cannot be read, the page says so and shows the standard ones. The first column of a plan's board says "To do" and no longer "Todo".
- Not done: a limit is not shown on `/kanban`, which knows only the reader's own tasks. Limits set for the whole deployment and moves kept for a role are not shown on either page; the service refuses
  them, and the card goes back. `/kanban` asks once for each plan. Not run against the real service. Seven texts are machine-written in the other languages, not reviewed.

### Fixed — the answers of the service's scheduling fixes are shown (AU-127, AU-167, AU-169, AU-171, 2026-12-23)

- The threshold sweep lists a threshold it could not work out, with the service's reason, and does not count it as checked. Before, it was
  counted as checked and nothing said so.
- Earned value says why there is no SPI(t) when no record says when the work was finished, and when it was finished before the baseline starts. It
  said "not available". Totals over the plans below say how many plans they do not count when there are more than one roll-up reads, here and in the
  director pack on screen.
- The working day says that setting it again replaces the one before it, and that a plan's own is used. The message for a second one refused is gone,
  as the service no longer refuses it.
- Not done: the reason a threshold could not be worked out is the service's own English in every language. The new texts are machine-written
  in the other languages and not reviewed. Not run against a real service.

### Changed — Welsh is downloaded only by those who read it (AU-144, 2026-12-23)

- Every visitor downloaded the Welsh page text. It is loaded for its own locale now, like the other thirteen. The file every page needs went from
  1,476 kB to 915 kB (386 kB to 238 kB compressed, as `pnpm build` prints them). All the scripts needed before the first page's own went from
  1,788 kB to 1,224 kB (483 kB to 335 kB compressed, counted from the build's manifest). A Welsh first visit adds its own 565 kB (150 kB
  compressed), so it downloads as much as before, with one more request before the page is drawn.
- Page text is no longer registered with the message formatter, which never read that copy.
- The language is loaded before a page's own load runs. The title offered when sharing a page was in English on a first visit in every language
  but English and Welsh; it is in the reader's language now.
- When a language's file cannot be fetched, the page works with its page text in English. It was a bare "500 Internal Error", in every language
  but English and Welsh. The reader is not told why it is in English.
- Not done: the interface strings (menus, forms, the tour) of all 17 locales are still in the file every page needs. The time to the first page was
  not measured, only the sizes.
### Changed — security updates of the shared packages are grouped too (AU-154, review, 2026-12-23)

- A Dependabot group holds version updates only by default, so a security update of Svelte was outside the group of the packages that the interface and the site both
  hold. A second group names the same packages for security updates, and the test keeps both lists.
- The three entries of 23 December that stood under 0.3.1 are under *Unreleased*, where they belong.
- Not verified: how Dependabot raises them, which only a run on GitHub shows. Its documentation does not say that one pull request raises a package in both
  directories. The repository's security updates must be on, which is the owner's setting.

### Fixed — an answer is for the opening of the form that was sent (AU-180, 2026-12-23)

- A form could be closed and opened again on the same record before its save was answered. It then held the old text, which counted as typed, and
  the next save undid the first. On a new framework, a second one begun before the first was answered replaced the first. Every opening of a form
  has a number now (`src/lib/openings.ts`). A form opened again shows what was saved, but for what was typed since.
- The same happened where a record is chosen from a list and its form stays on the page: a pool's roles and skills, a task on the critical path page,
  a critical chain estimate, a scorecard's KPIs, a milestone's tasks, a change request's links, the trade-off of a proposal and a document's
  draft. A risk's form and a plan's scoring estimates had it too.
- Four forms still lost what was typed during a save: adding a goal, a product family's colour and names, a cutover decision's criteria, and a new
  rate. They keep it now.
- An approval process and an onboarding checklist cannot be opened while a save is on its way, as their one list cannot hold both.
- The source test now also sees a box with its own handler, a box of a snippet's parameter, `fill(await save())`, `delete editing[id]` and
  `Object.assign`. It asks that every form filled from a record says when it is opened.
- Not done: a document's draft opened again can show the old text when its own read began before the save was stored and came back after the answer.
  Thirteen forms have a browser test for this change; the others have the source test only.

### Fixed — two saves close together, and a record opened from its old row (AU-180, 2026-12-23)

- The slow reload after a first save could put the older text back over a second save of the same record. It leaves the form alone now.
- An announcement, a framework, a task's percent complete, a proposal's trade-off or a task on the critical path page, opened again between the
  answer and the reload, held the old values, and the next save undid the first. *Save* is off until the page was read again, and the form then shows
  what was saved. On the critical path page this holds for both forms at once.
- An approval process still being read when a change was saved no longer fills the form.
- A roadmap item opened again with something typed in it shows its other fields as saved, not as before.
- Not done: when the page cannot be read again after a save, or another action reads it at the same moment, a record opened from its row can still
  hold the old values.

## [0.3.1] - 2026-12-20

### Changed — release metadata and dependency pins (2026-12-20)

- Added `<meta name="description" content="Project Portfolio Management" />` to `src/app.html`.
- Updated `eslint` (`10.17.0`), `jsdom` (`31.3.0`), and `svelte-check` (`4.8.1`) in lockstep with the GitHub Pages site.
- Verified: `prettier`, `eslint --max-warnings 0`, `svelte-check`, `vitest`, `vite build`, and Playwright (1,492/1,493 passed on the first run; `organizations.spec.ts:160` hit one `target-size` timing flake and passed immediately on rerun in 9.2s). Not done: no real-browser screen-reader audit in this release.

### Changed — sessions in Redis carry the deployment's name (SA-21, 2026-12-19)

- With `PPM_DEPLOYMENT_ID` set, every key of the session store is `ppm:<name>:…`, so a session of one deployment is none in another that was given the
  same Redis. Setting it signs everyone out once. Without it the keys are as before and the server warns; a name of another form stops the store.
- Not done: the name is not required, and it is not compared with the service's.

### Fixed — the deployment moves page says when costs are withheld (SA-5, 2026-12-19)

- The service no longer sends the knock-on cost to a reader without finance access. The page shows how many tasks move and says that the
  cost is finance data, where it would have said "no labour cost change". The new sentence is machine-written in the other languages.

### Fixed — a plan is called a plan (AU-122, 2026-12-19)

- The pages to make and to edit a plan were headed "New case" and "Edit case" in every language, and six languages had "case type", "case number" and
  "agency" for the kind, the code and the owning organisation. The form asked for a comma-separated list of languages, which the service refuses: a
  plan holds one language tag. The page of a plan showed its kind and status as the service sends them, in English. The translations are
  machine-written and not reviewed.

### Added — the plan form's dates, lead and relationships (AU-32, 2026-12-19)

- Start and target date (a year, a month or a day, checked before it is sent), the lead, and rows for the relationships to other plans. A custom
  relationship keeps its words. The parent field was labelled as an opening date in seven of the catalogues. Goals keep their own page. A new
  lead must be a `person:` or `worker:` reference. A refused field is marked and takes the focus. There is no picker: the lead and the other plans are typed as ids. The translations are machine-written and not reviewed. Not tested with a screen reader.

### Added — confirming access on the access review (AG-7, RE-22, 2026-12-18)

- `/security/access` shows when and by whom each grant was last confirmed, and confirms one; the review is then read again. The
  translations are machine-written and not reviewed. Tested over a stubbed service only.

### Fixed — a risk's score history that cannot be read says so (AG-8, 2026-12-18)

- It said that the risk could not be saved. The translations are machine-written and not reviewed.

### Fixed — leaving a plan's form during a save always asks (RE-48, 2026-12-18)

- The command palette and the language picker left without a question while a save was on its way, and the edits were lost if it was then
  refused. Text typed while the save was on its way was lost too: the page now asks before it moves on (not for text
  typed in the moment it takes to open the next page), and on the new-plan page saving again then
  changes the plan just made. A save that ends after the person left no longer pulls them back. Tested with the command palette on the new-plan page; not tested with the language picker or on the edit page.

### Fixed — the roadmap page keeps text typed in an item's editor, and discards to what was saved (RE-47, 2026-12-18)

- Text in an item's open editor was lost when the item changed placement, as when gathered edits were discarded, and when it was typed
  while the item's save was on its way. A gathered translation of tags typed without a space after the comma is now discarded. Discarding an edit gathered over a save that could not be read back kept the edit in the form.
- Not done: opening another item's editor still drops the first one's text without a question. Tested with the service's answers stubbed.

### Fixed — leaving the roadmap page asks about text in an item's open editor (RE-46, 2026-12-18)

- Text changed there was lost without a question. Not done: opening another item's editor still drops it without one.

### Fixed — the roadmap page does not ask about text that was saved (RE-44, 2026-12-18)

- When a save succeeded and the page could not be read again after it, leaving still said that changes were not saved. What was sent now
  counts as saved, in the roadmap's form and in a translation's; text typed since still asks. Discarding gathered edits no longer forgets it.
- Tested in a browser with the service's answers stubbed, not against a running service.

### Fixed — saving a plan no longer undoes what a colleague saved meanwhile (RE-43, 2026-12-18)

- The edit page now tells the service which state of the plan it edited. If a colleague changed or moved the plan since, nothing is
  saved: the fields nobody edited take the newer values, the edits are kept, the page says so, and saving again saves.
- One new sentence, machine-written in every language but English, waits for review.
- Leaving the form while a save is on its way now asks first, as the save may yet be refused.
- If the newer plan cannot be read, the page says that the save failed and keeps the edits; saving again tries once more.
- Not done: the newer value of a field both people edited is not shown before it is replaced. If the answer to a save is lost, saving
  again says that the plan was changed, though the change was the first save. Not tried against a running service: the browser test
  answers for it.

### Fixed — a plan saved again after a `409` no longer undoes a colleague's edits (RE-34, 2026-12-18)

- When a plan was moved at the moment it was being saved, the save was refused, and saving again sent the form's old name, kind, code, owner, language and identifiers,
  over whatever a colleague had saved. Now every field nobody edited takes the newer value, and every edit is kept.
- A change or a move a colleague saves while the form is open is RE-43, above.

### Added — a question before opening a plan makes its roadmap public (RE-42, 2026-12-18)

- The access page names the published roadmap and asks before the plan stops being private. A no changes nothing. The new sentence is
  machine-written in every language but English, and no speaker has reviewed it.
- Not built: a page that sets a handling mark, so lowering one is questioned by the API only.

### Added — small aids on the roadmap page (RE-40, 2026-12-18)

- Several titles can be added in a row: the title takes the focus after each, in the same placement.
- The publish question says when no item is placed and when pending changes go with a first or renewed publication, and offers "Mark it
  reviewed today", unticked (`askConfirmWith` in `src/lib/confirm.svelte.ts`).
- The items say that placements carry no dates and that the order in one is not a priority.
- Fixed: a direct save or a review discarded what was typed in the page's other forms, and what was typed in the same form
  while it was being saved. When someone else has meanwhile saved another value for such a field, the page names the field and shows their value;
  an item removed while a translation was typed for it is named too. Discarding the pending changes keeps what is typed and not gathered.
- After a publish the page shows the roadmap from the publish's own answer, and a write whose reread fails says that it was saved and offers to read it again.
- Leaving the page with typed text asks first, as it did with pending changes.
- Checked: cancelling the question gives focus back to its button, in English and Welsh (accessibility snapshots).
- Eight new strings, machine-written in every language, wait for review.
- **Not done:** not tried against a running service or with a screen reader. Text typed while a save is in flight has unit tests for
  its rule and no browser test.

### Changed — a published roadmap's edits are always gathered, and publishing asks first (RE-36, 2026-12-18)

- On `/plans/[pid]/roadmap`, a published roadmap has no direct save: every change but a review waits in the change set. A
  question naming the product, and saying that anyone can read the changes, comes before they are published.
- A roadmap published while the page was open keeps what was typed and gathers the next try. Edits gathered over a private
  roadmap that a colleague has published since are a conflict.
- Four new strings, machine-written in every language, wait for review.
- **Not done:** not tried against a running service (the browser tests stub it) or with a screen reader.

### Fixed — translations and typed text on the roadmap page (RE-37, 2026-12-18)

- A language code typed in capitals finds its stored translations; saving one field under it used to remove the others.
- A dropped translation leaves its box, so it no longer blocks the preview, and the "no longer fits" notice is not shown
  when a translation was only put back. Changing the language is refused while typed text would be lost. An item put back has its
  translation form again.

### Fixed — conflicts about order on the roadmap page (RE-37, 2026-12-18)

- Settling an order conflict could make a set the service refuses with nothing left to settle, or bring the same conflict
  back each time, when a removed item had been moved or a colleague moved an item twice. The orders are now made from
  what is saved now and what the lead was shown. A test runs 20,000 random sequences over a model of the service's order rules
  (a model in TypeScript, not the service itself). A reviewer found that its first random generator repeated itself; a sound one
  showed four more rare faults, now fixed.

### Added — moves, removals, translations and conflict choices in a roadmap's change set (RE-37, 2026-12-18)

- On `/plans/[pid]/roadmap` with gathering on, every change but a review is now gathered. A placement's order counts once
  however many moves made it. A removed item can be put back with its earlier edits, and a gathered new item dropped.
- Each conflict shows the saved value beside the lead's. The lead chooses one or the other, then reviews again.
- Fixed: an edit gathered while a preview was open was lost when that preview was published, because the older set was
  sent and everything gathered was then cleared. Gathering now closes the preview.
- Previewing and publishing are refused while typed text is neither saved nor gathered; it used to be lost.
- The new strings are machine-written in every language and wait for review.
- **Not done:** a gathered new item cannot be edited, moved or translated. Not tried against a running service (the
  browser tests stub it) or with a screen reader.

### Changed — a roadmap item is edited in Lily's RecordEditor (2026-12-18)

- On `/plans/[pid]/roadmap`, "Change" opens `RoadmapItemEditor`, on `@lilydesignsystem/svelte-record-editor`. Each
  problem is said beside its field, which takes the focus, instead of in the list at the top of the page. What is sent is
  unchanged. The per-field rules (`itemFieldProblems`) are shared with adding an item. Unit and browser tests.
- **Not done:** adding an item, the roadmap's own fields and translations keep their forms. Not tried with a screen
  reader or against a running service.

### Changed — Lily packages updated, and the theme picker offers every shipped theme (2026-12-18)

- calendar 0.7.4, data-grid 0.12.0, gantt-chart 0.8.4, headless 0.23.0, kanban-board 0.8.5, locale-translations 0.10.0,
  picker-bar 0.12.0, share-picker 0.3.3 and themes 0.16.0, and the pickers inside them. `svelte-record-editor` 0.3.0 is
  added as a dependency; no page uses it yet.
- DataGrid 0.12 renamed its `labels` property to `messages`. `DataTable` follows: under the old name every table lost its
  filter box, export buttons, column chooser and the names of its paging buttons, and type checking did not say so.
- The header's theme picker has all 74 themes, with "NHS Wales DHCW Light" and "NHS Wales DHCW Dark". The picker bar's own
  list has 67; `src/lib/offered-themes.ts` adds the other seven. New browser test: `tests/e2e/theme-list.spec.ts`.
- The accessibility audits (`settle()`) and the picker geometry test wait for the theme's stylesheet, which sizes the
  buttons and moves the header when it arrives; under load they measured the page before it.
- **Not done:** the widgets' words come from label packs that no native speaker has reviewed (the review records now name
  pack 0.10.0). Themes other than `light` and `dark` are not held to the contrast target. Not tried against a running
  service.

## [0.3.0] - 2026-12-17

### Fixed — `PlanForm` rebases backing fields and untouched `parent_ref` on HTTP `409` (2026-12-07)

- `/plans/[pid]/edit` passes `onconflict={() => repo.get(pid)}` to `PlanForm`, which refreshes backing fields and an
  untouched `parent_ref` on `409` while preserving in-progress operator edits. Unit-tested in `plan-form.test.ts`.
- **Not done:** no Playwright browser test for the `409` edit flow; not tried against a running service; not run in CI.

### Changed — plans left out of a forecast for an unreadable baseline are counted (AU-57, 2026-12-05)

- The financials roll-up and the director pack's money section say how many plans were left out.
- **Not done:** the plan's costs page shows "Not known" for the estimates without saying why. The pack's line has no
  browser test of its own, and nothing was tried against a running service.

### Fixed — a grouped report could not be drawn (AU-56, 2026-12-05)

- A report with a grouping (made through the API; the page cannot set one) answers groups, and the page expected rows.
  It now shows one row per group and currency: plans, currency, planned, actual, remaining and lines. Tests added.
- **Not done:** the group column is headed with the field's name as stored (as listed reports head their columns), and
  its values are not translated. Sorting a money column ranks amounts of different currencies by their numbers (as
  other money tables do). The mobile apps were not examined. Not tried against a running service.

### Fixed — saving a task could overwrite someone else's change (AU-40, 2026-12-05)

- The task page sends the task's `edit_tag`. If the task changed meanwhile nothing is saved: the page reads it again,
  keeps the edited fields, updates the others and asks for another save. One new sentence, machine-written and not
  reviewed. Unit and browser tests (the browser test failed before).
- **Not done:** the page does not say which fields differ, and a second save replaces the newer values of the edited
  ones. A failed re-read leaves the form and shows the load error. Needs the service change of the same date; not
  tried against a running service.

### Added — choose a plan by searching (AU-50, 2026-12-05)

- Under every plan selector that has `PlanListNote`, a list of more than 50 plans (or one that stopped) can now be
  searched by words and the plan picked. Two new sentences, machine-written and not reviewed. Browser test on the funding
  page (failed before).
- **Not done:** only the funding page is tested; the other selectors are wired the same way and type-checked, no more.
  The search matches whole words, any of them, not parts of a word, and shows only the first page. A page with two or
  more selectors has identically named search boxes. When the only hit is the plan that may not be chosen, it says
  there is no match. After picking into a list that stopped, the "stops at" count rises by one. The selector itself
  still lists everything it read. Not tried against a running service, an input method or a screen reader.

### Fixed — Russian counts read wrongly for 2 to 4 and for 21 (AU-49, 2026-12-05)

- No Russian text had a "few" form, so 2 to 4 (and 22 to 24) took the wrong ending; all 148 count messages have one now.
  Six singular forms did not show the number, which is wrong at 21, and now do. Five sentences around a count were reworded so that the case agrees. A form English has no key for was shown
  as its raw name; the lookup finds it now. Tests (failed before).
- The catalogue guards now allow a plural form that only the language has, and a Russian "one" showing the number; the
  translation review export lists the new texts.
- **Not done:** the texts are machine-written and not reviewed by a speaker; where the plural form words a count as
  "label: number", "few" repeats it. Numbers other than the one choosing the form are not inflected, nor are decimal
  counts. Not every sentence that a count phrase is placed into was checked for case. Arabic and Welsh still have two forms each (AU-60).

### Fixed — one Welsh text was German (AU-48, 2026-12-05)

- The theme picker's "Follow this device" read "Diesem Gerät folgen" in Welsh. It is now "Dilyn y ddyfais hon"
  (machine-written, not reviewed). Catalogue tests checked that every key had a value, not which language it was in; a
  new test refuses a phrase of three words or more shared between two languages (failed before).
- **Not done:** the test cannot see a wrong language in one or two words, in text identical to the English, or between
  Spanish and Portuguese, which are exempt, and it counts an unspaced run of Chinese or Japanese as one word, so most
  phrases copied between those two pass. It reads the interface's own catalogues, not Lily's, the site's or the apps'.

### Fixed — a schedule conflict was blamed on predecessors alone (AU-42, 2026-12-05)

- The critical-path table said "(overrides its predecessors)" for every hard conflict, including a pinned date before the
  task's earliest start or on a day it cannot end on. It now says the fixed date conflicts with the plan or calendar.
  Unit test (failed before). The text is machine-written in every language and not reviewed.
- **Not done:** which of the causes applies is not said (the service sends one flag). Not looked at in a browser by a
  person.

### Fixed — a currency left out of earned value is named (AU-39, 2026-12-05)

- The earned-value page names a currency with no figures and says how many plans below are short of one; the director
  pack's view says the same for a programme. Tests. The two new texts are machine-written in every language and not
  reviewed.
- **Not done:** the plan's schedule and cost performance reading shows only "Not measured." for such a plan.

### Fixed — figures that stop at a limit say so (AU-37, 2026-12-05)

- The plan's recorded effort, effort against capacity and a saved report run show a note when the service says it did
  not read everything. Browser tests. The one new text is machine-written in every language and not reviewed.
- **Not done:** the CSV download does not say. A saved report with a grouping still does not draw (AU-56).

### Fixed — plan selectors held only the first 100 plans (AU-12, 2026-12-05)

- The funding, import, template, ledger, timesheet and other plan selectors now read every page of the plan list the
  service allows (about 10,000 plans at most), and say when there may be more. Browser tests choose a plan from the
  second page (failed before) and keep the first page when the second fails.
- **Not done:** the 20-page stop is tested only in the unit test. A selector with thousands of entries is slow to use and has no
  search. Loading can take up to 20 requests. The new sentence is machine-written, not reviewed. Not tried against a
  running service.

### Fixed — a new-plan import preview said it created zero tasks (AU-11, 2026-12-05)

- On `/mspdi-import` a preview for a plan that does not exist yet now shows the file's task and dependency counts. The
  browser test's stand-in answer had the wrong shape; with the service's shape the test failed before.
- **Not done:** the new sentence is machine-written in every language, none reviewed. Not tried against a running
  service.

### Fixed — an import could send something other than what was previewed (AU-6, 2026-12-04)

- On `/mspdi-import`, changing a target, name or parent after a preview left the button saying Import, and it sent the
  new choice. Both import screens could also take a preview answer for choices made after it was asked for, and the
  single-plan screen kept its preview when moving to another plan. Any change now needs a new preview.
- **Not done:** no test moves between two plans' import pages, lets a stale
  answer arrive, or fails a live import. Controls stay disabled while a request hangs (reloading frees them). A preview does not guard against
  the target plan changing on the server before the import.

### Fixed — saving an edited plan erased the fields the form does not show (AU-1, 2026-12-04)

- Save rebuilt the plan from the form's own inputs, and the service replaces the stored plan with what is sent: goals,
  start and target dates, lead, phase, relationships, custom status and custom identifiers were lost, and a list value
  holding a comma was split. Save now starts from the loaded plan.
- **Not done:** plans already saved this way are not repaired. A caller whose view is masked can still save the masked
  values (AU-31). Not tested against a running service or in a browser with a real plan.

### Added — a test that outbound TLS offers the post-quantum hybrid (PQC-6, 2026-12-04)

- `tests/unit/tls-groups.test.ts`: Node's default ClientHello carries an `X25519MLKEM768` key share, and no source
  pins a list of groups. No behaviour changed. Not checked: what any real peer agrees, or the browser's connection.

### Added — `/plans/[pid]/access` (RM-8, PL-7, 2026-11-28)

- Five client methods; `src/lib/plan-access-view.ts`; a plan workspace link (module `governance`); 43 strings in
  every locale, machine-written. Not built: members and guests by name; not verified against a real service.

### Added — a roadmap's pending change set (RE-2, RE-13, 2026-11-27)

- Gathering on `/plans/[pid]/roadmap`: `gatherRoadmap`, `gatherItem`, `gatherNew`, `pendingSet`, `pendingLines` and
  `withPending` in `src/lib/product-roadmap-view.ts`; an ended session keeps the edits; leaving asks first; 10
  strings in every locale, machine-written. Not built: moves and removals in a change set; not verified against a
  real service or a real expired token.

### Added — an item's details and organizations on `/plans/[pid]/roadmap` (RE-1, RE-7, 2026-11-27)

- `parseDetails` and `detailsText` in `src/lib/product-roadmap-view.ts`; the item form's details and organizations;
  8 strings in every locale, machine-written. Not built: translating details; not verified against a real service.

### Added — an organization's names on `/organizations` (RE-7, 2026-11-27)

- A names form (name, short name, code, national, names in other languages); short name and code columns; a name
  shown in the reader's language; `src/lib/organization-view.ts`; 27 strings in every locale, machine-written. Not
  built: organization names shown on other pages; not verified against a real service.

### Fixed — key people's axe check waits for the page title (2026-11-27)

- Test only.

### Added — translating a product roadmap (RE-6, 2026-11-27)

- A Translations section on `/plans/[pid]/roadmap`; two client methods; `translationChange`, `translationSummary`
  and `fieldsOf` in `src/lib/product-roadmap-view.ts`; 14 strings in every locale, machine-written. Not built: an
  item's details translated; not verified against a real service.

### Added — `/plans/[pid]/family` (RE-5, RE-7, 2026-11-27)

- Two client methods; `src/lib/family-view.ts`; a plan workspace link (module `roadmap`); 27 strings in every locale.

### Added — `/roadmap-categories` and a roadmap's category (RE-7, 2026-11-27)

- Three client methods; `src/lib/roadmap-category-view.ts`; the category picker on `/plans/[pid]/roadmap`
  (`RoadmapBody` with `category_pid`); a top-navigation section; 35 strings in every locale.

### Added — `/roadmaps` (RE-3, RE-5, 2026-11-27)

- Three client methods (the lists read every page); a top-navigation section; 14 strings in every locale.

### Added — publishing a product roadmap as one change set (RE-2, 2026-11-27)

- Preview, then publish, on `/plans/[pid]/roadmap`; two client methods; `publishSet`, `valueWords` and `fieldKey` in
  `src/lib/product-roadmap-view.ts`; 31 strings in every locale.

### Added — `/plans/[pid]/roadmap` (RE-1, RE-3, 2026-11-27)

- Seven client methods; `src/lib/product-roadmap-view.ts`; a plan workspace link (module `roadmap`); 72 strings in
  every locale, under `p.product_roadmap.*` (the `/roadmap` ideas page has `p.roadmap.*`).

### Added — a task's custom field values (RM-1, 2026-11-27)

- `CustomFieldValues.svelte`, out of `/plans/[pid]/fields`, on a task's page too; `stubNoCustomFields` for the e2e
  specs whose task page is about something else; 2 strings in every locale.

### Added — `/approvals` (PL-1, 2026-11-27)

- Three client methods; `src/lib/approvals-view.ts`; a top-navigation section; 52 strings in every locale.

### Added — changing an announcement (2026-11-27)

- `/announcements`: a publisher's inline change; `updateAnnouncement`; `localInput`, `formOf` and `announcementEdit`
  in `src/lib/announcement-view.ts`; 11 strings in every locale.

### Added — changing and retiring an approval process (PL-2, 2026-11-27)

- `/approval-processes`: change (a new version), its versions, retire; three client methods; `draftsOf` and `editBody`
  in `src/lib/processes-view.ts`; 13 strings in every locale.

### Added — a framework's versions on its plan pages (CF-4, 2026-11-27)

- `FrameworkPanel.svelte`: the version followed, behind and the move to the newest, every version, a pin, another's text;
  two client methods and `linkFramework`'s `version`; `versionOffer` in `src/lib/framework-view.ts`; 15 strings in
  every locale.

### Added — `/onboarding-templates` (2026-11-27)

- Three client methods; `src/lib/onboarding-template-view.ts`; a top-navigation section; 29 strings in every locale.

### Added — `/plans/[pid]/fields` (RM-1, 2026-11-27)

- Two client methods; value rules in `src/lib/custom-field-view.ts`; a plan workspace link; 20 strings in every locale.

### Added — `/custom-fields` (RM-1, 2026-11-27)

- Four client methods; `src/lib/custom-field-view.ts`; a top-navigation section; 55 strings in every locale.

### Added — `/plans/[pid]/goals` (FR-12, CF-2, 2026-11-27)

- Four client methods and `RequestOptions.onResponse` (to read an `ETag`); `src/lib/goal-view.ts`; 39 strings in every
  locale.

### Added — people's primary roles on `/resources` (2026-11-27)

- `ResourceRoles.svelte`; two client methods; 14 strings in every locale.

### Added — `/plans/[pid]/components` (PL-11, 2026-11-27)

- Five client methods; `src/lib/component-view.ts`; 32 strings in every locale.

### Added — `/mspdi-import`, many MS Project files at once (NC-13, 2026-11-27)

- Preview, then import after a question; one client method; 42 strings in every locale. Not offered: the field and
  resource maps.

### Added — template revisions and a plan's template changes (NC-12, 2026-11-27)

- `/plan-templates/[pid]` gains the plans made from it and "Revise it from a plan"; new `/plans/[pid]/template`. Four
  client methods; `src/lib/template-sync-view.ts`; 49 strings in every locale.

### Added — a plan's record as JSON on `/plans/[pid]/export` (2026-11-27)

- A download link for `GET /api/plans/{pid}/export`, named by the link; three strings in every locale.

### Added — the import review queue on `/jobs` (2026-11-27)

- Held rows are listed with the plans each looks like and created or discarded after a question; three client methods.
  Not offered: merging a held row into its match.

### Added — `/jobs`, bulk imports and exports (NC-1 slice 12 part k, in part; 2026-11-27)

- `/jobs` lists the bulk jobs (state in words and a symbol, every count, whether they add up, the error report and an
  export's file as links), cancels a queued or running job after a question, and starts an export or an import.
  `src/lib/jobs-view.ts`; five client methods in `ppm.ts`; 59 keys in every catalogue, machine-written, none reviewed.
- Not built: the review queue, the duplicate check, a single plan's export, template revise and sync, the MSPDI batch
  import. Not verified: against a real service.

## [0.2.2] - 2026-11-24

0.2.1 was tagged on 2026-11-24 but never released: its image reached GHCR, then the run failed on the build-cache export before the provenance
attestation and the GitHub Release. 0.2.2 supersedes it, and everything listed under 0.2.1 is in it.

### Fixed — the Playwright fixture waits for the page title (2026-11-24)

- `tests/e2e/test.ts`: the shared `test` fixture now wraps `page.goto` and, for an HTML response, waits up to 5 seconds (never failing) for a
  non-empty `document.title`. The app renders only in the browser (`ssr = false`), so a page's `<title>` exists once it has hydrated, and for
  a locale whose catalogue loads on demand (`zh-cn`) that can be after `networkidle`; axe's `document-title` rule then failed on a slow
  runner, in `cutover.spec.ts` and `deployment-moves.spec.ts` so far. This covers all 86 specs that run axe, and supersedes the one-spec fix of
  the cutover test.
- **Verified:** the whole Playwright suite locally, 1,536 of 1,536. **Not verified:** that CI no longer shows the flake (it was intermittent); a page
  that never sets a title now waits the full 5 seconds on `goto`.

## [0.2.1] - 2026-11-24

### Fixed — a refusal test clicks the box instead of checking it (2026-11-24)

- `tests/e2e/director-pack-rhythm.spec.ts`: the refused subscription clicked "Executive" with `.check()`, which fails with "did not
  change its state" when the refusal puts the box back before Playwright reads it. It now clicks, and still asserts the alert and
  that the box is unchecked. Failed once in CI on a commit that did not touch the UI.
- **Verified:** 15 of 15 runs locally (3 × 5, chromium). **Not verified:** that CI no longer fails on it; other `.check()` calls
  that a refusal reverts, if any, were not searched for.

### Fixed — the cutover axe test waits for the page title (2026-11-24)

- `tests/e2e/cutover.spec.ts`: the audit of the cutover page waited for `networkidle` only, and on a slow CI runner ran before
  the page had set its title, so axe's `document-title` rule failed (seen in `zh-cn` twice, on commits that did not touch the
  UI). It now waits for a non-empty title and the first `h1`.
- **Not verified:** that the flake is gone; it was intermittent, and the spec passes locally (6 of 6). The other 242
  `networkidle` waits in the suite are unchanged.

### Changed — four Lily packages (2026-11-23)

- `svelte-headless` 0.11.0 to 0.13.1, `svelte-locale-translations` 0.5.0 to 0.6.0, `svelte-picker-bar` 0.7.0 to 0.10.0 and
  `themes` 0.6.2 to 0.9.0. No source change was needed. The review records under `governance/` name pack version 0.6.0; each
  pack still ships `"reviewed": false`, and no review of any pack is claimed. pnpm also tidied the release-age exclusions in
  `pnpm-workspace.yaml`.
- **Checked locally:** lint, `svelte-check`, 1,623 unit tests, and all 1,536 Playwright tests (chromium, mobile, every locale),
  the last on a quiet machine: a first run alongside the database suites failed three axe tests on a missing `h1`, which pass
  alone and in the full re-run, so I take it as load, not a regression.
- **Not done:** the pinned Lily commit the mobile apps build against (`scripts/fetch-lily.sh`) is unchanged; the other Lily
  packages (calendar, data grid, gantt, kanban, share picker) were already current.

### Added — Bengali, Indonesian and Vietnamese (WW-1.1, 2026-11-22)

- Three locales, `bn-001`, `id-001` and `vi-001` (now 17), each with a page catalogue (`i18n-pages.<bn|id|vi>.ts`, loaded only
  for its locale), an interface block in `i18n.svelte.ts` (320 strings), Lily's label pack, and a review record and working
  file in `governance/translation-reviews/` (7,496 texts each), with rows in the language statement. A browser asking for
  `bn-BD`, `bn-IN`, `id-ID` or `vi-VN` now lands on its world locale; they used to get English.
- Written by Claude (the AI assistant) as machine drafts: nine agents, each translating about 300 strings at a time and
  checking keys and placeholders with a script. **No translation is reviewed by a speaker or a translator.**
- Stated limits: one plural form each, so `_one` and `_other` read the same; Indonesian keeps 70 values that equal the English
  (loanwords, names, codes; counted in `catalogue-coverage.test.ts`, which may only fall), Bengali 2 and Vietnamese 7; Bengali
  names and codes carry a transliteration in a few places; no Bengali font rule.
- Not verified: no page was read in a browser in any of the three languages; Bengali conjuncts and long Vietnamese
  words against the layouts; the terms against the docs glossaries (the agent for Bengali chunks 17 to 24 read only the
  start of its glossary, and the agents chose their own terms where it had none); Lily's three label packs are unreviewed;
  the whole Playwright suite after this change.

### Added — Japanese, Korean, Portuguese and Russian (WW-1.1, 2026-11-21)

- Four locales, `ja-001`, `ko-001`, `pt-001` and `ru-001` (now 14), each with a page catalogue (`i18n-pages.<ja|ko|pt|ru>.ts`,
  loaded only for its locale), an interface block in `i18n.svelte.ts` (320 strings), Lily's label pack
  (`lily-labels.ts`), a review record and working file in `governance/translation-reviews/` (7,496 texts each), a font
  rule for `lang="ja"` and `lang="ko"` in `app.css`, and rows in the language statement. A browser asking for `ja-JP`,
  `ko-KR`, `pt-BR`, `pt-PT` or `ru-RU` now lands on its world locale; they used to get English.
- Written by Claude (the AI assistant) as machine drafts: 16 agents, each translating about 300 strings at a time and
  checking keys and placeholders with a script. **No translation is reviewed by a speaker or a translator.**
- Stated limits: Portuguese is one catalogue (Brazilian spellings, following the Portuguese docs) for Brazil and
  Portugal; the page catalogue has English's keys, so Russian holds only `_one` and `_other` and a count of 2 to 4 reads
  the `_other` wording; Korean and Russian keep a few strings made of placeholders alone, and Portuguese keeps words that are
  the same as English (counted in `catalogue-coverage.test.ts`, which may only fall).
- Not verified: no page was read in a browser in any of the four languages; long Russian and Portuguese words against
  the layouts; the Japanese terms were checked for consistency across the chunks (計画, 課題) but one agent did not read the docs
  first; the Korean agent had changed some literal values (`person:<uuid>`, `PERT`) to pass its script, which were put back;
  Lily's four label packs are unreviewed; the whole Playwright suite after this change (see the commit message for what ran).

### Changed — Lily svelte-headless 0.11.0, picker-bar 0.7.0, theme-picker 0.4.0 (2026-11-21)

- Updated `@lilydesignsystem/svelte-headless` 0.9.0 to 0.11.0 (removes the national-identifier components and the colour,
  emoji, rating and status pickers; this UI used none) and `@lilydesignsystem/svelte-picker-bar` 0.6.0 to 0.7.0.
- The theme picker's own "Follow this device" option (`systemLabel`) replaces the layout's `matchMedia` listener and
  `ppm-theme-choice` bookkeeping. `src/lib/theme-choice.ts` is now only `migrateThemeChoice`, which moves the two
  earlier schemes' values to the picker's key. New string `chrome.theme_system` in the ten locales that hold
  `chrome.theme`; the rest show English. The translations are machine-written and not reviewed.
- Not verified: the lint, type check and unit tests ran; the theme and contrast Playwright specs (71 tests) pass, rewritten for the
  new option; the whole Playwright suite was not run; no other picker-bar 0.7.0 change was looked for beyond its changelog and
  types. The picker now also writes a `lily-theme` cookie that nothing on the server reads.

### Added — the board, sprints, resources and the OKR and KPI reads (NC-1 slice 12 part j, RM-9, PL-3, FR-29, SC-7, PJ-2, PJ-3, KO-1, KO-2, 2026-11-18)

- `/plans/[pid]/board`: many tasks at once (`BoardBulk.svelte`: the assignee, due date and start date left, set or
  cleared on the chosen tasks, nothing sent for no change; copied or moved to a plan, a move asked first; deleted after
  a question, one call each; the answer counted and the refused named, their English reasons not shown); following
  the plan's changes on asking (`GET /api/plans/{pid}/live` through the proxy, any event reading the board again, the
  state in words); the chosen sprint's ceremonies and commitment (`SprintCeremonies.svelte`: every kind counted, none
  held said, a second planning or review refused first, committed once after a question, the tasks added and removed
  since named). The burndown's and velocity's English notes are now the catalogue's sentences.
- `/resources`: a placeholder given a person, over capacity asked first and then `confirm`, or removed after a
  question (`PlaceholderActions.svelte`); planned against recorded hours, a plan's skill gaps and the cost rate in
  force, each read on asking (`PlannedHours.svelte`, `SkillGapView.svelte`, `RateLookupForm.svelte`); the resource
  plan's English note is now the catalogue's. `/capacity`: effort against capacity (`UtilizationView.svelte`, a window
  of 1 to 366 days checked first as the service would quietly read 28).
- `/okrs`: a plan's goal score with each objective's key results (`PlanOkrScore.svelte`) and each key result's
  check-ins (`ObjectiveCard.svelte`). `/kpis`: every reading, a replaced one marked (`KpiCard.svelte`).
  `/plans/[pid]/benefits`: adoption recorded (`AdoptionForm.svelte`).
- Rules in `src/lib/board-bulk-view.ts`, `live-board-view.ts`, `sprint-ceremony-view.ts`, `resource-actions-view.ts`
  and `okr-reads-view.ts`; 21 client methods; four new unit test files and one more in `ppm.test.ts`;
  `tests/e2e/board-resources.spec.ts` (fourteen, with Welsh and axe), an adoption test in `plan-benefits.spec.ts` and
  the burndown note in `ppm.spec.ts` now the catalogue's; 291 keys in eight catalogues, machine-written and
  unreviewed. Tested: lint, check, 1,599 unit tests, Playwright 1,526 passed.
- **Not built:** an action item turned into a task (no screen lists a control's actions; part o); satisfaction
  (SM-15); a bulk change of the component; hours by person; a person picker. **Service gaps:** a bulk call's per-task
  refusal and a move's mapped status are English only, and its whole refusals one 422 code; the bulk edit, copy, move
  and delete publish no live event; a ceremony's refusals are one 422 code and the facilitator is not checked;
  committing an empty sprint answers as never committed; a placeholder's over-capacity days are English only; the
  skill-gap, plan-score, key-result and check-in reads check no plan's readability; the notes and reasons are English;
  a bad utilization window is read as 28 days; the rate lookup answers a reader outside finance 404. **Not verified:**
  against a real service; a live stream held open for long through the proxy.

### Fixed — checkboxes and radios keep their 24px target in a flex label (2026-11-18)

- On the benefits page's value-point form, the "first measurable" checkbox sat in a flex label and shrank to 15.5px
  wide on CI's Linux runner (axe `target-size`; macOS draws it differently, so it passed locally). The input now has
  `flex: none`, and `src/app.css` gives every checkbox and radio `flex: none`, as many other forms use the same label.
  Tested: lint, check, Playwright 1,511 passed locally. **Not verified:** the Linux run, until CI.

### Added — scheduling, the rest (NC-1 slice 12 part i, PJ-7, PJ-13, LT-10, CC-2, CC-3, RM-5, SC-4, 2026-11-18)

- `/plans/[pid]/critical-path`: the tasks of linked plans drawn (`ExternalTasks.svelte`: the critical path's
  `external` nodes as bars per plan, dashed off the critical path and solid with "◆" on it, a table twin, each crossing
  link in words, the network's finish and a network cut short said); hammocks (`Hammocks.svelte`: each span in the
  reader's locale or why it has none; a task made a hammock and a hammock made a task again after a question; a link
  added and removed after a question; what a task may not carry, a duplicate, itself and a loop through nested
  hammocks checked first); the plan's readings on asking (`PlanReadings.svelte`: flow across the plans it contains,
  time recorded, the delivery forecast, schedule and cost performance with the stakeholder score, the task workflow;
  each query checked first, the defaults not sent).
- `/plans/[pid]/tasks/[tpid]`: dependencies on tasks of other plans (`CrossPlanLinks.svelte`: named from the critical
  path, the hidden counted, added with the kind and lag sent only when not the defaults, removed after a question) and
  the sub-tasks rolled up (`TaskRollup.svelte`: done of the whole, the latest due date, points, progress weighted by
  the estimated ones, time recorded, the unestimated named); a hammock says so.
- `/plans/[pid]/critical-chain`: each task's aggressive and safe estimates (`CcpmEstimates.svelte`: the rule in words,
  where each figure came from, the standing in a word and "▲"; nothing sent for no change; clearing asked first) and
  the frozen buffer plan (`FrozenBufferPlan.svelte`).
- `/plans/[pid]/calendar`: the working day and week, and a person's time away (`WorkingTime.svelte`, each asked first
  as it cannot be changed). `/plans/[pid]/flow`: the mix of finished work (`FlowMix.svelte`, a window checked first as
  the service would quietly read a bad one as 90 days).
- Rules in `src/lib/hammock-view.ts`, `cross-plan-view.ts`, `ccpm-estimate-view.ts`, `plan-readings-view.ts` and
  `working-time-view.ts`; 19 client methods; five new unit test files and one more in `ppm.test.ts`;
  `tests/e2e/scheduling-rest.spec.ts` (twelve, with Welsh and axe) and the new reads stubbed in
  `plan-task-edit.spec.ts` and `task-discussion.spec.ts`; 346 keys in eight catalogues, machine-written and unreviewed.
- **Not built:** the issue workflow; estimates past the first 1,000 tasks; a list, change or removal of a working-time
  record (no route); a person picker for time away; the roll-up's attrition trail. **Service gaps:** the hammock,
  dependency, estimate, working-time and time-away refusals are each one 422 code with English text; `person_ref` is
  not checked; an organization-wide working day is never deduplicated and a plan's is not read; `GET
  /api/dependencies` carries no names; a bad flow window is read as 90 days; the notes and reasons are English. **Not
  verified:** against a real service; a network with many linked plans.

### Fixed — the "contrast flake" was a real first-paint failure (2026-11-18)

- `--mxi-color-muted` falls back, before the theme stylesheet arrives, to a mix of `#6b7280`, which is `#80808d`:
  3.75:1 on `#fafafa` and 3.91:1 on white (needs 4.5:1). Every other colour token falls back to near-black. axe caught
  it whenever it audited a page before the theme had loaded, which looked like a flake but was what a reader sees at
  first paint. The fallback is now `#4b5563` (5.51:1 and 5.75:1 by the same OKLCH mix). Tested: lint, check, 1,506 unit
  and 1,499 Playwright tests, no contrast failure. **Not verified:** that no other first-paint colour fails (only the
  muted one was ever reported).

### Added — a person's own work (NC-1 slice 12 part h, PL-4, LT-7, RM-3, LT-11, RM-10, PJ-5, 2026-11-18)

- `/me`: *Planned time* (`MyDayPlanner.svelte`): one local day of the person's slots (`GET /api/me/plan?day=&tz=`, the
  browser's zone), moved a day at a time or to a typed date, each slot's time in the reader's locale, its task linked,
  a clash in words and a shape, a 23- or 25-hour day said, the slots on unreadable tasks counted and what is due
  listed; a slot planned for one of the person's open tasks (`POST /api/me/planned-slots`: the rules said and checked
  first, every problem at once, a time the clocks skip refused, 12 hours counted in real time, the times sent in
  UTC) and removed after a question (`POST …/{pid}/delete`; Cancel sends nothing). *Calendar feed* (`FeedToken.svelte`):
  an address made after a question (`POST /api/me/feed-token`; it stops any earlier one), shown once through this
  site's proxy in read-only boxes, never logged or kept; every address stopped after a question (`POST
  /api/me/feed-token/revoke`). *What you follow* (`MyWatching.svelte`, `GET /api/me/watching`): a plan named and linked,
  anything else by its kind in words and the start of its reference, each stopped after a question (`POST
  /api/watchers/unwatch`). *Work over time* (`MyWorkProfile.svelte`, `GET /api/work-profile`, on asking): days, weeks
  (not sent) or months and an optional window, checked first (ten years, 120 periods), with a table per plan and per
  period.
- `/me/timesheet`: *Record time* (`TimeEntryForm.svelte`), opened on asking: a plan, an optional open task, a date,
  hours and minutes, a category, billable and a note, recorded against the person's own reference (`POST
  /api/plans/{pid}/time-entries`) after a question, as an entry cannot be changed or removed; the defaults and a blank
  note not sent; every rule checked first, including a week the page has read as approved; the page moves to the
  entry's week; the person's own entries in the plan listed (`GET …/time-entries`, everyone's, the person's kept).
- `/reports`: *Time report* (`TimeReport.svelte`, `GET /api/time-reports`): grouped by plan, person, category,
  billable or month, from and to (defaults not sent), one plan or all, a person's reference; checked first; the groups
  in words with billable, not billable and total in hours and minutes; no entries said; entries in unreadable plans
  counted; the CSV link. The existing "says so when a report cannot be run" test now picks its alert by its text, as
  the time report has an alert of its own when its plan list cannot be read.
- Eleven client methods; `src/lib/planner-view.ts`, `src/lib/time-entry-view.ts`, and the feed, following and
  work-over-time rules in `src/lib/my-work-view.ts`; 200 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/planner-view.test.ts` (nine), `tests/unit/time-entry-view.test.ts` (eleven), five more in
  `tests/unit/my-work-view.test.ts`, one more in `ppm.test.ts`; `tests/e2e/my-own-work.spec.ts` (seven, new), three more
  in `me-timesheet.spec.ts` and three more in `reports.spec.ts`, with Welsh and axe; every stub that would carry the
  service's English carries "service text" and the tests check it never shows.
- **Decided (the plainest option):** the four `/me` parts are sections of `/me`; the work over time and the time form
  are read on asking; recording time asks first; the feed addresses are shown through the proxy; the report's person
  is a typed reference.
- **Not done:** a slot past midnight (planned as two) or moving a slot; a per-person work profile (the route rolls up
  every readable plan); a feed label; names or links for a followed task or other non-plan thing; following from
  `/me`; editing or removing a time entry (no route); other people's entries in a plan. **Service gaps:** every 422 on
  the day plan, a slot, a time entry, the time report and the work profile is `unprocessable` with English text; the
  locked-week 409 is `conflict` with English text; the feed's and the work profile's `note` are English;
  `GET /api/me/watching` has no names and no plan for a task; `GET /api/plans/{pid}/time-entries` lists everyone's
  entries. **Not verified:** against a real service; a calendar app subscribing through the proxy; whether access logs
  keep the feed token from the query string.

### Added — ranking and choosing (NC-1 slice 12 part g, NC-6, NC-7, EX-13, 2026-11-18)

- `/prioritization`: "Rank by" chooses the Smart Score (the default, not sent), WSJF or RICE (`GET
  /api/prioritization?model=`); the band filter is offered only with the Smart Score; a WSJF or RICE row says the
  inputs its score waits for in the catalogue's words. Each row's "Estimates" opens the plan's estimates
  (`ScoringEstimates.svelte`): the eight inputs read as stored (`GET /api/plans/{pid}/scoring-inputs`, the inputs
  disabled until read), their bounds said and checked first, every problem at once; nothing sent for what is stored;
  all eight sent on saving (`PUT`), an emptied box as `null`; each model's score (`GET /api/plans/{pid}/score?model=`)
  with its formula, every component and each input it waits for named and explained by the catalogue.
- `/scenarios`: "Choosing a portfolio": how the generator chooses, said first; the plans every choice must include,
  ticked from the plans the reader can read; the efficient frontier (`GET /api/scenarios/frontier`: a currency, 2 to 50
  caps spread evenly, ten not sent, or up to 50 named in the reader's number format), drawn as a chart
  (`FrontierChart.svelte`) with its table twin, each point's choice plan by plan with why a plan was left out in words,
  and a point saved as a draft; a generated draft (`POST /api/scenarios/generate`: a name needed here, an optional cap
  with its currency), its choice shown; a committed scenario rolled back to a draft after a question (`POST
  /api/scenarios/{pid}/rollback`; Cancel sends nothing; a 409 said as no longer committed). The list's status is in
  words, a comparison's `note` is the catalogue's sentence and an evaluation's violations are counted, so the page
  shows no service text.
- `/proposals`: a draft is read as stored (`GET /api/proposals/{pid}`) and edited (`PUT /api/proposals/{pid}`), which is
  where an existing proposal is tagged as an external ask: every rule said and checked first, nothing sent for no
  change, the sponsor and strategic rationale sent back as stored, the two 422s told apart by their code
  (`unprocessable`: no longer a draft; `validation`: a field out of bounds); "How many will be approved" (`GET
  /api/proposals/forecast`): periods ahead, days in a period and periods of history (each default not sent), the
  figures in the page's words (at least, with 85% confidence; typically; at most), too little history said with its
  count, and the approvals and arrivals per period.
- Thirteen client methods; `src/lib/scoring-view.ts`, `src/lib/frontier-view.ts`, `src/lib/intake-view.ts`; 199 keys in
  eight catalogues, machine-written and unreviewed.
- `/prioritization`'s "high" band chip takes the `--mxi-color-success` token instead of a literal that failed axe's
  colour contrast (4.37:1) once the page was audited; its count in `tests/unit/design-tokens.test.ts` falls from 3 to 2.
- Tests: `tests/unit/scoring-view.test.ts` (twelve), `tests/unit/frontier-view.test.ts` (fourteen),
  `tests/unit/intake-view.test.ts` (ten), one more in `ppm.test.ts`; `tests/e2e/scenarios.spec.ts` (seven, new), four
  more in `prioritization.spec.ts` and five more in `proposals.spec.ts`, with Welsh and axe; every stub that would carry
  the service's English carries "service text" and the tests check it never shows.
- **Decided (the plainest option):** a plan's estimates are a section of `/prioritization`, opened from its row; one
  list of plans to include serves the frontier and the generated draft; a frontier point is saved under a name in the
  page's words; a generated draft needs a name here.
- **Not done:** configurable WSJF or RICE weights (the service has none); an optimal choice; the forecast's `trials`
  and `seed`; editing a proposal's sponsor or strategic rationale; editing after submission (the service refuses it).
  **Service gaps:** every 422 on the scoring-inputs, frontier, generate and forecast routes is `unprocessable` with
  English text; the WSJF and RICE answers carry their formula, explanations and reasons in English only; the frontier's
  `value` and the forecast's `note` and `reason` are English; a scenario generated without a name is named in English;
  an evaluation's violations are English with no code. **Not verified:** against a real service.

### Added — programme money, value and benefits, read live (NC-1 slice 12 part f, DP-7, DP-8, DP-9, 2026-11-18)

- `/portfolio-map`: "Programme readings, now", the director pack's readings read live and drawn by the pack's own
  renderer (`buildPackView`): the buffer fever chart (`GET /api/buffer-fever`), earned value over the threshold (`GET
  /api/portfolio-earned-value`, its actual cost chosen: budget lines, labour or both), validated benefits (`GET
  /api/portfolio-benefits`), and issues and change requests (`GET /api/director-pack/issues-and-changes`) over a window
  of 1 to 366 days (empty for the service's 30, which is not sent; checked first). A reading that fails says so on its
  own; no readable plan with issues is said in the catalogue's words. The pack renderer's issues and change-requests
  sections now also show every further figure the summary carries (open by severity, overdue, raised and resolved in
  the period, the oldest open one; approved not implemented, decided in the period, by status, the oldest open one),
  so an issued pack shows them too; the service's `statement` is never shown.
- `/financials`: the forecast at completion rolled up from a chosen plan over the plans beneath it (`GET
  /api/financials/forecast?plan=&depth=`), one row per currency (actual, estimate to complete, estimate at completion,
  plans), how many plans were read, reached twice or had no currency; the depth (1 to 32, empty for all) checked first;
  a 404 said. The roll-up's `note` is not shown.
- `/plans/[pid]/costs`: the plan's forecast at completion (`GET /api/plans/{pid}/financials/forecast`) with where its
  estimate to complete came from and the baseline version used; the budget baselines (`GET`/`POST
  /api/plans/{pid}/budget-baselines`), every version with its periods, and a new one started from the latest (a
  currency, 1 to 256 periods with an end not before the start and an amount not below zero, a reason needed after the
  first, at most 1024 bytes), every problem said at once, one the same as the latest not sent, approved after a
  question; the tranches held until a gate (`POST …/budget-lines/{line}/release`), each released after a question once
  the plan's stage has reached its gate (the service's gate order), the incomplete register read from its code
  (`register_incomplete`); and a business-case target (`POST /api/plans/{pid}/business-case`: a measure, two whole
  numbers in its unit, an optional unit, the charter or a gate review) recorded after a question.
- `/plans/[pid]/benefits`: the value realized read live (`GET /api/plans/{pid}/value-realization`): the return on
  investment with the share of measured evidence, time to value (median and 85th percentile), adoption, and the
  business-case targets; every absent figure with its reason in words, never zero; an observed value recorded (`POST
  /api/plans/{pid}/value-points`): money in minor units with a currency, a whole number without, measured, estimated or
  asserted, optional evidence, the first measurable one asked first.
- Twelve client methods; `src/lib/live-pack-view.ts`, `src/lib/forecast-view.ts`, `src/lib/value-view.ts`; additions to
  `src/lib/pack-view.ts`; 168 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/live-pack-view.test.ts` (seven), `tests/unit/forecast-view.test.ts` (fifteen),
  `tests/unit/value-view.test.ts` (eleven), one more in `ppm.test.ts`; `tests/e2e/money-live.spec.ts` (nine, new), three
  more in `portfolio-map.spec.ts` and two more in `plan-benefits.spec.ts`, with Welsh and axe; every stub that would
  carry the service's English carries "service text" and the tests check it never shows.
- `tests/unit/i18n.test.ts`'s frozen-baseline test ran past its 5-second limit under a full run's load (an assertion
  per key, each scanning the whole key list); it now looks each key up in a set and asserts once per locale and rule.
  The guard is the same: a missing baseline key or an extra key in any locale still fails it.
- **Decided (the plainest option):** the live readings sit on `/portfolio-map` (it already draws the pack's map live),
  not `/executive`; the roll-up sits on `/financials`; a business-case target is recorded on `/plans/[pid]/costs`, as
  the plan says, and read on `/plans/[pid]/benefits`; a target's values are whole numbers in its unit, and no currency
  is offered for it, because the service's reading does not return one.
- **Not done:** a list of the value points recorded (the service has no read of them); adoption and satisfaction
  readings (`POST …/adoption`, `…/satisfaction`) and the six-dimension `GET …/performance`; the fever chart drawn as a
  picture (a table, as the pack); the previous fever point, which only an issued pack carries. **Service gaps:** every
  422 on the baseline, business-case and value-point routes is `unprocessable` with English text (the page checks
  every rule it can first, so a 422 after that is read as the one it cannot: a version approved meanwhile, or a first
  measurable point already recorded); the three release refusals (no gate, already released, gate not passed) share
  `unprocessable`; `value-realization` names no currency for its realized and investment figures, nor a target's unit
  or currency, so the page shows the ratio only and a target's values as plain numbers; a forecast's amount in other
  currencies carries no currency, so the page says only that some exists; the adoption reading's `reason`, the
  roll-up's `note` and the issues answer's `reason` and `statement` are English and are not shown. **Not verified:**
  against a real service.

### Added — meetings, lessons and references (NC-1 slice 12 part e, NC-14, BR-3, NC-8, BR-4, 2026-11-18)

- `/plans/[pid]/meetings` (new; linked from the plan page): plan a meeting (a title, a date, an agenda whose items may
  point at the plan's tasks, risks, milestones and issues), list them newest first with their state as a word and a
  shape, open one to read its agenda, minutes and outcomes with each link named as the record is now, download it as a
  PDF, record a planned one as held (minutes, an optional date, outcomes) or cancel it, each after a question. Said
  first: held minutes cannot be corrected, a cancelled meeting cannot be restored, attendees are not recorded, the
  PDF's fixed words are English.
- Tasks from a held meeting's actions (`MeetingTasks.svelte`): propose one per action with a title, a passage of the
  minutes, an optional assignee reference, due date and points; every rule said first and checked before sending
  (the passage looked for as the service looks); "Check the proposals" shows each verdict in the catalogue's words by
  the service's reason code; "Create the tasks" only from a check still current with every proposal ready, after a
  question, under one idempotency key; the tasks then show under their actions.
- `/plans/[pid]/lessons` (new; linked from the plan page): record a lesson at a gate or closure (a category as a word
  and a shape, a summary of up to 300 characters, a detail of up to 1024 bytes counted as bytes, an optional record),
  list them with a count, and withdraw one after a question; what refers to a record lists the meeting items and
  lessons that point at it, with a count.
- `/proposals`: "Lessons from similar plans" per proposal, each similar plan with the match's score, confidence and
  the titles' likeness, and its lessons; how they are matched is said first.
- Twelve client methods; `src/lib/meeting-view.ts`, `src/lib/lesson-view.ts`, `src/lib/plan-records.ts`,
  `RecordPicker.svelte`; 182 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/meeting-view.test.ts`, `tests/unit/lesson-view.test.ts`, additions to `ppm.test.ts` and
  `modules.test.ts`; `tests/e2e/meetings.spec.ts` (seven), `tests/e2e/lessons.spec.ts` (seven) and one more in
  `tests/e2e/proposals.spec.ts`, with Welsh and axe; every stub that would carry the service's English carries
  "service text" and the tests check it never shows.
- **Not done:** attendees and correcting held minutes (the service has neither); linking an existing lesson; lessons
  recorded automatically at a gate or closure; lessons inside the intake form; people by name. **Service gaps:** every
  422 is `unprocessable` with English text; the two 409s on creating tasks share `conflict`; a 404 on withdrawing is
  the same for "already withdrawn" and "plan gone"; a task made from minutes gets an English description; the PDF's
  fixed words are English. **Not verified:** against a real service; the PDF in a reader.

### Added — escalation follow-through and register completeness (NC-1 slice 12 part d, CF-4, EX-1, 2026-11-18)

- `/plans/[pid]/escalations`: acknowledging and resolving go through CF-4's records (`PUT …/acknowledgement` with an
  optional note, `PUT …/resolution`) instead of the older `POST …/acknowledge` and
  `…/resolve`; an opened escalation reads and shows them (`GET …/acknowledgement` when acknowledged, resolved or
  withdrawn; `GET …/resolution` when resolved): who acknowledged at the current level and when, with the note, and the
  resolution's outcome, who, when and response, said to be a record that is not changed. Said first: the two rights
  (an administrator holds both; the page cannot tell beforehand), that an acknowledgement counts at the current level,
  that a resolution is never overwritten, and the response's 10 to 10,000 characters; the resolution is asked about
  before it is recorded (Cancel sends nothing); a blank note is not sent; a repeat is never offered. Each refusal (403,
  409, 422, 404) has its own sentence per action; a record that cannot be read says so.
- `/register-completeness` (new; linked from `/director-packs` and `/exceptions`) over `GET /api/register-completeness`:
  each programme the caller can read, incomplete first and least complete first, its state as a word and a shape, the
  share on record as a percentage and a count, every missing field and every field not asked named in the catalogue's
  words ("another field" for one it does not know), whether "no register, no money" is on, and how many are complete.
  The service's `note` is not shown.
- Five client methods; rules added to `src/lib/escalation-view.ts`; `src/lib/register-completeness-view.ts` (the field
  names reuse the director pack's `rf_*` keys); 50 keys in eight catalogues, machine-written and unreviewed.
- Tests: additions to `tests/unit/escalation-view.test.ts` and `ppm.test.ts`; `tests/unit/register-completeness-view.test.ts`;
  six new tests in `tests/e2e/escalations.spec.ts` (and its first test now resolves through the record, after the
  question) and `tests/e2e/register-completeness.spec.ts` (five), with Welsh and axe; every stub that would carry the
  service's English carries "service text" and the tests check it never shows.
- **Not done:** offering or hiding acknowledge and resolve by the caller's rights (no read of what the policy allows);
  people by name; a sentence of its own for the 422 `register_incomplete` on the pages that release a budget line or
  book a firm allocation. **Service gaps:** a 404 on reading an acknowledgement or a resolution is `not_found` both for
  "none yet" and for a gone escalation; the 409s on each record share `conflict` and every 422 is `unprocessable` with
  English text; the register's `note` is English. **Not verified:** against a real service.

### Added — issues, change requests and risks, the rest (NC-1 slice 12 part c, IR-3, IR-4, 2026-11-18)

- `/plans/[pid]/issues`: editing reads the issue as stored (`GET …/issues/{issue_pid}`) and says when and by whom it
  was raised, the risk or blocked task it came from and the change request answering it; an issue is removed after a
  question (`DELETE`), and where only an administrator may remove it (a workflow that gates moves or fields, on a plan
  without role checks) that is said and nothing is sent.
- `/plans/[pid]/tasks/[tpid]`: a blocked task raises an issue (`POST …/issues/from-task/{task_pid}`), once while it is
  open; the rule is said first, an open one is named instead of the button, a task not blocked offers nothing.
- `/plans/[pid]/change-requests`: the steps read the one request (`GET …/{cr}`, with what it answers); an approved
  change is marked implemented (`…/implement`); the issues and risks it answers are chosen while it is open (`PUT
  …/links`: an issue answering another request cannot be ticked, at most 200 of each, nothing sent for no change); the
  forecast of its what-if edits (`…/preview`) is shown labelled one, in the page's words (finish now and with the
  change, the tasks that move, the labour cost's change or why it is not shown); a baseline is taken after a question,
  once (`…/baseline`).
- `/plans/[pid]/governance`: "Change" on each risk opens `RiskEditForm.svelte` (`PUT …/risks/{risk_pid}`): status,
  likelihood and impact 1 to 5, mitigation up to 1024 bytes, review date; every rule said first; only the fields that
  change are sent; "materialized" stays Escalate's. The risk table names statuses in words.
- Nine client methods; `src/lib/risk-edit-view.ts`, rules added to `issue-view.ts` and `change-request-view.ts`; 105
  keys in eight catalogues (with `l.enum.risk_status.*`), machine-written and unreviewed.
- Tests: `tests/unit/risk-edit-view.test.ts`, additions to `issue-view.test.ts`, `change-request-view.test.ts` and
  `ppm.test.ts`; `tests/e2e/risk-edit.spec.ts` (five) and additions to `plan-issues.spec.ts` (six),
  `plan-task-edit.spec.ts` (five) and `plan-change-requests.spec.ts` (six), with Welsh and axe.
- **Not done:** attaching or editing what-if edits on a request; a confirmation before withdrawing; people shown by
  name. **Service gaps:** the issue raised from a task is titled in English by the service (`Blocked:`); the two 409s
  on relinking and the two on the baseline each share `conflict`; every 422 on a risk is `validation`; no route clears
  a risk's review date. **Not verified:** against a real service.

### Added — status updates on a cadence, with their evidence (NC-1 slice 12 part b, NC-4, BR-2, 2026-11-18)

- New route `/plans/[pid]/status`, linked from the plan page (`PLAN_LINKS` key `status`): where the plan stands (the
  latest call as a word and a symbol, who posted it as a reference, the narrative, the cadence and the service's
  standing); the cadence (1 to 92 days, the rule said first, nothing sent for the same cadence, a number input that
  binds a number and is disabled until loaded); posting an update (`StatusUpdateForm.svelte`: a call, a narrative of up
  to 4000 characters, up to 10 claims of up to 500 characters each citing up to 5 sources, every problem said at once
  before sending); the history newest first with each source as resolved for the reader (a record's title, a number's
  value now, unknown never zero, or no longer available); the numbers named and defined in the catalogue's words by key.
- `/dashboard` lists the plans whose status update is due, most overdue first, each linked to its status page.
- Seven client methods, `src/lib/status-view.ts`; 91 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/status-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, the link in
  `tests/unit/modules.test.ts`, `tests/e2e/plan-status.spec.ts` (seven, with Welsh and axe).
- **Decided:** change requests and cutover decisions are not offered as sources (the service accepts them); records are
  chosen from a list. **Not done:** removing a cadence (no route); claims in the director pack. **Service gap:** every
  422 on posting an update is `unprocessable`, so the page checks the rules first. **Not verified:** against a real
  service.

### Changed — the service's new codes and fields, read (NC-1 slice 12 part a, 2026-11-18)

- `/exceptions` names the threshold that opened an exception, or joined it while it was open, from `threshold_kind`
  in the catalogue's words (`exceptionThreshold`).
- `/deescalation`: the two 409s on a new scorecard (`scorecard_name_taken`, `tracker_scorecard_taken`) are a sentence
  each (the one sentence covering both is gone); who set the level and each earlier one (`set_by`) and who recorded
  each piece of evidence and when (`recorded_by`, `recorded_on`) are shown as the service returns them; a KPI made
  from the template is named from the catalogue by its `template_key` in the tables by quarter, the reasons and the
  key measures to choose (`kpiName`).
- `/proposals`: `proposal_status_refused` and `tradeoff_required` are a sentence each (the one covering both is gone);
  a pipeline 422 with neither code is the generic sentence.
- `/plans/[pid]/programme`: a refused start is worded from the refusal's `errors.refusals` and
  `errors.queue_position` (`startRefusedFields`); the start check is no longer read again after a refusal.
- `/ledger`: why money is untraced is the catalogue's sentence for `untraced_reason_code`; the service's English
  `untraced_reason` is no longer shown.
- 13 keys in eight catalogues and two removed, machine-written and unreviewed. Tests: five unit files and five e2e
  specs (`threshold-exceptions`, `deescalation`, `proposals`, `plan-programme`, `ledger`), each stub carrying
  `"service text"` that must not show. **Not done:** names for people's references; `/kpis` still shows a template
  KPI's stored name. **Not verified:** against a real service.

### Added — who must sign a milestone off (NC-1 slice 11, EX-4, 2026-11-18)

- `/plans/[pid]/governance` shows each milestone's required organizations and who has signed, and replaces the set
  from the milestone's `signoff.required`, so an organization that has signed is kept. An inactive organization still
  required must be unticked on purpose; at most 20; nothing sent for no change; clearing is said. One client method,
  `src/lib/signoff-view.ts`, `MilestoneSignoffRequired.svelte`; 19 keys in eight catalogues (and the sign-offs page's
  note, which said this was API-only), machine-written and unreviewed.
- **Fixed:** the new-milestone date input on the governance page had no accessible name (axe, critical).
- Tests: `tests/unit/signoff-view.test.ts`, the path in `tests/unit/ppm.test.ts`,
  `tests/e2e/milestone-signoff-required.spec.ts` (three, with Welsh and axe). **Not verified:** against a real service.

### Added — a plan's phase, a programme's start, and the trade-off on a new ask (NC-1 slice 11, EX-8, EX-13, 2026-11-17)

- `/plans/[pid]/programme` gains a phase section (`PlanPhase.svelte`) for every plan: the phase now and the time in
  each phase, a move one step forward or back to any earlier phase with a reason (said first). No page moved a phase
  before. For a programme, the start check is shown first (places taken of the limit, the constraint pool, whether a
  start would be refused and why, the place in the start queue, the firm demand by skill pool and month in a
  `DataTable`); a move into Executing that the service refuses is said in the catalogue's words with the reasons and
  the place read from the start check again, and an override reason of 10 or more characters (said first) starts it
  anyway. Three client methods; `src/lib/phase-view.ts`.
- `/proposals`: a new proposal can be tagged as an external ask from the sponsor, with or without its trade-off; the
  board shows which proposals are external asks and their trade-off or that none is named, with the rule said above
  it; the trade-off is named or changed while the proposal is undecided (nothing sent for the same text); approving an
  ask without one is refused before sending, and the service's 422s are the catalogue's sentences. The pipeline
  buttons are now the catalogue's words, not the service's action names. One client method; `src/lib/tradeoff-view.ts`.
- 96 keys in eight catalogues, machine-written and unreviewed. Tests: `tests/unit/phase-view.test.ts`,
  `tests/unit/tradeoff-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, four more in
  `tests/e2e/plan-programme.spec.ts` (its Welsh and axe test opens the override field), and
  `tests/e2e/proposals.spec.ts` (five, with Welsh and axe).
- **Not done:** listing each phase transition with its reason; the phase on any other page; tagging an existing
  proposal as an external ask (the draft update has no page). **Service gap:** the 422 `start_refused` carries its
  reasons and the queue place only as English text, so the page reads the start check again; the approval 422 has one
  code for its two reasons, so the page says both. **Not verified:** against a real service, or with a
  `PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT` set.

### Added — scorecards and de-escalation (NC-1 slice 11, EX-10, 2026-11-17)

- A new page, `/deescalation`, in the navigation: the de-escalation tracker (the escalation level as the sponsor set
  it, recorded by the sponsor or an administrator; the run of finished quarters met against the rule; each quarter's
  state as a word and a symbol with the reasons the page builds from the detail; criteria and their evidence by
  finished quarter) and the scorecards (add one, perhaps as the one the tracker reads; see its key measures by quarter;
  choose its key measures; add measures from the template with targets and red lines, the direction rule said first).
  Every rule is said first and nothing is sent for no change. No service sentence is shown (the quarter's `because`,
  the template's names, the service's notes). Ten client methods, `src/lib/deescalation-view.ts`, `DeescalationTracker.svelte`,
  `Scorecards.svelte`, `KpiQuarterTable.svelte`; 143 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/deescalation-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/deescalation.spec.ts`
  (five, with Welsh and axe).
- **Not done:** retiring or renaming a scorecard, a scorecard's number of quarters, editing a criterion (the service
  has no routes for the first and last; the page uses the service's four quarters). **Not verified:** against a real
  service, and with a caller who holds the sponsor role (the 403 is stubbed).

### Added — triage, thresholds and threshold decisions (NC-1 slice 11, EX-7, 2026-11-17)

- `/plans/[pid]/programme` records a programme's triage and sets, shows and removes its three thresholds;
  `/exceptions` runs the threshold sweep and answers a threshold exception with pause, reset, stop or an override with
  an expiry. Every rule is said first; nothing is paused, reset or stopped automatically. A threshold exception no
  longer shows the code word `threshold` as its confidence value. Six client methods, `src/lib/threshold-view.ts`,
  `ProgrammeThresholds.svelte`; 67 keys in eight catalogues, machine-written and unreviewed.
- **Fixed:** the programme page's delivery model and reporting method (part i) could be overwritten by their own
  late-arriving load, so a choice made at once was lost and "nothing changed" was said; the inputs, and the new
  threshold inputs, are now disabled until their values have loaded.
- Tests: `tests/unit/threshold-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, one more in
  `tests/e2e/plan-programme.spec.ts`, `tests/e2e/threshold-exceptions.spec.ts` (four, with Welsh and axe).
- **Not done:** naming which threshold opened an exception (the service does not return it in the list). **Not
  verified:** against a real service.

### Added — changing a draft cutover's stop criteria (NC-1 slice 11, EX-6, 2026-11-17)

- `/plans/[pid]/cutover` changes a draft decision's stop criteria (sent whole, in order; nothing for no change). The
  rules (1 to 30 criteria, each 5 to 500 characters) are said first there and on the new-draft form, which until now
  let the service refuse a short line. A 409 (published meanwhile) has its own sentence. One client method,
  `src/lib/cutover-view.ts`; 10 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/cutover-view.test.ts`, the path in `tests/unit/ppm.test.ts`, `tests/e2e/cutover-criteria.spec.ts`
  (four, with Welsh and axe).
- **Not done:** the milestone sign-off-required screen (EX-4): the service returns no read of the required set, so a
  screen would drop organizations that have signed. **Not verified:** against a real service.

### Added — a programme's delivery model and reporting method (NC-1 slice 11, EX-2, EX-14, 2026-11-17)

- `/plans/[pid]/programme` sets a programme's delivery model and owning organization (active ones only), saved
  together, and its reporting method (earned value, or burn-up and flow). Nothing is sent for no change. Three client
  methods and a `DeliveryProfile` type; 16 keys in eight catalogues, machine-written and unreviewed.
- Tests: the client paths in `tests/unit/ppm.test.ts`; two more in `tests/e2e/plan-programme.spec.ts`.
- **Not verified:** against a real service.

### Added — adding and changing skill pools (NC-1 slice 11, DP-10, 2026-11-17)

- `/skill-pools` adds a pool with its roles and skills, changes a pool's roles and skills (only the changed list sent),
  and retires and restores one. A taken name and a role or skill another pool holds are named before anything is
  sent; the service's 409, which covers both, has one sentence. Two client methods; `SkillPoolWrites.svelte`,
  `src/lib/skill-pool-view.ts`; 25 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/skill-pool-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/skill-pool-writes.spec.ts`
  (four, with Welsh and axe).
- **Not done:** renaming a pool (no route). **Not verified:** against a real service.

### Added — benefit classification and validation (NC-1 slice 11, DP-9, 2026-11-17)

- `/plans/[pid]/benefits`, linked from the plan page: each benefit's recurrence, yearly amount (recurring and financial
  only), classification and, for a non-financial one, its KPI, sent whole since a field left out is cleared; and, for a
  financial one, its standing, latest validated amount and history, with a new validation of the amount to date. A
  validator who is a member of the programme is told to ask someone outside it. Three client methods and their types;
  the classification fields on benefit rows (the service already sent them); `src/lib/benefit-view.ts`; 34 keys in eight
  catalogues, machine-written and unreviewed.
- Tests: `tests/unit/benefit-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/plan-benefits.spec.ts`
  (five, with Welsh and axe).
- **Not done:** evidence attachments; the portfolio benefits view. **Not verified:** against a real service.

### Added — a programme's project buffer (NC-1 slice 11, DP-7, 2026-11-17)

- `/plans/[pid]/programme` gains the project buffer for a programme: declare it in business days (1 to 2000) or by the
  rule (half the baselined critical work), with an optional note, every problem first; the fever-chart reading now is
  drawn by the director pack's renderer; the declarations follow, newest first. A refusal by the rule says it needs a
  schedule baseline. Two client methods and their types; helpers in `src/lib/programme-view.ts`; 20 keys in eight
  catalogues (three plural groups), machine-written and unreviewed.
- Tests: more in `tests/unit/programme-view.test.ts` and `tests/unit/ppm.test.ts`; a buffer test in
  `tests/e2e/plan-programme.spec.ts`.
- **Not verified:** against a real service; the reading with a real baseline.

### Added — the funding ledger's writes (NC-1 slice 11, EX-12, 2026-11-17)

- `/ledger` records an allocation (the amount read in the reader's format, sent in minor units; every problem first),
  draws a plan's budget lines on allocations of their own source and currency (a line with no source is told to get
  one; a refused draw put back), maps finance cost codes to lines, and reconciles a finance export sent as CSV text
  (its header and size checked first) with a report of what matched, what did not and what is in another currency.
  Five client methods and their types; `funding_allocation_pid` on budget lines (the service already sent it);
  `LedgerWrites.svelte`, `src/lib/ledger-actions.ts`; 67 keys in eight catalogues (one plural group), machine-written
  and unreviewed.
- Tests: `tests/unit/ledger-actions.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/ledger-writes.spec.ts`
  (five, with Welsh and axe); `tests/e2e/ledger.spec.ts` unchanged and passing.
- **Found, not changed:** the trace on this page shows the service's English `untraced_reason`.
- **Not done:** mapping an unmatched code from the report; a refused file's per-line problems in the reader's language.
  **Not verified:** against a real service.

### Added — funding sources (NC-1 slice 11, DP-6, 2026-11-17)

- `/funding`, in the navigation: the funding sources (add one with its name checked first, retire or restore one), a
  chosen plan's budget lines each with a source or none (a retired source shown only on the line that has it; a
  refused choice put back), and the money by funding source for a financial year, drawn by the director pack's own
  renderer. Five client methods, the `FundingSource` type and `funding_source_pid` on budget lines (the service already
  sent it); `src/lib/funding-view.ts`; 37 keys in eight catalogues, machine-written and unreviewed.
- **Fixed on the way:** a line's saved notice was cleared by the reload that followed it.
- Tests: `tests/unit/funding-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/funding.spec.ts` (five,
  with Welsh and axe).
- **Not done:** renaming a source (no route); the ledger's allocations, cost codes and reconcile (next). **Not
  verified:** against a real service.

### Added — gates and programme status (NC-1 slice 11, DP-5, 2026-11-17)

- `/plans/[pid]/programme`, linked from the plan page: a planned date for each gate (only changed dates are sent; a
  set date can be moved, not cleared), and, for a plan of kind Program, its status, what a paused or stopped one still
  holds, and a decision to pause, resume or stop it with a reason of ten characters or more, citing a gate review or
  an exception; stopped is final and the page offers nothing after it. A refusal names the right or rule. Four client
  methods and their types; `src/lib/programme-view.ts`; 41 keys in eight catalogues (two plural groups),
  machine-written and unreviewed.
- Tests: `tests/unit/programme-view.test.ts` (the gates held to the service's), the paths in `tests/unit/ppm.test.ts`,
  the link in `tests/unit/modules.test.ts`, `tests/e2e/plan-programme.spec.ts` (five, with Welsh and axe).
- **Not done:** clearing a gate date (no route); naming the cited record in the history. **Not verified:** against a
  real service.

### Added — the portfolio map and strategic aims (NC-1 slice 11, DP-4, 2026-11-17)

- `/portfolio-map`, in the navigation: the live map drawn by the director pack's own renderer (the no-aim group in the
  catalogue's words), for this month or a chosen one; a box per objective to mark it as a strategic aim (a refused box
  is put back); and each programme's one primary aim, its current one said first. Three client methods and the
  `PortfolioMap` type; `src/lib/aims-view.ts`; 28 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/aims-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/portfolio-map.spec.ts` (four,
  with Welsh and axe).
- **Not done:** other aims a programme serves; the trend (issued packs only). **Not verified:** against a real
  service.

### Added — the delivery exceptions register (NC-1 slice 11, DP-3, 2026-11-17)

- `/exceptions`, in the navigation and linked from each plan's confidence page: the exceptions across the plans the
  reader can read, with the plan, the worst value as a word and a symbol, worsening, breach and what is still needed;
  open, closed or every one, and breached only, as the service filters. Completing sends only the parts that changed,
  never a blank; a decision of ten characters or more closes one. A refusal for one a threshold opened says how that
  kind closes. Three client methods and the `DeliveryException` type; `src/lib/exception-view.ts`; 46 keys in eight
  catalogues (three plural groups), machine-written and unreviewed.
- Tests: `tests/unit/exception-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/exceptions.spec.ts` (five,
  with Welsh and axe).
- **Service finding, not changed here:** the exception list leaves out `threshold_kind`, so a screen cannot tell which
  exceptions close by a threshold decision until it tries; the page reads the 422 as that case.
- **Not done:** the threshold decision (part k); the owner by name. **Not verified:** against a real service.

### Added — a plan's delivery confidence (NC-1 slice 11, DP-2, 2026-11-17)

- `/plans/[pid]/confidence`, linked from the plan page: what the portfolio map shows (independent, else self, else
  "not assessed", said not to be green), each value as a word and a symbol; the history newest first; and a form to
  add an assessment (value, self or independent, a rationale of ten characters or more, an optional date not in the
  future), every problem first. Amber/red or red warns that it opens an exception, and the answer says within how many
  hours it is due. A refused independent assessment says which right it needs. Two client methods and their types;
  `src/lib/confidence-view.ts`; 31 keys in eight catalogues (one plural group), machine-written and unreviewed.
- Tests: `tests/unit/confidence-view.test.ts` (the scale held to the service's), the paths in `tests/unit/ppm.test.ts`,
  the link in `tests/unit/modules.test.ts`, `tests/e2e/plan-confidence.spec.ts` (four, with Welsh and axe).
- **Not done:** the exceptions register; the assessor by name; the derived RAG beside it here. **Not verified:**
  against a real service; a date on the edge of today where the browser's and the deployment's differ.

### Added — director pack schedules and subscriptions (NC-1 slice 11, DP-12, 2026-11-17)

- `/director-packs/schedules`: each audience's monthly schedule with its day, next run and last result (in the reader's
  language for the service's two forms, else not shown); add one for an audience without one (a day from 1 to 28, said
  first), move its day, switch it off and on, and run what is due (drafts, never issues). A reader without editor
  rights is told which right is needed. `/director-packs` gains a box per audience to be told when a pack is issued; a
  refused box is put back. Six client methods and the `PackSchedule` type; helpers in `src/lib/pack-actions.ts`; 38 keys
  in eight catalogues, machine-written and unreviewed.
- **Fixed:** two forms had `min`/`max` on number inputs, so the browser stopped an out-of-range value with its own
  bubble, in the browser's language, before the page's check ran: the new schedule form and the canvas page's promote
  form (slice 9). Both have `novalidate` now, and tests check the page's sentence.
- **Fixed on the way:** a refused subscription left its box ticked (the value had not changed, so it was not redrawn);
  the box is put back by hand.
- Tests: `tests/e2e/director-pack-rhythm.spec.ts` (five, with Welsh and axe), more in `tests/unit/pack-actions.test.ts`
  and `tests/unit/ppm.test.ts`, and a probability of 6 in `tests/e2e/canvases.spec.ts`.
- **Not done:** subscribing someone else; listing who is subscribed. **Not verified:** against a real service.

### Added — drafting, reviewing, issuing and reissuing director packs (NC-1 slice 11, DP-1, DP-12, 2026-11-17)

- `/director-packs` drafts a pack for a month and an audience (the service's four and each active organization), with
  an optional cut-off, saying every problem first and opening the new draft. `/director-packs/[pid]` reviews a draft,
  issues it (disabled, with the reason, for a scheduled draft not yet reviewed) and reissues an issued pack with a
  change note of at least ten characters. A 403 names the right the action needs, and a 409 what it means for that
  action. Four client methods; `DirectorPackMeta` gains `origin`, `reviewed`, `stale` and `covers_whole_period`, which
  the service already sent; `src/lib/pack-actions.ts`; 41 keys in eight catalogues, machine-written and unreviewed.
- Tests: `tests/unit/pack-actions.test.ts`, the paths in `tests/unit/ppm.test.ts`,
  `tests/e2e/director-pack-actions.spec.ts` (six, with Welsh and axe); `tests/e2e/director-packs.spec.ts` unchanged and
  passing.
- **Not done:** the monthly schedules, sweep and subscriptions; discarding a draft (no service route); audiences in
  words in the existing list and heading. **Not verified:** against a real service.

### Added — export a plan to Microsoft Project (NC-1 slice 10, PJ-10, 2026-11-17)

- `/plans/[pid]/export`, linked from the plan page beside Import: says what the MSPDI file carries and leaves out (as
  the service writes into the file), its 5,000-task limit, and that it has been read back only by this service's own
  importer; and links to the service's download, which the browser saves under the service's file name. 11 keys in
  eight catalogues, machine-written and unreviewed.
- Tests: `tests/e2e/plan-export.spec.ts` (two, with a real download over a stub, Welsh and axe); the link in
  `tests/unit/modules.test.ts`.
- **Not done:** a refused export (413 over 5,000 tasks) shows the service's own error page, not a catalogue sentence.
  **Not verified:** the file in Microsoft Project; against a real service.

### Added — plan templates (NC-1 slice 9, LT-2, 2026-11-17)

- `/plan-templates` (saved templates and the built-in starters; in the navigation), `/plan-templates/[pid]` (what a
  template holds, as an outline of its plans with their task counts and milestones as days after the start; start
  plans from it; remove a saved one after a question) and `/plans/[pid]/save-as-template` (linked from the plan page),
  over the LT-2 routes that had no screen. Starting sends a name only when given, a start date only when the template
  carries dates (then required and checked as a calendar day) and a parent only when chosen, and links to the new top
  plan. Saving says what was kept and how many plans were left out as unreadable, and a taken name has its own
  sentence. Five client methods and their types; `src/lib/template-view.ts`; 55 keys in eight catalogues (three
  plural groups), machine-written and unreviewed.
- Tests: `tests/unit/template-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/plan-templates.spec.ts`
  (seven, with Welsh and axe).
- **Not done:** revising a template and listing the plans made from it (NC-12's routes); the starters' names and
  descriptions are the service's English; the outline gives task counts, not the tasks.
- **Not verified:** against a real service (the browser tests stub it).

### Added — strategy canvases (NC-1 slice 9, LT-1, 2026-11-17)

- `/canvases` (every canvas the caller may read, and a new free-standing one; in the navigation),
  `/plans/[pid]/canvases` (a plan's, and a new one on it; linked from the plan page, always) and `/canvases/[pid]`
  (one canvas), over the LT-1 routes that had no screen. A canvas shows every box of its template, empty ones too, and
  its items; an item is added, edited or moved to another box (only what changed is sent, nothing when nothing did),
  removed after a question, and turned into an idea, an objective or, on a plan's canvas, a risk with both scores,
  once. Removing a canvas asks first and goes back. Template and box names are in the reader's language; a unit test
  holds them to the service's table. Every check the service makes is said first; a refusal is the catalogue's
  sentence. Ten client methods and their types; `src/lib/canvas-view.ts`, `CanvasList.svelte`; 116 keys in eight
  catalogues, machine-written and unreviewed.
- Tests: `tests/unit/canvas-view.test.ts`, the paths in `tests/unit/ppm.test.ts`, `tests/e2e/canvases.spec.ts` (six,
  with Welsh and axe).
- `tests/e2e/hidden-sections.spec.ts` now closes the menu before unchecking a section on the Display page: with one
  more navigation item the open menu lay over the checkbox, and the click waited until the test timed out. The
  assertions are unchanged. Full Playwright suite: 1,213 passed.
- **Not done:** reordering items in a box; setting an item's owner; editing a canvas's title or description (no
  service route); a link back from what an item became; plan templates (LT-2), next.
- **Not verified:** against a real service (the browser tests stub it).
- **Service finding, not changed here:** `PUT …/items/{item}` takes an `owner_ref` but cannot clear one (a `null` is
  read as "keep").

### Added — a plan's tools: which feature modules it shows (NC-1 slice 8, RM-7, 2026-11-16)

- `/plans/[pid]/modules`, linked from the plan page; `src/lib/module-settings.ts`; 26 catalogue keys in eight
  languages, machine-written. Tests `tests/unit/module-settings.test.ts`, `tests/e2e/plan-modules.spec.ts`.
- **Fixed:** the plan page's Issues link now follows the `risks` module, as the service does (`src/lib/modules.ts`).
  See the root `CHANGELOG.md`.

### Changed — Lily upgraded: headless 0.9.0 and picker bar 0.6.0 (2026-11-16)

- `@lilydesignsystem/svelte-headless` 0.8.0 to 0.9.0 and `@lilydesignsystem/svelte-picker-bar` 0.5.3 to 0.6.0, both
  published 2026-11-14 and so inside pnpm's minimum release age: added to `minimumReleaseAgeExclude` at the owner's
  request. `@lilydesignsystem/svelte-theme-picker` stays at 0.3.2, which is its latest release. No code changed. See
  the root `CHANGELOG.md`.

### Fixed — the UI follows the browser's light/dark setting on every visit, and live (2026-11-15)

- `src/lib/theme-choice.ts`; the layout gives the theme picker no storage key. Tests
  `tests/unit/theme-choice.test.ts`, `tests/e2e/theme-follows-browser.spec.ts`. See the root `CHANGELOG.md`.

### Changed — light and dark are gated for contrast; other themes are reported (RE-15, 2026-11-15)

- The owner's rule (spec, Theming): `tests/e2e/token-contrast.spec.ts` fails only on `light` or `dark`; every other
  theme's failing pairs are a `contrast-below-aa` annotation. See the root `CHANGELOG.md`, 15 November.

### Added — the token contrast test, in every theme (RE-11, 2026-11-15)

- `tests/e2e/token-contrast.spec.ts`: nine token text pairs in each of the 63 themes, against 4.5:1. Light and dark
  pass; 19 themes fail some pair and are listed (RE-15). See the root `CHANGELOG.md`, 15 November.

### Changed — Playwright 1.65.1 (2026-11-15)

- `@playwright/test` 1.65.0 to 1.65.1, the latest stable; the lockfile changes only `@playwright/test`, `playwright`
  and `playwright-core`. The site (`project-portfolio-management.github.io`) moves with it. See the root
  `CHANGELOG.md`, 15 November.

### Changed — the proxy no longer passes on where the browser's request came from (2026-11-14)

`forwardedRequestHeaders` drops `Origin`, `Referer` and the `Sec-Fetch-*` headers. They describe the browser-to-app
hop, which `crossSiteRefusal` has already judged; sent on, the API would compare the app's origin with its own host,
and axa 0.13 (the next commit) refuses a cross-site write. Test: `tests/unit/proxy-guard.test.ts`. **Not verified:**
against a deployed API behind a separate host.

### Added — unsaved work survives an ended session (RE-13, 2026-11-14)

The plan form keeps what was typed on a `401`, says the session ended, and links to sign-in in a new tab; the same
form then saves. Leaving it with changes not saved asks first. `src/lib/unsaved.ts`, `tests/unit/unsaved.test.ts`,
`tests/e2e/unsaved.spec.ts`; three strings in every locale, machine-written and unreviewed. **Not done:** other long
forms. **Not verified:** the browser's own close prompt; a real expired token.

### Added — a ratchet on raw colours (RE-11, 2026-11-14)

`tests/unit/design-tokens.test.ts` refuses a `#hex`, `rgb()` or `hsl()` colour in `src/` outside `src/app.css`,
except as a `var(--token, …)` fallback. The 32 files that had 154 such literals when it was added, mostly the SVG
charts, are listed with their counts; a count can only fall, and a lower one must be written down. **Not done:** moving
those literals onto tokens; a token contrast test (axe checks rendered contrast on every route); sizes, radii, shadows.

### Fixed — the plan's name is "Name" in every locale, not "Title" (2026-11-14)

English labels the field "Name" (`form.title`) and says "Name is required." (`form.titleRequired`); the other nine
locales still said "Title" (Teitl, Titel, Título, Titre, العنوان, शीर्षक, 标题) in the label, the plan list's
column and the error. The RE-9 snapshots showed it. They now say Enw, Name, Nombre, Nom, الاسم, नाम and 名称, and
the review files in `governance/` carry the new text, still unreviewed. **Not verified:** by a speaker of any of these
languages; the text is machine-written, as before.

### Added — accessibility-tree snapshots in English and Welsh (RE-9, 2026-11-14)

`tests/e2e/structure.spec.ts` snapshots the `main` region with `toMatchAriaSnapshot` in five states (the plan list,
a plan's page, the new plan form after a blank name is submitted, a page that does not exist, sign-in), each in
`en-001` and `cy-001`: ten files in `tests/e2e/structure.spec.ts-snapshots/`, reviewed like code and updated only
with `--update-snapshots` when a change is intended. Stable over two repeats. **Found at once:** every locale but
English labels the plan's name field "Title" (`form.title`, `form.titleRequired`), while English says "Name"; fixed in
the next commit. **Not done:** the header and navigation are outside `main` and not snapshotted; no task, risk or
issue screen. **Not verified:** that removing a label fails the snapshot was checked by reading the files, not by a
mutation run.

### Added — hermetic e2e: a test fails when the browser reaches an origin no test faked (RE-10, 2026-11-14)

Every spec now imports `test` and `expect` from `tests/e2e/test.ts` (75 files moved over; ESLint's
`no-restricted-imports` refuses `@playwright/test` in a spec). Its automatic fixture routes the browser context,
popups included, and blocks any request or WebSocket to an origin other than the app (`baseURL`) and the mock
identity provider (`localhost:4180`), unless a test faked it with `page.route`. It then fails the test, naming the
blocked addresses; service workers are blocked too. `tests/e2e/hermetic.spec.ts` proves the allow rule, shows that a
faked origin passes, and, with `test.fail`, that an unfaked one fails (with the guard switched off, that test
reports an unexpected pass). The `chromium` and `mobile` projects passed with the guard on (989 tests), so no
existing test was reaching an outside origin. Found on the way: the app's Content Security Policy already refuses a
script's `fetch` to another origin, so the guard matters for navigations, popups and whatever the policy allows.
**Not done:** the SvelteKit server side (load functions, the proxy) is not covered; it reaches only the mock API in
`playwright.config.ts`. **Not run locally:** the `every-locale` project (about 900 page loads), which CI runs.

### Added — the access review and emergency (break-glass) access (NC-1 slice 7, RG-9, RG-10, 2026-11-10)

`/security/access`, linked from `/security`. The access review is `GET /api/access-review?plan=&older_than_days=`,
read only on "Show the review" (each read is audited by the service), with `reviewProblem` refusing a plan that is not
an id and an age that is not a whole number of days; the counts are a sentence, the grants a `DataTable` (no export of
its own, `exportable={false}`) with "due for review" as ⚑ and words, and `accessReviewCsvUrl` links to the service's
spreadsheet through the proxy. Emergency access opens with a bordered `role="note"` saying what is recorded and
audited, then a form checked by `openProblems` (plan id; reason 20 to 1000 characters counted as Unicode scalar values,
the minimum once trimmed; 1 to 240 whole minutes, 60 filled in and always sent; a `person:` or `worker:` reference with
a UUID, stricter than the service; an acknowledgement tick), every problem listed at once. The button is a plain
`button`, not `primary`. `POST /api/break-glass` answers with the expiry, shown by `formatDateTime` in the browser's
zone, which the page names. `GET /api/break-glass` lists the grants in the service's order with `grantState` (in force
●, ended early ■, ran out ○), and "End now" (`aria-label` starting with the visible words, for WCAG 2.5.3) posts
`…/{pid}/revoke`. Refusals by step (`accessRefusalKey`). Tests: `tests/unit/access-view.test.ts`, client paths in
`tests/unit/ppm.test.ts`, and `tests/e2e/security-access.spec.ts` (eight tests, in an Auckland zone, Welsh and axe).
Not done: recording a reviewer's decision, pickers for a private plan or a person, hiding sections by right, a
countdown, paging past 500 grants. Not verified: against a real service. The 85 new strings in seven languages are
machine drafts, and no speaker has read them.

### Added — my timesheet: a week by day and plan, submitting it, and an approver's decision (NC-1 slice 6, LT-11, 2026-11-10)

`/me/timesheet`, linked from `/me`. The week is the service's ISO week (`2026-W46`, Monday to Sunday) whatever the
Display page's first day of the week; "this week" is computed from today in the browser's IANA zone
(`thisWeek(tz)`), and "Previous week", "Next week" and a typed week (`parseWeek`, which refuses week 0 and a 53rd
week in a 52-week year, as the service's `week_start` does) move it. `GET /api/timesheets?week=` is drawn by
`TimesheetGrid.svelte`, a native table with a caption: a row per plan (named by `GET /api/plans/{pid}`, or the start
of the id when it cannot be read), a column per day headed by `formatWeekdayDate` (new in `locale-format.ts`), the
row's total and its billable and not billable halves, the day totals in the foot, and a sentence with both halves and
the total. Times are `durationText`: whole minutes as catalogue plurals for hours and minutes, since Chromium's
locale data has no Welsh units for `Intl.NumberFormat`. An empty week (`total: null`, `no_entries`) is a sentence;
`omitted_unreadable` is counted. Status in words and a shape; "Send this week for approval" (`POST …/submit` with
`{ week }`) on an open or sent-back week with time in it. The approver section takes a `person:` or `worker:`
reference with a UUID, reads `GET /api/timesheets?week=&person=`, and on a submitted week records "Approve" or "Send
back" with a note (`POST …/decide`); a rejection with no reason and the caller's own week (compared on the id with
the `person` of their own week) are refused on the page. The decide button is a plain button, as the screen has one
primary action. Refusals: 403, 409 (the week is read again) and 422, by step (`timesheetRefusalKey`). Tests:
`tests/unit/timesheet-view.test.ts`, client paths in `tests/unit/ppm.test.ts`, the weekday heads in
`tests/unit/locale-format.test.ts`, and `tests/e2e/me-timesheet.spec.ts` (twelve tests, with a fixed clock, a London
and an Auckland zone, Welsh and axe). Not done: recording or changing time entries, a queue of weeks to decide, a
person picker, time reports, a week in the address, hiding the approver section by right. Not verified: against a
real service. The 76 new strings in seven languages are machine drafts, and no speaker has read them.

### Added — a task's discussion and files: following, reactions, comments, attachments (NC-1 slice 5, LT-4, LT-5, RM-3, 2026-11-10)

`/plans/[pid]/tasks/[tpid]` ends with "Discussion" and "Files", drawn by `src/lib/components/Discussion.svelte`
(subject kind and pid as props; mounted on the task only). Following: `GET /api/watchers` (a count, nobody named),
`POST /api/watchers`, `POST /api/watchers/unwatch`; a 401 shows "Sign in to follow this…" and no button. Reactions:
five toggle buttons with `aria-pressed`, a count and a name in words, the symbol `aria-hidden`; `POST /api/reactions`
and `POST /api/reactions/remove`. Comments: every page of `GET /api/comments` (`ApiClient.followPages`, at most 20
pages), writer, time and "edited"; post, edit (`PUT`), "Earlier versions" (`GET …/history`), delete after `askConfirm`
(`POST …/delete`); a blank comment or one over 4000 characters (code points, as the service counts) is refused on the
page, with characters left shown. Files: each a plain link to `GET /api/attachments/{pid}/download` through the
proxy (the service's `Content-Disposition: attachment` and type relayed, `nosniff` from the UI), never an image,
frame or preview; type in words, size, who and when; attach sends the `File` as the raw body with its type
(`ApiClient` `rawBody` now takes a `Blob`), taking the type from the name only for a `.md`, `.csv`, `.json` or `.txt`
the browser gave none; refused on the page when none is chosen, empty, over 10 MiB or off the twelve types; remove
after `askConfirm` (`POST …/delete`). Refusals: 401, 403 (author rule, uploader rule, or not allowed), 404 (gone; the
list is read again), 413, 422 (comment or file), 503 (malware scanner did not answer). The container sets
`BODY_SIZE_LIMIT=10304K`. Tests: `tests/unit/discussion-view.test.ts`, client paths in `tests/unit/ppm.test.ts`, and
`tests/e2e/task-discussion.spec.ts` (twelve tests, with Welsh and axe); `tests/e2e/plan-task-edit.spec.ts` now
answers these routes with empty lists. Not done: other subject kinds, `GET /api/me/watching`, attachment search, names
for a `sub`, hiding Edit and Delete on other people's comments, live updates, the deployment's own cap, several files
or progress. Not verified: against a real service or through a built container. The 90 new strings in seven
languages are machine drafts, and no speaker has read them.

### Added — my notifications: inbox, choices and destinations (NC-1 slice 4, PL-5, LT-6, RM-11, 2026-11-10)

`/me/notifications`, linked from `/me`, has three sections. The inbox (`GET /api/me/inbox?tz=` in the browser's
zone, `unread=true` for unread only) lists each line with read or unread in words and a shape, the kind in words, the
message, its time and, for a digest, how many notifications it stands for; a line about a plan links to it; "Mark
read" stamps every pid of the line with the existing `CapabilityClient.markRead`. "What you are told about" has one
group per kind the service lists, a box per channel and "Daily digest in the inbox"; a box saves at once (`PUT`, the
channel always sent, the digest kept, and only `daily` on the inbox channel), and "Back to the default" resets each
stored channel of a kind through `POST …/reset`; a refused change redraws the boxes from what the service holds.
"Where copies go" lists the destinations masked as the service returns them, adds one (kind, address, a chat for
Telegram; the form is `novalidate`, so the page's own sentences speak, and the box is cleared once saved), removes one
(`POST …/delete`) and shows its recent deliveries without `last_error`. `src/lib/notifications-view.ts` holds the
default choice, the bodies, the destination checks (mirroring `sinks::problems` and `destination_url_ok`) and the
refusal sentence for a 403, 404 or 422; there is no 409 on these routes. Enum-label groups `notify_kind` (the 17
kinds the service sends today), `notify_channel`, `sink_kind` and `delivery_status`. Tests: unit tests of the view
module and the client paths, and `tests/e2e/me-notifications.spec.ts` (eight tests: the `/me` link, the inbox, the
choices, a destination refused, added, read and removed, refusals, an identity the service cannot address, Welsh,
axe). Not done: pausing a destination, a test send, mark all read, paging past 500, links for task or review lines,
a confirmation before removing. Not verified: against a real service. The 105 new strings in seven languages are
machine drafts, and no speaker has read them.

### Added — edit a task and link it to other tasks (NC-1 slice 3, LT-10, 2026-11-10)

`/plans/[pid]/tasks/[tpid]` gains an edit form (title, description, assignee, points, due date) over the `PUT`, which
replaces every field: the body carries the sprint, component and parent task as loaded and never a status. A second
section lists the task's links to other tasks from its own side, in words, with the other task's status and due date,
counts the hidden ones, adds a link to another task of the plan (kind and task) and removes one. Each board card's
title now links to this page (`href` on Lily's `KanbanCard`), and the page links back to the board.
`src/lib/task-edit-view.ts` holds the checks, the body, the words for each kind and direction, the checks before
adding a link and the refusal sentence for a 403, 404, 409 or 422. There is no `If-Match` on the task routes, so no
412. Tests: unit tests of the view module and the client paths, and `tests/e2e/plan-task-edit.spec.ts` (ten tests:
the board's link, the edit's body, refusals on the page, a 422 and a 403 on the edit, the links both ways with add
and remove, refusals on the page, a 409, a 422 and a 404 on the links, Welsh, axe). The page's link button is "Link
the tasks", not "Add the link", which the outside-links panel below it already says. Not done: editing the sprint,
component or parent; cross-plan links and incoming links made from this side; a confirmation before removing; links
on the board's cards; custom fields; an assignee picker. Not verified: against a real service. The 53 new strings in
seven languages are machine drafts, and no speaker has read them.

### Added — a plan's change requests: draft, submit, decide, withdraw (NC-1 slice 2, IR-4, 2026-11-10)

`/plans/[pid]/change-requests` lists the plan's change requests and has one form to draft one or edit a draft (the PUT
replaces every field, so all are sent, and the request's `edits` are sent back so an edit does not clear them). "Steps"
on a row opens what its status allows: submit (naming the approver), start the review, record the decision (approve
or reject, a reason of at least 10 characters), withdraw. `src/lib/change-request-view.ts` holds the checks, the body
(an empty impact is null, a cost goes through `toMinor` in its own currency), the steps per status and the refusal
sentence for a 403, 409 or 422. Linked from the plan page (module `governance`) and from the titles in the
`/change-requests` register, whose header comment now says where drafting and deciding happen. Tests: unit tests of
the view module and the client paths, and `tests/e2e/plan-change-requests.spec.ts` (five tests: the whole flow with
three refusals made on the page, withdraw and a 409, the register's link, Welsh, axe with the steps open). The Welsh
specs allow "cost", the same word in Welsh (the kind select shows it). Not done:
implement, links, preview and baseline; a confirmation before withdrawing; an approver picker; steps are offered by
status, not by who the caller is. Not verified: against a real service. The 56 new strings in seven languages are
machine drafts, and no speaker has read them.

### Changed — Lily headless 0.8; the command palette keeps its keys (BR-14, 2026-11-10)

`@lilydesignsystem/svelte-headless` 0.6.1 to 0.8.0. From 0.7 Lily's `Combobox` handles its own keys on the input, and
the palette's handler (delegated, so it ran after) found its query replaced by the row's text: Enter chose nothing and
the page stayed put. The palette now takes the arrow keys, Enter, Escape, Home and End in the capture phase, puts the active row
back after each keystroke, closes on one Escape after typing (the `Combobox` would close only its list), and keeps its
rows shown when focus comes back to the input. Two new Playwright tests; the second fails without the fix. The rename
of `tag-input` to `tag-input-div` (0.7) touches nothing here. Not done: the lockfile still holds three `svelte-headless`
versions (0.2.0 and 0.4.0 through the pickers and the date-time picker), so CQ-16 stays open. Home and End are kept from the
`Combobox` too, so they still move the caret in the text, as before; no test presses them.

### Added — roles, field rules, plan settings and translated words (OC-7, 2026-11-05)

`/plans/{pid}/issue-settings` shows who holds which role, which types a plan offers, and its own workflows. `/issue-settings` sets what
each role allows and the translations of types and roles. One editor registers and changes workflows, with field rules and translated
statuses. The issue form follows the caller's permissions and the status's rules, and now shows and sends `priority`, which it used to
clear on every edit. The cross-plan list shows each status's real name. Not done: people are added by user id. Not verified: against a
real service. The new strings in seven languages are machine drafts, and no speaker has read them.

### Added — organization-defined issue types, statuses and roles (OC-1, 2026-11-04)

`/issue-settings` lists the issue types and role names, adds, retires and restores them, and registers and withdraws
deployment-wide issue workflows. A plan's issue form takes its types and statuses from the service, offers only the moves this
caller may make, and falls back to the built-ins if it cannot read them. Not done: a plan's own workflow has no screen; the
cross-plan register shows a custom status as words from its key; the new strings are unreviewed machine drafts.

### Fixed — the Display page fits a phone again (2026-10-31)

The first-day-of-week choice added for WW-1.4 widened the page past a 390-pixel screen: the section's grid column grew to the select's longest option. The column may now shrink and the select keeps within it. Found by CI's phone-width test (run 41199625155); the phone-width suite passes locally (100 tests). Not checked by eye in a right-to-left locale.

### Changed — numbers, dates and plurals follow the page's locale, as in the workforce UI (WW-1.15, WW-1.16, WW-1.24 in part, 2026-10-30)

`src/lib/locale-format.ts` (a port of WPM's, shared in behaviour) formats every number, percentage and date the scan finds; `tn` in `src/lib/i18n.svelte.ts` (a port of WPM's) chooses plural forms with `Intl.PluralRules`; the five "(s)" strings are plural groups (Welsh machine-written, unreviewed). Tests: `tests/unit/locale-format.test.ts`, `tests/unit/plurals.test.ts`. Not done: "%" after a placeholder in 30 catalogue strings; locale numbers inside page-catalogue placeholders; Welsh zero, two, few and many forms; dates in table columns the scan does not see. Not verified: screen reader, visual check of longer labels. Full entry in the root `CHANGELOG.md`.

### Fixed — money is scaled by the ISO 4217 minor unit, as the service scales it (2026-10-30)

`src/lib/money.ts` took the exponent from `Intl` (CLDR), which differs from ISO 4217 for 16 codes (AFN, ALL, COP, HUF, IDR, IQD, IRR, KPW, LAK, LBP, MGA, MMK, PKR, SOS, SYP, YER), so a forint amount was stored at a hundredth of what the service reads (a thousandth for IQD). The exponent now comes from `MINOR_UNITS`, the service's `src/currency.rs` table, with `Intl` as the fallback for a code not in it; `money()` sets `minimumFractionDigits` and `maximumFractionDigits` to the exponent. The header comment names the three family `money.ts` files that share the rule. Tests: `tests/unit/money.test.ts` (the table against `currency.rs`, the 16 codes, the fallback, round trips for HUF, IDR, COP, JPY, KWD, CLF). **Not done:** no migration of amounts already stored (see the root `CHANGELOG.md` for what an operator should check); WPM's copy not changed. **Not verified:** against a running service.

### Added — the capacity commitment form and the send outcome (FB-6 completed, 2026-10-30)

`/capacity-commitments`: the form for `PUT /api/capacity-commitments` (skill pool, programme, supply or demand, optional partner organization, month, committed and optional delivered full-time equivalents in the reader's own number format through `parseAmount`, note), every wrong field named before anything is sent, 404 and 422 in the catalogue's words. After saving a demand commitment the page says in plain words what happened to the demand sent to the workforce service (`peer_demand_send`), including the withdrawal at zero (FB-5); "Recent sends to the workforce service" lists the latest send per programme, pool and month from `GET /api/capacity-commitments`. Reached from `/capacity-heatmap` and from a programme's plan page (`?plan=`); the heatmap's "no form" note is gone. `PpmClient.capacityCommitments` / `setCapacityCommitment`. English and machine-written Welsh (unreviewed, in `governance/welsh-translation-review.csv`). Tests: `tests/unit/capacity-commitments-view.test.ts` (9), `tests/e2e/capacity-commitments.spec.ts` (3, axe, Welsh). **Not built:** no edit or delete of an existing commitment from a list (setting the same pool, programme, organization, kind and month again replaces it); the programme list is every plan the reader can list (the list carries no kind), so a plan that is not a programme is refused by the service (422) rather than left out; not in the top navigation; the send's answer is seen by pressing Refresh, not pushed. **Not verified:** against a running service or WPM (the browser tests stub the service; FB-8); a screen reader; CI. `.banner.success` fails colour contrast under the default theme (found here; this page uses the neutral banner, the others are not changed).

### Changed — removing a pool's link says its demand figures are withdrawn (FB-5, 2026-10-30)

The confirmation on `/skill-pools` said demand already sent to the workforce service stays there; the service now withdraws it (sends zero for each programme and month), so the confirmation says so, and after the removal the page says how many withdrawals the service started (`peer_demand_withdrawals`). English and machine-written Welsh (unreviewed, in `governance/welsh-translation-review.csv`). Test: `tests/e2e/wpm-bridge.spec.ts` (the removal test). **Not built:** the outcome of each withdrawal is not shown on this page. **Not verified:** against a running service or WPM (the browser test stubs the service).

### Added — the skill-pool link and the capacity heatmap screens (FB-6, 2026-10-30)

`/skill-pools`: every pool with the workforce service's pool it is linked to, and a per-row "Change link" form that sets or removes it (`PUT /api/skill-pools/{pid}/peer-link`). The id is checked on the page as a lower-case hyphenated UUID before anything is sent; 409 (already linked) and 422 (refused) are said in the catalogue's words; removing is confirmed first; the page says the link is set on both sides by a person who can see both and is never matched by name. `/capacity-heatmap`: `GET /api/capacity-heatmap` pool by month, each square with the service's word and shape as well as a tone, figures in the reader's locale, and for a linked pool the source, the reading (live, last received with its age, hidden, unknown with the reason, never zero) and "Entered here" beside it, never added; every figure also in a `DataTable`. Both in the top navigation. `src/lib/capacity-heatmap-view.ts`, `PpmClient.setSkillPoolPeerLink` and `capacityHeatmap`, `SkillPool.peer_pool_ref`, the `supply unknown` label (which the director pack now also uses for that state instead of the bare word), `tests/unit/capacity-heatmap-view.test.ts` (10), `tests/e2e/wpm-bridge.spec.ts` (5, with axe); the two routes are also in the axe-over-every-route and Welsh-every-route runs. Welsh is machine-written and unreviewed (listed in `governance/welsh-translation-review.csv`); other locales fall back to English; the service's reasons are shown in English. **Not built:** the demand send outcome (`peer_demand_send`): no screen sets a capacity commitment, so there is nowhere to show it; pools are not created or edited here. **Not verified:** against a real service or workforce service (the browser tests stub the service); not checked in a screen reader; the heatmap is a wide table that scrolls sideways on a phone.

### Added — people impact on a programme's plan page (FB-4, 2026-10-30)

`PeopleImpact.svelte` on `/plans/[pid]` for a plan of kind Program: asks `GET /api/plans/{pid}/people-impact` on a button press and shows WPM's answer as it came (as-of date, end date sent or why not, counts by pool, hidden as "hidden (fewer than N)", unknown parts with WPM's reason, no total), or only the reason when `unknown`. `src/lib/people-impact.ts`, `tests/unit/people-impact.test.ts`, `tests/e2e/people-impact.spec.ts` (axe). Welsh is machine-written and unreviewed; other locales fall back to English; WPM's reasons are shown in English. Not verified: against a real service and WPM (the e2e stubs the service); not checked in a screen reader.

### Added — the API client is checked against the service's routes (CQ-9, part, 2026-10-22)

`tests/unit/client-routes.test.ts` reads every `this.http.*` call in `src/lib/api/*.ts` (292), works out each path it can produce (choices written in the call are expanded, and so is a parameter typed as a union of words such as `action: "submit" | "approve"`), and requires each to be in the service's `api-routes.txt` with the same method, a value only where the route has a parameter. All 292 match today; a misspelt path and an invented action both fail it. Not done: request and response bodies and types are not checked (types are still hand-written); `ppm.ts` is not split.

### Changed — one rule for error text (CQ-20, part, 2026-10-22)

159 copies of `err instanceof Error ? err.message : t("…")` in 88 files are now `errorText(err, "…")` (`src/lib/error-text.ts`). One change of behaviour: a server fault (5xx) shows the page's own catalogue message instead of the server's English "Internal Server Error", so a Welsh reader sees Welsh; a refusal the service explains (4xx) still shows the service's reason. Unit test `tests/unit/error-text.test.ts`; check, vitest and the full Playwright run pass. Not done: 15 variants that fall back to `""` or `String(err)` were left; 4xx reasons are still the service's English; the `resource()` load helper is not built.

### Fixed — best-effort reads say when they fail (CQ-19, 2026-10-22)

Four pages swallowed a failed read: the WBS link counts, the plan page's tool list (every tool shown), the Gantt working calendar (no shading) and the announcements page, which fell back to the public feed on **any** error. They now stay quiet only for a 404 or 403 (`src/lib/absent.ts`, also used by the handling-mark banner) and otherwise show a note; announcements fall back only when the full list is refused, and show the error otherwise. `hooks.server.ts` set no security headers when a response's headers were immutable; it now copies the response and sets them on the copy. Browser tests (`tests/e2e/best-effort.spec.ts`, all four fail on the old pages) and a unit test for the headers (fails on the old hook). Welsh machine-written, unreviewed.

### Fixed — a key result's delete question in the reader's language (CQ-23, 2026-10-21)

`ObjectiveCard` asked `Delete “…”?` in English whatever the locale; it now uses `c.ObjectiveCard.delete_the_key_result` (Welsh machine-written, unreviewed). The catalogue test walks only template text, so it could not see a dialog's argument; a new check fails on any `confirm`, `alert` or `prompt` called with a literal (it found this one when the old line was put back). Not done: the native dialogs are still native (no Lily dialog); unused catalogue keys and the `as never` key casts were not touched.

### Fixed — the plan page follows a link to another plan (CQ-18, 2026-10-21)

Following a "Potential duplicates" link from `/plans/A` to `/plans/B` reuses the page, which had read the plan id once and loaded in `onMount`, so plan A stayed on screen under plan B's address. The plan page, its edit page, the sprint board and the flow page now take the id reactively and reload when it changes (the board also forgets the last plan's sprint; the edit form is rebuilt). `tests/e2e/plan-navigation.spec.ts` follows a duplicate link and expects the second plan; it fails on the old page. Not done: 25 other pages under a `[pid]` route still load in `onMount`; none of them links to another plan of the same route, which is why they were left, and they were not tested.

### Fixed — a filter change loads once, and a late answer cannot win (CQ-17, 2026-10-21)

The delivery calendar (`/calendar`) and the flow page (`/plans/[pid]/flow`) loaded both from an `$effect` that tracked the filter and from the filter's change handler, so each change sent every request twice and the two could land out of order. The handler call is gone, an older answer is dropped when a newer one is on its way, and the error clears on success. The sprint board's six reads run in two parallel batches instead of one after another. `tests/e2e/load-once.spec.ts` counts the requests per change (and fails, 3 for 2, with the old handler call put back). Not done: the other pages that load in `onMount` were not reviewed for the same race (CQ-18, CQ-20).

### Removed — unused Lily picker pins (CQ-16, 2026-10-21)

`svelte-link-picker`, `svelte-locale-picker`, `svelte-search-picker`, `svelte-text-size-picker` and `svelte-theme-picker` were direct dependencies that no file imports: the pickers on screen come through `svelte-picker-bar`, which carries its own (older) copies, so the pins only made the bundle look newer than it is. `svelte-headless` stays (a peer of the grid, calendar, Gantt and board) and `themes` stays (`static/assets/themes` links into it). Verified: check, vitest, Playwright, build. Not done: the lockfile still resolves three `svelte-headless` versions, because `svelte-picker-bar` 0.4.0 pins older pickers; a newer picker-bar would collapse them.

### Security — a failed handling-mark lookup says so (CQ-19, 2026-10-21)

On a plan page, a failed `GET /api/plans/{pid}/handling-mark` used to show no banner, which reads as "unmarked". A 404 or 403 still shows none (the plan is not there for this reader), but any other failure now shows "Handling mark: could not be checked. Treat this plan as marked until it is." (`p._layout_svelte.handling_mark_unknown`; Welsh machine-written, unreviewed). The RG-7 browser test that asserted no banner on a 500 now asserts the notice, and a new one covers 404. Not done: the other silent failures in CQ-19 (link counts, modules, calendar shading, announcements, security headers).

### Security — the proxy refuses cross-site writes and the browser's own bearer (CQ-5, 2026-10-21)

`/api/proxy` forwarded every browser header except four, so a page script without a session could send its own `Authorization` to the service, and nothing but the SameSite=Lax cookie stood between another site and a state-changing call. It now drops `Authorization` from the browser, refuses with 403 a `POST`/`PUT`/`PATCH`/`DELETE` whose `Origin` is not the app's (or, with no `Origin`, whose `Sec-Fetch-Site` names another site), and answers 502 `bad_gateway` instead of an unhandled 500 when the service is unreachable. AGENTS.md and the spec claimed an `X-CSRF-Token` the client never sent; corrected. Unit tests (`proxy-guard.test.ts`) and two Playwright tests against the real proxy route. Not done: the 502 path has no browser test (a test would need the service address to be known-closed, which a shared machine cannot promise); a write with neither header passes, as non-browser clients do.

### Fixed — the proxy relays the response headers the client reads (CQ-4, 2026-10-21)

`/api/proxy` copied only `content-type`, so in the browser `getPage` totals fell back to the page length and `ETag`, `Retry-After`, `Location`, `Content-Disposition` and `X-Handling-Mark` were lost. An allow-list in `src/lib/server/proxy-headers.ts` now relays them; unit tests for what passes and what does not (`set-cookie`, hop-by-hop, unnamed). Not done: no browser test goes through the real proxy (the e2e suite stubs the API in the browser), so the fix is proven at the function, not end to end.

### Added — link counts on the work breakdown (LT-8, 2026-10-21)

`/plans/[pid]/wbs` shows "· N links" beside a task and a Links column, from `taskLinkCounts`. Browser test stubs the counts. Not on the board. Welsh machine-written, unreviewed.

### Added — "Raised automatically" on escalations (FR-54, 2026-10-21)

The plan escalations page and the register mark an escalation raised by the `tolerance_escalations` task. `automaticText` unit test and register browser test. Welsh is machine-written, unreviewed.

### Changed — framework description editable (FR-52, 2026-10-21)

A Description field on the ways-of-working and governance forms. Welsh machine-written, unreviewed.

### Changed — shared frameworks editable and deletable (FR-52, 2026-10-21)

Edit a shared record after confirming how many other plans it reaches; delete one nobody follows. Fixed number inputs crashing the framework form check. Welsh machine-written, unreviewed.

### Changed — framework lists are editable (FR-52, 2026-10-21)

Ceremonies, definitions of ready/done, decision rights and forums can now be edited on the framework pages. Not built: editing shared records, the description. Welsh machine-written, unreviewed.

### Added — schedule tolerance (FR-53, 2026-10-21)

The tolerance pages and the escalation form know the `schedule` dimension ("Schedule against baseline"). Welsh machine-written, unreviewed.

### Added — task page with links (LT-8, 2026-10-21)

`/plans/[pid]/tasks/[tpid]` shows a task and its links (shared `LinksPanel` component). Not built: editing the task, links on the board. Welsh machine-written, unreviewed.

### Added — ways of working, governance framework and links pages (FR-52, LT-8, 2026-10-20)

`/plans/[pid]/ways-of-working`, `/governance-framework` and `/links`, from the plan page. Not built: editing ceremonies, definitions, decision rights and forums (kept on save, not editable); editing shared records. Welsh machine-written, unreviewed.

### Added — escalate red tolerances (FR-54, 2026-10-20)

A button on a plan's tolerances page raises an escalation for every red dimension that has none. One browser test with an axe audit; Welsh strings machine-written, unreviewed.

### Added — escalations (FR-54, 2026-10-20)

`/plans/[pid]/escalations` raises an escalation (title, why, which tolerance, level, who it goes to, the person it is for, an answer-by date) and works the ones raised: acknowledge, take it up a level (a reason of ten characters is required), resolve (an outcome and a written response) or withdraw, each with its history. `/escalations` lists every escalation on the plans you can read, with a filter for those still open and for the overdue. A red tolerance with no escalation says so and links to a pre-filled form. Each state is a word and a shape; overdue is said in words. Tests: 3 unit groups, 3 e2e (one with an axe audit of each page). Welsh strings are machine-written, unreviewed. Not done: it does not suggest the level or the body from the governance path (the service fills those in when left blank); no notification.

### Added — tolerances with red / amber / green (FR-53, 2026-10-20)

`/tolerances` lists every plan you can read that has a tolerance, worst first, with its overall colour and the colour of time, cost, risk and resources; `/plans/[pid]/tolerances` shows each dimension's limit (set on the plan or inherited), what was measured, how, and the colour, and lets you set or remove the plan's own limit (cost is typed in percent, stored in basis points). A colour is always a word and a shape as well; "not measurable" (a limit that could not be measured) and "no limit set" are their own states and never green. Linked from the navigation and from each plan. Tests: 4 unit groups, 2 e2e with axe. Welsh strings are machine-written, unreviewed. Not done: a tolerance cannot be set from the board; the how-it-is-measured sentences come from the service in English only; nothing here raises an escalation when a dimension is red.

### Added — approval processes page (PL-2, 2026-10-20)

`/approval-processes` (the path `/processes` is the plan-kind collection): the defined processes, a form to define one (up to 20 approve, to-do and notify steps, checked in words before it is sent), a form to start a run on a plan, task or other subject by its id, and your runs with each step's state and the log, with the buttons for marking your to-do step done, cancelling, and checking an approval again. The service decides who may do what; a refusal is shown as a message. Tests: 3 unit groups, 2 e2e (one with axe). Welsh strings are machine-written, unreviewed. Not done: editing or deleting a definition, choosing a subject from a list, and showing which approval request a waiting step is blocked on.

### Added — drill-down from a role to its tasks (PJ-12, 2026-10-20)

On `/resources/rbs`, a role whose people you may see has a button that opens the open tasks of those people, each linked to its task page, with a count of tasks in plans you cannot read and a note if the list was cut off. Tests: 1 unit, 1 e2e with axe. Welsh strings are machine-written, unreviewed. Not done: skills and the unclassified row have no drill-down; there is no per-person button.

### Added — reorder siblings in the work breakdown (PJ-12, 2026-10-20)

Each task in `/plans/{pid}/wbs` has move-up and move-down buttons (disabled at the edge; none for a "Restricted item"). A move sends the full sibling order to `PUT /api/plans/{pid}/task-order` and reloads, so the codes follow the service's order; a refusal (409, someone else changed the siblings) is shown as a message. Siblings sort by `sibling_position`, then by age. Tests: 3 unit (`siblingMove`, order), 1 e2e with axe. Welsh strings are machine-written, unreviewed. Not done: buttons only, no drag and drop; moving a task to another parent is still the task's own edit; the buttons do not repeat for a hidden sibling, which makes the service refuse (409) rather than reorder blind.

### Added — outcomes and de-escalation in the director pack page (EX-10, 2026-10-11)

A section with the sponsor's escalation level, the run of met quarters against the rule, and each quarter's state with the reason when it is missing. English and Welsh.

### Added — cutover decisions in the director pack page (EX-6, 2026-10-11)

A section with the cutovers decided in the period and counts of go, no-go and delay for safety. English and Welsh.

### Added — triage and thresholds in the director pack page (EX-7, 2026-10-11)

A section with each programme's latest triage, the period's decisions and the overrides in force. English and Welsh.

### Added — key people in the director pack page (EX-11, 2026-10-11)

A section with the counts of single points of failure and a table of the contingent share per skill pool. English and Welsh.

### Added — watermelon measures in the director pack page (EX-9, 2026-10-11)

A table of the four measures with a word and a shape for each, or why one is not measured. English and Welsh.

### Added — register completeness in the director pack page (EX-1, 2026-10-11)

The data-quality section shows how many programmes have a complete register and a table of the incomplete ones with each missing field named. English and Welsh.

### Added — external asks in the director pack page (EX-13, 2026-10-11)

A section listing the asks raised in the period and what each displaces, or that none is named yet. English and Welsh.

### Added — burn-up and flow for product programmes in the pack page (EX-14, 2026-10-11)

The earned-value section shows a table of tasks created, finished and open, throughput and the weekly finished counts for each product programme. English and Welsh.

### Added — the delivery model in the director pack page (EX-2, 2026-10-11)

The portfolio map table shows each programme's delivery model, owner and whether the organization delivers it. English and Welsh.

### Added — milestone sign-off in the director pack page (EX-4, 2026-10-11)

A section for milestones that need partner sign-off: delivered, met and the gap, each state a word and a shape as well as a tone. English and Welsh.

### Added — the critical chain, buffers and the drum (CC-6, 2026-10-11)

`/plans/[pid]/critical-chain` (the chain and its buffers as labelled bars with tables, beside the critical path), `/plans/[pid]/buffers` (a fever chart per buffer, an alert naming a red chain, recovery actions, snapshots) and `/pipeline` (the drum and the proposed staggered starts). A zone is a word and a shape (circle, diamond, triangle) as well as a colour; every chart has a table that gives the same figures. Axe passes in `en-001`, `cy-001` and `zh-cn`.

### Added — the director pack pages (DP-11, 2026-10-11)

`/director-packs` and `/director-packs/[pid]`: every section of an issued pack in English and Welsh (other locales show English words), readings as a word and a symbol as well as a colour, money in the reader's own format with its currency, a link to the service's English PDF. Axe passes in `en-001`, `cy-001` and `zh-cn`.

### Added — the API client sends an Idempotency-Key on every POST (2026-10-11)

A fresh key per call, reused while an identical POST (same path and body) is still in flight, so a double click is one request to the service. A caller can pass its own `idempotencyKey` to reuse across a retry, or `false` for none; a caller's own `Idempotency-Key` header wins. The proxy already forwards request headers. **Be clear about what it buys today:** the service replays on this key only for bulk imports; elsewhere it ignores it, so a double submit of another POST is still two writes at the service. The key is what makes server-side replay possible; the service side is not built for other routes.

### Added — the change requests page (IR-4, 2026-10-10)

`/change-requests` lists change requests across plans with a status summary and filters, in English and Welsh (draft). Read-only: drafting and deciding are through the API.

### Added — the handling mark banner (RG-7, 2026-10-10)

A plan page shows its effective handling mark as words in a bordered bar (English and Welsh draft) when the deployment has a scheme; nothing otherwise, and nothing when the lookup fails.

### Added — a shared session store (RG-12, 2026-10-10)

`OIDC_SESSION_STORE=redis` with `REDIS_URL` keeps sign-in sessions and login transactions in Redis, so any front-end replica serves any request and a restart signs nobody out. Dependency-free RESP client; atomic single-use login states; idle timeout and refreshed tokens shared; Redis down means signed out. The default stays in-process.

### Added — idle session timeout (RG-2, 2026-10-10)

`OIDC_IDLE_MINUTES` (default 30; `0` off) ends an OpenID Connect session after that long without a request; a page request afterwards returns to the sign-in page with a sentence saying why.

### Added — the issues register page (IR-2, 2026-10-10)

`/issues` lists the issues across plans with severity, status, owner, age in calendar days and an overdue flag, and filters by status, severity, open-only and minimum age. All text is in the catalogue with Welsh (draft); codes show as words through `enumLabel()`. The page lists and filters; raising and editing issues from the page is not built.

### Added — every page in Welsh (HD-13, 2026-10-10)

All text that a page or a component prints now comes from a catalogue: 2,327 keys in `src/lib/i18n-pages.ts` (English) and `src/lib/i18n-pages.cy.ts` (Welsh, typed as a complete record, so a missing Welsh string fails the type check). Page keys use plain `{name}` interpolation, not message-format syntax, so a value prints exactly as before; a count that changes the wording is two keys (`…_one`, `…_other`). Code values the service sends (task status, plan kind, proposal status, score band) are shown through `enumLabel()` (`src/lib/enum-labels.ts`), and the common API error codes through `localizeApiMessage()` in the client. New `src/routes/+error.svelte` replaces SvelteKit's English-only error page. Guards: `tests/unit/catalogue-coverage.test.ts` (no literal English in templates; Welsh complete, placeholders kept, not a copy of the English) and `tests/e2e/welsh.spec.ts` (every route rendered in English and Welsh; a line identical in both fails). **The Welsh is a draft: it has not been reviewed by a professional translator**; see `governance/welsh-translation-review.md`. Other locales fall back to English for the new page text.

### Added — security headers and a strict Content Security Policy (HD-4, 2026-10-09)

Every response carries `X-Content-Type-Options`, `X-Frame-Options`, `Referrer-Policy`, `Permissions-Policy`, `Cross-Origin-Opener-Policy`, `Cross-Origin-Resource-Policy` and (over HTTPS only) `Strict-Transport-Security` (`src/lib/security-headers.ts`, applied in `hooks.server.ts`). `kit.csp` in `vite.config.ts` sets `script-src 'self'` with SvelteKit nonces and hashes and no `'unsafe-inline'` for scripts or `<style>` elements; inline style *attributes* are allowed because the SVAR widgets set computed `style="…"`. SVAR's icon font is now self-hosted under `static/svar/` and its themes are mounted with `fonts={false}`, so no third-party stylesheet loads. `tests/e2e/security-headers.spec.ts` fails on any CSP violation across representative routes in three locales; the e2e `settle()` helper uses a constructed stylesheet because an injected `<style>` tag is now (rightly) blocked.

### Changed — Oxford spelling and explicit day units (NFR-10, NFR-11, 2026-10-09)

English text and identifiers use Oxford (`-ize`) spelling (`normalizeLocale`, the `/prioritization` page); durations in days say "calendar days" or "business days" (the compact `2.3d` forms are spelled out). The package licence matches the Rust crates (`MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-NC-SA-4.0`).

### Removed — two-letter locale forwarding

`/en/…`, `/cy/…`, `/de/…` and the other bare two-letter prefixes no longer redirect (301) to `/en-001/…`, `/cy-001/…`, `/de-001/…`. A two-letter code is not a locale: such a path is an ordinary bare path (it gains the reader's own locale prefix and then finds no page). Only the full `<language>-<region>` codes are URL prefixes (spec NFR-4a). The earlier "Added — localized routes" entry below describes the old behaviour.

### Added — display preferences and an accessibility audit (LT-12)

`/display`: **simple view** (advanced destinations behind "More"; nothing removed; on by default for the worker role, an opt-in otherwise) and a **dyslexia-friendly font** (OpenDyslexic). Kept on the device and, signed in, on the account. Reduced motion is honoured everywhere. An axe audit now covers every route, and fixed: muted and danger text contrast, and the SVAR grid's invalid `aria-rowindex`.

### Added — forms for the Monte Carlo inputs

On the governance page: a risk's simulation inputs (one probability, the task it delays, the cost it adds) and a budget line's low / high range. On the critical-path page: a task's optimistic / pessimistic range. Mistakes are refused in words before anything is sent. Fixed: the Escalate button's text contrast, and two input-handling bugs found by the browser tests.

### Added — cost-risk and joint-risk pages

`/plans/{pid}/cost-risk`, `/cost-risk` (portfolio) and `/plans/{pid}/joint-risk`: histograms with labelled P50 / P80 / P90 and budget lines and a table twin, the joint confidence beside both marginals with a quadrant table and scatter, and every assumption stated.

### Added — scheduling views (SC-11) and a browser accessibility audit

`/plans/{pid}/schedule-health`, `/plans/{pid}/leveling` (proposal, then an explicit confirmed apply), `/resources` (role heatmap with a table twin) and `/plans/{pid}/schedule-risk` (histogram with P50 / P80 / P90 and a table twin). `tests/e2e/scheduling.spec.ts` runs axe over them and the milestone, KPI and OKR pages. Fixed two defects it found: links in running text are now underlined, and muted text meets the 4.5:1 contrast minimum.

### Added — milestones page

`/milestones`: every milestone with status, forecast from the schedule, slip and how it was achieved; complete, reopen, reschedule with a reason, link tasks, and see the slip history.

### Added — KPI and OKR pages

`/okrs` and `/kpis`: create, check in or read, edit and delete; derived scores and statuses, with "Not measured" and "No data yet" as their own states, and status as a word and shape rather than colour alone.

### Added — float on My work (SC-10)

Each task on `/me` says "On the critical path", "N business days of float", or, for negative float, "This is already late for the plan"; a task with no schedule data shows nothing. Plain text, not colour alone.

### Added — localized routes and Sveltia I18n

Every page is served under a locale prefix: `/en-001/plans`, `/cy-001/plans` (also `ar-001`, `de-001`, `de-de`, `es-001`, `fr-001`, `hi-001`, `zh-001`, `zh-cn`; `de-001` and `zh-001` start as copies of `de-de` and `zh-cn`). A bare two-letter alias redirects (301) to its locale — `/en/…` to `/en-001/…`, `/cy/…` to `/cy-001/…`, and `de`, `zh` to `de-001`, `zh-001`. A bare, unprefixed URL (a bookmark, the magic-link email) redirects (302) — on the server, and in the root layout's `load` for client-side navigations — to the locale in the `locale` cookie, else `Accept-Language`, else `en-001`. The routes themselves did not move: the universal `reroute` hook strips the prefix. The API, `/_app`, `/assets` and static files are never prefixed. Messages are now formatted by Sveltia I18n (`@sveltia/i18n`, MessageFormat 2) behind the same `t(key)`, which also takes `{name}` values; `localeHref(path)` prefixes every in-app link, and the language picker navigates to the same page under the chosen prefix. `<html lang>` and `dir` are set by the server per request.

### Added — EVM analytics (SC-5)

On the earned-value page: EAC variants each named by formula with a stated recommendation, ETC, VAC, TCPI and traffic lights, an S-curve (earned value and cost only where recorded), and a per-currency roll-up beneath a plan.

### Added — earned value (SC-4)

`/plans/[pid]/earned-value`: planned value, earned value and actual cost per currency, schedule and cost performance and earned-schedule SPI(t) in plain sentences; how percent complete is counted is stated, and a manual percent is always flagged.

### Added — RACI matrix

`/plans/[pid]/raci`: tasks down, people across, R/A/C/I toggles per cell, one Accountable per task, rows with gaps named in words, load by person, and a spreadsheet export.

### Added — schedule baselines and variance (SC-3)

Take a numbered, append-only baseline on the critical-path page; the Gantt shows an outline where each task was baselined; a variance table separates slipped, pulled in, added and removed in business days.

### Added — availability and proposed bookings (PJ-3, PJ-4)

`/capacity` draws firm load against capacity in force with the proposed bookings as a separate hatched series and a strip of over-capacity days; `/me/calendar` edits availability ranges; allocations can be proposed and committed (with a confirm when it would overload).

### Added — critical path and calendars (SC-1, SC-2, PJ-12)

`/plans/[pid]/critical-path` (Gantt with float tails, precedence network diagram, table, and a schedule editor that reports what moved), `/plans/[pid]/calendar` and `/me/calendar` (weekly pattern, holidays, absences, with symbols as well as colour). Pure helpers in `src/lib/cpm-view.ts`.

### Added — accessible Gantt and Kanban tables (Lily headless)

`/gantt` and `/plans/[pid]/board` gain an "Accessible table" view built on `GanttTable*` / `KanbanTable*` from `@lilydesignsystem/svelte-headless`, with pure helpers in `src/lib/lily-grids.ts`: named cells, arrow / Home / End navigation, a labelled Move control per card, undated and unknown-status items listed rather than hidden.

### Added — role-tailored navigation and landing page (T-28f)

The nav and `/`'s landing route now respond to a deployment-declared
`view` ABAC attribute (e.g. `view=executive` reorders the nav and
lands `/` on `/executive`), read via a new `currentUser()` BFF call to
the auth service's `GET /api/auth/me` — which itself needed a small
upstream fix (`authentication-service-with-loco`'s `CurrentResponse`
carried no `attrs` field at all; see that crate's own `CHANGELOG.md`).
Presentation only: authorization stays with the service's ABAC, and
every route stays reachable by direct URL regardless of `view`.
Absent/unmatched `view` ⇒ today's nav, unchanged. New pure module
`src/lib/nav.ts`. See `spec/index.md` §13 T-28f.

### Added — phone-viewport responsive audit (T-28k)

A new `mobile` Playwright project (390×844) runs `tests/e2e/mobile.spec.ts`
across all 35 real routes, asserting no horizontal body scroll and a
visible primary heading per route. Found and fixed four real overflow
sources: the SVAR `FilterBar` on `/plans` (fixed-width internal
input, plus hiding it alongside the grid under the mobile breakpoint
— filtering a plain name list has little value), an `<input
size="40">` on `/ideas` (removed), and a bare `<table>` on `/reviews`.
`/scenarios` also overflowed but needed no route-local edit: the
global `input { max-width: 100% }` rule added to `src/app.css` covers
it without touching its own `size="50"`/`size="12"`/`size="4"`
attributes. `/plans`'s `Grid` and `/gantt`'s `Gantt` now degrade to a
plain, read-only `<ul>` under a 600px breakpoint (CSS-only, no JS
viewport detection); `src/app.css` also gained global `table` overflow
containment covering every other route with the same shape of bug.
Fixed a real regression this surfaced in `tests/e2e/smoke.spec.ts`
(the mobile-list fallback duplicated the seeded plan's name in the
DOM, making an existing `getByText` assertion ambiguous — rescoped to
the grid cell). See `spec/index.md` §13 T-28k.

### Added — operator onboarding guide (T-28p)

`/onboarding` — a role-by-role "first hour" walkthrough (executive,
PMO, resource manager), each step naming the real page it lands on.
Pure static content (`src/lib/onboarding.ts`), no API call, so nothing
on the page can fail to load. Deliberately makes no
time-to-productivity claim — nobody has measured how long a first
hour with the guide actually takes.

`tests/unit/onboarding.test.ts` (new) walks every step and asserts,
via `fs.existsSync`, that its named route resolves to a real
`+page.svelte` — the guide cannot drift from the route tree
undetected. See `spec/index.md` §13 T-28p and the service crate's own
`spec/13-tasks.md` T-28p, where this gap was first identified.

### Changed — PickerBar now uses Lily's default themes and text sizes, not app-specific lists

Removed the hand-maintained `THEMES`/`THEME_LABELS` (39 slugs — a subset
of Lily's own 45, missing `adobe-spectrum`, `mozilla-protocol`, and the
UK/US government themes) and `SIZES`/`SIZE_LABELS` (a custom 4-step
`small`/`medium`/`large`/`x-large` scale) arrays from `+layout.svelte`.
`PickerBar` now gets no `themes`/`sizes` prop at all, so it uses its own
`DEFAULT_THEMES` (45, alphabetical, UK/US government themes grouped at
the end) and `DEFAULT_SIZES` (the 7-step `largest`…`smallest` scale)
directly — a superset of what was offered before, not a behavioural
narrowing.

`src/app.css`'s `[data-text-size]` rules rewritten for the new 7-step
scale (was 3 rules for `small`/`large`/`x-large`; the custom scale's
`medium` default is now Lily's `normal`, still unscaled).

### Changed — chrome consolidated onto Lily `PickerBar`; locale picker restored

The top-bar chrome (theme, text-size, share pickers) previously wired
`ThemePicker`/`TextSizePicker`/`SharePicker` individually in
`+layout.svelte`. Replaced with the single Lily
`lily-design-system-svelte-picker-bar` component, which composes all
four pickers — theme, locale, text-size, share — as one row.

This restores a locale picker to the chrome, since `PickerBar` bundles
all four unconditionally with no way to omit one. Wired with
`applyDir={false}` and `onChange={(code) => i18n.set(code)}`, since
this app's own `i18n.svelte.ts` store already reflects `lang`/`dir`
onto `<html>`; the `<html lang>` effect now hyphenates the locale
(`i18n.locale.replace("_", "-")`) to stay valid BCP47, agreeing with
what `LocalePicker` itself writes via its own `bcp47LocaleTag`.

`SHARE_TARGETS` gained an `email` (`mailto:`) target and now orders
Email / LinkedIn / Reddit / Bluesky / Mastodon; the Mastodon target
now points at `mastodonshare.com` instead of `mastodon.social/share`
(a generic sharer rather than one specific instance).

New dependencies: `lily-design-system-svelte-locale-picker`,
`lily-design-system-svelte-picker-bar` (both `file:` deps on the
sibling Lily checkout, same pattern as the existing four).

Also added `en_US` ("English (United States)") to
`src/lib/i18n.svelte.ts`'s `LOCALES`/`LOCALE_LABELS`/`STRINGS` (a
verbatim duplicate of `en`'s copy) and taught `normalizeLocale` to
match a region variant like `en_US`/`en-US` exactly before falling
back to stripping to its primary subtag (previously `en_US` would have
silently collapsed to `en`, since only the primary subtag was ever
checked).

### Fixed — `/verify` crashed with a raw 500 when the authentication service was unreachable (FE-5)

`src/routes/verify/+page.server.ts` called `await verifyMagicLink(fetch,
token)` with no `try`/`catch`. A network-level failure (the
authentication service unreachable, timed out, connection reset) makes
`fetch` throw rather than resolve — uncaught, that propagated out of
`load` and SvelteKit rendered its generic 500 error page instead of
this route's own friendly UI. The same bug class was found and fixed
first in `place-front-end-with-svelte` (T-26) and
`thing-front-end-with-svelte` (T-23); ported here: a `try`/`catch`
around the call, a new `"serviceUnavailable"` error variant, and its
message in `+page.svelte`. New `tests/unit/verify.test.ts` unit-tests
the `load` function directly (missing token / service unavailable /
invalid token), verified to fail with the `try`/`catch` reverted and
pass with it restored. See spec §13 FE-5.

### Fixed — the delivery calendar never showed a milestone event

`@svar-ui/calendar-store` requires an all-day event's `end` to be
strictly after `start`, but `/calendar`'s `+page.svelte` passed
`end: day` — the same `Date` object as `start` — so the SVAR Calendar
widget silently dropped every milestone it was ever asked to show. The
existing e2e test never caught this because it asserted only the
fallback `<ul>` list, a separate render path from the calendar widget
itself. The identical bug was already found and fixed in
worker-front-end's and person-front-end's `/expiry` calendars. Fixed
by computing the following calendar day as `end`; the test now also
asserts the widget itself renders the event, with the stubbed
milestone's due date computed relative to the actual test-run date so
it stays inside the widget's default "today's month" view.

### Added — the time-based-analysis view (TBA-8)

`/plans/{pid}/flow`, linked from the plan detail page: the delivery
board read through the lens of time rather than of activity.

- **The service level expectation first.** "85% of items finish within
  11 calendar days", with the sample size beside it — the number a team can
  actually quote. Below the service's minimum sample it renders the
  refusal, not a figure computed from noise.
- **Aging work in progress** next, because it is the only thing on the
  page whose outcome can still be changed. Items past the expectation
  are flagged; cycle time, throughput and yield are all history.
- **A cumulative flow diagram** (`src/lib/components/CumulativeFlow.svelte`):
  an inline SVG stacked area chart, no charting dependency. Bands stack
  with `done` at the bottom, so the vertical gap above it is work in
  progress and the horizontal gap is roughly the cycle time — Little's
  Law read off the picture.
- **Constraints, flow rates and distributions** below, with cycle time
  always shown beside lead time.

Three things worth keeping:

1. **A low flow efficiency is captioned as normal.** 5–15% is typical
   for knowledge work, so a bare "7.1%" invites the wrong reaction. The
   tile says which band the figure sits in — and calls a suspiciously
   *high* one out as a stale board rather than as excellence.
2. **A null ratio renders as an em-dash, never as 0%.** An item that
   never started has no flow efficiency; "0%" would read as
   catastrophically inefficient rather than as not-applicable. Pinned by
   a unit test.
3. **The chart carries a table view.** Three of the five palette slots
   sit below 3:1 against the light surface, so the numbers must be
   reachable without reading colour — the palette's relief rule, pinned
   by an e2e test rather than left as intent.

The palette is the validated categorical set, assigned to bands in a
fixed order and never recycled when a band goes empty. It was run
through the validator in both modes before use (worst adjacent CVD ΔE
9.1 light / 8.4 dark). The figure paints its own surface **and its own
ink**: the first dark-mode render lost the legend entirely, because a
container that sets a background while inheriting the host page's text
colour is only legible while the two themes agree.

Nothing in the view is per-person. Assignees appear on an aging item so
a reader knows who to ask, never as a ranked comparison.

### Added — wire `/plans` itself to `listPage()` (2026-08-05)

The sibling gap the entry directly below flagged and left open:
`PlanRepository.listPage()` existed (and was tested at the repository
level) but `src/routes/plans/+page.svelte` still called the unpaginated
`list()`. Now it calls `listPage()` and shows the same `shown / total`
count as `/organizations`, `/automations`, and `/reviews`.

- **`src/routes/plans/+page.svelte`** — `onMount` calls `repo.listPage()`
  instead of `repo.list()`; a `.count` paragraph shows `shown / total`
  (hidden when the list is empty), reusing the exact style/markup
  pattern from the organization front-end's `/organizations` list route.
- No `?parent=` roll-up wiring added — the list route never took a
  parent scope before this change either.
- 3 new `tests/unit/plans.test.ts` cases (65 → 68 vitest total) pinning
  `listPage()`'s URL, header parsing, and the header-absent fallback.
  No new Playwright coverage needed: the existing `list page renders the
  seeded plan` smoke test already exercises the now-paginated path.
- `svelte-check` 0/0; `pnpm run build` green; 23/23 Playwright pass.

### Added — pagination on the automation + review capability views (repo tasks.md PG-1, 2026-08-05)

The service's `automations`, `automations/runs`, `scheduled-actions`,
and `reviews` list endpoints gained real `?limit=&offset=` pagination
(`X-Total-Count`/`X-Limit`/`X-Offset`), closing the last PG-1 sub-bullet
left open on 2026-08-01. This wires the two consuming routes to it.

- **`src/lib/api/capabilities.ts`** — `listAutomationsPage`, `runsPage`,
  `listScheduledPage`, `listReviewsPage`, `inboxPage`: thin
  `ApiClient.getPage()` wrappers alongside their existing unpaginated
  siblings, same pattern as `PlanRepository.listPage()` next to `list()`.
- **`/automations`** — the rules table, the deadline queue, and the run
  log each show a `shown / total` count (hidden when the list is empty),
  matching the organization service's front-end `/organizations`
  convention.
- **`/reviews`** — the delegation list gets the same count.
- **Notifications stay unwired.** `inboxPage()` exists for contract
  parity, but no route calls `inbox()`/`inboxPage()` — a documented gap
  since the 2026-07-22 capability-views entry, and building a
  notifications inbox page is new UI scope this task did not take on.
- **No Prev/Next pager was added**, matching the family's headers-plus-
  count convention (`agents/share/restful.md`) — deep paging past the
  default page still works via `?limit=&offset=`, just not from a UI
  control yet.
- 3 new `tests/unit/capabilities.test.ts` cases (62 → 65 vitest total),
  reusing `tests/unit/client.test.ts`'s `getPage` header-stub pattern.
  No new Playwright coverage: `/plans`'s `listPage()` has none either
  (it is not wired into `/plans/+page.svelte`), so there was no
  established e2e depth for this change to match.
- `svelte-check` 0/0; `pnpm run build` green.

### Fixed — doc/code reconciliation + e2e route staleness (2026-08-04, DOC-4 audit)

- **`.env.example`** documented the decommissioned client-held-token
  model's vars (`PUBLIC_API_BASE_URL`, `VITE_AUTH_FRONTEND_URL`, and a
  leftover "Case Service" header comment copy-pasted from the case
  front-end) — zero references in `src/`. Rewritten to the real
  server-side-only vars `PROJECT_PORTFOLIO_MANAGEMENT_API_URL` /
  `AUTH_API_URL` (`src/lib/server/config.ts`), matching README/AGENTS.md
  which already described them correctly for the BFF proxy but not for
  the file operators actually copy.
- **`tests/e2e/smoke.spec.ts` and `tests/e2e/ppm.spec.ts` were
  navigating to `/projects*` routes that have not existed since the
  2026-07-20 `/plans` collection unification**, plus both stubs matched
  request paths without stripping the BFF proxy prefix
  (`/api/proxy/api/...`, from `ad95088e`). Neither `pnpm run check` nor
  `pnpm test` (vitest) nor `pnpm run build` exercises Playwright, so this
  was invisible until `pnpm test:e2e` was actually run — which had
  apparently not happened since the route unification landed. Fixed
  both: route paths (`/projects` → `/plans`, including the task-board
  route), stub match paths, and the proxy-prefix strip. All 23
  Playwright tests now pass (was 21 failing of 23).
- **`spec/index.md`, `AGENTS.md`, `README.md`, `index.md`** described
  several capabilities as built that have no repository method, type, or
  route: a server-round-trip name search, a recent-activity feed, a
  per-plan audit timeline, a per-component match-score breakdown visual,
  and the plan-detail child-plan roll-up. Also corrected: the auth model
  description (this app's own `/signin` + `/verify` BFF pages, not a
  redirect to a central authentication front-end — `signInUrl()` and
  `src/lib/auth.svelte.ts` do not exist), stale `src/` tree entries
  (`src/lib/i18n/` is one file, not a directory; `PlanRepository` does
  not carry `audit`/`recentEvents`/sub-resource methods), and several
  stale test-suite descriptions and counts. See `spec/index.md` §6, §8,
  §9, §11, §13 and `AGENTS.md`'s Status note for the corrected detail.

### Added — record-merge page (2026-08-03)

- **`/plans/merge`** — an operator page for folding a confirmed-duplicate
  plan into a survivor: survivor pid + duplicate pid + optional reason,
  an optional side-by-side preview, a native `confirm()` before the
  destructive call (the duplicate is soft-deleted), and a recent-merge
  history table. Reachable from a new **Merge** entry in the top-bar nav.
- **`PlanRepository.recentMerges()`** — `GET /api/plans/merges/recent`,
  the service's merge history (newest first, service cap 100).
- **`MergeRequest` / `MergeResponse` / `MergeRecordRow`** wire types.
  This service's merge response is `{main_pid, duplicate_pid, main}` —
  there is deliberately **no** `merge_record` wrapper the way the person
  service has one, so the page reads the history row back separately.
- **`src/lib/components/merge-validation.ts`** — the pre-merge guard as a
  pure, unit-testable function returning an i18n key: both pids required,
  and they must differ (the service answers `422` on a self-merge, so
  catching it here saves the round trip and states the reason in the
  operator's own language).
- 24 new i18n keys across all 13 locales.

### Changed

- **`PlanRepository.merge()`** now takes a single `MergeRequest` object
  rather than three positional arguments, so the call site reads as the
  wire body it becomes.

### Added — paged collection reads (2026-08-01)

- **`ApiClient.getPage()`** returns `{ items, total, limit, offset }`,
  reading the service's `X-Total-Count` / `X-Limit` / `X-Offset` headers.
  The plain `get()` throws response headers away, which is fine for one
  record and useless for a collection. A service that predates the
  headers still works: the page length is the fallback.
- **`PlanRepository.listPage()`** wraps it; `list()` is unchanged for callers
  that just want the default page.
- `listPage()` keeps the optional `parent` scope, which the service
  applies to its count as well as its page.


### Added

- 2026-07-22 — **Capability views for collaborative review, workflow
  automation, prioritization, and bird's-eye visibility**, consuming
  the service's new endpoints (service spec §9.4a):
  - `src/lib/api/capabilities.ts` — `CapabilityClient` plus the wire
    types (`Review`, `Consensus`, `Automation`, `AutomationRun`,
    `ScheduledAction`, `Notification`, `SmartScore`, `RankedPlan`,
    `LifecycleFunnel`, `PlanLifecycle`, `AssigneeLoad`). One method per
    endpoint; unset query parameters are omitted rather than sent blank.
  - `/prioritization` — the Smart Score queue with an **Explain**
    toggle showing each component's weight, value, and points, plus the
    per-plan evidence coverage. Unscored plans read as `unscored`, never
    as a low score.
  - `/lifecycle` — the challenge funnel: live and stalled counts for
    every phase (empty phases included) and any items in an
    unrecognized phase.
  - `/reviews` — delegate an item to an internal or external expert,
    accept/decline, submit a verdict, withdraw, and read the consensus
    (which shows outstanding invitations and reports a tie as a tie).
  - `/automations` — configure rules (trigger + action, with the action
    fields switching on the chosen action kind), enable/disable/delete,
    the pending deadline queue with a manual sweep, and the run log
    including skipped and failed runs.
  - Nav entries for the four new pages; 6 vitest cases pinning the
    client's endpoint paths.
  - **Not built:** these four pages are English-first (the 13-locale
    catalogues are not yet extended to them, matching the other PPM
    catalogue views), and there is no dedicated notifications inbox page
    — the inbox endpoint is wired in the client only.

- 2026-07-22 — **Five new `PlanKind` values: `Practice`, `Process`,
  `Purpose`, `Pathway`, `Proposal`** in `src/lib/api/types.ts`, so the
  `PlanForm` kind `<select>` (driven by `ALL_KINDS`) offers them. The
  legacy `COLLECTIONS` segments gain `practices` / `processes` /
  `purposes` / `pathways` for the proposal / idea / report kind-target
  selects; `proposals` is deliberately **not** added there, because that
  segment already names the separate proposals catalogue route.

### Changed — unify the four collections into one recursive `/api/plans` collection + rename to `plan` (2026-07-20)

- **One recursive collection.** The four PPM REST collections
  (portfolios / projects / products / programs) are unified into a single
  recursive `/api/plans` collection: every record is a **plan** under
  `/api/plans`, and matching runs across the whole collection rather than
  being gated by kind.
- **Entity renamed `work item` → `plan`.** `src/lib/api/types.ts` renames
  `WorkItem` → `Plan` (and `WorkItemKind` → `PlanKind`, `WorkItemEvent` →
  `PlanEvent`, `WorkItemIdentifier` → `PlanIdentifier`, `WorkItemRef` →
  `PlanRef`); `kind` is now **optional** (a descriptive label —
  Portfolio / Project / Product / Program — not a collection selector);
  `portfolio_ref` → `parent_ref` (any plan may contain any other).
- **Routes.** The dynamic `[collection]` route directory is collapsed to a
  static `plans/` directory (`/plans`, `/plans/new`, `/plans/[pid]`,
  `/plans/[pid]/{edit,board,schedule,governance}`). The nav's collection
  switcher is gone — there is a single **Plans** destination.
- **API client.** `src/lib/api/work-items.ts` → `src/lib/api/plans.ts`
  exporting `PlanRepository` (no longer collection-bound; all paths under
  `/api/plans`, with the `?parent=` child roll-up and
  `/api/plans/{pid}/schedule`).
- **Form.** `WorkItemForm.svelte` → `PlanForm.svelte`; `kind` is now an
  optional `<select>` (a plan may have no kind); `parent_ref` is an
  optional plan picker for any plan.
- **Tests.** `tests/unit/work-items.test.ts` → `tests/unit/plans.test.ts`
  and `tests/unit/work-item-form.test.ts` →
  `tests/unit/plan-form.test.ts`. `svelte-check` is 0 errors / 0 warnings
  and the vitest suite (45 tests) is green.

### Added — engineering moderate views (2026-07-20)

- Board gains story-point input (+pt on cards), the per-sprint
  retro/feedback notes panel with convert-to-task, and the velocity
  table (team-local note shown). `/engineering` gains the DevOps
  metrics tiles (derivation shown; unresolved incidents counted, never
  timed) and the release register. Six typed client methods + pins;
  e2e stubs + assertions.

### Added — engineering-team views (2026-07-20)

- `/{collection}/{pid}/board` — the per-item task Kanban (drag = the
  PATCH move; the service owns the flow stamps) with sprint
  create/select, the honest burndown table (server derivation shown),
  and the standup digest; linked from the item detail page.
- `/calendar` — the estate milestone calendar (SVAR Calendar) with
  kind filter; `/engineering` — blocked-work aging + MoSCoW scope +
  delivery links. Nav + keys ×13 locales; eleven typed client methods
  (ApiClient gains `patch`); path pins; three stubbed Playwright specs.

### Added — oversight areas (2026-07-20)

- `/board`, `/auditor`, `/compliance`, `/risk`, `/security`,
  `/regulator` pages over the thirteen oversight endpoints (board pack
  + investments + take-snapshot trends; findings + filterable trail +
  evidence-pack CSV; registers; heatmap matrix with honest no-appetite
  note; coarse regulator extract). Nav + `ppm.nav.*` keys ×13 locales;
  twelve typed client methods with path pins; six stubbed Playwright
  specs.

### Added — executive moderate fits (2026-07-19)

- `/executive` gains the strategic-alignment section (coverage per
  collection, unaligned spend, largest unaligned items); `/technology`
  gains the technical-debt register and delivery-flow metrics;
  `/scenarios` gains a side-by-side compare panel (pick two, see
  per-currency deltas and feasibility). Client gains four typed
  methods with vitest path pins; e2e stubs + three extended specs.

### Added — executive areas (2026-07-19)

- `/executive`, `/financials`, `/technology` — CEO / CFO / CTO views
  over the service's new insight endpoints. All numbers are
  server-derived (RAG, variance, realization ratios, radar rings); the
  client formats with `money()` and displays the server's derivation /
  no-FX notes verbatim. Nav + `ppm.nav.*` keys in all 13 locales;
  client gains seven typed methods with vitest path pins; three
  stubbed Playwright specs.

### Added

- 2026-07-19 — SVAR strong fit: new **/gantt** route (nav-linked): the selected portfolio's
  schedule (PPM-6) in the SVAR Gantt — dated items as task bars,
  dependency edges as links, the critical path tinted, undated items
  listed honestly below rather than invented onto the timeline.
  Read-only in v1. One new i18n key (`ppm.nav.gantt`) x 13.

- 2026-07-19 — SVAR component seams: **@svar-ui/svelte-calendar**,
  **@svar-ui/svelte-kanban**, **@svar-ui/svelte-gantt**, and
  **@svar-ui/svelte-filemanager** are installed (no routes yet —
  candidate features are catalogued per project; see the roadmap).

- 2026-07-19 — SVAR DataGrid + Filter: the `/[collection]` index routes (**/portfolios, /projects,
  /products, /programs**) now render the SVAR DataGrid with a
  FilterBar above it (client-side name filtering over the loaded
  refs); row selection opens the work-item detail route.

- 2026-07-19 — Lily Design System: the hand-rolled locale `<select>` is replaced by the Lily
  **LocaleSelect** (wired to the i18n store; `applyDir` off), and
  the **Lily headless** component library is now a dependency
  alongside the existing ThemeSelect.

- 2026-07-18 — **13-locale i18n for the PPM views** (closing the
  English-first follow-up from the catalogue-views round): 98 new
  `ppm.*` keys — nav entries, view titles, table headers, buttons,
  chips, and empty-state lines for the dashboard, intake board,
  ideas, scenarios, objectives, capacity, reports, the governance
  panel, and the schedule view — translated across all 13 locales
  (en, cy, es, fr, de, ar, ru, hi, zh, bn, pt, id, ur) and wired
  through `t()`. The full-coverage parity test enforces every locale
  covers every key; new spot-checks pin PPM strings in zh/ar/hi/ur.
  Wire tokens (statuses, gate ids, currency codes, URN placeholders)
  stay verbatim by design, matching the untranslated collection
  segments in the nav.


### Added

- 2026-07-18 — **PPM catalogue views** (over service Phases A–C,
  PPM-1..12; English-first — extending the 13-locale catalogues to
  these strings is a follow-up). New `PpmClient`
  (`src/lib/api/ppm.ts`, the single source of PPM endpoint paths) and
  routes: `/dashboard` (site tiles + per-collection RAG/stage
  rollups), `/proposals` (intake board: pipeline actions,
  matcher-backed duplicate hits, promote-to-work-item), `/ideas`
  (capture/vote/convert), `/scenarios` (create/evaluate/commit with
  violation chips), `/objectives` (registry + alignment rollups),
  `/capacity` (per-person load meters, over-allocation flags),
  `/reports` (definitions, JSON preview runs, CSV download), the
  per-item **governance panel**
  (`/[collection]/[pid]/governance`: summary strip, gate journey +
  next-gate review form, risks + escalate, budget lines +
  record-actual, benefits + realize + ROI, OKR mappings, milestones,
  allocations), and the portfolio **schedule view**
  (`/portfolios/[pid]/schedule`: CSS Gantt bars, critical-path
  badges, finish-start violation banners). Nav + detail-page links.
  Tests: PpmClient path-mapping + `money` vitest suite; 3 Playwright
  PPM specs over a stubbed API. Verified live end-to-end through the
  BFF proxy against the running service.

### Fixed

- 2026-07-18 — The Playwright smoke suite was a stale copy of the
  case front-end's (asserting "Cases" headings, stubbing `title`
  instead of the work-item `name`, using the case app's detail
  routes) and had never passed against this app; rewritten against
  the real contract — all 8 e2e specs green.

### Changed

- 2026-07-18 — **Subproject renamed**: `portfolio` →
  `project-portfolio-management` (directory, crate/package name, lib
  ident, env-var prefix `PORTFOLIO_*` → `PROJECT_PORTFOLIO_MANAGEMENT_*`,
  database names). The **domain language is unchanged**: the work-item
  kinds (portfolio / project / product / program), the `work_items`
  table, the API routes, and the matcher's `WorkItem` type keep their
  names — the rename repositions the *subproject* as a project
  portfolio management (PPM) product; see the feature roadmap in
  `../spec/15-roadmap.md`.


### Changed

- **De-versioned API URLs.** Dropped the `/api/v1` segment from the work-item client and tests (now `/api/{collection}/…`); the BFF proxy negotiates the API version via the `Accepts-version: 1.0` request header instead (see `agents/share/api-versioning.md`).

### Fixed

- Prettier formatting drift across `src/` (left behind by recent
  BFF/auth-era edits) broke the `pnpm lint` (`prettier --check src`)
  gate. Reformatted with `pnpm format`; no behavioural change —
  `svelte-check` and the vitest suite are unchanged and green.

## [0.1.0] — 2026-06-18

### Added

- **Inaugural spec + docs (spec-only).** First deliverable for
  `project-portfolio-management-ui-with-svelte`: the living `spec/index.md` (§1–§18)
  and the doc-set (`README.md`, `CLAUDE.md`, `AGENTS.md`, `CHANGELOG.md`,
  `index.md`). No `src/` yet — code is tracked as the spec §13 build
  queue.
  - **Stack decision.** SvelteKit 2 · Svelte 5 runes only
    (`$state` / `$derived` / `$effect` / `$props` / `$bindable`; no
    `export let`, no `$:`) · TypeScript strict (`noUncheckedIndexedAccess`)
    · SPA (`ssr = false`) · SVAR Svelte DataGrid · Lily Design System
    Svelte Headless. Per-project drift accepted — own copy of
    `src/lib/api/{types,client,work-items}.ts` + form primitives; no
    shared package.
  - **Scope.** Consumes the portfolio service REST API under
    `/api/v1/{portfolios,projects,products,programs}/...` — **four
    matchable collections**, one per `WorkItemKind` (Portfolio / Project /
    Product / Program); matching is within a collection only. Identity
    surface per collection: work-item list (SVAR DataGrid), create / edit
    form, detail, name search, duplicate-check with a per-component
    **MatchBreakdown** visual (name, goals, code, owner org, portfolio,
    timeframe, keywords, relationships, tags — `kind` is a hard match
    gate, not a scored component), merge UI, and an audit timeline. A
    Portfolio detail page rolls up its child work items (by
    `portfolio_ref`).
  - **Project-management views.** Kanban task board (Todo / InProgress /
    InReview / Done / Blocked; drag = status change), issues list
    (kind / severity / status), Gantt / timeline view (goal milestones +
    task date ranges), burndown chart (remaining estimate over time), and
    a goals panel. (Posts / comments / members are not part of the v1
    portfolio sub-resource set — roadmap-only.)
  - **Layout shell.** Top navigation bar with a **leftmost hamburger**
    menu (NOT a left sidebar); full-width main content; a collection
    switcher in the chrome. Full theme catalogue via
    `lily-design-system-svelte-theme-select` (selecting a theme restyles
    the whole site). 13-locale i18n (en, cy, es, fr, de, ar, ru, hi, zh,
    bn, pt, id, ur) via `lily-design-system-svelte-locale-select`
    (selecting a locale switches the language; RTL for `ar` / `ur`).
  - **Auth.** Backend-For-Frontend (BFF) + httpOnly cookie session +
    CSRF: **Sign in** runs the central magic-link, which establishes a
    server-side session and sets an httpOnly `__Host-mxi_session` cookie;
    the browser holds **no token** (no `localStorage`, no
    `mxi_access_token`, no URL-fragment handoff). This app's SvelteKit
    server exchanges the session for a short-lived **PASETO v4.public**
    token to call the portfolio service server-side
    (`PROJECT_PORTFOLIO_MANAGEMENT_REQUIRE_AUTH`, off by default — family contract
    `agents/share/jwt-enforcement.md`). RS256/JWKS not used. Source of
    truth: `agents/share/authentication-sessions.md`.
  - **Testing plan.** vitest unit (client, repository per collection, BFF
    auth integration, `signInUrl`, `WorkItemForm`, i18n, and a `+layout`
    render test asserting the hamburger toggles the nav) + Playwright e2e
    smoke.
  - **Out of scope (stated).** No FHIR; no consent UI; no finance /
    budgeting UI; no posts / comments feed; no member / role panel; no
    login screen (SSO delegated).

### Configuration

- `PUBLIC_API_BASE_URL` (default `http://localhost:1241`).
- `VITE_AUTH_FRONTEND_URL` (default `http://localhost:5173`).
