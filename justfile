# opgrok justfile: one-command tools for the TRACN concept apps (tools/agentkit/README.md).
# Local, offline, deterministic. No AI, no paid API, no Drive call, never writes to APPENDIX or the Mac.
# `just` with no arguments lists the recipes.

set positional-arguments := true
set shell := ["bash", "-uc"]

export PATH := env_var('HOME') + "/.local/bin:" + env_var('PATH')
kit := "tools/agentkit"
venv_py := env_var('HOME') + "/.local/share/agentkit/venv/bin/python"

default:
    @just --list --unsorted

# G1–G8 table per concept from real evidence (all concepts, or one); add --json for JSON
gates *args:
    @python3 {{kit}}/gates.py "$@"

# G7 naming sweep for one concept: dry run lists file:line; --fix rewrites .md/.txt prose only
sweep app *args:
    @python3 {{kit}}/sweep.py "$@"

# identity + collision guard (registry id, slug, display name, plan 01 §7.2 pack names)
identity *args:
    @python3 {{kit}}/identity.py "$@"

# same rules as a Vale style (editor-friendly; sweep.py is the authoritative check)
vale app:
    vale --config {{kit}}/vale/.vale.ini --output=line concepts/bin-concept-{{app}}

# commit-check, release build, rebuild to a fixed point, Drive plan/record/verify, PASS-LOG line (--dry-run first)
ship app *args:
    @python3 {{kit}}/ship.py "$@"

# build/refresh the SQLite FTS5 index over opgrok, plans and supervision docs
index:
    @python3 {{kit}}/recall.py index

# full-text search: top hits with file:line and a snippet (FTS5 syntax allowed)
recall +query:
    @python3 {{kit}}/recall.py search "$@"

# browse the index in a local datasette (http://127.0.0.1:8001, read-only, Ctrl-C to stop)
browse port="8001":
    datasette serve --immutable {{kit}}/index.db --host 127.0.0.1 --port {{port}}

# DuckDB SQL over every MAPPING.json + the 167 definitions (no SQL: list tables and views)
mapq *sql:
    @{{venv_py}} {{kit}}/mapq.py "$@"

# one PDF of a concept's docs + SVG diagrams into tools/agentkit/out/docs/<app>/ (gitignored)
docs app *args:
    @python3 {{kit}}/docs.py "$@"

# markdownlint + lychee (offline, local links) + shellcheck + ruff; report only
lint *paths:
    @{{kit}}/lint.sh "$@"

# hyperfine: from-scratch release build, plain cargo vs sccache (throwaway target dirs)
bench runs="2":
    @{{kit}}/bench.sh {{runs}}

# install or update the toolkit's CLI tools (user-local), then refresh VERSIONS.md
install:
    {{kit}}/install.sh && {{kit}}/versions.sh > {{kit}}/VERSIONS.md

# OP-JOURNEY core logic: test + clippy (-D warnings) for op-journey-core; `just opj export <dir>` is not a CLI yet (lib only)
opj *args:
    cargo test -p op-journey-core -p billing-core {{args}}
    cargo clippy -p op-journey-core -p billing-core --all-targets -- -D warnings
