# Changelog

All notable changes to this project are documented in this file. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

> See also: [spec/index.md](./spec/index.md), [../spec/mobile-apps.md](../spec/mobile-apps.md), [README.md](./README.md),
> [AGENTS.md](./AGENTS.md).

## [0.1.0] — Unreleased

### Fixed — "Check address" accepted any site that answered (AU-275, 2027-01-01)

It now says the service is ready only when the answer is a success whose JSON has `"ok": true`. Another successful answer, and a `404`,
say that the address answered but not as the portfolio service. The stub's readiness answer is now the service's. View-model tests (failed
before).

- **Not done:** another site that answers `{"ok": true}` at `/_health/ready` is still accepted. **Save and continue** does not check the
  address. A `401`, `403` or other status is said as an unexpected answer, as before. Not tried against a running service, and VoiceOver
  was not tried. The new English words are machine-written (by an AI model) and no person has reviewed them.

### Fixed — part of a word found nothing, without saying why (AU-277, 2027-01-01)

The service's search matches whole words, and the app searches as the person types, so "harb" said only that no plans match. That message
now adds "Search finds whole words.", and the note on a cut list asks for more words of the name. The stub matched parts of words, which
hid this; it now matches any one whole word of the name. Tests (failed before).

- **Not done:** the search itself is unchanged, so part of a word still finds nothing. The stub searches the name only and does not copy
  the service's query syntax or its limit on a word's length. VoiceOver was not tried. The new English words are machine-written (by an AI
  model) and no person has reviewed them.

### Fixed — two moments at which a move and a failed load meet (AU-193, 2026-12-24)

A refused move is said also when the plan cannot be loaded, as what stops the one may have stopped the other. A move that succeeds after a
refresh has failed no longer brings back the list from before the refresh. A view-model test of the second.

- **Not done:** no test draws the first. A plan is still held in memory after it was left while a move of one of its tasks runs.

### Fixed — a move refused after the plan was left was never said (AG-31, 2026-12-24)

The refusal was kept by the plan's screen and went with it. The app keeps it now (the task's title and the reason), until the plan has
drawn it in front of the person: it is said, and brought into view, when the plan is next opened or a child plan is closed. It goes with the
session. A load no longer forgets the refusal of a task that is gone, as that can be why it was refused. A plan that is left and opened again
while a move runs knows of the move, so the task is not moved twice at once. View-model tests of each, and two flow tests in the simulator.

- **Not done:** a person who does not open the plan again in that session is not told. One that comes in the moment the plan slides away,
  or that is uncovered by a swipe back that is then given up, may count as said. When a move succeeds after the plan was left and opened again, the row shows the old status until the next load, as
  before. VoiceOver was not tried. Nothing tests that a refusal waits while the app is in the background.

### Fixed — a create still running sent the person to a new form (AU-146, 2026-12-23)

While the first try at a create still runs, the service answers a second with `409 idempotency_in_progress`, and the app told the person to look
in the list and use a new form, which could make a second plan. It now says to wait and press **Create plan** again in the same form,
and to look in the list only if the message stays (the service keeps this answer for a day when the first try was lost). The words for
`idempotency_answer_not_kept` are as before. A view-model test (failed before).

- **Not done:** not tried against a running service. The new English words are machine-written (by an AI model) and no person has
  reviewed them.

### Fixed — two spellings of one name shared a key (AU-146, 2026-12-23)

Swift finds a name with a composed letter equal to the same name with a combining accent, and the bytes sent differ, so both went out
under one `Idempotency-Key` and the service refused the second (`422`). The key now belongs to the bytes that are sent. A view-model test
(failed before). Android was not affected: Kotlin compares the characters.

- **Not done:** not tried against a running service.

### Fixed — a load given up could leave a spinner without end (AU-148, 2026-12-23)

When a second load (a pull to refresh) began before the first had ended and was then cancelled, the first one's answer was dropped as out of
date, and the screen said "Loading" with nothing to press. A cancelled load now gives up its place, and the earlier answer is shown. A
request that is cancelled in a load nobody gave up is a failure with **Try again**, not a spinner. View-model tests of the plans and the
plan (failed before); the earlier test that expected the spinner is replaced.

- **Not done:** the overlap was made in unit tests, not by hand on a simulator or a device.

### Fixed — lists cut in silence (AU-150, 2026-12-23)

The plans, a search and the child plans were cut at the service's first page without a word; the task list already said so. Each now says
"Only the first N … are shown" when the service's `Link` header names a next page. Decoding and view-model tests. The differences from
the Android app that stay are in `../spec/mobile-apps.md` with their reasons.

- **Not done:** the next pages are still not fetched. The stub never has more than a page, so no UI test or accessibility audit shows
  the new line.

### Fixed — a cancelled request, and a sign-out that waited (AU-148, 2026-12-23)

