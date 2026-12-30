# Supplier assurance for a managed, hosted deployment (proposed 2026-11-20)

> **Status: proposed. What is built says so under its rule; the rest is not.** Tasks are in [`tasks.md`](../tasks.md). The decisions
> SA-D1, SA-D3 and SA-D4 belong to the owner; SA-D2 is decided (OIDC only). The first buyer in view is NHS Wales, so the names here are NHS Wales names, but
> every software requirement applies to any deployment.

## What it is for

A supplier that hosts this service in a UK cloud, supplies it under a licence and supports it for a health board, trust or
Digital Health and Care Wales (DHCW) becomes the **data processor** under UK GDPR Article 28. It is also a **third-party
supplier**. The buyer assesses the supplier's organization as well as the open-source project. This spec separates three
kinds of requirement:

- **what the software must do** (SA-R1 to SA-R13), which this repository can build and test;
- **what the supplier must be or hold** (SA-O1 to SA-O9), such as contracts, certificates, vetting and tests by a third
  party. No commit can meet these;
- **what the buyer keeps** (the shared-responsibility matrix below).

The first source was a pasted procurement briefing on NHS Wales supplier onboarding. On 12 December 2026 it was checked
against the primary documents (SA-20; "Sources read" below), and the obligations below now say where the briefing was
wrong or went further than the sources. The current NHS Wales services terms (version 4, 2023) were **not** read; the
2018 edition was. Read version 4 before quoting contract terms to a buyer.

## This is not an HR system

The briefing was written for an HR application that holds sickness, disciplinary and pay records. **This service holds
none of those.** People are opaque references (§12.3), and the workforce service holds personal detail (§2.0, §8.5a).
What comes closest here:

| Briefing's category | Nearest data here | Where |
| --- | --- | --- |
| Pay | Cost rates per person (`cost_rate_tables.person_ref`, `cost_rates.per_hour_minor`) and the costed time stored with each entry (`time_entry_costs`) | PJ-2. Rates sit in the finance ABAC area and are never shown to guests |
| Sickness and absence | Work calendars (weekdays and holidays). A person's absence reason is **not stored** | `work_calendars` |
| Disciplinary | Nothing. Free text (issue text, time-entry notes, lessons) could carry it, which operator guidance forbids | §12.1 |
| Performance | Per-person time and utilization (`time_entries.actor_ref`), served only under the five obligations of `spec/time-based-analysis.md` | |

So the briefing's "field-level RBAC for sickness, disciplinary and pay" becomes two requirements here. Per-person rates
and costs must be separated from what plan roles can read (SA-R5), and special-category HR fields must never be added
(SA-R6).

## Software requirements

Each requirement states what is already true, checked against the code on 2026-11-20, and what is missing.

- **SA-R1 — Single tenant per deployment.** One deployment serves one customer organization, with its own database, its
  own artifact store and its own backups. No table has a tenant column, and none may gain one. A supplier serving several
  customers runs several deployments. *Built (SA-1, 2026-11-20):* `no_table_has_a_tenant_column` in
  `tests/migrations.rs` reads every column of the migrated schema and fails on a tenant, customer or account
  discriminator (`tenant`, `tenant_id`, `customer_id`, `organization_id`, `account_id` and similar). The only exception
  is axa's outbox `tenant` on `axa_outbox_events` and `axa_outbox_owed` (migration 114), and a second test fails if the
  service ever fills it. `organization_pid` is allowed, because an organization here is a delivery partner within the
  one customer. The deployment guide states the rule. SA-R13 makes sure each service opens its own customer's database.
