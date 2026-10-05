//! `m2.question.conform`: cross-record conformance of a concept's questions catalog against the
//! question callback contract (`modes/schemas/question-callback.schema.json`, spec v1 or v1.1).
//!
//! JSON Schema checks each question's shape; this circuit checks what a schema cannot express:
//!
//! - **ID** `app` prefix on every question id, unique ids, every reference (root, deliverable
//!   `from`, `parent`, `spawns`) names an existing question.
//! - **A1** every deliverable field names existing questions, and every question fills a field.
//! - **A2** every question is reachable from `root` through `spawns` and `parent` links; a parent
//!   lists the child in its `spawns`; a question with no parent is a root.
//! - **A3** nothing reaches Saved (from Draft or Needs evidence) except on `evidence certified` or
//!   `owner confirmed` (plus `owner lock` for a user question that is not generated); Saved only
//!   moves to Saved, on `supersedes`.
//! - **A4** every callback token recomputes byte for byte from the token fixture and the graph:
//!   `<app>:<qid>:<ctx16>:<nonce8>`, ctx16 = first 16 hex of sha256(canonical JSON of
//!   `{"context_in": values, "ccv": ccv}`), nonce8 = first 8 hex of sha256(`room_id|qid|ccv|attempt`).
//!   Canonical JSON is room-kernel's `canonicalJson` (the Rust port in `opgrok-circuit-artifact`,
//!   cross-checked 53/53 against `hash.ts`), not Python `json.dumps`.
//! - **A5** a user-visible question states a reason and every routing order linked to it is the
//!   owner alone (`["owner-note"]`); a hidden question is not owner-only.
//! - **R** `method path operationId` exists in the concept's `docs/openapi.yaml` (`:id` = `{id}`).
//! - **E** `response.entity`, `response.writes.nodes`, `writes.properties` and `context_in` nodes
//!   are graph.schema.json `nodeKinds`; `writes.relations` are `edgeVerbs`.
//! - **S** `response.schema` (under docs/) and `tests.mode2_fixture` (under the concept) exist;
//!   smoke names are in the concept's smoke registry when one is given.
//!
//! Pure: the checker takes parsed inputs in memory, so it runs the same on any machine.

use opgrok_circuit_artifact::{canonical_json, sha256_hex};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const CIRCUIT_ID: &str = "m2.question.conform";
pub const CIRCUIT_VERSION: &str = "0.1.0";
pub const CHECKS: [&str; 9] = ["ID", "A1", "A2", "A3", "A4", "A5", "R", "E", "S"];

/// Everything the circuit reads, already parsed.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub catalog: Value,
    /// docs/schemas/graph.schema.json
    pub graph_schema: Value,
    /// docs/openapi.yaml as text (only the path / method / operationId lines are read)
    pub openapi: String,
    /// docs/schemas/probe-routing.json, if present
    pub routing: Option<Value>,
    /// inputs/erd.graph.json bytes, if present
    pub graph_bytes: Option<Vec<u8>>,
    /// inputs/fixtures/questions.tokens.json, if present
    pub tokens: Option<Value>,
    /// Files that exist, relative to the concept root (`docs/...`, `inputs/...`)
    pub files: BTreeSet<String>,
    /// Allowed smoke-path names; None = not checked (reported as a warning)
    pub smoke: Option<BTreeSet<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub check: &'static str,
    pub subject: String,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub app: String,
    pub questions: usize,
    pub user_visible: usize,
    pub deliverable_fields: usize,
    pub failures: Vec<Finding>,
    pub warnings: Vec<String>,
    /// qid -> recomputed token (A4), when a fixture and graph exist
    pub tokens: BTreeMap<String, String>,
}

