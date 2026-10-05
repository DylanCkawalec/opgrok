//! `cap.pool.balance`: reserved = outstanding + exercised + available; each exercise ≤ vested on its
//! date; each forfeit ≤ unvested on its date. A break is `pool_identity_broken` (→ q7).

use super::{Finding, Report, Verdict};
use crate::civil::Date;
use crate::fixture::{Fixture, Grant};

pub const ID: &str = "cap.pool.balance";

/// Computed pool state from the grant rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolState {
    pub reserved: i128,
    pub granted: i128,
    pub forfeited: i128,
    pub exercised: i128,
    pub outstanding: i128,
    pub available: i128,
}

pub fn state(fx: &Fixture) -> PoolState {
    let granted: i128 = fx.pool.grants.iter().map(|g| g.shares).sum();
    let forfeited: i128 = fx.pool.forfeits.iter().map(|m| m.shares).sum();
    let exercised: i128 = fx.pool.exercises.iter().map(|m| m.shares).sum();
    let outstanding = granted - forfeited - exercised;
    PoolState {
        reserved: fx.pool.reserved,
        granted,
        forfeited,
        exercised,
        outstanding,
        available: fx.pool.reserved - outstanding - exercised,
    }
}

/// Vested shares of `g` on `on`: nothing before the cliff, then monthly straight-line over vestMonths.
pub fn vested(g: &Grant, on: &Date) -> Result<i128, String> {
    let start = Date::parse(&g.vest_start)?;
    let m = start.months_to(on);
    if m < g.cliff_months || g.vest_months <= 0 {
        return Ok(0);
    }
    Ok((g.shares * m.min(g.vest_months) as i128) / g.vest_months as i128)
}

pub fn balance(fx: &Fixture) -> Report {
    let s = state(fx);
    let st = &fx.pool.stated;
    let mut f = Vec::new();
    let id = format!("pool:{}", fx.pool.pool_id);
    if s.available < 0 {
        f.push(
            Finding::new(&id, Verdict::Contradiction, "pool_overgranted")
                .with("reserved", s.reserved)
                .with("outstanding", s.outstanding)
                .with("exercised", s.exercised),
        );
    }
    let identity = st.outstanding + st.exercised + st.available;
    if identity != s.reserved {
        f.push(
            Finding::new(&id, Verdict::Contradiction, "pool_identity_broken")
                .with("reserved", s.reserved)
                .with("stated_sum", identity)
                .with("delta", s.reserved - identity),
        );
    }
    for (k, stated, computed) in [
        ("outstanding", st.outstanding, s.outstanding),
        ("exercised", st.exercised, s.exercised),
        ("available", st.available, s.available),
    ] {
        if stated != computed {
            f.push(
                Finding::new(&id, Verdict::Contradiction, format!("pool_{k}_differs"))
                    .with("reported", stated)
                    .with("computed", computed)
                    .with("delta", computed - stated),
            );
        }
    }
    for (moves, is_exercise) in [(&fx.pool.exercises, true), (&fx.pool.forfeits, false)] {
        for m in moves.iter() {
            let Some(g) = fx.grant(&m.grant_id) else {
                f.push(Finding::new(&m.grant_id, Verdict::Gap, "grant_missing"));
                continue;
            };
            let v = match Date::parse(&m.date).and_then(|d| vested(g, &d)) {
                Ok(v) => v,
                Err(e) => {
                    f.push(
                        Finding::new(&m.grant_id, Verdict::Blocked, "bad_date").with("error", e),
                    );
                    continue;
                }
            };
            let (limit, code) = if is_exercise {
                (v, "exercise_exceeds_vested")
            } else {
                (g.shares - v, "forfeit_exceeds_unvested")
            };
            let what = if is_exercise { "exercise" } else { "forfeit" };
            if m.shares > limit {
                f.push(
                    Finding::new(&m.grant_id, Verdict::Contradiction, code)
                        .with(what, m.shares)
                        .with("limit", limit)
                        .with("date", &m.date),
                );
            } else {
                f.push(
                    Finding::new(&m.grant_id, Verdict::Pass, format!("{what}_within_limit"))
                        .with(what, m.shares)
                        .with("limit", limit),
                );
            }
        }
    }
    if f.iter().all(|x| x.verdict == Verdict::Pass) {
        f.insert(
            0,
            Finding::new(&id, Verdict::Pass, "pool_identity_holds")
                .with("reserved", s.reserved)
                .with("outstanding", s.outstanding)
                .with("exercised", s.exercised)
                .with("available", s.available),
        );
    }
    Report::of(ID, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_ferrow_pool_identity_holds() {
        let fx = Fixture::ferrow();
        let s = state(&fx);
        assert_eq!(
            (s.reserved, s.outstanding, s.exercised, s.available),
            (2_600_000, 680_000, 60_000, 1_860_000)
        );
        let r = balance(&fx);
        assert!(r.passes(), "{:?}", r.failing());
        // g.2: 60,000 exercised = 60,000 vested at the 12-month cliff; g.1 forfeited 300,000 unvested.
        assert!(r
            .findings
            .iter()
            .any(|x| x.subject == "g.2"
                && x.detail.get("limit").map(String::as_str) == Some("60000")));
    }

    // Ferrow plants nothing in the pool (MODE2-CIRCUITS.md §3 "passing on purpose"); these mutations are the failing cases.
    #[test]
    fn mutated_exercise_beyond_vested_fails() {
        let mut fx = Fixture::ferrow();
        fx.pool.exercises[0].shares = 70_000;
        let r = balance(&fx);
        assert_eq!(r.verdict, Verdict::Contradiction);
        assert!(r
            .failing()
            .iter()
            .any(|x| x.code == "exercise_exceeds_vested"));
    }

    #[test]
    fn mutated_stated_available_breaks_identity() {
        let mut fx = Fixture::ferrow();
        fx.pool.stated.available = 1_850_000;
        let r = balance(&fx);
        let codes: Vec<_> = r.failing().iter().map(|x| x.code.clone()).collect();
        assert!(
            codes.contains(&"pool_identity_broken".to_string())
                && codes.contains(&"pool_available_differs".to_string()),
            "{codes:?}"
        );
    }
}
