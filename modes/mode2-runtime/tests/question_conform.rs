//! m2.question.conform: a conforming synthetic concept passes, and every rule has a tamper case
//! that fails exactly that check. Inputs are built in memory (no files written, no processes).

use opgrok_mode2_runtime::question::{
    conform, context_values, norm_path, openapi_ops, token, Inputs,
};
use serde_json::{json, Value};
use std::collections::BTreeSet;

const CATALOG: &str = include_str!("../../schemas/examples/question-callback.valid.json");

const OPENAPI: &str = r#"openapi: 3.1.0
paths:
  "/apps/demo/rooms/{id}/questions/company/answer":
    post:
      operationId: demo.answer_save
  "/apps/demo/rooms/{id}/questions/revenue/answer":
    post:
      operationId: demo.answer_save
  "/apps/demo/rooms/{id}/questions/summary/answer":
    post:
      operationId: demo.answer_save
  "/api/demo/rooms/{id}/answer":
    post:
      operationId: answerSave
"#;

fn graph() -> Value {
    json!({"nodes": [
        {"id": "n.company", "kind": "company", "p": {"legalName": "Demo Co (SYNTHETIC)"}},
        {"id": "n.period", "k": "period", "p": {"periodId": "2026-Q3"}},
        {"id": "n.measurement", "kind": "measurement", "p": {"value": 1250000}},
        {"id": "n.narrative", "kind": "narrative", "p": {}}
    ]})
}

fn fixture(cat: &Value, gbytes: &[u8]) -> Value {
    let g: Value = serde_json::from_slice(gbytes).unwrap();
    let base = json!({"ccv": 3, "room_id": "demo.room.1", "attempt": 1});
    let mut qs = serde_json::Map::new();
    for q in cat["questions"].as_array().unwrap() {
        let id = q["id"].as_str().unwrap();
        let vals = context_values(q, &g);
        let (tok, ctx16, nonce8) = token("demo", id, &vals, &base);
        qs.insert(
            id.into(),
            json!({"token": tok, "ctx16": ctx16, "nonce8": nonce8, "context_in_values": vals}),
        );
    }
    json!({"ccv": 3, "room_id": "demo.room.1", "attempt": 1,
           "graph_sha256": opgrok_circuit_artifact::sha256_hex(gbytes), "questions": qs})
}

fn base() -> Inputs {
    let catalog: Value = serde_json::from_str(CATALOG).unwrap();
    let gbytes = serde_json::to_vec(&graph()).unwrap();
    let tokens = fixture(&catalog, &gbytes);
    let mut files = BTreeSet::new();
    for q in catalog["questions"].as_array().unwrap() {
        files.insert(format!(
            "docs/{}",
            q["response"]["schema"].as_str().unwrap()
        ));
        files.insert(q["tests"]["mode2_fixture"].as_str().unwrap().to_string());
    }
    Inputs {
        catalog,
        graph_schema: json!({"nodeKinds": ["company", "period", "measurement", "narrative"],
                             "edgeVerbs": ["MEASURES", "DESCRIBES"], "forbiddenRelations": ["ESTIMATE"]}),
        openapi: OPENAPI.into(),
        routing: Some(json!({"routes": [
            {"probe_id": "p.01", "question": "demo.q.revenue", "order": ["owner-note"]},
            {"probe_id": "p.02", "slot_id": "slot.company", "order": ["core-memory", "owner-note"]}
        ]})),
        graph_bytes: Some(gbytes),
        tokens: Some(tokens),
        files,
        smoke: Some(
            ["happy", "drift", "contradiction", "gap", "unacknowledged"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        ),
    }
}

fn q(i: &mut Inputs, n: usize) -> &mut Value {
    &mut i.catalog["questions"][n]
}

#[test]
fn conforming_concept_passes() {
    let r = conform(&base());
    assert!(r.pass(), "{:#?}", r.failures);
    assert_eq!(
        (r.questions, r.user_visible, r.deliverable_fields),
        (3, 1, 3)
    );
    assert!(r.warnings.is_empty(), "{:?}", r.warnings);
}

/// Golden tokens computed independently (Python hashlib + json.dumps(sort_keys, separators),
/// identical to room-kernel canonical JSON for these values).
#[test]
fn tokens_match_golden() {
    let r = conform(&base());
    assert_eq!(
        r.tokens["demo.q.company"],
        "demo:demo.q.company:9773a9763c9c2284:61eb9067"
    );
    assert_eq!(
        r.tokens["demo.q.revenue"],
        "demo:demo.q.revenue:5085d30ac3613045:48144443"
    );
    assert_eq!(
        r.tokens["demo.q.summary"],
        "demo:demo.q.summary:f57f7df47832f1f1:7769bac3"
    );
}

#[test]
fn report_is_deterministic_and_order_free() {
    let a = opgrok_circuit_artifact::canonical_json(&conform(&base()).to_json());
    let mut i = base();
    i.catalog["questions"].as_array_mut().unwrap().reverse();
    let b = opgrok_circuit_artifact::canonical_json(&conform(&i).to_json());
    assert_eq!(a, b);
}

#[test]
fn kernel_and_openapi_path_params_are_equal() {
    assert_eq!(
        norm_path("/api/demo/rooms/:id/answer"),
        "/api/demo/rooms/{id}/answer"
    );
    let ops = openapi_ops(OPENAPI);
    assert!(ops.contains(&(
        "POST".into(),
        "/api/demo/rooms/{id}/answer".into(),
        "answerSave".into()
    )));
    assert_eq!(ops.len(), 4);
    let mut i = base();
    q(&mut i, 1)["route"] = json!({"method": "POST", "path": "/api/demo/rooms/:id/answer", "operationId": "answerSave"});
    assert!(conform(&i).pass());
}

fn fails_only(check: &str, mutate: impl FnOnce(&mut Inputs)) {
    let mut i = base();
    mutate(&mut i);
    let r = conform(&i);
    let got = r.failed_checks();
    assert!(got.contains(check), "{check} not caught: {:#?}", r.failures);
    assert_eq!(
        got.len(),
        1,
        "{check} tamper also failed {got:?}: {:#?}",
        r.failures
    );
}

#[test]
fn id_wrong_prefix() {
    // Renaming a leaf also breaks its references, so check the prefix rule fires among them.
    let mut i = base();
    q(&mut i, 2)["id"] = json!("other.q.summary");
    assert!(conform(&i)
        .failures
        .iter()
        .any(|f| f.check == "ID" && f.detail.contains("does not start")));
}

#[test]
fn id_unknown_spawn() {
    let mut i = base();
    q(&mut i, 0)["spawns"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "demo.q.ghost", "when": "never happens"}));
    assert!(conform(&i).failed_checks().contains("ID"));
}

