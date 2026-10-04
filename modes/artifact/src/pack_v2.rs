//! Spec v2 pack certificate: a line-for-line port of room-kernel `pack.ts`
//! (`graphDocument` binding header, `sourceDocument`, `graphRagDocument` header,
//! `sealCertificate`, `verifyPackDir`, `verifyMembers`, `assertSourceProvenance`) and
//! `grammar.ts` (`isHttpUrl`, `grammarHash`). Source of truth: the read-only mirror in
//! `/workspace/bot/supervision/standards/_source/room-kernel-src/` (the real files live in
//! `tracn-private-apps/packages/room-kernel/src/`). Hashing goes through
//! [`crate::canonical_json`], which is byte-identical to `hash.ts canonical()` (53/53
//! fixture cross-check, `modes/artifact/xcheck/RESULT.md`).
//!
//! The v1 certificate (`crate::pack`, kind `supergrok-tracn.pack-certificate.v1`) stays for
//! concepts not yet resealed; [`verify_concept_pack`] dispatches on `specVersion`.
//!
//! What moved out of the certificate in v2: `conceptId`, `binary` and `claimCertificates`
//! live in `graph.json` (a member, so they are still sealed), because room-kernel's
//! certificate has exactly the field set below and `memberNames` has no fifth member.

use crate::pack::{ClaimRef, PackCertificate, PACK_MEMBERS};
use crate::{canonical_json, sha256_hex, sha256_tag};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SPEC_VERSION: u64 = 2;
pub const CERTIFICATE_NAME: &str = "CERTIFICATE.json";

/// `GraphBinding` from pack.ts. Hashes are bare hex (the documents add `sha256:`).
#[derive(Debug, Clone, PartialEq)]
pub struct Binding {
    pub app_id: String,
    pub slug: String,
    pub room_id: String,
    pub profile_id: String,
    pub cutoff: Option<String>,
    pub ccv: u64,
    pub packet_schema_id: String,
    pub packet_schema_hash: String,
    pub probes_catalog_hash: String,
    pub grammar_hash: String,
}

/// `sha256(canonical(value))` as bare hex: `grammarHash` for a grammar, and the same rule
/// for the packet schema and the probes catalog.
pub fn canonical_hash_hex(v: &Value) -> String {
    sha256_hex(canonical_json(v).as_bytes())
}

/// The binding fields `graphDocument` writes ahead of `completion`, `nodes`, `edges` ...
pub fn graph_header(b: &Binding) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("kind".into(), json!(format!("{}.graph", b.app_id)));
    m.insert("specVersion".into(), json!(SPEC_VERSION));
    m.insert("appId".into(), json!(b.app_id));
    m.insert("roomId".into(), json!(b.room_id));
    m.insert("profileId".into(), json!(b.profile_id));
    m.insert("ccv".into(), json!(b.ccv));
    m.insert("cutoff".into(), json!(b.cutoff));
    m.insert("packetSchemaId".into(), json!(b.packet_schema_id));
    m.insert(
        "packetSchemaHash".into(),
        json!(format!("sha256:{}", b.packet_schema_hash)),
    );
    m.insert(
        "probesCatalogHash".into(),
        json!(format!("sha256:{}", b.probes_catalog_hash)),
    );
    m.insert(
        "graphSchemaHash".into(),
        json!(format!("sha256:{}", b.grammar_hash)),
    );
    m
}

/// `sourceDocument` minus `items` and `originCounts`, bound to the graph bytes.
pub fn source_header(b: &Binding, graph_json: &[u8]) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("kind".into(), json!("tracn.source-pack"));
    m.insert("specVersion".into(), json!(SPEC_VERSION));
    m.insert("appId".into(), json!(b.app_id));
    m.insert("roomId".into(), json!(b.room_id));
    m.insert("profileId".into(), json!(b.profile_id));
    m.insert("ccv".into(), json!(b.ccv));
    m.insert("cutoff".into(), json!(b.cutoff));
    m.insert("graphSha256".into(), json!(sha256_tag(graph_json)));
    m
}

