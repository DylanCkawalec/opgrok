#!/usr/bin/env python3
"""bin-concept-map: one table -> the room catalogs, the SYNTHETIC fixture and the ERD (stdlib only).

Map (TRACN registry app 10) is a source-audited market landscape map (decision D1, 2026-10-04 19:21 PT):
lanes of a market, each company placed in a lane only with a pinned source, a fetch date and a
cut-off, or it stays Draft and is drawn hollow. A private holdings and pipeline overlay sits on top
and never writes the shared map.

Writes (deterministic, from the tables below):
  docs/schemas/{packet-schema,probes.catalog,probe-routing,guide.catalog,graph.schema,bans}.json
  docs/schemas/{slots.catalog,entities,relations.catalog,roles.catalog}.csv
  inputs/sources/*.txt                pinned source snapshots (SYNTHETIC page text; .example URLs)
  inputs/datasets/*.v1.csv            placements, previous sealed map, vendor imports, cross-app, notes
  inputs/overlay/northbeam.overlay.v1.csv   the PRIVATE overlay (never a feed of the shared map)
  inputs/feeds.json                   sha256 pins (the derived feed is re-pinned by `bin-concept-map derive --write`)
  inputs/intake.json                  the claims Mode 1 certifies
  inputs/letter.lines.json            the letter's pre-render lines (m2.letter.subset)
  inputs/erd.graph.json               the shared map graph; trust here is re-derived by the Rust gate and must agree
  inputs/fixtures/*.graph.json        refusal fixtures (a Saved placement fetched after the cut-off; an overlay leak)
Every company, URL, figure and finding is invented. Usage: python3 inputs/make_map.py
"""
import copy, csv, hashlib, io, json, os

HERE = os.path.dirname(os.path.abspath(__file__))
C = os.path.dirname(HERE)
S = os.path.join(C, "docs", "schemas")
APP, APP_ID = "map", "tracn.map"
MAP_ID = "map.lmd.2026-09-30"
CUTOFF = "2026-09-30"
PREV_ID, PREV_CUTOFF = "map.lmd.2026-06-30", "2026-06-30"
PERIOD = "map 2026-09-30"
MARKET = ("last-mile-delivery-software", "Last-mile delivery software (SYNTHETIC market)")

LANES = [  # laneId, label, order
    ("routing", "Route planning and dispatch", 1),
    ("visibility", "Shipment visibility and tracking", 2),
    ("driver", "Driver apps and proof of delivery", 3),
    ("returns", "Returns and reverse logistics", 4),
    ("compliance", "Carrier compliance and safety", 5),
]
# companyId, name, lane, fetched_at (None = no source), page text (the pinned snapshot)
COMPANIES = [
    ("arlo", "Arlo Routeworks", "routing", "2026-09-12", "Arlo Routeworks plans multi-stop routes and dispatches drivers for regional parcel fleets."),
    ("bexley", "Bexley Dispatch", "routing", "2026-09-20", "Bexley Dispatch assigns same-day jobs to couriers and re-plans routes when an order changes."),
    ("tessel", "Tessel Data", "routing", "2026-09-18", "Tessel Data now sells route optimisation for urban delivery fleets; its tracking feed is a legacy add-on."),
    ("cindra", "Cindra Track", "visibility", "2026-09-05", "Cindra Track shows shippers where every parcel is, with carrier status events in one timeline."),
    ("quillon", "Quillon Freight", "driver", None, None),
    ("dovetail", "Dovetail POD", "driver", "2026-09-22", "Dovetail POD is a driver app that captures photo and signature proof of delivery."),
    ("fennick", "Fennick Returns", "returns", "2026-09-15", "Fennick Returns books return pickups and routes returned items back to the merchant."),
    ("gorse", "Gorse Logistics", "returns", "2026-10-01", "Gorse Logistics launched a returns consolidation service for marketplaces."),
]
NAMES = {c[0]: c[1] for c in COMPANIES}
NAMES["orbin"] = "Orbin Labs"
PREV = [("arlo", "routing"), ("bexley", "routing"), ("tessel", "visibility"), ("cindra", "visibility"), ("dovetail", "driver"), ("orbin", "visibility")]
# importId, vendor list, name, category as exported, matched companyId (or "")
IMPORTS = [
    ("imp.01", "cbinsights", "Tessel Data", "visibility", "tessel"),
    ("imp.02", "pitchbook", "Ivo Parcel", "returns", ""),
    ("imp.03", "affinity", "Arlo Routeworks", "routing", "arlo"),
]
# cross-app rows: (companyId, app, attribute, value, ref)
CROSSAPP = [
    ("cindra", "desk", "desk.lane", "routing", "desk lock desk-lock-17 (SYNTHETIC pointer to a sealed Desk note)"),
    ("dovetail", "dispute", "dispute.finding", "refuted:returns_claim", "dispute finding dsp-04 (SYNTHETIC pointer to a sealed Dispute packet)"),
]
OVERLAY = [  # PRIVATE: workspace northbeam only
    ("arlo", "holding", "Northbeam Fund II", "routing", "on_map"),
    ("cindra", "pipeline", "Northbeam Fund II", "visibility", "diligence"),
    ("hollis", "pipeline", "Northbeam Fund II", "routing", "first_meeting"),
]


def sha_hex(b):
    return hashlib.sha256(b).hexdigest()


