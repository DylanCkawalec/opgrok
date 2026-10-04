# State machine — Update

This document describes the room. It is not a model that has been checked. `ToolDoc.tla.md` writes the same rules as TLA+ text, and nobody has run TLC on it. The binary enforces the transitions in two places:

- `bin-concept-update compile` contains the gate.
- `bin-concept-update smoke` drives the four scenarios through it.

The actions are Open, Pin, Derive, Certify, Answer, Lookup, Draft, Acknowledge, MarkAbsence, Compile, Commit and Import.

```text
unbound    --Open (company, period, cadence, cut-off, audience)--> filling
filling    --Pin export / Derive / Certify / Answer------------> filling
filling    --Lookup or Draft (pcvc)-------------------------------> proposal   (Draft only; Saved writes 0)
proposal   --Keep as Draft / Dismiss------------------------------> filling
filling    --Certify finds stated != computed, or a restatement---> conflict   (CONTRADICTS edge, both figures)
conflict   --Acknowledge (owner)----------------------------------> filling    (both figures still print)
filling    --MarkAbsence (typed code) / Needs evidence------------> absence
absence    --evidence lands-----------------------------------------> filling
filling    --Compile, 17/17 required resolved, all CONTRADICTS acknowledged--> ready
filling    --Compile, a required slot Needs evidence----------------> stopped    (STOP record, blockers named)
conflict   --Compile, an unacknowledged CONTRADICTS------------------> stopped
ready      --Commit------------------------------------------------> sealed     (pack certificate, pcvcSavedWrites 0)
sealed     --Import, hashes match-----------------------------------> memory for the next period's room
sealed     --Import, tamper-----------------------------------------> sealed, nothing imported
```

`stopped` is an outcome of Compile. It does not freeze the room. The owner adds the evidence or the acknowledgement and compiles again.

## Invariants

1. A FACTS line in the packet names a certified claim. Its number is the certificate's number.
2. Two figures for one KPI and period are never averaged. Both print on a CONTRADICTS edge with the signed delta.
3. A sealed figure is never edited. A restatement is a CONTRADICTS edge to the sealed packet, and RESTATE_SILENT is forbidden.
4. A helper return (a lookup or prose) stays Draft until the owner locks it. pcvc never writes Saved, never writes a number, and never sets a value on a kpi.
5. A cut-off is the only clock. Evidence dated after the cut-off is refused (C-CU2, fixture `after-cutoff`).
6. Narrative prose passes `numerals.scan`. Every numeral in a kept sentence matches a Saved node's display, and any other sentence is rejected.

## The four smoke scenarios

| Scenario | Path | Outcome |
|---|---|---|
| happy | filling → ready → sealed | sealed, 0 conflicts |
| contradiction | filling → conflict → (Acknowledge ×4) → ready → sealed | sealed, 4/4 acknowledged, 2 Needs-evidence entries listed |
| unacked | filling → conflict → Compile | stopped, 4 blockers |
| gap | filling → absence → Compile | stopped, 3 blockers (cash, runway, roll-forward) |

Each scenario is run twice and its file hashes compared (`deterministic: true` in `out/smoke/SMOKE-RESULTS.json`).
