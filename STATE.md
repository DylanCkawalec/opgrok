# STATE: supergrok-tracn, the one current source of truth

Refreshed Sun Oct 4, 2026, 6:20 PM PT from committed evidence at HEAD `6ee6f90` (PASS-LOGs, git log,
`check_mapping.py`, `verify_pack_port.py`, `READINESS.json`, `tools/drive_lag.py`). If any other file disagrees
with this page, this page and the rules below win. Unknown means "unverified", never a guess.

## Rules (current; they override anything older)
1. **Never write to Dylan's Mac**, `bot:opgrok`, `developer/opgrok` or `tracn-private-apps/APPENDIX`, even with
   approval (Dylan, via TRACN SUPERVISOR, Oct 4 3:49 PM PT). No push cards, no promotion. APPENDIX is a sealed,
   read-only reference; the box copy is `/workspace/bot/APPENDIX-baseline/APPENDIX`.
2. **Google Drive is as far as work goes.** Master: `tracn-tools-concepts` (dylan@tracn.com, id
   `1fy_nsqVQucLbSbEEpQYxbXa9dyEvLHu0`), one `bin-concept-<app>` folder per concept. Sync at least once per shift
   and after each gate passes. A sync counts only when the `CHECKSUMS.sha256` downloaded from Drive equals the
   local one byte for byte (`tools/drive_sync_plan.py` plan/upload/record/verify; `tools/DRIVE-SYNC.md`; layout
   example `concepts/bin-concept-update/docs/DRIVE-INDEX.md`). Every shift summary states the Drive sync time (PT).
3. `privacy-apps-concepts` (id `1R5u2nCAn0rtmK4ePtwUg3of4s9Bu8ScL`, dylankawalec@gmail.com) is personal scratch
   for ideas and notes. Never a TRACN sync target; never the master.
4. **No xAI on Linux.** Mode 1 = known feeds and certificates of truth; Mode 2 = pure deterministic Rust;
   Mode 3 = xAI generation, not used on the box. The docs gate is "APPENDIX parity READY"; "PCVC Mode 4 READY"
   is reserved for real PCVC readiness. No bare "Mode 4" in prose. Lowercase `pcvc` only as a machine identifier
   (`docs/pcvc/`, `pcvc_impact`, JSON keys, tags, route blocks); in prose write "PCVC".
5. **Done** = `/workspace/bot/supervision/standards/DEFINITION-OF-DONE.md` gates G1-G8, evidence in the concept's
   `PASS-LOG.md`. Production reality: `/workspace/bot/supervision/ARCHITECTURE-FOR-SUPERGROK.md`. Private memory =
   Postgres + contract fields; Neo4j holds only PCVC public feeds; tracn-api owns contract shapes (changes are
   proposals only); `pcvcSavedWrites` stays 0.
6. **Program:** 25 apps in 30 days, quality first. Shifts hourly at :37; check-ins 9:12 AM and 6:12 PM PT;
   2530.html refresh 8:47 PM PT. Four judges per concept; every question has its own callback spec. Cut rule:
   fewer than 16 done by Oct 25 moves the last two Week 4 apps (slot 24 Fund Tear, slot 25 Raise) to wave 2.
7. **Lineup revision, Oct 4 2026 7:15 PM PT** (plan 04 §5.1; source
   `/workspace/bot/plans/research/LINEUP-REVIEW-2026-10-04.md`). Slots 8-25: W1 Cap (8), Map (10), Mark (9);
   W2 Coverage (11), Funding Momentum (34), Watch (13), Comps (18), LP Report (15), Syndicate (25); W3 Hiring (12),
   Market Brief (36), Waterfall (32), Reserves (29), Pipeline (20, absorbs Warm Path 19), DDQ (21); W4 IC Memo (56),
   Fund Tear (23), Raise (14, absorbs Read Receipt 24). Thesis (16), Battlecard (17), Board (22) are wave 2.
   Alternates: Capital Call (27), Term Grid (31). Registry ids never change; `slot` is the build order.
   Positioning: a sealed packet anyone can verify outside the vendor, typed Absence, cross-app reconciliation
   (ownership ties to Cap, KPIs tie to Update); human sign-off alone no longer differentiates.

