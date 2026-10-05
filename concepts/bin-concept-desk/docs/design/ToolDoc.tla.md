# Tool actions — bin-concept-desk

A TLA+-style statement of the tool actions. Written, **not model-checked** (no TLC on this box).

```tla
---- MODULE DeskConcept ----
VARIABLES trust, facts, generated
Init == trust = [e \in Elements |-> "Draft"] /\ facts = {} /\ generated = {}
Certify(e) == trust' = [trust EXCEPT ![e] = "Saved"] /\ facts' = facts \cup {e} /\ UNCHANGED generated
Helper(e)  == UNCHANGED <<trust, facts>> /\ generated' = generated  \* coverage only, trust stays Draft
Generate(e) == generated' = generated \cup {e} /\ UNCHANGED <<trust, facts>>
NoGeneratedFact == facts \cap (generated \ {e \in Elements : trust[e] = "Saved"}) = {}
====
```

## Property sequence

1. Bind: issuer, as-of, cut-off (owner note; clock rule Mode 2).
2. Claims arrive as an intake digest; each becomes one certificate.
3. The helper (PCVC-tagged lookup) may add a Draft pointer; it never saves.
4. Absence is typed (price_unlocked, no_model, not_seen).
5. Compile: FACTS only from certified certificates.
6. Commit: pack certificate; tamper fails closed.

## Lineup

Spine `e.states`; support `e.sourced`; gap `n.gap`; omit `n.model`, `n.person`.
