#!/usr/bin/env python3
"""Desk's question-callback catalog (docs/schemas/questions.catalog.json), its answer schemas
(docs/schemas/answers/*.schema.json), its token fixture (inputs/fixtures/questions.tokens.json) and
its smoke registry (inputs/fixtures/smoke.paths.json).

Deterministic, standard library only. Built from Desk's own face, never typed by hand:
- one question per slot of docs/schemas/slots.catalog.csv (24; 10 required);
- who answers and the source class come from the slot's probe routes in
  docs/schemas/probe-routing.json. Contract axiom 5 makes a question user-visible only when every
  probe of its slot routes to the owner's note alone. Every Desk route starts at core-memory
  (a recalled lock from the profile shelf), so no Desk question is owner-only and none is
  user-visible: the owner's note is the last rung, after memory and the circuits;
- three face slots have no probe in the baseline probes catalog (28 probes):
  slot.04_view.recommendation, slot.04_view.contradiction_with_filing and
  slot.05_absence.subsection_what_would_falsify. They are written by the room's compile step from
  the owner's intake and gated by deterministic rules (numeral law desk.c9, view number desk.c3,
  CONTRADICTS kept), so they are system questions routed to room.compile. A probe per slot would
  be needed before any of them could be a callback question to the owner (PASS-LOG, open gap);
- routes are operations that exist in docs/openapi.yaml (v1 form, /apps/desk/...);
- context_in is what the parent question writes; tokens are computed over the fixture graph
  inputs/erd.graph.json at ccv 1.
Idempotency-Key replay and 428-on-missing-ccv are contract requirements; openapi.yaml declares
both; room-kernel implements neither (IMPLEMENTATION.md Reuse G1, a proposed gap).
"""
import csv, hashlib, json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
C = HERE.parent
S = C / "docs/schemas"
APP = "desk"
CCV = 1
# smoke paths: the build itself plus the three refusal fixtures the intake claims run
SMOKE = {
    "happy": "bin-concept-desk build over inputs/intake.json; verify-pack passes, tamper fails closed",
    "after-cutoff": "inputs/fixtures/after-cutoff.graph.json; desk.c11 refuses a filing dated after the cutoff",
    "average-edge": "inputs/fixtures/average-edge.graph.json; desk.c10 refuses an AVERAGE edge",
    "bare-numeral": "inputs/fixtures/bare-numeral.graph.json; desk.c9 refuses a numeral no locked measure backs",
}
UNROUTED = {
    # slot -> (nodes, properties, absence code): written by room.compile from the owner's intake
    "slot.04_view.recommendation": (["n.claim"], ["n.claim.claimRole", "n.claim.numberRefs", "n.claim.wordingNorm"], "waits"),
    "slot.04_view.contradiction_with_filing": (["n.claim", "n.evidence"], [], "none"),
    "slot.05_absence.subsection_what_would_falsify": (["n.claim"], ["n.claim.claimRole", "n.claim.wordingNorm"], "waits"),
}
UNROUTED_WHY = {
    "slot.04_view.recommendation": "the owner's view arrives in the intake; compile keeps it only if every numeral is a locked measure (desk.c9) and the cited figure is certified (desk.c3)",
    "slot.04_view.contradiction_with_filing": "compile keeps a CONTRADICTS edge (kept true, both ends remain) when the view's figure differs from the locked filing figure (desk.c1 vs desk.c3)",
    "slot.05_absence.subsection_what_would_falsify": "the owner's falsifier arrives in the intake; compile keeps it as a claim with claimRole falsifier",
}


