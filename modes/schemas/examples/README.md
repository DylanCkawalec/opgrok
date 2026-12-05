# question-callback examples

Fixtures for `modes/schemas/question-callback.schema.json` (v1; still valid under v1.1, see `../VALIDATION-v1.1.md`), the shared question callback
contract every context-tool app follows (plan 04 §3).

| file | what it proves |
|---|---|
| `question-callback.valid.json` | A three-question catalog for a fictional company (Northwind Kettle Co.): one hidden system root, one user-visible sub-question with its reason, one generated draft that reaches Saved only on owner confirmation. Validates with 0 errors. |
| `question-callback.invalid.json` | 11 single-mutation cases, each breaking one rule (axiom 3, axiom 5, hidden logic, ccv and replay rules, Saved immutability, enrichment, token format). Each must be rejected. |

The schema covers per-record rules. The cross-record rules (axiom 1 field coverage against real
question ids, axiom 2 reachability from `root`, axiom 4 token and projection recompute, routes in
`openapi.yaml`, entities in `graph.schema.json`) belong to the Mode 2 circuit
`m2.question.conform`, which is planned next and uses these two files as its first fixtures.

v1.1 (2026-10-04) adds the room-kernel route form; `../tools/validate_question_callback.py --report`
re-runs these two files plus 8 kernel-route positives and 8 negatives built from the valid example.
