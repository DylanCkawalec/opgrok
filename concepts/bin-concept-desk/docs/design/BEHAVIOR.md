# Behavior — bin-concept-desk

How the binary behaves at each step. The binary is deterministic: the same inputs and `--now` give byte-identical claim certificates and pack members (the binary hash and git commit are recorded, so a rebuild names itself).

## Property sequence

1. Bind: issuer, as-of, cut-off (owner note; clock rule Mode 2).
2. Claims arrive as an intake digest; each becomes one certificate.
3. The helper (PCVC-tagged lookup) may add a Draft pointer; it never saves.
4. Absence is typed (price_unlocked, no_model, not_seen).
5. Compile: FACTS only from certified certificates.
6. Commit: pack certificate; tamper fails closed.

## Lineup

Spine `e.states`; support `e.sourced`; gap `n.gap`; omit `n.model`, `n.person`.
