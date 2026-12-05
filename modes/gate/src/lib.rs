//! supergrok-tracn mode gate.
//!
//! * [`check_dependency_rules`] — reads `cargo metadata` JSON and enforces the
//!   Mode 1/2/3 separation rules over the *resolved, all-features* dependency graph.
//! * [`check_sources`] — token scan of Mode 2 / shared / Mode 1 `src/` trees.
//! * [`check_routing`] — `modes/ROUTING.json` vs `ROADMAP.circuits.json` vs workspace
//!   mode tags vs `proofs/CONSTRAINTS.json`; Mode 3 staging inside `concepts/`.
//! * [`check_concepts`] — every `concepts/bin-concept-*` folder is well formed and keeps
//!   the pinned APPENDIX layout; optional read-only drift check against a baseline.
//! * [`check_no_appendix_writers`] — no manifest or script may target APPENDIX.
//! * [`render_roadmap_md`] — the human view of the roadmap board (`--check` keeps it in sync).

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const MODES: [&str; 7] = [
    "mode1",
    "mode2",
    "mode3",
    "mode4",
    "shared",
    "control-plane",
    "tooling",
];

/// Crates that open sockets, speak HTTP/TLS, run an async network runtime, or wrap an
/// AI API. Forbidden anywhere in the transitive graph of Mode 2 and shared crates.
pub const NET_AI_DENY: &[&str] = &[
    "reqwest",
    "ureq",
    "hyper",
    "hyper-util",
    "h2",
    "h3",
    "http-body",
    "curl",
    "curl-sys",
    "isahc",
    "surf",
    "attohttpc",
    "minreq",
    "tokio",
    "async-std",
    "smol",
    "mio",
    "socket2",
    "rustls",
    "native-tls",
    "openssl",
    "openssl-sys",
    "tungstenite",
    "tokio-tungstenite",
    "async-openai",
    "openai",
    "openai-api-rs",
    "xai",
    "grok",
    "tonic",
    "quinn",
];

/// AI client crates. Forbidden in Mode 1 (which may use the network for verified feeds,
/// but never AI).
pub const AI_DENY: &[&str] = &[
    "async-openai",
    "openai",
    "openai-api-rs",
    "xai",
    "grok",
    "llm",
    "ollama-rs",
    "anthropic",
];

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
    Violation {
        rule,
        subject: subject.into(),
        detail,
    }
}

/// name -> mode for workspace members.
pub fn workspace_modes(meta: &Value) -> BTreeMap<String, Option<String>> {
    let members: BTreeSet<&str> = meta["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    meta["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| members.contains(p["id"].as_str().unwrap_or("")))
        .map(|p| {
            (
                p["name"].as_str().unwrap_or("").to_string(),
                p.pointer("/metadata/supergrok/mode")
                    .and_then(Value::as_str)
                    .map(String::from),
            )
        })
        .collect()
}

/// Transitive dependency names per workspace member, from `resolve.nodes`.
pub fn transitive_deps(meta: &Value) -> BTreeMap<String, BTreeSet<String>> {
    let names: BTreeMap<&str, &str> = meta["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| {
            (
                p["id"].as_str().unwrap_or(""),
                p["name"].as_str().unwrap_or(""),
            )
        })
        .collect();
    let edges: BTreeMap<&str, Vec<&str>> = meta
        .pointer("/resolve/nodes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|n| {
            (
                n["id"].as_str().unwrap_or(""),
                n["dependencies"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect(),
            )
        })
        .collect();
    let mut out = BTreeMap::new();
    for m in meta["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<&str> = edges.get(m).cloned().unwrap_or_default();
        while let Some(id) = stack.pop() {
            if seen.insert(id) {
                stack.extend(edges.get(id).cloned().unwrap_or_default());
            }
        }
        out.insert(
            names.get(m).copied().unwrap_or(m).to_string(),
            seen.iter()
                .map(|id| names.get(id).copied().unwrap_or(id).to_string())
                .collect(),
        );
    }
    out
}

