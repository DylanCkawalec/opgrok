//! Run every S0 circuit against one app definition — the generic conformance run used by
//! `opgrok-m2 suite`, by `opgrok-mode-gate concept new <APP>` (for a brand-new app), and by
//! the baseline fixture tests (`tests/s0_fixtures.rs`).

use super::appdef::{AppDef, Profile};
use super::{bans, collapse, cutoff, grammar, letter, lineup, numerals, pack, quote, route};
use super::{parse_letter, GraphIn, LetterLine};
use opgrok_circuit_artifact::{Envelope, Verdict};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const SUITE_SPEC: &str = "supergrok-tracn.m2-suite.v1";

/// What to run against. Everything is optional except `docs` and `app`; defaults are
/// found from the profile (`docs/out/graph.json`, vdr `contracts/fixture-spine.json`,
/// `out/sources/source.json`, `out/CERTIFICATE.json`, `evidence/packs/*`).
#[derive(Debug, Clone, Default)]
pub struct SuiteInput {
    pub app: String,
    pub docs: PathBuf,
    pub graph: Option<PathBuf>,
    pub letter: Option<PathBuf>,
    pub sources_dir: Option<PathBuf>,
    pub source_pack: Option<PathBuf>,
    pub packs: Option<Vec<pack::PackInput>>,
    /// Fixture overlay (`bans.json` shape) merged into the definition; never written to docs.
    pub overlay: Option<PathBuf>,
}

pub fn default_graph(docs: &Path) -> Option<PathBuf> {
    [
        "out/graph.json",
        "graph.json",
        "10-vdr-tab/evidence/deal-matrix.json",
        "10-vdr-tab/contracts/fixture-spine.json",
    ]
    .iter()
    .map(|r| docs.join(r))
    .find(|p| p.is_file())
}

pub struct SuiteRun {
    pub definition: AppDef,
    pub envelopes: Vec<Envelope>,
    pub report: Value,
}

/// A `docs`-relative label (`../inputs/x` for a sibling of `docs/`), so envelopes never
/// carry a machine-specific absolute path.
fn rel(base: &Path, p: &Path) -> String {
    if let Ok(x) = p.strip_prefix(base) {
        return x.display().to_string();
    }
    if let Some(Ok(x)) = base.parent().map(|par| p.strip_prefix(par)) {
        return format!("../{}", x.display());
    }
    p.display().to_string()
}

pub const CIRCUITS: [&str; 10] = [
    grammar::CIRCUIT_ID,
    collapse::CIRCUIT_ID,
    bans::CIRCUIT_ID,
    cutoff::CIRCUIT_ID,
    lineup::CIRCUIT_ID,
    letter::CIRCUIT_ID,
    pack::CIRCUIT_ID,
    numerals::CIRCUIT_ID,
    quote::CIRCUIT_ID,
    route::CIRCUIT_ID,
];

/// Run one S0 circuit. `graph` overrides `i.graph` (Mode 1 passes the intake's ERD graph).
pub fn run_one(circuit: &str, i: &SuiteInput, graph: Option<&GraphIn>) -> Result<Envelope, String> {
    let mut def = AppDef::load(&i.docs, &i.app)?;
    if let Some(o) = &i.overlay {
        def = def.with_overlay(o)?;
    }
    let owned;
    let g = match graph {
        Some(g) => g,
        None => {
            let gpath = i
                .graph
                .clone()
                .or_else(|| default_graph(&i.docs))
                .ok_or("no graph")?;
            let b = std::fs::read(&gpath).map_err(|e| format!("{}: {e}", gpath.display()))?;
            owned = GraphIn::from_bytes(&rel(&i.docs, &gpath), &b)?;
            &owned
        }
    };
    let lines: Vec<LetterLine> = match &i.letter {
        Some(p) => parse_letter(
            &serde_json::from_slice(
                &std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?,
            )
            .map_err(|e| e.to_string())?,
        )?,
        None => vec![],
    };
    let sp: Option<Value> = i
        .source_pack
        .clone()
        .or_else(|| Some(i.docs.join("out/sources/source.json")))
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok());
    match circuit {
        grammar::CIRCUIT_ID => grammar::run(&def, g),
        collapse::CIRCUIT_ID => collapse::run(&def, g),
        bans::CIRCUIT_ID => bans::run(&def, g, &lines),
        cutoff::CIRCUIT_ID => cutoff::run(&def, g, sp.as_ref()),
        lineup::CIRCUIT_ID => lineup::run(&def, g),
        letter::CIRCUIT_ID => letter::run(&def, g, &lines),
        pack::CIRCUIT_ID => pack::run(
            &def.app,
            &i.docs,
            &i.packs
                .clone()
                .unwrap_or_else(|| pack::default_inputs(&i.docs)),
        ),
        numerals::CIRCUIT_ID => numerals::run(&def, g, &lines),
        quote::CIRCUIT_ID => quote::run(&def, g, i.sources_dir.as_deref(), sp.as_ref()),
        route::CIRCUIT_ID => route::run(&def),
        other => Err(format!(
            "unknown S0 circuit `{other}` (known: {})",
            CIRCUITS.join(", ")
        )),
    }
}

