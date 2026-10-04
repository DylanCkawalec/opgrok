//! `m2.erd.usefulness` — per app graph, how much of the ERD is backed by certificates
//! versus only by generated (Mode 3) predictions.
//!
//! Pure and deterministic: inputs are the graph bytes plus already-loaded certificate
//! and prediction records (sorted by id before use). A certificate counts only when it
//! verifies (id + sha256 recompute) **and** its `erd.graph_sha256` equals the graph's
//! hash — a certificate for an older graph is reported as `stale`, never as backing.
//! Records whose `erd.graph` names a different app are ignored (counted, not rejected).

use crate::RunClock;
use opgrok_circuit_artifact::cert::{CertVerdict, Certificate, Prediction, Provenance};
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus,
    SchemaRef, Verdict,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const CIRCUIT_ID: &str = "m2.erd.usefulness";
pub const CIRCUIT_VERSION: &str = "0.1.0";

/// Element status, strongest first.
pub const STATUSES: [&str; 6] = [
    "certified",
    "simulated",
    "refuted",
    "inconclusive",
    "generated",
    "none",
];

pub fn input_schema() -> SchemaRef {
    SchemaRef::new(
        "m2.erd.usefulness.input",
        1,
        vec![
            FieldSpec::req("graph_source", T::String, ""),
            FieldSpec::req("graph_sha256", T::String, ""),
            FieldSpec::req("certificates", T::Array, "[{id, path, certificate_sha256}]"),
            FieldSpec::req("predictions", T::Array, "[{id, path, prediction_sha256}]"),
        ],
    )
}

pub fn output_schema() -> SchemaRef {
    SchemaRef::new(
        "m2.erd.usefulness.output",
        1,
        vec![
            FieldSpec::req("graph", T::String, "app graph id"),
            FieldSpec::req("metrics", T::Object, "counts + usefulness ratios"),
            FieldSpec::req(
                "elements",
                T::Array,
                "per node/edge status with certificate links",
            ),
            FieldSpec::req(
                "rejected",
                T::Array,
                "artifacts that failed verification or are stale",
            ),
            FieldSpec::req(
                "mermaid",
                T::String,
                "ERD tagged certified/simulated/generated",
            ),
        ],
    )
}

/// A loaded record plus the path it was read from (for gateway links).
pub struct Loaded<T> {
    pub path: String,
    pub item: T,
}

/// Load every `<store>/<sub>/*.json` as `T` (sorted by file name). Read-only.
pub fn load_dir<T: serde::de::DeserializeOwned>(
    store: &std::path::Path,
    sub: &str,
) -> Result<Vec<Loaded<T>>, String> {
    let dir = store.join(sub);
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(out);
    };
    let mut paths: Vec<std::path::PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().is_some_and(|x| x == "json")
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("._"))
        })
        .collect();
    paths.sort();
    for p in paths {
        let raw = std::fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        let item: T =
            serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", p.display()))?;
        out.push(Loaded {
            path: format!("{sub}/{}", p.file_name().unwrap().to_string_lossy()),
            item,
        });
    }
    Ok(out)
}

