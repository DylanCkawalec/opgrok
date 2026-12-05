//! `opgrok-mode-gate check | roadmap-md [--check]`, run from the repo root.

mod identity;
mod scaffold;
mod scaffold_extras;

use opgrok_mode_gate::*;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Where `xai-audit` looks (including gitignored, box-local files).
const XAI_AUDIT_ROOTS: &[&str] = &["."];

/// R15 scope: every file git would ship (tracked + untracked-not-ignored).
fn shipped_files(repo: &Path) -> Result<Vec<PathBuf>, String> {
    let out = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|s| repo.join(String::from_utf8_lossy(s).as_ref()))
        .collect())
}

/// R16 drive lag: `tools/drive_lag.py` stages every concept's Drive layout in a temp dir
/// and compares its CHECKSUMS.sha256 with the one recorded as verified in
/// `concepts/<c>/.drive-sync.json`. Any `LAG` line is a violation (fix: a Drive sync per
/// tools/DRIVE-SYNC.md). A missing script or python3 is a violation too, so lag cannot hide.
fn check_drive_lag(repo: &Path) -> Vec<Violation> {
    let script = repo.join("tools/drive_lag.py");
    let out = Command::new("python3")
        .arg(&script)
        .arg("--repo")
        .arg(repo)
        .current_dir(repo)
        .output();
    match out {
        Err(e) => vec![Violation {
            rule: "R16-drive-lag",
            subject: "tools/drive_lag.py".into(),
            detail: format!("could not run python3: {e}"),
        }],
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout);
            let mut v: Vec<Violation> = text
                .lines()
                .filter_map(|l| l.strip_prefix("LAG "))
                .map(|rest| {
                    let (c, why) = rest.split_once(' ').unwrap_or((rest, ""));
                    Violation {
                        rule: "R16-drive-lag",
                        subject: format!("concepts/{c}"),
                        detail: format!("DRIVE SYNC PENDING: {why}"),
                    }
                })
                .collect();
            if v.is_empty() && !o.status.success() {
                v.push(Violation {
                    rule: "R16-drive-lag",
                    subject: "tools/drive_lag.py".into(),
                    detail: format!(
                        "exit {:?}: {}",
                        o.status.code(),
                        String::from_utf8_lossy(&o.stderr).trim()
                    ),
                });
            }
            v
        }
    }
}

fn read_json(p: &Path) -> Result<Value, String> {
    let raw = std::fs::read_to_string(p).map_err(|e| format!("read {}: {e}", p.display()))?;
    serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", p.display()))
}

pub fn cargo_metadata(repo: &Path) -> Result<Value, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--all-features",
            "--locked",
        ])
        .current_dir(repo)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        // --locked fails if Cargo.lock is stale or absent (it is gitignored); retry without.
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let out = Command::new(cargo)
            .args(["metadata", "--format-version", "1", "--all-features"])
            .current_dir(repo)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into());
        }
        return serde_json::from_slice(&out.stdout).map_err(|e| e.to_string());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

fn usefulness_rows(repo: &Path) -> Vec<(String, Value)> {
    let mut rows = Vec::new();
    let mut paths: Vec<PathBuf> = Vec::new();
    for parent in ["concepts", "modes/examples"] {
        let Ok(rd) = std::fs::read_dir(repo.join(parent)) else {
            continue;
        };
        for e in rd.flatten() {
            let dir = if parent == "concepts" {
                e.path().join("docs/out/usefulness")
            } else {
                e.path().join("out/usefulness")
            };
            let Ok(u) = std::fs::read_dir(&dir) else {
                continue;
            };
            paths.extend(u.flatten().map(|e| e.path()).filter(|p| {
                p.extension().is_some_and(|x| x == "json")
                    && !p.file_name().unwrap().to_string_lossy().starts_with("._")
            }));
        }
    }
    paths.sort_by_key(|p| p.file_name().map(|n| n.to_os_string()));
    for p in paths {
        if let Ok(v) = read_json(&p) {
            rows.push((
                v["output"]["graph"].as_str().unwrap_or("?").to_string(),
                v["output"]["metrics"].clone(),
            ));
        }
    }
    rows
}