def canon(x):
    return json.dumps(x, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha(s):
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def qid(slot):
    return f"{APP}.q." + slot[len("slot."):].replace(".", "_")


ROOT = "slot.01_issuer.issuer"
TREE = {
    "slot.01_issuer.issuer": [("slot.01_issuer.as_of", "the issuer is bound, so the note's as-of can be set"),
                              ("slot.00_root.cut_off", "a note on the issuer needs the cutoff its figures describe"),
                              ("slot.00_root.audience", "a note on the issuer has readers of record"),
                              ("slot.02_question.question_the_note_answers", "the issuer is bound, so the note's question can be stated"),
                              ("slot.00_root.source_register", "the issuer's figures need pinned sources")],
    "slot.00_root.cut_off": [("slot.00_root.open_item", "items still open at the cutoff are recorded")],
    "slot.02_question.question_the_note_answers": [("slot.04_view.recommendation", "the question is set, so a view can answer it"),
                                                   ("slot.05_absence.what_was_not_seen", "the question frames what the analyst did not see")],
    "slot.00_root.source_register": [("slot.03_measures.metric", "a pinned source can lock the metric"),
                                     ("slot.03_measures.public_filing_via_pcvc", "the issuer has a CIK for the EDGAR lookup"),
                                     ("slot.03_measures.model_lock", "the owner's model file may be pinned"),
                                     ("slot.03_measures.subsection_blotter_line", "a blotter export may be pinned"),
                                     ("slot.03_measures.subsection_consensus_source", "a consensus source may be named")],
    "slot.03_measures.metric": [("slot.03_measures.period_of_metric", "a locked metric needs its period"),
                                ("slot.03_measures.subsection_revenue_definition", "a revenue metric needs its definition label"),
                                ("slot.03_measures.base_vs_downside", "the locked metric anchors the base and downside cases")],
    "slot.03_measures.model_lock": [("slot.03_measures.price_target", "a price target exists only when a model file is locked (priceRule)")],
    "slot.03_measures.subsection_blotter_line": [("slot.03_measures.position_size", "a position size comes from the blotter line")],
    "slot.04_view.recommendation": [("slot.04_view.channel_check", "the view may rest on a channel check"),
                                    ("slot.04_view.catalyst", "the view may name a dated catalyst"),
                                    ("slot.04_view.kill_criterion", "the view needs the condition that kills it"),
                                    ("slot.05_absence.subsection_what_would_falsify", "the view needs what would falsify it")],
    "slot.03_measures.public_filing_via_pcvc": [("slot.04_view.contradiction_with_filing", "the filing extract may differ from the view's figure")],
}
# context overrides: the children of the source register read the pinned sources themselves. The
# baseline routing puts p.25 sourceRegister on n.evidence, but the graph and the MAPPING carry it on
# n.process (PASS-LOG: routing/graph mismatch, recorded, baseline routing not edited).
PINNED = [{"node": "n.evidence", "properties": ["filingUri", "sha256"]}, {"node": "n.process", "properties": ["sourceRegister"]}]
CONTEXT = {c: PINNED for c, _ in TREE["slot.00_root.source_register"]}
EXTRA = {"slot.04_view.recommendation": [("slot.04_view.contradiction_with_filing", "the view states a figure the filing may contradict")]}
DELIVERABLE = [(f"/face/{m}", None) for m in ("00_root", "01_issuer", "02_question", "03_measures", "04_view", "05_absence")]
SMOKE_FOR = {"slot.00_root.cut_off": ["after-cutoff"], "slot.03_measures.public_filing_via_pcvc": ["after-cutoff"],
             "slot.03_measures.subsection_consensus_source": ["average-edge"], "slot.04_view.recommendation": ["bare-numeral"]}
ANSWER = {
    "text": {"type": "string", "minLength": 1},
    "date": {"type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$"},
    "file": {"type": "object", "required": ["sha256"], "properties": {"sha256": {"type": "string", "pattern": "^[0-9a-f]{64}$"}, "version": {"type": "string"}}},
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
    assert set(UNROUTED) == {s["slot_id"] for s in slots} - set(by_slot), "unrouted slots changed"

    def writes_of(slot):
        if slot in UNROUTED:
            return UNROUTED[slot][0], UNROUTED[slot][1]
        rs = by_slot[slot]
        props = sorted({f"n.{kind_of[n]}.{r['erd']['property']}" for r in rs for n in r["erd"]["nodes"]})
        nodes = sorted({f"n.{kind_of[n]}" for r in rs for n in r["erd"]["nodes"]})
        return nodes, props

    def context_in(slot):
        if slot not in parent:
            return []
        if slot in CONTEXT:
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
        rungs = [tuple(r["order"]) for r in by_slot.get(sid, [])]
        flat = {x for o in rungs for x in o}
        if sid in UNROUTED:
            sc, who = "deterministic", "system"
        elif "m3-generation" in flat:
            sc, who = "generated", "system"
        elif rungs and all(o == ("owner-note",) for o in rungs):
            sc, who = "first-party-core", "user"
        elif flat & {"m1-certificate", "m2-compute"}:
            sc, who = "deterministic", "system"
        elif "core-memory" in flat:
            sc, who = "existing-memory", "system"
        else:
            sc, who = "external-driver", "connector"
        if sid in UNROUTED:
            route = ("POST", "/apps/desk/rooms/{id}/compile", "room.compile")
        elif sc == "existing-memory":
            # recalled from the profile shelf, else the owner's answerable note (the last rung)
            route = ("POST", "/apps/desk/rooms/{id}/answer", "room.answer_save")
        else:
            route = ("POST", "/apps/desk/rooms/{id}/intake", "room.intake_block")
        nodes, props = writes_of(sid)
        rels = sorted(set(s["sufficient_relations"].split("|")))
        entity = s["required_entities"].split(",")[0].strip()
        entity = {"absence": "gap"}.get(entity, entity)
        assert entity in node_kinds, entity
        absence = UNROUTED[sid][2] if sid in UNROUTED else by_slot[sid][0]["erd"]["absenceCode"]
        if sc == "existing-memory":
            trans = [{"from": "Draft", "to": "Saved", "on": "owner confirmed"},
                     {"from": "Draft", "to": "Needs evidence", "on": "no source"},
                     {"from": "Needs evidence", "to": "Saved", "on": "owner confirmed"},
                     {"from": "Saved", "to": "Saved", "on": "supersedes"}]
        else:
            trans = [{"from": "Draft", "to": "Saved", "on": "evidence certified"},
                     {"from": "Draft", "to": "Needs evidence", "on": "no source"},
                     {"from": "Draft", "to": "Needs evidence", "on": "evidence refuted"},
                     {"from": "Needs evidence", "to": "Saved", "on": "evidence certified"},
                     {"from": "Saved", "to": "Saved", "on": "supersedes"}]
        req = s["required"] == "true"
        blockers = [f"{sid}: required, not Saved and no typed Absence" if req else
                    f"{sid}: optional; typed Absence {absence} is a complete answer"]
        if sid == "slot.03_measures.price_target":
            blockers.append("priceRule: price_target.value stays null (Absence price_unlocked) unless modelId is set")
        if sid == "slot.04_view.recommendation":
            blockers.append("numeral law: a numeral in wordingNorm without a locked measure in numberRefs fails compile (desk.c9)")
        fail = [{"code": "stale_ccv", "status": 409, "retry": "after re-read",
                 "copy": "The room moved on since you read it. Re-read the room, then answer again."},
                {"code": "token_replayed", "status": 409, "retry": "never",
                 "copy": "This answer was already sent with a different body. Start a new answer from the current room."},
                {"code": "ccv_missing", "status": 428, "retry": "after user fix",
                 "copy": "The request has no expected context version. Send the version you read, then retry."},
                {"code": "refused", "status": 422, "retry": "after user fix",
                 "copy": f"The answer does not meet the rule for this slot ({s['complete_when'][:80]}). Fix the source or the note, then retry."}]
        ci = context_in(sid)
        q = {
            "id": qid(sid), "parent": qid(parent[sid]) if sid in parent else None,
            "intent": f"{guide[sid]['prompt']}: {guide[sid]['absence']} Unlocks {s['complete_when']}.",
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
            "source_class": sc, "who_answers": who, "user_visible": False,
            "enrichment": {"allowed": True, "precedence": ["owner-lock", "certified", "existing-memory", "external-driver", "generated"]},
            "trust": {"states": ["Draft", "Needs evidence", "Saved"], "absence_code": absence, "transitions": trans, "seal_blockers": blockers},
            "spawns": [{"id": qid(c), "when": w} for c, w in TREE.get(sid, []) + EXTRA.get(sid, [])],
            "failure": fail,
            "tests": {"mode2_fixture": "inputs/fixtures/questions.tokens.json", "smoke": ["happy"] + SMOKE_FOR.get(sid, [])},
        }
        questions.append(q)
        vals = values(ci)
        ctx16 = sha(canon({"context_in": vals, "ccv": CCV}))[:16]
        nonce8 = sha(f"{room}|{q['id']}|{CCV}|1")[:8]
        fixture[q["id"]] = {"context_in_values": vals, "ctx16": ctx16, "nonce8": nonce8, "token": f"{APP}:{q['id']}:{ctx16}:{nonce8}"}
    mods = {}
    for s in slots:
        mods.setdefault(s["slot_id"].split(".")[1], []).append(qid(s["slot_id"]))
    cat = {
        "spec": "supergrok-tracn.question-callback.v1.1", "app": APP, "catalog_version": "1.0.0",
        "$comment": ("Desk Note (TRACN registry app 3) question catalog, generated by inputs/make_questions.py from slots.catalog.csv, "
                     "probe-routing.json and guide.catalog.json; the fixture issuer is SYNTHETIC. No question is user-visible: every "
                     "Desk route starts at core-memory, so no slot is owner-only (axiom 5); three slots have no probe and are written "
                     "by room.compile. Routes are Desk's openapi.yaml operations (v1 form). Idempotency-Key and 428-on-missing-ccv are "
                     "contract requirements; room-kernel does not implement them (IMPLEMENTATION.md Reuse G1, proposed gap)."),
        "root": [qid(ROOT)],
        "deliverable_fields": [{"field": f, "from": mods[f.split("/")[-1]]} for f, _ in DELIVERABLE],
        "questions": questions,
    }
    (S / "questions.catalog.json").write_text(json.dumps(cat, indent=2, ensure_ascii=False) + "\n")
    (S / "answers").mkdir(exist_ok=True)
    for k, body in sorted(ANSWER.items()):
        doc = {"$schema": "https://json-schema.org/draft/2020-12/schema", "$id": f"tracn.desk.answer.{k}",
               "title": f"Desk answer shape: {k} (a value, or a typed Absence; never a default)",
               "oneOf": [{"type": "object", "additionalProperties": False, "required": ["value"], "properties": {"value": body}},
                         {"type": "object", "additionalProperties": False, "required": ["absenceCode"],
                          "properties": {"absenceCode": {"type": "string", "pattern": "^[a-z][a-z0-9_]*$"}}}]}
        (S / "answers" / f"{k}.schema.json").write_text(json.dumps(doc, indent=2) + "\n")
    (HERE / "fixtures").mkdir(exist_ok=True)
    fx = {"kind": "desk.questions.tokens", "synthetic": True, "graph": "inputs/erd.graph.json",
          "graph_sha256": sha((HERE / "erd.graph.json").read_text()), "room_id": room, "ccv": CCV, "attempt": 1, "questions": fixture}
    (HERE / "fixtures/questions.tokens.json").write_text(json.dumps(fx, indent=2, ensure_ascii=False, sort_keys=True) + "\n")
    (HERE / "fixtures/smoke.paths.json").write_text(json.dumps(sorted(SMOKE), indent=2) + "\n")
    (HERE / "fixtures/smoke.paths.md").write_text("# Desk smoke paths (inputs/fixtures/smoke.paths.json)\n\n" +
                                                  "".join(f"- `{k}`: {v}\n" for k, v in sorted(SMOKE.items())))
    print(f"questions: {len(questions)} ({sum(q['user_visible'] for q in questions)} user-visible) -> {S / 'questions.catalog.json'}")


if __name__ == "__main__":
    sys.exit(main())