impl Report {
    pub fn pass(&self) -> bool {
        self.failures.is_empty()
    }
    pub fn failed_checks(&self) -> BTreeSet<&'static str> {
        self.failures.iter().map(|f| f.check).collect()
    }
    /// Deterministic JSON summary (sorted keys via canonical JSON when written).
    pub fn to_json(&self) -> Value {
        let mut per = serde_json::Map::new();
        for c in CHECKS {
            let n = self.failures.iter().filter(|f| f.check == c).count();
            per.insert(
                c.into(),
                json!(if n == 0 {
                    "PASS".to_string()
                } else {
                    format!("FAIL {n}")
                }),
            );
        }
        json!({
            "circuit": CIRCUIT_ID,
            "version": CIRCUIT_VERSION,
            "app": self.app,
            "questions": self.questions,
            "user_visible": self.user_visible,
            "deliverable_fields": self.deliverable_fields,
            "checks": per,
            "verdict": if self.pass() { "PASS" } else { "FAIL" },
            "failures": self.failures.iter().map(|f| json!({"check": f.check, "subject": f.subject, "detail": f.detail})).collect::<Vec<_>>(),
            "warnings": self.warnings,
            "tokens": self.tokens,
        })
    }
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn arr(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn sha(text: &str) -> String {
    sha256_hex(text.as_bytes())
}

/// `:id` and `{id}` are the same path parameter.
pub fn norm_path(p: &str) -> String {
    p.split('/')
        .map(|seg| match seg.strip_prefix(':') {
            Some(name) => format!("{{{name}}}"),
            None => seg.to_string(),
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// `(METHOD, normalized path, operationId)` from an OpenAPI YAML written in the harness's
/// fixed layout (two-space path keys, four-space methods, six-space operationId).
pub fn openapi_ops(yaml: &str) -> BTreeSet<(String, String, String)> {
    let mut ops = BTreeSet::new();
    let (mut path, mut method): (Option<String>, Option<String>) = (None, None);
    for line in yaml.lines() {
        if let Some(rest) = line.strip_prefix("  ") {
            if !rest.starts_with(' ') {
                let key = rest.trim_end().trim_end_matches(':').trim_matches('"');
                if key.starts_with('/') && rest.trim_end().ends_with(':') {
                    path = Some(norm_path(key));
                    method = None;
                    continue;
                }
            }
        }
        if let Some(rest) = line.strip_prefix("    ") {
            if !rest.starts_with(' ') {
                let m = rest.trim_end().trim_end_matches(':');
                if ["get", "post", "put", "patch", "delete"].contains(&m)
                    && rest.trim_end().ends_with(':')
                {
                    method = Some(m.to_uppercase());
                    continue;
                }
            }
        }
        if let Some(rest) = line.strip_prefix("      operationId:") {
            if let (Some(p), Some(m)) = (&path, &method) {
                let id = rest.trim().trim_matches('"').to_string();
                if !id.is_empty() {
                    ops.insert((m.clone(), p.clone(), id));
                }
            }
        }
    }
    ops
}

/// Scalar as it appears in the nonce preimage: strings raw, everything else as canonical JSON
/// (so `1` is `1`, like JavaScript template literals and Python `str(int)`).
fn preimage_scalar(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        other => canonical_json(other),
    }
}

/// ctx values for one question: `{"n.kind.prop": [[nodeId, value], ...]}` over every graph node
/// of that kind that carries the property in `p`, sorted by node id.
pub fn context_values(q: &Value, graph: &Value) -> Value {
    let mut vals = serde_json::Map::new();
    for c in arr(&q["context_in"]) {
        let node = s(&c["node"]);
        let kind = node.strip_prefix("n.").unwrap_or(node);
        for prop in arr(&c["properties"]) {
            let prop = s(prop);
            let mut rows: Vec<(String, Value)> = arr(&graph["nodes"])
                .iter()
                .filter(|n| {
                    let k = n.get("kind").or_else(|| n.get("k")).map(s).unwrap_or("");
                    k == kind && n["p"].get(prop).is_some()
                })
                .map(|n| (s(&n["id"]).to_string(), n["p"][prop].clone()))
                .collect();
            rows.sort_by(|a, b| a.0.cmp(&b.0));
            vals.insert(
                format!("{node}.{prop}"),
                Value::Array(rows.into_iter().map(|(id, v)| json!([id, v])).collect()),
            );
        }
    }
    Value::Object(vals)
}

/// The callback token for one question under a fixture (`ccv`, `room_id`, `attempt`).
pub fn token(app: &str, qid: &str, ctx_values: &Value, fx: &Value) -> (String, String, String) {
    let ctx16 = sha(&canonical_json(
        &json!({"context_in": ctx_values, "ccv": fx["ccv"]}),
    ))[..16]
        .to_string();
    let pre = format!(
        "{}|{}|{}|{}",
        preimage_scalar(&fx["room_id"]),
        qid,
        preimage_scalar(&fx["ccv"]),
        preimage_scalar(&fx["attempt"])
    );
    let nonce8 = sha(&pre)[..8].to_string();
    (format!("{app}:{qid}:{ctx16}:{nonce8}"), ctx16, nonce8)
}

/// Routing slots linked to a question: a route naming it (`question` or `qid`), else the slot
/// whose id matches the question slug (`slot.01_company.issuer` ~ `<app>.q.01_company_issuer`).
fn linked_orders(qid: &str, routing: Option<&Value>) -> Vec<Vec<String>> {
    let Some(r) = routing else { return Vec::new() };
    let routes = arr(&r["routes"]);
    let order = |x: &Value| {
        arr(&x["order"])
            .iter()
            .map(|o| s(o).to_string())
            .collect::<Vec<_>>()
    };
    let direct: Vec<_> = routes
        .iter()
        .filter(|x| s(&x["question"]) == qid || s(&x["qid"]) == qid)
        .map(order)
        .collect();
    if !direct.is_empty() {
        return direct;
    }
    let Some((_, slug)) = qid.split_once(".q.") else {
        return Vec::new();
    };
    let fallback = format!("slot.{}", slug.replacen('_', ".", 1));
    let slots: BTreeSet<&str> = routes
        .iter()
        .map(|x| s(&x["slot_id"]))
        .filter(|x| !x.is_empty())
        .collect();
    let slot = slots
        .iter()
        .find(|sl| sl.replace('.', "_").get(5..) == Some(slug))
        .copied()
        .or_else(|| {
            slots
                .contains(fallback.as_str())
                .then_some(fallback.as_str())
        });
    match slot {
        Some(sl) => routes
            .iter()
            .filter(|x| s(&x["slot_id"]) == sl)
            .map(order)
            .collect(),
        None => Vec::new(),
    }
}

pub fn conform(inp: &Inputs) -> Report {
    let cat = &inp.catalog;
    let app = s(&cat["app"]).to_string();
    let mut f: Vec<Finding> = Vec::new();
    let mut warnings = Vec::new();
    let mut push = |check: &'static str, subject: &str, detail: String| {
        f.push(Finding {
            check,
            subject: subject.to_string(),
            detail,
        })
    };

    let qs = arr(&cat["questions"]);
    let mut by_id: BTreeMap<&str, &Value> = BTreeMap::new();
    // ID
    for q in qs {
        let id = s(&q["id"]);
        if !id.starts_with(&format!("{app}.q.")) {
            push("ID", id, format!("id does not start with '{app}.q.'"));
        }
        if by_id.insert(id, q).is_some() {
            push("ID", id, "duplicate question id".into());
        }
    }
    let exists = |x: &str| by_id.contains_key(x);
    for r in arr(&cat["root"]) {
        if !exists(s(r)) {
            push("ID", s(r), "root names an unknown question".into());
        }
    }
    for (id, q) in &by_id {
        if !q["parent"].is_null() && !exists(s(&q["parent"])) {
            push("ID", id, format!("parent {} is unknown", s(&q["parent"])));
        }
        for sp in arr(&q["spawns"]) {
            if !exists(s(&sp["id"])) {
                push(
                    "ID",
                    id,
                    format!("spawns unknown question {}", s(&sp["id"])),
                );
            }
        }
    }

    // A1
    let mut filled = BTreeSet::new();
    for fld in arr(&cat["deliverable_fields"]) {
        let from = arr(&fld["from"]);
        if from.is_empty() {
            push(
                "A1",
                s(&fld["field"]),
                "deliverable field names no question".into(),
            );
        }
        for x in from {
            if !exists(s(x)) {
                push("A1", s(&fld["field"]), format!("unknown question {}", s(x)));
            }
            filled.insert(s(x));
        }
    }
    for id in by_id.keys() {
        if !filled.contains(id) {
            push("A1", id, "orphan: fills no deliverable field".into());
        }
    }

    // A2
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (id, q) in &by_id {
        if let Some(p) = q["parent"].as_str() {
            children.entry(p).or_default().push(id);
        }
    }
    let mut seen = BTreeSet::new();
    let mut todo: Vec<&str> = arr(&cat["root"]).iter().map(s).collect();
    while let Some(x) = todo.pop() {
        let Some(q) = by_id.get(x) else { continue };
        if !seen.insert(x) {
            continue;
        }
        todo.extend(arr(&q["spawns"]).iter().map(|sp| s(&sp["id"])));
        todo.extend(children.get(x).into_iter().flatten().copied());
    }
    let roots: BTreeSet<&str> = arr(&cat["root"]).iter().map(s).collect();
    for (id, q) in &by_id {
        if !seen.contains(id) {
            push("A2", id, "unreachable from root".into());
        }
        match q["parent"].as_str() {
            Some(p) => {
                if let Some(pq) = by_id.get(p) {
                    if !arr(&pq["spawns"]).iter().any(|sp| s(&sp["id"]) == *id) {
                        push("A2", id, format!("parent {p} does not spawn it"));
                    }
                }
                if roots.contains(id) {
                    push("A2", id, "a root has a parent".into());
                }
            }
            None => {
                if !roots.contains(id) {
                    push("A2", id, "no parent and not a root".into());
                }
            }
        }
    }

    // A3
    for (id, q) in &by_id {
        let generated = s(&q["source_class"]) == "generated";
        let user = s(&q["who_answers"]) == "user";
        for t in arr(&q["trust"]["transitions"]) {
            let (from, to, on) = (s(&t["from"]), s(&t["to"]), s(&t["on"]));
            if to == "Saved" && from != "Saved" {
                let ok = match on {
                    "evidence certified" | "owner confirmed" => true,
                    "owner lock" => user && !generated,
                    _ => false,
                };
                if !ok {
                    push("A3", id, format!("{from} -> Saved on '{on}'"));
                }
            }
            if from == "Saved" && (to != "Saved" || on != "supersedes") {
                push(
                    "A3",
                    id,
                    format!("Saved -> {to} on '{on}' (Saved only moves to Saved on 'supersedes')"),
                );
            }
        }
    }

    // A4
    let mut tokens = BTreeMap::new();
    match (&inp.tokens, &inp.graph_bytes) {
        (None, _) => push(
            "A4",
            "inputs/fixtures/questions.tokens.json",
            "no token fixture: axiom 4 is unproven".into(),
        ),
        (_, None) => push(
            "A4",
            "inputs/erd.graph.json",
            "no fixture graph: axiom 4 is unproven".into(),
        ),
        (Some(fx), Some(gb)) => {
            let gsha = sha256_hex(gb);
            if s(&fx["graph_sha256"]) != gsha {
                push(
                    "A4",
                    "inputs/fixtures/questions.tokens.json",
                    format!(
                        "graph_sha256 {} != sha256(inputs/erd.graph.json) {gsha}",
                        s(&fx["graph_sha256"])
                    ),
                );
            }
            match serde_json::from_slice::<Value>(gb) {
                Err(e) => push("A4", "inputs/erd.graph.json", format!("not JSON: {e}")),
                Ok(graph) => {
                    for (id, q) in &by_id {
                        let vals = context_values(q, &graph);
                        let (tok, _, _) = token(&app, id, &vals, fx);
                        let want = &fx["questions"][*id];
                        if want.is_null() {
                            push("A4", id, "no fixture entry".into());
                        } else {
                            if s(&want["token"]) != tok {
                                push("A4", id, format!("token {} does not recompute (room-kernel canonical JSON gives {tok})", s(&want["token"])));
                            }
                            if want["context_in_values"] != vals {
                                push(
                                    "A4",
                                    id,
                                    "context_in_values do not recompute from the graph".into(),
                                );
                            }
                        }
                        if !arr(&q["context_in"]).is_empty()
                            && vals
                                .as_object()
                                .map(|m| m.values().all(|v| arr(v).is_empty()))
                                .unwrap_or(true)
                        {
                            push(
                                "A4",
                                id,
                                "context_in reads nothing in the fixture graph".into(),
                            );
                        }
                        tokens.insert(id.to_string(), tok);
                    }
                    let mut uniq = BTreeSet::new();
                    for (id, t) in &tokens {
                        if !uniq.insert(t.clone()) {
                            push("A4", id, "token collides with another question's".into());
                        }
                    }
                }
            }
        }
    }

    // A5
    if inp.routing.is_none() {
        warnings.push("A5: no docs/schemas/probe-routing.json; user-visible questions cannot be proven owner-only".into());
    }
    for (id, q) in &by_id {
        let vis = q["user_visible"].as_bool().unwrap_or(false);
        let orders = linked_orders(id, inp.routing.as_ref());
        let owner_only =
            !orders.is_empty() && orders.iter().all(|o| o.as_slice() == ["owner-note"]);
        if vis {
            if s(&q["user_visible_reason"]).trim().is_empty() {
                push(
                    "A5",
                    id,
                    "user_visible without a user_visible_reason".into(),
                );
            }
            if s(&q["who_answers"]) != "user" {
                push("A5", id, "user_visible but who_answers is not user".into());
            }
            if orders.is_empty() {
                push("A5", id, "user_visible but no routing entry links this question (name it with a route's \"question\" or a matching slot_id)".into());
            } else if !owner_only {
                push(
                    "A5",
                    id,
                    "user_visible but the routing has a non-user source".into(),
                );
            }
        } else if owner_only {
            push("A5", id, "only the owner can answer, yet hidden".into());
        }
    }

    // R
    let ops = openapi_ops(&inp.openapi);
    for (id, q) in &by_id {
        let r = &q["route"];
        let key = (
            s(&r["method"]).to_string(),
            norm_path(s(&r["path"])),
            s(&r["operationId"]).to_string(),
        );
        if !ops.contains(&key) {
            push(
                "R",
                id,
                format!(
                    "{} {} {} not in docs/openapi.yaml",
                    key.0,
                    s(&r["path"]),
                    key.2
                ),
            );
        }
    }

    // E
    let kinds: BTreeSet<&str> = match &inp.graph_schema["nodeKinds"] {
        Value::Array(a) => a.iter().map(s).collect(),
        Value::Object(o) => o.keys().map(String::as_str).collect(),
        _ => BTreeSet::new(),
    };
    let verbs: BTreeSet<&str> = arr(&inp.graph_schema["edgeVerbs"]).iter().map(s).collect();
    let forbidden: BTreeSet<&str> = arr(&inp.graph_schema["forbiddenRelations"])
        .iter()
        .map(s)
        .collect();
    let kind_of = |n: &str| {
        n.strip_prefix("n.")
            .unwrap_or(n)
            .split('.')
            .next()
            .unwrap_or("")
            .to_string()
    };
    for (id, q) in &by_id {
        let resp = &q["response"];
        if !kinds.contains(s(&resp["entity"])) {
            push(
                "E",
                id,
                format!("entity {} is not a nodeKind", s(&resp["entity"])),
            );
        }
        for n in arr(&resp["writes"]["nodes"])
            .iter()
            .chain(arr(&resp["writes"]["properties"]))
        {
            if !kinds.contains(kind_of(s(n)).as_str()) {
                push(
                    "E",
                    id,
                    format!("writes {} but {} is not a nodeKind", s(n), kind_of(s(n))),
                );
            }
        }
        for c in arr(&q["context_in"]) {
            if !kinds.contains(kind_of(s(&c["node"])).as_str()) {
                push(
                    "E",
                    id,
                    format!("context_in reads {}, not a nodeKind", s(&c["node"])),
                );
            }
        }
        for rel in arr(&resp["writes"]["relations"]) {
            if forbidden.contains(s(rel)) {
                push("E", id, format!("writes forbidden relation {}", s(rel)));
            } else if !verbs.is_empty() && !verbs.contains(s(rel)) {
                push(
                    "E",
                    id,
                    format!("writes relation {}, not an edgeVerb", s(rel)),
                );
            }
        }
    }

    // S
    if inp.smoke.is_none() {
        warnings.push("S: no smoke registry; smoke names not checked".into());
    }
    for (id, q) in &by_id {
        let schema = format!("docs/{}", s(&q["response"]["schema"]));
        if !inp.files.contains(&schema) {
            push("S", id, format!("{schema} missing"));
        }
        let fx = s(&q["tests"]["mode2_fixture"]);
        if !inp.files.contains(fx) {
            push("S", id, format!("fixture {fx} missing"));
        }
        if let Some(sm) = &inp.smoke {
            for name in arr(&q["tests"]["smoke"]) {
                if !sm.contains(s(name)) {
                    push("S", id, format!("smoke '{}' is not a smoke path", s(name)));
                }
            }
        }
    }

    let user_visible = by_id
        .values()
        .filter(|q| q["user_visible"].as_bool() == Some(true))
        .count();
    Report {
        app,
        questions: by_id.len(),
        user_visible,
        deliverable_fields: arr(&cat["deliverable_fields"]).len(),
        failures: f,
        warnings,
        tokens,
    }
}

/// Load a concept folder (read-only). Smoke registry: `smoke` overrides, else
/// `inputs/fixtures/smoke.paths.json` (a JSON array of names) when it exists.
pub fn load(concept: &Path, smoke: Option<BTreeSet<String>>) -> Result<Inputs, String> {
    let read = |rel: &str| std::fs::read(concept.join(rel));
    let json_of = |rel: &str| -> Result<Option<Value>, String> {
        match read(rel) {
            Ok(b) => serde_json::from_slice(&b)
                .map(Some)
                .map_err(|e| format!("{rel}: {e}")),
            Err(_) => Ok(None),
        }
    };
    let catalog = json_of("docs/schemas/questions.catalog.json")?
        .ok_or("docs/schemas/questions.catalog.json missing")?;
    let graph_schema = json_of("docs/schemas/graph.schema.json")?.unwrap_or(Value::Null);
    let openapi = std::fs::read_to_string(concept.join("docs/openapi.yaml")).unwrap_or_default();
    let routing = json_of("docs/schemas/probe-routing.json")?;
    let graph_bytes = read("inputs/erd.graph.json").ok();
    let tokens = json_of("inputs/fixtures/questions.tokens.json")?;
    let smoke = match smoke {
        Some(s) => Some(s),
        None => json_of("inputs/fixtures/smoke.paths.json")?
            .map(|v| arr(&v).iter().map(|x| s(x).to_string()).collect()),
    };
    let mut files = BTreeSet::new();
    for q in arr(&catalog["questions"]) {
        for rel in [
            format!("docs/{}", s(&q["response"]["schema"])),
            s(&q["tests"]["mode2_fixture"]).to_string(),
        ] {
            if !rel.is_empty() && concept.join(&rel).is_file() {
                files.insert(rel);
            }
        }
    }
    Ok(Inputs {
        catalog,
        graph_schema,
        openapi,
        routing,
        graph_bytes,
        tokens,
        files,
        smoke,
    })
}
