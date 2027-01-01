# Changelog

## 0.1.0 (unreleased)

Fixed (AU-275, 2027-01-01): "Check address" accepted any site that answered. It now says the service is ready only when the answer is a
success whose JSON has `"ok": true`. Another successful answer, and a `404`, say that the address answered but not as the portfolio
service. A screen test (failed before). **Not done:** another site that answers `{"ok": true}` at `/_health/ready` is still accepted.
**Save** does not check the address. A `401`, `403` or other status is said as an unexpected answer, as before. Not tried against a running
service or run on a device, and TalkBack was not tried. The new English words are machine-written (by an AI model) and no person has reviewed them.

Fixed (AU-276, 2027-01-01): a sign-in whose process the system ended while the browser was open said nothing on return, against this app's
specification. The sign-in screen now says it was interrupted when a redirect with a `code` or an `error` finds no sign-in under way. Screen
tests (two failed before). **Not done:** the process death is simulated (a redirect with no sign-in held); it was not tried on a device or
emulator. Nothing is said when the person comes back to the app without a redirect, as when the browser tab is closed after the process
ended, or when the redirect arrives while the server screen is shown and that screen saves other settings. The words are those already used.

Fixed (AU-277, 2027-01-01): the service's search matches whole words and the app searches as the person types, so "harb" said only that no
plans match. That message now adds "Search finds whole words.", and the note on a cut list asks for more words of the name. The screen
tests scripted an answer to "bet" that the service does not give; they search for a whole word now. A screen test of the words (failed
before). **Not done:** the search itself is unchanged, so part of a word still finds nothing. The Android stub answers what each test
tells it and does not search. Not run on a device. The new English words are machine-written (by an AI model) and no person has reviewed them.

Updated AndroidX Activity Compose to 1.13.1, Lifecycle to 2.11.1 and Core KTX to 1.20.0.
The Compose BOM stays aligned with Lily. Device accessibility tests were not run for this update.

Fixed (AU-193, 2026-12-24): each plan that was opened stayed in memory, with its tasks, until the person signed out or the activity ended, against
MA-8.8. It goes now when the person leaves it, and is loaded again when it is opened, so the plan is no longer shown at once from
the last time. A plan under a child plan stays. The moves are kept apart, and of a task only what is said. A refusal is said also when the plan
cannot be loaded. Tests of each. **Not done:** a plan read before can no longer be read again with no network. What
the system keeps of freed memory was not looked at. Not run on a device.

Fixed (AG-31, 2026-12-24): a refused move could go unsaid. The plan kept one outcome, so moving another task wiped a refusal that its
dialog had covered. It keeps one for each task now, by the task's name, until the plan has drawn it with no dialog over it, so a rotation
does not lose one that was not seen. It is brought into view also on the way back from a child plan and when the
next load fails. A task's **Move** button is off while its move runs, and says "Moving the task", as two answers could come in either order. Tests of each.
**Not done:** a refusal that was drawn still goes at a rotation, and one that was not goes when the system ends the activity. Not run on a device, and TalkBack was not tried.
A person who does not open the plan again in that session is not told. The changed English words are machine-written (by an AI model)
and no person has reviewed them.

Fixed (AU-150, 2026-12-23): two more differences from the iOS app are gone. After a load of the plans that fails, the old rows no longer stay under
the error, as they may answer an earlier search. After a sign-out the sign-in screen says "You are signed out." Tests of both (failed
before). The saved-state test also looks for the plan and task text that was loaded. **Not done:** not run on a device. The words are
the iOS app's.

Fixed (AU-147, 2026-12-23): at the start the tokens were read twice, once for the screens and once for the calls. Had the second read failed, the
app would have looked signed in and sent a request with no token, against MA-2. They are read once now, and a store that fails after that
ends the session with no call sent. A test with a store that answers once (failed before). **Not done:** found by reading; not seen on a device.