#[test]
fn a1_orphan_question() {
    fails_only("A1", |i| {
        i.catalog["deliverable_fields"]
            .as_array_mut()
            .unwrap()
            .retain(|f| f["field"] != "/narrative/summary")
    });
}

#[test]
fn a1_unknown_question_in_field() {
    let mut i = base();
    i.catalog["deliverable_fields"][0]["from"] = json!(["demo.q.nope"]);
    assert!(conform(&i).failed_checks().contains("A1"));
}

#[test]
fn a2_parent_does_not_spawn() {
    fails_only("A2", |i| {
        q(i, 0)["spawns"]
            .as_array_mut()
            .unwrap()
            .retain(|s| s["id"] != "demo.q.summary")
    });
}

#[test]
fn a2_parentless_non_root() {
    fails_only("A2", |i| q(i, 2)["parent"] = Value::Null);
}

#[test]
fn a3_generated_saved_on_owner_lock() {
    fails_only("A3", |i| {
        q(i, 2)["trust"]["transitions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from": "Draft", "to": "Saved", "on": "owner lock"}))
    });
}

#[test]
fn a3_saved_moves_back() {
    fails_only("A3", |i| {
        q(i, 0)["trust"]["transitions"]
            .as_array_mut()
            .unwrap()
            .push(json!({"from": "Saved", "to": "Draft", "on": "evidence refuted"}))
    });
}

#[test]
fn a4_context_in_edited() {
    fails_only("A4", |i| {
        q(i, 1)["context_in"][0]["properties"] = json!(["legalName", "foundedOn"])
    });
}

#[test]
fn a4_graph_changed_after_fixture() {
    fails_only("A4", |i| {
        let mut g = graph();
        g["nodes"][0]["p"]["legalName"] = json!("Other Co");
        i.graph_bytes = Some(serde_json::to_vec(&g).unwrap());
    });
}

#[test]
fn a4_missing_fixture() {
    fails_only("A4", |i| i.tokens = None);
}

#[test]
fn a4_moved_ccv_changes_tokens() {
    let mut i = base();
    i.tokens.as_mut().unwrap()["ccv"] = json!(4);
    let r = conform(&i);
    assert!(
        r.failures.iter().filter(|f| f.check == "A4").count() >= 3,
        "{:#?}",
        r.failures
    );
}

#[test]
fn a5_owner_only_question_hidden() {
    fails_only("A5", |i| {
        let q1 = q(i, 1);
        q1["user_visible"] = json!(false);
    });
}

#[test]
fn a5_visible_with_non_user_source() {
    fails_only("A5", |i| {
        i.routing.as_mut().unwrap()["routes"][0]["order"] = json!(["core-memory", "owner-note"])
    });
}

#[test]
fn a5_visible_without_routing_link() {
    fails_only("A5", |i| {
        i.routing.as_mut().unwrap()["routes"]
            .as_array_mut()
            .unwrap()
            .remove(0);
    });
}

#[test]
fn r_unknown_operation() {
    fails_only("R", |i| {
        q(i, 0)["route"]["operationId"] = json!("demo.nope")
    });
}

#[test]
fn e_unknown_entity() {
    fails_only("E", |i| q(i, 0)["response"]["entity"] = json!("forecast"));
}

#[test]
fn e_forbidden_relation() {
    fails_only("E", |i| {
        q(i, 1)["response"]["writes"]["relations"] = json!(["ESTIMATE"])
    });
}

#[test]
fn e_write_to_unknown_kind() {
    fails_only("E", |i| {
        q(i, 2)["response"]["writes"]["nodes"] = json!(["n.forecast"])
    });
}

#[test]
fn s_missing_answer_schema() {
    fails_only("S", |i| {
        i.files
            .remove("docs/schemas/answers/demo.q.company.schema.json");
    });
}

#[test]
fn s_unknown_smoke_path() {
    fails_only("S", |i| {
        q(i, 0)["tests"]["smoke"] = json!(["happy", "teleport"])
    });
}
