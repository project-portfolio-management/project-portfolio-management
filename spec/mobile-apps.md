# Mobile apps (MA)

Two native mobile apps call the portfolio service directly, as the operator UI's BFF does:

| App | Directory | Stack |
| --- | --- | --- |
| iOS and iPadOS | `project-portfolio-management-mobile-app-with-swift` | Swift 6, SwiftUI, Lily Design System for Swift (`LilyUI`, `LilyThemes`) |
| Android | `project-portfolio-management-mobile-app-with-kotlin` | Kotlin, Jetpack Compose, Lily Design System for Kotlin (`lily-compose`, `lily-compose-themes`) |

This document is the contract both apps build to. Each app's own `spec/index.md` records only what is particular to its
platform, and points here for the rest. Where an app and this document disagree, this document wins: fix the app, or
change this document on purpose in the same commit.

Status: **first slice, early, unreleased** (opened 2026-11-23). Neither app is in a store.

## MA-1 Scope of the first slice

The apps are for someone away from a desk who needs to look a plan up and move a task on. They are not a second operator
UI; the dashboards, governance, scheduling, cost, merge and administration screens stay in the web UI.

| Id | Screen | Service calls |
| --- | --- | --- |
| MA-1.1 | Server: the service's base URL, and the sign-in settings (below) | `GET /_health/ready` (to check the address) |
| MA-1.2 | Sign in and sign out | the identity provider (MA-2) |
| MA-1.3 | Plans: the active plans, with a search box | `GET /api/plans` · `GET /api/plans/search?q=` |
| MA-1.4 | Plan: one plan's fields, its child plans and its tasks | `GET /api/plans/{pid}` · `GET /api/plans?parent={pid}` · `GET /api/plans/{pid}/tasks` |
| MA-1.5 | Move a task to another status | `PATCH /api/plans/{pid}/tasks/{tid}` with `{"status": …}` |
| MA-1.6 | New plan: name (required), kind, status, code, start and target dates | `POST /api/plans` |

The answer of the address check belongs to the address that was checked: editing the address takes the answer away, an
answer that arrives after an edit is dropped, and one check runs at a time (the button is off while one runs)
(AU-102).

Each time the new-plan form is opened it is empty. A save that succeeds after the person has left the form (Back or
Cancel) opens nothing and closes nothing; the service may still have created the plan.

The create sends an `Idempotency-Key` (NFR-7), a new random one for each form and body (the bytes that are sent). The same plan sent again from the same form keeps
its key, so that a try whose answer was lost does not make a second plan: the service gives its first answer again. A plan changed since has
another key, as the service refuses a key used for two requests, and going back to an earlier text takes that text's key again. The keys
are held in memory and go with the form (AU-146).

The wire shapes are the service's: `Plan` (the matcher type), `PlanRef` (`{pid, name}`), and the task row
(`pid`, `title`, `description`, `status` one of `todo`, `in_progress`, `in_review`, `done`, `blocked`, `assignee_ref`,
`points`, `due_date`, `blocked_days`, …). `PlanStatus` is a unit string or `{"Custom": "…"}`; an app reads both and
shows a custom status by its text. An app ignores a field it does not know, so a newer service does not break it.
Dates are ISO calendar dates (`YYYY-MM-DD`) and are shown in the device's locale, never converted through a time zone.
A date sent to the service is Gregorian, whatever calendar the device or its picker shows. A plan's stored date that is
not a full date (`2026`, `2026-12`, or other text) is shown as stored and never stops the plan being read; an empty value is not set.

Every request sends `Accept: application/json` and `Accepts-version: 1.0` (service spec §9).

## MA-2 Sign-in

The service accepts a bearer token from any OIDC provider configured with `PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER`
(service spec §9.6, WW-1.12). A native app is a public client, so it signs in by the OAuth 2.0 authorization-code flow
with PKCE (`S256`) in the system browser, as RFC 8252 requires: `ASWebAuthenticationSession` on iOS, a Custom Tab on
Android. It never shows a password field of its own, and never uses an embedded web view.

- The settings are the issuer URL, the client id, and the redirect URI (a custom scheme, by default
  `io.github.projectportfoliomanagement.mobile:/oauth2redirect`; the scheme is fixed by the app's manifest or
  `Info.plist`, so only the part after it can change). Endpoints come from the issuer's
  `/.well-known/openid-configuration`, whose `issuer` must equal the one set. The scope asked for is
  `openid offline_access`.
