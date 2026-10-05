//! `opgrok-m2` — supergrok-tracn Mode 2 circuits (pure local compute, no network, no AI).
//!
//! ```text
//! opgrok-m2 graph-check --graph concepts/bin-concept-desk/inputs/erd.graph.json [--out env.json]
//! opgrok-m2 simulate [--k 4 --c 0.4 --dt 0.001 --steps 10000] [--out env.json]
//! opgrok-m2 usefulness --graph G --store concepts/bin-concept-desk/docs/out [--out env.json]
//! opgrok-m2 suite --docs <app docs/> --app <slug> [--graph G] [--letter L] [--sources DIR] [--out-dir DIR]
//! opgrok-m2 verify env.json
//! opgrok-m2 question-conform --concept concepts/bin-concept-<app> [--smoke a,b] [--out report.json]
//! ```
//! `suite` runs the ten S0 circuits (m2.grammar.conform … m2.probe.route) against an app
//! definition; it exits 0 when every circuit passes, 2 otherwise.
//! Exit codes: 0 PASS, 2 FAIL verdict, 1 usage / input error.

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::cert::{Certificate, Prediction};
use opgrok_circuit_artifact::{Envelope, Verdict};
use opgrok_mode2_runtime::usefulness;
use opgrok_mode2_runtime::{graph, question, sim};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "opgrok-m2",
    about = "supergrok-tracn Mode 2: deterministic local circuits"
)]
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
    /// S0: run all ten generic circuits against one app definition (read-only)
    Suite {
        /// The app's docs/ folder (baseline app or concept); catalogs are read from it
        #[arg(long)]
        docs: PathBuf,
        /// App slug used in collapse keys
        #[arg(long)]
        app: String,
        #[arg(long)]
        graph: Option<PathBuf>,
        /// Pre-render letter line list (JSON)
        #[arg(long)]
        letter: Option<PathBuf>,
        /// Folder of local source bytes for m2.quote.in_bytes
        #[arg(long)]
        sources: Option<PathBuf>,
        /// Fixture overlay in bans.json shape (e.g. modes/mode2-runtime/fixtures/baseline/<app>.bans.json)
        #[arg(long)]
        overlay: Option<PathBuf>,
        /// Write <circuit>.json envelopes + SUITE.json here (must not be inside --docs)
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Re-check rules and content hash of any envelope file
    Verify { envelope: PathBuf },
    /// m2.question.conform — questions catalog vs the question callback contract (axioms 1-5,
    /// ids, routes in openapi.yaml, entities in graph.schema.json, files); read-only
    QuestionConform {
        /// Concept folder (holds docs/schemas/questions.catalog.json)
        #[arg(long)]
        concept: PathBuf,
        /// Allowed smoke-path names (else inputs/fixtures/smoke.paths.json, else unchecked)
        #[arg(long, value_delimiter = ',')]
        smoke: Vec<String>,
        /// Write the canonical-JSON report here (outside the concept folder)
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn emit(env: &Envelope, out: Option<PathBuf>) -> ExitCode {
    let body = env.to_pretty_json() + "\n";
    match out {
        Some(p) => {
            if let Err(e) = std::fs::write(&p, &body) {
                eprintln!("error: write {}: {e}", p.display());
                return ExitCode::from(1);
            }
            eprintln!(
                "{} {:?} {} -> {}",
                env.circuit_id,
                env.verdict,
                env.content_hash,
                p.display()
            );
        }
        None => print!("{body}"),
    }
    if env.verdict == Verdict::Pass {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

use usefulness::load_dir;

fn main() -> ExitCode {
    match Cli::parse().cmd {
        Cmd::GraphCheck {
            graph: path,
            forbid,
            out,
        } => {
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
        Cmd::Simulate {
            k,
            c,
            x0,
            v0,
            dt,
            steps,
            sample_every,
            error_bound,
            out,
        } => {
            let p = sim::OscParams {
                k,
                c,
                x0,
                v0,
                dt,
                steps,
                sample_every,
                error_bound,
            };
            match sim::simulate(&p) {
                Ok(env) => emit(&env, out),
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Usefulness {
            graph: gpath,
            store,
            out,
        } => {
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
        Cmd::Suite {
            docs,
            app,
            graph,
            letter,
            sources,
            overlay,
            out_dir,
        } => {
            let input = opgrok_mode2_runtime::s0::suite::SuiteInput {
                app,
                docs: docs.clone(),
                graph,
                letter,
                sources_dir: sources,
                overlay,
                ..Default::default()
            };
            let run = match opgrok_mode2_runtime::s0::suite::run(&input) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            if let Some(d) = out_dir {
                let inside = match (
                    std::fs::canonicalize(&docs),
                    d.parent().map(|p| {
                        std::fs::canonicalize(if p.as_os_str().is_empty() {
                            std::path::Path::new(".")
                        } else {
                            p
                        })
                    }),
                ) {
                    (Ok(a), Some(Ok(b))) => b.starts_with(&a),
                    _ => false,
                };
                if inside && !docs.join("../CONCEPT.json").is_file() {
                    eprintln!(
                        "error: refusing to write inside {} (not a concept)",
                        docs.display()
                    );
                    return ExitCode::from(1);
                }
                if let Err(e) = opgrok_mode2_runtime::s0::suite::write(&run, &d) {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            }
            println!("{}", serde_json::to_string_pretty(&run.report).unwrap());
            if run.report["pass"] == run.report["total"] {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        Cmd::QuestionConform {
            concept,
            smoke,
            out,
        } => {
            let smoke = (!smoke.is_empty()).then(|| smoke.into_iter().collect());
            let inp = match question::load(&concept, smoke) {
                Ok(i) => i,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            let r = question::conform(&inp);
            for x in &r.failures {
                println!("FAIL {} {}: {}", x.check, x.subject, x.detail);
            }
            for w in &r.warnings {
                println!("WARN {w}");
            }
            let failed = r.failed_checks();
            let line: Vec<String> = question::CHECKS
                .iter()
                .map(|c| format!("{c} {}", if failed.contains(c) { "FAIL" } else { "PASS" }))
                .collect();
            println!(
                "{} {}: {} {} questions, {} user-visible, {} deliverable fields; {}",
                question::CIRCUIT_ID,
                r.app,
                if r.pass() { "PASS" } else { "FAIL" },
                r.questions,
                r.user_visible,
                r.deliverable_fields,
                line.join(", ")
            );
            if let Some(p) = out {
                let inside = match (p.parent().map(|d| d.canonicalize()), concept.canonicalize()) {
                    (Some(Ok(d)), Ok(c)) => d.starts_with(&c),
                    _ => false,
                };
                if inside {
                    eprintln!(
                        "error: --out must be outside the concept folder (read-only circuit)"
                    );
                    return ExitCode::from(1);
                }
                let body = opgrok_circuit_artifact::canonical_json(&r.to_json()) + "\n";
                if let Err(e) = std::fs::write(&p, body) {
                    eprintln!("error: write {}: {e}", p.display());
                    return ExitCode::from(1);
                }
            }
            if r.pass() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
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
                    println!(
                        "OK {} {} {:?} {}",
                        env.circuit_id, env.mode, env.verdict, env.content_hash
                    );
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
