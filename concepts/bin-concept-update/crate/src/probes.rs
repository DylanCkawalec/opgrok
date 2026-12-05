//! Probe resolution: for every probe in docs/schemas/probe-routing.json, the first rung
//! of its order that actually resolved it in this build. A claim resolves its rung when
//! its certificate is certified; the rung is the claim's feed (feed_rungs). External
//! and Mode 3 rungs never resolve to Saved: they count as Draft coverage only.

use opgrok_circuit_artifact::cert::{CertVerdict, Certificate, Prediction};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn resolve(
    routing: &Value,
    intake: &Value,
    certs: &[Certificate],
    preds: &[Prediction],
) -> Value {
    let feed_of: BTreeMap<String, String> = intake["claims"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let id = c["claim_id"].as_str()?.to_string();
            let f = c["feed"]
                .as_str()
                .unwrap_or("(graph_structure)")
                .to_string();
            Some((id, f))
        })
        .collect();
    let verdict: BTreeMap<&str, (CertVerdict, &str)> = certs
        .iter()
        .map(|c| {
            (
                c.claim.claim_id.as_str(),
                (c.verdict, c.certificate_id.as_str()),
            )
        })
        .collect();
    let rung_of = |claim: &str| -> String {
        let f = feed_of.get(claim).cloned().unwrap_or_default();
        routing["feed_rungs"][f.as_str()]
            .as_str()
            .unwrap_or("m1-certificate")
            .to_string()
    };
    let predicted: Vec<&str> = preds
        .iter()
        .flat_map(|p| p.erd.entity_ids.iter().map(|s| s.as_str()))
        .collect();
    let mut rows = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in routing["routes"].as_array().into_iter().flatten() {
        let order: Vec<&str> = r["order"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .collect();
        let claims: Vec<&str> = r["claims"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .collect();
        let mut resolved: Option<(String, Vec<String>)> = None;
        let mut not_ok: Vec<String> = Vec::new();
        for rung in &order {
            let hits: Vec<String> = claims
                .iter()
                .filter(|c| rung_of(c) == *rung)
                .filter_map(|c| match verdict.get(c) {
                    Some((CertVerdict::Certified, id)) => Some(id.to_string()),
                    Some((v, id)) => {
                        not_ok.push(format!("{c} {v:?} {id}").to_lowercase());
                        None
                    }
                    None => None,
                })
                .collect();
            if !hits.is_empty() {
                resolved = Some((rung.to_string(), hits));
                break;
            }
        }
        let nodes: Vec<&str> = r["erd"]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .collect();
        let (state, rung, certs_hit) = match resolved {
            Some((rung, hits)) => ("resolved", rung, hits),
            None if !not_ok.is_empty() => ("needs_evidence", "none".to_string(), vec![]),
            None if order.contains(&"m3-generation")
                && nodes.iter().any(|n| predicted.contains(n)) =>
            {
                ("draft_generated", "m3-generation".to_string(), vec![])
            }
            None if order.contains(&"external-source") => (
                "draft_external_or_absence",
                "external-source".to_string(),
                vec![],
            ),
            None => ("absence_or_waits", "owner-note".to_string(), vec![]),
        };
        let key = if state == "resolved" {
            rung.clone()
        } else {
            state.to_string()
        };
        *counts.entry(key).or_default() += 1;
        rows.push(json!({"probe_id": r["probe_id"], "slot_id": r["slot_id"], "origin": r["origin"], "order": r["order"],
            "state": state, "resolved_at": rung, "certificates": certs_hit, "not_certified": not_ok,
            "contradicted": state == "resolved" && !not_ok.is_empty(), "absenceCode": r["erd"]["absenceCode"]}));
    }
    json!({
        "kind": "tracn.update.probe-resolution", "probeCount": rows.len(),
        "rule": "resolved_at is the first rung of the probe's order whose claim certificate is certified. draft_* states are coverage only (never Saved). needs_evidence means a claim on the probe was refuted or inconclusive.",
        "counts": counts, "probes": rows,
    })
}
