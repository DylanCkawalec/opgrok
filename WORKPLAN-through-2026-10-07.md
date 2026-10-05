# Work plan through Wed Oct 7, 2026 (end of day, 11:59 PM PT)

Saved Oct 4, 2026, 7:25 PM PT at Dylan's request. This note is the queue to keep executing until the end of Oct 7.
Canonical state is `STATE.md`; the plan of record is `/workspace/bot/plans/04-tracn-100-master-plan.md`
(lineup revised Oct 4, 7:15 PM PT per `/workspace/bot/plans/research/LINEUP-REVIEW-2026-10-04.md`).

## Rules that never bend
- Never write to or read from Dylan's Mac, `bot:opgrok`, `developer/opgrok` or `tracn-private-apps/APPENDIX`. Drive `tracn-tools-concepts` (id `1fy_nsqVQucLbSbEEpQYxbXa9dyEvLHu0`) is the limit.
- No xAI on the box. In prose, write PCVC; never write a bare "Mode 4".
- A concept counts only when `just gates <concept>` says Counts YES: G1–G8 pass, all four judges pass in JUDGES.md, and the Drive CHECKSUMS match byte for byte.
- Fix judge findings; don't argue with the judges. Quality over count.
- Only TRACN SUPERVISOR pulls from the Mac. New slugs must pass the collision guard (`concept new --registry-id`).

## Where things stand (Oct 4, 7:25 PM PT): 2 of 25 count
| # | App (registry id) | State |
|---|---|---|
| 1 | Update (7) | Counts YES. Drive verified 19:05:48 PT, 140 files |
| 2 | Desk (3) | Counts YES at 19:19 PT. Drive verified 19:18:31 PT, 77 files, CHECKSUMS 5c4e6f7c |
| 3 | Cap (8) | Certificate sealed, parity 16/16, question-conform 9/9. Still needs: identity (registry_id 8, display_name Cap), G5/G6 PASS-LOG rows, judge panel, ship and re-sync (Drive stale since 18:26) |
| 4 | Map (10) | Scaffolded (a306facd). D1 decided: market landscape map with a private holdings overlay. Needs a deterministic PPTX writer, the full build, judges and its first Drive sync |

## Queue in order
1. **Cap counts (#3).** Focus on ownership per holding plus the liquidation-preference stack. Pitch: Pulley shuts down Dec 8, 2026, and migrating doesn't validate the cap table.
2. **Map counts (#4).** Every placement has a source, fetch date and cut-off, or stays Draft. Includes a diff against the previous sealed map, empty lanes as typed Absence, an overlay that never writes the shared map, imports as Draft, and PPTX export.
3. **Mark (9) counts (#5), started only after Cap counts.** Covers IPEV 2025 (calibration trail per holding, locked method per period, evidence cut-off, human valuer sign-off, a "held flat N quarters" flag, and a scenario or OPM method when preferences aren't pari passu). Imports Standard Metrics, Visible and Carta exports. Parked draft: `/workspace/parked/bin-concept-mark-2026-10-04T1912`.
4. **Then Week 2 early starts, if time allows:** Coverage (11), then Funding Momentum (34).
5. **Upkeep, every day:**
   - Keep the registry, 04 plan, STATE.md and 2530.html in sync with the revised lineup.
   - Wire `m2.question.conform` into the gate board and the Mode 2 suite.
   - After Update and Desk, do the structural renames (`opgrok-parity`, `docs/out/appendix-parity/`, spec names, AP-RO).
6. **Every research pack** carries the positioning: a sealed packet anyone can verify outside the vendor, typed Absence, and cross-app reconciliation (ownership ties to Cap, KPIs tie to Update). "AI proposes, humans commit" alone no longer differentiates.

## Targets by end of Oct 7
- Cap, Map and Mark count, so 5 of 25.
- Coverage is scaffolded with its research pack.
- Each count is reported to Dylan with gate evidence and the Drive verification time in PT.

## Progress log (append below, newest last)
- 2026-10-04 19:25 PT: note saved; 2/25 count.
- 2026-10-04 19:32 PT: Dylan paused all routines (mine and TRACN SUPERVISOR's) until Oct 7. Status: 2/25 count (Update, Desk). Cap passed all four judges at 19:17 PT and needs its Drive re-sync to count. Map (#4) build is in progress. Lineup revision committed (8bea0611); 2530.html verified on Drive at 19:29:43 PT. Rule: finish the Cap and Map work already in flight and log it here; start nothing new on a timer.
- 2026-10-04 19:38 PT: Cap counts (#3). just gates cap = YES (G1–G8 PASS, judges Run 2 19:17 PT 4/4, Drive VERIFY PASS 19:36:55 PT, CHECKSUMS 7932bdf1, commit af8ab33c). Re-checked: Update and Desk still YES. 3/25. Next: Map in progress; Mark is unblocked.
