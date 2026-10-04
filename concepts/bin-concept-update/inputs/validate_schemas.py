#!/usr/bin/env python3
"""bin-concept-update: validate every Update instance against its JSON Schema (draft 2020-12).

Needs the `jsonschema` package (the repo .venv has it). Exit 0 when every instance validates,
1 otherwise, 3 when jsonschema is missing (the build reports it as skipped, never as passed).
"""
import glob
import json
import os
import sys

try:
    from jsonschema import Draft202012Validator
except ImportError:
    print("validate_schemas: jsonschema not installed; skipped")
    sys.exit(3)

C = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
S = os.path.join(C, "docs", "schemas")
O = os.path.join(C, "docs", "out")


def load(p):
    with open(p) as f:
        return json.load(f)


def v(name):
    sc = load(os.path.join(S, name))
    Draft202012Validator.check_schema(sc)
    return Draft202012Validator(sc)


pairs = []
for root in [os.path.join(C, "inputs")] + sorted(glob.glob(os.path.join(C, "inputs", "scenarios", "*"))):
    pairs.append(("update-intake.schema.json", os.path.join(root, "update-intake.json"), None))
packets = [os.path.join(O, "packet", "update-packet.json")] + sorted(glob.glob(os.path.join(O, "smoke", "*", "packet", "update-packet.json")))
for p in packets:
    pairs.append(("update-packet.schema.json", p, None))
    pairs.append(("investor-question.schema.json", p, "questions"))
    pairs.append(("ask.schema.json", p, "asks"))
    pairs.append(("narrative-draft.schema.json", p, "narrative"))
for p in [os.path.join(O, "packet", "lp-rollup.json")] + sorted(glob.glob(os.path.join(O, "smoke", "*", "packet", "lp-rollup.json"))):
    pairs.append(("lp-rollup.schema.json", p, None))
for p in sorted(glob.glob(os.path.join(O, "smoke", "*", "packet", "STOP.json"))):
    pairs.append(("update-stop.schema.json", p, None))
pairs.append(("kpi-catalog.schema.json", os.path.join(S, "kpi.catalog.json"), None))

bad, n = 0, 0
cache = {}
for sch, inst, part in pairs:
    if not os.path.exists(inst):
        print("MISSING", os.path.relpath(inst, C))
        bad += 1
        continue
    val = cache.setdefault(sch, v(sch))
    doc = load(inst)
    items = doc[part] if part else doc
    items = items if (part and isinstance(items, list)) else [items]
    for it in items:
        n += 1
        errs = sorted(val.iter_errors(it), key=lambda e: list(e.path))
        for e in errs[:5]:
            bad += 1
            print("FAIL", sch, os.path.relpath(inst, C), part or "", "/".join(map(str, e.path)), e.message[:160])
print("validate_schemas: %d instances against %d schemas, %d error(s)" % (n, len(cache), bad))
sys.exit(1 if bad else 0)
