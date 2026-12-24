# Sign in with Microsoft Entra ID

People can sign in with their organization's Microsoft Entra ID account through
OpenID Connect (OIDC). This guide says which routes exist, which one is tested,
how to set each side up, and what the test proves.

## Choose a route

```text
Route A (tested end to end): Keycloak brokers Entra
  browser -> front-end -> Keycloak realm -> Microsoft Entra ID
                |              |
                |              +--> issues the token --> API verifies it (Keycloak verifier)
                +--> sends the token as the bearer

Route B: Entra directly, with no Keycloak (possible, not tested with Entra)
  browser -> front-end -> Microsoft Entra ID --> issues the token --> API verifies it (OIDC verifier)
  See "Entra without Keycloak".

Route C: the authentication service federates Entra  (the "Sign in with SSO" button)
  Configured in that service, not in this repository; documented there, not tested here.
```

**Use route A** unless you have a reason not to run Keycloak: it is the one whose whole
chain is tested. There the API checks each token with the Keycloak verifier: signature
against the realm's keys, issuer `{url}/realms/{realm}`, required audience, verified
e-mail, and an explicit role map to access attributes. Entra becomes Keycloak's upstream
identity provider; Keycloak is what the API trusts.

## Route A, step by step

### 1. Register the application in Microsoft Entra

In the Entra admin center: **Applications, App registrations, New registration**.

| Setting | Value |
|---|---|
| Supported account types | **Single tenant** (your organization only) |
| Redirect URI (type **Web**) | `https://<keycloak-host>/realms/<realm>/broker/entra/endpoint` |
| Certificates and secrets | a client secret (or a certificate) for Keycloak to use; note its expiry |
| API permissions | Microsoft Graph delegated `openid`, `profile`, `email` (and `offline_access` if Keycloak should refresh) |
| Token configuration | add the optional claims `email` (and `given_name`, `family_name` if you want names filled in) |
| App roles | create roles such as `Portfolio.Editor` and `Portfolio.Admin` (allowed member types: Users/Groups) |
| Enterprise application, Users and groups | assign the people (or groups) to the roles; turn on **Assignment required** so unassigned people cannot sign in at all |

Note the **Directory (tenant) ID** and **Application (client) ID**. Use the
tenant-specific authority; do not use `common` or `organizations`, whose
discovery documents carry a `{tenantid}` template and whose tokens name
varying issuers.

> **Groups instead of app roles.** Group membership appears in the token as
> `groups` (object ids). A user in more than about 200 groups gets a "groups
> overage" pointer instead of the list, which silently drops roles. Prefer app
> roles for access decisions.

### 2. Configure Keycloak

Create a realm (here `mxi`) and add the Entra identity provider. A complete,
tested example is
[`tests/fixtures/keycloak/entra-broker-realm.json`](../project-portfolio-management-service-with-rust/tests/fixtures/keycloak/entra-broker-realm.json).

**Identity provider** (alias `entra`, provider **OpenID Connect v1.0**):

| Setting | Value |
|---|---|
| Discovery / authorization URL | `https://login.microsoftonline.com/<tenant-id>/oauth2/v2.0/authorize` |
| Token URL | `https://login.microsoftonline.com/<tenant-id>/oauth2/v2.0/token` |
| JWKS URL, **Validate signatures** on, **Use JWKS URL** on | `https://login.microsoftonline.com/<tenant-id>/discovery/v2.0/keys` |
| Issuer | `https://login.microsoftonline.com/<tenant-id>/v2.0` (Keycloak then rejects an ID token from any other issuer) |
| Client ID, client secret, client authentication | from step 1; **client secret sent as post** |
| Scopes | `openid profile email` |
| **Use PKCE**, method | on, `S256` |
| **Trust email** | **on** (see below) |
| Disable user info | on (the ID token carries what is needed) |
| Sync mode | **force**, so roles follow Entra on every sign-in |

