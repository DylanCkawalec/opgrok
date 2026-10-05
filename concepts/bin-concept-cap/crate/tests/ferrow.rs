//! The SYNTHETIC Ferrow fixture end to end: every plant caught, the control passes, output deterministic.

use opgrok_concept_cap::circuits::{run_all, Verdict};
use opgrok_concept_cap::fixture::Fixture;

fn verdicts(fx: &Fixture) -> Vec<(&'static str, Verdict)> {
    run_all(fx).iter().map(|r| (r.circuit, r.verdict)).collect()
}

#[test]
fn fixture_is_labelled_synthetic() {
    let fx = Fixture::ferrow();
    assert!(fx.synthetic);
    assert!(opgrok_concept_cap::fixture::FERROW_Q3.contains("SYNTHETIC"));
}

#[test]
fn as_uploaded_p1_p2_p3_p4_p5_caught_and_downstream_blocked() {
    let v = verdicts(&Fixture::ferrow());
    let get = |c: &str| v.iter().find(|x| x.0 == c).unwrap().1;
    assert_eq!(get("cap.ledger.reconcile"), Verdict::Contradiction); // P1
    assert_eq!(get("cap.fd.compute"), Verdict::Blocked); // waits for q7
    assert_eq!(get("cap.pool.balance"), Verdict::Pass);
    assert_eq!(get("cap.strike.vs_409a"), Verdict::Contradiction); // P2
    assert_eq!(get("cap.409a.freshness"), Verdict::Flag); // P3
    assert_eq!(get("cap.approval.cover"), Verdict::Gap); // P4
    assert_eq!(get("cap.authorized.cover"), Verdict::Blocked); // waits for q7, like FD
    assert_eq!(get("cap.safe.convert"), Verdict::Pass); // seed close floor rule
    assert_eq!(get("cap.scenario.convert"), Verdict::Blocked); // CONVERT_SILENT without q8
    assert_eq!(get("cap.pref.stack"), Verdict::NeedsEvidence); // P5
    assert_eq!(get("cap.vdr.reconcile"), Verdict::Blocked);
    assert_eq!(get("cap.statement.diff"), Verdict::Blocked);
}

#[test]
fn after_q7_supersede_p6_caught_and_c1_passes() {
    let mut fx = Fixture::ferrow();
    fx.ledger.rows.iter_mut().find(|r| r.holding_id == "hd.emp-2.common").unwrap().shares = 60_000;
    let v = verdicts(&fx);
    let get = |c: &str| v.iter().find(|x| x.0 == c).unwrap().1;
    assert_eq!(get("cap.ledger.reconcile"), Verdict::Pass);
    assert_eq!(get("cap.fd.compute"), Verdict::Pass);
    assert_eq!(get("cap.statement.diff"), Verdict::Contradiction); // P6
    assert_eq!(get("cap.vdr.reconcile"), Verdict::Pass); // C1
    assert_eq!(get("cap.authorized.cover"), Verdict::Pass); // charter covers issued + pool + as-converted
}

#[test]
fn deterministic_json() {
    let a = serde_json::to_string(&run_all(&Fixture::ferrow())).unwrap();
    let b = serde_json::to_string(&run_all(&Fixture::ferrow())).unwrap();
    assert_eq!(a, b);
}