Typing on while a search ran cancelled it, and the cancelled request was shown as "the service could not be reached". It is now an
error of its own, `APIError.cancelled`: a load that is cancelled leaves the screen as it was. Signing out kept the plans on the
screen until the identity provider had answered and its page was closed. The plans now go at once, and the page opens over the sign-in
screen. View-model tests (failed before) and a mapping test; the UI tests were run on a simulator (iOS 27.2).

- **Not done:** the end-session page was not opened against a real provider, on a simulator or a device; the stub has none. A move or
  a create that is cancelled still says the service could not be reached, as it may have been made.

### Fixed — a create tried again could make a second plan (AU-146, 2026-12-23)

Each create now sends an `Idempotency-Key`: the same for the same plan sent again from the same form, another for a changed plan or a new
form. The service's `409` about such a key is no longer read as "a plan like this already exists"; it says that an earlier try may have
created the plan. View-model tests (failed before) and a request test.

- **Not done:** not tried against a running service. A form closed and opened again has a new key, so the person must look in the list
  first. The stub does not keep keys.

### Added — custom keyboards are refused (AG-10, MA-8.8, 2026-12-18)

The app delegate refuses the keyboard extension point, so only the system's keyboards can be used in the app. A unit test asks the
delegate, on a simulator; no custom keyboard was installed to see it refused.

### Fixed — from the review of MD-2 and MD-3 (2026-12-11)

A refused managed value says why as the server screen opens; a managed redirect URI alone no longer forgets the
tokens, as on Android; when a managed change of service fails to remove the old tokens, the app still asks for a
sign-in, so they are not sent to the new service. The `KeychainStore.protection` comment no longer claims more than
its test checks. Two tests added. Not fixed: a managed change whose settings cannot be stored asks for a sign-in at
every launch until the store works (rare; the tokens are safe). Xcode UI tests not run.

### Added — server settings from managed app configuration (MD-2, MA-8.3, 2026-12-11)

The app reads `service_url`, `issuer`, `client_id` and `redirect_uri` from `com.apple.configuration.managed` at
launch (`ManagedSettings`; spec S-5). A supplied value is locked on the server screen and is what is saved; a change
of service or sign-in settings forgets the old tokens; a value the app would refuse is not used. `ServerEntry` now
holds the field checks the view model had. Seven unit tests. Not verified: a real management service or managed
device; the Xcode UI tests and accessibility audit were not run; a locked field is drawn disabled and its contrast
was not measured.

### Changed — the storage section says what the app does (MD-3, 2026-12-11)

Spec S-5 and `AGENTS.md` said the server settings are in user defaults; the app has kept them in the Keychain, beside
the tokens and device-only, since the change that moved them. Both now say so. `KeychainStore.protection` names the
attributes every item is written with, and two tests pin them and the stores `AppEnvironment.live()` uses. Not
verified: a device or iCloud backup and restore; the Xcode UI tests were not run for this change.

### Fixed — settings that could not be stored were used anyway (AU-103, 2026-12-11)

- When the device refused to store the server settings, the app went on to sign-in (or to the plans, for "Continue
  without signing in") with settings that were gone at the next launch. It now stays where it is, changes nothing and
  shows an error alert. View-model test with a store that refuses writes.
- **Not done:** the Xcode UI tests, the simulator and the accessibility audit were not run, so the alert has not been
  seen on a screen. A failure to remove the old tokens is still ignored.

### Fixed — "ready" shown for an address never checked (AU-102, 2026-12-11)

- The address check's answer stayed after the address was edited, and an answer arriving after an edit was shown for
  the new address. An edit now takes the answer away and a late answer is dropped. View-model test.
- **Not done:** the Xcode UI tests and the simulator were not run for this.

### Fixed — the main buttons could not be read in dark mode (AU-61, 2026-12-05)

- "Save and continue", "Sign in", "Create plan" and "Try again" had white labels on pale blue, 1.37:1. The label is now
  the theme's base colour. A UI test measures the first three in light and dark (failed before in dark).
- **Not done:** "Try again" is not measured. The two switches on the new-plan form take the same pale tint under a white
  knob in dark mode; they were not measured or changed. The same
  may be true of the selected day in the two date pickers' calendar; not looked at. A disabled button's faint label
  (while saving or signing in) was not looked at either. Only an iPhone 18 Pro simulator, not a device or iPad, and
  not with Increase Contrast. The platform audit still does not report this kind of fault.

### Fixed — a save finishing after Cancel (AU-19, 2026-12-05)

- If the new-plan sheet was cancelled while saving, the late answer could close a form opened since, or open the old
  plan when a later sheet closed. A save that succeeds after the form was left now opens nothing. View-model test
  (failed before). A late "session expired" answer still signs out, as any call does; Android notices it at the next call.
- **Not done:** the screen's two lines that mark the form as left (Cancel, and the sheet disappearing) have no test, and
  were not tried on a simulator or device. The request is not stopped, so the plan may still be created. A sheet swiped
  away is marked as left only once it has gone, so a success arriving while it is closing may still open the plan.

### Fixed — a plan with a partial date could not be opened (AU-18, 2026-12-05)

- A start or target date of `2026`, `2026-12` or other text made the whole plan unreadable. The text is now kept and
  shown as stored; a full date is shown in the device's locale as before. Package decoding tests (failed before). The
  test that expected a plan with an impossible date to be refused now checks a task's due date instead.
- **Not done:** not seen on a device or simulator screen. A task's due date is still read strictly (the service stores
  it as a date). A partial date is shown as stored, not written out in words.

