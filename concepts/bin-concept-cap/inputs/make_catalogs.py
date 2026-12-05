#!/usr/bin/env python3
"""Cap's face catalogs (deterministic): roles, slots, probes, probe routing, guide cards and the
packet schema, written to docs/schemas/. SYNTHETIC room; no model call anywhere in Cap.

Every probe validates against docs/schemas/question.schema.json; every routed claim exists in
inputs/intake.json; routes use only core-memory, m1-certificate, m2-compute and owner-note (Cap has
no PCVC helper and no Mode 3 step), so pcvc is null on every route.
"""
import csv, io, json
from pathlib import Path

HERE = Path(__file__).resolve().parent
S = HERE.parent / "docs" / "schemas"
CLAIMS = {c["claim_id"] for c in json.loads((HERE / "intake.json").read_text())["claims"]}

ROLES = [
    ("full_owner", "every slot; locks a supersede or an Absence", "a figure no document supports", "all"),
    ("ledger_steward", "ledger rows and their source register", "the FD basis rule", "holding rows, with a source document"),
    ("plan_steward", "pool and grant rows", "a price opinion", "grant rows, with a board consent"),
    ("counsel_reviewer", "notes on contradictions", "any figure", "none"),
    ("reviewer", "read", "any write", "none"),
    ("observer", "read", "any write", "none"),
]

# (slot id, prompt, input kind, entity, relation, required, complete_when)
SLOTS = [
    ("slot.00_root.as_of", "As-of date", "date", "company", "SOURCED_FROM", True, "asOf on company, every Saved figure dated on or before it"),
    ("slot.00_root.cutoff", "Evidence cutoff", "date", "company", "SOURCED_FROM", True, "cutoff on the room; no locked element dated after it"),
    ("slot.01_ledger.holdings", "Ledger holdings", "file", "holding", "SOURCED_FROM", True, "every holding row SOURCED_FROM an owner document with sha256"),
    ("slot.01_ledger.exercise", "Exercise rows", "file", "holding", "SUPERSEDES", True, "a row that disagrees with its signed notice is superseded by the owner, dated"),
    ("slot.02_plan.pool", "Equity plan pool", "file", "pool", "SOURCED_FROM", True, "reserved = outstanding + exercised + available (cap.pool.identity)"),
    ("slot.02_plan.grants", "Grants and approvals", "file", "grant", "APPROVED_BY", True, "every grant APPROVED_BY a board consent, or a typed Absence"),
    ("slot.02_plan.valuation", "409A in effect", "file", "valuation", "PRICED_UNDER", True, "every grant PRICED_UNDER the 409A in effect on its grant date"),
    ("slot.03_instruments.safes_notes", "SAFEs and notes", "file", "instrument", "SOURCED_FROM", True, "purchase amount, cap, discount and status from the instrument documents"),
    ("slot.03_instruments.preferences", "Preference stack", "file", "security_class", "RANKS_ABOVE", True, "each class's preference from the charter, or Needs evidence"),
    ("slot.04_fd.fully_diluted", "Fully diluted count", "measure", "company", "HOLDS", True, "FD = issued + outstanding options + unissued pool; only cap.fd.compute writes it"),
    ("slot.04_fd.statements", "Uploaded cap table", "file", "statement", "CONTRADICTS", False, "any uploaded FD that disagrees is shown as CONTRADICTS, never averaged"),
    ("slot.05_scenario.conversion", "Conversion scenario", "text", "scenario", "MODELED_IN", False, "Draft until the owner locks it; profile-only; nothing converts silently"),
]

