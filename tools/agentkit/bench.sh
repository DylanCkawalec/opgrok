#!/usr/bin/env bash
# agentkit bench: hyperfine timing of a from-scratch release build of the workspace,
# plain cargo vs cargo with sccache (RUSTC_WRAPPER=sccache, warm local cache).
# Uses throwaway target dirs under /tmp so the shared target/ (other jobs) is never touched.
# Offline (--offline): no crate downloads. Usage: tools/agentkit/bench.sh [runs]   (default 2)
# Results: tools/agentkit/out/bench/{bench.md,bench.json,sccache-stats.txt} (gitignored).
set -uo pipefail
export PATH="$HOME/.local/bin:$PATH"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT" || exit 1
RUNS="${1:-2}"
OUT=tools/agentkit/out/bench; mkdir -p "$OUT"
T1=/tmp/agentkit-bench-plain T2=/tmp/agentkit-bench-sccache
for t in cargo hyperfine sccache; do command -v "$t" >/dev/null || { echo "missing $t (tools/agentkit/install.sh)"; exit 2; }; done
BUILD="cargo build --release --workspace --offline -q"
sccache --stop-server >/dev/null 2>&1 || true
sccache --start-server >/dev/null 2>&1 || true
sccache --zero-stats >/dev/null 2>&1 || true
echo "bench: $RUNS run(s) each; release build of $(cargo metadata --no-deps --format-version 1 --offline 2>/dev/null | jq '.workspace_members|length') workspace crates; $(nproc) CPUs"
hyperfine --style basic --runs "$RUNS" \
  --command-name "cargo (no cache)" --prepare "rm -rf $T1" "CARGO_TARGET_DIR=$T1 $BUILD" \
  --command-name "cargo + sccache (warm)" --prepare "rm -rf $T2" "CARGO_TARGET_DIR=$T2 RUSTC_WRAPPER=sccache $BUILD" \
  --warmup 1 --export-markdown "$OUT/bench.md" --export-json "$OUT/bench.json"
rc=$?
sccache --show-stats > "$OUT/sccache-stats.txt" 2>&1 || true
rm -rf "$T1" "$T2"
[[ $rc == 0 ]] || exit $rc
echo
cat "$OUT/bench.md"
jq -r '.results as $r | "speedup (mean, plain / sccache): \(($r[0].mean / $r[1].mean * 100 | round) / 100)x  (\($r[0].mean|.*10|round/10)s -> \($r[1].mean|.*10|round/10)s)"' "$OUT/bench.json"
grep -E "Compile requests|Cache hits|Cache misses|Cache hits rate" "$OUT/sccache-stats.txt" | head -6