## Where things live
Repo `/workspace/bot/opgrok`, branch `opgrok-modes`. Concepts `concepts/bin-concept-<app>/`. Standards
`/workspace/bot/supervision/standards/`. Plans `/workspace/bot/plans` (plan 04, registry, 2530.html, SHIFT-LOG are
also in the repo under `plans/`; the repo copy is the one committed). Research `/workspace/bot/plans/research/<app>/`.
Shift log: `plans/SHIFT-LOG.md`. Work plan through Wed Oct 7:
[`WORKPLAN-through-2026-10-07.md`](WORKPLAN-through-2026-10-07.md) (`/workspace/bot/opgrok/WORKPLAN-through-2026-10-07.md`). Drive folders: Update `1MngDXj5xGT61-5e-zRp6jFi-lkd24YZK`, Desk
`1r5tjBXws4Q1m0G6kEK6pmE6qUGw0LE6-`, Cap none yet.

## Gate status (G1-G8), from evidence at `6ee6f90`
| Gate | Update (`tracn.update`, id 7) | Desk (`bin-concept-desk`) | Cap (id 8) |
|---|---|---|---|
| G1 parity | PASS: READY 16/16, `appendixParityReady` true | PASS: READY 16/16 | not run (no READINESS.json) |
| G2 MAPPING | PASS 14/14, 21/21, 117/117 | PASS 8/8, 6/6, 50/50 | PASS 16/16, 17/17, 122/122 (`f8eec0d`) |
| G3 verify (box port) | PASS: ok / tamper fails closed; real room-kernel verifier not run | PASS: ok / tamper fails closed | FAIL: no CERTIFICATE.json |
| G4 PCVC schema | PASS (vacuous: 0 of 152 feeds), PASS-LOG row `9f10185` | unverified (0 of 64 feeds; not recorded) | unverified |
| G5 PIPE-FIT | PASS, recorded `9f10185` | FAIL: no PIPE-FIT.md | unverified (filled `4019c7b`, not recorded) |
| G6 Reuse | PASS, recorded `9f10185` | FAIL: no IMPLEMENTATION.md Reuse table | unverified (`cb78987`, not recorded) |
| G7 naming | Recorded PASS in PASS-LOG (`6ee6f90`), **not confirmed**: 0 bare "Mode 4", but `docs/design/Visible-and-Dealum-to-TRACN.md:196` still opens "**pcvc.**" in prose, and the sweep wording "helper (pcvc-tagged)" is lowercase in prose (6:10 PM PT ruling: prose says PCVC); supervisor to rule | FAIL: 6 bare "Mode 4" hits | unverified |
| G8 impact | PASS, recorded `9f10185` | FAIL: MAPPING impact present, no PIPE-FIT §7 | unverified |
| Judges 4/4 | not run (no JUDGES.md) | not run | JUDGES.md stub only |
| Drive | LAG: verified 5:48 PM PT, tree changed since | OK: verified 5:45 PM PT | never synced |
| **Counts?** | **No** (G7 unconfirmed; judges not run) | **No** | **No** (registry: planned; research brief at `plans/research/cap/`, scaffold `0791b90`) |

## Open items and next steps (ranked; from `plans/SHIFT-LOG.md` "Next shift" plus the evidence above)
1. Update: settle G7 (line 196 "**pcvc.**" and the "helper (pcvc-tagged)" wording vs the PCVC-in-prose ruling), then a
   verified Drive re-sync (LAG now: last verify 5:48 PM PT).
2. Shared verifier renames (coordinate with Desk): `opgrok-parity` binary with `opgrok-m4` alias, `docs/out/appendix-parity/`,
   `appendix-parity-readiness.v2`, check id `AP-RO`, mode token `appendix-parity`. Then Desk's bare "Mode 4" hits.
3. Desk: PIPE-FIT (G5, G8 §7), IMPLEMENTATION Reuse table (G6), G4 record, G7; then Drive re-sync.
4. `concept new` scaffolds the gates (landed `b2afdc2`; confirm on Cap), then `m2.question.conform`.
5. Update finish: questions catalog under the contract, the four judges, JUDGES.md.
6. **Next concepts (lineup of Oct 4, 7:15 PM PT):** Cap (registry 8) counts first, ownership per holding plus the
   liquidation-preference stack; **#4 Map** (registry 10, scaffold `a306facd`) in parallel, ships no later than Wed
   Oct 7; **then Mark** (registry 9), started only after Cap counts. Then Week 2: Coverage (11), Funding Momentum (34).
