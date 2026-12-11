# Health-check scope for testers (SA-17)

A test plan for a CHECK or CREST tester asked to check this service's access control before a health or government
deployment. It names the roles, what each may and may not do, and the cases most worth trying. It is a scope, not a
report: nothing here says a test has been run or passed. The rules it tests are in the root specification (NFR-12 to
NFR-21) and `spec/supplier-assurance.md` (SA-R3 to SA-R5); the service enforces them in `src/auth/areas.rs`,
`src/controllers/plan_access.rs`, `src/controllers/guests.rs` and `src/controllers/break_glass.rs`.

## The test deployment

- **One deployment for the engagement, with no real data.** Start the `api` service of `compose.yaml`
  (`operations/deployment.md`), whose `APP_ENV` is `production`, so the guards are those a customer runs. Not the
  `dev-insecure` profile, and not a development or test environment: those turn login off or add test-only behaviour.
- **Tokens.** The service signs nobody in; it verifies PASETO v4.public tokens against published keys (SA-R3). For the
  engagement, generate a fresh Ed25519 key pair, give the service its public half (`PPM_PASETO_KEYS` in `compose.yaml`),
  and mint one token per role below with the attributes it lists and the issuer and audience the service expects
  (`PPM_TOKEN_ISSUER`, `PPM_TOKEN_AUDIENCE`). Do not use the published demonstration key (`scripts/demo/token.mjs`):
  anyone can sign with it.
- **Seed data.** `scripts/seed-demo.mjs` (`operations/demo.md`) writes a portfolio to test against. Add at least one
  private plan with one member, one plan with a live guest grant, and cost rates for two people.
- **Interfaces.** The REST API under `/api` (`/api-docs/openapi.json` lists every route), and the operator interface,
  whose server holds the session and calls the API with the person's token. The mobile apps call the same API.

## Roles to test

| Role | Token attributes | May | Must not |
| --- | --- | --- | --- |
| Reader | none beyond the default policy | read plans that are not private | write where the policy says no; read cost rates or per-person costs; see a private plan exist |
| Writer | `access=write` | create and edit plans and their records | the areas below; another person's private plan |
| Administrator | `access=admin` | everything the areas allow, the auditor trail and evidence pack, data-subject export, access review | write with a read-only or capture scope (the scope wins) |
| Finance | `finance=cost_rates` | cost rates, task costs, labour cost, earned value from cost | other areas, by holding this alone |
| Communications | `comms=publish` | publish, edit and retract announcements | other areas |
| Private-plan member | named on the plan (`PUT /api/plans/{pid}/access`) | that plan, in every list and total | other private plans |
| Guest | `role=guest` and a live grant on one plan | the narrow set of reads the grant allows, with people masked | any other plan, search, reports, or anything after the grant expires or is revoked |
| Read-only integration | `scope=readonly` | read what its other attributes allow | any write, delete or destructive request, an administrator included |
| Capture integration | `scope=capture` | read, and `POST` only status updates, lessons and comments | any other write |
| Break-glass | `breakglass=eligible` | open one private plan for up to four hours with a reason and a named witness | keep access after expiry or revocation; act unaudited |
| Calendar feed | the feed address from `POST /api/me/feed-token` | read its owner's own work, read-only | anything else; work after the token is revoked |

**Supplier support grants are not built.** SA-R4 asks for a support grant that a customer administrator approves and
that expires; today break-glass is the only time-limited grant, and it is self-granted with a witness (SA-4, open). Test
break-glass as it is, and record the missing support grant as a finding against SA-R4, not as a pass.

## Cases most worth trying

1. **A private plan does not exist for a non-member.** Every route under `/api/plans/{pid}/…` answers `404`, the same as
   for a plan that does not exist. Try a braced, upper-case, percent-encoded and `urn:uuid:` form of the pid. Check that
   lists, search, duplicate checks and every cross-plan total (`/api/at-a-glance`, `/api/executive/…`,
   `/api/financials/…`, `/api/capacity`) leave it out entirely, not only its name.
2. **The areas cannot be opened by the policy file.** With a policy file that allows everything, a token without the
   area's attribute still gets `403` from finance, communications writes, data-subject export and access review.
3. **A scope only narrows.** An administrator token with `scope=readonly` or `scope=capture` is refused every write the
   scope does not list, including a `POST` that only reads unless the route is classed as a read.
4. **A guest is confined to live grants.** After expiry or revocation the guest gets `404`, at once. A guest cannot
   reach tasks, risks or allocations (they name people), search, or a report.
5. **Per-person money is the finance area's.** A reader of a plan cannot read per-person rates or the cost of a person's
   time, from the plan, the task, the earned-value views or an export (SA-R5).
6. **Every refusal and every privileged read is recorded.** Break-glass requests, exports and the auditor's reads each
   leave an audit row (`GET /api/plans/audit/recent` as an administrator); a refused request is counted in
   `http_requests_total` without its path (OA-8).
7. **No way in without the identity provider.** No route takes a password or a secret, and no route mints a credential
   other than the calendar-feed token (`tests/no_passwords.rs`). Tokens with a wrong key, a wrong issuer or audience,
   an expired `exp` or a tampered footer are refused.
8. **The usual web checks.** Headers and CSP on the operator interface (`src/lib/security-headers.ts`), cross-site
   writes refused by the interface's proxy, rate limits, request size limits, and injection through every text field
   and query parameter.

## Out of scope here

- The identity provider: multi-factor authentication, conditional access and the account lifecycle are its own (SA-R3).
- Infrastructure: the host, the database server, backups and the cloud console (SA-O5).
- The workforce-service bridge, unless the engagement includes that service (`operations/wpm-bridge.md`).

## After the test

Findings go to the supplier under `SECURITY.md`. A finding against a rule above is a defect in the rule's enforcement;
a finding the rules do not cover is a gap in the specification and goes to `tasks.md` with the rule it needs.
