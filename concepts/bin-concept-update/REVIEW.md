# REVIEW: bin-concept-update, self-review (4 October 2026, PT)

I compared this concept with the strongest existing concept, `bin-concept-desk`, and with its read-only baseline layout, `APPENDIX/desk/docs`. I also checked it against the S0 foundation (`d5d662c`, `docs/S0_FOUNDATION.md`). Every number below comes from a build run in this worktree on 4 October 2026, PT.

## Where it stands

| | bin-concept-desk | bin-concept-update |
|---|---|---|
| ERD nodes / edges | 8 / 3 | 53 / 80 (14 kinds, 20 allowed + 4 forbidden verbs) |
| Claim certificates | 17 | 76: 74 certified, 1 refuted, 1 inconclusive |
| Envelopes (main scenario) | 14 | 26 (130 across the main scenario and the smoke stores) |
| Usefulness (Mode 2) | 0.818 (9 of 11) | 0.895 (119 of 133); backed vs generated 0.952 |
| Own Mode 2 crate | none | `opgrok-concept-update-kpi`: 7 KPI circuits + numerals.scan; 10 unit, 10 proptest, 4 determinism tests |
| Smoke scenarios | none | 4: happy and contradiction seal; unacked and gap stop. Each is deterministic |
| S0 suite on its own definition | n/a | 10 of 10 PASS; Mode 4 Q7: 0 inherited, 0 new |
| Mode 4 | READY | READY (16 of 16 checks) |
| Product schemas | packet-schema only | 8 JSON Schemas; 34 instances validate with 0 errors |

## Gaps and honest limits

1. **No live feeds.** Every export is a SYNTHETIC fixture pinned by sha256 in `inputs/feeds.json`. Bank, billing and accounting connectors (S1) are not built.
2. **D-6 is informational.** `lineup.support` holds edge ids as well as node ids. Desk does the same, and Mode 4 reports it as information only.
3. **No `pack_verifies` claim kind is used.** The pack is verified by `verify-pack` and Mode 4 I4, not by a Mode 1 claim. The generic S0 circuits enter the certificate set only through `rule_holds` (c71–c82) and `grammar_conforms` (c83). There is no fourth `compute_equals` claim kind.
4. **The customers gap is deliberate.** `p.19.customers` is Needs evidence because claim c04 is inconclusive: there is no CRM row for 2026-09-30. It is a designed gap, but it means the main packet always carries one Needs-evidence slot.
5. **Mode 3 is replay only.** The narrative is a hand-written replay fixture labeled GENERATED. No live generation was run, and no xAI call was made.
6. **Monthly cadence is not exercised.** The circuits compute month-over-month growth rows, but every scenario is quarterly.
7. **The ERD duplicates certified values.** `p.value` on kpi nodes copies the certified value for the canvas. Compile prints FACTS from the certificates, but it does not cross-check `p.value` against them.
8. **QB.PACK source previews are informational.** The `preview` strings in `sources/source.json` are not verified against the bytes.
9. **The PDF has no charts.** `update-packet.pdf` and `letter.pdf` are text-only base-14 PDFs.
10. **Envelopes carry timings.** Rebuilds are byte-identical for packets, certificates, the graph, the letter and the pack certificate. The S0 runtime envelopes carry `wall_time_us` and `at_us` timing fields, so the envelopes differ between runs, and so do the files that embed them (preview, usefulness, `out/runs`, `out/mode2`). Their content hashes and verdicts do not change.
11. **The frames reference the final build.** Frames 01–04 show earlier states on the rail, but the ERD panel is the sealed end-of-build graph. Each of those frames labels this.
12. **ToolDoc.tla.md has not been model-checked.** TLC was not run.
13. **The ILPA template is a draft.** The ILPA mapping uses the 2019 Portfolio Company Metrics Template. The 2026 update is described only through a trade-press report (Nine-67) and is not final until January 2027.

## What is deliberately different from the baselines

- The grammar is generated (`inputs/make_catalogs.py`) and includes `bans.json`, so the S0 grammar and ban circuits read Update's own definition. No baseline schema bytes are copied (`copied_from_baseline: []`).
- The root `docs/CERTIFICATE.json` is this concept's own pack certificate. `verify-pack` checks it as a copy of `out/CERTIFICATE.json`. It is not another room's certificate, which avoids the known desk-fixture defect.
- The face questions avoid the baseline GR3/4/5 grammar defects. Collapse fields are in `p`, relation ends are plain kinds, and every Saved kpi has `lockId`.
