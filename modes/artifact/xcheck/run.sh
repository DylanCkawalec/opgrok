#!/usr/bin/env bash
# Canonical-JSON cross-check: opgrok Rust canonical_json + sha256 vs room-kernel/src/hash.ts.
# 1. regenerate cases, 2. transpile the read-only hash.ts copy to a temp dir (never written in place),
# 3. produce expected.json under node (V8, the gateway runtime) and confirm bun (JSC) agrees,
# 4. run the Rust test that compares byte-for-byte.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; root="$(cd "$here/../../.." && pwd)"
src="${HASH_TS:-/workspace/bot/supervision/standards/_source/room-kernel-src/hash.ts}"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
python3 "$here/make_cases.py" concepts/bin-concept-update/docs/out/graph.json concepts/bin-concept-update/docs/out/CERTIFICATE.json concepts/bin-concept-update/docs/out/probe-resolution.json concepts/bin-concept-update/docs/schemas/kpi.catalog.json
bun build "$src" --target node --format esm --outfile "$tmp/hash.mjs" >/dev/null
node "$here/reference.mjs" "$tmp/hash.mjs" "$src" > "$here/../tests/fixtures/canonical/expected.json"
bun "$here/reference.mjs" "$tmp/hash.mjs" "$src" > "$tmp/expected.bun.json"
python3 - "$here/../tests/fixtures/canonical/expected.json" "$tmp/expected.bun.json" <<'PY'
import json,sys
a,b=(json.load(open(p))['results'] for p in sys.argv[1:])
assert [x['sha256'] for x in a]==[x['sha256'] for x in b], 'node and bun disagree'
print(f'reference: {len(a)} cases, node == bun')
PY
cd "$root" && cargo test -q -p opgrok-circuit-artifact --test canonical_xcheck -- --nocapture
