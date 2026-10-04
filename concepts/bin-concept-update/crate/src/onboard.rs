//! Onboarding from an existing VDR room: a sealed deal artifact seeds a new Update
//! room. Legal start #2 of the VDR charter ("import a sealed pack as a new room"):
//! fresh ids, nothing Saved from memory. Seeded values are Draft proposals until the
//! owner's exports certify them; the VDR figures become the reconciliation targets.

use opgrok_circuit_artifact::sha256_tag;
use opgrok_concept_update_kpi::derive as kd;
use serde_json::{json, Value};

/// VDR slot id -> Update KPI key reconciled in slot.18_vdr.reconcile.
pub const VDR_TARGETS: [(&str, &str); 3] = [
    ("slot.05_traction.arr", "arr"),
    ("slot.07_cash.cash", "cash"),
    ("slot.08_team.headcount", "headcount"),
];

/// The first reporting period that starts after a sealed as-of date.
pub fn first_period(as_of: &str, cadence: &str) -> Result<String, String> {
    let m = as_of.get(..7).ok_or("as-of is not a date")?;
    if !kd::is_month(m) {
        return Err(format!("as-of `{as_of}` is not a date"));
    }
    let next_month = {
        let y: i32 = m[..4].parse().map_err(|_| "bad year")?;
        let mo: u32 = m[5..7].parse().map_err(|_| "bad month")?;
        if mo == 12 {
            format!("{}-01", y + 1)
        } else {
            format!("{y}-{:02}", mo + 1)
        }
    };
    let starts_next = kd::month_end(m) == as_of;
    let first_month = if starts_next {
        next_month
    } else {
        m.to_string()
    };
    match cadence {
        "monthly" => Ok(first_month),
        "quarterly" => {
            let q = kd::quarter_of_month(&first_month);
            // a quarter already under way at as-of is reported next quarter
            if kd::quarter_months(&q)
                .map(|ms| ms[0] == first_month)
                .unwrap_or(false)
            {
                Ok(q)
            } else {
                let ms = kd::quarter_months(&q).ok_or("bad quarter")?;
                let after = kd::month_end(&ms[2]);
                first_period(&after, "quarterly")
            }
        }
        c => Err(format!("cadence `{c}` is not monthly or quarterly")),
    }
}

/// Seed a new Update room from the bytes of a sealed VDR deal artifact.
pub fn seed(vdr_bytes: &[u8], cadence: &str) -> Result<Value, String> {
    let a: Value = serde_json::from_slice(vdr_bytes).map_err(|e| format!("deal artifact: {e}"))?;
    if a["kind"] != "tracn.deal-artifact" {
        return Err(format!("not a deal artifact (kind {})", a["kind"]));
    }
    if a["readiness"]["gate"] != "passed" {
        return Err("the VDR room is not sealed (readiness.gate != passed); only a sealed artifact seeds a room".into());
    }
    let issuer = a["issuerId"]
        .as_str()
        .ok_or("deal artifact has no issuerId")?;
    let as_of = a["asOf"].as_str().ok_or("deal artifact has no asOf")?;
    let period = first_period(as_of, cadence)?;
    let sha = sha256_tag(vdr_bytes);
    let targets: Vec<Value> = VDR_TARGETS
        .iter()
        .filter_map(|(slot, key)| {
            a["slots"].as_array()?.iter().find(|s| s["id"] == *slot).map(|s| {
                json!({"updateSlot": "slot.18_vdr.reconcile", "vdrSlot": slot, "kpiRole": key, "value": s["value"], "unit": s["unit"],
                       "asOf": as_of, "definition": s["definition"], "trustState": "Saved (memory, as sealed)"})
            })
        })
        .collect();
    let holders: Vec<Value> = a["holdings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|h| {
            let fund = h["kind"] == "fund";
            json!({"holderId": h["holder"], "name": h["name"], "kind": h["kind"], "instrument": h["instrument"],
                   "investedCapital": h["invested"], "ownershipFd": h["ownershipFd"],
                   "views": if fund { json!(["investor", "lp"]) } else { json!(["investor"]) }})
        })
        .collect();
    let draft = |slot: &str, value: Value, why: &str| json!({"slot": slot, "value": value, "trustState": "Draft", "why": why});
    Ok(json!({
        "kind": "tracn.update-room-seed", "specVersion": 1, "synthetic": a["synthetic"],
        "from": {"roomId": a["roomId"], "asOf": as_of, "contentHash": sha, "gate": a["readiness"]["gate"]},
        "room": {"roomId": format!("update.{issuer}.{period}"), "issuerId": issuer, "period": period, "cadence": cadence,
                 "cutoff": null, "audience": "investors_of_record", "currency": "USD"},
        "memory": {"vdrPacket": sha, "lastSealedUpdate": null},
        "prefill": [
            draft("slot.01_company.issuer", json!(issuer), "issuer from the sealed VDR artifact; the owner confirms it"),
            draft("slot.02_period.period", json!(period), "first period after the VDR as-of date at this cadence"),
            draft("slot.03_cadence.cadence", json!(cadence), "chosen at onboarding; Visible recommends monthly at seed"),
            draft("slot.17_prior.reconcile", Value::Null, "first update: absenceCode first_update until a packet is sealed"),
        ],
        "reconcileTargets": targets,
        "holders": holders,
        "needsFromOwner": ["ledger export (bank, billing, GL, HRIS, CRM) through the period end", "cut-off date", "draft figures (optional)"],
        "rule": "A sealed VDR artifact seeds a new Update room with fresh ids. Nothing is Saved from memory: seeded values are Draft until the owner's exports certify them; VDR figures are reconciliation targets, never copied into the update as current figures.",
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn art(gate: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({"kind": "tracn.deal-artifact", "issuerId": "co", "roomId": "vdr.co", "asOf": "2026-03-31",
            "readiness": {"gate": gate}, "slots": [{"id": "slot.07_cash.cash", "value": 100, "unit": "USD"}],
            "holdings": [{"holder": "f", "kind": "fund", "invested": 1}, {"holder": "a", "kind": "angel", "invested": 2}]})).unwrap()
    }
    #[test]
    fn seeds_next_period_with_draft_prefill() {
        let s = seed(&art("passed"), "quarterly").unwrap();
        assert_eq!(s["room"]["period"], "2026-Q2");
        assert_eq!(s["room"]["roomId"], "update.co.2026-Q2");
        assert!(s["prefill"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["trustState"] == "Draft"));
        assert_eq!(s["reconcileTargets"].as_array().unwrap().len(), 1);
        assert_eq!(s["holders"][0]["views"], json!(["investor", "lp"]));
        assert_eq!(s["holders"][1]["views"], json!(["investor"]));
        assert_eq!(
            seed(&art("passed"), "monthly").unwrap()["room"]["period"],
            "2026-04"
        );
    }
    #[test]
    fn unsealed_room_is_refused() {
        assert!(seed(&art("blocked"), "quarterly").is_err());
        assert!(seed(b"{}", "quarterly").is_err());
    }
    #[test]
    fn first_period_rules() {
        assert_eq!(first_period("2026-03-31", "quarterly").unwrap(), "2026-Q2");
        assert_eq!(first_period("2026-02-15", "quarterly").unwrap(), "2026-Q2");
        assert_eq!(first_period("2026-02-15", "monthly").unwrap(), "2026-02");
        assert_eq!(first_period("2026-12-31", "monthly").unwrap(), "2027-01");
        assert!(first_period("2026-12-31", "weekly").is_err());
    }
}
