//! The S0 claim kinds: `rule_holds`, `pack_verifies`, `grammar_conforms` (certified or
//! refuted by running the generic Mode 2 circuits on local files) and `feed_record_equals`
//! (type only: inconclusive, no fetch).

use opgrok_circuit_artifact::cert::{CertVerdict, Certificate, Provenance};
use opgrok_mode1_feeds::store;
use opgrok_mode2_runtime::s0::{appdef::AppDef, starter};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sg-m1-s0-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A work dir with the starter app (docs/ + inputs/), the desk feed manifest, and an intake.
fn work(name: &str, claims: Vec<Value>) -> (PathBuf, PathBuf) {
    let w = tmp(name);
    starter::write_all(&w, "ledger").unwrap();
    let r = root().join("concepts/bin-concept-desk/inputs");
    std::fs::create_dir_all(w.join("inputs/datasets")).unwrap();
    std::fs::copy(r.join("feeds.json"), w.join("inputs/feeds.json")).unwrap();
    std::fs::copy(
        r.join("datasets/desk-fixture-facts.v1.csv"),
        w.join("inputs/datasets/desk-fixture-facts.v1.csv"),
    )
    .unwrap();
    let intake = json!({"spec": "supergrok-tracn.intake.v1", "intake_id": "s0-test", "observed_at": "2026-10-03T20:00:00Z", "graph": "erd.graph.json", "claims": claims});
    std::fs::write(
        w.join("inputs/intake.json"),
        serde_json::to_vec_pretty(&intake).unwrap(),
    )
    .unwrap();
    let st = w.join("store");
    (w, st)
}

fn certify(w: &Path, st: &Path) -> Vec<Certificate> {
    let (env, certs) = store::certify(
        &w.join("inputs/intake.json"),
        &w.join("inputs/feeds.json"),
        st,
        Some("2026-10-04T03:30:00Z".into()),
    )
    .unwrap();
    env.verify().unwrap();
    for c in &certs {
        c.verify().unwrap();
    }
    certs
}

fn rh(id: &str, circuit: &str, expect: &str, constraints: &[&str], graph: Option<&str>) -> Value {
    let mut p = json!({"circuit": circuit, "docs": "../docs", "app": "ledger", "expect": expect, "constraints": constraints});
    if let Some(g) = graph {
        p["graph"] = json!(g);
    }
    json!({"claim_id": id, "text": id, "kind": "rule_holds", "entity_ids": ["n.claim"], "relation_ids": [], "params": p})
}

