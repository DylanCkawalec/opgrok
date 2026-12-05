#!/usr/bin/env python3
"""Cap's preview (docs/out/preview/index.html) and wireframe (docs/design/wireframe.html), written
from the sealed pack (docs/out/graph.json, CERTIFICATE.json, certificates) and the letter lines.
Six frames, picked with ?frame=01..06: empty, filling, proposal, absence, ready, pack. Static HTML,
no network, no script beyond reading the frame number. SYNTHETIC data. Deterministic."""
import html, json
from pathlib import Path

C = Path(__file__).resolve().parent.parent
OUT = C / "docs" / "out"
g = json.loads((OUT / "graph.json").read_text())
pc = json.loads((OUT / "CERTIFICATE.json").read_text())
lines = json.loads((C / "inputs" / "letter.lines.json").read_text())["lines"]
slots = json.loads((C / "docs" / "schemas" / "packet-schema.json").read_text())["slots"]
src = json.loads((OUT / "sources" / "source.json").read_text())
certs = {}
for p in sorted((OUT / "certificates").glob("*.json")):
    c = json.loads(p.read_text())
    certs[c["claim"]["claim_id"]] = c
nodes = {n["id"]: n for n in g["nodes"]}
E = html.escape
verd = {}
for c in certs.values():
    verd[c["verdict"]] = verd.get(c["verdict"], 0) + 1


def text(t):
    out = t
    while "[[" in out:
        i = out.index("[[")
        j = out.index("]]", i)
        nid = out[i + 2:j]
        lock = nodes.get(nid, {}).get("p", {}).get("lockId")
        c = certs.get(lock)
        tag = f'<span class="tag {c["verdict"]}">{c["certificate_id"]} {c["verdict"]}</span>' if c else f'<span class="tag gap">{E(nodes.get(nid, {}).get("trust", "?"))}</span>'
        out = out[:i] + "\x00" + tag + "\x01" + out[j + 2:]
    parts = out.split("\x00")
    res = E(parts[0])
    for p in parts[1:]:
        tag, rest = p.split("\x01", 1)
        res += tag + E(rest)
    return res


def section(name):
    return "".join(f"<li>{text(l['text'])}</li>" for l in lines if l["section"] == name)


slot_rows = "".join(f'<tr><td>{s["n"]}</td><td>{E(s["name"])}</td><td>{E(s["entities"])}</td><td class="st" data-req="{str(s["required"]).lower()}">{"required" if s["required"] else "optional"}</td><td class="small">{E(s["completeWhen"])}</td></tr>' for s in slots)
src_rows = "".join(f'<tr><td>{E(i["filename"])}</td><td class="mono">{E(i["sha256"][:23])}…</td><td>{E(i["origin"])}</td></tr>' for i in src["items"])
member_rows = "".join(f'<tr><td>{E(k)}</td><td class="mono">{E(str(v)[:30])}…</td></tr>' for k, v in sorted(pc.get("members", {}).items()))
refuted = "".join(f'<li>{E(c["claim"]["text"])} <span class="tag refuted">{c["certificate_id"]} refuted</span> read {E(str(c["result"].get("observed")))}</li>' for c in certs.values() if c["verdict"] == "refuted")
inconc = "".join(f'<li>{E(c["claim"]["text"])} <span class="tag inconclusive">{c["certificate_id"]} inconclusive</span></li>' for c in certs.values() if c["verdict"] == "inconclusive")

