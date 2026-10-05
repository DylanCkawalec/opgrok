# ERD — bin-concept-desk

The ERD the binary reasons over is `inputs/erd.graph.json`, a byte copy of `APPENDIX/desk/docs/graph.json`. Each element ends in the pack graph with a `status` (certified, refuted, inconclusive, generated, none) and `fact` true only when certified.

```mermaid
erDiagram
  COMPANY ||--o{ CLAIM : "STATES (spine, e.states)"
  COMPANY ||--o{ MEASURE : "GATES (gate, e.gates)"
  EVIDENCE }o--|| COMPANY : "SOURCED_FROM (support, e.sourced)"
  MEASURE }o--o| MODEL : "SOURCED_FROM (only when modelId is set)"
  CLAIM }o--o| EVIDENCE : "CONTRADICTS (kept)"
  EVIDENCE }o--o| PUBLIC_POINTER : "CORRELATES_TO_PUBLIC (pcvc lookup, Draft)"
  PROCESS ||--o{ MEASURE : "GATES (period, cutoff)"
  GAP ||--o{ PROCESS : "not_seen items[] (owner)"
```

| Kind | Node | Collapses when | Share | PCVC |
|---|---|---|---|---|
| `company` | `n.company` | issuerId | workspace | — |
| `claim` | `n.claim` | claimRole | workspace | — |
| `measure` | `n.measure` | measureRole + name + period + unit | workspace | — |
| `model` | `n.model` | sha256 | profile-only (omit) | generative hint targets it (answers no probe) |
| `evidence` | `n.evidence` | filingUri or sha256 | pointer | **lookup**: lookupFiling fills filingUri / filingDate as Draft |
| `person` | `n.person` | displayName inside this room | profile-only (omit) | — |
| `process` | `n.process` | room id | workspace | — |
| `gap` | `n.gap` | absenceCode | workspace | generative hint targets it (answers no probe) |

Forbidden: AVERAGE, WRITE_PUBLIC.

## Spine and collapse

Spine `e.states`; support `e.sourced`; gaps `n.gap`; omit `n.model`, `n.person`. Draft never enters the lineup. Every probe answer writes the node, property and relation named in its route's `erd` block in [../schemas/probe-routing.json](../schemas/probe-routing.json).
