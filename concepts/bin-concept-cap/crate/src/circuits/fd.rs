//! `cap.fd.compute`: FD = issued + outstanding options + reserved-unissued pool (+ modeled conversions
//! only under a locked scenario). The only writer of `holding.ownershipFd` (ban `TYPE_FD`); it always
//! prints `fdBasis` and `asOf`. It refuses to compute on an unreconciled ledger or a broken pool.

use super::{ledger, pool, Finding, Report, Verdict};
use crate::fixture::Fixture;
use crate::q::Q;
use std::collections::BTreeMap;

pub const ID: &str = "cap.fd.compute";
pub const FD_BASIS: &str = "issued capital stock + outstanding options + unissued pool (reserved - outstanding - exercised); SAFEs and notes unconverted (decision D5)";

#[derive(Clone, Debug)]
pub struct FdTable {
    pub as_of: String,
    pub fd: Option<i128>,
    /// holderId -> (shares, exact FD %)
    pub rows: BTreeMap<String, (i128, Q)>,
    pub report: Report,
}

pub fn compute(fx: &Fixture) -> FdTable {
    let led = ledger::reconcile(fx);
    let pl = pool::balance(fx);
    let as_of = fx.company.as_of.clone();
    if !led.passes() || !pl.passes() {
        let mut f = Finding::new(
            format!("company:{}", fx.company.issuer_id),
            Verdict::Blocked,
            "fd_inputs_unreconciled",
        );
        if !led.passes() {
            f = f.with("ledger", "cap.ledger.reconcile has open findings (q7)");
        }
        if !pl.passes() {
            f = f.with("pool", "cap.pool.balance has open findings");
        }
        return FdTable {
            as_of,
            fd: None,
            rows: BTreeMap::new(),
            report: Report::of(ID, vec![f]),
        };
    }
    let s = pool::state(fx);
    let issued: i128 = fx.ledger.totals.values().sum();
    let fd = issued + s.outstanding + s.available;
    let mut rows: BTreeMap<String, (i128, Q)> = BTreeMap::new();
    for r in &fx.ledger.rows {
        rows.entry(r.holder_id.clone()).or_insert((0, Q::ZERO)).0 += r.shares;
    }
    for v in rows.values_mut() {
        v.1 = Q::pct(v.0, fd);
    }
    let mut f = vec![Finding::new(
        format!("company:{}", fx.company.issuer_id),
        Verdict::Pass,
        "fd_identity",
    )
    .with("issued", issued)
    .with("outstanding", s.outstanding)
    .with("available", s.available)
    .with("fd", fd)
    .with("fdBasis", FD_BASIS)
    .with("asOf", &as_of)];
    for (h, (sh, p)) in &rows {
        f.push(
            Finding::new(h, Verdict::Pass, "ownershipFd")
                .with("shares", sh)
                .with("ownershipFd", p)
                .with("display", format!("{}%", p.fixed(2))),
        );
    }
    FdTable {
        as_of,
        fd: Some(fd),
        rows,
        report: Report::of(ID, f),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corrected() -> Fixture {
        let mut fx = Fixture::ferrow();
        fx.ledger
            .rows
            .iter_mut()
            .find(|r| r.holding_id == "hd.emp-2.common")
            .unwrap()
            .shares = 60_000;
        fx
    }

    #[test]
    fn p1_blocks_fd_until_the_ledger_reconciles() {
        let t = compute(&Fixture::ferrow());
        assert_eq!(t.fd, None);
        assert_eq!(t.report.verdict, Verdict::Blocked);
    }

    #[test]
    fn control_fd_is_17_655_555_with_exact_percentages() {
        let t = compute(&corrected());
        assert!(t.report.passes());
        assert_eq!(t.fd, Some(17_655_555));
        let exp: serde_json::Value = serde_json::from_str(crate::fixture::FERROW_Q3).unwrap();
        for (h, want) in exp["expected"]["q3"]["fdPct"].as_object().unwrap() {
            assert_eq!(
                t.rows[h].1,
                Q::parse(want.as_str().unwrap()).unwrap(),
                "{h}"
            );
        }
        assert_eq!(t.rows["h.cobalt-ridge-ii"].1.fixed(2), "16.99");
        assert_eq!(t.rows["h.larkspur-seed-i"].1.fixed(2), "8.50");
        assert_eq!(t.rows["h.harbor-angels-2026"].1.fixed(2), "2.27");
    }
}
