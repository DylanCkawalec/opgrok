---
doc_id: UPD-404
title: "State machine — Update"
status: canonical
authority: the room's transitions; the binary's gate enforces them; ToolDoc.tla.md (UPD-405) restates them as TLA+ (not model-checked)
layer: design
tags: [state-machine, axioms, theorems, supersession, smoke]
summary: "Transitions including supersession, a deductive chain from axioms to theorems where every theorem names the claim, test or smoke path that holds it, and the eight smoke paths as runs of the machine."
references: [UPD-100, UPD-403, UPD-405, UPD-201]
---

# State machine — Update

**Is:** the room's documented transitions, enforced by `bin-concept-update compile` (the gate) and driven by `bin-concept-update smoke` (eight paths). **Is not:** a model-checked specification. `ToolDoc.tla.md` writes the core rules as TLA+ text; nobody has run TLC on it.

Actions: Onboard, Open, Pin, Lock, Derive, Certify, Answer, Ask, Lookup, Draft, Acknowledge, MarkAbsence, Compile, Seal, Supersede, AcknowledgeRestatement, View, Import.

```text
(none)     --Onboard (sealed VDR artifact) / Open next period-----------> unbound
unbound    --Open (company, period, cadence, cut-off, audience)----------> filling
filling    --Pin / Lock (full owner) / Derive / Certify / Answer / Ask---> filling
filling    --Lookup or Draft (helper, PCVC-tagged)---------------------------------------> proposal   (Draft only; Saved writes 0)
proposal   --Keep as Draft / Dismiss-----------------------------------------> filling
filling    --Certify finds a mismatch (stated, prior, VDR)-------------------> conflict   (CONTRADICTS edge, both figures)
conflict   --Acknowledge (full owner)-----------------------------------------> filling
filling    --MarkAbsence (typed code) / Needs evidence-----------------------> absence
absence    --evidence lands-------------------------------------------------> filling
filling    --Compile, gate true (8 terms)------------------------------------> ready
filling|conflict|absence --Compile, gate false------------------------------> stopped    (STOP.json, blockers named)
stopped    --any fix---------------------------------------------------------> filling
ready      --Seal------------------------------------------------------------> sealed     (packet, views, pack)
sealed     --View(role)-------------------------------------------------------> sealed     (read only)
sealed     --Supersede (full owner, pinned sha256, reason)--------------------> filling(v+1)  restatements open
filling(v+1) --AcknowledgeRestatement ×n, Compile, Seal----------------------> sealed(v+1); sealed(v) → superseded
sealed     --Import, hashes match---------------------------------------------> memory for the next period's room
sealed     --Import, tamper---------------------------------------------------> sealed, nothing imported
```

`stopped` is an outcome of Compile; it does not freeze the room.

## Deductive chain
**Axioms** (given by the inputs)
- A1. The ledger export is pinned by sha256 and is the figure of record.
- A2. Mode 1 issues one certificate per claim with verdict certified, refuted or inconclusive.
- A3. The cut-off is the only clock.
- A4. Room notes name their author (`source`); only `full_owner` may ack, restate, supersede or lock.
- A5. A sealed packet's bytes never change.

**Postulates** (definitions)
- P1. Saved(n) ≜ every certificate covering n is certified.
- P2. Resolved(s) ≜ Saved(s) ∨ Absence(s).
- P3. Drift(n) ≜ n.p.value ≠ certified value of n.p.lockId.
- P4. Ready ≜ ∀ required s: Resolved(s) ∧ ∀ CONTRADICTS e: acked(e) ∧ ¬∃n Drift(n) ∧ permissions clean ∧ asks lawful ∧ supersession verified ∧ charts match ∧ graph sound.
- P5. View(p, r) ≜ p narrowed by visibility(section, r).

**Lemmas**
- L1. A refuted or inconclusive certificate makes its node Needs evidence (from P1). *Held by:* `smoke gap`.
- L2. A mismatch row yields exactly one CONTRADICTS edge, or the gate names the missing edge. *Held by:* claims c30–c36; `slot.19…has no CONTRADICTS edge` blocker.
- L3. A restatement exists iff a Saved KPI differs between v(n) and v(n+1) (from A5). *Held by:* `history::tests::restatement_found_and_needs_ack`.

**Theorems** (obligations)
| # | Theorem | Held by |
|---|---|---|
| T1 | Every printed figure is a certified value (P1, P3, P4) | c74, c75, `crosscheck`, `smoke drift` |
| T2 | No two figures are averaged; no sealed figure is edited | c77, c78, `m2.ban.scan`, `smoke restated` |
| T3 | Sealed ⇒ every contradiction and restatement was acknowledged by the full owner (A4, P4) | `smoke unacked`, `smoke forged` |
| T4 | Nothing dated after the cut-off is locked (A3) | c71, c82, `m2.cutoff.gate` |
| T5 | A view contains no value absent from the packet, and an investor's view contains no other holder (P5) | `views::is_subset` at build; `views` tests; `tests/library.rs` |
| T6 | Same inputs ⇒ same packet bytes, at either cadence | smoke `deterministic true` × 6; `kpi/tests/determinism.rs` |
| T7 | Supersession is a chain: v(n+1).supersedes.contentHash = sha256(v(n) bytes) | `history:` blockers; `history::tests::wrong_hash_or_period_blocks`; `tests/library.rs` |

**Corollaries**
- C1. A Ready room has no Draft figure in its FACTS (T1).
- C2. An LP view never contains an ask (T5 with `asks` hidden for `lp`).

## Smoke paths as runs of the machine
| Scenario | Path | Outcome |
|---|---|---|
| happy | filling → ready → sealed | sealed, 0 conflicts |
| contradiction | filling → conflict → (Acknowledge ×4) → ready → sealed | sealed, 4/4 acknowledged |
| monthly | filling → ready → sealed (period 2026-09) | sealed, MoM growth |
| restated | sealed(v1) → Supersede → filling(v2) → AcknowledgeRestatement ×2 → sealed(v2) | sealed v2, v1 superseded |
| unacked | filling → conflict → Compile | stopped, 4 blockers |
| gap | filling → absence → Compile | stopped, 3 blockers |
| drift | filling (canvas edited) → Compile | stopped, `crosscheck:` |
| forged | filling(v2) (ack by investor_relations) → Compile | stopped, `permissions:` |

Each sealing or stopping scenario is compiled twice and its file hashes compared (`deterministic: true` in `out/smoke/SMOKE-RESULTS.json`).