#[test]
fn rule_holds_certifies_matching_verdicts_and_refutes_mismatches() {
    let (w, st) = work("rh", vec![]);
    // A bare-numeral copy of the starter graph (the numeral law must refuse it).
    let mut g: Value =
        serde_json::from_slice(&std::fs::read(w.join("inputs/erd.graph.json")).unwrap()).unwrap();
    for n in g["nodes"].as_array_mut().unwrap() {
        if n["k"] == "claim" {
            n["p"]["wordingNorm"] = json!("revenue grew 99 percent");
        }
    }
    std::fs::write(
        w.join("inputs/bare.graph.json"),
        serde_json::to_vec_pretty(&g).unwrap(),
    )
    .unwrap();
    let claims = vec![
        rh(
            "c.pass",
            "m2.numerals.scan",
            "PASS",
            &["C-NU1", "C-NU2"],
            None,
        ),
        rh(
            "c.refuses",
            "m2.numerals.scan",
            "FAIL",
            &["C-NU1"],
            Some("bare.graph.json"),
        ),
        rh(
            "c.wrong-expect",
            "m2.numerals.scan",
            "PASS",
            &[],
            Some("bare.graph.json"),
        ),
        rh(
            "c.wrong-set",
            "m2.numerals.scan",
            "FAIL",
            &["C-NU1", "C-NU2"],
            Some("bare.graph.json"),
        ),
        rh("c.route", "m2.probe.route", "PASS", &["C-PR3"], None),
    ];
    let (w, st) = {
        let intake = json!({"spec": "supergrok-tracn.intake.v1", "intake_id": "s0-test", "observed_at": "2026-10-03T20:00:00Z", "graph": "erd.graph.json", "claims": claims});
        std::fs::write(
            w.join("inputs/intake.json"),
            serde_json::to_vec_pretty(&intake).unwrap(),
        )
        .unwrap();
        (w, st)
    };
    let certs = certify(&w, &st);
    let v: Vec<(&str, CertVerdict)> = certs
        .iter()
        .map(|c| (c.claim.claim_id.as_str(), c.verdict))
        .collect();
    assert_eq!(
        v,
        vec![
            ("c.pass", CertVerdict::Certified),
            ("c.refuses", CertVerdict::Certified),
            ("c.wrong-expect", CertVerdict::Refuted),
            ("c.wrong-set", CertVerdict::Refuted),
            ("c.route", CertVerdict::Certified),
        ]
    );
    let def = AppDef::load(&w.join("docs"), "ledger").unwrap();
    for c in &certs {
        assert_eq!(c.provenance, Provenance::Core);
        assert_eq!(c.source.id, "app-definition:ledger");
        assert_eq!(c.source.uri, "../docs", "relative, never machine-specific");
        assert_eq!(c.source.sha256, def.digest());
        assert_eq!(c.method.mode2_calls.len(), 1);
    }
    assert_eq!(
        certs[0].method.mode2_calls[0].circuit_id,
        "m2.numerals.scan"
    );
    let _ = std::fs::remove_dir_all(w);
}

#[test]
fn unknown_circuit_is_rejected_at_intake() {
    let (w, st) = work("unk", vec![rh("c.x", "m2.nope", "PASS", &[], None)]);
    let e = store::certify(
        &w.join("inputs/intake.json"),
        &w.join("inputs/feeds.json"),
        &st,
        None,
    )
    .unwrap_err();
    assert!(e.contains("not an S0 circuit"), "{e}");
    let _ = std::fs::remove_dir_all(w);
}

#[test]
fn missing_definition_is_inconclusive_not_an_abort() {
    let mut c = rh("c.nodef", "m2.cutoff.gate", "PASS", &[], None);
    c["params"]["docs"] = json!("../no-such-docs");
    let (w, st) = work("nodef", vec![c]);
    let certs = certify(&w, &st);
    assert_eq!(certs[0].verdict, CertVerdict::Inconclusive);
    let _ = std::fs::remove_dir_all(w);
}

