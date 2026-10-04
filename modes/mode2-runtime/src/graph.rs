//! `m2.graph.validate` — deterministic validation of a TRACN room graph.
//!
//! Accepts the room graph shape used in `APPENDIX/<room>/docs/graph.json`
//! (`nodes[{id, kind|k, trust}]`, `edges[{id, v|verb, from, to, trust}]`,
//! `lineup{spine,support,gaps,bans,omit}`, `forbidden` as CSV string or array).

use crate::RunClock;
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, EnvelopeError, FieldSpec, FieldType as T, Guidance,
    Mode, ProofStatus, SchemaRef, Verdict,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const CIRCUIT_ID: &str = "m2.graph.validate";
pub const CIRCUIT_VERSION: &str = "0.1.0";

pub fn input_schema() -> SchemaRef {
    SchemaRef::new(
        "m2.graph.validate.input",
        1,
        vec![
            FieldSpec::req("source", T::String, "path or label of the graph file"),
            FieldSpec::req(
                "source_sha256",
                T::String,
                "sha256 of the exact bytes validated",
            ),
            FieldSpec::req("bytes", T::Integer, "size of the input"),
            FieldSpec::req("forbidden_verbs", T::Array, "verbs that must not appear"),
        ],
    )
}

pub fn output_schema() -> SchemaRef {
    SchemaRef::new(
        "m2.graph.validate.output",
        1,
        vec![
            FieldSpec::opt("app", T::String, "graph app id"),
            FieldSpec::opt("graph_kind", T::String, "graph kind tag"),
            FieldSpec::req("node_count", T::Integer, ""),
            FieldSpec::req("edge_count", T::Integer, ""),
            FieldSpec::req("kinds", T::Object, "node kind -> count"),
            FieldSpec::req("verbs", T::Object, "edge verb -> count"),
            FieldSpec::req("trust", T::Object, "trust value -> count (nodes+edges)"),
            FieldSpec::req(
                "dangling_edges",
                T::Array,
                "edge ids with a missing endpoint",
            ),
            FieldSpec::req("duplicate_ids", T::Array, ""),
            FieldSpec::req(
                "forbidden_present",
                T::Array,
                "edge ids using a forbidden verb",
            ),
            FieldSpec::req("lineup_unresolved", T::Array, "lineup ids not in the graph"),
            FieldSpec::req("draft_in_lineup", T::Array, "Draft ids in spine/support"),
            FieldSpec::req(
                "spine_not_edges",
                T::Array,
                "spine ids that are not edge ids",
            ),
            FieldSpec::req("acyclic", T::Bool, "informational: edge graph has no cycle"),
            FieldSpec::req("topo_order", T::Array, "Kahn order (empty when cyclic)"),
            FieldSpec::req("mermaid", T::String, "flowchart rendering for the gateway"),
        ],
    )
}

#[derive(Debug, Clone)]
struct Node {
    id: String,
    kind: String,
    trust: String,
}

#[derive(Debug, Clone)]
struct Edge {
    id: String,
    verb: String,
    from: String,
    to: String,
    trust: String,
}

fn s(v: &Value, keys: &[&str]) -> String {
    keys.iter()
        .find_map(|k| v.get(*k).and_then(|x| x.as_str()))
        .unwrap_or("")
        .to_string()
}

