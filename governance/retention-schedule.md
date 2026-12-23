# Retention schedule

How long each kind of record is kept, and what the software does about it.

**Read this first.** The periods below are **starting proposals** for a public
body; they are not legal advice. Agree them with your records manager and
replace the "Proposed" column. The software currently **enforces only some** of
them (the "Enforced today?" column says which); the rest are policy that
needs a purge task to carry out (see "Known gaps").

Every record in the personal-data inventory has a retention class; this table
defines the classes. A test keeps the two in step.

| Class | Covers | Proposed retention | Enforced today? | NHS Wales Records Management Code (2022), nearest entries (SA-12) |
|---|---|---|---|---|
| `AUD` | The audit trail and integrity records: who changed what, plan merges, phase and task state history, approval-process step history | 6 years after the record they describe is closed; never shorter than the longest period of any record they cover | **No.** Rows are append-only and never deleted. Retention is by policy. | No entry for an audit trail on its own. The note on electronic record systems: the system "along with the audit trails" is kept "for the retention period of the last entry", which this class's floor already says |
| `OPS` | Operational plan records: plans, tasks, risks, budgets, milestones, objectives, controls, templates, saved views and reports | The life of the plan plus 6 years after it is closed | **No.** Deletion is a soft delete (`deleted_at`); nothing purges soft-deleted rows. | Risk registers: 6 years. Committees, minor ("minor meetings, projects"): 6 years, review and consider transfer to the Place of Deposit. Committees, major, "including major projects": "up to 20 years" (a ceiling), review and transfer to the Place of Deposit; whether a major project's plan records fall under it is a reading. Policies, strategies and business plans: see `DOC` |
| `PPL` | People-linked working records: timesheets, recorded time, allocations, RACI, availability and leave notes, resource roles, onboarding cases, guest access, cost rates | 6 years after the period for time and cost records; 2 years after the range ends for availability, leave notes and onboarding checklists; leaver records per your HR policy | **No.** Soft delete only. Cost rates are append-only history by design. | Timesheets (original record): 2 years from creation. Financial transaction records: 6 years from the close of the financial year. Contracts: 6 years after the contract ends. Staff records are not held here |
| `COM` | Communications: comments (and their edit history), announcements, notifications, approvals, reviews, retrospective notes, meetings (agendas, minutes, outcomes), reactions, watchers | 2 years after the record they refer to is closed; notifications 90 calendar days after they were read | **Partly.** The purge task removes read notifications; nothing removes the rest. | Committee minutes: 6 years (minor) or "up to 20 years" (major, a ceiling, then transfer to the Place of Deposit). **Longer than this class's 2 years** for meeting minutes and outcomes. No entry for notifications |
| `DOC` | Controlled documents and their versions; attachments and the text extracted from them | A controlled document keeps every version for as long as it is in force plus 6 years; an attachment follows the record it is attached to | **Partly.** Attachments are removed from view with their record; expired generated files return `404`, and the file stays until the sweep deletes it (see Known gaps). | Policies, strategies and operating procedures: "Life of organisation plus 6 years"; its note says retention "begins from when the document is approved, until superseded", and to consider transfer to the Place of Deposit at 20 years. Read as the cell says, **longer than this class's 6 years after superseded**; the note leaves room for another reading. Data protection impact assessments: the life of the activity plus 6 years |
| `GEN` | Generated files and jobs: bulk import and export jobs, exports, scheduled report runs, idempotency keys and their stored answers | 24 hours for a bulk export file; 30 calendar days for a scheduled report artifact | **Partly.** The expiry is set (bulk: `BULK_TTL_HOURS`, default 24 hours; reports: `REPORT_TTL_DAYS`, default 30 calendar days) and an expired file is not served. The file is deleted by a sweep that an administrator calls (see Known gaps). The purge task removes idempotency keys after a day. | No entry. A generated file copies records kept elsewhere; the Code lets a duplicate be destroyed once the original is kept, "unless it is used in another process and is then a part of a new record" (a report sent round may be one) |
| `CRD` | Credentials: per-user feed tokens (only a hash is stored) | Until the user revokes them or leaves | **Yes**, in the sense that a user can revoke a token at any time and a revoked token stops working at once; hashes are not deleted. | No entry |
| `EVT` | Outgoing event outbox and webhook delivery log | The outbox is kept with no end date, as a record of what the service disclosed and when (owner decision, 9 November 2026); 30 calendar days for the delivery log | **Outbox: not deleted, by design.** Since `axa-outbox` 0.2 every event, its payload and every attempt are only ever inserted (`axa_outbox_events`, `axa_outbox_payloads`, `axa_outbox_attempts`), and their triggers refuse `UPDATE`, `DELETE` and `TRUNCATE`. `EVENT_RETENTION_DAYS` no longer does anything, and the relay warns when it is set. The one removal is `axa::outbox::erase`, which blanks one payload and records who erased it and why; `task outbox_erase` calls it for one record's events that hold a given text (OA-10). The pre-0.2 table `axa_outbox` is no longer swept and is dropped in a later release. **Delivery log: yes,** by the purge task, when it runs. | No entry. A payload copies an `OPS` record, whose period would bound it; the owner's decision keeps the outbox longer (`task outbox_erase` removes text) |
| `DRV` | Derived records that can be rebuilt: estate snapshots for trends, adoption snapshots, the search index | The trend series for 3 years; the search index is rebuilt and has no retention | **Yes** for snapshots, by the purge task, when it runs; the index is derived. | No entry; derived and rebuilt |

