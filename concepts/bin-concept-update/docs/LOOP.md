---
doc_id: UPD-200
title: "LOOP — Update tools, routes and proof"
status: supporting
authority: maps openapi.yaml (UPD-300) operations to the binary that proves each today; the binary's behavior wins
layer: runtime
tags: [loop, routes, tools, proof, gate]
summary: "Every room tool with its route, its effect and constraint, the binary command that proves it and the outcome it serves, and what the sealed gate checks and why."
references: [UPD-000, UPD-102, UPD-205, UPD-206, UPD-300, UPD-403]
---

# LOOP — bin-concept-update

| Room tool | Route | Effect and constraint | Binary today | Mode | Proof in `out/` | So that |
|---|---|---|---|---|---|---|
| `update.onboard` | `POST /apps/update/onboard` | Draft prefill only; refuses an unsealed VDR artifact | `bin-concept-update onboard --vdr … --cadence …` | Mode 1 (pure) | `onboarding/room-seed.*.json` | the first update starts mostly filled from the data room |
| `update.intake_block` | `POST …/rooms/{id}/intake` | bans checked before any row; every claim certified, refuted or inconclusive | intake digest `inputs/intake.json` (83 claims) | Mode 1 | `certificates/`, `INDEX.json` | every claim has a verdict before anyone reads it |
| `update.export_lock` | `POST …/exports/{feedId}/lock` | full owner only | owner note `lock,ledger` (source `full_owner`) | owner note | claim c52; `permissions:` rule | one export is the figure of record, chosen by the accountable owner |
| `update.derive` | `POST …/derive` | pure; drift refused, never patched; quarterly or monthly | `bin-concept-update derive --scenario <dir> --write` (7 circuits) | Mode 2 | `envelopes/update.kpi.*`, derived feed sha256 | KPIs compute themselves, the same way every time |
| `update.conflicts` | `GET …/conflicts` | both figures + signed delta, never averaged | reconcile / vdr_check / stated_check rows → CONTRADICTS | Mode 2 + Mode 1 | packet `conflicts[]`, claims c30–c36 | the founder and the investor see each difference with both figures |
| `update.acknowledge` | `POST …/conflicts/{edgeId}/acknowledge` | full owner only | owner note rows `ack,<edge>` | owner note | claims c61.*; `smoke unacked`, `smoke forged` | no contradiction reaches a reader without the founder's word |
| `update.answer_save` | `POST …/answer` | lock or typed Absence | owner notes (answers, milestones, absences) | owner note + Mode 1 | claims c50–c66 | each answer is either evidenced or an honest typed absence |
| `update.question` | `POST …/questions` | answered once, remembered; answers quote the notes bytes | Questions in the intake | Mode 1 + S0 `m2.quote.in_bytes` | claim c76 | an investor asks once and the answer is remembered |
| `update.ask_update` | `PUT …/asks/{askId}` | lifecycle: open, in_progress, fulfilled, withdrawn, carried | owner notes `ask.<id>.status / carried_from / closed_in` | Mode 1 + `history::ask_lifecycle` | claims c56/c57; `slot.21_asks:` | investors can follow each ask to its outcome |
| `update.helper` (prose) | `POST …/helper` | Draft prose; numerals.scan | Mode 3 replay fixture + numerals.scan | Mode 3 (structure only) + Mode 2 | `predictions/`, packet `narrative` | the founder gets drafted prose with no unchecked number in it |
| `update.helper` (lookup) | `POST …/helper` | coverage only | not called | helper (PCVC-tagged) lookup | route rows p.12, p.27, p.38 | outside context helps without ever becoming a figure |
| `update.compile` | `POST …/compile` | gate + cross-check; packet or STOP | `bin-concept-update build` / `compile --scenario` | Mode 1 | `packet/`, `letter.pdf` | the packet seals only when it is defensible, and otherwise says what is left |
| `update.supersede` | `POST …/supersede` | pins old bytes; restatements need acks | owner notes `supersede.*`, `restate.<kpi>` | Mode 1 + `history::supersede` | `smoke restated` | a correction keeps the old figure and the reason on the record |
| `update.view` | `GET …/views/{role}` | role × section from the catalog; subset of the packet | compile writes `packet/views/*.json` | Mode 1 (pure) | `packet/views/` | each reader gets exactly their part |
| `update.lp_rollup` | `GET …/lp-rollup` | the caller fund's row | same compile | Mode 1 | `packet/lp-rollup.json`, `.csv`, `views/lp.*.json` | each fund reports to its LPs with no retyping |
| `update.commit` | `POST …/commit` | `generatedSavedWrites` 0 | pack certificate over four members | Mode 1 | `CERTIFICATE.json`, `tamper/` | what is sealed is exactly what was checked |
| `update.verify` | `POST …/verify` | tamper fails closed | `bin-concept-update verify-pack` | Mode 1 | exit 0 | anyone can confirm the pack and catch tampering |
| `update.trace` | `GET /apps/update/trace/{id}` | read only | `bin-concept-update trace <id>` | Mode 1 | `TRACE.txt` | any figure can be explained back to its evidence in one lookup |

## What the sealed gate checks
`sealed` ⇔ (every required slot Resolved) ∧ (every CONTRADICTS edge acknowledged by `full_owner`) ∧ (cross-check mismatches = 0) ∧ (no owner-only note from another role) ∧ (every ask inside its lifecycle, every answer's figures cited) ∧ (supersession pins the right bytes and every restatement acknowledged) ∧ (every period-end chart bar = its certified KPI) ∧ (graph_structure certified ∧ cut-off set). Saved is a local lock over Mode 1 certificates; it is not TRACN Trust.

Each term of the conjunction serves one outcome for the people who read the packet:

| Gate term | So that |
|---|---|
| every required slot Resolved | the packet answers every question an investor expects, or says plainly why not |
| every CONTRADICTS edge acknowledged by `full_owner` | no surprise restatements: each difference arrives with the founder's word |
| cross-check mismatches = 0 | what investors see is what was certified |
| no owner-only note from another role | only the accountable owner can accept or correct a figure |
| every ask inside its lifecycle, every answer's figures cited | asks can be followed and answers can be checked |
| supersession pins the right bytes, every restatement acknowledged | corrections stay on the record next to what they replace |
| every period-end chart bar = its certified KPI | the picture and the numbers agree |
| graph_structure certified ∧ cut-off set | the packet describes one sound graph at one moment |

## Property sequence
1. Room intake (`update-intake.schema.json`) → 2. pinned exports by sha256 (`inputs/feeds.json`) → 3. Mode 2 KPI derivation at the room's cadence, re-pinned; drift refused → 4. claim certificates (dataset_equals, rule_holds, grammar_conforms, graph_structure) → 5. trust projection onto the ERD → 6. cross-check of canvas values → 7. CONTRADICTS edges from mismatch rows → 8. supersession and restatements (if any) → 9. gate (`packet-schema.json`) → 10. packet JSON / CSV / PDF (with charts) + LP roll-up + reader views, or STOP → 11. usefulness → 12. pack members + pack certificate → 13. tamper copy → 14. root copies → 15. index, traces, probe resolution, preview, onboarding seeds → 16. S0 suite → 17. build envelope.

## Lineup
Spine: Saved SOURCED_FROM, DERIVED_FROM, ROLLS_FORWARD, RECONCILES, CONTRADICTS edges. Support: Saved reporting, containment, answer, ask, milestone, holding and roll-up edges. Gap `n.gap.customers`. Omit: every Draft id. Draft never enters the lineup.