pub fn run_check(repo: &Path) -> Result<Vec<Violation>, String> {
    let meta = cargo_metadata(repo)?;
    let mut out = check_dependency_rules(&meta);
    let modes = workspace_modes(&meta);
    let dirs: Vec<(String, String, PathBuf)> = meta["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|p| {
            let name = p["name"].as_str()?.to_string();
            let mode = modes.get(&name)?.clone()?;
            let dir = Path::new(p["manifest_path"].as_str()?)
                .parent()?
                .join("src");
            Some((name, mode, dir))
        })
        .collect();
    out.extend(check_sources(&dirs));
    let routing = read_json(&repo.join("modes/ROUTING.json"))?;
    let roadmap = read_json(&repo.join("ROADMAP.circuits.json"))?;
    let constraints = read_json(&repo.join("proofs/CONSTRAINTS.json"))?;
    out.extend(check_routing(
        &routing,
        &roadmap,
        &constraints,
        &modes,
        repo,
    ));
    out.extend(check_no_appendix_writers(
        repo,
        &[
            ("modes/ROUTING.json", &routing),
            ("ROADMAP.circuits.json", &roadmap),
        ],
    ));
    let baseline = std::env::var("SUPERGROK_BASELINE_DIR")
        .ok()
        .map(PathBuf::from);
    out.extend(check_concepts(repo, &modes, baseline.as_deref()));
    out.extend(check_mode3_http_mac_only(&meta));
    out.extend(check_xai_mac_only(repo, &shipped_files(repo)?));
    out.extend(check_drive_lag(repo));
    let md = render_roadmap_md(&roadmap, &usefulness_rows(repo));
    if std::fs::read_to_string(repo.join("ROADMAP.circuits.md"))
        .ok()
        .as_deref()
        != Some(md.as_str())
    {
        out.push(Violation {
            rule: "R6-board-sync",
            subject: "ROADMAP.circuits.md".into(),
            detail: "out of date; run `opgrok-mode-gate roadmap-md`".into(),
        });
    }
    Ok(out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let repo = PathBuf::from(std::env::var("SUPERGROK_REPO").unwrap_or_else(|_| ".".into()));
    match args.first().map(String::as_str) {
        Some("check") => match run_check(&repo) {
            Ok(v) if v.is_empty() => {
                let base = std::env::var("SUPERGROK_BASELINE_DIR").map(|a| format!("; R14 baseline drift checked read-only against {a}")).unwrap_or_else(|_| "; R14 baseline drift NOT checked (set SUPERGROK_BASELINE_DIR to a read-only APPENDIX)".into());
                println!("MODE GATE: PASS — R1–R4 dependencies, R5 source scan, R6 board sync, R7 one mode, R8 Mode 3 staged in concepts/, R9 proof receipt, R10 Mode 4 local, R11 APPENDIX read-only, R12–R13 concept shape + schema sync, R15 xAI macOS-only, R16 Drive copy matches the verified sync{base}");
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
        Some("xai-audit") => {
            // Informational: also lists gitignored, box-local files that R15 does not gate.
            let all = walk_files(&repo, XAI_AUDIT_ROOTS);
            let shipped: std::collections::BTreeSet<PathBuf> = shipped_files(&repo)
                .unwrap_or_default()
                .into_iter()
                .map(|p| p.canonicalize().unwrap_or(p))
                .collect();
            let v = check_xai_mac_only(&repo, &all);
            let mut by_file: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            for x in &v {
                *by_file.entry(x.subject.clone()).or_default() += 1;
            }
            let mut gated = 0;
            for (f, n) in &by_file {
                let p = repo.join(f);
                let is_shipped = shipped.contains(&p.canonicalize().unwrap_or(p));
                if is_shipped {
                    gated += 1;
                }
                println!(
                    "{:<8} {n:>3}  {f}",
                    if is_shipped { "SHIPPED" } else { "local" }
                );
            }
            println!("xai-audit: {} file(s) name the xAI endpoint or read the key outside a mac-only module; {gated} shipped (gated by R15), {} gitignored/box-local (not gated, not modified)", by_file.len(), by_file.len() - gated);
            ExitCode::SUCCESS
        }
        Some("proofs") if args.get(1).map(String::as_str) == Some("status") => {
            // Effective Lean status of every constraint from proofs/PROOF_RECEIPT.json.
            // --write demotes stale `lean_verified`; --write --promote also promotes `lean_stated`
            // whose receipt holds. Promotion is never typed by hand.
            let write = args.iter().any(|a| a == "--write");
            let promote = args.iter().any(|a| a == "--promote");
            let path = repo.join("proofs/CONSTRAINTS.json");
            let mut c = match read_json(&path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            let receipt = std::fs::read(repo.join(PROOF_RECEIPT))
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            for k in c["constraints"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|k| !k["lean"].is_null())
            {
                let st = proof_status(k, receipt.as_ref(), &repo);
                println!(
                    "{:<8} {:<14} receipt {}",
                    k["id"].as_str().unwrap_or("?"),
                    k["status"].as_str().unwrap_or("?"),
                    match &st {
                        Ok(()) => "holds".to_string(),
                        Err(e) => format!("does not hold: {e}"),
                    }
                );
            }
            let changes = recompute_proof_statuses(&mut c, &repo, promote);
            for (id, old, new, why) in &changes {
                println!(
                    "{} {id}: {old} -> {new} ({why})",
                    if write { "changed" } else { "would change" }
                );
            }
            if write && !changes.is_empty() {
                let mut t = serde_json::to_string_pretty(&c).unwrap();
                t.push('\n');
                if let Err(e) = std::fs::write(&path, t) {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            }
            ExitCode::SUCCESS
        }
        Some("concept") => match scaffold::run(&repo, &args[1..]) {
            Ok(msg) => {
                print!("{msg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
        _ => {
            eprintln!("usage: opgrok-mode-gate check | roadmap-md [--check] | xai-audit | proofs status [--write [--promote]] | concept new <APP> --baseline <APPENDIX> [--like <app>] [--into <dir>] [--mapped-at YYYY-MM-DD] [--standards <dir>] [--carry <MAPPING.json>]... (a new APP gets the generic S0 starter definition + a Mode 2 suite run in docs/out/mode2/, plus docs/pcvc/MAPPING.json, PIPE-FIT.md, IMPLEMENTATION.md, pcvc/SHELF-BANS.proposal.json, JUDGES.md, schemas/questions.catalog.json) | concept derive <concept-dir> pipe-fit|shelf-bans|interfaces | concept pin <concept-dir> --baseline <APPENDIX> | concept layout --baseline <APPENDIX> [--write]\n       (run from repo root or set SUPERGROK_REPO)");
            ExitCode::from(1)
        }
    }
}
