//! The Update compile: one scenario's Current Context -> Mode 2 derived table ->
//! Mode 1 certificates -> trust projection -> readiness gate -> sealed update packet
//! (JSON + CSV + PDF), the LP roll-ups and the role views, or a STOP report naming
//! every blocker. Projections live in `project` and `views`; the canvas cross-check in
//! `crosscheck`; versions, supersession and the asks lifecycle in `history`.
//!
//! The packet is a deterministic projection: it carries no clock, only the pinned
//! hashes of what it was projected from, so the same Current Context and the same
//! schema give the same bytes (`contentHash` over the canonical JSON).

use crate::crosscheck::{self, Certified};
use crate::history;
use crate::project;
use crate::views;
use opgrok_circuit_artifact::cert::{CertVerdict, Certificate, Prediction};
use opgrok_circuit_artifact::{canonical_json, sha256_tag, Envelope};
use opgrok_concept_update_kpi::derive::{self as kd, Inputs};
use opgrok_concept_update_kpi::rows::{self, Row};
use opgrok_concept_update_kpi::scan;
use opgrok_mode1_feeds::store;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const DERIVED_FEED: &str = "update-kpi-derived";
pub const DERIVED_URI: &str = "datasets/update-kpi-derived.v1.csv";
pub const KPI_ORDER: [&str; 10] = [
    "mrr",
    "arr",
    "revenue",
    "growth",
    "cash",
    "burn",
    "runway",
    "headcount",
    "customers",
    "nrr",
];

pub fn read(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("read {}: {e}", p.display()))
}
pub fn read_json(p: &Path) -> Result<Value, String> {
    serde_json::from_slice(&read(p)?).map_err(|e| format!("parse {}: {e}", p.display()))
}
pub fn write(p: &Path, b: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
    }
    std::fs::write(p, b).map_err(|e| format!("write {}: {e}", p.display()))
}
pub fn write_json(p: &Path, v: &impl serde::Serialize) -> Result<(), String> {
    let mut s = serde_json::to_string_pretty(v).map_err(|e| e.to_string())?;
    s.push('\n');
    write(p, s.as_bytes())
}

/// The pinned feeds of one scenario, parsed.
pub struct Feeds {
    pub manifest: Value,
    pub rows: BTreeMap<String, Vec<Row>>,
    pub bytes: BTreeMap<String, Vec<u8>>,
    pub uri: BTreeMap<String, String>,
}

pub fn load_feeds(dir: &Path) -> Result<Feeds, String> {
    let manifest = read_json(&dir.join("feeds.json"))?;
    let mut f = Feeds {
        manifest: manifest.clone(),
        rows: BTreeMap::new(),
        bytes: BTreeMap::new(),
        uri: BTreeMap::new(),
    };
    for feed in manifest["feeds"].as_array().into_iter().flatten() {
        let id = feed["id"].as_str().unwrap_or("").to_string();
        let uri = feed["uri"].as_str().unwrap_or("").to_string();
        let p = dir.join(&uri);
        let b = std::fs::read(&p).unwrap_or_default();
        let r = if b.is_empty() {
            Vec::new()
        } else {
            rows::parse(&b).map_err(|e| format!("{}: {e}", p.display()))?
        };
        f.rows.insert(id.clone(), r);
        f.bytes.insert(id.clone(), b);
        f.uri.insert(id, uri);
    }
    Ok(f)
}

impl Feeds {
    pub fn get(&self, id: &str) -> &[Row] {
        self.rows.get(id).map(|v| v.as_slice()).unwrap_or(&[])
    }
    /// The pinned feed of the last sealed update (id `ferrow-sealed-update-<period token>`).
    pub fn prior_id(&self) -> Option<&str> {
        self.rows
            .keys()
            .find(|k| k.starts_with("ferrow-sealed-update"))
            .map(|k| k.as_str())
    }
    pub fn prior(&self) -> &[Row] {
        self.prior_id().map(|k| self.get(k)).unwrap_or(&[])
    }
    pub fn note(&self, subject: &str, attribute: &str) -> Option<&Row> {
        self.get("ferrow-room-notes")
            .iter()
            .find(|r| r.subject == subject && r.attribute == attribute)
    }
}

/// Re-derive the Mode 2 table from the pinned feeds. Returns the derived rows and
/// envelopes plus whether the pinned copy matches byte for byte.
pub fn derive_dir(dir: &Path) -> Result<(kd::Derived, String, bool), String> {
    let f = load_feeds(dir)?;
    let subject = f
        .note("room", "issuer_id")
        .map(|r| r.value.clone())
        .ok_or("room notes carry no issuer_id")?;
    let current = f
        .note("room", "period")
        .map(|r| r.value.clone())
        .ok_or("room notes carry no period")?;
    let d = kd::derive(&Inputs {
        subject: &subject,
        current: &current,
        ledger: f.get("ferrow-ledger"),
        draft: f.get("ferrow-update-draft"),
        prior: f.prior(),
        vdr: f.get("ferrow-vdr-packet"),
    })?;
    let csv = d.csv()?;
    let pinned = std::fs::read(dir.join(DERIVED_URI)).unwrap_or_default();
    let same = pinned == csv.as_bytes();
    Ok((d, csv, same))
}

/// `derive --write`: write the derived table and re-pin its sha256 in feeds.json
/// (a text replacement of that one value, so the manifest keeps its layout).
pub fn derive_write(dir: &Path) -> Result<String, String> {
    let (d, csv, same) = derive_dir(dir)?;
    write(&dir.join(DERIVED_URI), csv.as_bytes())?;
    let new = sha256_tag(csv.as_bytes());
    let fp = dir.join("feeds.json");
    let text = String::from_utf8(read(&fp)?).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let old = v["feeds"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|x| x["id"] == DERIVED_FEED)
        .and_then(|x| x["sha256"].as_str())
        .ok_or("feeds.json has no update-kpi-derived feed")?
        .to_string();
    if old != new {
        write(
            &fp,
            text.replacen(&format!("\"{old}\""), &format!("\"{new}\""), 1)
                .as_bytes(),
        )?;
    }
    Ok(format!(
        "derived {} rows from {} circuits -> {} ({}){}\n",
        d.rows.len(),
        d.envelopes.len(),
        dir.join(DERIVED_URI).display(),
        new,
        if same { "" } else { " [re-pinned]" }
    ))
}

