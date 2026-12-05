#!/usr/bin/env python3
"""bin-concept-update: generate docs/design/ERD.md from the grammar (stdlib only).

Reads docs/schemas/graph.schema.json, entities.csv, relations.catalog.csv, bans.json and the
instance graphs inputs/erd.graph.json + inputs/scenarios/*/erd.graph.json. Writes ERD.md, or
with --check exits 1 when the file on disk differs from what the grammar says (drift).
Usage: python3 inputs/make_erd_md.py [--check]   (build.sh runs --check after generating)
"""
import csv
import glob
import json
import os
import sys
from collections import Counter

C = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
S = os.path.join(C, "docs", "schemas")
OUT = os.path.join(C, "docs", "design", "ERD.md")

# verb -> mermaid cardinality between its two kinds (left, right)
CARD = {"REPORTS": "||--o{", "GATES": "||--||", "HOLDS": "}o--||", "COVERS": "}o--||", "CONTAINS": "||--o{", "MEASURED_IN": "}o--||",
        "SOURCED_FROM": "}o--o{", "DERIVED_FROM": "}o--o{", "ROLLS_FORWARD": "||--o|", "STATES": "}o--||", "RECONCILES": "}o--o{",
        "CONTRADICTS": "}o--o{", "ANSWERS": "}o--o|", "RAISED_IN": "}o--||", "ASKS": "}o--||", "OCCURRED_IN": "}o--||", "CITES": "}o--o{",
        "ROLLS_UP": "}o--o{", "REPORTS_TO": "}o--||", "BLOCKED_BY": "}o--o|", "SUPERSEDES": "||--o|"}
PCVC = {"process": "p.12 FX reference as a Draft pointer (fxRate stays owner-locked)", "kpi": "nothing. Value only from a certificate or an envelope",
        "packet": "nothing (read-only memory)", "milestone": "p.27 public pointer, Draft", "narrative": "p.31 / p.32 prose, Draft, generated, no numeral of its own",
        "lp_report": "p.38 benchmark, context only"}


def load(p):
    with open(p) as f:
        return json.load(f)


def rows(p):
    with open(p) as f:
        return list(csv.DictReader(f))


