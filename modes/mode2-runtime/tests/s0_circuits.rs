//! S0 circuit tests on the generic starter app: unit (the starter passes), tamper (a
//! targeted mutation fails the named constraint), determinism (repeat-run hash equality),
//! and proptest properties — each test name carries the constraint id it exercises.

use opgrok_circuit_artifact::{Envelope, Verdict};
use opgrok_mode2_runtime::s0::appdef::AppDef;
use opgrok_mode2_runtime::s0::*;
use proptest::prelude::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const APP: &str = "starter";

fn root() -> &'static PathBuf {
    static R: OnceLock<PathBuf> = OnceLock::new();
    R.get_or_init(|| {
        let d = std::env::temp_dir().join(format!("sg-s0-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        starter::write_all(&d, APP).unwrap();
        d
    })
}

fn def() -> AppDef {
    AppDef::load(&root().join("docs"), APP).unwrap()
}

fn g(v: &Value) -> GraphIn {
    GraphIn::from_bytes("test", serde_json::to_vec(v).unwrap().as_slice()).unwrap()
}

fn lines() -> Vec<LetterLine> {
    parse_letter(&starter::letter()).unwrap()
}

fn failed(e: &Envelope) -> Vec<String> {
    e.constraints
        .iter()
        .filter(|c| !c.holds)
        .map(|c| c.constraint_id.clone())
        .collect()
}

fn assert_only(e: &Envelope, id: &str) {
    assert_eq!(
        e.verdict,
        Verdict::Fail,
        "{} should fail {id}",
        e.circuit_id
    );
    assert_eq!(failed(e), vec![id.to_string()], "{}", e.circuit_id);
    e.verify().unwrap();
}

fn all(def: &AppDef, gv: &Value, l: &[LetterLine]) -> Vec<Envelope> {
    let gi = g(gv);
    let src = root().join("inputs/sources");
    vec![
        grammar::run(def, &gi).unwrap(),
        collapse::run(def, &gi).unwrap(),
        bans::run(def, &gi, l).unwrap(),
        cutoff::run(def, &gi, None).unwrap(),
        lineup::run(def, &gi).unwrap(),
        letter::run(def, &gi, l).unwrap(),
        numerals::run(def, &gi, l).unwrap(),
        quote::run(def, &gi, Some(&src), None).unwrap(),
        route::run(def).unwrap(),
    ]
}

// ---------------------------------------------------------------- unit + determinism

#[test]
fn starter_app_passes_every_circuit_and_envelopes_verify() {
    let d = def();
    for e in all(&d, &starter::graph(APP), &lines()) {
        assert_eq!(
            e.verdict,
            Verdict::Pass,
            "{}: {:?}",
            e.circuit_id,
            e.output["findings"]
        );
        e.verify().unwrap();
        assert!(!e.constraints.is_empty());
    }
}

#[test]
fn determinism_repeat_runs_have_equal_hashes() {
    let d1 = def();
    let d2 = def();
    let a = all(&d1, &starter::graph(APP), &lines());
    let b = all(&d2, &starter::graph(APP), &lines());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.content_hash, y.content_hash, "{}", x.circuit_id);
    }
    // the suite as a whole is deterministic too
    let si = suite::SuiteInput {
        app: APP.into(),
        docs: root().join("docs"),
        graph: Some(root().join("inputs/erd.graph.json")),
        letter: Some(root().join("inputs/letter.lines.json")),
        sources_dir: Some(root().join("inputs/sources")),
        ..Default::default()
    };
    let r1 = suite::run(&si).unwrap();
    let r2 = suite::run(&si).unwrap();
    assert_eq!(r1.report, r2.report);
    assert_eq!(r1.report["pass"], r1.report["total"], "{}", r1.report);
}

#[test]
fn definition_identity_changes_with_any_catalog_byte() {
    let d = def();
    let mut d2 = d.clone();
    d2.files
        .insert("schemas/entities.csv".into(), "sha256:00".into());
    assert_ne!(d.digest(), d2.digest());
}

// ---------------------------------------------------------------- tamper (one per rule)

