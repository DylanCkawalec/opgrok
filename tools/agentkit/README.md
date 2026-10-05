# agentkit: one-command tools for the TRACN concept apps

Local, offline and deterministic. Every command here is plain open-source tooling: no AI model,
no paid API, no Google Drive call, nothing written to Dylan's Mac or to an APPENDIX copy
(`/workspace/bot/APPENDIX-baseline` is only ever read, as `--baseline`). Run everything from the
repo root (`/workspace/bot/opgrok`). `<app>` is the short concept name (`update`, `desk`, `cap`, …)
or the full `bin-concept-<app>`.

## Commands (one line each: what it does, and when to use it)

| Command | What it does | Use it when |
|---|---|---|
| `just gates [app] [--json]` | Prints the G1–G8 table (DEFINITION-OF-DONE.md) for every concept or one, from real evidence only: READINESS.json, `check_mapping.py`, `verify_pack_port.py`, PASS-LOG records, the naming sweep, MAPPING `pcvc_impact`. Unknown is `unverified`. Adds Judges and Drive sync columns and "Counts toward the 25": YES only when G1–G8 all PASS, `docs/JUDGES.md` has a pass from all four judges with no open blocking finding, and Drive is in sync (`drive_lag.py` OK and the last verified CHECKSUMS equals the local one); on NO it says which failed. | Before you claim a concept counts, before a review, at shift start. |
| `just sweep <app> [--fix]` | G7 naming sweep. Dry run lists `file:line` for the mode-four term without its "PCVC" qualifier (anywhere; "PCVC Mode 4" is the only allowed form) and lowercase "pcvc" in Markdown prose (must be "PCVC" or "PCVC-tagged"; code spans, fences, paths and keys are exempt). `--fix` rewrites prose in `.md`/`.txt` only and prints a diff; JSON, Rust and Python are never auto-fixed. | After any doc edit, and before a ship. |
| `just vale <app>` | The same naming rules as a Vale style (`tools/agentkit/vale/`). | For editor integration; `sweep` is the authoritative check. |
| `just ship <app> --dry-run` | Shows every step of a ship without building or uploading: commit-check, release build, rebuild to a fixed point, Drive plan (staged into a temp dir), record, verify, suggested PASS-LOG row. | First, every time, to see what a ship would do. |
| `just ship <app>` | Runs commit-check (refuses if anything outside the concept is dirty), `cargo build --release --workspace`, rebuilds until two builds give identical CHECKSUMS, then `drive_sync_plan.py plan` and stops for the agent's Drive upload. | When the concept is done and nobody else owns its sync. |
| `just ship <app> --results results.tsv` / `--drive-checksums F` | Resumes after the upload: `drive_sync_plan.py record`, then `verify`, then prints the gates and a PASS-LOG row to paste. | Right after the agent uploaded with the Drive connector. |
| `just index` | Builds or refreshes `tools/agentkit/index.db` (SQLite FTS5, gitignored) over every `.md`, `.json`, `.py` in opgrok, plans and supervision (PASS-LOGs, DECISIONS, SHIFT-LOGs included). Incremental. | Once per shift, or after big doc changes. |
| `just recall "query" [-n 10]` | Full-text search: top hits with `file:line` and a snippet. FTS5 syntax works (`"exact phrase"`, `OR`, `NOT`, `prefix*`). | Instead of grepping three trees for "where did we decide X". |
| `just browse [port]` | Serves the index read-only in datasette at `http://127.0.0.1:8001`. | To explore or run ad-hoc SQL over the docs in a browser. |
| `just mapq ["SQL"]` | DuckDB over every `docs/pcvc/MAPPING.json` and the 167 Entity Intelligence definitions (`supervision/standards/_source/tracn-api-contracts-pcvc/`). Views: `coverage`, `new_definitions`, `definition_usage`, `unused_definitions`, `non_executable_used`, `research_feeds`, `private_only`, `pg18_targets`. No SQL lists them; a view name alone works (`just mapq coverage`). | Comparing mappings across apps, finding `new` definitions to propose. |
| `just docs <app>` | One PDF of the concept's docs (pandoc → typst) and SVG diagrams (mermaid, d2, graphviz, and the MAPPING grammar graph) in `tools/agentkit/out/docs/<app>/` (gitignored; `--out /tmp/x` also works). Never writes into the concept tree. | For a review packet, or to read a concept end to end. |
| `just lint [paths]` | markdownlint + lychee (offline, local links only) + shellcheck + ruff, report only; logs in `tools/agentkit/out/lint/`. | Before committing tools or docs. |
| `just bench [runs]` | hyperfine: a from-scratch release build with plain cargo vs cargo + sccache, in throwaway `/tmp` target dirs (the shared `target/` is untouched). | When deciding whether to turn sccache on for rebuild loops. |
| `just install` | (Re)installs the CLI tools user-locally and refreshes `VERSIONS.md`. | On a fresh box, or when a tool is missing. |

## Notes

- Gate rules: G5 and G6 are review gates. The tool FAILs them on a mechanical defect (missing file, TODO
  or stub markers, empty sections, Reuse items missing) and passes them only when the PASS-LOG also
  records the gate; otherwise `unverified`. G3 uses the box port of the room-kernel verifier
  (`verify_pack_port.py`); the real `verifyPackDir` is not run on the box. G4 passes only vacuously
  (no row feeds `goal_research`/`enrichment_gap` and no sample dispatch); otherwise `unverified`
  (the tracn-api check runs on the Mac, which this toolkit never touches).
- The count rule lives in `countrule.py` so `gates.py` and `ship.py` share it.
- `just gates` never runs `opgrok-m4 verify` (it writes into the concept); it reads the READINESS.json
  that the last parity run left.
- `just ship` cannot upload: a script cannot call the Drive connector. The agent does the upload per
  `tools/DRIVE-SYNC.md` step 2, then resumes `ship`. It prints the PASS-LOG row; it never edits PASS-LOG.
- Sweep vs Vale: both skip code spans and fences; `sweep` also flags the unqualified mode-four term inside code, JSON, Rust
  and Python (the DoD says "anywhere"), and Vale's Markdown parser can differ on edge cases.
- Files: `install.sh`, `versions.sh`/`VERSIONS.md`, `akcommon.py`, `gates.py`, `countrule.py`, `sweep.py`, `vale/`,
  `ship.py`, `recall.py`, `mapq.py`, `docs.py` (+ `mermaid.json`, `puppeteer.json`), `lint.sh`
  (+ `markdownlint.jsonc`, `ruff.toml`), `bench.sh`. Generated: `index.db`, `out/` (gitignored).
