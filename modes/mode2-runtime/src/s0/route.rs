//! `m2.probe.route` — the probe resolution ladder (plan 01 §1.8), generated from catalogs.
//!
//! Rungs: **R0** core/private memory → **R1** deterministic compute (Mode 2) → **R2**
//! external source (a pinned feed, Mode 1) → **R3** user/MCP-answerable owner note →
//! **R4** pcvc generation (Mode 3; Linux dry-run/replay; never Saved).
//!
//! Inputs, all from the app definition: probe `origin` (vdr `provenance`), `valueType`,
//! `memoryClass` (vdr `tier`), slot `default_pcvc` (`slots.catalog.csv`), guide card
//! `helperMay` (`guide.catalog.json`), and whether `api requirement.txt` names an API.
//!
//! Routing rule (§1.8): (1) always R0 first; (2) derived value types and compiler-owned
//! slots get R1; (3) `owner` (and the definition's owner-only properties, the D-12 policy)
//! → R3 only, never R2/R4; (4) `public` → R2 when the app names an API, otherwise R2 only
//! from a pinned snapshot (`r2_pinned_only`); (5) `either` → R3 primary, R2 corroboration
//! only where `helperMay ≠ none`; (6) R4 only where `default_pcvc = draft` and
//! `helperMay ≠ none` and no R2 exists.
//!
//! * **C-PR1** every probe id is routed exactly once.
//! * **C-PR2** every probe's slot is in the slot catalog.
//! * **C-PR3** no owner-origin or owner-only probe reaches R2 or R4.
//! * **C-PR4** R4 appears only under rule (6).
//! * **C-PR5** every route can reach Saved (R0, R1 or R3 present; R2/R4 never save).
//! * **C-PR.D7** (informational) probe `property` values that are not ERD properties (D-7).
//! * **C-PR.D8** (informational) slots with no probe (D-8).

use super::appdef::{AppDef, Probe};
use super::kit::{seal, Rule, Spec};
use crate::RunClock;
use opgrok_circuit_artifact::Envelope;
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub const CIRCUIT_ID: &str = "m2.probe.route";
pub const CIRCUIT_VERSION: &str = "0.1.0";
pub const ROUTING_SPEC: &str = "supergrok-tracn.probe-routing.v2";

/// Value types the compiler derives rather than asks (plan 01 §1.8 rule 2).
pub const DERIVED_TYPES: &[&str] = &[
    "sha256", "hash", "bool", "boolean", "edge", "outcome", "spans", "match", "derived", "computed",
];

pub fn rung_route(r: &str) -> &'static str {
    match r {
        "R0" => "core-memory",
        "R1" => "m2-compute",
        "R2" => "external-source",
        "R3" => "owner-note",
        _ => "m3-generation",
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub rungs: Vec<&'static str>,
    pub why: Vec<String>,
    pub r2_pinned_only: bool,
    /// A live R2 feed exists (public + the app names an API, or helper corroboration).
    pub r2_live: bool,
    pub owner_only: bool,
}

/// Route one probe. Pure function of the probe and the definition.
pub fn route(def: &AppDef, p: &Probe) -> Route {
    let mut rungs = vec!["R0"];
    let mut why = vec!["R0 always first".to_string()];
    let slot = def.slots.get(&p.slot_id);
    let helper = def
        .helper_may
        .get(&p.slot_id)
        .map(String::as_str)
        .unwrap_or("none");
    let helper_ok = !helper.trim().is_empty() && helper.trim() != "none";
    let compiler = slot.is_some_and(|s| {
        let c = s.complete_when.to_ascii_lowercase();
        c.contains("compiler") || c.contains("computed") || c.contains("passes")
    });
    let vt = p.value_type.to_ascii_lowercase();
    let derived = DERIVED_TYPES
        .iter()
        .any(|d| vt == *d || vt.starts_with(&format!("{d}:")));
    if derived || compiler {
        rungs.push("R1");
        why.push(if derived {
            format!("valueType `{}` is derived", p.value_type)
        } else {
            "slot is compiler-owned".into()
        });
    }
    let owner_only = p.origin == "owner" || def.owner_only.contains(&p.property);
    let mut r2_pinned_only = false;
    let mut has_r2 = false;
    if owner_only {
        rungs.push("R3");
        why.push(if p.origin == "owner" {
            "origin owner: R3 only".into()
        } else {
            format!("`{}` is owner-only by policy (D-12)", p.property)
        });
    } else if p.origin == "public" || p.origin == "pcvc_resource" || p.origin == "competitive" {
        rungs.push("R2");
        has_r2 = def.names_api == Some(true);
        if def.names_api != Some(true) {
            r2_pinned_only = true;
            why.push("public, app names no API: R2 only from a pinned snapshot".into());
        } else {
            why.push("public and the app names an API: R2".into());
        }
        rungs.push("R3");
        why.push("Saved still needs the owner's lock (R3)".into());
    } else {
        rungs.push("R3");
        why.push(format!(
            "origin `{}`: R3 primary",
            if p.origin.is_empty() { "?" } else { &p.origin }
        ));
        if helper_ok {
            rungs.push("R2");
            has_r2 = true;
            why.push("helperMay is not none: R2 corroboration".into());
        }
    }
    let pcvc_draft = slot.is_some_and(|s| s.default_pcvc == "draft");
    if !owner_only && pcvc_draft && helper_ok && !has_r2 {
        rungs.push("R4");
        why.push("default_pcvc draft, helperMay set, no live R2: R4 Draft (never Saved)".into());
    }
    Route {
        rungs,
        why,
        r2_pinned_only,
        r2_live: has_r2,
        owner_only,
    }
}

