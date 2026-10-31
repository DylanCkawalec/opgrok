#!/usr/bin/env python3
"""Part-graph planner for staged 3D asset production (stdlib only, read-only).

An asset is a dependency graph of parts. Every part carries its own state for
eight ordered stages (S1..S8). This module validates a graph, orders the parts,
lists what may run next, and reports the asset-level ladder. It never runs a
generator, never spends anything and never writes files.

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
KINDS = ("body_base", "face", "armor", "cloth", "hair", "prop", "accessory")
ORIGINS = ("generator", "hand_built", "library", "derived")
ID_RX = re.compile(r"^[a-z0-9][a-z0-9_]{0,63}$")

# A part may ENTER the key stage only after every part it depends on has
# passed (or marked NA) the value stage. Topology is fitted against frozen
# topology (S4) and rigging follows the skeleton owner (S7).
DEP_REQ = {"S3": "S4", "S4": "S4", "S5": "S4", "S6": "S4", "S7": "S7", "S8": "S7"}

# Stages that may never be NA for a kind.
NEVER_NA = {"body_base": {"S2", "S3", "S4", "S5", "S7", "S8"},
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
    bases = [pid for pid, p in byid.items() if p.get("kind") == "body_base"]
    if len(bases) != 1:
        e("body_base_count", None, f"exactly one body_base is required, found {len(bases)}")
    if errs:
        return errs
    # cycles
    if _order(byid) is None:
        e("dependency_cycle", None, "depends_on contains a cycle")
        return errs
    # per-part stage order and dependency entry rule
    for pid, p in byid.items():
        sts = [_state(p, s) for s in STAGES]
        for i, s in enumerate(STAGES):
            started = sts[i] in ("PASS", "FAIL")
            if sts[i] == "PASS" and not all(_ok(x) for x in sts[:i]):
                e("order_violation", pid, f"{s} PASS but an earlier stage is not PASS/NA")
            if started and s in DEP_REQ:
                need = DEP_REQ[s]
                for d in p.get("depends_on", []):
                    if not _ok(_state(byid[d], need)):
                        e("dependency_not_ready", pid, f"{s} started but dependency {d} has not passed {need}")
    return errs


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
    """For each part, the first stage that is not PASS/NA, and whether it may start."""
    byid = {p["id"]: p for p in graph["parts"]}
    out = []
    for pid in build_order(graph):
        p = byid[pid]
        for s in STAGES:
            st = _state(p, s)
            if _ok(st):
                continue
            blocked = []
            need = DEP_REQ.get(s)
            if need:
                blocked = [d for d in p.get("depends_on", []) if not _ok(_state(byid[d], need))]
            out.append({"part": pid, "stage": s, "name": NAMES[s], "state": st,
                        "ready": not blocked, "blocked_by": [f"{d}:{need}" for d in blocked]})
            break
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
