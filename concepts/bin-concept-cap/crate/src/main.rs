//! `bin-concept-cap` — scaffolded from `concepts/bin-concept-template`.
//!
//! The scaffold gives every concept the two commands the trace contract needs. `build`
//! (graph, pack, letter, tamper, root copies) is concept-specific: model it on
//! `concepts/bin-concept-desk/crate/src/main.rs`. Until it exists, the APPENDIX parity check reports
//! APPENDIX parity NOT READY for this concept (missing out/ members), which is the honest state.

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::cert::BinaryInfo;
use opgrok_circuit_artifact::Mode;
use opgrok_mode1_feeds::store;
use std::path::PathBuf;
use std::process::ExitCode;

const NAME: &str = "bin-concept-cap";

fn me() -> BinaryInfo {
    BinaryInfo::current(
        NAME,
        env!("CARGO_PKG_VERSION"),
        Mode::Mode1Feed,
        opgrok_mode1_feeds::GIT_COMMIT,
    )
}

#[derive(Parser)]
#[command(
    name = "bin-concept-cap",
    version,
    about = "bin-concept-cap (scaffold): certify intake claims as this binary; trace them"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// One Mode 1 certify run: intake + feed manifest -> certificates in <store>
    Certify {
        #[arg(long, default_value = "concepts/bin-concept-cap/inputs/intake.json")]
        intake: PathBuf,
        #[arg(long, default_value = "concepts/bin-concept-cap/inputs/feeds.json")]
        manifest: PathBuf,
        #[arg(long, default_value = "concepts/bin-concept-cap/docs/out")]
        store: PathBuf,
        #[arg(long)]
        now: Option<String>,
    },
    /// Run Cap's Mode 2 circuits on a fixture and print (or write) the reports as JSON
    Circuits {
        #[arg(
            long,
            default_value = "concepts/bin-concept-cap/inputs/fixtures/cap-ferrow-q3.json"
        )]
        fixture: PathBuf,
        /// Apply the owner's q7 supersede for P1 (exercise notice row) before running
        #[arg(long)]
        supersede_p1: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Explain which binary produced a fact or prediction, and how
    Trace {
        id: String,
        #[arg(long, default_value = "concepts/bin-concept-cap/docs/out")]
        store: PathBuf,
    },
}

fn circuits(
    fixture: &std::path::Path,
    supersede_p1: bool,
    out: Option<&std::path::Path>,
) -> Result<String, String> {
    let text =
        std::fs::read_to_string(fixture).map_err(|e| format!("{}: {e}", fixture.display()))?;
    let mut fx = opgrok_concept_cap::fixture::Fixture::parse(&text)?;
    if supersede_p1 {
        let row = fx
            .ledger
            .rows
            .iter_mut()
            .find(|r| r.holding_id == "hd.emp-2.common")
            .ok_or("no P1 row")?;
        row.shares = 60_000;
    }
    let reports = opgrok_concept_cap::circuits::run_all(&fx);
    let json = serde_json::to_string_pretty(&serde_json::json!({
        "spec": "tracn.cap.circuits.v1",
        "synthetic": fx.synthetic,
        "asOf": fx.company.as_of,
        "supersedeP1": supersede_p1,
        "reports": reports,
    }))
    .map_err(|e| e.to_string())?
        + "\n";
    let summary: String = reports
        .iter()
        .map(|r| {
            format!(
                "{}  {:?}  {} finding(s)\n",
                r.circuit,
                r.verdict,
                r.failing().len()
            )
        })
        .collect();
    match out {
        Some(p) => {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::write(p, json).map_err(|e| format!("{}: {e}", p.display()))?;
            Ok(summary)
        }
        None => Ok(json),
    }
}

fn main() -> ExitCode {
    let r = match Cli::parse().cmd {
        Cmd::Certify {
            intake,
            manifest,
            store: s,
            now,
        } => store::certify_as(me(), &intake, &manifest, &s, now).map(|(env, certs)| {
            let mut o = String::new();
            for c in &certs {
                o.push_str(&format!(
                    "{}  {:?}  {}\n",
                    c.certificate_id, c.verdict, c.claim.claim_id
                ));
            }
            o.push_str(&format!(
                "run {} {:?} {}\n",
                env.circuit_id, env.verdict, env.content_hash
            ));
            o
        }),
        Cmd::Trace { id, store: s } => store::trace_as(&me(), &s, &id),
        Cmd::Circuits {
            fixture,
            supersede_p1,
            out,
        } => circuits(&fixture, supersede_p1, out.as_deref()),
    };
    match r {
        Ok(s) => {
            print!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}