Fixed (AU-146, 2026-12-23): while the first try at a create still runs, the service answers a second with `409 idempotency_in_progress`, and the app told the person to look
in the list and use a new form, which could make a second plan. It now says to wait and press **Create plan** again in the same form,
and to look in the list only if the message stays (the service keeps this answer for a day when the first try was lost). The words for
`idempotency_answer_not_kept` are as before. Tests of the mapping and the form (failed before). The new English words are
machine-written (by an AI model) and no person has reviewed them. **Not done:** not tried against a running service.

Fixed (AU-150, 2026-12-23): the plans, a search, the child plans and the tasks were cut at the service's first page without a word. Each now says
"Only the first N … are shown" when there is more. A search that finds nothing names the text that was searched, not what has been
typed since, and the words for empty lists and for the owner are the iOS app's. Tests of each (the ones of the screens failed before).
The differences from the iOS app that stay are in `../spec/mobile-apps.md` with their reasons. **Not done:** the next pages are still not
fetched, and other small differences in wording stay.

Fixed (AU-149, 2026-12-23): rotating the phone lost the typed plan and went back to the list. The place in the app, the typed plan, the
search text and a save under way are now kept while the activity is made again, in memory only; a sign-out still drops them.
Tests make the activity again (failed before), and check that the typed text is not in its saved state. **Not done:** not run
on a device. A dialog that is open (a choice, a date, a move) closes, and the message about the last move goes. The tablet part is MD-1.

Fixed (AU-147, 2026-12-23): an address with a bad port (`https://portfolio.example.org:99999`) passed the check, ended the app when it was
used, and once saved could do so at every start. The check now uses OkHttp's parser, which sends the requests; an address saved before
is a call that could not be made, with the usual message, and can be changed from the sign-in screen. The address messages name the port.
A Keystore that fails with an unchecked exception ended the app too: the tokens are now forgotten and the person signs in again, and a
sign-in the device cannot keep says so. A session whose tokens the store has lost ends, where its next call went out with no token. Tests of
each (failed before), with a Keystore provider made to fail. **Not done:** no faulty Keystore was seen on a device; a fault that would have
passed also costs a sign-in; the words on a saved bad address say to check the connection, not the address.

Fixed (AU-146, 2026-12-23): trying a create again after a time-out could make a second plan. Each create now sends an `Idempotency-Key`: the same for the
same plan sent again from the same form, another for a changed plan or a new form. The service's `409` about such a key is no longer read as
"a plan like this already exists"; it says that an earlier try may have created the plan. Tests in the form (failed before) and of the request
and the mapping. **Not done:** not tried against a running service; a form closed and opened again has a new key, so the person must look in the
list first.

Fixed (AU-128, 2026-12-23): nobody could sign in on Android 12L or earlier. The redirect was read with a call that exists from API 33;
the error was swallowed and the redirect read as empty, so every sign-in "did not match". The call is now one that API 24 has, and only
a malformed redirect reads as empty. `api` and `auth` are now Android libraries, because lint does not look for such calls in a plain JVM
module; lint failed on the old call and passes now. The tests of both modules are the same ones, and one was added for malformed redirects;
it passed before too, as the JVM has the call. **Not done:** no sign-in was run on an emulator at API 32 or lower, as none is installed.

Changed (review of AG-9, 2026-12-18): the date picker no longer offers its own typed mode, whose field made none of the requests below; a
date is still typed in the form's field or chosen in the calendar.

Added (AG-9, MA-8.8, 2026-12-18): every text field of the app's own asks the keyboard not to learn from what is typed and not to suggest from it, and is
closed to autofill; before, only auto-correct was off. `KeyboardPrivacyTest` reads the search and plan name fields' `EditorInfo` and
semantics under Robolectric. Not tried with a real keyboard, autofill service or device; a keyboard may ignore the request.

