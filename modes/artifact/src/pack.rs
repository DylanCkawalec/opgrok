//! Concept pack certificate: the same idiom as an APPENDIX room `out/CERTIFICATE.json`
//! (members hashed, record hashes over canonical nodes / edges / lineup, a self hash over
//! the body without that field), plus the ids and hashes of the Mode 1 claim
//! certificates the pack relies on.

use crate::cert::BinaryInfo;
use crate::{canonical_json, sha256_tag};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const PACK_KIND: &str = "supergrok-tracn.pack-certificate.v1";
/// Members of a concept pack, relative to its `out/` folder. The room packs use
/// `graph.json`, `letter.pdf`, `sources/source.json` (+ `graph-rag.json` since P3).
pub const PACK_MEMBERS: [&str; 4] = [
    "graph.json",
    "graph-rag.json",
    "letter.pdf",
    "sources/source.json",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaimRef {
    pub id: String,
    pub certificate_sha256: String,
    pub verdict: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackCertificate {
    pub kind: String,
    pub app_id: String,
    pub concept_id: String,
    pub packed_at: String,
    pub binary: BinaryInfo,
    pub members: BTreeMap<String, String>,
    pub records: BTreeMap<String, String>,
    pub claim_certificates: Vec<ClaimRef>,
    /// Elements whose only coverage is generated but that the pack marks as fact. Must be 0.
    pub generated_saved_writes: u32,
    pub parent_certificate_sha256: Option<String>,
    #[serde(default)]
    pub certificate_sha256: String,
}

fn body_hash(c: &PackCertificate) -> String {
    let mut v = serde_json::to_value(c).expect("pack certificate serializes");
    v.as_object_mut()
        .expect("object")
        .remove("certificateSha256");
    sha256_tag(canonical_json(&v).as_bytes())
}

/// Record hashes over the canonical `nodes`, `edges`, `lineup` of a pack graph.
pub fn record_hashes(graph: &Value) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for k in ["nodes", "edges", "lineup"] {
        m.insert(
            k.to_string(),
            sha256_tag(canonical_json(&graph[k]).as_bytes()),
        );
    }
    m
}

/// Count elements marked `fact: true` whose status is not certified/simulated.
pub fn generated_saved_writes(graph: &Value) -> u32 {
    let mut n = 0;
    for k in ["nodes", "edges"] {
        for e in graph[k].as_array().into_iter().flatten() {
            let fact = e["fact"].as_bool().unwrap_or(false);
            let st = e["status"].as_str().unwrap_or("none");
            if fact && !(st == "certified" || st == "simulated") {
                n += 1;
            }
        }
    }
    n
}

fn member_path(out_dir: &Path, member: &str, overrides: &BTreeMap<String, PathBuf>) -> PathBuf {
    overrides
        .get(member)
        .cloned()
        .unwrap_or_else(|| out_dir.join(member))
}

impl PackCertificate {
    /// Seal over the members currently in `out_dir`.
    pub fn seal(
        out_dir: &Path,
        app_id: &str,
        concept_id: &str,
        packed_at: &str,
        binary: BinaryInfo,
        claims: Vec<ClaimRef>,
    ) -> Result<Self, String> {
        let mut members = BTreeMap::new();
        for m in PACK_MEMBERS {
            let b = std::fs::read(out_dir.join(m)).map_err(|e| format!("pack member {m}: {e}"))?;
            members.insert(m.to_string(), sha256_tag(&b));
        }
        let graph: Value = serde_json::from_slice(
            &std::fs::read(out_dir.join("graph.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let gsw = generated_saved_writes(&graph);
        if gsw != 0 {
            return Err(format!(
                "{gsw} generated-only element(s) marked as fact; refusing to seal"
            ));
        }
        let mut c = PackCertificate {
            kind: PACK_KIND.into(),
            app_id: app_id.into(),
            concept_id: concept_id.into(),
            packed_at: packed_at.into(),
            binary,
            members,
            records: record_hashes(&graph),
            claim_certificates: claims,
            generated_saved_writes: 0,
            parent_certificate_sha256: None,
            certificate_sha256: String::new(),
        };
        c.certificate_sha256 = body_hash(&c);
        Ok(c)
    }

    /// Recompute everything. `overrides` substitutes a member file (used to prove that a
    /// tampered member fails closed).
    pub fn verify_with(
        &self,
        out_dir: &Path,
        overrides: &BTreeMap<String, PathBuf>,
    ) -> Result<(), Vec<String>> {
        let mut errs = Vec::new();
        if self.kind != PACK_KIND {
            errs.push(format!("unknown kind {}", self.kind));
        }
        if body_hash(self) != self.certificate_sha256 {
            errs.push("certificateSha256 does not match the body".into());
        }
        for m in PACK_MEMBERS {
            match std::fs::read(member_path(out_dir, m, overrides)) {
                Ok(b) => {
                    let h = sha256_tag(&b);
                    if self.members.get(m) != Some(&h) {
                        errs.push(format!(
                            "member {m} hash moved: recorded {:?}, now {h}",
                            self.members.get(m)
                        ));
                    }
                }
                Err(e) => errs.push(format!("member {m}: {e}")),
            }
        }
        match std::fs::read(member_path(out_dir, "graph.json", overrides))
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        {
            Some(g) => {
                if record_hashes(&g) != self.records {
                    errs.push(
                        "record hashes (nodes / edges / lineup) do not match graph.json".into(),
                    );
                }
                let gsw = generated_saved_writes(&g);
                if gsw != 0 || self.generated_saved_writes != 0 {
                    errs.push(format!("generatedSavedWrites must be 0 (graph has {gsw})"));
                }
            }
            None => errs.push("graph.json is not readable JSON".into()),
        }
        if errs.is_empty() {
            Ok(())
        } else {
            Err(errs)
        }
    }

    pub fn verify(&self, out_dir: &Path) -> Result<(), Vec<String>> {
        self.verify_with(out_dir, &BTreeMap::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mode;
    use serde_json::json;

    #[test]
    fn seal_verify_and_tamper_fails_closed() {
        let d = std::env::temp_dir().join(format!("sg-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sources")).unwrap();
        std::fs::create_dir_all(d.join("tamper")).unwrap();
        let g = json!({"nodes": [{"id": "n.a", "status": "certified", "fact": true}, {"id": "n.b", "status": "generated", "fact": false}], "edges": [], "lineup": {"spine": []}});
        std::fs::write(d.join("graph.json"), serde_json::to_vec(&g).unwrap()).unwrap();
        std::fs::write(d.join("graph-rag.json"), b"{}").unwrap();
        std::fs::write(d.join("letter.pdf"), b"%PDF-1.4").unwrap();
        std::fs::write(d.join("sources/source.json"), b"{}").unwrap();
        let bin = BinaryInfo {
            name: "bin-concept-x".into(),
            version: "0.1.0".into(),
            mode: Mode::Mode1Feed,
            git_commit: "c".into(),
            content_hash: "sha256:00".into(),
        };
        let c = PackCertificate::seal(
            &d,
            "tracn.x",
            "bin-concept-x",
            "2026-10-03T00:00:00Z",
            bin.clone(),
            vec![],
        )
        .unwrap();
        assert!(c.verify(&d).is_ok());
        // generated element presented as fact: tamper copy must fail, and sealing it is refused
        let mut t = g.clone();
        t["nodes"][1]["fact"] = json!(true);
        std::fs::write(d.join("tamper/graph.json"), serde_json::to_vec(&t).unwrap()).unwrap();
        let mut ov = BTreeMap::new();
        ov.insert("graph.json".to_string(), d.join("tamper/graph.json"));
        let errs = c.verify_with(&d, &ov).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("hash moved")));
        assert!(errs.iter().any(|e| e.contains("generatedSavedWrites")));
        std::fs::write(d.join("graph.json"), serde_json::to_vec(&t).unwrap()).unwrap();
        assert!(PackCertificate::seal(&d, "tracn.x", "bin-concept-x", "t", bin, vec![]).is_err());
        let mut c2 = c.clone();
        c2.app_id = "other".into();
        assert!(c2
            .verify(&d)
            .unwrap_err()
            .iter()
            .any(|e| e.contains("certificateSha256")));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
