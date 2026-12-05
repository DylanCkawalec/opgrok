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
    /// An S0 Mode 2 circuit run on local inputs gives the expected verdict. Provenance `core`.
    RuleHolds,
    /// A sealed pack verifies (`m2.pack.verify`) and its tamper copy fails closed.
    PackVerifies,
    /// The intake's ERD graph conforms to an app definition (`m2.grammar.conform`).
    GrammarConforms,
    /// A JSON-pointer value in a pinned feed record equals the expected value. Type only:
    /// verification needs `m1.feed.http` (S1), so it is certified `inconclusive` today.
    FeedRecordEquals,
}

/// `rule_holds`: run `circuit` (an S0 id, e.g. `m2.numerals.scan`) on local files. Paths
/// are relative to the feed manifest's folder (the concept's `inputs/`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleHoldsParams {
    pub circuit: String,
    /// App `docs/` folder holding the app definition.
    pub docs: String,
    pub app: String,
    /// Graph to run on (default: the intake's ERD graph).
    #[serde(default)]
    pub graph: Option<String>,
    #[serde(default)]
    pub letter: Option<String>,
    #[serde(default)]
    pub sources: Option<String>,
    #[serde(default)]
    pub overlay: Option<String>,
    /// `PASS` or `FAIL`: the verdict the rule must give on this fixture.
    pub expect: String,
    /// With `expect: PASS`, constraints that must hold; with `FAIL`, exactly the failing
    /// constraints. Empty = only the verdict is compared.
    #[serde(default)]
    pub constraints: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TamperRef {
    pub member: String,
    pub path: String,
}

/// `pack_verifies`: a pack certificate (relative to the manifest folder) verifies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackVerifiesParams {
    pub certificate: String,
    pub app: String,
    #[serde(default)]
    pub tamper: Option<TamperRef>,
    /// Legacy certificates to read and report (they never change the verdict).
    #[serde(default)]
    pub legacy: Vec<String>,
}

/// `grammar_conforms`: the intake graph conforms to the app definition in `docs`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrammarConformsParams {
    pub docs: String,
    pub app: String,
    #[serde(default)]
    pub overlay: Option<String>,
    /// Constraints that must hold (default: every C-GR constraint).
    #[serde(default)]
    pub require: Vec<String>,
}

/// `feed_record_equals` (type only; see [`ClaimKind::FeedRecordEquals`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedRecordEqualsParams {
    /// RFC 6901 pointer into the pinned feed record.
    pub pointer: String,
    pub expected: Value,
    #[serde(default)]
    pub tolerance: f64,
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
                ClaimKind::RuleHolds => {
                    let p = serde_json::from_value::<RuleHoldsParams>(c.params.clone())
                        .map_err(|e| format!("claim {} params: {e}", c.claim_id))?;
                    if p.expect != "PASS" && p.expect != "FAIL" {
                        return Err(format!("claim {}: expect must be PASS or FAIL", c.claim_id));
                    }
                    let known = opgrok_mode2_runtime::s0::suite::CIRCUITS;
                    if !known.contains(&p.circuit.as_str()) {
                        return Err(format!(
                            "claim {}: circuit `{}` is not an S0 circuit ({})",
                            c.claim_id,
                            p.circuit,
                            known.join(", ")
                        ));
                    }
                }
                ClaimKind::PackVerifies => {
                    serde_json::from_value::<PackVerifiesParams>(c.params.clone())
                        .map_err(|e| format!("claim {} params: {e}", c.claim_id))?;
                }
                ClaimKind::GrammarConforms => {
                    serde_json::from_value::<GrammarConformsParams>(c.params.clone())
                        .map_err(|e| format!("claim {} params: {e}", c.claim_id))?;
                }
                ClaimKind::FeedRecordEquals => {
                    if c.feed.is_none() {
                        return Err(format!(
                            "claim {} (feed_record_equals) needs `feed`",
                            c.claim_id
                        ));
                    }
                    serde_json::from_value::<FeedRecordEqualsParams>(c.params.clone())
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