### Fixed — a date picked in a non-Gregorian calendar was sent wrongly (AU-17, 2026-12-05)

- With a Buddhist, Japanese or other calendar set on the device, a new plan's dates were sent in that calendar's
  numbering: a wrong year, and under Persian or Hebrew calendars a wrong month and day too. They are now Gregorian, in
  the picker's time zone. Package tests cover six calendars (the non-Gregorian ones failed before).
- **Not done:** not tried on a device or simulator with the calendar changed. How the app *shows* dates under such a
  calendar was not examined. Plans already saved with wrong dates are not repaired. The accessibility audit currently fails two contrast checks at
  the largest text size (plan screen, sign-in screen) on Xcode 27.2, on views this change does not touch (AU-51; found
  later the same day to be intermittent, on text faded under the navigation bar or off the screen, and not only at that
  size; the "Save and continue" button also reads at 1.37:1 in dark mode, which the audit does not report, AU-61); the
  four flow tests pass.

### Fixed — sign-out during a token refresh

- An old refresh could restore credentials after sign-out or a server change. A late failure could
  also sign out a newer account. Tokens and screen updates now belong to the session that requested them.
  Regression tests suspend refresh, browser and code-exchange responses and check the account after relaunch.
  Real-device and live identity-provider verification remain outstanding.

### Added — the first slice (MA-1 to MA-6, 2026-11-23)

- The iOS and iPadOS app: the server screen with a readiness check, sign-in and sign-out through
  `ASWebAuthenticationSession` (OIDC discovery, authorization code with PKCE S256, `state` check, refresh near expiry,
  RP-initiated logout), **Continue without signing in** for a loopback address, the plans list with search, the plan
  screen (fields, child plans, tasks), moving a task, and the new-plan form.
- `PortfolioKit`, a Swift package with `PortfolioAPI`, `PortfolioAuth`, `PortfolioStub` and `PortfolioUI`; the app project
  `PortfolioMobile.xcodeproj` over it, with an `Info.plist` URL scheme for the redirect and a String Catalog (English).
- Tokens in the Keychain (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`); the server settings in user defaults.
- Every MA-3 row: `401` signs out, `403` shows the service's rule, `404`, `409` on create, `422` on the form (Lily's
  `ErrorSummary` and the field's error, from `errors` when sent, else `detail` split on `"; "`), `422` on a move (the
  service's reason in a `LilyAlert`, the task left as it was), any other answer with its HTTP status, and unreachable with
  **Try again**.
- Tests: 102 Swift Testing tests in the package on macOS (requests, decoding including `{"Custom": …}` and unknown fields,
  each MA-3 row, PKCE with the RFC 7636 appendix B vector, discovery and issuer checks, the redirect, refresh and
  sign-out, the copy catalog, the view models, the user-defaults store), one more Keychain test behind
  `PORTFOLIO_KEYCHAIN_TESTS=1`; and 8 UI tests on the iOS Simulator against the stub: list, plan, move, create (with a
  `422` and a `409`), search, the server and sign-in screens, and `performAccessibilityAudit` over every screen at the
  default and the largest accessibility text size.
- The audit's workarounds (iOS 27.2): no `if` inside the sign-in and new-plan forms around a row that is shown (the audit
  reported such rows' Dynamic Type as unsupported), the sheets' Cancel as an icon button (the text button failed contrast
  and Dynamic Type in the toolbar), and wrapping address fields (a long redirect URI was clipped). No audit issue is
  ignored beyond the two contrast cases Lily's own examples ignore.

### Not built

- Everything MA-7 lists: editing or deleting a plan, goals, issues, comments, the board as columns, sprints,
  notifications, offline storage, push, locales other than English, iPad layouts beyond the system's adaptation, store
  packaging and signing, and a CI job on a macOS runner.
- Paging: each list shows the first page the service returns (`Link: rel="next"` is not followed).
- A blocked reason on a move into **Blocked** (the service accepts one; the app sends none).
- An app icon. A distinct error for a search index that is unavailable (`503` is shown as unreachable).

### Not verified

- No run against a real portfolio service or a real OIDC provider: the sign-in, refresh and sign-out flows are tested only
  against stub providers in unit tests, and the browser step (`ASWebAuthenticationSession`) is not exercised by any test.
- No run on a physical iPhone or iPad, with VoiceOver, or on an iOS 18 runtime (only iOS 27.2 in the Simulator).
- The Keychain store's test runs only on macOS when asked for; the iOS Keychain is not exercised by a test.
- The accessibility audit on iPad, in dark mode, and at text sizes between the two tested.
- That a provider accepts the end-session request's `post_logout_redirect_uri`.
