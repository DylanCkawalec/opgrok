# LOOP — bin-concept-update

The room's tools (from [openapi.yaml](openapi.yaml)) and the binary command that proves each one today.

| Room tool | Binary today | Mode | Proof in `out/` |
|---|---|---|---|
| `update.intake_block` | intake digest `inputs/intake.json` (76 claims) | Mode 1 | `certificates/`, `INDEX.json` |
| `update.derive` | `bin-concept-update derive --write`: burn (C-UK1), roll-up and roll-forward (C-UK2), growth (C-UK3), runway (C-UK4), stated / prior / VDR checks (C-UK5) | Mode 2 | `envelopes/update.kpi.*`, derived feed sha256 |
| `update.reconcile` | reconcile, vdr_check, stated_check rows -> CONTRADICTS edges | Mode 2 + Mode 1 | packet `conflicts[]`, claims `update.c30`..`c36` |
| `update.acknowledge` | owner note rows `ack,<edge>` | owner note | claims `update.c61.*`; `unacked` smoke stops without them |
| `update.answer` | owner notes (answers, asks, milestones, absences) | owner note + Mode 1 | claims `update.c50`..`c66` |
| `update.question` | Questions answered once, remembered; answers quote the pinned notes bytes | Mode 1 + S0 `m2.quote.in_bytes` | claim `update.c76.answers-quote-notes` |
| `update.helper` (prose) | Mode 3 replay fixture + numerals.scan (C-UN1) | Mode 3 (structure only) + Mode 2 | `predictions/`, packet `narrative` |
| `update.helper` (lookup) | not called; coverage only | pcvc lookup | route rows p.12, p.27, p.38 |
| `update.compile` | `bin-concept-update build` / `compile --scenario` | Mode 1 | `packet/`, `letter.pdf` |
| `update.lp_rollup` | same compile, investor projection | Mode 1 | `packet/lp-rollup.json`, `.csv` |
| `update.commit` | pack certificate over four members | Mode 1 | `CERTIFICATE.json`, `tamper/` |
| `update.verify` | `bin-concept-update verify-pack` | Mode 1 | exit 0; tamper fails closed |
| `update.read` | `bin-concept-update trace <id>` | Mode 1 | `TRACE.txt` |

## Property sequence

1. Room intake (`update-intake.schema.json`) -> 2. pinned exports by sha256 (`inputs/feeds.json`) -> 3. Mode 2 KPI derivation, re-pinned; drift refused -> 4. claim certificates (dataset_equals, rule_holds, grammar_conforms, graph_structure) -> 5. trust projection onto the ERD -> 6. CONTRADICTS edges from mismatch rows -> 7. gate (`packet-schema.json`) -> 8. packet JSON / CSV / PDF + LP roll-up, or STOP -> 9. usefulness -> 10. pack members + pack certificate -> 11. tamper copy -> 12. root copies -> 13. index, traces, probe resolution, preview -> 14. S0 suite -> 15. build envelope.

## Lineup

Spine: Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES, CONTRADICTS edges. Support: Saved reporting, containment, answer, ask, milestone and roll-up edges. Gap `n.gap.customers`. Omit: every Draft id. Draft never enters the lineup.
