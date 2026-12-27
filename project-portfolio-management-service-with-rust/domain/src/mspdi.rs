//! MS Project interchange, **MSPDI XML only** (PJ-10, T-28n): the pure reader.
//! DB-free, unit-tested. Binary `.mpp` is not read (owner decision 2026-10-03).
//!
//! It turns an MSPDI document into plain structs and says **what it could not
//! carry over**: nothing is silently dropped. The two numeric tables that a
//! guess would get wrong are pinned and tested (finding F-11):
//!
//! - dependency type: **FF 0, FS 1, SF 2, SS 3**
//! - constraint type: ASAP 0, ALAP 1, MSO 2, MFO 3, SNET 4, SNLT 5, FNET 6, FNLT 7
//!
//! The XML is parsed with `roxmltree`: no external entities, DTDs refused, a node
//! cap, so a hostile file is a bounded error rather than a resource attack.
//! Dates are zone-free (the time part is dropped, never converted).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::cpm::Kind;
use crate::datetime::Date;
use crate::mspdi_exceptions::Exception;

/// Largest document accepted.
pub const MAX_BYTES: usize = 5 * 1024 * 1024;
/// Most tasks read.
pub const MAX_TASKS: usize = 5_000;
/// Most XML nodes parsed.
pub const MAX_NODES: u32 = 400_000;
/// Most distinct resource calendars expanded per file.
pub const MAX_CALENDARS: usize = 200;
/// Most exception days collected per calendar.
pub const MAX_CALENDAR_DAYS: usize = 4_000;
/// Most resources read per file.
pub const MAX_RESOURCES: usize = 5_000;

/// A constraint as MS Project numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MsConstraint {
    /// 0: as soon as possible (no constraint).
    Asap,
    /// 1: as late as possible (not supported here).
    Alap,
    /// 2.
    Mso,
    /// 3.
    Mfo,
    /// 4.
    Snet,
    /// 5.
    Snlt,
    /// 6.
    Fnet,
    /// 7.
    Fnlt,
}

/// MS Project's constraint id.
#[must_use]
pub fn constraint_of(id: i64) -> Option<MsConstraint> {
    Some(match id {
        0 => MsConstraint::Asap,
        1 => MsConstraint::Alap,
        2 => MsConstraint::Mso,
        3 => MsConstraint::Mfo,
        4 => MsConstraint::Snet,
        5 => MsConstraint::Snlt,
        6 => MsConstraint::Fnet,
        7 => MsConstraint::Fnlt,
        _ => return None,
    })
}

/// Our dependency kind for MS Project's link type id: **FF 0, FS 1, SF 2, SS 3**.
#[must_use]
pub fn link_kind_of(id: i64) -> Option<Kind> {
    Some(match id {
        0 => Kind::Ff,
        1 => Kind::Fs,
        2 => Kind::Sf,
        3 => Kind::Ss,
        _ => return None,
    })
}

/// A task as read.
#[derive(Debug, Clone, PartialEq)]
pub struct MsTask {
    /// `UID` (stable within the file).
    pub uid: i64,
    /// `Name`.
    pub name: String,
    /// `OutlineLevel` (1 = top).
    pub outline_level: i64,
    /// `Start` date (time dropped).
    pub start: Option<Date>,
    /// Business days (`Duration` over minutes per day, rounded up).
    pub duration_days: Option<i64>,
    /// `Summary`: a roll-up row.
    pub summary: bool,
    /// `Milestone`.
    pub milestone: bool,
    /// `PercentComplete`, 0–100.
    pub percent_complete: i64,
    /// `ConstraintType` and `ConstraintDate`.
    pub constraint: Option<(MsConstraint, Date)>,
    /// `Deadline`.
    pub deadline: Option<Date>,
    /// `Notes`.
    pub notes: Option<String>,
    /// What the file gives and could not be read, so a re-import leaves the stored value (AU-78).
    pub unread: Vec<Unread>,
}

/// A part of a task's timing that the file gives in a form not understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// `Start` or `Duration`.
    Schedule,
    /// `ConstraintType`, or the `ConstraintDate` it needs.
    Constraint,
    /// `Deadline`.
    Deadline,
}

/// A predecessor link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsLink {
    /// The successor's UID (the task carrying the `PredecessorLink`).
    pub successor: i64,
    /// `PredecessorUID`.
    pub predecessor: i64,
    /// Our kind.
    pub kind: Kind,
    /// Business days of lag (negative is a lead).
    pub lag_days: i64,
}

/// What could not be carried over, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmapped {
    /// What it was (`task`, `link`, `constraint`, `resource`, `baseline` …).
    pub what: &'static str,
    /// The task UID it concerns, if any.
    pub uid: Option<i64>,
    /// Why.
    pub reason: String,
}

/// The base calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsCalendar {
    /// Seven `0`/`1`, Monday first.
    pub weekdays: String,
    /// Non-working exception dates.
    pub holidays: Vec<Date>,
}

/// A link from a task of this file to a task of another project file (`CrossProject`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsCrossLink {
    /// The successor's UID, in this file.
    pub successor: i64,
    /// `CrossProjectName`: the other file, as MS Project wrote it (often a path).
    pub project: String,
    /// `PredecessorUID`, in the other file.
    pub predecessor: i64,
    /// Our kind.
    pub kind: Kind,
    /// Business days of lag.
    pub lag_days: i64,
}

/// What a resource is paid, and the calendar it works to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsResource {
    /// `UID`.
    pub uid: i64,
    /// `Name`.
    pub name: String,
    /// `StandardRate` as minor currency units per hour, when its unit could be converted.
    pub standard_per_hour_minor: Option<i64>,
    /// `OvertimeRate` as minor currency units per hour.
    pub overtime_per_hour_minor: Option<i64>,
    /// `CostPerUse` in minor currency units (not stored anywhere: reported).
    pub cost_per_use_minor: Option<i64>,
    /// The resource's own calendar (`CalendarUID`), shared across resources referencing it.
    pub calendar: Option<Arc<MsCalendar>>,
    /// A rate that could not be converted, and why.
    pub rate_notes: Vec<String>,
}

/// A task's fixed cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsFixedCost {
    /// The task's `UID`.
    pub uid: i64,
    /// `FixedCost` in minor currency units.
    pub amount_minor: i64,
    /// `start`, `end` or `prorated` (`FixedCostAccrual` 1, 2, 3).
    pub accrual: &'static str,
}

/// A custom field the project declares (`ExtendedAttributes`), including enterprise fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsField {
    /// `FieldID`.
    pub field_id: String,
    /// `FieldName`, e.g. `Text1` or `Enterprise Text1`.
    pub name: String,
    /// `Alias`: the label people gave it.
    pub alias: Option<String>,
}

/// One task's value for a custom field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsExtended {
    /// The task's `UID`.
    pub uid: i64,
    /// `FieldID`.
    pub field_id: String,
    /// `Value`.
    pub value: String,
}

/// The most custom-field values one file may carry.
pub const MAX_EXTENDED: usize = 100_000;

/// A parsed document.
#[derive(Debug, Clone, PartialEq)]
pub struct Parsed {
    /// Links to tasks in other project files.
    pub cross_links: Vec<MsCrossLink>,
    /// Pay and calendars per resource.
    pub resource_terms: Vec<MsResource>,
    /// Tasks' fixed costs.
    pub fixed_costs: Vec<MsFixedCost>,
    /// `CurrencyCode`.
    pub currency: Option<String>,
    /// The custom fields the project declares.
    pub fields: Vec<MsField>,
    /// Each task's custom-field values.
    pub extended: Vec<MsExtended>,
    /// Project `Name` or `Title`.
    pub name: Option<String>,
    /// Minutes in a business day.
    pub minutes_per_day: i64,
    /// Tasks in file order (the project summary task, UID 0, is excluded).
    pub tasks: Vec<MsTask>,
    /// Links between tasks.
    pub links: Vec<MsLink>,
    /// `(uid, name)` of resources.
    pub resources: Vec<(i64, String)>,
    /// `(task uid, resource uid)`.
    pub assignments: Vec<(i64, i64)>,
    /// The project's base calendar, if present.
    pub calendar: Option<MsCalendar>,
    /// Everything not carried over.
    pub unmapped: Vec<Unmapped>,
}

/// Why a document was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Larger than [`MAX_BYTES`].
    TooLarge,
    /// Not well-formed XML, or it carries a DTD.
    Xml(String),
    /// Well-formed but not an MSPDI `Project`.
    NotMspdi,
    /// More than [`MAX_TASKS`] tasks.
    TooManyTasks,
    /// A number too large to compute with, or more minutes in a day than a day has.
    OutOfRange {
        /// The task it belongs to, if any.
        uid: Option<i64>,
        /// The element.
        field: &'static str,
    },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => write!(f, "the file is larger than {MAX_BYTES} bytes"),
            Self::Xml(e) => write!(f, "not valid XML (DTDs are refused): {e}"),
            Self::NotMspdi => write!(
                f,
                "this is not an MS Project XML (MSPDI) file; binary .mpp is not read, export as XML"
            ),
            Self::TooManyTasks => write!(f, "more than {MAX_TASKS} tasks"),
            Self::OutOfRange {
                uid: Some(uid),
                field,
            } => write!(f, "task {uid}: {field} is out of range"),
            Self::OutOfRange { uid: None, field } => write!(f, "{field} is out of range"),
        }
    }
}

/// First direct child element with this tag name, ignoring text nodes and deeper descendants.
fn child<'a>(n: roxmltree::Node<'a, 'a>, name: &str) -> Option<roxmltree::Node<'a, 'a>> {
    n.children()
        .find(|c| c.is_element() && c.tag_name().name() == name)
}

