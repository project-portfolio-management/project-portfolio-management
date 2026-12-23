//! The days that a calendar exception of a Microsoft Project XML file covers (AU-151).
//!
//! An exception has a period and, when it recurs, a `Type` that says on which days of the period it falls. The codes are
//! those of Microsoft's Project XML Data Interchange schema: `Type` (1 daily, 2 and 3 yearly, 4 and 5 monthly, 6 weekly, 7 and 8
//! by a count of days or of weekdays, 9 none), `Month` from 0, `MonthPosition` from 0 (4 is the last), `MonthItem` (0 day,
//! 1 weekday, 2 weekend day, 3 Sunday to 9 Saturday) and `DaysOfWeek` (1 Sunday, 2 Monday, … 64 Saturday, added up). What
//! the schema leaves open is refused with the reason and not guessed.

use crate::datetime::Date;

/// The most days read of one calendar exception, so that one malformed period cannot allocate without bound.
pub(crate) const MAX_DAYS: usize = 367;

/// A calendar exception as the file has it. A missing element is `None`.
#[derive(Debug, Clone)]
pub(crate) struct Exception {
    /// The first day of its period.
    pub(crate) from: Date,
    /// The last day of its period.
    pub(crate) to: Date,
    /// `Type`.
    pub(crate) kind: Option<i64>,
    /// `EnteredByOccurrences`: it ends after its number of occurrences.
    pub(crate) by_occurrences: bool,
    /// `Occurrences`.
    pub(crate) occurrences: Option<i64>,
    /// `Period`: every so many days, weeks, months or years.
    pub(crate) period: Option<i64>,
    /// `DaysOfWeek`.
    pub(crate) days_of_week: Option<i64>,
    /// `Month`.
    pub(crate) month: Option<i64>,
    /// `MonthDay`.
    pub(crate) month_day: Option<i64>,
    /// `MonthItem`.
    pub(crate) month_item: Option<i64>,
    /// `MonthPosition`.
    pub(crate) month_position: Option<i64>,
}

/// The days an exception covers, and what to tell the reader of the report about them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Covered {
    /// The days, in order.
    pub(crate) days: Vec<Date>,
    /// Set when they are not all the file says.
    pub(crate) note: Option<String>,
}

/// Which day of a month an exception falls on.
#[derive(Clone, Copy)]
enum InMonth {
    /// This day of the month.
    Day(u32),
    /// The item (`MonthItem`) at the position (`MonthPosition`).
    Position(u32, usize),
}

/// Whether `day` is a `MonthItem`.
fn is_item(day: Date, item: u32) -> bool {
    let from_sunday = day.weekday().num_days_from_sunday();
    let weekend = matches!(from_sunday, 0 | 6);
    match item {
        0 => true,
        1 => !weekend,
        2 => weekend,
        _ => from_sunday + 3 == item,
    }
}

/// Whether `day` is one of `DaysOfWeek`.
fn in_week(day: Date, days_of_week: i64) -> bool {
    (days_of_week >> day.weekday().num_days_from_sunday()) & 1 == 1
}

/// The day of the month `month` (from 1) of `year`; `None` when the month has no such day.
fn day_in_month(year: i32, month: u32, at: InMonth) -> Option<Date> {
    let mut days = (1..=31).filter_map(|day| Date::from_ymd_opt(year, month, day));
    match at {
        InMonth::Day(day) => Date::from_ymd_opt(year, month, day),
        InMonth::Position(item, 4) => days.rfind(|day| is_item(*day, item)),
        InMonth::Position(item, position) => days.filter(|day| is_item(*day, item)).nth(position),
    }
}