fn mutate(f: impl Fn(&mut Value)) -> Value {
    let mut v = starter::graph(APP);
    f(&mut v);
    v
}

#[test]
fn tamper_c_gr1_undeclared_kind() {
    let v = mutate(|v| v["nodes"][5]["k"] = json!("unicorn"));
    assert_only(&grammar::run(&def(), &g(&v)).unwrap(), "C-GR1");
}

#[test]
fn tamper_c_gr2_undeclared_verb() {
    let v = mutate(|v| v["edges"][0]["v"] = json!("LIKES"));
    assert_only(&grammar::run(&def(), &g(&v)).unwrap(), "C-GR2");
}

#[test]
fn tamper_c_gr3_backwards_edge() {
    let v = mutate(|v| {
        let e = &mut v["edges"][0];
        let f = e["from"].clone();
        e["from"] = e["to"].clone();
        e["to"] = f;
    });
    assert_only(&grammar::run(&def(), &g(&v)).unwrap(), "C-GR3");
}

#[test]
fn tamper_c_gr4_undeclared_property() {
    let v = mutate(|v| v["nodes"][0]["p"]["shoeSize"] = json!(9));
    assert_only(&grammar::run(&def(), &g(&v)).unwrap(), "C-GR4");
}

#[test]
fn tamper_c_gr5_record_uses_kind_not_k() {
    let v = mutate(|v| {
        let n = v["nodes"][0].as_object_mut().unwrap();
        let k = n.remove("k").unwrap();
        n.insert("kind".into(), k);
    });
    assert_only(&grammar::run(&def(), &g(&v)).unwrap(), "C-GR5");
}

#[test]
fn tamper_c_gr6_bad_vocabulary() {
    let v = mutate(|v| v["nodes"][0]["trust"] = json!("Maybe"));
    assert_only(&grammar::run(&def(), &g(&v)).unwrap(), "C-GR6");
}

#[test]
fn tamper_c_co1_missing_collapse_field() {
    let v = mutate(|v| {
        v["nodes"][2]["p"].as_object_mut().unwrap().remove("unit");
    });
    assert_only(&collapse::run(&def(), &g(&v)).unwrap(), "C-CO1");
}

#[test]
fn tamper_c_co2_two_nodes_one_identity() {
    let v = mutate(|v| {
        let mut n = v["nodes"][0].clone();
        n["id"] = json!("n.subject2");
        v["nodes"].as_array_mut().unwrap().push(n);
    });
    assert_only(&collapse::run(&def(), &g(&v)).unwrap(), "C-CO2");
}

#[test]
fn tamper_c_bn1_to_bn6_bans() {
    let d = def();
    let v = mutate(|v| v["edges"][0]["v"] = json!("WRITE_PUBLIC"));
    assert_only(&bans::run(&d, &g(&v), &[]).unwrap(), "C-BN1");
    let mut d2 = d.clone();
    d2.bans.kinds.insert("subject".into());
    assert_only(
        &bans::run(&d2, &g(&starter::graph(APP)), &[]).unwrap(),
        "C-BN2",
    );
    let v = mutate(|v| v["nodes"][2]["p"]["average"] = json!(1));
    assert_only(&bans::run(&d, &g(&v), &[]).unwrap(), "C-BN3");
    let v = mutate(|v| v["nodes"][3]["p"]["origin"] = json!("model"));
    assert_only(&bans::run(&d, &g(&v), &[]).unwrap(), "C-BN4");
    let mut d3 = d.clone();
    d3.origin_allowed.insert("retrieved".into());
    let v = mutate(|v| v["nodes"][3]["p"]["origin"] = json!("owner"));
    assert_only(&bans::run(&d3, &g(&v), &[]).unwrap(), "C-BN5");
    let l = vec![LetterLine {
        text: "Returns are Guaranteed.".into(),
        ..Default::default()
    }];
    assert_only(
        &bans::run(&d, &g(&starter::graph(APP)), &l).unwrap(),
        "C-BN6",
    );
}

