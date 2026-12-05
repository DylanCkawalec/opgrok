//! A self-contained preview page (docs/out/preview/index.html): the ERD rendered as
//! a layered SVG with every node and edge tagged certified / simulated / generated /
//! refuted / inconclusive / none, the projected trust state, the packet summary and
//! the six frame states the design/frames screenshots use (`?frame=01..06`). All data
//! is embedded; no fetch, no network, no key.

use serde_json::{json, Value};
use std::collections::BTreeMap;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const LAYER: [(&str, usize); 15] = [
    ("company", 0),
    ("investor", 0),
    ("process", 0),
    ("period", 1),
    ("packet", 1),
    ("evidence", 1),
    ("kpi", 2),
    ("statement", 3),
    ("question", 4),
    ("ask", 4),
    ("milestone", 4),
    ("narrative", 4),
    ("lp_report", 4),
    ("gap", 4),
    ("", 4),
];

pub fn render(
    graph: &Value,
    packet: &Value,
    useful: &Value,
    resolution: &Value,
    smoke: Option<&Value>,
) -> String {
    let nodes = graph["nodes"].as_array().cloned().unwrap_or_default();
    let edges = graph["edges"].as_array().cloned().unwrap_or_default();
    let layer = |k: &str| {
        LAYER
            .iter()
            .find(|(x, _)| *x == k)
            .map(|x| x.1)
            .unwrap_or(4)
    };
    let mut cols: BTreeMap<usize, Vec<&Value>> = BTreeMap::new();
    for n in &nodes {
        cols.entry(layer(n["kind"].as_str().unwrap_or("")))
            .or_default()
            .push(n);
    }
    let (cw, rh, w0) = (250, 26, 16);
    let mut pos: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut h = 0;
    for (c, ns) in &cols {
        for (i, n) in ns.iter().enumerate() {
            let x = w0 + (*c as i64) * cw;
            let y = 20 + i as i64 * rh;
            pos.insert(n["id"].as_str().unwrap_or("").to_string(), (x, y));
            h = h.max(y + 40);
        }
    }
    let width = w0 * 2 + 5 * cw;
    let mut svg = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {width} {h}' width='{width}' height='{h}' class='erd'>");
    for e in &edges {
        let (Some(a), Some(b)) = (
            pos.get(e["from"].as_str().unwrap_or("")),
            pos.get(e["to"].as_str().unwrap_or("")),
        ) else {
            continue;
        };
        let st = e["status"].as_str().unwrap_or("none");
        let v = e["v"].as_str().unwrap_or("");
        let cls = if v == "CONTRADICTS" {
            "contra".to_string()
        } else {
            st.to_string()
        };
        let (x1, y1) = (a.0 + 210, a.1 + 9);
        let (x2, y2) = (b.0, b.1 + 9);
        let (x1, x2) = match a.0.cmp(&b.0) {
            std::cmp::Ordering::Greater => (a.0, b.0 + 210),
            std::cmp::Ordering::Equal => (a.0 + 210, b.0 + 210),
            std::cmp::Ordering::Less => (x1, x2),
        };
        svg.push_str(&format!(
            "<path class='e {cls}' d='M{x1},{y1} C{},{y1} {},{y2} {x2},{y2}'><title>{} {} ({st}, {})</title></path>",
            (x1 + x2) / 2 + if a.0 == b.0 { 40 } else { 0 }, (x1 + x2) / 2 + if a.0 == b.0 { 40 } else { 0 },
            esc(e["id"].as_str().unwrap_or("")), v, esc(e["trustState"].as_str().unwrap_or(""))
        ));
    }
    for n in &nodes {
        let id = n["id"].as_str().unwrap_or("");
        let (x, y) = pos[id];
        let st = n["status"].as_str().unwrap_or("none");
        let tr = n["trustState"].as_str().unwrap_or("");
        let tag = match st {
            "certified" => "C",
            "simulated" => "S",
            "generated" => "G",
            "refuted" => "R",
            "inconclusive" => "I",
            _ => "-",
        };
        svg.push_str(&format!(
            "<g class='n {st}'><rect x='{x}' y='{y}' width='210' height='19' rx='4'/><text x='{}' y='{}'>{tag} {} <tspan class='t'>{}</tspan></text><title>{} - {} - {st} - {tr}</title></g>",
            x + 6, y + 13, esc(id), esc(tr), esc(id), esc(n["name"].as_str().unwrap_or("")),
        ));
    }
    svg.push_str("</svg>");
    let data = json!({"packet": {"status": packet["status"], "readiness": packet["readiness"], "kpis": packet["kpis"], "conflicts": packet["conflicts"],
                     "gaps": packet["gaps"], "narrative": packet["narrative"], "contentHash": packet["contentHash"], "asks": packet["asks"], "questions": packet["questions"]},
                     "usefulness": useful, "probes": resolution["counts"], "smoke": smoke});
    let data_s = serde_json::to_string(&data)
        .unwrap_or_default()
        .replace("</", "<\\/");
    format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>bin-concept-update preview</title>
<style>
body{{font:13px/1.45 -apple-system,Segoe UI,Helvetica,Arial,sans-serif;margin:0;color:#1d2330;background:#f6f7f9}}
header{{padding:10px 16px;background:#18202e;color:#fff;display:flex;gap:12px;align-items:center}}
header .tag{{background:#2d3a52;padding:2px 8px;border-radius:10px;font-size:11px}} .state{{margin-left:auto;font-weight:600}}
main{{display:grid;grid-template-columns:300px 1fr;gap:12px;padding:12px}} section,nav{{background:#fff;border:1px solid #dde1e7;border-radius:8px;padding:10px 12px}}
h2{{font-size:14px;margin:4px 0 8px}} h3{{font-size:12px;margin:12px 0 4px;color:#3a4a66;text-transform:uppercase;letter-spacing:.04em}}
.row{{display:flex;justify-content:space-between;gap:8px;border-bottom:1px solid #eef0f3;padding:3px 0}}
.pill{{font-size:11px;padding:1px 7px;border-radius:9px;background:#e9ecf1;white-space:nowrap}}
.Saved,.certified{{background:#dff3e4;color:#14532d}} .Draft,.generated{{background:#ede7fb;color:#4c1d95}} .Needs.evidence,.inconclusive,.refuted{{background:#fde8d8;color:#7c2d12}} .Absence{{background:#e5e7eb;color:#374151}}
.warn{{background:#fff4e5;border:1px solid #f3c27a;padding:6px 8px;border-radius:6px;margin:6px 0}}
svg.erd{{max-width:100%;height:auto;background:#fbfcfd;border:1px solid #e3e6ea;border-radius:6px}}
svg .n rect{{fill:#eef1f5;stroke:#9aa5b5}} svg .n.certified rect{{fill:#dff3e4;stroke:#2f855a}} svg .n.generated rect{{fill:#ede7fb;stroke:#6b46c1;stroke-dasharray:3 2}}
svg .n.refuted rect,svg .n.inconclusive rect{{fill:#fde8d8;stroke:#c05621}} svg text{{font:10px ui-monospace,Menlo,monospace}} svg .t{{fill:#555}}
svg .e{{fill:none;stroke:#b8c0cc;stroke-width:1}} svg .e.certified{{stroke:#48a868}} svg .e.generated{{stroke:#8b6fd6;stroke-dasharray:4 3}} svg .e.contra{{stroke:#d9480f;stroke-width:2}} svg .e.inconclusive,svg .e.refuted{{stroke:#dd8a4a}}
.legend span{{margin-right:10px}} footer{{padding:8px 16px;color:#667;font-size:11px}}
</style></head>
<body>
<header><b>Update</b> <span class="tag">bin-concept-update</span> <span class="tag">SYNTHETIC: Ferrow Systems Inc. (fictional)</span><span id="state" class="state"></span></header>
<main>
<nav id="rail"></nav>
<section id="canvas"><h2>What happened this period, and which figures are certified?</h2>
<div class="legend"><span class="pill certified">C certified</span><span class="pill">S simulated</span><span class="pill generated">G generated (prediction, never a fact)</span><span class="pill refuted">R refuted / I inconclusive</span><span class="pill">- uncovered</span><span class="pill refuted">orange edge = CONTRADICTS</span></div>
<div id="frame"></div>
<h3 id="erdh">ERD (pack graph, tagged by certificate status)</h3>
{svg}
</section>
</main>
<footer>Rendered by bin-concept-update from docs/out/graph.json and docs/out/packet/. Preview only, not a shipped tab. No network, no xAI call.</footer>
<script>
const D = {data_s};
const frame = new URLSearchParams(location.search).get("frame") || "05";
const STATES = {{"01":"Unbound","02":"Filling","03":"Proposal (helper Draft)","04":"Contradiction and Absence","05":"Ready","06":"Sealed packet"}};
document.getElementById("state").textContent = frame + " " + STATES[frame];
if (frame <= "04") document.getElementById("erdh").textContent = "ERD as sealed at the end of this build (reference; this frame shows an earlier state)";
const el = h => {{ const d = document.createElement("div"); d.innerHTML = h; return d; }};
const rail = document.getElementById("rail"), f = document.getElementById("frame"), P = D.packet;
rail.append(el(frame <= "03" ? (frame === "01" ? `<h2>Face 0 / ${{P.readiness.required}} required</h2>` : `<h2>Face: filling (${{P.readiness.required}} required)</h2>`) : `<h2>Face ${{P.readiness.requiredResolved}} / ${{P.readiness.required}} required</h2>`));
(P.kpis||[]).forEach(k => {{
  let st = k.trustState, label = st === "Saved" ? k.display : (k.absenceCode || st);
  if (frame === "01") {{ st = "none"; label = "waits"; }}
  if (frame === "02" && st === "Saved" && ["growth","runway","burn"].includes(k.kpiRole)) {{ st = "Draft"; label = "computing"; }}
  rail.append(el(`<div class="row"><span>${{k.label}}</span><span class="pill ${{st}}">${{label}}</span></div>`));
}});
rail.append(el(`<h3>Probes resolved at${{frame <= "04" ? " (end of build)" : ""}}</h3>`));
Object.entries(D.probes||{{}}).forEach(([k,v]) => rail.append(el(`<div class="row"><span>${{k}}</span><span class="pill">${{v}}</span></div>`)));
if (D.smoke) {{ rail.append(el(`<h3>Smoke</h3>`)); (D.smoke.results||[]).forEach(s => rail.append(el(`<div class="row"><span>${{s.scenario}}</span><span class="pill ${{s.pass?'certified':'refuted'}}">${{s.status}} ${{s.pass?'as expected':'UNEXPECTED'}}</span></div>`))); }}
if (frame === "01") f.append(el(`<p>Unbound. The room has a company and a cut-off; no export is pinned yet.</p>`));
if (frame === "02") f.append(el(`<p>Filling: the ledger export is pinned; Mode 2 derives burn, runway and growth; Mode 1 certifies each claim.</p>`));
if (frame === "03") {{
  const n = P.narrative||{{}};
  f.append(el(`<h3>Helper Draft (GENERATED prose; prediction ${{n.prediction||''}}, uncertified)</h3>`));
  (n.sentences||[]).forEach(s => f.append(el(`<div class="row"><span>${{s.text}}</span><span class="pill Saved">passes numerals.scan</span></div>`)));
  (n.rejected||[]).forEach(s => f.append(el(`<div class="row"><span>${{s.text}}</span><span class="pill refuted">rejected</span></div>`)));
}}
if (frame === "04" || frame === "05" || frame === "06") {{
  f.append(el(`<h3>CONTRADICTS (kept, never averaged)</h3>`));
  (P.conflicts||[]).forEach(c => f.append(el(`<div class="row"><span>${{c.edge}} ${{c.kind}}: reported ${{c.reported.display}} vs ledger ${{c.ledger.display}} (delta ${{c.deltaDisplay}})</span><span class="pill ${{c.acknowledged?'Saved':'refuted'}}">${{c.acknowledged?'acknowledged':'unacknowledged'}}</span></div>`)));
  f.append(el(`<h3>Needs evidence / Absence</h3>`));
  (P.gaps||[]).filter(g => g.id.startsWith("n.")).forEach(g => f.append(el(`<div class="row"><span>${{g.id}} ${{g.reason||''}}</span><span class="pill ${{g.trustState}}">${{g.trustState}}</span></div>`)));
}}
if (frame >= "05" && D.usefulness) {{
  const m = D.usefulness.output.metrics;
  f.append(el(`<h3>Usefulness (Mode 2)</h3><p>${{m.backed}} of ${{m.total_elements}} ERD elements backed = ${{(100*m.usefulness).toFixed(1)}}%; generated-only ${{m.generated_only}}.</p>`));
}}
if (frame === "06") f.append(el(`<div class="warn">Packet ${{P.status.toUpperCase()}} ${{P.contentHash}}. JSON + CSV + PDF in out/packet/, LP roll-up beside it. Same Current Context, same bytes.</div>`));
</script>
</body></html>
"#
    )
}
