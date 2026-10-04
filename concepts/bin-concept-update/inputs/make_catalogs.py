#!/usr/bin/env python3
"""bin-concept-update: write the room's schema catalogs from one table (stdlib only).

One source of truth for the face (slots), the probes and their routing, the KPI
catalog, the entity and relation catalogs, the roles and the guide cards, so the docs
cannot drift from each other. The binary reads docs/schemas/packet-schema.json (the
gate) and docs/schemas/probe-routing.json (probe resolution). Deterministic output.
Usage: python3 inputs/make_catalogs.py   (from concepts/bin-concept-update)
"""
import csv
import io
import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
S = os.path.join(ROOT, "docs", "schemas")
CORE_Q = "What happened this period, and which figures are certified?"

# n, slot_id, module, prompt, input_kind, entities(kind), relation, pcvc, required, complete_when, elements (ERD ids the gate reads)
SLOTS = [
    (1, "slot.01_company.issuer", "01_company", "Company", "text", "company", "REPORTS", "never", True, "issuerId on company via REPORTS", ["n.company"]),
    (2, "slot.02_period.period", "02_period", "Period", "period", "period", "REPORTS", "never", True, "periodId on period via REPORTS", ["n.period.q3"]),
    (3, "slot.03_cadence.cadence", "03_cadence", "Cadence", "enum", "process", "GATES", "never", True, "cadence on process via GATES (monthly | quarterly)", ["n.process"]),
    (4, "slot.04_cutoff.cutoff", "04_cutoff", "Cut-off", "date", "process", "GATES", "never", True, "cutoff on process via GATES", ["n.process"]),
    (5, "slot.05_audience.audience", "05_audience", "Audience", "enum", "process", "GATES", "never", True, "audience on process (investors_of_record | lp_rollup)", ["n.process"]),
    (6, "slot.06_mrr.mrr", "06_kpi_core", "MRR at period end", "money", "kpi", "SOURCED_FROM", "never", True, "kpi mrr Saved via SOURCED_FROM billing export", ["n.kpi.q3.mrr"]),
    (7, "slot.07_arr.arr", "06_kpi_core", "ARR (12 x MRR)", "money", "kpi", "DERIVED_FROM", "never", True, "kpi arr Saved via DERIVED_FROM mrr", ["n.kpi.q3.arr"]),
    (8, "slot.08_revenue.revenue", "06_kpi_core", "Revenue for the period", "money", "kpi", "SOURCED_FROM", "never", True, "kpi revenue Saved via SOURCED_FROM GL close", ["n.kpi.q3.revenue"]),
    (9, "slot.09_growth.growth", "06_kpi_core", "MRR growth QoQ", "percent", "kpi", "DERIVED_FROM", "never", False, "kpi growth Saved via DERIVED_FROM mrr (two periods) or absenceCode no_prior_period", ["n.kpi.q3.growth"]),
    (10, "slot.10_cash.cash", "07_cash", "Bank cash at period end", "money", "kpi", "SOURCED_FROM", "never", True, "kpi cash Saved via SOURCED_FROM bank statement", ["n.kpi.q3.cash"]),
    (11, "slot.11_burn.burn", "07_cash", "Net burn (T3M mean)", "money", "kpi", "SOURCED_FROM", "never", True, "kpi burn Saved via SOURCED_FROM bank flows; definition printed", ["n.kpi.q3.burn"]),
    (12, "slot.12_runway.runway", "07_cash", "Runway (months)", "months", "kpi", "DERIVED_FROM", "never", True, "kpi runway Saved via DERIVED_FROM cash and burn, or absenceCode default_alive", ["n.kpi.q3.runway"]),
    (13, "slot.13_rollforward.rollforward", "07_cash", "Cash roll-forward ties", "check", "kpi", "ROLLS_FORWARD", "never", True, "ROLLS_FORWARD q3 cash -> q2 cash with zero residual", ["e.rf.q3"]),
    (14, "slot.14_headcount.headcount", "08_team", "Headcount", "count", "kpi", "SOURCED_FROM", "never", True, "kpi headcount Saved via SOURCED_FROM HRIS export", ["n.kpi.q3.headcount"]),
    (15, "slot.15_customers.customers", "08_team", "Customers", "count", "kpi", "SOURCED_FROM", "never", False, "kpi customers Saved via SOURCED_FROM CRM export, or Needs evidence on the gap shelf", ["n.kpi.q3.customers"]),
    (16, "slot.16_nrr.nrr", "08_team", "Net revenue retention", "percent", "kpi", "MEASURED_IN", "never", False, "kpi nrr Saved or absenceCode not_tracked", ["n.kpi.q3.nrr"]),
    (17, "slot.17_prior.reconcile", "09_reconcile", "Reconciliation to the last sealed update", "check", "packet", "RECONCILES|CONTRADICTS", "never", True, "every sealed prior KPI RECONCILES or CONTRADICTS its restated ledger figure", ["n.pk.q2", "n.pv.q2.mrr", "n.pv.q2.cash", "n.pv.q2.runway"]),
    (18, "slot.18_vdr.reconcile", "09_reconcile", "Reconciliation to the VDR packet", "check", "packet", "RECONCILES|CONTRADICTS", "never", True, "every VDR KPI RECONCILES or CONTRADICTS the ledger at the VDR as-of", ["n.pk.vdr", "n.pv.vdr.arr", "n.pv.vdr.cash", "n.pv.vdr.headcount"]),
    (19, "slot.19_conflicts.acknowledged", "09_reconcile", "Every contradiction acknowledged", "check", "kpi", "CONTRADICTS", "never", True, "every CONTRADICTS edge carries an owner acknowledgement; both figures print", []),
    (20, "slot.20_milestones.milestones", "10_story", "Key milestones", "list", "milestone", "OCCURRED_IN", "never", False, "milestone date on milestone via OCCURRED_IN", ["n.ms.soc2", "n.ms.pilot"]),
    (21, "slot.21_asks.intro", "11_asks", "Ask: introductions", "text", "ask", "ASKS", "never", False, "ask type intro via ASKS", ["n.ask.intro"]),
    (22, "slot.22_asks.hire", "11_asks", "Ask: hires", "text", "ask", "ASKS", "never", False, "ask type hire via ASKS", ["n.ask.hire"]),
    (23, "slot.23_asks.help", "11_asks", "Ask: help", "text", "ask", "ASKS", "never", False, "ask type help via ASKS", ["n.ask.help"]),
    (24, "slot.24_narrative.highlights", "10_story", "Highlights (prose)", "prose", "narrative", "CITES", "pcvc_generative", False, "sentences pass numerals.scan: every figure quotes a cited Saved node", ["n.narrative"]),
    (25, "slot.25_narrative.lowlights", "10_story", "Lowlights (prose)", "prose", "narrative", "CITES", "pcvc_generative", False, "sentences pass numerals.scan: every figure quotes a cited Saved node", ["n.narrative"]),
    (26, "slot.26_questions.questions", "12_questions", "Investor questions", "list", "question", "ANSWERS", "never", False, "each question answered once via ANSWERS, or open", ["n.q.burn", "n.q.restate"]),
    (27, "slot.27_lp.rollup", "13_lp", "LP roll-up row", "record", "lp_report", "ROLLS_UP", "never", False, "certified KPIs ROLLS_UP into the LP row; fund marks stay Absence until the GP locks them", ["n.lp.rollup"]),
    (28, "slot.28_sources.register", "14_sources", "Source register", "list", "evidence", "SOURCED_FROM", "never", True, "every source pinned by sha256; ledger locked by the owner", ["n.ev.ledger"]),
]

