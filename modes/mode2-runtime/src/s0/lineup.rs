//! `m2.lineup.project` — `project(graph)`: the printed id set, or a failure.
//!
//! Source: every canonical `graph.schema.json project` ("project(graph) walks lineup and
//! fails when a printed id is missing from nodes or edges"), `memory` ("lineup ids whose
//! share is workspace or pointer. Draft stays out. Profile-only ids sit in omit."),
//! `helperRule` ("A helper return is Draft. It is not an edge until the owner locks it."),
//! and plan 01 §2 ("drop Draft and omit, walk the spine, check edge hashes against
//! evidence nodes, emit the printed-id set").
//!
//! * **C-LP1** every lineup id resolves to a node or edge.
//! * **C-LP2** no Draft id in spine / support / gaps / bans.
//! * **C-LP3** spine ids are edges.
//! * **C-LP4** omit is disjoint from spine and support.
//! * **C-LP5** every spine edge's endpoints resolve, are not Draft and are not omitted.
//! * **C-LP6** every printed node's share is `workspace` or `pointer` (where declared).
//! * **C-LP7** a printed edge's hash pointer (`sha256`, `exhibitHash`, `passageHash`) names
//!   an evidence-family node's `sha256`.
//! * **C-LP.D6** (informational) support entries that are edge ids (D-6).
//!
//! The printed set = spine edges + their endpoints + support (edge entries add their
//! endpoints) + gaps + bans, minus omit.

use super::appdef::{trust_norm, AppDef};
use super::kit::{seal, Rule, Spec};
use super::GraphIn;
use crate::RunClock;
use opgrok_circuit_artifact::{canonical_json, sha256_tag, Envelope};
use serde_json::json;
use std::collections::BTreeSet;

pub const CIRCUIT_ID: &str = "m2.lineup.project";
pub const CIRCUIT_VERSION: &str = "0.1.0";

const HASH_KEYS: &[&str] = &["sha256", "exhibitHash", "passageHash"];

fn hex64(s: &str) -> Option<String> {
    let h = s.strip_prefix("sha256:").unwrap_or(s);
    (h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit())).then(|| h.to_ascii_lowercase())
}

/// The printed id set (sorted). Ids that do not resolve are skipped here; C-LP1 reports them.
pub fn printed(g: &GraphIn) -> BTreeSet<String> {
    let v = &g.view;
    let Some(l) = &v.lineup else {
        return BTreeSet::new();
    };
    let omit: BTreeSet<&String> = l.omit.iter().collect();
    let mut out = BTreeSet::new();
    let add_edge = |id: &str, out: &mut BTreeSet<String>| {
        if let Some(e) = v.edge(id) {
            out.insert(e.id.clone());
            out.insert(e.from.clone());
            out.insert(e.to.clone());
        }
    };
    for id in &l.spine {
        add_edge(id, &mut out);
    }
    for id in l.support.iter().chain(&l.gaps).chain(&l.bans) {
        if v.edge(id).is_some() {
            add_edge(id, &mut out);
        } else if v.node(id).is_some() {
            out.insert(id.clone());
        }
    }
    out.retain(|x| !omit.contains(x));
    out
}

