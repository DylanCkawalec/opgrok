#!/usr/bin/env bash
# Install the versioned git hooks from tools/hooks/ into this clone (.git/hooks/).
# Idempotent; an existing different hook is kept as <name>.local-backup.
set -euo pipefail
ROOT="$(git rev-parse --show-toplevel)"
HOOKS="$(git rev-parse --git-path hooks)"
mkdir -p "$HOOKS"
for h in "$ROOT"/tools/hooks/*; do
  n="$(basename "$h")"
  [[ "$n" == ._* ]] && continue
  dst="$HOOKS/$n"
  if [[ -e "$dst" ]] && ! cmp -s "$h" "$dst"; then cp "$dst" "$dst.local-backup"; fi
  install -m 0755 "$h" "$dst"
  echo "installed $n -> $dst"
done
