//! `opgrok-mode-gate concept …` — scaffold and pin bin-concepts from the read-only
//! APPENDIX baseline.
//!
//! * `concept new <APP> --baseline <APPENDIX> [--registry-id N] [--display-name NAME] [--registry FILE] [--roadmap FILE] [--like <app>] [--into <dir>]` creates
//!   `<dir>/bin-concept-<APP>/` (default dir: `<repo>/concepts`) whose `docs/` mirrors every
//!   path of `APPENDIX/<like>/docs/`, plus the binary docs, `inputs/`, `crate/` and a
//!   pinned `CONCEPT.json`. Text docs become marked stubs (`SCAFFOLD-STUB`); media and
//!   build outputs are listed in `SCAFFOLD-TODO.md`, not faked. The APPENDIX parity check fails Q6 until
//!   every stub is real content.
//!   A new concept also gets the G2/G5/G6/G8 starter docs (`scaffold_extras`): MAPPING.json
//!   (`--mapped-at`, `--carry`, `--standards`), PIPE-FIT.md, IMPLEMENTATION.md (Reuse +
//!   interface diff), a shelfBans proposal, JUDGES.md and a questions.catalog.json stub.
//! * `concept derive <concept-dir> pipe-fit|shelf-bans|interfaces` re-derives one of those
//!   pieces from the concept's current files, to stdout.
//! * `concept pin <concept-dir> --baseline <APPENDIX>` re-pins the baseline layout and the
//!   hashes of baseline files the concept copied.
//! * `concept layout --baseline <APPENDIX> [--write]` derives the canonical layout and
//!   (with `--write`) stores it in `concepts/bin-concept-template/LAYOUT.json`.
//!
//! The baseline is only ever read (`artifact::baseline`). Every write is refused if it
//! resolves inside the baseline.

use crate::identity;
use crate::scaffold_extras as extras;
use opgrok_circuit_artifact::baseline::{self, TreeEntry};
use opgrok_circuit_artifact::sha256_tag;
use opgrok_mode2_runtime::s0::{starter as s0starter, suite as s0suite};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const CONCEPT_SPEC: &str = "supergrok-tracn.concept.v1";
pub const NEW_USAGE: &str = "usage: concept new <APP> --baseline <APPENDIX> [--registry-id N] [--display-name NAME] [--registry FILE] [--roadmap FILE] [--like <app>] [--into <dir>] [--mapped-at YYYY-MM-DD] [--standards <dir>] [--carry <MAPPING.json>]...";
/// Binary docs every concept adds in `docs/schemas/` beyond the APPENDIX layout.
pub const BINARY_DOCS: &[&str] = &[
    "schemas/BINARY.md",
    "schemas/intake.schema.json",
    "schemas/question.schema.json",
    "schemas/probe-routing.json",
    "schemas/claim-certificate.schema.json",
    "schemas/prediction.schema.json",
    "schemas/envelope.schema.json",
];
/// (copy in concept docs/schemas, source in modes/schemas). Kept in sync by gate R13.
pub const SCHEMA_COPIES: &[(&str, &str)] = &[
    ("claim-certificate.schema.json", "certificate.schema.json"),
    ("prediction.schema.json", "prediction.schema.json"),
    ("envelope.schema.json", "envelope.schema.json"),
    ("intake.schema.json", "intake.schema.json"),
    ("certificate.schema.json", "pack-certificate.schema.json"),
];

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter()
        .position(|a| a == k)
        .and_then(|i| args.get(i + 1).cloned())
}

fn canon_ancestor(p: &Path) -> PathBuf {
    let mut cur = p.to_path_buf();
    let mut tail = Vec::new();
    loop {
        if let Ok(c) = cur.canonicalize() {
            let mut c = c;
            for t in tail.iter().rev() {
                c.push(t);
            }
            return c;
        }
        match (cur.file_name().map(|n| n.to_os_string()), cur.parent()) {
            (Some(n), Some(par)) => {
                tail.push(n);
                cur = par.to_path_buf();
            }
            _ => return p.to_path_buf(),
        }
    }
}

