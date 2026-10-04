//! `opgrok-m2` — supergrok-tracn Mode 2 circuits (pure local compute, no network, no AI).
//!
//! ```text
//! opgrok-m2 graph-check --graph APPENDIX/desk/docs/graph.json [--out env.json]
//! opgrok-m2 simulate [--k 4 --c 0.4 --dt 0.001 --steps 10000] [--out env.json]
//! opgrok-m2 usefulness --graph G --store modes/examples/store [--out env.json]
//! opgrok-m2 verify env.json
//! ```
//! Exit codes: 0 PASS, 2 FAIL verdict, 1 usage / input error.

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::{Envelope, Verdict};
use opgrok_circuit_artifact::cert::{Certificate, Prediction};
use opgrok_mode2_runtime::usefulness::{self, Loaded};
use opgrok_mode2_runtime::{graph, sim};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "opgrok-m2", about = "supergrok-tracn Mode 2: deterministic local circuits")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// m2.graph.validate — structural checks on a TRACN room graph.json
    GraphCheck {
        #[arg(long)]
        graph: PathBuf,
        /// Extra forbidden verbs (in addition to the graph's own `forbidden`)
        #[arg(long, value_delimiter = ',')]
        forbid: Vec<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// m2.sim.oscillator — RK4 damped oscillator vs closed-form prediction
    Simulate {
        #[arg(long, default_value_t = 4.0)]
        k: f64,
        #[arg(long, default_value_t = 0.4)]
        c: f64,
        #[arg(long, default_value_t = 1.0)]
        x0: f64,
        #[arg(long, default_value_t = 0.0)]
        v0: f64,
        #[arg(long, default_value_t = 1e-3)]
        dt: f64,
        #[arg(long, default_value_t = 10_000)]
        steps: u64,
        #[arg(long, default_value_t = 250)]
        sample_every: u64,
        #[arg(long, default_value_t = 1e-6)]
        error_bound: f64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// m2.erd.usefulness — share of ERD elements backed by certificates vs generated-only
    Usefulness {
        #[arg(long)]
        graph: PathBuf,
        /// Store with certificates/*.json and predictions/*.json
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Re-check rules and content hash of any envelope file
    Verify { envelope: PathBuf },
}

fn emit(env: &Envelope, out: Option<PathBuf>) -> ExitCode {
    let body = env.to_pretty_json() + "\n";
    match out {
        Some(p) => {
            if let Err(e) = std::fs::write(&p, &body) {
                eprintln!("error: write {}: {e}", p.display());
                return ExitCode::from(1);
            }
            eprintln!("{} {:?} {} -> {}", env.circuit_id, env.verdict, env.content_hash, p.display());
        }
        None => print!("{body}"),
    }
    if env.verdict == Verdict::Pass { ExitCode::SUCCESS } else { ExitCode::from(2) }
}

fn load_dir<T: serde::de::DeserializeOwned>(store: &std::path::Path, sub: &str) -> Result<Vec<Loaded<T>>, String> {
    let dir = store.join(sub);
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(&dir) else { return Ok(out) };
    let mut paths: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    paths.sort();
    for p in paths {
        let raw = std::fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        let item: T = serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", p.display()))?;
        out.push(Loaded { path: format!("{sub}/{}", p.file_name().unwrap().to_string_lossy()), item });
    }
    Ok(out)
}

fn main() -> ExitCode {
    match Cli::parse().cmd {
        Cmd::GraphCheck { graph: path, forbid, out } => {
            let bytes = match std::fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("error: read {}: {e}", path.display());
                    return ExitCode::from(1);
                }
            };
            match graph::validate(&path.display().to_string(), &bytes, &forbid) {
                Ok(env) => emit(&env, out),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Simulate { k, c, x0, v0, dt, steps, sample_every, error_bound, out } => {
            let p = sim::OscParams { k, c, x0, v0, dt, steps, sample_every, error_bound };
            match sim::simulate(&p) {
                Ok(env) => emit(&env, out),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Usefulness { graph: gpath, store, out } => {
            let bytes = match std::fs::read(&gpath) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("error: read {}: {e}", gpath.display());
                    return ExitCode::from(1);
                }
            };
            let loaded = load_dir::<Certificate>(&store, "certificates")
                .and_then(|c| load_dir::<Prediction>(&store, "predictions").map(|p| (c, p)));
            let (certs, preds) = match loaded {
                Ok(x) => x,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            match usefulness::evaluate(&gpath.display().to_string(), &bytes, &certs, &preds) {
                Ok(env) => emit(&env, out),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Verify { envelope } => {
            let raw = match std::fs::read_to_string(&envelope) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("error: read {}: {e}", envelope.display());
                    return ExitCode::from(1);
                }
            };
            let env: Envelope = match serde_json::from_str(&raw) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("error: not an envelope: {e}");
                    return ExitCode::from(1);
                }
            };
            match env.verify() {
                Ok(()) => {
                    println!("OK {} {} {:?} {}", env.circuit_id, env.mode, env.verdict, env.content_hash);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("FAIL {}: {e}", env.circuit_id);
                    ExitCode::from(2)
                }
            }
        }
    }
}
