#!/usr/bin/env bash
# agentkit lint: markdownlint + lychee (offline: local links only) + shellcheck + ruff.
# Read-only; never edits a file. Usage (repo root): tools/agentkit/lint.sh [path ...]
#   default scope: top-level *.md, docs/, tools/, ops/, concepts/ (docs/out and target skipped)
# Exit 1 when any linter reports a problem; every linter still runs. Full logs in
# tools/agentkit/out/lint/ (gitignored).
# shellcheck disable=SC2015  # "test && ok || fail" is the intended report idiom
set -uo pipefail
export PATH="$HOME/.local/bin:$PATH"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT" || exit 1
OUT=tools/agentkit/out/lint; mkdir -p "$OUT"
if [[ $# -gt 0 ]]; then SCOPE=("$@"); else SCOPE=(*.md docs tools concepts ops); fi
mapfile -t MD < <(fdfind -t f -e md --no-ignore-vcs -E target -E node_modules -E out -E '._*' . "${SCOPE[@]}" 2>/dev/null | sort)
mapfile -t SH < <( { fdfind -t f -e sh -E target -E node_modules . "${SCOPE[@]}" 2>/dev/null; \
                     [[ -f tools/hooks/post-commit ]] && printf '%s\n' tools/hooks/post-commit; } | sort -u)
mapfile -t PY < <(fdfind -t f -e py -E target -E node_modules -E '._*' . tools ops plans/tools concepts/*/inputs 2>/dev/null | sort)
status=0; summary=()
note() { summary+=("$(printf '| %-17s | %-5s | %s |' "$1" "$2" "$3")"); [[ "$2" == ok ]] || status=1; }

if command -v markdownlint-cli2 >/dev/null; then
  markdownlint-cli2 --config tools/agentkit/markdownlint.jsonc "${MD[@]}" >"$OUT/markdownlint.log" 2>&1
  n=$(grep -cE '^[^ ]+:[0-9]+(:[0-9]+)? (error )?MD[0-9]+' "$OUT/markdownlint.log" || true)
  top=$(grep -oE ' MD[0-9]+/[a-z-]+' "$OUT/markdownlint.log" | sort | uniq -c | sort -rn | head -4 | awk '{printf "%s %s; ", $2, $1}')
  [[ "$n" == 0 ]] && note markdownlint ok "${#MD[@]} files, 0 problems" || note markdownlint FAIL "${#MD[@]} files, $n problems (top: ${top})"
else note markdownlint skip "not installed"; fi

if command -v lychee >/dev/null; then
  lychee --offline --no-progress --format compact --root-dir "$ROOT" "${MD[@]}" >"$OUT/lychee.log" 2>&1
  rc=$?
  errs=$(grep -oE '[0-9]+ Errors?' "$OUT/lychee.log" | tail -1 | grep -oE '[0-9]+' || echo "?")
  total=$(grep -oE '[0-9]+ Total' "$OUT/lychee.log" | tail -1 | grep -oE '[0-9]+' || echo "?")
  [[ $rc == 0 ]] && note "lychee --offline" ok "$total links checked, 0 broken" || note "lychee --offline" FAIL "$total links checked, $errs broken local links"
else note lychee skip "not installed"; fi

if command -v shellcheck >/dev/null; then
  shellcheck -f gcc "${SH[@]}" >"$OUT/shellcheck.log" 2>&1
  n=$(grep -cE ':[0-9]+:[0-9]+: (error|warning|note|style)' "$OUT/shellcheck.log" || true)
  e=$(grep -cE ': error:' "$OUT/shellcheck.log" || true); w=$(grep -cE ': warning:' "$OUT/shellcheck.log" || true)
  [[ "$n" == 0 ]] && note shellcheck ok "${#SH[@]} scripts, 0 findings" || note shellcheck FAIL "${#SH[@]} scripts, $n findings ($e error, $w warning)"
else note shellcheck skip "not installed"; fi

if command -v ruff >/dev/null; then
  ruff check --no-cache --config tools/agentkit/ruff.toml --output-format concise "${PY[@]}" 2>&1 | sed -E "s/\x1b\[[0-9;]*m//g" >"$OUT/ruff.log"
  rc=${PIPESTATUS[0]}
  n=$(grep -cE '^[^ ]+\.py:[0-9]+:[0-9]+:' "$OUT/ruff.log" || true)
  [[ $rc == 0 ]] && note ruff ok "${#PY[@]} files, 0 findings" || note ruff FAIL "${#PY[@]} files, $n findings"
else note ruff skip "not installed"; fi

echo "| Linter            | Result | Detail |"
echo "|---|---|---|"
printf '%s\n' "${summary[@]}"
echo "logs: $OUT/{markdownlint,lychee,shellcheck,ruff}.log"
exit $status