page = f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Cap - Ferrow cap table (SYNTHETIC)</title>
<style>
body{{font:14px/1.45 -apple-system,Helvetica,Arial,sans-serif;margin:0;background:#f5f6f8;color:#1b2430}}
header{{background:#14203a;color:#fff;padding:14px 28px;display:flex;justify-content:space-between}}
header b{{font-size:17px}} .syn{{background:#b4441a;padding:2px 8px;border-radius:3px;font-size:12px}}
nav{{padding:8px 28px;background:#e3e7ee;font-size:13px}} nav span{{margin-right:18px;color:#667}} nav span.on{{color:#14203a;font-weight:700}}
main{{padding:18px 28px;display:grid;grid-template-columns:1fr 1fr;gap:18px}}
section{{background:#fff;border:1px solid #d5dbe4;border-radius:6px;padding:12px 16px}} h2{{font-size:14px;margin:0 0 8px;color:#1d3f73}}
table{{border-collapse:collapse;width:100%;font-size:12px}} td{{border-top:1px solid #eef0f4;padding:3px 6px;vertical-align:top}}
.small{{font-size:11px;color:#556}} .mono{{font-family:Menlo,monospace;font-size:11px}} ul{{margin:0;padding-left:18px;font-size:12px}} li{{margin:3px 0}}
.tag{{font-family:Menlo,monospace;font-size:10px;padding:1px 4px;border-radius:3px;white-space:nowrap}}
.certified{{background:#dcf2e3;color:#145a2e}} .refuted{{background:#fbe0dc;color:#8a1f12}} .inconclusive,.gap{{background:#fdf1d0;color:#7a5600}}
.f{{display:none}} .big{{font-size:28px;font-weight:700}} .st[data-req=true]{{color:#1d3f73}}
</style></head><body>
<header><b>Cap · Ferrow Systems Inc. · cap table as of {E(g.get("asOf") or "")}</b><span class="syn">SYNTHETIC DATA</span></header>
<nav id="nav"><span data-f="01">01 Empty</span><span data-f="02">02 Filling</span><span data-f="03">03 Proposal</span><span data-f="04">04 Absence</span><span data-f="05">05 Ready</span><span data-f="06">06 Pack</span></nav>
<main>
<section class="f" data-on="01 02"><h2>The face: {len(slots)} slots</h2><table>{slot_rows}</table></section>
<section class="f" data-on="01"><h2>Room {E(g.get("roomId", ""))}</h2><p>No upload yet. Cap asks for the ledger export, the charter, the equity plan, board consents, the 409A reports and every SAFE or note. Nothing is filled in by default; a missing document becomes a typed Absence, never a guess.</p></section>
<section class="f" data-on="02"><h2>Owner uploads (pinned by sha256)</h2><table>{src_rows}</table></section>
<section class="f" data-on="03 05"><h2>OWNERSHIP PER HOLDING - fully diluted, computed</h2><ul>{section("ownership")}</ul></section>
<section class="f" data-on="03 05"><h2>PREFERENCE STACK - from the extracts only</h2><ul>{section("prefstack")}</ul></section>
<section class="f" data-on="03 05"><h2>OTHER FACTS - each figure names its certificate</h2><ul>{section("facts")}</ul></section>
<section class="f" data-on="03"><h2>Proposal</h2><p>Cap's circuits computed the fully diluted count and every holder's share. Each figure is Draft until its Mode 1 certificate is certified; the owner locks.</p><p class="big">{sum(1 for c in certs.values() if c["verdict"]=="certified")} certified · {verd.get("refuted",0)} refuted · {verd.get("inconclusive",0)} inconclusive</p></section>
<section class="f" data-on="04"><h2>CONTRADICTIONS</h2><ul>{section("contradictions")}{refuted}</ul></section>
<section class="f" data-on="04"><h2>NEEDS EVIDENCE / ABSENCE</h2><ul>{section("absence")}{inconc}</ul></section>
<section class="f" data-on="05"><h2>Ready to seal</h2><ul>{section("reconcile")}<li>The owner answered q7: the signed exercise notice supersedes the typed ledger row, dated.</li><li>The Series A scenario stays Draft (q8 unanswered): nothing converts.</li></ul></section>
<section class="f" data-on="06"><h2>Sealed pack · CERTIFICATE.json spec v{E(str(pc.get("specVersion", "")))}</h2><p class="mono">{E(pc.get("certificateSha256", ""))}</p><table>{member_rows}</table><p class="small">pcvcSavedWrites {E(str(pc.get("pcvcSavedWrites")))} · tamper/graph.json fails closed (member hash mismatch)</p></section>
<section class="f" data-on="06"><h2>Letter</h2><p>letter.pdf prints ownership per holding, the preference stack and the other facts above with their certificates, then contradictions, absences, other certified checks, flags and the scenario. Cap gives no legal or valuation opinion.</p></section>
</main>
<script>
var f=(new URLSearchParams(location.search).get("frame")||"03");
document.querySelectorAll(".f").forEach(function(s){{if(s.dataset.on.split(" ").indexOf(f)>=0)s.style.display="block";}});
document.querySelectorAll("#nav span").forEach(function(s){{if(s.dataset.f===f)s.className="on";}});
</script></body></html>
"""
(OUT / "preview").mkdir(parents=True, exist_ok=True)
(OUT / "preview" / "index.html").write_text(page)
(C / "docs" / "design" / "wireframe.html").write_text(page.replace("<title>Cap", "<title>Wireframe: Cap"))
print("make_preview: docs/out/preview/index.html, docs/design/wireframe.html (6 frames)")
