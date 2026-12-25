//! Financial years and the money view grouped by funding source (DP-6). Pure rules; the database work
//! is in `project_portfolio_management::controllers::funding`.
//!
//! A financial year starts on the first of a configured month (WW-1.5: default January, the calendar year, so no
//! country's financial year is assumed; a deployment sets 4 for April, 7 for July, 10 for October and so on).
//! A budget line belongs to the year its **period start** falls in, or its period end when it has no
//! start; a line with neither is **undated** and sits outside every year. Currencies are never summed,
//! and capital (`capex`) and revenue (`opex`) are never summed unless the caller asks.

#![expect(missing_docs)]

use std::collections::BTreeMap;

use crate::datetime::Date;
use uuid::Uuid;

/// The month a financial year starts in when the deployment sets none: January (the calendar year).
pub const DEFAULT_START_MONTH: u32 = 1;

/// The start month from a setting's text: 1 to 12, else [`DEFAULT_START_MONTH`].
#[must_use]
pub fn parse_start_month(raw: Option<&str>) -> u32 {
    raw.and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|m| (1..=12).contains(m))
        .unwrap_or(DEFAULT_START_MONTH)
}

/// The month a financial year starts in: `PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH`,
/// 1 to 12, default 1 (January; WW-1.5).
#[must_use]
pub fn start_month() -> u32 {
    parse_start_month(
        std::env::var("PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH")
            .ok()
            .as_deref(),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Year {
    pub start: Date,
    /// The last day of the year.
    pub end: Date,
    /// `2026` for a calendar year, `2026/27` otherwise.
    pub label: String,
}

/// The financial year a date falls in, or `None` when its first or last day is outside the range of a date (the years
/// around 9999 and -9999).
#[must_use]
pub fn year_of(date: Date, start_month: u32) -> Option<Year> {
    let y = if date.month() >= start_month {
        date.year()
    } else {
        date.year() - 1
    };
    let start = Date::from_ymd_opt(y, start_month, 1)?;
    let next = Date::from_ymd_opt(y.checked_add(1)?, start_month, 1)?;
    let label = if start_month == 1 {
        y.to_string()
    } else {
        format!("{y}/{:02}", (y + 1) % 100)
    };
    Some(Year {
        start,
        end: next.pred_opt()?,
        label,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    InYear,
    OtherYear,
    Undated,
}

/// Where a line with this period sits against a year.
#[must_use]
pub fn placement(start: Option<Date>, end: Option<Date>, year: &Year) -> Placement {
    match start.or(end) {
        None => Placement::Undated,
        Some(d) if d >= year.start && d <= year.end => Placement::InYear,
        Some(_) => Placement::OtherYear,
    }
}

/// Whether a line's period runs past the end of the year it is placed in.
#[must_use]
pub fn spans_years(start: Option<Date>, end: Option<Date>, year: &Year) -> bool {
    start.is_some() && end.is_some_and(|e| e > year.end)
}

/// A budget line, reduced to what the view needs.
#[derive(Debug, Clone)]
pub struct Line {
    pub programme: Uuid,
    pub source: Option<Uuid>,
    /// `capex` or `opex`.
    pub class: String,
    pub currency: String,
    pub planned_minor: i64,
    pub actual_minor: i64,
    pub period_start: Option<Date>,
    pub period_end: Option<Date>,
}

/// One row: a programme, a funding source (or none), a class and a currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub programme: Uuid,
    pub source: Option<Uuid>,
    /// `capex`, `opex`, or `all` when the caller asked for the classes to be combined.
    pub class: String,
    pub currency: String,
    pub budget_minor: i64,
    pub spend_minor: i64,
    pub lines: usize,
}

impl Row {
    #[must_use]
    pub fn variance_minor(&self) -> i64 {
        self.budget_minor - self.spend_minor
    }
}

/// What was set aside, and why.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Quality {
    pub undated_lines: usize,
    pub other_year_lines: usize,
    pub spanning_lines: usize,
    pub no_source_lines: usize,
}

/// Group lines for one financial year. Rows are ordered by programme, source, class, currency. `None` when a total of a
/// row, or the difference of its two, does not fit an `i64` (AU-210).
#[must_use]
pub fn group(lines: &[Line], year: &Year, combine_classes: bool) -> Option<(Vec<Row>, Quality)> {
    let mut q = Quality::default();
    let mut rows: BTreeMap<(Uuid, Option<Uuid>, String, String), Row> = BTreeMap::new();
    for l in lines {
        match placement(l.period_start, l.period_end, year) {
            Placement::Undated => {
                q.undated_lines += 1;
                continue;
            }
            Placement::OtherYear => {
                q.other_year_lines += 1;
                continue;
            }
            Placement::InYear => {}
        }
        if spans_years(l.period_start, l.period_end, year) {
            q.spanning_lines += 1;
        }
        if l.source.is_none() {
            q.no_source_lines += 1;
        }
        let class = if combine_classes {
            "all".to_string()
        } else {
            l.class.clone()
        };
        let r = rows
            .entry((l.programme, l.source, class.clone(), l.currency.clone()))
            .or_insert_with(|| Row {
                programme: l.programme,
                source: l.source,
                class,
                currency: l.currency.clone(),
                budget_minor: 0,
                spend_minor: 0,
                lines: 0,
            });
        r.budget_minor = r.budget_minor.checked_add(l.planned_minor)?;
        r.spend_minor = r.spend_minor.checked_add(l.actual_minor)?;
        r.lines += 1;
    }
    let fits = |r: &Row| r.budget_minor.checked_sub(r.spend_minor).is_some();
    rows.values()
        .all(fits)
        .then(|| (rows.into_values().collect(), q))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `year_of` for a date known to be in range.
    fn year(date: Date, start_month: u32) -> Year {
        year_of(date, start_month).unwrap()
    }

    #[test]
    fn a_date_at_the_end_of_the_range_has_no_financial_year() {
        // The year after is past the last date a `Date` holds: `None`, not a panic.
        assert!(year_of(Date::MAX, 4).is_none());
        assert!(year_of(Date::MAX, 1).is_none());
    }

    fn d(s: &str) -> Date {
        Date::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn a_row_that_does_not_total_is_none_and_not_a_panic() {
        // AU-210.
        let (y, p) = (year(d("2026-05-01"), 1), Uuid::from_u128(1));
        let grouped = |amounts: &[(i64, i64)]| {
            let day = Some("2026-05-01");
            let lines: Vec<Line> = amounts
                .iter()
                .map(|(plan, act)| line(p, None, "capex", "GBP", *plan, *act, day, day))
                .collect();
            group(&lines, &y, false).map(|(rows, _)| (rows[0].budget_minor, rows[0].spend_minor))
        };
        let max = i64::MAX;
        assert_eq!(grouped(&[(max - 1, 0), (1, max)]), Some((max, max)));
        assert_eq!(grouped(&[(max, 0), (1, 0)]), None, "the budget");
        assert_eq!(grouped(&[(0, max), (0, 1)]), None, "the spending");
        assert_eq!(grouped(&[(max, -1)]), None, "their difference");
    }

    #[test]
    fn the_start_month_has_no_country_default() {
        // WW-1.5: unset is the calendar year, not April.
        assert_eq!(parse_start_month(None), 1);
        assert_eq!(year(d("2026-03-31"), parse_start_month(None)).label, "2026");
        for (raw, m) in [("4", 4), ("7", 7), (" 10 ", 10), ("12", 12)] {
            assert_eq!(parse_start_month(Some(raw)), m, "{raw}");
        }
        for bad in ["0", "13", "April", ""] {
            assert_eq!(parse_start_month(Some(bad)), 1, "{bad}");
        }
        // A July year (Australia, for one) and an October year (the US federal government, for one).
        assert_eq!(year(d("2026-06-30"), 7).label, "2025/26");
        assert_eq!(year(d("2026-10-01"), 10).label, "2026/27");
    }
    #[expect(clippy::too_many_arguments)]
    fn line(
        prog: Uuid,
        source: Option<Uuid>,
        class: &str,
        cur: &str,
        plan: i64,
        act: i64,
        from: Option<&str>,
        to: Option<&str>,
    ) -> Line {
        Line {
            programme: prog,
            source,
            class: class.into(),
            currency: cur.into(),
            planned_minor: plan,
            actual_minor: act,
            period_start: from.map(d),
            period_end: to.map(d),
        }
    }

    #[test]
    fn the_boundary_is_the_last_of_march_and_the_first_of_april() {
        let before = year(d("2026-03-31"), 4);
        let after = year(d("2026-04-01"), 4);
        assert_eq!(
            (before.start, before.end, before.label.as_str()),
            (d("2025-04-01"), d("2026-03-31"), "2025/26")
        );
        assert_eq!(
            (after.start, after.end, after.label.as_str()),
            (d("2026-04-01"), d("2027-03-31"), "2026/27")
        );
        assert_eq!(
            placement(Some(d("2026-03-31")), None, &after),
            Placement::OtherYear
        );
        assert_eq!(
            placement(Some(d("2026-04-01")), None, &after),
            Placement::InYear
        );
        assert_eq!(
            placement(Some(d("2027-03-31")), None, &after),
            Placement::InYear
        );
        assert_eq!(
            placement(Some(d("2027-04-01")), None, &after),
            Placement::OtherYear
        );
    }

    #[test]
    fn a_calendar_year_and_a_leap_day() {
        let y = year(d("2028-02-29"), 1);
        assert_eq!(
            (y.start, y.end, y.label.as_str()),
            (d("2028-01-01"), d("2028-12-31"), "2028")
        );
        let y = year(d("2028-02-29"), 4);
        assert_eq!(y.end, d("2028-03-31"));
        assert_eq!(
            year(d("2099-12-31"), 4).label,
            "2099/00",
            "the century rolls over"
        );
    }

    #[test]
    fn a_line_with_only_an_end_is_placed_by_its_end_and_none_is_undated() {
        let y = year(d("2026-06-01"), 4);
        assert_eq!(
            placement(None, Some(d("2026-09-01")), &y),
            Placement::InYear
        );
        assert_eq!(placement(None, None, &y), Placement::Undated);
        assert!(spans_years(
            Some(d("2026-10-01")),
            Some(d("2027-06-30")),
            &y
        ));
        assert!(!spans_years(
            Some(d("2026-10-01")),
            Some(d("2027-03-31")),
            &y
        ));
        assert!(
            !spans_years(None, Some(d("2027-06-30")), &y),
            "no start, no spanning claim"
        );
    }

    #[test]
    fn currencies_and_classes_are_never_summed_unless_asked() {
        let (p, s) = (Uuid::from_u128(1), Some(Uuid::from_u128(9)));
        let y = year(d("2026-06-01"), 4);
        let lines = [
            line(p, s, "capex", "GBP", 100, 40, Some("2026-05-01"), None),
            line(p, s, "opex", "GBP", 50, 10, Some("2026-05-01"), None),
            line(p, s, "capex", "EUR", 7, 1, Some("2026-05-01"), None),
            line(p, None, "opex", "GBP", 5, 5, Some("2026-05-01"), None),
        ];
        let (rows, q) = group(&lines, &y, false).unwrap();
        assert_eq!(rows.len(), 4);
        assert_eq!(q.no_source_lines, 1);
        let capex_gbp = rows
            .iter()
            .find(|r| r.class == "capex" && r.currency == "GBP")
            .unwrap();
        assert_eq!(
            (
                capex_gbp.budget_minor,
                capex_gbp.spend_minor,
                capex_gbp.variance_minor()
            ),
            (100, 40, 60)
        );
        let (combined, _) = group(&lines, &y, true).unwrap();
        let all_gbp = combined
            .iter()
            .find(|r| r.source == s && r.currency == "GBP")
            .unwrap();
        assert_eq!(
            (all_gbp.class.as_str(), all_gbp.budget_minor, all_gbp.lines),
            ("all", 150, 2)
        );
        assert!(
            combined
                .iter()
                .any(|r| r.currency == "EUR" && r.budget_minor == 7),
            "euros stay apart"
        );
    }

    #[test]
    fn lines_outside_the_year_or_undated_are_counted_not_dropped_silently() {
        let p = Uuid::from_u128(1);
        let y = year(d("2026-06-01"), 4);
        let lines = [
            line(p, None, "opex", "GBP", 1, 0, Some("2026-03-31"), None),
            line(p, None, "opex", "GBP", 1, 0, None, None),
            line(
                p,
                None,
                "opex",
                "GBP",
                1,
                0,
                Some("2026-12-01"),
                Some("2027-08-01"),
            ),
        ];
        let (rows, q) = group(&lines, &y, false).unwrap();
        assert_eq!(
            (q.other_year_lines, q.undated_lines, q.spanning_lines),
            (1, 1, 1)
        );
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn an_unset_start_month_is_the_default() {
        if std::env::var_os("PROJECT_PORTFOLIO_MANAGEMENT_FINANCIAL_YEAR_START_MONTH").is_none() {
            assert_eq!(start_month(), DEFAULT_START_MONTH);
        }
    }
}