- **SA-R13 — One customer, one database: the service knows which database is its own.** When a supplier hosts several
  customers, only the `DB_URL` setting ties a running service to its database. A configuration copied from the wrong
  deployment, or a typing mistake in a deploy script, could start customer B's service against customer A's database.
  Customer B's staff would then read and change customer A's plans, people references, time and costs. SA-R1 keeps the
  data of different customers apart. SA-R13 makes sure each service opens the right database. The rule:
  1. Each deployment is given a name with `PROJECT_PORTFOLIO_MANAGEMENT_DEPLOYMENT_ID`, for example `acme-example`: 1
     to 63 lowercase letters, digits and hyphens, starting with a letter. Any other value stops the start.
  2. **First start.** The database has no name yet. The service writes the configured name into a new one-row table,
     `deployment` (`id` fixed at 1, `deployment_id`, `recorded_at`), writes an audit row, then starts as normal.
  3. **Every later start.** The service compares the configured name with the stored one before it runs a migration,
     starts a scheduled job or relay, or serves a request. If they are equal it starts. If they differ, it **refuses to
     start**. It exits non-zero with an error that names both values and the database host and name, but not the
     password. It reads no other row and writes nothing.
  4. **Name not set.** In production (NFR-12) the service refuses to start. In development and test it starts with a
     warning and writes no name, so local and CI databases need no setting. *Built (2026-11-20):* rules 1 and 4, in
     `src/deployment_id.rs`, checked by `start`, `task` and `check`; production and any environment not set up for
     development refuse a missing name, and every environment refuses a malformed one.
  5. **Renaming** is deliberate. An operator task (`cargo run -- task deployment_rename`) takes the old and the new name,
     changes the row only when the old name matches, and writes an audit row. No HTTP route can read or change the name.
  A database restored from a backup keeps the name, which is correct: it holds the same customer's data. A restore into a
  scratch database for the restore drill needs the same setting, or development mode. **Built (2026-11-30, SA-21):**
  migration `20261130000121_deployment_identity` (`deployment` table), `deployment_id::verify_or_bind` (rules 2 & 3,
  checked in `App::run` before migrations, jobs, relay and routes; password redacted via `safe_db_label`), and the
  `deployment_rename` CLI task (`src/tasks/deployment_rename.rs`, rule 5). Tested on
  PostgreSQL 19 (`tests/deployment_identity.rs`): first start, match, mismatch, two first starts at once, an upgrade of a
  database from before names, and two customers' databases, where the program of one is refused by the other's for
  `db migrate`, a task and `start`, with nothing migrated or written (the job queue makes its tables only after the check). `compose.yaml` has no default name (PR-4,
  2026-12-19). Limits: a
  database that existed before this check is named by the first start after the upgrade, so that start trusts its
  configuration. The operator should check that start by hand. The check also cannot catch two deployments given the
  same name. The deployment guide states that names are unique per supplier.
  6. **In Redis (built 2026-12-19, SA-21).** Every key the service writes is `ppm:<name>:…`, and every key of the operator interface's session
     store too when its `PPM_DEPLOYMENT_ID` is set, so two deployments given one Redis by mistake read nothing of each other. The interface
     only warns when the name is unset. This keeps mistakes apart, not an attacker: whoever holds one Redis password can read every key in it.
- **SA-R2 — Data stays where it is put.** The service makes no outbound transfer of its own (§12.3). Every outbound target
  is set by the operator: webhooks, the WPM bridge, the email relay, the event relay, the virus-scan hook and the OIDC
  issuer. Strict mode (NFR-21, `sinks.rs`) holds operator targets to public `https` addresses. It does not hold them to a
  region. **Built (SA-2, 2026-11-23):** `operations/deployment.md` § Outbound hosts lists every setting of the service
  and the operator interface that names an outbound host, and the settings named like hosts that are not contacted. A
  supplier can go through it to show the buyer that each host is in the UK or belongs to the buyer. The test
  `outbound_hosts` fails on a host setting the list does not name, or a row nothing reads. Destinations people add
  themselves (notification sinks) are not settings; the guide says how to stop delivery to them. *Limits:* the scan finds
  settings by their endings (`_URL`, `_ENDPOINT`, `_ADDR`, `_HOST`, `_ISSUER`) plus three named by hand; a host setting
  named otherwise is missed. The scripts in `scripts/` are not scanned.
