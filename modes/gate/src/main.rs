//! `opgrok-mode-gate check | roadmap-md [--check]`, run from the repo root.

use opgrok_mode_gate::*;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn read_json(p: &Path) -> Result<Value, String> {
    let raw = std::fs::read_to_string(p).map_err(|e| format!("read {}: {e}", p.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", p.display()))
}

pub fn cargo_metadata(repo: &Path) -> Result<Value, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--all-features", "--locked"])
        .current_dir(repo)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        // --locked fails if Cargo.lock is stale or absent (it is gitignored); retry without.
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let out = Command::new(cargo).args(["metadata", "--format-version", "1", "--all-features"]).current_dir(repo).output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into());
        }
        return serde_json::from_slice(&out.stdout).map_err(|e| e.to_string());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

fn usefulness_rows(repo: &Path) -> Vec<(String, Value)> {
    let dir = repo.join("modes/examples/store/usefulness");
    let mut rows = Vec::new();
    let Ok(rd) = std::fs::read_dir(&dir) else { return rows };
    let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    paths.sort();
    for p in paths {
        if let Ok(v) = read_json(&p) {
            rows.push((v["output"]["graph"].as_str().unwrap_or("?").to_string(), v["output"]["metrics"].clone()));
        }
    }
    rows
}

pub fn run_check(repo: &Path) -> Result<Vec<Violation>, String> {
    let meta = cargo_metadata(repo)?;
    let mut out = check_dependency_rules(&meta);
    let modes = workspace_modes(&meta);
    let dirs: Vec<(String, String, PathBuf)> = meta["packages"].as_array().into_iter().flatten()
        .filter_map(|p| {
            let name = p["name"].as_str()?.to_string();
            let mode = modes.get(&name)?.clone()?;
            let dir = Path::new(p["manifest_path"].as_str()?).parent()?.join("src");
            Some((name, mode, dir))
        })
        .collect();
    out.extend(check_sources(&dirs));
    let routing = read_json(&repo.join("modes/ROUTING.json"))?;
    let roadmap = read_json(&repo.join("ROADMAP.circuits.json"))?;
    let constraints = read_json(&repo.join("proofs/CONSTRAINTS.json"))?;
    let appendix = std::env::var("SUPERGROK_APPENDIX_DIR").ok().map(PathBuf::from);
    out.extend(check_routing(&routing, &roadmap, &constraints, &modes, appendix.as_deref(), repo));
    let md = render_roadmap_md(&roadmap, &usefulness_rows(repo));
    if std::fs::read_to_string(repo.join("ROADMAP.circuits.md")).ok().as_deref() != Some(md.as_str()) {
        out.push(Violation { rule: "R6-board-sync", subject: "ROADMAP.circuits.md".into(), detail: "out of date; run `opgrok-mode-gate roadmap-md`".into() });
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let repo = PathBuf::from(std::env::var("SUPERGROK_REPO").unwrap_or_else(|_| ".".into()));
    match args.first().map(String::as_str) {
        Some("check") => match run_check(&repo) {
            Ok(v) if v.is_empty() => {
                let appendix = std::env::var("SUPERGROK_APPENDIX_DIR").map(|a| format!(" (APPENDIX staging checked in {a})")).unwrap_or_else(|_| " (APPENDIX staging folders NOT checked: set SUPERGROK_APPENDIX_DIR)".into());
                println!("MODE GATE: PASS — dependency rules R1–R4, source scan R5, board sync R6, routing R7–R8, proof honesty R9{appendix}");
                ExitCode::SUCCESS
            }
            Ok(v) => {
                for x in &v {
                    println!("{x}");
                }
                println!("MODE GATE: FAIL — {} violation(s)", v.len());
                ExitCode::from(2)
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
        Some("roadmap-md") => {
            let check = args.iter().any(|a| a == "--check");
            let roadmap = match read_json(&repo.join("ROADMAP.circuits.json")) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            let md = render_roadmap_md(&roadmap, &usefulness_rows(&repo));
            let path = repo.join("ROADMAP.circuits.md");
            if check {
                if std::fs::read_to_string(&path).ok().as_deref() == Some(md.as_str()) {
                    println!("ROADMAP.circuits.md in sync");
                    ExitCode::SUCCESS
                } else {
                    println!("ROADMAP.circuits.md drifted; run without --check");
                    ExitCode::from(2)
                }
            } else {
                match std::fs::write(&path, md) {
                    Ok(()) => {
                        println!("wrote {}", path.display());
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        ExitCode::from(1)
                    }
                }
            }
        }
        _ => {
            eprintln!("usage: opgrok-mode-gate check | roadmap-md [--check]   (run from repo root or set SUPERGROK_REPO)");
            ExitCode::from(1)
        }
    }
}