ORDER = ["core-memory", "m1-certificate", "m2-compute", "external-source", "owner-note", "m3-generation"]


def pcvc_block(kind, helper, instead, data):
    return {"kind": [kind], "helper": helper,
            "returns": "COVERAGE (proposal | no-finding | limitation | truncation | failure); trust stays Draft" if kind == "lookup"
            else "GENERATED prose; trust stays Draft; numerals.scan gates every sentence",
            "saved_writes": 0, "could_serve_instead": instead,
            "linux_proves": {
                "data": data,
                "schema": "probe record vs schemas/question.schema.json; slot shape per schemas/packet-schema.json",
                "io": "Draft pointer or Draft prose only; no certificate; never a Saved write (pcvcSavedWrites 0)",
                "smoke": "bin-concept-update smoke; out/smoke/SMOKE-RESULTS.json",
                "matrix": "this probe x route row, validated by Mode 4 I5 (order, owner rule, pcvc fields)",
                "independent_graph": "inputs/erd.graph.json checked by m2.graph.validate (out/runs/m2.graph.validate.erd.json) independent of the pack graph"}}


# id, slot, text, property, valueType, origin, memoryClass, memoryShare, absence, order, claims, m2_rule, pcvc, nodes, relations
P = []


def probe(name, slot, text, prop, vt, origin, mc, ms, absence, order, claims=(), m2=None, pcvc=None, nodes=(), rels=()):
    P.append(dict(name=name, slot=slot, text=text, property=prop, valueType=vt, origin=origin, memoryClass=mc, memoryShare=ms,
                  absence=absence, order=order, claims=list(claims), m2=m2, pcvc=pcvc, nodes=list(nodes), rels=list(rels)))


