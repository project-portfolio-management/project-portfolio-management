# Mobile apps on managed and personal devices

For whoever runs the service and hands the iOS or Android app to staff. It covers how to supply the server settings
from a device-management service, how to distribute the apps, how to end a person's access, and what the apps and the
service do not do. The rules behind it are [`spec/mobile-apps.md`](../spec/mobile-apps.md) MA-2 and MA-8.

**Tested and not.** The managed settings and the backup exclusions below are covered by unit tests in each app. Nothing
here has been tried against a real device-management service, on a real managed device, or with an identity provider's
device-compliance policy (`tasks.md` MD-5). Both apps are version 0.1.0 and unreleased: the project publishes no build
to any store, and there is no hosted build job for them yet. Treat this guide as what the code is written to do.

## One build, two kinds of device

The same build of each app runs on a personal device and on a managed one. A personal device needs no enrolment: the
person installs the app, types the server settings your organization gives them, and signs in through the system
browser. The app asks for no permission beyond network access, no device-administrator right and no device identifier,
and reads nothing of the person's own data (MA-8.2). So a personal device may be asked to install the app and sign in,
and need not be asked for anything else on the app's account.

Minimums: iOS and iPadOS 18.0 (iPhone and iPad); Android 7.0, API level 24 (phones and tablets).

## Supplying the server settings from device management

On a managed device you can supply the four server settings, so that nobody types them and nobody changes them.

| Key | What it is | Example |
| --- | --- | --- |
| `service_url` | The portfolio service's address | `https://portfolio.example.org` |
| `issuer` | Your identity provider's issuer URL | `https://login.example.org/realms/portfolio` |
| `client_id` | The client registered for the app at the identity provider | `portfolio-mobile` |
| `redirect_uri` | The redirect URI registered there | `io.github.projectportfoliomanagement.mobile:/oauth2redirect` |

All four are text. The keys are the same on both platforms.

- A key you supply is shown on the app's server screen as "Set by your organization. It cannot be changed here." and
  cannot be edited.
- A key you leave out stays the person's to enter. You may supply only the service address, for example.
- With the service address and the sign-in settings supplied, the app opens at sign-in, not at the server screen. The
  person can still open the server screen with **Change server**, where the supplied fields are locked.
- The app reads the configuration when it starts. A change you push is taken up the next time the app is launched.
- If a change moves the app to another service, issuer or client, the app forgets the old tokens at that launch and the
  person signs in again. A new redirect URI alone does not sign anyone out.
- The app checks a supplied value as it checks a typed one. The service address and the issuer must start with
  `https://` (a development address on the device itself may use `http://`), and, with a sign-in, the redirect URI must
  keep the scheme `io.github.projectportfoliomanagement.mobile`. A value that fails is not used: the app forgets the
  tokens and opens the server screen with the value locked and the reason shown, and stays there until the
  configuration is corrected. What the person had saved before is kept, and returns if you remove the configuration.
- Leave `redirect_uri` out unless you registered something other than the default.

**iOS and iPadOS.** Supply the keys as the app's managed app configuration (the dictionary the system delivers under
`com.apple.configuration.managed`). As a property list:

```xml
<dict>
    <key>service_url</key>
    <string>https://portfolio.example.org</string>
    <key>issuer</key>
    <string>https://login.example.org/realms/portfolio</string>
    <key>client_id</key>
    <string>portfolio-mobile</string>
</dict>
```

**Android.** Supply the keys as the app's managed configuration (Android Enterprise). The app declares them in its
restrictions file, so a management console that reads it lists the four fields with their titles. As JSON, the form
several consoles accept:

```json
{
  "service_url": "https://portfolio.example.org",
  "issuer": "https://login.example.org/realms/portfolio",
  "client_id": "portfolio-mobile"
}
```

How to enter these in a particular management product is that product's documentation, not this guide's.

## Distributing the apps

You build and sign each app yourself, from this repository, under your own developer accounts; the build commands are
in each app's `README.md`. For a private distribution, the usual routes are a custom app through Apple Business
Manager for iOS and iPadOS, and a private app in managed Google Play for Android. Both are packaging: the app behaves
the same however it was installed. The application identifier and the redirect scheme are
`io.github.projectportfoliomanagement.mobile`; if you change the identifier for your own signing, the redirect scheme in
the app and the redirect URI at your identity provider must change with it, and that is a change to the source.

## What is on the device

The app keeps two things: the sign-in tokens and the server settings. It stores no plan or task data, keeps no cache of
answers on disk, and writes nothing else (MA-2, MA-8.8).

- **iOS and iPadOS:** both are Keychain items that are readable after the first unlock, stay on this device only, and
  are not offered to iCloud Keychain. They are in no backup that another device can restore.
- **Android:** the tokens are encrypted with a key held in the Android Keystore; the tokens and the settings are in
  private preference files. Backup is off, and cloud backup and device-to-device transfer exclude everything the app
  keeps.

Removing the app, or a management service removing its data, leaves nothing of the service's records behind.

## Ending a person's access

The app holds no credential of its own. To end access for a lost, stolen or surrendered device, or for a person who
has left:

1. Revoke the person's sessions and refresh tokens at your identity provider, or disable the account.
2. The app's next token refresh is refused, and the app signs out and says the session ended.
3. An access token already issued stays valid until it expires. Keep access-token lifetimes short at the provider; the
   service checks the token on every call and does not keep a list of revoked ones.
4. On a managed device you may also remove the app or its data. That is tidy, not the control: step 1 is.

## What the service does not do

- **It does not tell a managed device from a personal one.** The app sends no claim about the device, and the service
  decides every call by its token alone (MA-8.6). To allow only managed or compliant devices, use your identity
  provider's policy, which acts at the sign-in in the system browser. Whether your provider's device policy works with
  this sign-in has not been tried here; test it in your deployment before relying on it.
- **It does not enrol, locate, lock or wipe a device.** Those are your management service's.
- **It does not push certificates or single-sign-on extensions,** and has not been tried with ones a management
  service pushes.
- **It has no second factor of its own.** Multi-factor authentication and conditional access are enforced at your
  identity provider or nowhere ([sign-in guide](sign-in-with-entra.md)).

## Before you rely on it

Try one managed device and one personal device per platform and write down what happened: the devices and
operating-system versions, the management service, the identity provider and its policy, that the supplied settings
were locked, that a revoked session signed the app out at the next refresh, and that the personal device showed no
permission prompt. That record is `tasks.md` MD-5, and it does not exist yet.