fn ids(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

/// Parse forbidden verbs from `"A,B"` or `["A","B"]`.
pub fn forbidden_from_graph(g: &Value) -> Vec<String> {
    match g.get("forbidden") {
        Some(Value::String(s)) => s
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Some(Value::Array(_)) => ids(&g["forbidden"]),
        _ => Vec::new(),
    }
}

/// Mermaid-safe identifier.
fn mid(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Pure validation. `bytes` is the exact input so the envelope can pin its hash.
pub fn validate(
    source: &str,
    bytes: &[u8],
    extra_forbidden: &[String],
) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let g: Value = serde_json::from_slice(bytes).map_err(|e| format!("graph json: {e}"))?;
    let mut forbidden: BTreeSet<String> = forbidden_from_graph(&g).into_iter().collect();
    forbidden.extend(extra_forbidden.iter().cloned());

    let mut env = Envelope::new(
        CIRCUIT_ID,
        CIRCUIT_VERSION,
        Mode::Mode2Runtime,
        input_schema(),
        output_schema(),
    );
    env.telemetry.run_id = format!("m2-graph-{}", &sha256_tag(bytes)[7..19]);
    env.telemetry
        .transition("init", "parsed", clock.us(), "graph json parsed");

    let nodes: Vec<Node> = g["nodes"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|n| Node {
                    id: s(n, &["id"]),
                    kind: s(n, &["kind", "k"]),
                    trust: s(n, &["trust"]),
                })
                .collect()
        })
        .unwrap_or_default();
    let edges: Vec<Edge> = g["edges"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| Edge {
                    id: s(e, &["id"]),
                    verb: s(e, &["v", "verb"]),
                    from: s(e, &["from", "src"]),
                    to: s(e, &["to", "dst"]),
                    trust: s(e, &["trust"]),
                })
                .collect()
        })
        .unwrap_or_default();

    let node_ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let edge_ids: BTreeSet<&str> = edges.iter().map(|e| e.id.as_str()).collect();

    let mut seen = BTreeSet::new();
    let mut duplicate_ids = Vec::new();
    for id in nodes
        .iter()
        .map(|n| &n.id)
        .chain(edges.iter().map(|e| &e.id))
    {
        if !seen.insert(id.clone()) {
            duplicate_ids.push(id.clone());
        }
    }

    let dangling: Vec<String> = edges
        .iter()
        .filter(|e| !node_ids.contains(e.from.as_str()) || !node_ids.contains(e.to.as_str()))
        .map(|e| e.id.clone())
        .collect();
    let forbidden_present: Vec<String> = edges
        .iter()
        .filter(|e| forbidden.contains(&e.verb))
        .map(|e| e.id.clone())
        .collect();

    let lineup = &g["lineup"];
    let spine = ids(&lineup["spine"]);
    let support = ids(&lineup["support"]);
    let mut lineup_all: Vec<String> = Vec::new();
    for k in ["spine", "support", "gaps", "bans", "omit"] {
        lineup_all.extend(ids(&lineup[k]));
    }
    let lineup_unresolved: Vec<String> = lineup_all
        .iter()
        .filter(|id| !node_ids.contains(id.as_str()) && !edge_ids.contains(id.as_str()))
        .cloned()
        .collect();
    let trust_of: BTreeMap<&str, &str> = nodes
        .iter()
        .map(|n| (n.id.as_str(), n.trust.as_str()))
        .chain(edges.iter().map(|e| (e.id.as_str(), e.trust.as_str())))
        .collect();
    let draft_in_lineup: Vec<String> = spine
        .iter()
        .chain(support.iter())
        .filter(|id| trust_of.get(id.as_str()) == Some(&"Draft"))
        .cloned()
        .collect();
    let spine_not_edges: Vec<String> = spine
        .iter()
        .filter(|id| !edge_ids.contains(id.as_str()))
        .cloned()
        .collect();

    let mut kinds = BTreeMap::<String, u64>::new();
    let mut trust = BTreeMap::<String, u64>::new();
    for n in &nodes {
        *kinds.entry(n.kind.clone()).or_default() += 1;
        *trust
            .entry(if n.trust.is_empty() {
                "(none)".into()
            } else {
                n.trust.clone()
            })
            .or_default() += 1;
    }
    let mut verbs = BTreeMap::<String, u64>::new();
    for e in &edges {
        *verbs.entry(e.verb.clone()).or_default() += 1;
        *trust
            .entry(if e.trust.is_empty() {
                "(none)".into()
            } else {
                e.trust.clone()
            })
            .or_default() += 1;
    }
    env.telemetry
        .transition("parsed", "checked", clock.us(), "structural checks done");

    // Kahn topological order over resolvable edges (deterministic: BTreeSet frontier).
    let mut indeg: BTreeMap<&str, usize> = node_ids.iter().map(|id| (*id, 0)).collect();
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for e in edges
        .iter()
        .filter(|e| node_ids.contains(e.from.as_str()) && node_ids.contains(e.to.as_str()))
    {
        adj.entry(e.from.as_str()).or_default().push(e.to.as_str());
        *indeg.get_mut(e.to.as_str()).unwrap() += 1;
    }
    let mut frontier: VecDeque<&str> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(k, _)| *k)
        .collect();
    let mut order = Vec::new();
    while let Some(n) = frontier.pop_front() {
        order.push(n.to_string());
        if let Some(next) = adj.get(n) {
            let mut nx = next.clone();
            nx.sort();
            for m in nx {
                let d = indeg.get_mut(m).unwrap();
                *d -= 1;
                if *d == 0 {
                    frontier.push_back(m);
                }
            }
        }
    }
    let acyclic = order.len() == node_ids.len();
    if !acyclic {
        order.clear();
    }

    // Mermaid flowchart: Draft dashed, omit marked.
    let omit: BTreeSet<String> = ids(&lineup["omit"]).into_iter().collect();
    let mut mer = String::from("flowchart LR\n");
    for n in &nodes {
        let tag = if omit.contains(&n.id) { " · omit" } else { "" };
        mer.push_str(&format!(
            "  {}[\"{}<br/>{} · {}{}\"]\n",
            mid(&n.id),
            n.id,
            n.kind,
            n.trust,
            tag
        ));
    }
    for e in &edges {
        let arrow = if e.trust == "Draft" { "-.->" } else { "-->" };
        mer.push_str(&format!(
            "  {} {}|{}| {}\n",
            mid(&e.from),
            arrow,
            e.verb,
            mid(&e.to)
        ));
    }

    let checks = [
        (
            "C-G1",
            dangling.is_empty(),
            format!("{} dangling edge(s)", dangling.len()),
        ),
        (
            "C-G2",
            duplicate_ids.is_empty(),
            format!("{} duplicate id(s)", duplicate_ids.len()),
        ),
        (
            "C-G3",
            forbidden_present.is_empty(),
            format!(
                "forbidden verbs {:?}: {} hit(s)",
                forbidden,
                forbidden_present.len()
            ),
        ),
        (
            "C-G4",
            lineup_unresolved.is_empty(),
            format!("{} unresolved lineup id(s)", lineup_unresolved.len()),
        ),
        (
            "C-G5",
            draft_in_lineup.is_empty(),
            format!("{} Draft id(s) in spine/support", draft_in_lineup.len()),
        ),
        (
            "C-G6",
            spine_not_edges.is_empty(),
            format!("{} spine id(s) are not edges", spine_not_edges.len()),
        ),
    ];
    for (id, holds, detail) in checks {
        env.constraints.push(ConstraintCheck {
            constraint_id: id.into(),
            holds,
            // C-G1 has a Lean statement in proofs/ (not machine-checked on this box).
            proof_status: if id == "C-G1" {
                ProofStatus::LeanStated
            } else {
                ProofStatus::RuntimeChecked
            },
            detail,
        });
    }
    let all_hold = env.constraints.iter().all(|c| c.holds);
    env.verdict = if all_hold {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    env.input = json!({
        "source": source,
        "source_sha256": sha256_tag(bytes),
        "bytes": bytes.len(),
        "forbidden_verbs": forbidden.iter().collect::<Vec<_>>(),
    });
    env.output = json!({
        "app": g.get("app").or_else(|| g.get("appId")).cloned().unwrap_or(Value::Null),
        "graph_kind": g.get("kind").cloned().unwrap_or(Value::Null),
        "node_count": nodes.len(),
        "edge_count": edges.len(),
        "kinds": kinds,
        "verbs": verbs,
        "trust": trust,
        "dangling_edges": dangling,
        "duplicate_ids": duplicate_ids,
        "forbidden_present": forbidden_present,
        "lineup_unresolved": lineup_unresolved,
        "draft_in_lineup": draft_in_lineup,
        "spine_not_edges": spine_not_edges,
        "acyclic": acyclic,
        "topo_order": order,
        "mermaid": mer,
    });
    let failed: Vec<&str> = env
        .constraints
        .iter()
        .filter(|c| !c.holds)
        .map(|c| c.constraint_id.as_str())
        .collect();
    env.guidance = Guidance {
        summary: if all_hold {
            format!(
                "{source}: {} nodes, {} edges; all six structural constraints hold.",
                nodes.len(),
                edges.len()
            )
        } else {
            format!(
                "{source}: constraint(s) {} failed — see output arrays for the offending ids.",
                failed.join(", ")
            )
        },
        next_actions: if all_hold {
            vec!["Graph is structurally sound; collapse-key semantics are not checked by this circuit (see roadmap m2.graph.collapse).".into()]
        } else {
            vec![
                "Fix the listed ids in the source room, then re-run `opgrok-m2 graph-check`."
                    .into(),
            ]
        },
        read_first: vec![
            "docs/ARCHITECTURE_MODES.md#mode-2".into(),
            "proofs/CONSTRAINTS.json".into(),
        ],
    };
    env.telemetry.count("nodes", nodes.len() as f64);
    env.telemetry.count("edges", edges.len() as f64);
    env.telemetry.wall_time_us = clock.us();
    env.telemetry.transition(
        "checked",
        "sealed",
        clock.us(),
        format!("verdict {:?}", env.verdict),
    );
    env.seal().map_err(|e: EnvelopeError| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{"kind":"tracn.t.graph","app":"tracn.t",
      "nodes":[{"id":"n.a","kind":"company","trust":"Saved"},{"id":"n.b","kind":"claim","trust":"Saved"},{"id":"n.c","kind":"gap","trust":"Absence"}],
      "edges":[{"id":"e.ab","v":"STATES","from":"n.a","to":"n.b","trust":"Saved"}],
      "lineup":{"spine":["e.ab"],"support":[],"gaps":["n.c"],"bans":[],"omit":[]},
      "forbidden":"AVERAGE,WRITE_PUBLIC"}"#;

    #[test]
    fn good_graph_passes_and_is_deterministic() {
        let a = validate("good", GOOD.as_bytes(), &[]).unwrap();
        let b = validate("good", GOOD.as_bytes(), &[]).unwrap();
        assert_eq!(a.verdict, Verdict::Pass);
        assert_eq!(
            a.content_hash, b.content_hash,
            "Mode 2 must be deterministic"
        );
        assert_eq!(a.output["topo_order"], json!(["n.a", "n.c", "n.b"]));
        a.verify().unwrap();
    }

    #[test]
    fn defects_are_caught() {
        let bad = r#"{"nodes":[{"id":"n.a","k":"x","trust":"Saved"},{"id":"n.a","k":"x","trust":"Draft"}],
          "edges":[{"id":"e.1","v":"AVERAGE","from":"n.a","to":"n.zz","trust":"Draft"}],
          "lineup":{"spine":["n.a","e.1"],"support":[],"gaps":["n.missing"]},
          "forbidden":["AVERAGE"]}"#;
        let e = validate("bad", bad.as_bytes(), &[]).unwrap();
        assert_eq!(e.verdict, Verdict::Fail);
        let failed: Vec<_> = e
            .constraints
            .iter()
            .filter(|c| !c.holds)
            .map(|c| c.constraint_id.clone())
            .collect();
        assert_eq!(failed, ["C-G1", "C-G2", "C-G3", "C-G4", "C-G5", "C-G6"]);
        assert_eq!(e.output["spine_not_edges"], json!(["n.a"]));
    }

    #[test]
    fn cycle_is_informational() {
        let cyc = r#"{"nodes":[{"id":"a"},{"id":"b"}],"edges":[{"id":"e1","v":"X","from":"a","to":"b"},{"id":"e2","v":"X","from":"b","to":"a"}]}"#;
        let e = validate("cyc", cyc.as_bytes(), &[]).unwrap();
        assert_eq!(e.output["acyclic"], json!(false));
        assert_eq!(e.verdict, Verdict::Pass);
    }

    #[test]
    fn invalid_json_is_an_error() {
        assert!(validate("x", b"{nope", &[]).is_err());
    }
}