pub fn run(def: &AppDef, g: &GraphIn) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let v = &g.view;
    let mut lp1 = Rule::new("C-LP1", "every lineup id resolves to a node or edge");
    let mut lp2 = Rule::new("C-LP2", "no Draft id is in the lineup");
    let mut lp3 = Rule::new("C-LP3", "spine ids are edge ids");
    let mut lp4 = Rule::new("C-LP4", "omit is disjoint from spine and support");
    let mut lp5 = Rule::new(
        "C-LP5",
        "spine endpoints resolve, are not Draft and not omitted",
    );
    let mut lp6 = Rule::new("C-LP6", "printed nodes are shared workspace or pointer");
    let mut lp7 = Rule::new("C-LP7", "printed edge hash pointers name an evidence node");
    let mut d6 = Rule::info(
        "C-LP.D6",
        "support holds edge ids (D-6: the matrices list node ids)",
    );
    let Some(l) = &v.lineup else {
        let mut none = if def.declares_lineup {
            Rule::new("C-LP1", "the graph has a lineup")
        } else {
            Rule::info(
                "C-LP1",
                "the graph has a lineup (this profile declares none)",
            )
        };
        none.fail("graph has no lineup object");
        return seal(
            &Spec {
                circuit_id: CIRCUIT_ID,
                version: CIRCUIT_VERSION,
                read_first: &["docs/S0_FOUNDATION.md#m2lineupproject"],
            },
            &clock,
            json!({"app_definition": def.summary(), "graph": g.input()}),
            json!({"app": def.app, "printed": [], "printed_sha256": sha256_tag(b"[]")}),
            vec![none],
            format!("{}: no lineup.", g.source),
        );
    };
    let draft = |id: &str| {
        v.node(id)
            .map(|n| trust_norm(&n.trust) == "draft")
            .unwrap_or(false)
            || v.edge(id)
                .map(|e| trust_norm(&e.trust) == "draft")
                .unwrap_or(false)
    };
    let omit: BTreeSet<&String> = l.omit.iter().collect();
    for (bucket, ids) in [
        ("spine", &l.spine),
        ("support", &l.support),
        ("gaps", &l.gaps),
        ("bans", &l.bans),
        ("omit", &l.omit),
    ] {
        for id in ids {
            if v.node(id).is_none() && v.edge(id).is_none() {
                lp1.fail(format!("{bucket}: {id} is not in nodes or edges"));
            }
            if bucket != "omit" && draft(id) {
                lp2.fail(format!("{bucket}: {id} is Draft"));
            }
            if bucket != "omit" && omit.contains(id) {
                lp4.fail(format!("{bucket}: {id} is also omitted"));
            }
        }
    }
    for id in &l.spine {
        match v.edge(id) {
            None => lp3.fail(format!("spine {id} is not an edge")),
            Some(e) => {
                for end in [&e.from, &e.to] {
                    match v.node(end) {
                        None => lp5.fail(format!("{id}: endpoint {end} missing")),
                        Some(n) if trust_norm(&n.trust) == "draft" => {
                            lp5.fail(format!("{id}: endpoint {end} is Draft"))
                        }
                        Some(_) if omit.contains(end) => {
                            lp5.fail(format!("{id}: endpoint {end} is omitted"))
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    for id in &l.support {
        if v.edge(id).is_some() {
            d6.fail(format!("support {id} is an edge id"));
        }
    }
    let set = printed(g);
    let pointers: BTreeSet<String> = v
        .nodes
        .iter()
        .filter(|n| n.fam == "evidence" || n.kind == "evidence" || n.kind == "source")
        .filter_map(|n| n.p.get("sha256").and_then(|x| x.as_str()).and_then(hex64))
        .collect();
    for id in &set {
        if let Some(n) = v.node(id) {
            if !def.share_values.is_empty()
                && !n.share.is_empty()
                && n.share != "workspace"
                && n.share != "pointer"
            {
                lp6.fail(format!(
                    "{id}: share `{}` is printed (profile-only belongs in omit)",
                    n.share
                ));
            }
        }
        if let Some(e) = v.edge(id) {
            for k in HASH_KEYS {
                if let Some(h) = e.p.get(*k).and_then(|x| x.as_str()) {
                    match hex64(h) {
                        Some(h) if pointers.contains(&h) => {}
                        _ => lp7.fail(format!("{id}.p.{k} = {h} names no evidence node")),
                    }
                }
            }
        }
    }
    let printed_v: Vec<&String> = set.iter().collect();
    let output = json!({
        "app": def.app,
        "printed": printed_v,
        "printed_sha256": sha256_tag(canonical_json(&json!(printed_v)).as_bytes()),
        "spine": l.spine, "support": l.support, "omit": l.omit,
    });
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2lineupproject"],
        },
        &clock,
        json!({"app_definition": def.summary(), "graph": g.input()}),
        output,
        vec![lp1, lp2, lp3, lp4, lp5, lp6, lp7, d6],
        format!("{}: {} printed ids.", g.source, set.len()),
    )
}
