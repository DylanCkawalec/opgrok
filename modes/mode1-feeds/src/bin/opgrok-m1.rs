//! `opgrok-m1` — supergrok-tracn Mode 1: intake -> verification -> CERTIFICATE.
//!
//! ```text
//! opgrok-m1 certify --intake concepts/bin-concept-desk/inputs/intake.json \
//!                   --manifest concepts/bin-concept-desk/inputs/feeds.json --store <store>
//! opgrok-m1 trace <cert-id | pred-id | erd-id> --store concepts/bin-concept-desk/docs/out
//! opgrok-m1 verify-cert <certificate.json>
//! opgrok-m1 index --store <store>
//! ```

use clap::{Parser, Subcommand};
use opgrok_circuit_artifact::cert::Certificate;
use opgrok_mode1_feeds::store;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "opgrok-m1",
    version,
    about = "supergrok-tracn Mode 1: intake -> verification -> certificate"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Verify every claim of an intake digest and write sealed certificates
    Certify {
        #[arg(long)]
        intake: PathBuf,
        #[arg(long)]
        manifest: PathBuf,
        #[arg(long)]
        store: PathBuf,
        /// Override issued_at (RFC 3339) for reproducible fixtures
        #[arg(long)]
        now: Option<String>,
    },
    /// Explain which binary produced a certificate / prediction / ERD fact, and how
    Trace {
        id: String,
        #[arg(long)]
        store: PathBuf,
    },
    /// Re-derive id and recompute sha256 of a certificate file
    VerifyCert { path: PathBuf },
    /// Rebuild <store>/INDEX.json
    Index {
        #[arg(long)]
        store: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().cmd {
        Cmd::Certify {
            intake,
            manifest,
            store: dir,
            now,
        } => match store::certify(&intake, &manifest, &dir, now) {
            Ok((env, certs)) => {
                for c in &certs {
                    println!(
                        "{}  {:<12} {:<9} {}  {}",
                        c.certificate_id,
                        format!("{:?}", c.verdict).to_lowercase(),
                        format!("{:?}", c.provenance).to_lowercase(),
                        c.claim.claim_id,
                        c.claim.text
                    );
                }
                println!(
                    "run {} {:?} {} -> {}",
                    env.circuit_id,
                    env.verdict,
                    env.content_hash,
                    store::envelope_file(&env)
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
        Cmd::Trace { id, store: dir } => match store::trace(&dir, &id) {
            Ok(t) => {
                print!("{t}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
        Cmd::VerifyCert { path } => {
            let c: Certificate = match std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|r| serde_json::from_str(&r).map_err(|e| e.to_string()))
            {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::from(1);
                }
            };
            match c.verify() {
                Ok(()) => {
                    println!(
                        "OK {} {:?} {:?} {}",
                        c.certificate_id, c.verdict, c.provenance, c.certificate_sha256
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    println!("FAIL {}: {e}", c.certificate_id);
                    ExitCode::from(2)
                }
            }
        }
        Cmd::Index { store: dir } => match store::rebuild_index(&dir) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(1)
            }
        },
    }
}
