// Reads only files the binary wrote next to this folder (../). No network beyond this folder, no key.
const frame = new URLSearchParams(location.search).get("frame") || "05";
const STATES = {"01": "Unbound", "02": "Filling", "03": "Proposal (helper Draft)", "04": "Absence", "05": "Ready", "06": "Sealed"};
const get = (p, t) => fetch("../" + p).then(r => r.ok ? (t ? r.text() : r.json()) : null).catch(() => null);
const el = (h) => { const d = document.createElement("div"); d.innerHTML = h; return d; };
Promise.all([get("INDEX.json"), get("usefulness/tracn.desk.json"), get("graph.json"), get("CERTIFICATE.json"), get("TRACE.txt", true), get("sources/source.json")])
.then(([index, use, graph, cert, trace, sources]) => {
  document.getElementById("state").textContent = frame + " " + STATES[frame];
  const certs = (index && index.certificates) || [];
  const preds = (index && index.predictions) || [];
  const rail = document.getElementById("rail");
  rail.append(el("<h2>Rail 24 / 10</h2>"));
  const req = ["Issuer", "As-of", "Question", "Period of metric", "Recommendation", "What was not seen", "Cut-off", "Audience", "Source register", "Price target"];
  req.forEach((q, i) => {
    let st = "none", label = "waits";
    if (frame >= "05") { st = "certified"; label = "resolved"; }
    else if (frame >= "02" && i < 3) { st = "draft"; label = "filling"; }
    if (frame >= "04" && q === "Price target") { st = "absence"; label = "Absence price_unlocked"; }
    rail.append(el(`<div class="row"><span>${q}</span><span class="pill ${st}">${label}</span></div>`));
  });
  const c = document.getElementById("canvas");
  c.append(el("<h2>What is the view, and which figures are locked?</h2>"));
  if (frame === "01") { c.append(el("<p>Unbound. Cut-off empty. No certificates yet.</p>")); }
  if (frame >= "02") {
    c.append(el("<h3>Intake claims (certified by bin-concept-desk)</h3>"));
    certs.forEach(x => c.append(el(`<div class="row"><span>${x.claim_id}</span><span class="pill ${x.verdict}">${x.verdict}</span></div>`)));
  }
  if (frame === "02") c.append(el("<p>scanNumerals: the view cites 1,500,000 with no lock id; the locked figure is 1,250,000 (refuted).</p>"));
  if (frame === "03") {
    c.append(el("<h3>pcvc lookup: lookupFiling (Draft, coverage only)</h3>"));
    c.append(el(`<div class="row"><span>filingDate (p.10)</span><span class="pill draft">Draft pointer</span></div><div class="row"><span>price</span><span class="pill none">no field</span></div>`));
  }
  if (frame === "04") c.append(el(`<h3>Typed Absence</h3><div class="row"><span>price target</span><span class="pill absence">price_unlocked</span></div><div class="row"><span>model file</span><span class="pill absence">no_model</span></div>`));
  if (frame >= "05" && use) {
    const m = use.output.metrics;
    c.append(el(`<h3>Usefulness (Mode 2)</h3><p>${m.backed} of ${m.total_elements} ERD elements backed = ${(100 * m.usefulness).toFixed(1)}%; generated-only ${m.generated_only}.</p>`));
  }
  if (frame === "06" && cert) {
    c.append(el(`<h3>Sealed pack</h3><p>CERTIFICATE.json ${cert.certificateSha256.slice(0, 23)}…; members ${Object.keys(cert.members).join(", ")}; generatedSavedWrites ${cert.generatedSavedWrites}. tamper/graph.json fails closed.</p>`));
  }
  const a = document.getElementById("activity");
  a.append(el("<h2>Activity</h2>"));
  if (frame >= "05") preds.forEach(p => a.append(el(`<div class="row"><span>${p.id}</span><span class="pill generated">GENERATED, not a fact</span></div>`)));
  if (frame >= "03" && sources) a.append(el(`<h3>Sources</h3>` + sources.items.map(i => `<div class="row"><span>${i.filename}</span><span>${i.origin}</span></div>`).join("")));
  if (frame >= "05" && trace) a.append(el(`<h3>Trace</h3><pre>${trace.split("\n").slice(0, 22).join("\n").replace(/</g, "&lt;")}</pre>`));
});
