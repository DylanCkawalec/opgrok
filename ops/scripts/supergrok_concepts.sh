#!/usr/bin/env bash
# supergrok-tracn: rebuild every bin-concept and the oscillator example from scratch.
#   Mode 3 (replay of a recorded fixture; no network, no xAI on Linux)
#   -> bin-concept-desk build (Mode 1 certificates + Mode 2 usefulness + sealed pack)
#   -> design/frames from the concept preview (headless Chrome, optional)
#   -> ROADMAP.circuits.md -> mode gate -> APPENDIX parity check (only with a read-only baseline)
# Never writes to the APPENDIX baseline. Usage:
#   ops/scripts/supergrok_concepts.sh [--baseline /path/to/APPENDIX] [--no-frames]
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
BASE="${SUPERGROK_BASELINE_DIR:-}"
FRAMES=1
while [[ $# -gt 0 ]]; do
  case "$1" in
    --baseline) BASE="$2"; shift 2 ;;
    --no-frames) FRAMES=0; shift ;;
    *) echo "unknown arg $1" >&2; exit 1 ;;
  esac
done
NOW="2026-10-03T20:00:00-07:00"
cargo build -q
B=target/debug
C=concepts/bin-concept-desk
O="$C/docs/out"
rm -rf "$O/certificates" "$O/envelopes" "$O/runs" "$O/usefulness" "$O/predictions" "$O/tamper" "$O/mode4" \
       "$O/INDEX.json" "$O/TRACE.txt" "$O/graph.json" "$O/graph-rag.json" "$O/letter.pdf" "$O/CERTIFICATE.json"
mkdir -p "$O/runs"

# Mode 3, structure only: parse the hand-written replay fixture; record the dry-run request body.
"$B/opgrok-m3" predict --request "$C/inputs/m3-request.json" --store "$O" --replay "$C/inputs/m3-reply.replay.json" --now "$NOW"
"$B/opgrok-m3" predict --request "$C/inputs/m3-request.json" --store "$O" --dry-run > "$O/runs/m3-dry-run-body.request.json"

"$B/bin-concept-desk" build --concept "$C" --now "$NOW"
"$B/bin-concept-desk" verify-pack --concept "$C"

if [[ "$FRAMES" == 1 ]] && command -v google-chrome >/dev/null && python3 -c "import PIL" 2>/dev/null; then
  PORT=8765
  python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$C/docs" >/dev/null 2>&1 &
  SRV=$!
  trap 'kill $SRV 2>/dev/null || true' EXIT
  sleep 1
  TMP="$(mktemp -d)"
  names=(01-empty 02-filling 03-proposal 04-absence 05-ready 06-pack)
  for n in "${names[@]}"; do
    f="${n%%-*}"
    google-chrome --headless=new --no-sandbox --disable-gpu --hide-scrollbars --window-size=1280,720 \
      --virtual-time-budget=4000 --screenshot="$TMP/$n.png" "http://127.0.0.1:$PORT/out/preview/index.html?frame=$f" >/dev/null 2>&1
    python3 -c "from PIL import Image; Image.open('$TMP/$n.png').convert('RGB').save('$C/docs/design/frames/$n.jpg', quality=85)"
  done
  rm -rf "$TMP"
  kill $SRV 2>/dev/null || true
  trap - EXIT
fi

# Oscillator example (Mode 1 over Mode 2 simulation), outside any concept.
X=modes/examples/oscillator
rm -rf "$X/out"
mkdir -p "$X/out/usefulness"
"$B/opgrok-m1" certify --intake "$X/intake.json" --manifest "$X/feeds.json" --store "$X/out" --now "$NOW"
"$B/opgrok-m2" usefulness --graph "$X/graph.json" --store "$X/out" --out "$X/out/usefulness/supergrok.sandbox.oscillator.json"

"$B/opgrok-mode-gate" roadmap-md
"$B/opgrok-mode-gate" check

if [[ -n "$BASE" ]]; then
  # The APPENDIX parity check reads the baseline and writes only $O/mode4/.
  "$B/opgrok-m4" verify "$C" --baseline "$BASE" || true
else
  echo "APPENDIX parity check skipped: pass --baseline <APPENDIX> (read-only) or set SUPERGROK_BASELINE_DIR"
fi
echo "concepts rebuilt"
