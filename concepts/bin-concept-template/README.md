# bin-concept-template

The source of every `concepts/bin-concept-<APP>/` folder. The scaffold reads the **read-only**
APPENDIX baseline for the layout and these files for the binary parts:

```sh
cargo run -p opgrok-mode-gate -- concept new <APP> --baseline /path/to/APPENDIX [--like desk]
cargo run -p opgrok-mode-gate -- concept layout --baseline /path/to/APPENDIX --write   # refresh LAYOUT.json
cargo run -p opgrok-mode-gate -- concept pin concepts/bin-concept-<APP> --baseline /path/to/APPENDIX
```

| file | becomes |
|---|---|
| `crate/Cargo.toml.tmpl`, `crate/src/main.rs.tmpl` | `crate/` — a Mode 1 binary with `certify` and `trace` (`build` is concept-specific) |
| `docs/schemas/BINARY.md.tmpl` | `docs/schemas/BINARY.md` — the binary docs (ERD, typed intake/questions, routing, constraints) |
| `docs/schemas/question.schema.json` | `docs/schemas/question.schema.json` — typed probe record; all five APPENDIX room catalogs validate against it |
| `inputs/feeds.json` | `inputs/feeds.json` (no feeds yet) |
| `LAYOUT.json` | not copied: the canonical layout as derived from the baseline, for reference |

What `concept new` does:

1. Picks the layout app: `<APP>` itself if APPENDIX has it, else `--like`, else the canonical
   layout (the path set the most apps share; today correction, desk, dispute, preprint and prior).
2. Mirrors every path of `APPENDIX/<like>/docs/` into `docs/`: folders as folders; text docs as
   marked stubs that keep the baseline's heading outline; for the same app, `schemas/*.json|csv`
   catalogs are read-only copies (recorded with sha256 in `CONCEPT.json`).
3. Does **not** fake media (`frames/*.jpg`, pdfs) or build outputs (`out/*`, root
   `graph.json` / `letter.pdf` / `CERTIFICATE.json`); it lists them in `SCAFFOLD-TODO.md`.
4. Adds the binary docs (`BINARY_DOCS`), the five schema copies kept in sync by gate R13,
   `inputs/`, `crate/`, and `CONCEPT.json` with the baseline pin (`tree_sha256` + paths).

Every write is refused if it resolves inside the baseline. A fresh scaffold fails the APPENDIX parity check
(missing media, build outputs, Q6 stubs) until it is real; that is intended.

Every concept documents the target app shape: an in-browser, API-only Vue app on hidden logic,
with light server-side assistance for private memory. It also tags its pcvc (non-core or generative
helper) dependencies. Both are sections 8 and 9 of `BINARY.md.tmpl`; see `docs/CANONICAL_APP_MODEL.md`.
On Linux no concept calls xAI (gate R15).

This folder is excluded from the cargo workspace (its `.tmpl` files are not a crate).
