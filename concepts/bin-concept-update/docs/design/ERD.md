# ERD — Update (app 7)

This is the class diagram for one update room. It is generated from `inputs/make_catalogs.py` (`schemas/entities.csv`, `schemas/relations.catalog.csv`, `schemas/graph.schema.json`). The instance graph is `out/graph.json`: 53 nodes and 80 edges in the main (contradiction) scenario. All data in it is SYNTHETIC.

```mermaid
erDiagram
  company ||--o{ period : REPORTS
  period ||--|| process : GATES
  investor }o--|| company : HOLDS
  packet ||--|| period : COVERS
  packet ||--o{ kpi : CONTAINS
  kpi }o--|| period : MEASURED_IN
  kpi }o--o{ evidence : SOURCED_FROM
  kpi }o--o{ kpi : DERIVED_FROM
  kpi ||--o| kpi : ROLLS_FORWARD
  statement }o--|| kpi : STATES
  statement }o--o{ kpi : RECONCILES
  statement }o--o{ kpi : CONTRADICTS
  question }o--o| kpi : ANSWERS
  question }o--|| process : RAISED_IN
  ask }o--|| investor : ASKS
  milestone }o--|| period : OCCURRED_IN
  narrative }o--o{ kpi : CITES
  kpi }o--o{ lp_report : ROLLS_UP
  lp_report }o--|| investor : REPORTS_TO
  kpi }o--o| gap : BLOCKED_BY
```

RECONCILES and CONTRADICTS can also join a kpi to a kpi (a sealed Q2 figure, or the VDR ARR, against the ledger figure). Mermaid shows one pair of ends for each.

## Kinds (14)

`collapses on` is the key that merges two rows into one node; the node's `key` is those values joined with `~`, and the values are also in `p`. `share` is derived from the slot. There is no share toggle. `pcvc` says what a helper may do with the kind. Anything not listed is "nothing".

| Kind | Collapses on | Fam | Share | pcvc | Count in out/graph.json |
|---|---|---|---|---|---|
| company | issuerId | fact | workspace | nothing | 1 |
| process | roomId | classification | workspace | p.12 FX reference as a Draft pointer (fxRate stays owner-locked) | 1 |
| period | periodId | classification | workspace | nothing | 3 |
| kpi | kpiRole + period + source | measurement | workspace | nothing. Value only from a certificate or an envelope | 22 |
| statement | kpiRole + period + author | assertion | workspace | nothing | 9 |
| evidence | sha256 | evidence | workspace | nothing | 3 |
| packet | contentHash | pointer | pointer | nothing (read-only memory) | 2 |
| question | questionId | assertion | workspace | nothing | 3 |
| ask | askType + target | classification | workspace | nothing | 3 |
| milestone | milestoneId | assertion | workspace | p.27 public pointer, Draft | 2 |
| narrative | period | assertion | workspace | p.31 / p.32 prose, Draft, generated, no numeral of its own | 1 |
| lp_report | holderId + period | pointer | pointer | p.38 benchmark, context only | 1 |
| investor | holderId | pointer | pointer | nothing | 1 |
| gap | slot + period | gap | workspace | nothing | 1 |

## Relations

There are 20 allowed verbs. The edge counts for this scenario are SOURCED_FROM 11, MEASURED_IN 10, STATES 9, DERIVED_FROM 6, CONTAINS 6, ROLLS_UP 6, CITES 5, CONTRADICTS 4, REPORTS 3, RECONCILES 3, RAISED_IN 3, ASKS 3, COVERS 2, ANSWERS 2, OCCURRED_IN 2, GATES 1, HOLDS 1, ROLLS_FORWARD 1, REPORTS_TO 1 and BLOCKED_BY 1.

There are 4 forbidden verbs, listed in `schemas/bans.json`:

- AVERAGE. Two figures are never blended.
- WRITE_PUBLIC. The room never writes to a public source.
- RESTATE_SILENT. A sealed figure is never edited; a restatement is a CONTRADICTS edge.
- ESTIMATE. No helper-made figure enters the graph.

`bans.json` also forbids:

- the kinds `estimate` and `forecast`
- the properties `average`, `blended`, `estimate` and `projection`
- the origins `model` and `pcvc` on a Saved node
- the hedge tokens `approximately`, `roughly`, `estimated`, `guaranteed` and `projected` in any text property

The refusal fixtures in `inputs/fixtures/` cover AVERAGE, RESTATE_SILENT, a forecast node with pcvc origin, a hedge token, an unbound numeral and a late export, and each one fails closed. The S0 circuit's verdict on each fixture is FAIL, and certified rule_holds claims c77 to c82 record that the refusal happened.

## Trust in the main scenario

There are 38 Saved nodes, 12 Draft, 2 Needs evidence and 1 Absence.

- The 12 Draft nodes are the 9 founder statements, the founder draft export, the open investor question and the narrative.
- The 2 Needs-evidence nodes are the customers count and its gap.
- The Absence node is NRR (`not_tracked`).

The stated runway is still a Draft statement. The ledger refutes it (claim c26), and the CONTRADICTS edge prints both figures. In `out/packet/lp-rollup.json` the GP mark is a typed Absence (`not_marked`). It is a field of the projection, not a node.

## What carries a lock

Every kpi node has `value`, `unit` and `lockId`, and `lockId` is the claim id that must certify the value. `bin-concept-update compile` prints a FACTS line only from a certified claim. The ERD `p.value` is a copy for the canvas and is not the source. REVIEW.md records that compile does not yet cross-check the two.