pub fn run(i: &SuiteInput) -> Result<SuiteRun, String> {
    let mut def = AppDef::load(&i.docs, &i.app)?;
    if let Some(o) = &i.overlay {
        def = def.with_overlay(o)?;
    }
    let gpath = i
        .graph
        .clone()
        .or_else(|| default_graph(&i.docs))
        .ok_or("no graph: pass --graph")?;
    let gbytes = std::fs::read(&gpath).map_err(|e| format!("{}: {e}", gpath.display()))?;
    let g = GraphIn::from_bytes(&rel(&i.docs, &gpath), &gbytes)?;
    let lines: Vec<LetterLine> = match &i.letter {
        Some(p) => {
            let v: Value = serde_json::from_slice(
                &std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?,
            )
            .map_err(|e| format!("{}: {e}", p.display()))?;
            parse_letter(&v)?
        }
        None => vec![],
    };
    let sp = i.source_pack.clone().or_else(|| {
        let p = i.docs.join("out/sources/source.json");
        p.is_file().then_some(p)
    });
    let source_pack: Option<Value> = sp
        .as_ref()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok());
    let packs = i
        .packs
        .clone()
        .unwrap_or_else(|| pack::default_inputs(&i.docs));
    let envs = vec![
        grammar::run(&def, &g)?,
        collapse::run(&def, &g)?,
        bans::run(&def, &g, &lines)?,
        cutoff::run(&def, &g, source_pack.as_ref())?,
        lineup::run(&def, &g)?,
        letter::run(&def, &g, &lines)?,
        pack::run(&def.app, &i.docs, &packs)?,
        numerals::run(&def, &g, &lines)?,
        quote::run(&def, &g, i.sources_dir.as_deref(), source_pack.as_ref())?,
        route::run(&def)?,
    ];
    let report = json!({
        "spec": SUITE_SPEC,
        "app": def.app,
        "profile": def.profile.map(Profile::tag),
        "definition_sha256": def.digest(),
        "graph": g.input(),
        "letter_lines": lines.len(),
        "circuits": envs.iter().map(|e| json!({
            "circuit": e.circuit_id,
            "verdict": e.verdict,
            "failed": e.constraints.iter().filter(|c| !c.holds).map(|c| c.constraint_id.clone()).collect::<Vec<_>>(),
            "findings": e.output["findings"].as_array().map(|a| a.len()).unwrap_or(0),
            "content_hash": e.content_hash,
        })).collect::<Vec<_>>(),
        "pass": envs.iter().filter(|e| e.verdict == Verdict::Pass).count(),
        "total": envs.len(),
    });
    Ok(SuiteRun {
        definition: def,
        envelopes: envs,
        report,
    })
}

/// Write each envelope as `<dir>/<circuit_id>.json` and the summary as `<dir>/SUITE.json`.
pub fn write(run: &SuiteRun, dir: &Path) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut out = Vec::new();
    for e in &run.envelopes {
        let p = dir.join(format!("{}.json", e.circuit_id));
        std::fs::write(&p, e.to_pretty_json() + "\n")
            .map_err(|x| format!("{}: {x}", p.display()))?;
        out.push(p);
    }
    let p = dir.join("SUITE.json");
    std::fs::write(
        &p,
        serde_json::to_string_pretty(&run.report).unwrap() + "\n",
    )
    .map_err(|x| format!("{}: {x}", p.display()))?;
    out.push(p);
    Ok(out)
}
