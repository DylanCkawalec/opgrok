//! `m2.cutoff.gate` — nothing dated after the evidence cutoff can lock.
//!
//! Source: every canonical `slots.catalog.csv` has a cutoff slot and every graph a
//! `cutoff` (vdr: `slot.00.cutoff`, "Evidence cut-off (ISO-8601)", `evidenceCutOff`);
//! correction `relations.catalog.csv GATES` "exhibit_date fails when exhibitDate is after
//! cutoff"; plan 01 §2 "a source, exhibit, filing, model, result or art dated after
//! `cutoff` cannot lock".
//!
//! * **C-CU1** the graph has an ISO-8601 cutoff (graph `cutoff`/`evidenceCutOff`, else a
//!   node `p.cutoff`).
//! * **C-CU2** no *locked* element (trust `Saved`, or a non-empty `p.lockId`) carries a
//!   date-valued property after the cutoff. Date-valued = a string beginning `YYYY-MM-DD`;
//!   `cutoff` itself is skipped (assumption A-DATES).
//! * **C-CU3** no source pack item referenced by a locked node (`p.sourceId`) was observed
//!   after the cutoff.

use super::appdef::{trust_norm, AppDef};
use super::kit::{seal, Rule, Spec};
use super::GraphIn;
use crate::RunClock;
use opgrok_circuit_artifact::Envelope;
use serde_json::{json, Map, Value};

pub const CIRCUIT_ID: &str = "m2.cutoff.gate";
pub const CIRCUIT_VERSION: &str = "0.1.0";

/// The `YYYY-MM-DD` prefix of `s` when it is a plausible calendar date.
pub fn iso_date(s: &str) -> Option<&str> {
    let d = s.get(..10)?;
    let b = d.as_bytes();
    let digits = |r: std::ops::Range<usize>| r.into_iter().all(|i| b[i].is_ascii_digit());
    if !(digits(0..4) && b[4] == b'-' && digits(5..7) && b[7] == b'-' && digits(8..10)) {
        return None;
    }
    let m: u32 = d[5..7].parse().ok()?;
    let day: u32 = d[8..10].parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&day) {
        return None;
    }
    if s.len() > 10 && !matches!(b.get(10), Some(b'T') | Some(b' ')) {
        return None;
    }
    Some(d)
}

fn locked(trust: &str, p: &Map<String, Value>) -> bool {
    trust_norm(trust) == "saved"
        || p.get("lockId")
            .and_then(|x| x.as_str())
            .is_some_and(|s| !s.is_empty())
}

pub fn run(def: &AppDef, g: &GraphIn, sources: Option<&Value>) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut c1 = Rule::new("C-CU1", "the graph has an ISO-8601 evidence cutoff");
    let mut c2 = Rule::new("C-CU2", "no locked element is dated after the cutoff");
    let mut c3 = Rule::new(
        "C-CU3",
        "no locked node cites a source observed after the cutoff",
    );
    let cutoff = g
        .view
        .cutoff
        .as_deref()
        .and_then(iso_date)
        .map(String::from);
    if cutoff.is_none() {
        c1.fail(format!(
            "cutoff {:?} is missing or not ISO-8601",
            g.view.cutoff
        ));
    }
    let mut dated = 0;
    if let Some(cut) = &cutoff {
        let mut scan = |id: &str, trust: &str, p: &Map<String, Value>| {
            if !locked(trust, p) {
                return;
            }
            for (k, v) in p {
                if k == "cutoff" {
                    continue;
                }
                if let Some(d) = v.as_str().and_then(iso_date) {
                    dated += 1;
                    if d > cut.as_str() {
                        c2.fail(format!("{id}.p.{k} = {d} > cutoff {cut}"));
                    }
                }
            }
        };
        for n in &g.view.nodes {
            scan(&n.id, &n.trust, &n.p);
        }
        for e in &g.view.edges {
            scan(&e.id, &e.trust, &e.p);
        }
        if let Some(s) = sources {
            for n in g.view.nodes.iter().filter(|n| locked(&n.trust, &n.p)) {
                let Some(sid) = n.p.get("sourceId").and_then(|x| x.as_str()) else {
                    continue;
                };
                for it in s["items"].as_array().into_iter().flatten() {
                    if it["id"].as_str() == Some(sid) {
                        if let Some(d) = it["observedOn"].as_str().and_then(iso_date) {
                            if d > cut.as_str() {
                                c3.fail(format!(
                                    "{} cites source {sid} observed {d} > {cut}",
                                    n.id
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    let output = json!({"app": def.app, "cutoff": cutoff, "dated_locked_values": dated});
    let input =
        json!({"app_definition": def.summary(), "graph": g.input(), "sources": sources.is_some()});
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2cutoffgate"],
        },
        &clock,
        input,
        output,
        vec![c1, c2, c3],
        format!(
            "{}: cutoff {:?}, {dated} dated values on locked elements.",
            g.source, cutoff
        ),
    )
}