#[derive(Debug, Clone)]
pub struct Cover {
    pub claim_id: String,
    pub cert_id: String,
    pub verdict: CertVerdict,
}

#[allow(dead_code)] // fields kept for trace and preview callers
pub struct Compiled {
    pub status: String,
    pub blockers: Vec<String>,
    pub packet: Value,
    pub packet_dir: PathBuf,
    pub trust: BTreeMap<String, String>,
    pub why: BTreeMap<String, String>,
    pub cover: BTreeMap<String, Vec<Cover>>,
    pub certs: Vec<Certificate>,
    pub run: Envelope,
    pub erd: Value,
    pub erd_bytes: Vec<u8>,
    pub erd_path: PathBuf,
    pub saved_display: BTreeMap<String, String>,
    pub files: Vec<(String, String)>,
    pub log: String,
}

fn verdict_str(v: CertVerdict) -> &'static str {
    match v {
        CertVerdict::Certified => "certified",
        CertVerdict::Refuted => "refuted",
        CertVerdict::Inconclusive => "inconclusive",
        #[allow(unreachable_patterns)]
        _ => "other",
    }
}

fn row_matches(r: &Row, m: &Map<String, Value>) -> bool {
    m.iter().all(|(k, v)| {
        let want = v.as_str().unwrap_or("");
        let got = match k.as_str() {
            "subject" => &r.subject,
            "attribute" => &r.attribute,
            "period" => &r.period,
            "unit" => &r.unit,
            "value" => &r.value,
            "as_of" => &r.as_of,
            "source" => &r.source,
            "note" => &r.note,
            _ => return false,
        };
        got == want
    })
}

fn find_row<'a>(feeds: &'a Feeds, claim: &Value) -> Option<(&'a str, &'a Row)> {
    let feed = claim["feed"].as_str()?;
    let m = claim["params"]["match"].as_object()?;
    let (k, rows) = feeds.rows.get_key_value(feed)?;
    let hits: Vec<&Row> = rows.iter().filter(|r| row_matches(r, m)).collect();
    (hits.len() == 1).then(|| (k.as_str(), hits[0]))
}

