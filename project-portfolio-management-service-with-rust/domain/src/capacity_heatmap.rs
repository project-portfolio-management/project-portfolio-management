//! The capacity heatmap by skill pool and month (DP-10). Pure rules; the database work is in
//! `project_portfolio_management::controllers::capacity_heatmap`.
//!
//! Capacity is counted in thousandths of a full-time equivalent (milli-FTE), whole numbers. A cell
//! says what is asked (demand), what is on offer (supply: the organization's own people plus partners'
//! commitments) and the gap, and it says so with a **word and a shape** as well as a colour. A pool
//! with no supplier and no partner commitment is **no supply recorded**, not zero capacity. A pool whose people have
//! months with no availability declared is **availability not declared** (CF-7): what they declared is not the
//! whole supply, so no gap is stated.

#![expect(missing_docs)]

/// Milli-FTE from percent-days over `days` calendar days: `percent_days / (100 × days) × 1000`,
/// rounded to the nearest whole milli-FTE.
#[must_use]
pub fn milli_fte(percent_days: i64, days: i64) -> i64 {
    if days <= 0 {
        return 0;
    }
    let n = i128::from(percent_days) * 10;
    let d = i128::from(days);
    i64::try_from((n * 2 + d) / (d * 2)).unwrap_or(i64::MAX)
}

/// One cell's inputs, in milli-FTE.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub own_demand: i64,
    /// Work partners owe (commitments of kind `demand`).
    pub partner_demand: i64,
    /// What the organization's own people can give; none when no person has the pool's roles.
    pub own_supply: Option<i64>,
    /// What partners have committed; none when nobody has.
    pub partner_committed: Option<i64>,
    /// The part of it whose delivery is recorded; none when nobody has reported.
    pub partner_reported: Option<i64>,
    /// What partners have delivered, where recorded.
    pub partner_delivered: Option<i64>,
    /// Some of the pool's own people have days in the cell with no availability declared (CF-7).
    pub own_supply_undeclared: bool,
}

/// The reading of a cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// `shortfall`, `tight`, `enough`, `no_supply_recorded`, `supply_undeclared`, `no_demand` or
    /// `nothing_recorded` (and `supply_unknown` from [`linked_verdict`]).
    pub state: &'static str,
    pub word: &'static str,
    /// A shape that carries the meaning without colour.
    pub shape: &'static str,
    pub colour: &'static str,
    pub demand: i64,
    /// None when no supply is recorded: that is not zero.
    pub supply: Option<i64>,
    pub gap: Option<i64>,
    /// Partners delivered less than they committed, of what they have reported (AU-178).
    pub partner_delivery_short: bool,
}

/// Read a cell. Supply under demand is a shortfall; supply under 110 % of demand is tight. `None` when a total or the gap
/// does not fit an `i64`: the stored figures are corrupt (RCA-IN-6).
#[must_use]
pub fn verdict(i: &Inputs) -> Option<Verdict> {
    let demand = i.own_demand.checked_add(i.partner_demand)?;
    let supply = if i.own_supply.is_none() && i.partner_committed.is_none() {
        None
    } else {
        Some(
            i.own_supply
                .unwrap_or(0)
                .checked_add(i.partner_committed.unwrap_or(0))?,
        )
    };
    let short = matches!((i.partner_reported, i.partner_delivered), (Some(c), Some(d)) if d < c);
    if i.own_supply_undeclared && demand > 0 {
        return Some(Verdict {
            state: "supply_undeclared",
            word: "availability not declared",
            shape: "question mark",
            colour: "grey",
            demand,
            supply: None,
            gap: None,
            partner_delivery_short: short,
        });
    }
    let (state, word, shape, colour) = match supply {
        None if demand == 0 => ("nothing_recorded", "nothing recorded", "blank", "none"),
        None => ("no_supply_recorded", "no supply recorded", "dash", "grey"),
        Some(_) if demand == 0 => ("no_demand", "no demand", "empty circle", "grey"),
        Some(s) if s < demand => ("shortfall", "shortfall", "triangle", "red"),
        Some(s) if i128::from(s) * 100 < i128::from(demand) * 110 => {
            ("tight", "tight", "diamond", "amber")
        }
        Some(_) => ("enough", "enough", "circle", "green"),
    };
    let gap = match supply {
        Some(s) => Some(s.checked_sub(demand)?),
        None => None,
    };
    Some(Verdict {
        state,
        word,
        shape,
        colour,
        demand,
        supply,
        gap,
        partner_delivery_short: short,
    })
}

