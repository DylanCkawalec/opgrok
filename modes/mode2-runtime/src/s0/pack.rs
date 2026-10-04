//! `m2.pack.verify` — a sealed pack verifies, its tamper copy fails closed, and older
//! certificate generations are *read* and their drift reported (never "fixed").
//!
//! Generations found in the baseline (plan 01 §1.5, re-derived on the box):
//! * **v2** room pack `docs/out/CERTIFICATE.json` (`specVersion 2`): 4 members
//!   (`graph.json, graph-rag.json, letter.pdf, sources/source.json`), `records{nodes,
//!   edges,events,lineup}` = sha256 of each graph section, self hash `certificateSha256`
//!   over the body without it; Python `json.dumps(sort_keys, separators=(',',':'))`.
//! * **v1** root `docs/CERTIFICATE.json` (`kind tracn.certificate`): 3 members, self hash
//!   with Python's *default* separators (`', '`, `': '`).
//! * **vdr** `evidence/packs/<pack>/CERTIFICATE.json`: members may live at the pack root
//!   (`source.json`) or only inside `pack.zip`; compact separators.
//! * concept packs (`supergrok-tracn.pack-certificate.v1`) use the same idiom (compact).
//!
//! The circuit detects which canonical form reproduces the self hash and reports it.
//!
//! * **C-PV1** the self hash matches under one of the known forms.
//! * **C-PV2** every member is present and its sha256 matches.
//! * **C-PV3** record hashes match the graph member's sections (when recorded).
//! * **C-PV4** the tamper copy (when given) fails closed.
//! * **C-PV5** `pack.zip` (when present) lists every member, and its CRC-32 and size agree
//!   with the member bytes on disk.
//! * **C-PV6** `pcvcSavedWrites` / `generatedSavedWrites` is 0 (when recorded).
//! * **C-PV.NONE** (informational) no certificate was found (a brand-new app before its
//!   first build); Mode 4 I4 still requires a verifying pack for a concept.
//! * **C-PV.ID** (informational) each certificate names this app (`appSlug`/`appId`/`room`).
//!
//! Legacy certificates (v1 root) are checked with the same function and reported under
//! `legacy` as findings; they never change the verdict.

use super::kit::{seal, Rule, Spec};
use crate::RunClock;
use opgrok_circuit_artifact::{sha256_tag, Envelope};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const CIRCUIT_ID: &str = "m2.pack.verify";
pub const CIRCUIT_VERSION: &str = "0.1.0";

/// Python `json.dumps(v, sort_keys=True, ensure_ascii=True, separators=sep)`.
pub fn py_dumps(v: &Value, compact: bool) -> String {
    let mut s = String::new();
    py_write(v, compact, &mut s);
    s
}

fn py_str(x: &str, out: &mut String) {
    out.push('"');
    for c in x.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7f => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{:04x}", u));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn py_write(v: &Value, compact: bool, out: &mut String) {
    let (item, kv) = if compact { (",", ":") } else { (", ", ": ") };
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push_str(item);
                }
                py_str(k, out);
                out.push_str(kv);
                py_write(&m[*k], compact, out);
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push_str(item);
                }
                py_write(x, compact, out);
            }
            out.push(']');
        }
        Value::String(s) => py_str(s, out),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Null => out.push_str("null"),
        Value::Number(n) => out.push_str(&n.to_string()),
    }
}

