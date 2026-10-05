#!/usr/bin/env bash
# bin-concept-update: rebuild the concept from scratch, all local and deterministic.
#   synthetic inputs (python, stdlib) -> Mode 2 derived tables (re-pinned)
#   -> Mode 3 replay (hand-written fixture; no network, no xAI on Linux)
#   -> build (Mode 1 certificates, packet, LP roll-up, usefulness, sealed pack, preview)
#   -> smoke (happy, contradiction, unacked, gap) -> S0 suite (ten generic Mode 2 circuits) -> design/frames (headless Chrome, optional)
#   -> APPENDIX parity check (only with a read-only baseline; writes only docs/out/mode4/)
# Never writes to the APPENDIX baseline. Usage (from the repo root):
#   concepts/bin-concept-update/build.sh [--baseline /path/to/APPENDIX] [--no-frames]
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
cargo build -q -p opgrok-concept-update -p opgrok-mode2-runtime -p opgrok-mode3-xai -p opgrok-mode4-verify
B=target/debug
C=concepts/bin-concept-update
O="$C/docs/out"
python3 "$C/inputs/make_catalogs.py"
python3 "$C/inputs/make_schemas.py"
python3 "$C/inputs/make_inputs.py"
python3 "$C/inputs/make_erd_md.py" --check   # design/ERD.md is generated from the grammar; drift fails the build
python3 "$C/inputs/make_questions.py"        # question-callback catalog + answer schemas + token fixture, from the face
python3 "$C/inputs/check_questions.py"       # axioms 1-5, routes in openapi.yaml, entities in the grammar (stand-in for m2.question.conform)
for s in "$C/inputs" "$C/inputs/scenarios/happy" "$C/inputs/scenarios/unacked" "$C/inputs/scenarios/gap" "$C/inputs/scenarios/monthly" "$C/inputs/scenarios/restated"; do
  "$B/bin-concept-update" derive --scenario "$s" --write
done
rm -rf "$O/predictions" "$O/envelopes" "$O/mode4"
mkdir -p "$O/runs"
"$B/opgrok-m3" predict --request "$C/inputs/m3-request.json" --store "$O" --replay "$C/inputs/m3-reply.replay.json" --now "$NOW"
"$B/bin-concept-update" build --concept "$C" --now "$NOW"
"$B/opgrok-m3" predict --request "$C/inputs/m3-request.json" --store "$O" --dry-run > "$O/runs/m3-dry-run-body.request.json"
"$B/bin-concept-update" smoke --concept "$C" --now "$NOW"
"$B/bin-concept-update" verify-pack --concept "$C"
# JSON Schemas (draft 2020-12): room intake, packet, Questions, Asks, narrative, LP roll-up, STOP, KPI catalog
PYJS="${PYTHON_JSONSCHEMA:-}"
for cand in python3 "$ROOT/.venv/bin/python"; do
  [[ -z "$PYJS" ]] && [[ -x "$(command -v "$cand" 2>/dev/null)" ]] && "$cand" -c "import jsonschema" 2>/dev/null && PYJS="$cand" || true
done
if [[ -n "$PYJS" ]]; then "$PYJS" "$C/inputs/validate_schemas.py"; "$PYJS" modes/schemas/tools/validate_question_callback.py "$C/docs/schemas/questions.catalog.json"; else echo "validate_schemas: skipped (no python with jsonschema; set PYTHON_JSONSCHEMA)"; fi
# the ten generic S0 Mode 2 circuits on Update's own definition + ERD + letter lines + pinned note bytes (all must PASS)
(cd "$C" && "$ROOT/$B/opgrok-m2" suite --docs docs --app update --graph inputs/erd.graph.json \
   --letter inputs/letter.lines.json --sources inputs/sources --out-dir docs/out/mode2 > /dev/null)
echo "S0 suite: $(python3 -c "import json;s=json.load(open('$O/mode2/SUITE.json'));print(s['pass'],'of',s['total'],'circuits PASS')")"

if [[ "$FRAMES" == 1 ]] && command -v google-chrome >/dev/null && python3 -c "import PIL" 2>/dev/null; then
  TMP="$(mktemp -d)"
  for n in 01-empty 02-filling 03-proposal 04-absence 05-ready 06-pack; do
    f="${n%%-*}"
    google-chrome --headless=new --no-sandbox --disable-gpu --hide-scrollbars --window-size=1280,860 \
      --virtual-time-budget=3000 --screenshot="$TMP/$n.png" "file://$ROOT/$O/preview/index.html?frame=$f" >/dev/null 2>&1 || true
    [[ -f "$TMP/$n.png" ]] && python3 -c "from PIL import Image; Image.open('$TMP/$n.png').convert('RGB').save('$C/docs/design/frames/$n.jpg', quality=85)"
  done
  rm -rf "$TMP"
fi

if [[ -n "$BASE" ]]; then
  "$B/opgrok-m4" verify "$C" --baseline "$BASE" || true
else
  echo "APPENDIX parity check skipped: pass --baseline <APPENDIX> (read-only) or set SUPERGROK_BASELINE_DIR"
fi
echo "bin-concept-update rebuilt"