fn mid(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn evaluate(
    graph_source: &str,
    graph_bytes: &[u8],
    certs: &[Loaded<Certificate>],
    preds: &[Loaded<Prediction>],
) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let g: Value = serde_json::from_slice(graph_bytes).map_err(|e| format!("graph json: {e}"))?;
    let graph_sha = sha256_tag(graph_bytes);
    let app = g
        .get("app")
        .or_else(|| g.get("appId"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let mut env = Envelope::new(
        CIRCUIT_ID,
        CIRCUIT_VERSION,
        Mode::Mode2Runtime,
        input_schema(),
        output_schema(),
    );
    env.telemetry.run_id = format!("m2-useful-{}", &graph_sha[7..19]);

    // (id, type, kind, from, to)
    let mut elems: Vec<(String, &str, String, String, String)> = Vec::new();
    for n in g["nodes"].as_array().into_iter().flatten() {
        let id = n["id"].as_str().unwrap_or("").to_string();
        let kind = n
            .get("kind")
            .or_else(|| n.get("k"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        elems.push((id, "node", kind, String::new(), String::new()));
    }
    for e in g["edges"].as_array().into_iter().flatten() {
        let s = |k: &[&str]| {
            k.iter()
                .find_map(|x| e.get(*x).and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string()
        };
        elems.push((
            s(&["id"]),
            "edge",
            s(&["v", "verb"]),
            s(&["from", "src"]),
            s(&["to", "dst"]),
        ));
    }

    let mut rejected = Vec::new();
    let mut good_certs: Vec<&Loaded<Certificate>> = Vec::new();
    let mut sorted_certs: Vec<&Loaded<Certificate>> = certs.iter().collect();
    sorted_certs.sort_by(|a, b| a.item.certificate_id.cmp(&b.item.certificate_id));
    let mut ignored_other_app = 0usize;
    for c in sorted_certs {
        if !app.is_empty() && c.item.erd.graph != app {
            ignored_other_app += 1;
            continue;
        }
        if let Err(e) = c.item.verify() {
            rejected.push(
                json!({"id": c.item.certificate_id, "path": c.path, "reason": e.to_string()}),
            );
        } else if c.item.erd.graph_sha256 != graph_sha {
            rejected.push(json!({"id": c.item.certificate_id, "path": c.path, "reason": "stale: certificate covers a different graph hash"}));
        } else {
            good_certs.push(c);
        }
    }
    let mut good_preds: Vec<&Loaded<Prediction>> = Vec::new();
    let mut sorted_preds: Vec<&Loaded<Prediction>> = preds.iter().collect();
    sorted_preds.sort_by(|a, b| a.item.prediction_id.cmp(&b.item.prediction_id));
    for p in sorted_preds {
        if !app.is_empty() && p.item.erd.graph != app {
            ignored_other_app += 1;
            continue;
        }
        if let Err(e) = p.item.verify() {
            rejected.push(json!({"id": p.item.prediction_id, "path": p.path, "reason": e}));
        } else if p.item.erd.graph_sha256 != graph_sha {
            rejected.push(json!({"id": p.item.prediction_id, "path": p.path, "reason": "stale: prediction targets a different graph hash"}));
        } else {
            good_preds.push(p);
        }
    }
    env.telemetry.transition(
        "init",
        "verified",
        clock.us(),
        format!(
            "{} certs ok, {} preds ok, {} rejected",
            good_certs.len(),
            good_preds.len(),
            rejected.len()
        ),
    );

    let mut counts: BTreeMap<&str, u64> = STATUSES.iter().map(|s| (*s, 0)).collect();
    let mut elements = Vec::new();
    let mut mer = String::from("flowchart LR\n");
    let mut edge_lines = String::new();
    let mut class_lines = String::new();
    let mut edge_idx = 0usize;
    for (id, ty, kind, from, to) in &elems {
        let covering: Vec<&&Loaded<Certificate>> =
            good_certs.iter().filter(|c| c.item.covers(id)).collect();
        let pcov: Vec<&&Loaded<Prediction>> = good_preds
            .iter()
            .filter(|p| p.item.erd.all_ids().any(|x| x == id))
            .collect();
        let certified: Vec<_> = covering
            .iter()
            .filter(|c| c.item.verdict == CertVerdict::Certified)
            .collect();
        let status = if certified
            .iter()
            .any(|c| c.item.provenance != Provenance::Simulated)
        {
            "certified"
        } else if !certified.is_empty() {
            "simulated"
        } else if covering
            .iter()
            .any(|c| c.item.verdict == CertVerdict::Refuted)
        {
            "refuted"
        } else if !covering.is_empty() {
            "inconclusive"
        } else if !pcov.is_empty() {
            "generated"
        } else {
            "none"
        };
        *counts.get_mut(status).unwrap() += 1;
        elements.push(json!({
            "id": id, "type": ty, "kind": kind, "from": from, "to": to, "status": status,
            "certificates": covering.iter().map(|c| json!({
                "id": c.item.certificate_id, "path": c.path, "verdict": c.item.verdict,
                "provenance": c.item.provenance, "claim": c.item.claim.text,
                "binary": format!("{}@{} ({})", c.item.binary.name, c.item.binary.version, c.item.binary.git_commit),
            })).collect::<Vec<_>>(),
            "predictions": pcov.iter().map(|p| json!({
                "id": p.item.prediction_id, "path": p.path, "status": p.item.status,
                "model": p.item.model, "replay": p.item.replay,
                "binary": format!("{}@{}", p.item.binary.name, p.item.binary.version),
            })).collect::<Vec<_>>(),
        }));
        if *ty == "node" {
            mer.push_str(&format!(
                "  {}[\"{}<br/>{} · {}\"]\n",
                mid(id),
                id,
                kind,
                status
            ));
            class_lines.push_str(&format!("  class {} st_{}\n", mid(id), status));
        } else {
            edge_lines.push_str(&format!(
                "  {} -->|{} · {}| {}\n",
                mid(from),
                kind,
                status,
                mid(to)
            ));
            class_lines.push_str(&format!(
                "  linkStyle {edge_idx} stroke:{}\n",
                color(status)
            ));
            edge_idx += 1;
        }
    }
    mer.push_str(&edge_lines);
    for s in STATUSES {
        mer.push_str(&format!(
            "  classDef st_{s} fill:{},stroke:#333,color:#111\n",
            color(s)
        ));
    }
    mer.push_str(&class_lines);

    let total = elems.len() as u64;
    let backed = counts["certified"] + counts["simulated"];
    let gen_only = counts["generated"];
    let ratio = |a: u64, b: u64| {
        if b == 0 {
            Value::Null
        } else {
            json!((a as f64) / (b as f64))
        }
    };
    let metrics = json!({
        "total_elements": total,
        "nodes": elems.iter().filter(|e| e.1 == "node").count(),
        "edges": elems.iter().filter(|e| e.1 == "edge").count(),
        "counts": counts,
        "backed": backed,
        "generated_only": gen_only,
        "usefulness": ratio(backed, total),
        "backed_vs_generated": ratio(backed, backed + gen_only),
        "generated_share": ratio(gen_only, total),
        "certificates_used": good_certs.len(),
        "predictions_used": good_preds.len(),
        "rejected": rejected.len(),
        "ignored_other_app": ignored_other_app,
    });
    let no_gen_backing = elements.iter().all(|e| {
        e["status"] != "certified" && e["status"] != "simulated"
            || e["certificates"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .any(|c| c["verdict"] == "certified" && c["provenance"] != "generated")
                })
                .unwrap_or(false)
    });
    env.constraints.push(ConstraintCheck {
        constraint_id: "C-U1".into(),
        holds: no_gen_backing,
        proof_status: ProofStatus::RuntimeChecked,
        detail: "every backed element has a verified non-generated certified certificate".into(),
    });
    env.verdict = if no_gen_backing {
        Verdict::Pass
    } else {
        Verdict::Fail
    };
    env.input = json!({
        "graph_source": graph_source,
        "graph_sha256": graph_sha,
        "certificates": certs.iter().map(|c| json!({"id": c.item.certificate_id, "path": c.path, "certificate_sha256": c.item.certificate_sha256})).collect::<Vec<_>>(),
        "predictions": preds.iter().map(|p| json!({"id": p.item.prediction_id, "path": p.path, "prediction_sha256": p.item.prediction_sha256})).collect::<Vec<_>>(),
    });
    let u = metrics["usefulness"].as_f64().unwrap_or(0.0);
    env.output = json!({"graph": app, "metrics": metrics, "elements": elements, "rejected": rejected, "mermaid": mer});
    env.guidance = Guidance {
        summary: format!(
            "{app}: {backed}/{total} ERD elements backed by certificates (usefulness {:.1}%), {gen_only} generated-only, {} uncovered.",
            u * 100.0,
            counts["none"]
        ),
        next_actions: vec![
            "Write an intake claim for each `generated` or `none` element and run `opgrok-m1 certify`.".into(),
            "A `generated` element is a prediction, not a fact; do not promote it.".into(),
        ],
        read_first: vec!["docs/ARCHITECTURE_MODES.md#certificates".into()],
    };
    env.telemetry.count("elements", total as f64);
    env.telemetry.wall_time_us = clock.us();
    env.telemetry.transition(
        "verified",
        "sealed",
        clock.us(),
        format!("usefulness {u:.4}"),
    );
    env.seal().map_err(|e| e.to_string())
}

fn color(status: &str) -> &'static str {
    match status {
        "certified" => "#7bc47f",
        "simulated" => "#7fb2e5",
        "refuted" => "#e57f7f",
        "inconclusive" => "#e5c97f",
        "generated" => "#c9a0e5",
        _ => "#dddddd",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opgrok_circuit_artifact::cert::*;

    const G: &str = r#"{"app":"tracn.t","nodes":[{"id":"n.a","kind":"x"},{"id":"n.b","kind":"y"},{"id":"n.c","kind":"z"}],
      "edges":[{"id":"e.ab","v":"R","from":"n.a","to":"n.b"}]}"#;

    fn cert(ids: &[&str], v: CertVerdict, p: Provenance, graph_sha: &str) -> Loaded<Certificate> {
        let c = Certificate {
            spec: CERTIFICATE_SPEC.into(),
            certificate_id: String::new(),
            claim: ClaimRef {
                claim_id: ids.join("+"),
                text: "t".into(),
                kind: "k".into(),
            },
            erd: ErdRef {
                graph: "tracn.t".into(),
                graph_source: "g".into(),
                graph_sha256: graph_sha.into(),
                entity_ids: ids.iter().map(|s| s.to_string()).collect(),
                relation_ids: vec![],
            },
            intake: IntakeRef {
                intake_id: "i".into(),
                schema: "s".into(),
                digest_sha256: "sha256:1".into(),
            },
            source: SourceRef {
                kind: "dataset".into(),
                id: "d".into(),
                uri: "u".into(),
                version: "1".into(),
                sha256: "sha256:2".into(),
            },
            binary: BinaryInfo {
                name: "opgrok-m1".into(),
                version: "0.1.0".into(),
                mode: Mode::Mode1Feed,
                git_commit: "c".into(),
                content_hash: "".into(),
            },
            method: Method {
                id: "m".into(),
                steps: vec![],
                mode2_calls: vec![],
            },
            result: json!({}),
            verdict: v,
            provenance: p,
            timestamps: Timestamps {
                issued_at: "t".into(),
                intake_observed_at: "t".into(),
                source_as_of: "".into(),
            },
            certificate_sha256: String::new(),
        }
        .seal()
        .unwrap();
        Loaded {
            path: "c.json".into(),
            item: c,
        }
    }

    fn pred(ids: &[&str], graph_sha: &str) -> Loaded<Prediction> {
        let p = Prediction {
            spec: PREDICTION_SPEC.into(),
            prediction_id: String::new(),
            question: "q".into(),
            erd: ErdRef {
                graph: "tracn.t".into(),
                graph_source: "g".into(),
                graph_sha256: graph_sha.into(),
                entity_ids: ids.iter().map(|s| s.to_string()).collect(),
                relation_ids: vec![],
            },
            predicted: json!({}),
            provenance: Provenance::Generated,
            status: "uncertified".into(),
            binary: BinaryInfo {
                name: "opgrok-m3".into(),
                version: "0.1.0".into(),
                mode: Mode::Mode3Xai,
                git_commit: "c".into(),
                content_hash: "".into(),
            },
            model: "replay-fixture".into(),
            request_sha256: "".into(),
            response_sha256: "".into(),
            replay: true,
            concept: "bin-concept-desk".into(),
            created_at: "t".into(),
            notes: vec![],
            prediction_sha256: String::new(),
        }
        .seal()
        .unwrap();
        Loaded {
            path: "p.json".into(),
            item: p,
        }
    }

    #[test]
    fn metric_counts_backed_vs_generated() {
        let gs = sha256_tag(G.as_bytes());
        let certs = vec![
            cert(
                &["n.a", "e.ab"],
                CertVerdict::Certified,
                Provenance::Source,
                &gs,
            ),
            cert(&["n.b"], CertVerdict::Certified, Provenance::Simulated, &gs),
            cert(
                &["n.c"],
                CertVerdict::Certified,
                Provenance::Source,
                "sha256:old",
            ),
        ];
        let preds = vec![pred(&["n.c", "n.a"], &gs)];
        let e = evaluate("g", G.as_bytes(), &certs, &preds).unwrap();
        let m = &e.output["metrics"];
        assert_eq!(m["total_elements"], 4);
        assert_eq!(m["counts"]["certified"], 2);
        assert_eq!(m["counts"]["simulated"], 1);
        assert_eq!(
            m["counts"]["generated"], 1,
            "n.c: stale cert does not back it; prediction only"
        );
        assert_eq!(m["usefulness"], json!(0.75));
        assert_eq!(m["backed_vs_generated"], json!(0.75));
        assert_eq!(e.output["rejected"].as_array().unwrap().len(), 1);
        assert_eq!(e.verdict, Verdict::Pass);
        let again = evaluate("g", G.as_bytes(), &certs, &preds).unwrap();
        assert_eq!(e.content_hash, again.content_hash);
    }

    #[test]
    fn refuted_and_tampered_never_back() {
        let gs = sha256_tag(G.as_bytes());
        let mut bad = cert(&["n.b"], CertVerdict::Certified, Provenance::Source, &gs);
        bad.item.result = json!({"forged": true});
        let certs = vec![
            cert(&["n.a"], CertVerdict::Refuted, Provenance::Source, &gs),
            bad,
        ];
        let e = evaluate("g", G.as_bytes(), &certs, &[]).unwrap();
        let m = &e.output["metrics"];
        assert_eq!(m["backed"], 0);
        assert_eq!(m["counts"]["refuted"], 1);
        assert_eq!(m["rejected"], 1);
    }
}