/// Trimmed text of a named child element; an absent or whitespace-only element is None, so empty means missing rather than an empty string.
fn text<'a>(n: roxmltree::Node<'a, 'a>, name: &str) -> Option<&'a str> {
    child(n, name)
        .and_then(|c| c.text())
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

/// Named child's text parsed as an integer; None when missing or not a number.
fn int(n: roxmltree::Node<'_, '_>, name: &str) -> Option<i64> {
    text(n, name).and_then(|t| t.parse().ok())
}

/// Calendar date from a named child, reading only the leading `YYYY-MM-DD` and dropping any time and zone suffix; None when missing or malformed.
fn date(n: roxmltree::Node<'_, '_>, name: &str) -> Option<Date> {
    text(n, name).and_then(|t| Date::parse_from_str(t.get(..10)?, "%Y-%m-%d").ok())
}

/// The parts of a task's timing that are present and not understood, each reported.
fn unread(
    t: roxmltree::Node<'_, '_>,
    milestone: bool,
    unmapped: &mut Vec<Unmapped>,
    uid: i64,
) -> Vec<Unread> {
    // A summary row's schedule is a roll-up and is never imported.
    let timed = text(t, "Summary") != Some("1");
    let bad_date = |name| text(t, name).is_some() && date(t, name).is_none();
    let bad_duration =
        !milestone && text(t, "Duration").is_some_and(|d| duration_minutes(d).is_none());
    let kind = int(t, "ConstraintType").and_then(constraint_of);
    let bad_kind = text(t, "ConstraintType").is_some() && kind.is_none();
    let dated = !matches!(kind, None | Some(MsConstraint::Asap | MsConstraint::Alap));
    let found = [
        (
            timed && (bad_date("Start") || bad_duration),
            Unread::Schedule,
            "schedule",
            "the start or duration was not understood; an existing task keeps its schedule",
        ),
        (
            bad_kind,
            Unread::Constraint,
            "constraint",
            "the constraint type was not understood; not imported",
        ),
        (
            bad_date("Deadline"),
            Unread::Deadline,
            "date",
            "the deadline was not understood; not imported",
        ),
    ];
    let mut out = Vec::new();
    // Also kept, and reported where the constraint is read: as late as possible, and a dated kind without its date.
    if kind == Some(MsConstraint::Alap) || (dated && date(t, "ConstraintDate").is_none()) {
        out.push(Unread::Constraint);
    }
    for (bad, part, what, reason) in found {
        if bad {
            unmapped.push(Unmapped {
                what,
                uid: Some(uid),
                reason: reason.to_string(),
            });
            out.push(part);
        }
    }
    out
}

/// A whole number too large to compute with.
struct OutOfRange;

/// A whole number: `Ok(None)` when the text is not one, [`OutOfRange`] when it is one and does not fit.
fn whole(s: &str) -> Result<Option<i64>, OutOfRange> {
    use std::num::IntErrorKind::{NegOverflow, PosOverflow};
    match s.parse::<i64>() {
        Ok(n) => Ok(Some(n)),
        Err(e) if matches!(e.kind(), PosOverflow | NegOverflow) => Err(OutOfRange),
        Err(_) => Ok(None),
    }
}

/// A named child's whole number, as [`whole`]; a number that does not fit is refused with the task and the field (AU-152).
fn bounded(
    n: roxmltree::Node<'_, '_>,
    field: &'static str,
    uid: Option<i64>,
) -> Result<Option<i64>, ParseError> {
    text(n, field).map_or(Ok(None), |t| {
        whole(t).map_err(|OutOfRange| ParseError::OutOfRange { uid, field })
    })
}

/// Minutes in an ISO 8601 duration as MSPDI writes it (`PT40H0M0S`, `P1DT2H`).
/// Fractional seconds are ignored; months and years are not accepted, nor is a number too large to compute with.
#[must_use]
pub fn duration_minutes(s: &str) -> Option<i64> {
    read_duration(s).ok().flatten()
}

/// [`duration_minutes`], telling a duration that is out of range from one that is not understood.
fn read_duration(s: &str) -> Result<Option<i64>, OutOfRange> {
    let Some(s) = s.trim().strip_prefix('P') else {
        return Ok(None);
    };
    let (date_part, time_part) = s.split_once('T').map_or((s, ""), |(d, t)| (d, t));
    let units = date_part
        .chars()
        .map(|c| (c, false))
        .chain(time_part.chars().map(|c| (c, true)));
    let mut minutes = 0_i64;
    let mut num = String::new();
    let mut before_time = true;
    for (c, in_time) in units {
        // A number that the date part leaves without its unit.
        if in_time && std::mem::take(&mut before_time) && !num.is_empty() {
            return Ok(None);
        }
        let in_minutes = match (c, in_time) {
            ('0'..='9', _) | ('.', true) => {
                num.push(c);
                continue;
            }
            ('S', true) => {
                num.clear();
                continue;
            }
            ('D', false) => 24 * 60,
            ('H', true) => 60,
            ('M', true) => 1,
            _ => return Ok(None),
        };
        let Some(n) = whole(&num)? else {
            return Ok(None);
        };
        num.clear();
        minutes = n
            .checked_mul(in_minutes)
            .and_then(|n| minutes.checked_add(n))
            .ok_or(OutOfRange)?;
    }
    if before_time && !num.is_empty() {
        return Ok(None);
    }
    Ok(Some(minutes))
}

/// Whole business days for `minutes`, rounded **up** (away from zero); and whether it was rounded.
#[must_use]
pub fn days_of(minutes: i64, minutes_per_day: i64) -> (i64, bool) {
    let per = minutes_per_day.max(1);
    let rounded = minutes % per != 0;
    let days = minutes / per;
    (
        if rounded {
            days + minutes.signum()
        } else {
            days
        },
        rounded,
    )
}

/// Whether a `DurationFormat` or `LagFormat` code is for **elapsed** time, which counts every hour of every day and not
/// working time: `em`, `eh`, `ed`, `ew`, `emo`, `e%` and the same marked as estimates, from Microsoft's Project XML Data
/// Interchange schema. (Its page for `LagFormat` has no table; `DurationFormat`, `DurationUnits` and `LevelingDelayFormat`
/// have the same one.)
fn is_elapsed(format: Option<i64>) -> bool {
    matches!(
        format,
        Some(4 | 6 | 8 | 10 | 12 | 20 | 36 | 38 | 40 | 42 | 44 | 52)
    )
}

/// Whether a `LagFormat` code is for a percentage of the predecessor's duration: `%`, `e%` and the same marked as estimates.
/// Microsoft's page for `LinkLag` says tenths of a minute, which a percentage is not.
fn is_percentage(format: Option<i64>) -> bool {
    matches!(format, Some(19 | 20 | 51 | 52))
}

/// The business days that `minutes` of elapsed time cover, and the whole days they were counted as (24 hours each, rounded
/// up): the working days of `calendar` from `start` on, or, with no start, the same share of a week, rounded up. At least one
/// when there is any time at all, since zero means a milestone.
fn elapsed_days(minutes: i64, calendar: &MsCalendar, start: Option<Date>) -> (i64, i64) {
    let (days, _) = days_of(minutes, 24 * 60);
    let week: Vec<bool> = calendar.weekdays.chars().map(|c| c == '1').collect();
    let in_week =
        |days: i64| i64::try_from(week.iter().filter(|w| **w).count()).map_or(0, |n| n * days);
    let working = |day: Date| {
        usize::try_from(day.weekday().num_days_from_monday())
            .is_ok_and(|i| week.get(i) == Some(&true))
    };
    let whole = in_week(days / 7);
    let end = start.and_then(|s| s.plus_days(days));
    let business = if let (Some(start), Some(end)) = (start, end) {
        let rest = (0..days % 7)
            .filter_map(|i| start.plus_days(i))
            .filter(|d| working(*d))
            .count();
        let off = calendar
            .holidays
            .iter()
            .filter(|h| (start..end).contains(*h) && working(**h))
            .count();
        whole + i64::try_from(rest).unwrap_or(0) - i64::try_from(off).unwrap_or(0)
    } else {
        whole + days_of(in_week(days % 7), 7).0
    };
    (if days > 0 { business.max(1) } else { business }, days)
}

/// The project's own calendar as named by `CalendarUID`, falling back to the base calendar when that uid names none.
fn calendar_of(root: roxmltree::Node<'_, '_>, unmapped: &mut Vec<Unmapped>) -> Option<MsCalendar> {
    calendar_with(root, int(root, "CalendarUID"), true, unmapped)
}

/// A calendar exception, or an exception among the days of the week; `None` when its period cannot be read.
fn exception_of(e: roxmltree::Node<'_, '_>) -> Option<Exception> {
    let period = child(e, "TimePeriod")?;
    Some(Exception {
        from: date(period, "FromDate")?,
        to: date(period, "ToDate")?,
        kind: int(e, "Type"),
        by_occurrences: text(e, "EnteredByOccurrences") == Some("1"),
        occurrences: int(e, "Occurrences"),
        period: int(e, "Period"),
        days_of_week: int(e, "DaysOfWeek"),
        month: int(e, "Month"),
        month_day: int(e, "MonthDay"),
        month_item: int(e, "MonthItem"),
        month_position: int(e, "MonthPosition"),
    })
}

/// Read the exceptions of a calendar whose week is `mask` (each with whether it is worked): the days they take off, and, in
/// `notes`, what of them is not read. A day off that is worked, whether the week or another exception takes it off, is not
/// supported and stays off.
fn days_off(
    exceptions: &[(Exception, bool)],
    mask: [char; 7],
    notes: &mut Vec<String>,
) -> Vec<Date> {
    let mut holidays = Vec::new();
    let mut worked_days = Vec::new();
    let mut worked_count = 0usize;
    let mut days_capped = false;
    for (exception, worked) in exceptions {
        let which = format!(
            "the calendar exception from {} to {}",
            exception.from, exception.to
        );
        match exception.days() {
            Ok(covered) if *worked => {
                if worked_count >= MAX_CALENDAR_DAYS {
                    days_capped = true;
                } else {
                    let room = MAX_CALENDAR_DAYS - worked_count;
                    if covered.days.len() > room {
                        days_capped = true;
                    }
                    let kept: Vec<Date> = covered.days.into_iter().take(room).collect();
                    worked_count += kept.len();
                    worked_days.push((which, kept));
                }
            }
            Ok(covered) => {
                if holidays.len() >= MAX_CALENDAR_DAYS {
                    days_capped = true;
                } else {
                    let room = MAX_CALENDAR_DAYS - holidays.len();
                    if covered.days.len() > room {
                        days_capped = true;
                    }
                    holidays.extend(covered.days.into_iter().take(room));
                    notes.extend(covered.note);
                }
            }
            Err(why) if *worked => {
                notes.push(format!("{which}, of worked days, is not read: {why}"));
            }
            Err(why) => notes.push(format!("{which} is not read, and takes no day off: {why}")),
        }
    }
    if days_capped {
        notes.push(format!(
            "calendar exceptions exceed {MAX_CALENDAR_DAYS} days; later days are not read"
        ));
    }
    holidays.sort_unstable();
    holidays.dedup();
    // Now that every day off is known, whichever exception the file holds first.
    for (which, days) in worked_days {
        let off = days
            .iter()
            .filter(|day| {
                holidays.binary_search(day).is_ok()
                    || usize::try_from(day.weekday().num_days_from_monday())
                        .is_ok_and(|weekday| mask.get(weekday) == Some(&'0'))
            })
            .count();
        if off > 0 {
            notes.push(format!(
                "{which} has {off} day(s) worked that the week or another exception has off; that is not supported, and they stay off"
            ));
        }
    }
    holidays
}

/// The calendar with `uid`; when `fall_back_to_base`, the base calendar if that uid names none.
fn calendar_with(
    root: roxmltree::Node<'_, '_>,
    uid: Option<i64>,
    fall_back_to_base: bool,
    unmapped: &mut Vec<Unmapped>,
) -> Option<MsCalendar> {
    let cals = child(root, "Calendars")?;
    let cal = cals
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "Calendar")
        .find(|c| uid.is_some_and(|u| int(*c, "UID") == Some(u)))
        .or_else(|| {
            if !fall_back_to_base {
                return None;
            }
            cals.children().find(|c| {
                c.is_element()
                    && c.tag_name().name() == "Calendar"
                    && text(*c, "IsBaseCalendar") == Some("1")
            })
        })?;
    let mut mask = ['1', '1', '1', '1', '1', '0', '0'];
    let mut notes = Vec::new();
    let mut exceptions: Vec<(Exception, bool)> = Vec::new();
    let mut read = |e: roxmltree::Node<'_, '_>, exceptions: &mut Vec<(Exception, bool)>| {
        let Some(worked) = text(e, "DayWorking").map(|w| w != "0") else {
            return;
        };
        match exception_of(e) {
            Some(exception) => exceptions.push((exception, worked)),
            None => {
                notes.push("a calendar exception without readable dates is not read".to_string());
            }
        }
    };
    if let Some(ex) = child(cal, "Exceptions") {
        for e in ex
            .children()
            .filter(|c| c.is_element() && c.tag_name().name() == "Exception")
        {
            read(e, &mut exceptions);
        }
    }
    // An exception may be there twice, the second time in the older form, which has no type.
    let written: HashSet<(Date, Date, bool)> = exceptions
        .iter()
        .map(|(e, worked)| (e.from, e.to, *worked))
        .collect();
    let mut older = Vec::new();
    if let Some(days) = child(cal, "WeekDays") {
        for d in days
            .children()
            .filter(|c| c.is_element() && c.tag_name().name() == "WeekDay")
        {
            // DayType 1 = Sunday … 7 = Saturday; 0 is an exception entry.
            match int(d, "DayType") {
                Some(ty @ 1..=7) => {
                    let monday_first = usize::try_from((ty + 5) % 7).unwrap_or(0);
                    let working = text(d, "DayWorking") != Some("0");
                    mask[monday_first] = if working { '1' } else { '0' };
                }
                Some(0) => read(d, &mut older),
                _ => {}
            }
        }
    }
    // The newer form counts; but one that is worked here and off there is kept, so that it is listed.
    older.retain(|(e, worked)| {
        !written.contains(&(e.from, e.to, true))
            && (*worked || !written.contains(&(e.from, e.to, false)))
    });
    exceptions.append(&mut older);
    let holidays = days_off(&exceptions, mask, &mut notes);
    // Another calendar, or this one for another reader, may have said the same.
    for reason in notes {
        let note = Unmapped {
            what: "calendar",
            uid: None,
            reason,
        };
        if !unmapped.contains(&note) {
            unmapped.push(note);
        }
    }
    Some(MsCalendar {
        weekdays: mask.iter().collect(),
        holidays,
    })
}

