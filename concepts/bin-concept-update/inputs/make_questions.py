#!/usr/bin/env python3
"""Update's question-callback catalog (docs/schemas/questions.catalog.json), its answer schemas
(docs/schemas/answers/*.schema.json) and its token fixture (inputs/fixtures/questions.tokens.json).

Deterministic, standard library only. Built from Update's own face, never typed by hand:
- one question per slot of docs/schemas/slots.catalog.csv (28; 17 required);
- who answers, the source class and user visibility come from the slot's probe routes in
  docs/schemas/probe-routing.json (axiom 5: a question is user-visible only when every probe of
  its slot routes to the owner's note alone);
- routes are operations that exist in docs/openapi.yaml (spec v1 form, /apps/update/...; the
  room-kernel form POST /api/update/rooms/:id/answer, operationId answerSave, applies once RU-1
  lands, IMPLEMENTATION.md);
- context_in is what the parent question writes; tokens are computed over the canonical fixture
  graph inputs/erd.graph.json at ccv 1 (the room's first context version, crate/src/main.rs).
Idempotency-Key replay and 428-on-missing-ccv are contract requirements of schema v1/v1.1. Update's
openapi.yaml declares both; room-kernel does not implement either (IMPLEMENTATION.md Reuse G1, a
proposed gap). Nothing here claims them as reused.
"""
import csv, hashlib, json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
C = HERE.parent
S = C / "docs/schemas"
APP = "update"
CCV = 1
SMOKE = ["happy", "contradiction", "unacked", "gap", "monthly", "restated", "drift", "forged"]


