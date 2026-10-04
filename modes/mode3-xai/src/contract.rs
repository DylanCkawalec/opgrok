//! Typed Mode 3 contract: a prediction request against an ERD slice, and the strict
//! typed response. Anything the model returns that does not fit is refused.

use crate::config::XaiConfig;
use opgrok_circuit_artifact::SchemaRef;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub const REQUEST_SPEC: &str = "supergrok-tracn.m3-request.v1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextFrame {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PredictionRequest {
    pub spec: String,
    pub request_id: String,
    /// bin-concept folder (under `concepts/`) where this prototype is documented (required).
    pub concept: String,
    /// ERD graph file, relative to the request file.
    pub graph: String,
    #[serde(default)]
    pub entity_ids: Vec<String>,
    #[serde(default)]
    pub relation_ids: Vec<String>,
    pub question: String,
    #[serde(default)]
    pub context_frames: Vec<ContextFrame>,
    /// Shape of `predicted` in the response.
    pub predicted_schema: SchemaRef,
}

/// The typed response the model must return (as JSON in message content).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PredictionResponse {
    pub target_ids: Vec<String>,
    pub predicted: Value,
    pub rationale: String,
    /// Model's own confidence in [0, 1]. A generated number, not a measurement.
    pub confidence: f64,
    /// Suggested Mode 1 claim kind that could certify or refute this prediction.
    #[serde(default)]
    pub testable_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ContractError {
    Request(String),
    NotJson(String),
    Shape(String),
}

impl std::fmt::Display for ContractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContractError::Request(s) => write!(f, "request: {s}"),
            ContractError::NotJson(s) => write!(f, "response is not contract JSON: {s}"),
            ContractError::Shape(s) => write!(f, "response violates contract: {s}"),
        }
    }
}

impl std::error::Error for ContractError {}

fn graph_ids(g: &Value) -> BTreeSet<String> {
    ["nodes", "edges"]
        .iter()
        .flat_map(|k| g[*k].as_array().into_iter().flatten())
        .filter_map(|x| x["id"].as_str().map(String::from))
        .collect()
}

impl PredictionRequest {
    pub fn targets(&self) -> Vec<String> {
        self.entity_ids
            .iter()
            .chain(self.relation_ids.iter())
            .cloned()
            .collect()
    }

    pub fn check(&self, graph: &Value) -> Result<(), ContractError> {
        if self.spec != REQUEST_SPEC {
            return Err(ContractError::Request(format!(
                "spec {} != {REQUEST_SPEC}",
                self.spec
            )));
        }
        if !self.concept.starts_with("bin-concept-")
            || self.concept.contains('/')
            || self.concept.contains("..")
        {
            return Err(ContractError::Request(
                "concept must be one bin-concept-<app> folder name under concepts/".into(),
            ));
        }
        if self.targets().is_empty() {
            return Err(ContractError::Request(
                "a prediction must target at least one ERD id".into(),
            ));
        }
        let ids = graph_ids(graph);
        let missing: Vec<String> = self
            .targets()
            .into_iter()
            .filter(|t| !ids.contains(t))
            .collect();
        if !missing.is_empty() {
            return Err(ContractError::Request(format!(
                "target ids not in graph: {missing:?}"
            )));
        }
        if self.question.trim().is_empty() {
            return Err(ContractError::Request("empty question".into()));
        }
        Ok(())
    }

    /// Only the targeted elements and their direct neighbours go to the model — the
    /// minimal ERD slice, never the whole profile graph.
    pub fn erd_slice(&self, graph: &Value) -> Value {
        let targets: BTreeSet<String> = self.targets().into_iter().collect();
        let edges: Vec<&Value> = graph["edges"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| {
                let id = e["id"].as_str().unwrap_or("");
                targets.contains(id)
                    || targets.contains(e["from"].as_str().unwrap_or(""))
                    || targets.contains(e["to"].as_str().unwrap_or(""))
            })
            .collect();
        let mut node_ids = targets.clone();
        for e in &edges {
            for k in ["from", "to"] {
                if let Some(s) = e[k].as_str() {
                    node_ids.insert(s.to_string());
                }
            }
        }
        let nodes: Vec<Value> = graph["nodes"].as_array().into_iter().flatten()
            .filter(|n| node_ids.contains(n["id"].as_str().unwrap_or("")))
            .map(|n| json!({"id": n["id"], "kind": n.get("kind").or_else(|| n.get("k")), "trust": n["trust"], "p": n["p"]}))
            .collect();
        let edges: Vec<Value> = edges.iter().map(|e| json!({"id": e["id"], "v": e.get("v").or_else(|| e.get("verb")), "from": e["from"], "to": e["to"], "trust": e["trust"]})).collect();
        json!({"app": graph.get("app").or_else(|| graph.get("appId")), "targets": targets, "nodes": nodes, "edges": edges})
    }

