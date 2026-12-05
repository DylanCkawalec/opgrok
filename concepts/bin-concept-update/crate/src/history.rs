//! Update history: versions, supersession of a sealed packet for the same period,
//! restatements against it, and the asks lifecycle. Pure functions over pinned bytes
//! and the packet's KPI list; the compile turns every `Err`/blocker into a STOP line.

use opgrok_circuit_artifact::sha256_tag;
use opgrok_concept_update_kpi::derive as kd;
use serde_json::{json, Value};

pub const ASK_STATES: [&str; 5] = ["open", "in_progress", "fulfilled", "withdrawn", "carried"];

/// The owner's supersession request, read from room notes (`supersede.*`).
#[derive(Debug, Clone)]
pub struct Supersede {
    pub content_hash: String,
    pub reason: String,
}

pub struct Outcome {
    pub version: u64,
    pub supersedes: Value,
    pub restatements: Vec<Value>,
    pub blockers: Vec<String>,
}

/// Compare this packet's Saved KPIs with the superseded sealed packet's KPIs.
/// `old_bytes` are the pinned bytes of the superseded packet; `acked(kpiRole)` says
/// whether the owner acknowledged that restatement.
pub fn supersede(
    req: &Supersede,
    old_bytes: &[u8],
    current: &str,
    kpis: &[Value],
    acked: &dyn Fn(&str) -> bool,
) -> Outcome {
    let mut blockers = Vec::new();
    let got = sha256_tag(old_bytes);
    if got != req.content_hash {
        blockers.push(format!(
            "history: the superseded packet bytes hash to {got}, not the pinned {}",
            req.content_hash
        ));
    }
    let old: Value = serde_json::from_slice(old_bytes).unwrap_or(Value::Null);
    if old["period"] != current {
        blockers.push(format!(
            "history: a packet supersedes only a sealed packet of the same period ({} vs {current})",
            old["period"]
        ));
    }
    if old["status"] != "sealed" {
        blockers.push("history: only a sealed packet can be superseded".into());
    }
    let old_version = old["version"].as_u64().unwrap_or(1);
    let mut restatements = Vec::new();
    for k in kpis.iter().filter(|k| k["trustState"] == "Saved") {
        let role = k["kpiRole"].as_str().unwrap_or("");
        let unit = k["unit"].as_str().unwrap_or("");
        let (Some(now), Some(was)) = (k["value"].as_str(), old["kpis"].get(role)) else {
            continue;
        };
        let was = match was {
            Value::Number(n) => n.to_string(),
            Value::String(s) => s.clone(),
            _ => continue,
        };
        let (Ok(a), Ok(b)) = (kd::parse_unit(unit, &was), kd::parse_unit(unit, now)) else {
            continue;
        };
        if a == b {
            continue;
        }
        let ack = acked(role);
        if !ack {
            blockers.push(format!(
                "slot.17_prior.reconcile: restatement of {role} against superseded version {old_version} is not acknowledged"
            ));
        }
        restatements.push(json!({"kpiRole": role, "unit": unit, "was": kd::fmt_unit(unit, a), "now": kd::fmt_unit(unit, b),
            "wasDisplay": kd::display(unit, &kd::fmt_unit(unit, a)), "nowDisplay": kd::display(unit, &kd::fmt_unit(unit, b)),
            "delta": kd::fmt_unit(unit, b - a), "deltaDisplay": kd::display(unit, &kd::fmt_unit(unit, b - a)),
            "acknowledged": ack, "averaged": false}));
    }
    Outcome {
        version: old_version + 1,
        supersedes: json!({"contentHash": req.content_hash, "period": old["period"], "version": old_version,
                           "reason": req.reason, "verified": got == req.content_hash}),
        restatements,
        blockers,
    }
}

/// Validate one ask's lifecycle fields. `prior` is the previous reporting period.
pub fn ask_lifecycle(
    id: &str,
    status: &str,
    carried_from: Option<&str>,
    closed_in: Option<&str>,
    prior: &str,
) -> Result<(), String> {
    if !ASK_STATES.contains(&status) {
        return Err(format!(
            "{id}: status `{status}` is outside the lifecycle ({})",
            ASK_STATES.join(" | ")
        ));
    }
    match (status, carried_from) {
        ("carried", None) => return Err(format!("{id}: carried without carried_from")),
        ("carried", Some(p)) if p != prior => {
            return Err(format!(
                "{id}: carried from {p}, but the last sealed period is {prior}"
            ))
        }
        (s, Some(_)) if s != "carried" && s != "in_progress" && s != "fulfilled" => {
            return Err(format!("{id}: carried_from set on a `{s}` ask"))
        }
        _ => {}
    }
    match (status, closed_in) {
        ("fulfilled" | "withdrawn", None) => Err(format!("{id}: `{status}` needs closed_in")),
        ("open" | "in_progress" | "carried", Some(_)) => {
            Err(format!("{id}: an open ask has closed_in"))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn old() -> Vec<u8> {
        serde_json::to_vec(
            &json!({"period": "2026-Q3", "status": "sealed", "version": 1,
            "kpis": {"cash": 4815400, "runway": 15.8, "mrr": 163400}}),
        )
        .unwrap()
    }
    fn kpis() -> Vec<Value> {
        vec![
            json!({"kpiRole": "cash", "unit": "USD", "value": "4802900.00", "trustState": "Saved"}),
            json!({"kpiRole": "runway", "unit": "months", "value": "15.8", "trustState": "Saved"}),
            json!({"kpiRole": "mrr", "unit": "USD", "value": "163400.00", "trustState": "Saved"}),
        ]
    }
    #[test]
    fn restatement_found_and_needs_ack() {
        let b = old();
        let req = Supersede {
            content_hash: sha256_tag(&b),
            reason: "late bank adjustment".into(),
        };
        let o = supersede(&req, &b, "2026-Q3", &kpis(), &|_| false);
        assert_eq!(o.version, 2);
        assert_eq!(o.restatements.len(), 1);
        assert_eq!(o.restatements[0]["delta"], "-12500");
        assert_eq!(o.blockers.len(), 1);
        let o = supersede(&req, &b, "2026-Q3", &kpis(), &|r| r == "cash");
        assert!(o.blockers.is_empty());
        assert_eq!(o.supersedes["verified"], true);
    }
    #[test]
    fn wrong_hash_or_period_blocks() {
        let b = old();
        let req = Supersede {
            content_hash: "sha256:00".into(),
            reason: "x".into(),
        };
        let o = supersede(&req, &b, "2026-Q4", &kpis(), &|_| true);
        assert_eq!(o.blockers.len(), 2);
    }
    #[test]
    fn ask_lifecycle_rules() {
        assert!(ask_lifecycle("a", "open", None, None, "2026-Q2").is_ok());
        assert!(ask_lifecycle("a", "carried", Some("2026-Q2"), None, "2026-Q2").is_ok());
        assert!(ask_lifecycle("a", "carried", Some("2026-Q1"), None, "2026-Q2").is_err());
        assert!(ask_lifecycle("a", "carried", None, None, "2026-Q2").is_err());
        assert!(ask_lifecycle(
            "a",
            "fulfilled",
            Some("2026-Q2"),
            Some("2026-Q3"),
            "2026-Q2"
        )
        .is_ok());
        assert!(ask_lifecycle("a", "fulfilled", None, None, "2026-Q2").is_err());
        assert!(ask_lifecycle("a", "open", None, Some("2026-Q3"), "2026-Q2").is_err());
        assert!(ask_lifecycle("a", "pending", None, None, "2026-Q2").is_err());
    }
}