CM, M1, M2, EX, ON, M3 = ORDER
probe("legal_name", "slot.01_company.issuer", "company legal name", "legalName", "string", "either", "anchor", "workspace", "waits", [CM, ON], ["update.c43.vdr-hash"], None, None, ["n.company"], ["REPORTS"])
probe("issuer_id", "slot.01_company.issuer", "issuer id", "issuerId", "id", "either", "anchor", "workspace", "waits", [CM, M1, ON], ["update.c51.issuer"], None, None, ["n.company"], ["REPORTS"])
probe("period_id", "slot.02_period.period", "reporting period", "periodId", "period", "owner", "anchor", "workspace", "waits", [CM, M2, ON], ["update.c51.issuer"], "calendar rule: quarter_months(period) has three closed months in the ledger", None, ["n.period.q3"], ["REPORTS"])
probe("cadence", "slot.03_cadence.cadence", "update cadence", "cadence", "enum", "owner", "classification", "workspace", "waits", [CM, ON], ["update.c62.cadence"], None, None, ["n.process"], ["GATES"])
probe("cutoff", "slot.04_cutoff.cutoff", "cut-off date", "cutoff", "date", "owner", "anchor", "workspace", "waits", [ON], ["update.c50.cutoff"], None, None, ["n.process"], ["GATES"])
probe("audience", "slot.05_audience.audience", "audience", "audience", "enum", "owner", "classification", "workspace", "waits", [CM, ON], ["update.c63.audience"], None, None, ["n.process"], ["GATES"])
probe("mrr_end", "slot.06_mrr.mrr", "MRR at period end", "value", "money", "owner", "measurement", "workspace", "waits", [CM, M1, ON], ["update.c01.mrr-q3"], None, None, ["n.kpi.q3.mrr"], ["SOURCED_FROM"])
probe("arr", "slot.07_arr.arr", "ARR (12 x MRR)", "value", "money", "owner", "measurement", "workspace", "waits", [M1, M2, ON], ["update.c11.arr-q3"], "update.kpi.growth: arr = 12 x mrr.end (C-UK3)", None, ["n.kpi.q3.arr"], ["DERIVED_FROM"])
probe("revenue", "slot.08_revenue.revenue", "revenue for the period", "value", "money", "owner", "measurement", "workspace", "waits", [M1, M2, ON], ["update.c10.revenue-q3"], "update.kpi.growth: revenue.total = sum of the three monthly GL rows", None, ["n.kpi.q3.revenue"], ["SOURCED_FROM"])
probe("growth_qoq", "slot.09_growth.growth", "MRR growth QoQ", "value", "percent", "owner", "measurement", "workspace", "no_prior_period", [M2, ON], ["update.c12.growth-q3"], "update.kpi.growth: growth_tenths(prev, cur), half away from zero", None, ["n.kpi.q3.growth"], ["DERIVED_FROM"])
probe("cash_bank", "slot.10_cash.cash", "bank cash at period end", "value", "money", "owner", "measurement", "workspace", "needs_evidence", [M1, ON], ["update.c02.cash-q3"], None, None, ["n.kpi.q3.cash"], ["SOURCED_FROM"])
probe("fx_reference", "slot.10_cash.cash", "FX reference rate for a non-USD balance", "fxRate", "number", "public", "pointer", "pointer", "not_applicable", [CM, EX, ON], [], None,
      pcvc_block("lookup", "lookupFxReference (a public central-bank reference rate; planned)", "deterministic: a sha256-pinned reference-rate file as a Mode 1 dataset feed; the owner still locks which rate converts the balance",
                 "no non-USD balance in the synthetic ledger (inputs/datasets/ferrow-ledger.v1.csv); the probe resolves to Absence not_applicable"), ["n.kpi.q3.cash"], ["SOURCED_FROM"])
