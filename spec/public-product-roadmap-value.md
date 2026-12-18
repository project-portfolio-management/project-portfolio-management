# Public product roadmap: what readers and leads need (proposed 2026-12-17)

This page turns the owner's business value specification for DHCW's Roadmaps service
([lessons/dhcw-roadmaps-user-value/index.md](lessons/dhcw-roadmaps-user-value/index.md)) into checks on this service's
public product roadmap (FR-16e18 to FR-16e27, tasks RE-1 to RE-8 and RE-13). It names who the feature is for, and the
journeys that show it works for them. Each journey is matched to what is built here, and the gaps are tasks RE-36 to RE-41.
The assessment and order of work are in [plan.md §99](../plan.md). The specification is the owner's own wording about
DHCW's service. It is not a set of owner answers for this project's [personas](personas/index.md), and no persona cites it as one.

## Rules taken from it

- **PV-1. A person who means to save privately never publishes by surprise.** On a published roadmap, every change
  reaches readers only through a step that names the product and says it will be public. Built (RE-36, FR-16e24): the
  service refuses a direct write to a published roadmap, and the editor gathers every edit to one and asks before
  publishing. Not covered yet: opening a private plan, or lowering its handling mark, when its roadmap is already
  published (RE-42). The service cannot know that a person was asked: another client that calls the publish route must ask.
- **PV-2. The review a lead sees before publishing is the whole change.** It covers changed fields, additions,
  removals and order. An order change counts once for each placement it touched, however many moves made it, and
  moving something back clears the difference. Built (RE-37, FR-16e24).
- **PV-3. A conflict is a choice, not a failure.** When two leads set one field differently, the lead sees the saved
  value beside their own and chooses for each field, then reviews again. Two leads who set the same value have no
  conflict. Built (RE-2, RE-37).
- **PV-4. A filter never hides that it is filtering.** A reader who chooses an organization sees national work as
  well by default, and is told so. They can leave national work out or see it alone. An item that matches twice
  counts once. Item order is kept. Counts say how many items match and how many there are, for the roadmap and for
  each placement, so an empty placement is told apart from one the filter has emptied. RE-38.
- **PV-5. Removal is confirmed by what readers can reach, not by the editor saying so.** The steps are in
  [operations/roadmap-withdrawal.md](../operations/roadmap-withdrawal.md) (RE-39).
- **PV-6. Absent information is never invented.** No owner, date or commitment appears unless a person supplied it.
  This is already the rule here (unknown is never zero; `reviewed_on` only on purpose, FR-16e21).
- **PV-7. The horizons carry no promised dates, and order within a placement is reading order, not priority.**
  A reader is told so where they read the horizons. The editor says so (RE-40). The reader's own words wait for OQ-26.

## Journeys

The specification's ten acceptance journeys, matched to this service. *Met* means a test shows it; *partly* names what is missing.

