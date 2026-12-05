//! Monthly cadence: the same circuits bucket by month when the room period is `YYYY-MM`.

use opgrok_concept_update_kpi::derive::{self, Inputs};
use opgrok_concept_update_kpi::math;
use opgrok_concept_update_kpi::rows::Row;

fn ledger() -> Vec<Row> {
    let months = ["2026-05", "2026-06", "2026-07", "2026-08", "2026-09"];
    let mut rows = vec![Row::new("co", "cash.end", "2026-04", "USD", "1000000.00")];
    let mut cash = 100_000_000i64; // cents
    for (k, m) in months.iter().enumerate() {
        let (c, d) = (
            5_000_000 + k as i64 * 100_000,
            9_000_000 + k as i64 * 300_000,
        );
        cash += c - d;
        for (a, v) in [
            ("cash.collections", c),
            ("cash.disbursements", d),
            ("cash.end", cash),
            ("mrr", 4_000_000 + k as i64 * 200_000),
            ("revenue", 4_100_000 + k as i64 * 200_000),
        ] {
            rows.push(Row::new("co", a, m, "USD", &math::fmt_usd(v)));
        }
        rows.push(Row::new(
            "co",
            "headcount",
            m,
            "count",
            &(10 + k).to_string(),
        ));
        rows.push(Row::new(
            "co",
            "customers",
            m,
            "count",
            &(30 + k).to_string(),
        ));
    }
    rows
}

fn run(current: &str, prior: &[Row]) -> derive::Derived {
    derive::derive(&Inputs {
        subject: "co",
        current,
        ledger: &ledger(),
        draft: &[],
        prior,
        vdr: &[],
    })
    .unwrap()
}

#[test]
fn monthly_buckets_are_months() {
    let d = run("2026-09", &[]);
    let v = |a: &str, p: &str| d.get(a, p).map(|r| r.value.clone());
    // T3M burn for September = mean of July, August, September net burn
    let nb = |k: i64| (9_000_000 + k * 300_000) - (5_000_000 + k * 100_000);
    let t3m = math::mean(&[nb(2), nb(3), nb(4)]).unwrap();
    assert_eq!(v("burn.t3m", "2026-09"), Some(math::fmt_usd(t3m)));
    assert_eq!(
        v("burn.total", "2026-09"),
        None,
        "burn.total is a quarter row only"
    );
    assert_eq!(v("mrr.end", "2026-09"), Some(math::fmt_usd(4_800_000)));
    assert_eq!(v("arr.end", "2026-09"), Some(math::fmt_usd(57_600_000)));
    assert_eq!(
        v("revenue.total", "2026-09"),
        Some(math::fmt_usd(4_900_000))
    );
    assert_eq!(v("rollforward.status", "2026-09"), Some("ties".into()));
    assert!(v("growth.mrr_mom", "2026-09").is_some());
    assert!(
        d.rows.iter().all(|r| !r.period.contains("-Q")),
        "no quarter bucket in a monthly room"
    );
    assert!(v("runway.months", "2026-09").is_some());
    // the first two months have no complete trailing window: no T3M, no runway
    assert_eq!(v("burn.t3m", "2026-06"), None);
}

#[test]
fn monthly_prior_reconciles_month_over_month() {
    let prior = vec![
        Row::new("co", "sealed.mrr", "2026-08", "USD", "46000.00"),
        Row::new("co", "sealed.growth", "2026-08", "pct", "0.0"),
    ];
    let d = run("2026-09", &prior);
    assert_eq!(
        d.get("check.prior.mrr", "2026-08")
            .map(|r| r.value.as_str()),
        Some("match")
    );
    // growth under monthly cadence compares against growth.mrr_mom, not qoq
    assert_eq!(
        d.get("check.prior.growth", "2026-08")
            .map(|r| r.value.as_str()),
        Some("mismatch")
    );
}

#[test]
fn calendar_helpers() {
    assert_eq!(derive::period_token("2026-Q3"), "q3");
    assert_eq!(derive::period_token("2026-09"), "m09");
    assert_eq!(derive::prev_period("2026-01").as_deref(), Some("2025-12"));
    assert_eq!(derive::prev_period("2026-Q1").as_deref(), Some("2025-Q4"));
    assert_eq!(
        derive::burn_window("2026-02").unwrap(),
        vec!["2025-12", "2026-01", "2026-02"]
    );
    assert_eq!(
        derive::period_of_date("2026-03-31", "2026-09").as_deref(),
        Some("2026-03")
    );
    assert_eq!(
        derive::period_of_date("2026-03-31", "2026-Q3").as_deref(),
        Some("2026-Q1")
    );
    assert_eq!(derive::period_of_date("2026-03-15", "2026-09"), None);
    assert!(derive::derive(&Inputs {
        subject: "co",
        current: "2026-H2",
        ledger: &[],
        draft: &[],
        prior: &[],
        vdr: &[]
    })
    .is_err());
}
