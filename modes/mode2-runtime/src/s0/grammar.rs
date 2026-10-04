//! `m2.grammar.conform` — does a graph speak its app's grammar?
//!
//! Rules (all read from the app definition; nothing per app):
//! * **C-GR1** every node kind is declared: `entities.csv` (vdr: `packet-schema.json
//!   nodeKinds`) or `graph.schema.json nodeProperties`. A kind declared only in
//!   `nodeProperties` is reported as finding **D-2** (plan 01 §1.6; the five-room plan
//!   Phase 0 says "Do not add a kind in code that is not in that file").
//! * **C-GR2** every edge verb is a declared relation (`relations.catalog.csv` rows,
//!   `graph.schema.json edgeProperties`, vdr `edgeTypes`).
//! * **C-GR3** edge direction obeys the relation's ends: vdr `from_kind`/`to_kind`
//!   columns, or the canonical `ends` prose resolved to kinds (a side is enforced only when
//!   every alternative on it resolves; see `AppDef::resolve_ends`). Violations are **D-5**.
//! * **C-GR4** property names are declared: node `p` keys ⊆ the kind's properties ∪
//!   `sharedSpellings`; edge `p` keys ⊆ the relation's properties ∪ `sharedSpellings`.
//!   A kind that declares no property list at all (vdr `nodeKinds`) is not checked.
//! * **C-GR5** the record shape is `graph.schema.json record.node/edge`: the kind lives
//!   under the declared key (`k`) and no undeclared record key appears. Fixtures that use
//!   `kind`/`name`/`collapse` are **D-1**.
//! * **C-GR6** vocabularies: node `fam` ∈ `famNode`, edge `fam` ∈ `famEdge`, `trust` ∈
//!   `trust` (spelling-normalized), `share` ∈ `shareValues` (only where declared).

use super::appdef::{trust_norm, AppDef};
use super::kit::{seal, Rule, Spec};
use super::GraphIn;
use crate::RunClock;
use opgrok_circuit_artifact::Envelope;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

pub const CIRCUIT_ID: &str = "m2.grammar.conform";
pub const CIRCUIT_VERSION: &str = "0.1.0";

