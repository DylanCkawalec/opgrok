//! supergrok-tracn mode gate.
//!
//! * [`check_dependency_rules`] — reads `cargo metadata` JSON and enforces the
//!   Mode 1/2/3 separation rules over the *resolved, all-features* dependency graph.
//! * [`check_sources`] — token scan of Mode 2 / shared / Mode 1 `src/` trees.
//! * [`check_routing`] — `modes/ROUTING.json` vs `ROADMAP.circuits.json` vs workspace
//!   mode tags vs `proofs/CONSTRAINTS.json` (and APPENDIX staging folders when
//!   `SUPERGROK_APPENDIX_DIR` is set).
//! * [`render_roadmap_md`] — the human view of the roadmap board (`--check` keeps it in sync).

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const MODES: [&str; 6] = ["mode1", "mode2", "mode3", "shared", "control-plane", "tooling"];

/// Crates that open sockets, speak HTTP/TLS, run an async network runtime, or wrap an
/// AI API. Forbidden anywhere in the transitive graph of Mode 2 and shared crates.
pub const NET_AI_DENY: &[&str] = &[
    "reqwest", "ureq", "hyper", "hyper-util", "h2", "h3", "http-body", "curl", "curl-sys", "isahc", "surf",
    "attohttpc", "minreq", "tokio", "async-std", "smol", "mio", "socket2", "rustls", "native-tls", "openssl",
    "openssl-sys", "tungstenite", "tokio-tungstenite", "async-openai", "openai", "openai-api-rs", "xai",
    "grok", "tonic", "quinn",
];

/// AI client crates. Forbidden in Mode 1 (which may use the network for verified feeds,
/// but never AI).
pub const AI_DENY: &[&str] = &["async-openai", "openai", "openai-api-rs", "xai", "grok", "llm", "ollama-rs", "anthropic"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub rule: &'static str,
    pub subject: String,
    pub detail: String,
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.rule, self.subject, self.detail)
    }
}

fn v(rule: &'static str, subject: &str, detail: String) -> Violation {
    Violation { rule, subject: subject.into(), detail }
}