| # | Journey (specification §11) | Here | Evidence or task |
|---|---|---|---|
| 1 | A lead creates a roadmap, saves one item and starts another. A member and a public reader look. | Met at the API: a member reads the saved item; an unpublished roadmap is the same `404` as a missing one. On a published roadmap the second item is pending until it is published. | `tests/public_reader.rs`; `tests/e2e/product-roadmap.spec.ts`; RE-13, RE-36 |
| 2 | The lead publishes, then renames the product. | Met: the new name reaches readers only with a publish, and the address survives it (FR-16e19, FR-16e23, FR-16e24). | `tests/public_reader.rs`; RE-36 |
| 3 | Two leads edit different fields, then the same title differently. | Met. Both independent edits land and the clash is a `409` naming each field (RE-2); the editor offers the saved value beside the lead's, and reviews again. | `tests/e2e/product-roadmap.spec.ts`, the service stubbed; RE-37 |
| 4 | A lead removes an edited item, undoes it, moves it twice and reviews. | Met where edits are gathered, as they always are on a published roadmap: the wording survives and one order change is reported. | `tests/e2e/product-roadmap.spec.ts`; RE-36, RE-37 |
| 5 | A person leads in one organization and only reads in another. | Not applicable: one deployment per customer (SA-1). Two deployments are two sign-ins. | — |
| 6 | A session ends during a review; then another person uses the device. | First half met (RE-13 keeps pending edits in the tab). Second half is OQ-23 (shared browsers), still open. | RE-13; OQ-23 |
| 7 | An administrator replaces an invitation, hands over a product, and tries to remove the only administrator. | Invitations are the identity provider's (SA-D2). The last administrator cannot be removed (RE-19). A handover is a membership change on the plan, and the plan guard then refuses the old lead's writes. | RE-19 |
| 8 | A planner filters a roadmap with a local item, a national item and another board's item. | Gap: the reader has no organization filter and gives no counts. No page shows it. | RE-38; OQ-26 |
| 9 | A Welsh reader opens an English-only item on a phone. A Welsh-speaking lead cancels a confirmation with the keyboard. | Partly. The reader serves each translation with `needs_review`, so a page can mark English text as English. There is no page to show it (OQ-26). Cancelling the publish question with the keyboard gives focus back to its button, in English and Welsh. | `tests/e2e/product-roadmap.spec.ts` (RE-40); OQ-26 |
| 10 | The last published product must come down urgently. | Met for this service: unpublishing is a `404` on the reader's next read, and an earlier address redirects only while the roadmap is served (FR-16e23). A guide says what else may still show it and how to check from outside; it was rehearsed once, locally, with no cache or website in front. | `tests/public_reader.rs`; [operations/roadmap-withdrawal.md](../operations/roadmap-withdrawal.md); RE-39 |

## How to judge whether it helps

From the specification's §12, kept to what this service can count without measuring a person:

- **Corrections after publishing:** a roadmap unpublished, or a published field changed back, within a day of a
  publish. Read from the audit log; no new table.
- **Conflicts and lost work:** `409`s on the publish route, and change sets abandoned with edits pending (UI only,
  counted in the browser and not sent; nothing to build until a deployment asks).
- **Stale roadmaps:** `GET /api/public-roadmaps/stale` over time (built).
- **Observed sessions:** a routine update, a handover and a planner's filtered reading, each watched with someone who
  does the job, recording the role, the starting point, the outcome and any help needed. None has been run; there are
  no users yet. This is the only check of PV-7 that counts.

A faster task does not justify a surprise publication, lost work or a public promise the team did not make. RE-41
writes these measures into [product-evaluation.md](product-evaluation.md)'s practice for the roadmap.

## Not taken

- **Invitations, membership screens, choosing between organizations, and session lengths.** Here these belong to the
  identity provider and to one deployment per customer (SA-1, SA-D2).
- **A preview of a family change's effect on every roadmap.** The reader does not show a family's colour yet
  (FR-16e27), so a family change alters nothing public. Revisit when it does.
- **DHCW's text limits** (300-character titles, 4,000-character descriptions, 8,000 characters of details). Ours are
  smaller (`TITLE_MAX` 200, `TEXT_MAX` 2,000, 50 detail lines of 300). The DHCW import reports any item it refuses,
  so a real export will show whether the limits bite. Change them only then.
- **Editing in a panel or a dialog as a preference.** It is DHCW's choice of interface, not a need.
- **Scheduled releases, a second person's approval, review reminders, permanent recovery of unsaved edits, and a
  translation service.** The specification leaves these as separate decisions too. Here, review reminders would be NC-5 jobs over
  RE-3, and a second approval is the sponsor's question in [P2](personas/sponsor.md).

## Evidence limits

The specification is the owner's wording (confirmed 2026-12-17); no DHCW code was read or run for this page. "Gap" means not found by reading the routes, the editor page and the tests named, not proved absent.