/// The `graphRagDocument` header (specVersion 1 in room-kernel), bound to the graph bytes.
pub fn rag_header(b: &Binding, graph_json: &[u8]) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("kind".into(), json!(format!("{}.graph-rag", b.app_id)));
    m.insert("specVersion".into(), json!(1));
    m.insert("appId".into(), json!(b.app_id));
    m.insert("roomId".into(), json!(b.room_id));
    m.insert("ccv".into(), json!(b.ccv));
    m.insert("profileId".into(), json!(b.profile_id));
    m.insert(
        "packetSchemaHash".into(),
        json!(format!("sha256:{}", b.packet_schema_hash)),
    );
    m.insert(
        "probesCatalogHash".into(),
        json!(format!("sha256:{}", b.probes_catalog_hash)),
    );
    m.insert(
        "graphSchemaHash".into(),
        json!(format!("sha256:{}", b.grammar_hash)),
    );
    m.insert("graphSha256".into(), json!(sha256_tag(graph_json)));
    m
}

/// `isHttpUrl`: trimmed, `^https?://` (case-insensitive), and `new URL()` yields a hostname.
pub fn is_http_url(v: &Value) -> bool {
    let text = match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return false;
    };
    // WHATWG: special schemes skip any extra slashes before the host (`https:///x` has host x)
    let rest = rest.trim_start_matches(['/', '\\']);
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or("");
    let hostport = authority.rsplit('@').next().unwrap_or("");
    let host = if hostport.starts_with('[') {
        hostport
            .split(']')
            .next()
            .unwrap_or("")
            .trim_start_matches('[')
    } else {
        hostport.split(':').next().unwrap_or("")
    };
    !host.is_empty() && !host.contains(char::is_whitespace)
}

