//! Pure rules for **economic viability**: net present value, payback and a verdict over a plan's dated cash flows. DB-free.
//!
//! A flow is a signed amount in minor units in one period (period 0 is now): negative is money out (an investment, such as the
//! cost of training people), positive is money in or avoided. The rate is per period, in basis points, and is **echoed in the
//! result**, because an NPV whose rate cannot be seen cannot be reviewed.
//!
//! The recurring rule of this crate holds: **no benefit recorded is `Unmeasured`, never `NotViable`.** A plan that has not yet
//! estimated its benefits has not failed. Flows are one currency; the caller withholds a mixed set before it gets here.

use serde::{Deserialize, Serialize};

/// Basis points in 100 percent.
const BP: i128 = 10_000;

/// The most periods a series may span, so a typo cannot ask for ten thousand years.
pub const MAX_PERIODS: u32 = 600;

/// One cash flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flow {
    /// The period it falls in; 0 is now.
    pub period: u32,
    /// Minor units; negative is out, positive is in.
    pub amount_minor: i64,
}

/// A point in time between whole periods: `periods` whole periods and `fraction_bp` of the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payback {
    /// Whole periods after the last outflow's period.
    pub periods: u32,
    /// Basis points of the next period, 0 to 9999.
    pub fraction_bp: u32,
}

/// What the figures say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// NPV above zero, and paid back inside the limit where there is one.
    Viable,
    /// NPV above zero but paid back later than the limit.
    TooSlow,
    /// NPV exactly zero.
    BreakEven,
    /// NPV below zero.
    NotViable,
    /// No investment or no benefit is recorded: nothing to judge.
    Unmeasured,
}

/// Why a figure is absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Absent {
    /// No flow is an outflow, so there is no investment to recover.
    NoInvestment,
    /// No flow is an inflow, so nothing is recorded to recover it with.
    NoBenefit,
    /// The series is longer than [`MAX_PERIODS`] or the arithmetic overflowed.
    OutOfRange,
}

/// The result, with its inputs echoed so the arithmetic is checkable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viability {
    /// The discount rate used, basis points per period.
    pub rate_bp: u32,
    /// Net present value, or `None` with `absent`.
    pub npv_minor: Option<i64>,
    /// Total outflows (positive number).
    pub investment_minor: i64,
    /// Total inflows.
    pub benefit_minor: i64,
    /// When the undiscounted running total first reaches zero.
    pub payback: Option<Payback>,
    /// When the discounted running total first reaches zero.
    pub discounted_payback: Option<Payback>,
    /// The verdict.
    pub verdict: Verdict,
    /// Why the figures are absent, if they are.
    pub absent: Option<Absent>,
}

/// Present value of `amount` after `period` periods at `rate_bp`, half away from zero at each step.
fn present_value(amount: i64, period: u32, rate_bp: u32) -> Option<i128> {
    let mut value = i128::from(amount);
    let divisor = BP + i128::from(rate_bp);
    for _ in 0..period {
        let scaled = value.checked_mul(BP)?;
        let half = divisor / 2;
        value = if scaled >= 0 {
            (scaled + half) / divisor
        } else {
            (scaled - half) / divisor
        };
    }
    Some(value)
}

/// Where a running total, which was negative before `period`, first reaches zero: linear inside the period.
fn crossing(before: i128, flow: i128, period: u32, last_out: u32) -> Option<Payback> {
    // `before` < 0 and `before + flow` >= 0, so `flow` > 0.
    let need = -before;
    let fraction = need * BP / flow;
    // `period > last_out` (the caller checks), so this is at least zero; `None` would be a broken contract (RCA-P-9).
    let whole = period.checked_sub(last_out)?.checked_sub(1)?;
    // `need <= flow`, so the fraction is at most a whole period; a whole one is the next period, exactly.
    if fraction >= BP {
        return Some(Payback {
            periods: whole.checked_add(1)?,
            fraction_bp: 0,
        });
    }
    Some(Payback {
        periods: whole,
        fraction_bp: u32::try_from(fraction).ok()?,
    })
}

