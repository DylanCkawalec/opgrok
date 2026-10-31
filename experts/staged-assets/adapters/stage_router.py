#!/usr/bin/env python3
"""Part-graph planner for staged 3D asset production (stdlib only, read-only).

An asset is a dependency graph of parts. Every part carries its own state for
eight ordered stages (S1..S8). Parts that meet at a joint or a seam are linked by
a shared edge (`joins`): their ring counts are a mutual constraint, so connected
parts are retopologised and rigged as one batch instead of one after another.
Each join declares the minimum combined ring count it needs (`min_summed`).
This module validates a graph, orders the parts, lists what may run next, and
reports the asset-level ladder. It never runs a generator, never spends anything
and never writes files.

    python3 stage_router.py validate <graph.json>
    python3 stage_router.py order    <graph.json>
    python3 stage_router.py next     <graph.json>
    python3 stage_router.py status   <graph.json>

Exit 0 = ok, 2 = the graph is invalid (errors printed as JSON).
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

STAGES = ("S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8")
NAMES = {"S1": "pose", "S2": "split", "S3": "retopology", "S4": "cleanup",
         "S5": "uv", "S6": "hair", "S7": "rig", "S8": "materials"}
STATES = ("NOT_RUN", "PASS", "FAIL", "NA")
KINDS = ("body_base", "body_segment", "face", "armor", "cloth", "hair", "prop", "accessory")
BODY_KINDS = ("body_base", "body_segment")
ORIGINS = ("generator", "hand_built", "library", "derived")
ID_RX = re.compile(r"^[a-z0-9][a-z0-9_]{0,63}$")

# One-way dependency rule: a part that has started the key stage (PASS or FAIL)
# needs every part it depends on to be PASS/NA at the value stage.
#   S3 <- S2: the parts it is fitted against exist and are split.
#   S7 <- S7: rigging follows the skeleton owner.
# Deliberately absent: S4, S5, S6 and S8. Cleanup, UV and materials are per part
# and read nothing from a neighbour, and once S3 needs only S2 a row for S4..S6
# could never bind. S8 needing S7 is already implied by each part's own stage
# order. Topology is NOT gated on a neighbour's cleanup: neighbouring topologies
# constrain each other (shared rings), see JOIN rules below.
DEP_REQ = {"S3": "S2", "S7": "S7"}

# Stages that connected (joined) parts pass together. Inside a join group the
# one-way DEP_REQ is waived between the members and replaced by the batch rule:
# a member may be PASS only when every member is PASS and every join reaches its
# required minimum ring count.
BATCH_STAGES = ("S3", "S7")

# Stages that may never be NA for a kind.
_BODY_NEVER_NA = {"S2", "S3", "S4", "S5", "S7", "S8"}
NEVER_NA = {"body_base": _BODY_NEVER_NA, "body_segment": _BODY_NEVER_NA,
            "hair": {"S6"}, "face": {"S3", "S4"}, "armor": {"S4"},
            "cloth": {"S4"}, "prop": {"S4"}, "accessory": {"S4"}}

LADDER = (("S4", "cleanup passed"), ("S5", "uv passed"), ("S6", "rig-ready"),
          ("S7", "animation-ready"), ("S8", "showcase candidate"))


def _ok(st):
    return st in ("PASS", "NA")


def validate(graph: dict) -> list[dict]:
    """Return a list of {code, part?, detail} errors (empty = valid)."""
    errs: list[dict] = []

    def e(code, part=None, detail=""):
        errs.append({"code": code, **({"part": part} if part else {}), "detail": detail})

    if not isinstance(graph, dict) or graph.get("schema") != "asset.part_graph.v1":
        return [{"code": "bad_schema", "detail": "schema must be asset.part_graph.v1"}]
    parts = graph.get("parts")
    if not isinstance(parts, list) or not parts:
        return [{"code": "no_parts", "detail": "parts must be a non-empty list"}]
    byid: dict[str, dict] = {}
    for p in parts:
        pid = p.get("id") if isinstance(p, dict) else None
        if not isinstance(pid, str) or not ID_RX.match(pid):
            e("bad_part_id", str(pid), "id must match ^[a-z0-9][a-z0-9_]{0,63}$")
            continue
        if pid in byid:
            e("duplicate_part_id", pid)
            continue
        byid[pid] = p
    for pid, p in byid.items():
        if p.get("kind") not in KINDS:
            e("bad_kind", pid, f"kind must be one of {', '.join(KINDS)}")
        deps = p.get("depends_on", [])
        if not isinstance(deps, list):
            e("bad_depends_on", pid, "depends_on must be a list of part ids")
            deps = []
        for d in deps:
            if d not in byid:
                e("unknown_dependency", pid, str(d))
            if d == pid:
                e("self_dependency", pid)
        src = p.get("source", {})
        if src and src.get("origin") not in ORIGINS:
            e("bad_origin", pid, f"source.origin must be one of {', '.join(ORIGINS)}")
        stage = p.get("stage")
        if not isinstance(stage, dict) or set(stage) != set(STAGES):
            e("bad_stage_map", pid, "stage must hold exactly S1..S8")
            continue
        for s in STAGES:
            v = stage[s]
            st = v.get("state") if isinstance(v, dict) else v
            if st not in STATES:
                e("bad_stage_state", pid, f"{s}={st!r}")
            elif st == "NA":
                if not (isinstance(v, dict) and v.get("na_reason")):
                    e("na_without_reason", pid, s)
                if s in NEVER_NA.get(p.get("kind"), set()):
                    e("na_not_allowed", pid, f"{s} cannot be NA for kind {p.get('kind')}")
    # the body: one root, either a single body_base or a base split into segments
    body = [pid for pid, p in byid.items() if p.get("kind") in BODY_KINDS]
    nbase = sum(1 for pid in body if byid[pid]["kind"] == "body_base")
    if not body:
        e("body_base_count", None, "a body_base (or a base split into body_segment parts) is required")
    elif nbase > 1:
        e("body_base_count", None, f"at most one body_base is allowed, found {nbase}; split a base into body_segment parts")
    roots = [pid for pid in body
             if not any(byid[d]["kind"] in BODY_KINDS for d in byid[pid].get("depends_on", []) if d in byid)]
    if body and len(roots) != 1:
        e("body_root_count", None, f"exactly one body part with no body dependency (the skeleton owner) is required, found {len(roots)}")
    joins = graph.get("joins", [])
    if not isinstance(joins, list):
        e("bad_join", None, "joins must be a list")
        joins = []
    seen_j = set()
    for j in joins:
        jp = j.get("parts") if isinstance(j, dict) else None
        if not (isinstance(jp, list) and len(jp) == 2 and jp[0] != jp[1] and all(x in byid for x in jp)):
            e("bad_join", None, f"a join needs two distinct existing part ids: {j!r}")
            continue
        key = frozenset(jp)
        if key in seen_j:
            e("bad_join", None, f"duplicate join {sorted(key)}")
        seen_j.add(key)
        mn = j.get("min_summed")
        if not (isinstance(mn, int) and not isinstance(mn, bool) and mn >= 1):
            e("join_min_missing", None, f"join {sorted(key)} must declare min_summed, an integer >= 1 (the required combined ring count); there is no default")
        rg = j.get("rings")
        if rg is not None and not (isinstance(rg, dict) and set(rg) == set(jp)
                                   and all(isinstance(v, int) and not isinstance(v, bool) and v >= 1 for v in rg.values())):
            e("bad_join", None, f"rings must give an integer >= 1 for exactly {sorted(key)}")
    if errs:
        return errs
    # cycles
    if _order(byid) is None:
        e("dependency_cycle", None, "depends_on contains a cycle")
        return errs
    group = _groups(byid, joins)
    # per-part stage order (every status except NOT_RUN and NA) and dependency entry rule
    for pid, p in byid.items():
        sts = [_state(p, s) for s in STAGES]
        for i, s in enumerate(STAGES):
            if sts[i] in ("PASS", "FAIL") and not all(_ok(x) for x in sts[:i]):
                e("order_violation", pid, f"{s} is {sts[i]} but an earlier stage is not PASS/NA")
            if sts[i] in ("PASS", "FAIL") and s in DEP_REQ:
                need = DEP_REQ[s]
                for d in p.get("depends_on", []):
                    if d in group[pid] and s in BATCH_STAGES:
                        continue  # joined parts pass this stage as one batch
                    if not _ok(_state(byid[d], need)):
                        e("dependency_not_ready", pid, f"{s} started but dependency {d} has not passed {need}")
    # batch rule: joined parts pass S3 / S7 together, and every join must reach its minimum ring count
    for s in BATCH_STAGES:
        done = set()
        for pid in byid:
            g = group[pid]
            if len(g) < 2 or g in done:
                continue
            done.add(g)
            sts = {m: _state(byid[m], s) for m in g}
            if "PASS" in sts.values() and not all(_ok(v) for v in sts.values()):
                lag = sorted(m for m, v in sts.items() if not _ok(v))
                e("batch_incomplete", sorted(g)[0], f"{s} PASS inside a joined group needs every member PASS/NA; not yet: {', '.join(lag)}")
    for j in joins:
        a_, b_ = j["parts"]
        if _state(byid[a_], "S3") == "PASS" or _state(byid[b_], "S3") == "PASS":
            rg = j.get("rings")
            if rg is None:
                e("join_rings_missing", a_, f"S3 PASS but the join {a_}-{b_} has no ring counts")
                continue
            need = j["min_summed"]
            summed = rg[a_] + rg[b_] - (1 if j.get("shared_ring") else 0)
            if summed < need:
                e("join_rings_below_minimum", a_, f"join {a_}-{b_}: {summed} rings (shared ring counted once) < required minimum {need}")
    return errs


def _groups(byid, joins):
    """Connected components of the join graph: part id -> frozenset of members."""
    parent = {k: k for k in byid}

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x
    for j in joins:
        a, b = j["parts"]
        parent[find(a)] = find(b)
    comp: dict[str, set] = {}
    for k in byid:
        comp.setdefault(find(k), set()).add(k)
    return {k: frozenset(comp[find(k)]) for k in byid}


def _state(p, s):
    v = p["stage"][s]
    return v.get("state") if isinstance(v, dict) else v


def _order(byid):
    indeg = {k: 0 for k in byid}
    out = {k: [] for k in byid}
    for k, p in byid.items():
        for d in p.get("depends_on", []):
            indeg[k] += 1
            out[d].append(k)
    ready = sorted(k for k, n in indeg.items() if n == 0)
    res = []
    while ready:
        k = ready.pop(0)
        res.append(k)
        for m in sorted(out[k]):
            indeg[m] -= 1
            if indeg[m] == 0:
                ready.append(m)
        ready.sort()
    return res if len(res) == len(byid) else None


def build_order(graph: dict) -> list[str]:
    """Dependencies first (body base before everything that depends on it)."""
    byid = {p["id"]: p for p in graph["parts"]}
    r = _order(byid)
    if r is None:
        raise ValueError("dependency_cycle")
    return r


def next_actions(graph: dict) -> list[dict]:
    """For each part, the first stage that is not PASS/NA, and whether it may start.
    Parts joined by a shared edge are one batch at S3 and S7: the batch is ready only when
    every member is at that stage and every member's outside dependencies are satisfied."""
    byid = {p["id"]: p for p in graph["parts"]}
    group = _groups(byid, graph.get("joins", []))
    cur = {}
    for pid in build_order(graph):
        p = byid[pid]
        cur[pid] = next((s for s in STAGES if not _ok(_state(p, s))), None)
    out = []
    for pid in build_order(graph):
        s = cur[pid]
        if s is None:
            continue
        p = byid[pid]
        batch = s in BATCH_STAGES and len(group[pid]) > 1
        need = DEP_REQ.get(s)
        blocked = []

        def outside(m):
            return [d for d in byid[m].get("depends_on", []) if need and not (batch and d in group[pid])
                    and not _ok(_state(byid[d], need))]
        if batch:
            for m in sorted(group[pid]):
                if cur[m] != s:
                    blocked.append(f"{m}:{cur[m] or 'done'}")
                blocked += [f"{d}:{need}" for d in outside(m)]
        else:
            blocked = [f"{d}:{need}" for d in outside(pid)]
        e = {"part": pid, "stage": s, "name": NAMES[s], "state": _state(p, s),
             "ready": not blocked, "blocked_by": sorted(set(blocked))}
        if batch:
            e["batch"] = sorted(group[pid])
        out.append(e)
    return out