probe("net_burn", "slot.11_burn.burn", "net burn (T3M mean)", "value", "money", "owner", "measurement", "workspace", "waits", [M1, M2, ON], ["update.c13.burn-q3"], "update.kpi.burn: mean(disbursements - collections) over the quarter (C-UK1)", None, ["n.kpi.q3.burn"], ["SOURCED_FROM"])
probe("burn_definition", "slot.11_burn.burn", "burn definition", "definition", "enum", "owner", "classification", "workspace", "waits", [CM, ON], ["update.c64.burn-definition"], None, None, ["n.kpi.q3.burn"], ["SOURCED_FROM"])
probe("runway", "slot.12_runway.runway", "runway in months", "value", "months", "owner", "measurement", "workspace", "default_alive", [M2, ON], ["update.c14.runway-q3"], "update.kpi.runway: floor(10 x cash / burn) tenths; burn <= 0 is DefaultAlive (C-UK4)", None, ["n.kpi.q3.runway"], ["DERIVED_FROM"])
probe("stated_runway", "slot.12_runway.runway", "the founder's stated runway", "statedValue", "months", "owner", "assertion", "workspace", "waits", [M1, M2, ON], ["update.c26.stated-runway", "update.c30.check-stated-runway"], "update.kpi.stated_check: stated vs computed, both kept (C-UK5)", None, ["n.st.runway"], ["STATES", "CONTRADICTS"])
probe("rollforward", "slot.13_rollforward.rollforward", "cash roll-forward residual", "residual", "money", "owner", "measurement", "workspace", "needs_evidence", [M2, ON], ["update.c15.rollforward-q3"], "update.kpi.rollforward: close - (open + collections - disbursements + financing) (C-UK2)", None, ["n.kpi.q3.cash", "n.kpi.q2.cash"], ["ROLLS_FORWARD"])
probe("headcount", "slot.14_headcount.headcount", "headcount at period end", "value", "count", "owner", "measurement", "workspace", "waits", [M1, ON], ["update.c03.headcount-q3"], None, None, ["n.kpi.q3.headcount"], ["SOURCED_FROM"])
probe("customers", "slot.15_customers.customers", "paying customers at period end", "value", "count", "owner", "measurement", "workspace", "needs_evidence", [M1, ON], ["update.c04.customers-q3"], None, None, ["n.kpi.q3.customers"], ["SOURCED_FROM"])
probe("nrr", "slot.16_nrr.nrr", "net revenue retention", "value", "percent", "owner", "measurement", "workspace", "not_tracked", [M1, ON], ["update.c59.nrr-absence"], None, None, ["n.kpi.q3.nrr"], ["MEASURED_IN"])
probe("prior_packet", "slot.17_prior.reconcile", "last sealed update packet", "contentHash", "sha256", "either", "pointer", "pointer", "first_update", [CM, ON], ["update.c48.sealed-q2-hash"], None, None, ["n.pk.q2"], ["COVERS"])
probe("restatement", "slot.17_prior.reconcile", "restatement vs the last sealed update", "delta", "money", "owner", "measurement", "workspace", "waits", [CM, M2, ON], ["update.c45.sealed-q2-cash", "update.c31.check-prior-cash"], "update.kpi.reconcile: sealed vs restated ledger figure, same period (C-UK5)", None, ["n.pv.q2.cash", "n.kpi.q2.cash"], ["CONTRADICTS", "RECONCILES"])
probe("vdr_packet", "slot.18_vdr.reconcile", "sealed VDR deal artifact", "contentHash", "sha256", "either", "pointer", "pointer", "no_vdr_room", [CM, ON], ["update.c43.vdr-hash"], None, None, ["n.pk.vdr"], ["COVERS"])
probe("vdr_check", "slot.18_vdr.reconcile", "VDR figures vs the ledger at the VDR as-of", "delta", "money", "owner", "measurement", "workspace", "waits", [CM, M2, ON], ["update.c40.vdr-arr", "update.c33.check-vdr-arr"], "update.kpi.vdr_check: VDR slot vs ledger at the packet as-of (C-UK5)", None, ["n.pv.vdr.arr", "n.kpi.q1.arr"], ["CONTRADICTS", "RECONCILES"])
probe("ack", "slot.19_conflicts.acknowledged", "owner acknowledgement of each contradiction", "acknowledged", "bool", "owner", "assertion", "workspace", "not_applicable", [ON], ["update.c61.ack-st-runway", "update.c61.ack-q2-cash", "update.c61.ack-q2-runway", "update.c61.ack-vdr-arr"], None, None, ["n.ev.notes"], ["CONTRADICTS"])
probe("milestone_date", "slot.20_milestones.milestones", "milestone date", "date", "date", "owner", "assertion", "workspace", "waits", [M1, ON], ["update.c57.ms-soc2"], None, None, ["n.ms.soc2"], ["OCCURRED_IN"])
probe("milestone_public", "slot.20_milestones.milestones", "public corroboration of a milestone", "pointerUri", "uri", "public", "pointer", "pointer", "waits", [CM, EX, ON], [], None,
      pcvc_block("lookup", "lookupPublicPointer (press release or registry page; planned)", "deterministic: a sha256-pinned snapshot of the public page as a Mode 1 dataset; the owner still locks the milestone",
                 "milestone rows of inputs/datasets/ferrow-room-notes.v1.csv (owner); no live lookup on Linux"), ["n.ms.pilot"], ["OCCURRED_IN"])
probe("ask_intro", "slot.21_asks.intro", "introduction ask", "text", "string", "owner", "assertion", "workspace", "no_ask", [ON], ["update.c56.ask-intro"], None, None, ["n.ask.intro"], ["ASKS"])
probe("ask_hire", "slot.22_asks.hire", "hiring ask", "text", "string", "owner", "assertion", "workspace", "no_ask", [ON], ["update.c56.ask-hire"], None, None, ["n.ask.hire"], ["ASKS"])
probe("ask_help", "slot.23_asks.help", "help ask", "text", "string", "owner", "assertion", "workspace", "no_ask", [ON], ["update.c56.ask-help"], None, None, ["n.ask.help"], ["ASKS"])
probe("highlights", "slot.24_narrative.highlights", "highlights prose", "prose", "text", "either", "assertion", "workspace", "no_draft", [ON, M3], [], "update.narrative.numerals_scan: every numeral quotes a cited Saved node (C-UN1)",
      pcvc_block("generative", "Mode 3 prose draft (replay fixture on Linux; xAI only on macOS)", "deterministic: a template sentence per Saved KPI (\"<label> was <display> [node]\") rendered by Mode 2; prose stays optional",
                 "inputs/m3-reply.replay.json (hand-written replay fixture, GENERATED); out/predictions/"), ["n.narrative"], ["CITES"])
