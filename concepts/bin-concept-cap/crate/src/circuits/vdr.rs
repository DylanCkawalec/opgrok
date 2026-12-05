//! `cap.vdr.reconcile` (control C1): at the VDR artifact's as-of, |computed FD % − printed %| < 0.05pp
//! per holder (display rounding at 1 dp, decision D5); then `SUPERSEDES` Update's carried values with
//! Cap's dated Q3 values. The FD at the VDR date is rolled back from the as-of table: rounds closed
//! and pool increases dated after the VDR date are removed (exercises and forfeits move shares inside
//! FD and do not change it). Those are the only event kinds in the fixture.

use super::{fd, Finding, Report, Verdict};
use crate::fixture::Fixture;
use crate::q::Q;

pub const ID: &str = "cap.vdr.reconcile";

pub fn reconcile(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    // The VDR control reads the reconciled ledger; if the ledger is still open, so is this check.
    let t = fd::compute(fx);
    let Some(fd_asof) = t.fd else {
        return Report::of(
            ID,
            vec![
                Finding::new("vdr", Verdict::Blocked, "fd_inputs_unreconciled")
                    .with("why", "resolve cap.ledger.reconcile (q7) first"),
            ],
        );
    };
    let vdr_date = fx.vdr_artifact.as_of.as_str();
    let mut fd_vdr = fd_asof;
    for r in fx.rounds.iter().filter(|r| {
        r.close_date.as_str() > vdr_date && r.close_date.as_str() <= fx.company.as_of.as_str()
    }) {
        fd_vdr -= r.shares.values().sum::<i128>();
    }
    let tol = match Q::parse(&fx.vdr_artifact.tolerance_pp) {
        Ok(t) => t,
        Err(e) => {
            return Report::of(
                ID,
                vec![Finding::new("vdr", Verdict::Blocked, "bad_tolerance").with("error", e)],
            )
        }
    };
    for (h, printed) in &fx.vdr_artifact.printed_pct {
        let shares: i128 = fx
            .rounds
            .iter()
            .filter(|r| r.close_date.as_str() <= vdr_date)
            .filter_map(|r| r.shares.get(h))
            .sum();
        let p = match Q::parse(printed) {
            Ok(p) => p,
            Err(e) => {
                f.push(Finding::new(h, Verdict::Blocked, "bad_number").with("error", e));
                continue;
            }
        };
        let computed = Q::pct(shares, fd_vdr);
        let delta = (computed - p).abs();
        let x = |v: Verdict, c: &str| {
            Finding::new(h, v, c)
                .with("computed", computed)
                .with("printed", printed)
                .with("deltaPp", delta)
                .with("fdAtVdr", fd_vdr)
        };
        if delta < tol {
            let q3 = t
                .rows
                .get(h)
                .map(|(_, pct)| pct.fixed(2))
                .unwrap_or_else(|| "Absence".into());
            f.push(x(Verdict::Pass, "RECONCILES").with(
                "supersedesWith",
                format!("{q3}% as of {}", fx.company.as_of),
            ));
        } else {
            f.push(x(Verdict::Contradiction, "CONTRADICTS"));
        }
    }
    Report::of(ID, f)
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
    fn c1_control_passes_with_the_brief_deltas() {
        let r = reconcile(&corrected());
        assert!(r.passes(), "{:?}", r.failing());
        let e: serde_json::Value = serde_json::from_str(crate::fixture::FERROW_Q3).unwrap();
        for (h, want) in e["expected"]["seed_close"]["vdrDeltaPp"]
            .as_object()
            .unwrap()
        {
            let x = r.findings.iter().find(|x| &x.subject == h).unwrap();
            assert_eq!(x.detail["deltaPp"], want.as_str().unwrap(), "{h}");
        }
        let d = |h: &str| {
            Q::parse(&r.findings.iter().find(|x| x.subject == h).unwrap().detail["deltaPp"])
                .unwrap()
                .fixed(4)
        };
        assert_eq!(
            (
                d("h.larkspur-seed-i"),
                d("h.cobalt-ridge-ii"),
                d("h.harbor-angels-2026")
            ),
            ("0.0041".into(), "0.0082".into(), "0.0344".into())
        );
        let c = r
            .findings
            .iter()
            .find(|x| x.subject == "h.cobalt-ridge-ii")
            .unwrap();
        assert_eq!(c.detail["supersedesWith"], "16.99% as of 2026-09-30");
    }

    #[test]
    fn mutated_printed_value_is_a_contradiction() {
        let mut fx = corrected();
        fx.vdr_artifact
            .printed_pct
            .insert("h.cobalt-ridge-ii".into(), "17.1".into());
        let r = reconcile(&fx);
        assert_eq!(r.failing().len(), 1);
        assert_eq!(r.failing()[0].code, "CONTRADICTS");
    }

    #[test]
    fn open_ledger_blocks_the_control() {
        assert_eq!(reconcile(&Fixture::ferrow()).verdict, Verdict::Blocked);
    }
}
