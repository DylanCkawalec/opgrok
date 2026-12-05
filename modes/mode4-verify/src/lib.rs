//! supergrok-tracn **APPENDIX parity check** (crate `mode4-verify`, binary `opgrok-m4`) — readiness verification of a bin-concept.
//! Its verdict is "APPENDIX parity READY"; that is not "PCVC Mode 4 READY" (reserved, see NAMING.md).
//!
//! Before anything could be proposed for APPENDIX, the parity check triple-checks a concept
//! folder against the sealed, read-only APPENDIX baseline:
//!
//! 1. **Parity** — the concept's `docs/` has every file and folder the matching (or
//!    nearest) APPENDIX app has, and the baseline pin recorded in `CONCEPT.json` still
//!    matches the baseline on disk.
//! 2. **Integrity** — sha256 manifest of every doc and output; every claim certificate,
//!    prediction and envelope verifies; the concept pack verifies and its tamper copy
//!    fails closed; JSON / CSV parse; instances validate against the concept's schemas;
//!    the pack graph obeys the room grammar; the probe routing is complete and lawful.
//! 3. **Quality** — beyond parity: the binary/schema docs exist, a usefulness score is
//!    recorded and recomputes, no generated-only claim is presented as a fact, links
//!    resolve inside the doc set, and traces are recorded.
//!
//! The parity check never writes to the baseline: the output path is refused if it resolves inside
//! it, and the baseline tree hash is recomputed after the run and compared (check M4-RO).
//! Its last step is a report. If every check passes it says "ready to ask the user";
//! it does not copy, propose, or send anything.

pub mod jsonschema;
pub mod s0q;

use opgrok_circuit_artifact::baseline::{self, TreeEntry};
use opgrok_circuit_artifact::cert::{Certificate, Prediction, Provenance};
use opgrok_circuit_artifact::pack::generated_saved_writes;
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus,
    SchemaRef, Verdict, ENVELOPE_SPEC,
};
use opgrok_mode2_runtime::usefulness::{self, load_dir};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const REPORT_SPEC: &str = "supergrok-tracn.mode4-readiness.v1";
pub const CIRCUIT_ID: &str = "m4.concept.verify";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Folder inside the concept where the report goes. Never part of the proposed doc set.
pub const REPORT_DIR: &str = "docs/out/mode4";
/// The binary/schema docs a concept must add beyond parity.
pub const BINARY_DOCS: &[&str] = &[
    "schemas/BINARY.md",
    "schemas/intake.schema.json",
    "schemas/question.schema.json",
    "schemas/probe-routing.json",
    "schemas/claim-certificate.schema.json",
    "schemas/prediction.schema.json",
    "schemas/envelope.schema.json",
];
pub const ROUTES: &[&str] = &[
    "core-memory",
    "m1-certificate",
    "m2-compute",
    "external-source",
    "owner-note",
    "m3-generation",
];

#[derive(Debug, Clone)]
pub struct Check {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub pass: bool,
    pub detail: String,
    pub items: Vec<String>,
}

impl Check {
    fn new(id: &'static str, group: &'static str, name: &'static str) -> Self {
        Check {
            id,
            group,
            name,
            pass: true,
            detail: String::new(),
            items: Vec::new(),
        }
    }
    fn fail(&mut self, item: impl Into<String>) {
        self.pass = false;
        self.items.push(item.into());
    }
    fn to_json(&self) -> Value {
        json!({"id": self.id, "group": self.group, "name": self.name, "pass": self.pass, "detail": self.detail, "items": self.items})
    }
}

pub struct Options {
    pub concept: PathBuf,
    pub baseline: PathBuf,
    /// Override CONCEPT.json `baseline.app`.
    pub app: Option<String>,
}

pub struct Report {
    pub ready: bool,
    pub json: Value,
    pub markdown: String,
    pub envelope: Envelope,
}

fn rd(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("read {}: {e}", p.display()))
}
fn rj(p: &Path) -> Result<Value, String> {
    serde_json::from_slice(&rd(p)?).map_err(|e| format!("parse {}: {e}", p.display()))
}

/// Is `p` (existing or not) inside `dir`? Compares canonical paths of the nearest existing ancestors.
pub fn inside(p: &Path, dir: &Path) -> bool {
    let canon = |x: &Path| -> PathBuf {
        let mut cur = x.to_path_buf();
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
                _ => return x.to_path_buf(),
            }
        }
    };
    canon(p).starts_with(canon(dir))
}

fn csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut q = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (q, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            (true, '"') => q = false,
            (true, c) => cell.push(c),
            (false, '"') => q = true,
            (false, ',') => row.push(std::mem::take(&mut cell)),
            (false, '\n') => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            (false, '\r') => {}
            (false, c) => cell.push(c),
        }
    }
    if q {
        return Err("unterminated quote".into());
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    Ok(rows
        .into_iter()
        .filter(|r| !(r.len() == 1 && r[0].is_empty()))
        .collect())
}

/// Gap markers `opgrok-mode-gate concept new` writes into the standards docs; Q6 fails on any.
pub const TODO_MARKERS: &[&str] = &["TODO-fill", "TODO-justify", "TODO-judgment"];

/// Files of the concept that would be proposed (docs/** minus the parity report folder `out/mode4`).
fn proposed(concept: &Path) -> Result<Vec<TreeEntry>, String> {
    let all = baseline::list_tree(&concept.join("docs")).map_err(|e| format!("list docs: {e}"))?;
    Ok(all
        .into_iter()
        .filter(|e| !(e.path == "out/mode4" || e.path.starts_with("out/mode4/")))
        .collect())
}