pub fn run(def: &AppDef) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut p1 = Rule::new("C-PR1", "every probe id is routed exactly once");
    let mut p2 = Rule::new("C-PR2", "every probe's slot is in the slot catalog");
    let mut p3 = Rule::new(
        "C-PR3",
        "no owner-origin or owner-only probe reaches R2 or R4",
    );
    let mut p4 = Rule::new(
        "C-PR4",
        "R4 only where default_pcvc=draft, helperMay≠none and no R2",
    );
    let mut p5 = Rule::new("C-PR5", "every route can reach Saved (R0, R1 or R3)");
    let mut d7 = Rule::info("C-PR.D7", "probe property is an ERD property (D-7)");
    let mut d8 = Rule::info(
        "C-PR.D8",
        "every slot has a probe (D-8; resolved by a pure function or an owner lock)",
    );
    let mut seen = BTreeSet::new();
    let erd_props: BTreeSet<&String> = def
        .kinds
        .values()
        .flat_map(|k| k.properties.iter())
        .chain(def.relations.values().flat_map(|r| r.properties.iter()))
        .chain(def.shared_spellings.iter())
        .collect();
    let mut routes = Vec::new();
    for p in &def.probes {
        if !seen.insert(p.id.clone()) {
            p1.fail(format!("{} appears twice", p.id));
        }
        if !def.slots.contains_key(&p.slot_id) {
            p2.fail(format!(
                "{}: slot {} not in the slot catalog",
                p.id, p.slot_id
            ));
        }
        if !p.property.is_empty() && !erd_props.contains(&p.property) {
            d7.fail(format!("{}: property `{}`", p.id, p.property));
        }
        let r = route(def, p);
        if r.owner_only && r.rungs.iter().any(|x| *x == "R2" || *x == "R4") {
            p3.fail(format!("{}: owner probe routed to {:?}", p.id, r.rungs));
        }
        if r.rungs.contains(&"R4") {
            let slot = def.slots.get(&p.slot_id);
            let ok = slot.is_some_and(|s| s.default_pcvc == "draft")
                && def.helper_may.get(&p.slot_id).is_some_and(|h| h != "none")
                && !r.r2_live;
            if !ok {
                p4.fail(format!("{}: R4 outside rule 6", p.id));
            }
        }
        if !r.rungs.iter().any(|x| matches!(*x, "R0" | "R1" | "R3")) {
            p5.fail(format!("{}: no Saved-capable rung", p.id));
        }
        routes.push(json!({
            "probe_id": p.id,
            "slot_id": p.slot_id,
            "origin": p.origin,
            "value_type": p.value_type,
            "rungs": r.rungs,
            "order": r.rungs.iter().map(|x| rung_route(x)).collect::<Vec<_>>(),
            "owner_only": r.owner_only,
            "r2_pinned_only": r.r2_pinned_only,
            "generated_may_save": false,
            "why": r.why,
        }));
    }
    let probed: BTreeSet<&String> = def.probes.iter().map(|p| &p.slot_id).collect();
    for s in def.slots.values() {
        if !probed.contains(&s.id) {
            d8.fail(format!(
                "{}{} has no probe",
                s.id,
                if s.required { " (required)" } else { "" }
            ));
        }
    }
    let count = |r: &str| {
        routes
            .iter()
            .filter(|x| {
                x["rungs"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|y| y == r))
            })
            .count()
    };
    let routing = json!({
        "spec": ROUTING_SPEC,
        "app": def.app,
        "generated_by": format!("{CIRCUIT_ID} {CIRCUIT_VERSION}"),
        "definition_sha256": def.digest(),
        "ladder": ["R0 core-memory", "R1 m2-compute", "R2 external-source", "R3 owner-note", "R4 m3-generation (never Saved)"],
        "routes": routes,
    });
    let rung_counts: Value = json!({"R0": count("R0"), "R1": count("R1"), "R2": count("R2"), "R3": count("R3"), "R4": count("R4")});
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2proberoute"],
        },
        &clock,
        json!({"app_definition": def.summary()}),
        json!({"app": def.app, "probes": def.probes.len(), "rung_counts": rung_counts, "names_api": def.names_api, "routing": routing}),
        vec![p1, p2, p3, p4, p5, d7, d8],
        format!("{}: {} probes routed.", def.app, def.probes.len()),
    )
}
