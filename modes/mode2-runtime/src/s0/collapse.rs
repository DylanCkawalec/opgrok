//! `m2.graph.collapse` — node identity is the declared collapse, namespaced by app.
//!
//! Source: `graph.schema.json nodeProperties.<kind>.collapse` (fallback
//! `entities.csv collapses_on`) in every canonical app; vdr nodes carry their own
//! `collapse` string. The cross-app law is plan 01 §4 H: "(app, kind, collapse) never
//! merges across apps"; frontier defect 7 calls key drift "the single most damaging schema
//! drift" (`APPENDIX/SCHEMA-ERD-FRONTIER-PLAN.md`).
//!
//! * **C-CO1** every node of a kind with declared collapse fields carries them in `p`
//!   (`+` in the collapse text = all fields; otherwise any one, assumption A-COLLAPSE).
//!   Absence/gap nodes are exempt.
//! * **C-CO2** no two nodes in one graph share a collapse key — they would be one node.
//! * **C-CO3** keys are `(app, kind, [(field, value)…])`, so equal values in two apps
//!   never merge ([`collapse_key`]; property-tested).
//! * **C-CO.KEY** (informational) the node's recorded `key` equals the collapse values
//!   joined with `~` (the fixtures' own convention, e.g. desk `measure`).

use super::appdef::{trust_norm, AppDef, GNode};
use super::kit::{seal, Rule, Spec};
use super::GraphIn;
use crate::RunClock;
use opgrok_circuit_artifact::{canonical_json, Envelope};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CIRCUIT_ID: &str = "m2.graph.collapse";
pub const CIRCUIT_VERSION: &str = "0.1.0";

/// The collapse key: canonical JSON of `[app, kind, [[field, value], ...]]`.
pub fn collapse_key(app: &str, kind: &str, fields: &[(String, Value)]) -> String {
    let f: Vec<Value> = fields.iter().map(|(k, v)| json!([k, v])).collect();
    canonical_json(&json!([app, kind, f]))
}

fn present(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::String(s)) => !s.trim().is_empty(),
        Some(Value::Array(a)) => !a.is_empty(),
        _ => true,
    }
}

fn exempt(n: &GNode) -> bool {
    n.fam == "gap" || trust_norm(&n.trust) == "absence" || n.kind == "gap" || n.kind == "absence"
}

/// `(key, missing fields)` for one node under `def`.
pub fn node_key(def: &AppDef, n: &GNode) -> (String, Vec<String>) {
    let Some(k) = def.kinds.get(&n.kind) else {
        return (
            collapse_key(&def.app, &n.kind, &[("id".into(), json!(n.id))]),
            vec![],
        );
    };
    if k.collapse.is_empty() {
        return (
            collapse_key(&def.app, &n.kind, &[("id".into(), json!(n.id))]),
            vec![],
        );
    }
    let all = k.collapse_text.contains('+');
    let mut fields = Vec::new();
    let mut missing = Vec::new();
    for f in &k.collapse {
        if present(n.p.get(f)) {
            fields.push((f.clone(), n.p[f].clone()));
        } else {
            missing.push(f.clone());
        }
    }
    let lacking = if all {
        !missing.is_empty()
    } else {
        fields.is_empty()
    };
    if fields.is_empty() {
        fields.push(("id".into(), json!(n.id)));
    }
    (
        collapse_key(&def.app, &n.kind, &fields),
        if lacking { missing } else { vec![] },
    )
}

pub fn run(def: &AppDef, g: &GraphIn) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut co1 = Rule::new("C-CO1", "every node carries its declared collapse fields");
    let mut co2 = Rule::new(
        "C-CO2",
        "no two nodes share a collapse key (they would be one node)",
    );
    let mut co3 = Rule::new("C-CO3", "collapse keys are namespaced by app");
    let mut key = Rule::info(
        "C-CO.KEY",
        "recorded `key` equals the collapse values joined by `~`",
    );
    let mut keys: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut by_node = BTreeMap::new();
    for n in &g.view.nodes {
        let (k, missing) = node_key(def, n);
        if !missing.is_empty() && !exempt(n) {
            co1.fail(format!(
                "{} ({}): missing collapse field(s) {}",
                n.id,
                n.kind,
                missing.join(", ")
            ));
        }
        if !k.starts_with(
            &canonical_json(&json!([def.app]))
                .trim_end_matches(']')
                .to_string(),
        ) {
            co3.fail(format!("{}: key not namespaced by app", n.id));
        }
        if let (Some(rec), Some(kd)) = (&n.key, def.kinds.get(&n.kind)) {
            let joined: Vec<String> = kd
                .collapse
                .iter()
                .filter_map(|f| n.p.get(f))
                .map(|v| {
                    v.as_str()
                        .map(String::from)
                        .unwrap_or_else(|| canonical_json(v))
                })
                .collect();
            if !kd.collapse.is_empty() && !exempt(n) && *rec != joined.join("~") {
                key.fail(format!(
                    "{}: key `{rec}` vs collapse {:?} = `{}`",
                    n.id,
                    kd.collapse,
                    joined.join("~")
                ));
            }
        }
        keys.entry(k.clone()).or_default().push(n.id.clone());
        by_node.insert(n.id.clone(), k);
    }
    let merges: Vec<Value> = keys
        .iter()
        .filter(|(_, ids)| ids.len() > 1)
        .map(|(k, ids)| json!({"key": k, "ids": ids}))
        .collect();
    for m in &merges {
        co2.fail(format!("{} share key {}", m["ids"], m["key"]));
    }
    let output = json!({
        "app": def.app,
        "keys": by_node,
        "distinct_keys": keys.len(),
        "merges": merges,
    });
    let input = json!({"app_definition": def.summary(), "graph": g.input()});
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2graphcollapse"],
        },
        &clock,
        input,
        output,
        vec![co1, co2, co3, key],
        format!(
            "{}: {} nodes, {} distinct collapse keys.",
            g.source,
            g.view.nodes.len(),
            keys.len()
        ),
    )
}
