//! `cap.pref.stack`: unconverted notes (debt) rank first; preferred classes and SAFE Cash-Out amounts
//! rank together (pari passu unless the charter says otherwise); common last. Amount = shares ×
//! original issue price × multiple, the SAFE purchase amount, or note principal + interest to as-of.
//! A row without its extract prints Needs evidence. Payouts are app #32 Waterfall's (decision D1).

use super::{convert, Finding, Report, Verdict};
use crate::fixture::Fixture;
use crate::q::Q;

pub const ID: &str = "cap.pref.stack";

pub fn stack(fx: &Fixture) -> Report {
    let mut f = Vec::new();
    let mut total = Q::ZERO;
    for n in fx
        .instruments
        .iter()
        .filter(|i| i.converted_at.is_none() && i.kind == "convertible note")
    {
        match convert::note_amount(n, &fx.company.as_of) {
            Ok((_, amt)) => {
                total = total + amt;
                f.push(
                    Finding::new(&n.instrument_id, Verdict::Pass, "rank_1_debt")
                        .with("amount", amt)
                        .with("usd", amt.fixed(2))
                        .with("basis", "principal + accrued interest per note extract"),
                );
            }
            Err(e) => f.push(
                Finding::new(
                    &n.instrument_id,
                    Verdict::NeedsEvidence,
                    "note_terms_absent",
                )
                .with("error", e),
            ),
        }
    }
    for c in fx.classes.iter().filter(|c| c.liq_pref_multiple.is_some()) {
        let shares = fx.ledger.totals.get(&c.class_id).copied().unwrap_or(0);
        let amt = match (
            c.original_issue_price.as_deref().map(Q::parse),
            c.liq_pref_multiple.as_deref().map(Q::parse),
        ) {
            (Some(Ok(p)), Some(Ok(m))) => Q::int(shares) * p * m,
            _ => {
                f.push(Finding::new(
                    format!("class:{}", c.class_id),
                    Verdict::NeedsEvidence,
                    "preference_terms_absent",
                ));
                continue;
            }
        };
        total = total + amt;
        let (v, code) = if c.evidence.is_some() {
            (Verdict::Pass, "rank_2_preferred")
        } else {
            (Verdict::NeedsEvidence, "preference_page_missing")
        };
        f.push(
            Finding::new(format!("class:{}", c.class_id), v, code)
                .with("amount", amt)
                .with("usd", amt.fixed(2))
                .with("seniority", c.seniority)
                .with(
                    "participation",
                    c.participation.as_deref().unwrap_or("Absence"),
                ),
        );
    }
    for s in fx
        .instruments
        .iter()
        .filter(|i| i.converted_at.is_none() && i.kind.ends_with("SAFE"))
    {
        let amt = Q::int(s.purchase_amount);
        total = total + amt;
        f.push(
            Finding::new(&s.instrument_id, Verdict::Pass, "rank_2_safe_cash_out")
                .with("amount", amt)
                .with("usd", amt.fixed(2))
                .with(
                    "basis",
                    "Cash-Out Amount, on par with Preferred (YC post-money SAFE s.1(d))",
                ),
        );
    }
    f.push(
        Finding::new(
            format!("company:{}", fx.company.issuer_id),
            Verdict::Pass,
            "stack_total",
        )
        .with("total", total)
        .with("usd", total.fixed(2))
        .with("asOf", &fx.company.as_of),
    );
    Report::of(ID, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p5_seed1_row_needs_evidence_and_total_matches() {
        let r = stack(&Fixture::ferrow());
        assert_eq!(r.verdict, Verdict::NeedsEvidence);
        let bad = r.failing();
        assert_eq!(bad.len(), 1);
        assert_eq!(
            (bad[0].subject.as_str(), bad[0].code.as_str()),
            ("class:seed1", "preference_page_missing")
        );
        assert_eq!(bad[0].detail["amount"], "15199992/19");
        assert_eq!(bad[0].detail["usd"], "799999.58");
        let t = r.findings.iter().find(|x| x.code == "stack_total").unwrap();
        assert_eq!(t.detail["total"], "11169738416/1387");
        assert_eq!(t.detail["usd"], "8053163.96");
        let note = r
            .findings
            .iter()
            .find(|x| x.subject == "i.note-harbor")
            .unwrap();
        assert_eq!(note.detail["usd"], "253164.38");
    }

    #[test]
    fn control_uploaded_page_clears_p5() {
        let mut fx = Fixture::ferrow();
        fx.classes
            .iter_mut()
            .find(|c| c.class_id == "seed1")
            .unwrap()
            .evidence = Some("ev.charter".into());
        assert!(stack(&fx).passes());
    }
}
