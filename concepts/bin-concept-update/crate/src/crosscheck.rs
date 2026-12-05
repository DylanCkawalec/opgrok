//! Compile cross-check: the value a graph node shows on the canvas (`p.value`, `p.unit`)
//! must equal the figure its locking claim (`p.lockId`) certified, compared as exact
//! integers (cents, tenths, counts). A drifted canvas value is a blocker, never a fix-up.

use opgrok_concept_update_kpi::derive as kd;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// claim id -> (unit, value) of the row a **certified** claim matched.
pub type Certified = BTreeMap<String, (String, String)>;

fn num_text(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// Check every node that carries `p.value`. Returns (checked, mismatches).
pub fn cross_check(erd: &Value, certified: &Certified) -> (usize, Vec<Value>) {
    let mut checked = 0;
    let mut bad = Vec::new();
    for n in erd["nodes"].as_array().into_iter().flatten() {
        let p = &n["p"];
        let Some(gv) = num_text(&p["value"]) else {
            continue;
        };
        checked += 1;
        let id = n["id"].as_str().unwrap_or("");
        let unit = p["unit"].as_str().unwrap_or("");
        let lock = p["lockId"].as_str().unwrap_or("");
        let fail = |why: String, cert: Option<&(String, String)>| {
            json!({"node": id, "lockId": lock, "graphValue": gv, "graphUnit": unit,
                   "certifiedValue": cert.map(|c| c.1.clone()), "certifiedUnit": cert.map(|c| c.0.clone()), "why": why})
        };
        let Some(c) = certified.get(lock) else {
            bad.push(fail(format!("lock claim `{lock}` is not certified"), None));
            continue;
        };
        if c.0 != unit {
            bad.push(fail(
                format!("unit {unit} on the graph, {} certified", c.0),
                Some(c),
            ));
            continue;
        }
        match (kd::parse_unit(unit, &gv), kd::parse_unit(&c.0, &c.1)) {
            (Ok(a), Ok(b)) if a == b => {}
            (Ok(_), Ok(_)) => bad.push(fail(
                "graph value differs from the certified value".into(),
                Some(c),
            )),
            (Err(e), _) | (_, Err(e)) => bad.push(fail(format!("unparseable: {e}"), Some(c))),
        }
    }
    (checked, bad)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn erd(v: Value) -> Value {
        json!({"nodes": [{"id": "n.kpi.q3.cash", "p": {"value": v, "unit": "USD", "lockId": "update.c02"}},
                         {"id": "n.kpi.q3.runway", "p": {"value": 15.8, "unit": "months", "lockId": "update.c14"}},
                         {"id": "n.company", "p": {}}]})
    }
    fn certs() -> Certified {
        [
            (
                "update.c02".to_string(),
                ("USD".to_string(), "4802900.00".to_string()),
            ),
            (
                "update.c14".to_string(),
                ("months".to_string(), "15.8".to_string()),
            ),
        ]
        .into_iter()
        .collect()
    }
    #[test]
    fn equal_values_pass_across_number_formats() {
        let (n, bad) = cross_check(&erd(json!(4802900)), &certs());
        assert_eq!((n, bad.len()), (2, 0));
    }
    #[test]
    fn drifted_canvas_value_is_caught() {
        let (_, bad) = cross_check(&erd(json!(4812900)), &certs());
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0]["node"], "n.kpi.q3.cash");
        assert_eq!(bad[0]["certifiedValue"], "4802900.00");
    }
    #[test]
    fn uncertified_lock_is_caught() {
        let mut c = certs();
        c.remove("update.c14");
        let (_, bad) = cross_check(&erd(json!(4802900)), &c);
        assert_eq!(bad.len(), 1);
        assert!(bad[0]["why"].as_str().unwrap().contains("not certified"));
    }
}
