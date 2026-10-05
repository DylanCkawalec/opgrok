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
        .arg("--registry")
        .arg(test_registry())
        .env("SUPERGROK_REPO", &repo)
        .current_dir(&repo)
        .output()
        .expect("run gate")
}

/// The real registry plus fixture apps `ledger` (999) and `prior-art` (998), so the identity
/// guard has an entry for the test app (`concept new` needs a registry id).
fn test_registry() -> PathBuf {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut v = read_json(&repo.join("plans/tracn-100-registry.json"));
    let apps = v["apps"].as_array_mut().unwrap();
    apps.push(serde_json::json!({"id": 999, "slug": "ledger", "app": "Ledger", "full_name": "Ledger (test fixture)"}));
    apps.push(serde_json::json!({"id": 998, "slug": "prior-art", "app": "Prior Art", "full_name": "Prior Art (test fixture)"}));
    let p = std::env::temp_dir().join(format!("opgrok-test-registry-{}.json", std::process::id()));
    std::fs::write(&p, serde_json::to_vec(&v).unwrap()).unwrap();
    p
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

#[test]
fn identity_guard_refuses_collisions_and_records_identity() {
    let Some(b) = base() else { return };
    // prior-art: its own registry entry (998), but the slug is the Prior-art-plan-concept pack.
    let d = tmp("collide");
    let out = scaffold("prior-art", &d, &b);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(err.contains("identity refused") && err.contains("Prior-art-plan-concept"), "{err}");
    // ledger with another app's display name.
    let out = scaffold_with("ledger", &d, &b, &["--display-name", "Desk Note"], &[]);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success());
    assert!(err.contains("registry 3 `desk`") && err.contains("Desk-note-concept"), "{err}");
    // ledger claiming desk's registry id.
    let out = scaffold_with("ledger", &d, &b, &["--registry-id", "3"], &[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("registry id 3 is `desk`"));
    // an app with no registry entry at all.
    let out = scaffold("nosuchapp", &d, &b);
    assert!(String::from_utf8_lossy(&out.stderr).contains("no registry id"));
    // a clean scaffold records the identity.
    assert!(scaffold("ledger", &d, &b).status.success());
    let meta = read_json(&d.join("bin-concept-ledger/CONCEPT.json"));
    assert_eq!(meta["identity"]["registry_id"], 999);
    assert_eq!(meta["identity"]["display_name"], "Ledger");
    assert_eq!(meta["identity"]["kind"], "new-concept");
    // a second app with the same display name, into the same root, collides with the folder.
    let out = scaffold_with("prior-art", &d, &b, &["--display-name", "Ledger"], &[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("matches existing folder"));
    let _ = std::fs::remove_dir_all(&d);
}

// ---- G2/G5/G6/G8 starter docs (scaffold_extras) ----

fn scaffold_with(
    app: &str,
    into: &Path,
    base: &Path,
    extra: &[&str],
    env: &[(&str, &str)],
) -> std::process::Output {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut c = Command::new(env!("CARGO_BIN_EXE_opgrok-mode-gate"));
    c.args(["concept", "new", app, "--baseline"])
        .arg(base)
        .arg("--into")
        .arg(into)
        .arg("--registry")
        .arg(test_registry())
        .args(extra)
        .env("SUPERGROK_REPO", &repo)
        .current_dir(&repo);
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().expect("run gate")
}

fn standards() -> Option<PathBuf> {
    let s = PathBuf::from("/workspace/bot/supervision/standards");
    let py = Command::new("python3").arg("--version").output().ok()?;
    (py.status.success()
        && s.join("check_mapping.py").is_file()
        && s.join("PIPE-FIT.template.md").is_file())
    .then_some(s)
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn new_app_gets_mapping_pipefit_reuse_shelfbans_judges_and_catalog() {
    let (Some(b), Some(st)) = (base(), standards()) else {
        return;
    };
    let d = tmp("extras");
    let out = scaffold_with(
        "ledger",
        &d,
        &b,
        &[
            "--mapped-at",
            "2026-10-04",
            "--standards",
            st.to_str().unwrap(),
        ],
        &[],
    );
    let msg = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{msg}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        msg.contains("MAPPING: docs/pcvc/MAPPING.json from tools/mapping_skeleton.py"),
        "{msg}"
    );
    let root = d.join("bin-concept-ledger");
    // (a) MAPPING: v2 skeleton, dated by the argument, TODO rows make check_mapping FAIL.
    let m = read_json(&root.join("docs/pcvc/MAPPING.json"));
    assert_eq!(m["concept"]["mappedAt"], "2026-10-04");
    assert_eq!(m["concept"]["appId"], "tracn.ledger");
    assert!(m["concept"]["typeSource"]
        .as_str()
        .unwrap()
        .ends_with("bin-concept-ledger/docs/schemas/graph.schema.json"));
    assert!(
        !root.join("docs/pcvc/.types-stage").exists(),
        "staging dir removed"
    );
    let rows: Vec<&Value> = ["nodes", "relations", "properties"]
        .iter()
        .flat_map(|k| m[*k].as_array().unwrap())
        .collect();
    assert!(rows.iter().any(|r| r["status"] == "TODO-judgment"));
    assert!(rows
        .iter()
        .any(|r| r["notes"].as_str().unwrap_or("").starts_with("generator:")));
    let chk = Command::new("python3")
        .arg(st.join("check_mapping.py"))
        .arg(root.join("docs/pcvc/MAPPING.json"))
        .arg("--types")
        .arg(root.join("docs/schemas/graph.schema.json"))
        .output()
        .unwrap();
    assert!(
        !chk.status.success(),
        "a skeleton with TODO-judgment rows must fail the checker"
    );
    // (b) PIPE-FIT from the template: §4 from MAPPING, §7 concept row, §8 TODO (no `new` rows).
    let pf = read(&root.join("docs/PIPE-FIT.md"));
    assert!(pf.starts_with("<!-- SCAFFOLD-STUB"));
    assert!(pf.contains("# PIPE-FIT — bin-concept-ledger (`tracn.ledger`)"));
    assert!(pf.contains("| `node:subject` | `subjectId` |"), "{pf}");
    assert!(pf.contains("| concept `tracn.ledger` (MAPPING `pcvc_impact`)"));
    assert!(pf.contains("## 8. Open deltas (production vs design; not a fix plan)\n1. TODO-fill: no MAPPING row names definition `new`"));
    assert!(pf.contains("- Status: TODO-fill"));
    // (c) IMPLEMENTATION: 5 reuse rows, 29 interfaceTable rows, all missing from the stub OpenAPI.
    let im = read(&root.join("docs/IMPLEMENTATION.md"));
    for r in 1..=5 {
        assert!(im.contains(&format!("| R{r} |")), "{im}");
    }
    assert!(im.contains("| K29 | POST | `/mcp` | `mcp` |"));
    assert!(!im.contains("| K30 |"));
    assert!(im.contains("| K14 | POST | `/api/ledger/rooms/:id/answer` | `answerSave` | yes (expectedCcv) | no | TODO-justify"));
    assert!(im.contains("Matched 0 of 29"));
    // G6 wording: 29 routes in total, /health and /mcp included (never "29 plus ...").
    assert!(im.contains("has 29 routes in total, including `GET /health` and `POST /mcp` (27 under `/api/ledger`)"), "{im}");
    assert!(!im.contains("plus `GET /health`"));
    // Idempotency-Key / 428 are a proposed gap, never claimed as reused from room-kernel.
    assert!(im.contains("| G1 | Idempotency-Key replay"));
    assert!(im.contains("no: **proposed gap**"));
    // (d) shelfBans proposal from bans.json (+ forbiddenRelations), flagged while bans.json is a stub.
    let sb = read_json(&root.join("docs/pcvc/SHELF-BANS.proposal.json"));
    assert_eq!(sb["appId"], "tracn.ledger");
    assert_eq!(sb["verbs"][0], "WRITE_PUBLIC");
    assert!(sb["review"].as_str().unwrap().starts_with("TODO-fill"));
    // (e) JUDGES + catalog stub (question callback v1.1, kernel answer route).
    let j = read(&root.join("docs/JUDGES.md"));
    assert!(
        j.contains("# JUDGES: ledger")
            && j.contains("## Run 1: 2026-10-04 PT, commit TODO-fill")
            && !j.contains("{{")
    );
    let q = read_json(&root.join("docs/schemas/questions.catalog.json"));
    assert_eq!(q["spec"], "supergrok-tracn.question-callback.v1.1");
    assert_eq!(
        q["questions"][0]["route"]["path"],
        "/api/ledger/rooms/:id/answer"
    );
    assert_eq!(q["questions"][0]["route"]["operationId"], "answerSave");
    // TODO markers are listed and make the parity Q6 scan fail (it scans for these tokens).
    let todo = read(&root.join("SCAFFOLD-TODO.md"));
    assert!(todo.contains("## Standards docs (G2, G5, G6, G8)"));
    for f in [
        "docs/PIPE-FIT.md",
        "docs/IMPLEMENTATION.md",
        "docs/JUDGES.md",
        "docs/pcvc/MAPPING.json",
        "docs/pcvc/SHELF-BANS.proposal.json",
        "docs/schemas/questions.catalog.json",
    ] {
        let t = read(&root.join(f));
        assert!(
            ["TODO-fill", "TODO-justify", "TODO-judgment"]
                .iter()
                .any(|m| t.contains(m)),
            "{f} has no TODO marker"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn extras_are_deterministic() {
    let (Some(b), Some(st)) = (base(), standards()) else {
        return;
    };
    let d = tmp("det");
    let files = [
        "docs/pcvc/MAPPING.json",
        "docs/PIPE-FIT.md",
        "docs/IMPLEMENTATION.md",
        "docs/pcvc/SHELF-BANS.proposal.json",
        "docs/JUDGES.md",
        "docs/schemas/questions.catalog.json",
        "SCAFFOLD-TODO.md",
    ];
    let args = [
        "--mapped-at",
        "2026-10-04",
        "--standards",
        st.to_str().unwrap(),
    ];
    assert!(scaffold_with("ledger", &d, &b, &args, &[]).status.success());
    let first: Vec<Vec<u8>> = files
        .iter()
        .map(|f| std::fs::read(d.join("bin-concept-ledger").join(f)).unwrap())
        .collect();
    std::fs::remove_dir_all(d.join("bin-concept-ledger")).unwrap();
    assert!(scaffold_with("ledger", &d, &b, &args, &[]).status.success());
    for (f, a) in files.iter().zip(first) {
        assert_eq!(
            std::fs::read(d.join("bin-concept-ledger").join(f)).unwrap(),
            a,
            "{f} differs between two runs"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn mapping_is_skipped_with_a_todo_line_without_date_python_or_standards() {
    let Some(b) = base() else { return };
    let st = standards();
    let cases: Vec<(&str, Vec<String>, Vec<(&str, &str)>, &str)> = vec![
        (
            "nodate",
            st.iter()
                .flat_map(|s| ["--standards".to_string(), s.display().to_string()])
                .collect(),
            vec![],
            "no --mapped-at",
        ),
        (
            "nostd",
            vec![
                "--mapped-at".into(),
                "2026-10-04".into(),
                "--standards".into(),
                "/nonexistent/standards".into(),
            ],
            vec![],
            "has no check_mapping.py",
        ),
        (
            "nopy",
            vec!["--mapped-at".into(), "2026-10-04".into()],
            vec![("OPGROK_PYTHON", "/nonexistent/python3")],
            "not runnable",
        ),
    ];
    for (tag, args, env, why) in cases {
        let d = tmp(tag);
        let a: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = scaffold_with("ledger", &d, &b, &a, &env);
        let msg = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{tag}: {msg}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let root = d.join("bin-concept-ledger");
        assert!(!root.join("docs/pcvc/MAPPING.json").exists(), "{tag}");
        assert!(
            msg.contains("MAPPING: skipped") && msg.contains(why),
            "{tag}: {msg}"
        );
        let todo = read(&root.join("SCAFFOLD-TODO.md"));
        assert!(
            todo.contains("- TODO-fill: docs/pcvc/MAPPING.json was not generated"),
            "{tag}: {todo}"
        );
        // Everything that does not need python still lands.
        assert!(
            root.join("docs/IMPLEMENTATION.md").is_file() && root.join("docs/JUDGES.md").is_file(),
            "{tag}"
        );
        assert_eq!(
            root.join("docs/PIPE-FIT.md").is_file(),
            tag != "nostd",
            "{tag}"
        );
        if tag == "nostd" {
            assert!(
                todo.contains("TODO-fill: docs/PIPE-FIT.md not generated"),
                "{todo}"
            );
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn bad_mapped_at_is_refused() {
    let Some(b) = base() else { return };
    let d = tmp("baddate");
    let out = scaffold_with("ledger", &d, &b, &["--mapped-at", "Oct 4"], &[]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("expected YYYY-MM-DD"));
    let _ = std::fs::remove_dir_all(&d);
}