def status(graph: dict) -> dict:
    """Asset-level ladder. A stage is PASS when every part is PASS/NA and at least one is PASS,
    NA when every part is NA, FAIL when any part failed, otherwise NOT_RUN."""
    parts = graph["parts"]
    stages = {}
    for s in STAGES:
        sts = [_state(p, s) for p in parts]
        if all(x == "NA" for x in sts):
            stages[s] = "NA"
        elif all(_ok(x) for x in sts):
            stages[s] = "PASS"
        elif "FAIL" in sts:
            stages[s] = "FAIL"
        else:
            stages[s] = "NOT_RUN"
    verdict = "blockout (concept only)"
    for s, label in LADDER:
        if all(stages[x] in ("PASS", "NA") for x in STAGES[:STAGES.index(s) + 1]):
            verdict = label
        else:
            break
    gen_only = [p["id"] for p in parts
                if p.get("source", {}).get("origin") == "generator" and _state(p, "S4") != "PASS"]
    return {"stages": stages, "verdict": verdict, "generator_blockout_only": gen_only,
            "note": "raw generator output stays a concept blockout until its cleanup stage passes"}


def main(argv=None) -> int:
    a = list(sys.argv[1:] if argv is None else argv)
    if len(a) != 2 or a[0] not in ("validate", "order", "next", "status"):
        print(__doc__)
        return 2
    graph = json.loads(Path(a[1]).read_text(encoding="utf-8"))
    errs = validate(graph)
    if errs:
        print(json.dumps({"ok": False, "errors": errs}, indent=2))
        return 2
    if a[0] == "validate":
        res = {"ok": True, "parts": len(graph["parts"])}
    elif a[0] == "order":
        res = {"ok": True, "order": build_order(graph)}
    elif a[0] == "next":
        res = {"ok": True, "next": next_actions(graph)}
    else:
        res = {"ok": True, **status(graph)}
    print(json.dumps(res, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
