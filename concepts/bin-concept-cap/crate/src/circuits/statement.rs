//! `cap.statement.diff`: compare each uploaded statement (spreadsheet, deck) with `cap.fd.compute`.
//! A different FD or % is a printed `CONTRADICTS`; when the statement's FD equals FD + an unlocked
//! post-money SAFE's naive as-converted shares (FD · own / (1 − own), floor or ceil) it is also
//! `CONVERT_SILENT`. The sheet is never written into FD (ban TYPE_FD).

use super::{fd, Finding, Report, Verdict};
use crate::fixture::Fixture;
use crate::q::Q;

pub const ID: &str = "cap.statement.diff";

pub fn diff(fx: &Fixture) -> Report {
    let t = fd::compute(fx);
    let Some(fdv) = t.fd else {
        return Report::of(
            ID,
            vec![Finding::new(
                "statements",
                Verdict::Blocked,
                "fd_inputs_unreconciled",
            )],
        );
    };
    let mut f = Vec::new();
    for s in &fx.statements {
        if s.reported_fd == fdv {
            f.push(Finding::new(&s.statement_id, Verdict::Pass, "fd_matches").with("fd", fdv));
        } else {
            let mut x = Finding::new(&s.statement_id, Verdict::Contradiction, "CONTRADICTS")
                .with("reported", s.reported_fd)
                .with("ledger", fdv)
                .with("delta", s.reported_fd - fdv);
            for i in fx
                .instruments
                .iter()
                .filter(|i| i.converted_at.is_none() && i.kind == "post-money SAFE")
            {
                let Some(cap) = i.valuation_cap else { continue };
                let own = Q::new(i.purchase_amount, cap);
                let naive = Q::int(fdv) * own / (Q::ONE - own);
                let extra = s.reported_fd - fdv;
                if extra == naive.floor() || extra == naive.ceil() {
                    x = x
                        .with("ban", "CONVERT_SILENT")
                        .with("silentlyConverted", &i.instrument_id)
                        .with("asConvertedShares", extra);
                }
            }
            f.push(x);
        }
        for (h, rep) in &s.reported_pct {
            let Some((_, pct)) = t.rows.get(h) else {
                continue;
            };
            let shown = pct.fixed(2);
            if &shown != rep {
                f.push(
                    Finding::new(
                        format!("{}:{h}", s.statement_id),
                        Verdict::Contradiction,
                        "CONTRADICTS",
                    )
                    .with("reported", format!("{rep}%"))
                    .with("computed", format!("{shown}%"))
                    .with("computedExact", pct),
                );
            }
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
    fn p6_sheet_silently_converts_the_bridge_safe() {
        let r = diff(&corrected());
        let fdx = r
            .findings
            .iter()
            .find(|x| x.subject == "st.cap-table-v7")
            .unwrap();
        assert_eq!(fdx.verdict, Verdict::Contradiction);
        assert_eq!(fdx.detail["reported"], "18264367");
        assert_eq!(fdx.detail["ban"], "CONVERT_SILENT");
        assert_eq!(fdx.detail["asConvertedShares"], "608812");
        assert_eq!(fdx.detail["silentlyConverted"], "i.bridge-safe-cobalt");
        let c = r
            .findings
            .iter()
            .find(|x| x.subject == "st.cap-table-v7:h.cobalt-ridge-ii")
            .unwrap();
        assert_eq!(
            (c.detail["reported"].as_str(), c.detail["computed"].as_str()),
            ("19.76%", "16.99%")
        );
    }

    #[test]
    fn control_a_sheet_that_matches_passes() {
        let mut fx = corrected();
        fx.statements[0].reported_fd = 17_655_555;
        fx.statements[0]
            .reported_pct
            .insert("h.cobalt-ridge-ii".into(), "16.99".into());
        assert!(diff(&fx).passes());
    }
}
