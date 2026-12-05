//! `cargo test` fails if the real workspace breaks the mode separation rules.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn real_workspace_obeys_mode_rules() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO_BIN_EXE_opgrok-mode-gate"))
        .arg("check")
        .env("SUPERGROK_REPO", &repo)
        .output()
        .expect("run gate");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "gate failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("MODE GATE: PASS"));
}