#[test]
fn tamper_c_cu1_c_cu2_cutoff() {
    let d = def();
    let v = mutate(|v| {
        v.as_object_mut().unwrap().remove("cutoff");
        v["nodes"][4]["p"].as_object_mut().unwrap().remove("cutoff");
    });
    assert_only(&cutoff::run(&d, &g(&v), None).unwrap(), "C-CU1");
    let v = mutate(|v| v["nodes"][3]["p"]["observedOn"] = json!("2026-10-01"));
    assert_only(&cutoff::run(&d, &g(&v), None).unwrap(), "C-CU2");
    // a Draft element may carry a later date: only locks are gated
    let v = mutate(|v| {
        v["nodes"][3]["trust"] = json!("Draft");
        v["nodes"][3]["p"]["observedOn"] = json!("2026-10-01");
    });
    assert_eq!(
        cutoff::run(&d, &g(&v), None).unwrap().verdict,
        Verdict::Pass
    );
}

#[test]
fn tamper_c_cu3_source_after_cutoff() {
    let v = mutate(|v| v["nodes"][3]["p"]["sourceId"] = json!("s1"));
    let pack = json!({"items": [{"id": "s1", "observedOn": "2026-12-01"}]});
    assert_only(&cutoff::run(&def(), &g(&v), Some(&pack)).unwrap(), "C-CU3");
}

