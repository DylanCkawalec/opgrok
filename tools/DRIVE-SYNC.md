# DRIVE-SYNC: mirroring a bin-concept to Google Drive

Google Drive is the only destination. Nothing goes to a Mac, nothing touches the sealed
APPENDIX baseline, no xAI API is called. The tool is `tools/drive_sync_plan.py`
(standard library only). A script cannot call the Drive MCP tools, so the script does
the local half (stage, plan, record, verify) and the agent with Drive access does the
uploads, downloads and trashing.

**Target.** The master folder is `tracn-tools-concepts` (id `1fy_nsqVQucLbSbEEpQYxbXa9dyEvLHu0`), with one
`bin-concept-<app>` folder per concept. It is the only sync target. The personal scratch folder
`privacy-apps-concepts` is for ideas and notes only and is never a sync target. A sync counts only after
`verify` PASS: the `CHECKSUMS.sha256` downloaded from Drive is byte-equal to the local one. Every shift
summary states the last verify time in PT.

## Layout on Drive (one folder per concept under `tracn-tools-concepts`)
| Drive path | Comes from |
|---|---|
| `/**` | `concepts/<c>/docs/**`, relative paths kept |
| `/out/out-<d>.tar.gz` | `docs/out/<d>/` for d in certificates, envelopes, predictions, runs, smoke, usefulness (deep trees, deterministic tar) |
| `/CONCEPT.json`, `/REVIEW.md` | `concepts/<c>/*.json`, `*.md` |
| `/<c>-src.tar.gz` | `concepts/<c>/` without `docs/` (crate, inputs, build.sh, kpi) |
| `/CHECKSUMS.sha256` | sha256sum format over every other file above, paths sorted bytewise |

Skipped: `target/`, `.git/`, macOS `._*` AppleDouble files, `.DS_Store`, `__pycache__/`,
`*.pyc`, and the record itself. This is the layout the earlier Update syncs used
(see `concepts/bin-concept-update/docs/DRIVE-INDEX.md`).

The last synced state is `concepts/<c>/.drive-sync.json` (root folder id, folder ids,
and per path: sha256, size, Drive file id; plus `last_sync`). Commit it after every sync.

## The sequence: run it at least once per shift, at the end of every reseal and after every gate passes
Run from the repo root (`/workspace/bot/opgrok`).

1. **plan**: `python3 tools/drive_sync_plan.py plan <c>`
   Stages to `/workspace/drive-sync/<c>/stage/`, writes `CHECKSUMS.sha256` and
   `/workspace/drive-sync/<c>/plan.json`, prints MKDIR / CREATE / UPDATE / ORPHAN and the
   counts. `--check` exits 1 if anything needs uploading. Nothing needed: stop here.
2. **upload** (agent, Drive MCP):
   - MKDIR: `create_folder(title, parentId)`; note `dir/<TAB>id` in `results.tsv`.
   - CREATE: `UploadFile(stage file, folderId = parent)`; note `path<TAB>new id`.
   - UPDATE: `UploadFile` the new copy, note its id, then `trash_file(old_id)` only after
     checking the old copy is the stale one (its sha256 is the old one in the record /
     old CHECKSUMS; download a sample to confirm). Never leave two copies of a path.
     A small text file may instead be overwritten in place with `update_file_content`
     (same id; note the same id in results).
   - CHECKSUMS.sha256 goes last.
   - ORPHAN (on Drive per the record, gone locally): report it; do not auto-trash.
3. **record**: `python3 tools/drive_sync_plan.py record <c> --results results.tsv [--root-folder <id>]`
   Stores the ids, sizes, hashes, counts and the CHECKSUMS hash. It leaves
   `last_sync.complete = false`: a sync only counts after verify.
   New concept: create the folder under the root first and pass `--root-folder <id>`.
4. **verify**: download the new Drive `CHECKSUMS.sha256` by id (Drive MCP
   `download_file`, or `DownloadFile`) to a temp path, then
   `python3 tools/drive_sync_plan.py verify <c> --drive-checksums /tmp/CHECKSUMS.drive [--drive-listing listing.tsv]`
   Byte-equal check against the staged file (and, with a listing `path<TAB>id<TAB>size`
   from re-listing the folders: no missing paths, no duplicates, sizes equal).
   Exits 1 on any mismatch. Only a PASS sets `last_sync.verified/complete = true` and
   the sync time (PT).
5. Commit `concepts/<c>/.drive-sync.json` and log the row in `plans/SHIFT-LOG.md`
   (time PT, files, CHECKSUMS lines, CHECKSUMS sha256, verify result).

Seeding a concept that was synced before this tool existed:
`bootstrap <c> --root-folder <id> --listing drive-listing.tsv --checksums old-CHECKSUMS.sha256 --checksums-self <sha>`.
Tarballs are deterministic (sorted members, uid/gid 0, fixed mtime, gzip mtime 0), so an
unchanged tree is never re-uploaded.

## Drive lag cannot hide
- **Gate rule R16-drive-lag.** `opgrok-mode-gate check` runs `python3 tools/drive_lag.py`,
  which stages every concept (not the template) into a throwaway temp dir and compares the
  fresh `CHECKSUMS.sha256` sha256 with `last_sync.checksums_sha256` in
  `concepts/<c>/.drive-sync.json`. The gate FAILS (`DRIVE SYNC PENDING: ...`) when a concept
  has no record, its last sync is not `verified`/`complete`, or its tree changed since the
  verified sync. Run it alone with `python3 tools/drive_lag.py [concept ...]` (exit 1 on lag).
- **post-commit hook.** `tools/hooks/post-commit` (versioned) runs
  `drive_sync_plan.py --stage-dir <tmp> plan <c> --check` for every concept the commit
  touched and prints `DRIVE SYNC PENDING: <c> <counts>` when anything needs uploading.
  It never blocks a commit and cannot upload (uploads need the Drive connector); an agent
  then runs steps 1-5 above. Install it once per clone: `tools/install_hooks.sh`.
- Expect R16 to fail between the commit that changes a concept and the commit of its
  verified `.drive-sync.json`; commit the record right after verify.