/// CRC-32 (IEEE 802.3, the zip polynomial).
pub fn crc32(b: &[u8]) -> u32 {
    let mut c: u32 = 0xffff_ffff;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xedb8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// Zip central directory: name -> (crc32, uncompressed size). No decompression.
pub fn zip_directory(z: &[u8]) -> Result<BTreeMap<String, (u32, u64)>, String> {
    let u16le = |i: usize| -> Result<u16, String> {
        z.get(i..i + 2)
            .map(|s| u16::from_le_bytes([s[0], s[1]]))
            .ok_or_else(|| "zip truncated".to_string())
    };
    let u32le = |i: usize| -> Result<u32, String> {
        z.get(i..i + 4)
            .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
            .ok_or_else(|| "zip truncated".to_string())
    };
    if z.len() < 22 {
        return Err("not a zip (too short)".into());
    }
    let eocd = (0..=z.len() - 22)
        .rev()
        .find(|&i| z[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])
        .ok_or("no end-of-central-directory record")?;
    let n = u16le(eocd + 10)? as usize;
    let mut p = u32le(eocd + 16)? as usize;
    let mut out = BTreeMap::new();
    for _ in 0..n {
        if u32le(p)? != 0x0201_4b50 {
            return Err(format!("bad central directory header at {p}"));
        }
        let crc = u32le(p + 16)?;
        let size = u32le(p + 24)? as u64;
        let nl = u16le(p + 28)? as usize;
        let el = u16le(p + 30)? as usize;
        let cl = u16le(p + 32)? as usize;
        let name = String::from_utf8_lossy(z.get(p + 46..p + 46 + nl).ok_or("zip truncated")?)
            .into_owned();
        out.insert(name, (crc, size));
        p += 46 + nl + el + cl;
    }
    Ok(out)
}

/// Which canonical form reproduces a certificate's self hash.
pub fn self_hash_form(cert: &Value) -> Option<&'static str> {
    let rec = cert.get("certificateSha256")?.as_str()?;
    let mut body = cert.clone();
    body.as_object_mut()?.remove("certificateSha256");
    for (form, compact) in [("compact", true), ("python-default", false)] {
        if sha256_tag(py_dumps(&body, compact).as_bytes()) == rec {
            return Some(form);
        }
    }
    if sha256_tag(opgrok_circuit_artifact::canonical_json(&body).as_bytes()) == rec {
        return Some("compact-utf8");
    }
    None
}

/// Resolve a member: `<dir>/<name>`, else `<dir>/<basename>` (vdr keeps `source.json`
/// at the pack root).
fn member_path(dir: &Path, name: &str) -> Option<PathBuf> {
    let p = dir.join(name);
    if p.is_file() {
        return Some(p);
    }
    let b = Path::new(name).file_name().map(|f| dir.join(f))?;
    b.is_file().then_some(b)
}

#[derive(Debug, Clone, Default)]
pub struct PackCheck {
    pub form: Option<&'static str>,
    pub rules: Vec<(&'static str, &'static str, Vec<String>)>,
    pub members: usize,
}

/// Verify one certificate file. `tamper`: (member name, replacement path).
/// The app a certificate names (`appSlug`, `appId`, or v1 `room`), if any.
pub fn names_app(cert: &Value) -> Option<String> {
    ["appSlug", "appId", "room"]
        .iter()
        .find_map(|k| cert.get(*k).and_then(|x| x.as_str()).map(String::from))
}

fn same_app(named: &str, app: &str) -> bool {
    let n: String = named
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let a: String = app
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    !a.is_empty() && n.contains(&a)
}

