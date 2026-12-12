//! Access review (RG-9): who holds what access, since when, who granted it, and which grants are old
//! enough to be reviewed. The pure rules; the controller is `controllers/access_review.rs`.
//!
//! The source is the **access ledger** (`access_records`): an append-only list of `granted` and
//! `revoked` entries recorded by people during joiner, mover and leaver work. A person holds an access
//! **now** when the latest entry for their (plan, access) pair is a grant. This is a record of what
//! people said was granted, not a read of what the identity provider enforces; a review should compare
//! the two.

use std::collections::BTreeMap;

use crate::datetime::{Date, Timestamp};
use uuid::Uuid;

/// The default age, in calendar days, after which a standing grant is flagged for review.
pub const DEFAULT_STALE_DAYS: i64 = 365;

/// One ledger entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Row id (breaks a tie between two entries recorded on the same day).
    pub id: i64,
    /// The plan.
    pub plan_pid: Uuid,
    /// The person.
    pub person_ref: String,
    /// What access, in words.
    pub access: String,
    /// `granted` or `revoked`.
    pub action: String,
    /// The day it was recorded.
    pub recorded_on: Date,
    /// When the row was recorded, used to break same-day ties against confirmations.
    pub recorded_at: Option<Timestamp>,
    /// Who recorded it.
    pub recorded_by: Option<String>,
    /// A note.
    pub note: Option<String>,
}

/// One confirmation: a named reviewer looked at a standing grant on a day and kept it (RE-22).
///
/// Removing access stays a `revoked` ledger entry; a confirmation only says the grant was looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirmation {
    /// Row id (breaks a tie between two confirmations on the same day).
    pub id: i64,
    /// The plan.
    pub plan_pid: Uuid,
    /// The person.
    pub person_ref: String,
    /// What access, in words.
    pub access: String,
    /// The day it was confirmed.
    pub confirmed_on: Date,
    /// When the confirmation was recorded, used to break same-day ties against re-grants.
    pub confirmed_at: Option<Timestamp>,
    /// Who confirmed it.
    pub confirmed_by: Option<String>,
}

/// One grant that stands today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// The latest entry (a grant).
    pub entry: Entry,
    /// Calendar days since it was granted.
    pub age_calendar_days: i64,
    /// The latest confirmation made on or after the grant (an earlier one belongs to a grant since revoked and made again).
    pub confirmation: Option<Confirmation>,
    /// Calendar days since the grant was last looked at: since the confirmation, else since the grant.
    pub review_age_calendar_days: i64,
    /// Whether the grant has gone `stale_days` without being granted or confirmed.
    pub review_due: bool,
}