    fn response_json_schema(&self) -> Value {
        let mut props = serde_json::Map::new();
        let mut req = Vec::new();
        for f in &self.predicted_schema.fields {
            let ty = match f.ty {
                opgrok_circuit_artifact::FieldType::String => "string",
                opgrok_circuit_artifact::FieldType::Integer => "integer",
                opgrok_circuit_artifact::FieldType::Number => "number",
                opgrok_circuit_artifact::FieldType::Bool => "boolean",
                opgrok_circuit_artifact::FieldType::Array => "array",
                opgrok_circuit_artifact::FieldType::Object
                | opgrok_circuit_artifact::FieldType::Any => "object",
            };
            props.insert(f.name.clone(), json!({"type": ty, "description": f.doc}));
            if f.required {
                req.push(f.name.clone());
            }
        }
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["target_ids", "predicted", "rationale", "confidence"],
            "properties": {
                "target_ids": {"type": "array", "items": {"type": "string", "enum": self.targets()}},
                "predicted": {"type": "object", "additionalProperties": false, "required": req, "properties": props},
                "rationale": {"type": "string"},
                "confidence": {"type": "number", "minimum": 0, "maximum": 1},
                "testable_by": {"type": "string", "enum": ["dataset_equals", "graph_structure", "sim_prediction"]}
            }
        })
    }

    /// Chat Completions body with structured output. Deterministic for a given input.
    pub fn chat_body(&self, graph: &Value, cfg: &XaiConfig) -> Value {
        let system = "You are the supergrok-tracn Mode 3 predictor. You produce a PREDICTED response for the given ERD ids only. \
Your output is labeled `generated` and is never treated as fact. Use only the ERD slice and context frames provided. \
Reply with JSON matching the schema; no prose outside JSON.";
        let user = json!({
            "question": self.question,
            "erd_slice": self.erd_slice(graph),
            "context_frames": self.context_frames,
        });
        json!({
            "model": cfg.model,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user.to_string()}
            ],
            "max_tokens": cfg.max_tokens,
            "temperature": 0,
            "response_format": {"type": "json_schema", "json_schema": {"name": "supergrok_prediction", "strict": true, "schema": self.response_json_schema()}}
        })
    }

    /// Parse and strictly validate a Chat Completions reply.
    pub fn parse_reply(
        &self,
        reply: &Value,
    ) -> Result<(PredictionResponse, String), ContractError> {
        let content = reply
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .ok_or_else(|| ContractError::NotJson("no choices[0].message.content".into()))?;
        let model = reply["model"].as_str().unwrap_or("unknown").to_string();
        let t = content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();
        let r: PredictionResponse =
            serde_json::from_str(t).map_err(|e| ContractError::NotJson(e.to_string()))?;
        if !(0.0..=1.0).contains(&r.confidence) || !r.confidence.is_finite() {
            return Err(ContractError::Shape(format!(
                "confidence {} outside [0,1]",
                r.confidence
            )));
        }
        let allowed: BTreeSet<String> = self.targets().into_iter().collect();
        if r.target_ids.is_empty() || r.target_ids.iter().any(|t| !allowed.contains(t)) {
            return Err(ContractError::Shape(format!(
                "target_ids {:?} must be a non-empty subset of {:?}",
                r.target_ids, allowed
            )));
        }
        self.predicted_schema.validate(&r.predicted).map_err(|v| {
            ContractError::Shape(
                v.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        Ok((r, model))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use opgrok_circuit_artifact::{FieldSpec, FieldType};

    pub fn graph() -> Value {
        json!({"app": "tracn.t", "nodes": [{"id":"n.a","kind":"x","trust":"Saved","p":{}},{"id":"n.b","kind":"gap","trust":"Absence","p":{}},{"id":"n.z","kind":"far","trust":"Saved","p":{}}],
               "edges": [{"id":"e.ab","v":"R","from":"n.a","to":"n.b","trust":"Saved"}]})
    }

    pub fn req() -> PredictionRequest {
        PredictionRequest {
            spec: REQUEST_SPEC.into(),
            request_id: "r1".into(),
            concept: "bin-concept-desk".into(),
            graph: "g.json".into(),
            entity_ids: vec!["n.b".into()],
            relation_ids: vec![],
            question: "What is likely missing?".into(),
            context_frames: vec![],
            predicted_schema: SchemaRef::new(
                "p",
                1,
                vec![FieldSpec::req("items", FieldType::Array, "")],
            ),
        }
    }

    pub fn reply(content: &str) -> Value {
        json!({"model": "m", "choices": [{"message": {"content": content}}]})
    }

    #[test]
    fn request_checks_targets_and_staging() {
        assert!(req().check(&graph()).is_ok());
        let mut r = req();
        r.entity_ids = vec!["n.nope".into()];
        assert!(r.check(&graph()).is_err());
        let mut r = req();
        r.concept = "../escape".into();
        assert!(r.check(&graph()).is_err());
    }

    #[test]
    fn slice_is_minimal() {
        let s = req().erd_slice(&graph());
        let ids: Vec<&str> = s["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["id"].as_str().unwrap())
            .collect();
        assert_eq!(
            ids,
            ["n.a", "n.b"],
            "n.z is not a neighbour and must not be sent"
        );
    }

    #[test]
    fn body_has_structured_output_and_no_key() {
        let cfg = XaiConfig::from_lookup(|_| None).with_api_key("xai-secret");
        let b = req().chat_body(&graph(), &cfg);
        assert_eq!(b["response_format"]["type"], "json_schema");
        assert!(!b.to_string().contains("xai-secret"));
    }

    #[test]
    fn strict_reply_parsing() {
        let r = req();
        let ok = r#"{"target_ids":["n.b"],"predicted":{"items":["x"]},"rationale":"r","confidence":0.4}"#;
        assert!(r.parse_reply(&reply(ok)).is_ok());
        for bad in [
            "plain prose",
            r#"{"target_ids":["n.a"],"predicted":{"items":[]},"rationale":"r","confidence":0.4}"#,
            r#"{"target_ids":["n.b"],"predicted":{"items":[]},"rationale":"r","confidence":1.4}"#,
            r#"{"target_ids":["n.b"],"predicted":{"wrong":1},"rationale":"r","confidence":0.4}"#,
            r#"{"target_ids":["n.b"],"predicted":{"items":[]},"rationale":"r","confidence":0.4,"fact":true}"#,
        ] {
            assert!(r.parse_reply(&reply(bad)).is_err(), "{bad}");
        }
    }
}
