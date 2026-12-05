//! Certificates of truth and generated predictions.
//!
//! *The binary is the fact.* A [`Certificate`] is the only artifact that may mark an
//! ERD node or relation as backed. It is produced by a Mode 1 binary that took a typed
//! intake digest, verified it against a pinned feed/dataset (optionally calling Mode 2
//! compute), and recorded exactly which binary ran, how, and on what bytes.
//!
//! A [`Prediction`] is Mode 3 output: always `provenance = generated`, always
//! `status = uncertified`, always pointed at specific ERD ids. It never becomes a fact;
//! a later Mode 1 certificate covering the same ids is what backs the element.
//!
//! Hash idiom follows the APPENDIX room packs (read-only reference): `certificate_sha256` is sha256 over the
//! canonical JSON of the certificate body *without* that field.

use crate::{canonical_json, sha256_hex, sha256_tag, Mode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

pub const CERTIFICATE_SPEC: &str = "supergrok-tracn.certificate.v1";
pub const PREDICTION_SPEC: &str = "supergrok-tracn.prediction.v1";

/// Where the truth of a statement comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Provenance {
    /// A system invariant checked by deterministic compute over the artifact itself.
    Core,
    /// Checked against a pinned, hashed feed or dataset.
    Source,
    /// Checked against a deterministic Mode 2 simulation.
    Simulated,
    /// Produced by Mode 3 generation. Never a fact; never certified.
    Generated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CertVerdict {
    Certified,
    Refuted,
    Inconclusive,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClaimRef {
    pub claim_id: String,
    /// The claim as a sentence, or the question being answered.
    pub text: String,
    /// Verification method kind (e.g. `dataset_equals`, `graph_structure`, `sim_prediction`).
    pub kind: String,
}

/// The ERD (entity-relation graph) slice a certificate or prediction covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErdRef {
    /// App graph id (e.g. `tracn.desk`).
    pub graph: String,
    /// Path or label of the graph file read.
    pub graph_source: String,
    pub graph_sha256: String,
    #[serde(default)]
    pub entity_ids: Vec<String>,
    #[serde(default)]
    pub relation_ids: Vec<String>,
}

impl ErdRef {
    pub fn all_ids(&self) -> impl Iterator<Item = &String> {
        self.entity_ids.iter().chain(self.relation_ids.iter())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntakeRef {
    pub intake_id: String,
    pub schema: String,
    /// `sha256:` of the canonical JSON of the whole intake digest.
    pub digest_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRef {
    /// `dataset` | `feed` | `system` | `simulation`
    pub kind: String,
    pub id: String,
    pub uri: String,
    pub version: String,
    pub sha256: String,
}

/// Exactly which binary produced an artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BinaryInfo {
    pub name: String,
    pub version: String,
    pub mode: Mode,
    /// `git rev-parse HEAD` at build time, `-dirty` suffix when the tree had changes.
    pub git_commit: String,
    /// `sha256:` of the executable file that ran (empty if it could not be read).
    pub content_hash: String,
}

impl BinaryInfo {
    /// Describe the currently running executable.
    pub fn current(name: &str, version: &str, mode: Mode, git_commit: &str) -> Self {
        let content_hash = std::env::current_exe()
            .ok()
            .and_then(|p| std::fs::read(p).ok())
            .map(|b| sha256_tag(&b))
            .unwrap_or_default();
        BinaryInfo {
            name: name.into(),
            version: version.into(),
            mode,
            git_commit: git_commit.into(),
            content_hash,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MethodStep {
    pub seq: u32,
    pub op: String,
    pub detail: String,
    pub ok: bool,
}

/// A Mode 2 circuit invoked during verification, pinned by its envelope hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mode2Call {
    pub circuit_id: String,
    pub circuit_version: String,
    pub envelope_hash: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Method {
    pub id: String,
    pub steps: Vec<MethodStep>,
    #[serde(default)]
    pub mode2_calls: Vec<Mode2Call>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timestamps {
    /// RFC 3339 UTC.
    pub issued_at: String,
    pub intake_observed_at: String,
    #[serde(default)]
    pub source_as_of: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Certificate {
    pub spec: String,
    pub certificate_id: String,
    pub claim: ClaimRef,
    pub erd: ErdRef,
    pub intake: IntakeRef,
    pub source: SourceRef,
    pub binary: BinaryInfo,
    pub method: Method,
    pub result: Value,
    pub verdict: CertVerdict,
    pub provenance: Provenance,
    pub timestamps: Timestamps,
    /// `sha256:` over the canonical JSON of every other field.
    #[serde(default)]
    pub certificate_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CertError {
    BadSpec(String),
    GeneratedCannotCertify,
    NoErdIds,
    WrongMode(Mode),
    IdMismatch { expected: String, actual: String },
    HashMismatch { expected: String, actual: String },
}

impl fmt::Display for CertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CertError::BadSpec(s) => write!(f, "unknown spec {s}"),
            CertError::GeneratedCannotCertify => {
                f.write_str("provenance=generated can never be certified")
            }
            CertError::NoErdIds => f.write_str("a certificate must cover at least one ERD id"),
            CertError::WrongMode(m) => {
                write!(f, "certificates are issued by mode1 binaries, not {m}")
            }
            CertError::IdMismatch { expected, actual } => {
                write!(f, "certificate_id {actual} != derived {expected}")
            }
            CertError::HashMismatch { expected, actual } => write!(
                f,
                "certificate_sha256 recorded {expected}, recomputed {actual}"
            ),
        }
    }
}

impl std::error::Error for CertError {}

/// Stable identity of a verification: same claim, same intake, same source bytes, same
/// binary version and method give the same id. Timestamps are not part of the id.
pub fn derive_certificate_id(
    claim_id: &str,
    intake_digest: &str,
    source_sha256: &str,
    binary_name: &str,
    binary_version: &str,
    method_id: &str,
) -> String {
    let basis = format!(
        "{claim_id}\n{intake_digest}\n{source_sha256}\n{binary_name}@{binary_version}\n{method_id}"
    );
    format!("cert-{}", &sha256_hex(basis.as_bytes())[..16])
}

impl Certificate {
    fn body_hash(&self) -> String {
        let mut v = serde_json::to_value(self).expect("certificate serializes");
        v.as_object_mut()
            .expect("object")
            .remove("certificate_sha256");
        sha256_tag(canonical_json(&v).as_bytes())
    }

    fn derived_id(&self) -> String {
        derive_certificate_id(
            &self.claim.claim_id,
            &self.intake.digest_sha256,
            &self.source.sha256,
            &self.binary.name,
            &self.binary.version,
            &self.method.id,
        )
    }

    fn check_rules(&self) -> Result<(), CertError> {
        if self.spec != CERTIFICATE_SPEC {
            return Err(CertError::BadSpec(self.spec.clone()));
        }
        if self.provenance == Provenance::Generated && self.verdict == CertVerdict::Certified {
            return Err(CertError::GeneratedCannotCertify);
        }
        if self.erd.entity_ids.is_empty() && self.erd.relation_ids.is_empty() {
            return Err(CertError::NoErdIds);
        }
        if self.binary.mode != Mode::Mode1Feed {
            return Err(CertError::WrongMode(self.binary.mode));
        }
        Ok(())
    }

    /// Check rules, set `certificate_id` (derived) and `certificate_sha256`.
    pub fn seal(mut self) -> Result<Self, CertError> {
        self.check_rules()?;
        self.certificate_id = self.derived_id();
        self.certificate_sha256 = self.body_hash();
        Ok(self)
    }

    pub fn verify(&self) -> Result<(), CertError> {
        self.check_rules()?;
        let id = self.derived_id();
        if id != self.certificate_id {
            return Err(CertError::IdMismatch {
                expected: id,
                actual: self.certificate_id.clone(),
            });
        }
        let h = self.body_hash();
        if h != self.certificate_sha256 {
            return Err(CertError::HashMismatch {
                expected: self.certificate_sha256.clone(),
                actual: h,
            });
        }
        Ok(())
    }

    pub fn covers(&self, erd_id: &str) -> bool {
        self.erd.all_ids().any(|i| i == erd_id)
    }
}

/// Mode 3 output. Always generated, always uncertified.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prediction {
    pub spec: String,
    pub prediction_id: String,
    pub question: String,
    pub erd: ErdRef,
    /// The predicted response, as typed by the Mode 3 contract.
    pub predicted: Value,
    /// Always `generated`.
    pub provenance: Provenance,
    /// Always `uncertified`. Backing comes only from a Mode 1 certificate.
    pub status: String,
    pub binary: BinaryInfo,
    /// Model id, or `replay-fixture` when no xAI call was made.
    pub model: String,
    pub request_sha256: String,
    pub response_sha256: String,
    /// True when the response came from a replay file instead of a live xAI call.
    pub replay: bool,
    /// bin-concept folder (under `concepts/`) whose Mode 3 prototype asked the question.
    pub concept: String,
    pub created_at: String,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(default)]
    pub prediction_sha256: String,
}

impl Prediction {
    fn body_hash(&self) -> String {
        let mut v = serde_json::to_value(self).expect("prediction serializes");
        v.as_object_mut()
            .expect("object")
            .remove("prediction_sha256");
        sha256_tag(canonical_json(&v).as_bytes())
    }

    pub fn check_rules(&self) -> Result<(), String> {
        if self.spec != PREDICTION_SPEC {
            return Err(format!("unknown spec {}", self.spec));
        }
        if self.provenance != Provenance::Generated {
            return Err("a prediction is always provenance=generated".into());
        }
        if self.status != "uncertified" {
            return Err("a prediction is always status=uncertified".into());
        }
        if self.binary.mode != Mode::Mode3Xai {
            return Err("predictions are produced by mode3 binaries only".into());
        }
        if self.erd.entity_ids.is_empty() && self.erd.relation_ids.is_empty() {
            return Err("a prediction must reference the ERD ids it predicts for".into());
        }
        if !self.concept.starts_with("bin-concept-")
            || self.concept.contains('/')
            || self.concept.contains("..")
        {
            return Err("a prediction must name its bin-concept folder (bin-concept-<app>)".into());
        }
        Ok(())
    }

    pub fn seal(mut self) -> Result<Self, String> {
        self.check_rules()?;
        if self.prediction_id.is_empty() {
            // Id from the body without id/hash, then the hash covers the id too.
            let basis = self.body_hash();
            self.prediction_id = format!("pred-{}", &basis[7..23]);
        }
        self.prediction_sha256 = self.body_hash();
        Ok(self)
    }

    pub fn verify(&self) -> Result<(), String> {
        self.check_rules()?;
        let h = self.body_hash();
        if h != self.prediction_sha256 {
            return Err(format!(
                "prediction_sha256 recorded {}, recomputed {h}",
                self.prediction_sha256
            ));
        }
        Ok(())
    }
}

/// RFC 3339 UTC timestamp for a unix time (seconds), without a date crate.
pub fn rfc3339_utc(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let rem = unix_secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

pub fn now_rfc3339() -> String {
    rfc3339_utc(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn sample(verdict: CertVerdict, provenance: Provenance) -> Certificate {
        Certificate {
            spec: CERTIFICATE_SPEC.into(),
            certificate_id: String::new(),
            claim: ClaimRef {
                claim_id: "c1".into(),
                text: "x = 1".into(),
                kind: "dataset_equals".into(),
            },
            erd: ErdRef {
                graph: "tracn.t".into(),
                graph_source: "g.json".into(),
                graph_sha256: "sha256:00".into(),
                entity_ids: vec!["n.a".into()],
                relation_ids: vec![],
            },
            intake: IntakeRef {
                intake_id: "i1".into(),
                schema: "s".into(),
                digest_sha256: "sha256:11".into(),
            },
            source: SourceRef {
                kind: "dataset".into(),
                id: "d".into(),
                uri: "d.csv".into(),
                version: "1".into(),
                sha256: "sha256:22".into(),
            },
            binary: BinaryInfo {
                name: "opgrok-m1".into(),
                version: "0.1.0".into(),
                mode: Mode::Mode1Feed,
                git_commit: "abc".into(),
                content_hash: "sha256:33".into(),
            },
            method: Method {
                id: "dataset_equals.v1".into(),
                steps: vec![],
                mode2_calls: vec![],
            },
            result: json!({"observed": 1}),
            verdict,
            provenance,
            timestamps: Timestamps {
                issued_at: "2026-10-04T03:30:00Z".into(),
                intake_observed_at: "2026-10-04T03:00:00Z".into(),
                source_as_of: "".into(),
            },
            certificate_sha256: String::new(),
        }
    }

    #[test]
    fn seal_verify_and_tamper() {
        let c = sample(CertVerdict::Certified, Provenance::Source)
            .seal()
            .unwrap();
        assert!(c.certificate_id.starts_with("cert-"));
        c.verify().unwrap();
        let mut t = c.clone();
        t.result = json!({"observed": 2});
        assert!(matches!(t.verify(), Err(CertError::HashMismatch { .. })));
        let mut t2 = c.clone();
        t2.claim.claim_id = "c2".into();
        assert!(matches!(t2.verify(), Err(CertError::IdMismatch { .. })));
    }

    #[test]
    fn id_is_stable_across_timestamps() {
        let a = sample(CertVerdict::Certified, Provenance::Source)
            .seal()
            .unwrap();
        let mut b = sample(CertVerdict::Certified, Provenance::Source);
        b.timestamps.issued_at = "2030-01-01T00:00:00Z".into();
        let b = b.seal().unwrap();
        assert_eq!(a.certificate_id, b.certificate_id);
        assert_ne!(a.certificate_sha256, b.certificate_sha256);
    }

    #[test]
    fn generated_never_certifies_and_mode_is_mode1() {
        assert_eq!(
            sample(CertVerdict::Certified, Provenance::Generated)
                .seal()
                .unwrap_err(),
            CertError::GeneratedCannotCertify
        );
        let mut c = sample(CertVerdict::Certified, Provenance::Source);
        c.binary.mode = Mode::Mode3Xai;
        assert!(matches!(c.seal(), Err(CertError::WrongMode(_))));
    }

    #[test]
    fn rfc3339_known_values() {
        assert_eq!(rfc3339_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(rfc3339_utc(1_791_084_127), "2026-10-04T03:22:07Z");
    }
}