struct Writer {
    baseline: PathBuf,
    written: Vec<String>,
}

impl Writer {
    fn put(&mut self, root: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
        let p = root.join(rel);
        if canon_ancestor(&p).starts_with(canon_ancestor(&self.baseline)) {
            return Err(format!(
                "refusing to write {} inside the read-only baseline",
                p.display()
            ));
        }
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
        }
        std::fs::write(&p, bytes).map_err(|e| format!("write {}: {e}", p.display()))?;
        self.written.push(rel.to_string());
        Ok(())
    }
    fn dir(&mut self, root: &Path, rel: &str) -> Result<(), String> {
        let p = root.join(rel);
        if canon_ancestor(&p).starts_with(canon_ancestor(&self.baseline)) {
            return Err(format!(
                "refusing to create {} inside the read-only baseline",
                p.display()
            ));
        }
        std::fs::create_dir_all(&p).map_err(|e| format!("mkdir {}: {e}", p.display()))
    }
}

/// The canonical layout: the docs path set shared by the most baseline apps.
/// (apps sharing the layout, canonical path set, paths per app)
pub type CanonicalLayout = (Vec<String>, BTreeSet<String>, BTreeMap<String, Vec<String>>);

pub fn canonical_layout(base: &Path) -> Result<CanonicalLayout, String> {
    let apps = baseline::list_apps(base).map_err(|e| e.to_string())?;
    let mut groups: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
    for a in &apps {
        let paths: Vec<String> = baseline::app_paths(base, a)
            .map_err(|e| e.to_string())?
            .into_iter()
            .collect();
        groups.entry(paths).or_default().push(a.clone());
    }
    let (paths, members) = groups
        .iter()
        .max_by(|a, b| a.1.len().cmp(&b.1.len()).then(b.1.cmp(a.1)))
        .ok_or("baseline has no apps")?;
    let per_app: BTreeMap<String, Vec<String>> = groups
        .iter()
        .flat_map(|(p, apps)| apps.iter().map(move |a| (a.clone(), p.clone())))
        .collect();
    Ok((members.clone(), paths.iter().cloned().collect(), per_app))
}

pub fn pin_block(base: &Path, app: &str) -> Result<Value, String> {
    let t = baseline::list_tree(&base.join(app).join("docs"))
        .map_err(|e| format!("baseline app {app}: {e}"))?;
    Ok(json!({
        "app": app,
        "source": format!("APPENDIX/{app}/docs"),
        "access": "read-only",
        "tree_sha256": baseline::tree_sha256(&t),
        "files": t.iter().filter(|e| !e.is_dir).count(),
        "dirs": t.iter().filter(|e| e.is_dir).count(),
        "ignored": ["._* (AppleDouble)", ".DS_Store"],
        "paths": t.iter().map(|e| e.path.clone()).collect::<Vec<_>>(),
    }))
}

fn headings(md: &str) -> Vec<String> {
    md.lines()
        .filter(|l| l.starts_with('#'))
        .map(String::from)
        .collect()
}

