#!/usr/bin/env python3
"""bin-concept-update: write the Update-specific JSON Schemas and the KPI catalog into docs/schemas/.

Stdlib only, deterministic. Schemas are JSON Schema draft 2020-12. The instances they describe are
produced by the binary (packet, LP roll-up, STOP record) or by inputs/make_inputs.py (room intake);
inputs/validate_schemas.py checks every instance against its schema.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
S = os.path.join(HERE, "..", "docs", "schemas")
D = "https://json-schema.org/draft/2020-12/schema"
TRUST = ["Saved", "Draft", "Needs evidence", "Absence"]
UNITS = ["USD", "count", "pct", "months", "text", "date", "status", "sha256"]
ID_NODE = {"type": "string", "pattern": "^n\\.[a-z0-9_.]+$"}
ID_EDGE = {"type": "string", "pattern": "^e\\.[a-z0-9_.]+$"}
CERT = {"type": "string", "pattern": "^cert-[0-9a-f]{16}$"}
SHA = {"type": "string", "pattern": "^sha256:[0-9a-f]{64}$"}
DEC = {"type": "string", "pattern": "^-?[0-9]+(\\.[0-9]+)?$", "description": "exact decimal as a string (integer cents or tenths upstream; never a float)"}
PERIOD = {"type": "string", "pattern": "^[0-9]{4}-(Q[1-4]|[0-9]{2})$"}
DATE = {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"}


def obj(props, req=None, extra=False, **kw):
    o = {"type": "object", "properties": props, "required": sorted(req if req is not None else props.keys()),
         "additionalProperties": extra}
    o.update(kw)
    return o


def nullable(s):
    return {"anyOf": [s, {"type": "null"}]}


def dump(name, o):
    with open(os.path.join(S, name), "w") as f:
        f.write(json.dumps(o, indent=2, sort_keys=False) + "\n")


CERT_REF = obj({"id": CERT, "verdict": {"enum": ["certified", "refuted", "inconclusive"]}, "claim": {"type": "string"}}, ["id", "verdict"])

KPI_ROW = obj({
    "node": ID_NODE, "kpiRole": {"type": "string"}, "label": {"type": "string"}, "period": PERIOD,
    "unit": nullable({"enum": UNITS}), "value": nullable(DEC), "display": nullable({"type": "string"}),
    "trustState": {"enum": TRUST}, "why": {"type": "string"}, "absenceCode": nullable({"type": "string"}),
    "certificates": {"type": "array", "items": CERT_REF},
    "derivedFrom": {"type": "array", "items": {"type": "string"}},
    "source": nullable(obj({"feed": {"type": "string"}, "row": {"type": "string"}}, ["feed"], True)),
}, ["node", "kpiRole", "label", "period", "unit", "value", "display", "trustState", "certificates"], True,
    description="A KPI node as printed. value and display are null unless trustState is Saved; a Draft, Needs-evidence or Absence KPI prints as its state.",
    allOf=[{"if": {"properties": {"trustState": {"not": {"const": "Saved"}}}}, "then": {"properties": {"value": {"type": "null"}, "display": {"type": "null"}}}}])

SIDE = obj({"node": ID_NODE, "value": DEC, "display": {"type": "string"}, "unit": {"enum": UNITS}, "origin": {"type": "string"},
            "trustState": {"enum": TRUST}}, ["node", "value", "display", "unit", "origin"], True)
CONFLICT = obj({
    "edge": ID_EDGE, "verb": {"const": "CONTRADICTS"},
    "kind": {"enum": ["stated_vs_computed", "restatement_vs_last_sealed_update", "update_vs_vdr_packet"]},
    "kpiRole": {"type": "string"}, "period": PERIOD, "reported": SIDE, "ledger": SIDE, "delta": DEC, "deltaDisplay": {"type": "string"},
    "averaged": {"const": False}, "acknowledged": {"type": "boolean"}, "resolution": {"type": "string"},
    "circuitRow": {"type": "string"}, "certificates": {"type": "array", "items": CERT_REF, "minItems": 1},
}, ["edge", "verb", "kind", "kpiRole", "period", "reported", "ledger", "delta", "averaged", "acknowledged", "certificates"], True,
    description="A kept contradiction. Both figures print with the signed delta. averaged is always false; the sealed figure is never edited.")

QUESTION = obj({
    "id": {"type": "string", "pattern": "^q\\.[a-z0-9_]+$"}, "node": ID_NODE, "text": {"type": "string", "minLength": 1},
    "askedBy": {"type": "string"}, "status": {"enum": ["open", "answered"]}, "answer": nullable({"type": "string"}),
    "firstAnswered": nullable(PERIOD), "remembered": {"type": "boolean"}, "cites": {"type": "array", "items": ID_NODE},
    "citesResolve": {"type": "boolean"}, "trustState": {"enum": TRUST},
}, ["id", "node", "text", "status", "trustState"], True,
    title="Investor question (Type A, in-room)",
    description="Asked inside the room about a node already on the canvas. Answered once by the owner (or an MCP client acting for them) and remembered: the next packet carries the answer instead of asking again. A figure in an answer must cite a Saved node.",
    allOf=[{"if": {"properties": {"status": {"const": "answered"}}}, "then": {"required": ["answer", "firstAnswered"], "properties": {"answer": {"type": "string", "minLength": 1}}}}])

ASK = obj({
    "id": {"type": "string", "pattern": "^ask\\.[a-z0-9_]+$"}, "node": ID_NODE, "type": {"enum": ["intro", "hire", "help"]},
    "text": {"type": "string", "minLength": 1}, "status": {"enum": ["open", "in_progress", "fulfilled", "withdrawn", "carried"]},
    "openedIn": nullable(PERIOD), "carriedFrom": nullable(PERIOD), "closedIn": nullable(PERIOD), "outcome": nullable({"type": "string"}),
    "trustState": {"enum": TRUST}, "target": {"type": "string"},
}, ["id", "node", "type", "text", "status", "trustState"], True, title="Ask (typed node with a lifecycle)",
    description="What the founder asks of investors. Typed (intro, hire, help) so a fund can route it; never a figure. Lifecycle: open -> in_progress -> fulfilled | withdrawn; an ask still open at the next period is carried (carriedFrom = the last sealed period).",
    allOf=[{"if": {"properties": {"status": {"const": "carried"}}}, "then": {"required": ["carriedFrom"], "properties": {"carriedFrom": PERIOD}}},
           {"if": {"properties": {"status": {"enum": ["fulfilled", "withdrawn"]}}}, "then": {"required": ["closedIn"], "properties": {"closedIn": PERIOD}}},
           {"if": {"properties": {"status": {"enum": ["open", "in_progress", "carried"]}}}, "then": {"properties": {"closedIn": {"type": "null"}}}}])

NARR_SENT = obj({"section": {"enum": ["highlights", "lowlights"]}, "text": {"type": "string"}, "cites": {"type": "array", "items": ID_NODE},
                 "numerals": {"type": "array", "items": {"type": "string"}}}, ["section", "text", "cites", "numerals"], True)
NARRATIVE = obj({
    "status": {"const": "Draft"}, "provenance": {"const": "generated"}, "label": {"type": "string"},
    "prediction": {"type": "string", "pattern": "^pred-[0-9a-f]{16}$"}, "model": {"type": "string"}, "replay": {"type": "boolean"},
    "scanEnvelope": SHA, "sentences": {"type": "array", "items": NARR_SENT},
    "rejected": {"type": "array", "items": obj({"section": {"type": "string"}, "text": {"type": "string"}, "reason": {"type": "string"}})},
}, ["status", "provenance", "prediction", "sentences", "rejected", "scanEnvelope"], True, title="Narrative draft (pcvc generative, Mode 3 contract)",
    description="Helper prose. Always Draft and generated. numerals.scan keeps a sentence only if every figure in it equals the display of a cited Saved node; the rest are listed in rejected and never printed as prose.")

SLOT = obj({"id": {"type": "string", "pattern": "^slot\\.[0-9]{2}_[a-z_]+\\.[a-z_]+$"}, "n": {"type": "integer"}, "name": {"type": "string"},
            "required": {"type": "boolean"}, "resolved": {"type": "boolean"}, "trustState": {"enum": TRUST},
            "elements": {"type": "array"}}, ["id", "n", "name", "required", "resolved", "trustState"], True)
READINESS = obj({"gate": {"enum": ["passed", "blocked"]}, "required": {"type": "integer"}, "requiredResolved": {"type": "integer"},
                 "ratio": {"type": "number", "minimum": 0, "maximum": 1}, "blockers": {"type": "array", "items": {"type": "string"}},
                 "downgraded": {"type": "array", "items": {"type": "string"}}, "unverifiableChecks": {"type": "array", "items": {"type": "string"}}},
                ["gate", "required", "requiredResolved", "blockers"], True)


def main():
    dump("update-packet.schema.json", {
        "$schema": D, "$id": "tracn.update.packet.v1", "title": "Sealed update packet (JSON member)",
        "description": "The founder-side artifact: a deterministic projection of Current Context for one period. Same Current Context + same packet-schema hash -> same bytes (JSON, CSV, PDF). Only Saved values print as figures.",
        **obj({
            "kind": {"const": "tracn.update-packet"}, "specVersion": {"const": 1}, "appId": {"const": "tracn.update"},
            "status": {"const": "sealed"}, "synthetic": {"type": "string"}, "scenario": {"type": "string"},
            "roomId": {"type": "string"}, "period": obj({"id": PERIOD, "start": DATE, "end": DATE, "token": {"type": "string", "pattern": "^(q[1-4]|m(0[1-9]|1[0-2]))$"}, "prior": PERIOD}),
            "version": {"type": "integer", "minimum": 1},
            "supersedes": nullable(obj({"contentHash": SHA, "period": PERIOD, "version": {"type": "integer", "minimum": 1}, "reason": {"type": "string", "minLength": 1},
                                        "verified": {"const": True}})),
            "restatements": {"type": "array", "items": obj({"kpiRole": {"type": "string"}, "unit": {"enum": UNITS}, "was": DEC, "now": DEC, "delta": DEC,
                                                              "wasDisplay": {"type": "string"}, "nowDisplay": {"type": "string"}, "deltaDisplay": {"type": "string"},
                                                              "acknowledged": {"const": True}, "averaged": {"const": False}})},
            "history": {"type": "array", "items": obj({"relation": {"enum": ["previous_period", "superseded_by_this"]}, "period": PERIOD,
                                                         "version": {"type": "integer", "minimum": 1}, "contentHash": SHA})},
            "series": obj({"months": {"type": "array", "items": {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}$"}},
                           "cash": {"type": "array", "items": obj({"month": {"type": "string"}, "value": DEC, "display": {"type": "string"}})},
                           "mrr": {"type": "array", "items": obj({"month": {"type": "string"}, "value": DEC, "display": {"type": "string"}})},
                           "endMatchesCertified": obj({"cash": {"const": True}, "mrr": {"const": True}}),
                           "source": obj({"feed": {"const": "ferrow-ledger"}, "sha256": SHA})}),
            "holders": {"type": "array", "items": obj({"holderId": {"type": "string"}, "name": {"type": "string"}, "kind": {"enum": ["fund", "angel"]},
                                                         "node": ID_NODE, "trustState": {"enum": TRUST}, "fields": {"type": "object"}})},
            "cadence": {"enum": ["monthly", "quarterly"]}, "cutoff": DATE, "audience": {"type": "string"},
            "company": obj({"node": ID_NODE, "issuerId": {"type": "string"}, "legalName": {"type": "string"}, "trustState": {"enum": TRUST}}, ["node", "issuerId", "trustState"], True),
            "definitions": obj({"burn": {"type": "string"}, "arr": {"type": "string"}, "runway": {"type": "string"}, "currency": {"type": "string"}}, ["burn", "arr", "runway", "currency"], True),
            "kpis": {"type": "array", "items": KPI_ROW, "minItems": 1}, "comparatives": {"type": "array", "items": KPI_ROW},
            "conflicts": {"type": "array", "items": CONFLICT},
            "gaps": {"type": "array", "items": obj({"id": {"type": "string", "pattern": "^[ne]\\.[a-z0-9_.]+$"}, "name": nullable({"type": "string"}), "trustState": {"enum": ["Needs evidence", "Absence"]},
                                                     "reason": {"type": "string"}, "absenceCode": nullable({"type": "string"})}, ["id", "trustState", "reason"], True)},
            "milestones": {"type": "array", "items": obj({"id": {"type": "string"}, "node": ID_NODE, "date": DATE, "text": {"type": "string"}, "trustState": {"enum": TRUST}}, ["id", "node", "date", "text", "trustState"], True)},
            "asks": {"type": "array", "items": ASK}, "questions": {"type": "array", "items": QUESTION}, "narrative": NARRATIVE,
            "slots": {"type": "array", "items": SLOT}, "readiness": READINESS,
            "sourceRegister": {"type": "array", "items": obj({"id": {"type": "string"}, "uri": {"type": "string"}, "sha256": SHA, "origin": {"enum": ["owner", "memory", "tracn-mode2"]}}, ["id", "sha256", "origin"], True)},
            "currentContext": obj({"erdSha256": SHA, "feedsManifestSha256": SHA, "intakeDigest": SHA, "ledgerSha256": SHA, "packetSchemaSha256": SHA,
                                   "mode2Envelopes": {"type": "array"}}, ["erdSha256", "intakeDigest", "packetSchemaSha256"], True),
            "pcvcSavedWrites": {"const": 0}, "trustRule": {"type": "string"}, "contentHash": SHA,
        }, ["kind", "specVersion", "appId", "status", "roomId", "period", "cadence", "cutoff", "audience", "company", "definitions", "kpis",
            "conflicts", "gaps", "asks", "questions", "narrative", "slots", "readiness", "sourceRegister", "currentContext", "pcvcSavedWrites", "contentHash",
            "version", "supersedes", "restatements", "history", "series", "holders"], True),
        "allOf": [{"properties": {"readiness": {"properties": {"gate": {"const": "passed"}, "blockers": {"maxItems": 0},
                                                              "crossCheck": {"required": ["checked", "matched", "mismatches"], "properties": {"mismatches": {"maxItems": 0}}}},
                                               "required": ["crossCheck"]}}},
                  {"if": {"properties": {"version": {"minimum": 2}}}, "then": {"properties": {"supersedes": {"type": "object"}}}},
                  {"properties": {"conflicts": {"items": {"properties": {"acknowledged": {"const": True}}}}}}],
    })
    dump("update-stop.schema.json", {
        "$schema": D, "$id": "tracn.update.stop.v1", "title": "Stop record (no packet sealed)",
        "description": "Written instead of a packet when the gate blocks: a required slot is not Saved or Absence, or a contradiction is unacknowledged. Nothing is averaged or guessed to pass.",
        **obj({"kind": {"const": "tracn.update-stop"}, "status": {"const": "stopped"}, "period": PERIOD, "rule": {"type": "string"},
               "readiness": {**READINESS, "properties": {**READINESS["properties"], "gate": {"const": "blocked"}, "blockers": {"type": "array", "items": {"type": "string"}, "minItems": 1}}},
               "contentHash": SHA}, ["kind", "status", "period", "readiness", "contentHash"], True)})
    dump("lp-rollup.schema.json", {
        "$schema": D, "$id": "tracn.update.lp-rollup.v1", "title": "LP portfolio roll-up row (investor side)",
        "description": "The same certified nodes projected for the holder of record (an ILPA-style portfolio-company row). Holding fields come from the sealed VDR packet (memory); KPI fields from Saved KPI nodes; the GP mark and the plan assessment are owner Absence unless the GP types them. The app never derives fair value.",
        **obj({"kind": {"const": "tracn.lp-rollup"}, "specVersion": {"const": 1}, "holderId": {"type": "string"}, "fund": {"type": "string"},
               "company": {"type": "object"}, "reportingPeriod": PERIOD, "asOf": DATE, "currency": {"type": "string"},
               "packet": {"type": "object"}, "rule": {"type": "string"}, "shape": {"type": "string"}, "synthetic": {"type": "string"},
               "fields": {"type": "array", "minItems": 1, "items": obj({
                   "field": {"type": "string"}, "ilpaAnalog": {"type": "string"}, "visibleAnalog": {"type": "string"},
                   "node": ID_NODE, "certificate": CERT, "origin": {"type": "string"},
                   "trustState": {"enum": TRUST}, "unit": {"enum": UNITS}, "value": nullable({"type": "string"}),
                   "display": nullable({"type": "string"}), "absenceCode": nullable({"type": "string"})},
                   ["field", "ilpaAnalog", "trustState", "value"], True,
                   allOf=[{"if": {"properties": {"trustState": {"const": "Saved"}}}, "then": {"required": ["node", "certificate"]}},
                          {"if": {"properties": {"trustState": {"const": "Absence"}}}, "then": {"required": ["absenceCode"], "properties": {"value": {"type": "null"}}}}])},
               "contradictionsKept": {"type": "integer", "minimum": 0}},
              ["kind", "holderId", "fund", "reportingPeriod", "asOf", "fields", "packet"], True)})
    dump("investor-question.schema.json", {"$schema": D, "$id": "tracn.update.question.v1", **QUESTION})
    dump("ask.schema.json", {"$schema": D, "$id": "tracn.update.ask.v1", **ASK})
    dump("narrative-draft.schema.json", {"$schema": D, "$id": "tracn.update.narrative-draft.v1", **NARRATIVE})
    dump("update-intake.schema.json", {
        "$schema": D, "$id": "tracn.update.room-intake.v1", "title": "Update room intake (founder side)",
        "description": "What the owner gives the room for one period, as the API would receive it: the binding, the pinned exports, the draft figures (checked, never trusted), the answers, asks, acknowledgements and typed absences. The binary turns it into Mode 1 claims (inputs/intake.json) and Mode 2 inputs.",
        **obj({
            "kind": {"const": "tracn.update-room-intake"}, "synthetic": {"type": "string"},
            "room": obj({"roomId": {"type": "string"}, "issuerId": {"type": "string"}, "period": PERIOD, "cadence": {"enum": ["monthly", "quarterly"]},
                         "cutoff": DATE, "audience": {"type": "string"}, "currency": {"const": "USD"}}),
            "definitions": obj({"burn": {"enum": ["operating_net_burn", "net_burn_incl_financing"]}, "arr": {"enum": ["12x_live_mrr", "contracted"]}}),
            "exports": {"type": "array", "minItems": 1, "items": obj({"feed": {"type": "string"}, "uri": {"type": "string"}, "sha256": SHA,
                                                                       "origin": {"enum": ["owner", "memory"]}, "asOf": DATE})},
            "memory": obj({"lastSealedUpdate": nullable(SHA), "vdrPacket": nullable(SHA)}),
            "draft": {"type": "array", "items": obj({"kpiRole": {"type": "string"}, "unit": {"enum": UNITS}, "statedValue": DEC})},
            "answers": {"type": "array", "items": obj({"questionId": {"type": "string"}, "answer": {"type": "string"}})},
            "asks": {"type": "array", "items": obj({"id": {"type": "string"}, "type": {"enum": ["intro", "hire", "help"]}, "text": {"type": "string"},
                                                    "status": {"enum": ["open", "in_progress", "fulfilled", "withdrawn", "carried"]}, "carriedFrom": PERIOD}, ["id", "type", "text", "status"])},
            "supersedes": obj({"contentHash": SHA, "reason": {"type": "string", "minLength": 1}, "acknowledgedRestatements": {"type": "array", "items": {"type": "string"}}}),
            "acknowledgements": {"type": "array", "items": ID_EDGE},
            "absences": {"type": "array", "items": obj({"slot": {"type": "string"}, "absenceCode": {"type": "string"}, "reason": {"type": "string"}}, ["slot", "absenceCode"], True)},
        }, ["kind", "room", "definitions", "exports", "memory", "draft", "answers", "asks", "acknowledgements", "absences"], True)})
    dump("update-view.schema.json", {
        "$schema": D, "$id": "tracn.update.view.v1", "title": "Role view of a sealed packet",
        "description": "The sealed packet narrowed by role x section (schemas/visibility.catalog.csv). A view never adds a figure; bin-concept-update proves each view is a subset of its packet before writing it. Share is derived; there is no share toggle.",
        **obj({"kind": {"const": "tracn.update-view"}, "specVersion": {"const": 1}, "synthetic": {"type": "string"},
               "role": {"enum": ["founder", "investor", "lp", "observer"]}, "viewer": nullable({"type": "string"}),
               "packet": obj({"contentHash": SHA, "version": {"type": "integer", "minimum": 1}, "status": {"const": "sealed"}, "period": PERIOD, "roomId": {"type": "string"}}),
               "visibility": obj({"catalog": {"const": "schemas/visibility.catalog.csv"}, "sha256": SHA,
                                  "levels": {"type": "object", "additionalProperties": {"enum": ["full", "own", "pointer", "count", "hidden"]}}}),
               "sections": {"type": "object"}, "hidden": {"type": "array", "items": {"type": "string"}}, "rule": {"type": "string"},
               "lpRollup": {"type": "object"}},
              ["kind", "specVersion", "role", "viewer", "packet", "visibility", "sections", "hidden", "rule"], False,
              allOf=[{"if": {"properties": {"role": {"enum": ["investor", "lp"]}}}, "then": {"properties": {"viewer": {"type": "string"}}}},
                     {"if": {"properties": {"role": {"const": "lp"}}}, "then": {"required": ["lpRollup"]}},
                     {"if": {"properties": {"role": {"not": {"const": "founder"}}}}, "then": {"properties": {"sections": {"properties": {"readiness": {"not": {"required": ["blockers"]}}}}}}}])})
    dump("kpi-catalog.schema.json", {
        "$schema": D, "$id": "tracn.update.kpi-catalog.v1", "title": "Update KPI catalog",
        **obj({"kind": {"const": "tracn.update.kpi-catalog"}, "note": {"type": "string"}, "sources": {"type": "array", "items": {"type": "string"}},
               "kpis": {"type": "array", "minItems": 1, "items": obj({
                   "kpiRole": {"type": "string", "pattern": "^[a-z_]+$"}, "label": {"type": "string"}, "unit": {"enum": UNITS},
                   "slot": {"type": "string"}, "required": {"type": "boolean"}, "definition": {"type": "string"},
                   "formula": {"type": "string"}, "inputs": {"type": "array", "items": {"type": "string"}},
                   "circuit": nullable({"type": "string"}), "constraint": nullable({"type": "string"}), "derivedAttribute": nullable({"type": "string"}),
                   "precision": {"type": "string"}, "checks": {"type": "array", "items": {"enum": ["stated_vs_computed", "period_over_period", "update_vs_vdr_packet", "rollforward"]}},
                   "absenceCodes": {"type": "array", "items": {"type": "string"}},
                   "visibleAnalog": nullable({"type": "string"}), "dealumAnalog": nullable({"type": "string"}), "ilpaAnalog": nullable({"type": "string"}),
                   "lpRollup": {"type": "boolean"}})},
               "typedNodes": {"type": "array", "items": obj({"kind": {"type": "string"}, "schema": {"type": "string"}, "note": {"type": "string"}})}},
              ["kind", "kpis", "typedNodes"], True)})
    K = [
        ("mrr", "MRR at period end", "USD", "slot.06_mrr.mrr", True, "Monthly recurring revenue live on the last day of the period (billing export).",
         "ledger mrr row for the period's last month", ["mrr"], "update.kpi.growth", "C-UK3", "mrr.end", "integer USD", ["stated_vs_computed", "period_over_period"],
         ["needs_evidence"], "MRR", "Revenue (company reporting data)", "company-reported metric", False),
        ("arr", "ARR (12 x live MRR)", "USD", "slot.07_arr.arr", True, "Annualized run-rate: twelve times live MRR. Signed-not-live contracts are excluded (definition 12x_live_mrr).",
         "arr = 12 * mrr.end", ["mrr"], "update.kpi.growth", "C-UK3", "arr.end", "integer USD", ["stated_vs_computed", "period_over_period", "update_vs_vdr_packet"],
         ["needs_evidence"], "ARR", None, "ARR (company-reported metric)", True),
        ("revenue", "Revenue (period)", "USD", "slot.08_revenue.revenue", True, "GL revenue summed over the period's months (recurring + services).",
         "sum(revenue[m]) for m in period", ["revenue"], "update.kpi.growth", "C-UK3", "revenue.total", "integer USD", ["stated_vs_computed"],
         ["needs_evidence"], "Revenue", "Revenue", "quarterly revenue (current metrics)", True),
        ("growth", "MRR growth QoQ", "pct", "slot.09_growth.growth", False, "Change in period-end MRR against the prior period-end MRR.",
         "growth = (mrr_q - mrr_q-1) / mrr_q-1 * 100, half-up to 0.1", ["mrr"], "update.kpi.growth", "C-UK3", "growth.mrr_qoq", "tenths of a percent",
         ["stated_vs_computed", "period_over_period"], ["insufficient_history"], "MRR Growth", None, None, False),
        ("cash", "Bank cash at period end", "USD", "slot.10_cash.cash", True, "Bank statement balance on the period's last day. The statement is the cash of record.",
         "ledger cash.end row for the period's last month", ["cash.end"], "update.kpi.rollforward", "C-UK2", "cash.end", "integer cents", ["stated_vs_computed", "period_over_period", "update_vs_vdr_packet", "rollforward"],
         ["needs_evidence"], "Cash Balance", "Cash", "cash (balance sheet)", True),
        ("burn", "Net burn (trailing three-month mean)", "USD", "slot.11_burn.burn", True, "Operating net burn: disbursements minus collections, financing excluded; mean of the period's three months.",
         "burn = mean(disbursements[m] - collections[m]) over 3 months, half-up to the cent", ["cash.disbursements", "cash.collections"], "update.kpi.burn", "C-UK1", "burn.t3m",
         "integer cents", ["stated_vs_computed", "period_over_period"], ["needs_evidence", "insufficient_history"], "Cash Burn", "Burn rate", "net burn (venture practice)", True),
        ("runway", "Runway (months)", "months", "slot.12_runway.runway", True, "Bank cash divided by T3M operating net burn; floored to 0.1 month. Burn <= 0 is default-alive, not infinite runway.",
         "runway = floor(cash.end / burn.t3m, 0.1); burn <= 0 -> status default_alive", ["cash.end", "burn.t3m"], "update.kpi.runway", "C-UK4", "runway.months",
         "tenths of a month (floor)", ["stated_vs_computed", "period_over_period"], ["needs_evidence", "default_alive"], "Runway", "Runway", "runway (venture practice)", True),
        ("rollforward", "Cash roll-forward residual", "USD", "slot.13_rollforward.rollforward", True, "Opening cash + collections - disbursements + financing must equal closing bank cash, month by month.",
         "residual = cash.end[m] - (cash.end[m-1] + collections - disbursements + financing); ties when 0", ["cash.end", "cash.collections", "cash.disbursements", "cash.financing"],
         "update.kpi.rollforward", "C-UK2", "rollforward.residual", "integer cents", ["rollforward"], ["needs_evidence"], None, None, None, False),
        ("headcount", "Headcount", "count", "slot.14_headcount.headcount", True, "Employees on payroll on the period's last day (HRIS export).",
         "ledger headcount row for the period's last month", ["headcount"], "update.kpi.growth", "C-UK3", "headcount.end", "integer", ["stated_vs_computed", "period_over_period", "update_vs_vdr_packet"],
         ["needs_evidence"], "Headcount", "Employees", "employees", True),
        ("customers", "Paying customers", "count", "slot.15_customers.customers", False, "Paying customers on the period's last day (CRM export).",
         "ledger customers row for the period's last month", ["customers"], "update.kpi.growth", "C-UK3", "customers.end", "integer", ["stated_vs_computed", "period_over_period"],
         ["needs_evidence"], "Customers", "Customers", None, False),
        ("nrr", "Net revenue retention", "pct", "slot.16_nrr.nrr", False, "Cohort revenue retention. Not tracked by the fixture company; a typed Absence (not_tracked), never a guess.",
         "requires cohort revenue (not in the ledger export)", ["cohort revenue"], None, None, None, "tenths of a percent", [], ["not_tracked"], "Net Revenue Retention", None, None, False),
    ]
    keys = ["kpiRole", "label", "unit", "slot", "required", "definition", "formula", "inputs", "circuit", "constraint", "derivedAttribute", "precision",
            "checks", "absenceCodes", "visibleAnalog", "dealumAnalog", "ilpaAnalog", "lpRollup"]
    dump("kpi.catalog.json", {
        "kind": "tracn.update.kpi-catalog",
        "note": "The KPIs an Update packet can print. Each is a node with a trust state; Saved only when every covering certificate is certified. Shape inspired by Visible (metrics + updates), Dealum (company reporting data) and the ILPA Portfolio Company Metrics Template; not a clone. Sources: design/Visible-and-Dealum-to-TRACN.md.",
        "sources": ["design/Visible-and-Dealum-to-TRACN.md#sources"],
        "kpis": [dict(zip(keys, k)) for k in K],
        "typedNodes": [
            {"kind": "milestone", "schema": "graph.schema.json#nodeProperties.milestone", "note": "Dated event in the period (owner note); a public pointer may corroborate it as Draft."},
            {"kind": "ask", "schema": "ask.schema.json", "note": "intro | hire | help; never a figure."},
            {"kind": "question", "schema": "investor-question.schema.json", "note": "Type A in-room question; answered once, remembered."},
            {"kind": "narrative", "schema": "narrative-draft.schema.json", "note": "pcvc prose; Draft; every figure quotes a cited Saved node."},
            {"kind": "lp_report", "schema": "lp-rollup.schema.json", "note": "Investor-side projection of the same certified nodes."}],
    })
    STR = {"type": "string", "minLength": 1}
    dump("guide-catalog.schema.json", {
        "$schema": D, "$id": "tracn.update.guide.v1", "title": "Update guide catalog (one help card per face slot)",
        "description": "Not a question catalog: each card is the help text the room shows beside one slot (what to answer, an example, the rules, the pitfalls, who moves it, when it is done). The questions themselves, with their callback contract, are schemas/questions.catalog.json (supergrok-tracn.question-callback.v1.1); the hidden checks are schemas/probes.catalog.json (supergrok-tracn.question.v1). A card adds no route, no trust state and no write.",
        **obj({"kind": {"const": "tracn.update.guide"},
               "cards": {"type": "array", "minItems": 28, "maxItems": 28, "items": obj({
                   "slot": {"type": "string", "pattern": "^slot\\.[0-9]{2}_[a-z]+\\.[a-z]+$"}, "prompt": STR, "oneLine": STR, "why": STR,
                   "answerShape": STR, "example": STR, "absence": STR, "helperMay": STR, "helperMayNot": STR, "ownerTypes": STR,
                   "whoMoves": STR, "doneWhen": STR, "required": {"type": "boolean"},
                   "rules": {"type": "array", "items": STR}, "pitfalls": {"type": "array", "items": STR}})}})})
    print("schemas written")


if __name__ == "__main__":
    main()
