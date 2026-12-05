#!/usr/bin/env python3
"""Validate question-callback catalogs against modes/schemas/question-callback.schema.json.

Usage: validate_question_callback.py [--schema PATH] [--v1 PATH] [--report] CATALOG.json ...
  With --report it also runs the regression set: the schema examples (valid -> 0 errors,
  every invalid case -> >= 1 error) under the given schema and, when --v1 is given, under
  the v1 schema too, plus the v1.1 kernel-route positive and negative cases below.
Needs the `jsonschema` package (Draft 2020-12); a venv works. Deterministic output.
Exit 0 = every catalog valid and every regression case as expected; 1 otherwise."""
import copy, json, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCHEMA = HERE.parent / "question-callback.schema.json"
EX = HERE.parent / "examples"


def validator(schema_path):
    import jsonschema
    s = json.loads(Path(schema_path).read_text())
    return jsonschema.Draft202012Validator(s)


def errors(v, doc):
    return sorted((("/".join(str(x) for x in e.absolute_path)) or "<root>", e.message[:160]) for e in v.iter_errors(doc))


def kernel_cases(valid):
    """(name, catalog, expect_valid). Built from the v1 valid example by one mutation each."""
    q0 = valid["questions"][0]
    out = []

    def mut(name, expect, path, op, spec=None):
        c = copy.deepcopy(valid)
        c["questions"][0]["route"]["path"] = path
        c["questions"][0]["route"]["operationId"] = op
        if spec:
            c["spec"] = spec
        out.append((name, c, expect))
    app = valid["app"]
    mut("kernel answer :id", True, f"/api/{app}/rooms/:id/answer", "answerSave")
    mut("kernel answer {id} + spec v1.1", True, f"/api/{app}/rooms/{{id}}/answer", "answerSave", "supergrok-tracn.question-callback.v1.1")
    mut("kernel enrich", True, f"/api/{app}/rooms/:id/enrich", "questionEnrich")
    mut("kernel acknowledge", True, f"/api/{app}/rooms/:id/acknowledge", "acknowledge")
    mut("kernel tools/:name", True, f"/api/{app}/rooms/:id/tools/:name", "toolRun")
    mut("kernel tools/setIssuer", True, f"/api/{app}/rooms/:id/tools/setIssuer", "toolRun")
    mut("kernel probe search", True, f"/api/{app}/rooms/:id/probes/:probeId/search", "probeSearch")
    mut("kernel helper (room helper name)", True, f"/api/{app}/rooms/:id/helper", "lookupFiling")
    mut("NEG kernel answer with enrich op id", False, f"/api/{app}/rooms/:id/answer", "questionEnrich")
    mut("NEG kernel answer with v1 op id", False, f"/api/{app}/rooms/:id/answer", f"{app}.answer_save")
    mut("NEG kernel compile is not a question route", False, f"/api/{app}/rooms/:id/compile", "compile")
    mut("NEG kernel commit is not a question route", False, f"/api/{app}/rooms/:id/commit", "commit")
    mut("NEG kernel rooms list", False, f"/api/{app}/rooms", "roomList")
    mut("NEG /apps path with kernel op id", False, q0["route"]["path"], "answerSave")
    mut("NEG unknown spec", False, q0["route"]["path"], q0["route"]["operationId"], "supergrok-tracn.question-callback.v2")
    mut("NEG /api without rooms/:id", False, f"/api/{app}/answer", "answerSave")
    return out


def main(argv):
    def opt(k):
        return argv[argv.index(k) + 1] if k in argv else None
    schema = opt("--schema") or SCHEMA
    v = validator(schema)
    skip = {opt("--schema"), opt("--v1")}
    cats = [a for a in argv if not a.startswith("--") and a not in skip]
    ok = True
    for c in cats:
        e = errors(v, json.loads(Path(c).read_text()))
        print(f"{'PASS' if not e else 'FAIL'} {c}: {len(e)} error(s)")
        for p, m in e[:20]:
            print(f"  {p}: {m}")
        ok &= not e
    if "--report" in argv:
        valid = json.loads((EX / "question-callback.valid.json").read_text())
        inval = json.loads((EX / "question-callback.invalid.json").read_text())
        sets = [("v1.1", v)] + ([("v1", validator(opt("--v1")))] if opt("--v1") else [])
        for tag, val in sets:
            n = len(errors(val, valid))
            print(f"{tag} examples/question-callback.valid.json: {n} error(s) (expect 0)")
            ok &= n == 0
            rej = 0
            for case in inval["cases"]:
                n = len(errors(val, case["catalog"]))
                rej += n > 0
                if n == 0:
                    print(f"  {tag} NOT rejected: {case['case']} ({case['rule']})")
            print(f"{tag} examples/question-callback.invalid.json: {rej}/{len(inval['cases'])} cases rejected (expect all)")
            ok &= rej == len(inval["cases"])
        for name, cat, expect in kernel_cases(valid):
            for tag, val in sets:
                if tag == "v1" and expect:
                    continue  # v1 rejecting the new routes is the point of v1.1
                n = len(errors(val, cat))
                good = (n == 0) == expect
                ok &= good
                print(f"{'ok ' if good else 'BAD'} {tag} {name}: {n} error(s) (expect {'0' if expect else '>=1'})")
    print("RESULT:", "PASS" if ok else "FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