fn ext(p: &str) -> String {
    Path::new(p)
        .extension()
        .map(|x| x.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn default_route(origin: &str) -> Value {
    let order: &[&str] = match origin {
        "owner" => &["core-memory", "owner-note"],
        "public" => &[
            "core-memory",
            "m1-certificate",
            "external-source",
            "owner-note",
        ],
        _ => &[
            "core-memory",
            "m1-certificate",
            "m2-compute",
            "external-source",
            "owner-note",
            "m3-generation",
        ],
    };
    json!({"order": order, "claims": [], "generated_may_save": false})
}

pub fn new_concept(repo: &Path, args: &[String]) -> Result<String, String> {
    let app = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .ok_or(NEW_USAGE)?
        .to_string();
    if !app
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        || app.is_empty()
    {
        return Err(format!("APP `{app}` must be [a-z0-9-]+"));
    }
    let base = PathBuf::from(
        arg(args, "--baseline").ok_or("--baseline <APPENDIX> is required (read-only reference)")?,
    );
    let into = arg(args, "--into")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join("concepts"));
    let template = repo.join("concepts/bin-concept-template");
    let concept = format!("bin-concept-{app}");
    let root = into.join(&concept);
    if root.exists() {
        return Err(format!("{} already exists", root.display()));
    }
    if canon_ancestor(&root).starts_with(canon_ancestor(&base)) {
        return Err(format!(
            "refusing to scaffold {} inside the read-only baseline",
            root.display()
        ));
    }
    let apps = baseline::list_apps(&base).map_err(|e| e.to_string())?;
    let (canon_apps, _, _) = canonical_layout(&base)?;
    // Identity + collision guard (tools/agentkit/identity.py is the gates-side twin).
    let reg_path = arg(args, "--registry")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo.join("plans/tracn-100-registry.json"));
    let registry = identity::load_registry(&reg_path)?;
    let registry_id = match arg(args, "--registry-id") {
        Some(s) => Some(
            s.parse::<i64>()
                .map_err(|_| format!("--registry-id {s}: expected an integer"))?,
        ),
        None => registry.iter().find(|e| e.slug == app).map(|e| e.id),
    };
    let entry = registry_id.and_then(|id| registry.iter().find(|e| e.id == id));
    let display = arg(args, "--display-name")
        .or_else(|| entry.map(|e| e.app.clone()))
        .unwrap_or_default();
    let mut roadmaps: Vec<PathBuf> = arg(args, "--roadmap").map(PathBuf::from).into_iter().collect();
    roadmaps.push(repo.join("plans/01-bin-concept-roadmap.md"));
    roadmaps.push(repo.join("../plans/01-bin-concept-roadmap.md"));
    let (packs, _) = identity::load_packs(&roadmaps);
    let mut roots = vec![into.clone()];
    let repo_concepts = repo.join("concepts");
    if canon_ancestor(&into) != canon_ancestor(&repo_concepts) {
        // a scratch --into still may not reuse an identity that a real concept already has
        // under another slug; same-slug rebuilds in scratch dirs are allowed.
        roots.push(repo_concepts.clone());
    }
    let mut conflicts = identity::collisions(&app, &display, registry_id, &registry, &roots[..1], &packs);
    if roots.len() > 1 {
        conflicts.extend(
            identity::collisions(&app, &display, registry_id, &registry, &roots[1..], &packs)
                .into_iter()
                .filter(|c| c.contains("matches existing folder") && !c.ends_with(&format!("bin-concept-{app}"))),
        );
    }
    if display.is_empty() {
        conflicts.push("no display name (pass --display-name)".into());
    }
    if !conflicts.is_empty() {
        return Err(format!(
            "concept new {app}: identity refused ({} conflict(s)):\n  - {}",
            conflicts.len(),
            conflicts.join("\n  - ")
        ));
    }
    let like = match arg(args, "--like") {
        Some(l) => l,
        None if apps.contains(&app) => app.clone(),
        None => canon_apps.first().cloned().ok_or("no canonical app")?,
    };
    if !apps.contains(&like) {
        return Err(format!(
            "--like {like}: no APPENDIX/{like}/docs in the baseline"
        ));
    }
    let same_app = like == app;
    let tree: Vec<TreeEntry> =
        baseline::list_tree(&base.join(&like).join("docs")).map_err(|e| e.to_string())?;
    let out_top: BTreeSet<String> = tree
        .iter()
        .filter_map(|e| {
            e.path
                .strip_prefix("out/")
                .filter(|r| !r.contains('/'))
                .map(String::from)
        })
        .collect();
    let mut w = Writer {
        baseline: base.clone(),
        written: Vec::new(),
    };
    let mut stubs = Vec::new();
    let mut to_build = Vec::new();
    let mut media = Vec::new();
    let mut copied = Vec::new();
    // A NEW app (not one of the baseline apps) gets the generic S0 starter definition
    // (grammar, collapse keys, bans, probes, slots, guide, API list) instead of header-only
    // stubs, so every Mode 2 circuit has a real app definition to run against.
    let starter_defs: Vec<(String, Vec<u8>)> = if same_app {
        Vec::new()
    } else {
        s0starter::definition_files(&app)
    };
    let mut starter_written: BTreeSet<String> = BTreeSet::new();
    let stub_line = |p: &str| {
        format!("SCAFFOLD-STUB: mirrors APPENDIX/{like}/docs/{p} (structure only; the baseline is a read-only reference). Replace with {concept}'s own content.")
    };
    for e in &tree {
        let rel = format!("docs/{}", e.path);
        if e.is_dir {
            w.dir(&root, &rel)?;
            continue;
        }
        let x = ext(&e.path);
        let built = (e.path.starts_with("out/") && x != "md")
            || (!e.path.contains('/') && out_top.contains(&e.path));
        if built {
            to_build.push(e.path.clone());
            continue;
        }
        let src = base.join(&like).join("docs").join(&e.path);
        if let Some((_, b)) = starter_defs.iter().find(|(p, _)| p == &e.path) {
            w.put(&root, &rel, b)?;
            starter_written.insert(e.path.clone());
            stubs.push(e.path.clone());
            continue;
        }
        if same_app && e.path.starts_with("schemas/") && (x == "json" || x == "csv") {
            let b = std::fs::read(&src).map_err(|err| err.to_string())?;
            w.put(&root, &rel, &b)?;
            copied.push(json!({"path": rel, "from": format!("APPENDIX/{like}/docs/{}", e.path), "sha256": sha256_tag(&b)}));
            continue;
        }
        let body = match x.as_str() {
            "md" => {
                let t = std::fs::read_to_string(&src).unwrap_or_default();
                let mut s = format!("<!-- {} -->\n\n", stub_line(&e.path));
                let hs = headings(&t);
                if hs.is_empty() {
                    s.push_str(&format!("# {} — {concept}\n", e.path));
                }
                for h in hs {
                    s.push_str(&format!("{h}\n\n_SCAFFOLD-STUB_\n\n"));
                }
                s
            }
            "txt" => format!("{}\n", stub_line(&e.path)),
            "yaml" | "yml" => format!("# {}\nopenapi: 3.1.0\ninfo:\n  title: {concept}\n  version: 0.0.1\npaths: {{}}\n", stub_line(&e.path)),
            "html" => format!("<!doctype html>\n<!-- {} -->\n<html><head><meta charset=\"utf-8\"><title>{concept}</title></head><body><p>SCAFFOLD-STUB</p></body></html>\n", stub_line(&e.path)),
            "csv" => {
                let t = std::fs::read_to_string(&src).unwrap_or_default();
                format!("{}\n", t.lines().next().unwrap_or(""))
            }
            "json" => format!("{{\n  \"$comment\": \"{}\"\n}}\n", stub_line(&e.path)),
            _ => {
                media.push(e.path.clone());
                continue;
            }
        };
        w.put(&root, &rel, body.as_bytes())?;
        stubs.push(e.path.clone());
    }
    for (p, b) in &starter_defs {
        if !starter_written.contains(p) {
            w.put(&root, &format!("docs/{p}"), b)?;
            stubs.push(p.clone());
        }
    }
    // binary docs
    for (copy, src) in SCHEMA_COPIES {
        let b = std::fs::read(repo.join("modes/schemas").join(src))
            .map_err(|e| format!("modes/schemas/{src}: {e}"))?;
        w.put(&root, &format!("docs/schemas/{copy}"), &b)?;
    }
    let q = std::fs::read(template.join("docs/schemas/question.schema.json"))
        .map_err(|e| format!("template question.schema.json: {e}"))?;
    w.put(&root, "docs/schemas/question.schema.json", &q)?;
    let probes: Vec<Value> = std::fs::read(root.join("docs/schemas/probes.catalog.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| v["probes"].as_array().cloned())
        .unwrap_or_default();
    let routes: Vec<Value> = probes
        .iter()
        .map(|p| {
            let mut r = default_route(p["origin"].as_str().unwrap_or("either"));
            r["probe_id"] = p["id"].clone();
            r
        })
        .collect();
    let routing = json!({
        "spec": "supergrok-tracn.probe-routing.v1",
        "concept": concept,
        "$comment": "SCAFFOLD-STUB: default order by probe origin (owner -> core memory, owner note; public -> + Mode 1, external; either -> full order, Mode 3 last and never saved). Review every probe and name the intake claims that certify it.",
        "order": ["core-memory", "m1-certificate", "m2-compute", "external-source", "owner-note", "m3-generation"],
        "routes": routes,
    });
    w.put(
        &root,
        "docs/schemas/probe-routing.json",
        (serde_json::to_string_pretty(&routing).unwrap() + "\n").as_bytes(),
    )?;
    // The concept's own graph schema (the baseline copy for a baseline app, the starter
    // for a new app; a header-only stub falls back to the like-app's).
    let gs: Value = std::fs::read(root.join("docs/schemas/graph.schema.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .filter(|v| v.get("nodeKinds").is_some())
        .or_else(|| {
            std::fs::read(base.join(&like).join("docs/schemas/graph.schema.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
        })
        .unwrap_or(Value::Null);
    let list = |k: &str| {
        gs[k]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_else(|| "(none in baseline)".into())
    };
    let tmpl = std::fs::read_to_string(template.join("docs/schemas/BINARY.md.tmpl"))
        .map_err(|e| format!("template BINARY.md.tmpl: {e}"))?;
    let fill = |s: &str| {
        s.replace("{{APP}}", &app)
            .replace("{{CONCEPT}}", &concept)
            .replace("{{LIKE}}", &like)
            .replace("{{CRATE}}", &format!("opgrok-concept-{app}"))
            .replace("{{NODE_KINDS}}", &list("nodeKinds"))
            .replace("{{EDGE_VERBS}}", &list("edgeVerbs"))
            .replace("{{PROBE_COUNT}}", &probes.len().to_string())
    };
    w.put(&root, "docs/schemas/BINARY.md", fill(&tmpl).as_bytes())?;
    // inputs + crate
    let feeds = std::fs::read(template.join("inputs/feeds.json")).map_err(|e| e.to_string())?;
    w.put(&root, "inputs/feeds.json", &feeds)?;
    let intake = json!({"spec": "supergrok-tracn.intake.v1", "intake_id": format!("{app}-intake-001"), "observed_at": "1970-01-01T00:00:00Z", "graph": "erd.graph.json", "claims": []});
    w.put(
        &root,
        "inputs/intake.json",
        (serde_json::to_string_pretty(&intake).unwrap() + "\n").as_bytes(),
    )?;
    if !same_app {
        for (rel, b) in s0starter::input_files(&app) {
            w.put(&root, &rel, &b)?;
        }
    } else if let Ok(g) = std::fs::read(base.join(&like).join("docs/graph.json")) {
        w.put(&root, "inputs/erd.graph.json", &g)?;
        copied.push(json!({"path": "inputs/erd.graph.json", "from": format!("APPENDIX/{like}/docs/graph.json"), "sha256": sha256_tag(&g)}));
    }
    for (t, dst) in [
        ("crate/Cargo.toml.tmpl", "crate/Cargo.toml"),
        ("crate/src/main.rs.tmpl", "crate/src/main.rs"),
    ] {
        let s =
            std::fs::read_to_string(template.join(t)).map_err(|e| format!("template {t}: {e}"))?;
        w.put(&root, dst, fill(&s).as_bytes())?;
    }
    let meta = json!({
        "spec": CONCEPT_SPEC,
        "concept": concept,
        "app": app,
        "app_id": format!("tracn.{app}"),
        "status": "scaffold",
        "binary": {"crate": format!("opgrok-concept-{app}"), "name": concept, "mode": "mode1", "path": "crate"},
        "layout": {"root": "concepts/", "docs": "docs/ mirrors APPENDIX/<app>/docs/ path for path; inputs/ and crate/ are concept-only and never proposed"},
        "baseline": pin_block(&base, &like)?,
        "copied_from_baseline": copied,
        "extra_binary_docs": BINARY_DOCS,
        "scaffolded_from": {"template": "concepts/bin-concept-template", "like": like},
        "identity": {
            "registry_id": registry_id,
            "slug": app,
            "display_name": display,
            "kind": if apps.contains(&app) { "parity-rebuild" } else { "new-concept" },
            "baseline": if apps.contains(&app) { format!("APPENDIX/{app}") } else { format!("none (layout from APPENDIX/{like})") },
            "source_pack": packs.iter().find(|(_, o)| o == &app).map(|(n, _)| n.clone()),
        },
    });
    w.put(
        &root,
        "CONCEPT.json",
        (serde_json::to_string_pretty(&meta).unwrap() + "\n").as_bytes(),
    )?;
    // G2/G5/G6/G8 starter docs (MAPPING, PIPE-FIT, IMPLEMENTATION, shelfBans, JUDGES, catalog stub).
    let mapped_at = arg(args, "--mapped-at");
    if let Some(d) = &mapped_at {
        if !extras::valid_date(d) {
            return Err(format!("--mapped-at {d}: expected YYYY-MM-DD"));
        }
    }
    let mut carry: Vec<PathBuf> = args
        .iter()
        .enumerate()
        .filter(|(_, a)| *a == "--carry")
        .filter_map(|(i, _)| args.get(i + 1).map(PathBuf::from))
        .collect();
    if carry.is_empty() && repo.join(extras::UPDATE_MAPPING).is_file() {
        carry.push(repo.join(extras::UPDATE_MAPPING));
    }
    let opts = extras::Opts {
        mapped_at,
        standards: arg(args, "--standards")
            .or_else(|| std::env::var("TRACN_STANDARDS").ok())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(extras::DEFAULT_STANDARDS)),
        python: std::env::var("OPGROK_PYTHON").unwrap_or_else(|_| "python3".into()),
        carry,
    };
    let ex = extras::generate(repo, &root, &app, &concept, &like, &opts);
    for (rel, b) in &ex.files {
        w.put(&root, rel, b)?;
    }
    w.written.extend(ex.written_by_tools.iter().cloned());
    let mut todo = format!("# {concept} — scaffold TODO\n\nGenerated by `opgrok-mode-gate concept new {app}` from the read-only layout of `APPENDIX/{like}/docs/`. The APPENDIX parity check (`opgrok-m4 verify`) reports APPENDIX parity NOT READY while this file exists (check Q6).\n\n");
    todo.push_str(&format!("1. Add `concepts/{concept}/crate` to `members` and `default-members` in the root `Cargo.toml`.\n2. Write the `build` command (model: `concepts/bin-concept-desk/crate/src/main.rs`).\n3. Replace every SCAFFOLD-STUB.\n4. Delete this file and run `opgrok-m4 verify concepts/{concept} --baseline <APPENDIX>`.\n\n"));
    todo.push_str("## Standards docs (G2, G5, G6, G8)\n\nThe APPENDIX parity check Q6 fails while any TODO-fill, TODO-justify, TODO-judgment or SCAFFOLD-STUB marker is left in docs/.\n\n");
    for t in &ex.todo {
        todo.push_str(&format!("- {t}\n"));
    }
    todo.push('\n');
    todo.push_str(&format!("## Stubs to write ({})\n\n", stubs.len()));
    for s in &stubs {
        todo.push_str(&format!("- docs/{s}\n"));
    }
    todo.push_str(&format!(
        "\n## Produced by the concept binary's build ({})\n\n",
        to_build.len()
    ));
    for s in &to_build {
        todo.push_str(&format!("- docs/{s}\n"));
    }
    todo.push_str(&format!(
        "\n## Media to make for real, not copied ({})\n\n",
        media.len()
    ));
    for s in &media {
        todo.push_str(&format!("- docs/{s}\n"));
    }
    // Mode 2 circuits against the new definition (the starter ERD, letter lines and
    // source bytes), written to docs/out/mode2/ (a build output, never promoted).
    let mut suite_line = String::new();
    if !same_app {
        let run = mode2_suite(&root, &app)?;
        let dir = root.join("docs/out/mode2");
        for f in s0suite::write(&run, &dir)? {
            w.written
                .push(f.strip_prefix(&root).unwrap_or(&f).display().to_string());
        }
        let failed: Vec<String> = run.report["circuits"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["verdict"] != "PASS")
            .map(|c| format!("{} {}", c["circuit"].as_str().unwrap_or(""), c["failed"]))
            .collect();
        todo.push_str(&format!(
            "\n## Mode 2 circuits on the starter definition\n\n`opgrok-m2 suite --docs docs --app {app} --graph inputs/erd.graph.json --letter inputs/letter.lines.json --sources inputs/sources` -> {}/{} PASS (docs/out/mode2/SUITE.json). Rerun it after every edit to the definition or the ERD.\n",
            run.report["pass"], run.report["total"]
        ));
        suite_line = format!(
            "mode2 suite on the starter definition: {}/{} circuits PASS{}\n",
            run.report["pass"],
            run.report["total"],
            if failed.is_empty() {
                String::new()
            } else {
                format!(" (failing: {})", failed.join("; "))
            }
        );
    }
    w.put(&root, "SCAFFOLD-TODO.md", todo.as_bytes())?;
    let from = if same_app {
        format!("APPENDIX/{like}/docs (read-only)")
    } else {
        format!(
            "the layout of APPENDIX/{like}/docs (read-only) + the generic S0 starter definition"
        )
    };
    let extras_lines: String = ex.summary.iter().flat_map(|l| [l.as_str(), "\n"]).collect();
    Ok(format!("scaffolded {} from {from}: {} files written, {} stubs, {} build outputs and {} media files left to produce; see SCAFFOLD-TODO.md\n{suite_line}{extras_lines}",
        root.display(), w.written.len(), stubs.len(), to_build.len(), media.len()))
}

/// Run every S0 Mode 2 circuit against a concept's own definition and inputs.
pub fn mode2_suite(root: &Path, app: &str) -> Result<s0suite::SuiteRun, String> {
    let opt = |p: &str| {
        let x = root.join(p);
        x.exists().then_some(x)
    };
    s0suite::run(&s0suite::SuiteInput {
        app: app.to_string(),
        docs: root.join("docs"),
        graph: opt("inputs/erd.graph.json"),
        letter: opt("inputs/letter.lines.json"),
        sources_dir: opt("inputs/sources"),
        ..Default::default()
    })
}

pub fn pin(args: &[String]) -> Result<String, String> {
    let dir = PathBuf::from(
        args.first()
            .filter(|a| !a.starts_with("--"))
            .ok_or("usage: concept pin <concept-dir> --baseline <APPENDIX>")?,
    );
    let base = PathBuf::from(arg(args, "--baseline").ok_or("--baseline is required")?);
    let p = dir.join("CONCEPT.json");
    let mut meta: Value =
        serde_json::from_slice(&std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?)
            .map_err(|e| e.to_string())?;
    let app = arg(args, "--app")
        .or_else(|| meta["baseline"]["app"].as_str().map(String::from))
        .or_else(|| meta["app"].as_str().map(String::from))
        .ok_or("no app")?;
    meta["baseline"] = pin_block(&base, &app)?;
    let mut mism = Vec::new();
    for c in meta["copied_from_baseline"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        let from = c["from"]
            .as_str()
            .unwrap_or("")
            .trim_start_matches("APPENDIX/")
            .to_string();
        let b = std::fs::read(base.join(&from)).map_err(|e| format!("baseline {from}: {e}"))?;
        c["sha256"] = json!(sha256_tag(&b));
        let mine = std::fs::read(dir.join(c["path"].as_str().unwrap_or("")))
            .ok()
            .map(|x| sha256_tag(&x));
        if mine.as_deref() != Some(&sha256_tag(&b)) {
            mism.push(c["path"].as_str().unwrap_or("").to_string());
        }
    }
    if !mism.is_empty() {
        return Err(format!("copies differ from the baseline: {mism:?}"));
    }
    let mut w = Writer {
        baseline: base.clone(),
        written: Vec::new(),
    };
    w.put(
        &dir,
        "CONCEPT.json",
        (serde_json::to_string_pretty(&meta).unwrap() + "\n").as_bytes(),
    )?;
    Ok(format!(
        "pinned {} to APPENDIX/{app}/docs {} ({} paths)\n",
        dir.display(),
        meta["baseline"]["tree_sha256"].as_str().unwrap_or(""),
        meta["baseline"]["paths"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0)
    ))
}

pub fn layout(repo: &Path, args: &[String]) -> Result<String, String> {
    let base = PathBuf::from(arg(args, "--baseline").ok_or("--baseline is required")?);
    let (members, paths, per_app) = canonical_layout(&base)?;
    let apps: Vec<Value> = per_app.iter().map(|(a, p)| {
        let set: BTreeSet<&String> = p.iter().collect();
        let canon: BTreeSet<&String> = paths.iter().collect();
        json!({"app": a, "paths": p.len(), "canonical": set == canon,
               "missing_vs_canonical": canon.difference(&set).collect::<Vec<_>>().len(),
               "extra_vs_canonical": set.difference(&canon).collect::<Vec<_>>().len(),
               "tree_sha256": baseline::list_tree(&base.join(a).join("docs")).map(|t| baseline::tree_sha256(&t)).unwrap_or_default()})
    }).collect();
    let v = json!({
        "spec": "supergrok-tracn.concept-layout.v1",
        "derived_from": "APPENDIX/*/docs (read-only); canonical = the path set shared by the most apps",
        "canonical_apps": members,
        "canonical_paths": paths,
        "apps": apps,
        "binary_docs": BINARY_DOCS,
    });
    let s = serde_json::to_string_pretty(&v).unwrap() + "\n";
    if args.iter().any(|a| a == "--write") {
        let mut w = Writer {
            baseline: base,
            written: Vec::new(),
        };
        w.put(
            &repo.join("concepts/bin-concept-template"),
            "LAYOUT.json",
            s.as_bytes(),
        )?;
        Ok(format!("wrote concepts/bin-concept-template/LAYOUT.json (canonical apps {members:?}, {} paths)\n", paths.len()))
    } else {
        Ok(s)
    }
}

pub fn run(repo: &Path, args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("new") => new_concept(repo, &args[1..]),
        Some("pin") => pin(&args[1..]),
        Some("layout") => layout(repo, &args[1..]),
        Some("derive") => extras::derive(repo, &args[1..]),
        _ => Err("usage: concept new <APP> --baseline <APPENDIX> [--registry-id N] [--display-name NAME] [--registry FILE] [--roadmap FILE] [--like <app>] [--into <dir>] [--mapped-at YYYY-MM-DD] [--standards <dir>] [--carry <MAPPING.json>]... | concept derive <dir> pipe-fit|shelf-bans|interfaces | concept pin <dir> --baseline <APPENDIX> [--app <app>] | concept layout --baseline <APPENDIX> [--write]".into()),
    }
}
