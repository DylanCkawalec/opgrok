//! Regenerate the S0 baseline fixture expectations and report (read-only on the baseline):
//! `cargo run -p opgrok-mode2-runtime --example s0_fixture_report -- [<out.md>]`
//! writes `modes/mode2-runtime/fixtures/baseline/EXPECTED.json` and the markdown report.

use opgrok_mode2_runtime::s0::fixtures;
use serde_json::json;
use std::fmt::Write as _;

fn main() {
    let base = fixtures::baseline_root().expect("baseline not found (set SUPERGROK_BASELINE)");
    let (exp, runs, before, after) = fixtures::fixture_runs(&base).expect("fixture runs");
    assert_eq!(before, after, "baseline changed");
    let doc = json!({"spec": "supergrok-tracn.s0-fixtures.v1", "baseline_tree_sha256": before, "apps": exp});
    std::fs::write(
        fixtures::overlay_dir().join("EXPECTED.json"),
        serde_json::to_string_pretty(&doc).unwrap() + "\n",
    )
    .unwrap();
    let mut md = String::new();
    let circuits: Vec<String> = runs[0]
        .1
        .envelopes
        .iter()
        .map(|e| e.circuit_id.clone())
        .collect();
    let _ = writeln!(
        md,
        "| app | {} |",
        circuits
            .iter()
            .map(|c| c.trim_start_matches("m2."))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let _ = writeln!(md, "|---|{}", "---|".repeat(circuits.len()));
    for (app, r) in &runs {
        let cells: Vec<String> = r
            .envelopes
            .iter()
            .map(|e| {
                let f: Vec<String> = e
                    .constraints
                    .iter()
                    .filter(|c| !c.holds)
                    .map(|c| c.constraint_id.trim_start_matches("C-").to_string())
                    .collect();
                if f.is_empty() {
                    "PASS".into()
                } else {
                    format!("FAIL {}", f.join(","))
                }
            })
            .collect();
        let _ = writeln!(md, "| {app} | {} |", cells.join(" | "));
    }
    let _ = writeln!(md, "\n### Findings by app\n");
    for (app, r) in &runs {
        let _ = writeln!(md, "#### {app}\n");
        for e in &r.envelopes {
            let items: Vec<String> = e.output["findings"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|f| {
                    format!(
                        "{}{} {}",
                        f["rule"].as_str().unwrap_or(""),
                        if f["enforced"] == true { "" } else { " (info)" },
                        f["item"].as_str().unwrap_or("")
                    )
                })
                .collect();
            if items.is_empty() {
                continue;
            }
            let _ = writeln!(md, "- `{}` ({}):", e.circuit_id, items.len());
            for i in items.iter().take(12) {
                let _ = writeln!(md, "  - {i}");
            }
            if items.len() > 12 {
                let _ = writeln!(md, "  - … {} more (see the envelope)", items.len() - 12);
            }
        }
        let _ = writeln!(md);
    }
    let _ = writeln!(
        md,
        "Baseline tree sha256 before = after = `{before}` (read-only)."
    );
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/dev/stdout".into());
    std::fs::write(&out, md).unwrap();
    eprintln!("wrote EXPECTED.json and {out}");
}
