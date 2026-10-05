//! `bin-concept-map` — scaffolded from `concepts/bin-concept-template`.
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

const NAME: &str = "bin-concept-map";

fn me() -> BinaryInfo {
    BinaryInfo::current(NAME, env!("CARGO_PKG_VERSION"), Mode::Mode1Feed, opgrok_mode1_feeds::GIT_COMMIT)
}

#[derive(Parser)]
#[command(name = "bin-concept-map", version, about = "bin-concept-map (scaffold): certify intake claims as this binary; trace them")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// One Mode 1 certify run: intake + feed manifest -> certificates in <store>
    Certify {
        #[arg(long, default_value = "concepts/bin-concept-map/inputs/intake.json")]
        intake: PathBuf,
        #[arg(long, default_value = "concepts/bin-concept-map/inputs/feeds.json")]
        manifest: PathBuf,
        #[arg(long, default_value = "concepts/bin-concept-map/docs/out")]
        store: PathBuf,
        #[arg(long)]
        now: Option<String>,
    },
    /// Explain which binary produced a fact or prediction, and how
    Trace {
        id: String,
        #[arg(long, default_value = "concepts/bin-concept-map/docs/out")]
        store: PathBuf,
    },
}

fn main() -> ExitCode {
    let r = match Cli::parse().cmd {
        Cmd::Certify { intake, manifest, store: s, now } => store::certify_as(me(), &intake, &manifest, &s, now).map(|(env, certs)| {
            let mut o = String::new();
            for c in &certs {
                o.push_str(&format!("{}  {:?}  {}\n", c.certificate_id, c.verdict, c.claim.claim_id));
            }
            o.push_str(&format!("run {} {:?} {}\n", env.circuit_id, env.verdict, env.content_hash));
            o
        }),
        Cmd::Trace { id, store: s } => store::trace_as(&me(), &s, &id),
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
