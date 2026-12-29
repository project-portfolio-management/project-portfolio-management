# Benchmarks

What has been measured, how, and what has **not**. Numbers here come from real
runs; where nothing was run, this page says so.

## The matcher (measured)

Criterion benchmarks for the matching engine: `project-portfolio-management-matcher-with-rust/benches/match_pair.rs`.

| | |
|---|---|
| Date | 2026-10-10 |
| Machine | Apple M4 Max, macOS 26.6.1 |
| Toolchain | rustc 1.99.1 (the pinned toolchain then; not re-run on 1.100.0) |
| Command | `cargo bench --bench match_pair -- --warm-up-time 1 --measurement-time 3` |
| Reported | the middle value of Criterion's range (time per call) |

| Benchmark | Time |
|---|---|
| `match_pair/identical_clone` | 98 ns |
| `match_pair/fuzzy_near_match` | 4.08 µs |
| `match_pair/unrelated_pair` | 3.73 µs |
| `deterministic/shared_jira_key` (short-circuit) | 108 ns |
| `deterministic/same_owner_code` (short-circuit) | 99 ns |
| `rank/10` candidates | 50 µs |
| `rank/100` candidates | 376 µs |
| `rank/1000` candidates | 3.80 ms |
| `config_variants/default`, `strict`, `lenient` | 4.04, 4.06, 4.17 µs |
| `field_arrays/goals/10`, `/100`, `/1000` | 6.8 µs, 50 µs, 1.19 ms |
| `field_arrays/relationships/10`, `/100` | 11.6 µs, 87.6 µs |

How to read it: the deterministic short-circuit is about forty times cheaper than
a probabilistic comparison; ranking scales close to linearly with the candidate
count (about 3.8 µs per candidate); and a plan with very long lists of goals,
relationships or keywords costs more, so the size of those lists matters
(see `spec/16-open-questions.md`, OQ-8, on whether to cap them).

These are microbenchmarks of the library on one machine. They say nothing about
the service under load.

## The service's CPU-bound work (measured 2026-11-15)

Criterion benchmarks for the pure halves of a request: `project-portfolio-management-service-with-rust/benches/service_bench.rs`.
Nothing here touches PostgreSQL; the database's share of a request is what the load test below measures.

| | |
|---|---|
| Date | 2026-11-15 |
| Machine | Apple M4 Max, macOS 27.2.1, shared with other work |
| Toolchain | rustc 1.100.0, release profile |
| Code | commit `c428fa6a` plus the five new groups |
| Command | `cargo bench --bench service_bench -- --warm-up-time 1 --measurement-time 3` |
| Reported | the middle value of Criterion's range (time per call) |

| Benchmark | Time | What it says |
|---|---|---|
| `validation/valid_payload` | 100 ns | every create and update |
| `validation/several_problems` | 174 ns | |
| `validation/oversized_arrays` | 6.9 µs | refusing an abusive body (SEC-M1) stays cheap |
| `merge/typical_pair` | 2.0 µs | |
| `merge/many_keywords_half_overlapping` | 1.47 ms | the cost is in the collections it unions |
| `search/index_one_document` | 99.6 ms | the per-document commit syncs to disk; group commit (CQ-10) shares it between writers |
| `search/exact`, `fuzzy`, `phonetic`, `exact_kind_filtered` | 26 µs, 174 µs, 10 µs, 28 µs | |
| `search/duplicate_candidates/10`, `/50` | 147 µs, 155 µs | |
| `capacity_rollups/summed_percent/40`, `/400` | 23 ns, 224 ns | |
| `capacity_rollups/utilization/40`, `/400` | 536 ns, 5.1 µs | |
| `cpm/analyze/100`, `/1000`, `/4000`, `/12667` | 203 µs, 2.19 ms, 10.4 ms, 53.1 ms | close to linear; the 12,667-task figure matches the 52 ms the earlier one-off probe gave, so of the 331 ms the whole request took (below) the calculation is about a sixth |
| `auth/enforce_valid_token_read`, `_write` | 25.8 µs, 25.9 µs | the Ed25519 signature check is nearly all of it; the ABAC decision is lost in the noise |
| `auth/refuse_no_token`, `auth/public_path` | 17.5 ns, 17.7 ns | a request with no token is refused before any cryptography |
| `cursor/first_page`, `signed_next_page`, `refuse_forged_cursor` | 356 ns, 488 ns, 199 ns | checking a signed cursor costs under half a microsecond |
| `public_roadmap/slug_from_title`, `public_id` | 236 ns, 11 ns | |
| `public_roadmap/source_hash_30_detail_lines` | 1.9 µs | |
| `public_roadmap/shown_translations_full_item` | 11.2 µs | hashing each field's source to decide `needs_review` |
| `public_roadmap/tag_and_detail_checks` | 1.5 µs | 20 tags and 30 detail lines |
| `dhcw_import/parse_example_spreadsheet`, `dry_run_example_spreadsheet` | 32.7 µs, 91.2 µs | 3 roadmaps and 15 items |

One run, on a machine doing other things: read these as orders of magnitude, and compare a change against a run
made the same day on the same machine.

## Date handling before and after the move from chrono to jiff (measured 2026-11-18, back to back)

