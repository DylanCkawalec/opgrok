//! A foreign app lifting the Update library: only the public API, only committed inputs.
//! These tests prove the pieces are reusable without the binary, the store or `out/`.
use opgrok_concept_update::{crosscheck, history, onboard, views};
use serde_json::{json, Value};
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}
fn bytes(rel: &str) -> Vec<u8> {
    std::fs::read(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn onboard_seeds_from_the_committed_vdr_artifact() {
    let vdr = bytes("inputs/datasets/ferrow-vdr-deal-artifact.json");
    let q = onboard::seed(&vdr, "quarterly").expect("quarterly seed");
    let m = onboard::seed(&vdr, "monthly").expect("monthly seed");
    assert_eq!(q["kind"], "tracn.update-room-seed");
    let period = |s: &Value| {
        s["prefill"]
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["slot"] == "slot.02_period.period")
            .unwrap()["value"]
            .clone()
    };
    assert_eq!(
        period(&q),
        "2026-Q2",
        "first quarter after the VDR as-of 2026-03-31"
    );
    assert_eq!(
        period(&m),
        "2026-04",
        "first month after the VDR as-of 2026-03-31"
    );
    assert_eq!(q["holders"].as_array().unwrap().len(), 3);
    assert!(
        onboard::seed(b"{}", "quarterly").is_err(),
        "an unsealed or empty artifact is refused"
    );
    assert!(
        onboard::seed(&vdr, "weekly").is_err(),
        "unknown cadence is refused"
    );
}

#[test]
fn views_catalog_parses_and_a_view_is_a_subset() {
    let cat_text = String::from_utf8(bytes("docs/schemas/visibility.catalog.csv")).unwrap();
    let cat = views::parse_catalog(&cat_text).expect("catalog");
    assert!(cat.len() >= 20, "every packet section has a row");
    for (section, roles) in &cat {
        for r in views::ROLES {
            let lvl = roles
                .get(r)
                .unwrap_or_else(|| panic!("{section} lacks {r}"));
            assert!(views::LEVELS.contains(&lvl.as_str()), "{section}.{r}={lvl}");
        }
    }
    let p = json!({"synthetic": true, "contentHash": "sha256:x", "version": 1, "status": "sealed",
        "period": {"id": "2026-Q3"}, "roomId": "r", "kpis": [], "asks": [], "holders": []});
    for r in views::ROLES {
        let v = views::view(&p, r, Some("larkspur-seed-fund-i"), &cat, "sha256:c");
        views::is_subset(&v, &p).unwrap_or_else(|e| panic!("{r}: {e}"));
    }
}

#[test]
fn cross_check_flags_a_drifted_canvas_value() {
    let erd: Value = serde_json::from_slice(&bytes("inputs/erd.graph.json")).unwrap();
    let mut cert = crosscheck::Certified::new();
    for n in erd["nodes"].as_array().unwrap() {
        if let (Some(lock), Some(u)) = (n["p"]["lockId"].as_str(), n["p"]["unit"].as_str()) {
            let v = match &n["p"]["value"] {
                Value::String(s) => s.clone(),
                Value::Number(x) => x.to_string(),
                _ => continue,
            };
            cert.insert(lock.to_string(), (u.to_string(), v));
        }
    }
    let (checked, bad) = crosscheck::cross_check(&erd, &cert);
    assert!(
        checked >= 10 && bad.is_empty(),
        "{checked} checked, {bad:?}"
    );
    let first = cert.keys().next().unwrap().clone();
    cert.get_mut(&first).unwrap().1 = "1".into();
    let (_, bad) = crosscheck::cross_check(&erd, &cert);
    assert_eq!(bad.len(), 1, "exactly the drifted node is flagged");
}

#[test]
fn supersession_pins_bytes_and_ask_lifecycle_is_closed() {
    let old = bytes("inputs/scenarios/restated/datasets/ferrow-update-packet-2026-Q3.v1.json");
    let req = history::Supersede {
        content_hash: "sha256:not-the-bytes".into(),
        reason: "x".into(),
    };
    let o = history::supersede(&req, &old, "2026-Q3", &[], &|_| true);
    assert!(
        !o.blockers.is_empty(),
        "a hash that does not pin the bytes blocks"
    );
    assert_eq!(history::ASK_STATES.len(), 5);
}

#[test]
fn ask_lifecycle_rules() {
    use history::ask_lifecycle as al;
    assert!(al("a", "open", None, None, "2026-Q2").is_ok());
    assert!(al("a", "carried", Some("2026-Q2"), None, "2026-Q2").is_ok());
    assert!(
        al("a", "carried", None, None, "2026-Q2").is_err(),
        "carried needs carriedFrom"
    );
    assert!(
        al("a", "open", None, Some("2026-Q3"), "2026-Q2").is_err(),
        "an open ask has no closedIn"
    );
    assert!(
        al("a", "done", None, None, "2026-Q2").is_err(),
        "unknown state"
    );
}