def jdump(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(json.dumps(obj, indent=2, ensure_ascii=False) + "\n")


def wcsv(path, header, rows):
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(header)
    w.writerows(rows)
    with open(path, "w") as f:
        f.write(buf.getvalue())


def wrows(path, comment, rows, header="subject,attribute,period,unit,value,as_of,note"):
    for r in rows:
        for c in r:
            assert "," not in str(c) and "\n" not in str(c), (path, r)
    s = "".join(f"# {c}\n" for c in comment) + header + "\n" + "".join(",".join(str(x) for x in r) + "\n" for r in sorted(rows, key=lambda r: [str(x) for x in r]))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(s)
    return s.encode()


def url(cid):
    return f"https://{cid}.example/product"


# ---------------------------------------------------------------- face (slots)
# n, slot_id, module, prompt, input_kind, entity, relation, default_pcvc, required, complete_when, elements
SLOTS = [
    (1, "slot.01_market.market", "01_market", "Market", "text", "market", "PART_OF", "never", True, "marketId on market; every lane PART_OF it", ["n.market"]),
    (2, "slot.02_cutoff.cutoff", "02_room", "Cut-off", "date", "process", "GATES", "never", True, "cutoff on process via GATES; nothing fetched after it can place a company", ["n.process"]),
    (3, "slot.03_audience.audience", "02_room", "Audience", "enum", "process", "GATES", "never", True, "audience on process (market_intel_subscribers | investment_committee)", ["n.process"]),
    (4, "slot.04_taxonomy.lanes", "03_lanes", "Lane taxonomy", "list", "lane", "PART_OF", "never", True, "every lane owner-locked with laneId, label and order", ["n.lane." + l[0] for l in LANES]),
    (5, "slot.05_placements.placements", "04_placements", "Placements", "list", "placement", "IN_LANE|SOURCED_FROM", "never", True, "a placement is Saved only with sourceSha256 + fetchedAt <= cutoff; otherwise Draft, drawn hollow", ["n.pl." + c[0] for c in COMPANIES]),
    (6, "slot.06_sources.register", "04_placements", "Source register", "list", "source", "SOURCED_FROM", "never", True, "every source pinned by sha256 with url and fetchedAt", ["n.src." + c[0] for c in COMPANIES if c[3]]),
    (7, "slot.07_gaps.gaps", "05_gaps", "Empty lanes", "list", "gap", "GAP_IN", "never", True, "a lane with no Saved placement prints as a typed Absence gap row", ["n.gap.compliance"]),
    (8, "slot.08_diff.diff", "06_diff", "Diff against the previous sealed map", "list", "change", "CHANGED_SINCE", "never", True, "added, moved and removed against the previous sealed map, pinned by contentHash", ["n.prev", "n.chg.tessel", "n.chg.fennick", "n.chg.orbin"]),
    (9, "slot.09_imports.imports", "07_imports", "Vendor list imports", "list", "import", "PROPOSES|RECONCILES|CONTRADICTS", "never", False, "every imported row lands Draft; a conflict with a Saved placement prints both", ["n.imp.01", "n.imp.02", "n.imp.03"]),
    (10, "slot.10_reconcile.crossapp", "08_reconcile", "Cross-app reconciliation", "check", "crossref", "RECONCILES|CONTRADICTS", "never", True, "each Desk lock and Dispute finding on a placed company RECONCILES or CONTRADICTS it", ["n.x.desk.cindra", "n.x.dispute.dovetail"]),
    (11, "slot.11_ack.acknowledged", "08_reconcile", "Every contradiction acknowledged", "check", "placement", "CONTRADICTS", "never", True, "every CONTRADICTS edge to a Saved placement carries an owner acknowledgement", ["n.pl.cindra"]),
    (12, "slot.12_export.pptx", "09_export", "PPTX export", "file", "process", "GATES", "never", True, "one slide per lane plus a gaps slide; byte-identical on rebuild", ["n.process"]),
    (13, "slot.13_overlay.isolation", "10_overlay", "Private overlay isolation", "check", "process", "GATES", "never", True, "the shared map bytes are equal with and without the overlay; no overlay id or field in the pack", ["n.process"]),
    (14, "slot.14_lane_notes.prose", "03_lanes", "Lane descriptions (prose)", "prose", "lane", "PART_OF", "pcvc_generative", False, "one sentence per lane that names only Saved placements; never a figure", ["n.lane.routing"]),
    (15, "slot.15_company_page.pointer", "04_placements", "Company public page", "uri", "company", "PLACES", "pcvc_lookup", False, "a public page pointer is Draft until a pinned snapshot hashes to sourceSha256", ["n.co.ivo"]),
]
ORDER = ["core-memory", "m1-certificate", "m2-compute", "external-source", "owner-note", "m3-generation"]
CM, M1, M2, EX, ON, M3 = ORDER


def pcvc_block(kind, helper, instead, data):
    return {"kind": [kind], "helper": helper,
            "returns": "COVERAGE (proposal | no-finding | limitation | truncation | failure); trust stays Draft" if kind == "lookup"
            else "GENERATED prose; trust stays Draft; never a figure; names only Saved placements",
            "saved_writes": 0, "could_serve_instead": instead,
            "linux_proves": {
                "data": data,
                "schema": "probe record vs schemas/question.schema.json; slot shape per schemas/packet-schema.json",
                "io": "Draft pointer or Draft prose only; no certificate; never a Saved write (pcvcSavedWrites 0)",
                "smoke": "bin-concept-map build; docs/out/runs/ circuit envelopes; inputs/fixtures/smoke.paths.json",
                "matrix": "this probe x route row, validated by APPENDIX parity check I5 (order, owner rule, PCVC fields)",
                "independent_graph": "inputs/erd.graph.json checked by m2.graph.validate (docs/out/runs/m2.graph.validate.erd.json) independent of the pack graph"}}


P = []


def probe(name, slot, text, prop, vt, origin, mc, ms, absence, order, claims=(), m2=None, pcvc=None, nodes=(), rels=()):
    P.append(dict(name=name, slot=slot, text=text, property=prop, valueType=vt, origin=origin, memoryClass=mc, memoryShare=ms,
                  absence=absence, order=order, claims=list(claims), m2=m2, pcvc=pcvc, nodes=list(nodes), rels=list(rels)))


probe("market_id", "slot.01_market.market", "market id", "marketId", "id", "owner", "anchor", "workspace", "waits", [CM, ON], ["map.c20.graph-sound"], None, None, ["n.market"], ["PART_OF"])
probe("cutoff", "slot.02_cutoff.cutoff", "map cut-off date", "cutoff", "date", "owner", "anchor", "workspace", "waits", [ON], ["map.c21.cutoff-holds"], None, None, ["n.process"], ["GATES"])
probe("audience", "slot.03_audience.audience", "audience of the sealed map", "audience", "enum", "owner", "classification", "workspace", "waits", [CM, ON], ["map.c27.audience"], None, None, ["n.process"], ["GATES"])
probe("lane_set", "slot.04_taxonomy.lanes", "lane taxonomy (ids, labels, order)", "laneId", "id", "owner", "classification", "workspace", "waits", [CM, ON], ["map.c28.taxonomy-lock"], None, None, ["n.lane.routing", "n.lane.compliance"], ["PART_OF"])
probe("placement_lane", "slot.05_placements.placements", "the lane a company is placed in", "laneId", "id", "owner", "classification", "workspace", "waits", [CM, M1, ON], ["map.c01.arlo-lane"], None, None, ["n.pl.arlo"], ["IN_LANE"])
probe("placement_gate", "slot.05_placements.placements", "placement trust from the source gate (Saved or Draft)", "drawn", "derived", "owner", "classification", "workspace", "waits", [M1, M2, ON], ["map.c02.tessel-saved", "map.c03.quillon-draft", "map.c04.gorse-draft"], "map.placement.gate: Saved only with sourceSha256 matching the pinned bytes and fetchedAt <= cutoff (C-MP1..C-MP4)", None, ["n.pl.tessel", "n.pl.quillon", "n.pl.gorse"], ["IN_LANE", "SOURCED_FROM"])
probe("placement_source", "slot.05_placements.placements", "the source a placement cites", "sourceSha256", "sha256", "owner", "evidence", "pointer", "no_source", [M1, M2, ON], ["map.c29.fennick-source"], "map.placement.gate: sha256 of inputs/sources/<id>.txt equals sourceSha256 (C-MP2)", None, ["n.pl.fennick"], ["SOURCED_FROM"])
probe("placement_fetched", "slot.05_placements.placements", "fetch date of the cited source", "fetchedAt", "date", "owner", "evidence", "workspace", "waits", [M1, M2, ON], ["map.c04.gorse-draft"], "map.placement.gate: fetchedAt <= cutoff (C-MP3)", None, ["n.pl.gorse"], ["SOURCED_FROM"])
probe("source_hash", "slot.06_sources.register", "sha256 of a pinned source snapshot", "sha256", "sha256", "owner", "evidence", "pointer", "waits", [M1, ON], ["map.c29.fennick-source"], None, None, ["n.src.fennick"], ["SOURCED_FROM"])
probe("source_url", "slot.06_sources.register", "URL a source was fetched from", "url", "uri", "owner", "evidence", "pointer", "waits", [M1, ON], ["map.c30.arlo-url"], None, None, ["n.src.arlo"], ["SOURCED_FROM"])
probe("gap_lane", "slot.07_gaps.gaps", "an empty lane as a typed Absence", "absenceCode", "derived", "owner", "classification", "workspace", "no_company_found", [M1, M2, ON], ["map.c09.compliance-gap"], "map.lane.absence: a lane with zero Saved placements prints as a gap row (C-MA1, C-MA2)", None, ["n.gap.compliance"], ["GAP_IN"])
probe("prev_map", "slot.08_diff.diff", "the previous sealed map", "contentHash", "sha256", "either", "pointer", "pointer", "first_map", [CM, ON], ["map.c08.prev-hash"], None, None, ["n.prev"], ["CHANGED_SINCE"])
probe("diff_change", "slot.08_diff.diff", "added, moved or removed since the previous sealed map", "changeKind", "derived", "owner", "classification", "workspace", "first_map", [M1, M2, ON], ["map.c05.tessel-moved", "map.c06.fennick-added", "map.c07.orbin-removed"], "map.diff: Saved placements now vs the previous sealed map (C-MD1..C-MD3)", None, ["n.chg.tessel", "n.chg.fennick", "n.chg.orbin"], ["CHANGED_SINCE"])
probe("import_row", "slot.09_imports.imports", "a CB Insights, PitchBook or Affinity list row", "vendor", "enum", "owner", "assertion", "workspace", "no_import", [M1, M2, ON], ["map.c10.imports-draft", "map.c11.import-conflict"], "map.import: every row Draft; matched rows RECONCILES or CONTRADICTS the Saved placement (C-MI1..C-MI3)", None, ["n.imp.01", "n.imp.02", "n.imp.03"], ["PROPOSES", "RECONCILES", "CONTRADICTS"])
probe("reconcile_desk", "slot.10_reconcile.crossapp", "a Desk lock on a placed company", "value", "derived", "either", "pointer", "pointer", "no_crossref", [CM, M1, M2, ON], ["map.c12.desk-contradicts"], "map.reconcile: the Desk lock's lane vs the Saved placement (C-MR1)", None, ["n.x.desk.cindra"], ["CONTRADICTS"])
probe("reconcile_dispute", "slot.10_reconcile.crossapp", "a Dispute finding on a placed company", "value", "derived", "either", "pointer", "pointer", "no_crossref", [CM, M1, M2, ON], ["map.c13.dispute-reconciles"], "map.reconcile: a refuted category claim must not be a Saved placement in that lane (C-MR2)", None, ["n.x.dispute.dovetail"], ["RECONCILES"])
probe("ack", "slot.11_ack.acknowledged", "owner acknowledgement of each contradiction", "acknowledged", "bool", "owner", "assertion", "workspace", "not_applicable", [ON], ["map.c14.ack-cindra"], None, None, ["n.pl.cindra"], ["CONTRADICTS"])
probe("pptx_export", "slot.12_export.pptx", "PPTX export of the sealed map", "exportPptx", "derived", "owner", "pointer", "workspace", "waits", [M1, M2, ON], ["map.c16.pptx-slides", "map.c17.pptx-deterministic"], "map.export.pptx: one slide per lane plus a gaps slide; rendered twice, bytes equal (C-MX1, C-MX2)", None, ["n.process"], ["GATES"])
probe("overlay_isolation", "slot.13_overlay.isolation", "the private overlay leaves the shared map unchanged", "overlayIsolated", "derived", "owner", "assertion", "workspace", "no_overlay", [M1, M2, ON], ["map.c15.overlay-isolated", "map.c23.overlay-leak-refused"], "map.overlay.isolate: shared bytes equal with and without the overlay, zero leaked ids (C-MO1..C-MO3)", None, ["n.process"], ["GATES"])
probe("lane_prose", "slot.14_lane_notes.prose", "one-sentence lane description", "description", "text", "either", "assertion", "workspace", "no_draft", [ON, M3], [], None,
      pcvc_block("generative", "Mode 3 prose draft (none on Linux: no replay fixture is pinned for Map)", "deterministic: the lane label plus the Saved company names, rendered by Mode 2; prose stays optional",
                 "no Mode 3 replay pinned for Map; the slot stays Absence no_draft"), ["n.lane.routing"], ["PART_OF"])
probe("company_page", "slot.15_company_page.pointer", "public page of an imported company", "url", "uri", "public", "pointer", "pointer", "no_source", [CM, EX, ON], [], None,
      pcvc_block("lookup", "lookupCompanyPage (public company page; planned)", "deterministic: a sha256-pinned snapshot of the page as an owner source file; the owner still locks the placement",
                 "imp.02 Ivo Parcel has no pinned snapshot (inputs/datasets/map-imports.v1.csv); the probe stays Draft or Absence no_source"), ["n.co.ivo"], ["PLACES"])

for i, p in enumerate(P):
    p["id"] = "p.%02d.%s" % (i + 1, p["name"])

SAVED_NEEDS = {"owner": "A certificate over the owner's pinned source or note, or an explicit Absence. A helper return is not enough.",
               "either": "A certificate over a pinned source or sealed memory, or an owner note. A helper return is not enough.",
               "public": "An owner lock on the pointer after a pinned snapshot hashes. A helper return is coverage only and stays Draft."}

GUIDE = {
    1: ("Which market does this map cover?", "Every lane and placement hangs off one market.", "marketId (slug) + name", f"{MARKET[0]}", ["one market per map room"], ["mixing two markets in one map"]),
    2: ("What is the map's cut-off?", "A source fetched after the cut-off cannot place a company (map.placement.gate, m2.cutoff.gate).", "YYYY-MM-DD", CUTOFF, ["one cut-off per map; it is the only clock"], ["re-using a snapshot fetched after the cut-off"]),
    3: ("Who reads the sealed map?", "The audience decides whether the private overlay may be shown alongside it (never inside it).", "market_intel_subscribers | investment_committee", "market_intel_subscribers", ["the overlay is a separate private file"], ["sending the overlay with the shared map"]),
    4: ("What are the lanes?", "The taxonomy is the owner's; the map never invents a lane.", "laneId, label, order", "routing / Route planning and dispatch / first", ["locked by full_owner in the room notes"], ["renaming a lane between two sealed maps without a diff note"]),
    5: ("Where does each company sit?", "A placement is a sourced fact or a Draft, never a guess.", "companyId + laneId + sourceSha256 + fetchedAt", "arlo in routing, source sha256 pinned, fetched 2026-09-12", ["no source or fetched after the cut-off -> Draft, drawn hollow"], ["placing a company from memory"]),
    6: ("Where did each placement come from?", "A stranger must be able to re-check the map without the vendor.", "source id + url + sha256 + fetchedAt", "src.arlo https://arlo.example/product", ["every source pinned by sha256"], ["an unpinned link"]),
    7: ("Which lanes are empty?", "An empty lane is information; it prints, it is not hidden.", "typed Absence per lane", "compliance: Absence no_company_found", ["Absence is a complete answer, not a verified negative"], ["dropping the lane from the slide"]),
    8: ("What changed since the last sealed map?", "Readers remember the last map; a move must be visible.", "added | moved | removed per company", "tessel moved visibility -> routing", ["compared against the previous sealed map by contentHash"], ["silently moving a company"]),
    9: ("Which vendor lists were imported?", "CB Insights, PitchBook and Affinity lists are leads, not placements.", "Draft rows with vendor, name, category", "imp.01 cbinsights Tessel Data visibility (conflicts)", ["an import never becomes Saved by itself"], ["treating a vendor category as a source"]),
    10: ("Do Desk locks and Dispute findings agree with the map?", "The map must not contradict what other TRACN apps sealed.", "RECONCILES or CONTRADICTS per cross-app row", "cindra: Desk lock says routing, map says visibility (CONTRADICTS)", ["both views print; nothing is averaged"], ["overwriting the Desk lock or the placement"]),
    11: ("Have you acknowledged every contradiction?", "An unacknowledged contradiction stops the seal.", "one owner acknowledgement per CONTRADICTS edge", "cindra acknowledged by full_owner", ["only full_owner may acknowledge"], ["deleting one side"]),
    12: ("Is the deck export ready?", "The deck is how the map is read in a meeting.", "PPTX, one slide per lane + a gaps slide", "six slides", ["rebuild gives the same bytes"], ["editing the deck by hand after export"]),
    13: ("Is the private overlay kept out of the shared map?", "Holdings and pipeline are the workspace's own; they never leak into the shared map.", "check", "shared bytes equal with and without the overlay", ["the overlay reads the shared map; it never writes it"], ["adding a holding as a placement"]),
    14: ("How would you describe each lane in a sentence?", "A sentence helps a new reader.", "one sentence per lane, Saved names only", "Route planning and dispatch: Arlo Routeworks, Bexley Dispatch, Tessel Data.", ["a helper may draft; never a figure"], ["a market-size figure in prose"]),
    15: ("Where is the imported company's public page?", "An imported lead needs a source before it can be placed.", "URL, then a pinned snapshot", "https://ivo.example/product (not pinned)", ["a pointer stays Draft until its snapshot hashes"], ["placing the company from the vendor's category"]),
}

ENT = [
    ("market", "marketId", "marketId, name", "Class anchor. One per map room."),
    ("process", "mapId", "mapId, cutoff, audience, mapType, exportPptx, overlayIsolated", "The map room. Cut-off is the only clock. mapType is market_landscape (D1). Class classification."),
    ("lane", "laneId", "laneId, label, order, description", "A lane of the owner-locked taxonomy. Class classification."),
    ("company", "companyId", "companyId, name, url", "A company that is placed, imported or changed. Class pointer."),
    ("placement", "companyId + mapId", "companyId, laneId, mapId, sourceSha256, fetchedAt, cutoff, lockId, drawn, draftReason, acknowledged", "One company in one lane of one map. Saved only with a pinned source fetched on or before the cut-off; otherwise Draft and drawn hollow. Class classification."),
    ("source", "sha256", "sourceId, sha256, url, fetchedAt, quote", "A pinned snapshot of a public page. Class evidence."),
    ("prior_map", "contentHash", "mapId, cutoff, contentHash", "The previous sealed map of the same type. Read-only memory. Class pointer."),
    ("change", "companyId + mapId", "companyId, mapId, changeKind, fromLane, toLane", "One row of the diff against the previous sealed map: added, moved or removed. Class assertion."),
    ("import", "importId", "importId, vendor, name, category, companyId", "A row of a CB Insights, PitchBook or Affinity list export. Always Draft. Class assertion."),
    ("crossref", "app + ref", "app, ref, value, companyId", "A sealed fact from another TRACN app about a placed company (Desk lock, Dispute finding). Class pointer."),
    ("gap", "laneId", "laneId, absenceCode, reason", "An empty lane, printed as a typed Absence. Class gap."),
]
REL = [
    ("PART_OF", "allowed", "owner note", "A lane belongs to the market.", "order", "lane to market"),
    ("GATES", "allowed", "owner note", "The cut-off gates the map.", "cutoff, audience", "process to market"),
    ("IN_LANE", "allowed", "certificate + map.placement.gate", "Saved only when the placement's source passes the gate.", "laneId", "placement to lane"),
    ("PLACES", "allowed", "owner note", "Both ends must exist.", "companyId", "placement or import to company"),
    ("SOURCED_FROM", "allowed", "certificate over a pinned snapshot", "The snapshot is pinned by sha256.", "sha256, fetchedAt", "placement to source"),
    ("CHANGED_SINCE", "allowed", "Mode 2 envelope + certificate", "The diff names the previous sealed map by contentHash.", "changeKind, fromLane, toLane", "change to prior_map"),
    ("GAP_IN", "allowed", "Mode 2 envelope + certificate", "An empty lane prints as a gap.", "absenceCode", "gap to lane"),
    ("PROPOSES", "allowed", "import row", "An import with no match proposes a lane; Draft.", "category", "import to lane"),
    ("RECONCILES", "allowed", "Mode 2 envelope + certificate", "The two views agree.", "left, right", "placement or import to crossref or placement"),
    ("CONTRADICTS", "allowed", "Mode 2 envelope + certificate; owner acknowledgement", "Both views print; nothing is averaged; neither side is edited.", "left, right, acknowledged", "placement or import to crossref or placement"),
    ("OVERLAY_WRITE", "forbidden", "none", "The private overlay never writes the shared map.", "", ""),
    ("PLACE_UNSOURCED", "forbidden", "none", "No Saved placement without a pinned source.", "", ""),
    ("AVERAGE", "forbidden", "none", "Two views are never blended.", "", ""),
    ("WRITE_PUBLIC", "forbidden", "none", "The room never writes to a public source.", "", ""),
]
FAM = {"market": "fact", "process": "classification", "lane": "classification", "company": "pointer", "placement": "classification",
       "source": "evidence", "prior_map": "pointer", "change": "assertion", "import": "assertion", "crossref": "pointer", "gap": "gap"}
SHARE = {"company": "pointer", "source": "pointer", "prior_map": "pointer", "crossref": "pointer"}
OVERLAY_KINDS = ["holding", "pipeline_deal", "overlay_entry", "estimate"]
OVERLAY_PROPS = ["fundName", "stage", "ownership", "holdingKind", "average", "estimate"]


def catalogs():
    os.makedirs(S, exist_ok=True)
    req = [s for s in SLOTS if s[8]]
    gen = [p["id"] for p in P if p["pcvc"] and p["pcvc"]["kind"] == ["generative"]]
    look = [p["id"] for p in P if p["pcvc"] and p["pcvc"]["kind"] == ["lookup"]]
    ack = next(p["id"] for p in P if p["name"] == "ack")
    jdump(os.path.join(S, "packet-schema.json"), {
        "coreQuestion": "Which companies sit in which lane of this market on the cut-off date, from which source, and what changed?",
        "note": "The binary reads this file as the gate: a required slot resolves when every element is Saved or a typed Absence. Same inputs and same schema hash give the same map bytes.",
        "packetSchemaId": "tracn.map.face", "questionCount": len(SLOTS), "requiredQuestionCount": len(req), "room": "Map", "mapType": "market_landscape",
        "slots": [{"completeWhen": s[9], "elements": s[10], "entities": s[5], "id": s[1], "module": s[2], "n": s[0], "name": s[3],
                   "property": s[9], "relation": s[6], "required": s[8]} for s in SLOTS]})
    wcsv(os.path.join(S, "slots.catalog.csv"), ["n", "slot_id", "module", "prompt", "input_kind", "required_entities", "sufficient_relations", "default_pcvc", "required", "complete_when"],
         [[s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], "true" if s[8] else "false", s[9]] for s in SLOTS])
    probes = [{"absenceCode": p["absence"], "id": p["id"], "memoryClass": p["memoryClass"], "memoryShare": p["memoryShare"], "origin": p["origin"],
               "property": p["property"], "savedNeeds": SAVED_NEEDS[p["origin"]], "slot_id": p["slot"], "text": p["text"], "valueType": p["valueType"]} for p in P]
    jdump(os.path.join(S, "probes.catalog.json"), {"kind": "tracn.map.probes", "probeCount": len(P),
                                                   "rule": "A helper may return coverage for a public probe or Draft prose. It may not mark a probe Saved, place a company or write a figure. Owner probes are never searched or generated.",
                                                   "probes": probes})
    routes = [{"probe_id": p["id"], "slot_id": p["slot"], "origin": p["origin"], "order": p["order"], "claims": p["claims"], "m2_rule": p["m2"],
               "generated_may_save": False, "pcvc": p["pcvc"],
               "erd": {"nodes": p["nodes"], "property": p["property"], "valueType": p["valueType"], "relations": p["rels"],
                       "memoryClass": p["memoryClass"], "memoryShare": p["memoryShare"], "absenceCode": p["absence"]}} for p in P]
    jdump(os.path.join(S, "probe-routing.json"), {
        "spec": "supergrok-tracn.probe-routing.v1", "concept": "bin-concept-map", "order": ORDER,
        "order_meaning": {
            "core-memory": "(a) memory: the previous sealed map and sealed packets of other TRACN apps (Desk locks, Dispute findings), pinned feeds map-sealed-prev and map-crossapp",
            "m1-certificate": "(b) Mode 1: a claim certificate from bin-concept-map over the owner's pinned sources and lists (map-placements, map-imports, map-room-notes)",
            "m2-compute": "(b) Mode 2: a deterministic circuit of opgrok-concept-map-circuits, re-derived every build (map-derived)",
            "external-source": "(c) an external source through the room helper: PCVC lookup, coverage only, trust Draft",
            "owner-note": "(d) a typed answerable note by the owner or an MCP client acting for them (map-room-notes): the owner locks or marks Absence",
            "m3-generation": "(e) Mode 3 generation, last resort: PCVC generative prose only, never a figure, never saved, never on Linux"},
        "feed_rungs": {"map-sealed-prev": "core-memory", "map-crossapp": "core-memory", "map-placements": "m1-certificate", "map-imports": "m1-certificate",
                       "map-derived": "m2-compute", "map-room-notes": "owner-note", "(graph_structure)": "m1-certificate"},
        "rules": [
            "owner-origin probes are never searched or generated: memory, certificate, compute, then the owner note",
            "PCVC may draft lane prose (%s) and return public page pointers (%s); it never places a company, writes a figure or a Saved value" % (", ".join(gen), ", ".join(look)),
            "a placement is Saved only through map.placement.gate; an import, a lookup or a draft is never a placement",
            "a CONTRADICTS edge is resolved only by an owner acknowledgement (%s); the map prints both views" % ack],
        "routes": routes})
    cards = []
    for s in SLOTS:
        g = GUIDE[s[0]]
        helper = {"pcvc_generative": "draft one sentence that names Saved placements only", "pcvc_lookup": "return a public page pointer as Draft"}.get(s[7], "none")
        cards.append({"absence": "Absence is a complete answer where the face allows it. It is not a verified negative.",
                      "answerShape": g[2], "example": g[3], "helperMay": helper,
                      "helperMayNot": "place a company, write a figure or a Saved value, or touch the private overlay", "oneLine": g[0], "ownerTypes": s[9], "pitfalls": g[5],
                      "prompt": s[3], "required": s[8], "rules": g[4], "slot": s[1], "whoMoves": "helper drafts, owner keeps" if helper != "none" else "owner",
                      "doneWhen": s[9], "why": g[1]})
    jdump(os.path.join(S, "guide.catalog.json"), {"kind": "tracn.map.guide", "cards": cards})
    wcsv(os.path.join(S, "entities.csv"), ["kind", "collapses_on", "properties", "note"], ENT)
    wcsv(os.path.join(S, "relations.catalog.csv"), ["rel", "status", "lock", "note", "properties", "ends"], REL)
    allowed = [r for r in REL if r[1] == "allowed"]
    banned = [r[0] for r in REL if r[1] == "forbidden"]
    ep = {r[0]: {"ends": r[5], "properties": r[4]} for r in allowed}
    ep.update({b: {"ends": "forbidden", "properties": ""} for b in banned})
    jdump(os.path.join(S, "graph.schema.json"), {
        "kind": "tracn.map.graph-schema",
        "note": "The Map room grammar (market landscape map, D1). Read by bin-concept-map, the S0 Mode 2 circuits and the APPENDIX parity check (I5, Q7). The private overlay has no kind here: it is never a node of the shared map.",
        "nodeKinds": [e[0] for e in ENT],
        "nodeProperties": {e[0]: {"collapse": e[1], "fam": FAM[e[0]], "note": e[3], "properties": [x.strip() for x in e[2].split(",")],
                                  "share": SHARE.get(e[0], "workspace")} for e in ENT},
        "edgeVerbs": [r[0] for r in allowed],
        "edgeProperties": dict(sorted(ep.items())),
        "forbiddenRelations": banned,
        "forbiddenKinds": OVERLAY_KINDS,
        "originAllowed": ["owner", "memory", "tracn"],
        "originRejected": ["model", "pcvc"],
        "famNode": ["fact", "measurement", "classification", "assertion", "pointer", "evidence", "gap", "ban"],
        "famEdge": ["spine", "support", "gate"],
        "trust": ["Saved", "Draft", "Needs evidence", "Absence"],
        "shareValues": ["workspace", "profile-only", "pointer"],
        "coverage": ["proposal", "no-finding", "limitation", "truncation", "failure"],
        "record": {"node": ["id", "kind", "fam", "trust", "share", "key", "name", "p"],
                   "edge": ["id", "v", "from", "to", "fam", "trust", "p"],
                   "events": ["n", "h", "ref"],
                   "lineup": ["spine", "support", "gaps", "bans", "omit"]},
        "helperRule": "A helper return is Draft. PCVC may draft lane prose that names Saved placements; it never places a company, writes a figure, a Saved value, or an edge.",
        "letterRule": "The letter is a subset of the graph. An underlined name must be a node. A stated relation must be an edge.",
        "placementRule": "A placement is Saved only when its sourceSha256 matches a pinned snapshot and its fetchedAt is on or before the cut-off. Otherwise it is Draft, drawn hollow, and carries draftReason (no_source | fetched_after_cutoff | source_hash_mismatch).",
        "overlayRule": "The private holdings and pipeline overlay reads the sealed map by its content hash and is written outside docs/. Its kinds (holding, pipeline_deal, overlay_entry) and fields (fundName, stage, ownership, holdingKind) are forbidden in the shared graph (m2.ban.scan C-BN2, C-BN3); OVERLAY_WRITE is a forbidden relation.",
        "contradictionRule": "A disagreement between a Saved placement and a vendor import, a Desk lock or a Dispute finding is a CONTRADICTS edge. Both views print; nothing is averaged; neither side is edited.",
        "memory": "lineup ids whose share is workspace or pointer. Draft stays out.",
        "project": "project(graph) walks lineup and fails when a printed id is missing from nodes or edges.",
        "pcvcSavedWrites": 0,
        "generatedSavedWrites": 0,
        "sharedSpellings": ["sha256", "cutoff", "absenceCode", "lockId", "share", "fam", "lineup", "contentHash", "mapId", "laneId", "companyId"],
    })
    jdump(os.path.join(S, "bans.json"), {
        "note": "Machine-readable bans for Map (A-BANS). m2.ban.scan enforces them; the prose source is PRD.md 'Refuses'. The overlay kinds and fields are banned from the shared graph.",
        "verbs": banned, "kinds": OVERLAY_KINDS, "properties": OVERLAY_PROPS, "origins": ["model", "pcvc"],
        "tokens": ["approximately", "roughly", "estimated", "guaranteed", "projected"],
        "ownerOnly": [], "numberRefs": "numberRefs", "textProperties": ["quote", "description"],
    })
    RC = ["role", "may_open", "may_bind_source", "may_place", "may_import", "may_ack", "may_lock_taxonomy", "may_seal", "may_export", "may_overlay", "may_draft_prose", "view", "enforced"]
    T, F = "true", "false"
    ROLES = [
        ("full_owner", T, T, T, T, T, T, T, T, F, F, "map", "ack and taxonomy lock notes must carry source full_owner"),
        ("analyst", F, T, T, T, F, F, F, T, F, F, "map", "a placement the analyst proposes is Saved only through map.placement.gate"),
        ("portfolio_team", F, F, F, F, F, F, F, F, T, F, "overlay", "writes the private overlay only; map.overlay.isolate proves the shared bytes are unchanged"),
        ("helper_pcvc", F, F, F, F, F, F, F, F, F, T, "none", "pcvcSavedWrites 0; m2.ban.scan refuses PCVC origin"),
        ("subscriber", F, F, F, F, F, F, F, F, F, F, "map", "reads the sealed map and its PPTX; never sees an overlay"),
    ]
    wcsv(os.path.join(S, "roles.catalog.csv"), RC, ROLES)