**Trust email.** Entra's ID token has no `email_verified` claim, and the API
requires a verified e-mail whenever a token carries one. Turning on *Trust email*
tells Keycloak to treat Entra's address as verified. That is correct for a
**single-tenant** registration whose directory you control; do not turn it on for
a multi-tenant or personal-account registration.

**A person is the `sub`, not the address.** The service keys a caller on the token's `sub` and uses the e-mail only for display
and audit; two tokens with one address and different `sub` are two callers (`tests/identity_key.rs`). The issuer is a single
configured value, so a `sub` from another issuer is refused at verification, not keyed apart. Not decided here: the `acrs`
step-up claim, a Conditional Access choice of the deployment.

**Role mappers** (identity provider, Mappers, type *Claim to Role*, sync mode
force): `claim: roles`, `claim value: Portfolio.Editor`, `role: editor`; and
`Portfolio.Admin` to `root`. These are the only route from an Entra role to a
Keycloak role: an Entra role with no mapper grants nothing.

**Client** (what the front-end and the API see): a **public** client `mxi-web`
with the standard flow, **PKCE `S256` required**, valid redirect URI
`https://<app-host>/signin/oidc/callback`, and an **audience mapper** so access
tokens carry `aud` = `mxi-api`. (The API requires at least one accepted audience.)

### 3. Configure the API