- The app checks `state`, sends the `code_verifier`, and keeps the access and refresh tokens only in the platform's
  protected store (the iOS Keychain, `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`; on Android, values encrypted
  with an Android Keystore key). The server settings above are kept in the platform's ordinary preferences; no token,
  plan or task data is written anywhere else. A sign-in under way is held in memory only.
- An access token near expiry is refreshed with the refresh token. When the provider **refuses** the refresh (or there
  is no refresh token) the app is signed out and the sign-in screen says the session ended. When the provider **cannot answer for now** (no answer, `429`, `5xx`, or
  no readable discovery document) the tokens are kept and the person is told the service could not be reached. In
  neither case is the request sent, with or without a token (AU-26, 2026-12-04). With no refresh token the provider is
  not asked, so its being unreachable changes nothing. The "session ended" notice is dropped when the server settings
  change, and never replaces the outcome of a sign-in or sign-out made as the refresh is refused (AU-54, 2026-12-05).
- Sign out forgets the tokens and leaves the signed-in screens at once, without waiting for the network, and then calls the provider's
  `end_session_endpoint` when it has one (AU-148).
- A service whose enforcement is off (a development profile) needs no token. The app offers **Continue without signing
  in** only when the server address is a loopback address (`localhost`, `127.0.0.1`, `[::1]`) or, on Android
  only, the emulator's host (`10.0.2.2`; on an iPhone that is an ordinary private address).

HTTPS is required for the service and the issuer, except for those same development addresses.

## MA-3 Errors

| Answer | What the app does |
| --- | --- |
| `401` | Signs out and asks the person to sign in again |
| `403` | Says the person is not allowed to do this, and shows the rule the service names in the body |
| `404` | Says the plan or task is not there (it may have been deleted or merged) |
| `409` on create | Says a plan like this already exists (the service's create gives no such answer today) |
| `409` on create, with the code `idempotency_in_progress` | Says the first try may still be running, and to wait and press **Create plan** again in the same form, which sends the same key and cannot make a second plan. The service gives this code for a whole day when the first try was lost, so the words also say what to do if the message stays: look in the list before opening a new form (AU-146) |
| `409` on create, with the code `idempotency_answer_not_kept` | Says an earlier try may have created the plan, and to look for it in the list before trying again in a new form (AU-146) |
| `422` on a form | Shows every problem the service lists, beside the field it names where it names one, with Lily's `ErrorSummary` |
| `422` on a move (a WIP limit or a workflow refusal) | Shows the service's reason in a `LilyAlert` |
| any other answer (`400`, another `4xx`, a success the app cannot read) | Says it got an answer it did not expect, with the status code |
| no network, timeout, `5xx` | Says the service could not be reached, with a way to try again; never shows a stack trace |

A request the app gives up itself (the search text changed, the screen was left) is not one of these answers: a load given up changes
nothing on the screen, and one that began before it and still runs shows its answer instead. A load that is cancelled without the app
having given it up says the service could not be reached, with a way to try again (AU-148).

A failed move leaves the task in the status it had. Whatever is refused, the message is brought into view: it is above what was
pressed, so on a long form or list it would otherwise be off the screen. A move refused after its sheet or dialog was closed is
said on the plan screen, above the tasks. It names the task, and several can be said at once. One that comes while the sheet or
dialog of another task is open is said when that closes, and one that comes after the person has left the plan when the plan is next
opened, also when it cannot be loaded. A refusal is said once the plan has drawn it, with no sheet or dialog over it and the app in front; until then it is kept, and
after that it is forgotten when the person goes on to another task or leaves the plan, and on Android also when the screen is made again,
as at a rotation. It goes with the session, and on Android with the activity. While a task's move
runs, the task cannot be moved again, as two answers could come in either order (AG-31).

A plan's `422` today carries its problems joined by `"; "` in `detail`, with no per-field `errors` member, so an app
splits the text and places a problem beside a field only when the message starts with that field's name. An app uses
`errors` first when the service sends it. A per-field `errors` member in the service's `422` body is an open item.

## MA-4 Design system and accessibility

- Lily's components where Lily has one (`Field`, `ErrorSummary`, `SummaryList`, `Tag`, `Card`, `InsetText`,
  `RecordList`, `LilyAlert`), and the platform's native controls where Lily ships none (buttons, pickers, lists,
  navigation; Lily's own rule). The theme is Lily's light or dark, following the system.
- Every word is the app's, from the platform's string resources (a String Catalog on iOS, `strings.xml` on Android).
  The first slice ships English only; other locales are not built, and no machine-written translation is added.