Fixed (review of MD-2, MD-3 and AU-87, 2026-12-11): a refused refresh now marks the session signed out and ended in
one snapshot (`Session`'s new `together`; before, two, with a moment in which the sign-in screen had no notice);
`Session.signOut` runs its callback under the lock, so a sign-out cannot land after a sign-in made meanwhile (a flake
`AppGraphThreadsTest` could hit); a refused managed value says why as the server screen opens, not only after Save;
the redirect URI is checked only with a sign-in, as on iOS; `BackupRulesTest` now also counts every
`getSharedPreferences` call and looks for more kinds of file. Tests for each but the flake, which is a race the test
does not drive on purpose. Not run on a device.

Added (MD-2, MA-8.3, 2026-12-11): the app reads `service_url`, `issuer`, `client_id` and `redirect_uri` from its
managed configuration at launch (`ManagedSettings`, `res/xml/app_restrictions.xml`; spec "Managed configuration"). A
supplied value is read-only on the server screen and is what is saved; a change of service, issuer or client forgets
the old tokens; a value the app would refuse is not used. `ServerSettings.problems()` now holds the field checks the
view model had. Eight tests under Robolectric. Not verified: a real management service or managed device; the
on-device accessibility checks were not run with a locked field.

Tested (MD-3, 2026-12-11): `BackupRulesTest` reads the manifest, `backup_rules.xml` and `data_extraction_rules.xml`
and fails if backup is turned on, if cloud backup or device transfer stops excluding the shared preferences or the
root, if a rule includes anything, or if the app gains a store other than its two SharedPreferences files. No code
changed. Not run: a backup or a device transfer on a device.

Fixed (AU-87, 2026-12-11): session state was changed from the main thread and from background calls with no common
lock, and as separate writes, so a screen could read "signed out" with the old session's generation, or a sign-in and a
refused refresh could interleave. `AppGraph` and `Session` now share one lock, and each change is one Compose
snapshot. Two tests: a reader thread never sees half of an expiry (failed before); eight threads signing in, expiring,
signing out and changing server leave the flag and the token store agreeing (passed before too, so it shows no
deadlock or crash, not the old fault). Not run on a device; no test drives a real refused refresh against a screen.

Fixed (AU-102, 2026-12-11): the address check's answer stayed after the address was edited, so "ready" could be shown
for an address never checked; a second check could be started while one ran, and the slower answer won. An edit now
takes the answer away, a late answer is dropped, and the button is off while a check runs. Robolectric tests (the
edit after an answer; an answer held back past an edit). Not run on a device.

Fixed (AU-54, 2026-12-05): three session-end edges. The "session ended" notice stayed after changing server; an expired
token with no refresh token was kept when the discovery document could not be read; and a sign-out or sign-in made as a
refresh was refused could be overwritten by the notice. The refusal is now recorded before the session lock is let go;
and a `401` answering a call made before a sign-out or server change is ignored, where a screen could act on it and
end the next session. Tests failed before; they drive the two checks directly, not a late answer through a screen. Not
verified on a device or against a real identity provider. The iOS app already behaved so (read, not tested for this).

Fixed (AU-62, 2026-12-05): in dark mode, text buttons (and focused field labels) were about 3.4:1 against the background. `primary` is
now Lily's link colour there, with the base colour on filled buttons, so filled buttons look different too (pale blue,
dark label, as on iOS). Tests of the theme's colour pairs (failed before in dark) and of the labels text and outlined buttons are given.
Outlined labels use the body text colour and were never faint. The device accessibility checks
passed on an emulator set to dark (font scale 1.0 and 2.0), and also passed with the old colours, so they do not catch
this kind of fault. Not done: no screen was looked at; nothing makes the checks run dark by themselves; in dark, text buttons are now close to the body text's colour, so
colour hardly marks them as buttons; the floating
"New plan" button takes Material's own colours and was not checked.

Fixed (AU-34, 2026-12-05): when the provider refused a token refresh, the app often returned to sign-in without saying
the session had ended, and kept its place in the app for the next sign-in: redrawing cancelled the screen that would have
recorded it. The refusal now records it itself, after the app is marked signed out. Robolectric and session tests (the
first failed before); neither drives a refresh from a background thread while screens are redrawing. Not done: the notice
stays after changing server, and a sign-out pressed in the instant a refresh is refused can still show it (AU-54). Not
verified on a device or against a real identity provider.