#[test]
fn tamper_c_lp_rules() {
    let d = def();
    type Case = (&'static str, Box<dyn Fn(&mut Value)>);
    let cases: Vec<Case> = vec![
        (
            "C-LP1",
            Box::new(|v: &mut Value| v["lineup"]["support"] = json!(["n.ghost"])),
        ),
        (
            "C-LP2",
            Box::new(|v: &mut Value| v["nodes"][2]["trust"] = json!("Draft")),
        ),
        (
            "C-LP3",
            Box::new(|v: &mut Value| v["lineup"]["spine"] = json!(["n.claim"])),
        ),
        (
            "C-LP4",
            Box::new(|v: &mut Value| v["lineup"]["omit"] = json!(["n.measure"])),
        ),
        (
            "C-LP6",
            Box::new(|v: &mut Value| v["nodes"][2]["share"] = json!("profile-only")),
        ),
        (
            "C-LP7",
            Box::new(|v: &mut Value| v["edges"][0]["p"]["sha256"] = json!("ab".repeat(32))),
        ),
    ];
    for (id, f) in cases {
        let v = mutate(f);
        assert_only(&lineup::run(&d, &g(&v)).unwrap(), id);
    }
    let v = mutate(|v| v["nodes"][0]["trust"] = json!("Draft"));
    assert_only(&lineup::run(&d, &g(&v)).unwrap(), "C-LP5");
}

#[test]
fn tamper_c_ls_rules() {
    let d = def();
    let gi = g(&starter::graph(APP));
    let l = |t: &str, n: &[&str], r: &[&str]| {
        vec![LetterLine {
            text: t.into(),
            names: n.iter().map(|x| x.to_string()).collect(),
            relations: r.iter().map(|x| x.to_string()).collect(),
        }]
    };
    assert_only(
        &letter::run(&d, &gi, &l("[[n.nobody]]", &[], &[])).unwrap(),
        "C-LS1",
    );
    assert_only(
        &letter::run(&d, &gi, &l("x", &[], &["e.nothing"])).unwrap(),
        "C-LS2",
    );
    assert_only(
        &letter::run(&d, &gi, &l("x", &["n.process"], &[])).unwrap(),
        "C-LS3",
    );
}

#[test]
fn tamper_c_nu_rules() {
    let d = def();
    let v = mutate(|v| v["nodes"][1]["p"]["wordingNorm"] = json!("revenue grew 13% in the period"));
    assert_only(&numerals::run(&d, &g(&v), &[]).unwrap(), "C-NU1");
    let v = mutate(|v| v["nodes"][1]["p"]["numberRefs"] = json!(["n.measure", "n.ghost"]));
    assert_only(&numerals::run(&d, &g(&v), &[]).unwrap(), "C-NU2");
    let l = vec![LetterLine {
        text: "it grew 40%".into(),
        names: vec!["n.measure".into()],
        ..Default::default()
    }];
    assert_only(
        &numerals::run(&d, &g(&starter::graph(APP)), &l).unwrap(),
        "C-NU3",
    );
    // an unlocked measure binds nothing
    let v = mutate(|v| {
        v["nodes"][2]["trust"] = json!("Draft");
        v["nodes"][2]["p"].as_object_mut().unwrap().remove("lockId");
    });
    assert_only(&numerals::run(&d, &g(&v), &[]).unwrap(), "C-NU1");
}

#[test]
fn tamper_c_qb_rules() {
    let d = def();
    let src = root().join("inputs/sources");
    let v = mutate(|v| v["nodes"][3]["p"]["sha256"] = json!("cd".repeat(32)));
    assert_only(&quote::run(&d, &g(&v), Some(&src), None).unwrap(), "C-QB1");
    let v = mutate(|v| v["nodes"][3]["p"]["quote"] = json!("revenue fell"));
    assert_only(&quote::run(&d, &g(&v), Some(&src), None).unwrap(), "C-QB2");
    let v = mutate(|v| v["nodes"][3]["p"]["quoteHash"] = json!("00".repeat(32)));
    assert_only(&quote::run(&d, &g(&v), Some(&src), None).unwrap(), "C-QB3");
}

#[test]
fn tamper_c_pr_rules() {
    let mut d = def();
    d.probes.push(d.probes[0].clone());
    assert_only(&route::run(&d).unwrap(), "C-PR1");
    let mut d = def();
    d.probes[1].slot_id = "slot.nowhere".into();
    assert_only(&route::run(&d).unwrap(), "C-PR2");
    // D-12 policy: an owner-only property never reaches R2/R4 even when origin says public
    let mut d = def();
    d.owner_only.insert("subjectId".into());
    let r = route::route(&d, &d.probes[1]);
    assert_eq!(r.rungs, vec!["R0", "R3"]);
}

// ---------------------------------------------------------------- pack (v2, v1-read, zip)

fn pack_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sg-s0-pack-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("out/sources")).unwrap();
    std::fs::create_dir_all(d.join("out/tamper")).unwrap();
    let graph = starter::graph(APP);
    let gb = serde_json::to_vec(&graph).unwrap();
    std::fs::write(d.join("out/graph.json"), &gb).unwrap();
    std::fs::write(d.join("out/graph-rag.json"), b"{}").unwrap();
    std::fs::write(d.join("out/letter.pdf"), b"%PDF-1.4 starter").unwrap();
    std::fs::write(d.join("out/sources/source.json"), b"{\"items\":[]}").unwrap();
    std::fs::write(d.join("out/tamper/graph.json"), b"{\"kind\":\"tampered\"}").unwrap();
    let h = |p: &str| {
        opgrok_circuit_artifact::sha256_tag(&std::fs::read(d.join("out").join(p)).unwrap())
    };
    let rec =
        |k: &str| opgrok_circuit_artifact::sha256_tag(pack::py_dumps(&graph[k], true).as_bytes());
    let mut cert = json!({"kind": "tracn.starter.certificate", "specVersion": 2, "appSlug": APP, "pcvcSavedWrites": 0,
        "members": {"graph.json": h("graph.json"), "graph-rag.json": h("graph-rag.json"), "letter.pdf": h("letter.pdf"), "sources/source.json": h("sources/source.json")},
        "records": {"nodes": rec("nodes"), "edges": rec("edges"), "lineup": rec("lineup")}});
    cert["certificateSha256"] = json!(opgrok_circuit_artifact::sha256_tag(
        pack::py_dumps(&cert, true).as_bytes()
    ));
    std::fs::write(
        d.join("out/CERTIFICATE.json"),
        serde_json::to_vec(&cert).unwrap(),
    )
    .unwrap();
    // v1 root: 3 members, python default separators, and a drifted graph
    std::fs::write(d.join("graph.json"), b"{\"drifted\":true}").unwrap();
    let mut v1 = json!({"kind": "tracn.certificate", "room": "Starter", "members": {"graph.json": h("graph.json"), "letter.pdf": h("letter.pdf")}});
    v1["certificateSha256"] = json!(opgrok_circuit_artifact::sha256_tag(
        pack::py_dumps(&v1, false).as_bytes()
    ));
    std::fs::write(d.join("CERTIFICATE.json"), serde_json::to_vec(&v1).unwrap()).unwrap();
    std::fs::copy(d.join("out/letter.pdf"), d.join("letter.pdf")).unwrap();
    d
}

