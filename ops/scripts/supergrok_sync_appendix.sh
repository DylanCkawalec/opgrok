#!/usr/bin/env bash
# Copy the generated supergrok-tracn example store into the APPENDIX gateway (Mode 3
# staging ground + human view). Pure file copy + hashing; no network, no xAI.
#   usage: ops/scripts/supergrok_sync_appendix.sh <APPENDIX dir>
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APPX="${1:?usage: $0 <APPENDIX dir>}"
GW="$APPX/opgrok-gateway/docs"
PROTO="$APPX/m3-desk-not-seen/docs"
[ -d "$GW" ] || { echo "missing $GW (create the gateway folder first)" >&2; exit 1; }

rm -rf "$GW/out"
mkdir -p "$GW/out/inputs/desk" "$GW/out/inputs/oscillator" "$GW/out/inputs/feeds" "$GW/schemas"
cp -r "$ROOT/modes/examples/store" "$GW/out/store"
cp "$ROOT/modes/ROUTING.json" "$ROOT/ROADMAP.circuits.json" "$ROOT/ROADMAP.circuits.md" "$GW/out/"
cp "$ROOT/modes/schemas/"*.schema.json "$GW/schemas/"
cp "$ROOT/modes/examples/desk/graph.json" "$ROOT/modes/examples/desk/intake.json" "$GW/out/inputs/desk/"
cp "$ROOT/modes/examples/oscillator/graph.json" "$ROOT/modes/examples/oscillator/intake.json" "$GW/out/inputs/oscillator/"
cp "$ROOT/modes/mode1-feeds/feeds.json" "$GW/out/inputs/feeds/"
cp "$ROOT/modes/mode1-feeds/datasets/"*.csv "$GW/out/inputs/feeds/"

if [ -d "$PROTO" ]; then
  rm -rf "$PROTO/out"; mkdir -p "$PROTO/out"
  cp "$ROOT/modes/examples/desk/m3-request.json" "$ROOT/modes/examples/desk/m3-reply.replay.json" "$PROTO/out/"
  cp "$ROOT/modes/examples/store/predictions/"*.json "$PROTO/out/"
  for f in "$ROOT/modes/examples/store/envelopes/"m3.xai.predict-*.json; do cp "$f" "$PROTO/out/"; done
fi

python3 - "$ROOT" "$GW" <<'PY'
import hashlib, json, os, subprocess, sys
root, gw = sys.argv[1], sys.argv[2]
out = os.path.join(gw, "out")
def sha(p): return "sha256:" + hashlib.sha256(open(p, "rb").read()).hexdigest()
files = []
for d, _, fs in os.walk(out):
    for f in sorted(fs):
        p = os.path.join(d, f)
        files.append({"path": os.path.relpath(p, out), "sha256": sha(p), "bytes": os.path.getsize(p)})
files.sort(key=lambda x: x["path"])
routing = json.load(open(os.path.join(root, "modes/ROUTING.json")))
store = os.path.join(out, "store")
bins = {}
def add(b, kind, rid):
    k = b["name"]
    e = bins.setdefault(k, {"name": k, "mode": b["mode"], "builds": {}, "circuits": [], "crate": None, "produced": []})
    e["builds"].setdefault(f'{b["version"]}|{b["git_commit"]}|{b["content_hash"]}',
                           {"version": b["version"], "git_commit": b["git_commit"], "content_hash": b["content_hash"]})
    e["produced"].append({"kind": kind, "id": rid})
for sub, kind, key in (("certificates", "certificate", "certificate_id"), ("predictions", "prediction", "prediction_id")):
    for f in sorted(os.listdir(os.path.join(store, sub))):
        j = json.load(open(os.path.join(store, sub, f)))
        add(j["binary"], kind, j[key])
for c in routing["circuits"]:
    if c.get("binary") in bins:
        bins[c["binary"]]["circuits"].append({"id": c["id"], "command": c.get("command", "")})
        bins[c["binary"]]["crate"] = c.get("crate")
for b in bins.values():
    b["builds"] = list(b["builds"].values())
head = subprocess.run(["git", "-C", root, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
json.dump({"spec": "supergrok-tracn.binaries.v1", "source_repo_head": head, "binaries": sorted(bins.values(), key=lambda b: b["name"])},
          open(os.path.join(out, "binaries.json"), "w"), indent=2, sort_keys=True)
files.append({"path": "binaries.json", "sha256": sha(os.path.join(out, "binaries.json")), "bytes": os.path.getsize(os.path.join(out, "binaries.json"))})
json.dump({"spec": "supergrok-tracn.gateway-out.v1", "source_repo_head": head, "files": files},
          open(os.path.join(out, "manifest.json"), "w"), indent=2, sort_keys=True)
print(f"synced {len(files)} files into {out} (source HEAD {head[:12]})")
PY
