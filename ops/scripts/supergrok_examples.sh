#!/usr/bin/env bash
# supergrok-tracn: regenerate the end-to-end example store from scratch.
#   intake digest -> opgrok-m1 certify (+ Mode 2 calls) -> certificates
#   Mode 3 request -> opgrok-m3 predict --replay (no network) -> generated prediction
#   opgrok-m2 usefulness -> per-app-graph metric -> ROADMAP.circuits.md
# No network, no API key. Run from anywhere inside the repo.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
cargo build -q -p opgrok-mode1-feeds -p opgrok-mode2-runtime -p opgrok-mode3-xai -p opgrok-mode-gate
B=target/debug
S=modes/examples/store
M=modes/mode1-feeds/feeds.json
rm -rf "$S"
mkdir -p "$S/usefulness" "$S/runs"

"$B/opgrok-m1" certify --intake modes/examples/desk/intake.json --manifest "$M" --store "$S"
"$B/opgrok-m1" certify --intake modes/examples/oscillator/intake.json --manifest "$M" --store "$S"
"$B/opgrok-m3" predict --request modes/examples/desk/m3-request.json --store "$S" --replay modes/examples/desk/m3-reply.replay.json
"$B/opgrok-m3" predict --request modes/examples/desk/m3-request.json --store "$S" --dry-run > "$S/runs/m3-dry-run-body.json"
"$B/opgrok-m1" index --store "$S"

"$B/opgrok-m2" graph-check --graph modes/examples/desk/graph.json --out "$S/runs/m2.graph.validate.desk.json"
"$B/opgrok-m2" simulate --out "$S/runs/m2.sim.oscillator.default.json"
"$B/opgrok-m2" usefulness --graph modes/examples/desk/graph.json --store "$S" --out "$S/usefulness/tracn.desk.json"
"$B/opgrok-m2" usefulness --graph modes/examples/oscillator/graph.json --store "$S" --out "$S/usefulness/supergrok.sandbox.oscillator.json"

CERT_C4=$(python3 -c "import json;print([c['id'] for c in json.load(open('$S/INDEX.json'))['certificates'] if c['claim_id']=='desk.c4.graph-sound'][0])")
PRED=$(python3 -c "import json;print(json.load(open('$S/INDEX.json'))['predictions'][0]['id'])")
{
  echo "\$ opgrok-m1 trace $CERT_C4 --store $S"; "$B/opgrok-m1" trace "$CERT_C4" --store "$S"; echo
  echo "\$ opgrok-m1 trace n.measure --store $S"; "$B/opgrok-m1" trace n.measure --store "$S"; echo
  echo "\$ opgrok-m1 trace n.gap --store $S"; "$B/opgrok-m1" trace n.gap --store "$S"; echo
  echo "\$ opgrok-m1 trace $PRED --store $S"; "$B/opgrok-m1" trace "$PRED" --store "$S"
} > "$S/TRACE.example.txt"

"$B/opgrok-mode-gate" roadmap-md
"$B/opgrok-mode-gate" check
echo "examples regenerated in $S"
