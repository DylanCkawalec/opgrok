#!/usr/bin/env python3
"""Cross-record conformance of docs/schemas/questions.catalog.json: the rules the question-callback
schema cannot express (the m2.question.conform circuit named in modes/schemas/question-callback.schema.json
has no implementation in the repo yet; this is Update's stdlib stand-in, run by build.sh).

  A1 every deliverable field names existing questions, and every question fills a field (no orphan)
  A2 every question is reachable from root through parent and spawns links; parents are spawners
  A3 no generated or non-user answer reaches Saved except on 'evidence certified' or owner confirmation
  A4 every token recomputes byte for byte from inputs/fixtures/questions.tokens.json and inputs/erd.graph.json
  A5 user_visible only with a reason and only when every probe of the slot routes to the owner note alone
  R  method + path + operationId exist in docs/openapi.yaml;  E  response.entity is a graph.schema.json nodeKind
  S  response.schema exists; tests.mode2_fixture exists; tests.smoke names are smoke paths
Exit 0 when every check holds. Deterministic output."""
import hashlib, json, re, sys
from pathlib import Path

C = Path(__file__).resolve().parent.parent
D = C / "docs"
SMOKE = {"happy", "contradiction", "unacked", "gap", "monthly", "restated", "drift", "forged"}


def canon(x):
    return json.dumps(x, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def sha(s):
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def openapi_ops():
    ops, path, method = set(), None, None
    for line in (D / "openapi.yaml").read_text().splitlines():
        m = re.match(r'^  "(/[^"]+)":', line)
        if m:
            path = m.group(1); continue
        m = re.match(r"^    (get|post|put|patch|delete):", line)
        if m:
            method = m.group(1).upper(); continue
        m = re.match(r"^      operationId: (\S+)", line)
        if m and path:
            ops.add((method, path, m.group(1)))
    return ops


def conform(cat):
    fx = json.loads((C / "inputs/fixtures/questions.tokens.json").read_text())
    graph = json.loads((C / "inputs/erd.graph.json").read_text())
    kinds = set(json.loads((D / "schemas/graph.schema.json").read_text())["nodeKinds"])
    routing = json.loads((D / "schemas/probe-routing.json").read_text())["routes"]
    ops = openapi_ops()
    Q = {q["id"]: q for q in cat["questions"]}
    err = []
    # A1
    filled = set()
    for f in cat["deliverable_fields"]:
        for x in f["from"]:
            if x not in Q:
                err.append(f"A1 {f['field']}: unknown question {x}")
            filled.add(x)
    err += [f"A1 orphan: {x} fills no deliverable field" for x in Q if x not in filled]
    # A2
    seen, todo = set(), list(cat["root"])
    while todo:
        x = todo.pop()
        if x in seen or x not in Q:
            continue
        seen.add(x)
        todo += [s["id"] for s in Q[x]["spawns"]] + [y for y, q in Q.items() if q["parent"] == x]
    err += [f"A2 unreachable: {x}" for x in Q if x not in seen]
    for x, q in Q.items():
        if q["parent"] and x not in {s["id"] for s in Q[q["parent"]]["spawns"]}:
            err.append(f"A2 {x}: parent {q['parent']} does not spawn it")
        if q["parent"] is None and x not in cat["root"]:
            err.append(f"A2 {x}: no parent and not a root")
    # A3
    for x, q in Q.items():
        for t in q["trust"]["transitions"]:
            if t["to"] == "Saved" and t["from"] != "Saved":
                ok = {"evidence certified", "owner confirmed", "owner lock"} if q["who_answers"] == "user" else {"evidence certified", "owner confirmed"}
                if q["source_class"] == "generated":
                    ok = {"evidence certified", "owner confirmed"}
                if t["on"] not in ok:
                    err.append(f"A3 {x}: {t['from']} -> Saved on '{t['on']}'")
    # A4
    if fx["graph_sha256"] != sha((C / "inputs/erd.graph.json").read_text()):
        err.append("A4 fixture graph_sha256 does not match inputs/erd.graph.json")
    for x, q in Q.items():
        vals = {}
        for c in q["context_in"]:
            k = c["node"][2:]
            for prop in c["properties"]:
                vals[f"{c['node']}.{prop}"] = sorted(([n["id"], n.get("p", {}).get(prop)] for n in graph["nodes"]
                                                      if n["kind"] == k and prop in n.get("p", {})), key=lambda v: v[0])
        ctx16 = sha(canon({"context_in": vals, "ccv": fx["ccv"]}))[:16]
        nonce8 = sha(f"{fx['room_id']}|{x}|{fx['ccv']}|{fx['attempt']}")[:8]
        want = fx["questions"].get(x, {})
        if want.get("token") != f"update:{x}:{ctx16}:{nonce8}" or want.get("context_in_values") != vals:
            err.append(f"A4 {x}: token or context values do not recompute")
        if q["context_in"] and not any(vals.values()):
            err.append(f"A4 {x}: context_in reads nothing in the fixture graph")
    # A5
    by_slot = {}
    for r in routing:
        by_slot.setdefault(r["slot_id"], []).append(tuple(r["order"]))
    for x, q in Q.items():
        slot = "slot." + x.split(".q.", 1)[1].replace("_", ".", 1)
        slot = next((s for s in by_slot if s.replace(".", "_")[5:] == x.split(".q.", 1)[1]), slot)
        owner_only = all(o == ("owner-note",) for o in by_slot.get(slot, [("?",)]))
        if q["user_visible"] and (not q.get("user_visible_reason") or not owner_only):
            err.append(f"A5 {x}: user_visible but the routing has a non-user source")
        if not q["user_visible"] and owner_only:
            err.append(f"A5 {x}: only the owner can answer, yet hidden")
    # R, E, S
    for x, q in Q.items():
        r = q["route"]
        if (r["method"], r["path"], r["operationId"]) not in ops:
            err.append(f"R {x}: {r['method']} {r['path']} {r['operationId']} not in openapi.yaml")
        if q["response"]["entity"] not in kinds:
            err.append(f"E {x}: entity {q['response']['entity']} not a nodeKind")
        if not (D / q["response"]["schema"]).is_file():
            err.append(f"S {x}: {q['response']['schema']} missing")
        if not (C / q["tests"]["mode2_fixture"]).is_file():
            err.append(f"S {x}: fixture missing")
        err += [f"S {x}: smoke '{s}' is not a smoke path" for s in q["tests"]["smoke"] if s not in SMOKE]
    return Q, err


NEG = [  # (name, mutation): each must produce >= 1 failure
    ("A1 orphan question", lambda c: c.__setitem__("deliverable_fields", [f for f in c["deliverable_fields"] if f["field"] != "/questions"])),
    ("A2 parent does not spawn", lambda c: c["questions"][1].__setitem__("spawns", [])),
    ("A3 generated reaches Saved on no source", lambda c: c["questions"][23]["trust"]["transitions"].append({"from": "Draft", "to": "Saved", "on": "no source"})),
    ("A4 context_in edited", lambda c: c["questions"][5]["context_in"][0].__setitem__("properties", ["issuerId"])),
    ("A5 a computed KPI made user-visible", lambda c: c["questions"][5].update(user_visible=True, user_visible_reason="x")),
    ("R unknown operationId", lambda c: c["questions"][0]["route"].__setitem__("operationId", "update.nope")),
    ("E unknown entity", lambda c: c["questions"][0]["response"].__setitem__("entity", "forecast")),
]


def main():
    import copy
    cat = json.loads((D / "schemas/questions.catalog.json").read_text())
    Q, err = conform(cat)
    neg_bad = []
    for name, mut in NEG:
        c = copy.deepcopy(cat)
        mut(c)
        if not conform(c)[1]:
            neg_bad.append(name)
    err += [f"NEG case not caught: {n}" for n in neg_bad]
    vis = sum(q["user_visible"] for q in Q.values())
    for e in err:
        print("FAIL", e)
    print(f"check_questions: {len(Q)} questions, {vis} user-visible, {len(cat['deliverable_fields'])} deliverable fields; "
          f"A1 A2 A3 A4 A5 R E S: {'PASS' if not err else f'{len(err)} failure(s)'}; "
          f"{len(NEG) - len(neg_bad)}/{len(NEG)} negative cases caught")
    return 1 if err else 0


if __name__ == "__main__":
    sys.exit(main())
