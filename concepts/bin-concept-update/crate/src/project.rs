//! Projections of a sealed update packet: CSV, PDF (with vector trend charts), the
//! per-fund LP roll-ups, and the role views (founder, investor per holder, LP per fund,
//! observer). Every function here is pure over the packet JSON (and, for the LP
//! roll-up, the pinned VDR rows): no I/O, no clock, so another app can lift them.

use crate::compile::Feeds;
use crate::pdf::{Bars, Doc, Style};
use opgrok_concept_update_kpi::derive as kd;
use serde_json::{json, Value};

pub fn csv_cell(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn s(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(x) => x.clone(),
        other => other.to_string(),
    }
}

pub fn packet_csv(p: &Value) -> String {
    let mut out =
        String::from("section,id,label,period,unit,value,display,trust_state,certificates,note\n");
    let mut line = |cells: Vec<String>| {
        out.push_str(
            &cells
                .iter()
                .map(|c| csv_cell(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    };
    for (sec, key) in [("kpi", "kpis"), ("comparative", "comparatives")] {
        for k in p[key].as_array().into_iter().flatten() {
            let certs: Vec<String> = k["certificates"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|c| s(&c["id"]))
                .collect();
            line(vec![
                sec.into(),
                s(&k["node"]),
                s(&k["label"]),
                s(&k["period"]),
                s(&k["unit"]),
                s(&k["value"]),
                s(&k["display"]),
                s(&k["trustState"]),
                certs.join(" "),
                s(&k["absenceCode"]),
            ]);
        }
    }
    for c in p["conflicts"].as_array().into_iter().flatten() {
        let certs: Vec<String> = c["certificates"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| s(&c["id"]))
            .collect();
        line(vec![
            "contradiction".into(),
            s(&c["edge"]),
            s(&c["kind"]),
            s(&c["period"]),
            s(&c["ledger"]["unit"]),
            format!(
                "reported {} | ledger {} | delta {}",
                s(&c["reported"]["value"]),
                s(&c["ledger"]["value"]),
                s(&c["delta"])
            ),
            s(&c["deltaDisplay"]),
            if c["acknowledged"] == true {
                "acknowledged".into()
            } else {
                "unacknowledged".into()
            },
            certs.join(" "),
            "averaged false".into(),
        ]);
    }
    for g in p["gaps"].as_array().into_iter().flatten() {
        line(vec![
            "gap".into(),
            s(&g["id"]),
            s(&g["name"]),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            s(&g["trustState"]),
            String::new(),
            s(&g["absenceCode"]),
        ]);
    }
    for a in p["asks"].as_array().into_iter().flatten() {
        line(vec![
            "ask".into(),
            s(&a["id"]),
            s(&a["text"]),
            String::new(),
            String::new(),
            s(&a["type"]),
            String::new(),
            s(&a["trustState"]),
            String::new(),
            s(&a["status"]),
        ]);
    }
    for q in p["questions"].as_array().into_iter().flatten() {
        line(vec![
            "question".into(),
            s(&q["id"]),
            s(&q["text"]),
            String::new(),
            String::new(),
            s(&q["status"]),
            String::new(),
            s(&q["trustState"]),
            String::new(),
            s(&q["answer"]),
        ]);
    }
    line(vec![
        "packet".into(),
        "contentHash".into(),
        s(&p["status"]),
        s(&p["period"]["id"]),
        String::new(),
        s(&p["contentHash"]),
        String::new(),
        String::new(),
        String::new(),
        "same Current Context + same schema hash -> same bytes".into(),
    ]);
    out
}

fn pad(s: &str, n: usize) -> String {
    let mut x = s.to_string();
    while x.chars().count() < n {
        x.push(' ');
    }
    x
}

pub fn packet_pdf(p: &Value) -> Vec<u8> {
    let mut d = Doc::new();
    let co = s(&p["company"]["legalName"]);
    d.line(
        Style::Title,
        &format!("{co} - Investor update {}", s(&p["period"]["id"])),
    );
    d.line(
        Style::Small,
        &format!(
            "Period {} to {}   Cadence {}   Cut-off {}   Audience {}",
            s(&p["period"]["start"]),
            s(&p["period"]["end"]),
            s(&p["cadence"]),
            s(&p["cutoff"]),
            s(&p["audience"])
        ),
    );
    d.line(
        Style::Small,
        &format!(
            "Status {}   Readiness {}/{} required   Packet {}",
            s(&p["status"]).to_uppercase(),
            s(&p["readiness"]["requiredResolved"]),
            s(&p["readiness"]["required"]),
            s(&p["contentHash"])
        ),
    );
    d.line(Style::Warn, "SYNTHETIC DATA - fictional company; every figure is invented (bin-concept-update smoke data).");
    d.rule();
    d.line(
        Style::Heading,
        "FACTS - certified KPIs (Saved; each figure names its certificate)",
    );
    for k in p["kpis"].as_array().into_iter().flatten() {
        if k["trustState"] != "Saved" {
            continue;
        }
        let cert = k["certificates"]
            .as_array()
            .and_then(|a| a.iter().find(|c| c["verdict"] == "certified"))
            .map(|c| s(&c["id"]))
            .unwrap_or_default();
        d.line(
            Style::Mono,
            &format!(
                "  {} {} Saved  [{}]",
                pad(&s(&k["label"]), 28),
                pad(&s(&k["display"]), 16),
                cert
            ),
        );
    }
    d.line(Style::Text, "Definitions");
    d.line(Style::Small, &format!("  burn: {} (disbursements minus collections; financing excluded)   ARR: {}   runway: {}",
        s(&p["definitions"]["burn"]), s(&p["definitions"]["arr"]), s(&p["definitions"]["runway"])));
    trends(&mut d, p);
    history(&mut d, p);
    d.blank();
    d.line(
        Style::Heading,
        "CONTRADICTIONS - kept, never averaged (CONTRADICTS edges)",
    );
    let cs = p["conflicts"].as_array().cloned().unwrap_or_default();
    if cs.is_empty() {
        d.line(
            Style::Text,
            "  none: every reported figure reconciles to the ledger",
        );
    }
    for c in &cs {
        d.line(
            Style::Mono,
            &format!(
                "  {} {} {}",
                pad(&s(&c["edge"]), 16),
                pad(&s(&c["kind"]), 34),
                if c["acknowledged"] == true {
                    "acknowledged"
                } else {
                    "UNACKNOWLEDGED"
                }
            ),
        );
        d.line(
            Style::Mono,
            &format!(
                "      reported {} ({})  ledger {} ({})  delta {}",
                s(&c["reported"]["display"]),
                s(&c["reported"]["node"]),
                s(&c["ledger"]["display"]),
                s(&c["ledger"]["node"]),
                s(&c["deltaDisplay"])
            ),
        );
    }
    d.blank();
    d.line(Style::Heading, "NEEDS EVIDENCE AND ABSENCE");
    for g in p["gaps"].as_array().into_iter().flatten() {
        if g["id"]
            .as_str()
            .map(|x| x.starts_with("e."))
            .unwrap_or(false)
        {
            continue;
        }
        d.line(
            Style::Mono,
            &format!(
                "  {} {} {}",
                pad(&s(&g["id"]), 22),
                pad(&s(&g["trustState"]), 15),
                s(&g["reason"])
            ),
        );
    }
    d.blank();
    d.line(
        Style::Heading,
        "COMPARATIVES (prior periods, ledger and sealed memory)",
    );
    for k in p["comparatives"].as_array().into_iter().flatten() {
        let shown = if k["trustState"] == "Saved" {
            s(&k["display"])
        } else {
            s(&k["trustState"])
        };
        d.line(
            Style::Mono,
            &format!(
                "  {} {} {}",
                pad(&s(&k["label"]), 34),
                pad(&shown, 16),
                s(&k["period"])
            ),
        );
    }
    d.blank();
    d.line(Style::Heading, "MILESTONES");
    for m in p["milestones"].as_array().into_iter().flatten() {
        d.line(
            Style::Text,
            &format!(
                "  {}  {}  ({})",
                s(&m["date"]),
                s(&m["text"]),
                s(&m["trustState"])
            ),
        );
    }
    d.line(Style::Heading, "ASKS");
    for a in p["asks"].as_array().into_iter().flatten() {
        d.line(
            Style::Text,
            &format!(
                "  [{}] {}  ({}{})",
                s(&a["type"]),
                s(&a["text"]),
                s(&a["status"]),
                if a["carriedFrom"].is_null() {
                    String::new()
                } else {
                    format!(", carried from {}", s(&a["carriedFrom"]))
                }
            ),
        );
    }
    d.line(
        Style::Heading,
        "INVESTOR QUESTIONS (answered once, remembered)",
    );
    for q in p["questions"].as_array().into_iter().flatten() {
        d.line(
            Style::Text,
            &format!("  Q {}  [{}]", s(&q["text"]), s(&q["status"])),
        );
        if !q["answer"].is_null() {
            d.line(Style::Small, &format!("    A {}", s(&q["answer"])));
        }
    }
    d.blank();
    let n = &p["narrative"];
    d.line(
        Style::Heading,
        "NARRATIVE - helper Draft (GENERATED prose; prediction, uncertified)",
    );
    if n["status"] == "Draft" {
        d.line(Style::Small, &format!("  from {} (uncertified prediction, {}); every figure below quotes a cited Saved node",
            s(&n["prediction"]), if n["replay"] == true { "replay fixture" } else { "model" }));
        for sec in ["highlights", "lowlights"] {
            d.line(Style::Text, &format!("  {sec}"));
            for x in n["sentences"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|x| x["section"] == sec)
            {
                d.line(Style::Text, &format!("    - {}", s(&x["text"])));
            }
        }
        let rej = n["rejected"].as_array().cloned().unwrap_or_default();
        if !rej.is_empty() {
            d.line(
                Style::Small,
                &format!(
                    "  rejected by numerals.scan ({}), never printed as prose:",
                    rej.len()
                ),
            );
            for x in rej {
                d.line(Style::Small, &format!("    x {}", s(&x["reason"])));
            }
        }
    } else {
        d.line(Style::Text, "  Absence no_draft");
    }
    d.blank();
    d.line(Style::Heading, "SOURCE REGISTER");
    for x in p["sourceRegister"].as_array().into_iter().flatten() {
        d.line(
            Style::Mono,
            &format!(
                "  {} {} {}",
                pad(&s(&x["id"]), 24),
                pad(&s(&x["origin"]), 12),
                s(&x["sha256"])
            ),
        );
    }
    d.blank();
    d.line(Style::Small, "Saved figures print as values. Draft, Needs evidence and Absence print as states. The helper drafted prose only; it wrote no number.");
    d.line(
        Style::Small,
        &format!(
            "Same Current Context + same schema hash -> same bytes. Schema {}",
            s(&p["currentContext"]["packetSchemaSha256"])
        ),
    );
    d.render(&format!("{co} investor update {}", s(&p["period"]["id"])))
}

/// The LP roll-up row for one fund holder: the same certified nodes, projected into
/// the per-investment fields an LP report carries. `h` is the holder entry from
/// `packet.holders`; fund marks stay typed Absences (the GP's, never derived).
pub fn lp_rollup(p: &Value, h: &Value, feeds: &Feeds) -> Value {
    let kpi = |role: &str| {
        p["kpis"]
            .as_array()
            .and_then(|a| a.iter().find(|k| k["kpiRole"] == role))
            .cloned()
            .unwrap_or(Value::Null)
    };
    let field = |name: &str, ilpa: &str, visible: &str, k: &Value| {
        json!({"field": name, "value": k["value"], "unit": k["unit"], "display": k["display"], "trustState": k["trustState"],
               "absenceCode": k["absenceCode"], "node": k["node"],
               "certificate": k["certificates"].as_array().and_then(|a| a.iter().find(|c| c["verdict"] == "certified")).map(|c| c["id"].clone()),
               "ilpaAnalog": ilpa, "visibleAnalog": visible})
    };
    let holding = |name: &str, key: &str, ilpa: &str| {
        let f = &h["fields"][key];
        json!({"field": name, "value": f["value"], "unit": f["unit"], "display": f["display"],
               "trustState": h["trustState"], "node": h["node"], "certificate": f["certificate"],
               "origin": "memory: sealed VDR deal artifact", "ilpaAnalog": ilpa})
    };
    let note = |s: &str, a: &str| feeds.note(s, a).map(|r| r.value.clone());
    let absent = |name: &str, code: Option<String>, ilpa: &str| json!({"field": name, "value": null, "trustState": "Absence", "absenceCode": code, "ilpaAnalog": ilpa});
    let rev_field = if p["cadence"] == "monthly" {
        "revenueMonth"
    } else {
        "revenueQuarter"
    };
    let rows = vec![
        holding("instrument", "instrument", "security type"),
        holding(
            "investedCapital",
            "investedCapital",
            "total invested (cost)",
        ),
        holding("ownershipFd", "ownershipFd", "fully diluted ownership %"),
        absent(
            "reportedValue",
            note("lp", "fair_value"),
            "reported value (GP mark)",
        ),
        absent(
            "companyAssessment",
            note("lp", "assessment"),
            "on / above / below plan",
        ),
        absent(
            "revenueTtm",
            Some("insufficient_history".into()),
            "TTM revenue",
        ),
        field(
            rev_field,
            "period revenue (current metrics)",
            "Revenue",
            &kpi("revenue"),
        ),
        field("arr", "ARR (company-reported metric)", "ARR", &kpi("arr")),
        field("cash", "cash (balance sheet)", "Cash Balance", &kpi("cash")),
        field(
            "netBurnT3M",
            "net burn (not an ILPA field; venture practice)",
            "Cash Burn",
            &kpi("burn"),
        ),
        field(
            "runwayMonths",
            "runway (venture practice)",
            "Runway",
            &kpi("runway"),
        ),
        field("headcount", "employees", "Headcount", &kpi("headcount")),
    ];
    let open = p["conflicts"].as_array().map(|a| a.len()).unwrap_or(0);
    json!({
        "kind": "tracn.lp-rollup", "specVersion": 1, "synthetic": p["synthetic"],
        "fund": h["name"], "holderId": h["holderId"], "reportingPeriod": p["period"]["id"], "asOf": p["period"]["end"], "currency": p["definitions"]["currency"],
        "company": p["company"], "packet": {"contentHash": p["contentHash"], "status": p["status"], "version": p["version"]},
        "contradictionsKept": open,
        "fields": rows,
        "rule": "Investor-side projection of the same certified nodes. A field prints a value only when its node is Saved; every other field is a typed Absence. Fund marks (reported value, assessment) are the GP's and are never derived by the app.",
        "shape": "Inspired by the ILPA Portfolio Company Metrics Template and the ILPA Quarterly Reporting Standards per-investment fields; not a reproduction of either.",
    })
}

pub fn lp_csv(lp: &Value) -> String {
    let mut out = String::from("fund,holder_id,period,company,field,value,unit,display,trust_state,absence_code,certificate,ilpa_analog\n");
    for f in lp["fields"].as_array().into_iter().flatten() {
        let cells = [
            s(&lp["fund"]),
            s(&lp["holderId"]),
            s(&lp["reportingPeriod"]),
            s(&lp["company"]["issuerId"]),
            s(&f["field"]),
            s(&f["value"]),
            s(&f["unit"]),
            s(&f["display"]),
            s(&f["trustState"]),
            s(&f["absenceCode"]),
            s(&f["certificate"]),
            s(&f["ilpaAnalog"]),
        ];
        out.push_str(
            &cells
                .iter()
                .map(|c| csv_cell(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

/// Compact money for chart labels: `$1.23M`, `$163k`, `$950`.
pub fn compact_usd(cents: i64) -> String {
    let d = cents as f64 / 100.0;
    if d.abs() >= 1_000_000.0 {
        format!("${:.2}M", d / 1_000_000.0)
    } else if d.abs() >= 1_000.0 {
        format!("${:.0}k", d / 1_000.0)
    } else {
        format!("${d:.0}")
    }
}

/// TRENDS: monthly bank cash and MRR bars from the pinned, owner-locked ledger. The
/// period-end bar is highlighted; the caption says whether it equals the certified KPI.
fn trends(d: &mut Doc, p: &Value) {
    let sr = &p["series"];
    if sr.is_null() {
        return;
    }
    d.blank();
    d.line(
        Style::Heading,
        "TRENDS - monthly, from the locked ledger export",
    );
    for (key, title) in [
        (
            "cash",
            "Bank cash at month end (bank statement closing balance)",
        ),
        ("mrr", "MRR at month end (billing export, live contracts)"),
    ] {
        let pts = sr[key].as_array().cloned().unwrap_or_default();
        if pts.is_empty() {
            continue;
        }
        let values: Vec<i64> = pts
            .iter()
            .map(|x| kd::parse_unit("USD", &s(&x["value"])).unwrap_or(0))
            .collect();
        d.line(Style::Text, &format!("  {title}"));
        d.bars(Bars {
            labels: pts.iter().map(|x| s(&x["month"])).collect(),
            value_text: values.iter().map(|v| compact_usd(*v)).collect(),
            values,
            highlight_last: sr["endMatchesCertified"][key] == true,
        });
        d.line(
            Style::Small,
            &format!(
                "  Period-end bar {} the certified {key} KPI. Source {} {}.",
                if sr["endMatchesCertified"][key] == true {
                    "equals"
                } else {
                    "DOES NOT equal"
                },
                s(&sr["source"]["feed"]),
                s(&sr["source"]["sha256"])
            ),
        );
    }
}

/// HISTORY: version, the packet this one supersedes, restatements, the sealed chain.
fn history(d: &mut Doc, p: &Value) {
    d.blank();
    d.line(
        Style::Heading,
        "HISTORY - versions and restatements (sealed packets are never edited)",
    );
    d.line(
        Style::Text,
        &format!(
            "  Version {} of {}{}",
            s(&p["version"]),
            s(&p["period"]["id"]),
            if p["supersedes"].is_null() {
                String::new()
            } else {
                format!(
                    "; supersedes version {} ({}) because: {}",
                    s(&p["supersedes"]["version"]),
                    s(&p["supersedes"]["contentHash"]),
                    s(&p["supersedes"]["reason"])
                )
            }
        ),
    );
    for r in p["restatements"].as_array().into_iter().flatten() {
        d.line(
            Style::Mono,
            &format!(
                "  restated {} was {} now {} delta {} ({})",
                pad(&s(&r["kpiRole"]), 10),
                s(&r["wasDisplay"]),
                s(&r["nowDisplay"]),
                s(&r["deltaDisplay"]),
                if r["acknowledged"] == true {
                    "acknowledged"
                } else {
                    "UNACKNOWLEDGED"
                }
            ),
        );
    }
    for h in p["history"].as_array().into_iter().flatten() {
        d.line(
            Style::Small,
            &format!(
                "  {} {} v{} {}",
                pad(&s(&h["relation"]), 18),
                pad(&s(&h["period"]), 8),
                s(&h["version"]),
                s(&h["contentHash"])
            ),
        );
    }
}