# ---------------------------------------------------------------- fixture
def fixture():
    src_dir = os.path.join(HERE, "sources")
    os.makedirs(src_dir, exist_ok=True)
    for f in os.listdir(src_dir):
        os.remove(os.path.join(src_dir, f))
    srcs = {}
    for cid, name, lane, fetched, text in COMPANIES:
        if not fetched:
            continue
        body = (f"SYNTHETIC snapshot of {url(cid)} fetched {fetched} for bin-concept-map. Not a real company.\n{text}\n").encode()
        with open(os.path.join(src_dir, f"{cid}.txt"), "wb") as f:
            f.write(body)
        srcs[cid] = (sha_hex(body), fetched, text)
    D = os.path.join(HERE, "datasets")
    os.makedirs(D, exist_ok=True)
    syn = ["SYNTHETIC FIXTURE for bin-concept-map (TRACN app 10, Map). Fictional companies; .example URLs; no real market data."]
    rows = [("market", "market.id", PERIOD, "text", MARKET[0], CUTOFF, "market slug"),
            ("market", "market.cutoff", PERIOD, "date", CUTOFF, CUTOFF, "map cut-off")]
    for lid, label, order in LANES:
        rows += [("lane." + lid, "lane.label", PERIOD, "text", label, CUTOFF, "owner-locked taxonomy"),
                 ("lane." + lid, "lane.order", PERIOD, "count", order, CUTOFF, "")]
    for cid, name, lane, fetched, _ in COMPANIES:
        rows += [(cid, "company.name", PERIOD, "text", name, CUTOFF, ""), (cid, "placement.lane", PERIOD, "text", lane, CUTOFF, "analyst placement")]
        if fetched:
            rows += [(cid, "placement.source_sha256", PERIOD, "sha256", srcs[cid][0], fetched, f"inputs/sources/{cid}.txt"),
                     (cid, "placement.url", PERIOD, "url", url(cid), fetched, ""),
                     (cid, "placement.fetched_at", PERIOD, "date", fetched, fetched, "")]
    b_place = wrows(os.path.join(D, "map-placements-2026-09-30.v1.csv"), syn + ["Placements proposed for the 2026-09-30 map; map.placement.gate decides Saved or Draft."], rows)
    prev_rows = [("map", "map.id", "map 2026-06-30", "text", PREV_ID, PREV_CUTOFF, "previous sealed map"), ("map", "map.cutoff", "map 2026-06-30", "date", PREV_CUTOFF, PREV_CUTOFF, "")]
    prev_rows += [(cid, "placement.lane", "map 2026-06-30", "text", lane, PREV_CUTOFF, "sealed") for cid, lane in PREV]
    prev_rows += [(cid, "company.name", "map 2026-06-30", "text", NAMES[cid], PREV_CUTOFF, "") for cid, _ in PREV]
    b_prev = wrows(os.path.join(D, "map-sealed-2026-06-30.v1.csv"), syn + ["The previous sealed map (2026-06-30) as exported at seal; its sha256 is its content hash."], prev_rows)
    imp_rows = []
    for iid, vendor, name, cat, match in IMPORTS:
        imp_rows += [(iid, "import.vendor", PERIOD, "text", vendor, "2026-09-25", "list export (normalised columns; vendor header names not verified)"),
                     (iid, "import.name", PERIOD, "text", name, "2026-09-25", ""), (iid, "import.category", PERIOD, "text", cat, "2026-09-25", ""),
                     (iid, "import.company", PERIOD, "text", match or "none", "2026-09-25", "matched by name to a map company")]
    b_imp = wrows(os.path.join(D, "map-imports.v1.csv"), syn + ["Vendor list rows (CB Insights, PitchBook, Affinity). They land Draft; they are leads, not sources."], imp_rows)
    x_rows = [(cid, attr, PERIOD, "text", val, "2026-09-28", ref) for cid, app, attr, val, ref in CROSSAPP]
    b_x = wrows(os.path.join(D, "map-crossapp.v1.csv"), syn + ["Cross-app rows: a Desk lock and a Dispute finding about placed companies (SYNTHETIC pointers)."], x_rows)
    notes = [("map", "note.taxonomy_lock", PERIOD, "text", "locked by full_owner", "2026-09-29", "five lanes; ids routing visibility driver returns compliance"),
             ("map", "note.audience", PERIOD, "text", "market_intel_subscribers", "2026-09-29", ""),
             ("cindra", "note.ack", PERIOD, "text", "acknowledged by full_owner", "2026-09-29", "Desk lock desk-lock-17 says routing; the pinned source says visibility; both print"),
             ("lane.compliance", "note.absence", PERIOD, "text", "no_company_found", "2026-09-29", "searched the three vendor lists and the pinned snapshots to the cut-off; no company qualified")]
    b_notes = wrows(os.path.join(D, "map-room-notes.v1.csv"), syn + ["The owner's answerable room notes (route d)."], notes)
    O = os.path.join(HERE, "overlay")
    os.makedirs(O, exist_ok=True)
    ov = []
    for cid, kind, fund, lane, stage in OVERLAY:
        ov += [(cid, "overlay.kind", PERIOD, "text", kind, "2026-09-29", "workspace northbeam"), (cid, "overlay.fund", PERIOD, "text", fund, "2026-09-29", ""),
               (cid, "overlay.lane", PERIOD, "text", lane, "2026-09-29", ""), (cid, "overlay.stage", PERIOD, "text", stage, "2026-09-29", "")]
    wrows(os.path.join(O, "northbeam.overlay.v1.csv"), syn + ["PRIVATE overlay of workspace northbeam: holdings and pipeline. Never a feed of the shared map; read only by map.overlay.isolate and the overlay view."], ov)
    rs = [{"name": n, "type": "string", "required": r, "doc": d} for n, r, d in [
        ("subject", True, "company id, lane id, import id or map"), ("attribute", True, "attribute path"), ("period", False, "the map the row belongs to"),
        ("unit", True, "text | date | url | sha256 | count | bool"), ("value", True, "typed by unit"), ("as_of", True, "date the row was true or fetched"), ("note", False, "")]]
    rs_derived = rs[:6] + [{"name": "source", "type": "string", "required": True, "doc": "circuit@hash12 of the Mode 2 envelope that produced the row"}] + rs[6:]

    def feed(fid, uri, b, as_of, desc, schema=rs):
        return {"id": fid, "kind": "dataset", "uri": uri, "version": "1", "sha256": "sha256:" + sha_hex(b), "as_of": as_of, "description": desc,
                "record_schema": {"id": fid + ".row", "version": 1, "closed": True, "fields": schema}}
    feeds_path = os.path.join(HERE, "feeds.json")
    old_derived = None
    if os.path.exists(feeds_path):
        old = json.load(open(feeds_path))
        old_derived = next((f for f in old.get("feeds", []) if f["id"] == "map-derived"), None)
    derived = {"id": "map-derived", "kind": "dataset", "uri": "datasets/map-derived.v1.csv", "version": "1",
               "sha256": (old_derived or {}).get("sha256", "sha256:" + "0" * 64), "as_of": CUTOFF,
               "description": "Mode 2 derived table: every row names the envelope that produced it. Re-pinned by `bin-concept-map derive --write`.",
               "record_schema": {"id": "map-derived.row", "version": 1, "closed": True, "fields": rs_derived}}
    jdump(feeds_path, {"spec": "supergrok-tracn.feeds.v1", "feeds": [
        feed("map-placements", "datasets/map-placements-2026-09-30.v1.csv", b_place, CUTOFF, "Placements proposed for the 2026-09-30 map with their pinned sources (SYNTHETIC)."),
        feed("map-sealed-prev", "datasets/map-sealed-2026-06-30.v1.csv", b_prev, PREV_CUTOFF, "The previous sealed map, exported at seal (SYNTHETIC). Its sha256 is the prior map's contentHash."),
        feed("map-imports", "datasets/map-imports.v1.csv", b_imp, "2026-09-25", "CB Insights, PitchBook and Affinity list rows, normalised (SYNTHETIC). Draft leads."),
        feed("map-crossapp", "datasets/map-crossapp.v1.csv", b_x, "2026-09-28", "A Desk lock and a Dispute finding about placed companies (SYNTHETIC pointers)."),
        feed("map-room-notes", "datasets/map-room-notes.v1.csv", b_notes, "2026-09-29", "The owner's room notes: taxonomy lock, audience, acknowledgement, absence reason (SYNTHETIC)."),
        derived]})
    return srcs, sha_hex(b_prev)


