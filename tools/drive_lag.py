#!/usr/bin/env python3
"""drive_lag.py: fail when a concept's Drive copy lags its tree.

For every concept folder under concepts/ that has a docs/ tree (the template is
skipped), stage the Drive layout exactly as `drive_sync_plan.py plan` does, but into a
throwaway temp dir (never <workspace>/drive-sync/<c>/stage, which a sync may be using),
and compare the fresh CHECKSUMS.sha256 sha256 with the one recorded as VERIFIED in
concepts/<c>/.drive-sync.json (`last_sync.checksums_sha256` with `verified` and
`complete` true).

    python3 tools/drive_lag.py [--repo DIR] [concept ...]

Prints one line per concept, `OK <c> ...` or `LAG <c> <reason>`, and exits 1 if any
concept lags (no record, sync not verified, or the tree changed since the verified
sync). `opgrok-mode-gate check` runs this as rule R16-drive-lag. Standard library
only; never touches Drive, the APPENDIX baseline or xAI. The fix for a LAG is a Drive
sync per tools/DRIVE-SYNC.md (plan -> upload -> record -> verify).
"""
from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import drive_sync_plan as dsp  # noqa: E402


def concepts(repo: Path) -> list[str]:
    out = []
    for d in sorted((repo / "concepts").iterdir()):
        if d.is_dir() and not d.name.startswith("._") and (d / "docs").is_dir() and not d.name.endswith("-template"):
            out.append(d.name)
    return out


def lag(repo: Path, c: str) -> tuple[bool, str]:
    rec_path = repo / "concepts" / c / dsp.RECORD_NAME
    if not rec_path.exists():
        return True, f"never synced (no {dsp.RECORD_NAME})"
    rec = json.loads(rec_path.read_text())
    ls = rec.get("last_sync") or {}
    want = ls.get("checksums_sha256")
    if not (ls.get("verified") and ls.get("complete") and want):
        return True, f"last sync not verified (time {ls.get('time_pt')}; run verify per tools/DRIVE-SYNC.md)"
    with tempfile.TemporaryDirectory(prefix=f"drive-lag-{c}-") as tmp:
        _, files = dsp.stage(repo, c, Path(tmp))
    have = files[dsp.CHECKSUMS]["sha256"]
    if have != want:
        changed = sorted(p for p, f in files.items() if p != dsp.CHECKSUMS and rec.get("files", {}).get(p, {}).get("sha256") != f["sha256"])
        gone = sorted(set(rec.get("files", {})) - set(files))
        return True, (f"tree changed since the verified sync at {ls.get('time_pt')}: CHECKSUMS sha256 {have[:12]} "
                      f"vs verified {want[:12]}; {len(changed)} changed/new, {len(gone)} gone"
                      + (f" (e.g. {', '.join(changed[:3])})" if changed else ""))
    return False, f"Drive matches the verified sync at {ls.get('time_pt')} (CHECKSUMS sha256 {want[:12]}, {ls.get('files_on_drive')} files)"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=str(HERE.parent))
    ap.add_argument("concept", nargs="*")
    a = ap.parse_args()
    repo = Path(a.repo).resolve()
    bad = 0
    for c in a.concept or concepts(repo):
        is_lag, why = lag(repo, c)
        bad += is_lag
        print(f"{'LAG' if is_lag else 'OK '} {c} {why}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