pub fn run(def: &AppDef, g: &GraphIn) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let v = &g.view;
    let mut gr1 = Rule::new("C-GR1", "every node kind is declared by the app definition");
    let mut d2 = Rule::info(
        "C-GR1.D2",
        "kinds declared only in graph.schema.json nodeProperties (D-2)",
    );
    let mut gr2 = Rule::new("C-GR2", "every edge verb is a declared relation");
    let mut gr3 = Rule::new(
        "C-GR3",
        "edge direction obeys the relation's declared ends (D-5)",
    );
    let mut gr4 = Rule::new("C-GR4", "node and edge property names are declared");
    let mut gr5 = Rule::new("C-GR5", "record keys follow graph.schema.json record (D-1)");
    let mut gr6 = Rule::new(
        "C-GR6",
        "fam / trust / share values are in the declared vocabularies",
    );
    let kind_of: BTreeMap<&str, &str> = v
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n.kind.as_str()))
        .collect();
    let trust: BTreeSet<String> = def.trust.iter().map(|t| trust_norm(t)).collect();
    let rec_node: BTreeSet<&str> = def.record_node.iter().map(String::as_str).collect();
    let rec_edge: BTreeSet<&str> = def.record_edge.iter().map(String::as_str).collect();
    let kind_key = if rec_node.contains("k") { "k" } else { "kind" };
    for n in &v.nodes {
        match def.kinds.get(&n.kind) {
            None if def.bans.kinds.contains(&n.kind) => {} // reported by m2.ban.scan
            None => gr1.fail(format!("{}: kind `{}` is not declared", n.id, n.kind)),
            Some(k) if !k.catalogued => d2.fail(format!(
                "{}: kind `{}` is declared only in graph.schema.json nodeProperties",
                n.id, n.kind
            )),
            _ => {}
        }
        if let Some(k) = def.kinds.get(&n.kind).filter(|k| !k.properties.is_empty()) {
            for p in n.p.keys() {
                if !k.properties.contains(p) && !def.shared_spellings.contains(p) {
                    gr4.fail(format!(
                        "{}.p.{p}: not a declared `{}` property",
                        n.id, n.kind
                    ));
                }
            }
        }
        if !rec_node.is_empty() {
            if n.kind_key != kind_key {
                gr5.fail(format!(
                    "{}: kind carried by `{}`, record declares `{kind_key}`",
                    n.id, n.kind_key
                ));
            }
            for key in &n.keys {
                if !rec_node.contains(key.as_str()) && key != kind_key && key != "kind" {
                    gr5.fail(format!(
                        "{}: record key `{key}` is not in record.node",
                        n.id
                    ));
                }
            }
        }
        if !def.fam_node.is_empty() && !n.fam.is_empty() && !def.fam_node.contains(&n.fam) {
            gr6.fail(format!("{}: fam `{}` not in famNode", n.id, n.fam));
        }
        if !trust.is_empty() && !n.trust.is_empty() && !trust.contains(&trust_norm(&n.trust)) {
            gr6.fail(format!("{}: trust `{}` not declared", n.id, n.trust));
        }
        if !def.share_values.is_empty()
            && !n.share.is_empty()
            && !def.share_values.contains(&n.share)
        {
            gr6.fail(format!("{}: share `{}` not in shareValues", n.id, n.share));
        }
    }
    for e in &v.edges {
        let rel = def.relations.get(&e.verb);
        match rel {
            None if def.bans.verbs.contains(&e.verb) => {}
            None => gr2.fail(format!(
                "{}: verb `{}` is not a declared relation",
                e.id, e.verb
            )),
            Some(r) if r.forbidden => {} // m2.ban.scan
            Some(r) => {
                let fk = kind_of.get(e.from.as_str()).copied().unwrap_or("?");
                let tk = kind_of.get(e.to.as_str()).copied().unwrap_or("?");
                let reversed = r.from_kinds.as_ref().is_some_and(|f| f.contains(tk))
                    && r.to_kinds.as_ref().is_some_and(|t| t.contains(fk));
                if let Some(f) = &r.from_kinds {
                    if !f.contains(fk) {
                        gr3.fail(format!(
                            "{}: {} from `{fk}`, ends allow from {:?}{}",
                            e.id,
                            e.verb,
                            f,
                            if reversed { " (runs backwards)" } else { "" }
                        ));
                    }
                }
                if let Some(t) = &r.to_kinds {
                    if !t.contains(tk) {
                        gr3.fail(format!(
                            "{}: {} to `{tk}`, ends allow to {:?}",
                            e.id, e.verb, t
                        ));
                    }
                }
                for p in e.p.keys() {
                    if !r.properties.contains(p) && !def.shared_spellings.contains(p) {
                        gr4.fail(format!(
                            "{}.p.{p}: not a declared {} property",
                            e.id, e.verb
                        ));
                    }
                }
            }
        }
        if !rec_edge.is_empty() {
            for key in &e.keys {
                if !rec_edge.contains(key.as_str()) && key != "trust" {
                    gr5.fail(format!(
                        "{}: record key `{key}` is not in record.edge",
                        e.id
                    ));
                }
            }
        }
        if !def.fam_edge.is_empty() && !e.fam.is_empty() && !def.fam_edge.contains(&e.fam) {
            gr6.fail(format!("{}: fam `{}` not in famEdge", e.id, e.fam));
        }
        if !trust.is_empty() && !e.trust.is_empty() && !trust.contains(&trust_norm(&e.trust)) {
            gr6.fail(format!("{}: trust `{}` not declared", e.id, e.trust));
        }
    }
    let checkable = def
        .relations
        .values()
        .filter(|r| r.from_kinds.is_some() || r.to_kinds.is_some())
        .map(|r| {
            (
                r.verb.clone(),
                json!({"from": r.from_kinds, "to": r.to_kinds}),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let output = json!({
        "app": def.app,
        "node_count": v.nodes.len(),
        "edge_count": v.edges.len(),
        "declared_kinds": def.kinds.len(),
        "declared_relations": def.relations.len(),
        "direction_checkable": checkable,
    });
    let input = json!({"app_definition": def.summary(), "graph": g.input()});
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2grammarconform"],
        },
        &clock,
        input,
        output,
        vec![gr1, d2, gr2, gr3, gr4, gr5, gr6],
        format!(
            "{}: grammar of {} ({} nodes, {} edges).",
            g.source,
            def.app,
            v.nodes.len(),
            v.edges.len()
        ),
    )
}