#[test]
fn pack_v2_verifies_tamper_fails_and_v1_drift_is_a_finding() {
    let d = pack_dir("ok");
    let e = pack::run(APP, &d, &pack::default_inputs(&d)).unwrap();
    assert_eq!(e.verdict, Verdict::Pass, "{}", e.output);
    assert_eq!(e.output["packs"][0]["form"], "compact");
    let legacy = &e.output["legacy"][0];
    assert_eq!(legacy["form"], "python-default");
    assert_eq!(legacy["verifies"], false, "root drift must be reported");
    assert!(e.output["findings"].to_string().contains("C-PV.LEGACY"));
    // the baseline-style root is read, never rewritten
    assert_eq!(
        std::fs::read(d.join("graph.json")).unwrap(),
        b"{\"drifted\":true}"
    );
}

#[test]
fn tamper_c_pv_rules() {
    let d = pack_dir("member");
    std::fs::write(d.join("out/graph-rag.json"), b"{ }").unwrap();
    assert_only(
        &pack::run(APP, &d, &pack::default_inputs(&d)).unwrap(),
        "C-PV2",
    );
    let d = pack_dir("self");
    let p = d.join("out/CERTIFICATE.json");
    let mut c: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    c["appSlug"] = json!("other");
    std::fs::write(&p, serde_json::to_vec(&c).unwrap()).unwrap();
    assert_only(
        &pack::run(APP, &d, &pack::default_inputs(&d)).unwrap(),
        "C-PV1",
    );
    let d = pack_dir("tamper");
    std::fs::copy(d.join("out/graph.json"), d.join("out/tamper/graph.json")).unwrap();
    assert_only(
        &pack::run(APP, &d, &pack::default_inputs(&d)).unwrap(),
        "C-PV4",
    );
}

/// Edit the v2 certificate and re-seal its self hash (so only the targeted rule can fail).
fn reseal(d: &Path, f: impl Fn(&mut Value)) {
    let p = d.join("out/CERTIFICATE.json");
    let mut c: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    f(&mut c);
    c.as_object_mut().unwrap().remove("certificateSha256");
    c["certificateSha256"] = json!(opgrok_circuit_artifact::sha256_tag(
        pack::py_dumps(&c, true).as_bytes()
    ));
    std::fs::write(&p, serde_json::to_vec(&c).unwrap()).unwrap();
}

#[test]
fn tamper_c_pv3_record_hash_and_c_pv6_generated_saved_writes() {
    let d = pack_dir("records");
    reseal(&d, |c| {
        c["records"]["edges"] = json!(format!("sha256:{}", "0".repeat(64)))
    });
    assert_only(
        &pack::run(APP, &d, &pack::default_inputs(&d)).unwrap(),
        "C-PV3",
    );
    let d = pack_dir("saved");
    reseal(&d, |c| c["pcvcSavedWrites"] = json!(1));
    assert_only(
        &pack::run(APP, &d, &pack::default_inputs(&d)).unwrap(),
        "C-PV6",
    );
}

#[test]
fn c_pr5_every_route_reaches_saved_by_construction() {
    // R0 (core memory) is always the first rung, so every probe of every origin and value
    // type has a Saved-capable rung; C-PR5 holds and the route starts at R0.
    let base = def();
    for origin in [
        "owner",
        "public",
        "either",
        "pcvc_resource",
        "competitive",
        "",
        "unknown",
    ] {
        for vt in ["string", "sha256", "date", "id", "number"] {
            let mut d = base.clone();
            for p in d.probes.iter_mut() {
                p.origin = origin.into();
                p.value_type = vt.into();
            }
            let e = route::run(&d).unwrap();
            assert!(
                e.constraints
                    .iter()
                    .any(|c| c.constraint_id == "C-PR5" && c.holds),
                "{origin}/{vt}"
            );
            for p in &d.probes {
                assert_eq!(route::route(&d, p).rungs[0], "R0");
            }
        }
    }
}