# (probe id, slot, text, property, valueType, origin, memoryClass, share, absenceCode, claims, m2 rule, nodes)
PROBES = [
    ("p.01.as_of", "slot.00_root.as_of", "as-of date of the cap table", "asOf", "date", "owner", "anchor", "workspace", "waits", ["cap.c92.cutoff"], "m2.cutoff.scan", ["n.company"]),
    ("p.02.cutoff", "slot.00_root.cutoff", "evidence cutoff", "cutoff", "date", "owner", "anchor", "workspace", "waits", ["cap.c92.cutoff"], "m2.cutoff.scan", ["n.company"]),
    ("p.03.holdings", "slot.01_ledger.holdings", "shares per holding", "shares", "measure", "owner", "measurement", "workspace", "not_in_ledger", ["cap.c03.shares-calder-micro", "cap.c12.shares-founder-a"], "cap.ledger.reconcile", ["n.hd.founder-a.common"]),
    ("p.04.exercise_row", "slot.01_ledger.exercise", "exercised shares on the ledger row", "shares", "measure", "owner", "measurement", "workspace", "notice_missing", ["cap.c76.ledger-row-as-typed", "cap.c77.exercise-notice", "cap.c80.row-equals-notice"], "cap.ledger.reconcile", ["n.hd.emp-2.common", "n.st.ledger-row-emp2"]),
    ("p.05.pool", "slot.02_plan.pool", "pool reserved, outstanding, exercised, available", "available", "measure", "owner", "measurement", "workspace", "plan_missing", ["cap.c40.pool-available", "cap.c43.pool-reserved", "cap.c78.pool-identity"], "cap.pool.identity", ["n.pool"]),
    ("p.06.grant_approval", "slot.02_plan.grants", "board consent for each grant", "approvalId", "id", "owner", "evidence", "workspace", "board_approval_absent", ["cap.c84.g5-consent"], "cap.approval.cover", ["n.g.5", "n.gap.g5-approval"]),
    ("p.07.grant_outstanding", "slot.02_plan.grants", "options outstanding per grant", "outstanding", "measure", "owner", "measurement", "workspace", "waits", ["cap.c44.grant-2", "cap.c47.grant-5"], "cap.pool.identity", ["n.g.2"]),
    ("p.08.fmv", "slot.02_plan.valuation", "409A FMV per common share", "fmvPerCommon", "measure", "owner", "measurement", "workspace", "valuation_missing", ["cap.c48.fmv-409a-1", "cap.c49.fmv-409a-2", "cap.c83.g4-strike"], "cap.valuation.in-effect", ["n.v.409a-1", "n.v.409a-2"]),
    ("p.09.instruments", "slot.03_instruments.safes_notes", "SAFE and note amounts", "purchaseAmount", "measure", "owner", "measurement", "workspace", "instrument_missing", ["cap.c50.safe-juniper", "cap.c52.bridge-safe-cobalt", "cap.c60.note-amount"], "cap.convert.math", ["n.i.bridge-safe-cobalt", "n.i.note-harbor"]),
    ("p.10.preference", "slot.03_instruments.preferences", "liquidation preference per class", "liqPrefMultiple", "measure", "owner", "classification", "workspace", "pref_page_missing", ["cap.c62.pref-seed", "cap.c64.pref-total", "cap.c65.pref-seed1-term"], "cap.pref.stack", ["n.class.seed", "n.gap.seed1-pref"]),
    ("p.11.fully_diluted", "slot.04_fd.fully_diluted", "fully diluted share count", "fdShares", "measure", "owner", "measurement", "workspace", "waits", ["cap.c01.fd", "cap.c02.issued"], "cap.fd.compute", ["n.company"]),
    ("p.12.ownership", "slot.04_fd.fully_diluted", "ownership % per holder", "ownershipFd", "measure", "owner", "measurement", "workspace", "waits", ["cap.c04.fd-calder-micro", "cap.c13.fd-founder-a"], "cap.fd.compute", ["n.h.founder-a"]),
    ("p.13.sheet_fd", "slot.04_fd.statements", "FD on the uploaded cap table", "reported", "measure", "owner", "assertion", "workspace", "no_statement", ["cap.c74.sheet-fd", "cap.c75.sheet-convert-silent", "cap.c81.sheet-fd-equals"], "cap.statement.compare", ["n.st.cap-table-v7"]),
    ("p.14.scenario", "slot.05_scenario.conversion", "conversion scenario lock", "scenarioId", "id", "owner", "assertion", "profile-only", "scenario_unlocked", [], None, ["n.sc.series-a"]),
    ("p.16.ledger_supersede", "slot.01_ledger.exercise", "owner's supersede of a ledger row by its signed notice", "shares", "measure", "owner", "measurement", "workspace", "notice_missing", [], None, ["n.hd.emp-2.common", "n.ev.exercise-notice-g2"]),
    ("p.17.board_consent", "slot.02_plan.grants", "the board consent that approves a grant", "approvalHash", "sha256", "owner", "evidence", "workspace", "board_approval_absent", [], None, ["n.g.5", "n.gap.g5-approval"]),
    ("p.18.contradiction_ack", "slot.04_fd.statements", "owner acknowledges an uploaded figure that disagrees", "acknowledged", "bool", "owner", "assertion", "workspace", "waits", [], None, ["n.st.cap-table-v7", "n.st.ledger-row-emp2"]),
    ("p.15.vdr", "slot.04_fd.statements", "sealed VDR deal artifact holdings", "shares", "measure", "owner", "pointer", "pointer", "no_artifact", ["cap.c71.vdr-larkspur-seed-i", "cap.c72.vdr-cobalt-ridge-ii"], "cap.vdr.reconcile", ["n.pk.vdr"]),
]

