//! `cap.strike.vs_409a` and `cap.409a.freshness`.
//!
//! Strike: for each grant, strike ≥ FMV per common share of the 409A in effect on the grant date
//! (latest valuationDate ≤ grantDate). Below → `CONTRADICTS` → q7 (acknowledge for counsel; never "fixed").
//! Freshness: a printed reliance flag when the 409A in effect is ≥ 12 months old or a recorded material
//! event falls in (valuationDate, grantDate]. A flag, never a tax conclusion (ban VALUE_OPINION).

use super::{Finding, Report, Verdict};
use crate::civil::Date;
use crate::fixture::{Fixture, Valuation};
use crate::q::Q;

pub const STRIKE: &str = "cap.strike.vs_409a";
pub const FRESH: &str = "cap.409a.freshness";

/// The 409A in effect on `on`: latest valuationDate ≤ on (ISO dates compare as strings).
pub fn in_effect<'a>(fx: &'a Fixture, on: &str) -> Option<&'a Valuation> {
    fx.valuations
        .iter()
        .filter(|v| v.valuation_date.as_str() <= on)
        .max_by(|a, b| a.valuation_date.cmp(&b.valuation_date))
}

pub fn strike_vs_409a(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    for g in &fx.pool.grants {
        let Some(v) = in_effect(fx, &g.grant_date) else {
            f.push(
                Finding::new(&g.grant_id, Verdict::Gap, "valuation_409a_absent")
                    .with("grantDate", &g.grant_date),
            );
            continue;
        };
        let (strike, fmv) = match (Q::parse(&g.strike), Q::parse(&v.fmv_per_common)) {
            (Ok(s), Ok(m)) => (s, m),
            (a, b) => {
                f.push(
                    Finding::new(&g.grant_id, Verdict::Blocked, "bad_number")
                        .with("error", format!("{:?} {:?}", a.err(), b.err())),
                );
                continue;
            }
        };
        let base = |x: Finding| {
            x.with("strike", strike)
                .with("fmvPerCommon", fmv)
                .with("valuation", &v.valuation_id)
        };
        if strike < fmv {
            f.push(
                base(Finding::new(
                    &g.grant_id,
                    Verdict::Contradiction,
                    "strike_below_fmv",
                ))
                .with("delta", fmv - strike),
            );
        } else {
            f.push(base(Finding::new(
                &g.grant_id,
                Verdict::Pass,
                "strike_at_or_above_fmv",
            )));
        }
    }
    Report::of(STRIKE, f)
}

pub fn freshness(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    for g in &fx.pool.grants {
        let Some(v) = in_effect(fx, &g.grant_date) else {
            f.push(Finding::new(
                &g.grant_id,
                Verdict::Gap,
                "valuation_409a_absent",
            ));
            continue;
        };
        let months = match (Date::parse(&v.valuation_date), Date::parse(&g.grant_date)) {
            (Ok(a), Ok(b)) => a.months_to(&b),
            _ => {
                f.push(Finding::new(&g.grant_id, Verdict::Blocked, "bad_date"));
                continue;
            }
        };
        let events: Vec<&str> = fx
            .material_events
            .iter()
            .filter(|e| {
                v.valuation_date.as_str() < e.date.as_str()
                    && e.date.as_str() <= g.grant_date.as_str()
            })
            .map(|e| e.event.as_str())
            .collect();
        let mut x = if months >= 12 || !events.is_empty() {
            Finding::new(&g.grant_id, Verdict::Flag, "409a_reliance_flag")
        } else {
            Finding::new(&g.grant_id, Verdict::Pass, "409a_current")
        };
        x = x.with("valuation", &v.valuation_id).with("months", months);
        if !events.is_empty() {
            x = x.with("materialEventsSince", events.join(","));
        }
        f.push(x);
    }
    Report::of(FRESH, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p2_g4_strike_below_fmv_is_the_only_contradiction() {
        let r = strike_vs_409a(&Fixture::ferrow());
        let bad = r.failing();
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].subject, "g.4");
        assert_eq!(bad[0].detail["strike"], "7/25"); // 0.28
        assert_eq!(bad[0].detail["fmvPerCommon"], "31/100");
        assert_eq!(bad[0].detail["valuation"], "v.409a-2");
    }

    #[test]
    fn control_strike_at_fmv_passes() {
        let mut fx = Fixture::ferrow();
        fx.pool
            .grants
            .iter_mut()
            .find(|g| g.grant_id == "g.4")
            .unwrap()
            .strike = "0.31".into();
        assert!(strike_vs_409a(&fx).passes());
    }

    #[test]
    fn p3_g3_reliance_flag_only() {
        let r = freshness(&Fixture::ferrow());
        let flagged: Vec<_> = r
            .failing()
            .iter()
            .map(|x| (x.subject.clone(), x.verdict))
            .collect();
        assert_eq!(flagged, vec![("g.3".to_string(), Verdict::Flag)]);
        assert_eq!(r.verdict, Verdict::Flag);
        assert_eq!(
            r.findings
                .iter()
                .find(|x| x.subject == "g.3")
                .unwrap()
                .detail["materialEventsSince"],
            "seed-close"
        );
    }

    #[test]
    fn stale_by_age_flags_and_a_fresh_409a_clears_p3() {
        let mut fx = Fixture::ferrow();
        fx.valuations[0].valuation_date = "2025-01-15".into(); // >= 12 months before g.1/g.2
        let r = freshness(&fx);
        assert!(r.failing().iter().any(|x| x.subject == "g.1"));
        let mut fx = Fixture::ferrow();
        fx.material_events.clear();
        assert!(freshness(&fx).passes());
    }
}