/// A stored (method 0) zip with one entry, for the central-directory reader.
fn zip_one(name: &str, data: &[u8]) -> Vec<u8> {
    let crc = pack::crc32(data);
    let mut z = Vec::new();
    let le16 = |z: &mut Vec<u8>, x: u16| z.extend_from_slice(&x.to_le_bytes());
    let le32 = |z: &mut Vec<u8>, x: u32| z.extend_from_slice(&x.to_le_bytes());
    le32(&mut z, 0x0403_4b50);
    for x in [20u16, 0, 0, 0, 0] {
        le16(&mut z, x);
    }
    le32(&mut z, crc);
    le32(&mut z, data.len() as u32);
    le32(&mut z, data.len() as u32);
    le16(&mut z, name.len() as u16);
    le16(&mut z, 0);
    z.extend_from_slice(name.as_bytes());
    z.extend_from_slice(data);
    let cd = z.len() as u32;
    le32(&mut z, 0x0201_4b50);
    for x in [20u16, 20, 0, 0, 0, 0] {
        le16(&mut z, x);
    }
    le32(&mut z, crc);
    le32(&mut z, data.len() as u32);
    le32(&mut z, data.len() as u32);
    for x in [name.len() as u16, 0, 0, 0, 0] {
        le16(&mut z, x);
    }
    le32(&mut z, 0);
    le32(&mut z, 0);
    z.extend_from_slice(name.as_bytes());
    let cds = z.len() as u32 - cd;
    le32(&mut z, 0x0605_4b50);
    for x in [0u16, 0, 1, 1] {
        le16(&mut z, x);
    }
    le32(&mut z, cds);
    le32(&mut z, cd);
    le16(&mut z, 0);
    z
}