/// Minor currency units per hour for a rate written in MS Project's `format` (1 minute, 2 hour, 3 day); `None` for
/// the units that depend on a calendar the file does not give (week, month, year).
fn per_hour_minor(rate: f64, format: Option<i64>, minutes_per_day: i64) -> Option<i64> {
    let per_hour = match format.unwrap_or(2) {
        1 => rate * 60.0,
        2 => rate,
        #[expect(clippy::cast_precision_loss)] // a business day's minutes
        3 => rate / (minutes_per_day as f64 / 60.0),
        _ => return None,
    };
    let minor = (per_hour * 100.0).round();
    #[expect(clippy::cast_possible_truncation)]
    (0.0..9.0e15).contains(&minor).then_some(minor as i64)
}

/// Read each resource's name and positive rates, converting them to minor currency units per hour. A rate that cannot be converted is skipped with a note rather than guessed, and resources with uid 0 (the summary row) are ignored.
fn resource_terms_of(
    root: roxmltree::Node<'_, '_>,
    minutes_per_day: i64,
    unmapped: &mut Vec<Unmapped>,
) -> Vec<MsResource> {
    let Some(rs) = child(root, "Resources") else {
        return Vec::new();
    };
    // Each calendar is parsed once and shared across resources via Arc.
    let mut calendars: HashMap<i64, Option<Arc<MsCalendar>>> = HashMap::new();
    let mut calendar_capped = false;
    let mut resources_capped = false;
    let mut out = Vec::new();
    for r in rs
        .children()
        .filter(|c| c.is_element() && c.tag_name().name() == "Resource")
    {
        let Some(uid) = int(r, "UID").filter(|u| *u != 0) else {
            continue;
        };
        let Some(name) = text(r, "Name").map(str::to_string) else {
            continue;
        };
        if out.len() >= MAX_RESOURCES {
            resources_capped = true;
            break;
        }
        let mut rate_notes = Vec::new();
        let mut rate = |tag: &str, fmt: &str| -> Option<i64> {
            let v = text(r, tag)?.parse::<f64>().ok().filter(|v| *v > 0.0)?;
            let minor = per_hour_minor(v, int(r, fmt), minutes_per_day);
            if minor.is_none() {
                rate_notes.push(format!(
                    "{tag} is written per week, month or year, which needs the resource's hours; not converted"
                ));
            }
            minor
        };
        let standard = rate("StandardRate", "StandardRateFormat");
        let overtime = rate("OvertimeRate", "OvertimeRateFormat");
        let cost_per_use = text(r, "CostPerUse")
            .and_then(|c| c.parse::<f64>().ok())
            .map(|c| (c * 100.0).round())
            .filter(|c| (1.0..9.0e15).contains(c));
        let calendar = int(r, "CalendarUID").and_then(|u| {
            if let Some(cached) = calendars.get(&u) {
                return cached.clone();
            }
            if calendars.len() >= MAX_CALENDARS {
                calendar_capped = true;
                return None;
            }
            let parsed = calendar_with(root, Some(u), false, unmapped).map(Arc::new);
            calendars.insert(u, parsed.clone());
            parsed
        });
        out.push(MsResource {
            uid,
            name,
            standard_per_hour_minor: standard,
            overtime_per_hour_minor: overtime,
            #[expect(clippy::cast_possible_truncation)]
            cost_per_use_minor: cost_per_use.map(|c| c as i64),
            calendar,
            rate_notes,
        });
    }
    if calendar_capped {
        unmapped.push(Unmapped {
            what: "calendar",
            uid: None,
            reason: format!(
                "more than {MAX_CALENDARS} distinct resource calendars; later calendars are not read"
            ),
        });
    }
    if resources_capped {
        unmapped.push(Unmapped {
            what: "resource",
            uid: None,
            reason: format!("more than {MAX_RESOURCES} resources; later resources are not read"),
        });
    }
    out
}

/// Parse an MSPDI document.
///
/// # Errors
///
/// [`ParseError`] for an oversized, malformed (or DTD-carrying), non-MSPDI or
/// too-large document.
#[expect(clippy::too_many_lines)]
pub fn parse(xml: &str) -> Result<Parsed, ParseError> {
    if xml.len() > MAX_BYTES {
        return Err(ParseError::TooLarge);
    }
    let doc = roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            // Every option is named, with no `..Default::default()`: a DTD is refused outright, so there is no
            // entity to resolve, and an option a new roxmltree adds fails to compile here until someone reads it.
            allow_dtd: false,
            nodes_limit: MAX_NODES,
            entity_resolver: None,
        },
    )
    .map_err(|e| ParseError::Xml(e.to_string()))?;
    let root = doc.root_element();
    if root.tag_name().name() != "Project" {
        return Err(ParseError::NotMspdi);
    }
    let minutes_per_day = bounded(root, "MinutesPerDay", None)?
        .filter(|m| *m > 0)
        .unwrap_or(480);
    if minutes_per_day > 24 * 60 {
        return Err(ParseError::OutOfRange {
            uid: None,
            field: "MinutesPerDay",
        });
    }
    let mut unmapped = Vec::new();
    let calendar = calendar_of(root, &mut unmapped);
    // The calendar elapsed time is counted in: Monday to Friday when the file has none.
    let counted_in = calendar.clone().unwrap_or_else(|| MsCalendar {
        weekdays: "1111100".to_string(),
        holidays: Vec::new(),
    });
    let mut tasks = Vec::new();
    let mut links = Vec::new();
    let mut extended: Vec<MsExtended> = Vec::new();
    let mut cross_links: Vec<MsCrossLink> = Vec::new();
    let mut fixed_costs: Vec<MsFixedCost> = Vec::new();
    let fields: Vec<MsField> = child(root, "ExtendedAttributes").map_or_default(|fs| {
        fs.children()
            .filter(|c| c.is_element() && c.tag_name().name() == "ExtendedAttribute")
            .filter_map(|f| {
                Some(MsField {
                    field_id: text(f, "FieldID")?.to_string(),
                    name: text(f, "FieldName").unwrap_or_default().to_string(),
                    alias: text(f, "Alias").map(str::to_string),
                })
            })
            .collect()
    });
    if let Some(ts) = child(root, "Tasks") {
        for t in ts
            .children()
            .filter(|c| c.is_element() && c.tag_name().name() == "Task")
        {
            let Some(uid) = int(t, "UID") else { continue };
            if uid == 0 {
                continue; // the project summary task
            }
            if tasks.len() >= MAX_TASKS {
                return Err(ParseError::TooManyTasks);
            }
            if text(t, "Active") == Some("0") {
                unmapped.push(Unmapped {
                    what: "task",
                    uid: Some(uid),
                    reason: "inactive task skipped".to_string(),
                });
                continue;
            }
            let name = text(t, "Name").unwrap_or("(unnamed)").to_string();
            let milestone = text(t, "Milestone") == Some("1");
            let summary = text(t, "Summary") == Some("1");
            let minutes = text(t, "Duration").map_or(Ok(None), |d| {
                read_duration(d).map_err(|OutOfRange| ParseError::OutOfRange {
                    uid: Some(uid),
                    field: "Duration",
                })
            })?;
            let duration_days = minutes.map(|m| {
                if is_elapsed(int(t, "DurationFormat")) {
                    let start = date(t, "Start");
                    let (d, elapsed) = elapsed_days(m, &counted_in, start);
                    if d != 0 && !milestone && !summary {
                        let how = start.map_or_else(
                            || "the same share of a week, as it has no start".to_string(),
                            |s| format!("the working days of the file's calendar from {s}"),
                        );
                        unmapped.push(Unmapped {
                            what: "duration",
                            uid: Some(uid),
                            reason: format!(
                                "an elapsed duration of {elapsed} day(s) became {d} business day(s): {how}"
                            ),
                        });
                    }
                    return d;
                }
                let (d, rounded) = days_of(m, minutes_per_day);
                if rounded {
                    unmapped.push(Unmapped {
                        what: "duration",
                        uid: Some(uid),
                        reason: format!(
                            "a part-day duration was rounded up to {d} business day(s)"
                        ),
                    });
                }
                d
            });
            let kind = int(t, "ConstraintType").and_then(constraint_of);
            let constraint = match (kind, date(t, "ConstraintDate")) {
                (Some(MsConstraint::Asap) | None, _) => None,
                (Some(MsConstraint::Alap), _) => {
                    // ALAP carries no date, so it must be reported before the date check.
                    unmapped.push(Unmapped {
                        what: "constraint",
                        uid: Some(uid),
                        reason: "as-late-as-possible is not supported yet; the task is scheduled as soon as possible".to_string(),
                    });
                    None
                }
                (Some(c), Some(d)) => Some((c, d)),
                (Some(_), None) => {
                    unmapped.push(Unmapped {
                        what: "constraint",
                        uid: Some(uid),
                        reason: "a constraint without a date was ignored".to_string(),
                    });
                    None
                }
            };
            if text(t, "Baseline").is_some() || child(t, "Baseline").is_some() {
                unmapped.push(Unmapped {
                    what: "baseline",
                    uid: Some(uid),
                    reason:
                        "task baselines are not imported (schedule baselines are not built yet)"
                            .to_string(),
                });
            }
            for l in t
                .children()
                .filter(|c| c.is_element() && c.tag_name().name() == "PredecessorLink")
            {
                let Some(pred) = int(l, "PredecessorUID") else {
                    continue;
                };
                let cross = text(l, "CrossProject") == Some("1");
                let ty = int(l, "Type").unwrap_or(1);
                let Some(kind) = link_kind_of(ty) else {
                    unmapped.push(Unmapped {
                        what: "link",
                        uid: Some(uid),
                        reason: format!("unknown link type {ty}; skipped"),
                    });
                    continue;
                };
                // LinkLag is tenths of a minute.
                let format = int(l, "LagFormat");
                let mut lag = bounded(l, "LinkLag", Some(uid))?.unwrap_or(0);
                if is_percentage(format) && lag != 0 {
                    lag = 0;
                    unmapped.push(Unmapped {
                        what: "link",
                        uid: Some(uid),
                        reason: "a lag given as a percentage of the predecessor's duration is not supported, as the file's schema does not say how the number is written; the link has no lag".to_string(),
                    });
                }
                let lag_minutes = lag / 10;
                let elapsed = is_elapsed(format);
                let (lag_days, rounded) = if elapsed {
                    let (days, _) = elapsed_days(lag_minutes.abs(), &counted_in, None);
                    (days * lag_minutes.signum(), false)
                } else {
                    days_of(lag_minutes, minutes_per_day)
                };
                if rounded {
                    unmapped.push(Unmapped {
                        what: "link",
                        uid: Some(uid),
                        reason: format!("a part-day lag was rounded to {lag_days} business day(s)"),
                    });
                }
                if elapsed && lag_days != 0 {
                    unmapped.push(Unmapped {
                        what: "link",
                        uid: Some(uid),
                        reason: format!(
                            "an elapsed-time lag became {lag_days} business day(s), the same share of a week"
                        ),
                    });
                }
                if cross {
                    let project = text(l, "CrossProjectName").unwrap_or_default().to_string();
                    unmapped.push(Unmapped {
                        what: "link",
                        uid: Some(uid),
                        reason: format!(
                            "a link to task {pred} of another project file ({project}) is not created by a single-file import; the batch import creates it when that file is in the same job"
                        ),
                    });
                    cross_links.push(MsCrossLink {
                        successor: uid,
                        project,
                        predecessor: pred,
                        kind,
                        lag_days,
                    });
                    continue;
                }
                links.push(MsLink {
                    successor: uid,
                    predecessor: pred,
                    kind,
                    lag_days,
                });
            }
            if let Some(cost) = text(t, "FixedCost").and_then(|c| c.parse::<f64>().ok()) {
                let minor = (cost * 100.0).round();
                if (1.0..9.0e15).contains(&minor) {
                    fixed_costs.push(MsFixedCost {
                        uid,
                        #[expect(clippy::cast_possible_truncation)]
                        amount_minor: minor as i64,
                        accrual: match int(t, "FixedCostAccrual") {
                            Some(1) => "start",
                            Some(2) => "end",
                            _ => "prorated",
                        },
                    });
                }
            }
            for e in t
                .children()
                .filter(|c| c.is_element() && c.tag_name().name() == "ExtendedAttribute")
            {
                if let (Some(field_id), Some(value)) = (text(e, "FieldID"), text(e, "Value")) {
                    if extended.len() >= MAX_EXTENDED {
                        return Err(ParseError::TooManyTasks);
                    }
                    extended.push(MsExtended {
                        uid,
                        field_id: field_id.to_string(),
                        value: value.to_string(),
                    });
                }
            }
            let unread = unread(t, milestone, &mut unmapped, uid);
            tasks.push(MsTask {
                unread,
                uid,
                name,
                outline_level: int(t, "OutlineLevel").unwrap_or(1).max(1),
                start: date(t, "Start"),
                duration_days: if milestone { Some(0) } else { duration_days },
                summary,
                milestone,
                percent_complete: int(t, "PercentComplete").unwrap_or(0).clamp(0, 100),
                constraint,
                deadline: date(t, "Deadline"),
                notes: text(t, "Notes").map(str::to_string),
            });
        }
    }
    let resources: Vec<(i64, String)> = child(root, "Resources").map_or_default(|rs| {
        rs.children()
            .filter(|c| c.is_element() && c.tag_name().name() == "Resource")
            .filter_map(|r| {
                Some((
                    int(r, "UID").filter(|u| *u != 0)?,
                    text(r, "Name")?.to_string(),
                ))
            })
            .take(MAX_RESOURCES)
            .collect()
    });
    let assignments: Vec<(i64, i64)> = child(root, "Assignments").map_or_default(|asg| {
        asg.children()
            .filter(|c| c.is_element() && c.tag_name().name() == "Assignment")
            .filter_map(|a| {
                Some((
                    int(a, "TaskUID")?,
                    int(a, "ResourceUID").filter(|r| *r >= 0)?,
                ))
            })
            .collect()
    });
    let resource_terms = resource_terms_of(root, minutes_per_day, &mut unmapped);
    Ok(Parsed {
        cross_links,
        resource_terms,
        fixed_costs,
        currency: text(root, "CurrencyCode").map(str::to_string),
        fields,
        extended,
        name: text(root, "Name")
            .or_else(|| text(root, "Title"))
            .map(str::to_string),
        minutes_per_day,
        tasks,
        links,
        resources,
        assignments,
        calendar,
        unmapped,
    })
}