def render():
    g = load(os.path.join(S, "graph.schema.json"))
    rel = rows(os.path.join(S, "relations.catalog.csv"))
    bans = load(os.path.join(S, "bans.json"))
    main = load(os.path.join(C, "inputs", "erd.graph.json"))
    scen = [("contradiction (canonical, inputs/)", main)] + [
        (os.path.basename(d), load(os.path.join(d, "erd.graph.json"))) for d in sorted(glob.glob(os.path.join(C, "inputs", "scenarios", "*")))]
    kinds = Counter(n["kind"] for n in main["nodes"])
    verbs = Counter(e["v"] for e in main["edges"])
    trust = Counter(n["trust"] for n in main["nodes"])
    allowed = [r for r in rel if r["status"] == "allowed"]
    L = []
    w = L.append
    w("---")
    w("doc_id: UPD-401")
    w('title: "ERD - Update (app 7)"')
    w("status: generated")
    w("authority: generated from the grammar by inputs/make_erd_md.py; do not edit by hand (build.sh fails on drift with --check)")
    w("layer: design")
    w("tags: [erd, grammar, kinds, relations, collapse, share, bans]")
    w('summary: "The class diagram of one update room, generated from graph.schema.json, entities.csv, relations.catalog.csv and bans.json, with instance counts from the scenario graphs."')
    w("references:")
    w("  - UPD-402 design/UX-WIRE.md")
    w("  - UPD-020 SEARCH-MATRIX.md")
    w("  - UPD-210 schemas/BINARY.md")
    w("---")
    w("")
    w("# ERD — Update (app 7)")
    w("")
    w("This file is **generated** by `inputs/make_erd_md.py` from `schemas/graph.schema.json`, `schemas/entities.csv`, `schemas/relations.catalog.csv` "
      "and `schemas/bans.json`. `build.sh` runs `make_erd_md.py --check` and fails when this file and the grammar disagree. "
      "The instance graph is `out/graph.json`: %d nodes and %d edges in the canonical (contradiction) scenario. All data in it is SYNTHETIC." % (len(main["nodes"]), len(main["edges"])))
    w("")
    w("```mermaid")
    w("erDiagram")
    for r in allowed:
        ends = r["ends"].replace(" or ", "|").split(" to ")
        a = ends[0].split("|")[-1].strip()
        b = ends[1].strip()
        w("  %s %s %s : %s" % (a, CARD.get(r["rel"], "}o--o{"), b, r["rel"]))
    w("```")
    w("")
    w("RECONCILES and CONTRADICTS also join a kpi to a kpi (a sealed prior figure, or the VDR ARR, against the ledger figure). Mermaid shows one pair of ends for each.")
    w("")
    w("## Kinds (%d)" % len(g["nodeKinds"]))
    w("")
    w("`collapses on` is the key that merges two rows into one node; the node's `key` is those values joined with `~`. `share` is derived from the kind "
      "and the role views (`schemas/visibility.catalog.csv`); there is no share toggle. `pcvc` says what a helper may do with the kind.")
    w("")
    w("| Kind | Collapses on | Fam | Share | Properties | helper (PCVC-tagged) | Count (canonical) |")
    w("|---|---|---|---|---|---|---|")
    for k in g["nodeKinds"]:
        p = g["nodeProperties"][k]
        w("| %s | %s | %s | %s | %s | %s | %d |" % (k, p["collapse"], p["fam"], p["share"], ", ".join(p["properties"]), PCVC.get(k, "nothing"), kinds.get(k, 0)))
    w("")
    w("## Relations")
    w("")
    w("There are %d allowed verbs and %d forbidden verbs." % (len(allowed), len(bans["verbs"])))
    w("")
    w("| Verb | Ends | Lock | Rule | Properties | Count (canonical) |")
    w("|---|---|---|---|---|---|")
    for r in allowed:
        w("| %s | %s | %s | %s | %s | %d |" % (r["rel"], r["ends"], r["lock"], r["note"], r["properties"], verbs.get(r["rel"], 0)))
    w("")
    w("Forbidden verbs (`schemas/bans.json`, enforced by `m2.ban.scan`):")
    w("")
    for r in rel:
        if r["status"] == "forbidden":
            w("- %s. %s" % (r["rel"], r["note"]))
    w("")
    w("`bans.json` also forbids the kinds %s, the properties %s, the origins %s on a Saved node, and the hedge tokens %s in any text property. "
      "The refusal fixtures in `inputs/fixtures/` fail closed; certified rule_holds claims c77 to c82 record each refusal." % (
          ", ".join("`%s`" % x for x in bans["kinds"]), ", ".join("`%s`" % x for x in bans["properties"]),
          ", ".join("`%s`" % x for x in bans["origins"]), ", ".join("`%s`" % x for x in bans["tokens"])))
    w("")
    w("## Instance graphs by scenario")
    w("")
    w("| Scenario | Period | Nodes | Edges | Saved | Draft | Needs evidence | Absence |")
    w("|---|---|---|---|---|---|---|---|")
    for name, x in scen:
        t = Counter(n["trust"] for n in x["nodes"])
        per = next((n["p"].get("period") for n in x["nodes"] if n["kind"] == "process"), "")
        w("| %s | %s | %d | %d | %d | %d | %d | %d |" % (name, per, len(x["nodes"]), len(x["edges"]), t["Saved"], t["Draft"], t["Needs evidence"], t["Absence"]))
    w("")
    w("Declared trust is what the generator writes; `bin-concept-update compile` recomputes trust from certificates and writes it to `out/graph.json` "
      "(a declared-Saved element with no certified certificate is downgraded to Needs evidence). In the canonical scenario the declared counts are "
      "%d Saved, %d Draft, %d Needs evidence and %d Absence." % (trust["Saved"], trust["Draft"], trust["Needs evidence"], trust["Absence"]))
    w("")
    w("## What carries a lock, and how it is cross-checked")
    w("")
    w("Every kpi node with a value has `value`, `unit` and `lockId`; `lockId` is the claim that must certify the value. `compile` prints a FACTS line only "
      "from a certified claim, and the **cross-check** (`crate/src/crosscheck.rs`) compares every canvas `p.value` with the value its lock claim certified, "
      "as exact integers (cents, tenths, counts). A mismatch, or a lock claim that is not certified, is a `crosscheck:` blocker and the room stops. "
      "The packet records `readiness.crossCheck` (checked, matched, mismatches). The smoke `drift` path edits one canvas value in a scratch copy and proves the room stops.")
    w("")
    return "\n".join(L) + "\n"


def main():
    text = render()
    if "--check" in sys.argv:
        cur = open(OUT).read() if os.path.exists(OUT) else ""
        if cur != text:
            print("ERD.md drift: docs/design/ERD.md differs from the grammar; run python3 inputs/make_erd_md.py", file=sys.stderr)
            sys.exit(1)
        print("ERD.md matches the grammar")
        return
    with open(OUT, "w") as f:
        f.write(text)
    print("wrote", os.path.relpath(OUT, C))


if __name__ == "__main__":
    main()
