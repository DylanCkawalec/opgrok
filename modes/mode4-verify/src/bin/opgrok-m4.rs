//! `opgrok-m4` — supergrok-tracn APPENDIX parity check: readiness verification of a bin-concept.
//!
//! ```text
//! opgrok-m4 verify concepts/bin-concept-desk --baseline /path/to/APPENDIX [--app desk] [--no-write]
//! ```
//! Exit 0 = APPENDIX parity READY (ready to ask the user; not PCVC Mode 4 READY), 2 = APPENDIX parity NOT READY, 1 = error. Writes only
//! `<concept>/docs/out/mode4/{READINESS.json,READINESS.md,envelope.json}`. Never writes
//! to the baseline.

use clap::{Parser, Subcommand};
use opgrok_mode4_verify::{verify, write_report, Options};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "opgrok-m4",
    version,
    about = "supergrok-tracn APPENDIX parity check: bin-concept readiness (parity, integrity, quality) against the read-only APPENDIX baseline"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Triple-check a bin-concept and write its readiness report
    Verify {
        concept: PathBuf,
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        app: Option<String>,
        /// Print the report only; write nothing
        #[arg(long)]
        no_write: bool,
    },
}

fn main() -> ExitCode {
    let Cmd::Verify {
        concept,
        baseline,
        app,
        no_write,
    } = Cli::parse().cmd;
    let o = Options {
        concept,
        baseline,
        app,
    };
    let r = match verify(&o) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };
    for c in r.json["checks"].as_array().into_iter().flatten() {
        println!(
            "{:<6} {:<10} {:<4}  {}  — {}",
            c["id"].as_str().unwrap_or(""),
            c["group"].as_str().unwrap_or(""),
            if c["pass"] == true { "PASS" } else { "FAIL" },
            c["name"].as_str().unwrap_or(""),
            c["detail"].as_str().unwrap_or("")
        );
        for i in c["items"].as_array().into_iter().flatten().take(8) {
            println!("         - {}", i.as_str().unwrap_or(""));
        }
    }
    println!(
        "promotion list (new at target only): {} docs; not promoted: {}",
        r.json["docs_for_appendix"]
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0),
        r.json["not_promoted"]["counts"]
    );
    if !no_write {
        match write_report(&o, &r) {
            Ok(d) => println!("report: {}", d.display()),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(1);
            }
        }
    }
    println!("{}", r.json["final_step"].as_str().unwrap_or(""));
    if r.ready {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}