#[test]
fn grammar_conforms_on_starter_and_refutes_a_foreign_kind() {
    let gc = |id: &str, require: &[&str]| json!({"claim_id": id, "text": id, "kind": "grammar_conforms", "entity_ids": ["n.claim"], "relation_ids": [], "params": {"docs": "../docs", "app": "ledger", "require": require}});
    let (w, st) = work("gc", vec![gc("g.all", &[]), gc("g.kinds", &["C-GR1"])]);
    let certs = certify(&w, &st);
    assert_eq!(certs[0].verdict, CertVerdict::Certified);
    assert_eq!(certs[1].verdict, CertVerdict::Certified);
    // Add an undeclared kind: the full grammar refutes; a require-list without C-GR1 holds.
    let gp = w.join("inputs/erd.graph.json");
    let mut g: Value = serde_json::from_slice(&std::fs::read(&gp).unwrap()).unwrap();
    g["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "n.alien", "k": "alien", "trust": "Saved", "p": {}}));
    std::fs::write(&gp, serde_json::to_vec_pretty(&g).unwrap()).unwrap();
    let intake = json!({"spec": "supergrok-tracn.intake.v1", "intake_id": "s0-test", "observed_at": "2026-10-03T20:00:00Z", "graph": "erd.graph.json", "claims": [gc("g.all", &[]), gc("g.kinds", &["C-GR1"]), gc("g.verbs", &["C-GR2"])]});
    std::fs::write(
        w.join("inputs/intake.json"),
        serde_json::to_vec_pretty(&intake).unwrap(),
    )
    .unwrap();
    let certs = certify(&w, &st);
    let v: Vec<CertVerdict> = certs.iter().map(|c| c.verdict).collect();
    assert_eq!(
        v,
        vec![
            CertVerdict::Refuted,
            CertVerdict::Refuted,
            CertVerdict::Certified
        ]
    );
    let _ = std::fs::remove_dir_all(w);
}

#[test]
fn pack_verifies_on_the_desk_pack_and_refutes_an_edited_copy() {
    let desk_out = root().join("concepts/bin-concept-desk/docs/out");
    if !desk_out.join("CERTIFICATE.json").is_file() {
        return;
    }
    let (w, st) = work("pv", vec![]);
    // Copy the sealed desk pack, then make a second copy with one edited member.
    let copy = |dst: &Path| {
        for f in [
            "CERTIFICATE.json",
            "graph.json",
            "graph-rag.json",
            "letter.pdf",
            "sources/source.json",
            "tamper/graph.json",
        ] {
            let s = desk_out.join(f);
            if s.is_file() {
                std::fs::create_dir_all(dst.join(f).parent().unwrap()).unwrap();
                std::fs::copy(&s, dst.join(f)).unwrap();
            }
        }
    };
    copy(&w.join("pack-ok/out"));
    copy(&w.join("pack-bad/out"));
    let gb = w.join("pack-bad/out/graph.json");
    let mut b = std::fs::read(&gb).unwrap();
    b.extend_from_slice(b"\n");
    std::fs::write(&gb, b).unwrap();
    let pv = |id: &str, dir: &str| json!({"claim_id": id, "text": id, "kind": "pack_verifies", "entity_ids": ["n.claim"], "relation_ids": [], "params": {"certificate": format!("../{dir}/out/CERTIFICATE.json"), "app": "desk", "tamper": {"member": "graph.json", "path": format!("../{dir}/out/tamper/graph.json")}}});
    let intake = json!({"spec": "supergrok-tracn.intake.v1", "intake_id": "s0-test", "observed_at": "2026-10-03T20:00:00Z", "graph": "erd.graph.json", "claims": [pv("p.ok", "pack-ok"), pv("p.bad", "pack-bad")]});
    std::fs::write(
        w.join("inputs/intake.json"),
        serde_json::to_vec_pretty(&intake).unwrap(),
    )
    .unwrap();
    let certs = certify(&w, &st);
    assert_eq!(
        certs[0].verdict,
        CertVerdict::Certified,
        "{:?}",
        certs[0].result
    );
    assert_eq!(
        certs[1].verdict,
        CertVerdict::Refuted,
        "{:?}",
        certs[1].result
    );
    let _ = std::fs::remove_dir_all(w);
}

#[test]
fn feed_record_equals_is_inconclusive_without_a_fetch() {
    let c = json!({"claim_id": "f.1", "text": "f", "kind": "feed_record_equals", "entity_ids": ["n.claim"], "relation_ids": [], "feed": "desk-fixture-facts", "params": {"pointer": "/value", "expected": 1}});
    let (w, st) = work("fre", vec![c]);
    let certs = certify(&w, &st);
    assert_eq!(certs[0].verdict, CertVerdict::Inconclusive);
    assert!(certs[0].method.steps.iter().all(|s| s.op != "feed.fetch"));
    let mut no_feed = json!({"claim_id": "f.2", "text": "f", "kind": "feed_record_equals", "entity_ids": ["n.claim"], "relation_ids": [], "params": {"pointer": "/value", "expected": 1}});
    no_feed["params"]["tolerance"] = json!(0);
    let (w2, st2) = work("fre2", vec![no_feed]);
    assert!(store::certify(
        &w2.join("inputs/intake.json"),
        &w2.join("inputs/feeds.json"),
        &st2,
        None
    )
    .is_err());
    let _ = std::fs::remove_dir_all(w);
    let _ = std::fs::remove_dir_all(w2);
}