probe("lowlights", "slot.25_narrative.lowlights", "lowlights prose", "prose", "text", "either", "assertion", "workspace", "no_draft", [ON, M3], [], "update.narrative.numerals_scan (C-UN1)",
      pcvc_block("generative", "Mode 3 prose draft (replay fixture on Linux; xAI only on macOS)", "deterministic: one sentence per CONTRADICTS edge and per Needs-evidence gap, from their typed fields",
                 "inputs/m3-reply.replay.json (hand-written replay fixture, GENERATED)"), ["n.narrative"], ["CITES"])
probe("question_answer", "slot.26_questions.questions", "investor question answered once", "answer", "text", "owner", "assertion", "workspace", "open", [CM, ON], ["update.c53.q-burn"], None, None, ["n.q.burn"], ["ANSWERS"])
probe("question_open", "slot.26_questions.questions", "open investor question", "status", "enum", "owner", "assertion", "workspace", "open", [CM, ON], ["update.c55.q-pipeline"], None, None, ["n.q.pipeline"], ["RAISED_IN"])
probe("invested_capital", "slot.27_lp.rollup", "invested capital (cost)", "investedCapital", "money", "either", "measurement", "profile-only", "waits", [CM, ON], ["update.c44.vdr-holding"], None, None, ["n.investor"], ["HOLDS"])
probe("ownership_fd", "slot.27_lp.rollup", "fully diluted ownership", "ownershipFd", "percent", "either", "measurement", "profile-only", "waits", [CM, ON], ["update.c65.vdr-ownership"], None, None, ["n.investor"], ["HOLDS"])
probe("fair_value", "slot.27_lp.rollup", "reported value (GP mark)", "reportedValue", "money", "owner", "measurement", "profile-only", "not_marked", [ON], ["update.c66.fair-value-absence"], None, None, ["n.lp.rollup"], ["REPORTS_TO"])
probe("peer_benchmark", "slot.27_lp.rollup", "public peer benchmark for burn or growth", "benchmark", "number", "public", "pointer", "pointer", "no_benchmark", [CM, EX, ON], [], None,
      pcvc_block("lookup", "lookupBenchmark (published SaaS benchmark tables; planned)", "deterministic: a sha256-pinned benchmark table as a Mode 1 dataset with its publication date; context only, never a KPI",
                 "no benchmark feed pinned; the probe stays Draft or Absence no_benchmark"), ["n.lp.rollup"], ["ROLLS_UP"])
probe("source_register", "slot.28_sources.register", "source register", "sha256", "sha256", "owner", "evidence", "pointer", "waits", [M1, ON], ["update.c52.ledger-lock"], None, None, ["n.ev.ledger"], ["SOURCED_FROM"])
probe("ledger_lock", "slot.28_sources.register", "owner lock on the ledger export", "lockId", "id", "owner", "evidence", "workspace", "waits", [M1, ON], ["update.c52.ledger-lock"], None, None, ["n.ev.ledger"], ["SOURCED_FROM"])

for i, p in enumerate(P):
    p["id"] = "p.%02d.%s" % (i + 1, p["name"])

SAVED_NEEDS = {"owner": "A certificate over the owner's pinned export or note, or an explicit Absence. A helper return is not enough.",
               "either": "A certificate over a pinned source or sealed memory, or an owner note. A helper return is not enough.",
               "public": "An owner lock on the pointer. A helper return is coverage only and stays Draft."}


def jdump(path, obj):
    with open(path, "w") as f:
        f.write(json.dumps(obj, indent=2, sort_keys=False) + "\n")


def wcsv(path, header, rows):
    buf = io.StringIO()
    w = csv.writer(buf, lineterminator="\n")
    w.writerow(header)
    w.writerows(rows)
    with open(path, "w") as f:
        f.write(buf.getvalue())