/// name -> mode for workspace members.
pub fn workspace_modes(meta: &Value) -> BTreeMap<String, Option<String>> {
    let members: BTreeSet<&str> = meta["workspace_members"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    meta["packages"].as_array().into_iter().flatten()
        .filter(|p| members.contains(p["id"].as_str().unwrap_or("")))
        .map(|p| (p["name"].as_str().unwrap_or("").to_string(), p.pointer("/metadata/supergrok/mode").and_then(Value::as_str).map(String::from)))
        .collect()
}

/// Transitive dependency names per workspace member, from `resolve.nodes`.
pub fn transitive_deps(meta: &Value) -> BTreeMap<String, BTreeSet<String>> {
    let names: BTreeMap<&str, &str> = meta["packages"].as_array().into_iter().flatten()
        .map(|p| (p["id"].as_str().unwrap_or(""), p["name"].as_str().unwrap_or(""))).collect();
    let edges: BTreeMap<&str, Vec<&str>> = meta.pointer("/resolve/nodes").and_then(Value::as_array).into_iter().flatten()
        .map(|n| (n["id"].as_str().unwrap_or(""), n["dependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect()))
        .collect();
    let mut out = BTreeMap::new();
    for m in meta["workspace_members"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<&str> = edges.get(m).cloned().unwrap_or_default();
        while let Some(id) = stack.pop() {
            if seen.insert(id) {
                stack.extend(edges.get(id).cloned().unwrap_or_default());
            }
        }
        out.insert(names.get(m).copied().unwrap_or(m).to_string(), seen.iter().map(|id| names.get(id).copied().unwrap_or(id).to_string()).collect());
    }
    out
}

pub fn check_dependency_rules(meta: &Value) -> Vec<Violation> {
    let modes = workspace_modes(meta);
    let deps = transitive_deps(meta);
    let mut out = Vec::new();
    for (name, mode) in &modes {
        let Some(mode) = mode else {
            out.push(v("R1-mode-tag", name, "workspace member has no [package.metadata.supergrok] mode".into()));
            continue;
        };
        if !MODES.contains(&mode.as_str()) {
            out.push(v("R1-mode-tag", name, format!("unknown mode `{mode}`")));
            continue;
        }
        let d = deps.get(name).cloned().unwrap_or_default();
        let ws_dep_modes: Vec<(String, String)> = d.iter().filter_map(|x| modes.get(x).map(|m| (x.clone(), m.clone().unwrap_or_default()))).collect();
        match mode.as_str() {
            "mode2" | "shared" => {
                for bad in d.iter().filter(|x| NET_AI_DENY.contains(&x.as_str())) {
                    out.push(v("R2-mode2-no-net-ai", name, format!("transitively depends on `{bad}`")));
                }
                for (dn, dm) in &ws_dep_modes {
                    let ok = if mode == "shared" { false } else { dm == "shared" || dm == "mode2" };
                    if !ok {
                        out.push(v("R2-mode2-isolation", name, format!("depends on workspace crate `{dn}` ({dm})")));
                    }
                }
            }
            "mode1" => {
                for bad in d.iter().filter(|x| AI_DENY.contains(&x.as_str())) {
                    out.push(v("R3-mode1-no-ai", name, format!("transitively depends on AI client `{bad}`")));
                }
                for (dn, dm) in &ws_dep_modes {
                    if !(dm == "shared" || dm == "mode2") {
                        out.push(v("R3-mode1-isolation", name, format!("depends on workspace crate `{dn}` ({dm}); mode1 may link only shared + mode2")));
                    }
                }
            }
            "mode3" => {
                for (dn, dm) in &ws_dep_modes {
                    if dm != "shared" {
                        out.push(v("R4-mode3-isolation", name, format!("depends on workspace crate `{dn}` ({dm}); mode3 may link only shared")));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Token scan of `src/` trees. `crate_dirs`: (crate name, mode, src dir).
pub fn check_sources(crate_dirs: &[(String, String, std::path::PathBuf)]) -> Vec<Violation> {
    const M2: &[&str] = &["std::net", "TcpStream", "UdpSocket", "std::process::Command", "Command::new", "api.x.ai", "XAI_API_KEY"];
    const M1: &[&str] = &["api.x.ai", "XAI_API_KEY"];
    let mut out = Vec::new();
    for (name, mode, dir) in crate_dirs {
        let toks: &[&str] = match mode.as_str() {
            "mode2" | "shared" => M2,
            "mode1" => M1,
            _ => continue,
        };
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let s = std::fs::read_to_string(&p).unwrap_or_default();
                    for t in toks {
                        if s.contains(t) {
                            out.push(v("R5-source-scan", name, format!("{} contains `{t}`", p.display())));
                        }
                    }
                }
            }
        }
    }
    out
}

pub fn check_routing(routing: &Value, roadmap: &Value, constraints: &Value, modes: &BTreeMap<String, Option<String>>, appendix: Option<&Path>, repo: &Path) -> Vec<Violation> {
    let mut out = Vec::new();
    let r_c: BTreeMap<String, &Value> = routing["circuits"].as_array().into_iter().flatten().map(|c| (c["id"].as_str().unwrap_or("").to_string(), c)).collect();
    let b_c: BTreeMap<String, &Value> = roadmap["circuits"].as_array().into_iter().flatten().map(|c| (c["id"].as_str().unwrap_or("").to_string(), c)).collect();
    let known_constraints: BTreeSet<String> = constraints["constraints"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(String::from)).collect();
    let lean_log = repo.join("proofs/lake-build.log");
    let lean_ok = std::fs::read_to_string(&lean_log).map(|s| s.contains("Build completed successfully")).unwrap_or(false);
    for c in constraints["constraints"].as_array().into_iter().flatten() {
        if c["status"] == "lean_verified" && !lean_ok {
            out.push(v("R9-honest-proofs", c["id"].as_str().unwrap_or("?"), "status lean_verified but proofs/lake-build.log shows no successful lake build".into()));
        }
    }
    for id in r_c.keys().filter(|k| !b_c.contains_key(*k)) {
        out.push(v("R6-board-sync", id, "in ROUTING.json but not on ROADMAP.circuits.json".into()));
    }
    for id in b_c.keys().filter(|k| !r_c.contains_key(*k)) {
        out.push(v("R6-board-sync", id, "on ROADMAP.circuits.json but not in ROUTING.json".into()));
    }
    for (id, c) in &r_c {
        let mode = c["mode"].as_str().unwrap_or("");
        if !["mode1", "mode2", "mode3", "control-plane"].contains(&mode) {
            out.push(v("R7-one-mode", id, format!("mode `{mode}` is not mode1|mode2|mode3 (or legacy control-plane)")));
        }
        if let Some(b) = b_c.get(id) {
            if b["mode"] != c["mode"] {
                out.push(v("R6-board-sync", id, format!("routing mode {} != board mode {}", c["mode"], b["mode"])));
            }
            for p in b["proof"].as_array().into_iter().flatten() {
                let cid = p["constraint"].as_str().unwrap_or("");
                if !known_constraints.contains(cid) {
                    out.push(v("R9-honest-proofs", id, format!("board names constraint `{cid}` missing from proofs/CONSTRAINTS.json")));
                }
            }
        }
        if let Some(krate) = c["crate"].as_str() {
            match modes.get(krate) {
                None => out.push(v("R7-one-mode", id, format!("crate `{krate}` is not a workspace member"))),
                Some(m) if m.as_deref() != Some(mode) => out.push(v("R7-one-mode", id, format!("crate `{krate}` is tagged {m:?}, circuit says {mode}"))),
                _ => {}
            }
        }
        let folder = c["appendix_folder"].as_str();
        if mode == "mode3" && folder.is_none() {
            out.push(v("R8-mode3-staging", id, "mode3 circuit has no appendix_folder".into()));
        }
    }
    let mut folders: Vec<(String, String)> = r_c.iter().filter_map(|(id, c)| c["appendix_folder"].as_str().map(|f| (id.clone(), f.to_string()))).collect();
    for p in routing["mode3_prototypes"].as_array().into_iter().flatten() {
        let id = p["id"].as_str().unwrap_or("?").to_string();
        match p["appendix_folder"].as_str() {
            Some(f) => folders.push((id.clone(), f.into())),
            None => out.push(v("R8-mode3-staging", &id, "prototype has no appendix_folder".into())),
        }
        if let Some(e) = p["engine"].as_str() {
            if r_c.get(e).map(|c| c["mode"] != "mode3").unwrap_or(true) {
                out.push(v("R8-mode3-staging", &id, format!("engine `{e}` is not a mode3 circuit")));
            }
        }
    }
    if let Some(app) = appendix {
        for (id, f) in folders {
            let readme = app.join(&f).join("docs/README.md");
            if !readme.is_file() {
                out.push(v("R8-mode3-staging", &id, format!("{} does not exist — document the prototype in APPENDIX before promotion", readme.display())));
            }
        }
    }
    out
}

fn cell(v: &Value) -> String {
    match v {
        Value::Array(a) => a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect::<Vec<_>>().join("<br>"),
        Value::Null => "—".into(),
        Value::String(s) => s.replace('|', "\\|"),
        other => other.to_string(),
    }
}

/// Render the board. `usefulness`: (app, metrics) from m2.erd.usefulness envelopes.
pub fn render_roadmap_md(roadmap: &Value, usefulness: &[(String, Value)]) -> String {
    let mut s = String::new();
    s.push_str(&format!("# {}\n\n", roadmap["title"].as_str().unwrap_or("Roadmap")));
    s.push_str("<!-- GENERATED from ROADMAP.circuits.json by `opgrok-mode-gate roadmap-md`. Do not edit by hand; `--check` fails on drift. -->\n\n");
    if let Some(d) = roadmap["description"].as_str() {
        s.push_str(d);
        s.push_str("\n\n");
    }
    s.push_str("## Circuits\n\n| id | mode | status | binary | inputs | outputs | provenance | proof | next |\n|---|---|---|---|---|---|---|---|---|\n");
    for c in roadmap["circuits"].as_array().into_iter().flatten() {
        let proof: Vec<String> = c["proof"].as_array().into_iter().flatten().map(|p| format!("{}: {}", p["constraint"].as_str().unwrap_or(""), p["status"].as_str().unwrap_or(""))).collect();
        s.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            c["id"].as_str().unwrap_or(""), cell(&c["mode"]), cell(&c["status"]), cell(&c["binary"]), cell(&c["inputs"]), cell(&c["outputs"]), cell(&c["provenance"]),
            if proof.is_empty() { "—".into() } else { proof.join("<br>") }, cell(&c["next"])
        ));
    }
    s.push_str("\n## Usefulness per app graph\n\nShare of ERD nodes + edges backed by a verified Mode 1 certificate (`certified` or `simulated`) versus covered only by a generated Mode 3 prediction. Computed by `m2.erd.usefulness`.\n\n");
    if usefulness.is_empty() {
        s.push_str("_No usefulness envelopes found in `modes/examples/store/usefulness/`._\n");
    } else {
        s.push_str("| app graph | elements | certified | simulated | refuted | inconclusive | generated-only | uncovered | usefulness | backed vs generated |\n|---|---|---|---|---|---|---|---|---|---|\n");
        for (app, m) in usefulness {
            let pct = |x: &Value| x.as_f64().map(|f| format!("{:.1}%", f * 100.0)).unwrap_or_else(|| "—".into());
            let c = &m["counts"];
            s.push_str(&format!("| `{app}` | {} | {} | {} | {} | {} | {} | {} | **{}** | {} |\n",
                m["total_elements"], c["certified"], c["simulated"], c["refuted"], c["inconclusive"], c["generated"], c["none"], pct(&m["usefulness"]), pct(&m["backed_vs_generated"])));
        }
    }
    if let Some(l) = roadmap["legend"].as_object() {
        s.push_str("\n## Legend\n\n");
        for (k, val) in l {
            s.push_str(&format!("- **{k}** — {}\n", val.as_str().unwrap_or("")));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn meta(extra_dep: Option<(&str, &str)>) -> Value {
        // ws: art(shared), m2(mode2)->art, m3(mode3)->art,ureq ; ureq->rustls
        let mut m2deps = vec!["art"];
        if let Some((from, to)) = extra_dep {
            if from == "m2" { m2deps.push(to); }
        }
        json!({
            "workspace_members": ["art", "m2", "m3", "m1"],
            "packages": [
                {"id": "art", "name": "art", "metadata": {"supergrok": {"mode": "shared"}}},
                {"id": "m2", "name": "m2", "metadata": {"supergrok": {"mode": "mode2"}}},
                {"id": "m3", "name": "m3", "metadata": {"supergrok": {"mode": "mode3"}}},
                {"id": "m1", "name": "m1", "metadata": {"supergrok": {"mode": "mode1"}}},
                {"id": "ureq", "name": "ureq", "metadata": null},
                {"id": "rustls", "name": "rustls", "metadata": null}
            ],
            "resolve": {"nodes": [
                {"id": "art", "dependencies": []},
                {"id": "m2", "dependencies": m2deps},
                {"id": "m3", "dependencies": ["art", "ureq"]},
                {"id": "m1", "dependencies": ["art", "m2"]},
                {"id": "ureq", "dependencies": ["rustls"]},
                {"id": "rustls", "dependencies": []}
            ]}
        })
    }

    #[test]
    fn clean_graph_passes() {
        assert_eq!(check_dependency_rules(&meta(None)), vec![]);
    }

    #[test]
    fn mode2_pulling_http_is_caught_transitively() {
        let v = check_dependency_rules(&meta(Some(("m2", "ureq"))));
        let rules: Vec<_> = v.iter().map(|x| (x.rule, x.detail.clone())).collect();
        assert!(rules.iter().any(|(r, d)| *r == "R2-mode2-no-net-ai" && d.contains("ureq")));
        assert!(rules.iter().any(|(r, d)| *r == "R2-mode2-no-net-ai" && d.contains("rustls")), "transitive dep caught");
    }

    #[test]
    fn mode2_linking_mode3_and_mode1_linking_mode3_are_caught() {
        let v = check_dependency_rules(&meta(Some(("m2", "m3"))));
        assert!(v.iter().any(|x| x.rule == "R2-mode2-isolation"));
        let mut m = meta(None);
        m["resolve"]["nodes"][3]["dependencies"] = json!(["art", "m3"]);
        assert!(check_dependency_rules(&m).iter().any(|x| x.rule == "R3-mode1-isolation"));
        let mut m = meta(None);
        m["resolve"]["nodes"][2]["dependencies"] = json!(["art", "m1"]);
        assert!(check_dependency_rules(&m).iter().any(|x| x.rule == "R4-mode3-isolation"));
    }

    #[test]
    fn missing_mode_tag_is_caught() {
        let mut m = meta(None);
        m["packages"][1]["metadata"] = Value::Null;
        assert!(check_dependency_rules(&m).iter().any(|x| x.rule == "R1-mode-tag"));
    }
}