def gate(fetched):
    if not fetched:
        return "Draft", "no_source"
    if fetched > CUTOFF:
        return "Draft", "fetched_after_cutoff"
    return "Saved", "sourced"


def erd(srcs, prev_hash):
    N, E = [], []

    def node(i, kind, trust, key, name, p, share=None):
        N.append({"id": i, "kind": kind, "fam": FAM[kind], "trust": trust, "share": share or SHARE.get(kind, "workspace"), "key": key, "name": name, "p": p})

    def edge(i, v, a, b, fam, trust, p=None):
        E.append({"id": i, "v": v, "from": a, "to": b, "fam": fam, "trust": trust, "p": p or {}})
    node("n.market", "market", "Saved", MARKET[0], MARKET[1], {"marketId": MARKET[0], "name": MARKET[1]})
    node("n.process", "process", "Saved", MAP_ID, "Map room 2026-09-30", {"mapId": MAP_ID, "cutoff": CUTOFF, "audience": "market_intel_subscribers", "mapType": "market_landscape"})
    edge("e.gates", "GATES", "n.process", "n.market", "gate", "Saved", {"cutoff": CUTOFF})
    for lid, label, order in LANES:
        node("n.lane." + lid, "lane", "Saved", lid, label, {"laneId": lid, "label": label, "order": order})
        edge(f"e.part.{lid}", "PART_OF", "n.lane." + lid, "n.market", "support", "Saved", {"order": order})
    spine, support = [], ["e.gates"] + [f"e.part.{l[0]}" for l in LANES]
    for cid, name, lane, fetched, text in COMPANIES:
        trust, reason = gate(fetched)
        node("n.co." + cid, "company", "Saved", cid, name + " (SYNTHETIC)", {"companyId": cid, "name": name})
        p = {"companyId": cid, "laneId": lane, "mapId": MAP_ID, "cutoff": CUTOFF, "drawn": "solid" if trust == "Saved" else "hollow"}
        if fetched:
            p.update({"sourceSha256": srcs[cid][0], "fetchedAt": fetched})
        if trust == "Saved":
            p["lockId"] = f"map.lock.{cid}"
        else:
            p["draftReason"] = reason
        if cid == "cindra":
            p["acknowledged"] = True
        node("n.pl." + cid, "placement", trust, f"{cid}~{MAP_ID}", f"{name} in {lane}", p)
        edge(f"e.pl.{cid}.lane", "IN_LANE", "n.pl." + cid, "n.lane." + lane, "spine", trust, {"laneId": lane})
        edge(f"e.pl.{cid}.co", "PLACES", "n.pl." + cid, "n.co." + cid, "support", trust, {"companyId": cid})
        if fetched:
            node("n.src." + cid, "source", trust, srcs[cid][0], f"snapshot of {url(cid)}",
                 {"sourceId": "src." + cid, "sha256": srcs[cid][0], "url": url(cid), "fetchedAt": fetched, "quote": text})
            edge(f"e.pl.{cid}.src", "SOURCED_FROM", "n.pl." + cid, "n.src." + cid, "support", trust, {"sha256": srcs[cid][0], "fetchedAt": fetched})
        if trust == "Saved":
            spine.append(f"e.pl.{cid}.lane")
            support += [f"e.pl.{cid}.co"] + ([f"e.pl.{cid}.src"] if fetched else [])
    # previous sealed map + diff (Saved placements only)
    node("n.prev", "prior_map", "Saved", "sha256:" + prev_hash, "Sealed map 2026-06-30", {"mapId": PREV_ID, "cutoff": PREV_CUTOFF, "contentHash": "sha256:" + prev_hash})
    node("n.co.orbin", "company", "Saved", "orbin", "Orbin Labs (SYNTHETIC)", {"companyId": "orbin", "name": "Orbin Labs"})
    for cid, kind, a, b in [("tessel", "moved", "visibility", "routing"), ("fennick", "added", "", "returns"), ("orbin", "removed", "visibility", "")]:
        node("n.chg." + cid, "change", "Saved", f"{cid}~{MAP_ID}", f"{NAMES[cid]} {kind}", {"companyId": cid, "mapId": MAP_ID, "changeKind": kind, "fromLane": a, "toLane": b})
        edge("e.chg." + cid, "CHANGED_SINCE", "n.chg." + cid, "n.prev", "support", "Saved", {"changeKind": kind, "fromLane": a, "toLane": b})
        support.append("e.chg." + cid)
    node("n.gap.compliance", "gap", "Absence", "compliance", "Carrier compliance and safety: no company found", {"laneId": "compliance", "absenceCode": "no_company_found",
         "reason": "searched the three vendor lists and the pinned snapshots to the cut-off; no company qualified"})
    edge("e.gap.compliance", "GAP_IN", "n.gap.compliance", "n.lane.compliance", "support", "Saved", {"absenceCode": "no_company_found"})
    support.append("e.gap.compliance")
    node("n.co.ivo", "company", "Draft", "ivo", "Ivo Parcel (SYNTHETIC, imported lead)", {"companyId": "ivo", "name": "Ivo Parcel"})
    for iid, vendor, name, cat, match in IMPORTS:
        node("n." + iid, "import", "Draft", iid, f"{vendor} row: {name}", {"importId": iid, "vendor": vendor, "name": name, "category": cat, "companyId": match or "ivo"})
        tag = iid.split(".")[1]
        if match == "tessel":
            edge(f"e.imp.{tag}", "CONTRADICTS", "n." + iid, "n.pl.tessel", "support", "Draft", {"left": "import visibility", "right": "placement routing", "acknowledged": False})
        elif match == "arlo":
            edge(f"e.imp.{tag}", "RECONCILES", "n." + iid, "n.pl.arlo", "support", "Draft", {"left": "import routing", "right": "placement routing"})
        else:
            edge(f"e.imp.{tag}", "PROPOSES", "n." + iid, "n.lane." + cat, "support", "Draft", {"category": cat})
            edge(f"e.imp.{tag}.co", "PLACES", "n." + iid, "n.co.ivo", "support", "Draft", {"companyId": "ivo"})
    for cid, app, attr, val, ref in CROSSAPP:
        rid = ref.split()[2]
        node(f"n.x.{app}.{cid}", "crossref", "Saved", f"{app}~{rid}", f"{app} on {NAMES[cid]}", {"app": app, "ref": rid, "value": val, "companyId": cid})
        if app == "desk":
            edge(f"e.x.{app}.{cid}", "CONTRADICTS", "n.pl." + cid, f"n.x.{app}.{cid}", "support", "Saved", {"left": "placement visibility", "right": "desk lock routing", "acknowledged": True})
        else:
            edge(f"e.x.{app}.{cid}", "RECONCILES", "n.pl." + cid, f"n.x.{app}.{cid}", "support", "Saved", {"left": "placement driver", "right": "dispute refuted returns claim"})
        support.append(f"e.x.{app}.{cid}")
    g = {"kind": "tracn.room-graph", "specVersion": 2, "appId": APP_ID, "app": APP, "roomId": MAP_ID, "profileId": "profile.map.fixture", "ccv": 1,
         "synthetic": "SYNTHETIC - fictional market, companies and URLs (.example) for bin-concept-map smoke paths.",
         "cutoff": CUTOFF, "mapType": "market_landscape",
         "completion": "the shared map: trust here is re-derived by map.placement.gate and must agree (bin-concept-map derive fails on drift)",
         "pcvc": {"coverage": "no PCVC helper return in this fixture", "savedWrites": 0, "may": "draft lane prose and return public page pointers as Draft", "mayNot": "place a company, write a figure or a Saved value"},
         "provenance": "inputs/make_map.py (synthetic generator; deterministic)",
         "events": [{"n": 1, "h": "cutoff " + CUTOFF, "ref": "n.process"}, {"n": 2, "h": "previous sealed map " + PREV_ID, "ref": "n.prev"},
                    {"n": 3, "h": "vendor lists imported as Draft", "ref": "n.imp.01"}, {"n": 4, "h": "contradiction acknowledged by full_owner", "ref": "n.pl.cindra"}],
         "lineup": {"spine": spine, "support": support, "gaps": ["n.gap.compliance"], "bans": [], "omit": []},
         "forbidden": "OVERLAY_WRITE", "nodes": N, "edges": E}
    jdump(os.path.join(HERE, "erd.graph.json"), g)
    fx = os.path.join(HERE, "fixtures")
    os.makedirs(fx, exist_ok=True)
    bad = copy.deepcopy(g)  # a placement fetched after the cut-off presented as Saved
    for n in bad["nodes"]:
        if n["id"] in ("n.pl.gorse", "n.src.gorse"):
            n["trust"] = "Saved"
            if n["kind"] == "placement":
                n["p"]["lockId"] = "map.lock.gorse"
                n["p"].pop("draftReason", None)
                n["p"]["drawn"] = "solid"
    jdump(os.path.join(fx, "saved-after-cutoff.graph.json"), bad)
    leak = copy.deepcopy(g)  # the private overlay written into the shared map
    leak["nodes"].append({"id": "n.ov.hollis", "kind": "holding", "fam": "pointer", "trust": "Draft", "share": "workspace", "key": "hollis", "name": "Hollis Dock (overlay)",
                          "p": {"fundName": "Northbeam Fund II", "stage": "first_meeting"}})
    jdump(os.path.join(fx, "overlay-leak.graph.json"), leak)
    return g


