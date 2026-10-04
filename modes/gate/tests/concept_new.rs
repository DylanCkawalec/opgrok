//! `concept new <APP>` for a brand-new app (not one of the baseline apps): the concept gets
//! the generic S0 starter definition, and every Mode 2 circuit runs against it.
//! Needs the read-only baseline (env `SUPERGROK_BASELINE`, default
//! `/workspace/bot/APPENDIX-baseline/APPENDIX`); skipped when absent.

use opgrok_circuit_artifact::baseline;
use opgrok_mode2_runtime::s0::{fixtures, suite};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn base() -> Option<PathBuf> {
    fixtures::baseline_root().filter(|b| b.join("desk/docs").is_dir())
}

fn scaffold(app: &str, into: &Path, base: &Path) -> std::process::Output {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    Command::new(env!("CARGO_BIN_EXE_opgrok-mode-gate"))
        .args(["concept", "new", app, "--baseline"])
        .arg(base)
        .arg("--into")
        .arg(into)
        .env("SUPERGROK_REPO", &repo)
        .current_dir(&repo)
        .output()
        .expect("run gate")
}

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("opgrok-concept-new-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn baseline_hash(b: &Path) -> String {
    baseline::tree_sha256(&baseline::list_tree(b).unwrap())
}

fn read_json(p: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

#[test]
fn new_app_gets_starter_definition_and_all_mode2_circuits_pass() {
    let Some(b) = base() else { return };
    let before = baseline_hash(&b);
    let d = tmp("ledger");
    let out = scaffold("ledger", &d, &b);
    let msg = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{msg}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(msg.contains("10/10 circuits PASS"), "{msg}");
    let root = d.join("bin-concept-ledger");
    // The definition is the generic starter, not header-only stubs or another app's grammar.
    let ent = std::fs::read_to_string(root.join("docs/schemas/entities.csv")).unwrap();
    assert!(
        ent.contains("SCAFFOLD-STUB") && ent.contains("\nsubject,"),
        "{ent}"
    );
    assert!(root.join("docs/schemas/bans.json").is_file());
    let g = read_json(&root.join("inputs/erd.graph.json"));
    assert_eq!(g["appId"], "tracn.ledger");
    let meta = read_json(&root.join("CONCEPT.json"));
    assert!(
        meta["copied_from_baseline"].as_array().unwrap().is_empty(),
        "a new app copies nothing from the baseline: {meta}"
    );
    // The suite output is on disk, one envelope per circuit, all PASS.
    let s = read_json(&root.join("docs/out/mode2/SUITE.json"));
    assert_eq!(s["app"], "ledger");
    assert_eq!(s["total"], 10);
    assert_eq!(s["pass"], 10);
    for c in suite::CIRCUITS {
        assert!(
            root.join(format!("docs/out/mode2/{c}.json")).is_file(),
            "{c}"
        );
    }
    assert_eq!(s["graph"]["source"], "../inputs/erd.graph.json");
    assert_eq!(
        baseline_hash(&b),
        before,
        "baseline must stay byte-identical"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn new_app_definition_catches_a_defect_after_editing() {
    let Some(b) = base() else { return };
    let d = tmp("edit");
    assert!(scaffold("ledger", &d, &b).status.success());
    let root = d.join("bin-concept-ledger");
    let gp = root.join("inputs/erd.graph.json");
    let mut g = read_json(&gp);
    let n0 = g["nodes"][0]["id"].clone();
    let n1 = g["nodes"][1]["id"].clone();
    g["edges"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id": "e.leak", "v": "WRITE_PUBLIC", "from": n0, "to": n1}));
    std::fs::write(&gp, serde_json::to_vec_pretty(&g).unwrap()).unwrap();
    let run = suite::run(&suite::SuiteInput {
        app: "ledger".into(),
        docs: root.join("docs"),
        graph: Some(gp),
        letter: Some(root.join("inputs/letter.lines.json")),
        sources_dir: Some(root.join("inputs/sources")),
        ..Default::default()
    })
    .unwrap();
    let failed = |id: &str| -> Vec<String> {
        run.report["circuits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["circuit"] == id)
            .unwrap()["failed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(failed("m2.ban.scan"), vec!["C-BN1"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn baseline_app_keeps_like_app_scaffold_and_skips_starter() {
    let Some(b) = base() else { return };
    let d = tmp("desk");
    let out = scaffold("desk", &d, &b);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let root = d.join("bin-concept-desk");
    assert!(!root.join("docs/out/mode2").exists());
    assert_eq!(
        std::fs::read(root.join("inputs/erd.graph.json")).unwrap(),
        std::fs::read(b.join("desk/docs/graph.json")).unwrap()
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn refuses_to_scaffold_inside_the_baseline() {
    let Some(b) = base() else { return };
    let out = scaffold("ledger", &b, &b);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("read-only baseline"));
}