// ---- the writer ----------------------------------------------------------------------------------

/// MS Project's constraint id for ours (the inverse of [`constraint_of`]).
#[must_use]
pub fn constraint_id(c: MsConstraint) -> i64 {
    match c {
        MsConstraint::Asap => 0,
        MsConstraint::Alap => 1,
        MsConstraint::Mso => 2,
        MsConstraint::Mfo => 3,
        MsConstraint::Snet => 4,
        MsConstraint::Snlt => 5,
        MsConstraint::Fnet => 6,
        MsConstraint::Fnlt => 7,
    }
}

/// MS Project's link type id for our kind (the inverse of [`link_kind_of`]).
#[must_use]
pub fn link_type_id(k: Kind) -> i64 {
    match k {
        Kind::Ff => 0,
        Kind::Fs => 1,
        Kind::Sf => 2,
        Kind::Ss => 3,
    }
}

/// Escape text for XML 1.0 element content, dropping the control characters it cannot carry.
fn xml_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 || matches!(c as u32, 0xFFFE | 0xFFFF) => {}
            c => out.push(c),
        }
    }
    out
}

/// `PT{hours}H{minutes}M0S` for a number of minutes.
fn iso_duration(minutes: i64) -> String {
    format!("PT{}H{}M0S", minutes / 60, minutes % 60)
}

/// The `CalendarUID`, `Calendars` and opening `Tasks` elements.
fn write_calendar(x: &mut String, calendar: Option<&MsCalendar>) {
    use std::fmt::Write as _;
    x.push_str("  <CalendarUID>1</CalendarUID>\n  <Calendars>\n    <Calendar>\n");
    x.push_str("      <UID>1</UID>\n      <Name>Standard</Name>\n      <IsBaseCalendar>1</IsBaseCalendar>\n      <WeekDays>\n");
    let mask: Vec<char> = calendar
        .map_or("1111100", |c| c.weekdays.as_str())
        .chars()
        .collect();
    // DayType 1 = Sunday … 7 = Saturday; our mask is Monday first.
    for day_type in 1..=7_i64 {
        let monday_first = usize::try_from((day_type + 5) % 7).unwrap_or(0);
        let working = mask.get(monday_first) == Some(&'1');
        let _ = write!(
            x,
            "        <WeekDay><DayType>{day_type}</DayType><DayWorking>{}</DayWorking>",
            i32::from(working)
        );
        if working {
            x.push_str("<WorkingTimes><WorkingTime><FromTime>08:00:00</FromTime><ToTime>12:00:00</ToTime></WorkingTime><WorkingTime><FromTime>13:00:00</FromTime><ToTime>17:00:00</ToTime></WorkingTime></WorkingTimes>");
        }
        x.push_str("</WeekDay>\n");
    }
    x.push_str("      </WeekDays>\n");
    if let Some(cal) = calendar.filter(|c| !c.holidays.is_empty()) {
        x.push_str("      <Exceptions>\n");
        for d in &cal.holidays {
            let _ = writeln!(
                x,
                "        <Exception><EnteredByOccurrences>0</EnteredByOccurrences><TimePeriod><FromDate>{d}T00:00:00</FromDate><ToDate>{d}T23:59:00</ToDate></TimePeriod><DayWorking>0</DayWorking></Exception>"
            );
        }
        x.push_str("      </Exceptions>\n");
    }
    x.push_str("    </Calendar>\n  </Calendars>\n  <Tasks>\n");
}