/// The first point the running total, summing flows per period (each discounted by `rate_bp`) in period order, reaches zero
/// at or after the last outflow's period. Recovery by `last_out` is zero periods and zero basis points; `None` when it never does.
fn payback_of(flows: &[Flow], rate_bp: u32, last_out: u32) -> Option<Payback> {
    let mut by_period: std::collections::BTreeMap<u32, i128> = std::collections::BTreeMap::new();
    for f in flows {
        let value = present_value(f.amount_minor, f.period, rate_bp)?;
        let entry = by_period.entry(f.period).or_insert(0);
        *entry = entry.checked_add(value)?;
    }
    let mut total: i128 = 0;
    for (period, value) in by_period {
        let before = total;
        total = total.checked_add(value)?;
        if period >= last_out && total >= 0 {
            if period == last_out {
                return Some(Payback {
                    periods: 0,
                    fraction_bp: 0,
                });
            }
            return crossing(before, value, period, last_out);
        }
    }
    None
}

/// Assess a series of flows at `rate_bp` per period; `max_payback_periods` is the longest payback the owner accepts, if any.
#[must_use]
pub fn assess(flows: &[Flow], rate_bp: u32, max_payback_periods: Option<u32>) -> Viability {
    let investment: i128 = flows
        .iter()
        .map(|f| -i128::from(f.amount_minor.min(0)))
        .sum();
    let benefit: i128 = flows
        .iter()
        .map(|f| i128::from(f.amount_minor.max(0)))
        .sum();
    let to_i64 = |n: i128| i64::try_from(n).ok();
    let absent_result = |absent: Absent, verdict: Verdict| Viability {
        rate_bp,
        npv_minor: None,
        investment_minor: to_i64(investment).unwrap_or(i64::MAX),
        benefit_minor: to_i64(benefit).unwrap_or(i64::MAX),
        payback: None,
        discounted_payback: None,
        verdict,
        absent: Some(absent),
    };
    if flows.iter().any(|f| f.period > MAX_PERIODS) {
        return absent_result(Absent::OutOfRange, Verdict::Unmeasured);
    }
    if investment == 0 {
        return absent_result(Absent::NoInvestment, Verdict::Unmeasured);
    }
    if benefit == 0 {
        return absent_result(Absent::NoBenefit, Verdict::Unmeasured);
    }
    let mut npv: i128 = 0;
    for f in flows {
        match present_value(f.amount_minor, f.period, rate_bp) {
            Some(v) => npv += v,
            None => return absent_result(Absent::OutOfRange, Verdict::Unmeasured),
        }
    }
    let Some(npv_minor) = to_i64(npv) else {
        return absent_result(Absent::OutOfRange, Verdict::Unmeasured);
    };
    let last_out = flows
        .iter()
        .filter(|f| f.amount_minor < 0)
        .map(|f| f.period)
        .max()
        .unwrap_or(0);
    let payback = payback_of(flows, 0, last_out);
    let discounted_payback = payback_of(flows, rate_bp, last_out);
    let within = |p: Option<Payback>| match (p, max_payback_periods) {
        (Some(p), Some(max)) => p.periods < max || (p.periods == max && p.fraction_bp == 0),
        (None, Some(_)) => false,
        (_, None) => true,
    };
    let verdict = match npv_minor {
        n if n < 0 => Verdict::NotViable,
        0 => Verdict::BreakEven,
        _ if within(payback) => Verdict::Viable,
        _ => Verdict::TooSlow,
    };
    Viability {
        rate_bp,
        npv_minor: Some(npv_minor),
        investment_minor: to_i64(investment).unwrap_or(i64::MAX),
        benefit_minor: to_i64(benefit).unwrap_or(i64::MAX),
        payback,
        discounted_payback,
        verdict,
        absent: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow(period: u32, amount_minor: i64) -> Flow {
        Flow {
            period,
            amount_minor,
        }
    }

    #[test]
    fn npv_discounts_each_period_and_the_rate_is_echoed() {
        // 1000 out now, 600 in after one period and 600 after two, at 10 percent a period.
        let v = assess(&[flow(0, -1000), flow(1, 600), flow(2, 600)], 1_000, None);
        assert_eq!(v.rate_bp, 1_000);
        // Each period divides by 1.1 and rounds: 600 becomes 545, then that becomes 495. 545 + 495 - 1000 = 40.
        assert_eq!(v.npv_minor, Some(40));
        assert_eq!(v.investment_minor, 1000);
        assert_eq!(v.benefit_minor, 1200);
        assert_eq!(v.verdict, Verdict::Viable);
    }

    #[test]
    fn payback_is_linear_inside_the_period_and_discounting_makes_it_later() {
        let v = assess(&[flow(0, -1000), flow(1, 600), flow(2, 600)], 1_000, None);
        // The undiscounted total reaches zero two thirds of the way into the second inflow period.
        assert_eq!(
            v.payback,
            Some(Payback {
                periods: 1,
                fraction_bp: 6_666
            })
        );
        let d = v.discounted_payback.unwrap();
        assert!(d.periods > 1 || d.fraction_bp > 6_666, "{d:?}");
    }

    #[test]
    fn no_benefit_recorded_is_unmeasured_never_not_viable() {
        let v = assess(&[flow(0, -5000)], 800, None);
        assert_eq!(v.verdict, Verdict::Unmeasured);
        assert_eq!(v.absent, Some(Absent::NoBenefit));
        assert_eq!(v.npv_minor, None);
    }

    #[test]
    fn no_investment_is_unmeasured_too() {
        let v = assess(&[flow(1, 500)], 800, None);
        assert_eq!(v.verdict, Verdict::Unmeasured);
        assert_eq!(v.absent, Some(Absent::NoInvestment));
    }

    #[test]
    fn a_benefit_smaller_than_the_investment_is_not_viable() {
        let v = assess(&[flow(0, -1000), flow(1, 400)], 0, None);
        assert_eq!(v.npv_minor, Some(-600));
        assert_eq!(v.verdict, Verdict::NotViable);
        assert_eq!(v.payback, None);
    }

    #[test]
    fn a_zero_net_is_break_even() {
        let v = assess(&[flow(0, -1000), flow(2, 1000)], 0, None);
        assert_eq!(v.verdict, Verdict::BreakEven);
    }

    #[test]
    fn a_positive_npv_that_pays_back_too_late_is_too_slow() {
        let flows = [flow(0, -1000), flow(5, 1500)];
        assert_eq!(assess(&flows, 0, None).verdict, Verdict::Viable);
        assert_eq!(assess(&flows, 0, Some(6)).verdict, Verdict::Viable);
        assert_eq!(assess(&flows, 0, Some(3)).verdict, Verdict::TooSlow);
    }

    #[test]
    fn a_series_past_the_limit_is_out_of_range_not_a_guess() {
        let v = assess(&[flow(0, -1), flow(MAX_PERIODS + 1, 5)], 100, None);
        assert_eq!(v.absent, Some(Absent::OutOfRange));
        assert_eq!(v.verdict, Verdict::Unmeasured);
    }

    #[test]
    fn present_value_rounds_half_away_from_zero_each_period() {
        // 100 / 1.1 = 90.909, rounds to 91; -100 / 1.1 = -90.909, rounds to -91.
        assert_eq!(present_value(100, 1, 1_000), Some(91));
        assert_eq!(present_value(-100, 1, 1_000), Some(-91));
        // Two periods, rounded each step: 91 / 1.1 = 82.727, so 83; and -83.
        assert_eq!(present_value(100, 2, 1_000), Some(83));
        assert_eq!(present_value(-100, 2, 1_000), Some(-83));
        assert_eq!(present_value(-100, 0, 1_000), Some(-100));
    }

    #[test]
    fn a_flow_at_the_period_limit_is_in_range() {
        let v = assess(&[flow(0, -1), flow(MAX_PERIODS, 5)], 0, None);
        // Undiscounted: 5 - 1 = 4.
        assert_eq!(v.absent, None);
        assert_eq!(v.npv_minor, Some(4));
    }

    #[test]
    fn a_zero_flow_is_not_an_outflow_for_payback() {
        // Payback after period 0: 100 needed of the 150 in period 1, 100 / 150 = 0.6666 periods.
        let v = assess(&[flow(0, -100), flow(1, 150), flow(3, 0)], 0, None);
        assert_eq!(
            v.payback,
            Some(Payback {
                periods: 0,
                fraction_bp: 6_666
            })
        );
    }

    #[test]
    fn a_last_outflow_period_that_nets_below_zero_is_not_payback() {
        // Period 0 nets -100 + 100 - 50 = -50; period 1 brings 100, so 50 / 100 = 0.5 periods after period 0.
        let flows = [flow(0, -100), flow(0, 100), flow(0, -50), flow(1, 100)];
        assert_eq!(
            assess(&flows, 0, None).payback,
            Some(Payback {
                periods: 0,
                fraction_bp: 5_000
            })
        );
    }

    #[test]
    fn a_payback_at_the_limit_is_within_only_with_no_fraction_left() {
        // Payback 1 + 400 / 600 = 1.6666 periods; NPV at 0 percent is 200.
        let late = [flow(0, -1000), flow(1, 600), flow(2, 600)];
        assert_eq!(assess(&late, 0, Some(1)).verdict, Verdict::TooSlow);
        assert_eq!(assess(&late, 0, Some(2)).verdict, Verdict::Viable);
        // Payback 1 + 1 / 20000 periods, under a basis point: { 1, 0 }, so a limit of 1 holds.
        let exact = [flow(0, -1), flow(2, 20_000)];
        let v = assess(&exact, 0, Some(1));
        assert_eq!(
            v.payback,
            Some(Payback {
                periods: 1,
                fraction_bp: 0
            })
        );
        assert_eq!(v.verdict, Verdict::Viable);
    }

    #[test]
    fn flows_in_any_order_give_the_same_answer() {
        let a = assess(&[flow(0, -1000), flow(1, 600), flow(2, 600)], 500, None);
        let b = assess(&[flow(2, 600), flow(0, -1000), flow(1, 600)], 500, None);
        assert_eq!(a, b);
    }

    /// A total that reaches zero exactly at a period's end is that many whole periods, not one short by a basis point.
    #[test]
    fn an_exact_payback_is_whole_periods() {
        let one = assess(&[flow(0, -100), flow(1, 100), flow(2, 100)], 0, Some(1));
        assert_eq!(
            one.payback,
            Some(Payback {
                periods: 1,
                fraction_bp: 0
            })
        );
        assert_eq!(one.verdict, Verdict::Viable);
        let two = assess(
            &[flow(0, -100), flow(1, 50), flow(2, 50), flow(3, 50)],
            0,
            None,
        );
        assert_eq!(
            two.payback,
            Some(Payback {
                periods: 2,
                fraction_bp: 0
            })
        );
    }

    #[test]
    fn recovery_by_the_last_outflow_period_is_zero_periods() {
        for flows in [
            vec![flow(0, -100), flow(0, 100)],
            vec![flow(0, -100), flow(0, 150)],
            vec![flow(0, -100), flow(1, 200), flow(2, -50), flow(3, 10)],
        ] {
            let v = assess(&flows, 0, Some(0));
            assert_eq!(
                v.payback,
                Some(Payback {
                    periods: 0,
                    fraction_bp: 0
                }),
                "{flows:?}"
            );
            if v.npv_minor.unwrap() > 0 {
                assert_eq!(v.verdict, Verdict::Viable, "{flows:?}");
            }
        }
    }

    #[test]
    fn a_later_outlay_that_erases_earlier_surplus_defers_payback_and_same_period_inflows_sum() {
        let deferred = assess(
            &[flow(0, -100), flow(1, 200), flow(2, -150), flow(3, 100)],
            0,
            None,
        );
        assert_eq!(
            deferred.payback,
            Some(Payback {
                periods: 0,
                fraction_bp: 5_000
            })
        );
        let a = assess(&[flow(0, -100), flow(1, 30), flow(1, 90)], 0, None);
        let b = assess(&[flow(0, -100), flow(1, 90), flow(1, 30)], 0, None);
        assert_eq!(a.payback, b.payback);
        assert_eq!(
            a.payback,
            Some(Payback {
                periods: 0,
                fraction_bp: 8_333
            })
        );
    }
}
