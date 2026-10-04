//! The six APPENDIX apps as read-only **conformance fixtures** for the S0 circuits.
//! `fixture_runs` runs the suite on each app in place (no writes) and returns the compact
//! expectation table that `tests/s0_fixtures.rs` pins (`fixtures/baseline/EXPECTED.json`).

use super::suite::{self, SuiteInput};
use opgrok_circuit_artifact::baseline;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub const APPS: [&str; 6] = ["correction", "desk", "dispute", "preprint", "prior", "vdr"];

/// Default baseline location (`SUPERGROK_BASELINE` overrides).
pub fn baseline_root() -> Option<PathBuf> {
    let p = std::env::var_os("SUPERGROK_BASELINE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/workspace/bot/APPENDIX-baseline/APPENDIX"));
    p.join("desk/docs").is_dir().then_some(p)
}

pub fn overlay_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/baseline")
}

/// (expectations, per-app runs, baseline tree hash before, after).
pub type FixtureRuns = (Value, Vec<(String, suite::SuiteRun)>, String, String);

/// Run every circuit on every app. Returns (expectations, full per-app reports, baseline
/// tree hash before, after).
pub fn fixture_runs(base: &Path) -> Result<FixtureRuns, String> {
    let before = baseline::tree_sha256(&baseline::list_tree(base).map_err(|e| e.to_string())?);
    let mut exp = serde_json::Map::new();
    let mut runs = Vec::new();
    for app in APPS {
        let ov = overlay_dir().join(format!("{app}.bans.json"));
        let r = suite::run(&SuiteInput {
            app: app.into(),
            docs: base.join(app).join("docs"),
            overlay: ov.is_file().then_some(ov),
            ..Default::default()
        })?;
        let per: serde_json::Map<String, Value> = r
            .envelopes
            .iter()
            .map(|e| {
                let mut fail: Vec<String> = e.constraints.iter().filter(|c| !c.holds).map(|c| c.constraint_id.clone()).collect();
                fail.sort();
                let mut info: Vec<String> = e.output["rules"].as_array().into_iter().flatten()
                    .filter(|r| r["enforced"] == false && r["holds"] == false)
                    .filter_map(|r| r["id"].as_str().map(String::from)).collect();
                info.sort();
                (e.circuit_id.clone(), json!({"verdict": e.verdict, "failed": fail, "info": info, "findings": e.output["findings"].as_array().map(|a| a.len()).unwrap_or(0)}))
            })
            .collect();
        exp.insert(app.into(), Value::Object(per));
        runs.push((app.to_string(), r));
    }
    let after = baseline::tree_sha256(&baseline::list_tree(base).map_err(|e| e.to_string())?);
    Ok((Value::Object(exp), runs, before, after))
}