The `timestamps` group of `benches/calculation_bench.rs`, built twice in release: from the last chrono commit
(`19e53748`, the datetime crate present but unused) and from the jiff commit, each run twice, alternating
(chrono, jiff, chrono, jiff), with the same command as below. The file and its JSON fixtures are unchanged (the
fixtures' `+00:00` still decodes). The machine was the same Apple M4 Max, **not quiet** but quieter than before: the
load average was between 8 and 18 for these rounds (other projects' builds; the earlier rounds, at 20 to 65, are not
used). "Ratio" is jiff's faster round over chrono's faster round; under 1 is faster.

| Benchmark | chrono (two rounds) | jiff (two rounds) | Ratio |
|---|---|---|---|
| `decode_plans/1`, `/1000` | 824 ns; 867 µs | 790 ns; 823 µs | 0.96, 0.95 |
| `encode_plans/1`, `/1000` | 673 ns; 581 µs | 543 ns; 448 µs | 0.81, 0.77 |
| `decode_tasks/1`, `/1000` | 1.3 µs; 1.19 ms | 1.2 µs; 1.14 ms | 0.96, 0.96 |
| `encode_tasks/1`, `/1000` | 1.2 µs; 1.00 ms | 840 ns; 712 µs | 0.72, 0.71 |
| `decode_audit_logs/1`, `/1000` | 614 ns; 608 µs | 577 ns; 568 µs | 0.94, 0.93 |
| `encode_audit_logs/1`, `/1000` | 450 ns; 410 µs | 338 ns; 274 µs | 0.75, 0.67 |
| `decode_iso_dates_1000`, `encode_iso_dates_1000` | 41.9 µs; 35.7 µs | 35.6 µs; 16.4 µs | 0.85, 0.46 |
| `decode_rfc3339_instants_1000`, `encode_…` | 93.5 µs; 89.9 µs | 76.5 µs; 33.7 µs | 0.82, 0.37 |
| `full_date_1000`, `tracker_import_parse_date_iso_1000` | 52.3 µs; 51.0 µs | 28.1 µs; 29.0 µs | 0.54, 0.57 |
| `tracker_import_parse_date_jira_1000` | 90.3 µs | 87.0 µs | 0.96 |
| `parse_flex_date_mixed_1000` | 38.0 µs | 25.6 µs | 0.67 |
| `parse_month_add_months_1000` | 86.5 µs | 67.4 µs | 0.78 |
| `financial_year_of_1000` | 33.9 µs | 39.6 µs | 1.17 |
| `iso_week_start_and_days_1000` | 27.0 µs | 68.3 µs | **2.53** |
| `business_day_index_1000` | 13.5 µs | 28.1 µs | **2.08** |
| `report_schedule_next_monthly_1000` | 6.6 µs | 20.4 µs | **3.10** |
| `expand_absences_20` | 1.4 µs | 4.3 µs | **3.14** |

How to read it:

- **JSON, parsing and formatting are faster** (row encoding by a quarter to a third, instants written in under half
  the time), because the datetime crate writes digits into a stack buffer and reads the common patterns with fixed
  steps. A first build, with `write!` padding, per-call pattern building and no `#[inline]` across the crate
  boundary, was up to three times slower than chrono here; that is what the rewrite fixed.
- **Calendar arithmetic is 2 to 3 times slower**, in absolute terms 14 to 40 ns more per date (business-day index,
  ISO week to Monday and seven days, the next monthly report, absence expansion). chrono's `NaiveDate` is one packed
  integer with an ordinal; jiff's is year, month and day, so a day step or a weekday is a conversion. Day steps within
  a month, ISO weeks and comparisons already avoid the slow paths. A 1,000-date calendar walk costs about 30 µs,
  against milliseconds for the database round trip around it. (Worked on the same day, operation by operation:
  "The date types, one operation at a time", below.)
- **Not measured:** the database encoding (microseconds and days since 2000, as before), and anything under load.

## Every bench on the new layout (measured 2026-11-18)

Each of the four bench files once, one after another, on the final code of the change that split
`calculation_bench.rs` (below, "The date types, one operation at a time"), with the command
`cargo bench … -- --warm-up-time 1 --measurement-time 3` (the `…` from the table under "How to add a benchmark").

| | |
|---|---|
| Date | 2026-11-18, 01:50 to 02:07 |
| Machine | Apple M4 Max (16 cores), macOS 27.2.1, **shared**: the one-minute load average was 15.6 at the start, 6.3 to 11 for most of it, 8 to 9 at the end (other sessions' builds) |
| Toolchain | rustc 1.100.0, release profile |
| Reported | Criterion's point estimate (time per call) |

`domain/benches/calculation_bench.rs` (moved from the service, IDs unchanged; the 2026-11-17 figures were taken at
load 97 to 190):

| Benchmark | 2026-11-18 | 2026-11-17 |
|---|---|---|
| `schedule_risk/simulate_default_iterations/100`, `/1000` | 676 ms, 7.87 s | 1.96 s, 11.7 s |
| `cost_risk/simulate_default_iterations/100`, `/900` | 10.5 ms, 81.7 ms | 24.8 ms, 223 ms |
| `leveling/propose/51`, `/201` | 2.18 ms, 2.00 s | 3.18 ms, 1.82 s |
| `schedule_health/assess/100`, `/1000` | 699 µs, 7.62 ms | 766 µs, 7.57 ms |
| `mspdi/parse/sample`, `generated_1000`, `generated_5000` | 10.9 µs, 1.28 ms, 6.96 ms | 16.6 µs, 2.19 ms, 12.0 ms |
| `mspdi/write/sample`, `generated_1000`, `generated_5000` | 1.91 µs, 543 µs, 8.03 ms | 3.86 µs, 829 µs, 12.1 ms |
| `earned_value/percent_complete_points/100`, `/1000` | 536 ns, 3.19 µs | 564 ns, 4.73 µs |
| `earned_value/block/12_monthly_periods`, `60_…`, `260_weekly_…` | 11.0 µs, 261 µs, 1.02 ms | 23.2 µs, 1.30 ms, 3.50 ms |
| `earned_value/pv_after/12_…`, `60_…`, `260_…` | 47.3 ns, 244 ns, 1.07 µs | 111 ns, 1.34 µs, 1.63 µs |
| `earned_value/eac_variants_tcpi_recommended` | 31.0 ns | 41.7 ns |
| `timestamps/tracker_import_parse_date_iso_1000`, `_jira_1000` | 29.1 µs, 80.5 µs | 59.1 µs, 114 µs |
| `timestamps/parse_flex_date_mixed_1000`, `parse_month_add_months_1000` | 24.6 µs, 66.2 µs | 148 µs, 251 µs |
| `timestamps/iso_week_start_and_days_1000`, `business_day_index_1000` | 60.9 µs, 18.5 µs | 83.5 µs, 55.3 µs |
| `timestamps/report_schedule_next_monthly_1000`, `financial_year_of_1000`, `expand_absences_20` | 7.92 µs, 35.8 µs, 3.08 µs | 33.7 µs, 174 µs, 2.33 µs |

The 2026-11-17 column was chrono and a machine ten times as loaded, so a ratio between the columns means little; the
quadratics it named are unchanged in kind (`mspdi/write`: five times the tasks, fifteen times the time; earned value's
`block`: five times the monthly periods, 24 times the time), and leveling's 201-task case still stops at its cap
(`truncated true`, 18 moves, 44 unresolved).

`datetime/benches/datetime_bench.rs`, `timestamps` (moved from the service, IDs unchanged): `decode_iso_dates_1000`
35.4 µs, `encode_iso_dates_1000` 15.5 µs, `decode_rfc3339_instants_1000` 74.4 µs, `encode_rfc3339_instants_1000`
32.5 µs, `full_date_1000` 26.3 µs. Its `date_ops` and `duration_ops` rows agree with the new-code rounds in the next
section to within the noise (for example `weekday/1000` 1.06 µs, `add_thirty_days/1000` 7.12 µs,
`last_day_of_month/1000` 4.46 µs).

`benches/service_bench.rs`:

| Benchmark | Time |
|---|---|
| `timestamps/decode_plans/1`, `/1000`; `encode_plans/1`, `/1000` (moved here, IDs unchanged) | 775 ns, 800 µs; 556 ns, 460 µs |
| `timestamps/decode_tasks/1`, `/1000`; `encode_tasks/1`, `/1000` | 1.22 µs, 1.14 ms; 896 ns, 748 µs |
| `timestamps/decode_audit_logs/1`, `/1000`; `encode_audit_logs/1`, `/1000` | 561 ns, 554 µs; 352 ns, 287 µs |
| `validation/valid_payload`, `several_problems`, `oversized_arrays` | 90.4 ns, 167 ns, 4.91 µs |
| `merge/typical_pair`, `many_keywords_half_overlapping` | 1.86 µs, 1.05 ms |
| `search/index_one_document` | 136 ms |
| `search/exact`, `fuzzy`, `phonetic`, `exact_kind_filtered` | 25.7 µs, 174 µs, 9.9 µs, 27.2 µs |
| `search/duplicate_candidates/10`, `/50` | 146 µs, 152 µs |
| `capacity_rollups/summed_percent/40`, `/400`; `utilization/40`, `/400` | 18.3 ns, 174 ns; 525 ns, 5.05 µs |
| `cpm/analyze/100`, `/1000`, `/4000`, `/12667` | 279 µs, 2.97 ms, 13.7 ms, 66.0 ms |
| `auth/enforce_valid_token_read`, `_write`; `refuse_no_token`, `public_path` | 25.7 µs, 25.7 µs; 17.3 ns, 17.3 ns |
| `cursor/first_page`, `signed_next_page`, `refuse_forged_cursor`, `next_link` | 342 ns, 498 ns, 197 ns, 16.9 ns |
| `public_roadmap/slug_from_title`, `public_id`, `source_hash_30_detail_lines`, `shown_translations_full_item`, `tag_and_detail_checks` | 233 ns, 10.4 ns, 1.95 µs, 12.0 µs, 1.51 µs |
| `dhcw_import/parse_example_spreadsheet`, `dry_run_example_spreadsheet` | 35.9 µs, 90.3 µs |

The three row-JSON pairs match the jiff column of "Date handling before and after" (same code, now in this file).
`cpm/analyze` is about 35% slower than on 2026-11-15 (279 µs against 203 µs at 100 tasks); the CPM code did not
change in this work, and the machine was busier, but the difference was not investigated.

`project-portfolio-management-matcher-with-rust/benches/match_pair.rs` (not changed by this work):

| Benchmark | Time | 2026-10-10 |
|---|---|---|
| `match_pair/identical_clone`, `fuzzy_near_match`, `unrelated_pair` | 301 ns, 4.18 µs, 4.23 µs | 98 ns, 4.08 µs, 3.73 µs |
| `deterministic/shared_jira_key`, `same_owner_code` | 108 ns, 300 ns | 108 ns, 99 ns |
| `rank/10`, `/100`, `/1000` | 43.1 µs, 434 µs, 4.34 ms | 50 µs, 376 µs, 3.80 ms |
| `config_variants/default`, `strict`, `lenient` | 4.16, 4.19, 4.16 µs | 4.04, 4.06, 4.17 µs |
| `field_arrays/goals/10`, `/100`, `/1000` | 7.13 µs, 49.8 µs, 1.05 ms | 6.8 µs, 50 µs, 1.19 ms |
| `field_arrays/relationships/10`, `/100`, `/1000` | 11.9 µs, 89.2 µs, 1.46 ms | 11.6 µs, 87.6 µs, not run |
| `field_arrays/keywords/…`, `tags/…` (10, 100, 1000) | 5.70 µs, 33.5 µs, 998 µs; 6.13 µs, 37.7 µs, 1.22 ms | not run |

`identical_clone` and `same_owner_code` take three times what they did on 2026-10-10 (the rest agree); the matcher has
changed since then (0.2.2, its mutation-testing work). Not investigated here.

## The date types, one operation at a time, and the calendar arithmetic made cheaper (measured 2026-11-18)

`datetime/benches/datetime_bench.rs` times each operation the slow rows above are made of, on one date (`…/1`) and
over the same thousand dates the domain rows use (`…/1000`), and the same step on `jiff::civil::Date` directly
(`jiff_…`), so a cost can be put down to the wrapper or to jiff. It showed jiff 1.0 doing two things much faster than
this crate's own integer code: reading a weekday (0.9 ns, against 3.6 ns through a Hinnant day number) and stepping
a date across a month end (3 ns, against 13 ns through Hinnant's `civil_from_days` and a checked `from_ymd_opt`).
`Date::weekday`, the day number, the difference of two dates and a day step that leaves the month now go through
jiff's own arithmetic (jiff 1.0 converts a date to its day number with Neri-Schneider, no branches or divisions).
A step jiff refuses (one longer than its range of day numbers, such as the whole span from -9999-01-01, which still
lands in range) is retried through the absolute day number, so no result changes. A unit test
(`datetime/src/date.rs`, `jiff_day_numbers_agree_with_the_algorithms_they_replaced_on_every_date`) checks the new
paths against the old integer algorithms on every one of the 7.3 million dates in range, and day steps on every
eleventh date and on every date within 20,000 days of either end; the service's golden tests (`src/datetime/golden.rs`)
and the crate's other tests pass unchanged.

| | |
|---|---|
| Date | 2026-11-18, 01:28 to 01:44 |
| Machine | Apple M4 Max (16 cores), macOS 27.2.1, **shared**: other sessions' builds held the one-minute load average between 9.8 and 19.6 |
| Toolchain | rustc 1.100.0, release profile |
| Method | the old `date.rs` (commit `a6f8f3c9`) and the new one swapped in and out of the same tree: old, new, old, new, each round `cargo bench -p project-portfolio-management-datetime --bench datetime_bench -- --warm-up-time 1 --measurement-time 3 date_ops` then the domain crate's `calculation_bench … timestamps/` |
| Reported | Criterion's point estimate; "Ratio" is the new code's faster round over the old code's faster round (under 1 is faster) |

The operations:

| Benchmark (`date_ops/…`, one date; a thousand) | Old (two rounds) | New (two rounds) | Ratio |
|---|---|---|---|
| `weekday/1`; `/1000` | 3.87, 3.57 ns; 3.65, 3.47 µs | 1.09, 1.03 ns; 1.10, 1.04 µs | **0.29; 0.30** |
| `jiff_weekday/1000` (jiff alone) | 0.95, 0.90 µs | 0.97, 0.91 µs | 1.01 |
| `date_minus_date/1000` | 3.45, 3.16 µs | 2.36, 2.56 µs | **0.75** |
| `add_one_day/1000` (one in thirty crosses a month) | 1.91, 1.82 µs | 2.24, 2.22 µs | 1.22 |
| `add_seven_days/1000` | 4.42, 4.17 µs | 3.50, 3.25 µs | **0.78** |
| `add_thirty_days/1`; `/1000` (every one crosses a month) | 15.2, 14.3 ns; 14.2, 13.0 µs | 7.27, 6.68 ns; 6.54, 6.60 µs | **0.47; 0.50** |
| `jiff_add_thirty_days/1000` (jiff alone) | 3.02, 2.96 µs | 5.16, 5.09 µs | 1.72 |
| `monday_of/1000` | 7.10, 6.67 µs | 3.96, 4.05 µs | **0.59** |
| `days_of_week/1000` (seven dates each) | 16.2, 15.2 µs | 17.0, 17.0 µs | 1.12 |
| `from_isoywd_opt/1000` | 19.5, 18.2 µs | 11.6, 11.3 µs | **0.62** |
| `last_day_of_month/1000` | 15.5, 14.6 µs | 4.35, 5.32 µs | **0.30** |
| `iso_week/1000`, `add_months_13/1000`, `from_ymd_opt/1000` | 3.06, 3.29, 1.60 µs (faster rounds) | 3.21, 3.42, 1.55 µs | 1.05, 1.04, 0.97 |
| `succ_opt/1000`, `pred_opt/1000`, `cmp/1000`, `holiday_contains/1000`, `ordinal/1000` | 1.66, 1.90 µs; 547, 4,750, 579 ns | 1.69, 1.72 µs; 586, 4,790, 568 ns | 1.02, 0.91, 1.07, 1.01, 0.98 |
| `duration_ops/*` (`days`, `num_days`, `add`, `neg`, `hours_to_days`) | 0.4 to 2.4 ns each | unchanged | about 1.00 |

The domain functions the regression was recorded in (`domain/benches/calculation_bench.rs`, same rounds):

| Benchmark (`timestamps/…`) | Old (two rounds) | New (two rounds) | Ratio | chrono, 2026-11-18 (above) |
|---|---|---|---|---|
| `report_schedule_next_monthly_1000` | 22.0, 20.6 µs | 7.76, 8.61 µs | **0.38** | 6.6 µs |
| `business_day_index_1000` | 36.8, 33.1 µs | 18.7, 24.3 µs | **0.56** | 13.5 µs |
| `expand_absences_20` | 4.67, 4.42 µs | 2.82, 3.19 µs | **0.64** | 1.4 µs |
| `iso_week_start_and_days_1000` | 79.9, 71.9 µs | 61.4, 77.8 µs | 0.85 | 27.0 µs |
| `financial_year_of_1000` | 43.6, 40.7 µs | 38.0, 43.0 µs | 0.94 | 33.9 µs |
| `parse_month_add_months_1000` | 79.5, 69.0 µs | 65.4, 85.4 µs | 0.95 | 86.5 µs |
| `parse_flex_date_mixed_1000` | 26.3, 26.5 µs | 23.5, 28.7 µs | 0.89 | 38.0 µs |
| `tracker_import_parse_date_iso_1000`, `_jira_1000` | 28.3, 84.2 µs (faster rounds) | 27.9, 80.6 µs | 0.98, 0.96 | 51.0, 90.3 µs |

How to read it:

- **Where the time went.** The weekday was the largest share of the business-day index and of `monday_of`, and the
  cross-month step was most of a monthly report schedule (each month's last day is the first of the next minus a
  day) and of `from_isoywd_opt`. Both are now jiff's own code, and the rows built on them are a third to a half
  cheaper. Against the chrono figures (measured a day earlier at a different load, so only roughly comparable) the
  report schedule is now close to chrono's, the business-day index and absence expansion about 1.5 to 2 times it.
- **What did not improve, and why.** An ISO week to its seven days is still about twice chrono's: `days_of_week`
  (seven day steps, nearly all inside the month) did not get faster, and `add_one_day` is about 0.4 ns a date slower
  in the new build. The same-month fast path is the same code; the measured difference is the larger `add_days`
  being inlined differently. The `jiff_add_thirty_days` control (jiff alone, code untouched) is 1.7 times slower in
  the new build for the same kind of reason, which also says how far a codegen change alone can move one row.
  Formatting the financial year's label, not date arithmetic, is most of `financial_year_of`.
- **Noise.** Two rounds a side, on a machine at load 10 to 20: rows that differ by less than about 15% between the
  two sides (`iso_week`, the parsers, `financial_year_of`) are not a measured change.
- **Not done:** an `#[inline(always)]` on `add_days`, or a day-number representation, to recover the same-month step;
  a back-to-back run against chrono on the new code.

## The calculation engines and date handling (measured 2026-11-17, a heavily loaded machine)

Criterion benchmarks for the pure engines behind the schedule-risk, cost-risk, leveling, schedule-health, MSPDI and
earned-value routes, and for the date and time handling the move from `chrono` to `jiff` will change:
`project-portfolio-management-service-with-rust/benches/calculation_bench.rs` when this was measured. Nothing here
touches PostgreSQL. The file named no `chrono` type and called no `chrono` function, so it compiled and measured
unchanged after the migration.

**Where these rows are now (moved 18 November 2026, IDs unchanged):** `schedule_risk`, `cost_risk`, `leveling`,
`schedule_health`, `mspdi`, `earned_value`, and the `timestamps` rows from `tracker_import_parse_date_iso_1000` to
`expand_absences_20`, are in the domain crate's `domain/benches/calculation_bench.rs`; `timestamps/decode_…` and
`encode_…` of `plans`, `tasks` and `audit_logs` are in the service's `benches/service_bench.rs`;
`timestamps/decode_iso_dates_1000`, `encode_iso_dates_1000`, the two `rfc3339_instants_1000` rows and
`full_date_1000` are in the datetime crate's `datetime/benches/datetime_bench.rs` (`full_date_1000` now calls
`Date::parse_from_str(s.trim(), "%Y-%m-%d")`, which is all `plan_templates::full_date` does). The same rows on
18 November, on the new layout, are in "Every bench on the new layout" above.

| | |
|---|---|
| Date | 2026-11-17 |
| Machine | Apple M4 Max, macOS 27.2.1. **Heavily loaded**: other projects' builds and mutation runs held the load average between 97 and 190 for the whole run, and did not stop in the quarter of an hour waited for them |
| Toolchain | rustc 1.100.0, release profile |
| Code | commit `b1d8748c` plus this file |
| Command | `cargo bench --bench calculation_bench -- --warm-up-time 1 --measurement-time 3` |
| Reported | the middle value of Criterion's range (time per call) |

**How loaded:** `service_bench`'s `cpm/analyze/100` and `/1000`, run straight after on the same machine, took 767 µs
and 5.77 ms, against 203 µs and 2.19 ms on 2026-11-15: about three times slower. Read every figure below as up to
three times what a quiet machine gives.

| Benchmark | Time | What it says |
|---|---|---|
| `schedule_risk/simulate_default_iterations/100`, `/1000` | 1.96 s, 11.7 s | 2,000 iterations (`DEFAULT_ITERATIONS`), each a critical-path run: 2,000 times the same-day `cpm/analyze` (767 µs, 5.77 ms) is 1.5 s and 11.5 s, so nearly all of it is the 2,000 CPM runs. From the 2026-11-15 CPM figures, a quiet machine would take about 0.4 s and 4.4 s (not measured) |
| `cost_risk/simulate_default_iterations/100`, `/900` | 24.8 ms, 223 ms | 5,000 iterations over lines plus a risk event per ten lines; linear in lines. 900 lines and 90 events is near the most the work cap allows at the default iterations |
| `leveling/propose/51` | 3.18 ms | 5 streams of 10 tasks sharing 3 people: 20 over-runs, 4 moves, 2 left unresolved |
| `leveling/propose/201` | 1.82 s | 20 streams: 40 over-runs, 18 moves, 44 unresolved, and the proposal **truncated** at `MAX_ITERATIONS` (3,000 re-analyses); the cap is what bounds it |
| `schedule_health/assess/100`, `/1000` | 766 µs, 7.57 ms | the fourteen checks, two CPM runs among them; linear |
| `mspdi/parse/sample` | 16.6 µs | the unit tests' sample file (3 KB, 5 tasks) |
| `mspdi/parse/generated_1000`, `generated_5000` | 2.19 ms, 12.0 ms | 399 KB and 2.0 MB; linear in the file |
| `mspdi/write/sample`, `generated_1000`, `generated_5000` | 3.86 µs, 829 µs, 12.1 ms | the export. **Grows with the square of the plan**: five times the tasks costs about fifteen times as much, because each task scans every link for its predecessors (`links.iter().filter(…)` in `mspdi::write`) |
| `earned_value/percent_complete_points/100`, `/1000` | 564 ns, 4.73 µs | linear |
| `earned_value/block/12_monthly_periods` | 23.2 µs | one currency's figures over a one-year baseline |
| `earned_value/block/60_monthly_periods`, `260_weekly_periods` | 1.30 ms, 3.50 ms | five-year baselines. **Quadratic**: five times the periods costs fifty-six times as much, because earned schedule tries each elapsed day in turn and each try (`pv_after`, 1.3 µs at 60 periods) walks every period |
| `earned_value/pv_after/12_monthly_periods`, `60_…`, `260_weekly_…` | 111 ns, 1.34 µs, 1.63 µs | one planned-value reading |
| `earned_value/eac_variants_tcpi_recommended` | 41.7 ns | the EVM arithmetic is nothing |
| `timestamps/decode_plans/1`, `/1000` | 1.15 µs, 1.47 ms | `plans` rows from JSON (two timestamps, a small payload in `data`) |
| `timestamps/encode_plans/1`, `/1000` | 2.13 µs, 1.30 ms | and back |
| `timestamps/decode_tasks/1`, `/1000` | 2.23 µs, 1.94 ms | `tasks` rows: four timestamps and four dates of 36 columns |
| `timestamps/encode_tasks/1`, `/1000` | 4.49 µs, 1.12 ms | |
| `timestamps/decode_audit_logs/1`, `/1000` | 778 ns, 908 µs | |
| `timestamps/encode_audit_logs/1`, `/1000` | 845 ns, 489 µs | |
| `timestamps/decode_iso_dates_1000`, `encode_iso_dates_1000` | 126 µs, 100 µs | the `Date` alias through serde, about 0.1 µs a date |
| `timestamps/decode_rfc3339_instants_1000`, `encode_rfc3339_instants_1000` | 182 µs, 300 µs | the `DateTimeWithTimeZone` alias; writing an instant costs more than reading one |
| `timestamps/full_date_1000`, `tracker_import_parse_date_iso_1000` | 59.8 µs, 59.1 µs | the service's `YYYY-MM-DD` parsers |
| `timestamps/tracker_import_parse_date_jira_1000` | 114 µs | Jira's `15/Oct/26 12:00 AM` |
| `timestamps/parse_flex_date_mixed_1000` | 148 µs | `YYYY`, `YYYY-MM` and `YYYY-MM-DD`, a third each |
| `timestamps/iso_week_start_and_days_1000` | 83.5 µs | `2026-W40` to its Monday and seven days |
| `timestamps/parse_month_add_months_1000` | 251 µs | `YYYY-MM`, then thirteen months on |
| `timestamps/business_day_index_1000` | 55.3 µs | `WorkCalendar::is_working` and `index_of` |
| `timestamps/report_schedule_next_monthly_1000` | 33.7 µs | `report_schedules::next_after` |
| `timestamps/financial_year_of_1000` | 174 µs | `financial_year::year_of`, which formats each year's label; the bench keeps the 1,000 years |
| `timestamps/expand_absences_20` | 2.33 µs | twenty absences of one to four weeks, to days |

How to read it:

- **The `timestamps` numbers are the `chrono` baseline.** Re-run the same command on the same machine after the move
  to `jiff` and compare. Because this run was so loaded, the fair comparison is to run this file on the last `chrono`
  commit and on the `jiff` commit **back to back**, on a quiet machine, rather than against this table. (Done on
  2026-11-18, back to back on a quieter machine: the section above.)
- **Two quadratics.** The MSPDI export and earned schedule both grow with the square of their input. Neither is a
  problem at the sizes measured (12 ms for the largest file the import accepts; 3.5 ms for five years of weekly
  periods), but both are a map lookup (links by successor) or a binary search (planned value only rises with time)
  away from linear. Not changed here.
- **The Monte Carlo is the CPM, 2,000 times.** A schedule-risk request on a 1,000-task plan takes seconds even on a
  quiet machine; the work cap (`MAX_WORK`, 5,000,000 iterations times tasks) is what keeps a larger one from taking
  longer. Making the CPM cheaper per run is the lever, not the sampling.
- **Leveling is bounded by its cap,** not by the plan: the 201-task case stops at 3,000 re-analyses and says so
  (`truncated`).

### Not measured

- Anything that needs the database: loading the network, the baselines or the rows, and the whole request.
- Encoding the engines' outcomes as the response JSON.
- The timestamp helpers that take a `DateTime<Utc>` (`retention::cutoff`, `break_glass::expires_at`,
  `tz::local_today`, `planner::day_window`): this file cannot build one without naming `chrono`, and the
  `DateTimeWithTimeZone` alias is a fixed-offset type, not `Utc`. Parsing a query parameter's RFC 3339 instant is
  private to its handlers, so the closest measured is `decode_rfc3339_instants_1000`.
- A quiet machine: see "How loaded" above.

## Duplicate check (PR-9, measured 2026-12-29)

The [NFR-2](spec/07-non-functional-requirements.md) p99 limit of 500 ms held for all three samples.
These are short, single-node observations. The largest request test used 1,002 plans, well below the
hundreds of thousands in NFR-1. The machine was shared with other work including a Rust build.
The 202-plan sample was slower than the 1,002-plan sample, so these runs cannot establish a scaling curve.

### HTTP request

One Apple M4 Max (16 CPU cores, 128 GiB, macOS 27.2.1) ran oha 1.16.0, the service and PostgreSQL 18.7
on loopback. The service was the release build at `8d67e0bf` with the PR-9 load script, `container-dev`,
one demonstration PASETO identity, rate limiting and OTLP off, local search, no Redis or worker.
Each sample started with a fresh database, index and service process. The seed made two tasks with one
dependency per requested plan, plus a family and a write target. The plan counts came from PostgreSQL
after seeding. Peak RSS is the service process high-water mark from `wait4`, including seeding.

| Stored plans | Tasks | HTTP responses | Errors | p50 ms | p95 ms | p99 ms | Peak RSS MiB |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 40 | 3,470 | 0 | 8.6 | 105.8 | 250.7 | 113.8 |
| 202 | 400 | 1,755 | 0 | 17.3 | 200.6 | 288.6 | 163.2 |
| 1,002 | 2,000 | 2,874 | 0 | 12.0 | 115.2 | 252.0 | 215.9 |

Run [the load script](docs/testing/load-testing.md#load-testmjs) with `seed --plans N --tasks 2` for
N = 20, 200 and 1,000. Use the same base URL and token for the seed and the following command.

```sh
node scripts/load-test.mjs run --base "$BASE" --token "$TOKEN" --only "duplicate check" \
  --seconds 10 --concurrency 8 --slo-p99-ms 500 --max-error-rate 0
```

Every counted response was HTTP 200. The error rate was 0% under the load script's deadline rule.
Tantivy logged missing segment warnings during the largest seed. The HTTP run checked the seed's write
target before timing but did not verify index completeness or duplicate recall.

### Search index retrieval

On the same machine, `cargo bench --locked --bench service_bench -- duplicate_retrieval --noplot --sample-size 30`
in the service directory timed a fixed query against a fresh index for each size. Every generated name
contains “Modernization”, a word in the probe. The benchmark verified the live document count and
the returned ID count before timing. The route asks for up to 2,000 candidates and scores up to 200
visible plans. These Criterion estimates cover retrieval of the IDs only. Index construction, database
access, authorization, scoring and HTTP are outside the timed loop.

| Indexed plans | IDs retrieved | Time per query | Criterion interval |
| ---: | ---: | ---: | ---: |
| 500 | 500 | 226.25 µs | 225.09–227.52 µs |
| 5,000 | 2,000 | 746.37 µs | 740.46–752.63 µs |
| 50,000 | 2,000 | 1.6976 ms | 1.6876–1.7118 ms |

## The service under load, every scenario, with login off and on (measured 2026-11-15)

[`scripts/load-test.mjs`](scripts/load-test.mjs) `seed`, `run`, `ramp` and `soak`, after RG-17 added the
portfolio-wide aggregates, search, the roadmap routes and the public reader, and login.

| | |
|---|---|
| Machine | Apple M4 Max, macOS 27.2.1. **The load tool, the service and PostgreSQL all on this one machine**, the database in a Podman virtual machine, and the machine shared with other work |
| Service | release build of commit `c428fa6a` plus this change; `container-dev` profile; rate limiting off; `PUBLIC_ROADMAPS=on`; log level `warn`. OTLP export was **on** (to a collector that was not there), because the run set `PROJECT_PORTFOLIO_MANAGEMENT_OTLP_ENDPOINT`, which is not read; the guide now says so |
| Login | off for the first run; **on** for the second (`REQUIRE_AUTH=true`, the published demonstration key, one PASETO token for every request but the public reader's) |
| Database | PostgreSQL 18, a fresh database: 200 plans of 50 tasks (10,000 tasks, 9,800 dependencies), 50 Product plans in one product family with a colour, each with a roadmap of 8 items (25 of the 50 roadmaps published), and one plan of 5,000 tasks |
| Seed | 103 seconds through the API (`seed --plans 200 --tasks 50 --large 5000`) |
| Command | `run --seconds 10 --concurrency 32 --public` (and `--token …` for login on) |

| Scenario | Req/s, login off | p50 / p95 ms, off | Req/s, login on | p50 / p95 ms, on | Errors (off, on) |
|---|---|---|---|---|---|
| list plans (first page) | 1886 | 15 / 28.8 | 1712 | 18 / 24.9 | 0, 0 |
| read one plan | 4659 | 6.2 / 9.5 | 3213 | 9.8 / 12.6 | 0, 0 |
| list a plan's tasks | 1790 | 17.2 / 22.9 | 1196 | 26.3 / 32.6 | 0, 0 |
| critical path of a plan | 4126 | 7.5 / 9.8 | 2803 | 11.1 / 14.9 | 0, 0 |
| issues register | 1162 | 10.8 / 93.8 | 1985 | 15.8 / 21.6 | 0, 0 |
| milestones across plans | 2498 | 9.8 / 26.8 | 8452 | 3.6 / 5.5 | 0, 0 |
| duplicate check | 1226 | 22.7 / 44.9 | 1336 | 23.1 / 30 | 0, 0 |
| create a task (write) | 1251 | 24.4 / 33 | 906 | 34.4 / 39.9 | 0, 0 |
| read a task | 2273 | 13.7 / 17.2 | 2537 | 12.3 / 15.4 | 0, 0 |
| at a glance (aggregate) | 827 | 37.8 / 49.2 | 928 | 32 / 51.4 | 0, 0 |
| executive health (aggregate) | 902 | 33.9 / 48.4 | 1068 | 29.7 / 34.1 | 0, 0 |
| lifecycle funnel (aggregate) | 1332 | 23.6 / 29.7 | 1488 | 21.2 / 25.5 | 0, 0 |
| prioritization (aggregate) | 993 | 31.7 / 39.6 | 1049 | 30 / 34.4 | 0, 0 |
| capacity (aggregate) | 2794 | 11.1 / 13 | 1834 | 18.1 / 25.9 | 0, 0 |
| risk heatmap (aggregate) | 1852 | 16.9 / 20.1 | 1622 | 18.4 / 27.8 | 0, 0 |
| portfolio money (aggregate) | 54 | 466.1 / 825.1 | 67 | 478.2 / 611 | 0, 0 |
| full-text plan search | 1903 | 15.2 / 27.5 | 2526 | 12.1 / 16.1 | 0, 0 |
| editors' roadmap list | 2397 | 12.7 / 18.9 | 3456 | 9.1 / 11.9 | 0, 0 |
| product families | 3673 | 7.9 / 13.8 | 3734 | 6.8 / 19.2 | 0, 0 |
| public reader: list (no token) | 4263 | 6.9 / 10.4 | 3615 | 7 / 17.8 | 0, 0 |
| public reader: one roadmap (no token) | 2416 | 12.2 / 19.4 | 2101 | 12.4 / 31.5 | 0, 0 |
| list tasks of a LARGE plan (5000) | 412 | 75.7 / 103.4 | 303 | 97.2 / 172.6 | 0, 0 |
| critical path of a LARGE plan (5000) | 218 | 133.4 / 224.2 | 254 | 117.9 / 163.9 | 0, 0 |

**Login costs nothing measurable here.** The two columns differ by about as much as two runs of the same thing do
on this machine; the benchmark above puts a token check at 26 µs, against requests of milliseconds.

**One aggregate is slow:** `GET /api/portfolio-money` answers 54 to 67 requests a second with a median near half a
second, where every other aggregate answers 800 to 2,800. With `--slo-p95-ms 250` the run names it and exits 1.
It was RG-18 in [`tasks.md`](tasks.md): each programme read every plan beneath it with statements of its own.
**Fixed the same day:** on a fresh database of the same shape, 494 requests a second at a median of 64 ms and a
p95 of 71 ms (`run --only "portfolio money"`, 32 connections, 10 seconds), about eight times the throughput; the
neighbouring aggregates in that run (858 and 911 a second) match the table.

**Memory** rose from 158 MB to 1,466 MB over the login-off run and from 34 MB to 1,534 MB over the login-on run.
A three-minute soak afterwards (`soak --minutes 3 --concurrency 16`, about 636,000 requests, no errors, worst p95
12.9 to 14.5 ms) held at **1,107 MB every minute**, so it reads as a high-water mark left by the large answers (the
5,000-task plan's task list and critical path), not a leak. Not run for hours.

**Where throughput stops growing** (`ramp --seconds 5 --max-concurrency 256 --slo-p95-ms 250`, login off): the
connections are doubled from 1 until two steps in a row fail to beat the best throughput by 10%, p95 passes the SLO,
or errors appear; the knee is the best step before that.

| Scenario | Knee (connections) | Req/s there | p95 ms there | Why it stopped |
|---|---|---|---|---|
| list plans (first page) | 32 | 2125 | 21.5 | throughput no higher than 2125 req/s past 32 connections |
| read one plan | 32 | 4770 | 8.5 | throughput no higher than 4770 req/s past 32 connections |
| create a task (write) | 128 | 1235 | 133 | p95 267.2 ms over the 250 ms SLO at 256 connections |
| at a glance (aggregate) | 16 | 744 | 29.4 | throughput no higher than 744 req/s past 16 connections |
| portfolio money (aggregate) | - | - | - | p95 420.7 ms over the 250 ms SLO at 1 connections |
| public reader: list (no token) | 16 | 3541 | 7.8 | throughput no higher than 3541 req/s past 16 connections |

Five-second steps on a shared machine are noisy (a first version of `ramp` that stopped at the first dip put two
of these knees at 2 connections); read the knee as "about this many", and the 32-connection table above as
throughput near the knee for most scenarios. Creating tasks keeps scaling to 128 connections because each waits on
the database, not the CPU.

## The service under load (measured, with strong caveats)

A repeatable test: [`scripts/load-test.mjs`](scripts/load-test.mjs) (`seed`, `run`, `soak`; needs Node and
[`oha`](https://github.com/hatoo/oha)). Recorded 2026-10-10.

| | |
|---|---|
| Machine | Apple M4 Max, macOS 26.6.1. **The load tool, the service and PostgreSQL all ran on this one machine**, the database in a Podman virtual machine |
| Service | release build of the service at commit `07453f0` plus the work in this commit; `container-dev` profile (**login and rate limiting off**, so the numbers are the service's work, not a 401 or 429) |
| Database | PostgreSQL 18 (Alpine), default settings, empty before seeding |
| Data | 300 plans of 100 tasks (30,000 tasks, 29,700 dependencies), one write-target plan, and one **large plan of 12,667 tasks** |
| Command | `node scripts/load-test.mjs run --seconds 20 --concurrency 32` (32 connections, 20 seconds per scenario) |

Results of the last of three runs (the others differ, see below):

| Scenario | Requests | Req/s | p50 ms | p95 ms | p99 ms | Slowest ms | Errors |
|---|---|---|---|---|---|---|---|
| list plans (first page) | 28060 | 1404 | 20.2 | 40.8 | 64.3 | 125 | 0 |
| read one plan | 27514 | 1377 | 13.5 | 66.7 | 80.4 | 148.1 | 0 |
| list a plan's tasks | 11327 | 568 | 35 | 153.3 | 186.3 | 247.5 | 0 |
| critical path of a plan | 1945 | 99 | 354.8 | 471.9 | 498.1 | 534.6 | 0 |
| issues register | 103414 | 5172 | 5.1 | 12.9 | 20 | 200.2 | 1 |
| milestones across plans | 123505 | 6176 | 5.1 | 6.6 | 7.7 | 113.9 | 0 |
| duplicate check | 11887 | 596 | 52.5 | 68.1 | 77.4 | 428.7 | 0 |
| create a task (write) | 16669 | 835 | 36.6 | 48.6 | 64.6 | 109 | 0 |
| read a task | 41696 | 2086 | 15 | 18.1 | 23.7 | 47.3 | 0 |
| list tasks of a LARGE plan (12667) | 320 | 18 | 1900.2 | 3254.6 | 3579.4 | 3872.5 | 122 |
| critical path of a LARGE plan (12667) | 210 | 12 | 2512 | 5759.6 | 6680 | 7967.9 | 178 |

`Errors` in the two LARGE rows are requests that did not finish before the tool's timeout; in the others an
error is a connection failure or a non-2xx answer (one each in the issues-register row, unexplained).

**How much to trust it.** Run to run, the same scenario moved by a factor of two to four (the critical-path row
gave 408, 239 and 99 requests a second in three runs), because the machine was shared with other work and the
database was growing between runs. Read the table as an order of magnitude: **an ordinary request on a
100-task plan answers in tens of milliseconds at 32 connections; a critical-path calculation takes a few
hundred.** Do not read it as capacity.

**The soak** (`soak --minutes 6 --concurrency 16`, a mixed read workload, about 800,000 requests): 4 errors;
the worst 95th percentile was 152 ms in the first minute and 95 ms in the last; the service's resident memory
stayed between 1,033 and 1,094 MB with no upward trend over the six minutes. That memory is high because it
had just served the large plan (it was 265 MB before the run); it did not fall afterwards.

### What the test found

1. **A very large plan is a cliff.** (*The critical-path figures in this item and in the two LARGE rows above were taken on a plan whose tasks had no start date, so most of the schedule was unplaced; they are withdrawn. The task-list figures stand. See "Before and after" below for the corrected critical-path numbers.*) With 12,667 tasks in one plan, listing its tasks returned about 400 KB
   and took roughly 1.9 seconds at the median under load (3.3 s at the 95th percentile), and the critical-path
   calculation took 2.5 seconds at the median and about 5.8 at the 95th percentile. Memory rose from 265 MB to
   about 1.2 GB. A plan of 100 tasks is two orders of magnitude cheaper. The task list of a plan was not paged when this was measured;
   it now is (RG-15, `limit`/`offset` and a 2,000-task ceiling), but that change was **not re-measured**.
   The critical-path cost is still open (RG-16 in [`tasks.md`](tasks.md)).
2. **Writing 60,000 rows through the API (30,000 tasks and 29,700 dependencies, 16 at a time) took 579
   seconds**, about 100 a second, much slower than the 600 to 800 task-creates a second the write scenario
   reaches against a small plan. The slowdown was not investigated.
3. A spot check that cannot be generalised: the first soak (before the write scenario was given its own plan)
   showed a 3.6-second 95th percentile and 1.7 GB, because the write scenario had grown the plan the reads
   used to 12,667 tasks. The test now keeps them apart.

### Before and after for the large plan (RG-15, RG-16)

Measured on the same machine and set-up as above, a fresh database holding one plan of 12,667 tasks chained
by 12,666 dependencies with the first task dated (so the schedule really places every task), one connection and
four connections, ten seconds each, the old build and the new build against the same data:

| Request | Before, 1 connection (p50) | After, 1 connection (p50) | Before, 4 (p50) | After, 4 (p50) |
|---|---|---|---|---|
| task list, one page of 100 | 262 ms (the old build ignored `limit` and sent all 475 KB) | **6 ms** | 320 ms | **9 ms** |
| critical path, whole plan | 879 ms | **331 ms** | 1,184 ms | **533 ms** |

Where the remaining 330 ms of one critical-path request goes (a timing probe, since removed): loading the
network from the database about 110 ms, the scheduling calculation itself about 55 ms, building the answer about
135 ms, writing it out about 20 ms, for a **10.8 MB** answer. The calculation is not the problem: the pure
function takes 52 ms for 12,667 tasks and 148 ms for 30,000 (`cargo test -p project-portfolio-management-domain --release
large_plan_timing -- --ignored --nocapture`, from the service directory). What was avoidable was a linear search inside the per-task loop (quadratic overall),
now a map lookup. Above 5,000 tasks the full answer is now refused with a 413 that names the two ways out (`?only=critical`, `?full=true`), so a 10.8 MB answer is never an accident. `GET …/cpm?only=critical` returns only the critical and near-critical tasks, but **in this
test every task is critical (it is a single chain), so it did not shrink the answer here**; it is covered by a
request test on a network with float. The earlier "2.5 s" figure for this request was taken at 32 connections on
a plan whose tasks had no start date, so it mostly measured loading and writing an answer of unplaced tasks;
please read this table instead.

### Not measured

- A database much larger than 300 plans; any other hardware; network latency between the tiers; the front end
  (the browser); rate limiting switched on (login on was measured on 2026-11-15, above); many different users; a long soak (hours or days);
  failure behaviour when the database is slow or down.

## Creating a plan, before and after moving index writes to the blocking pool (measured 2026-10-23)

CQ-10 moved the search-index write for a create from the async runtime to `spawn_blocking` (still awaited by the request). Release builds of commit `5ed2c1e` (before) and `00e91fc` (after), one `POST /api/plans`, 32 connections, 20 seconds, `oha`, `container-dev` profile (login and rate limiting off), OTLP export off, log level `warn`, PostgreSQL 18 in a Podman VM on the same Apple M4 Max as the client. The database was empty at first and grew across runs; the same body every time.

| Build | Run | Completed | Req/s | p50 ms | p95 ms | p99 ms | Errors |
|---|---|---|---|---|---|---|---|
| before | 1 | 237 | 12 | 3074 | 4562 | 5516 | 56 × 500 |
| before | 2 | 179 | 11 | 2771 | 8323 | 9172 | 51 × 500 |
| after | 1 | 126 | 8 | 3677 | 7884 | 8331 | 0 |
| after | 2 | 99 | 7 | 4311 | 7956 | 8553 | 0 |
| after | 3 | 128 | 8 | 3902 | 8343 | 8434 | 0 |
| after | 4 | 83 | 6 | 7856 | 8653 | 9225 | 0 |

(Earlier runs with debug logging and OTLP export on were discarded: they measured the logging.)

A third build adds **group commit** (CQ-10): writers add their document under the lock, then share one commit instead of each paying for its own, and each still returns only once its own write is searchable. Same method, with a fresh database (the others had grown):

| Build | Run | Completed | Req/s | p50 ms | p95 ms | p99 ms | Errors |
|---|---|---|---|---|---|---|---|
| group commit | 1 | 1118 | 57 | 526 | 608 | 2879 | 0 |
| group commit | 2 | 1313 | 67 | 371 | 453 | 4232 | 0 |
| group commit | 3 | 950 | 49 | 555 | 615 | 652 | 0 |
| group commit | 4 | 1048 | 54 | 560 | 695 | 720 | 0 |

That is about eight times the throughput and a p50 of about half a second instead of three or more seconds. The p99 is 0.65 to 4.2 s (two runs had a slow tail I did not explain), against 8 to 9 s. The comparison is not clean: the database was fresh for this build and had grown for the other two.

What the first two builds show: **p99 did not improve** (about 8 to 9 s after; 5.5 to 9 s before), and throughput fell, but the "before" build also answered about a quarter of its requests with `500` (nothing was logged at `warn`; the cause is not known), which the "after" build did not. A single create takes about 87 ms with no concurrency, so the limit is the per-create index `commit()` (it syncs to disk), not which thread runs it. Moving it off the runtime stops a blocked runtime from failing requests; it does not make creates faster. Batching commits is the change that would, and the third build does it.

What it does not show: only four to six runs, large variance, a growing database, one machine for everything. Treat the direction as indicative, not the figures.

## Limits that are not measurements

- Do not read the matcher numbers as request latency.
- The service's stated limits are those in the specification (list caps, rate limits;
  [`spec/07-non-functional-requirements.md`](spec/07-non-functional-requirements.md)), not measured
  throughput.

## Other timings that were observed (not benchmarks)

| What | Observed |
|---|---|
| The service's full Postgres-backed request suite, 160 tests, serial | about 3 minutes |
| The browser suite, 398 tests, 8 workers | about 1.5 min |

These are wall-clock times from the development machine on 2026-10-10, useful for
planning CI, not for comparing products.

## Mutation testing (measured 2026-11-17)

Mutation testing changes the code in small ways (a `<` to `<=`, a function's result to a default) and runs the tests
against each change; a change no test notices is a *missed* mutant, a missing test. Tool: `cargo-mutants` 27.1.0.

| | |
|---|---|
| Date | 2026-11-17 |
| Machine | Apple M4 Max, macOS 27.2.1, shared with other work |
| Command | `cargo mutants --jobs 4` in `project-portfolio-management-matcher-with-rust` |

| Run | Mutants | Caught | Missed | Timeout | Unviable | Time |
|---|---|---|---|---|---|---|
| Matcher, before | 267 | 225 | 36 | 0 | 6 | 23 min |
| Matcher, after the new tests | 264 | 254 | **0** | 4 | 6 | 13 min |

How to read it:

- **The 36 missed mutants were real gaps, not noise.** Four public functions had no test of their result
  (`MatchingEngine::config`, `match_one_to_many`, `rank`, `find_matches`); no test used a February date, so a broken
  month shift in `days_from_civil` went unnoticed; nothing checked that a shared value under two *different* identifier
  schemes is not a deterministic match, or that a phonetic agreement adds exactly its bonus; the code component's
  owner and empty-code gates, the timeframe's zero-width fallback and its averaging, five spelled-out letters and the
  `L` group in Soundex, the phase helpers, and a zero weight being valid were all untested. Each now has a test that
  fails on its mutant.
- **Three are equivalent** (no input can tell the mutant apart) and are excluded with their reasons in
  `project-portfolio-management-matcher-with-rust/.cargo/mutants.toml`, with `main` (the binary forwards to the
  library). The patterns are anchored, and the excluded set was checked against the full list, so an exclusion cannot
  quietly cover a mutant that is caught.
- **The four timeouts** are mutants of `rank` and `find_matches` that make the property tests fail; the time is
  proptest shrinking the failure. They are detected, but they are the slowest part of a run.
- **"Unviable"** mutants do not compile; they say nothing about the tests.

**In CI.** The `mutants` job in `ci.yml` (part of `ci-ok`) mutates only the matcher lines changed since the last
commit that passed CI, or in a pull request (`--in-diff`; `scripts/mutation-base.py`), and fails on a survivor. `mutants.yml` runs every mutant weekly and uploads the report; like the
fuzz and chaos runs it is not a merge gate.

**The service's domain crate (OA-7, 12 December 2026).** The service's scope is its pure rules, the
`project-portfolio-management-domain` crate, tested by its own library tests, which need no database; the controllers
are left out, as their tests need PostgreSQL and a run would report them as missed. The move to `jiff` that the scope
waited for is done. `ci.yml`'s `mutants-domain` job mutates the domain lines changed since the same commit and fails on a survivor
(part of `ci-ok`); `mutants.yml`'s `domain` job runs every mutant weekly in eight shards. Command, from the service's
directory: `cargo mutants --package project-portfolio-management-domain` (add `--in-diff <file>` for changed lines).
The configuration is the service's `.cargo/mutants.toml`, which excludes four mutants by name, each with the reason no
test of the domain crate can reach it.

| Date | Machine | Run | Mutants | Caught | Missed | Time |
|---|---|---|---|---|---|---|
| 2026-12-12 | Apple M4 Max, shared with other work | `--list` | 6,203 | | | |
| 2026-12-12 | same | `--in-diff` of commit 2f547c24 (the JSONL key trim in `bulk.rs`), `--jobs 4` | 4 | 4 | 0 | 88 s (15 s build, 3 s test baseline) |
| 2026-12-12 | same | `--shard 0/16 --jobs 4` (cargo-mutants' default slice sharding: the first sixteenth in file order, `access_review.rs` to `bulk.rs`) | 388 | 295 | **42** | 19 min (19 timeouts, 32 unviable) |
| 2026-12-12 | same | `--shard 1/16 --jobs 4` (`bulk.rs` to `controls.rs`) | 388 | 309 | **41** | 15 min (3 timeouts, 35 unviable) |
| 2026-12-12 | same | `--shard 2/16 --jobs 4` (`cost_rates.rs` to `cpm.rs`) | 387 | 236 | **67** | 15 min (18 timeouts, 66 unviable) |
| 2026-12-12 | same | `--shard 3/16 --jobs 4` (`cpm.rs` to `delivery_confidence.rs`) | 387 | 297 | **45** | 22 min (33 timeouts, 12 unviable) |
| 2026-12-12 | same | `--shard 4/16 --jobs 4` (`delivery_confidence.rs` to `earned_value.rs`) | 387 | 292 | **50** | 20 min (12 timeouts, 33 unviable) |
| 2026-12-12 | same | `--shard 5/16 --jobs 4` (`earned_value.rs` to `exceptions_digest.rs`) | 387 | 326 | **35** | 17 min (0 timeouts, 26 unviable) |
| 2026-12-12 | same | `--shard 6/16 --jobs 4` (`exceptions_digest.rs` to `guests.rs`) | 387 | 318 | **39** | 21 min (13 timeouts, 17 unviable) |
| 2026-12-12 | same | `--shard 7/16 --jobs 4` (`issues.rs` to `leveling.rs`) | 386 | 319 | **41** | 20 min (3 timeouts, 23 unviable) |
| 2026-12-12 | same | `--shard 8/16 --jobs 4` (`lifecycle.rs` to `mspdi.rs`) | 386 | 292 | **40** | 17 min (21 timeouts, 33 unviable) |
| 2026-12-12 | same | `--shard 9/16 --jobs 4` (`mspdi_batch.rs` to `pdf.rs`) | 386 | 249 | **114** | 15 min (2 timeouts, 21 unviable) |
| 2026-12-12 | same | `--shard 10/16 --timeout 120 --jobs 4` (`phase.rs` to `processes.rs`) | 385 | 321 | **46** | 24 min (1 timeout, 17 unviable) |
| 2026-12-12 | same | `--shard 11/16 --timeout 120 --jobs 4` (`product_flow.rs` to `schedule_health.rs`) | 385 | 301 | **67** | 16 min (2 timeouts, 15 unviable) |
| 2026-12-12 | same | `--shard 12/16 --timeout 120 --jobs 4` (`schedule_risk.rs` to `scheduling_rules.rs`) | 385 | 201 | **102** | 20 min (19 timeouts, 63 unviable) |
| 2026-12-12 | same | `--shard 13/16 --timeout 120 --jobs 4` (`scheduling_rules.rs` to `thresholds.rs`) | 384 | 311 | **53** | 26 min (20 unviable) |
| 2026-12-12 | same | `--shard 14/16 --timeout 120 --jobs 4` (`thresholds.rs` to `validation.rs`) | 384 | 284 | **71** | 14 min (29 unviable) |
| 2026-12-12 | same | `--shard 15/16 --timeout 120 --jobs 4` (`validation.rs` to `working_time.rs`) | 370 | 300 | **48** | 14 min (22 unviable) |

**All sixteen slices, not a baseline.** Every survivor of the sixteen shards has been read one by one. Nearly all were real gaps,
now caught by a new test. Where no input could tell a mutant apart, the code was rewritten so that mutant no longer
exists (the CSV parser's record test; three acyclic-only pieces of the critical chain; the drum's delay filter; three in earned value and EVM; three in issues and leveling; the module path decoder and the MS Project parser's options; two in OKR scoring; the phase-move comparison; the monthly report schedule and two in schedule health; three in schedule risk; one in the outbound address guard, a broadcast test the reserved range already covers; the pseudonym bits set by `uuid::Builder`; the WIP limit's parsing split out; the CSV reader's `\r\n` pairing, which the blank-line skip already does; tolerance edge filters as ranges; the TPC ratio's checks reordered; a work-profile index bound that could never bind; viability's investment and benefit sums by `min` and `max`, and a payback condition its neighbours imply), or, for twelve mutants (two in
shard 2, three in shard 12, one each in shards 3, 6, 7, 8, 11, 13 and 14), it was excluded by name in `.cargo/mutants.toml` with its reason. The slices are
the start of the alphabet, not a random sample, so the rate need not hold for the crate. At this machine's rate the
whole crate is about 5 hours with `--jobs 4`; a CI shard of an eighth (`--jobs 2` on a smaller runner) may come close
to the 300-minute timeout, which is still a guess. The full run has not been made, here or in CI; until its report is
read, a weekly red run says only that a baseline is owed. The UI is not mutation
tested (no Stryker); that is not planned yet.

## How to add a benchmark

Add it under the `benches/` of the crate whose code it measures (the domain crate's for a pure rule, the datetime
crate's for the date types, the service's only for what needs the service), run it with `cargo bench`, and record here the date,
the machine, the command and the numbers. A benchmark without a recorded run
does not belong on this page.

The bench files, all Criterion 0.8 (`criterion` 0.8.2 in both lockfiles, with `html_reports`), each with its own
`[[bench]]` entry and `harness = false`:

| File | What it measures | Run it (from the crate's directory) |
|---|---|---|
| `project-portfolio-management-matcher-with-rust/benches/match_pair.rs` | the matching engine | `cargo bench --bench match_pair` |
| `project-portfolio-management-service-with-rust/benches/service_bench.rs` | the request path (validation, merge, search, CPM, auth, cursors, roadmaps, the DHCW import) and the row structs' JSON (`timestamps/decode_plans/…`) | `cargo bench --bench service_bench` |
| `project-portfolio-management-service-with-rust/domain/benches/calculation_bench.rs` | the calculation engines (schedule and cost risk, leveling, schedule health, MSPDI, earned value) and the domain modules' date work; builds the domain crate, not the service | `cargo bench -p project-portfolio-management-domain --bench calculation_bench` |
| `project-portfolio-management-service-with-rust/datetime/benches/datetime_bench.rs` | the date types: serde, the `YYYY-MM-DD` reader, and each calendar operation on one date and on a thousand | `cargo bench -p project-portfolio-management-datetime --bench datetime_bench` |

Until 18 November 2026 the service's `benches/calculation_bench.rs` held the engines, the row structs' JSON and the
date work together, and compiled the whole web service to measure code that needs none of it. It was split by where
the code lives, and every benchmark ID kept its name, so rows measured before and after compare (the section "The
calculation engines and date handling" says where each row went). Its old rule, that it name no `chrono` or `jiff`
type, ended with the move to jiff; the new files name the datetime crate's types.

CI's `api` job type-checks and lints every bench (`cargo clippy --workspace --all-targets --all-features`, so a
bench cannot rot) but runs none: a shared runner's timings are not comparable from run to run. A release build of
the benches was left out on purpose; it would add 8 to 22 minutes to the job.