def canon(x):
    return json.dumps(x, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha(s):
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def qid(slot):
    return f"{APP}.q." + slot[len("slot."):].replace(".", "_")


# parent links (the root chain) and why each child opens; every slot appears exactly once as a child
TREE = {
    "slot.01_company.issuer": [("slot.02_period.period", "the issuer is bound, so the next period after the VDR as-of can open"),
                               ("slot.18_vdr.reconcile", "the issuer's sealed VDR deal artifact is recalled by hash")],
    "slot.02_period.period": [("slot.03_cadence.cadence", "the period token fixes monthly or quarterly buckets"),
                              ("slot.04_cutoff.cutoff", "a period needs the clock its figures describe"),
                              ("slot.05_audience.audience", "a period has readers of record"),
                              ("slot.28_sources.register", "the period's exports must be pinned and the ledger locked"),
                              ("slot.17_prior.reconcile", "a prior sealed packet exists for the issuer"),
                              ("slot.20_milestones.milestones", "the period is open for dated events"),
                              ("slot.21_asks.intro", "the period is open for asks"),
                              ("slot.22_asks.hire", "the period is open for asks"),
                              ("slot.23_asks.help", "the period is open for asks")],
    "slot.28_sources.register": [("slot.06_mrr.mrr", "the billing export is pinned by sha256"),
                                 ("slot.08_revenue.revenue", "the GL close is pinned by sha256"),
                                 ("slot.10_cash.cash", "the bank statement is pinned by sha256"),
                                 ("slot.11_burn.burn", "the bank flows are pinned by sha256"),
                                 ("slot.14_headcount.headcount", "the HRIS export is pinned by sha256"),
                                 ("slot.15_customers.customers", "a CRM export may be pinned")],
    "slot.06_mrr.mrr": [("slot.07_arr.arr", "MRR is Saved, so ARR derives from it"),
                        ("slot.09_growth.growth", "MRR is Saved for this period"),
                        ("slot.16_nrr.nrr", "MRR is Saved and a cohort export may exist")],
    "slot.10_cash.cash": [("slot.13_rollforward.rollforward", "current cash is Saved and the prior cash is recalled"),
                          ("slot.12_runway.runway", "cash is Saved and burn may be Saved")],
    "slot.05_audience.audience": [("slot.26_questions.questions", "the audience includes investors of record"),
                                  ("slot.27_lp.rollup", "the audience includes the LP roll-up")],
    "slot.17_prior.reconcile": [("slot.19_conflicts.acknowledged", "a CONTRADICTS edge exists against the last sealed update")],
    "slot.19_conflicts.acknowledged": [("slot.24_narrative.highlights", "every conflict is acknowledged, so prose may cite Saved nodes"),
                                       ("slot.25_narrative.lowlights", "every conflict is acknowledged, so prose may cite Saved nodes")],
}
# extra spawn edges (a second way in, not a parent)
EXTRA = {
    "slot.18_vdr.reconcile": [("slot.19_conflicts.acknowledged", "a CONTRADICTS edge exists against the sealed VDR packet")],
    "slot.12_runway.runway": [("slot.19_conflicts.acknowledged", "the founder's stated runway contradicts the computed runway")],
}
ROOT = "slot.01_company.issuer"
# context overrides: what a question reads when it is not what its parent writes
CONTEXT = {
    "slot.24_narrative.highlights": [{"node": "n.kpi", "properties": ["absenceCode", "lockId", "value"]}],
    "slot.25_narrative.lowlights": [{"node": "n.kpi", "properties": ["absenceCode", "lockId", "value"]}],
}

# deliverable (docs/out/packet/update-packet.json) top-level fields -> the slots that fill them (axiom 1)
DELIVERABLE = [
    ("/company", ["slot.01_company.issuer"]),
    ("/period", ["slot.02_period.period"]),
    ("/cadence", ["slot.03_cadence.cadence"]),
    ("/cutoff", ["slot.04_cutoff.cutoff"]),
    ("/audience", ["slot.05_audience.audience"]),
    ("/kpis", ["slot.06_mrr.mrr", "slot.07_arr.arr", "slot.08_revenue.revenue", "slot.09_growth.growth", "slot.10_cash.cash",
               "slot.11_burn.burn", "slot.12_runway.runway", "slot.13_rollforward.rollforward", "slot.14_headcount.headcount",
               "slot.15_customers.customers", "slot.16_nrr.nrr"]),
    ("/series", ["slot.06_mrr.mrr", "slot.10_cash.cash"]),
    ("/comparatives", ["slot.17_prior.reconcile", "slot.18_vdr.reconcile"]),
    ("/conflicts", ["slot.12_runway.runway", "slot.17_prior.reconcile", "slot.18_vdr.reconcile", "slot.19_conflicts.acknowledged"]),
    ("/restatements", ["slot.17_prior.reconcile"]),
    ("/gaps", ["slot.09_growth.growth", "slot.15_customers.customers", "slot.16_nrr.nrr", "slot.27_lp.rollup"]),
    ("/milestones", ["slot.20_milestones.milestones"]),
    ("/asks", ["slot.21_asks.intro", "slot.22_asks.hire", "slot.23_asks.help"]),
    ("/narrative", ["slot.24_narrative.highlights", "slot.25_narrative.lowlights"]),
    ("/questions", ["slot.26_questions.questions"]),
    ("/holders", ["slot.27_lp.rollup"]),
    ("/sourceRegister", ["slot.28_sources.register"]),
]

SMOKE_FOR = {
    "slot.03_cadence.cadence": ["monthly"], "slot.04_cutoff.cutoff": ["monthly"],
    "slot.06_mrr.mrr": ["drift"], "slot.10_cash.cash": ["drift", "restated"], "slot.12_runway.runway": ["contradiction", "restated"],
    "slot.15_customers.customers": ["gap"], "slot.17_prior.reconcile": ["contradiction", "restated"],
    "slot.18_vdr.reconcile": ["contradiction"], "slot.19_conflicts.acknowledged": ["unacked", "forged"],
    "slot.28_sources.register": ["forged"],
}

# answer shape per input_kind (docs/schemas/answers/<kind>.schema.json)
ANSWER = {
    "text": {"type": "string", "minLength": 1},
    "period": {"type": "string", "pattern": "^[0-9]{4}-(Q[1-4]|0[1-9]|1[0-2])$"},
    "enum": {"type": "string", "pattern": "^[a-z][a-z_]*$"},
    "date": {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"},
    "money": {"type": "string", "pattern": "^-?[0-9]+(\\.[0-9]+)?$", "description": "USD, exact decimal as a string, as the packet prints it (for example 303033.33)"},
    "percent": {"type": "string", "pattern": "^-?[0-9]+(\\.[0-9]+)?$", "description": "percent, exact decimal as a string (for example 15.2)"},
    "months": {"type": "string", "pattern": "^-?[0-9]+(\\.[0-9]+)?$", "description": "months, exact decimal as a string (for example 15.8)"},
    "count": {"type": "integer", "minimum": 0},
    "check": {"type": "object", "required": ["holds"], "properties": {"holds": {"type": "boolean"}, "edges": {"type": "array", "items": {"type": "string"}}}},
    "list": {"type": "array", "items": {"type": "object"}},
    "prose": {"type": "array", "items": {"type": "object", "required": ["text", "cites"], "properties": {"text": {"type": "string"}, "cites": {"type": "array", "items": {"type": "string"}}}}},
    "record": {"type": "object"},
}


def main():
    slots = list(csv.DictReader((S / "slots.catalog.csv").open(encoding="utf-8")))
    routing = json.loads((S / "probe-routing.json").read_text())["routes"]
    guide = {c["slot"]: c for c in json.loads((S / "guide.catalog.json").read_text())["cards"]}
    graph = json.loads((HERE / "erd.graph.json").read_text())
    kind_of = {n["id"]: n["kind"] for n in graph["nodes"]}
    node_kinds = json.loads((S / "graph.schema.json").read_text())["nodeKinds"]
    by_slot = {}
    for r in routing:
        by_slot.setdefault(r["slot_id"], []).append(r)
    parent = {c: p for p, kids in TREE.items() for c, _ in kids}
    assert len(parent) == len(slots) - 1 and ROOT not in parent, "every non-root slot needs exactly one parent"

    def writes_of(slot):
        rs = by_slot[slot]
        props = sorted({f"n.{kind_of[n]}.{r['erd']['property']}" for r in rs for n in r["erd"]["nodes"]})
        nodes = sorted({f"n.{kind_of[n]}" for r in rs for n in r["erd"]["nodes"]})
        return nodes, props

    def context_in(slot):
        if slot not in parent:
            return []
        if slot in CONTEXT:  # prose reads the Saved figures it may cite, not the acknowledgement note
            return CONTEXT[slot]
        _, props = writes_of(parent[slot])
        out = {}
        for p in props:
            _, k, prop = p.split(".")
            out.setdefault(f"n.{k}", set()).add(prop)
        return [{"node": n, "properties": sorted(v)} for n, v in sorted(out.items())]

    def values(ci):
        vals = {}
        for c in ci:
            k = c["node"][2:]
            for prop in c["properties"]:
                vals[f"{c['node']}.{prop}"] = sorted(([n["id"], n.get("p", {}).get(prop)] for n in graph["nodes"]
                                                      if n["kind"] == k and prop in n.get("p", {})), key=lambda x: x[0])
        return vals

    room = graph["roomId"]
    questions, fixture = [], {}
    for s in slots:
        sid = s["slot_id"]
        rungs = [tuple(r["order"]) for r in by_slot[sid]]
        flat = {x for o in rungs for x in o}
        owner_only = all(o == ("owner-note",) for o in rungs)
        if "m3-generation" in flat:
            sc, who = "generated", "system"
        elif owner_only:
            sc, who = "first-party-core", "user"
        elif flat & {"m1-certificate", "m2-compute"}:
            sc, who = "deterministic", "system"
        elif "core-memory" in flat:
            sc, who = "existing-memory", "system"
        else:
            sc, who = "external-driver", "connector"
        if who == "user":
            route = {"slot.19_conflicts.acknowledged": ("POST", "/apps/update/rooms/{id}/conflicts/{edgeId}/acknowledge", "update.acknowledge"),
                     "slot.21_asks.intro": ("PUT", "/apps/update/rooms/{id}/asks/{askId}", "update.ask_update"),
                     "slot.22_asks.hire": ("PUT", "/apps/update/rooms/{id}/asks/{askId}", "update.ask_update"),
                     "slot.23_asks.help": ("PUT", "/apps/update/rooms/{id}/asks/{askId}", "update.ask_update"),
                     }.get(sid, ("POST", "/apps/update/rooms/{id}/answer", "update.answer_save"))
        elif sid == "slot.28_sources.register":
            route = ("POST", "/apps/update/rooms/{id}/exports/{feedId}/lock", "update.export_lock")
        else:
            # the answer of a system question is written by the room intake (certificates over pinned bytes,
            # recalled memory, or the helper's Draft prose); derive, route and helper are pure producers
            route = ("POST", "/apps/update/rooms/{id}/intake", "update.intake_block")
        nodes, props = writes_of(sid)
        rels = sorted(set(s["sufficient_relations"].split("|")))
        entity = s["required_entities"]
        assert entity in node_kinds, entity
        absence = by_slot[sid][0]["erd"]["absenceCode"]
        if sc == "generated":
            trans = [{"from": "Draft", "to": "Needs evidence", "on": "evidence refuted"}]
        elif who == "user":
            trans = [{"from": "Draft", "to": "Saved", "on": "owner confirmed"},
                     {"from": "Draft", "to": "Needs evidence", "on": "no source"},
                     {"from": "Needs evidence", "to": "Saved", "on": "owner lock"},
                     {"from": "Saved", "to": "Saved", "on": "supersedes"}]
        else:
            trans = [{"from": "Draft", "to": "Saved", "on": "evidence certified"},
                     {"from": "Draft", "to": "Needs evidence", "on": "no source"},
                     {"from": "Draft", "to": "Needs evidence", "on": "evidence refuted"},
                     {"from": "Needs evidence", "to": "Saved", "on": "evidence certified"},
                     {"from": "Saved", "to": "Saved", "on": "supersedes"}]
        req = s["required"] == "true"
        blockers = [f"{s['slot_id']}: required, not Saved and no typed Absence" if req else
                    f"{s['slot_id']}: optional; typed Absence {absence} is a complete answer"]
        if sid == "slot.19_conflicts.acknowledged":
            blockers.append("permissions: an acknowledgement not written by full_owner")
        if sc == "generated":
            blockers.append("numerals.scan: a sentence whose figure is not the display of a cited Saved node is dropped")
        fail = [{"code": "stale_ccv", "status": 409, "retry": "after re-read",
                 "copy": "The room moved on since you read it. Re-read the room, then answer again."},
                {"code": "token_replayed", "status": 409, "retry": "never",
                 "copy": "This answer was already sent with a different body. Start a new answer from the current room."},
                {"code": "ccv_missing", "status": 428, "retry": "after user fix",
                 "copy": "The request has no expected context version. Send the version you read, then retry."}]
        if who == "user" and sid in ("slot.19_conflicts.acknowledged",):
            fail.append({"code": "owner_only", "status": 403, "retry": "never",
                         "copy": "Only the full owner can acknowledge a contradiction. Ask the owner to sign in and acknowledge it."})
        else:
            fail.append({"code": "refused", "status": 422, "retry": "after user fix",
                         "copy": f"The answer does not meet the rule for this slot ({s['complete_when'][:80]}). Fix the source or the note, then retry."})
        ci = context_in(sid)
        q = {
            "id": qid(sid), "parent": qid(parent[sid]) if sid in parent else None,
            "intent": f"{guide[sid]['oneLine']} Unlocks {s['complete_when']}.",
            "callback": {"token_format": "<app>:<qid>:<ctx16>:<nonce8>",
                         "ctx16": "first 16 hex of sha256(canonical JSON of {context_in values, ccv})",
                         "nonce8": "first 8 hex of sha256(room_id|qid|ccv|attempt)",
                         "lifetime": "until the context version (ccv) changes or the room seals",
                         "replay": {"same_key_same_body": "200 with the stored result, no second write",
                                    "same_key_other_body": "409 token_replayed", "moved_ccv": "409 stale_ccv"}},
            "context_in": ci,
            "route": {"method": route[0], "path": route[1], "operationId": route[2],
                      "idempotency_key": {"required": True, "pattern": "^[A-Za-z0-9._~-]{8,128}$"},
                      "expected_ccv": {"required": True, "mismatch_status": 409, "missing_status": 428}},
            "response": {"entity": entity, "schema": f"schemas/answers/{s['input_kind']}.schema.json",
                         "writes": {"nodes": nodes, "relations": rels, "properties": props}},
            "source_class": sc, "who_answers": who, "user_visible": who == "user",
            "enrichment": {"allowed": True, "precedence": ["owner-lock", "certified", "existing-memory", "external-driver", "generated"]},
            "trust": {"states": ["Draft", "Needs evidence", "Saved"], "absence_code": absence, "transitions": trans, "seal_blockers": blockers},
            "spawns": [{"id": qid(c), "when": w} for c, w in TREE.get(sid, []) + EXTRA.get(sid, [])],
            "failure": fail,
            "tests": {"mode2_fixture": "inputs/fixtures/questions.tokens.json",
                      "smoke": ["happy"] + SMOKE_FOR.get(sid, [])},
        }
        if who == "user":
            q["user_visible_reason"] = ("Every probe of this slot routes to the owner's note alone "
                                        f"({', '.join(r['probe_id'] for r in by_slot[sid])}); no memory, certificate, circuit or helper can answer it.")
        questions.append(q)
        vals = values(ci)
        ctx16 = sha(canon({"context_in": vals, "ccv": CCV}))[:16]
        nonce8 = sha(f"{room}|{q['id']}|{CCV}|1")[:8]
        fixture[q["id"]] = {"context_in_values": vals, "ctx16": ctx16, "nonce8": nonce8,
                            "token": f"{APP}:{q['id']}:{ctx16}:{nonce8}"}
    cat = {
        "spec": "supergrok-tracn.question-callback.v1.1", "app": APP, "catalog_version": "1.0.0",
        "$comment": ("Update (TRACN app 7) question catalog, generated by inputs/make_questions.py from slots.catalog.csv, "
                     "probe-routing.json and guide.catalog.json; fixture Ferrow Systems Inc. is SYNTHETIC. Routes are Update's "
                     "openapi.yaml operations (v1 form). Idempotency-Key and 428-on-missing-ccv are contract requirements; "
                     "room-kernel does not implement them (IMPLEMENTATION.md Reuse G1, proposed gap)."),
        "root": [qid(ROOT)],
        "deliverable_fields": [{"field": f, "from": [qid(x) for x in fr]} for f, fr in DELIVERABLE],
        "questions": questions,
    }
    (S / "questions.catalog.json").write_text(json.dumps(cat, indent=2, ensure_ascii=False) + "\n")
    (S / "answers").mkdir(exist_ok=True)
    for k, body in sorted(ANSWER.items()):
        doc = {"$schema": "https://json-schema.org/draft/2020-12/schema", "$id": f"tracn.update.answer.{k}",
               "title": f"Update answer shape: {k} (a value, or a typed Absence; never a default)",
               "oneOf": [{"type": "object", "additionalProperties": False, "required": ["value"], "properties": {"value": body}},
                         {"type": "object", "additionalProperties": False, "required": ["absenceCode"],
                          "properties": {"absenceCode": {"type": "string", "pattern": "^[a-z][a-z0-9_]*$"}}}]}
        (S / "answers" / f"{k}.schema.json").write_text(json.dumps(doc, indent=2) + "\n")
    fx = {"kind": "update.questions.tokens", "synthetic": True, "graph": "inputs/erd.graph.json",
          "graph_sha256": sha((HERE / "erd.graph.json").read_text()), "room_id": room, "ccv": CCV, "attempt": 1,
          "questions": fixture}
    (HERE / "fixtures/questions.tokens.json").write_text(json.dumps(fx, indent=2, ensure_ascii=False, sort_keys=True) + "\n")
    print(f"questions: {len(questions)} ({sum(q['user_visible'] for q in questions)} user-visible) -> {S / 'questions.catalog.json'}")


if __name__ == "__main__":
    sys.exit(main())
