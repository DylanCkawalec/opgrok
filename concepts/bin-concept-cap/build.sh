#!/usr/bin/env bash
# bin-concept-cap: rebuild the concept from scratch, all local and deterministic. SYNTHETIC data.
#   grammar + catalogs + docs (python, stdlib) -> Mode 2 circuits -> derived table (re-pinned)
#   -> owner sources, feeds, intake, ERD, letter lines -> question token fixture
#   -> build (Mode 1 certificates, usefulness, sealed pack, letter, tamper, traces)
#   -> verify-pack -> S0 suite (ten generic Mode 2 circuits) -> question contract
#   -> preview + design/frames (headless Chrome, optional) -> APPENDIX parity check (read-only baseline)
# No model call, no network, no PCVC. Never writes to the APPENDIX baseline. Usage (repo root):
#   concepts/bin-concept-cap/build.sh [--baseline /path/to/APPENDIX] [--no-frames]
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
cargo build -q --release -p opgrok-concept-cap -p opgrok-mode2-runtime -p opgrok-mode4-verify
B=target/release
C=concepts/bin-concept-cap
O="$C/docs/out"
python3 "$C/inputs/make_definition.py"
"$B/bin-concept-cap" derive --concept "$C" --write
python3 "$C/inputs/make_inputs.py"
python3 "$C/inputs/make_catalogs.py"
"$B/bin-concept-cap" question-tokens --concept "$C"
python3 "$C/inputs/make_docs.py"
"$B/bin-concept-cap" build --concept "$C" --now "$NOW"
"$B/bin-concept-cap" verify-pack --concept "$C"
(cd "$C" && "$ROOT/$B/opgrok-m2" suite --docs docs --app cap --graph inputs/erd.graph.json \
   --letter inputs/letter.lines.json --sources inputs/sources --out-dir docs/out/mode2 > /dev/null)
echo "S0 suite: $(python3 -c "import json;s=json.load(open('$O/mode2/SUITE.json'));print(s['pass'],'of',s['total'],'circuits PASS')")"
"$B/opgrok-m2" question-conform --concept "$C"
python3 "$C/inputs/make_preview.py"
if [[ "$FRAMES" == 1 ]] && command -v google-chrome >/dev/null && python3 -c "import PIL" 2>/dev/null; then
  TMP="$(mktemp -d)"
  for n in 01-empty 02-filling 03-proposal 04-absence 05-ready 06-pack; do
    f="${n%%-*}"
    google-chrome --headless=new --no-sandbox --disable-gpu --hide-scrollbars --window-size=1440,900 \
      --virtual-time-budget=3000 --screenshot="$TMP/$n.png" "file://$ROOT/$O/preview/index.html?frame=$f" >/dev/null 2>&1 || true
    [[ -f "$TMP/$n.png" ]] && python3 -c "from PIL import Image; Image.open('$TMP/$n.png').convert('RGB').save('$C/docs/design/frames/$n.jpg', quality=85)"
  done
  rm -rf "$TMP"
fi
python3 "$C/inputs/zero_telemetry.py" "$O"   # wall-clock telemetry is not hashed; zero it so rebuilds are byte-identical
if [[ -n "$BASE" ]]; then
  "$B/opgrok-m4" verify "$C" --baseline "$BASE" || true
  python3 "$C/inputs/zero_telemetry.py" "$O/mode4"
else
  echo "APPENDIX parity check skipped: pass --baseline <APPENDIX> (read-only) or set SUPERGROK_BASELINE_DIR"
fi
echo "bin-concept-cap rebuilt"