/// Read a cell of a pool linked to the workforce service (FB-2): demand is this service's, supply is the
/// workforce service's figure (`None` when hidden there or unknown), and nothing entered here is added to it.
#[must_use]
pub fn linked_verdict(i: &Inputs, peer_supply: Option<i64>) -> Option<Verdict> {
    let demand_only = Inputs {
        own_demand: i.own_demand,
        partner_demand: i.partner_demand,
        own_supply: peer_supply,
        partner_committed: None,
        partner_reported: None,
        partner_delivered: None,
        own_supply_undeclared: false,
    };
    let v = verdict(&demand_only)?;
    if peer_supply.is_some() {
        return Some(v);
    }
    // Grey whatever the demand: with none, the unlinked verdict's colour would be "none".
    Some(Verdict {
        state: "supply_unknown",
        word: "supply unknown",
        shape: "question mark",
        colour: "grey",
        ..v
    })
}

/// The first day of the month `n` months after `from` (a first of a month).
#[must_use]
pub fn add_months(from: crate::datetime::Date, n: u32) -> crate::datetime::Date {
    from.checked_add_months(crate::datetime::Months::new(n))
        .unwrap_or(from)
}

/// Parse `YYYY-MM` to the first day of that month.
#[must_use]
pub fn parse_month(s: &str) -> Option<crate::datetime::Date> {
    crate::datetime::Date::parse_from_str(&format!("{s}-01"), "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reading of small figures, which always fits.
    fn verdict(i: &Inputs) -> Verdict {
        super::verdict(i).expect("small figures fit")
    }

    /// The linked reading of small figures, which always fits.
    fn linked_verdict(i: &Inputs, peer_supply: Option<i64>) -> Verdict {
        super::linked_verdict(i, peer_supply).expect("small figures fit")
    }

    /// RCA-IN-6: figures that do not total give no reading; never a bound.
    #[test]
    fn figures_that_overflow_give_no_reading() {
        assert!(super::verdict(&i(i64::MAX, 1, None, None, None)).is_none());
        assert!(super::verdict(&i(0, 0, Some(i64::MAX), Some(1), None)).is_none());
        assert!(
            super::verdict(&i(1, 0, Some(i64::MIN), None, None)).is_none(),
            "supply - demand"
        );
    }

    fn i(od: i64, pd: i64, os: Option<i64>, pc: Option<i64>, pdl: Option<i64>) -> Inputs {
        Inputs {
            own_demand: od,
            partner_demand: pd,
            own_supply: os,
            partner_committed: pc,
            partner_reported: pdl.and(pc),
            partner_delivered: pdl,
            own_supply_undeclared: false,
        }
    }

    #[test]
    fn milli_fte_rounds_to_the_nearest_thousandth() {
        assert_eq!(
            milli_fte(3100, 31),
            1000,
            "100 % for a 31-day month is one FTE"
        );
        assert_eq!(milli_fte(1550, 31), 500);
        assert_eq!(
            milli_fte(1, 3),
            3,
            "1 percent-day over 3 days is 0.0033 FTE"
        );
        assert_eq!(milli_fte(0, 30), 0);
        assert_eq!(milli_fte(10, 0), 0);
    }

    #[test]
    fn a_pool_with_undeclared_availability_states_no_gap() {
        let v = verdict(&Inputs {
            own_demand: 2000,
            own_supply: Some(500),
            own_supply_undeclared: true,
            ..Inputs::default()
        });
        assert_eq!(
            (v.state, v.word, v.shape, v.supply, v.gap),
            (
                "supply_undeclared",
                "availability not declared",
                "question mark",
                None,
                None
            )
        );
        // With nothing asked there is nothing to judge.
        let v = verdict(&Inputs {
            own_supply_undeclared: true,
            ..Inputs::default()
        });
        assert_eq!(v.state, "nothing_recorded");
    }

    #[test]
    fn a_pool_with_no_supplier_is_no_supply_recorded_not_zero_capacity() {
        let v = verdict(&i(2000, 0, None, None, None));
        assert_eq!(
            (v.state, v.word, v.shape, v.colour),
            ("no_supply_recorded", "no supply recorded", "dash", "grey")
        );
        assert_eq!((v.supply, v.gap), (None, None), "no zero is invented");
        // A recorded supply of zero is a real answer: a shortfall.
        let z = verdict(&i(2000, 0, Some(0), None, None));
        assert_eq!((z.state, z.gap), ("shortfall", Some(-2000)));
    }

    #[test]
    fn the_lines_between_shortfall_tight_and_enough_are_pinned() {
        // Demand 1000: 999 is short, 1000 is tight (not short), 1099 is tight, 1100 is enough.
        assert_eq!(
            verdict(&i(1000, 0, Some(999), None, None)).state,
            "shortfall"
        );
        assert_eq!(verdict(&i(1000, 0, Some(1000), None, None)).state, "tight");
        assert_eq!(verdict(&i(1000, 0, Some(1099), None, None)).state, "tight");
        assert_eq!(verdict(&i(1000, 0, Some(1100), None, None)).state, "enough");
        assert_eq!(verdict(&i(1000, 0, Some(5000), None, None)).state, "enough");
    }

    #[test]
    fn every_state_has_a_word_and_a_shape_as_well_as_a_colour() {
        let all = [
            verdict(&i(1000, 0, Some(0), None, None)),
            verdict(&i(1000, 0, Some(1000), None, None)),
            verdict(&i(1000, 0, Some(2000), None, None)),
            verdict(&i(1000, 0, None, None, None)),
            verdict(&i(0, 0, Some(500), None, None)),
            verdict(&i(0, 0, None, None, None)),
            linked_verdict(&i(1000, 0, Some(9000), None, None), None),
        ];
        let shapes: std::collections::BTreeSet<_> = all.iter().map(|v| v.shape).collect();
        let words: std::collections::BTreeSet<_> = all.iter().map(|v| v.word).collect();
        assert_eq!(shapes.len(), all.len(), "no two states share a shape");
        assert_eq!(words.len(), all.len());
    }

    #[test]
    fn partner_supply_adds_to_own_and_partner_demand_to_demand() {
        let v = verdict(&i(1000, 500, Some(800), Some(700), Some(400)));
        assert_eq!((v.demand, v.supply, v.gap), (1500, Some(1500), Some(0)));
        assert_eq!(v.state, "tight");
        assert!(v.partner_delivery_short, "400 delivered of 700 committed");
        assert!(!verdict(&i(1000, 0, Some(1000), Some(700), Some(700))).partner_delivery_short);
        assert!(
            !verdict(&i(1000, 0, Some(1000), Some(700), None)).partner_delivery_short,
            "not recorded is not short"
        );
        // AU-178: 500 of 500 delivered by one partner, and 200 of another that has not reported.
        let mut some = i(1000, 0, Some(1000), Some(700), Some(500));
        some.partner_reported = Some(500);
        assert!(!verdict(&some).partner_delivery_short);
        some.partner_delivered = Some(499);
        assert!(verdict(&some).partner_delivery_short);
        // Partner supply alone is supply.
        assert_eq!(verdict(&i(500, 0, None, Some(600), None)).state, "enough");
    }

    #[test]
    fn a_linked_pool_counts_the_peer_supply_alone_and_unknown_is_not_zero() {
        // 1.0 FTE entered here and 0.8 committed by a partner are not added to the peer's 1.5.
        let cell = i(1000, 500, Some(1000), Some(800), None);
        let v = linked_verdict(&cell, Some(1500));
        assert_eq!(
            (v.demand, v.supply, v.gap, v.state),
            (1500, Some(1500), Some(0), "tight")
        );
        let u = linked_verdict(&cell, None);
        assert_eq!(
            (u.state, u.word, u.supply, u.gap),
            ("supply_unknown", "supply unknown", None, None)
        );
        assert_eq!(u.demand, 1500, "demand stays this service's");
        assert_eq!(
            linked_verdict(&i(1000, 0, None, None, None), Some(0)).state,
            "shortfall",
            "a real zero from the peer is a figure"
        );
    }

    #[test]
    fn months_are_whole_months() {
        let m = parse_month("2026-10").unwrap();
        assert_eq!(add_months(m, 1).to_string(), "2026-11-01");
        assert_eq!(
            add_months(parse_month("2026-12").unwrap(), 1).to_string(),
            "2027-01-01"
        );
        assert!(parse_month("2026-13").is_none());
        assert!(parse_month("soon").is_none());
    }

    #[test]
    fn a_linked_pool_with_no_reading_is_grey_whatever_the_demand() {
        let v = linked_verdict(&i(1000, 0, Some(9000), None, None), None);
        assert_eq!((v.state, v.colour), ("supply_unknown", "grey"));
        // No demand: the unlinked verdict would say "none"; an unknown reading is still grey.
        let v = linked_verdict(&i(0, 0, None, None, None), None);
        assert_eq!((v.state, v.colour), ("supply_unknown", "grey"));
    }
}
