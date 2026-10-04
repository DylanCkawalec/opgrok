//! End-to-end: the bin-concept-desk intake -> certificates -> trace, in a temp store.

use opgrok_circuit_artifact::cert::{CertVerdict, Provenance};
use opgrok_mode1_feeds::store;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sg-m1-e2e-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn desk_intake_certifies_refutes_and_traces() {
    let st = tmp("desk");
    let r = root();
    let (env, certs) = store::certify(
        &r.join("concepts/bin-concept-desk/inputs/intake.json"),
        &r.join("concepts/bin-concept-desk/inputs/feeds.json"),
        &st,
        Some("2026-10-04T03:30:00Z".into()),
    )
    .unwrap();
    env.verify().unwrap();
    let v: Vec<(String, CertVerdict, Provenance)> = certs
        .iter()
        .map(|c| (c.claim.claim_id.clone(), c.verdict, c.provenance))
        .collect();
    assert_eq!(
        v,
        vec![
            (
                "desk.c1.measure-locked".into(),
                CertVerdict::Certified,
                Provenance::Source
            ),
            (
                "desk.c2.filing-date".into(),
                CertVerdict::Certified,
                Provenance::Source
            ),
            (
                "desk.c3.view-number".into(),
                CertVerdict::Refuted,
                Provenance::Source
            ),
            (
                "desk.c4.graph-sound".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            (
                "desk.c5.channel-lock".into(),
                CertVerdict::Inconclusive,
                Provenance::Source
            ),
            (
                "desk.c6.cutoff-holds".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            (
                "desk.c7.lineup-projects".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            (
                "desk.c8.model-collapses".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            (
                "desk.c9.numeral-law-refuses".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            (
                "desk.c10.average-refused".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            (
                "desk.c11.cutoff-refuses".into(),
                CertVerdict::Certified,
                Provenance::Core
            ),
            // The desk ERD is the baseline smoke graph (D-1 `k` records, D-5 directions):
            // the full grammar refutes it, honestly.
            (
                "desk.c12.grammar-full".into(),
                CertVerdict::Refuted,
                Provenance::Core
            ),
        ]
    );
    for c in &certs {
        c.verify().unwrap();
    }
    // Same inputs -> same certificate ids (timestamps are not part of the id).
    let (_, again) = store::certify(
        &r.join("concepts/bin-concept-desk/inputs/intake.json"),
        &r.join("concepts/bin-concept-desk/inputs/feeds.json"),
        &st,
        None,
    )
    .unwrap();
    assert_eq!(
        certs.iter().map(|c| &c.certificate_id).collect::<Vec<_>>(),
        again.iter().map(|c| &c.certificate_id).collect::<Vec<_>>()
    );

    let t = store::trace(&st, &certs[3].certificate_id).unwrap();
    assert!(t.contains("integrity      OK"));
    assert!(t.contains("produced by    opgrok-m1"));
    assert!(t.contains("mode2 call     m2.graph.validate"));
    let e = store::trace(&st, "n.measure").unwrap();
    assert!(e.contains("fact?          yes"));
    let p = store::trace(&st, "n.person").unwrap();
    assert!(p.contains("fact?          no"));
    let _ = std::fs::remove_dir_all(st);
}

#[test]
fn tampered_dataset_pin_is_inconclusive_not_certified() {
    let st = tmp("pin");
    let r = root();
    let work = tmp("pin-work");
    std::fs::create_dir_all(work.join("datasets")).unwrap();
    std::fs::copy(
        r.join("concepts/bin-concept-desk/inputs/feeds.json"),
        work.join("feeds.json"),
    )
    .unwrap();
    let mut csv = std::fs::read_to_string(
        r.join("concepts/bin-concept-desk/inputs/datasets/desk-fixture-facts.v1.csv"),
    )
    .unwrap();
    csv = csv.replace("1250000", "1500000");
    std::fs::write(work.join("datasets/desk-fixture-facts.v1.csv"), csv).unwrap();
    let (_, certs) = store::certify(
        &r.join("concepts/bin-concept-desk/inputs/intake.json"),
        &work.join("feeds.json"),
        &st,
        None,
    )
    .unwrap();
    let c3 = certs
        .iter()
        .find(|c| c.claim.claim_id == "desk.c3.view-number")
        .unwrap();
    assert_eq!(
        c3.verdict,
        CertVerdict::Inconclusive,
        "edited bytes must not certify the 1.5M claim"
    );
    assert!(c3
        .method
        .steps
        .iter()
        .any(|s| s.op == "feed.fetch" && !s.ok));
    let _ = std::fs::remove_dir_all(st);
    let _ = std::fs::remove_dir_all(work);
}

#[test]
fn oscillator_intake_is_simulated() {
    let st = tmp("osc");
    let r = root();
    let (_, certs) = store::certify(
        &r.join("modes/examples/oscillator/intake.json"),
        &r.join("modes/examples/oscillator/feeds.json"),
        &st,
        None,
    )
    .unwrap();
    assert_eq!(certs[0].verdict, CertVerdict::Certified);
    assert_eq!(certs[0].provenance, Provenance::Simulated);
    assert_eq!(
        certs[0].method.mode2_calls[0].circuit_id,
        "m2.sim.oscillator"
    );
    let _ = std::fs::remove_dir_all(st);
}
