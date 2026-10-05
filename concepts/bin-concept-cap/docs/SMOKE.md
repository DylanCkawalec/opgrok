# SMOKE: Cap

The fixture company, Ferrow Systems Inc., is **SYNTHETIC**.

No scenario smoke runner exists for Cap yet (the questions catalog names `happy`, `drift` and `unresolved` smoke paths; they are not implemented, so `m2.question.conform` reports smoke names as unchecked). What runs on every build:

## Property checks

- `bin-concept-cap derive` refuses a derived table that differs from the circuits (drift).
- `bin-concept-cap build` refuses a letter whose ownership, preference-stack or other FACTS figure is not certified.
- `bin-concept-cap verify-pack`: the pack verifies and `tamper/` fails closed.
- `opgrok-m2 suite`: the ten S0 circuits on Cap's own definition, ERD and letter lines.
- `opgrok-m2 question-conform`: axioms 1-5, routes, entities, answer schemas.
- `cargo test -p opgrok-concept-cap`: circuit unit tests and the Ferrow integration tests.

## Lineup

- **spine**: HOLDS, OF_CLASS, ISSUED_IN, GRANTED_FROM, GRANTED_TO, APPROVED_BY, PRICED_UNDER and the SOURCED_FROM edge of every printed figure. Every spine endpoint is Saved.
- **support**: RANKS_ABOVE, RECONCILES, CONTRADICTS, SUPERSEDES, CONTAINS, ANSWERS; evidence and statement nodes.
- **gaps**: `n.gap.g5-approval` (typed Absence `board_approval_absent`) and `n.gap.seed1-pref` (Needs evidence), each BLOCKED_BY from what it blocks.
- **omit**: the Draft scenario `n.sc.series-a`, its MODELED_IN edges and the unanswered q8 question node (profile-only; nothing converts).
