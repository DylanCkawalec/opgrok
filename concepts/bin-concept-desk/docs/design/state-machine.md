# State machine — bin-concept-desk

```mermaid
stateDiagram-v2
  [*] --> Unbound
  Unbound --> Filling: bind (issuer, as-of, cut-off)
  Filling --> Proposal: helper returns coverage (pcvc lookup, Draft)
  Proposal --> Filling: owner keeps Draft or dismisses
  Filling --> Absence: owner marks a typed Absence
  Absence --> Filling
  Filling --> Ready: required rail Saved with a lock, or Absence
  Ready --> Sealed: commit (generatedSavedWrites = 0)
  Sealed --> [*]
```

| State | Frame | Binary evidence |
|---|---|---|
| Unbound | `frames/01-empty.jpg` | no certificates |
| Filling | `frames/02-filling.jpg` | intake digest read |
| Proposal | `frames/03-proposal.jpg` | PCVC-tagged lookup fields as Draft |
| Absence | `frames/04-absence.jpg` | `price_unlocked`, `no_model` |
| Ready | `frames/05-ready.jpg` | certificates sealed, usefulness recorded |
| Sealed | `frames/06-pack.jpg` | `CERTIFICATE.json` verifies; tamper fails |

## Property sequence

Bind, claim, helper Draft, typed Absence, compile, commit.

## Lineup

Spine `e.states`; support `e.sourced`; gap `n.gap`.