impl Exception {
    /// The days it covers, at most [`MAX_DAYS`].
    ///
    /// # Errors
    ///
    /// The reason why its days cannot be told.
    pub(crate) fn days(&self) -> Result<Covered, &'static str> {
        let step = self.period.unwrap_or(1).max(1);
        let from = self.from;
        let every = move |n: i64| {
            (0_i64..).map_while(move |i| i.checked_mul(n).and_then(|d| from.plus_days(d)))
        };
        let occurrences = self.occurrences.filter(|n| *n > 0);
        let most = occurrences
            .filter(|_| self.by_occurrences)
            .and_then(|n| usize::try_from(n).ok())
            .map_or(MAX_DAYS + 1, |n| n.min(MAX_DAYS + 1));
        let until = |days: &mut dyn Iterator<Item = Date>| -> Vec<Date> {
            days.take_while(|day| *day <= self.to).take(most).collect()
        };
        let mut days = match self.kind {
            None | Some(9) => until(&mut every(1)),
            Some(1 | 7) => until(&mut every(step)),
            Some(2..=5) => until(&mut self.by_month(step)?.into_iter()),
            Some(6) => {
                let on = self
                    .days_of_week
                    .filter(|on| (1..=127).contains(on))
                    .ok_or("it does not say on which days of the week it falls")?;
                if step == 1 {
                    until(&mut every(1).filter(|day| in_week(*day, on)))
                } else if on.count_ones() == 1 && in_week(from, on) {
                    until(&mut every(
                        step.checked_mul(7).ok_or("its Period is too large")?,
                    ))
                } else {
                    return Err(
                        "it recurs every few weeks and the file does not say from which week",
                    );
                }
            }
            Some(8) if step == 1 => until(&mut every(1).filter(|day| is_item(*day, 1))),
            Some(8) => return Err("it counts weekdays with a Period"),
            Some(_) => return Err("its Type is not known"),
        };
        let recurs = matches!(self.kind, Some(2..=8)) || step > 1;
        let which = format!("the calendar exception from {from} to {}", self.to);
        let note = if days.len() > MAX_DAYS {
            days.truncate(MAX_DAYS);
            Some(format!(
                "{which} has more than {MAX_DAYS} days; only its first {MAX_DAYS} are read"
            ))
        } else {
            occurrences
                .filter(|said| recurs && usize::try_from(*said) != Ok(days.len()))
                .map(|said| {
                    let read = days.len();
                    format!("{which} says that it occurs {said} time(s), and its period has {read}; {read} day(s) are read")
                })
        };
        Ok(Covered { days, note })
    }

    /// Its days when it falls once a month or once a year, a few more than [`MAX_DAYS`] at most.
    fn by_month(&self, step: i64) -> Result<Vec<Date>, &'static str> {
        let number = |value: Option<i64>, most: u32| {
            value
                .and_then(|v| u32::try_from(v).ok())
                .filter(|v| *v <= most)
        };
        let yearly = matches!(self.kind, Some(2 | 3));
        let at = if matches!(self.kind, Some(2 | 4)) {
            InMonth::Day(
                number(self.month_day, 31)
                    .filter(|day| *day > 0)
                    .ok_or("it does not say on which day of the month it falls")?,
            )
        } else {
            let (Some(item), Some(position)) =
                (number(self.month_item, 9), number(self.month_position, 4))
            else {
                return Err("it does not say at which position in the month it falls");
            };
            InMonth::Position(item, usize::try_from(position).unwrap_or(0))
        };
        let (first, months) = if yearly {
            let month = number(self.month, 11).ok_or("it does not say in which month it falls")?;
            (month, 12)
        } else {
            (self.from.month0(), 1)
        };
        // Months counted from January of the first year.
        let every = step.checked_mul(months).ok_or("its Period is too large")?;
        let mut days = Vec::new();
        let mut months_on = i64::from(first);
        while days.len() <= MAX_DAYS {
            let year = i32::try_from(months_on / 12)
                .ok()
                .and_then(|on| self.from.year().checked_add(on));
            let month = u32::try_from(months_on % 12 + 1).unwrap_or(1);
            let Some(begins) = year.and_then(|year| Date::from_ymd_opt(year, month, 1)) else {
                break;
            };
            if begins > self.to {
                break;
            }
            let day = day_in_month(begins.year(), month, at)
                .ok_or("it falls on a day that not every month has")?;
            if day >= self.from {
                days.push(day);
            }
            // From which month or year on is only plain when the period begins with an occurrence.
            if step > 1 && days.first() != Some(&self.from) {
                return Err("it does not recur every time and the file does not say from when");
            }
            let Some(next) = months_on.checked_add(every) else {
                break;
            };
            months_on = next;
        }
        Ok(days)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> Date {
        text.parse().unwrap()
    }

    /// What makes an exception that is read one that is not.
    type Change = fn(&mut Exception);

    /// An exception with a period and a `Type` and nothing else.
    fn exception(kind: i64, from: &str, to: &str) -> Exception {
        Exception {
            from: d(from),
            to: d(to),
            kind: Some(kind),
            by_occurrences: false,
            occurrences: None,
            period: None,
            days_of_week: None,
            month: None,
            month_day: None,
            month_item: None,
            month_position: None,
        }
    }

    fn days(e: &Exception) -> Vec<String> {
        let covered = e.days().unwrap();
        assert_eq!(covered.note, None);
        covered.days.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_examples_of_the_schema() {
        let thanksgiving = Exception {
            occurrences: Some(20),
            month: Some(10),
            month_item: Some(7),
            month_position: Some(3),
            ..exception(3, "2007-11-22", "2026-11-30")
        };
        let read = days(&thanksgiving);
        assert_eq!(read.len(), 20);
        assert_eq!(
            (read[0].as_str(), read[1].as_str(), read[19].as_str()),
            ("2007-11-22", "2008-11-27", "2026-11-26")
        );
        let tuesdays_and_thursdays = Exception {
            occurrences: Some(104),
            period: Some(1),
            days_of_week: Some(20),
            ..exception(6, "2007-01-01", "2007-12-28")
        };
        let read = days(&tuesdays_and_thursdays);
        assert_eq!(
            (read.len(), read[0].as_str(), read[1].as_str()),
            (104, "2007-01-02", "2007-01-04")
        );
        let once = Exception {
            occurrences: Some(1),
            ..exception(1, "2007-01-01", "2007-01-01")
        };
        assert_eq!(days(&once), ["2007-01-01"]);
    }

    #[test]
    fn days_and_weeks() {
        let four = ["2027-01-01", "2027-01-02", "2027-01-03", "2027-01-04"];
        assert_eq!(days(&exception(1, "2027-01-01", "2027-01-04")), four);
        assert_eq!(days(&exception(9, "2027-01-01", "2027-01-04")), four);
        let none = Exception {
            kind: None,
            period: Some(2),
            ..exception(1, "2027-01-01", "2027-01-04")
        };
        assert_eq!(
            none.days().unwrap().days.len(),
            4,
            "with no type it is its period"
        );
        // Every second day, and it ends after three.
        let counted = Exception {
            by_occurrences: true,
            occurrences: Some(3),
            period: Some(2),
            ..exception(7, "2027-01-01", "2027-01-31")
        };
        assert_eq!(days(&counted), ["2027-01-01", "2027-01-03", "2027-01-05"]);
        // Friday, then Monday and Tuesday.
        let weekdays = Exception {
            by_occurrences: true,
            occurrences: Some(3),
            ..exception(8, "2027-01-01", "2027-01-31")
        };
        assert_eq!(days(&weekdays), ["2027-01-01", "2027-01-04", "2027-01-05"]);
        // Every second Monday.
        let mondays = Exception {
            period: Some(2),
            days_of_week: Some(2),
            ..exception(6, "2027-01-04", "2027-02-01")
        };
        assert_eq!(days(&mondays), ["2027-01-04", "2027-01-18", "2027-02-01"]);
        let ends = Exception {
            days_of_week: Some(64 + 1),
            ..exception(6, "2027-01-01", "2027-01-09")
        };
        assert_eq!(days(&ends), ["2027-01-02", "2027-01-03", "2027-01-09"]);
        assert!(days(&exception(1, "2027-01-04", "2027-01-01")).is_empty());
    }

    #[test]
    fn months_and_years() {
        let monthly = |day, from, to| Exception {
            month_day: Some(day),
            ..exception(4, from, to)
        };
        assert_eq!(
            days(&monthly(24, "2027-11-10", "2028-02-23")),
            ["2027-11-24", "2027-12-24", "2028-01-24"]
        );
        assert_eq!(
            days(&monthly(5, "2027-01-06", "2027-02-05")),
            ["2027-02-05"],
            "not before it begins"
        );
        assert_eq!(
            days(&monthly(31, "2027-01-01", "2027-01-31")),
            ["2027-01-31"]
        );
        let other = Exception {
            period: Some(2),
            ..monthly(24, "2027-11-24", "2028-03-31")
        };
        assert_eq!(days(&other), ["2027-11-24", "2028-01-24", "2028-03-24"]);
        let at = |item, position| Exception {
            month_item: Some(item),
            month_position: Some(position),
            ..exception(5, "2027-01-01", "2027-02-28")
        };
        assert_eq!(
            days(&at(1, 4)),
            ["2027-01-29", "2027-02-26"],
            "the last weekday"
        );
        assert_eq!(
            days(&at(2, 0)),
            ["2027-01-02", "2027-02-06"],
            "the first weekend day"
        );
        assert_eq!(
            days(&at(0, 1)),
            ["2027-01-02", "2027-02-02"],
            "the second day"
        );
        assert_eq!(
            days(&at(3, 4)),
            ["2027-01-31", "2027-02-28"],
            "the last Sunday"
        );
        assert_eq!(
            days(&at(9, 2)),
            ["2027-01-16", "2027-02-20"],
            "the third Saturday"
        );
        let yearly = |month| Exception {
            month: Some(month),
            month_day: Some(1),
            ..exception(2, "2027-03-01", "2029-12-31")
        };
        assert_eq!(days(&yearly(0)), ["2028-01-01", "2029-01-01"]);
        assert_eq!(
            days(&yearly(11)),
            ["2027-12-01", "2028-12-01", "2029-12-01"]
        );
        assert_eq!(
            days(&Exception {
                period: Some(2),
                ..yearly(2)
            }),
            ["2027-03-01", "2029-03-01"]
        );
    }

    #[test]
    fn what_the_file_does_not_settle_is_refused() {
        let base = |kind| Exception {
            days_of_week: Some(2),
            month: Some(0),
            month_day: Some(1),
            month_item: Some(0),
            month_position: Some(0),
            ..exception(kind, "2027-01-06", "2030-01-01")
        };
        for kind in 1..=9 {
            assert!(base(kind).days().is_ok(), "{kind}");
        }
        let refused: [(&str, i64, Change); 18] = [
            ("no type 0", 0, |_| ()),
            ("no type 10", 10, |_| ()),
            ("every second week from another day", 6, |e| {
                e.period = Some(2);
            }),
            ("every second week on two days", 6, |e| {
                (e.period, e.days_of_week) = (Some(2), Some(8 + 16));
            }),
            ("no day of the week", 6, |e| e.days_of_week = Some(0)),
            ("eight days of the week", 6, |e| e.days_of_week = Some(128)),
            ("every second weekday", 8, |e| e.period = Some(2)),
            ("every second month from another day", 4, |e| {
                e.period = Some(2);
            }),
            ("every second year from another day", 2, |e| {
                e.period = Some(2);
            }),
            ("no month", 2, |e| e.month = None),
            ("a 13th month", 3, |e| e.month = Some(12)),
            ("no day of the month", 4, |e| e.month_day = None),
            ("day 0", 4, |e| e.month_day = Some(0)),
            ("day 32", 4, |e| e.month_day = Some(32)),
            ("a day February has not", 4, |e| e.month_day = Some(30)),
            ("no item 10", 5, |e| e.month_item = Some(10)),
            ("no position 5", 5, |e| e.month_position = Some(5)),
            ("too large", 2, |e| e.period = Some(i64::MAX)),
        ];
        for (why, kind, change) in refused {
            let mut exception = base(kind);
            change(&mut exception);
            assert!(exception.days().is_err(), "{why}");
        }
        let mut day_0 = base(4);
        day_0.month_day = Some(0);
        assert_eq!(
            day_0.days(),
            Err("it does not say on which day of the month it falls")
        );
    }

    #[test]
    fn a_count_that_the_period_does_not_bear_out_is_said() {
        let yearly = |by_occurrences, occurrences| Exception {
            by_occurrences,
            occurrences: Some(occurrences),
            month: Some(0),
            month_day: Some(1),
            ..exception(2, "2027-01-01", "2029-01-01")
        };
        for (by_occurrences, occurrences) in [(false, 4), (true, 4), (false, 2)] {
            let covered = yearly(by_occurrences, occurrences).days().unwrap();
            assert_eq!(covered.days.len(), 3);
            let note = covered.note.unwrap();
            assert!(
                note.contains(&format!("occurs {occurrences} time(s)"))
                    && note.contains("3 day(s)"),
                "{note}"
            );
        }
        assert_eq!(days(&yearly(true, 2)).len(), 2, "it ends after two");
        assert_eq!(days(&yearly(false, 0)).len(), 3, "none is given");
        let every_other_day = Exception {
            occurrences: Some(9),
            period: Some(2),
            ..exception(1, "2027-01-01", "2027-01-05")
        };
        let covered = every_other_day.days().unwrap();
        assert_eq!((covered.days.len(), covered.note.is_some()), (3, true));
        // One stretch of days is one occurrence to some writers and one a day to others.
        assert_eq!(
            days(&Exception {
                occurrences: Some(1),
                ..exception(1, "2027-01-01", "2027-01-05")
            })
            .len(),
            5
        );
    }

    #[test]
    fn no_more_than_the_most_are_read() {
        let weekly = |to| Exception {
            days_of_week: Some(2),
            ..exception(6, "2027-01-04", to)
        };
        // The 367th Monday is 366 weeks after the first.
        assert_eq!(days(&weekly("2034-01-09")).len(), MAX_DAYS);
        let covered = weekly("2034-01-16").days().unwrap();
        assert_eq!(covered.days.len(), MAX_DAYS);
        assert!(covered.note.unwrap().contains("more than 367"));
        let monthly = Exception {
            month_day: Some(1),
            ..exception(4, "2027-01-01", "9999-12-31")
        };
        assert_eq!(monthly.days().unwrap().days.len(), MAX_DAYS);
        let whole = exception(1, "2027-01-01", "9999-12-31").days().unwrap();
        assert_eq!(whole.days.len(), MAX_DAYS);
        let by_count = Exception {
            by_occurrences: true,
            occurrences: Some(1_000),
            ..exception(7, "2027-01-01", "9999-12-31")
        };
        let covered = by_count.days().unwrap();
        assert_eq!(covered.days.len(), MAX_DAYS);
        assert!(covered.note.unwrap().contains("more than 367"));
        let last_year = Exception {
            month: Some(0),
            month_day: Some(1),
            ..exception(2, "9998-01-01", "9999-12-31")
        };
        assert_eq!(days(&last_year).len(), 2);
    }
}