fn is_sha256_tag(v: &Value) -> bool {
    let s = match v {
        Value::String(s) => s.as_str(),
        _ => return false,
    };
    s.len() == 71
        && s.starts_with("sha256:")
        && s[7..]
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// `assertSourceProvenance`: origin owner|tracn; tracn names an http(s) URL; `sha256:`+64
/// hex; `originCounts` (when present) equals the tally.
pub fn assert_source_provenance(doc: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let (mut owner, mut tracn) = (0u64, 0u64);
    for raw in doc["items"].as_array().into_iter().flatten() {
        let name = [&raw["filename"], &raw["id"]]
            .iter()
            .find_map(|v| v.as_str().filter(|s| !s.is_empty()).map(String::from))
            .unwrap_or_else(|| "a source".into());
        let origin = raw["origin"].as_str().unwrap_or("");
        match origin {
            "owner" => owner += 1,
            "tracn" => tracn += 1,
            _ => problems.push(format!("{name}: origin must be owner or tracn")),
        }
        if origin == "tracn" && !is_http_url(&raw["url"]) {
            problems.push(format!("{name}: a TRACN source must name its URL"));
        }
        if !is_sha256_tag(&raw["sha256"]) {
            problems.push(format!("{name}: sha256"));
        }
    }
    let c = &doc["originCounts"];
    if c.is_object() && (c["owner"] != json!(owner) || c["tracn"] != json!(tracn)) {
        problems.push("originCounts".into());
    }
    problems
}

fn hash_of(v: Option<&Value>) -> Option<String> {
    v.map(|v| sha256_tag(canonical_json(v).as_bytes()))
}

/// `records` over the canonical `nodes`, `edges`, `events`, `lineup` of a graph. A missing
/// key is `None` (JS hashes `canonical(undefined)`, which never equals a sealed record).
pub fn record_hashes(graph: &Value) -> BTreeMap<String, Option<String>> {
    ["nodes", "edges", "events", "lineup"]
        .iter()
        .map(|k| (k.to_string(), hash_of(graph.get(*k))))
        .collect()
}

/// `sealCertificate`. Refuses unbound members, a graph missing a record key or
/// `provenance`, any PCVC saved write, and any generated-only element marked as fact.
pub fn seal(
    out_dir: &Path,
    b: &Binding,
    packed_at: &str,
    parent_certificate_sha256: Option<String>,
) -> Result<Value, String> {
    let mut members = BTreeMap::new();
    let mut bodies = BTreeMap::new();
    for m in PACK_MEMBERS {
        let bytes = std::fs::read(out_dir.join(m)).map_err(|e| format!("pack member {m}: {e}"))?;
        members.insert(m.to_string(), sha256_tag(&bytes));
        bodies.insert(m, bytes);
    }
    let graph_hash = members["graph.json"].clone();
    let bound = |name: &str| -> Option<String> {
        serde_json::from_slice::<Value>(&bodies[name])
            .ok()
            .and_then(|v| v["graphSha256"].as_str().map(String::from))
    };
    let source_to_graph = bound("sources/source.json").as_deref() == Some(graph_hash.as_str());
    let rag_to_graph = bound("graph-rag.json").as_deref() == Some(graph_hash.as_str());
    let graph_to_letter = !bodies["letter.pdf"].is_empty();
    if !source_to_graph || !rag_to_graph {
        return Err("pack members are not bound to one graph".into());
    }
    let graph: Value =
        serde_json::from_slice(&bodies["graph.json"]).map_err(|e| format!("graph.json: {e}"))?;
    let records = record_hashes(&graph);
    if let Some((k, _)) = records.iter().find(|(_, v)| v.is_none()) {
        return Err(format!("graph.json has no {k}; refusing to seal"));
    }
    let provenance = graph
        .get("provenance")
        .cloned()
        .ok_or("graph.json has no provenance; refusing to seal")?;
    let saved = graph["pcvc"]["savedWrites"].as_u64().unwrap_or(0);
    let gsw = crate::pack::generated_saved_writes(&graph);
    if saved != 0 || gsw != 0 {
        return Err(format!(
            "pcvcSavedWrites must be 0 (graph pcvc.savedWrites {saved}, {gsw} generated-only element(s) marked as fact); refusing to seal"
        ));
    }
    let records: BTreeMap<String, String> = records
        .into_iter()
        .map(|(k, v)| (k, v.unwrap_or_default()))
        .collect();
    let body = json!({
        "kind": format!("{}.certificate", b.app_id),
        "specVersion": SPEC_VERSION,
        "packedAt": packed_at,
        "appId": b.app_id,
        "appSlug": b.slug,
        "roomId": b.room_id,
        "ccv": b.ccv,
        "profileId": b.profile_id,
        "packetSchemaId": b.packet_schema_id,
        "packetSchemaHash": format!("sha256:{}", b.packet_schema_hash),
        "graphSchemaHash": format!("sha256:{}", b.grammar_hash),
        "parentCertificateSha256": parent_certificate_sha256,
        "pcvcSavedWrites": 0,
        "members": members,
        "records": records,
        "provenance": provenance,
        "links": {"source_to_graph": source_to_graph, "rag_to_graph": rag_to_graph, "graph_to_letter": graph_to_letter},
    });
    let mut cert = body.clone();
    cert["certificateSha256"] = json!(sha256_tag(canonical_json(&body).as_bytes()));
    Ok(cert)
}

/// `verifyMembers`, same checks in the same order, same reason strings.
pub fn verify_members(
    cert: &Value,
    read: &dyn Fn(&str) -> Option<Vec<u8>>,
) -> Result<String, String> {
    let members = match cert.get("members").and_then(Value::as_object) {
        Some(m) => m,
        None => return Err("certificate members".into()),
    };
    let mut keys: Vec<&String> = members.keys().collect();
    keys.sort();
    let mut want: Vec<&str> = PACK_MEMBERS.to_vec();
    want.sort();
    if keys.iter().map(|s| s.as_str()).collect::<Vec<_>>() != want {
        return Err("certificate members".into());
    }
    if cert.get("pcvcSavedWrites") != Some(&json!(0)) {
        return Err("pcvcSavedWrites".into());
    }
    let mut bodies = BTreeMap::new();
    for name in PACK_MEMBERS {
        let file = match read(name) {
            Some(f) => f, // a zero-length Buffer is truthy in JS, so only an absent file is missing
            _ => return Err(format!("{name} missing")),
        };
        if members.get(name).and_then(Value::as_str) != Some(sha256_tag(&file).as_str()) {
            return Err("member hash mismatch".into());
        }
        bodies.insert(name, file);
    }
    let mut body = cert.clone();
    body.as_object_mut().map(|o| o.remove("certificateSha256"));
    let seal = sha256_tag(canonical_json(&body).as_bytes());
    if let Some(s) = cert.get("certificateSha256").and_then(Value::as_str) {
        if !s.is_empty() && s != seal {
            return Err("certificate hash mismatch".into());
        }
    }
    let graph: Value =
        serde_json::from_slice(&bodies["graph.json"]).map_err(|e| format!("graph.json: {e}"))?;
    if let Some(rec) = cert.get("records").filter(|r| r.is_object()) {
        for (k, v) in record_hashes(&graph) {
            if v.is_none() || rec.get(&k).and_then(Value::as_str) != v.as_deref() {
                return Err(format!("record {k} mismatch"));
            }
        }
    }
    if let Some(p) = cert.get("provenance").filter(|p| !p.is_null()) {
        if Some(canonical_json(p)) != graph.get("provenance").map(canonical_json) {
            return Err("provenance mismatch".into());
        }
    }
    let sources: Value = serde_json::from_slice(&bodies["sources/source.json"])
        .map_err(|e| format!("sources/source.json: {e}"))?;
    if let Some(p) = assert_source_provenance(&sources).into_iter().next() {
        return Err(p);
    }
    Ok("member hashes match".into())
}

/// `verifyPackDir`: the certificate is read from `dir`, or its parent for a partial dir such
/// as `tamper/`; each member comes from `dir` when present, else from the certificate dir.
pub fn verify_pack_dir(dir: &Path) -> Result<String, String> {
    let local = dir.join(CERTIFICATE_NAME);
    let cert_path = if local.exists() {
        local
    } else {
        dir.parent()
            .map(|p| p.join(CERTIFICATE_NAME))
            .unwrap_or(local)
    };
    let text = std::fs::read(&cert_path).map_err(|_| format!("{CERTIFICATE_NAME} missing"))?;
    let cert: Value =
        serde_json::from_slice(&text).map_err(|e| format!("{CERTIFICATE_NAME}: {e}"))?;
    let cert_dir: PathBuf = cert_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let read = |name: &str| -> Option<Vec<u8>> {
        let a = dir.join(name);
        let f = if a.exists() { a } else { cert_dir.join(name) };
        std::fs::read(f).ok()
    };
    verify_members(&cert, &read)
}

/// What every caller needs from a concept pack, whatever its spec version.
#[derive(Debug, Clone, PartialEq)]
pub struct PackSummary {
    pub spec_version: u64,
    pub certificate_sha256: String,
    pub members: usize,
    pub claim_certificates: Vec<ClaimRef>,
    pub pcvc_saved_writes: u64,
}

/// Verify `out_dir` and prove `out_dir/tamper` fails closed. Spec v2 uses the room-kernel
/// port; v1 (no `specVersion`) uses the legacy [`PackCertificate`]. Claim certificates come
/// from `graph.json.claimCertificates` in v2 and from the certificate in v1.
pub fn verify_concept_pack(out_dir: &Path) -> Result<PackSummary, Vec<String>> {
    let cert: Value = std::fs::read(out_dir.join(CERTIFICATE_NAME))
        .map_err(|e| vec![format!("{CERTIFICATE_NAME}: {e}")])
        .and_then(|b| {
            serde_json::from_slice(&b).map_err(|e| vec![format!("{CERTIFICATE_NAME}: {e}")])
        })?;
    let tamper = out_dir.join("tamper");
    match cert.get("specVersion").and_then(Value::as_u64) {
        Some(SPEC_VERSION) => {
            let mut errs = Vec::new();
            if let Err(e) = verify_pack_dir(out_dir) {
                errs.push(format!("pack does not verify: {e}"));
            }
            if tamper.exists() && verify_pack_dir(&tamper).is_ok() {
                errs.push("out/tamper verifies; a tampered member must fail closed".into());
            }
            if !tamper.exists() {
                errs.push("out/tamper is missing; the fail-closed proof needs it".into());
            }
            let graph: Value = std::fs::read(out_dir.join("graph.json"))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or(Value::Null);
            let claims: Vec<ClaimRef> =
                serde_json::from_value(graph["claimCertificates"].clone()).unwrap_or_default();
            if errs.is_empty() {
                Ok(PackSummary {
                    spec_version: SPEC_VERSION,
                    certificate_sha256: cert["certificateSha256"].as_str().unwrap_or("").into(),
                    members: cert["members"].as_object().map(|m| m.len()).unwrap_or(0),
                    claim_certificates: claims,
                    pcvc_saved_writes: cert["pcvcSavedWrites"].as_u64().unwrap_or(u64::MAX),
                })
            } else {
                Err(errs)
            }
        }
        Some(v) => Err(vec![format!("unsupported certificate specVersion {v}")]),
        None => {
            let pc: PackCertificate = serde_json::from_value(cert)
                .map_err(|e| vec![format!("{CERTIFICATE_NAME}: {e}")])?;
            let mut errs = match pc.verify(out_dir) {
                Ok(()) => Vec::new(),
                Err(e) => e,
            };
            let mut ov = BTreeMap::new();
            ov.insert("graph.json".to_string(), tamper.join("graph.json"));
            if pc.verify_with(out_dir, &ov).is_ok() {
                errs.push(
                    "out/tamper/graph.json verifies; a tampered member must fail closed".into(),
                );
            }
            if errs.is_empty() {
                Ok(PackSummary {
                    spec_version: 1,
                    certificate_sha256: pc.certificate_sha256.clone(),
                    members: pc.members.len(),
                    claim_certificates: pc.claim_certificates.clone(),
                    pcvc_saved_writes: pc.generated_saved_writes as u64,
                })
            } else {
                Err(errs)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding() -> Binding {
        Binding {
            app_id: "tracn.x".into(),
            slug: "x".into(),
            room_id: "room-x".into(),
            profile_id: "local-dev-owner".into(),
            cutoff: Some("2026-09-30".into()),
            ccv: 1,
            packet_schema_id: "tracn.x.packet".into(),
            packet_schema_hash: "00".repeat(32),
            probes_catalog_hash: "11".repeat(32),
            grammar_hash: "22".repeat(32),
        }
    }

    fn write_pack(d: &Path, tracn_url: Option<&str>) {
        let _ = std::fs::remove_dir_all(d);
        std::fs::create_dir_all(d.join("sources")).unwrap();
        std::fs::create_dir_all(d.join("tamper")).unwrap();
        let b = binding();
        let mut g = graph_header(&b);
        g.insert("provenance".into(), json!({"sources": {"owner": 1, "tracn": 1}, "findings": {"owner": 1, "tracn": 0, "none": 0}}));
        g.insert("pcvc".into(), json!({"coverage": null, "savedWrites": 0}));
        g.insert(
            "nodes".into(),
            json!([{"id": "n.a", "status": "certified", "fact": true}]),
        );
        g.insert("edges".into(), json!([]));
        g.insert("events".into(), json!(["CutoffSet", "Compiled"]));
        g.insert("lineup".into(), json!({"spine": []}));
        let gb = serde_json::to_vec_pretty(&Value::Object(g)).unwrap();
        std::fs::write(d.join("graph.json"), &gb).unwrap();
        let mut s = source_header(&b, &gb);
        s.insert("originCounts".into(), json!({"owner": 1, "tracn": 1}));
        s.insert("items".into(), json!([
            {"id": "a", "filename": "a.csv", "origin": "owner", "url": null, "sha256": format!("sha256:{}", "ab".repeat(32))},
            {"id": "b", "filename": "b.html", "origin": "tracn", "url": tracn_url, "sha256": format!("sha256:{}", "cd".repeat(32))},
        ]));
        std::fs::write(
            d.join("sources/source.json"),
            serde_json::to_vec(&Value::Object(s)).unwrap(),
        )
        .unwrap();
        std::fs::write(
            d.join("graph-rag.json"),
            serde_json::to_vec(&Value::Object(rag_header(&b, &gb))).unwrap(),
        )
        .unwrap();
        std::fs::write(d.join("letter.pdf"), b"%PDF-1.4").unwrap();
        let mut t: Value = serde_json::from_slice(&gb).unwrap();
        t["nodes"][0]["fact"] = json!(false);
        std::fs::write(d.join("tamper/graph.json"), serde_json::to_vec(&t).unwrap()).unwrap();
    }

    #[test]
    fn seal_verify_tamper_and_reasons_match_room_kernel() {
        let d = std::env::temp_dir().join(format!("sg-pack-v2-{}", std::process::id()));
        write_pack(&d, Some("https://example.org/b.html"));
        let cert = seal(&d, &binding(), "2026-10-04T00:00:00.000Z", None).unwrap();
        std::fs::write(
            d.join(CERTIFICATE_NAME),
            serde_json::to_vec_pretty(&cert).unwrap(),
        )
        .unwrap();
        let keys: Vec<&String> = cert.as_object().unwrap().keys().collect();
        assert_eq!(keys.len(), 18, "spec v2 has exactly 18 keys: {keys:?}");
        assert_eq!(verify_pack_dir(&d), Ok("member hashes match".into()));
        assert_eq!(
            verify_pack_dir(&d.join("tamper")),
            Err("member hash mismatch".into())
        );
        let s = verify_concept_pack(&d).unwrap();
        assert_eq!((s.spec_version, s.members, s.pcvc_saved_writes), (2, 4, 0));
        // a changed body field breaks the self hash
        let mut c2 = cert.clone();
        c2["ccv"] = json!(2);
        let read = |n: &str| std::fs::read(d.join(n)).ok();
        assert_eq!(
            verify_members(&c2, &read),
            Err("certificate hash mismatch".into())
        );
        let mut c3 = cert.clone();
        c3["pcvcSavedWrites"] = json!(1);
        assert_eq!(verify_members(&c3, &read), Err("pcvcSavedWrites".into()));
        // a TRACN source without a URL is refused by the verifier
        write_pack(&d, None);
        let cert = seal(&d, &binding(), "t", None).unwrap();
        assert_eq!(
            verify_members(&cert, &read),
            Err("b.html: a TRACN source must name its URL".into())
        );
        // unbound members are refused at seal time
        std::fs::write(d.join("graph-rag.json"), b"{}").unwrap();
        assert!(seal(&d, &binding(), "t", None)
            .unwrap_err()
            .contains("not bound"));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn is_http_url_matches_grammar_ts() {
        for (u, ok) in [
            ("https://a.b/x", true),
            (" HTTP://a ", true),
            ("http://", false),
            ("ftp://a", false),
            ("https:///x", true),
            ("https://user@host:8080/p", true),
            ("", false),
        ] {
            assert_eq!(is_http_url(&json!(u)), ok, "{u}");
        }
        assert!(!is_http_url(&Value::Null));
    }
}
