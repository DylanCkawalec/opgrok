"""countrule.py: the "counts toward the 25" rule, shared by gates.py and ship.py.

A concept counts only when all three hold:
  1. gates   G1-G8 all PASS from evidence (gates.py)
  2. judges  docs/JUDGES.md exists, is not a scaffold stub, and its LAST "## Run" block gives
             a "pass" verdict for all four judges (Thesis, Investor, Focus and clarity, Logic and
             contract) with no open blocking finding (a finding row whose Status starts with
             "open" and is not marked "non-blocking"), and the Verdict says all four pass
  3. drive   tools/drive_lag.py reports OK for the concept AND the record's last verified
             CHECKSUMS sha256 (last_sync.checksums_sha256, verified and complete) equals the
             sha256 of a CHECKSUMS.sha256 freshly staged from the current tree
Read-only: staging goes to a temp dir; nothing in the repo or on Drive is touched.
"""
from __future__ import annotations

import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path

from akcommon import REPO

JUDGES = [("Thesis", r"thesis"), ("Investor", r"investor"), ("Focus and clarity", r"focus"),
          ("Logic and contract", r"logic")]


def judges(concept: str, path: Path | None = None) -> dict:
    f = path or REPO / "concepts" / concept / "docs/JUDGES.md"
    if not f.is_file():
        return {"status": "FAIL", "evidence": "docs/JUDGES.md missing (no judge panel run)", "verdicts": {}}
    text = f.read_text(encoding="utf-8")
    if re.search(r"SCAFFOLD-STUB|TODO-fill", text):
        return {"status": "FAIL", "evidence": "JUDGES.md is still the scaffold stub (SCAFFOLD-STUB / TODO-fill)", "verdicts": {}}
    runs = [m.start() for m in re.finditer(r"^## Run\b", text, re.M)]
    if not runs:
        return {"status": "FAIL", "evidence": "JUDGES.md has no '## Run' block", "verdicts": {}}
    block = text[runs[-1]:]
    run_title = block.split("\n", 1)[0].removeprefix("## ").strip()
    verdicts: dict[str, str] = {}
    for line in block.splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if len(cells) < 2:
            continue
        for name, rx in JUDGES:
            if name not in verdicts and re.match(rf"\**{rx}", cells[0], re.I) and re.search(r"pass|fail", cells[1], re.I):
                v = cells[1].lower()
                verdicts[name] = "pass" if re.match(r"\**pass\b", v) and "fail" not in v else (
                    "fail" if re.match(r"\**fail\b", v) else "unclear")
    blocking = []
    for line in block.splitlines():
        if line.startswith("|") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip("|").split("|")]
            status = cells[-1].lower() if cells else ""
            if re.fullmatch(r"\**[A-Z]{1,2}\d+\**", cells[0]) and status.startswith("open") and "non-blocking" not in line.lower():
                blocking.append(cells[0])
    verdict_ok = bool(re.search(r"All four pass:\s*\**yes\b", block, re.I))
    missing = [n for n, _ in JUDGES if verdicts.get(n) != "pass"]
    ev = f"{run_title}: " + ", ".join(f"{n.split()[0]} {verdicts.get(n, 'missing')}" for n, _ in JUDGES)
    if blocking:
        ev += f"; open blocking findings: {', '.join(blocking[:6])}"
    if not verdict_ok:
        ev += "; Verdict line does not say 'All four pass: yes'"
    ok = not missing and not blocking and verdict_ok
    return {"status": "PASS" if ok else "FAIL", "evidence": ev, "verdicts": verdicts, "blocking": blocking}


def staged_checksums_sha(concept: str) -> str | None:
    with tempfile.TemporaryDirectory(prefix="countrule-stage-") as td:
        p = subprocess.run(["python3", "tools/drive_sync_plan.py", "--stage-dir", td, "stage", concept],
                           cwd=REPO, capture_output=True, text=True)
        f = Path(td) / "stage/CHECKSUMS.sha256"
        if p.returncode != 0 or not f.is_file():
            return None
        return hashlib.sha256(f.read_bytes()).hexdigest()


def drive(concept: str, lag_line: str | None) -> dict:
    rec_f = REPO / "concepts" / concept / ".drive-sync.json"
    lag_ok = bool(lag_line) and lag_line.startswith("OK")
    if not rec_f.is_file():
        return {"status": "FAIL", "evidence": "never synced (no .drive-sync.json)"}
    last = json.loads(rec_f.read_text()).get("last_sync") or {}
    verified = last.get("verified") is True and last.get("complete") is True
    rec_sha = last.get("checksums_sha256") or ""
    local = staged_checksums_sha(concept) or ""
    match = bool(rec_sha) and rec_sha == local
    ev = (f"drive_lag {'OK' if lag_ok else 'LAG'}; last verified {last.get('verified_pt', '-')} CHECKSUMS {rec_sha[:12] or '-'}"
          f" vs local {local[:12] or '-'} ({'match' if match else 'differ'})")
    if not verified:
        ev += "; last sync not verified/complete"
    if lag_line and not lag_ok:
        ev += f"; {lag_line.split(':', 1)[-1].strip()[:140]}"
    return {"status": "PASS" if (lag_ok and verified and match) else "FAIL", "evidence": ev}


def counts(gates: dict, judge: dict, drv: dict) -> tuple[bool, list[str]]:
    why = []
    bad = [k for k, v in gates.items() if v["status"] != "PASS"]
    if bad:
        why.append("G1–G8 (" + ", ".join(f"{k} {gates[k]['status']}" for k in bad) + ")")
    if judge["status"] != "PASS":
        why.append(f"judges ({judge['evidence']})")
    if drv["status"] != "PASS":
        why.append(f"Drive ({drv['evidence']})")
    return not why, why
