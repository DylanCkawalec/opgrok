#!/usr/bin/env python3
"""Cap's question-callback catalog (docs/schemas/questions.catalog.json), from the accepted brief
/workspace/bot/plans/research/cap/cap.question-callback.json. Deterministic, standard library only.

Changes from the brief (decision D2, schema v1.1):
- spec -> supergrok-tracn.question-callback.v1.1;
- every route is the real room-kernel route: POST /api/cap/rooms/:id/answer, operationId answerSave
  (tracn-private-apps packages/room-kernel/src/interfaces.ts:46, app.ts:423, commit 3863cca). The
  kernel saves one question per call; the question id travels in the body, so no per-question path;
- node kind valuation_409a -> valuation (MAPPING kinds take no digits); question ids are unchanged.
"""
import json, os, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BRIEF = Path(os.environ.get("CAP_BRIEF", "/workspace/bot/plans/research/cap")) / "cap.question-callback.json"
OUT = HERE.parent / "docs/schemas/questions.catalog.json"


def ren(x):
    if isinstance(x, dict):
        return {k: ren(v) for k, v in x.items()}
    if isinstance(x, list):
        return [ren(v) for v in x]
    if isinstance(x, str):
        return x.replace("n.valuation_409a", "n.valuation") if x != "valuation_409a" else "valuation"
    return x


def main():
    c = json.loads(BRIEF.read_text())
    c["spec"] = "supergrok-tracn.question-callback.v1.1"
    c["catalog_version"] = "1.0.0"
    c["$comment"] = ("Cap (TRACN app 8) question catalog, built by inputs/make_questions.py from the accepted brief "
                     "plans/research/cap/cap.question-callback.json. Fixture Ferrow Systems Inc. is SYNTHETIC. Routes are the "
                     "room-kernel's own (schema v1.1, decision D2): POST /api/cap/rooms/:id/answer, operationId answerSave "
                     "(packages/room-kernel/src/interfaces.ts:46, app.ts:423 at tracn-private-apps 3863cca). idempotency_key and "
                     "428-on-missing-ccv stay contract requirements; room-kernel does not enforce them today "
                     "(modes/schemas/VALIDATION-v1.1.md).")
    for q in c["questions"]:
        q.update(ren({k: v for k, v in q.items() if k not in ("id",)}))
        if q["response"]["entity"] == "valuation_409a":
            q["response"]["entity"] = "valuation"
        q["route"]["path"] = "/api/cap/rooms/:id/answer"
        q["route"]["operationId"] = "answerSave"
    OUT.write_text(json.dumps(c, indent=2, ensure_ascii=False) + "\n")
    print(f"{len(c['questions'])} questions -> {OUT}")


if __name__ == "__main__":
    sys.exit(main())