# user-visible questions (questions.catalog.json) -> the probe whose route names them; the owner
# alone answers them (m2.question.conform axiom 5: order is exactly ["owner-note"])
QUESTION = {"p.16.ledger_supersede": "cap.q.ledger_lock", "p.17.board_consent": "cap.q.board_approval",
            "p.18.contradiction_ack": "cap.q.contradiction_ack", "p.14.scenario": "cap.q.conversion_scenario"}

SAVED = "A lock on this check, or an explicit Absence. A helper return is not enough."


COUNT = {"type": "integer", "minimum": 0}
DATE = {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"}
SHA = {"type": "string", "pattern": "^(sha256:)?[0-9a-f]{64}$"}
DEC = {"type": "string", "pattern": "^[0-9]+(\\.[0-9]+)?$"}
PTYPE = {"shares": COUNT, "outstanding": COUNT, "available": COUNT, "asOf": DATE, "approvedOn": DATE, "lockedAt": {"type": "string", "format": "date-time"},
         "sha256": SHA, "approvalHash": SHA, "fmvPerCommon": DEC, "valuationCap": DEC, "discount": DEC, "interestRate": DEC, "liqPrefMultiple": DEC,
         "acknowledged": {"type": "boolean"}, "capBasis": {"enum": ["post-money", "pre-money"]}}


def csv_text(rows):
    b = io.StringIO()
    csv.writer(b, lineterminator="\n").writerows(rows)
    return b.getvalue()


def main():
    erd_ids = {n["id"] for n in json.loads((HERE / "erd.graph.json").read_text())["nodes"]}
    (S / "roles.catalog.csv").write_text(csv_text([("role", "may_write", "may_not", "may_lock"), *ROLES]))
    (S / "slots.catalog.csv").write_text(csv_text([("n", "slot_id", "module", "prompt", "input_kind", "required_entities", "sufficient_relations", "default_pcvc", "required", "complete_when")]
                                                  + [(i + 1, s, s.split(".")[1], p, k, e, r, "never", str(req).lower(), cw) for i, (s, p, k, e, r, req, cw) in enumerate(SLOTS)]))
    slot_ids = {s[0] for s in SLOTS}
    probes, routes = [], []
    for (pid, slot, text, prop, vt, origin, mc, share, absence, claims, rule, nodes) in PROBES:
        assert slot in slot_ids, slot
        for c in claims:
            assert c in CLAIMS, f"{pid}: claim {c} not in intake"
        for n in nodes:
            assert n in erd_ids or n == "n.sc.series-a", f"{pid}: node {n} not in the ERD"
        probes.append({"absenceCode": absence, "id": pid, "memoryClass": mc, "memoryShare": share, "origin": origin, "property": prop,
                       "savedNeeds": SAVED, "slot_id": slot, "text": text, "valueType": vt})
        order = ["core-memory"] + (["m1-certificate"] if claims else []) + (["m2-compute"] if rule else []) + ["owner-note"]
        if pid in QUESTION:
            order = ["owner-note"]
        routes.append({"probe_id": pid, "slot_id": slot, "question": QUESTION.get(pid), "origin": origin, "order": order, "claims": claims, "m2_rule": rule,
                       "generated_may_save": False, "pcvc": None,
                       "erd": {"nodes": nodes, "property": prop, "valueType": vt, "relations": [next(s[4] for s in SLOTS if s[0] == slot)],
                               "memoryClass": mc, "memoryShare": share, "absenceCode": absence}})
    (S / "probes.catalog.json").write_text(json.dumps({"kind": "tracn.cap.probes", "probeCount": len(probes),
        "rule": "Every Cap probe is owner-origin: answered from core memory, a Mode 1 certificate, a Mode 2 circuit, or the owner's note. Nothing is searched or generated.",
        "probes": probes}, indent=2, sort_keys=True) + "\n")
    (S / "probe-routing.json").write_text(json.dumps({
        "spec": "supergrok-tracn.probe-routing.v1", "concept": "bin-concept-cap",
        "order": ["core-memory", "m1-certificate", "m2-compute", "owner-note"],
        "order_meaning": {
            "core-memory": "(a) first-party / existing private memory on the profile shelf (the sealed VDR deal artifact is a pointer here)",
            "m1-certificate": "(b) Mode 1: a sealed claim certificate from bin-concept-cap over a pinned owner upload or the derived circuit table",
            "m2-compute": "(b) Mode 2: one of Cap's deterministic circuits (crate/src/circuits)",
            "owner-note": "(d) the owner's answerable note: the owner locks, supersedes (dated) or marks Absence"},
        "cap_rules": ["Cap has no PCVC helper and no Mode 3 step: no route reaches external-source or m3-generation, and pcvc is null everywhere.",
                      "Every probe is owner-origin: cap tables are private; nothing is searched.",
                      "A refuted certificate routes to owner-note (a contradiction to resolve), never to an average."],
        "routes": routes}, indent=2) + "\n")
    cards = [{"absence": "Absence is a complete answer where the face allows it. It is not a verified negative.", "helperMay": "none",
              "helperMayNot": "write a share count, a percentage, a price or a conversion", "ownerTypes": cw, "prompt": p, "slot": s}
             for (s, p, k, e, r, req, cw) in SLOTS]
    (S / "guide.catalog.json").write_text(json.dumps({"kind": "tracn.cap.guide", "cards": cards}, indent=2, sort_keys=True) + "\n")
    face = {"coreQuestion": "Who owns what, fully diluted, as of the cutoff, and which uploaded figures disagree?",
            "note": "SYNTHETIC. A future server hashes this file the way the VDR server hashes its packet. bin-concept-cap binds it into CERTIFICATE.json (packetSchemaHash).",
            "packetSchemaId": "tracn.cap.face", "questionCount": len(probes), "requiredQuestionCount": sum(1 for s in SLOTS if s[5]),
            "room": "Cap table", "sections": ["OWNERSHIP PER HOLDING", "PREFERENCE STACK", "OTHER FACTS", "CONTRADICTIONS", "NEEDS EVIDENCE / ABSENCE", "RECONCILIATION", "OTHER CERTIFIED CHECKS", "FLAGS", "SCENARIO"],
            "slots": [{"completeWhen": cw, "entities": e, "id": s, "module": s.split(".")[1], "n": i + 1, "name": p, "property": cw, "relation": r, "required": req}
                      for i, (s, p, k, e, r, req, cw) in enumerate(SLOTS)]}
    (S / "packet-schema.json").write_text(json.dumps(face, indent=2, sort_keys=True) + "\n")
    # one answer schema per question (response.schema): each written property, or a typed Absence
    cat = json.loads((S / "questions.catalog.json").read_text())
    vis = {q["id"] for q in cat["questions"] if q.get("user_visible")}
    assert vis == set(QUESTION.values()), (vis, QUESTION)
    (S / "answers").mkdir(exist_ok=True)
    for q in cat["questions"]:
        props = {w.split(".")[-1]: PTYPE.get(w.split(".")[-1], {"type": "string", "minLength": 1}) for w in q["response"]["writes"]["properties"]}
        sch = {"$schema": "https://json-schema.org/draft/2020-12/schema", "$id": f"tracn.cap.answer.{q['id']}",
               "title": f"Cap answer for {q['id']} (a value for each written property, or a typed Absence; never a default)",
               "description": f"Writes {', '.join(q['response']['writes']['properties'])} on {q['response']['entity']}. SYNTHETIC room.",
               "oneOf": [{"type": "object", "additionalProperties": False, "required": ["token", "values"],
                          "properties": {"token": {"type": "string", "pattern": "^cap:cap\\.q\\.[a-z0-9_]+:[0-9a-f]{16}:[0-9a-f]{8}$"},
                                         "values": {"type": "object", "additionalProperties": False, "required": sorted(props), "properties": props}}},
                         {"type": "object", "additionalProperties": False, "required": ["token", "absenceCode"],
                          "properties": {"token": {"type": "string"}, "absenceCode": {"type": "string", "pattern": "^[a-z][a-z0-9_]*$"}}}]}
        (S / q["response"]["schema"].removeprefix("schemas/")).write_text(json.dumps(sch, indent=2) + "\n")
    print(f"make_catalogs: {len(ROLES)} roles, {len(SLOTS)} slots, {len(probes)} probes")


if __name__ == "__main__":
    main()