Fixed (AU-19, 2026-12-05): opening New plan again showed the previous entries, and a save finishing after Back replaced
whatever screen was then showing. Each opening now has its own form, and leaving it stops waiting for the answer. Three
Robolectric tests (failed before). The request itself is not stopped, so the plan may still be created, and the list
does not say so; an expired session answered to an abandoned save is noticed at the next call instead. Not verified on a
device or emulator.

Fixed (AU-18, 2026-12-05): an empty stored plan date showed as a blank field; it now reads "Not set", as on iOS. A
Robolectric screen test covers it with a year-and-month date shown as stored. Not verified on a device or emulator.

Fixed (AU-26, 2026-12-04): when refreshing the access token failed, the request was still sent with no token; the
service's `401` then signed the person out, even for an outage. A `429` or an unreadable discovery document also
discarded the tokens. Now no request is sent: a refusal signs out, an outage keeps the tokens (MA-2). Not verified on a
device or against a real identity provider. Any token-endpoint answer other than `200`, `429` or `5xx` (a `3xx` or `408`
among them), or an unreadable `200`, counts as a refusal, as on iOS. Concurrent refresh and sign-out during a refresh
have no test, and the "session ended" notice could still be missed (AU-34, fixed above).

The first slice of the Android app, to `../spec/mobile-apps.md` (opened 2026-11-23).

Built:

- Gradle build (wrapper 9.9.1) with three modules: `api` and `auth` (Kotlin/JVM) and `app` (Android, Compose). Lily
  Design System for Kotlin is a composite build of `../vendor/lily-design-system/lily-design-system-kotlin`, or of the
  checkout `LILY_DESIGN_SYSTEM_DIR` names (MA-5).
- MA-1: the server, sign-in, plans (with search), plan (fields, child plans, tasks), move and new-plan screens, sending
  `Accept: application/json` and `Accepts-version: 1.0` on every request. `PlanStatus` reads a string or
  `{"Custom": …}`; unknown fields are ignored.
- MA-2: OIDC authorization code with PKCE `S256` in a Custom Tab, hand-rolled (no AppAuth); discovery with the issuer
  check; `state` check; refresh near expiry; sign-out with the provider's end-session page when it has one; tokens
  encrypted with an Android Keystore key; "Continue without signing in" only for a development address; HTTPS required
  otherwise.
- MA-3: every row, with `ErrorSummary` and field errors for a 422 on the new-plan form; a failed move leaves the task as
  it was.
- MA-4: Lily components and Material 3 native controls, Lily light or dark with the system, English `strings.xml`, 48 dp
  targets.
- MA-6: 25 `api` tests, 16 `auth` tests and 17 Robolectric tests, none needing a service; an Accessibility Test Framework
  test (2 tests) for a device.

Verified on 2026-11-23: `./gradlew assembleDebug test lint` passes (58 tests, lint finds no issues);
`:app:connectedDebugAndroidTest` passes on the Pixel 10 API 37 emulator at font scale 1.0 and 2.0.

Not built:

- Everything MA-7 lists: editing or deleting a plan, goals, issues, comments, the board as columns, sprints,
  notifications, offline storage, push, locales other than English, tablet layouts, store packaging and signing, CI.
- Following `Link: rel="next"`: a list shows the first page the service answers only.
- A move to a status a plan's own workflow declares beyond the five built-in ones.
- `LilyCard` is not used.

Not verified:

- Sign-in against a real identity provider, the Custom Tab, and the redirect intent filter on a device: the round trip is
  tested only with a stub transport and a redirect set directly.
- `KeystoreTokenStore`: no test (Robolectric has no Android Keystore), and not exercised on the emulator.
- `OkHttpTransport` against the real service: tested only against MockWebServer.
- A release build: `assembleRelease` builds an unsigned APK, with R8 off (no shrinking rules are written); it has not
  been installed or run.
- The date picker dialog: built, not driven by any test.
- TalkBack by hand, and the dark theme by eye: not done; the automated checks ran in the light theme only.
- Cleartext to `[::1]`: the app accepts it as a development address, but the network security config does not list it,
  so such a request would fail.
