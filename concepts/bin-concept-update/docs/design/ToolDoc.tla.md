---
doc_id: UPD-405
title: "ToolDoc — Update as TLA+ text"
status: model (not checked)
authority: restates state-machine.md (UPD-404) rules as TLA+; TLC has not been run
layer: design
tags: [tla, model, properties]
summary: "The core room actions and three properties as TLA+ text, with the mapping to the binary. Not model-checked."
references: [UPD-404, UPD-201]
---

# ToolDoc.tla — Update (written, not model-checked)

This is the room written in TLA+ form. **TLC has not been run on it.** It documents the same rules that `bin-concept-update compile` enforces and that the smoke scenarios exercise. It is not a proof.

```tla
---------------------------- MODULE UpdateRoom ----------------------------
EXTENDS Naturals, FiniteSets

CONSTANTS Slots, Required, Kpis, Origins
ASSUME Required \subseteq Slots
Trust == {"Saved", "Draft", "NeedsEvidence", "Absence"}

VARIABLES state, trust, certified, contradicts, acked, pcvcSavedWrites

Init ==
  /\ state = "unbound"
  /\ trust = [s \in Slots |-> "Draft"]
  /\ certified = {}
  /\ contradicts = {}
  /\ acked = {}
  /\ pcvcSavedWrites = 0

Open == state = "unbound" /\ state' = "filling"
        /\ UNCHANGED <<trust, certified, contradicts, acked, pcvcSavedWrites>>

Certify(s) == state = "filling"
        /\ certified' = certified \cup {s}
        /\ trust' = [trust EXCEPT ![s] = "Saved"]
        /\ UNCHANGED <<state, contradicts, acked, pcvcSavedWrites>>

\* stated value differs from the computed one: keep both, never average
Contradict(k) == state = "filling"
        /\ contradicts' = contradicts \cup {k}
        /\ UNCHANGED <<state, trust, certified, acked, pcvcSavedWrites>>

Acknowledge(k) == k \in contradicts /\ acked' = acked \cup {k}
        /\ UNCHANGED <<state, trust, certified, contradicts, pcvcSavedWrites>>

\* a helper return: Draft only
Helper(s) == state = "filling" /\ trust[s] # "Saved"
        /\ trust' = [trust EXCEPT ![s] = "Draft"]
        /\ UNCHANGED <<state, certified, contradicts, acked, pcvcSavedWrites>>

MarkAbsence(s) == state = "filling" /\ s \notin certified
        /\ trust' = [trust EXCEPT ![s] = "Absence"]
        /\ UNCHANGED <<state, certified, contradicts, acked, pcvcSavedWrites>>

Resolved(s) == trust[s] \in {"Saved", "Absence"}

Compile == state = "filling"
        /\ IF (\A s \in Required : Resolved(s)) /\ contradicts \subseteq acked
             THEN state' = "ready" ELSE state' = "stopped"
        /\ UNCHANGED <<trust, certified, contradicts, acked, pcvcSavedWrites>>

Commit == state = "ready" /\ pcvcSavedWrites = 0 /\ state' = "sealed"
        /\ UNCHANGED <<trust, certified, contradicts, acked, pcvcSavedWrites>>

Next == Open \/ Compile \/ Commit
        \/ \E s \in Slots : Certify(s) \/ Helper(s) \/ MarkAbsence(s)
        \/ \E k \in Kpis : Contradict(k) \/ Acknowledge(k)

\* properties the binary tests by smoke, stated here for a future TLC run
NoHelperSaved   == pcvcSavedWrites = 0
SealedIsGated   == state = "sealed" => (\A s \in Required : Resolved(s)) /\ contradicts \subseteq acked
SavedIsCertified == \A s \in Slots : trust[s] = "Saved" => s \in certified
=============================================================================
```

## Mapping to the binary

- `Certify` is `bin-concept-update certify`. Each claim certificate is in `out/certificates/`.
- `Contradict` is the C-UK5 circuits `reconcile`, `stated_check` and `vdr_check`. They write CONTRADICTS edges with `averaged: false`.
- `Helper` is the helper (PCVC-tagged) lookup (p.12, p.27, p.38) and the prose draft (p.31, p.32). On Linux the prose draft is a Mode 3 replay fixture.
- `Compile` is `bin-concept-update compile`. A failed gate writes `packet/STOP.json` (update-stop.schema.json).
- `Commit` is the pack certificate (`out/CERTIFICATE.json`). `verify-pack` checks it, and a tampered pack fails closed (`out/tamper/`).
- Not yet in the TLA text (held by the binary and smoke only): `CrossCheck` (canvas = certificate; `smoke drift`), `Supersede` / `AcknowledgeRestatement` (`smoke restated`), the permissions rule (`smoke forged`), reader views (`views::is_subset`). Adding them is part of the TLC follow-up (SEARCH-MATRIX U09).