The container image is built with the `keycloak` feature. Set (in the Compose stack, in [`.env.service`](deployment.md#settings-in-the-compose-stack)):

| Variable | Value |
|---|---|
| `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_URL` | `https://<keycloak-host>` (https only; loopback excepted) |
| `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_REALM` | `mxi` |
| `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_AUDIENCES` | `mxi-api` (comma-separated; must not be empty) |
| `PROJECT_PORTFOLIO_MANAGEMENT_KEYCLOAK_ROLE_MAP` | `{"editor":{"access":["write"]},"root":{"access":["admin"]}}` |

With this, `editor` can read and write, `root` can also delete and merge, and a
signed-in person with no mapped role can read only (the default policy). Login
stays enforced; a service with enforcement on and no verifier refuses to start.

### 4. Configure the front-end

In the Compose stack these go in `.env.ui`.

| Variable | Value |
|---|---|
| `PUBLIC_OIDC_DIRECT_ENABLED` | `true` |
| `PUBLIC_OIDC_DIRECT_PROVIDER` | `Microsoft Entra ID` (the name on the sign-in button) |
| `OIDC_ISSUER` | `https://<keycloak-host>/realms/mxi` |
| `OIDC_CLIENT_ID` | `mxi-web` |
| `OIDC_IDP_HINT` | `entra` (skips Keycloak's own chooser and goes straight to Entra) |
| `OIDC_SESSION_HOURS` | `8` (hard limit; the access token is refreshed inside it) |
| `OIDC_SESSION_STORE`, `REDIS_URL` | `memory` (default): sessions live in the front-end process, so run one replica or use sticky sessions, and a restart signs everyone out. `redis`: sessions live in Redis (`REDIS_URL=rediss://:password@host:6379/0`), so any replica serves any request and a restart signs nobody out. **Sessions hold the identity provider's tokens: use `rediss://` and a password, and keep Redis off the public network** (the server warns about a non-local `redis://`). If Redis is unreachable pages appear signed out, requests are answered `503` and nobody can sign in, until it is back; signing out then clears the browser's cookie, but the stored session stays until its end; it is a dependency of sign-in. The Redis user must be allowed `EVAL` (the store's scripts compare a session before they change it) and the keys `ppm:*`, otherwise no token is refreshed and the log says `no access token for a request`; no cluster mode. Set `PPM_DEPLOYMENT_ID` to the service's name for the deployment: it becomes part of every key (`ppm:<name>:sess:…`), so another deployment given the same Redis by mistake sees none of these sessions; without it the server warns when it starts. Setting or changing it signs everyone out once. Starting a sign-in is capped at 600 a minute for the whole deployment |
| `OIDC_IDLE_MINUTES` | `30`: sign out after this long without a request (sliding); `0` turns it off. The person lands on the sign-in page with a sentence saying why |
| `OIDC_END_SESSION` | `true` to also end the Keycloak session on sign-out (register the post-logout address in Keycloak first) |
| `OIDC_REDIRECT_URI` | only if the public address differs from what the server sees behind a proxy |

The sign-in page then shows **Sign in with Microsoft Entra ID**. See
[`.env.example`](../project-portfolio-management-ui-with-svelte/.env.example).

## What the front-end does

The server side of the front-end is the OIDC client. It starts the
authorization-code flow with **PKCE (S256)**, a random `state` and `nonce`, and
the exact redirect address; remembers them on the server, bound to the browser by
a short-lived `HttpOnly` cookie; and on the callback requires the `state` to match
**both** the cookie and a pending login (single use), exchanges the code with the
PKCE verifier, and **verifies the ID token itself** (RS256 only; signature
against the provider's keys; issuer, audience, expiry, not-before, nonce; and the
tenant if `OIDC_TENANT_ID` is set). The tokens stay on the server. The browser
holds one random, `HttpOnly`, `Secure`, host-locked cookie. Requests to the API go
through the same-origin proxy, which adds the access token as the bearer and
refreshes it shortly before it expires; if the provider refuses, the person is
signed out. If it cannot answer for now, the session is kept and requests are
answered `503` until it can.

**Limit.** By default sessions are held in the front-end process's memory. A
restart signs people out (one click to sign back in), and several front-end
instances need sticky sessions or the shared store (`OIDC_SESSION_STORE=redis`),
where they also share one token refresh per session.

## Entra without Keycloak

The API can verify the tokens of any OpenID Connect provider with standard discovery whose access tokens are signed JWTs with an audience
(`PROJECT_PORTFOLIO_MANAGEMENT_OIDC_ISSUER`, see "OpenID Connect tokens" in the
[deployment guide](deployment.md#settings)). Entra is such a provider, so Keycloak is not required.
**Nobody has tried this with Entra**: `tests/oidc_provider.rs` proves the API's half with a plain provider and
`oidc-signin.spec.ts` the front-end's half with a mock. No row below has been tried. What differs from route A is below. On 23 December 2026
the first row's token version and app roles, and that `sub` differs for each registration, were read in Microsoft's documentation
([app manifest](https://learn.microsoft.com/en-us/entra/identity-platform/reference-microsoft-graph-app-manifest),
[app roles](https://learn.microsoft.com/en-us/entra/identity-platform/howto-add-app-roles-in-apps),
[access token claims](https://learn.microsoft.com/en-us/entra/identity-platform/access-token-claims-reference)). The rest is from general knowledge of Entra:

| Where | What it needs |
|---|---|
| Entra, the API's app registration | *Expose an API* with a scope (for example `access`), and `requestedAccessTokenVersion`, under `api` in the manifest, set to `2` (older texts call it `accessTokenAcceptedVersion`). Without it Entra issues v1.0 tokens, whose issuer (`sts.windows.net`) is refused. **Define the app roles here** (`Portfolio.Editor`, `Portfolio.Admin`) and assign people to them in *this* registration's enterprise application: an access token carries the roles of the API it is for, not those of the front-end's registration |
| Entra, the front-end's registration | the redirect address `https://<app-host>/signin/oidc/callback`, of type **Web**, a client secret, and permission for the API's scope |
| API | `…_OIDC_ISSUER=https://login.microsoftonline.com/<tenant-id>/v2.0`; `…_OIDC_AUDIENCES=<the API's client id>`; `…_OIDC_ROLE_MAP='{"Portfolio.Editor":{"access":["write"]},"Portfolio.Admin":{"access":["admin"]}}'` (`roles` is the default claim) |
| Front-end | `OIDC_ISSUER` the same address; `OIDC_CLIENT_ID` and, as Entra asks a *Web* registration for one, `OIDC_CLIENT_SECRET`; `OIDC_TENANT_ID`; `OIDC_SCOPES="openid profile offline_access api://<the API's client id>/access"`. Without the API's scope, Entra issues a token for Microsoft Graph, which the API refuses |

Leave the optional claim `email` out of the API's access token. Entra sends no `email_verified`, and the API refuses an e-mail that is not marked as
verified. Entra's `sub` is different for each app registration, so a new registration makes everybody a new person to the service, and so does a
change between this route and route A.

## What is tested

| Test | Proves | Run |
|---|---|---|
| `tests/e2e/oidc-signin.spec.ts` (7 browser tests, mock Entra-compatible provider and API) | the whole round trip signs the person in with PKCE; tokens never reach the browser; a short-lived token is refreshed; cancelling shows a sentence; a person from another tenant, a forged `state` and a replayed code are refused; sign-out ends the session here and at the provider; the page passes the WCAG 2.2 AA audit | `pnpm exec playwright test tests/e2e/oidc-signin.spec.ts` |
| `tests/unit/oidc.test.ts` | ID-token validation (signature, algorithm confusion, issuer, audience, nonce, expiry, tenant), PKCE, discovery checks, safe return paths, the session store and refresh | `pnpm exec vitest run tests/unit/oidc.test.ts` |
| `tests/keycloak_entra_broker.rs` (real Keycloak in a container, mock Entra) | Entra sign-in **through a real Keycloak** ends in an access token that the real API guard accepts, with Entra's `Portfolio.Editor` role mapped to write access, a person without a role read-only, PKCE enforced on the provider leg, and a tampered token refused | `cargo test --features keycloak --test main keycloak_entra_broker:: -- --ignored` (needs Podman; see the test's header) |

**Not tested against real Entra.** The provider in the tests follows Entra's
documented v2.0 shapes but is not Microsoft's service. Before go-live, run the
checklist below once with a real tenant.

### Go-live checklist (real tenant)

1. Sign in as a person assigned `Portfolio.Editor`: you can read and write.
2. Sign in as a person assigned no role: you can read, not write.
3. Remove the person's assignment in Entra; with *Assignment required* on, sign-in is refused.
4. Sign in with an account from another tenant: refused.
5. Conditional Access and MFA, if you use them, apply at the Entra step. The service has no second factor of its own
   and takes no password: it accepts the token your provider issued, so multi-factor authentication and conditional
   access are enforced there or nowhere (a test, `tests/no_passwords.rs`, keeps a password or a built-in account out
   of the service; supplier assurance SA-3).
6. Change a person's role in Entra and sign in again: access follows (sync mode *force*).
7. Sign out; confirm the API refuses the old session; confirm the audit log names the person.

## Troubleshooting

| Symptom | Likely cause |
|---|---|
| Entra shows `AADSTS50011` | the redirect address registered in Entra differs from Keycloak's broker endpoint, character for character |
| `AADSTS700016` | the client id is wrong, or the app is not in this tenant |
| Back at the sign-in page with "Sign-in did not complete" | read the front-end log line `oidc sign-in refused: <reason>` (`state`, `id_token`, `issuer_mismatch`, `token_endpoint`...); the reason is never shown to the user |
| Back at the sign-in page with "The sign-in service cannot be reached" | the provider or Redis did not answer: read the front-end log line `oidc sign-in not started: <reason>` or `oidc sign-in not finished: <reason>`; it says which step failed. An issuer other than the one set also gives the first line |
| Signed in but cannot write | no role mapper matched: check the Entra assignment, the `roles` claim in a token, the mapper's claim value, and `KEYCLOAK_ROLE_MAP` |
| API answers `401` after a successful sign-in | audience missing (`aud` must contain a value in `KEYCLOAK_AUDIENCES`), issuer host differs from `KEYCLOAK_URL`, or the e-mail is not verified (turn on *Trust email* for a single-tenant app) |
| Requests answered `503`, and `no access token for a request` in the front-end log | the provider or Redis does not answer; the line says which step failed |
| Signed out every few minutes | the access token cannot be refreshed: add `offline_access` to the scopes and check the refresh-token lifetime |