/// The grants that stand at `today`, longest unreviewed first. `stale_days` is the review age in calendar days; a grant is due
/// when it has gone that long since it was granted or last confirmed, whichever is later.
#[must_use]
pub fn standing(
    entries: &[Entry],
    confirmations: &[Confirmation],
    today: Date,
    stale_days: i64,
) -> Vec<Standing> {
    let mut latest: BTreeMap<(Uuid, String, String), &Entry> = BTreeMap::new();
    for e in entries {
        let key = (
            e.plan_pid,
            e.person_ref.clone(),
            e.access.trim().to_lowercase(),
        );
        match latest.get(&key) {
            Some(prev) if (prev.recorded_on, prev.id) >= (e.recorded_on, e.id) => {}
            _ => {
                latest.insert(key, e);
            }
        }
    }
    let mut out: Vec<Standing> = latest
        .into_values()
        .filter(|e| e.action == "granted")
        .map(|e| {
            let age = (today - e.recorded_on).num_days().max(0);
            let access = e.access.trim().to_lowercase();
            let confirmation = confirmations
                .iter()
                .filter(|c| {
                    let on_or_after = match (c.confirmed_at, e.recorded_at) {
                        (Some(ca), Some(ra)) if c.confirmed_on == e.recorded_on => ca >= ra,
                        _ => c.confirmed_on >= e.recorded_on,
                    };
                    c.plan_pid == e.plan_pid
                        && c.person_ref == e.person_ref
                        && c.access.trim().to_lowercase() == access
                        && on_or_after
                })
                .max_by_key(|c| (c.confirmed_on, c.confirmed_at, c.id))
                .cloned();
            let reviewed = confirmation
                .as_ref()
                .map_or(e.recorded_on, |c| c.confirmed_on);
            let review_age = (today - reviewed).num_days().max(0);
            Standing {
                entry: e.clone(),
                age_calendar_days: age,
                confirmation,
                review_age_calendar_days: review_age,
                review_due: review_age >= stale_days,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.review_age_calendar_days
            .cmp(&a.review_age_calendar_days)
            .then(a.entry.person_ref.cmp(&b.entry.person_ref))
            .then(a.entry.id.cmp(&b.entry.id))
    });
    out
}

/// The review as CSV, with a column for the reviewer's decision to be filled in.
#[must_use]
pub fn to_csv(rows: &[Standing]) -> String {
    let mut out = String::from(
        "plan_pid,person_ref,access,granted_on,granted_by,age_calendar_days,last_confirmed_on,last_confirmed_by,review_due,note,decision (keep/revoke)\n",
    );
    for r in rows {
        let e = &r.entry;
        let fields = [
            e.plan_pid.to_string(),
            e.person_ref.clone(),
            e.access.clone(),
            e.recorded_on.to_string(),
            e.recorded_by.clone().unwrap_or_default(),
            r.age_calendar_days.to_string(),
            r.confirmation
                .as_ref()
                .map_or_else(String::new, |c| c.confirmed_on.to_string()),
            r.confirmation
                .as_ref()
                .and_then(|c| c.confirmed_by.clone())
                .unwrap_or_default(),
            r.review_due.to_string(),
            e.note.clone().unwrap_or_default(),
            String::new(),
        ];
        out.push_str(
            &fields
                .iter()
                .map(|f| crate::csv_cell::field(f))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(m: u32, d: u32) -> Date {
        Date::from_ymd_opt(2026, m, d).unwrap()
    }

    fn entry(id: i64, person: &str, access: &str, action: &str, on: Date) -> Entry {
        Entry {
            id,
            plan_pid: Uuid::nil(),
            person_ref: person.into(),
            access: access.into(),
            action: action.into(),
            recorded_on: on,
            recorded_at: None,
            recorded_by: Some("person:admin".into()),
            note: None,
        }
    }

    #[test]
    fn a_revoked_grant_no_longer_stands() {
        let rows = vec![
            entry(1, "person:a", "edit", "granted", day(1, 1)),
            entry(2, "person:a", "edit", "revoked", day(2, 1)),
            entry(3, "person:b", "edit", "granted", day(1, 5)),
        ];
        let s = standing(&rows, &[], day(10, 10), 365);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].entry.person_ref, "person:b");
    }

    #[test]
    fn a_regrant_after_a_revoke_stands_and_a_same_day_tie_goes_to_the_later_row() {
        let rows = vec![
            entry(1, "person:a", "edit", "granted", day(1, 1)),
            entry(2, "person:a", "edit", "revoked", day(2, 1)),
            entry(3, "person:a", "edit", "granted", day(3, 1)),
            entry(4, "person:c", "view", "granted", day(5, 1)),
            entry(5, "person:c", "view", "revoked", day(5, 1)),
        ];
        let s = standing(&rows, &[], day(10, 10), 365);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].entry.id, 3);
    }

    #[test]
    fn access_names_are_compared_without_case_and_each_access_stands_on_its_own() {
        let rows = vec![
            entry(1, "person:a", "Edit", "granted", day(1, 1)),
            entry(2, "person:a", "edit", "revoked", day(2, 1)),
            entry(3, "person:a", "view", "granted", day(1, 1)),
        ];
        let s = standing(&rows, &[], day(10, 10), 365);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].entry.access, "view");
    }

    #[test]
    fn age_is_in_calendar_days_oldest_first_and_flagged_at_the_threshold() {
        let rows = vec![
            entry(1, "person:new", "edit", "granted", day(10, 1)),
            entry(2, "person:old", "edit", "granted", day(1, 1)),
        ];
        let s = standing(&rows, &[], day(10, 10), 100);
        assert_eq!(s[0].entry.person_ref, "person:old");
        assert_eq!(s[0].age_calendar_days, 282);
        assert!(s[0].review_due);
        assert_eq!(s[1].age_calendar_days, 9);
        assert!(!s[1].review_due);
        // Exactly at the threshold is due.
        assert!(standing(&rows, &[], day(10, 10), 9)[1].review_due);
    }

    fn confirmed(id: i64, person: &str, access: &str, on: Date) -> Confirmation {
        Confirmation {
            id,
            plan_pid: Uuid::nil(),
            person_ref: person.into(),
            access: access.into(),
            confirmed_on: on,
            confirmed_at: None,
            confirmed_by: Some("person:reviewer".into()),
        }
    }

    #[test]
    fn a_grant_confirmed_today_is_not_due_and_one_never_confirmed_is() {
        let rows = vec![
            entry(1, "person:a", "edit", "granted", day(1, 1)),
            entry(2, "person:b", "edit", "granted", day(1, 1)),
        ];
        let confirms = vec![confirmed(1, "person:a", "Edit", day(10, 10))];
        let s = standing(&rows, &confirms, day(10, 10), 183);
        let a = s.iter().find(|x| x.entry.person_ref == "person:a").unwrap();
        let b = s.iter().find(|x| x.entry.person_ref == "person:b").unwrap();
        assert!(!a.review_due);
        assert_eq!(a.review_age_calendar_days, 0);
        assert_eq!(a.age_calendar_days, 282, "the grant's own age is unchanged");
        assert!(b.review_due);
        assert!(b.confirmation.is_none());
        assert_eq!(
            s[0].entry.person_ref, "person:b",
            "longest unreviewed first"
        );
    }

    #[test]
    fn a_confirmation_goes_stale_after_the_period_and_a_regrant_discards_an_earlier_one() {
        let rows = vec![entry(1, "person:a", "edit", "granted", day(1, 1))];
        let old = vec![confirmed(1, "person:a", "edit", day(2, 1))];
        assert!(!standing(&rows, &old, day(4, 1), 183)[0].review_due);
        assert!(standing(&rows, &old, day(9, 1), 183)[0].review_due);
        // Granted again after the confirmation: the confirmation belonged to the earlier grant.
        let regrant = vec![
            entry(1, "person:a", "edit", "granted", day(1, 1)),
            entry(2, "person:a", "edit", "revoked", day(3, 1)),
            entry(3, "person:a", "edit", "granted", day(6, 1)),
        ];
        let s = standing(&regrant, &old, day(6, 2), 183);
        assert!(s[0].confirmation.is_none());
        assert_eq!(s[0].review_age_calendar_days, 1);
    }

    #[test]
    fn a_same_day_regrant_discards_an_earlier_confirmation_from_that_day() {
        let t1 = Timestamp::from_timestamp(1_770_000_100, 0).unwrap();
        let t2 = Timestamp::from_timestamp(1_770_000_200, 0).unwrap();
        let t3 = Timestamp::from_timestamp(1_770_000_300, 0).unwrap();
        let t4 = Timestamp::from_timestamp(1_770_000_400, 0).unwrap();
        let same_day = day(6, 1);
        let mut g1 = entry(1, "person:a", "edit", "granted", same_day);
        g1.recorded_at = Some(t1);
        let mut c1 = confirmed(1, "person:a", "edit", same_day);
        c1.confirmed_at = Some(t2);
        let mut r1 = entry(2, "person:a", "edit", "revoked", same_day);
        r1.recorded_at = Some(t3);
        let mut g2 = entry(3, "person:a", "edit", "granted", same_day);
        g2.recorded_at = Some(t4);
        let s = standing(&[g1, r1, g2], &[c1], same_day, 183);
        assert!(
            s[0].confirmation.is_none(),
            "confirmation before same-day revoke+regrant must not attach to the new grant"
        );
    }

    #[test]
    fn the_latest_confirmation_counts_and_another_persons_does_not() {
        let rows = vec![entry(1, "person:a", "edit", "granted", day(1, 1))];
        let confirms = vec![
            confirmed(1, "person:a", "edit", day(2, 1)),
            confirmed(2, "person:a", "edit", day(5, 1)),
            confirmed(3, "person:b", "edit", day(9, 1)),
        ];
        let s = standing(&rows, &confirms, day(6, 1), 183);
        assert_eq!(s[0].confirmation.as_ref().unwrap().id, 2);
        assert_eq!(s[0].review_age_calendar_days, 31);
    }

    #[test]
    fn csv_quotes_and_defuses_formulas() {
        // Cell escaping and formula defusing are tested in `csv_cell`; this checks the review's CSV uses them.
        let rows = standing(
            &[entry(1, "=cmd()", "edit", "granted", day(1, 1))],
            &[],
            day(10, 10),
            365,
        );
        let csv = to_csv(&rows);
        assert!(csv.starts_with("plan_pid,person_ref,access,"));
        assert_eq!(csv.lines().count(), 2);
        assert!(csv.contains(",'=cmd(),"), "{csv}");
    }

    #[test]
    fn the_latest_entry_wins_whatever_order_the_rows_come_in() {
        // Newest first: the re-grant on 1 March must not be replaced by the older revoke.
        let rows = vec![
            entry(3, "person:a", "edit", "granted", day(3, 1)),
            entry(2, "person:a", "edit", "revoked", day(2, 1)),
            entry(1, "person:a", "edit", "granted", day(1, 1)),
        ];
        let s = standing(&rows, &[], day(10, 10), 365);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].entry.id, 3);
    }

    #[test]
    fn on_different_days_the_dates_decide_and_only_a_same_day_tie_reads_the_times() {
        let at = |m: u32, d: u32, h: u32| Timestamp::with_ymd_and_hms(2026, m, d, h, 0, 0).unwrap();
        let mut grant = entry(1, "person:a", "edit", "granted", day(5, 5));
        grant.recorded_at = Some(at(5, 5, 12));
        let confirm = |on: Date, when: Timestamp| Confirmation {
            id: 9,
            plan_pid: Uuid::nil(),
            person_ref: "person:a".into(),
            access: "edit".into(),
            confirmed_on: on,
            confirmed_at: Some(when),
            confirmed_by: Some("person:admin".into()),
        };
        // A confirmation dated the next day counts, even if its recorded time reads earlier than the grant's.
        let s = standing(
            &[grant.clone()],
            &[confirm(day(5, 6), at(5, 5, 11))],
            day(10, 10),
            365,
        );
        assert!(s[0].confirmation.is_some());
        // The same day: the times decide, and an earlier confirmation belongs to an older grant.
        let s = standing(
            &[grant.clone()],
            &[confirm(day(5, 5), at(5, 5, 11))],
            day(10, 10),
            365,
        );
        assert!(s[0].confirmation.is_none());
        let s = standing(
            &[grant],
            &[confirm(day(5, 5), at(5, 5, 13))],
            day(10, 10),
            365,
        );
        assert!(s[0].confirmation.is_some());
    }
}