/// Write an MSPDI document ([`parse`] reads it back). Pure.
///
/// `tasks` must be in outline order with `outline_level` set; UIDs must be unique and non-zero (UID 0 is
/// the project summary row written here). A summary task is written without dates or duration, as MS Project
/// computes those. Working time is 08:00-12:00 and 13:00-17:00 on working days, so `minutes_per_day`
/// should be 480. `notice` goes into an XML comment at the top (what the file does not carry).
#[must_use]
pub fn write(
    name: &str,
    notice: &str,
    minutes_per_day: i64,
    tasks: &[MsTask],
    links: &[MsLink],
    calendar: Option<&MsCalendar>,
) -> String {
    use std::fmt::Write as _;
    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n");
    let _ = writeln!(x, "<!-- {} -->", xml_text(notice).replace("--", "- -"));
    x.push_str("<Project xmlns=\"http://schemas.microsoft.com/project\">\n");
    let _ = writeln!(
        x,
        "  <Name>{0}</Name>\n  <Title>{0}</Title>",
        xml_text(name)
    );
    let _ = writeln!(x, "  <MinutesPerDay>{minutes_per_day}</MinutesPerDay>");
    write_calendar(&mut x, calendar);
    let _ = writeln!(
        x,
        "    <Task><UID>0</UID><ID>0</ID><Name>{}</Name><Type>0</Type><OutlineLevel>0</OutlineLevel><Summary>1</Summary></Task>",
        xml_text(name)
    );
    for (index, t) in tasks.iter().enumerate() {
        let _ = write!(
            x,
            "    <Task><UID>{}</UID><ID>{}</ID><Name>{}</Name><Type>0</Type><Active>1</Active><OutlineLevel>{}</OutlineLevel><Summary>{}</Summary><Milestone>{}</Milestone>",
            t.uid,
            index + 1,
            xml_text(&t.name),
            t.outline_level.max(1),
            i32::from(t.summary),
            i32::from(t.milestone)
        );
        if !t.summary {
            if let Some(start) = t.start {
                let _ = write!(x, "<Start>{start}T08:00:00</Start>");
            }
            let days = if t.milestone {
                Some(0)
            } else {
                t.duration_days
            };
            if let Some(days) = days {
                let _ = write!(
                    x,
                    "<Duration>{}</Duration>",
                    iso_duration(days * minutes_per_day)
                );
            }
        }
        let _ = write!(
            x,
            "<PercentComplete>{}</PercentComplete>",
            t.percent_complete.clamp(0, 100)
        );
        if let Some((kind, on)) = t.constraint {
            let _ = write!(
                x,
                "<ConstraintType>{}</ConstraintType><ConstraintDate>{on}T08:00:00</ConstraintDate>",
                constraint_id(kind)
            );
        }
        if let Some(d) = t.deadline {
            let _ = write!(x, "<Deadline>{d}T17:00:00</Deadline>");
        }
        if let Some(n) = t.notes.as_deref().filter(|n| !n.is_empty()) {
            let _ = write!(x, "<Notes>{}</Notes>", xml_text(n));
        }
        for l in links.iter().filter(|l| l.successor == t.uid) {
            let _ = write!(
                x,
                "<PredecessorLink><PredecessorUID>{}</PredecessorUID><Type>{}</Type><CrossProject>0</CrossProject><LinkLag>{}</LinkLag><LagFormat>7</LagFormat></PredecessorLink>",
                l.predecessor,
                link_type_id(l.kind),
                l.lag_days * minutes_per_day * 10
            );
        }
        x.push_str("</Task>\n");
    }
    x.push_str("  </Tasks>\n</Project>\n");
    x
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_written_reads_back_the_same() {
        let tasks = vec![
            MsTask {
                uid: 7,
                name: "Phase <1> & \"two\"".into(),
                outline_level: 1,
                start: None,
                duration_days: None,
                summary: true,
                milestone: false,
                percent_complete: 0,
                constraint: None,
                deadline: None,
                notes: None,
                unread: Vec::new(),
            },
            MsTask {
                uid: 9,
                name: "Build".into(),
                outline_level: 2,
                start: Some(d(2026, 11, 2)),
                duration_days: Some(5),
                summary: false,
                milestone: false,
                percent_complete: 100,
                constraint: Some((MsConstraint::Snet, d(2026, 11, 2))),
                deadline: Some(d(2026, 12, 1)),
                notes: Some("line one\nline two".into()),
                unread: Vec::new(),
            },
            MsTask {
                uid: 10,
                name: "Ship".into(),
                outline_level: 2,
                start: None,
                duration_days: Some(0),
                summary: false,
                milestone: true,
                percent_complete: 0,
                constraint: None,
                deadline: None,
                notes: None,
                unread: Vec::new(),
            },
        ];
        let links = vec![
            MsLink {
                successor: 10,
                predecessor: 9,
                kind: Kind::Fs,
                lag_days: 2,
            },
            MsLink {
                successor: 10,
                predecessor: 7,
                kind: Kind::Ss,
                lag_days: -1,
            },
        ];
        let calendar = MsCalendar {
            weekdays: "1111010".into(),
            holidays: vec![d(2026, 12, 25), d(2026, 12, 28)],
        };
        let xml = write("Plan & Co", "a -- b", 480, &tasks, &links, Some(&calendar));
        let back = parse(&xml).expect("our own file parses");
        assert_eq!(back.name.as_deref(), Some("Plan & Co"));
        assert_eq!(back.tasks, tasks);
        assert_eq!(back.links, links);
        assert_eq!(back.calendar, Some(calendar));
        assert!(back.unmapped.is_empty(), "{:?}", back.unmapped);
    }

    #[test]
    fn text_that_xml_cannot_carry_is_escaped_or_dropped() {
        assert_eq!(
            xml_text("a<b>&\"c\"\u{1}\u{b}"),
            "a&lt;b&gt;&amp;&quot;c&quot;"
        );
        let t = MsTask {
            uid: 1,
            name: "x\u{0}y".into(),
            outline_level: 1,
            start: None,
            duration_days: None,
            summary: false,
            milestone: false,
            percent_complete: 0,
            constraint: None,
            deadline: None,
            notes: None,
            unread: Vec::new(),
        };
        assert!(parse(&write("p", "n", 480, &[t], &[], None)).is_ok());
    }

    #[test]
    fn the_id_tables_are_the_inverse_of_the_pinned_ones() {
        for id in 0..=7 {
            assert_eq!(constraint_of(id).map(constraint_id), Some(id));
        }
        for id in 0..=3 {
            assert_eq!(link_kind_of(id).map(link_type_id), Some(id));
        }
    }

    use super::*;

    #[test]
    fn parser_errors_and_small_conversion_helpers_cover_the_refusal_cases() {
        assert!(ParseError::TooLarge.to_string().contains("larger"));
        assert!(ParseError::Xml("bad".into()).to_string().contains("bad"));
        assert!(ParseError::NotMspdi.to_string().contains("MS Project"));
        assert!(ParseError::TooManyTasks.to_string().contains("tasks"));

        for invalid in ["", "PT1Q", "P1Y", "P12", "PT.H", "not a duration"] {
            assert_eq!(duration_minutes(invalid), None, "{invalid}");
        }
        assert_eq!(duration_minutes("P1DT2H3M4.5S"), Some(1563));
        assert_eq!(days_of(-481, 480), (-2, true));
        assert_eq!(days_of(10, 0), (10, false));

        assert_eq!(per_hour_minor(2.0, Some(1), 480), Some(12_000));
        assert_eq!(per_hour_minor(2.0, Some(2), 480), Some(200));
        assert_eq!(per_hour_minor(8.0, Some(3), 480), Some(100));
        assert_eq!(per_hour_minor(2.0, Some(4), 480), None);
        assert_eq!(per_hour_minor(-1.0, Some(2), 480), None);
        assert_eq!(per_hour_minor(1.0e20, Some(2), 480), None);

        let day = d(2026, 1, 1);
        assert!(
            span(
                day,
                day.checked_sub_signed(crate::datetime::Duration::days(1))
                    .unwrap()
            )
            .is_empty()
        );
        assert_eq!(
            span(
                day,
                day.checked_add_signed(crate::datetime::Duration::days(999))
                    .unwrap()
            )
            .len(),
            367
        );
    }

    #[test]
    fn calendar_exceptions_are_deduplicated_and_bad_entries_are_ignored() {
        let xml = r"<Project><CalendarUID>9</CalendarUID><Calendars><Calendar>
          <UID>1</UID><IsBaseCalendar>1</IsBaseCalendar><WeekDays>
            <WeekDay><DayType>1</DayType><DayWorking>1</DayWorking></WeekDay>
            <WeekDay><DayWorking>0</DayWorking></WeekDay>
            <WeekDay><DayType>0</DayType><DayWorking>0</DayWorking><TimePeriod><FromDate>2026-01-02</FromDate><ToDate>2026-01-03</ToDate></TimePeriod></WeekDay>
          </WeekDays><Exceptions>
            <Exception><DayWorking>0</DayWorking><TimePeriod><FromDate>2026-01-03</FromDate><ToDate>2026-01-04</ToDate></TimePeriod></Exception>
            <Exception><DayWorking>0</DayWorking><TimePeriod><FromDate>bad</FromDate></TimePeriod></Exception>
          </Exceptions></Calendar></Calendars></Project>";
        let doc = roxmltree::Document::parse(xml).unwrap();
        let calendar = calendar_of(doc.root_element(), &mut Vec::new()).unwrap();
        assert_eq!(calendar.weekdays, "1111101");
        assert_eq!(
            calendar.holidays,
            vec![d(2026, 1, 2), d(2026, 1, 3), d(2026, 1, 4)]
        );
        assert!(calendar_with(doc.root_element(), Some(99), false, &mut Vec::new()).is_none());
    }

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::from_ymd_opt(y, m, day).unwrap()
    }

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Project xmlns="http://schemas.microsoft.com/project">
  <Name>Apollo</Name>
  <MinutesPerDay>480</MinutesPerDay>
  <CalendarUID>1</CalendarUID>
  <Calendars>
    <Calendar>
      <UID>1</UID><IsBaseCalendar>1</IsBaseCalendar>
      <WeekDays>
        <WeekDay><DayType>1</DayType><DayWorking>0</DayWorking></WeekDay>
        <WeekDay><DayType>2</DayType><DayWorking>1</DayWorking></WeekDay>
        <WeekDay><DayType>3</DayType><DayWorking>1</DayWorking></WeekDay>
        <WeekDay><DayType>4</DayType><DayWorking>1</DayWorking></WeekDay>
        <WeekDay><DayType>5</DayType><DayWorking>1</DayWorking></WeekDay>
        <WeekDay><DayType>6</DayType><DayWorking>1</DayWorking></WeekDay>
        <WeekDay><DayType>7</DayType><DayWorking>0</DayWorking></WeekDay>
      </WeekDays>
      <Exceptions>
        <Exception><DayWorking>0</DayWorking>
          <TimePeriod><FromDate>2026-12-24T00:00:00</FromDate><ToDate>2026-12-25T23:59:00</ToDate></TimePeriod></Exception>
      </Exceptions>
    </Calendar>
  </Calendars>
  <Tasks>
    <Task><UID>0</UID><Name>Apollo</Name><Summary>1</Summary></Task>
    <Task><UID>1</UID><Name>Design</Name><OutlineLevel>1</OutlineLevel><Summary>1</Summary>
      <Start>2026-10-05T08:00:00</Start><Duration>PT64H0M0S</Duration></Task>
    <Task><UID>2</UID><Name>Draft</Name><OutlineLevel>2</OutlineLevel><Start>2026-10-05T08:00:00</Start>
      <Duration>PT24H0M0S</Duration><PercentComplete>100</PercentComplete><Notes>Use the template</Notes></Task>
    <Task><UID>3</UID><Name>Review</Name><OutlineLevel>2</OutlineLevel><Duration>PT32H0M0S</Duration>
      <ConstraintType>6</ConstraintType><ConstraintDate>2026-10-12T08:00:00</ConstraintDate>
      <Deadline>2026-10-30T17:00:00</Deadline><PercentComplete>40</PercentComplete>
      <PredecessorLink><PredecessorUID>2</PredecessorUID><Type>1</Type><LinkLag>4800</LinkLag><LagFormat>7</LagFormat></PredecessorLink>
    </Task>
    <Task><UID>4</UID><Name>Sign-off</Name><OutlineLevel>1</OutlineLevel><Milestone>1</Milestone><Duration>PT0H0M0S</Duration>
      <ConstraintType>2</ConstraintType><ConstraintDate>2026-11-02T08:00:00</ConstraintDate>
      <PredecessorLink><PredecessorUID>3</PredecessorUID><Type>3</Type></PredecessorLink>
      <PredecessorLink><PredecessorUID>2</PredecessorUID><Type>0</Type><LinkLag>-4800</LinkLag></PredecessorLink>
      <PredecessorLink><PredecessorUID>9</PredecessorUID><Type>2</Type><CrossProject>1</CrossProject></PredecessorLink>
    </Task>
    <Task><UID>5</UID><Name>Old</Name><Active>0</Active></Task>
    <Task><UID>6</UID><Name>Half day</Name><Duration>PT4H0M0S</Duration><ConstraintType>1</ConstraintType></Task>
  </Tasks>
  <Resources>
    <Resource><UID>0</UID><Name>Unassigned</Name></Resource>
    <Resource><UID>1</UID><Name>Alex</Name></Resource>
  </Resources>
  <Assignments>
    <Assignment><TaskUID>2</TaskUID><ResourceUID>1</ResourceUID></Assignment>
    <Assignment><TaskUID>3</TaskUID><ResourceUID>-65535</ResourceUID></Assignment>
  </Assignments>
