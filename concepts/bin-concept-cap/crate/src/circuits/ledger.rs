//! `cap.ledger.reconcile`: for each class, Σ holder rows = ledger total; each row = the share count
//! on its signed instrument. A mismatch is a `CONTRADICTS{reported, ledger, delta}` that spawns q7.

use super::{Finding, Report, Verdict};
use crate::fixture::Fixture;
use std::collections::BTreeMap;

pub const ID: &str = "cap.ledger.reconcile";

pub fn reconcile(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    let mut sums: BTreeMap<&str, i128> = BTreeMap::new();
    for r in &fx.ledger.rows {
        *sums.entry(r.class_id.as_str()).or_default() += r.shares;
    }
    for (class, sum) in &sums {
        match fx.ledger.totals.get(*class) {
            None => f.push(
                Finding::new(
                    format!("class:{class}"),
                    Verdict::Gap,
                    "ledger_total_missing",
                )
                .with("rowSum", sum),
            ),
            Some(total) if total == sum => f.push(
                Finding::new(format!("class:{class}"), Verdict::Pass, "rows_sum_to_total")
                    .with("total", total),
            ),
            Some(total) => f.push(
                Finding::new(
                    format!("class:{class}"),
                    Verdict::Contradiction,
                    "rows_differ_from_total",
                )
                .with("reported", sum)
                .with("ledger", total)
                .with("delta", total - sum),
            ),
        }
    }
    for (class, total) in &fx.ledger.totals {
        if !sums.contains_key(class.as_str()) {
            f.push(
                Finding::new(
                    format!("class:{class}"),
                    Verdict::Gap,
                    "ledger_rows_missing",
                )
                .with("ledger", total),
            );
        }
    }
    for r in &fx.ledger.rows {
        let Some(eid) = &r.evidence else {
            f.push(Finding::new(
                &r.holding_id,
                Verdict::Gap,
                "row_without_evidence",
            ));
            continue;
        };
        // Only documents that state a share count for this holder are compared row by row.
        if let Some(ev) = fx
            .evidence
            .iter()
            .find(|e| &e.evidence_id == eid && e.holder_id.as_deref() == Some(&r.holder_id))
        {
            if let Some(doc) = ev.shares {
                if doc != r.shares {
                    f.push(
                        Finding::new(
                            &r.holding_id,
                            Verdict::Contradiction,
                            "row_differs_from_document",
                        )
                        .with("reported", r.shares)
                        .with("document", doc)
                        .with("evidence", eid)
                        .with("delta", doc - r.shares),
                    );
                } else {
                    f.push(
                        Finding::new(&r.holding_id, Verdict::Pass, "row_matches_document")
                            .with("evidence", eid),
                    );
                }
            }
        }
    }
    Report::of(ID, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_planted_exercise_typo_is_a_contradiction() {
        let r = reconcile(&Fixture::ferrow());
        assert_eq!(r.verdict, Verdict::Contradiction);
        let bad = r.failing();
        assert_eq!(bad.len(), 2, "{bad:?}");
        let class = bad.iter().find(|x| x.subject == "class:common").unwrap();
        assert_eq!(class.detail["reported"], "8050000");
        assert_eq!(class.detail["ledger"], "8060000");
        assert_eq!(class.detail["delta"], "10000");
        let row = bad.iter().find(|x| x.subject == "hd.emp-2.common").unwrap();
        assert_eq!(
            (
                row.detail["reported"].as_str(),
                row.detail["document"].as_str()
            ),
            ("50000", "60000")
        );
    }

    #[test]
    fn control_superseded_row_passes() {
        // q7: the owner lets the exercise notice supersede the typo row, then re-pins the export.
        let mut fx = Fixture::ferrow();
        fx.ledger
            .rows
            .iter_mut()
            .find(|r| r.holding_id == "hd.emp-2.common")
            .unwrap()
            .shares = 60_000;
        let r = reconcile(&fx);
        assert!(r.passes(), "{:?}", r.failing());
        assert_eq!(
            r.findings
                .iter()
                .filter(|x| x.code == "rows_sum_to_total")
                .count(),
            3
        );
    }
}