- **SA-R3 — No local passwords and no vendor backdoor.** The service keeps no passwords and has no built-in account. Every
  caller is a verified token from the configured identity provider (NFR-5, NFR-18), and the service will not start in
  production with login off (NFR-12). Built 2026-12-11 (SA-3): `tests/no_passwords.rs` fails when a request or
  response names a password or a secret, when a route that looks like a sign-in or hands out a credential is not on its
  short list (today a caller's own calendar-feed token, and its two revocations), or when a subject identifier or an
  address is written into `src/auth`; the Entra ID guide says multi-factor authentication and conditional access are
  enforced at the provider. The test reads names and source text: it does not prove that no code path grants access
  another way. NADEX is reached through Entra ID or a Keycloak realm. **OIDC only; SAML 2.0 is not
  supported** (SA-D2, decided 2026-11-21): a SAML-only provider is brokered, for example by a Keycloak realm, until a
  customer needs SAML and cannot broker it.
- **SA-R4 — Supplier support access is granted, limited in time and recorded.** A support engineer acting in the
  application gets access only through a grant that a customer administrator approves. The grant names its reason and
  expires within a stated number of hours. Every request served under it is audited, as break-glass access is today
  (NFR-21). *Today:* break-glass covers private plans only, and it is self-granted with a witness. No grant needs approval
  from a second party who belongs to the customer. *Missing:* a support-grant kind that requires customer approval before it
  takes effect, and an audit-feed view of every request it served (SA-4). Infrastructure access (shell, database, cloud
  console) cannot be controlled by this software. SA-O5 covers it.
- **SA-R5 — Per-person rates and costs separated from plan access.** A token that can read a plan does not, for that
  reason alone, read per-person cost rates or the per-person cost of time. Only the finance area grants those, and a token
  that holds `access=admin` without the finance area does not either. *Today:* plan access alone reads none of them, but for a director pack whose deployment takes actual cost from labour
  (`EVM_AC_SOURCE`), which shows its readers each programme's sum. A census
  looks for stored amounts in what the `GET` routes answer, to the finance area and to a writer, and names the routes it
  cannot read (`tests/finance_gate.rs`, SA-5). *Missing:* an
  administrator still reads them without the finance area, in the export of one person's data too, as FR-41 and the glossary say; which of the two holds is the
  maintainers' decision. Per-person utilization keeps its five obligations.
- **SA-R6 — No special-category HR fields.** No migration adds a column for absence or sickness reasons, occupational
  health, disciplinary matters, grievances or pay grades. The personal-data inventory census (NFR-17) refuses such column
  names, and the inventory states the rule. Built 2026-12-11 (SA-6): the name list and the refusal are in
  `tests/personal_data_inventory.rs`, and the rule is stated in `governance/record-of-processing.md`. It reads column
  names only. Operator guidance on free text
  stays as it is.
- **SA-R7 — Audit trail that shows tampering.** The audit trail is append-only, and the database refuses changes (NFR-21).
  *Missing:* a hash chain over `audit_logs` (`prev_hash`, `hash`) with checkpoints taken by an outside witness, which the
  sibling person and case services already have. The `src/compliance` module records that this is absent. A verify route
  must report the first broken link (SA-7). Reads of per-person rates and costs and of break-glass or support-grant data
  are audited (SA-R4, SA-R5).
- **SA-R8 — Audit export to the customer's SIEM (built 2026-12-19, SA-8; not tried with a real SIEM).** The customer's security information and event management system (SIEM)
  can collect every audit row continuously, without a person running a report. *Today:* `GET /api/auditor/trail` and
  `GET /api/auditor/evidence-pack` are pulled by a person, and their own use is audited.
  `GET /api/auditor/feed?after=&limit=` is for a collector: a read-only token (NC-15) with `audit=feed` reads every row after the id
  it holds, oldest first, in a documented JSON schema ([`operations/audit-feed.md`](../operations/audit-feed.md)). No row may be passed
  over: a page ends before an id that an open transaction may still fill. Retention follows the retention schedule, and the customer's
  SIEM keeps its own copy for as long as its own rules require.
- **SA-R9 — Encryption.** TLS 1.2 or 1.3 at the edge (NFR-5). The service sends `Strict-Transport-Security` (NFR-13).
  Storage encryption (AES-256) belongs to the hosting layer, and backups can be encrypted (NFR-21). The deployment
  guide states which layer encrypts what ([`operations/deployment.md`](../operations/deployment.md), "Who encrypts
  what"; SA-9, 2026-12-11). *Missing:* a decision on **column-level encryption** for per-person
  rates and costs (SA-D3). Handling marks hide data but do not encrypt it (`src/handling_marks.rs`). Column-level encryption
  is **not built**, and it adds key management that the deployer would run.
- **SA-R10 — Exit: a complete structured export.** When the contract ends, the customer receives everything the deployment
  holds, in documented formats. *Done (SA-10, 2026-12-19):* `task deployment_export` writes every table of the database as
  JSON Lines (the exact copy) and as CSV, every stored file, a manifest of counts and SHA-256 digests, and `SHA256SUMS`
  ([`operations/exit.md`](../operations/exit.md)). Five columns that hold credentials, or may, are withheld, and the manifest names them. The tables are read as they were at one moment. A stored file that is missing or damaged
  is named and fails the command, after everything else is written. No route gives the export, and it is audited before it begins. A test reconciles its tables
  and counts with the database. *Not built:* a way to load the export into another deployment, and encryption of it.
- **SA-R11 — Exit: erasure with a record.** After the customer confirms that the export arrived, the supplier destroys every
  copy: database, artifact store, backups and their keys. *Done (SA-11, 2026-12-30):* [`operations/exit.md`](../operations/exit.md)
  documents the erasure-at-exit procedure for Compose and standalone deployments (volumes, backups, staging exports,
  erasure-replay lists, backup encryption keys, and deployment secrets), and `scripts/write-erasure-record.sh` writes a
  dated `0600` erasure record atomically (refusing overwrites and symlinks) with a SHA-256 digest. The software cannot
  certify the destruction of a cloud volume; the record states what the supplier did. *Not built:* automated
  cryptographic signing of the erasure record (the script computes a SHA-256 digest only; operators detach-sign the
  record with their own key if the contract requires a signature).
- **SA-R12 — Retention aligned with the buyer's code.** The retention schedule and the purge task (NFR-21) let the deployer
  set a period for each kind of record. *Done (SA-12, 2026-12-12):* the retention schedule maps each class to the nearest
  entries of the NHS Wales Records Management Code of Practice (2022), and names where the Code asks for longer
  (meeting minutes, controlled documents, major projects). *Missing:* changing the proposed periods is the buyer's;
  legal hold and a transfer to the Place of Deposit are not built (assurance checklist item 14).

## Supplier obligations (outside the code)

These belong to whichever organization supplies the service. The project can supply evidence for some of them (shown in
brackets) but can meet none of them.

- **SA-O1 — Data processing agreement** under UK GDPR Article 28 with the controller. It covers scope, sub-processors and
  breach notice within the contract's period. *Sources:* the NHS Wales services terms (2018 edition) put the processing
  in clause 35 and its details in Schedule 6, and require notice of a personal data breach "without undue delay"
  (35.4(f)) and of information security breaches or near misses "forthwith" (36.1). Neither gives hours: the briefing's
  24 to 48 hours is not in the terms (SA-D4). WIGTK requirement 1.6 lists what the contract must contain (Article 28's
  terms, including sub-processors, end-of-contract handling, audits and inspections). *(DPIA, record of processing and
  data-flow diagram are in `governance/`.)*
- **SA-O2 — The Welsh IG Toolkit.** *Sources:* the WIGTK is a yearly self-assessment, run by DHCW on the Caforb
  platform (the 2026/27 form is due by 31 March 2027). Its guidance has sections marked "not applicable to Third Party
  Contractors", which suggests (an inference, not a statement in the guidance) that a third-party contractor answers a
  reduced form, and an organisation not in its list registers through
  an onboarding form. The briefing's "onboarding through DHCW, completed before go-live" was **not found** in the
  sources: whether a buyer requires a supplier to complete it, and when, is the buyer's to say.
- **SA-O3 — Cyber security certification.** *Sources:* WHC (2017) 025 (4 July 2017, "action required: immediate",
  no review date, and not marked superseded in the circular listings up to 2027) has the buyer rate each supplier
  contract by risk. A supplier storing or processing "greater volumes of, or more sensitive" staff or patient data is
  **Moderate**: Cyber Essentials Plus, recertified at least yearly, with vulnerability testing by a qualified external
  tester. **High** (bulk sensitive personal data, or a contract essential to key clinical capability) adds evidence of
  working towards ISO/IEC 27001 (2013 in the circular), not holding it. The buyer sets the level; this service,
  holding staff references and per-person rates
  but no patient data, would most likely be rated Moderate. WIGTK requirement 1.6 asks the buyer to make sure IT
  suppliers hold "Cyber Essentials, or ISO27001, in line with ... WHC 2017/025". So the briefing's "Cyber Essentials Plus
  and ISO/IEC 27001" is not the minimum, and asks for more than even High, which needs only evidence of work towards
  27001. The 2018 services terms ask for Cyber Essentials "at the level set out in the Specification" (36.3). Parts of
  the circular are dated (it names NWIS, now DHCW, the
  Caldicott CPIP tool and the EU-US Privacy Shield). *(The assurance mapping lines up controls; certification is of an
  organization.)*
- **SA-O4 — Sub-processor register.** Cloud provider, email relay and backup storage, each with location and attestation
  (ISO/IEC 27001 or SOC 2). All are UK-only, including disaster-recovery replicas. *Sources:* the 2018 services terms say
  "The Authority does not consent to the Contractor appointing any third party processor" (clause 35, after 35.4), so a
  hosted deployment on a cloud provider needs that consent written into the contract. The next clause lets either party
  replace clause 35 with standard controller-to-processor clauses on 30 days' notice. They allow transfers outside the
  European Economic Area only with prior written consent (35.4(d)); UK-only hosting is stricter than the terms, and is
  this project's choice, not a quoted rule.
- **SA-O5 — UK-based, vetted support staff.** Every engineer with production access is UK-based and vetted to BPSS (or DBS
  where the buyer requires it). Privileged infrastructure access is just-in-time, uses multi-factor authentication, is
  recorded and is approved by the customer.
- **SA-O6 — Independent IT health check** each year by a CHECK or CREST tester (WHC (2017) 025's summary of the
  simpler NHS Wales IT terms asks for penetration testing at go-live and yearly, "via a CLAS Consultant and adherence to
  CHECK Standards"; CREST is this project's addition, and CLAS has since closed). It covers the hosted application, the API
  and the cloud estate, and it tests role separation, including the supplier's own support access. Critical and High
  findings are fixed, and the fix is recorded. *(The CI ZAP scan is passive and is no substitute.)*
- **SA-O7 — Patch commitment.** A stated time from an upstream advisory to a deployed fix: **critical within 14 calendar
  days** in the briefing (SA-D1). *(`cargo deny` advisories in CI and release, Dependabot, CycloneDX SBOMs with each release.
  `SECURITY.md` states acknowledgement targets only, not a patch time. The release scans the image with Grype and
  fails on a critical vulnerability that has a fix, before it pushes (SA-15).)*
- **SA-O8 — Incident response**, staffed 24 hours a day, every day, and tested, with notice to the customer inside the
  contract's period. *(The runbook gives technical steps; alert rules ship, NFR-7.)*
- **SA-O9 — Licence statement.** The repository is offered under MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only or
  GPL-3.0-only (NFR-15). A supplier choosing MIT or Apache-2.0 has no duty to disclose source for hosted use. None of the
  five is the AGPL. The customer's configuration and data are never part of the source.

## Shared responsibility

| Area | Supplier | Customer (health board, trust or DHCW) |
| --- | --- | --- |
| DPIA and controller duties | Technical inputs (the governance pack, SA-R1 to SA-R13) | Completes and signs the DPIA (DPO and SIRO) |
| Hosting and backups | UK-only hosting, hardening, monitoring, backups, sub-processors | Approves location and each sub-processor (SA-O4); reviews the supplier's evidence |
| Code and patching | Tracks advisories, builds releases, patches (SA-O7), commissions the health check | Reviews summaries; approves maintenance windows |
| Identity | Maintains the OIDC integration and the ABAC role map | Accounts, multi-factor authentication and leavers in Entra ID or NADEX; assigns roles |
| Sensitive data | Enforces ABAC, rate separation (SA-R5) and export masking | Decides who may see rates and costs; audits use |
| Incidents | Monitors, contains, notifies within the contract's period | Notifies the ICO and Welsh Government; informs staff |
| Retention and exit | Purge tools, full export, erasure record (SA-R10 to SA-R12) | Sets retention periods; checks the export on exit |

## Decisions for the owner

- **SA-D1** — Whether the project itself states a patch time for critical advisories in `SECURITY.md`, or leaves it to each
  supplier. The project has one maintainer.
- **SA-D2** — Whether direct SAML 2.0 is in scope, or brokering through Keycloak is the answer. **Decided by the
  owner 2026-11-21:** stay OIDC-only, with no SAML, until a customer needs it. A SAML-only provider is brokered
  (NFR-18).
- **SA-D3** — Whether to build column-level encryption for per-person rates and costs, given the key-management burden.
- **SA-D4** — The breach-notice period the project's documents assume: 24 hours, 48 hours, or left blank for the contract.
  The 2018 NHS Wales terms say "without undue delay" with no hours (SA-O1), which favours leaving it to the contract.

## Honest limits

- The briefing is secondary. Five primary documents were read on 12 December 2026 ("Sources read"); the current
  version 4 (2023) of the NHS Wales services terms and any NHS Wales IT-specific contract were not.
- Most of what an NHS Wales assessor asks for is organizational (SA-O1 to SA-O9). Building every SA-R item would still not
  get a supplier through onboarding.
- The HR categories map onto this service only loosely. An assessor reading an HR checklist should be told that early, with
  the table above.

## Sources read (SA-20, 12 December 2026)

Read from the publishers' own sites. Quotations above are from these texts; where a point comes from a summary rather
than the text, it says so.

| Source | What it settled | Not settled |
| --- | --- | --- |
| Welsh Health Circular WHC (2017) 025, *Guidance on Cyber Security and Information Governance requirements relating to suppliers and the supply-chain* (gov.wales) | The buyer's risk levels and the certification each needs (SA-O3); the information governance terms it expects in a contract; the summary of the simpler IT terms (deletion at the end, yearly penetration testing, no data off the NHS Wales network without consent) | Whether a later circular replaces it: none is listed to 2027, which is not proof |
| WIGTK landing page and requirement guidance 1.6, *Contracts and Information Sharing* (dhcw.nhs.wales) | Who completes it and when (SA-O2); what a contract with a processor must contain; the third-party contractor form | The full 2026/27 question set |
| WIGTK registration guidance (version 3, review January 2027) | The Caforb platform and the onboarding form | |
| *Records Management Code of Practice for Health and Social Care 2022* (Welsh Government) | Retention periods for the records this service holds (SA-12 maps them); a system with audit trails is kept for the period of its last entry | Whether a later edition exists |
| NHS Wales Standard Terms and Conditions for the Provision of Services, 2018 edition ("Version 3, issued 1 May 2018"; NWSSP) | Clause 35 (data protection: instructions, measures, transfers, breach notice, deletion or return, audit, no third-party processor) and 36.1 (security incidents "forthwith") | Version 4 (2023), which applies to new agreements from 1 August 2023, was **not read** |