- The text size follows the person's setting; nothing is clipped at the largest accessibility size.
- Tappable parts are at least 44 by 44 points (iOS) and 48 by 48 dp (Android). Status is never shown by colour alone.
- Each app runs the platform's automated accessibility audit over its screens in UI tests on a simulator, emulator or
  device (`performAccessibilityAudit` on iOS, Google's Accessibility Test Framework on Android). The audit does not run
  under Robolectric, so the Android JVM UI tests check the semantics tree themselves: every control has a name, is at
  least 48 dp, and no text is cut off, at text size 1.0 and 2.0.

## MA-5 Lily dependency

Lily's Swift package and Kotlin libraries are unreleased, and live in subdirectories of the Lily monorepo, so neither a
Swift package URL nor a Maven coordinate exists yet. `scripts/fetch-lily.sh` clones the Lily monorepo at the commit it
pins into `vendor/lily-design-system/` (ignored by git); the Swift app depends on
`vendor/lily-design-system/lily-design-system-swift` as a local package, and the Kotlin app includes
`vendor/lily-design-system/lily-design-system-kotlin` as a Gradle composite build. Set `LILY_DESIGN_SYSTEM_DIR` to the root of
another Lily monorepo checkout to use it instead. When Lily publishes, the apps move to the published package and the script goes.

## MA-6 Tests

- A unit test for each call's request (method, path, headers, body) and for decoding each answer, including a
  `{"Custom": …}` status and an unknown field, against a stub transport; no test needs a running service.
- A unit test for each row of MA-3.
- Lists show the first page the service answers (100 plans, 50 matches of a search, 2,000 tasks); following `Link: rel=next` is not built.
  A plans list, a search, a list of child plans or a task list that has more says "Only the first N … are shown", above its rows: the
  `Link` header says so for plans and `truncated` for tasks (AU-150).
- The PKCE pieces (verifier, `S256` challenge, `state` check) are unit-tested with the RFC 7636 appendix B vector.
- UI tests drive the plans list, the plan screen, a move, and a create against the stub, and run the accessibility
  audit (MA-4).
- **Line coverage (AU-156b).** The Mobile workflow reports Swift package tests on macOS, iOS app UI
  tests on the simulator and Android debug unit tests (including Robolectric) separately. Each job shows
  covered and executable lines by module and an overall percentage calculated from the summed counts.
  Measure all four package targets on macOS, `PortfolioUI` and the app entry point on the iOS
  simulator, and Android's `api`, `auth` and `app`.
  Exclude test sources, generated files and Lily. Only the simulator measures the UIKit-only
  `AppDelegate.swift`. The job fails if the report omits an expected source file, has invalid
  counts or records no hits in a module. There is no percentage floor. Device tests are excluded.

**Known gap.** Sign-in on Android 12L and earlier was mended on 23 December 2026 (AU-128), and still has to be run once on an emulator at
API 32 or lower before a release.

### Differences between the apps

The two apps do the same (AU-150), except here. A new difference is added to this table with its reason, or is a defect.

| iOS | Android | Why |
| --- | --- | --- |
| A date is set with a switch and the system's date picker | A date is typed as `YYYY-MM-DD` or picked, and its form is checked before sending | The iOS picker cannot hold "no date", so a switch says it; Android's has no field of its own, so text is offered beside it |
| A create with no name is sent, and the service refuses it | A create with no name is stopped in the app | Android checks its typed dates first, and the name with them; on iOS nothing typed has a form to check |
| Pulling a list down reads it again | A list is read again when its screen is opened | iOS lists have the gesture from the system; it is not built on Android |
| A plan's fields, children and tasks are read together, and one that fails is an error for the whole screen, in place of what it showed | They are read in turn; what fails is said in its place, and the rest stays | Not decided: each was written alone, and both say what failed and offer **Try again** |
| A service used without signing in that then asks for it: "This service needs you to sign in" | "Your session has ended. Sign in again" | Not decided: Android has one notice for every `401` |
| The account menu on the plans leads to the server settings | The server settings are reached from the sign-in screen, after signing out | The Android bar has the one action; saving another server signs out anyway |
| A task moves by pressing its row, and closes on success | A task has a **Move** button, a dialog and a message on success | Each platform's usual way to choose one of a few |
| A call is given up after 20 seconds with nothing received | After 15 to connect, 30 with nothing received, or 45 in all | Not decided: the limits each HTTP client offers |
| Some words | Some words | Each app's were written alone; the meaning is the same. The words about lists were made alike on 23 December 2026, the others were not |

## MA-7 Not built in the first slice

Editing or deleting a plan, goals, issues, comments, the board as columns, sprints, notifications, offline storage (which MA-8.8 forbids for record text),
push notifications, locales other than English, tablet layouts beyond the system's default adaptation (MA-8.1),
managed app configuration and managed distribution (MA-8.3), store packaging and signing, and a CI job on an Android-emulator runner. Each is a later item, not a promise.
Built since (AG-11, 2026-12-18): `.github/workflows/mobile.yml` builds and tests both apps when their files change, the iOS UI tests on
one simulated phone included.

## MA-8 Devices: managed and personal, phones and tablets

The apps MUST run on **phones and tablets** (iPhone and iPad; Android phones and Android tablets), and on **managed
devices** and on **personal devices** (BYOD), from one build of each app. Only configuration and storage differ between
them; the service calls, the sign-in and the screens do not.

| Id | Requirement |
| --- | --- |
| MA-8.1 | **Phones and tablets.** Each screen of MA-1 adapts to phone and tablet widths, in portrait and landscape, and in a split-screen or multi-window layout (iPad Split View and Slide Over; Android multi-window). Text, touch targets and focus order meet MA-4 at each size, at the largest text size the platform offers. |
| MA-8.2 | **A personal device needs no enrolment.** The app works on a device that is not enrolled in any device management. It asks for no device-administrator right, no device identifier and no permission beyond network access. It reads nothing of the person's own data (contacts, photos, location, files) and writes nothing outside MA-2's two stores. |
| MA-8.3 | **A managed device can configure the app.** On a device enrolled in a management service (Apple Business Manager with an MDM; Android Enterprise), the server settings of MA-2 (the service's base URL, the issuer URL, the client id and the redirect URI, whose scheme stays the app's) MUST be accepted from the platform's managed app configuration (iOS `com.apple.configuration.managed`; Android managed configurations). A value so supplied is shown as managed and cannot be edited; a value not supplied stays editable. The app never requires management to run (MA-8.2). Managed distribution (a custom app in Apple Business Manager; a private app in managed Google Play) is packaging, not a behaviour of the app. |
| MA-8.4 | **Nothing to wipe but a token.** The tokens and the server settings are the only things the app keeps (MA-2). They are excluded from device backups and from cloud sync on both platforms (on iOS `kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly` and no iCloud Keychain sync; on Android backup rules that exclude the token store and the preferences). Removing the app, or a management service removing its data, leaves no plan or task data on the device. |
| MA-8.5 | **Ending access.** A lost, stolen or surrendered device is dealt with where the credential is issued: the organization revokes the person's session or refresh token at its identity provider, and the next refresh fails and signs the app out (MA-2). The app holds no credential of its own to revoke. |
| MA-8.6 | **The service does not tell the two apart.** The app sends no claim that a device is managed, and the service treats every call by its token alone (service spec §9.6). A deployment that wants to allow only managed or compliant devices does it in its identity provider's policy, which acts on the sign-in in the system browser (MA-2). Whether a given provider's device policy works with this sign-in is a test for that deployment, not something this document asserts. |
| MA-8.7 | **Tests.** The UI tests of MA-6 run on one phone size and one tablet size for each app, in both orientations, and run the accessibility audit (MA-4) on each. A unit test covers MA-8.3's rule (a managed value wins and is not editable; an absent one stays editable). |

### MA-8.8 Record text is never copied onto a device

**Record text** is any text read from a plan or a task (its name, code, description, status, assignee, dates) and any
text typed to search for one or to become one. The apps MUST hold it **in memory only, while it is shown or being typed,
and never copy it onto the device**. The app cannot tell a personal device from a managed one (MA-8.6), so the rule holds
on **every** device, and a personal device is never an exception that the app has to detect.

- **Held longer than it is shown.** The title of a task that is being moved is held in memory after the plan was left, with its status, and
  so is what the plan has still to say of the move (MA-3: a refusal with the service's reason, and on Android a success), until the plan has
  said it or the session ends. On iOS the whole plan is held while such a move runs, which is until the answer or the time limit of the
  call. A plan under another screen that goes back to it counts as shown.
- **Never stored.** No file, database, preference, saved draft or cache holds record text. The HTTP client has no cache
  (on iOS an ephemeral session with no URL cache; on Android an OkHttp client with no `Cache`). Record text is not put in
  the platform's saved or restored state (iOS state restoration; Android saved-instance state and `rememberSaveable`),
  so after the system ends the app it opens at the plans list and loads again. Nothing is written to a log, a crash
  report or an analytics event.
- **Never copied out.** The app does not write record text to the clipboard, does not offer it to the share sheet,
  drag and drop, Handoff or an exported file, does not index it for Spotlight or App Search, and does not put it in a
  notification, a widget, a shortcut, a deep link or a shared-container file. Views that show record text turn text
  selection off.
- **Never left on the screen of another app.** The app hides record text from the app switcher and the recent-apps
  list (iOS: a blank cover while the app is inactive; Android: `FLAG_SECURE`, which also stops screenshots and screen
  recording, and `setRecentsScreenshotEnabled(false)` where available). On iOS, which cannot stop a screenshot, the app
  hides record text while the screen is being recorded or mirrored (`UIScreen.isCaptured`).
- **Never learned by a keyboard.** Fields that take record text ask the keyboard not to learn or suggest from it
  (iOS: autocorrection off, and the app refuses custom keyboard extensions with
  `application(_:shouldAllowExtensionPointIdentifier:)`; Android: `IME_FLAG_NO_PERSONALIZED_LEARNING` and
  `TYPE_TEXT_FLAG_NO_SUGGESTIONS`, and autofill off for the field).
- **Forgotten at sign-out.** Signing out, or a refresh that fails (MA-2), clears every list and screen state in memory,
  so a signed-out app holds no record text.
- **Tests.** A test plants a distinctive string as the text of a plan and a task in the stub, drives the screens of MA-6,
  and then searches everything the app can write (its files, cache, preferences and databases; on iOS also its container
  and Keychain items) and fails if the string is found. A test fails if the HTTP client is built with a cache. A UI test
  checks that a long press on a displayed plan name offers no Copy.

**Not covered, and said so.** The rule is about what the app does, not what the person does. A person can photograph the
screen, type the text out, or (on iOS) take a screenshot; a person's own typed text in a field can still be copied by the
system's edit menu; a screen reader reads the text aloud; a keyboard may ignore the requests above; and a rooted or
jailbroken device can read the app's memory. The service does not enforce this rule, because it cannot see the device.

### MA-8 status

Nothing in MA-8 is verified on a real managed device or a real management service. Found in the apps' sources on
2026-11-23: the Android manifest asks only for the network permission and sets `allowBackup="false"` with backup and
data-extraction rule files; the iOS token
store uses a device-only Keychain class (`kSecAttrAccessible`) and sets no synchronizable flag. Read and tested on
2026-12-11 (MD-3): both Android rule files exclude the shared preferences (where the tokens and the server settings
are) and the app's root, for cloud backup and for device transfer, and include nothing (`BackupRulesTest`); the iOS app
keeps the server settings in the Keychain beside the tokens, not in user defaults, with the same device-only class
(`KeychainProtectionTests`, `LiveStorageTests`). The tests read the rule files and the attributes; no backup, restore
or transfer was run on a device. Managed app configuration (MA-8.3) is built in both apps as of 2026-12-11 (MD-2):
the keys `service_url`, `issuer`, `client_id` and `redirect_uri`, the same on both platforms, with the rule in each
app's `spec/index.md` and a unit test of it; it has not been tried against a management service or on a managed
device. No tablet-specific layout
code was found, so a tablet gets the system's default adaptation. **Not built:** the tablet layouts and the split-screen
checks of MA-8.1, and the phone-size and tablet-size UI tests of MA-8.7 (its unit test of MA-8.3's rule exists). Each is a later item, not a promise (MA-7).

For MA-8.8, found in the apps' sources on 2026-11-23: the iOS transport is an ephemeral session with `urlCache = nil` and
cookies off; the Android client is an `OkHttpClient` built with no cache; no logging, clipboard, share or indexing call was
found in either app's sources (a search for the common names, not an audit). Built 2026-12-18 (AG-9): every Android text field makes
the keyboard requests above and is closed to autofill (`KeyboardPrivacyTest`, under Robolectric; no real keyboard or autofill service
was tried). Built the same day (AG-10): the iOS app refuses custom keyboards (`AppDelegateTests`; no custom keyboard was installed to see
it). **Not built, or not found on 2026-11-23:** hiding from the app
switcher and `FLAG_SECURE`, the screen-capture check on iOS, the exclusion of record text from saved and
restored state, the clearing at sign-out, and the tests above. Tested since on Android, under Robolectric (AU-149, 2026-12-23): the saved state
holds no plan name, task title or typed plan (`noRecordTextIsInTheSavedState`), and a typed plan is gone after a sign-out, also when the
phone is rotated (`aRotationKeepsNothingOfAnEndedSession`). Not checked: the same two on iOS.
