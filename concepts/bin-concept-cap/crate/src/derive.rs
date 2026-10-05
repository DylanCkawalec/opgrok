//! The derived table: every finding of every Cap circuit, flattened into one pinned CSV
//! (`inputs/datasets/cap-ferrow-derived.v1.csv`, feed `cap-ferrow-derived`). Mode 1 certifies claims
//! against it with `dataset_equals`; the expected values in `inputs/intake.json` come from the
//! fixture's independent Python cross-check (`inputs/make_fixture.py`, exact fractions), so a
//! certificate says "the Rust circuit reproduces the cross-check".
//!
//! Two runs: `as-uploaded` (the owner's upload, P1 open) and `after-q7` (the owner's q7 answer
//! supersedes the exercise row with the signed notice: 60,000). Deterministic: same fixture, same
//! bytes. Commas inside free-text values are written as `;`. Columns: run, subject, circuit, attribute, value, code, verdict. One row per finding
//! (`attribute = verdict`) plus one row per detail key.

use crate::circuits::{run_all, Report};
use crate::fixture::Fixture;
use std::collections::BTreeSet;

pub const HEADER: &str = "run,subject,circuit,attribute,value,code,verdict";
pub const RUNS: [&str; 2] = ["as-uploaded", "after-q7"];

/// The owner's q7 answer: the signed exercise notice (60,000) supersedes the typed row (50,000).
pub fn after_q7(fx: &Fixture) -> Result<Fixture, String> {
    let mut f = fx.clone();
    let doc = fx
        .evidence
        .iter()
        .find(|e| e.evidence_id == "ev.exercise-notice-g2")
        .and_then(|e| e.shares)
        .ok_or("no exercise notice extract (ev.exercise-notice-g2)")?;
    f.ledger
        .rows
        .iter_mut()
        .find(|r| r.holding_id == "hd.emp-2.common")
        .ok_or("no hd.emp-2.common row")?
        .shares = doc;
    Ok(f)
}

pub fn reports(fx: &Fixture) -> Result<Vec<(&'static str, Vec<Report>)>, String> {
    Ok(vec![
        (RUNS[0], run_all(fx)),
        (RUNS[1], run_all(&after_q7(fx)?)),
    ])
}

/// A plain CSV cell (the Mode 1 CSV reader has no quoting): commas in free text become `;`.
fn cell(s: &str) -> Result<String, String> {
    if s.contains('\n') || s.starts_with('#') {
        return Err(format!("derived value {s:?} cannot be a plain CSV cell"));
    }
    Ok(s.replace(',', ";"))
}

fn verdict_str(v: crate::circuits::Verdict) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|x| x.as_str().map(String::from))
        .unwrap_or_default()
}

/// The CSV bytes. Fails on a duplicate (run, subject, circuit, attribute) key.
pub fn csv(fx: &Fixture) -> Result<String, String> {
    let mut out = String::from(HEADER);
    out.push('\n');
    let mut seen = BTreeSet::new();
    for (run, reps) in reports(fx)? {
        for r in reps {
            for f in &r.findings {
                let v = verdict_str(f.verdict);
                let mut rows = vec![("verdict".to_string(), v.clone())];
                rows.extend(f.detail.iter().map(|(k, x)| (k.clone(), x.clone())));
                for (attr, value) in rows {
                    let key = (run, f.subject.clone(), r.circuit, attr.clone());
                    if !seen.insert(key) {
                        return Err(format!(
                            "duplicate derived key {run} {} {} {attr}",
                            f.subject, r.circuit
                        ));
                    }
                    out.push_str(&format!(
                        "{run},{},{},{},{},{},{v}\n",
                        cell(&f.subject)?,
                        r.circuit,
                        cell(&attr)?,
                        cell(&value)?,
                        cell(&f.code)?
                    ));
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_table_is_deterministic_and_keyed() {
        let fx = Fixture::ferrow();
        let a = csv(&fx).unwrap();
        assert_eq!(a, csv(&fx).unwrap());
        assert!(a.starts_with(HEADER));
        assert!(a.contains("after-q7,company:ferrow-systems,cap.fd.compute,fd,17655555,fd_identity,pass\n"));
        assert!(a.contains("as-uploaded,hd.emp-2.common,cap.ledger.reconcile,reported,50000,row_differs_from_document,contradiction\n"));
        assert!(a.contains("after-q7,class:common,cap.authorized.cover,headroom,7344445,authorized_covers,pass\n"));
    }
}