pub fn check(cert_path: &Path, tamper: Option<(&str, &Path)>) -> Result<PackCheck, String> {
    let raw = std::fs::read(cert_path).map_err(|e| format!("{}: {e}", cert_path.display()))?;
    let cert: Value =
        serde_json::from_slice(&raw).map_err(|e| format!("{}: {e}", cert_path.display()))?;
    let dir = cert_path.parent().unwrap_or(Path::new("."));
    let mut pv1 = vec![];
    let mut pv2 = vec![];
    let mut pv3 = vec![];
    let mut pv4 = vec![];
    let mut pv5 = vec![];
    let mut pv6 = vec![];
    let form = self_hash_form(&cert);
    if form.is_none() {
        pv1.push(
            "certificateSha256 is not reproduced by compact or python-default canonical JSON"
                .to_string(),
        );
    }
    let members: BTreeMap<String, String> = cert["members"]
        .as_object()
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string()))
                .collect()
        })
        .unwrap_or_default();
    if members.is_empty() {
        pv2.push("certificate lists no members".into());
    }
    let zip = std::fs::read(dir.join("pack.zip")).ok();
    let cd = zip.as_deref().map(zip_directory);
    let mut graph: Option<Value> = None;
    for (name, rec) in &members {
        match member_path(dir, name) {
            Some(p) => {
                let b = std::fs::read(&p).map_err(|e| e.to_string())?;
                if sha256_tag(&b) != *rec {
                    pv2.push(format!(
                        "{name}: recorded {rec}, bytes hash {}",
                        sha256_tag(&b)
                    ));
                }
                if name.ends_with("graph.json") && !name.contains("rag") {
                    graph = serde_json::from_slice(&b).ok();
                }
                if let Some(Ok(cd)) = &cd {
                    match cd.get(name.as_str()) {
                        None => pv5.push(format!("{name}: not in pack.zip")),
                        Some((crc, size)) => {
                            if *crc != crc32(&b) || *size != b.len() as u64 {
                                pv5.push(format!(
                                    "{name}: zip crc/size {crc:08x}/{size} vs file {:08x}/{}",
                                    crc32(&b),
                                    b.len()
                                ));
                            }
                        }
                    }
                }
            }
            None => {
                let in_zip = matches!(&cd, Some(Ok(cd)) if cd.contains_key(name.as_str()));
                pv2.push(format!(
                    "{name}: member missing{}",
                    if in_zip {
                        " on disk (present in pack.zip)"
                    } else if cd.is_some() {
                        " (not on disk, not in pack.zip)"
                    } else {
                        ""
                    }
                ));
            }
        }
    }
    if let Some(Err(e)) = &cd {
        pv5.push(format!("pack.zip: {e}"));
    }
    if let Some(rec) = cert["records"].as_object() {
        match &graph {
            None => pv3.push("records recorded but the graph member is unreadable".into()),
            Some(g) => {
                for (k, h) in rec {
                    let mine = sha256_tag(py_dumps(&g[k], true).as_bytes());
                    if Some(mine.as_str()) != h.as_str() {
                        pv3.push(format!(
                            "records.{k}: recorded {h}, graph section hashes {mine}"
                        ));
                    }
                }
            }
        }
    }
    if let Some((member, path)) = tamper {
        match (members.get(member), std::fs::read(path)) {
            (Some(rec), Ok(b)) => {
                if sha256_tag(&b) == *rec {
                    pv4.push(format!(
                        "tamper copy of {member} verifies; it must fail closed"
                    ));
                }
            }
            (None, _) => pv4.push(format!("tamper target {member} is not a member")),
            (_, Err(e)) => pv4.push(format!("tamper copy {}: {e}", path.display())),
        }
    }
    for k in ["pcvcSavedWrites", "generatedSavedWrites"] {
        if let Some(n) = cert.get(k).and_then(|x| x.as_u64()) {
            if n != 0 {
                pv6.push(format!("{k} = {n}"));
            }
        }
    }
    Ok(PackCheck {
        form,
        members: members.len(),
        rules: vec![
            (
                "C-PV1",
                "self hash reproduces under a known canonical form",
                pv1,
            ),
            ("C-PV2", "every member present and hash-equal", pv2),
            ("C-PV3", "record hashes match the graph member", pv3),
            ("C-PV4", "the tamper copy fails closed", pv4),
            ("C-PV5", "pack.zip directory agrees with the members", pv5),
            ("C-PV6", "no generated Saved writes", pv6),
        ],
    })
}

/// One pack to verify plus legacy certificates to read and report.
#[derive(Debug, Clone)]
pub struct PackInput {
    pub label: String,
    pub cert: PathBuf,
    pub tamper: Option<(String, PathBuf)>,
    pub legacy: Vec<PathBuf>,
}

/// The default pack inputs for an app `docs/` folder (canonical or vdr profile).
pub fn default_inputs(docs: &Path) -> Vec<PackInput> {
    let mut v = Vec::new();
    let out = docs.join("out/CERTIFICATE.json");
    if out.is_file() {
        let t = docs.join("out/tamper/graph.json");
        v.push(PackInput {
            label: "out/CERTIFICATE.json".into(),
            cert: out,
            tamper: t.is_file().then(|| ("graph.json".to_string(), t)),
            legacy: [docs.join("CERTIFICATE.json")]
                .into_iter()
                .filter(|p| p.is_file())
                .collect(),
        });
    }
    let packs = docs.join("10-vdr-tab/evidence/packs");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&packs)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("CERTIFICATE.json").is_file())
        .collect();
    dirs.sort();
    for d in dirs {
        v.push(PackInput {
            label: format!(
                "10-vdr-tab/evidence/packs/{}/CERTIFICATE.json",
                d.file_name().unwrap_or_default().to_string_lossy()
            ),
            cert: d.join("CERTIFICATE.json"),
            tamper: None,
            legacy: vec![],
        });
    }
    v
}