pub fn check_dependency_rules(meta: &Value) -> Vec<Violation> {
    let modes = workspace_modes(meta);
    let deps = transitive_deps(meta);
    let mut out = Vec::new();
    for (name, mode) in &modes {
        let Some(mode) = mode else {
            out.push(v(
                "R1-mode-tag",
                name,
                "workspace member has no [package.metadata.supergrok] mode".into(),
            ));
            continue;
        };
        if !MODES.contains(&mode.as_str()) {
            out.push(v("R1-mode-tag", name, format!("unknown mode `{mode}`")));
            continue;
        }
        let d = deps.get(name).cloned().unwrap_or_default();
        let ws_dep_modes: Vec<(String, String)> = d
            .iter()
            .filter_map(|x| {
                modes
                    .get(x)
                    .map(|m| (x.clone(), m.clone().unwrap_or_default()))
            })
            .collect();
        match mode.as_str() {
            "mode2" | "shared" => {
                for bad in d.iter().filter(|x| NET_AI_DENY.contains(&x.as_str())) {
                    out.push(v(
                        "R2-mode2-no-net-ai",
                        name,
                        format!("transitively depends on `{bad}`"),
                    ));
                }
                for (dn, dm) in &ws_dep_modes {
                    let ok = if mode == "shared" {
                        false
                    } else {
                        dm == "shared" || dm == "mode2"
                    };
                    if !ok {
                        out.push(v(
                            "R2-mode2-isolation",
                            name,
                            format!("depends on workspace crate `{dn}` ({dm})"),
                        ));
                    }
                }
            }
            "mode1" => {
                for bad in d.iter().filter(|x| AI_DENY.contains(&x.as_str())) {
                    out.push(v(
                        "R3-mode1-no-ai",
                        name,
                        format!("transitively depends on AI client `{bad}`"),
                    ));
                }
                for (dn, dm) in &ws_dep_modes {
                    if !(dm == "shared" || dm == "mode2" || dm == "mode1") {
                        out.push(v("R3-mode1-isolation", name, format!("depends on workspace crate `{dn}` ({dm}); mode1 may link only shared + mode2 (+ the mode1 library, for bin-concepts)")));
                    }
                }
            }
            "mode4" => {
                for bad in d.iter().filter(|x| NET_AI_DENY.contains(&x.as_str())) {
                    out.push(v(
                        "R10-mode4-local",
                        name,
                        format!("transitively depends on `{bad}`"),
                    ));
                }
                for (dn, dm) in &ws_dep_modes {
                    if !(dm == "shared" || dm == "mode2") {
                        out.push(v("R10-mode4-local", name, format!("depends on workspace crate `{dn}` ({dm}); mode4 may link only shared + mode2")));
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
    const M2: &[&str] = &[
        "std::net",
        "TcpStream",
        "UdpSocket",
        "std::process::Command",
        "Command::new",
        "api.x.ai",
        "XAI_API_KEY",
    ];
    const M1: &[&str] = &["api.x.ai", "XAI_API_KEY"];
    let mut out = Vec::new();
    for (name, mode, dir) in crate_dirs {
        let toks: &[&str] = match mode.as_str() {
            "mode2" | "shared" | "mode4" => M2,
            "mode1" => M1,
            _ => continue,
        };
        let mut stack = vec![dir.clone()];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else {
                continue;
            };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let s = std::fs::read_to_string(&p).unwrap_or_default();
                    for t in toks {
                        if s.contains(t) {
                            out.push(v(
                                "R5-source-scan",
                                name,
                                format!("{} contains `{t}`", p.display()),
                            ));
                        }
                    }
                }
            }
        }
    }
    out
}

// ---------------- R9: honest proofs (proof receipt) ----------------

/// Repo-relative path of the proof receipt written by `ops/ci/lean-receipt.sh`.
pub const PROOF_RECEIPT: &str = "proofs/PROOF_RECEIPT.json";
pub const PROOF_RECEIPT_SPEC: &str = "supergrok-tracn.proof-receipt.v1";
/// Lean's standard axioms. Anything else (e.g. `Lean.ofReduceBool` from `native_decide`) must
/// be allowed per constraint in `lean.permitted_axioms`. `sorryAx` is never allowed.
pub const DEFAULT_PERMITTED_AXIOMS: &[&str] = &["propext", "Quot.sound", "Classical.choice"];
/// Build inputs that every theorem depends on: if one changed since the receipt, every
/// constraint is demoted.
pub const PROOF_INFRA_FILES: &[&str] = &[
    "proofs/lean-toolchain",
    "proofs/lakefile.lean",
    "proofs/lakefile.toml",
    "proofs/lake-manifest.json",
    "proofs/SupergrokTracn.lean",
];

fn file_sha(repo: &Path, rel: &str) -> Option<String> {
    std::fs::read(repo.join(rel))
        .ok()
        .map(|b| opgrok_circuit_artifact::sha256_tag(&b))
}

/// May constraint `c` carry `lean_verified`? `Ok(())` only if the receipt records a
/// `lake build --wfail` with exit 0 and an axiom audit with exit 0, lists `c`'s theorem as
/// kernel-checked with axioms that exclude `sorryAx` and stay within the permitted set,
/// and every recorded hash of `c`'s proof file, its declared `lean.imports` and the build
/// inputs equals the file on disk. A log line such as "Build completed successfully" counts for nothing.
pub fn proof_status(c: &Value, receipt: Option<&Value>, repo: &Path) -> Result<(), String> {
    let lean = &c["lean"];
    let (Some(file), Some(thm)) = (lean["file"].as_str(), lean["theorem"].as_str()) else {
        return Err("no lean.file / lean.theorem".into());
    };
    let Some(r) = receipt else {
        return Err(format!("no {PROOF_RECEIPT} (run ops/ci/lean-receipt.sh)"));
    };
    if r["spec"] != PROOF_RECEIPT_SPEC {
        return Err(format!("receipt spec is not {PROOF_RECEIPT_SPEC}"));
    }
    let cmd = r["build"]["command"].as_str().unwrap_or("");
    if !(cmd.contains("lake build") && cmd.split_whitespace().any(|w| w == "--wfail")) {
        return Err(format!("receipt build command `{cmd}` is not `lake build --wfail` (plain `lake build` passes with `sorry`)"));
    }
    if r["build"]["exit_code"] != 0 {
        return Err("receipt records a failed lake build".into());
    }
    if r["axiom_audit"]["exit_code"] != 0 || r["axiom_audit"]["command"].as_str().is_none() {
        return Err("receipt has no successful axiom audit".into());
    }
    let Some(t) = r["theorems"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|t| t["theorem"] == thm)
    else {
        return Err(format!("theorem {thm} is not in the receipt's axiom audit"));
    };
    if t["kernel_checked"] != true {
        return Err(format!("{thm} was not kernel-checked"));
    }
    let Some(axioms) = t["axioms"].as_array() else {
        return Err(format!("{thm}: axiom list missing"));
    };
    let mut permitted: BTreeSet<&str> = DEFAULT_PERMITTED_AXIOMS.iter().copied().collect();
    permitted.extend(
        lean["permitted_axioms"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|a| a.as_str()),
    );
    for a in axioms {
        let a = a.as_str().unwrap_or("?");
        if a == "sorryAx" {
            return Err(format!(
                "{thm} depends on sorryAx (a `sorry` is in the proof)"
            ));
        }
        if !permitted.contains(a) {
            return Err(format!(
                "{thm} depends on axiom `{a}`, not in permitted_axioms"
            ));
        }
    }
    let recorded = &r["files"];
    let mut must: Vec<&str> = vec![file];
    must.extend(
        lean["imports"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str()),
    );
    for f in must {
        match (recorded[f].as_str(), file_sha(repo, f)) {
            (None, _) => return Err(format!("receipt has no sha256 for {f}")),
            (_, None) => return Err(format!("{f} is missing on disk")),
            (Some(a), Some(b)) if a != b => {
                return Err(format!(
                    "demoted: {f} changed since the receipt ({a} -> {b}); rebuild"
                ))
            }
            _ => {}
        }
    }
    for f in PROOF_INFRA_FILES {
        let now = file_sha(repo, f);
        let then = recorded[*f].as_str().map(String::from);
        if now != then {
            return Err(format!(
                "demoted: build input {f} changed since the receipt; rebuild"
            ));
        }
    }
    Ok(())
}

fn read_receipt(repo: &Path) -> Option<Value> {
    std::fs::read(repo.join(PROOF_RECEIPT))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
}

/// R9: no constraint is `lean_verified` unless [`proof_status`] allows it.
pub fn check_proofs(constraints: &Value, repo: &Path) -> Vec<Violation> {
    let receipt = read_receipt(repo);
    let mut out = Vec::new();
    for c in constraints["constraints"].as_array().into_iter().flatten() {
        if c["status"] == "lean_verified" {
            if let Err(e) = proof_status(c, receipt.as_ref(), repo) {
                out.push(v(
                    "R9-honest-proofs",
                    c["id"].as_str().unwrap_or("?"),
                    format!("status lean_verified refused: {e}"),
                ));
            }
        }
    }
    out
}

/// Recompute statuses from the receipt: `lean_verified` that no longer holds becomes
/// `lean_stated` (always); with `promote`, a `lean_stated` constraint whose receipt holds
/// becomes `lean_verified`. Returns `(id, old, new, reason)` for every change.
pub fn recompute_proof_statuses(
    constraints: &mut Value,
    repo: &Path,
    promote: bool,
) -> Vec<(String, String, String, String)> {
    let receipt = read_receipt(repo);
    let mut changes = Vec::new();
    for c in constraints["constraints"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        if c["lean"].is_null() {
            continue;
        }
        let id = c["id"].as_str().unwrap_or("?").to_string();
        let old = c["status"].as_str().unwrap_or("").to_string();
        let st = proof_status(c, receipt.as_ref(), repo);
        let new = match (&st, old.as_str()) {
            (Err(_), "lean_verified") => "lean_stated",
            (Ok(()), "lean_stated") if promote => "lean_verified",
            _ => continue,
        };
        c["status"] = Value::from(new);
        changes.push((
            id,
            old,
            new.to_string(),
            st.err().unwrap_or_else(|| "receipt holds".into()),
        ));
    }
    changes
}

pub fn check_routing(
    routing: &Value,
    roadmap: &Value,
    constraints: &Value,
    modes: &BTreeMap<String, Option<String>>,
    repo: &Path,
) -> Vec<Violation> {
    let mut out = Vec::new();
    let r_c: BTreeMap<String, &Value> = routing["circuits"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| (c["id"].as_str().unwrap_or("").to_string(), c))
        .collect();
    let b_c: BTreeMap<String, &Value> = roadmap["circuits"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| (c["id"].as_str().unwrap_or("").to_string(), c))
        .collect();
    let known_constraints: BTreeSet<String> = constraints["constraints"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["id"].as_str().map(String::from))
        .collect();
    out.extend(check_proofs(constraints, repo));
    for id in r_c.keys().filter(|k| !b_c.contains_key(*k)) {
        out.push(v(
            "R6-board-sync",
            id,
            "in ROUTING.json but not on ROADMAP.circuits.json".into(),
        ));
    }
    for id in b_c.keys().filter(|k| !r_c.contains_key(*k)) {
        out.push(v(
            "R6-board-sync",
            id,
            "on ROADMAP.circuits.json but not in ROUTING.json".into(),
        ));
    }
    let concept_ok = |c: &str| {
        c.starts_with("bin-concept-")
            && !c.contains('/')
            && repo.join("concepts").join(c).join("CONCEPT.json").is_file()
    };
    for (id, c) in &r_c {
        let mode = c["mode"].as_str().unwrap_or("");
        if !["mode1", "mode2", "mode3", "mode4", "control-plane"].contains(&mode) {
            out.push(v(
                "R7-one-mode",
                id,
                format!("mode `{mode}` is not mode1|mode2|mode3|mode4 (or legacy control-plane)"),
            ));
        }
        if let Some(b) = b_c.get(id) {
            if b["mode"] != c["mode"] {
                out.push(v(
                    "R6-board-sync",
                    id,
                    format!("routing mode {} != board mode {}", c["mode"], b["mode"]),
                ));
            }
            for p in b["proof"].as_array().into_iter().flatten() {
                let cid = p["constraint"].as_str().unwrap_or("");
                if !known_constraints.contains(cid) {
                    out.push(v(
                        "R9-honest-proofs",
                        id,
                        format!(
                            "board names constraint `{cid}` missing from proofs/CONSTRAINTS.json"
                        ),
                    ));
                }
            }
        }
        if let Some(krate) = c["crate"].as_str() {
            match modes.get(krate) {
                None => out.push(v(
                    "R7-one-mode",
                    id,
                    format!("crate `{krate}` is not a workspace member"),
                )),
                Some(m) if m.as_deref() != Some(mode) => out.push(v(
                    "R7-one-mode",
                    id,
                    format!("crate `{krate}` is tagged {m:?}, circuit says {mode}"),
                )),
                _ => {}
            }
        }
        if mode == "mode3" {
            match c["concept"].as_str() {
                Some(f) if concept_ok(f) => {}
                Some(f) => out.push(v(
                    "R8-mode3-staging",
                    id,
                    format!("concept `{f}` has no concepts/{f}/CONCEPT.json"),
                )),
                None => out.push(v(
                    "R8-mode3-staging",
                    id,
                    "mode3 circuit names no bin-concept to stage in".into(),
                )),
            }
        }
    }
    for p in routing["mode3_prototypes"].as_array().into_iter().flatten() {
        let id = p["id"].as_str().unwrap_or("?").to_string();
        match p["concept"].as_str() {
            Some(f) if concept_ok(f) => {}
            Some(f) => out.push(v(
                "R8-mode3-staging",
                &id,
                format!("concept `{f}` has no concepts/{f}/CONCEPT.json"),
            )),
            None => out.push(v(
                "R8-mode3-staging",
                &id,
                "prototype names no bin-concept".into(),
            )),
        }
        if let Some(e) = p["engine"].as_str() {
            if r_c.get(e).map(|c| c["mode"] != "mode3").unwrap_or(true) {
                out.push(v(
                    "R8-mode3-staging",
                    &id,
                    format!("engine `{e}` is not a mode3 circuit"),
                ));
            }
        }
    }
    out
}

/// R11: APPENDIX is a sealed, read-only baseline. No manifest names an APPENDIX staging
/// folder, and no script in `ops/scripts/` writes into an APPENDIX tree.
pub fn check_no_appendix_writers(repo: &Path, manifests: &[(&str, &Value)]) -> Vec<Violation> {
    let mut out = Vec::new();
    fn has_key(v: &Value, k: &str) -> bool {
        match v {
            Value::Object(m) => m.contains_key(k) || m.values().any(|x| has_key(x, k)),
            Value::Array(a) => a.iter().any(|x| has_key(x, k)),
            _ => false,
        }
    }
    for (name, m) in manifests {
        if has_key(m, "appendix_folder") {
            out.push(v(
                "R11-appendix-read-only",
                name,
                "names an appendix_folder; Mode 3 stages inside concepts/ now".into(),
            ));
        }
    }
    if let Ok(rd) = std::fs::read_dir(repo.join("ops/scripts")) {
        for e in rd.flatten() {
            let p = e.path();
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.starts_with("._") || !p.is_file() {
                continue;
            }
            let s = std::fs::read_to_string(&p).unwrap_or_default();
            let lname = name.to_lowercase();
            if lname.contains("appendix") || s.contains("SUPERGROK_APPENDIX_DIR") {
                out.push(v("R11-appendix-read-only", &name, "script targets APPENDIX; APPENDIX is read-only (use a --baseline reference instead)".into()));
            }
            for (i, l) in s.lines().enumerate() {
                let t = l.trim_start();
                if t.starts_with('#') {
                    continue;
                }
                let writes = (t.starts_with("cp ")
                    || t.starts_with("mv ")
                    || t.starts_with("rm ")
                    || t.starts_with("mkdir ")
                    || t.contains(" > ")
                    || t.contains(" >> ")
                    || t.starts_with("rsync "))
                    && (t.contains("$BASELINE")
                        || t.contains("${BASELINE")
                        || t.contains("APPENDIX"));
                if writes {
                    out.push(v(
                        "R11-appendix-read-only",
                        &name,
                        format!(
                            "line {}: looks like a write into the baseline: `{}`",
                            i + 1,
                            t
                        ),
                    ));
                }
            }
        }
    }
    out
}

/// R12/R13 (repo-local, always): each concept is well formed, keeps every path of its
/// pinned APPENDIX layout, and its schema copies match `modes/schemas/`.
/// R14 (only with `baseline`): read-only drift check of the pin against the baseline.
pub fn check_concepts(
    repo: &Path,
    modes: &BTreeMap<String, Option<String>>,
    baseline: Option<&Path>,
) -> Vec<Violation> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(repo.join("concepts")) else {
        return out;
    };
    let mut dirs: Vec<_> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in dirs {
        let name = d
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.starts_with("._")
            || !name.starts_with("bin-concept-")
            || name == "bin-concept-template"
        {
            continue;
        }
        let meta: Value = match std::fs::read_to_string(d.join("CONCEPT.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
        {
            Some(m) => m,
            None => {
                out.push(v(
                    "R12-concept-shape",
                    &name,
                    "CONCEPT.json missing or not JSON".into(),
                ));
                continue;
            }
        };
        if meta["spec"] != "supergrok-tracn.concept.v1" || meta["concept"] != name.as_str() {
            out.push(v("R12-concept-shape", &name, "CONCEPT.json spec must be supergrok-tracn.concept.v1 and concept must equal the folder name".into()));
        }
        if meta["baseline"]["access"] != "read-only" {
            out.push(v(
                "R12-concept-shape",
                &name,
                "CONCEPT.json baseline.access must be \"read-only\"".into(),
            ));
        }
        if let Some(k) = meta["binary"]["crate"].as_str() {
            match modes.get(k) {
                Some(Some(m)) if m == "mode1" => {}
                other => out.push(v(
                    "R12-concept-shape",
                    &name,
                    format!(
                        "binary crate `{k}` must be a mode1 workspace member (found {other:?})"
                    ),
                )),
            }
        } else {
            out.push(v(
                "R12-concept-shape",
                &name,
                "CONCEPT.json names no binary crate".into(),
            ));
        }
        for p in meta["baseline"]["paths"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
        {
            if !d.join("docs").join(p).exists() {
                out.push(v(
                    "R12-concept-layout",
                    &name,
                    format!(
                        "docs/{p} missing (pinned APPENDIX/{}/docs layout)",
                        meta["baseline"]["app"].as_str().unwrap_or("?")
                    ),
                ));
            }
        }
        for (copy, src) in [
            ("claim-certificate.schema.json", "certificate.schema.json"),
            ("prediction.schema.json", "prediction.schema.json"),
            ("envelope.schema.json", "envelope.schema.json"),
            ("intake.schema.json", "intake.schema.json"),
            ("certificate.schema.json", "pack-certificate.schema.json"),
        ] {
            let a = std::fs::read(d.join("docs/schemas").join(copy)).ok();
            let b = std::fs::read(repo.join("modes/schemas").join(src)).ok();
            if a.is_none() || a != b {
                out.push(v(
                    "R13-concept-schema-sync",
                    &name,
                    format!("docs/schemas/{copy} must be a byte copy of modes/schemas/{src}"),
                ));
            }
        }
        if let Some(base) = baseline {
            let app = meta["baseline"]["app"].as_str().unwrap_or("");
            match opgrok_circuit_artifact::baseline::list_tree(&base.join(app).join("docs")) {
                Ok(t) => {
                    let h = opgrok_circuit_artifact::baseline::tree_sha256(&t);
                    if meta["baseline"]["tree_sha256"].as_str() != Some(h.as_str()) {
                        out.push(v(
                            "R14-baseline-drift",
                            &name,
                            format!(
                                "pinned {} but baseline APPENDIX/{app}/docs is now {h}",
                                meta["baseline"]["tree_sha256"]
                            ),
                        ));
                    }
                }
                Err(e) => out.push(v(
                    "R14-baseline-drift",
                    &name,
                    format!("cannot read baseline app {app}: {e}"),
                )),
            }
        }
    }
    out
}

/// R15 (policy: the xAI API is never called on Linux). Any source, script or template
/// under `roots` that names the xAI endpoint or *reads* the xAI key must be a mac-only
/// module: it says `xai-mac-only` in its first lines and is compiled / run only on macOS
/// (`#![cfg(target_os = "macos")]` for Rust and `.rs.txt` templates, a
/// `sys.platform != "darwin"` refusal for Python). The gate crate itself is exempt: it
/// holds the deny tokens it scans for.
pub fn check_xai_mac_only(repo: &Path, files: &[std::path::PathBuf]) -> Vec<Violation> {
    const HOST: &str = "api.x.ai";
    const KEY: &str = "XAI_API_KEY";
    const READS: &[&str] = &[
        "env::var",
        "environ",
        "getenv",
        "var_os",
        "$XAI_API_KEY",
        "${XAI_API_KEY",
        "get(\"XAI_API_KEY\")",
        "_KEY_VARS",
        "KEY_VAR:",
    ];
    let mut out = Vec::new();
    for d in files {
        let rel = d
            .strip_prefix(repo)
            .unwrap_or(d)
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with("modes/gate/") || rel.starts_with("target/") {
            continue;
        }
        let name = d
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.starts_with("._") {
            continue;
        }
        let kind = if name.ends_with(".rs") || name.ends_with(".rs.txt") {
            "rs"
        } else if name.ends_with(".py") {
            "py"
        } else if name.ends_with(".sh") || name.ends_with(".toml") {
            "sh"
        } else {
            continue;
        };
        let Ok(md) = std::fs::symlink_metadata(d) else {
            continue;
        };
        if !md.is_file() {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(d) else {
            continue;
        };
        if !text.contains(HOST) && !text.contains(KEY) {
            continue;
        }
        let head: String = text.lines().take(6).collect::<Vec<_>>().join("\n");
        let mac_only = head.contains("xai-mac-only")
            && match kind {
                "rs" => text
                    .lines()
                    .next()
                    .is_some_and(|l| l.trim() == "#![cfg(target_os = \"macos\")]"),
                "py" => text.contains("sys.platform != \"darwin\""),
                _ => false,
            };
        if mac_only {
            continue;
        }
        for (i, l) in text.lines().enumerate() {
            let names_host = l.contains(HOST);
            let reads_key = l.contains(KEY) && READS.iter().any(|r| l.contains(r));
            if names_host || reads_key {
                out.push(v(
                    "R15-xai-mac-only",
                    &rel,
                    format!(
                        "line {}: {} outside a mac-only module: `{}`",
                        i + 1,
                        if names_host {
                            "names the xAI endpoint"
                        } else {
                            "reads the xAI key"
                        },
                        l.trim()
                    ),
                ));
            }
        }
    }
    out.sort_by(|a, b| {
        (a.subject.clone(), a.detail.clone()).cmp(&(b.subject.clone(), b.detail.clone()))
    });
    out
}

/// Every file under `roots` (no symlinks, no `target/`, `.git/`, `node_modules/`). Used by
/// `xai-audit`, which also looks at gitignored, box-local files.
pub fn walk_files(repo: &Path, roots: &[&str]) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let mut stack: Vec<std::path::PathBuf> = roots.iter().map(|r| repo.join(r)).collect();
    while let Some(d) = stack.pop() {
        let Ok(md) = std::fs::symlink_metadata(&d) else {
            continue;
        };
        if md.file_type().is_symlink() {
            continue;
        }
        if md.is_dir() {
            if d.file_name().is_some_and(|n| {
                n == "target" || n == "node_modules" || n == ".git" || n == "skills"
            }) {
                continue;
            }
            if let Ok(rd) = std::fs::read_dir(&d) {
                stack.extend(rd.flatten().map(|e| e.path()));
            }
        } else {
            out.push(d);
        }
    }
    out.sort();
    out
}

/// R15 (manifest half): a Mode 3 crate may depend on an HTTP / AI client only as a
/// `cfg(target_os = "macos")` target dependency, so no Linux build can link one.
pub fn check_mode3_http_mac_only(meta: &Value) -> Vec<Violation> {
    let modes = workspace_modes(meta);
    let mut out = Vec::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let name = p["name"].as_str().unwrap_or("");
        if modes.get(name).and_then(|m| m.as_deref()) != Some("mode3") {
            continue;
        }
        for d in p["dependencies"].as_array().into_iter().flatten() {
            let dn = d["name"].as_str().unwrap_or("");
            if NET_AI_DENY.contains(&dn)
                && d["kind"].is_null()
                && d["target"].as_str() != Some("cfg(target_os = \"macos\")")
            {
                out.push(v("R15-xai-mac-only", name, format!("depends on `{dn}` outside [target.'cfg(target_os = \"macos\")'.dependencies]")));
            }
        }
    }
    out
}

fn cell(v: &Value) -> String {
    match v {
        Value::Array(a) => a
            .iter()
            .map(|x| {
                x.as_str()
                    .map(String::from)
                    .unwrap_or_else(|| x.to_string())
            })
            .collect::<Vec<_>>()
            .join("<br>"),
        Value::Null => "—".into(),
        Value::String(s) => s.replace('|', "\\|"),
        other => other.to_string(),
    }
}

/// Render the board. `usefulness`: (app, metrics) from m2.erd.usefulness envelopes.
pub fn render_roadmap_md(roadmap: &Value, usefulness: &[(String, Value)]) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# {}\n\n",
        roadmap["title"].as_str().unwrap_or("Roadmap")
    ));
    s.push_str("<!-- GENERATED from ROADMAP.circuits.json by `opgrok-mode-gate roadmap-md`. Do not edit by hand; `--check` fails on drift. -->\n\n");
    if let Some(d) = roadmap["description"].as_str() {
        s.push_str(d);
        s.push_str("\n\n");
    }
    s.push_str("## Circuits\n\n| id | mode | status | binary | inputs | outputs | provenance | proof | next |\n|---|---|---|---|---|---|---|---|---|\n");
    for c in roadmap["circuits"].as_array().into_iter().flatten() {
        let proof: Vec<String> = c["proof"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| {
                format!(
                    "{}: {}",
                    p["constraint"].as_str().unwrap_or(""),
                    p["status"].as_str().unwrap_or("")
                )
            })
            .collect();
        s.push_str(&format!(
            "| `{}` | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            c["id"].as_str().unwrap_or(""),
            cell(&c["mode"]),
            cell(&c["status"]),
            cell(&c["binary"]),
            cell(&c["inputs"]),
            cell(&c["outputs"]),
            cell(&c["provenance"]),
            if proof.is_empty() {
                "—".into()
            } else {
                proof.join("<br>")
            },
            cell(&c["next"])
        ));
    }
    s.push_str("\n## Usefulness per app graph\n\nShare of ERD nodes + edges backed by a verified Mode 1 certificate (`certified` or `simulated`) versus covered only by a generated Mode 3 prediction. Computed by `m2.erd.usefulness`.\n\n");
    if usefulness.is_empty() {
        s.push_str("_No usefulness envelopes found in `concepts/*/docs/out/usefulness/` or `modes/examples/*/out/usefulness/`._\n");
    } else {
        s.push_str("| app graph | elements | certified | simulated | refuted | inconclusive | generated-only | uncovered | usefulness | backed vs generated |\n|---|---|---|---|---|---|---|---|---|---|\n");
        for (app, m) in usefulness {
            let pct = |x: &Value| {
                x.as_f64()
                    .map(|f| format!("{:.1}%", f * 100.0))
                    .unwrap_or_else(|| "—".into())
            };
            let c = &m["counts"];
            s.push_str(&format!(
                "| `{app}` | {} | {} | {} | {} | {} | {} | {} | **{}** | {} |\n",
                m["total_elements"],
                c["certified"],
                c["simulated"],
                c["refuted"],
                c["inconclusive"],
                c["generated"],
                c["none"],
                pct(&m["usefulness"]),
                pct(&m["backed_vs_generated"])
            ));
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
            if from == "m2" {
                m2deps.push(to);
            }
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
        assert!(rules
            .iter()
            .any(|(r, d)| *r == "R2-mode2-no-net-ai" && d.contains("ureq")));
        assert!(
            rules
                .iter()
                .any(|(r, d)| *r == "R2-mode2-no-net-ai" && d.contains("rustls")),
            "transitive dep caught"
        );
    }

    #[test]
    fn mode2_linking_mode3_and_mode1_linking_mode3_are_caught() {
        let v = check_dependency_rules(&meta(Some(("m2", "m3"))));
        assert!(v.iter().any(|x| x.rule == "R2-mode2-isolation"));
        let mut m = meta(None);
        m["resolve"]["nodes"][3]["dependencies"] = json!(["art", "m3"]);
        assert!(check_dependency_rules(&m)
            .iter()
            .any(|x| x.rule == "R3-mode1-isolation"));
        let mut m = meta(None);
        m["resolve"]["nodes"][2]["dependencies"] = json!(["art", "m1"]);
        assert!(check_dependency_rules(&m)
            .iter()
            .any(|x| x.rule == "R4-mode3-isolation"));
    }

    #[test]
    fn mode4_must_stay_local_and_mode1_may_link_mode1() {
        let mut m = meta(None);
        m["workspace_members"] = json!(["art", "m2", "m3", "m1", "m4", "c1"]);
        m["packages"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "m4", "name": "m4", "metadata": {"supergrok": {"mode": "mode4"}}}));
        m["packages"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "c1", "name": "c1", "metadata": {"supergrok": {"mode": "mode1"}}}));
        m["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "m4", "dependencies": ["art", "m2"]}));
        m["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "c1", "dependencies": ["art", "m1", "m2"]}));
        assert_eq!(check_dependency_rules(&m), vec![]);
        m["resolve"]["nodes"][6]["dependencies"] = json!(["art", "m3"]);
        assert!(check_dependency_rules(&m)
            .iter()
            .any(|x| x.rule == "R10-mode4-local"));
        m["resolve"]["nodes"][6]["dependencies"] = json!(["art", "ureq"]);
        assert!(check_dependency_rules(&m)
            .iter()
            .any(|x| x.rule == "R10-mode4-local" && x.detail.contains("rustls")));
    }

    #[test]
    fn appendix_writers_are_caught() {
        let d = std::env::temp_dir().join(format!("sg-gate-r11-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("ops/scripts")).unwrap();
        std::fs::write(
            d.join("ops/scripts/ok.sh"),
            "#!/bin/sh\nopgrok-m4 verify c --baseline \"$BASELINE\"\n",
        )
        .unwrap();
        assert_eq!(check_no_appendix_writers(&d, &[]), vec![]);
        std::fs::write(
            d.join("ops/scripts/bad.sh"),
            "cp -r out \"$BASELINE/desk\"\n",
        )
        .unwrap();
        assert!(check_no_appendix_writers(&d, &[])
            .iter()
            .any(|x| x.rule == "R11-appendix-read-only"));
        let m = json!({"circuits": [{"appendix_folder": "x"}]});
        assert!(check_no_appendix_writers(&d, &[("ROUTING.json", &m)])
            .iter()
            .any(|x| x.subject == "ROUTING.json"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn xai_outside_mac_only_modules_is_caught() {
        let d = std::env::temp_dir().join(format!("sg-gate-r15-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("m/src")).unwrap();
        let host = ["api", "x", "ai"].join(".");
        let key = ["XAI", "API", "KEY"].join("_");
        std::fs::write(d.join("m/src/ok.rs"), format!("#![cfg(target_os = \"macos\")]\n//! xai-mac-only\nconst U: &str = \"https://{host}\";\nfn k() {{ std::env::var(\"{key}\"); }}\n")).unwrap();
        std::fs::write(
            d.join("m/src/doc.rs"),
            format!("//! set {key} on the Mac\n"),
        )
        .unwrap();
        assert_eq!(
            check_xai_mac_only(&d, &walk_files(&d, &["m"])),
            vec![],
            "mac-only module and a mere mention pass"
        );
        std::fs::write(
            d.join("m/src/bad.rs"),
            format!("fn k() {{ let _ = std::env::var(\"{key}\"); }}\n"),
        )
        .unwrap();
        std::fs::write(
            d.join("m/src/bad.py"),
            format!("URL = 'https://{host}/v1'\n"),
        )
        .unwrap();
        let v = check_xai_mac_only(&d, &walk_files(&d, &["m"]));
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v.iter().all(|x| x.rule == "R15-xai-mac-only"));
        std::fs::remove_dir_all(&d).unwrap();
        let meta = json!({"workspace_members": ["m3"], "packages": [{"id": "m3", "name": "m3", "metadata": {"supergrok": {"mode": "mode3"}},
            "dependencies": [{"name": "ureq", "kind": null, "target": null}]}], "resolve": {"nodes": []}});
        assert_eq!(check_mode3_http_mac_only(&meta).len(), 1);
        let meta = json!({"workspace_members": ["m3"], "packages": [{"id": "m3", "name": "m3", "metadata": {"supergrok": {"mode": "mode3"}},
            "dependencies": [{"name": "ureq", "kind": null, "target": "cfg(target_os = \"macos\")"}]}], "resolve": {"nodes": []}});
        assert_eq!(check_mode3_http_mac_only(&meta), vec![]);
    }

    #[test]
    fn missing_mode_tag_is_caught() {
        let mut m = meta(None);
        m["packages"][1]["metadata"] = Value::Null;
        assert!(check_dependency_rules(&m)
            .iter()
            .any(|x| x.rule == "R1-mode-tag"));
    }

    // ---- R9 proof receipt ----
    fn proof_fixture() -> (std::path::PathBuf, Value, Value) {
        let d = std::env::temp_dir().join(format!(
            "sg-gate-r9-{}-{}",
            std::process::id(),
            rand_suffix()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("proofs/SupergrokTracn")).unwrap();
        std::fs::write(
            d.join("proofs/lean-toolchain"),
            "leanprover/lean4:v4.12.0\n",
        )
        .unwrap();
        std::fs::write(d.join("proofs/lakefile.lean"), "import Lake\n").unwrap();
        std::fs::write(
            d.join("proofs/SupergrokTracn/RateLimit.lean"),
            "theorem t : True := trivial\n",
        )
        .unwrap();
        let sha = |p: &str| opgrok_circuit_artifact::sha256_tag(&std::fs::read(d.join(p)).unwrap());
        let receipt = json!({
            "spec": PROOF_RECEIPT_SPEC,
            "build": {"command": "lake build --wfail", "exit_code": 0},
            "axiom_audit": {"command": "lake env lean Audit/Axioms.lean", "exit_code": 0},
            "theorems": [{"constraint": "C-TB1", "theorem": "SupergrokTracn.refill_le_cap", "kernel_checked": true, "axioms": ["propext"]}],
            "files": {
                "proofs/lean-toolchain": sha("proofs/lean-toolchain"),
                "proofs/lakefile.lean": sha("proofs/lakefile.lean"),
                "proofs/SupergrokTracn/RateLimit.lean": sha("proofs/SupergrokTracn/RateLimit.lean"),
            }
        });
        let constraints = json!({"constraints": [{"id": "C-TB1", "status": "lean_verified",
            "lean": {"file": "proofs/SupergrokTracn/RateLimit.lean", "theorem": "SupergrokTracn.refill_le_cap"}}]});
        (d, receipt, constraints)
    }
    fn rand_suffix() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::SeqCst)
    }
    fn write_receipt(d: &Path, r: &Value) {
        std::fs::write(
            d.join(PROOF_RECEIPT),
            serde_json::to_string_pretty(r).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn r9_forged_log_line_is_not_enough() {
        let (d, _r, c) = proof_fixture();
        std::fs::write(
            d.join("proofs/lake-build.log"),
            "Build completed successfully.\n",
        )
        .unwrap();
        let v = check_proofs(&c, &d);
        assert!(
            v.iter()
                .any(|x| x.rule == "R9-honest-proofs" && x.detail.contains("PROOF_RECEIPT")),
            "{v:?}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn r9_valid_receipt_passes_and_bad_receipts_fail() {
        let (d, r, c) = proof_fixture();
        write_receipt(&d, &r);
        assert!(
            check_proofs(&c, &d).is_empty(),
            "{:?}",
            check_proofs(&c, &d)
        );
        type Mutate = Box<dyn Fn(&mut Value)>;
        let cases: Vec<(&str, Mutate)> = vec![
            (
                "sorryAx",
                Box::new(|r: &mut Value| {
                    r["theorems"][0]["axioms"] = json!(["propext", "sorryAx"])
                }),
            ),
            (
                "lake build --wfail",
                Box::new(|r: &mut Value| r["build"]["command"] = json!("lake build")),
            ),
            (
                "failed lake build",
                Box::new(|r: &mut Value| r["build"]["exit_code"] = json!(1)),
            ),
            (
                "axiom audit",
                Box::new(|r: &mut Value| r["axiom_audit"] = json!(null)),
            ),
            (
                "not kernel-checked",
                Box::new(|r: &mut Value| r["theorems"][0]["kernel_checked"] = json!(false)),
            ),
            (
                "Lean.ofReduceBool",
                Box::new(|r: &mut Value| r["theorems"][0]["axioms"] = json!(["Lean.ofReduceBool"])),
            ),
            (
                "not in the receipt",
                Box::new(|r: &mut Value| r["theorems"] = json!([])),
            ),
            (
                "no sha256",
                Box::new(|r: &mut Value| {
                    r["files"]
                        .as_object_mut()
                        .unwrap()
                        .remove("proofs/SupergrokTracn/RateLimit.lean")
                        .map(|_| ())
                        .unwrap()
                }),
            ),
        ];
        for (want, f) in cases {
            let mut bad = r.clone();
            f(&mut bad);
            write_receipt(&d, &bad);
            let v = check_proofs(&c, &d);
            assert!(
                v.iter().any(|x| x.detail.contains(want)),
                "case {want}: {v:?}"
            );
        }
        // a non-default axiom passes only when the constraint permits it
        let mut ok = r.clone();
        ok["theorems"][0]["axioms"] = json!(["Lean.ofReduceBool"]);
        write_receipt(&d, &ok);
        let mut c2 = c.clone();
        c2["constraints"][0]["lean"]["permitted_axioms"] = json!(["Lean.ofReduceBool"]);
        assert!(check_proofs(&c2, &d).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn r9_changed_proof_file_demotes() {
        let (d, r, mut c) = proof_fixture();
        write_receipt(&d, &r);
        assert!(check_proofs(&c, &d).is_empty());
        std::fs::write(
            d.join("proofs/SupergrokTracn/RateLimit.lean"),
            "theorem t : True := sorry\n",
        )
        .unwrap();
        let v = check_proofs(&c, &d);
        assert!(
            v.iter()
                .any(|x| x.detail.contains("demoted") && x.detail.contains("RateLimit.lean")),
            "{v:?}"
        );
        let ch = recompute_proof_statuses(&mut c, &d, false);
        assert_eq!(ch.len(), 1);
        assert_eq!(c["constraints"][0]["status"], "lean_stated");
        assert!(
            check_proofs(&c, &d).is_empty(),
            "demoted constraint no longer violates"
        );
        // restoring the file and promoting brings it back only through the receipt
        std::fs::write(
            d.join("proofs/SupergrokTracn/RateLimit.lean"),
            "theorem t : True := trivial\n",
        )
        .unwrap();
        recompute_proof_statuses(&mut c, &d, true);
        assert_eq!(c["constraints"][0]["status"], "lean_verified");
        // a toolchain change demotes too
        std::fs::write(
            d.join("proofs/lean-toolchain"),
            "leanprover/lean4:v4.34.1\n",
        )
        .unwrap();
        assert!(check_proofs(&c, &d)
            .iter()
            .any(|x| x.detail.contains("lean-toolchain")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
