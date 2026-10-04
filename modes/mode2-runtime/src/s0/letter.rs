//! `m2.letter.subset` — the letter is a subset of the graph.
//!
//! Source: every canonical `graph.schema.json letterRule` ("The letter is a subset of the
//! graph. An underlined name must be a node. A stated relation must be an edge."). Input is
//! the concept's own pre-render line list (plan 01 §2: "do not parse PDFs").
//!
//! * **C-LS1** every underlined name is a node.
//! * **C-LS2** every stated relation is an edge.
//! * **C-LS3** every referenced id is in the projection's printed set (not Draft, not
//!   omitted) — the letter cannot say what the lineup does not print.
//! * **C-LS0** (informational) a line list was supplied at all.

use super::kit::{seal, Rule, Spec};
use super::{appdef::AppDef, lineup, GraphIn, LetterLine};
use crate::RunClock;
use opgrok_circuit_artifact::{canonical_json, sha256_tag, Envelope};
use serde_json::json;

pub const CIRCUIT_ID: &str = "m2.letter.subset";
pub const CIRCUIT_VERSION: &str = "0.1.0";

pub fn run(def: &AppDef, g: &GraphIn, lines: &[LetterLine]) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut l0 = Rule::info("C-LS0", "a pre-render letter line list was supplied");
    let mut l1 = Rule::new("C-LS1", "every underlined name is a node");
    let mut l2 = Rule::new("C-LS2", "every stated relation is an edge");
    let mut l3 = Rule::new(
        "C-LS3",
        "every referenced id is printed by the lineup projection",
    );
    if lines.is_empty() {
        l0.fail("no line list: nothing to compare (the baseline ships letters only as PDF)");
    }
    let printed = lineup::printed(g);
    let (mut names, mut rels) = (0, 0);
    for (i, l) in lines.iter().enumerate() {
        for n in l.all_names() {
            names += 1;
            if g.view.node(&n).is_none() {
                l1.fail(format!("line {}: name {n} is not a node", i + 1));
            } else if !printed.contains(&n) {
                l3.fail(format!("line {}: {n} is not printed", i + 1));
            }
        }
        for r in &l.relations {
            rels += 1;
            if g.view.edge(r).is_none() {
                l2.fail(format!("line {}: relation {r} is not an edge", i + 1));
            } else if !printed.contains(r) {
                l3.fail(format!("line {}: {r} is not printed", i + 1));
            }
        }
    }
    let lines_v = serde_json::to_value(lines).map_err(|e| e.to_string())?;
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2lettersubset"],
        },
        &clock,
        json!({"app_definition": def.summary(), "graph": g.input(), "lines_sha256": sha256_tag(canonical_json(&lines_v).as_bytes())}),
        json!({"app": def.app, "lines": lines.len(), "names": names, "relations": rels, "printed": printed.len()}),
        vec![l0, l1, l2, l3],
        format!(
            "{}: {} letter lines, {names} names, {rels} relations.",
            g.source,
            lines.len()
        ),
    )
}
