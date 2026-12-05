//! Property tests for the Update KPI circuits (proptest, deterministic seed per run).

use opgrok_concept_update_kpi::derive::{self, Inputs};
use opgrok_concept_update_kpi::math::{self, Recon, Runway};
use opgrok_concept_update_kpi::rows::Row;
use opgrok_concept_update_kpi::scan;
use proptest::prelude::*;
use std::collections::BTreeMap;

const MONTHS: [&str; 7] = [
    "2025-12", "2026-01", "2026-02", "2026-03", "2026-04", "2026-05", "2026-06",
];

/// A consistent synthetic ledger: bank cash is exactly open + flows, so every residual is 0.
fn ledger(open: i64, flows: &[(i64, i64, i64)], mrr: &[i64]) -> Vec<Row> {
    let mut rows = vec![Row::new(
        "co",
        "cash.end",
        MONTHS[0],
        "USD",
        &math::fmt_usd(open),
    )];
    let mut cash = open;
    for (k, (c, d, f)) in flows.iter().enumerate() {
        let m = MONTHS[k + 1];
        cash += c - d + f;
        for (a, v) in [
            ("cash.collections", *c),
            ("cash.disbursements", *d),
            ("cash.financing", *f),
            ("cash.end", cash),
            ("mrr", mrr[k]),
            ("revenue", mrr[k]),
        ] {
            rows.push(Row::new("co", a, m, "USD", &math::fmt_usd(v)));
        }
        rows.push(Row::new("co", "headcount", m, "count", "10"));
        rows.push(Row::new("co", "customers", m, "count", "40"));
    }
    rows
}

fn run(rows: &[Row]) -> derive::Derived {
    derive::derive(&Inputs {
        subject: "co",
        current: "2026-Q2",
        ledger: rows,
        draft: &[],
        prior: &[],
        vdr: &[],
    })
    .unwrap()
}

fn flows_strategy() -> impl Strategy<Value = Vec<(i64, i64, i64)>> {
    prop::collection::vec(
        (
            0i64..50_000_000,
            0i64..80_000_000,
            prop_oneof![Just(0i64), 0i64..900_000_000],
        ),
        6,
    )
}

proptest! {
    #[test]
    fn runway_is_a_floor(cash in 1i64..10_000_000_000, burn in 1i64..1_000_000_000) {
        match math::runway(cash, burn) {
            Runway::Months(t) => {
                prop_assert!(t as i128 * burn as i128 <= cash as i128 * 10);
                prop_assert!((cash as i128 * 10) < (t as i128 + 1) * burn as i128);
            }
            Runway::DefaultAlive => prop_assert!(false, "positive burn is never DefaultAlive"),
        }
    }

    #[test]
    fn runway_monotone(cash in 1i64..5_000_000_000, extra in 0i64..1_000_000_000, burn in 1i64..500_000_000, more in 0i64..500_000_000) {
        let t = |c, b| match math::runway(c, b) { Runway::Months(t) => t, Runway::DefaultAlive => i64::MAX };
        prop_assert!(t(cash + extra, burn) >= t(cash, burn));
        prop_assert!(t(cash, burn + more) <= t(cash, burn));
    }

    #[test]
    fn non_positive_burn_is_typed(cash in -1_000_000i64..1_000_000_000, burn in -1_000_000_000i64..=0) {
        prop_assert_eq!(math::runway(cash, burn), Runway::DefaultAlive);
    }

    #[test]
    fn growth_sign_matches(prev in 1i64..1_000_000_000, cur in 0i64..1_000_000_000) {
        let g = math::growth_tenths(prev, cur).unwrap();
        if cur == prev { prop_assert_eq!(g, 0); }
        if cur > prev { prop_assert!(g >= 0); }
        if cur < prev { prop_assert!(g <= 0); }
    }

    #[test]
    fn reconcile_antisymmetric(a in -1_000_000_000i64..1_000_000_000, b in -1_000_000_000i64..1_000_000_000) {
        let (s1, d1) = math::reconcile(a, b, 0);
        let (s2, d2) = math::reconcile(b, a, 0);
        prop_assert_eq!(s1, s2);
        prop_assert_eq!(d1, -d2);
        prop_assert_eq!(s1 == Recon::Match, a == b);
        prop_assert_eq!(a + d1, b);
    }

    #[test]
    fn usd_roundtrip(c in -100_000_000_000i64..100_000_000_000) {
        prop_assert_eq!(math::parse_usd(&math::fmt_usd(c)).unwrap(), c);
    }

    #[test]
    fn consistent_ledger_ties(open in 0i64..2_000_000_000, flows in flows_strategy(), mrr in prop::collection::vec(1i64..50_000_000, 6)) {
        let d = run(&ledger(open, &flows, &mrr));
        for q in ["2026-Q1", "2026-Q2"] {
            prop_assert_eq!(&d.get("rollforward.status", q).unwrap().value, "ties");
            prop_assert_eq!(&d.get("rollforward.residual", q).unwrap().value, "0");
        }
        prop_assert!(d.envelopes.iter().all(|e| e.verify().is_ok()));
    }

    #[test]
    fn perturbed_bank_balance_shows_as_residual(open in 0i64..2_000_000_000, flows in flows_strategy(), mrr in prop::collection::vec(1i64..50_000_000, 6), delta in 1i64..10_000_000) {
        let mut rows = ledger(open, &flows, &mrr);
        // move the June bank balance: Q2 residual must be exactly that delta
        let r = rows.iter_mut().find(|r| r.attribute == "cash.end" && r.period == "2026-06").unwrap();
        let v = math::parse_usd(&r.value).unwrap() + delta;
        r.value = math::fmt_usd(v);
        let d = run(&rows);
        prop_assert_eq!(&d.get("rollforward.status", "2026-Q2").unwrap().value, "residual");
        prop_assert_eq!(math::parse_usd(&d.get("rollforward.residual", "2026-Q2").unwrap().value).unwrap(), delta);
        prop_assert_eq!(&d.get("rollforward.status", "2026-Q1").unwrap().value, "ties");
    }

    #[test]
    fn row_order_does_not_matter(open in 0i64..2_000_000_000, flows in flows_strategy(), mrr in prop::collection::vec(1i64..50_000_000, 6), seed in any::<u64>()) {
        let rows = ledger(open, &flows, &mrr);
        let mut shuffled = rows.clone();
        // deterministic Fisher-Yates from the seed
        let mut s = seed | 1;
        for i in (1..shuffled.len()).rev() {
            s ^= s << 13; s ^= s >> 7; s ^= s << 17;
            shuffled.swap(i, (s % (i as u64 + 1)) as usize);
        }
        let a = run(&rows);
        let b = run(&shuffled);
        prop_assert_eq!(a.csv().unwrap(), b.csv().unwrap());
        let ha: Vec<_> = a.envelopes.iter().map(|e| e.content_hash.clone()).collect();
        let hb: Vec<_> = b.envelopes.iter().map(|e| e.content_hash.clone()).collect();
        prop_assert_eq!(ha, hb);
    }

    #[test]
    fn helper_figures_without_a_citation_never_pass(n in 1u32..9_999_999, word in "[a-z]{3,8}") {
        let saved: BTreeMap<String, String> = [("n.kpi.q3.mrr".to_string(), "$163,400".to_string())].into();
        let s = format!("The {word} figure is {n} this quarter.");
        prop_assert!(!scan::scan_sentence(&s, &saved).pass);
        let quoted = format!("MRR reached $163,400 [n.kpi.q3.mrr] and {word} grew.");
        prop_assert!(scan::scan_sentence(&quoted, &saved).pass);
    }
}
