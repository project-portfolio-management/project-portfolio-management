# News

Updates for people who follow the project, and a contact for the press. For the
detailed history, see [CHANGELOG.md](CHANGELOG.md).

## 1 January 2027 — Version 0.5.0

Service and web client 0.5.0 fix bulk imports that erased or overwrote plans, search for long Chinese and Japanese
names, the Smart Score, capacity commitments, and other faults found by the audit of 31 December 2026. Some fixes are
partial, and some findings of the audit are still open.

Several behaviours change. Run the database migration before starting the new service, and read
[Upgrading to 0.5.0](operations/upgrade-and-migration.md#upgrading-to-050). Critical-chain scheduling for overlapping
or part-time work still needs review (AU-213 and AU-214). Non-English text remains machine-written and not reviewed.

## 27 December 2026 — Version 0.4.4

Service and web client 0.4.4 supersede `v0.4.3` with the release-workflow fix allowing Podman's registry login to
supply credentials to GHCR build-provenance attestation. Application code is unchanged from `0.4.3`; `domain` stays at
`0.4.1` and `matcher` at `0.3.1`.

Check for old queued bulk jobs before upgrading from `v0.4.1` (the worker runs by default). Critical-chain scheduling
for overlapping or part-time work still needs review (AU-213 and AU-214).

## 27 December 2026 — Version 0.4.3

The web client now asks for a fresh preview after a what-if edit and rejects currency amounts that
would require rounding. Concurrent changes to funding and scenario costs are checked before saving.
The service also guards against duplicate exception notices and overlapping scheduled jobs.

The container starts a worker by default. Check for old queued bulk jobs before upgrading.
Critical-chain scheduling for overlapping or part-time work still needs review (AU-213 and AU-214).

## 26 December 2026 — Version 0.4.2

The service and web client move to 0.4.2 (with `domain` 0.4.0) with rootless Podman `FROM scratch` OCI images,
`*_FILE` secret mounts, and anchors/scans through Syft and Grype. The service image now runs the background job worker
by default (`start --all`, AU-212) — inspect `bulk_jobs` for old `queued` rows before upgrading. Scenarios with costs
outside the cap currency are now infeasible and refused at commit (AU-211), economic viability counts same-period
recovery as paid back (AU-108), CI enforces per-crate Rust line coverage floors (OQ-28), and dependencies are updated.

**Known open issues:** do not rely on critical-chain schedules or buffers where a person has overlapping work or is
part-time (AU-213, AU-214).

## 25 December 2026 — Version 0.4.1

When you compare scenarios, the web client now names costs in currencies outside the budget cap.
It clears an old evaluation after a commit or rollback. A plan with an unknown cost no longer
looks free on the efficient frontier. The service also checks totals that could overflow.

Before upgrading, run the [two checks for axa 0.28](operations/upgrade-and-migration.md#upgrading-to-axa-028).
The service can refuse to start if either check fails.

## 24 December 2026: version 0.3.2 on crates.io

Version 0.3.2 of the service is on crates.io, with the fixes that followed the
audit of 22 December: figures in more than one currency, scheduled work that is
tried again when it fails, restores, and a search that finds the plans saved through
every running copy of the service. It has no container image and no GitHub release yet;
the last of those is 0.3.1. Some findings of the audit are still open.

## 20 December 2026: release 0.3.1

Release 0.3.1 of the service, the matcher and the web client is out, with a
container image whose origin is signed, and bills of materials. Since October the project has
gained, among other things, iOS and Android apps (not yet released), pages in
many more languages (machine-written drafts until a speaker reviews them), and
a weekly test that breaks things on purpose.

An audit of this version on 22 December found faults, some of them in figures
and decisions people rely on. [CHANGELOG.md](CHANGELOG.md) says which are fixed;
the fixes are in 0.3.2.

## 10 October 2026: a secure, operable, multilingual release candidate

The project reached a point where it can be run by someone else:

- It **builds from a fresh clone**, has continuous integration, and has a
  tag-driven release workflow.
- It is **secure by default**: login enforced, security headers, rate limiting.
- It ships an **operations pack** (backup and a tested restore, stated recovery
  targets, an upgrade guide, a runbook) and an **information governance pack**
  (a starting point for a data protection impact assessment, retention schedule
  and accessibility statement).
- It supports **sign-in with Microsoft Entra ID** through OpenID Connect.
- Every page can be shown in **Welsh**. This is a draft awaiting a professional
  translator's review, and says so.
- An **issues register** is in; **change requests** are the next feature.

What it is not yet: audited by a third party, load-tested, or released as 1.0.
See [BENCHMARKS.md](BENCHMARKS.md) and [AI_STATEMENT.md](AI_STATEMENT.md).

## What we are asking for

Feedback on the questions in [RFC.md](RFC.md), a Welsh-language reviewer, and
organizations willing to try it and say what broke.

## Contact

| | |
|---|---|
| Maintainer and press contact | Joel Parker Henderson, joel@joelparkerhenderson.com |
| Security reports | [SECURITY.md](SECURITY.md) (private) |
| How to contribute or fund the work | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Licence and custom terms | [LICENSE.md](LICENSE.md) |
