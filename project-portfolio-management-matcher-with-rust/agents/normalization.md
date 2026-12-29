# Normalization — project-portfolio-management-matcher

All in `src/normalize.rs`. Pure, deterministic, diacritic-preserving.

## `fold(s)`

Trim → Unicode NFKC → lowercase. The base for name, goal-title,
keyword, and tag comparison. Diacritics are **kept**.

## `identity_url(s)`

R-0 compares `Uri` identifiers with the same helper as R-2 uses for `same_as`.
It uses `url(s)` to preserve case outside the scheme and host, then treats a
bare root as empty. Both rules skip empty identities.

## `code(s)`

Keep only ASCII alphanumerics, uppercased. Drops whitespace, hyphens,
and punctuation, so `"PROJ-01"` and `"proj 01"` both key to `"PROJ01"`.
Used for the owner-scoped code component and the R-1 short-circuit.

## `fold_set(items)`

`fold` each, drop empties, sort, dedupe. Used for the goal-title,
keywords, and tags Jaccards.

## Timeframe dates

`iso_date_to_days` reads them; a day its month does not have is not a date. In `matcher.rs`, `start_date` /
`target_date` are compared pairwise by calendar-day gap, fed through the Gaussian
decay `exp(-(Δdays/σ)²/2)`. No string folding applies — dates are
compared as calendar values.

## `parent_ref`

Compared by `fold` (case-folded exact) only — it is an opaque parent
plan `pid` (the containment link), never fuzzy-matched. No alphanumeric
stripping applies. A blank value (only white space or zero-width characters) is treated as unset.

## Rule of thumb

New normalization behaviour lives **here**, documented, with a unit
test — never inlined into `matcher.rs`.