def main():
    os.makedirs(S, exist_ok=True)
    req = [s for s in SLOTS if s[8]]
    pid = {p["name"]: p["id"] for p in P}
    gen = [p["id"] for p in P if p["pcvc"] and p["pcvc"]["kind"] == ["generative"]]
    look = [p["id"] for p in P if p["pcvc"] and p["pcvc"]["kind"] == ["lookup"]]
    jdump(os.path.join(S, "packet-schema.json"), {
        "coreQuestion": CORE_Q, "note": "The binary reads this file as the gate: a required slot resolves when every element is Saved or a typed Absence. Same Current Context and same schema hash give the same packet bytes.",
        "packetSchemaId": "tracn.update.face", "questionCount": len(SLOTS), "requiredQuestionCount": len(req), "room": "Update",
        "slots": [{"completeWhen": s[9], "elements": s[10], "entities": s[5], "id": s[1], "module": s[2], "n": s[0], "name": s[3],
                   "property": s[9], "relation": s[6], "required": s[8]} for s in SLOTS]})
    wcsv(os.path.join(S, "slots.catalog.csv"), ["n", "slot_id", "module", "prompt", "input_kind", "required_entities", "sufficient_relations", "default_pcvc", "required", "complete_when"],
         [[s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7], "true" if s[8] else "false", s[9]] for s in SLOTS])
    probes = [{"absenceCode": p["absence"], "id": p["id"], "memoryClass": p["memoryClass"], "memoryShare": p["memoryShare"], "origin": p["origin"],
               "property": p["property"], "savedNeeds": SAVED_NEEDS[p["origin"]], "slot_id": p["slot"], "text": p["text"], "valueType": p["valueType"]} for p in P]
    jdump(os.path.join(S, "probes.catalog.json"), {"kind": "tracn.update.probes", "probeCount": len(P),
                                                   "rule": "A helper may return coverage for a public probe or Draft prose. It may not mark a probe Saved or write a number. Owner probes are never searched or generated.",
                                                   "probes": probes})
    routes = []
    for p in P:
        routes.append({"probe_id": p["id"], "slot_id": p["slot"], "origin": p["origin"], "order": p["order"], "claims": p["claims"], "m2_rule": p["m2"],
                       "generated_may_save": False, "pcvc": p["pcvc"],
                       "erd": {"nodes": p["nodes"], "property": p["property"], "valueType": p["valueType"], "relations": p["rels"],
                               "memoryClass": p["memoryClass"], "memoryShare": p["memoryShare"], "absenceCode": p["absence"]}})
    jdump(os.path.join(S, "probe-routing.json"), {
        "spec": "supergrok-tracn.probe-routing.v1", "concept": "bin-concept-update", "order": ORDER,
        "order_meaning": {
            "core-memory": "(a) memory: the last sealed update packet and the sealed VDR deal artifact (pinned feeds ferrow-sealed-update-q2, ferrow-vdr-packet)",
            "m1-certificate": "(b) Mode 1: a claim certificate from bin-concept-update over the owner's pinned exports (ferrow-ledger, ferrow-update-draft)",
            "m2-compute": "(b) Mode 2: a deterministic circuit of opgrok-concept-update-kpi, re-derived every build (update-kpi-derived)",
            "external-source": "(c) an external source through the room helper: pcvc lookup, coverage only, trust Draft",
            "owner-note": "(d) a typed answerable note by the owner or an MCP client acting for them (ferrow-room-notes): the owner locks or marks Absence",
            "m3-generation": "(e) Mode 3 generation, last resort: pcvc generative prose only, never a number, never saved, never on Linux"},
        "feed_rungs": {"ferrow-sealed-update-q2": "core-memory", "ferrow-vdr-packet": "core-memory", "ferrow-ledger": "m1-certificate",
                       "ferrow-update-draft": "m1-certificate", "update-kpi-derived": "m2-compute", "ferrow-room-notes": "owner-note", "(graph_structure)": "m1-certificate"},
        "rules": [
            "owner-origin probes are never searched or generated: memory, certificate, compute, then the owner note",
            "pcvc may draft narrative prose (%s) and return public pointers (%s); it never writes a number or a Saved value" % (", ".join(gen), ", ".join(look)),
            "a resolved probe names the rung that resolved it in out/probe-resolution.json; a probe whose claims are refuted or inconclusive is Needs evidence, not resolved",
            "a CONTRADICTS edge is resolved only by an owner acknowledgement (%s); the packet prints both figures and the delta" % pid["ack"]],
        "mode3_prototype": {"prediction_target_ids": ["n.narrative"], "answers_probes": gen,
                            "pcvc": {"kind": ["generative"], "saved_writes": 0},
                            "note": "The replayed Mode 3 prediction (hand-written fixture, GENERATED) drafts highlights and lowlights. numerals.scan keeps only sentences whose figures quote a cited Saved node; it never becomes a fact."},
        "routes": routes})
    # guide cards
    cards = []
    for s in SLOTS:
        gen = s[7] == "pcvc_generative"
        cards.append({"absence": "Absence is a complete answer where the face allows it. It is not a verified negative.",
                      "helperMay": "draft prose that quotes certified nodes" if gen else ("return a public pointer as Draft" if s[1] in ("slot.10_cash.cash", "slot.20_milestones.milestones", "slot.27_lp.rollup") else "none"),
                      "helperMayNot": "write a number, a Saved value, or edit a sealed figure", "ownerTypes": s[9], "prompt": s[3], "slot": s[1]})
    jdump(os.path.join(S, "guide.catalog.json"), {"kind": "tracn.update.guide", "cards": cards})
    # entities
    ENT = [
        ("company", "issuerId", "issuerId, legalName, workingName", "Class anchor. One per room; carried from the VDR packet (memory)."),
        ("process", "roomId", "roomId, cadence, cutoff, audience, period, fxRate", "The update room. Cut-off is the only clock. Class classification."),
        ("period", "periodId", "periodId, start, end, kind", "Month or quarter. kind is month or quarter. Class classification."),
        ("kpi", "kpiRole + period + source", "kpiRole, period, source, unit, value, lockId, display, definition, absenceCode, certificateId", "kpiRole is mrr, arr, revenue, growth, cash, burn, runway, headcount, customers, or nrr. source is ledger, sealed_q2 or sealed_vdr. lockId names the claim that must certify value. No kpi has an average origin. Class measurement."),
        ("statement", "kpiRole + period + author", "kpiRole, period, unit, statedValue, author", "What the founder's draft says. Draft until a certificate agrees; a mismatch is a CONTRADICTS edge. Class assertion."),
        ("evidence", "sha256", "filename, sha256, origin, asOf, lockId", "Owner export or note file. Pinned by sha256. Class evidence."),
        ("packet", "contentHash", "packetKind, roomId, asOf, contentHash", "A prior sealed packet (VDR deal artifact or update packet). Read-only memory. Class pointer."),
        ("question", "questionId", "questionId, text, askedBy, status, answer, firstAnswered, quote, sourceSha256", "Type A in-room investor question. Answered once and remembered. Class assertion."),
        ("ask", "askType + target", "askType, text, status, target", "askType is intro, hire, or help. Class classification."),
        ("milestone", "milestoneId", "milestoneId, text, date, pointerUri", "A dated event in the period. Class assertion."),
        ("narrative", "period", "period, prose, sentences, cites, scan", "Helper-drafted prose (pcvc). GENERATED, Draft, never a number of its own. Class assertion."),
        ("lp_report", "holderId + period", "holderId, period, fields, reportedValue, benchmark, absenceCodes", "Investor-side roll-up row projected from certified kpis. Class pointer."),
        ("investor", "holderId", "holderId, fundName, investedCapital, ownershipFd, instrument", "The holder of record, carried from the sealed VDR packet as a pointer (holderId); invested capital and ownership stay in that memory and are certified, never re-typed. Class pointer."),
        ("gap", "slot + period", "slot, period, reason, absenceCode", "A Needs-evidence shelf item. Class gap."),
    ]
    wcsv(os.path.join(S, "entities.csv"), ["kind", "collapses_on", "properties", "note"], ENT)
    REL = [
        ("REPORTS", "allowed", "owner note", "Both ends must exist.", "periodId", "company to period"),
        ("GATES", "allowed", "owner note", "Cut-off gates the room.", "cutoff, cadence, audience", "period to process"),
        ("HOLDS", "allowed", "sealed VDR memory", "Carried from the VDR packet; never re-typed.", "investedCapital, ownershipFd, instrument", "investor to company"),
        ("COVERS", "allowed", "sealed packet hash", "A sealed packet covers one period.", "contentHash", "packet to period"),
        ("CONTAINS", "allowed", "sealed packet hash", "A sealed figure as it was sealed.", "slotId", "packet to kpi"),
        ("MEASURED_IN", "allowed", "certificate", "Both ends must exist.", "period, unit", "kpi to period"),
        ("SOURCED_FROM", "allowed", "certificate over a pinned export", "The export is pinned by sha256.", "sha256, row", "kpi to evidence"),
        ("DERIVED_FROM", "allowed", "Mode 2 envelope + certificate", "The circuit is named on the row.", "circuit, envelopeHash", "kpi to kpi"),
        ("ROLLS_FORWARD", "allowed", "Mode 2 envelope + certificate", "Zero residual or the residual prints.", "residual", "kpi to kpi"),
        ("STATES", "allowed", "founder draft", "Draft until a certificate agrees.", "statedValue", "statement to kpi"),
        ("RECONCILES", "allowed", "Mode 2 envelope + certificate", "Reported and ledger figures agree (delta 0).", "reported, ledger, delta, averaged", "kpi or statement to kpi"),
        ("CONTRADICTS", "allowed", "Mode 2 envelope + certificate; owner acknowledgement", "Both figures print with the delta. averaged false. Never silently edited.", "reported, ledger, delta, averaged, acknowledged", "kpi or statement to kpi"),
        ("ANSWERS", "allowed", "owner note", "Answered once; remembered.", "answer, firstAnswered", "question to kpi"),
        ("RAISED_IN", "allowed", "owner note", "Both ends must exist.", "askedBy", "question to process"),
        ("ASKS", "allowed", "owner note", "Typed ask.", "askType", "ask to investor"),
        ("OCCURRED_IN", "allowed", "owner note", "Dated inside the period.", "date", "milestone to period"),
        ("CITES", "allowed", "numerals.scan", "Draft prose cites Saved nodes only.", "sentence", "narrative to kpi"),
        ("ROLLS_UP", "allowed", "certificate", "Certified kpis only.", "field", "kpi to lp_report"),
        ("REPORTS_TO", "allowed", "owner note", "Both ends must exist.", "period", "lp_report to investor"),
        ("BLOCKED_BY", "allowed", "owner note", "A gap blocks a slot until evidence lands.", "reason", "kpi to gap"),
        ("AVERAGE", "forbidden", "none", "Two figures are never blended.", "", ""),
        ("WRITE_PUBLIC", "forbidden", "none", "The room never writes to a public source.", "", ""),
        ("RESTATE_SILENT", "forbidden", "none", "A sealed figure is never edited; a restatement is a CONTRADICTS edge.", "", ""),
        ("ESTIMATE", "forbidden", "none", "No helper-made figure enters the graph.", "", ""),
    ]
    wcsv(os.path.join(S, "relations.catalog.csv"), ["rel", "status", "lock", "note", "properties", "ends"], REL)
    # graph.schema.json: the grammar the S0 circuits and Mode 4 read (kinds, properties, collapse, verbs, ends, bans, record)
    FAM = {"company": "fact", "process": "classification", "period": "classification", "kpi": "measurement", "statement": "assertion",
           "evidence": "evidence", "packet": "pointer", "question": "assertion", "ask": "classification", "milestone": "assertion",
           "narrative": "assertion", "lp_report": "pointer", "investor": "pointer", "gap": "gap"}
    allowed = [r for r in REL if r[1] == "allowed"]
    banned = [r[0] for r in REL if r[1] == "forbidden"]
    ep = {r[0]: {"ends": r[5], "properties": r[4]} for r in allowed}
    ep.update({b: {"ends": "forbidden", "properties": ""} for b in banned})
    jdump(os.path.join(S, "graph.schema.json"), {
        "kind": "tracn.update.graph-schema",
        "note": "The Update room grammar. Same Current Context as the VDR; the packet is a projection of it. Read by bin-concept-update, the S0 Mode 2 circuits and Mode 4 (I5, Q7).",
        "nodeKinds": [e[0] for e in ENT],
        "nodeProperties": {e[0]: {"collapse": e[1], "fam": FAM[e[0]], "note": e[3],
                                  "properties": [x.strip() for x in e[2].split(",")],
                                  "share": "pointer" if e[0] in ("investor", "packet", "lp_report") else "workspace"} for e in ENT},
        "edgeVerbs": [r[0] for r in allowed],
        "edgeProperties": dict(sorted(ep.items())),
        "forbiddenRelations": banned,
        "forbiddenKinds": ["estimate", "forecast"],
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
        "helperRule": "A helper return is Draft. pcvc may draft narrative prose that quotes Saved nodes; it never writes a number, a Saved value, or an edge.",
        "letterRule": "The letter is a subset of the graph. An underlined name must be a node. A stated relation must be an edge. Every figure names the Saved node whose value it is.",
        "contradictionRule": "A mismatch between a reported figure (founder draft, sealed update, sealed VDR packet) and the ledger figure is a CONTRADICTS edge. Both figures print with the delta; averaged is false; the sealed figure is never edited (RESTATE_SILENT is forbidden).",
        "memory": "lineup ids whose share is workspace or pointer. Draft stays out. Profile-only ids (the investor of record) sit in omit or are carried as pointers.",
        "project": "project(graph) walks lineup and fails when a printed id is missing from nodes or edges.",
        "pcvcSavedWrites": 0,
        "generatedSavedWrites": 0,
        "sharedSpellings": ["sha256", "cutoff", "absenceCode", "lockId", "share", "fam", "lineup", "contentHash", "period", "kpiRole"],
    })
    jdump(os.path.join(S, "bans.json"), {
        "note": "Machine-readable bans for Update (A-BANS). m2.ban.scan enforces them; the prose source is PRD.md 'Refuses'.",
        "verbs": banned,
        "kinds": ["estimate", "forecast"],
        "properties": ["average", "blended", "estimate", "projection"],
        "origins": ["model", "pcvc"],
        "tokens": ["approximately", "roughly", "estimated", "guaranteed", "projected"],
        "ownerOnly": [],
        "numberRefs": "numberRefs",
        "textProperties": ["answer", "wordingNorm"],
    })
    ROLES = [
        ("full_owner", "every slot, acknowledgements, locks", "edit a sealed figure; a helper-made number", "all"),
        ("finance_steward", "ledger exports and the source register", "the narrative", "ledger lock, source register"),
        ("kpi_steward", "kpi definitions (burn, ARR)", "kpi values", "definitions"),
        ("investor_relations", "asks, milestones, question answers", "kpi values", "asks and answers"),
        ("briefing_editor", "compile the packet", "an uncertified figure", "compile only; cannot insert a numeral"),
        ("investor", "ask an in-room question", "any figure", "none"),
        ("observer", "read", "any write", "none"),
    ]
    wcsv(os.path.join(S, "roles.catalog.csv"), ["role", "may_write", "may_not", "may_lock"], ROLES)
    print("slots", len(SLOTS), "required", len(req), "probes", len(P))


if __name__ == "__main__":
    main()