</Project>"#;

    #[test]
    fn the_numeric_id_tables_are_pinned() {
        // Finding F-11: a codec that guessed would swap relationship types silently.
        assert_eq!(link_kind_of(0), Some(Kind::Ff));
        assert_eq!(link_kind_of(1), Some(Kind::Fs));
        assert_eq!(link_kind_of(2), Some(Kind::Sf));
        assert_eq!(link_kind_of(3), Some(Kind::Ss));
        assert_eq!(link_kind_of(4), None);
        let c = |i| constraint_of(i);
        assert_eq!(
            [c(0), c(1), c(2), c(3), c(4), c(5), c(6), c(7)],
            [
                Some(MsConstraint::Asap),
                Some(MsConstraint::Alap),
                Some(MsConstraint::Mso),
                Some(MsConstraint::Mfo),
                Some(MsConstraint::Snet),
                Some(MsConstraint::Snlt),
                Some(MsConstraint::Fnet),
                Some(MsConstraint::Fnlt)
            ]
        );
        assert_eq!(
            constraint_of(100),
            None,
            "the hammock id is not accepted yet"
        );
    }

    #[test]
    fn durations_parse_and_round_up_to_whole_working_days() {
        assert_eq!(duration_minutes("PT64H0M0S"), Some(3840));
        assert_eq!(duration_minutes("P1DT2H30M"), Some(1440 + 150));
        assert_eq!(duration_minutes("PT0S"), Some(0));
        assert_eq!(duration_minutes("P1M"), None, "months are not accepted");
        assert_eq!(duration_minutes("nope"), None);
        assert_eq!(days_of(3840, 480), (8, false));
        assert_eq!(
            days_of(240, 480),
            (1, true),
            "a half day rounds up and says so"
        );
        assert_eq!(days_of(-4800, 480), (-10, false), "a lead keeps its sign");
        assert_eq!(days_of(0, 480), (0, false));
    }

    #[test]
    fn a_document_is_read_into_tasks_links_calendar_and_resources() {
        let p = parse(SAMPLE).unwrap();
        assert_eq!(p.name.as_deref(), Some("Apollo"));
        assert_eq!(
            p.tasks.iter().map(|t| t.uid).collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 6],
            "UID 0 and the inactive task are excluded"
        );
        let t = |u: i64| p.tasks.iter().find(|t| t.uid == u).unwrap();
        assert!(t(1).summary && t(2).outline_level == 2);
        assert_eq!(
            (t(2).start, t(2).duration_days, t(2).percent_complete),
            (Some(d(2026, 10, 5)), Some(3), 100)
        );
        assert_eq!(t(2).notes.as_deref(), Some("Use the template"));
        assert_eq!(t(3).constraint, Some((MsConstraint::Fnet, d(2026, 10, 12))));
        assert_eq!(t(3).deadline, Some(d(2026, 10, 30)));
        assert!(t(4).milestone && t(4).duration_days == Some(0));
        assert_eq!(t(4).constraint, Some((MsConstraint::Mso, d(2026, 11, 2))));
        // Links; LinkLag is tenths of a minute (4800 = 480 minutes = one business day).
        let link = |s: i64, pr: i64| {
            p.links
                .iter()
                .find(|l| l.successor == s && l.predecessor == pr)
                .cloned()
        };
        assert_eq!(
            link(3, 2).map(|l| (l.kind, l.lag_days)),
            Some((Kind::Fs, 1)),
            "LinkLag 4800 tenths = 480 min = 1 business day"
        );
        assert_eq!(link(4, 3).map(|l| l.kind), Some(Kind::Ss));
        assert_eq!(
            link(4, 2).map(|l| (l.kind, l.lag_days)),
            Some((Kind::Ff, -1)),
            "a lead"
        );
        assert!(link(4, 9).is_none(), "a cross-project link is skipped");
        // Calendar: MS Project numbers weekdays from Sunday = 1, ours start on Monday.
        let cal = p.calendar.unwrap();
        assert_eq!(
            cal.weekdays, "1111100",
            "DayType 1 = Sunday off, 2-6 = Monday to Friday on, 7 = Saturday off"
        );
        assert_eq!(cal.holidays, vec![d(2026, 12, 24), d(2026, 12, 25)]);
        assert_eq!(
            p.resources,
            vec![(1, "Alex".to_string())],
            "the Unassigned placeholder (UID 0) is not a resource"
        );
        assert_eq!(
            p.assignments,
            vec![(2, 1)],
            "an unassigned marker (negative UID) is dropped"
        );
    }

    #[test]
    fn everything_not_carried_over_is_reported() {
        let p = parse(SAMPLE).unwrap();
        let has = |what: &str, needle: &str| {
            p.unmapped
                .iter()
                .any(|u| u.what == what && u.reason.contains(needle))
        };
        assert!(has("task", "inactive"), "{:?}", p.unmapped);
        assert!(has("link", "another project"));
        assert!(has("duration", "rounded up"), "the half-day task");
        assert!(
            has("constraint", "as-late-as-possible"),
            "ALAP has no date and is still reported"
        );
    }

    #[test]
    fn uncommon_constraint_link_baseline_and_fixed_cost_forms_are_explicit() {
        let parsed = parse(
            r"<Project><MinutesPerDay>480</MinutesPerDay><Tasks>
              <Task><UID>1</UID><Name>Start cost</Name><ConstraintType>6</ConstraintType>
                <Baseline><Number>0</Number></Baseline><FixedCost>12.34</FixedCost><FixedCostAccrual>1</FixedCostAccrual>
                <PredecessorLink><Type>1</Type></PredecessorLink>
                <PredecessorLink><PredecessorUID>9</PredecessorUID><Type>99</Type></PredecessorLink>
                <PredecessorLink><PredecessorUID>8</PredecessorUID><Type>1</Type><LinkLag>10</LinkLag><LagFormat>8</LagFormat></PredecessorLink>
                <PredecessorLink><PredecessorUID>7</PredecessorUID><Type>1</Type><LinkLag>10</LinkLag><LagFormat>7</LagFormat></PredecessorLink>
              </Task>
              <Task><UID>2</UID><Name>End cost</Name><FixedCost>5</FixedCost><FixedCostAccrual>2</FixedCostAccrual></Task>
              <Task><UID>3</UID><Name>Spread cost</Name><FixedCost>7</FixedCost><FixedCostAccrual>0</FixedCostAccrual></Task>
            </Tasks></Project>",
        )
        .unwrap();
        let reasons = parsed
            .unmapped
            .iter()
            .map(|u| u.reason.as_str())
            .collect::<Vec<_>>();
        for expected in [
            "constraint without a date",
            "task baselines are not imported",
            "unknown link type 99",
            "part-day lag was rounded",
            "elapsed-time lag became 1 business day(s)",
        ] {
            assert!(
                reasons.iter().any(|r| r.contains(expected)),
                "{expected}: {reasons:?}"
            );
        }
        assert_eq!(
            parsed
                .fixed_costs
                .iter()
                .map(|c| (c.uid, c.amount_minor, c.accrual))
                .collect::<Vec<_>>(),
            [(1, 1234, "start"), (2, 500, "end"), (3, 700, "prorated")]
        );
    }

    #[test]
    fn hostile_or_wrong_files_are_a_bounded_error() {
        assert!(matches!(parse("not xml"), Err(ParseError::Xml(_))));
        assert!(matches!(parse("<Other/>"), Err(ParseError::NotMspdi)));
        // A DTD (and so an entity bomb or external entity) is refused outright.
        let bomb = r#"<?xml version="1.0"?><!DOCTYPE p [<!ENTITY a "aaaa"><!ENTITY b "&a;&a;&a;&a;">]><Project><Name>&b;</Name></Project>"#;
        assert!(matches!(parse(bomb), Err(ParseError::Xml(_))));
        let huge = format!("<Project>{}</Project>", "x".repeat(MAX_BYTES));
        assert!(matches!(parse(&huge), Err(ParseError::TooLarge)));
        let many = "<Task><UID>1</UID></Task>".repeat(MAX_TASKS + 1);
        assert!(matches!(
            parse(&format!("<Project><Tasks>{many}</Tasks></Project>")),
            Err(ParseError::TooManyTasks)
        ));
        assert!(
            parse("<Project/>").unwrap().tasks.is_empty(),
            "an empty project is fine"
        );
    }

    #[test]
    fn each_unread_part_of_a_task_is_flagged_once() {
        let p = parse(
            r"<Project><Tasks>
              <Task><UID>1</UID><Start>bad</Start><Duration>PT8H0M0S</Duration></Task>
              <Task><UID>2</UID><Summary>1</Summary><Start>bad</Start><Duration>bad</Duration></Task>
              <Task><UID>3</UID><Start>2026-01-05</Start><Duration>bad</Duration></Task>
              <Task><UID>4</UID><Milestone>1</Milestone><Duration>bad</Duration></Task>
              <Task><UID>5</UID><ConstraintType>1</ConstraintType></Task>
              <Task><UID>6</UID><ConstraintType>4</ConstraintType></Task>
              <Task><UID>7</UID><ConstraintType>x</ConstraintType><Deadline>bad</Deadline></Task>
              <Task><UID>8</UID><Start>2026-01-05</Start><ConstraintType>4</ConstraintType><ConstraintDate>2026-01-05</ConstraintDate></Task>
            </Tasks></Project>",
        )
        .unwrap();
        let unread = p
            .tasks
            .iter()
            .map(|t| (t.uid, t.unread.clone()))
            .collect::<Vec<_>>();
        assert_eq!(
            unread,
            [
                (1, vec![Unread::Schedule]),
                (2, vec![]),
                (3, vec![Unread::Schedule]),
                (4, vec![]),
                (5, vec![Unread::Constraint]),
                (6, vec![Unread::Constraint]),
                (7, vec![Unread::Constraint, Unread::Deadline]),
                (8, vec![]),
            ]
        );
    }

    #[test]
    fn only_calendar_weekday_and_exception_elements_are_read() {
        let xml = r"<Project><Calendars>
          <Other><UID>1</UID><IsBaseCalendar>1</IsBaseCalendar></Other>
          <Calendar><UID>1</UID><IsBaseCalendar>1</IsBaseCalendar>
            <WeekDays>
              <WeekDay><DayType>2</DayType><DayWorking>0</DayWorking></WeekDay>
              <Other><DayType>7</DayType><DayWorking>1</DayWorking></Other>
            </WeekDays>
            <Exceptions>
              <Other><DayWorking>0</DayWorking><TimePeriod><FromDate>2026-01-02</FromDate><ToDate>2026-01-02</ToDate></TimePeriod></Other>
            </Exceptions>
          </Calendar></Calendars></Project>";
        let doc = roxmltree::Document::parse(xml).unwrap();
        let want = MsCalendar {
            weekdays: "0111100".into(),
            holidays: Vec::new(),
        };
        assert_eq!(
            calendar_with(doc.root_element(), Some(1), false, &mut Vec::new()),
            Some(want.clone())
        );
        assert_eq!(
            calendar_with(doc.root_element(), None, true, &mut Vec::new()),
            Some(want)
        );
    }

    #[test]
    fn resource_rates_and_cost_per_use_are_read_from_resource_elements_only() {
        let p = parse(
            r"<Project><Resources>
              <Other><UID>5</UID><Name>Not a resource</Name></Other>
              <Resource><UID>1</UID><Name>Alex</Name><StandardRate>0</StandardRate>
                <OvertimeRate>3</OvertimeRate><CostPerUse>12.5</CostPerUse></Resource>
            </Resources></Project>",
        )
        .unwrap();
        let r = p.resource_terms.iter().map(|r| {
            (
                r.uid,
                r.standard_per_hour_minor,
                r.overtime_per_hour_minor,
                r.cost_per_use_minor,
            )
        });
        assert_eq!(r.collect::<Vec<_>>(), [(1, None, Some(300), Some(1250))]);
    }

    #[test]
    fn the_size_node_and_day_limits_are_the_documented_ones() {
        let open = "<Project><MinutesPerDay>600</MinutesPerDay>";
        let close = "</Project>";
        let five_mib = 5 * 1024 * 1024;
        let at_limit = format!(
            "{open}{}{close}",
            "x".repeat(five_mib - open.len() - close.len())
        );
        assert_eq!(at_limit.len(), five_mib);
        assert_eq!(parse(&at_limit).unwrap().minutes_per_day, 600);
        let nodes = usize::try_from(MAX_NODES).unwrap();
        let too_many = format!("<Project>{}</Project>", "<a/>".repeat(nodes));
        assert!(matches!(parse(&too_many), Err(ParseError::Xml(_))));
    }

    #[test]
    fn elements_of_another_name_are_not_read_as_list_entries() {
        let p = parse(
            r"<Project><MinutesPerDay>0</MinutesPerDay>
              <ExtendedAttributes>
                <ExtendedAttribute><FieldID>1</FieldID></ExtendedAttribute>
                <Other><FieldID>2</FieldID></Other>
              </ExtendedAttributes>
              <Tasks>
                <Other><UID>9</UID></Other>
                <Task><UID>1</UID>
                  <PredecessorLink><PredecessorUID>2</PredecessorUID></PredecessorLink>
                  <Other><PredecessorUID>3</PredecessorUID></Other>
                  <ExtendedAttribute><FieldID>1</FieldID><Value>a</Value></ExtendedAttribute>
                  <Other><FieldID>2</FieldID><Value>b</Value></Other>
                </Task>
              </Tasks>
              <Resources>
                <Resource><UID>1</UID><Name>Alex</Name></Resource>
                <Other><UID>2</UID><Name>Not one</Name></Other>
              </Resources>
              <Assignments>
                <Assignment><TaskUID>1</TaskUID><ResourceUID>1</ResourceUID></Assignment>
                <Other><TaskUID>1</TaskUID><ResourceUID>2</ResourceUID></Other>
              </Assignments></Project>",
        )
        .unwrap();
        assert_eq!(p.minutes_per_day, 480, "a zero-minute day falls back");
        assert_eq!(
            p.fields
                .iter()
                .map(|f| f.field_id.as_str())
                .collect::<Vec<_>>(),
            ["1"]
        );
        assert_eq!(p.tasks.iter().map(|t| t.uid).collect::<Vec<_>>(), [1]);
        assert_eq!(
            p.links.iter().map(|l| l.predecessor).collect::<Vec<_>>(),
            [2]
        );
        assert_eq!(
            p.extended
                .iter()
                .map(|e| e.value.as_str())
                .collect::<Vec<_>>(),
            ["a"]
        );
        assert_eq!(p.resources, [(1, "Alex".to_string())]);
        assert_eq!(p.assignments, [(1, 1)]);
    }

    /// The report lines about one task's `what`.
    fn said(p: &Parsed, what: &str) -> Vec<String> {
        p.unmapped
            .iter()
            .filter(|u| u.what == what)
            .map(|u| u.reason.clone())
            .collect()
    }

    /// One task with this start, duration and `DurationFormat`, in a Monday to Friday calendar with a holiday on
    /// Wednesday 6 January 2027.
    fn one_duration(start: &str, duration: &str, format: &str) -> Parsed {
        let start = if start.is_empty() {
            String::new()
        } else {
            format!("<Start>{start}T08:00:00</Start>")
        };
        parse(&format!(
            "<Project><CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><Exceptions><Exception>
               <DayWorking>0</DayWorking><TimePeriod><FromDate>2027-01-06T00:00:00</FromDate>
               <ToDate>2027-01-06T23:59:00</ToDate></TimePeriod></Exception></Exceptions></Calendar></Calendars>
             <Tasks><Task><UID>1</UID><Name>T</Name>{start}<Duration>{duration}</Duration>
               <DurationFormat>{format}</DurationFormat></Task></Tasks></Project>"
        ))
        .unwrap()
    }

    /// AU-151. An elapsed duration counts every hour of every day: three elapsed days are 72 hours, not nine days of
    /// eight. The codes are Microsoft's (`DurationFormat` in the Project XML Data Interchange schema).
    #[test]
    fn an_elapsed_duration_is_its_working_days_in_the_calendar_and_is_reported() {
        for (start, duration, format, days) in [
            // Monday to Wednesday.
            ("2026-10-05", "PT72H0M0S", "8", 3),
            // Friday to Sunday: one working day.
            ("2026-10-09", "PT72H0M0S", "8", 1),
            // Saturday and Sunday: still something to do, not a milestone.
            ("2026-10-10", "PT48H0M0S", "8", 1),
            // Two weeks from Monday 4 January 2027, one of whose days is a holiday; estimated.
            ("2027-01-04", "PT336H0M0S", "42", 9),
            // Part of a day, in elapsed hours and elapsed minutes.
            ("2026-10-05", "PT36H0M0S", "6", 2),
            ("2026-10-05", "PT0H30M0S", "4", 1),
            // An elapsed month is 30 days: Thursday 1 to Friday 30 October 2026.
            ("2026-10-01", "PT720H0M0S", "12", 22),
            // With no start, the same share of a week, rounded up.
            ("", "PT168H0M0S", "10", 5),
            ("", "PT72H0M0S", "40", 3),
        ] {
            let p = one_duration(start, duration, format);
            assert_eq!(
                p.tasks[0].duration_days,
                Some(days),
                "{start} {duration} {format}"
            );
            let said = said(&p, "duration");
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(
                said[0].contains("elapsed") && said[0].contains(&format!("{days} business day(s)")),
                "{said:?}"
            );
        }
        // Working time, whatever its unit, and no format at all, are read as before.
        for format in ["3", "5", "7", "9", "11", "21", "35", "39", "53", ""] {
            let p = one_duration("2026-10-05", "PT72H0M0S", format);
            assert_eq!(p.tasks[0].duration_days, Some(9), "{format}");
            assert!(said(&p, "duration").is_empty());
        }
        assert_eq!(
            one_duration("2026-10-05", "PT0H0M0S", "8").tasks[0].duration_days,
            Some(0)
        );
    }

    #[test]
    fn an_elapsed_lag_is_a_share_of_the_week_and_is_reported() {
        let lag = |tenths: i64, format: i64| {
            let p = parse(&format!(
                "<Project><Tasks><Task><UID>1</UID><Name>T</Name><PredecessorLink><PredecessorUID>2</PredecessorUID>
                 <LinkLag>{tenths}</LinkLag><LagFormat>{format}</LagFormat></PredecessorLink></Task></Tasks></Project>"
            ))
            .unwrap();
            (p.links[0].lag_days, said(&p, "link"))
        };
        // One elapsed day is 14400 tenths of a minute.
        for (tenths, format, days) in [
            (14_400, 8, 1),
            (7 * 14_400, 8, 5),
            (-7 * 14_400, 40, -5),
            (14 * 14_400, 10, 10),
            (600, 6, 1),
        ] {
            let (got, said) = lag(tenths, format);
            assert_eq!(got, days, "{tenths} {format}");
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(said[0].contains("elapsed"), "{said:?}");
        }
        assert_eq!(lag(3 * 4800, 7), (3, vec![]));
        assert_eq!(lag(0, 8), (0, vec![]));
    }

    /// AU-151. A calendar with one exception, and a task of 14 elapsed days from Friday 1 January 2027.
    fn with_exception(inside: &str) -> Parsed {
        parse(&format!(
            "<Project><CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><Exceptions><Exception>{inside}
               </Exception></Exceptions></Calendar></Calendars><Tasks><Task><UID>1</UID><Name>T</Name>
               <Start>2027-01-01T08:00:00</Start><Duration>PT336H0M0S</Duration><DurationFormat>8</DurationFormat></Task>
               </Tasks></Project>"
        ))
        .unwrap()
    }

    /// The days of an exception that is only a period.
    fn span(from: Date, to: Date) -> Vec<Date> {
        let xml = format!("<E>{}</E>", period(&from.to_string(), &to.to_string()));
        let doc = roxmltree::Document::parse(&xml).unwrap();
        exception_of(doc.root_element())
            .unwrap()
            .days()
            .unwrap()
            .days
    }

    /// The period of an exception.
    fn period(from: &str, to: &str) -> String {
        format!(
            "<TimePeriod><FromDate>{from}T00:00:00</FromDate><ToDate>{to}T23:59:00</ToDate></TimePeriod>"
        )
    }

    #[test]
    fn a_yearly_holiday_is_one_day_a_year_and_not_the_years_between() {
        // Written as in the example of Microsoft's schema.
        let p = with_exception(&format!(
            "<EnteredByOccurrences>0</EnteredByOccurrences>{}<Occurrences>10</Occurrences><Name>New Year's Day</Name>
             <Type>2</Type><Month>0</Month><MonthDay>1</MonthDay><DayWorking>0</DayWorking>",
            period("2027-01-01", "2036-01-01")
        ));
        let years: Vec<Date> = (2027..=2036).map(|y| d(y, 1, 1)).collect();
        assert_eq!(p.calendar.as_ref().unwrap().holidays, years);
        // Ten weekdays but for New Year's Day itself: the 1st to the 14th of January.
        assert_eq!(p.tasks[0].duration_days, Some(9));
        assert!(said(&p, "calendar").is_empty(), "{:?}", p.unmapped);
    }

    #[test]
    fn an_exception_of_a_kind_that_is_not_read_is_reported_and_takes_no_days() {
        let p = with_exception(&format!(
            "{}<Type>77</Type><DayWorking>0</DayWorking>",
            period("2027-01-01", "2036-01-01")
        ));
        assert!(p.calendar.as_ref().unwrap().holidays.is_empty());
        assert_eq!(p.tasks[0].duration_days, Some(10));
        let said = said(&p, "calendar");
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].contains("2027-01-01") && said[0].contains("not read"),
            "{said:?}"
        );
    }

    #[test]
    fn a_worked_day_off_is_reported() {
        let worked = |from: &str, to: &str| {
            with_exception(&format!(
                "{}<Type>1</Type><DayWorking>1</DayWorking>",
                period(from, to)
            ))
        };
        // Saturday 9 January 2027.
        let p = worked("2027-01-09", "2027-01-09");
        let said_of = said(&p, "calendar");
        assert_eq!(said_of.len(), 1, "{said_of:?}");
        assert!(
            said_of[0].contains("2027-01-09") && said_of[0].contains("1 day(s)"),
            "{said_of:?}"
        );
        assert_eq!(p.tasks[0].duration_days, Some(10), "it is not counted");
        // Other hours on a day that is worked anyway take nothing away.
        assert!(said(&worked("2027-01-11", "2027-01-12"), "calendar").is_empty());
        // The older form, among the days of the week, before the week is read.
        let old = parse(
            "<Project><CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><WeekDays>
               <WeekDay><DayType>0</DayType><DayWorking>1</DayWorking><TimePeriod><FromDate>2027-01-08T00:00:00</FromDate>
                 <ToDate>2027-01-08T23:59:00</ToDate></TimePeriod></WeekDay>
               <WeekDay><DayType>6</DayType><DayWorking>0</DayWorking></WeekDay></WeekDays></Calendar></Calendars></Project>",
        )
        .unwrap();
        assert_eq!(
            said(&old, "calendar").len(),
            1,
            "a Friday that this week has off"
        );
    }

    #[test]
    fn an_exception_entered_by_its_occurrences_ends_after_them() {
        let read = |by: i64| {
            with_exception(&format!(
                "<EnteredByOccurrences>{by}</EnteredByOccurrences>{}<Occurrences>3</Occurrences><Type>7</Type>
                 <DayWorking>0</DayWorking>",
                period("2027-01-01", "2027-01-10")
            ))
        };
        let ended = read(1);
        assert_eq!(ended.calendar.as_ref().unwrap().holidays.len(), 3);
        assert!(said(&ended, "calendar").is_empty());
        let to_its_date = read(0);
        assert_eq!(to_its_date.calendar.as_ref().unwrap().holidays.len(), 10);
        assert_eq!(said(&to_its_date, "calendar").len(), 1);
    }

    #[test]
    fn a_worked_day_inside_other_days_off_is_reported() {
        let off = period("2027-01-04", "2027-01-08");
        let worked = period("2027-01-06", "2027-01-06");
        // A Wednesday in a week off, whichever is written first.
        for exceptions in [
            format!(
                "<DayWorking>0</DayWorking>{off}</Exception><Exception><DayWorking>1</DayWorking>{worked}"
            ),
            format!(
                "<DayWorking>1</DayWorking>{worked}</Exception><Exception><DayWorking>0</DayWorking>{off}"
            ),
        ] {
            let p = with_exception(&exceptions);
            assert_eq!(
                p.calendar.as_ref().unwrap().holidays.len(),
                5,
                "it stays off"
            );
            let said = said(&p, "calendar");
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(
                said[0].contains("2027-01-06") && said[0].contains("1 day(s)"),
                "{said:?}"
            );
        }
        // The same day off in the newer form and worked in the older one.
        let p = parse(&format!(
            "<Project><CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><WeekDays><WeekDay><DayType>0</DayType>
               <DayWorking>1</DayWorking>{worked}</WeekDay></WeekDays><Exceptions><Exception><DayWorking>0</DayWorking>{worked}
               </Exception></Exceptions></Calendar></Calendars></Project>"
        ))
        .unwrap();
        assert_eq!(said(&p, "calendar").len(), 1, "{:?}", p.unmapped);
    }

    #[test]
    fn an_unread_exception_says_whether_its_days_were_off_or_worked() {
        for (working, words) in [(0, "takes no day off"), (1, "of worked days")] {
            let p = with_exception(&format!(
                "{}<Type>77</Type><DayWorking>{working}</DayWorking>",
                period("2027-01-01", "2027-01-10")
            ));
            let said = said(&p, "calendar");
            assert_eq!(said.len(), 1);
            assert!(said[0].contains(words), "{said:?}");
        }
    }

    #[test]
    fn an_elapsed_duration_that_becomes_nothing_or_is_not_used_is_not_reported() {
        let with = |inside: &str| {
            parse(&format!(
                "<Project><Tasks><Task><UID>1</UID><Name>T</Name><DurationFormat>8</DurationFormat>{inside}</Task></Tasks></Project>"
            ))
            .unwrap()
        };
        let three_days = "<Duration>PT72H0M0S</Duration>";
        assert_eq!(said(&with(three_days), "duration").len(), 1);
        for silent in [
            "<Duration>PT0H0M0S</Duration>".to_string(),
            format!("{three_days}<Milestone>1</Milestone>"),
            format!("{three_days}<Summary>1</Summary>"),
        ] {
            assert!(said(&with(&silent), "duration").is_empty(), "{silent}");
        }
    }

    #[test]
    fn a_number_that_is_none_is_not_one_that_does_not_fit() {
        assert!(matches!(whole("12"), Ok(Some(12))));
        for none in ["", "abc", "1.5"] {
            assert!(matches!(whole(none), Ok(None)), "{none}");
        }
        assert!(matches!(whole("99999999999999999999"), Err(OutOfRange)));
        assert_eq!(duration_minutes("P1D"), Some(24 * 60), "with no time part");
        assert_eq!(duration_minutes("P2"), None, "a number with no unit");
    }

    /// Project writes an exception twice: among the exceptions, with its type, and in the older form, with its period alone.
    #[test]
    fn an_exception_written_twice_is_read_once_by_its_type() {
        let p = parse(&format!(
            "<Project><CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><WeekDays><WeekDay><DayType>0</DayType>
               <DayWorking>0</DayWorking>{0}</WeekDay></WeekDays><Exceptions><Exception><DayWorking>0</DayWorking>{0}
               <Type>2</Type><Month>11</Month><MonthDay>25</MonthDay></Exception><Exception><DayWorking>0</DayWorking>
               </Exception></Exceptions></Calendar></Calendars></Project>",
            period("2027-12-25", "2029-12-25")
        ))
        .unwrap();
        let christmas = [d(2027, 12, 25), d(2028, 12, 25), d(2029, 12, 25)];
        assert_eq!(p.calendar.as_ref().unwrap().holidays, christmas);
        assert_eq!(
            said(&p, "calendar"),
            ["a calendar exception without readable dates is not read"]
        );
    }

    /// AU-151. Microsoft's page does not say how a lag in percent is written, so it is not read as tenths of a minute.
    #[test]
    fn a_lag_in_percent_is_not_read_and_the_report_says_why() {
        for format in [19, 20, 51, 52] {
            for cross in [
                "",
                "<CrossProject>1</CrossProject><CrossProjectName>Other</CrossProjectName>",
            ] {
                let with = |lag: i64| {
                    parse(&format!(
                        "<Project><Tasks><Task><UID>1</UID><Name>T</Name><PredecessorLink><PredecessorUID>2</PredecessorUID>
                         {cross}<LinkLag>{lag}</LinkLag><LagFormat>{format}</LagFormat></PredecessorLink></Task></Tasks></Project>"
                    ))
                    .unwrap()
                };
                let p = with(48_000);
                assert_eq!(
                    said(&with(5), "link")
                        .iter()
                        .filter(|r| r.contains("lag"))
                        .count(),
                    1
                );
                let days = p
                    .links
                    .iter()
                    .map(|l| l.lag_days)
                    .chain(p.cross_links.iter().map(|l| l.lag_days));
                assert_eq!(days.collect::<Vec<_>>(), [0], "{format}");
                let about: Vec<String> = said(&p, "link")
                    .into_iter()
                    .filter(|r| r.contains("lag"))
                    .collect();
                assert_eq!(about.len(), 1, "{about:?}");
                assert!(
                    about[0].contains("percentage") && about[0].contains("not supported"),
                    "{about:?}"
                );
                assert!(
                    said(&with(0), "link").iter().all(|r| !r.contains("lag")),
                    "no lag, nothing to say"
                );
            }
        }
    }

    #[test]
    fn a_calendar_exception_that_is_cut_is_reported() {
        let with = |to: &str| {
            parse(&format!(
                "<Project><CalendarUID>1</CalendarUID><Calendars><Calendar><UID>1</UID><Exceptions><Exception>
                   <DayWorking>0</DayWorking><TimePeriod><FromDate>2026-01-01T00:00:00</FromDate>
                   <ToDate>{to}T23:59:00</ToDate></TimePeriod></Exception></Exceptions></Calendar></Calendars>
                 <Resources><Resource><UID>1</UID><Name>A</Name><CalendarUID>1</CalendarUID></Resource></Resources>
                 </Project>"
            ))
            .unwrap()
        };
        // 1 January 2026 to 2 January 2027 is 367 days.
        let whole = with("2027-01-02");
        assert_eq!(whole.calendar.as_ref().unwrap().holidays.len(), 367);
        assert!(said(&whole, "calendar").is_empty());
        let cut = with("2027-01-03");
        assert_eq!(cut.calendar.as_ref().unwrap().holidays.len(), 367);
        let said = said(&cut, "calendar");
        assert_eq!(
            said.len(),
            1,
            "once, though a resource works to it too: {said:?}"
        );
        assert!(
            said[0].contains("2026-01-01")
                && said[0].contains("2027-01-03")
                && said[0].contains("367"),
            "{said:?}"
        );
    }

    /// AU-152: a number too large to compute with is an error that names the task, not a panic and not a guess.
    #[test]
    fn a_number_out_of_range_is_refused_and_names_its_task() {
        let task = |inner: &str| {
            format!(
                "<Project><Tasks><Task><UID>7</UID><Name>T</Name>{inner}</Task></Tasks></Project>"
            )
        };
        let link = |lag: &str| {
            task(&format!(
                "<PredecessorLink><PredecessorUID>2</PredecessorUID><LinkLag>{lag}</LinkLag></PredecessorLink>"
            ))
        };
        let day =
            |minutes: &str| format!("<Project><MinutesPerDay>{minutes}</MinutesPerDay></Project>");
        let (max, over) = (i64::MAX.to_string(), "9".repeat(30));
        for (xml, says) in [
            (
                task(&format!("<Duration>PT{max}H0M0S</Duration>")),
                "task 7: Duration",
            ),
            (
                task(&format!("<Duration>P{max}DT0H</Duration>")),
                "task 7: Duration",
            ),
            (
                task(&format!("<Duration>PT1H{max}M0S</Duration>")),
                "task 7: Duration",
            ),
            (
                task(&format!("<Duration>PT{over}H0M0S</Duration>")),
                "task 7: Duration",
            ),
            (link(&over), "task 7: LinkLag"),
            (link(&format!("-{over}")), "task 7: LinkLag"),
            (day(&max), "MinutesPerDay"),
            (day(&over), "MinutesPerDay"),
            (day("1441"), "MinutesPerDay"),
        ] {
            let refused = parse(&xml).expect_err(&xml).to_string();
            assert!(refused.contains(says), "{refused}: {xml}");
        }
        // The largest that can be computed with are read, whatever the day and the format.
        for (minutes_per_day, format) in [(1, 7), (480, 7), (1440, 7), (480, 8)] {
            let p = parse(&format!(
                "<Project><MinutesPerDay>{minutes_per_day}</MinutesPerDay><Tasks><Task><UID>7</UID><Name>T</Name>
                 <Start>2026-10-05T08:00:00</Start><Duration>PT0H{max}M0S</Duration><DurationFormat>{format}</DurationFormat>
                 <PredecessorLink><PredecessorUID>2</PredecessorUID><LinkLag>-{max}</LinkLag><LagFormat>{format}</LagFormat>
                 </PredecessorLink></Task></Tasks></Project>"
            ))
            .unwrap();
            assert!(p.tasks[0].duration_days.unwrap() > 1_000_000_000);
            assert!(p.links[0].lag_days < -1_000_000_000);
        }
    }

    #[test]
    fn a_namespace_prefix_does_not_matter() {
        let p = parse(r#"<ns:Project xmlns:ns="http://schemas.microsoft.com/project"><ns:Tasks><ns:Task><ns:UID>1</ns:UID><ns:Name>X</ns:Name></ns:Task></ns:Tasks></ns:Project>"#).unwrap();
        assert_eq!(p.tasks.len(), 1);
    }

    #[test]
    fn resources_on_one_calendar_share_it() {
        let xml = r"<Project>
          <Calendars><Calendar><UID>2</UID><IsBaseCalendar>1</IsBaseCalendar>
            <Exceptions><Exception><DayWorking>0</DayWorking><TimePeriod>
              <FromDate>2026-01-05</FromDate><ToDate>2026-01-07</ToDate>
            </TimePeriod></Exception></Exceptions>
          </Calendar></Calendars>
          <Resources>
            <Resource><UID>1</UID><Name>One</Name><CalendarUID>2</CalendarUID></Resource>
            <Resource><UID>2</UID><Name>Two</Name><CalendarUID>2</CalendarUID></Resource>
          </Resources>
        </Project>";
        let p = parse(xml).unwrap();
        let c1 = p.resource_terms[0].calendar.as_ref().unwrap();
        let c2 = p.resource_terms[1].calendar.as_ref().unwrap();
        assert!(Arc::ptr_eq(c1, c2));
        assert_eq!(c1.holidays.len(), 3);
    }

    #[test]
    fn calendar_and_resource_limits_are_reported() {
        use std::fmt::Write as _;
        let mut cals = String::new();
        let mut res_for_cals = String::new();
        for i in 1..=MAX_CALENDARS + 2 {
            let _ = write!(cals, "<Calendar><UID>{i}</UID></Calendar>");
            let _ = write!(
                res_for_cals,
                "<Resource><UID>{i}</UID><Name>R{i}</Name><CalendarUID>{i}</CalendarUID></Resource>"
            );
        }
        let p = parse(&format!(
            "<Project><Calendars>{cals}</Calendars><Resources>{res_for_cals}</Resources></Project>"
        ))
        .unwrap();
        assert!(
            p.unmapped
                .iter()
                .any(|u| u.what == "calendar" && u.reason.contains("distinct resource calendars"))
        );
        assert!(p.resource_terms[MAX_CALENDARS + 1].calendar.is_none());

        let mut too_many_res = String::new();
        for i in 1..=MAX_RESOURCES + 2 {
            let _ = write!(
                too_many_res,
                "<Resource><UID>{i}</UID><Name>R{i}</Name></Resource>"
            );
        }
        let _ = write!(too_many_res, "<Resource><UID>99999</UID></Resource>");
        let p = parse(&format!(
            "<Project><Resources>{too_many_res}</Resources></Project>"
        ))
        .unwrap();
        assert_eq!(p.resources.len(), MAX_RESOURCES);
        assert_eq!(p.resource_terms.len(), MAX_RESOURCES);
        assert!(p.unmapped.iter().any(|u| u.what == "resource"));

        let build_cal = |working: u8, last_from: &str, last_to: &str, trailing: bool| {
            let mut ex = String::new();
            for year in 2021..=2030 {
                let _ = write!(
                    ex,
                    "<Exception><DayWorking>{working}</DayWorking><TimePeriod><FromDate>{year}-01-01</FromDate><ToDate>{year}-12-31</ToDate></TimePeriod></Exception>"
                );
            }
            let _ = write!(
                ex,
                "<Exception><DayWorking>{working}</DayWorking><TimePeriod><FromDate>2020-01-01</FromDate><ToDate>2020-12-11</ToDate></TimePeriod></Exception>"
            );
            let _ = write!(
                ex,
                "<Exception><DayWorking>{working}</DayWorking><TimePeriod><FromDate>{last_from}</FromDate><ToDate>{last_to}</ToDate></TimePeriod></Exception>"
            );
            if trailing {
                let _ = write!(
                    ex,
                    "<Exception><DayWorking>{working}</DayWorking><TimePeriod><FromDate>2031-01-10</FromDate><ToDate>2031-01-11</ToDate></TimePeriod></Exception>"
                );
            }
            parse(&format!(
                "<Project><Calendars><Calendar><UID>1</UID><IsBaseCalendar>1</IsBaseCalendar><Exceptions>{ex}</Exceptions></Calendar></Calendars></Project>"
            ))
            .unwrap()
        };
        let has_cap_note = |p: &Parsed| {
            p.unmapped
                .iter()
                .any(|u| u.what == "calendar" && u.reason.contains("later days are not read"))
        };
        for working in [0, 1] {
            let exact = build_cal(working, "2031-01-01", "2031-01-02", false);
            assert!(!has_cap_note(&exact), "exact limit for working={working}");
            if working == 0 {
                assert_eq!(
                    exact.calendar.as_ref().unwrap().holidays.len(),
                    MAX_CALENDAR_DAYS
                );
            }
            // The final range crosses the cap. No later exception may mask a missed overflow.
            let crossing = build_cal(working, "2031-01-01", "2031-01-04", false);
            assert!(
                has_cap_note(&crossing),
                "crossing the limit for working={working}"
            );
            let over = build_cal(working, "2031-01-01", "2031-01-04", true);
            assert!(has_cap_note(&over), "over limit for working={working}");
            if working == 0 {
                assert_eq!(
                    over.calendar.as_ref().unwrap().holidays.len(),
                    MAX_CALENDAR_DAYS
                );
            }
        }
    }
}