/// One scenario compile. `store` receives certificates, envelopes and `packet/`.
pub fn compile(
    me: opgrok_circuit_artifact::cert::BinaryInfo,
    dir: &Path,
    store: &Path,
    schemas: &Path,
    now: &str,
    narrative: Option<&Prediction>,
) -> Result<Compiled, String> {
    let mut log = String::new();
    // 1. Mode 2: re-derive; refuse drift from the pinned derived feed.
    let (derived, _csv, same) = derive_dir(dir)?;
    if !same {
        return Err(format!(
            "derived feed drift in {}: the pinned {DERIVED_URI} differs from what the Mode 2 circuits compute now. Run `bin-concept-update derive --scenario {} --write` and review the diff.",
            dir.display(),
            dir.display()
        ));
    }
    for e in &derived.envelopes {
        write_json(&store.join(store::envelope_file(e)), e)?;
    }
    let _ = writeln!(
        log,
        "mode2     {} circuits, {} derived rows (pinned copy matches)",
        derived.envelopes.len(),
        derived.rows.len()
    );
    // 2. Mode 1: certificates named after this binary.
    let (run, certs) = store::certify_as(
        me,
        &dir.join("intake.json"),
        &dir.join("feeds.json"),
        store,
        Some(now.to_string()),
    )?;
    let mut counts = BTreeMap::<&str, usize>::new();
    for c in &certs {
        *counts.entry(verdict_str(c.verdict)).or_default() += 1;
    }
    let _ = writeln!(
        log,
        "certify   {} {:?} -> {} certificate(s) {:?}",
        run.circuit_id,
        run.verdict,
        certs.len(),
        counts
    );
    let feeds = load_feeds(dir)?;
    let intake = read_json(&dir.join("intake.json"))?;
    let erd_path = dir.join("erd.graph.json");
    let erd_bytes = read(&erd_path)?;
    let erd: Value = serde_json::from_slice(&erd_bytes).map_err(|e| e.to_string())?;
    let claims: BTreeMap<String, Value> = intake["claims"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["claim_id"].as_str().map(|id| (id.to_string(), c.clone())))
        .collect();
    let claim_order: Vec<String> = intake["claims"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["claim_id"].as_str().map(String::from))
        .collect();

    // 3. Coverage and trust projection.
    let mut cover: BTreeMap<String, Vec<Cover>> = BTreeMap::new();
    for c in &certs {
        for id in c.erd.entity_ids.iter().chain(c.erd.relation_ids.iter()) {
            cover.entry(id.clone()).or_default().push(Cover {
                claim_id: c.claim.claim_id.clone(),
                cert_id: c.certificate_id.clone(),
                verdict: c.verdict,
            });
        }
    }
    let elements: Vec<&Value> = erd["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .chain(erd["edges"].as_array().into_iter().flatten())
        .collect();
    let mut trust = BTreeMap::new();
    let mut why = BTreeMap::new();
    let mut downgraded = Vec::new();
    for el in &elements {
        let id = el["id"].as_str().unwrap_or("").to_string();
        let declared = el["trust"].as_str().unwrap_or("Draft");
        let cv = cover.get(&id).cloned().unwrap_or_default();
        let all_cert = !cv.is_empty() && cv.iter().all(|c| c.verdict == CertVerdict::Certified);
        let bad: Vec<String> = cv
            .iter()
            .filter(|c| c.verdict != CertVerdict::Certified)
            .map(|c| format!("{} {}", verdict_str(c.verdict), c.cert_id))
            .collect();
        let (t, w) = match declared {
            "Absence" if all_cert => (
                "Absence",
                "typed Absence recorded by the owner (certified)".to_string(),
            ),
            "Absence" => (
                "Needs evidence",
                "Absence declared but not recorded".to_string(),
            ),
            "Draft" => (
                "Draft",
                if bad.is_empty() {
                    "Draft by construction (founder text, helper prose, or an open item)".into()
                } else {
                    format!("Draft; {}", bad.join(", "))
                },
            ),
            "Needs evidence" if bad.is_empty() => (
                "Needs evidence",
                "on the gap shelf (owner-recorded gap)".to_string(),
            ),
            "Needs evidence" => ("Needs evidence", bad.join(", ")),
            _ if all_cert => (
                "Saved",
                "every covering certificate is certified".to_string(),
            ),
            _ if cv.is_empty() => {
                downgraded.push(id.clone());
                (
                    "Needs evidence",
                    "declared Saved with no certificate (downgraded)".to_string(),
                )
            }
            _ => {
                downgraded.push(id.clone());
                ("Needs evidence", bad.join(", "))
            }
        };
        trust.insert(id.clone(), t.to_string());
        why.insert(id, w);
    }

    // 4. Values and displays for nodes (from the row a certified claim matched).
    let mut value: BTreeMap<String, (String, String, String, String)> = BTreeMap::new(); // id -> (unit, value, feed, rowsource)
    for cid in &claim_order {
        let c = &claims[cid];
        let Some((feed, r)) = find_row(&feeds, c) else {
            continue;
        };
        for id in c["entity_ids"].as_array().into_iter().flatten() {
            let id = id.as_str().unwrap_or("");
            if !value.contains_key(id) {
                value.insert(
                    id.to_string(),
                    (
                        r.unit.clone(),
                        r.value.clone(),
                        feed.to_string(),
                        r.source.clone(),
                    ),
                );
            }
        }
    }
    // A statement node shows what the founder typed, never the figure it was checked against.
    for n in erd["nodes"].as_array().into_iter().flatten() {
        if n["kind"] != "statement" {
            continue;
        }
        let role = n["p"]["kpiRole"].as_str().unwrap_or("");
        if let Some(r) = feeds
            .get("ferrow-update-draft")
            .iter()
            .find(|r| r.attribute == format!("stated.{role}"))
        {
            value.insert(
                n["id"].as_str().unwrap_or("").to_string(),
                (
                    r.unit.clone(),
                    r.value.clone(),
                    "ferrow-update-draft".into(),
                    r.source.clone(),
                ),
            );
        }
    }
    let node = |id: &str| -> Option<&Value> {
        erd["nodes"]
            .as_array()
            .and_then(|a| a.iter().find(|n| n["id"] == id))
    };
    let mut display: BTreeMap<String, String> = BTreeMap::new();
    for n in erd["nodes"].as_array().into_iter().flatten() {
        let id = n["id"].as_str().unwrap_or("");
        let kind = n["kind"].as_str().unwrap_or("");
        let d = match kind {
            "kpi" | "statement" => value
                .get(id)
                .filter(|(u, _, _, _)| ["USD", "months", "pct", "count"].contains(&u.as_str()))
                .map(|(u, v, _, _)| kd::display(u, v)),
            "milestone" => {
                let key = id.trim_start_matches("n.");
                match (feeds.note(key, "text"), feeds.note(key, "date")) {
                    (Some(t), Some(d)) => Some(format!("{} {}", t.value, d.value)),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(d) = d {
            display.insert(id.to_string(), d);
        }
    }
    let saved_display: BTreeMap<String, String> = display
        .iter()
        .filter(|(id, _)| trust.get(*id).map(|t| t == "Saved").unwrap_or(false))
        .map(|(a, b)| (a.clone(), b.clone()))
        .collect();

    // 4b. Cross-check: every canvas value equals the figure its lock claim certified.
    let certified_claims: BTreeSet<&str> = certs
        .iter()
        .filter(|c| c.verdict == CertVerdict::Certified)
        .map(|c| c.claim.claim_id.as_str())
        .collect();
    let mut certified = Certified::new();
    for cid in &claim_order {
        if !certified_claims.contains(cid.as_str()) {
            continue;
        }
        if let Some((_, r)) = find_row(&feeds, &claims[cid]) {
            certified.insert(cid.clone(), (r.unit.clone(), r.value.clone()));
        }
    }
    let (xc_checked, xc_bad) = crosscheck::cross_check(&erd, &certified);
    let _ = writeln!(
        log,
        "crosscheck {} canvas value(s) against certificates, {} mismatch(es)",
        xc_checked,
        xc_bad.len()
    );

    // 5. Contradictions: every mismatch row must be a CONTRADICTS edge, acknowledged.
    let current = feeds
        .note("room", "period")
        .map(|r| r.value.clone())
        .unwrap_or_default();
    let prior_period = kd::prev_period(&current).unwrap_or_default();
    let (tok, ptok) = (kd::period_token(&current), kd::period_token(&prior_period));
    let cert_of_claim: BTreeMap<&str, &Certificate> = certs
        .iter()
        .map(|c| (c.claim.claim_id.as_str(), c))
        .collect();
    let claim_cert = |attr: &str| -> Option<String> {
        claim_order.iter().find_map(|cid| {
            let c = &claims[cid];
            (c["params"]["match"]["attribute"] == attr)
                .then(|| cert_of_claim.get(cid.as_str()))
                .flatten()
                .filter(|x| x.verdict == CertVerdict::Certified)
                .map(|x| x.certificate_id.clone())
        })
    };
    let saved_kpi = |k: &str| -> Option<(String, String)> {
        let id = format!("n.kpi.{tok}.{k}");
        (trust.get(&id).map(|t| t == "Saved").unwrap_or(false))
            .then(|| value.get(&id).map(|v| (v.0.clone(), v.1.clone())))
            .flatten()
    };
    let mut pre_blockers: Vec<String> = Vec::new();

    // 5a. History: version, supersession of a sealed packet for this period, restatements.
    let note_v = |s: &str, a: &str| feeds.note(s, a).map(|r| r.value.clone());
    let (version, supersedes, restatements) = match (
        note_v("supersede", "content_hash"),
        note_v("supersede", "packet_file"),
    ) {
        (Some(h), Some(file)) => {
            let old = std::fs::read(dir.join(&file)).unwrap_or_default();
            let kpis_now: Vec<Value> = KPI_ORDER
                .iter()
                .filter_map(|k| saved_kpi(k).map(|(u, v)| json!({"kpiRole": k, "unit": u, "value": v, "trustState": "Saved"})))
                .collect();
            let req = history::Supersede {
                content_hash: h,
                reason: note_v("supersede", "reason").unwrap_or_default(),
            };
            let acked = |role: &str| {
                note_v("restate", role)
                    .map(|v| v == "acknowledged")
                    .unwrap_or(false)
            };
            let o = history::supersede(&req, &old, &current, &kpis_now, &acked);
            pre_blockers.extend(o.blockers);
            (o.version, o.supersedes, o.restatements)
        }
        _ => (1, Value::Null, Vec::new()),
    };
    let prior_hash = feeds
        .prior()
        .iter()
        .find(|r| r.attribute == "sealed.packet_sha256")
        .map(|r| (r.period.clone(), r.value.clone()));
    let mut history_chain = Vec::new();
    if let Some((pp, ph)) = &prior_hash {
        history_chain.push(
            json!({"relation": "previous_period", "period": pp, "version": 1, "contentHash": ph}),
        );
    }
    if !supersedes.is_null() {
        history_chain.push(json!({"relation": "superseded_by_this", "period": supersedes["period"], "version": supersedes["version"], "contentHash": supersedes["contentHash"]}));
    }

    // 5b. Series for the TRENDS charts: monthly bank cash and MRR from the locked ledger,
    // checked so the period-end bar equals the certified KPI.
    let months_to_end: Vec<String> = {
        let mut ms: Vec<String> = feeds
            .get("ferrow-ledger")
            .iter()
            .filter(|r| {
                r.attribute == "mrr"
                    && kd::is_month(&r.period)
                    && kd::month_end(&r.period) <= kd::period_end(&current)
            })
            .map(|r| r.period.clone())
            .collect();
        ms.sort();
        ms.dedup();
        let n = ms.len();
        ms.split_off(n.saturating_sub(9))
    };
    let mut series = json!({"months": months_to_end, "endMatchesCertified": {}});
    for (key, attr) in [("cash", "cash.end"), ("mrr", "mrr")] {
        let pts: Vec<Value> = months_to_end
            .iter()
            .filter_map(|m| {
                feeds.get("ferrow-ledger").iter().find(|r| r.attribute == attr && &r.period == m).map(|r| {
                    json!({"month": m, "value": kd::fmt_unit("USD", kd::parse_unit("USD", &r.value).unwrap_or(0)), "display": kd::display("USD", &r.value)})
                })
            })
            .collect();
        let last_ok = match (pts.last(), saved_kpi(key)) {
            (Some(l), Some((u, v))) => {
                let same = l["month"]
                    .as_str()
                    .map(|m| kd::month_end(m) == kd::period_end(&current))
                    .unwrap_or(false)
                    && kd::parse_unit(&u, &v).ok()
                        == l["value"]
                            .as_str()
                            .and_then(|x| kd::parse_unit("USD", x).ok());
                if !same {
                    pre_blockers.push(format!(
                        "chart: the period-end {key} bar does not equal the certified {key} KPI"
                    ));
                }
                same
            }
            _ => false,
        };
        series[key] = Value::Array(pts);
        series["endMatchesCertified"][key] = json!(last_ok);
    }
    let ledger_feed = feeds.manifest["feeds"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["id"] == "ferrow-ledger");
    series["source"] =
        json!({"feed": "ferrow-ledger", "sha256": ledger_feed.map(|f| f["sha256"].clone())});

    // 5c. Holders of record from the sealed VDR artifact (one investor node each).
    let mut holder_ids: Vec<String> = feeds
        .get("ferrow-vdr-packet")
        .iter()
        .filter_map(|r| {
            r.attribute
                .strip_prefix("vdr.holding.")
                .and_then(|x| x.split_once('.'))
                .map(|(h, _)| h.to_string())
        })
        .collect();
    holder_ids.sort();
    holder_ids.dedup();
    let holders: Vec<Value> = holder_ids
        .iter()
        .map(|h| {
            let row = |f: &str| feeds.get("ferrow-vdr-packet").iter().find(|r| r.attribute == format!("vdr.holding.{h}.{f}"));
            let node = erd["nodes"].as_array().into_iter().flatten().find(|n| n["kind"] == "investor" && n["p"]["holderId"] == h.as_str());
            let nid = node.and_then(|n| n["id"].as_str()).unwrap_or("");
            // a field without its own claim carries the holder node's certificate (the holding it belongs to)
            let node_cert = cover.get(nid).and_then(|v| v.iter().find(|c| c.verdict == CertVerdict::Certified)).map(|c| c.cert_id.clone());
            let field = |f: &str| {
                row(f).map(|r| json!({"value": r.value, "unit": r.unit,
                    "display": if r.unit == "text" { Value::String(r.value.clone()) } else { json!(kd::display(&r.unit, &r.value)) },
                    "certificate": claim_cert(&format!("vdr.holding.{h}.{f}")).or_else(|| node_cert.clone())})).unwrap_or(Value::Null)
            };
            json!({"holderId": h, "name": row("name").map(|r| r.value.clone()), "kind": row("kind").map(|r| r.value.clone()),
                   "node": nid, "trustState": trust.get(nid),
                   "fields": {"instrument": field("instrument"), "investedCapital": field("invested_capital"), "ownershipFd": field("ownership_fd")}})
        })
        .collect();

    let edges: Vec<&Value> = erd["edges"].as_array().into_iter().flatten().collect();
    let contra_edges: BTreeSet<String> = edges
        .iter()
        .filter(|e| e["v"] == "CONTRADICTS")
        .filter_map(|e| e["id"].as_str().map(String::from))
        .collect();
    let mut conflicts = Vec::new();
    let mut blockers: Vec<String> = xc_bad
        .iter()
        .map(|m| {
            format!(
                "crosscheck: {} shows {} {} on the canvas but {} ({})",
                m["node"].as_str().unwrap_or(""),
                m["graphValue"].as_str().unwrap_or(""),
                m["graphUnit"].as_str().unwrap_or(""),
                m["certifiedValue"].as_str().unwrap_or("nothing certified"),
                m["why"].as_str().unwrap_or("")
            )
        })
        .collect();
    blockers.extend(pre_blockers);
    let mut seen_edges = BTreeSet::new();
    let mut unverifiable = Vec::new();
    for r in &derived.rows {
        let Some(rest) = r.attribute.strip_prefix("check.") else {
            continue;
        };
        if rest.ends_with(".delta") {
            continue;
        }
        let (label, key) = rest.split_once('.').unwrap_or((rest, ""));
        if r.value == "unverifiable" {
            unverifiable.push(format!("check.{label}.{key} ({})", r.period));
            if label != "stated" {
                blockers.push(format!(
                    "slot.{}: check.{label}.{key} {} is unverifiable (a figure is missing on one side)",
                    if label == "vdr" { "18_vdr.reconcile" } else { "17_prior.reconcile" },
                    r.period
                ));
            }
            continue;
        }
        if r.value != "mismatch" {
            continue;
        }
        let edge_id = match label {
            "stated" => format!("e.c.st.{key}"),
            "prior" => format!("e.c.{ptok}.{key}"),
            _ => format!("e.c.vdr.{key}"),
        };
        let kind = match label {
            "stated" => "stated_vs_computed",
            "prior" => "restatement_vs_last_sealed_update",
            _ => "update_vs_vdr_packet",
        };
        let delta = derived
            .get(&format!("{}.delta", r.attribute), &r.period)
            .map(|d| (d.unit.clone(), d.value.clone()));
        let e = edges.iter().find(|e| e["id"] == edge_id.as_str());
        let acked = feeds
            .note("ack", &edge_id)
            .map(|n| n.value == "acknowledged")
            .unwrap_or(false);
        if e.is_none() {
            blockers.push(format!(
                "slot.19_conflicts.acknowledged: {} {} mismatch has no CONTRADICTS edge {edge_id} on the graph",
                r.attribute, r.period
            ));
        } else if !acked {
            blockers.push(format!(
                "slot.19_conflicts.acknowledged: {edge_id} is not acknowledged by the owner"
            ));
        }
        seen_edges.insert(edge_id.clone());
        let side = |nid: &str| {
            json!({"node": nid, "unit": value.get(nid).map(|v| v.0.clone()), "value": value.get(nid).map(|v| v.1.clone()),
                   "display": display.get(nid), "trustState": trust.get(nid), "origin": value.get(nid).map(|v| v.2.clone())})
        };
        let (from, to) = e
            .map(|e| {
                (
                    e["from"].as_str().unwrap_or(""),
                    e["to"].as_str().unwrap_or(""),
                )
            })
            .unwrap_or(("", ""));
        conflicts.push(json!({
            "edge": edge_id, "verb": "CONTRADICTS", "kind": kind, "kpiRole": key, "period": r.period,
            "reported": side(from), "ledger": side(to),
            "delta": delta.as_ref().map(|d| d.1.clone()), "deltaDisplay": delta.as_ref().map(|(u, v)| kd::display(u, v)),
            "averaged": false, "acknowledged": acked,
            "certificates": cover.get(&edge_id).map(|v| v.iter().map(|c| json!({"id": c.cert_id, "verdict": verdict_str(c.verdict)})).collect::<Vec<_>>()).unwrap_or_default(),
            "circuitRow": r.source,
            "resolution": "both figures print with the signed delta; the sealed figure is never edited",
        }));
    }
    for e in &contra_edges {
        if !seen_edges.contains(e) {
            blockers.push(format!(
                "slot.19_conflicts.acknowledged: {e} is declared CONTRADICTS but no Mode 2 check finds a mismatch"
            ));
        }
    }

    // 6. Gate: required slots.
    let ps = read_json(&schemas.join("packet-schema.json"))?;
    let mut slots_out = Vec::new();
    let (mut req, mut req_ok) = (0, 0);
    for s in ps["slots"].as_array().into_iter().flatten() {
        let sid = s["id"].as_str().unwrap_or("");
        let required = s["required"].as_bool().unwrap_or(false);
        // `elementTemplate` binds the slot to this room's periods: {cur} and {prior}
        // are period tokens (q3 / m09); `elements` is the canonical 2026-Q3 instance.
        let src = if s["elementTemplate"].is_array() {
            &s["elementTemplate"]
        } else {
            &s["elements"]
        };
        let els: Vec<String> = src
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| {
                x.as_str()
                    .map(|t| t.replace("{cur}", &tok).replace("{prior}", &ptok))
            })
            .collect();
        let states: Vec<String> = els
            .iter()
            .map(|e| trust.get(e).cloned().unwrap_or_else(|| "missing".into()))
            .collect();
        let resolved = if sid == "slot.19_conflicts.acknowledged" {
            !blockers.iter().any(|b| b.starts_with("slot.19"))
        } else if sid.starts_with("slot.17") || sid.starts_with("slot.18") {
            let pre = &sid[..7];
            states.iter().all(|t| t == "Saved") && !blockers.iter().any(|b| b.starts_with(pre))
        } else {
            !els.is_empty() && states.iter().all(|t| t == "Saved" || t == "Absence")
        };
        let state = if sid == "slot.19_conflicts.acknowledged" {
            if resolved {
                "Saved".to_string()
            } else {
                "Needs evidence".to_string()
            }
        } else if states.iter().all(|t| t == &states[0]) && !states.is_empty() {
            states[0].clone()
        } else if resolved {
            "Saved".into()
        } else {
            states
                .iter()
                .find(|t| *t != "Saved")
                .cloned()
                .unwrap_or_else(|| "Needs evidence".into())
        };
        if required {
            req += 1;
            if resolved {
                req_ok += 1;
            } else if sid != "slot.19_conflicts.acknowledged"
                && !sid.starts_with("slot.17")
                && !sid.starts_with("slot.18")
            {
                let detail: Vec<String> = els
                    .iter()
                    .zip(&states)
                    .filter(|(_, t)| *t != "Saved" && *t != "Absence")
                    .map(|(e, t)| {
                        format!("{e} is {t} ({})", why.get(e).cloned().unwrap_or_default())
                    })
                    .collect();
                blockers.push(format!("{sid}: {}", detail.join("; ")));
            } else if sid.starts_with("slot.17") || sid.starts_with("slot.18") {
                for (e, t) in els.iter().zip(&states) {
                    if t != "Saved" {
                        blockers.push(format!("{sid}: {e} is {t}"));
                    }
                }
            }
        }
        slots_out.push(
            json!({"id": sid, "n": s["n"], "name": s["name"], "required": required, "elements": els,
                              "trustState": state, "resolved": resolved}),
        );
    }
    // permissions: only full_owner may acknowledge, restate, supersede or lock (roles.catalog.csv)
    for r in feeds
        .get("ferrow-room-notes")
        .iter()
        .filter(|r| ["ack", "restate", "supersede", "lock"].contains(&r.subject.as_str()))
    {
        if r.source != "full_owner" {
            blockers.push(format!(
                "permissions: {}.{} was written by `{}`; only full_owner may acknowledge, restate, supersede or lock",
                r.subject, r.attribute, r.source
            ));
        }
    }
    // asks lifecycle (open | in_progress | fulfilled | withdrawn | carried)
    for r in feeds
        .get("ferrow-room-notes")
        .iter()
        .filter(|r| r.subject.starts_with("ask.") && r.attribute == "status")
    {
        let n = |a: &str| feeds.note(&r.subject, a).map(|x| x.value.as_str());
        if let Err(e) = history::ask_lifecycle(
            &r.subject,
            &r.value,
            n("carried_from"),
            n("closed_in"),
            &prior_period,
        ) {
            blockers.push(format!("slot.21_asks: {e}"));
        }
    }
    let graph_ok = certs
        .iter()
        .any(|c| c.claim.kind == "graph_structure" && c.verdict == CertVerdict::Certified);
    if !graph_ok {
        blockers.push("graph: the graph_structure claim is not certified".into());
    }
    blockers.sort();
    blockers.dedup();
    let status = if blockers.is_empty() {
        "sealed"
    } else {
        "stopped"
    };

    // 7. KPIs.
    let derived_from = |id: &str| -> Vec<String> {
        edges
            .iter()
            .filter(|e| e["v"] == "DERIVED_FROM" && e["from"] == id)
            .filter_map(|e| e["to"].as_str().map(String::from))
            .collect()
    };
    let kpi_entry = |id: &str| -> Value {
        let n = node(id).cloned().unwrap_or(Value::Null);
        let t = trust.get(id).cloned().unwrap_or_default();
        let printable = t == "Saved";
        let v = value.get(id);
        let absence = match t.as_str() {
            "Absence" => v.map(|x| x.1.clone()),
            "Needs evidence" => Some("needs_evidence".into()),
            _ => None,
        };
        json!({
            "node": id, "kpiRole": n["p"]["kpiRole"], "label": n["name"], "period": n["p"]["period"],
            "unit": if printable { v.map(|x| x.0.clone()) } else { None },
            "value": if printable { v.map(|x| x.1.clone()) } else { None },
            "display": if printable { display.get(id).cloned() } else { None },
            "trustState": t, "why": why.get(id),
            "absenceCode": absence,
            "certificates": cover.get(id).map(|v| v.iter().map(|c| json!({"id": c.cert_id, "verdict": verdict_str(c.verdict), "claim": c.claim_id})).collect::<Vec<_>>()).unwrap_or_default(),
            "source": v.map(|x| json!({"feed": x.2, "row": x.3})),
            "derivedFrom": derived_from(id),
        })
    };
    let kpis: Vec<Value> = KPI_ORDER
        .iter()
        .map(|k| format!("n.kpi.{tok}.{k}"))
        .filter(|id| node(id).is_some())
        .map(|id| kpi_entry(&id))
        .collect();
    let comparatives: Vec<Value> = erd["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|n| {
            n["kind"] == "kpi"
                && n["p"]["period"]
                    .as_str()
                    .map(|p| p != current)
                    .unwrap_or(false)
        })
        .filter_map(|n| n["id"].as_str())
        .map(kpi_entry)
        .collect();

    // 8. Questions, asks, milestones, gaps, sources, narrative.
    let notes = feeds.get("ferrow-room-notes");
    let subjects: BTreeSet<&str> = notes.iter().map(|r| r.subject.as_str()).collect();
    let n_of = |s: &str, a: &str| feeds.note(s, a).map(|r| r.value.clone());
    let mut questions = Vec::new();
    for s in subjects.iter().filter(|s| s.starts_with("q.")) {
        let ans = n_of(s, "answer");
        let cites = ans.as_deref().map(scan::refs).unwrap_or_default();
        let nid = format!("n.{s}");
        questions.push(json!({"id": s, "node": nid, "text": n_of(s, "text"), "askedBy": feeds.note(s, "text").map(|r| r.source.clone()),
            "status": n_of(s, "status"), "answer": ans, "cites": cites,
            "citesResolve": cites.iter().all(|c| node(c).is_some()),
            "firstAnswered": n_of(s, "first_answered"), "remembered": n_of(s, "first_answered").is_some(),
            "trustState": trust.get(&nid)}));
    }
    let asks: Vec<Value> = subjects
        .iter()
        .filter(|s| s.starts_with("ask."))
        .map(|s| {
            let nid = format!("n.{s}");
            json!({"id": s, "node": nid, "type": n_of(s, "type"), "text": n_of(s, "text"), "status": n_of(s, "status"),
                   "openedIn": n_of(s, "opened_in"), "carriedFrom": n_of(s, "carried_from"), "closedIn": n_of(s, "closed_in"),
                   "outcome": n_of(s, "outcome"), "trustState": trust.get(&nid)})
        })
        .collect();
    let milestones: Vec<Value> = subjects
        .iter()
        .filter(|s| s.starts_with("ms."))
        .map(|s| {
            let nid = format!("n.{s}");
            json!({"id": s, "node": nid, "date": n_of(s, "date"), "text": n_of(s, "text"), "trustState": trust.get(&nid),
                   "certificates": cover.get(&nid).map(|v| v.iter().map(|c| c.cert_id.clone()).collect::<Vec<_>>()).unwrap_or_default()})
        })
        .collect();
    let mut gaps = Vec::new();
    for el in &elements {
        let id = el["id"].as_str().unwrap_or("");
        let t = trust.get(id).map(|s| s.as_str()).unwrap_or("");
        if t == "Needs evidence" || t == "Absence" {
            let reason = if el["kind"] == "gap" {
                n_of(id.trim_start_matches("n."), "reason")
            } else {
                why.get(id).cloned()
            };
            gaps.push(json!({"id": id, "name": el["name"], "trustState": t, "reason": reason,
                             "absenceCode": if t == "Absence" { value.get(id).map(|v| v.1.clone()) } else { Some("needs_evidence".into()) }}));
        }
    }
    let mut sources = Vec::new();
    for feed in feeds.manifest["feeds"].as_array().into_iter().flatten() {
        let id = feed["id"].as_str().unwrap_or("");
        sources.push(json!({"id": id, "uri": feed["uri"], "sha256": feed["sha256"], "asOf": feed["as_of"],
            "origin": match id { "update-kpi-derived" => "tracn-mode2", x if x.starts_with("ferrow-sealed-update") || x == "ferrow-vdr-packet" => "memory", _ => "owner" },
            "lockedBy": if id == "ferrow-ledger" { n_of("lock", "ledger").filter(|v| Some(v.as_str()) == feed["sha256"].as_str()).map(|_| "full_owner") } else { None }}));
    }
    let mut narrative_out =
        json!({"status": "Absence", "absenceCode": "no_draft", "sentences": [], "rejected": []});
    let mut scan_env: Option<Envelope> = None;
    if let Some(p) = narrative {
        let mut sentences = Vec::new();
        let mut section_of = Vec::new();
        for sec in ["highlights", "lowlights"] {
            let v = if p.predicted["value"].is_object() {
                &p.predicted["value"]
            } else {
                &p.predicted
            };
            for s in v[sec].as_array().into_iter().flatten() {
                if let Some(s) = s.as_str() {
                    sentences.push(s.to_string());
                    section_of.push(sec);
                }
            }
        }
        let (scans, env) = scan::scan_draft(&sentences, &saved_display, &p.prediction_id)?;
        let keep: Vec<Value> = scans
            .iter()
            .zip(&section_of)
            .filter(|(s, _)| s.pass)
            .map(|(s, sec)| json!({"section": sec, "text": s.sentence, "cites": s.cites, "numerals": s.numerals}))
            .collect();
        let rej: Vec<Value> = scans
            .iter()
            .zip(&section_of)
            .filter(|(s, _)| !s.pass)
            .map(|(s, sec)| json!({"section": sec, "text": s.sentence, "reason": s.reason}))
            .collect();
        narrative_out = json!({"status": "Draft", "provenance": "generated", "prediction": p.prediction_id,
            "label": "GENERATED prose (helper, PCVC-tagged; uncertified prediction). It cites certified nodes; it is not itself a fact.",
            "model": p.model, "replay": p.replay, "scanEnvelope": env.content_hash,
            "sentences": keep, "rejected": rej});
        write_json(&store.join(store::envelope_file(&env)), &env)?;
        let _ = writeln!(
            log,
            "mode2     {} {:?}: {} kept, {} rejected",
            scan::CIRCUIT_ID,
            env.verdict,
            narrative_out["sentences"]
                .as_array()
                .map(|a| a.len())
                .unwrap_or(0),
            narrative_out["rejected"]
                .as_array()
                .map(|a| a.len())
                .unwrap_or(0)
        );
        scan_env = Some(env);
    }
    // owner answers are owner text, but a figure in them must still cite a node
    for q in &questions {
        if let Some(a) = q["answer"].as_str() {
            let sc = scan::scan_sentence(a, &saved_display);
            if !sc.numerals.is_empty() && !sc.pass {
                blockers.push(format!(
                    "slot.26_questions.questions: answer to {} carries an uncited figure",
                    q["id"]
                ));
            }
        }
    }

    let ledger_sha = feeds.manifest["feeds"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["id"] == "ferrow-ledger")
        .and_then(|f| f["sha256"].as_str())
        .unwrap_or("")
        .to_string();
    let schema_sha = sha256_tag(&read(&schemas.join("packet-schema.json"))?);
    let readiness = json!({"gate": if status == "sealed" { "passed" } else { "blocked" }, "required": req, "requiredResolved": req_ok,
        "ratio": if req > 0 { (req_ok as f64 / req as f64 * 1000.0).round() / 1000.0 } else { 0.0 },
        "blockers": blockers, "downgraded": downgraded, "unverifiableChecks": unverifiable,
        "crossCheck": {"checked": xc_checked, "matched": xc_checked - xc_bad.len(), "mismatches": xc_bad,
                       "rule": "every canvas p.value equals the value its p.lockId claim certified (exact cents, tenths, counts)"}});
    let company = json!({"issuerId": n_of("room", "issuer_id"), "legalName": n_of("room", "legal_name"), "node": "n.company", "trustState": trust.get("n.company")});
    let qms = kd::bucket_months(&current).unwrap_or_default();
    let mut packet = json!({
        "kind": "tracn.update-packet", "specVersion": 1, "appId": "tracn.update", "roomId": erd["roomId"],
        "synthetic": erd["synthetic"], "scenario": erd["scenario"],
        "company": company,
        "period": {"id": current, "start": qms.first().map(|m| format!("{m}-01")), "end": kd::period_end(&current), "token": tok, "prior": prior_period},
        "cadence": n_of("room", "cadence"), "cutoff": n_of("room", "cutoff"), "audience": n_of("room", "audience"),
        "definitions": {"burn": n_of("room", "burn_definition"), "arr": n_of("room", "arr_definition"), "runway": "bank cash / T3M operating net burn, floored to 0.1 month", "currency": n_of("room", "currency")},
        "status": status,
        "currentContext": {"erdSha256": sha256_tag(&erd_bytes), "intakeDigest": run.input["intake_digest"], "feedsManifestSha256": run.input["manifest_sha256"],
                           "ledgerSha256": ledger_sha, "packetSchemaSha256": schema_sha,
                           "mode2Envelopes": derived.envelopes.iter().map(|e| json!({"circuit": e.circuit_id, "contentHash": e.content_hash})).collect::<Vec<_>>()},
        "readiness": readiness,
        "slots": slots_out,
        "version": version, "supersedes": supersedes, "restatements": restatements, "history": history_chain,
        "kpis": kpis, "comparatives": comparatives, "series": series,
        "holders": holders,
        "conflicts": conflicts,
        "questions": questions, "asks": asks, "milestones": milestones,
        "narrative": narrative_out,
        "gaps": gaps,
        "sourceRegister": sources,
        "trustRule": "Saved = every covering certificate certified; Draft = founder text or helper prose; Needs evidence = refuted, inconclusive, or uncertified; Absence = a typed owner code. Only Saved figures print as values.",
        "pcvcSavedWrites": 0,
        "contentHash": "",
    });
    let h = sha256_tag(canonical_json(&packet).as_bytes());
    packet["contentHash"] = json!(h);

    // 9. Write the packet (sealed) or the STOP report.
    let pdir = store.join("packet");
    let _ = std::fs::remove_dir_all(&pdir);
    let mut files = Vec::new();
    if status == "sealed" {
        let j = serde_json::to_string_pretty(&packet).map_err(|e| e.to_string())? + "\n";
        write(&pdir.join("update-packet.json"), j.as_bytes())?;
        let c = project::packet_csv(&packet);
        write(&pdir.join("update-packet.csv"), c.as_bytes())?;
        let pdf = project::packet_pdf(&packet);
        write(&pdir.join("update-packet.pdf"), &pdf)?;
        // the room's primary LP roll-up (notes lp.holder_id) keeps its stable path
        let primary = n_of("lp", "holder_id").unwrap_or_default();
        let mut names: Vec<String> = vec![
            "update-packet.json".into(),
            "update-packet.csv".into(),
            "update-packet.pdf".into(),
        ];
        let cat_bytes = read(&schemas.join("visibility.catalog.csv"))?;
        let cat = views::parse_catalog(&String::from_utf8_lossy(&cat_bytes))?;
        let cat_sha = sha256_tag(&cat_bytes);
        let mut vs: Vec<(String, Value)> = vec![
            (
                "founder".into(),
                views::view(&packet, "founder", None, &cat, &cat_sha),
            ),
            (
                "observer".into(),
                views::view(&packet, "observer", None, &cat, &cat_sha),
            ),
        ];
        for h in &holders {
            let hid = h["holderId"].as_str().unwrap_or("");
            vs.push((
                format!("investor.{hid}"),
                views::view(&packet, "investor", Some(hid), &cat, &cat_sha),
            ));
            if h["kind"] == "fund" {
                let lp = project::lp_rollup(&packet, h, &feeds);
                if hid == primary {
                    write(
                        &pdir.join("lp-rollup.json"),
                        (serde_json::to_string_pretty(&lp).map_err(|e| e.to_string())? + "\n")
                            .as_bytes(),
                    )?;
                    write(&pdir.join("lp-rollup.csv"), project::lp_csv(&lp).as_bytes())?;
                    names.push("lp-rollup.json".into());
                    names.push("lp-rollup.csv".into());
                }
                let mut v = views::view(&packet, "lp", Some(hid), &cat, &cat_sha);
                v["lpRollup"] = lp;
                vs.push((format!("lp.{hid}"), v));
            }
        }
        for (name, v) in &vs {
            views::is_subset(v, &packet)
                .map_err(|e| format!("view {name} is not a subset of the packet: {e}"))?;
            write(
                &pdir.join(format!("views/{name}.json")),
                (serde_json::to_string_pretty(v).map_err(|e| e.to_string())? + "\n").as_bytes(),
            )?;
            names.push(format!("views/{name}.json"));
        }
        for f in &names {
            files.push((format!("packet/{f}"), sha256_tag(&read(&pdir.join(f))?)));
        }
        let _ = writeln!(
            log,
            "packet    SEALED {h}  ({req_ok}/{req} required, {} contradiction(s) kept, {} gap(s))",
            packet["conflicts"].as_array().map(|a| a.len()).unwrap_or(0),
            packet["gaps"].as_array().map(|a| a.len()).unwrap_or(0)
        );
    } else {
        let stop = json!({"kind": "tracn.update-stop", "status": "stopped", "period": current, "readiness": packet["readiness"],
            "rule": "No packet is sealed while a required slot is not Saved or Absence, or a contradiction is unacknowledged. Nothing is averaged or guessed to get past the gate.",
            "contentHash": h});
        write_json(&pdir.join("STOP.json"), &stop)?;
        files.push((
            "packet/STOP.json".into(),
            sha256_tag(&read(&pdir.join("STOP.json"))?),
        ));
        let _ = writeln!(
            log,
            "packet    STOPPED ({req_ok}/{req} required) {} blocker(s):",
            blockers.len()
        );
        for b in &blockers {
            let _ = writeln!(log, "            - {b}");
        }
    }
    let _ = scan_env;
    Ok(Compiled {
        status: status.into(),
        blockers,
        packet,
        packet_dir: pdir,
        trust,
        why,
        cover,
        certs,
        run,
        erd,
        erd_bytes,
        erd_path,
        saved_display,
        files,
        log,
    })
}