## Against the NHS Wales code (SA-12)

The last column maps each class to the nearest entries of the Welsh Government's *Records Management Code of Practice
for Health and Social Care 2022* (its retention schedule), read on 12 December 2026 (SA-20). It is a map, not advice: the
records manager decides which entry a record falls under. Where the Code asks for longer than this schedule proposes, an
NHS Wales deployment's records manager will want to weigh the Code's period (this is the project's advice, not a rule
the Code states about this service):

- **Meeting minutes and outcomes** (`COM`): the Code keeps minor committee minutes 6 years, against 2 years here. Major
  committees are kept "up to 20 years", a ceiling, then transferred.
- **Controlled documents** (`DOC`): the Code's cell for policies and operating procedures reads "Life of organisation
  plus 6 years", against 6 years after superseded here; its note ("from when the document is approved, until
  superseded") allows a shorter reading.
- **Major projects** (`OPS`): the Code's major-committee row, "including major projects", is kept "up to 20 years" and
  then transferred to the Place of Deposit (the local archive). Whether a project's plan records fall under it is a
  reading; if they do, the transfer matters more than the period. The software has no transfer step; the
  whole-deployment export ([`task deployment_export`](../operations/exit.md), SA-10) or a per-plan export is how records would leave.

None of these three classes is purged by the software today (Known gaps, 1), so nothing is deleted early; the periods
matter once a purge rule is written. The purge task deletes only read notifications, delivery logs and trend snapshots,
none of which has an entry in the Code. "Review" in the Code means a person decides at the end of the period; a purge
rule for a class the Code lists should keep that review (a dry run read by the records manager).

## Backups

A backup holds a copy of everything above, **including records the application
has removed from view**. Personal data therefore lives on in backups until the
backup is deleted. State a backup retention (for example 35 calendar days of
daily backups plus 12 monthly) and delete on that schedule; an erasure request
is honoured in the live system immediately and in backups when they age out.
A restore brings an erased person back, so the erasures made since the backup are repeated after it, from a
[list kept outside the database](../operations/backup-and-restore.md#repeat-the-erasures-made-since-the-backup). That list is personal data too:
a line of it is deleted with the last backup made before the erasure.
See [Recovery objectives](../operations/recovery-objectives.md).

## Known gaps

These are things the schedule needs and the software does not yet do. Each is a
decision for the buyer to plan around until it is built:

1. **The retention purge is partial.** `project-portfolio-management task retention_purge` (dry run
   unless `apply:true`; one audit row per table purged) removes read
   notifications (90 calendar days), the webhook and notification delivery logs
   (30 calendar days), the idempotency keys (1 day) and the trend snapshots (3 years); each period can be
   overridden on the command line or, for every run including the scheduled
   job, by the deployment setting `PROJECT_PORTFOLIO_MANAGEMENT_RETENTION_<RULE>_DAYS`
   (WW-1.7; for example `..._RETENTION_NOTIFICATIONS_DAYS=30`). The defaults
   are this service's working choices, each with its reason in
   `src/retention.rs` (`Rule::basis`); none was taken from a law. `OPS`, `PPL`, the rest of `COM`, `AUD` and `DOC` records still
   accumulate until an operator removes them: how long to keep a plan, a
   timesheet or a document is the buyer's decision, and each needs its own rule
   (RG-4 follow-up).
2. **Expired generated files are not deleted by themselves**, only hidden. An administrator's `POST /api/plans/bulk-jobs/sweep` deletes the files of
   expired bulk exports and scheduled reports, up to 1,000 at a time; call it on a schedule.
3. **Soft-deleted rows are never purged**, so "deleted" data still exists in the
   database.
4. **Erasure of one person's references follows the deployment's policy**, and pseudonymisation is the default. People are stored
   as opaque references. Removing a person's account at the identity provider
   stops them signing in but leaves their reference in historical records. An
   administrator can export everything held about a person and replace the
   reference with a stable pseudonym everywhere, the audit trail included; with `ERASURE_POLICY=delete` the person's own rows are
   deleted and the other references made unlinkable (`/api/admin/subjects/...`; see the DPIA, risk 7). Free text, uploaded files,
   audit snapshots and backups are not found automatically.
5. **The audit-trail retention (`AUD`, 6 years) is not enforced in code.** It
   is policy only: no rule in the retention purge covers `audit_logs`, the rows
   are append-only and are never deleted, so they are kept for longer than the
   proposed period, not shorter. The 6 years is a starting proposal, not a
   period any one law sets for every country (WW-1.7); a deployment that must
   delete audit records after a period has no setting for it yet.
