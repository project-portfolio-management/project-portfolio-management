# Android app: platform specification

The contract is [`../../spec/mobile-apps.md`](../../spec/mobile-apps.md) (MA-1 to MA-7). This file records only what is
particular to Android. Where the two disagree, `../../spec/mobile-apps.md` wins.

Status: first slice, 0.1.0, unreleased (2026-11-23).

## Platform

| Item | Value |
| --- | --- |
| Application id | `io.github.projectportfoliomanagement.mobile` (namespace `io.github.projectportfoliomanagement.mobile.app`) |
| SDK | `minSdk` 24 (Lily's), `targetSdk` 37, `compileSdk` 37.2; core library desugaring for `java.time` on API 24 and 25 |
| Toolchain | AGP 9.5.1, Kotlin 2.4.21, Compose BOM 2026.11.01, Gradle 9.9.1, JVM bytecode 17: Lily's, so the composite build resolves |
| Third-party libraries | AndroidX (activity, lifecycle, browser, core), Compose and Material 3, kotlinx-serialization, OkHttp. No AppAuth. |

**Minimum version and devices.** Android 7.0 (API level 24) or later, phones and tablets; the manifest restricts
neither screen size nor orientation. The layouts are the same at every width: a tablet gets the phone layout in a
wider window, not one of its own (MA-8.1). `scripts/check-mobile-minimums.py` fails when `minSdk` differs from this
line (MD-7). Not covered: running on each version from API 24 up; the Robolectric tests run at one SDK level and the
device checks on one emulator image. A call that an older version lacks is found by lint's `NewApi` check, which fails the
build. `api` and `auth` are Android libraries for that reason alone: lint does not make this check in a plain JVM module
(AU-128).

## MA-1 Screens

One activity (`MainActivity`) and Compose screens. Which screen shows first follows the state: no settings, the server
screen; no tokens (and not "without signing in"), the sign-in screen; otherwise the plans list, with a stack that system
back pops. A rotation, or another change that makes the activity again, keeps the place in that stack, the typed plan and
what the screens had loaded, in a view model of the activity and nowhere else: nothing typed is in the saved state (MA-8.8),
so all of it goes with the process, and signing out drops it (AU-149). A plan and its tasks go when the person leaves the plan,
and are loaded again when it is opened; a plan under a child plan stays, as Back goes to it (AU-193). The moves are apart from it
(`ui/Moves.kt`), so one that is answered later is still shown or said. Each list shows the first page the service answers, and says so when there is more (MA-6, AU-150); the
`Link: rel="next"` pages are not followed. The move dialog offers the five built-in task statuses; a plan whose workflow
(FR-26) refuses one answers 422, which is shown. A plan search waits 300 ms after the last keystroke.

## MA-2 Sign-in

- Hand-rolled over the `HttpTransport` the API uses (module `auth`), not AppAuth: discovery, PKCE `S256` (32 random
  octets, base64url), `state` (16 octets, compared in constant time), the code exchange, refresh, and the end-session URL.
- Scope `openid offline_access` (for a refresh token). Not set by `../../spec/mobile-apps.md`.
- The authorization and end-session pages open in a Custom Tab (`androidx.browser`). The redirect comes back to
  `MainActivity` (`launchMode="singleTask"`) through an intent filter on the scheme
  `io.github.projectportfoliomanagement.mobile`. The redirect URI setting may change only what follows the scheme.
- The sign-in under way (verifier, state) is kept in memory only. A process killed while the browser is open loses it; the
  person is told the sign-in was interrupted and tries again.
- The redirect's parameters are read with calls that API 24 has. A redirect that is not a URI, or has a broken escape, carries
  nothing and is refused as one that does not match; no other failure is taken for that (AU-128).
- Tokens: `KeystoreTokenStore` encrypts them with an AES-256-GCM key generated in the Android Keystore, and keeps the
  ciphertext in a private SharedPreferences file. A value that does not decrypt is forgotten, and so is one the Keystore fails
  to read for any other reason: the app opens at the sign-in screen, and a session whose tokens are lost while it runs ends as
  one the provider refused does, with no call sent. A sign-in whose tokens cannot be stored fails and says so. At the start the
  screens and the calls go by one read of the store, so they cannot disagree about who is signed in (AU-147). Backup and device transfer
  exclude everything (`allowBackup="false"`, `backup_rules.xml`, `data_extraction_rules.xml`).
- A token within 60 seconds of expiry is refreshed before a request; a failed refresh signs out.
- Managed configuration (MA-8.3, MD-2): see "Managed configuration" below.
- Changing the service address, issuer or client ID forgets the tokens.
- Whatever begins or ends a session (a sign-in, a sign-out, an expiry, a refused refresh, a change of server, a
  redirect arriving) runs under one lock, shared by `AppGraph` and `Session`, and is applied to the screens' state as
  one snapshot, so a screen never reads half of a change and a change made on a background thread is whole (AU-87).
  Network calls are made with the lock let go.
- The server settings (address, issuer, client ID, redirect URI) are not secrets and are kept in plain SharedPreferences.
- An address is checked with the parser that sends the requests (OkHttp's), so one it cannot use, such as one with the port
  99999, is refused on the server screen. One saved before that, and any request that cannot be built, is a call that got no
  answer (MA-3) (AU-147).
- HTTPS: the server screen refuses an `http://` address other than a development one, and
  `network_security_config.xml` permits cleartext only to `localhost`, `127.0.0.1` and `10.0.2.2`.

## MA-3 Errors

`api/ApiError.kt` maps each answer; `app/ui/Common.kt` gives the words. A 422's problems come from the problem's `errors`
member when it is a map of field to messages, else from `detail` split on `"; "` (the plan validator's form); a problem
names a field when it starts with a field name followed by `:`, `[`, `" is "` or `" must "`. A 400, a 409 outside create,
another 4xx, or a success the app cannot read is `Unexpected`, shown as an answer the app did not expect. On a failed
move the problems are shown in a `LilyAlert` (there is no form to summarise).

## MA-4 Design system and accessibility

- `PpmTheme` wraps `LilyTheme(LilyTokens.light | dark)` by `isSystemInDarkTheme()`, and gives Material 3 a colour scheme
  from the same tokens and Lily its text styles from Material's type scale (sp, so the font size setting applies). In the
  dark theme Material's `primary` is Lily's link colour and `onPrimary` its base colour (AU-62): Material also writes with
  `primary`, and the dark theme's own is about 3.4:1 on the base. `ThemeContrastTest` holds both pairs at 4.5:1.
- App text buttons and tappable problems in a form's error summary underline their labels in both themes.
  The summary heading and inline errors stay plain. New Plan shows problems without a field on the
  form as plain text immediately after the field links. Only a link to a field has a button role.
  Lily's `ErrorSummary` supplies the heading and focus on arrival. Material buttons below it keep
  even a short problem label at least 48 dp wide and 48 dp high.
  An outlined text field's error border must contrast at least 3:1 with its surface. Material uses Lily's
  dark red error content colour for errors in light mode and its pink error colour in dark mode (AU-63).
- Lily: `Field` (every text field and choice), `ErrorSummary` (server and new-plan forms), `SummaryList` (plan fields),
  `Tag` (plan and task status), `RecordList` / `RecordListItem` (child plans, tasks), `InsetText`, `LilyAlert`. `LilyCard`
  is not used yet.
- Every control carries `TapTarget` (48 by 48 dp on its own node).
- Checks: `checkScreenSemantics()` (a name on every control, 48 dp targets, no text cut off) in the Robolectric tests,
  including at font scale 2.0; the Accessibility Test Framework in `AccessibilityChecksTest` on a device, at font scale
  1.0 and 2.0. ATF finds nothing under Robolectric, so it cannot run in the JVM tests.

## MA-6 Tests

| Where | What |
| --- | --- |
| `api/src/test` | each call's request and decoding (custom status, unknown fields), each MA-3 row, addresses, OkHttp against MockWebServer |
| `auth/src/test` | RFC 7636 appendix B verifier and challenge, `state`, discovery and issuer check, exchange, refresh, end session, `Session` |
| `app/src/test` | Robolectric: plans and search, plan screen, move (success and refusal), create (success, 422, local check, 409), 401, 5xx with retry, sign-in round trip, wrong `state`, development address, server screen; large text; the screen checks themselves |
| `app/src/androidTest` | ATF and the screen checks over every screen, on a device or emulator |

## Managed configuration (MA-8.3, MD-2)

On a device enrolled in Android Enterprise the app reads its server settings from its managed configuration
(`RestrictionsManager.applicationRestrictions`, read by `ManagedSettings.of`). The keys are declared in
`res/xml/app_restrictions.xml`, which the manifest names (`android.content.APP_RESTRICTIONS`), so a management console
can show them.

| Key | Field | Example |
| --- | --- | --- |
| `service_url` | Service address | `https://portfolio.example.org` |
| `issuer` | Sign-in issuer | `https://login.example.org/realms/portfolio` |
| `client_id` | Client ID | `portfolio-mobile` |
| `redirect_uri` | Redirect URI | `io.github.projectportfoliomanagement.mobile:/oauth2redirect` |

A value supplied is shown on the server screen with "Set by your organization. It cannot be changed here." and
cannot be edited; whatever reaches the field, the supplied value is what is saved. A key left out, blank or not text is
not supplied, and that field stays the person's. The values are read once, when the app starts; a configuration changed
while the app runs is taken up at the next launch. With a service address and sign-in settings supplied, the server
screen is not shown at all. Where the supplied values change the service address, the issuer or the client id, the
tokens are forgotten at that launch, as for a change the person makes; a new redirect URI alone keeps them. A supplied
value the app would refuse from a person (an address that is not HTTPS or a loopback development address, or, with a
sign-in, a redirect URI with another scheme) is not used: the tokens are forgotten and the server screen opens with
the supplied values locked and the reason shown at once; the fix is in the management service. The person's own saved
settings are kept on the device, so they return if the configuration is later removed. **Change server** on the
sign-in screen still opens the server screen, with the supplied fields locked. Both apps read the same four keys and
behave the same.

A locked field is read-only: it can be focused and read, not changed. Tests: `ManagedSettingsTest` (the rule, the
launch, the locked fields, the restrictions the device supplies under Robolectric, and that the restrictions file
declares exactly the keys the app reads). Not tested: a real management service or a real managed device (MD-5); a
locked field under the accessibility checks on a device.