pub fn run(app: &str, docs: &Path, inputs: &[PackInput]) -> Result<Envelope, String> {
    let clock = RunClock::start();
    let mut merged: BTreeMap<&'static str, (&'static str, Vec<String>)> = BTreeMap::new();
    let mut packs = Vec::new();
    let mut legacy = Vec::new();
    let mut none = Rule::info(
        "C-PV.NONE",
        "a sealed pack exists (a new app has none until its first build)",
    );
    if inputs.is_empty() {
        none.fail("no pack certificate found: nothing sealed yet");
    }
    let rel = |p: &Path| {
        p.strip_prefix(docs)
            .map(|x| x.display().to_string())
            .unwrap_or_else(|_| p.display().to_string())
    };
    for i in inputs {
        let c = check(
            &i.cert,
            i.tamper.as_ref().map(|(m, p)| (m.as_str(), p.as_path())),
        )?;
        for (id, what, items) in &c.rules {
            let e = merged.entry(id).or_insert((what, vec![]));
            e.1.extend(items.iter().map(|x| format!("{}: {x}", i.label)));
        }
        packs.push(json!({"pack": i.label, "form": c.form, "members": c.members, "ok": c.rules.iter().all(|r| r.2.is_empty())}));
        for l in &i.legacy {
            let lc = check(l, None)?;
            let drift: Vec<String> = lc
                .rules
                .iter()
                .flat_map(|r| r.2.iter().map(move |x| format!("{}: {x}", r.0)))
                .collect();
            legacy.push(json!({"certificate": rel(l), "form": lc.form, "members": lc.members, "verifies": drift.is_empty(), "drift": drift}));
        }
    }
    let mut rules: Vec<Rule> = merged
        .into_iter()
        .map(|(id, (what, items))| Rule {
            id,
            what,
            items,
            enforced: true,
        })
        .collect();
    if inputs.is_empty() {
        rules.push(none);
    }
    let mut ident = Rule::info("C-PV.ID", "every certificate names this app");
    for c in inputs
        .iter()
        .map(|i| i.cert.clone())
        .chain(inputs.iter().flat_map(|i| i.legacy.clone()))
    {
        let v: Value = std::fs::read(&c)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null);
        if let Some(n) = names_app(&v) {
            if !same_app(&n, app) {
                ident.fail(format!("{} names `{n}`, not `{app}`", rel(&c)));
            }
        }
    }
    rules.push(ident);
    let mut drift = Rule::info(
        "C-PV.LEGACY",
        "legacy (v1) certificates still match their members",
    );
    for l in &legacy {
        for d in l["drift"].as_array().into_iter().flatten() {
            drift.fail(format!(
                "{}: {}",
                l["certificate"].as_str().unwrap_or(""),
                d.as_str().unwrap_or("")
            ));
        }
    }
    rules.push(drift);
    let input_v: Vec<Value> = inputs
        .iter()
        .map(|i| {
            let h = std::fs::read(&i.cert).map(|b| sha256_tag(&b)).unwrap_or_default();
            json!({"pack": i.label, "certificate_sha256": h, "tamper": i.tamper.as_ref().map(|t| t.0.clone()), "legacy": i.legacy.iter().map(|p| rel(p)).collect::<Vec<_>>()})
        })
        .collect();
    seal(
        &Spec {
            circuit_id: CIRCUIT_ID,
            version: CIRCUIT_VERSION,
            read_first: &["docs/S0_FOUNDATION.md#m2packverify"],
        },
        &clock,
        json!({"app": app, "packs": input_v}),
        json!({"app": app, "packs": packs, "legacy": legacy}),
        rules,
        format!(
            "{app}: {} pack(s), {} legacy certificate(s) read.",
            inputs.len(),
            legacy.len()
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn py_dumps_matches_python_forms() {
        let v = json!({"b": [1, "é"], "a": {"x": null}});
        assert_eq!(py_dumps(&v, true), r#"{"a":{"x":null},"b":[1,"\u00e9"]}"#);
        assert_eq!(
            py_dumps(&v, false),
            r#"{"a": {"x": null}, "b": [1, "\u00e9"]}"#
        );
    }

    #[test]
    fn crc32_known_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }
}
