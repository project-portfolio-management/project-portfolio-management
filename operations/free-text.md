# Free text, and withdrawing a mistaken entry (OA-4)

What the free-text fields may hold, where a piece of text is copied once it is saved, and how to withdraw text that should
never have been typed (a patient's name in a plan's title, a person's health in a risk's note). The rehearsal is a test:
`tests/requests/withdrawal.rs` runs the first steps below on every database test run and checks which copies the
correction reaches.

## What free text may hold

Titles, names, notes, descriptions, reasons, comments, lessons and status narratives are about **work**: what a plan,
task, risk or decision is, and why. They must not hold:

- anything about a patient or a member of the public: no names, initials, ward and bed, dates of birth, NHS or other
  health numbers, or clinical details. The service is not built or assured to hold clinical data
  (`operations/release-evidence.md`, intended use);
- anything about a member of staff beyond their work: no health, absence reasons, disciplinary or grievance matters, or
  pay (the HR-data rule, `governance/record-of-processing.md`). People are named by reference, not in text;
- secrets: passwords, keys, tokens, webhook addresses.

The service cannot tell a name from a word, so it does not refuse such text; this rule is the controller's to set and
teach (DPIA risk 3, `governance/dpia.md`).

## Where saved text is copied

| Copy | Does editing the record correct it? |
| --- | --- |
| The record itself | Yes |
| The search index | Yes, on the same write (rehearsed). If the update fails it is logged, and the old entry stays until a later look for changed plans (every `SEARCH_FOLLOW_SECS`, 15 seconds) can write it. Another replica's index follows at its next look |
| The audit trail's snapshot of each write (`audit_logs`) | **No.** Each row keeps what that write said, sealed by its integrity MAC (rehearsed) |
| The event published for each write: the outbox (`EVENT_TRANSPORT=outbox`) or the in-memory stream, and `GET /api/plans/events/recent` | **Only by `task outbox_erase`.** A plan's event carries its name, and the outbox keeps it with no end date by design; the task blanks the payloads that hold the text, with an audit row. The in-memory stream forgets at restart |
| Webhook targets the operator configured | **No.** They received the same event, with the name, and it cannot be recalled (the delivery log holds no body) |
| Notifications already created, and any sent by mail or to a chat webhook | **No.** A message can quote a title; one sent out cannot be recalled |
| A schedule baseline taken since | **No.** A baseline copies task titles and is append-only |
| The reason given when a failing control reading was accepted | **No.** It is written once and frozen by the database (AG-4); a correction is a database operation, as for the audit trail |
| The history of an escalation that names a risk | **No.** Each level keeps the risk's title, description and mitigation as they stood (OF-3b), and the history is append-only |
| An issued director pack | **No.** It is frozen by the database; a reissue leaves the old version readable (DPIA risk 13) |
| Exports, bulk-job files and a person's data export already downloaded | **No.** They are outside the service once downloaded; bulk files on the server expire after their time limit (24 hours by default) |
| Backups | **No**, until they expire under the backup retention (`operations/backup-and-restore.md`) |
| Request logs and telemetry | Not affected: they record paths and timings, not bodies |

## Withdrawing a mistaken entry

1. **Edit the record** to remove the text (any person who may edit it). The record and search are corrected at once, and the search
   of another replica within `SEARCH_FOLLOW_SECS` (15 seconds). If the log says "a write to the search index failed", or that the changes of plans "did not reach the search index", search for the
   old text until it is gone; while it stays, repair what the message names (`operations/runbook.md`, "Search finds nothing or is stale").
2. **Tell the controller's information governance lead** what was typed, where, and when: it may be a personal data
   breach, and whether to report it is theirs to decide, not the service's.
3. **Find the other copies** from the table: the audit trail of that record (`GET /api/plans/{pid}/audit` as an
   administrator), the published events and webhook targets, notifications that quote it, the history of escalations that name the risk, director packs and schedule
   baselines made since, exports taken since. Erase the text from the record's outbox events with
   `task outbox_erase key:<pid> text:<words>`: read the dry run, then add `apply:true by:<who> reason:<code>`.
4. **The audit snapshot.** The service has no way to edit it. Removing the text from an audit row is a database operation
   the controller must decide on and record: the row's integrity check will then fail
   (`GET /api/compliance/audit/verify`), which is what it is for, so the record of the decision is what explains it.
   Not built: a sanctioned redaction that keeps the trail verifiable (for example, a redaction row that the check
   accepts).
5. **Mail and chat already sent** are recalled, if at all, in those systems, by their owners.
6. **Record what was done** in the controller's own incident or breach log, and add the record's `pid`, without the text, to the
   [list of erasures](backup-and-restore.md#repeat-the-erasures-made-since-the-backup): a restore of an earlier backup brings the text back.

## Rehearsal

`requests::withdrawal::a_mistaken_name_is_withdrawn_from_the_record_and_search_and_stays_in_the_audit_snapshot` types a
fictitious name into a plan's name, finds it by search, edits it out, and checks that the record and search no longer hold
it and that the audit snapshot still does. **Not rehearsed:** steps 2 to 6, events, webhooks, notifications, director
packs, baselines, exports and backups; the test covers a plan's name only, not the other free-text fields. Not checked:
other copies made by budget baselines, framework versions and adoption snapshots, and whether the live-update stream
carries titles.