pub fn verify(o: &Options) -> Result<Report, String> {
    let c = &o.concept;
    let b = &o.baseline;
    if inside(c, b) {
        return Err(format!(
            "concept {} is inside the baseline {}; refusing",
            c.display(),
            b.display()
        ));
    }
    if inside(&c.join(REPORT_DIR), b) {
        return Err("report folder resolves inside the baseline; refusing".into());
    }
    let base_before =
        baseline::list_tree(b).map_err(|e| format!("list baseline {}: {e}", b.display()))?;
    let base_hash_before = baseline::tree_sha256(&base_before);
    let meta = rj(&c.join("CONCEPT.json"))?;
    let concept_id = meta["concept"].as_str().unwrap_or("").to_string();
    let app = o
        .app
        .clone()
        .or_else(|| meta["baseline"]["app"].as_str().map(String::from))
        .unwrap_or_default();
    let target_app = meta["app"].as_str().unwrap_or(&app).to_string();
    let docs = c.join("docs");
    let out = docs.join("out");
    let prop = proposed(c)?;
    let prop_paths: BTreeSet<String> = prop.iter().map(|e| e.path.clone()).collect();
    let mut checks: Vec<Check> = Vec::new();

    // ---------------- 1. parity ----------------
    let mut p1 = Check::new(
        "P1",
        "parity",
        "baseline app resolved (declared vs nearest)",
    );
    let ranking = baseline::nearest_apps(b, &prop_paths).map_err(|e| e.to_string())?;
    let apps: Vec<String> = ranking.iter().map(|(a, _)| a.clone()).collect();
    if !apps.contains(&app) {
        p1.fail(format!(
            "declared baseline app `{app}` is not an app in the baseline ({apps:?})"
        ));
    }
    p1.detail = format!(
        "declared `{app}`; nearest by path overlap: {}",
        ranking
            .iter()
            .take(3)
            .map(|(a, s)| format!("{a} {:.2}", s))
            .collect::<Vec<_>>()
            .join(", ")
    );
    checks.push(p1);

    let base_app: Vec<TreeEntry> = if apps.contains(&app) {
        baseline::list_tree(&b.join(&app).join("docs")).map_err(|e| e.to_string())?
    } else {
        vec![]
    };
    // Layout profile: from the baseline app's path set (a new app: the concept's own).
    let layout = if base_app.is_empty() {
        s0q::layout_of(prop_paths.iter().map(|x| x.as_str()))
    } else {
        s0q::layout_of(base_app.iter().map(|e| e.path.as_str()))
    };
    let mut p2 = Check::new(
        "P2",
        "parity",
        "every baseline doc/folder present at the same path",
    );
    let concept_dirs: BTreeSet<&str> = prop
        .iter()
        .filter(|e| e.is_dir)
        .map(|e| e.path.as_str())
        .collect();
    let concept_files: BTreeSet<&str> = prop
        .iter()
        .filter(|e| !e.is_dir)
        .map(|e| e.path.as_str())
        .collect();
    for e in &base_app {
        let ok = if e.is_dir {
            concept_dirs.contains(e.path.as_str())
        } else {
            concept_files.contains(e.path.as_str())
        };
        if !ok {
            p2.fail(format!(
                "missing {}{}",
                e.path,
                if e.is_dir { "/" } else { "" }
            ));
        }
    }
    let nfiles = base_app.iter().filter(|e| !e.is_dir).count();
    let ndirs = base_app.len() - nfiles;
    p2.detail = format!(
        "{} of {} baseline paths present ({} files, {} folders in APPENDIX/{app}/docs)",
        base_app.len() - p2.items.len(),
        base_app.len(),
        nfiles,
        ndirs
    );
    checks.push(p2);

    let mut p3 = Check::new(
        "P3",
        "parity",
        "baseline pin in CONCEPT.json matches the baseline on disk",
    );
    let now_hash = baseline::tree_sha256(&base_app);
    let pinned = meta["baseline"]["tree_sha256"].as_str().unwrap_or("");
    if pinned != now_hash {
        p3.fail(format!("pinned {pinned}, baseline now {now_hash}: re-derive the concept against the current baseline"));
    }
    p3.detail = format!("APPENDIX/{app}/docs tree {now_hash}");
    checks.push(p3);

    // ---------------- 2. integrity ----------------
    let mut i1 = Check::new(
        "I1",
        "integrity",
        "sha256 manifest of every doc, output, input and crate file",
    );
    let mut manifest: Vec<Value> = Vec::new();
    for e in prop.iter().filter(|e| !e.is_dir) {
        if e.sha256 == "symlink-not-followed" {
            i1.fail(format!("docs/{} is a symlink", e.path));
        }
        manifest
            .push(json!({"path": format!("docs/{}", e.path), "sha256": e.sha256, "bytes": e.size}));
    }
    for sub in ["inputs", "crate"] {
        if let Ok(t) = baseline::list_tree(&c.join(sub)) {
            for e in t
                .iter()
                .filter(|e| !e.is_dir && !e.path.starts_with("target/"))
            {
                manifest.push(json!({"path": format!("{sub}/{}", e.path), "sha256": e.sha256, "bytes": e.size}));
            }
        }
    }
    if let Ok(bytes) = std::fs::read(c.join("CONCEPT.json")) {
        manifest.push(
            json!({"path": "CONCEPT.json", "sha256": sha256_tag(&bytes), "bytes": bytes.len()}),
        );
    }
    manifest.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    let manifest_sha = sha256_tag(
        opgrok_circuit_artifact::canonical_json(&Value::Array(manifest.clone())).as_bytes(),
    );
    i1.detail = format!("{} files, manifest {manifest_sha}", manifest.len());
    checks.push(i1);

    let mut i2 = Check::new(
        "I2",
        "integrity",
        "every claim certificate and prediction verifies; certificates name the concept binary",
    );
    let certs = load_dir::<Certificate>(&out, "certificates").unwrap_or_default();
    let preds = load_dir::<Prediction>(&out, "predictions").unwrap_or_default();
    let want_bin = meta["binary"]["name"].as_str().unwrap_or("");
    for x in &certs {
        if let Err(e) = x.item.verify() {
            i2.fail(format!("{}: {e}", x.path));
        }
        if x.item.binary.name != want_bin {
            i2.fail(format!(
                "{} was produced by {}, not the concept binary {want_bin}",
                x.path, x.item.binary.name
            ));
        }
    }
    for x in &preds {
        if let Err(e) = x.item.verify() {
            i2.fail(format!("{}: {e}", x.path));
        }
        if x.item.concept != concept_id {
            i2.fail(format!(
                "{} is staged in {}, not {concept_id}",
                x.path, x.item.concept
            ));
        }
    }
    if certs.is_empty() {
        i2.fail("no claim certificates in docs/out/certificates");
    }
    i2.detail = format!("{} certificates, {} predictions", certs.len(), preds.len());
    checks.push(i2);

    let mut i3 = Check::new(
        "I3",
        "integrity",
        "every envelope in out/ verifies (content hash + seal rules)",
    );
    let mut nenv = 0;
    for e in baseline::list_tree(&out)
        .unwrap_or_default()
        .iter()
        .filter(|e| !e.is_dir && e.path.ends_with(".json") && !e.path.starts_with("mode4/"))
    {
        let Ok(v) = rj(&out.join(&e.path)) else {
            continue;
        };
        if v["spec"] != ENVELOPE_SPEC {
            continue;
        }
        nenv += 1;
        match serde_json::from_value::<Envelope>(v) {
            Ok(env) => {
                if let Err(err) = env.verify() {
                    i3.fail(format!("out/{}: {err}", e.path));
                }
            }
            Err(err) => i3.fail(format!("out/{}: {err}", e.path)),
        }
    }
    i3.detail = format!("{nenv} envelopes");
    checks.push(i3);

    let mut i4 = Check::new(
        "I4",
        "integrity",
        "concept pack verifies, tamper/ fails closed, root copies equal out/",
    );
    // v1 (legacy) or room-kernel spec v2, dispatched on specVersion
    match opgrok_circuit_artifact::pack_v2::verify_concept_pack(&out) {
        Ok(pc) => {
            for f in ["graph.json", "letter.pdf", "CERTIFICATE.json"] {
                if std::fs::read(docs.join(f)).ok() != std::fs::read(out.join(f)).ok() {
                    i4.fail(format!("docs/{f} differs from docs/out/{f}"));
                }
            }
            for cr in &pc.claim_certificates {
                if !certs.iter().any(|x| {
                    x.item.certificate_id == cr.id
                        && x.item.certificate_sha256 == cr.certificate_sha256
                }) {
                    i4.fail(format!(
                        "pack names {} but the store has no matching certificate",
                        cr.id
                    ));
                }
            }
            i4.detail = format!(
                "spec v{}, {} members, {} claim certificates, {}",
                pc.spec_version,
                pc.members,
                pc.claim_certificates.len(),
                pc.certificate_sha256
            );
        }
        Err(e) => {
            for x in e {
                i4.fail(x);
            }
        }
    }
    checks.push(i4);

    let mut i5 = Check::new(
        "I5",
        "integrity",
        "schema docs validate: JSON/CSV parse, instances match schemas, grammar, probe routing",
    );
    let mut parsed = 0;
    for e in prop.iter().filter(|e| !e.is_dir) {
        let p = docs.join(&e.path);
        if e.path.ends_with(".json") {
            parsed += 1;
            if let Err(x) = rj(&p) {
                i5.fail(x);
            }
        } else if e.path.ends_with(".csv") {
            parsed += 1;
            // Leading `#` lines are comments (the Mode 1 dataset loader skips them the same way).
            let strip = |t: String| -> String {
                t.lines()
                    .filter(|l| !l.starts_with('#'))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            match String::from_utf8(rd(&p)?)
                .map_err(|e| e.to_string())
                .map(strip)
                .and_then(|t| csv_rows(&t))
            {
                Ok(rows) => {
                    let w = rows.first().map(|r| r.len()).unwrap_or(0);
                    if let Some((i, r)) = rows.iter().enumerate().find(|(_, r)| r.len() != w) {
                        i5.fail(format!(
                            "docs/{}: row {} has {} columns, header has {w}",
                            e.path,
                            i + 1,
                            r.len()
                        ));
                    }
                }
                Err(x) => i5.fail(format!("docs/{}: {x}", e.path)),
            }
        }
    }
    let schemas = docs.join("schemas");
    // App catalogs live in the profile's catalog folder (vdr: 10-vdr-tab/contracts/);
    // the binary docs (question/intake/routing schemas) are always in schemas/.
    let catalogs = {
        let d = docs.join(layout.catalog_dir());
        if d.is_dir() {
            d
        } else {
            schemas.clone()
        }
    };
    let mut inst = 0;
    let mut against = |schema: &str, files: Vec<PathBuf>, i5: &mut Check| {
        let s = match rj(&schemas.join(schema)) {
            Ok(s) => s,
            Err(e) => {
                i5.fail(e);
                return;
            }
        };
        for f in files {
            inst += 1;
            match rj(&f) {
                Ok(v) => {
                    for err in jsonschema::validate(&s, &v).into_iter().take(5) {
                        i5.fail(format!(
                            "{} vs {schema}: {err}",
                            f.strip_prefix(c).unwrap_or(&f).display()
                        ));
                    }
                }
                Err(e) => i5.fail(e),
            }
        }
    };
    let ls = |sub: &str| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(out.join(sub))
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.extension().is_some_and(|x| x == "json")
                    && !p.file_name().unwrap().to_string_lossy().starts_with("._")
            })
            .collect();
        v.sort();
        v
    };
    against("claim-certificate.schema.json", ls("certificates"), &mut i5);
    against("prediction.schema.json", ls("predictions"), &mut i5);
    let envs: Vec<PathBuf> = ["envelopes", "runs", "usefulness"]
        .iter()
        .flat_map(|s| ls(s))
        .filter(|p| rj(p).map(|v| v["spec"] == ENVELOPE_SPEC).unwrap_or(false))
        .collect();
    against("envelope.schema.json", envs, &mut i5);
    against(
        "intake.schema.json",
        vec![c.join("inputs/intake.json")],
        &mut i5,
    );
    against(
        "certificate.schema.json",
        vec![out.join("CERTIFICATE.json")],
        &mut i5,
    );
    // grammar: pack graph kinds / verbs / trust against schemas/graph.schema.json
    if let (Ok(gs), Ok(g)) = (
        rj(&catalogs.join("graph.schema.json")),
        rj(&out.join("graph.json")),
    ) {
        let set = |k: &str| -> BTreeSet<String> {
            gs[k]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        };
        let (kinds, verbs, banned, trust) = (
            set("nodeKinds"),
            set("edgeVerbs"),
            set("forbiddenRelations"),
            set("trust"),
        );
        for n in g["nodes"].as_array().into_iter().flatten() {
            let k = n["k"].as_str().or(n["kind"].as_str()).unwrap_or("");
            if !kinds.contains(k) && k != "gap" {
                i5.fail(format!(
                    "node {} kind `{k}` is not in graph.schema.json nodeKinds",
                    n["id"]
                ));
            }
            if let Some(t) = n["trust"].as_str() {
                if !trust.contains(t)
                    && !trust.contains(&t.replace("NeedsEvidence", "Needs evidence"))
                {
                    i5.fail(format!("node {} trust `{t}` not in {trust:?}", n["id"]));
                }
            }
        }
        for e in g["edges"].as_array().into_iter().flatten() {
            let v = e["v"].as_str().or(e["verb"].as_str()).unwrap_or("");
            if banned.contains(v) || !verbs.contains(v) {
                i5.fail(format!(
                    "edge {} verb `{v}` is forbidden or undeclared",
                    e["id"]
                ));
            }
        }
    } else {
        i5.fail("schemas/graph.schema.json or out/graph.json unreadable");
    }
    // probe routing: complete, unique, lawful
    match (
        rj(&catalogs.join("probes.catalog.json")),
        rj(&schemas.join("probe-routing.json")),
    ) {
        (Ok(pc), Ok(pr)) => {
            let probes: BTreeMap<String, Value> = pc["probes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p["id"].as_str().map(|i| (i.to_string(), p.clone())))
                .collect();
            let claims: BTreeSet<String> = rj(&c.join("inputs/intake.json"))
                .ok()
                .and_then(|v| v["claims"].as_array().cloned())
                .unwrap_or_default()
                .iter()
                .filter_map(|x| x["claim_id"].as_str().map(String::from))
                .collect();
            let mut seen = BTreeSet::new();
            for r in pr["routes"].as_array().into_iter().flatten() {
                let id = r["probe_id"].as_str().unwrap_or("");
                if !seen.insert(id.to_string()) {
                    i5.fail(format!("probe {id} routed twice"));
                }
                let Some(p) = probes.get(id) else {
                    i5.fail(format!("routing names unknown probe {id}"));
                    continue;
                };
                let order: Vec<&str> = r["order"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str())
                    .collect();
                if order.is_empty() || order.iter().any(|x| !ROUTES.contains(x)) {
                    i5.fail(format!(
                        "{id}: order {order:?} must be non-empty and use only {ROUTES:?}"
                    ));
                }
                let rank = |x: &str| ROUTES.iter().position(|y| *y == x).unwrap_or(99);
                if order.windows(2).any(|w| rank(w[0]) > rank(w[1])) {
                    i5.fail(format!("{id}: order {order:?} breaks the derivation order core > m1 > m2 > external > note > m3"));
                }
                if p["origin"] == "owner"
                    && order
                        .iter()
                        .any(|x| *x == "m3-generation" || *x == "external-source")
                {
                    i5.fail(format!("{id}: owner-origin probe routed to search or generation (owner probes are never searched)"));
                }
                if order.contains(&"m3-generation")
                    && r["generated_may_save"].as_bool().unwrap_or(true)
                {
                    i5.fail(format!(
                        "{id}: m3-generation route must set generated_may_save=false"
                    ));
                }
                // pcvc: every non-core helper return (external lookup or AI generation) is tagged,
                // says whether core / deterministic could serve it, and what the Linux binaries prove.
                let needs_pcvc = order
                    .iter()
                    .any(|x| *x == "m3-generation" || *x == "external-source");
                let pc = &r["pcvc"];
                if needs_pcvc {
                    let kinds: Vec<&str> = pc["kind"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|x| x.as_str())
                        .collect();
                    if !pc.is_object()
                        || kinds.is_empty()
                        || kinds.iter().any(|k| *k != "lookup" && *k != "generative")
                    {
                        i5.fail(format!("{id}: routes to a non-core helper but has no pcvc tag {{kind: [lookup|generative]}}"));
                    }
                    if order.contains(&"m3-generation") && !kinds.contains(&"generative") {
                        i5.fail(format!(
                            "{id}: m3-generation route must be tagged pcvc kind generative"
                        ));
                    }
                    if !pc["could_serve_instead"].is_string()
                        || pc["could_serve_instead"].as_str().unwrap_or("").is_empty()
                    {
                        i5.fail(format!("{id}: pcvc.could_serve_instead missing (core | deterministic | none, with reason)"));
                    }
                    for k in [
                        "data",
                        "schema",
                        "io",
                        "smoke",
                        "matrix",
                        "independent_graph",
                    ] {
                        if !pc["linux_proves"][k].is_string() {
                            i5.fail(format!("{id}: pcvc.linux_proves.{k} missing"));
                        }
                    }
                    if pc["saved_writes"] != 0 {
                        i5.fail(format!(
                            "{id}: pcvc.saved_writes must be 0 (coverage never paints Saved)"
                        ));
                    }
                } else if !pc.is_null() {
                    i5.fail(format!(
                        "{id}: pcvc tag on a route with no external-source or m3-generation step"
                    ));
                }
                for cl in r["claims"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str())
                {
                    if !claims.contains(cl) {
                        i5.fail(format!(
                            "{id}: names claim {cl} that is not in inputs/intake.json"
                        ));
                    }
                }
            }
            for id in probes.keys() {
                if !seen.contains(id) {
                    i5.fail(format!("probe {id} has no route"));
                }
            }
            let _ = write!(i5.detail, "{} probes routed; ", seen.len());
        }
        _ => i5.fail("schemas/probes.catalog.json or schemas/probe-routing.json unreadable"),
    }
    // every probe record is a typed question (schemas/question.schema.json)
    if let (Ok(qs), Ok(pc)) = (
        rj(&schemas.join("question.schema.json")),
        rj(&catalogs.join("probes.catalog.json")),
    ) {
        for pr in pc["probes"].as_array().into_iter().flatten() {
            inst += 1;
            for err in jsonschema::validate(&qs, pr).into_iter().take(3) {
                i5.fail(format!("probe {} vs question.schema.json: {err}", pr["id"]));
            }
        }
    } else {
        i5.fail("schemas/question.schema.json or schemas/probes.catalog.json unreadable");
    }
    let _ = write!(
        i5.detail,
        "{parsed} JSON/CSV docs parsed, {inst} instances validated"
    );
    checks.push(i5);

    // ---------------- 3. quality ----------------
    let mut q1 = Check::new(
        "Q1",
        "quality",
        "binary/schema docs beyond parity are present",
    );
    let base_set: BTreeSet<&str> = base_app.iter().map(|e| e.path.as_str()).collect();
    for d in BINARY_DOCS {
        if !concept_files.contains(d) {
            q1.fail(format!("missing {d}"));
        }
    }
    let extras: Vec<&str> = concept_files
        .iter()
        .filter(|p| !base_set.contains(*p))
        .copied()
        .collect();
    q1.detail = format!(
        "{} of {} required binary docs; {} files beyond the baseline app",
        BINARY_DOCS.len() - q1.items.len(),
        BINARY_DOCS.len(),
        extras.len()
    );
    checks.push(q1);

    let mut q2 = Check::new(
        "Q2",
        "quality",
        "usefulness score recorded, current, and reproducible (Mode 2 recompute)",
    );
    let erd_bytes = rd(&c.join("inputs/erd.graph.json")).unwrap_or_default();
    let erd: Value = serde_json::from_slice(&erd_bytes).unwrap_or(Value::Null);
    let app_id = erd
        .get("appId")
        .or_else(|| erd.get("app"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut score = Value::Null;
    match rj(&out.join(format!("usefulness/{app_id}.json")))
        .and_then(|v| serde_json::from_value::<Envelope>(v).map_err(|e| e.to_string()))
    {
        Ok(u) => {
            if let Err(e) = u.verify() {
                q2.fail(format!("usefulness envelope: {e}"));
            }
            if u.input["graph_sha256"].as_str() != Some(&sha256_tag(&erd_bytes)) {
                q2.fail("usefulness was computed for a different ERD hash");
            }
            let src = u.input["graph_source"].as_str().unwrap_or("");
            match usefulness::evaluate(src, &erd_bytes, &certs, &preds) {
                Ok(again) => {
                    if again.content_hash != u.content_hash {
                        q2.fail(format!(
                            "recompute gives {} but recorded {}",
                            again.content_hash, u.content_hash
                        ));
                    }
                }
                Err(e) => q2.fail(format!("recompute failed: {e}")),
            }
            score = u.output["metrics"].clone();
            q2.detail = format!(
                "{app_id}: usefulness {:.3} ({} of {} backed), backed vs generated {:.3}",
                score["usefulness"].as_f64().unwrap_or(0.0),
                score["backed"],
                score["total_elements"],
                score["backed_vs_generated"].as_f64().unwrap_or(0.0)
            );
        }
        Err(e) => q2.fail(format!("no usefulness envelope for {app_id}: {e}")),
    }
    checks.push(q2);

    let mut q3 = Check::new(
        "Q3",
        "quality",
        "no generated-only claim is presented as a fact",
    );
    let good_cert = |id: &str| {
        certs.iter().any(|x| {
            x.item.certificate_id == id
                && x.item.verify().is_ok()
                && x.item.verdict == opgrok_circuit_artifact::cert::CertVerdict::Certified
                && x.item.provenance != Provenance::Generated
        })
    };
    if let Ok(g) = rj(&out.join("graph.json")) {
        let gsw = generated_saved_writes(&g);
        if gsw != 0 {
            q3.fail(format!(
                "pack graph marks {gsw} non-certified element(s) as fact"
            ));
        }
        for e in g["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .chain(g["edges"].as_array().into_iter().flatten())
        {
            if e["fact"] == true
                && !e["certificates"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|cr| {
                        cr["verdict"] == "certified" && good_cert(cr["id"].as_str().unwrap_or(""))
                    })
            {
                q3.fail(format!(
                    "{} is marked fact without a verified certified certificate",
                    e["id"]
                ));
            }
        }
    }
    for x in &preds {
        if x.item.provenance != Provenance::Generated || x.item.status != "uncertified" {
            q3.fail(format!("{} is not generated/uncertified", x.path));
        }
    }
    for x in &certs {
        if x.item.provenance == Provenance::Generated
            && x.item.verdict == opgrok_circuit_artifact::cert::CertVerdict::Certified
        {
            q3.fail(format!("{} certifies a generated claim", x.path));
        }
    }
    // the letter: FACTS section names only certified certificates, never a prediction
    let pred_re = Regex::new(r"pred-[0-9a-f]{16}").unwrap();
    let cert_re = Regex::new(r"cert-[0-9a-f]{16}").unwrap();
    if let Ok(pdf) = std::fs::read(out.join("letter.pdf")) {
        let text = String::from_utf8_lossy(&pdf).to_string();
        let mut in_facts = false;
        for line in text.lines().filter_map(|l| {
            l.strip_prefix('(')
                .and_then(|r| r.rfind(") Tj").map(|i| r[..i].to_string()))
        }) {
            if line.starts_with("FACTS") {
                in_facts = true;
                continue;
            }
            if !line.starts_with(' ') && !line.is_empty() {
                in_facts = false;
            }
            if in_facts {
                if pred_re.is_match(&line) {
                    q3.fail(format!("letter FACTS line names a prediction: {line}"));
                }
                for m in cert_re.find_iter(&line) {
                    if !good_cert(m.as_str()) {
                        q3.fail(format!("letter FACTS line names {} which is not a verified certified certificate", m.as_str()));
                    }
                }
            }
        }
    } else {
        q3.fail("out/letter.pdf unreadable");
    }
    // prose: a line that names a prediction id must label it as generated
    for e in prop.iter().filter(|e| {
        !e.is_dir
            && (e.path.ends_with(".md") || e.path.ends_with(".txt") || e.path.ends_with(".html"))
    }) {
        let t = String::from_utf8_lossy(&rd(&docs.join(&e.path)).unwrap_or_default()).to_string();
        for (n, l) in t.lines().enumerate() {
            if pred_re.is_match(l)
                && ![
                    "generated",
                    "GENERATED",
                    "uncertified",
                    "prediction",
                    "predicted",
                ]
                .iter()
                .any(|w| l.contains(w))
            {
                q3.fail(format!(
                    "docs/{}:{}: names a prediction without labelling it generated",
                    e.path,
                    n + 1
                ));
            }
        }
    }
    q3.detail = format!(
        "{} predictions checked, letter and prose scanned",
        preds.len()
    );
    checks.push(q3);

    let mut q4 = Check::new("Q4", "quality", "links resolve inside the proposed doc set");
    let md_link = Regex::new(r#"\]\(([^)\s]+)(?:\s+"[^"]*")?\)"#).unwrap();
    let html_link = Regex::new(r#"(?:href|src)="([^"]+)""#).unwrap();
    let (mut local, mut external) = (0, 0);
    for e in prop
        .iter()
        .filter(|e| !e.is_dir && (e.path.ends_with(".md") || e.path.ends_with(".html")))
    {
        let t = String::from_utf8_lossy(&rd(&docs.join(&e.path)).unwrap_or_default()).to_string();
        let re = if e.path.ends_with(".md") {
            &md_link
        } else {
            &html_link
        };
        let base = Path::new(&e.path).parent().unwrap_or(Path::new(""));
        for cap in re.captures_iter(&t) {
            let target = cap[1].to_string();
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("mailto:")
                || target.starts_with("data:")
            {
                external += 1;
                continue;
            }
            let path_part = target
                .split('#')
                .next()
                .unwrap_or("")
                .split('?')
                .next()
                .unwrap_or("");
            if path_part.is_empty() {
                continue;
            }
            local += 1;
            let decoded = path_part.replace("%20", " ");
            let joined = normalize(&base.join(&decoded));
            match joined {
                Some(j) if prop_paths.contains(&j) => {}
                Some(j) => q4.fail(format!(
                    "docs/{} -> {target} (resolves to docs/{j}, not in the doc set)",
                    e.path
                )),
                None => q4.fail(format!(
                    "docs/{} -> {target} (escapes docs/; would break once proposed)",
                    e.path
                )),
            }
        }
    }
    q4.detail = format!("{local} local links checked, {external} external links listed but not fetched (no network in the parity check)");
    checks.push(q4);

    let mut q5 = Check::new(
        "Q5",
        "quality",
        "traces recorded and every certificate indexed",
    );
    let trace = String::from_utf8_lossy(&std::fs::read(out.join("TRACE.txt")).unwrap_or_default())
        .to_string();
    if trace.is_empty() {
        q5.fail("out/TRACE.txt missing");
    }
    for v in ["Certified", "Refuted", "Inconclusive"] {
        if certs.iter().any(|x| format!("{:?}", x.item.verdict) == v)
            && !trace.contains(&format!("verdict        {v}"))
        {
            q5.fail(format!("no trace of a {v} certificate"));
        }
    }
    for x in &preds {
        if !trace.contains(&format!("TRACE {}  (GENERATED", x.item.prediction_id)) {
            q5.fail(format!("no trace of prediction {}", x.item.prediction_id));
        }
    }
    let index = rj(&out.join("INDEX.json")).unwrap_or(Value::Null);
    for x in &certs {
        if !index["certificates"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|r| r["id"] == x.item.certificate_id.as_str())
        {
            q5.fail(format!("{} not in INDEX.json", x.item.certificate_id));
        }
    }
    q5.detail = format!(
        "{} trace blocks, {} certificates indexed",
        trace.matches("TRACE ").count(),
        certs.len()
    );
    checks.push(q5);

    let mut q6 = Check::new(
        "Q6",
        "quality",
        "no scaffold stubs left (the concept's own content, not template text)",
    );
    if c.join("SCAFFOLD-TODO.md").exists() {
        q6.fail("SCAFFOLD-TODO.md still present at the concept root");
    }
    let mut scanned = 0;
    for e in prop.iter().filter(|e| !e.is_dir) {
        let b = rd(&docs.join(&e.path)).unwrap_or_default();
        scanned += 1;
        if b.windows(13).any(|w| w == b"SCAFFOLD-STUB") {
            q6.fail(format!("docs/{} is still a scaffold stub", e.path));
        }
        // Standards-doc gaps written by `concept new` (PIPE-FIT, IMPLEMENTATION, JUDGES,
        // MAPPING, shelfBans proposal, questions catalog stub).
        for m in TODO_MARKERS {
            if b.windows(m.len()).any(|w| w == m.as_bytes()) {
                q6.fail(format!("docs/{} still has a {m} marker", e.path));
            }
        }
    }
    q6.detail = format!(
        "{scanned} proposed files scanned for SCAFFOLD-STUB and {}",
        TODO_MARKERS.join(", ")
    );
    checks.push(q6);

    // ---------------- S0 Mode 2 circuits (D-1..D-12) ----------------
    let q7r = s0q::q7(c, b, &app, &target_app);
    let mut q7 = Check::new(
        "Q7",
        "quality",
        "S0 Mode 2 circuits on the concept's own definition + ERD: no defect beyond the baseline app's (D-1..D-12)",
    );
    q7.detail = q7r.detail.clone();
    for i in &q7r.items {
        q7.fail(i.clone());
    }
    checks.push(q7);

    // ---------------- read-only guarantee ----------------
    let base_after = baseline::list_tree(b).map_err(|e| e.to_string())?;
    let mut ro = Check::new(
        "M4-RO",
        "read-only",
        "baseline untouched by this run (tree hash before == after)",
    );
    let base_hash_after = baseline::tree_sha256(&base_after);
    if base_hash_after != base_hash_before {
        ro.fail(format!(
            "baseline tree changed during the run: {base_hash_before} -> {base_hash_after}"
        ));
    }
    ro.detail = format!("{} entries, {base_hash_before}", base_before.len());
    checks.push(ro);

    // ---------------- doc list ----------------
    let base_files: BTreeMap<&str, &str> = base_app
        .iter()
        .filter(|e| !e.is_dir)
        .map(|e| (e.path.as_str(), e.sha256.as_str()))
        .collect();
    let target_tree = baseline::list_tree(&b.join(&target_app).join("docs")).unwrap_or_default();
    let target_files: BTreeMap<&str, &str> = target_tree
        .iter()
        .filter(|e| !e.is_dir)
        .map(|e| (e.path.as_str(), e.sha256.as_str()))
        .collect();
    // Promotion list: only files that are new at the target. Sealed bytes, identical
    // files and concept variants of existing non-sealed files are reported, not promoted.
    let mut doc_list: Vec<Value> = Vec::new();
    let mut not_promoted: Vec<Value> = Vec::new();
    for e in prop.iter().filter(|e| !e.is_dir) {
        let at_target = target_files.get(e.path.as_str());
        let (action, why) = if let Some(rule) = s0q::sealed(&e.path, layout) {
            (
                "kept from baseline (sealed)",
                format!("{rule}; {}", s0q::SEALED_CITE),
            )
        } else {
            match at_target {
                None => ("promote", "absent at target (new, additive)".to_string()),
                Some(h) if *h == e.sha256 => {
                    ("no-op (identical)", "same bytes at target".to_string())
                }
                Some(_) => (
                    "kept from baseline (concept variant not promoted)",
                    "a different file exists at the target; the baseline copy stays".to_string(),
                ),
            }
        };
        let row = json!({
            "appendix_path": format!("APPENDIX/{target_app}/docs/{}", e.path),
            "concept_path": format!("docs/{}", e.path),
            "folder": e.path.split('/').next().filter(|_| e.path.contains('/')).unwrap_or("."),
            "sha256": e.sha256,
            "bytes": e.size,
            "kind": if base_files.contains_key(e.path.as_str()) { "parity" } else { "extra" },
            "at_target_today": match at_target { None => "absent", Some(h) if *h == e.sha256 => "identical", Some(_) => "differs" },
            "action": action,
            "why": why,
        });
        if action == "promote" {
            doc_list.push(row);
        } else {
            not_promoted.push(row);
        }
    }
    let np_counts: BTreeMap<String, usize> =
        not_promoted.iter().fold(BTreeMap::new(), |mut m, r| {
            *m.entry(r["action"].as_str().unwrap_or("").to_string())
                .or_insert(0) += 1;
            m
        });

    let ready = checks.iter().all(|c| c.pass);
    let failed: Vec<&str> = checks.iter().filter(|c| !c.pass).map(|c| c.id).collect();
    let final_step = if ready {
        "APPENDIX parity READY — every parity, integrity and quality check passed against the read-only APPENDIX copy. This is not PCVC Mode 4 READY. Nothing was copied to APPENDIX; the user decides."
    } else {
        "APPENDIX parity NOT READY — fix the failed checks and run the parity check again. Nothing was copied to APPENDIX."
    };
    let json = json!({
        "spec": REPORT_SPEC,
        "concept": concept_id,
        "baseline": {"path": b.display().to_string(), "app": app, "target_app": target_app, "tree_sha256_before": base_hash_before, "tree_sha256_after": base_hash_after, "ranking": ranking.iter().map(|(a, s)| json!({"app": a, "overlap": s})).collect::<Vec<_>>()},
        "binary": {"name": "opgrok-m4", "version": VERSION, "mode": "mode4"},
        "checks": checks.iter().map(|c| c.to_json()).collect::<Vec<_>>(),
        "usefulness": score,
        "manifest": {"files": manifest, "sha256": manifest_sha},
        "layout": layout.tag(),
        "docs_for_appendix": doc_list,
        "not_promoted": {"counts": np_counts, "files": not_promoted, "sealed_rule": s0q::SEALED_CITE},
        "s0": q7r.report,
        "summary": {"ready": ready, "appendixParityReady": ready, "pcvcMode4Ready": false, "pcvcMode4Status": "not-assessed", "passed": checks.len() - failed.len(), "total": checks.len(), "failed": failed},
        "final_step": final_step,
        "writes": format!("only {}/{REPORT_DIR}/ inside the concept; never the baseline", c.display()),
    });
    let markdown = render_md(&json);
    let mut env = Envelope::new(
        CIRCUIT_ID,
        VERSION,
        Mode::Mode4Verify,
        SchemaRef {
            id: "m4.concept.verify.input".into(),
            version: 1,
            fields: vec![
                FieldSpec::req("concept", T::String, ""),
                FieldSpec::req("baseline_app", T::String, ""),
                FieldSpec::req("baseline_tree_sha256", T::String, ""),
                FieldSpec::req("manifest_sha256", T::String, ""),
            ],
            closed: true,
        },
        SchemaRef {
            id: "m4.concept.verify.output".into(),
            version: 1,
            fields: vec![
                FieldSpec::req("ready", T::Bool, ""),
                FieldSpec::req("checks", T::Array, ""),
                FieldSpec::req("docs", T::Integer, ""),
                FieldSpec::req("final_step", T::String, ""),
            ],
            closed: true,
        },
    );
    env.input = json!({"concept": concept_id, "baseline_app": app, "baseline_tree_sha256": base_hash_before, "manifest_sha256": manifest_sha});
    env.output = json!({"ready": ready, "checks": checks.iter().map(|c| json!({"id": c.id, "pass": c.pass})).collect::<Vec<_>>(), "docs": doc_list.len(), "final_step": final_step});
    env.constraints = checks
        .iter()
        .map(|c| ConstraintCheck {
            constraint_id: format!("C-M4-{}", c.id),
            holds: c.pass,
            proof_status: ProofStatus::RuntimeChecked,
            detail: c.name.into(),
        })
        .collect();
    env.verdict = if ready { Verdict::Pass } else { Verdict::Fail };
    env.guidance = Guidance {
        summary: final_step.into(),
        next_actions: if ready {
            vec![
                "Show READINESS.md to the user and ask whether to propose these docs for APPENDIX."
                    .into(),
            ]
        } else {
            failed.iter().map(|f| format!("fix {f}")).collect()
        },
        read_first: vec![format!("{REPORT_DIR}/READINESS.md")],
    };
    env.telemetry.run_id = format!("m4-{}-{}", concept_id, &manifest_sha[7..19]);
    let envelope = env.seal().map_err(|e| e.to_string())?;
    Ok(Report {
        ready,
        json,
        markdown,
        envelope,
    })
}

/// Lexically normalise a relative path; None if it climbs above the root.
fn normalize(p: &Path) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for comp in p.components() {
        match comp {
            std::path::Component::Normal(x) => parts.push(x.to_string_lossy().to_string()),
            std::path::Component::ParentDir => {
                parts.pop()?;
            }
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

fn render_md(r: &Value) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "# APPENDIX parity readiness — {}\n",
        r["concept"].as_str().unwrap_or("")
    );
    let _ = writeln!(s, "**{}**\n", r["final_step"].as_str().unwrap_or(""));
    let _ = writeln!(
        s,
        "Baseline (read-only): `{}`, app `{}`, tree `{}` (unchanged after the run: `{}`).\n",
        r["baseline"]["path"].as_str().unwrap_or(""),
        r["baseline"]["app"].as_str().unwrap_or(""),
        r["baseline"]["tree_sha256_before"].as_str().unwrap_or(""),
        r["baseline"]["tree_sha256_before"] == r["baseline"]["tree_sha256_after"]
    );
    let _ = writeln!(
        s,
        "| Check | Group | What | Result | Detail |\n|---|---|---|---|---|"
    );
    for c in r["checks"].as_array().into_iter().flatten() {
        let _ = writeln!(
            s,
            "| {} | {} | {} | {} | {} |",
            c["id"].as_str().unwrap_or(""),
            c["group"].as_str().unwrap_or(""),
            c["name"].as_str().unwrap_or(""),
            if c["pass"] == true {
                "PASS"
            } else {
                "**FAIL**"
            },
            c["detail"].as_str().unwrap_or("").replace('|', "\\|")
        );
    }
    for c in r["checks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["pass"] == false)
    {
        let _ = writeln!(s, "\n### {} failures\n", c["id"].as_str().unwrap_or(""));
        for i in c["items"].as_array().into_iter().flatten().take(40) {
            let _ = writeln!(s, "- {}", i.as_str().unwrap_or("").replace('|', "\\|"));
        }
    }
    let _ = writeln!(
        s,
        "\n## Promotion list: docs that would go to APPENDIX ({} files, new at the target only)\n",
        r["docs_for_appendix"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0)
    );
    let _ = writeln!(
        s,
        "| APPENDIX path | kind | at target today | sha256 | bytes |\n|---|---|---|---|---|"
    );
    for d in r["docs_for_appendix"].as_array().into_iter().flatten() {
        let _ = writeln!(
            s,
            "| `{}` | {} | {} | `{}` | {} |",
            d["appendix_path"].as_str().unwrap_or(""),
            d["kind"].as_str().unwrap_or(""),
            d["at_target_today"].as_str().unwrap_or(""),
            d["sha256"].as_str().unwrap_or(""),
            d["bytes"]
        );
    }
    let np = &r["not_promoted"];
    let _ = writeln!(
        s,
        "\n## Not promoted ({} files; sealed rule: {})\n",
        np["files"].as_array().map(|a| a.len()).unwrap_or(0),
        np["sealed_rule"].as_str().unwrap_or("")
    );
    for (k, v) in np["counts"].as_object().into_iter().flatten() {
        let _ = writeln!(s, "- {k}: {v}");
    }
    if let Some(d) = r["s0"]["d_items"].as_array() {
        let _ = writeln!(s, "\n## S0 defect list (D-1..D-12) on this concept\n\n| D | what | constraints | status |\n|---|---|---|---|");
        for x in d {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} |",
                x["id"].as_str().unwrap_or(""),
                x["what"].as_str().unwrap_or(""),
                x["constraints"]
                    .as_array()
                    .map(|a| a
                        .iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(", "))
                    .unwrap_or_default(),
                x["status"].as_str().unwrap_or("")
            );
        }
    }
    let _ = writeln!(s, "\nManifest of {} files (docs, inputs, crate, CONCEPT.json): `{}`. Full list in READINESS.json.", r["manifest"]["files"].as_array().map(|a| a.len()).unwrap_or(0), r["manifest"]["sha256"].as_str().unwrap_or(""));
    let _ = writeln!(
        s,
        "\nThe parity check wrote only this report. It never writes to the baseline."
    );
    s
}

/// Write the report into `<concept>/docs/out/mode4/` (refused if that is inside the baseline).
pub fn write_report(o: &Options, r: &Report) -> Result<PathBuf, String> {
    let dir = o.concept.join(REPORT_DIR);
    if inside(&dir, &o.baseline) {
        return Err("refusing to write inside the baseline".into());
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut j = serde_json::to_string_pretty(&r.json).map_err(|e| e.to_string())?;
    j.push('\n');
    std::fs::write(dir.join("READINESS.json"), j).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("READINESS.md"), &r.markdown).map_err(|e| e.to_string())?;
    let mut e = serde_json::to_string_pretty(&r.envelope).map_err(|e| e.to_string())?;
    e.push('\n');
    std::fs::write(dir.join("envelope.json"), e).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    //! Hermetic: a synthetic baseline (one app `desk` holding the concept's own baseline paths, plus a
    //! second app) and a copy of the committed desk concept, both in a fresh temp folder. The real
    //! APPENDIX is never touched by these tests.
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static N: AtomicUsize = AtomicUsize::new(0);

    fn repo_concept() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../concepts/bin-concept-desk")
    }

    fn copy_tree(from: &Path, to: &Path, skip: &dyn Fn(&Path) -> bool) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if skip(&p) || baseline::ignored(&e.file_name().to_string_lossy()) {
                continue;
            }
            let t = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy_tree(&p, &t, skip);
            } else {
                std::fs::copy(&p, &t).unwrap();
            }
        }
    }

    struct Fx {
        root: PathBuf,
        concept: PathBuf,
        base: PathBuf,
    }
    impl Drop for Fx {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
    impl Fx {
        fn new() -> Fx {
            let root = std::env::temp_dir().join(format!(
                "opgrok-m4-test-{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::SeqCst)
            ));
            let _ = std::fs::remove_dir_all(&root);
            let src = repo_concept();
            let concept = root.join("concept");
            copy_tree(&src.join("docs"), &concept.join("docs"), &|p| {
                p.ends_with("out/mode4")
            });
            copy_tree(&src.join("inputs"), &concept.join("inputs"), &|_| false);
            let mut meta = rj(&src.join("CONCEPT.json")).unwrap();
            // synthetic baseline: app `desk` = the pinned baseline paths, bytes taken from the concept
            let base = root.join("baseline");
            let app = base.join("desk/docs");
            std::fs::create_dir_all(&app).unwrap();
            for p in meta["baseline"]["paths"].as_array().unwrap() {
                let p = p.as_str().unwrap();
                let (rel, dir) = match p.strip_suffix('/') {
                    Some(r) => (r, true),
                    None => (p, false),
                };
                if dir || concept.join("docs").join(rel).is_dir() {
                    std::fs::create_dir_all(app.join(rel)).unwrap();
                } else {
                    std::fs::create_dir_all(app.join(rel).parent().unwrap()).unwrap();
                    std::fs::copy(concept.join("docs").join(rel), app.join(rel)).unwrap();
                }
            }
            std::fs::create_dir_all(base.join("other/docs")).unwrap();
            std::fs::write(base.join("other/docs/README.md"), "# other\n").unwrap();
            let tree = baseline::list_tree(&app).unwrap();
            meta["baseline"]["tree_sha256"] = json!(baseline::tree_sha256(&tree));
            std::fs::write(
                concept.join("CONCEPT.json"),
                serde_json::to_string_pretty(&meta).unwrap(),
            )
            .unwrap();
            Fx {
                root,
                concept,
                base,
            }
        }
        fn opts(&self) -> Options {
            Options {
                concept: self.concept.clone(),
                baseline: self.base.clone(),
                app: None,
            }
        }
        fn base_hash(&self) -> String {
            baseline::tree_sha256(&baseline::list_tree(&self.base).unwrap())
        }
    }

    fn check<'a>(r: &'a Report, id: &str) -> &'a Value {
        r.json["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap_or_else(|| panic!("no check {id}"))
    }
    fn failed(r: &Report) -> Vec<String> {
        r.json["checks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|c| c["pass"] == false)
            .map(|c| c["id"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn q7_flags_a_defect_the_baseline_app_does_not_have() {
        let fx = Fx::new();
        let gp = fx.concept.join("inputs/erd.graph.json");
        let mut g = rj(&gp).unwrap();
        g["edges"].as_array_mut().unwrap().push(json!({"id": "e.avg", "v": "AVERAGE", "from": "n.measure", "to": "n.claim", "trust": "Saved"}));
        std::fs::write(&gp, serde_json::to_string_pretty(&g).unwrap()).unwrap();
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        let q7 = check(&r, "Q7");
        assert_eq!(q7["pass"], false, "{}", r.markdown);
        assert!(q7["items"].to_string().contains("C-BN1"), "{q7}");
        assert!(r.json["s0"]["new"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == "C-BN1"));
    }

    #[test]
    fn q7_reports_inherited_defects_without_failing() {
        let fx = Fx::new();
        let r = verify(&fx.opts()).unwrap();
        assert_eq!(check(&r, "Q7")["pass"], true, "{}", r.markdown);
        let d = r.json["s0"]["d_items"].as_array().unwrap();
        assert_eq!(d.len(), 12);
        for x in d {
            if ["D-9", "D-10", "D-11"].contains(&x["id"].as_str().unwrap()) {
                assert!(x["status"]
                    .as_str()
                    .unwrap()
                    .starts_with("not machine-checked"));
            }
        }
    }

    #[test]
    fn promotion_list_is_only_new_files_and_never_sealed_bytes() {
        let fx = Fx::new();
        let r = verify(&fx.opts()).unwrap();
        let promote = r.json["docs_for_appendix"].as_array().unwrap();
        assert!(!promote.is_empty());
        for d in promote {
            assert_eq!(d["action"], "promote");
            assert_eq!(d["at_target_today"], "absent");
            let p = d["concept_path"]
                .as_str()
                .unwrap()
                .trim_start_matches("docs/");
            assert!(
                s0q::sealed(p, s0q::Layout::Canonical).is_none(),
                "{p} is sealed"
            );
        }
        let np = r.json["not_promoted"]["files"].as_array().unwrap();
        let action = |path: &str| {
            np.iter()
                .find(|x| x["concept_path"] == path)
                .map(|x| x["action"].clone())
        };
        assert_eq!(
            action("docs/out/graph.json").unwrap(),
            "kept from baseline (sealed)"
        );
        assert_eq!(
            action("docs/graph.json").unwrap(),
            "kept from baseline (sealed)"
        );
        // The synthetic baseline holds the concept's own bytes: parity docs are no-ops.
        assert_eq!(action("docs/README.md").unwrap(), "no-op (identical)");
        // A concept variant of an existing non-sealed doc is kept from the baseline.
        std::fs::write(fx.concept.join("docs/README.md"), "# a concept variant\n").unwrap();
        let r2 = verify(&fx.opts()).unwrap();
        let np2 = r2.json["not_promoted"]["files"].as_array().unwrap();
        let row = np2
            .iter()
            .find(|x| x["concept_path"] == "docs/README.md")
            .unwrap();
        assert_eq!(
            row["action"],
            "kept from baseline (concept variant not promoted)"
        );
        assert!(r2.json["docs_for_appendix"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["concept_path"] != "docs/README.md"));
    }

    #[test]
    fn synthetic_concept_is_ready_and_baseline_unchanged() {
        let fx = Fx::new();
        let before = fx.base_hash();
        let r = verify(&fx.opts()).unwrap();
        assert!(r.ready, "failed checks: {:?}\n{}", failed(&r), r.markdown);
        let dir = write_report(&fx.opts(), &r).unwrap();
        assert!(dir.join("READINESS.md").is_file());
        assert_eq!(before, fx.base_hash(), "baseline changed");
        assert_eq!(check(&r, "M4-RO")["pass"], true);
    }

    #[test]
    fn synthetic_concept_missing_parity_fails() {
        let fx = Fx::new();
        std::fs::remove_file(fx.concept.join("docs/BRIEFING.md")).unwrap();
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        assert_eq!(check(&r, "P2")["pass"], false);
        assert!(check(&r, "P2")["items"].to_string().contains("BRIEFING.md"));
    }

    #[test]
    fn synthetic_concept_baseline_drift_breaks_the_pin() {
        let fx = Fx::new();
        std::fs::write(fx.base.join("desk/docs/README.md"), "# changed upstream\n").unwrap();
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        assert_eq!(check(&r, "P3")["pass"], false);
    }

    #[test]
    fn synthetic_concept_tampered_certificate_fails() {
        let fx = Fx::new();
        let dir = fx.concept.join("docs/out/certificates");
        let f = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.extension().is_some_and(|x| x == "json"))
            .unwrap();
        let mut v = rj(&f).unwrap();
        v["claim"]["text"] = json!("tampered claim text");
        std::fs::write(&f, serde_json::to_string_pretty(&v).unwrap()).unwrap();
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        assert_eq!(check(&r, "I2")["pass"], false, "{}", r.markdown);
    }

    #[test]
    fn synthetic_concept_generated_presented_as_fact_fails() {
        let fx = Fx::new();
        let g = fx.concept.join("docs/out/graph.json");
        let mut v = rj(&g).unwrap();
        for n in v["nodes"].as_array_mut().unwrap() {
            // n.person is inconclusive (not backed); n.model is now backed by desk.c8.
            if n["id"] == "n.person" {
                n["fact"] = json!(true);
            }
        }
        std::fs::write(&g, serde_json::to_string_pretty(&v).unwrap()).unwrap();
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        assert_eq!(check(&r, "Q3")["pass"], false, "{}", r.markdown);
        assert_eq!(check(&r, "I4")["pass"], false, "pack must fail closed too");
    }

    #[test]
    fn synthetic_concept_stub_left_fails() {
        let fx = Fx::new();
        std::fs::write(fx.concept.join("SCAFFOLD-TODO.md"), "# todo\n").unwrap();
        std::fs::write(
            fx.concept.join("docs/LOOP.md"),
            "<!-- SCAFFOLD-STUB -->\n# LOOP\n",
        )
        .unwrap();
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        assert_eq!(
            check(&r, "Q6")["items"].as_array().unwrap().len(),
            2,
            "{}",
            r.markdown
        );
    }

    #[test]
    fn synthetic_concept_todo_marker_left_fails() {
        let fx = Fx::new();
        let r0 = verify(&fx.opts()).unwrap();
        let before = check(&r0, "Q6")["items"].as_array().unwrap().len();
        for (i, m) in TODO_MARKERS.iter().enumerate() {
            std::fs::write(
                fx.concept.join(format!("docs/GAP{i}.md")),
                format!("# gap\n| R1 | x | {m}: why |\n"),
            )
            .unwrap();
        }
        let r = verify(&fx.opts()).unwrap();
        assert!(!r.ready);
        assert_eq!(check(&r, "Q6")["pass"], false, "{}", r.markdown);
        assert_eq!(
            check(&r, "Q6")["items"].as_array().unwrap().len(),
            before + TODO_MARKERS.len(),
            "{}",
            r.markdown
        );
    }

    #[test]
    fn refuses_to_write_inside_baseline() {
        let fx = Fx::new();
        let before = fx.base_hash();
        // a concept placed inside the baseline is refused before anything is read or written
        let inner = fx.base.join("desk/docs/concept");
        let o = Options {
            concept: inner.clone(),
            baseline: fx.base.clone(),
            app: None,
        };
        assert!(verify(&o).is_err());
        let r = verify(&fx.opts()).unwrap();
        assert!(write_report(&o, &r).is_err());
        assert!(!inner.exists());
        assert!(inside(&fx.base.join("desk/docs/x/y.json"), &fx.base));
        assert!(!inside(&fx.concept, &fx.base));
        assert_eq!(before, fx.base_hash());
    }
}
