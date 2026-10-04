//! Typed intake digest: the only way a question/claim enters Mode 1.

use opgrok_circuit_artifact::{canonical_json, sha256_tag};
use opgrok_mode2_runtime::sim::OscParams;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const INTAKE_SPEC: &str = "supergrok-tracn.intake.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimKind {
    /// Look up one row in a pinned dataset and compare a field. Provenance `source`.
    DatasetEquals,
    /// Run `m2.graph.validate` on the ERD itself. Provenance `core`.
    GraphStructure,
    /// Run `m2.sim.oscillator` and test a predicate on its output. Provenance `simulated`.
    SimPrediction,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DatasetEqualsParams {
    /// Column -> required value; exactly one row must match.
    #[serde(rename = "match")]
    pub match_: BTreeMap<String, String>,
    pub field: String,
    pub expected: Value,
    /// Absolute tolerance for numeric comparison (default 0).
    #[serde(default)]
    pub tolerance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphStructureParams {
    /// Constraint ids from `m2.graph.validate` that must hold (default: all).
    #[serde(default)]
    pub require: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredOp {
    Le,
    Ge,
    AbsLe,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimPredictionParams {
    pub osc: OscParams,
    /// JSON pointer into the simulation output, e.g. `/max_abs_error`.
    pub pointer: String,
    pub op: PredOp,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntakeClaim {
    pub claim_id: String,
    pub text: String,
    pub kind: ClaimKind,
    #[serde(default)]
    pub entity_ids: Vec<String>,
    #[serde(default)]
    pub relation_ids: Vec<String>,
    /// Required for `dataset_equals`.
    #[serde(default)]
    pub feed: Option<String>,
    pub params: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntakeDigest {
    pub spec: String,
    pub intake_id: String,
    pub observed_at: String,
    /// ERD graph file, relative to the intake file.
    pub graph: String,
    pub claims: Vec<IntakeClaim>,
}

impl IntakeDigest {
    pub fn parse(raw: &str) -> Result<(IntakeDigest, String), String> {
        let v: Value = serde_json::from_str(raw).map_err(|e| format!("intake json: {e}"))?;
        let digest = sha256_tag(canonical_json(&v).as_bytes());
        let d: IntakeDigest =
            serde_json::from_value(v).map_err(|e| format!("intake schema: {e}"))?;
        d.check()?;
        Ok((d, digest))
    }

    pub fn check(&self) -> Result<(), String> {
        if self.spec != INTAKE_SPEC {
            return Err(format!("intake spec {} != {INTAKE_SPEC}", self.spec));
        }
        if self.claims.is_empty() {
            return Err("intake has no claims".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for c in &self.claims {
            if !seen.insert(&c.claim_id) {
                return Err(format!("duplicate claim_id {}", c.claim_id));
            }
            if c.entity_ids.is_empty() && c.relation_ids.is_empty() {
                return Err(format!("claim {} names no ERD ids", c.claim_id));
            }
            match c.kind {
                ClaimKind::DatasetEquals => {
                    if c.feed.is_none() {
                        return Err(format!(
                            "claim {} (dataset_equals) needs `feed`",
                            c.claim_id
                        ));
                    }
                    serde_json::from_value::<DatasetEqualsParams>(c.params.clone())
                        .map_err(|e| format!("claim {} params: {e}", c.claim_id))?;
                }
                ClaimKind::GraphStructure => {
                    serde_json::from_value::<GraphStructureParams>(c.params.clone())
                        .map_err(|e| format!("claim {} params: {e}", c.claim_id))?;
                }
                ClaimKind::SimPrediction => {
                    serde_json::from_value::<SimPredictionParams>(c.params.clone())
                        .map_err(|e| format!("claim {} params: {e}", c.claim_id))?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_key_order_independent_and_typed() {
        let a = r#"{"spec":"supergrok-tracn.intake.v1","intake_id":"i","observed_at":"t","graph":"g.json",
          "claims":[{"claim_id":"c","text":"x","kind":"graph_structure","entity_ids":["n.a"],"params":{}}]}"#;
        let b = r#"{"intake_id":"i","spec":"supergrok-tracn.intake.v1","graph":"g.json","observed_at":"t",
          "claims":[{"params":{},"kind":"graph_structure","claim_id":"c","text":"x","entity_ids":["n.a"]}]}"#;
        assert_eq!(
            IntakeDigest::parse(a).unwrap().1,
            IntakeDigest::parse(b).unwrap().1
        );
    }

    #[test]
    fn untyped_or_incomplete_intake_is_refused() {
        let unknown = r#"{"spec":"supergrok-tracn.intake.v1","intake_id":"i","observed_at":"t","graph":"g","claims":[],"extra":1}"#;
        assert!(IntakeDigest::parse(unknown).is_err());
        let no_ids = r#"{"spec":"supergrok-tracn.intake.v1","intake_id":"i","observed_at":"t","graph":"g",
          "claims":[{"claim_id":"c","text":"x","kind":"graph_structure","params":{}}]}"#;
        assert!(IntakeDigest::parse(no_ids)
            .unwrap_err()
            .contains("no ERD ids"));
        let no_feed = r#"{"spec":"supergrok-tracn.intake.v1","intake_id":"i","observed_at":"t","graph":"g",
          "claims":[{"claim_id":"c","text":"x","kind":"dataset_equals","entity_ids":["n"],"params":{"match":{},"field":"v","expected":1}}]}"#;
        assert!(IntakeDigest::parse(no_feed)
            .unwrap_err()
            .contains("needs `feed`"));
    }
}