def intake(prev_hash):
    def de(cid, text, feed, subject, attr, expected, ents, rels=()):
        return {"claim_id": cid, "text": text, "kind": "dataset_equals", "entity_ids": list(ents), "relation_ids": list(rels), "feed": feed,
                "params": {"match": {"subject": subject, "attribute": attr, "period": PERIOD}, "field": "value", "expected": expected}}

    def rh(cid, text, circuit, expect, cons, ents, rels=(), graph=None):
        p = {"circuit": circuit, "docs": "../docs", "app": APP, "expect": expect, "constraints": cons}
        if graph:
            p["graph"] = graph
        return {"claim_id": cid, "text": text, "kind": "rule_holds", "entity_ids": list(ents), "relation_ids": list(rels), "params": p}
    D, PL = "map-derived", "map-placements"
    claims = [
        de("map.c01.arlo-lane", "Arlo Routeworks is placed in lane routing on the 2026-09-30 map", PL, "arlo", "placement.lane", "routing", ["n.pl.arlo"], ["e.pl.arlo.lane"]),
        de("map.c02.tessel-saved", "Tessel Data's placement passes the source gate (Saved)", D, "tessel", "gate.trust", "Saved", ["n.pl.tessel"], ["e.pl.tessel.src"]),
        de("map.c03.quillon-draft", "Quillon Freight has no pinned source, so its placement stays Draft", D, "quillon", "gate.reason", "no_source", ["n.pl.quillon"]),
        de("map.c04.gorse-draft", "Gorse Logistics' source was fetched after the cut-off, so its placement stays Draft", D, "gorse", "gate.reason", "fetched_after_cutoff", ["n.pl.gorse"]),
        de("map.c05.tessel-moved", "Tessel Data moved from visibility to routing since the 2026-06-30 sealed map", D, "tessel", "diff.change", "moved", ["n.chg.tessel"], ["e.chg.tessel"]),
        de("map.c06.fennick-added", "Fennick Returns was added since the 2026-06-30 sealed map", D, "fennick", "diff.change", "added", ["n.chg.fennick"], ["e.chg.fennick"]),
        de("map.c07.orbin-removed", "Orbin Labs was removed since the 2026-06-30 sealed map", D, "orbin", "diff.change", "removed", ["n.chg.orbin"], ["e.chg.orbin"]),
        de("map.c08.prev-hash", "The previous sealed map's content hash is the pinned export's sha256", D, "map.prev", "prev.content_hash", "sha256:" + prev_hash, ["n.prev"]),
        de("map.c09.compliance-gap", "Lane compliance has no Saved placement and prints as Absence no_company_found", D, "lane.compliance", "absence.code", "no_company_found", ["n.gap.compliance"], ["e.gap.compliance"]),
        de("map.c10.imports-draft", "No vendor list import became Saved (none of the three)", D, "imports", "imports.saved", "0", ["n.imp.01", "n.imp.02", "n.imp.03"]),
        de("map.c11.import-conflict", "The CB Insights row for Tessel Data contradicts its Saved placement", D, "imp.01", "import.match", "contradicts", ["n.imp.01"], ["e.imp.01"]),
        de("map.c12.desk-contradicts", "The Desk lock on Cindra Track contradicts its Saved placement", D, "cindra", "reconcile.desk", "contradicts", ["n.x.desk.cindra"], ["e.x.desk.cindra"]),
        de("map.c13.dispute-reconciles", "The Dispute finding on Dovetail POD reconciles with its placement", D, "dovetail", "reconcile.dispute", "reconciles", ["n.x.dispute.dovetail"], ["e.x.dispute.dovetail"]),
        de("map.c14.ack-cindra", "The owner acknowledged the Cindra Track contradiction", "map-room-notes", "cindra", "note.ack", "acknowledged by full_owner", ["n.pl.cindra"], ["e.x.desk.cindra"]),
        de("map.c15.overlay-isolated", "The shared map bytes are equal with and without the private overlay", D, "overlay", "overlay.shared_bytes_equal", "true", ["n.process"]),
        de("map.c16.pptx-slides", "The PPTX export has one slide per lane plus a gaps slide (six)", D, "export", "pptx.slides", "6", ["n.process"]),
        de("map.c17.pptx-deterministic", "Rendering the PPTX twice gives the same bytes", D, "export", "pptx.deterministic", "true", ["n.process"]),
        de("map.c18.tessel-visibility", "Tessel Data is in lane visibility on the 2026-09-30 map (the CB Insights category)", PL, "tessel", "placement.lane", "visibility", ["n.pl.tessel"], ["e.imp.01"]),
        de("map.c19.ivo-source", "Ivo Parcel (PitchBook list) has a pinned source", PL, "ivo", "placement.source_sha256", "sha256", ["n.co.ivo"], ["e.imp.02"]),
        {"claim_id": "map.c20.graph-sound", "text": "The shared map graph is structurally sound", "kind": "graph_structure", "entity_ids": ["n.market"], "relation_ids": ["e.gates"], "params": {"require": []}},
        rh("map.c21.cutoff-holds", "Nothing locked on the map is dated after the cut-off", "m2.cutoff.gate", "PASS", ["C-CU1", "C-CU2", "C-CU3"], ["n.process"]),
        rh("map.c22.cutoff-refuses", "A Saved placement fetched after the cut-off is refused", "m2.cutoff.gate", "FAIL", ["C-CU2"], ["n.pl.gorse"], (), "fixtures/saved-after-cutoff.graph.json"),
        rh("map.c23.overlay-leak-refused", "An overlay holding written into the shared map is refused", "m2.ban.scan", "FAIL", ["C-BN2"], ["n.process"], (), "fixtures/overlay-leak.graph.json"),
        rh("map.c24.lineup-projects", "The printed lineup projects (no Draft printed)", "m2.lineup.project", "PASS", [], ["n.gap.compliance"], ["e.gap.compliance"]),
        {"claim_id": "map.c25.grammar-full", "text": "The shared map speaks the Map grammar", "kind": "grammar_conforms", "entity_ids": [], "relation_ids": ["e.pl.arlo.lane"], "params": {"docs": "../docs", "app": APP, "require": []}},
        de("map.c26.saved-count", "Six placements are Saved on the 2026-09-30 map", D, "map", "map.saved_placements", "6", ["n.process"]),
        de("map.c27.audience", "The sealed map's audience is market_intel_subscribers", "map-room-notes", "map", "note.audience", "market_intel_subscribers", ["n.process"]),
        de("map.c28.taxonomy-lock", "The lane taxonomy is locked by full_owner", "map-room-notes", "map", "note.taxonomy_lock", "locked by full_owner", ["n.lane.routing"], ["e.part.routing"]),
        de("map.c29.fennick-source", "Fennick Returns' source hash matches its pinned snapshot", D, "fennick", "gate.source_match", "true", ["n.pl.fennick", "n.src.fennick"], ["e.pl.fennick.src"]),
        de("map.c30.arlo-url", "Arlo Routeworks' source was fetched from its product page", PL, "arlo", "placement.url", url("arlo"), ["n.src.arlo"], ["e.pl.arlo.src"]),
    ]
    jdump(os.path.join(HERE, "intake.json"), {"spec": "supergrok-tracn.intake.v1", "intake_id": "map-intake-001", "observed_at": "2026-10-03T20:00:00Z", "graph": "erd.graph.json", "claims": claims})
    lines = [
        {"text": "[[n.market]]: the sealed map at the cut-off, five lanes.", "names": ["n.process"], "relations": ["e.gates"]},
        {"text": "[[n.lane.routing]] holds [[n.pl.arlo]], [[n.pl.bexley]] and [[n.pl.tessel]], each sourced.", "names": [], "relations": ["e.pl.arlo.lane", "e.pl.bexley.lane", "e.pl.tessel.lane"]},
        {"text": "[[n.lane.visibility]] holds [[n.pl.cindra]]; a Desk lock disagrees and both views print.", "names": ["n.x.desk.cindra"], "relations": ["e.pl.cindra.lane", "e.x.desk.cindra"]},
        {"text": "[[n.lane.driver]] holds [[n.pl.dovetail]]; [[n.lane.returns]] holds [[n.pl.fennick]].", "names": [], "relations": ["e.pl.dovetail.lane", "e.pl.fennick.lane"]},
        {"text": "[[n.lane.compliance]] is empty and prints as [[n.gap.compliance]].", "names": [], "relations": ["e.gap.compliance"]},
        {"text": "Since [[n.prev]]: [[n.chg.tessel]], [[n.chg.fennick]], [[n.chg.orbin]].", "names": [], "relations": ["e.chg.tessel", "e.chg.fennick", "e.chg.orbin"]},
    ]
    jdump(os.path.join(HERE, "letter.lines.json"), {"lines": lines})


if __name__ == "__main__":
    catalogs()
    srcs, prev_hash = fixture()
    g = erd(srcs, prev_hash)
    intake(prev_hash)
    print("slots", len(SLOTS), "required", sum(1 for s in SLOTS if s[8]), "probes", len(P), "nodes", len(g["nodes"]), "edges", len(g["edges"]))
