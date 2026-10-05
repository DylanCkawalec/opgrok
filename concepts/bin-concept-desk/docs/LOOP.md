# LOOP — bin-concept-desk

The room's tools (from the baseline `openapi.yaml`) and the binary command that proves each one today.

| Room tool | Binary today | Mode | Proof in `out/` |
|---|---|---|---|
| `desk.observe_issuer` (lookupFiling) | pinned fixture row, claim `desk.c2.filing-date` | Mode 1 (PCVC-tagged lookup stands in) | certificate + trace |
| `desk.lock_model` | owner note: no model file locked -> `no_model` | owner note | `sources/owner-note.md` |
| `desk.mark_target_absence` | price gate rule -> `price_unlocked` | Mode 2 | pack graph `n.measure` |
| `desk.answer` | intake claims `desk.c1`..`desk.c5` | Mode 1 | `certificates/` |
| `desk.compile` | `bin-concept-desk build` (letter.pdf, graph.json) | Mode 1 | `letter.pdf` FACTS section |
| `desk.commit` | pack certificate over four members | Mode 1 | `CERTIFICATE.json`, `tamper/` |
| `desk.read` | `bin-concept-desk trace <id>` | Mode 1 | `TRACE.txt` |

## Property sequence

1. Intake digest (`intake.schema.json`) -> 2. pinned dataset by sha256 (`inputs/feeds.json`) -> 3. claim certificates -> 4. ERD check (`m2.graph.validate`) -> 5. usefulness (`m2.erd.usefulness`) -> 6. pack members -> 7. pack certificate -> 8. tamper copy -> 9. root copies -> 10. index and traces -> 11. build envelope.

## Lineup

Spine `e.states`, support `e.sourced`, gap `n.gap`, omit `n.model` and `n.person` (profile-only). Draft never enters the lineup.
