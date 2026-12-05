//! `m2.quote.in_bytes` — a quote is in the bytes it cites.
//!
//! Source: correction `entities.csv claim` (`quoteHash`; public_quote is "class pointer"),
//! correction guide (`statementHash` "compiler"-owned, plan 01 §3.1 p.06), prior `READS_ON`
//! ("the edge exists only when passageHash is owner-locked"), plan 01 §2 (`m2.quote.in_bytes`
//! shared by preprint, prior and vdr). Bytes are local only: files under the given sources
//! folder, or a source-pack item whose `preview` hashes to its recorded sha256 (then the
//! preview *is* the bytes).
//!
//! * **C-QB1** every quote's cited bytes are available locally and match their pinned sha256.
//! * **C-QB2** every quote occurs verbatim (UTF-8 byte substring) in those bytes.
//! * **C-QB3** a recorded `quoteHash` equals sha256 of the quote's UTF-8 bytes (assumption
//!   A-QHASH: no normalization; the baseline does not specify one, plan 01 §6 Q3).
//! * **C-QB.PACK** (informational) source-pack items whose bytes are not reproducible here.
//!
//! Quote carriers (node or edge `p`): `quote`, `quoteText`, `passage`; the pointer is
//! `sourceId` (a pack item id) or `sourceSha256`/`sha256` (a pinned file hash).
//!
//! The envelope input records `source_pack_items_sha256`, the hash of the pack `items` only:
//! the circuit reads nothing else, and a spec v2 pack also names its graph's sha256, which
//! would otherwise feed the graph's own claim certificates back into this hash.

use super::kit::{seal, Rule, Spec};
use super::{appdef::AppDef, GraphIn};
use crate::RunClock;
use opgrok_circuit_artifact::{sha256_hex, sha256_tag, Envelope};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

pub const CIRCUIT_ID: &str = "m2.quote.in_bytes";
pub const CIRCUIT_VERSION: &str = "0.1.0";
const CARRIERS: &[&str] = &["quote", "quoteText", "passage"];

fn norm_sha(s: &str) -> String {
    s.strip_prefix("sha256:").unwrap_or(s).to_ascii_lowercase()
}

/// (bytes by sha256 hex, pack item id -> sha256 hex, unreproducible pack items).
pub type LocalBytes = (
    BTreeMap<String, Vec<u8>>,
    BTreeMap<String, String>,
    Vec<String>,
);

/// Local bytes by sha256 (hex): files in `dir` (recursive) and reproducible pack previews.
pub fn local_bytes(dir: Option<&Path>, pack: Option<&Value>) -> LocalBytes {
    let mut by_sha = BTreeMap::new();
    let mut by_id = BTreeMap::new();
    let mut unrepro = Vec::new();
    if let Some(d) = dir {
        let mut stack = vec![d.to_path_buf()];
        while let Some(p) = stack.pop() {
            for e in std::fs::read_dir(&p).into_iter().flatten().flatten() {
                let q = e.path();
                if q.is_dir() {
                    stack.push(q);
                } else if let Ok(b) = std::fs::read(&q) {
                    by_sha.insert(sha256_hex(&b), b);
                }
            }
        }
    }
    for it in pack
        .and_then(|p| p["items"].as_array())
        .into_iter()
        .flatten()
    {
        let sha = norm_sha(it["sha256"].as_str().unwrap_or(""));
        if let Some(id) = it["id"].as_str() {
            by_id.insert(id.to_string(), sha.clone());
        }
        if by_sha.contains_key(&sha) {
            continue;
        }
        let pv = it["preview"].as_str().unwrap_or("").as_bytes().to_vec();
        if sha256_hex(&pv) == sha {
            by_sha.insert(sha, pv);
        } else {
            unrepro.push(format!(
                "{} ({}): preview is not the file bytes ({} vs {} bytes recorded)",
                it["id"].as_str().unwrap_or("?"),
                it["filename"].as_str().unwrap_or("?"),
                pv.len(),
                it["size"]
            ));
        }
    }
    (by_sha, by_id, unrepro)
}

fn find(hay: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

pub fn run(
    def: &AppDef,
    g: &GraphIn,
    sources_dir: Option<&Path>,
    pack: Option<&Value>,
) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut q1 = Rule::new(
        "C-QB1",
        "every quote's cited bytes are local and match their pin",
    );
    let mut q2 = Rule::new("C-QB2", "every quote occurs verbatim in its cited bytes");
    let mut q3 = Rule::new("C-QB3", "quoteHash = sha256(quote UTF-8 bytes)");
    let mut qp = Rule::info(
        "C-QB.PACK",
        "source-pack items reproducible from local bytes",
    );
    let (bytes, ids, unrepro) = local_bytes(sources_dir, pack);
    for u in unrepro {
        qp.fail(u);
    }
    let mut quotes = 0;
    let mut check = |id: &str, p: &Map<String, Value>| {
        for c in CARRIERS {
            let Some(q) = p.get(*c).and_then(|x| x.as_str()) else {
                continue;
            };
            quotes += 1;
            if let Some(h) = p.get("quoteHash").and_then(|x| x.as_str()) {
                if norm_sha(h) != sha256_hex(q.as_bytes()) {
                    q3.fail(format!("{id}: quoteHash does not hash the quote"));
                }
            }
            let sha = p
                .get("sourceId")
                .and_then(|x| x.as_str())
                .and_then(|s| ids.get(s).cloned())
                .or_else(|| {
                    p.get("sourceSha256")
                        .or_else(|| p.get("sha256"))
                        .and_then(|x| x.as_str())
                        .map(norm_sha)
                });
            match sha.as_ref().and_then(|s| bytes.get(s)) {
                None => q1.fail(format!(
                    "{id}.p.{c}: cited bytes {:?} are not available locally",
                    sha
                )),
                Some(b) => {
                    if !find(b, q.as_bytes()) {
                        q2.fail(format!(
                            "{id}.p.{c}: quote not found in {}",
                            sha.unwrap_or_default()
                        ));
                    }
                }
            }
        }
    };
    for n in &g.view.nodes {
        check(&n.id, &n.p);
    }
    for e in &g.view.edges {
        check(&e.id, &e.p);
    }
    let pinned: Vec<String> = bytes.keys().map(|k| format!("sha256:{k}")).collect();
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2quoteinbytes"],
        },
        &clock,
        json!({"app_definition": def.summary(), "graph": g.input(), "source_pack_items_sha256": pack.map(|p| sha256_tag(opgrok_circuit_artifact::canonical_json(&p["items"]).as_bytes())), "local_bytes": pinned}),
        json!({"app": def.app, "quotes": quotes, "local_sources": bytes.len()}),
        vec![q1, q2, q3, qp],
        format!(
            "{}: {quotes} quotes against {} local byte sources.",
            g.source,
            bytes.len()
        ),
    )
}
