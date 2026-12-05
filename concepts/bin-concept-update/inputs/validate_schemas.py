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
for p in sorted(glob.glob(os.path.join(O, "packet", "views", "*.json")) + glob.glob(os.path.join(O, "smoke", "*", "packet", "views", "*.json"))):
    pairs.append(("update-view.schema.json", p, None))
    if os.path.basename(p).startswith("lp."):
        pairs.append(("lp-rollup.schema.json", p, "lpRollup"))
for p in sorted(glob.glob(os.path.join(O, "smoke", "*", "packet", "STOP.json"))):
    pairs.append(("update-stop.schema.json", p, None))
pairs.append(("kpi-catalog.schema.json", os.path.join(S, "kpi.catalog.json"), None))
pairs.append(("guide-catalog.schema.json", os.path.join(S, "guide.catalog.json"), None))
pairs.append(("question.schema.json", os.path.join(S, "probes.catalog.json"), "probes"))
for a in sorted(glob.glob(os.path.join(S, "answers", "*.schema.json"))):
    Draft202012Validator.check_schema(load(a))
pairs.append(("certificate.schema.json", os.path.join(O, "CERTIFICATE.json"), None))
pairs.append(("certificate.schema.json", os.path.join(C, "docs", "CERTIFICATE.json"), None))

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

# openapi.yaml: parses, every operation has an operationId and responses, every $ref resolves
# (local #/components refs and ./schemas/*.json files), every write declares Idempotency-Key.
try:
    import yaml
except ImportError:
    yaml = None
if yaml is None:
    print("openapi: skipped (no PyYAML)")
else:
    D = os.path.join(C, "docs")
    api = yaml.safe_load(open(os.path.join(D, "openapi.yaml")))
    obad, ops = [], 0

    def walk(x):
        if isinstance(x, dict):
            for k, val in x.items():
                if k == "$ref":
                    if val.startswith("#/"):
                        cur = api
                        for part_ in val[2:].split("/"):
                            cur = cur.get(part_) if isinstance(cur, dict) else None
                        if cur is None:
                            obad.append("unresolved " + val)
                    elif not os.path.exists(os.path.join(D, val[2:] if val.startswith("./") else val)):
                        obad.append("missing file " + val)
                else:
                    walk(val)
        elif isinstance(x, list):
            for i in x:
                walk(i)

    walk(api)
    for path, methods in api["paths"].items():
        for meth, op in methods.items():
            ops += 1
            if "operationId" not in op or "responses" not in op:
                obad.append("%s %s lacks operationId/responses" % (meth, path))
            refs = [q.get("$ref", "") for q in op.get("parameters", [])]
            if meth in ("post", "put") and "#/components/parameters/IdempotencyKey" not in refs and op.get("operationId") not in ("update.derive", "update.route", "update.helper", "update.verify"):
                obad.append("%s %s write without Idempotency-Key" % (meth, path))
    for e in obad:
        print("FAIL openapi", e)
    print("openapi: %d operations, %d problem(s)" % (ops, len(obad)))
    bad += len(obad)
sys.exit(1 if bad else 0)
