//! Shared envelope construction for the S0 circuits: every circuit returns a sealed
//! Mode 2 envelope whose closed schemas name every top-level input/output field, and
//! whose constraints are the circuit's rule checks (all `runtime_checked`).

use crate::RunClock;
use opgrok_circuit_artifact::{
    sha256_tag, ConstraintCheck, Envelope, FieldSpec, FieldType as T, Guidance, Mode, ProofStatus,
    SchemaRef, Verdict,
};
use serde_json::Value;

/// One rule check. `items` are the offending ids (empty when it holds).
#[derive(Debug, Clone)]
pub struct Rule {
    pub id: &'static str,
    pub what: &'static str,
    pub items: Vec<String>,
    /// When false the check is informational: it is reported but never fails the verdict.
    pub enforced: bool,
}

impl Rule {
    pub fn new(id: &'static str, what: &'static str) -> Rule {
        Rule {
            id,
            what,
            items: Vec::new(),
            enforced: true,
        }
    }
    pub fn info(id: &'static str, what: &'static str) -> Rule {
        Rule {
            enforced: false,
            ..Rule::new(id, what)
        }
    }
    pub fn fail(&mut self, x: impl Into<String>) {
        self.items.push(x.into());
    }
    pub fn holds(&self) -> bool {
        self.items.is_empty()
    }
}

fn ty(v: &Value) -> T {
    match v {
        Value::String(_) => T::String,
        Value::Bool(_) => T::Bool,
        Value::Number(n) if n.is_i64() || n.is_u64() => T::Integer,
        Value::Number(_) => T::Number,
        Value::Array(_) => T::Array,
        Value::Object(_) => T::Object,
        Value::Null => T::Any,
    }
}

/// A closed schema naming each top-level field of `v` with its JSON type.
pub fn schema_of(id: &str, v: &Value) -> SchemaRef {
    let fields = v
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(k, x)| {
                    if x.is_null() {
                        FieldSpec::opt(k, T::Any, "null in this run")
                    } else {
                        FieldSpec::req(k, ty(x), "")
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    SchemaRef::new(id, 1, fields)
}

pub struct Spec<'a> {
    pub circuit_id: &'a str,
    pub version: &'a str,
    pub read_first: &'a [&'a str],
}

/// Seal an S0 envelope. The output gets `rules` (every check, enforced or not) and
/// `findings` (the failing checks' items) appended, so a reader sees informational
/// findings even on a PASS.
pub fn seal(
    spec: &Spec,
    clock: &RunClock,
    input: Value,
    mut output: Value,
    rules: Vec<Rule>,
    summary: String,
) -> Result<Envelope, String> {
    let rules_json: Vec<Value> = rules
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.id, "what": r.what, "holds": r.holds(),
                "enforced": r.enforced, "items": r.items,
            })
        })
        .collect();
    let findings: Vec<Value> = rules
        .iter()
        .filter(|r| !r.holds())
        .flat_map(|r| {
            r.items
                .iter()
                .map(move |i| serde_json::json!({"rule": r.id, "enforced": r.enforced, "item": i}))
        })
        .collect();
    if let Some(m) = output.as_object_mut() {
        m.insert("rules".into(), Value::Array(rules_json));
        m.insert("findings".into(), Value::Array(findings));
    }
    let mut env = Envelope::new(
        spec.circuit_id,
        spec.version,
        Mode::Mode2Runtime,
        schema_of(&format!("{}.input", spec.circuit_id), &input),
        schema_of(&format!("{}.output", spec.circuit_id), &output),
    );
    env.telemetry.run_id = format!(
        "{}-{}",
        spec.circuit_id,
        &sha256_tag(opgrok_circuit_artifact::canonical_json(&input).as_bytes())[7..19]
    );
    env.telemetry
        .transition("init", "checked", clock.us(), "rules evaluated");
    env.input = input;
    env.output = output;
    env.constraints = rules
        .iter()
        .filter(|r| r.enforced)
        .map(|r| ConstraintCheck {
            constraint_id: r.id.into(),
            holds: r.holds(),
            proof_status: ProofStatus::RuntimeChecked,
            detail: if r.holds() {
                r.what.into()
            } else {
                format!("{}: {} offending", r.what, r.items.len())
            },
        })
        .collect();
    let all = env.constraints.iter().all(|c| c.holds);
    env.verdict = if all { Verdict::Pass } else { Verdict::Fail };
    let failed: Vec<&str> = rules
        .iter()
        .filter(|r| r.enforced && !r.holds())
        .map(|r| r.id)
        .collect();
    env.guidance = Guidance {
        summary: if all {
            summary
        } else {
            format!("{summary} FAILED: {}", failed.join(", "))
        },
        next_actions: if all {
            vec![]
        } else {
            vec!["Fix the app definition or the graph at the listed ids; the baseline is never edited.".into()]
        },
        read_first: spec.read_first.iter().map(|s| s.to_string()).collect(),
    };
    env.telemetry.wall_time_us = clock.us();
    env.telemetry.transition(
        "checked",
        "sealed",
        clock.us(),
        format!("verdict {:?}", env.verdict),
    );
    env.seal().map_err(|e| e.to_string())
}
