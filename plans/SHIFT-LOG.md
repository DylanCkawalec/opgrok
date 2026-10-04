# SHIFT-LOG: TRACN 25-in-30

One line per shift, newest at the bottom. Times are PT (America/Los_Angeles).
Shifts start hourly at :37; course check-ins go out at 9:12 AM and 6:12 PM PT.
Format: `YYYY-MM-DD HH:MM-HH:MM PT | shift | item | result | commit`.
Each shift finishes any unfinished work first, then does one item, then commits and logs it here.

| When (PT) | Shift | Item | Result | Commit |
|---|---|---|---|---|
| 2026-10-04 14:05-14:35 | kickoff | Plan 04 master plan + GOLD 100 registry (100 entries) + SHIFT-LOG | written; registry validated (100 ids, 7 built, 93 planned) | 4c6c556 |
| 2026-10-04 14:05-14:40 | kickoff | 2530.html product and consensus document | html5lib strict parse clean; no CSS or JS; 99/99 anchors resolve; uploaded to the drafts Drive | 49c5510 |
| 2026-10-04 14:30 | kickoff | Drive upload | 2530.html at the top level of the drafts folder, text/html, no conversion, 252108 bytes, byte-identical on re-download (Drive id 1XQDxTOMIXrKE0hy2TsAhdrtIA0pilomP); nothing trashed; sharing unchanged | this commit |
| 2026-10-04 14:41-15:05 | hourly #1 | Constitution part 1: `question-callback.schema.json` v1 + fixtures; `JUDGES.md.tmpl` | schema meta-valid (draft 2020-12); valid example 0 errors; 11/11 negative cases rejected; no Rust touched; judges n/a (shared gate work) | ff57c4a, 0fbf029 |
| 2026-10-04 15:42-16:20 | hourly #2 | Priority 1: canonical-JSON cross-check, opgrok Rust vs room-kernel `hash.ts` | Before: NOT byte-identical (20/53 fixture cases differed: integer-like key order, UTF-16 key sort, JS number formatting incl. tie-to-even, ints beyond 2^53, `__proto__` drop). Fixed `canonical_json`; now 53/53 identical + fuzz 369,937 numbers and 20,000 key sets with 0 diffs. Desk and Update resealed; APPENDIX parity check (old name) passes both; workspace tests 180/180; mode gate PASS; rebuild deterministic except the git-commit stamp. Update `verify_pack_port` still fails (`pcvcSavedWrites`, priority 2). Judges n/a (shared foundation). Verdict and API proposals in `modes/artifact/xcheck/RESULT.md`; result sent to TRACN SUPERVISOR via parent relay | 3cc7833, df63177, a691e42 |
| 2026-10-04 16:20-16:41 | drive sync | Update (bin-concept-update) Drive re-sync via `tools/drive_sync_plan.py` plan/upload/record/verify | VERIFY PASS 16:40:34 PT: 123 files, CHECKSUMS 122 lines, sha256 d7f60cb9660102edb1f6c058a84e0e7015d5f482ec301c3af9f0060d84df7ecf, byte-equal, listing has no duplicates or missing files. 46 changed files replaced plus the new `pcvc/MAPPING.json`; 47 superseded copies and 1 interim CHECKSUMS trashed (hashes proven stale). Folder 1MngDXj5xGT61-5e-zRp6jFi-lkd24YZK | 70f04d0, 4a01311 |
| 2026-10-04 16:38-16:51 | drive sync | Desk (bin-concept-desk) first Drive sync via `tools/drive_sync_plan.py` plan/upload/record/verify | VERIFY PASS 16:51:07 PT: 68 files, CHECKSUMS 67 lines, sha256 0093a43d490f9cd71d9aac12affcec39167375bb8511a7017ea02c7b40f60f63, byte-equal, listing has no duplicates, missing or extra files. 18 accidental double uploads were byte-identical and trashed. New folder 1r5tjBXws4Q1m0G6kEK6pmE6qUGw0LE6- | 5f5cd2c |

## Next shift
- Priority 2, Update G2/G3: author `concepts/bin-concept-update/docs/pcvc/MAPPING.json` (check with `check_mapping.py`), reseal CERTIFICATE.json to spec v2 (`specVersion` 2, `pcvcSavedWrites` 0, links/provenance/events in graph.json), give every tracn-origin source a URL or class it owner/derived, remap provenance to the Postgres + contract fields, until `verify_pack_port.py` passes.
- Then priority 3 (rename to "APPENDIX parity READY" everywhere), 4 (`concept new` scaffolds the gates), 5 (`m2.question.conform`), 6 (Update finish), 7 (Cap, Mark, Map).
- Housekeeping: untracked macOS `._*` AppleDouble files remain (never committed); add `._*` to `.gitignore` in a later shift.