#[test]
fn tamper_c_pv5_zip_directory_disagrees() {
    let d = std::env::temp_dir().join(format!("sg-s0-zip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("deal.json"), b"{\"a\":1}").unwrap();
    let mut c = json!({"kind": "tracn.vdr-certificate", "members": {"deal.json": opgrok_circuit_artifact::sha256_tag(b"{\"a\":1}")}});
    c["certificateSha256"] = json!(opgrok_circuit_artifact::sha256_tag(
        pack::py_dumps(&c, true).as_bytes()
    ));
    std::fs::write(d.join("CERTIFICATE.json"), serde_json::to_vec(&c).unwrap()).unwrap();
    let input = vec![pack::PackInput {
        label: "p".into(),
        cert: d.join("CERTIFICATE.json"),
        tamper: None,
        legacy: vec![],
    }];
    std::fs::write(d.join("pack.zip"), zip_one("deal.json", b"{\"a\":1}")).unwrap();
    assert_eq!(pack::run("vdr", &d, &input).unwrap().verdict, Verdict::Pass);
    std::fs::write(d.join("pack.zip"), zip_one("deal.json", b"{\"a\":2}")).unwrap();
    assert_only(&pack::run("vdr", &d, &input).unwrap(), "C-PV5");
}

// ---------------------------------------------------------------- properties

fn ident() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,10}"
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    /// C-CO3: equal collapse values in two different apps never produce one key.
    #[test]
    fn prop_c_co3_keys_never_merge_across_apps(a in ident(), b in ident(), k in ident(), f in ident(), val in ".{0,20}") {
        prop_assume!(a != b);
        let fields = vec![(f, json!(val))];
        prop_assert_ne!(collapse::collapse_key(&a, &k, &fields), collapse::collapse_key(&b, &k, &fields));
        prop_assert_eq!(collapse::collapse_key(&a, &k, &fields), collapse::collapse_key(&a, &k, &fields));
    }

    /// C-GR2: any verb outside the declared relations fails; a declared one holds.
    #[test]
    fn prop_c_gr2_unknown_verbs_fail(verb in "[A-Z]{3,12}") {
        let d = def();
        prop_assume!(!d.relations.contains_key(&verb) && !d.bans.verbs.contains(&verb));
        let v = mutate(|v| v["edges"][2]["v"] = json!(verb.clone()));
        let e = grammar::run(&d, &g(&v)).unwrap();
        prop_assert!(failed(&e).contains(&"C-GR2".to_string()));
    }

    /// C-BN6: a banned token anywhere in a line, as a whole word in any case, is caught;
    /// glued into a longer word it is not.
    #[test]
    fn prop_c_bn6_banned_token_whole_word(pre in "[a-z ]{0,12}", post in "[a-z ]{0,12}", upper in any::<bool>()) {
        let tok = if upper { "GUARANTEED" } else { "guaranteed" };
        let line = format!("{pre} {tok} {post}");
        prop_assert!(bans::has_token(&line, "guaranteed"));
        let glued = format!("{pre}x{tok}y{post}");
        prop_assert!(!bans::has_token(&glued, "guaranteed"));
    }

    /// C-CU2: a locked element is gated exactly when its date is after the cutoff.
    #[test]
    fn prop_c_cu2_locked_dates_after_cutoff_fail(y in 2020u32..2030, m in 1u32..13, dd in 1u32..29) {
        let date = format!("{y:04}-{m:02}-{dd:02}");
        let v = mutate(|v| v["nodes"][3]["p"]["observedOn"] = json!(date.clone()));
        let e = cutoff::run(&def(), &g(&v), None).unwrap();
        prop_assert_eq!(e.verdict == Verdict::Fail, date.as_str() > "2026-09-30");
    }

    /// C-LP2 / C-LP4: the printed set never contains an omitted id, and marking any lineup
    /// member Draft fails the projection.
    #[test]
    fn prop_c_lp_printed_excludes_omit(i in 0usize..6) {
        let ids = ["n.subject", "n.claim", "n.measure", "n.evidence", "n.process", "n.gap"];
        let v = mutate(|v| v["lineup"]["omit"] = json!([ids[i]]));
        prop_assert!(!lineup::printed(&g(&v)).contains(ids[i]));
        let v = mutate(|v| v["nodes"][2]["trust"] = json!("Draft"));
        prop_assert!(failed(&lineup::run(&def(), &g(&v)).unwrap()).contains(&"C-LP2".to_string()));
    }

    /// C-LS1: naming any id that is not a node fails.
    #[test]
    fn prop_c_ls1_unknown_names_fail(id in "n\\.[a-z]{3,8}") {
        prop_assume!(!["n.subject", "n.claim", "n.measure", "n.evidence", "n.process", "n.gap"].contains(&id.as_str()));
        let l = vec![LetterLine { text: format!("see [[{id}]]"), ..Default::default() }];
        let e = letter::run(&def(), &g(&starter::graph(APP)), &l).unwrap();
        prop_assert!(failed(&e).contains(&"C-LS1".to_string()));
    }

    /// C-NU1: the tokenizer recovers formatted integers and percents; a figure that differs
    /// from the locked value never binds.
    #[test]
    fn prop_c_nu1_numerals_bind_only_to_their_lock(n in 0u64..10_000_000, pct in any::<bool>()) {
        let s = n.to_string();
        let grouped: String = s.chars().rev().collect::<Vec<_>>().chunks(3).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join(",").chars().rev().collect();
        let txt = format!("value {grouped}{} today", if pct { "%" } else { "" });
        let t = numerals::tokenize(&txt);
        prop_assert_eq!(t.len(), 1);
        prop_assert_eq!(t[0].value, n as f64);
        let v = mutate(|v| v["nodes"][1]["p"]["wordingNorm"] = json!(txt.clone()));
        let e = numerals::run(&def(), &g(&v), &[]).unwrap();
        prop_assert_eq!(e.verdict == Verdict::Pass, n == 12);
    }

    /// C-QB2: every substring of the pinned bytes is found; a string with a byte the source
    /// never contains is not.
    #[test]
    fn prop_c_qb2_quotes_are_byte_substrings(a in 0usize..60, len in 1usize..30) {
        let src = starter::SOURCE_TEXT;
        let a = a.min(src.len() - 1);
        let b = (a + len).min(src.len());
        prop_assume!(src.is_char_boundary(a) && src.is_char_boundary(b));
        let q = &src[a..b];
        let v = mutate(|v| v["nodes"][3]["p"]["quote"] = json!(q));
        let e = quote::run(&def(), &g(&v), Some(&root().join("inputs/sources")), None).unwrap();
        prop_assert_eq!(e.verdict, Verdict::Pass);
        let v = mutate(|v| v["nodes"][3]["p"]["quote"] = json!(format!("{q}§")));
        let e = quote::run(&def(), &g(&v), Some(&root().join("inputs/sources")), None).unwrap();
        prop_assert!(failed(&e).contains(&"C-QB2".to_string()));
    }

    /// C-PR3 / C-PR4: for any slot pcvc default and helper card, an owner-origin probe is
    /// never routed to R2 or R4, and R4 only appears under rule 6.
    #[test]
    fn prop_c_pr3_owner_never_external_or_generated(origin in prop::sample::select(vec!["owner", "public", "either", ""]), pcvc in prop::sample::select(vec!["draft", "never", "promote-only"]), helper in prop::sample::select(vec!["none", "subjectId", ""]), api in any::<bool>()) {
        let mut d = def();
        d.names_api = Some(api);
        let slot = d.probes[1].slot_id.clone();
        d.slots.get_mut(&slot).unwrap().default_pcvc = pcvc.to_string();
        d.helper_may.insert(slot.clone(), helper.to_string());
        let mut p = d.probes[1].clone();
        p.origin = origin.to_string();
        let r = route::route(&d, &p);
        if origin == "owner" {
            prop_assert!(!r.rungs.contains(&"R2") && !r.rungs.contains(&"R4"));
        }
        if r.rungs.contains(&"R4") {
            prop_assert!(pcvc == "draft" && helper != "none" && !helper.is_empty() && !r.r2_live);
        }
        prop_assert_eq!(r.rungs[0], "R0");
        d.probes[1] = p;
        prop_assert_eq!(route::run(&d).unwrap().verdict, Verdict::Pass);
    }

    /// C-PV1: python-compact canonical JSON is a faithful, key-order-independent encoding,
    /// so any value change moves the self hash.
    #[test]
    fn prop_c_pv1_canonical_form_is_stable(k1 in ident(), k2 in ident(), a in ".{0,12}", b in -1000i64..1000) {
        prop_assume!(k1 != k2);
        let x = json!({k1.clone(): a.clone(), k2.clone(): b});
        let y = json!({k2.clone(): b, k1.clone(): a.clone()});
        prop_assert_eq!(pack::py_dumps(&x, true), pack::py_dumps(&y, true));
        let back: Value = serde_json::from_str(&pack::py_dumps(&x, true)).unwrap();
        prop_assert_eq!(&back, &x);
        let z = json!({k1: a, k2: b + 1});
        prop_assert_ne!(pack::py_dumps(&x, true), pack::py_dumps(&z, true));
    }

    /// C-PV2: flipping any byte of any member fails the pack.
    #[test]
    fn prop_c_pv2_any_member_byte_flip_fails(which in 0usize..4, at in 0usize..8) {
        let d = pack_dir(&format!("flip{which}{at}"));
        let m = ["graph.json", "graph-rag.json", "letter.pdf", "sources/source.json"][which];
        let p = d.join("out").join(m);
        let mut b = std::fs::read(&p).unwrap();
        let i = at % b.len();
        b[i] ^= 0x20;
        std::fs::write(&p, b).unwrap();
        let e = pack::run(APP, &d, &pack::default_inputs(&d)).unwrap();
        prop_assert!(failed(&e).contains(&"C-PV2".to_string()));
        let _ = std::fs::remove_dir_all(&d);
    }
}
