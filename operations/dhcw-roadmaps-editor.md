# The DHCW Roadmap Editor against this service: a mapping

Written 2026-11-14 (RE-5 part a). It answers one question: if Digital Health and Care Wales replaced the Google
spreadsheet behind its [Roadmap Editor](https://github.com/DHCW-Digital-Health-and-Care-Wales/roadmaps-editor) with
this service, what would each operation of its repository port call, and what is missing?

**Status.** A paper mapping. No adapter has been written, nothing has been sent to DHCW, and nobody at DHCW has been
asked. The owner decided OQ-15 on 2026-11-16 ([open questions](../spec/16-open-questions.md)): it is not offered to DHCW now, and this mapping, the dry run and the apply step stay as interop features. The port
was read at commit `cc81478` (`src/domain/roadmap/roadmap-repository.ts` and its doc comments, which are its
contract) and its own guide,
[replacing-google-sheets.md](https://github.com/DHCW-Digital-Health-and-Care-Wales/roadmaps-editor/blob/main/docs/operations/replacing-google-sheets.md).
The background is in [the lessons](../spec/lessons/dhcw-roadmaps/index.md).

## Their model and ours

| Theirs | Ours |
| --- | --- |
| A roadmap (one row of the first tab) | A public product roadmap on a `Product` plan (`/api/plans/{pid}/roadmap`, RE-1). The editor's roadmap id is our `slug` |
| `Enabled` = `Yes` | `published` |
| `Last updated` (a date, set only on request) | `reviewed_on`, set only through `PUT …/roadmap/reviewed` (RE-3) |
| An item (one row of the roadmap's tab), with `Item ID` | A roadmap item, with `public_id`: the same shape, eight lower-case letters and digits starting with a letter |
| `Horizon` (`Now`, `Next`, `Later`, and three sections) | `placement` (`now`, `next`, `later`, `recently_delivered`, `delivered_this_year`, `not_doing`, or none) |
| `Labels`, `Details`, `Organisations` | `tags`, `details` (`{ text, level }`, three levels), `organization_pids` |
| `(cy)` columns, never written by the editor | `translations.cy`, kept and marked `needs_review` when the English changes (RE-6) |
| `Families` tab with a colour | A family is the product plan's parent plan; there is no colour (RE-7) |
| `Categories` tab | `/api/roadmap-categories` (RE-7) |
| Organisations list, `National` first | `/api/organizations` with `code` and `national`, national first (RE-7) |
| `Product Lead` (a name as free text) | Not mapped: this service holds people as references, and the public reader names no person |

## Operation by operation

| Port operation | This service | Gap |
| --- | --- | --- |
| `listRoadmaps` | `GET /api/public-roadmaps` (FR-16e25, built 2026-11-15): every roadmap the caller may read, published or not, by title, paged, with its plan id, freshness and item counts | none; the editor follows `Link: rel="next"` |
| `listRoadmapItems(id)` | `GET /api/plans/{pid}/roadmap` returns the roadmap with its items in page order, by the plan id the list carries | none |
| `listOrganisations` | `GET /api/organizations` (name, code, national, active, `short_name`, and names in other languages under `translations`, such as `translations.cy.name`; FR-16e18, built 2026-11-16) | none; the import does not set them, since it makes no organization |
| `listFamilies` | `GET /api/roadmap-families` (FR-16e27, built 2026-11-15): every plan that holds a product, with its name, colour, Welsh name and how the colour reads | none |
| `listCategories` | `GET /api/roadmap-categories` | none |
| `publishRoadmapChanges(id, changes)` | **RE-2**: `POST /api/plans/{pid}/roadmap/publish` with per-field base values, all or nothing, `409` naming each conflict, and a preview; it also takes removals, the order of each touched placement, translations and the address (RE-37) | Their item order is the sheet's row order; ours is `position` within a placement, moved by index |
| `addFamily`, `changeFamily` | Creating or renaming a portfolio plan; its colour and Welsh name with `PUT /api/plans/{pid}/roadmap-family` | none |
| `matchRoadmapToLists` | Not needed: a roadmap links a category by id and keeps no copy, so nothing drifts | none |
| `setRoadmapPublished` | `PUT /api/plans/{pid}/roadmap` with `published`; once published, only `published: false` is taken there, and every other change goes through `…/publish` (`409 roadmap_published`, RE-36) | none |

## Errors

Their guide maps statuses to error kinds. This service answers them as follows:

| Their kind | Status here |
| --- | --- |
| `unauthenticated` | `401` (no token, or an expired one) |
| `forbidden` | `403` (the access policy refuses) |
| `not-found` | `404`, also for a private plan the caller may not read |
| `rate-limited` | `429`, with `Retry-After` |
| `unknown` (retryable) | `5xx` |
| `invalid-data` | `422` (a bad field), `409` (a conflict or a slug clash) |
| `invalid-response` | not expected: every body is JSON |

## Sign-in and CORS

Their guide expects either Google tokens or the API's own sign-in. This service verifies tokens from the deployment's
own identity provider (OpenID Connect or PASETO) and does not accept Google access tokens. The editor would need a new
`AuthClient` adapter for that provider. Calls from the editor's GitHub Pages origin need that origin in the CORS
allow-list (`PROJECT_PORTFOLIO_MANAGEMENT_CORS_ORIGINS`), with the `Authorization` header allowed.

## Moving their spreadsheet in

Part (b) of RE-5 is a **dry run**: it reads the spreadsheet as CSV exports and reports, row by row, what would be
made and what would not, and why. It writes nothing. The apply step (below) writes what it reports.

```bash
# A folder with Roadmaps.csv (the first tab) and one <Sheet>.csv per roadmap tab
cargo run -- task dhcw_roadmaps_dry_run dir:path/to/exports
```

The report is JSON on standard output, after the service's own log lines when the log goes there too. Its `totals`
account for every row (`index_rows = roadmaps_mapped + roadmaps_skipped`, and the same for items). Organization
codes and category names are matched against this deployment's. On DHCW's example spreadsheet (copied, with its MIT
notice, to `tests/fixtures/dhcw-roadmaps/`) it maps 3 roadmaps and 15 items and skips none. `Family`, `Status
label`, `Colour` and `Product Lead` are reported as not mapped; a code this deployment does not have is listed as
unknown; Welsh that does not have the English's shape is reported, not kept. Rules: `domain/src/dhcw_import.rs`.

### Applying it

The spreadsheet names no plan, so a person writes a plans file: CSV with the columns `Sheet` and `Plan`, one row per
tab to import, the plan being an existing `Product` plan's id. A tab it does not name is left alone.

```bash
cargo run -- task dhcw_roadmaps_apply dir:path/to/exports plans:path/to/plans.csv
```

It makes nothing but roadmaps: no plan, no category and no organization (an unknown code is left off the item, a
category with no match is left empty, both reported). It never changes a roadmap that exists, so a plan that already
has one is skipped, and running it twice makes nothing the second time. A slug another roadmap has or had is skipped.
**Every roadmap it makes is unpublished**, whatever `Enabled` says (the report gives it as `enabled_in_sheet`), so a
person reads it before the public reader can serve it. `Last updated` becomes `reviewed_on` (not if it is after
today). An `Item ID` that is a valid public id no item has had is kept. Each roadmap is one transaction with its items
and Welsh translations, audited once on its plan as `public_roadmap_imported` by `system:dhcw-import`; one that fails
writes nothing, and the others still land. An item this service refuses is skipped with the reasons. Rules:
`src/dhcw_apply.rs`; test `requests::dhcw_apply`.

## What it would take, in order

1. A list route for editors, with plan ids (built 2026-11-15: `GET /api/public-roadmaps`).
2. RE-2's publish, which mirrors their change set closely.
3. An apply step after the dry run (built 2026-11-15: `dhcw_roadmaps_apply`).
4. On their side: an `AuthClient` for the deployment's identity provider, and an `ApiRoadmapRepository` as their guide
   describes.
