#!/usr/bin/env python3
"""ship.py: one command from a finished concept to a verified Drive copy and a PASS-LOG line.

  ship.py <app> --dry-run                    print every step; run only read-only checks
  ship.py <app>                              steps 1-4, then stop for the Drive upload
  ship.py <app> --results results.tsv [--root-folder ID]      step 5 (record)
  ship.py <app> --drive-checksums /tmp/CHECKSUMS.drive [--drive-listing listing.tsv]  step 6 (verify)

Steps (commands taken from tools/DRIVE-SYNC.md, the opgrok-harness-health-check skill and
plans/SHIFT-LOG.md):
  1 commit-check   `git status --porcelain`: refuse when anything outside concepts/<c>/ is
                   dirty (macOS ._* files ignored), so the ship commit holds only this concept
  2 release build  `cargo build --release --workspace`
  3 fixed point    the concept's rebuild (concepts/<c>/build.sh --baseline <APPENDIX> --no-frames;
                   Desk: ops/scripts/supergrok_concepts.sh --baseline <APPENDIX> --no-frames;
                   other concepts: $SHIP_BUILD_CMD) repeated until two consecutive builds give a
                   byte-identical Drive CHECKSUMS.sha256 (staged with drive_sync_plan.py into a
                   temp dir), at most --max-builds
  4 plan           `python3 tools/drive_sync_plan.py plan <c>` -> MKDIR/CREATE/UPDATE lists.
                   A script cannot call the Drive MCP tools: an agent with Drive access uploads
                   (DRIVE-SYNC.md step 2), writes results.tsv, then resumes with --results.
  5 record         `python3 tools/drive_sync_plan.py record <c> --results results.tsv`
  6 verify         `python3 tools/drive_sync_plan.py verify <c> --drive-checksums <file>`
  7 report         gates (tools/agentkit/gates.py) and a suggested PASS-LOG row, plus the
                   commit / SHIFT-LOG commands. It prints them; it never edits PASS-LOG.
The APPENDIX baseline is only ever passed as a read-only --baseline. No Drive call, no AI.
--dry-run executes only: git status, gates (read-only) and a plan staged into a temp dir.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gates as gatesmod  # noqa: E402
from akcommon import APPENDIX, REPO, now_pt, resolve, slug  # noqa: E402

DSP = "tools/drive_sync_plan.py"


def say(s=""):
    print(s, flush=True)


def sh(cmd: list[str], dry: bool, check: bool = True, quiet: bool = False) -> tuple[int, str]:
    line = " ".join(shlex.quote(x) for x in cmd)
    if dry:
        say(f"  [dry-run] would run: {line}")
        return 0, ""
    say(f"  $ {line}")
    p = subprocess.run(cmd, cwd=REPO, capture_output=True, text=True)
    out = (p.stdout or "") + (p.stderr or "")
    if not quiet:
        for x in out.rstrip().splitlines()[-15:]:
            say(f"    {x}")
    if check and p.returncode != 0:
        sys.exit(f"ship: step failed (exit {p.returncode}): {line}")
    return p.returncode, out


def dirty_outside(concept: str) -> list[str]:
    p = subprocess.run(["git", "status", "--porcelain"], cwd=REPO, capture_output=True, text=True)
    bad = []
    for line in p.stdout.splitlines():
        path = line[3:].split(" -> ")[-1].strip('"')
        if Path(path).name.startswith("._"):
            continue
        if not path.startswith(f"concepts/{concept}/"):
            bad.append(line)
    return bad


def build_cmd(concept: str) -> list[str] | None:
    if os.environ.get("SHIP_BUILD_CMD"):
        return shlex.split(os.environ["SHIP_BUILD_CMD"])
    if (REPO / "concepts" / concept / "build.sh").is_file():
        return [f"concepts/{concept}/build.sh", "--baseline", str(APPENDIX), "--no-frames"]
    if concept == "bin-concept-desk":
        return ["ops/scripts/supergrok_concepts.sh", "--baseline", str(APPENDIX), "--no-frames"]
    return None


def checksums_sha(concept: str) -> str:
    with tempfile.TemporaryDirectory(prefix="ship-stage-") as td:
        subprocess.run(["python3", DSP, "--stage-dir", td, "stage", concept], cwd=REPO,
                       capture_output=True, text=True, check=True)
        return hashlib.sha256((Path(td) / "stage/CHECKSUMS.sha256").read_bytes()).hexdigest()


def gate_summary(concept: str) -> tuple[str, dict]:
    rep = gatesmod.evaluate([concept], with_mode_gate=False)["concepts"][0]
    cells = ", ".join(f"{k} {rep['gates'][k]['status']}" for k in gatesmod.GATES)
    return cells, rep


def report(concept: str, notes: list[str]) -> None:
    cells, rep = gate_summary(concept)
    head = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=REPO, capture_output=True, text=True).stdout.strip()
    say("\n== 7 report")
    say(f"  gates: {cells}; judges {rep['judges']['status']}; Drive sync {rep['driveSync']['status']}")
    say(f"  counts toward the 25: {'YES' if rep['counts'] else 'NO, failed: ' + '; '.join(rep['countsFailed'])}")
    say("  suggested PASS-LOG row (review it, then add it to concepts/%s/docs/PASS-LOG.md yourself):" % concept)
    say(f"  | {now_pt().replace(' PT', '')} (PT) | Ship via `just ship {slug(concept)}`: {'; '.join(notes)}. "
        f"Gates (tools/agentkit/gates.py): {cells}. | committed `{head}` |")
    say("  then: git add concepts/%s/.drive-sync.json concepts/%s/docs/PASS-LOG.md && git commit -m \"drive: %s re-sync (VERIFY PASS)\"" % (concept, concept, slug(concept)))
    say("  and log the row in plans/SHIFT-LOG.md (time PT, files, CHECKSUMS lines, CHECKSUMS sha256, verify result).")


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("app")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--max-builds", type=int, default=4)
    ap.add_argument("--results")
    ap.add_argument("--root-folder")
    ap.add_argument("--drive-checksums")
    ap.add_argument("--drive-listing")
    a = ap.parse_args(argv)
    c = resolve(a.app)
    dry = a.dry_run
    say(f"# ship {c} ({now_pt()}){'  DRY RUN: nothing is built, staged in the repo, uploaded or recorded' if dry else ''}")

    if a.results or a.drive_checksums:  # resume after the agent's Drive upload
        notes = []
        if a.results:
            say("\n== 5 record")
            cmd = ["python3", DSP, "record", c, "--results", a.results] + (["--root-folder", a.root_folder] if a.root_folder else [])
            sh(cmd, dry)
            notes.append(f"Drive record from {Path(a.results).name}")
        if a.drive_checksums:
            say("\n== 6 verify")
            cmd = ["python3", DSP, "verify", c, "--drive-checksums", a.drive_checksums] + (
                ["--drive-listing", a.drive_listing] if a.drive_listing else [])
            sh(cmd, dry)
            notes.append(f"Drive VERIFY PASS {now_pt()} (CHECKSUMS sha256 {checksums_sha(c)[:12]})")
        report(c, notes)
        return 0

    say("\n== 1 commit-check (only this concept may be dirty)")
    bad = dirty_outside(c)
    if bad:
        say(f"  {'WOULD REFUSE' if dry else 'REFUSED'}: {len(bad)} path(s) dirty outside concepts/{c}/, e.g.:")
        for x in bad[:8]:
            say(f"    {x}")
        if not dry:
            say("  commit or stash them first (ship stages only this concept)")
            return 1
    else:
        say("  ok: the tree is clean outside the concept")

    say("\n== 2 release build")
    sh(["cargo", "build", "--release", "--workspace"], dry, quiet=True)

    say(f"\n== 3 rebuild to a fixed point (two consecutive builds with identical CHECKSUMS, max {a.max_builds})")
    bc = build_cmd(c)
    if bc is None:
        say(f"  no rebuild command for {c} (no build.sh): set SHIP_BUILD_CMD='<cmd>' to ship it")
        if not dry:
            return 1
    else:
        current = checksums_sha(c)
        say(f"  current tree CHECKSUMS sha256 {current[:12]} (staged into a temp dir)")
        if dry:
            sh(bc, True)
            say("  [dry-run] would stage with `python3 tools/drive_sync_plan.py --stage-dir <tmp> stage "
                f"{c}` after each build and stop when two consecutive CHECKSUMS sha256 are equal")
        else:
            prev, n = None, 0
            while n < a.max_builds:
                n += 1
                sh(bc, False, quiet=True)
                cur = checksums_sha(c)
                say(f"  build {n}: CHECKSUMS sha256 {cur[:12]}")
                if cur == prev:
                    say(f"  fixed point after {n} builds")
                    break
                prev = cur
            else:
                sys.exit(f"ship: no fixed point after {a.max_builds} builds (outputs keep changing)")

    say("\n== 4 Drive plan")
    if dry:
        with tempfile.TemporaryDirectory(prefix="ship-plan-") as td:
            say(f"  (dry run: plan staged into {td}, not <workspace>/drive-sync/{c}; the record is not touched)")
            _, out = sh(["python3", DSP, "--stage-dir", td, "plan", c], False, check=False, quiet=True)
            for x in [ln for ln in out.splitlines() if ln.startswith("#")]:
                say(f"    {x}")
        sh(["python3", DSP, "plan", c], True)
    else:
        code, out = sh(["python3", DSP, "plan", c, "--check"], False, check=False, quiet=True)
        for x in [ln for ln in out.splitlines() if ln.startswith("#")]:
            say(f"    {x}")
        if code == 0:
            say("  nothing to upload: Drive already matches this tree (drive_lag OK)")
            report(c, ["release build OK", "rebuilt to a fixed point", "Drive already up to date"])
            return 0
    say("\n== 4b upload (agent with the Drive connector; a script cannot do this step)")
    say(f"  follow tools/DRIVE-SYNC.md step 2 for <workspace>/drive-sync/{c}/plan.json: MKDIR -> create_folder,")
    say("  CREATE/UPDATE -> UploadFile from the stage dir (trash a stale copy only after its hash is proven old),")
    say("  CHECKSUMS.sha256 last; write results.tsv lines '<relpath>\\t<drive id>' (folders as '<dir>/\\t<id>').")
    say("\n== 5/6 resume after the upload")
    say(f"  just ship {slug(c)} --results results.tsv            # record (complete=false until verify)")
    say(f"  just ship {slug(c)} --drive-checksums /tmp/CHECKSUMS.drive [--drive-listing listing.tsv]   # verify + PASS-LOG line")
    if dry:
        sh(["python3", DSP, "record", c, "--results", "results.tsv"], True)
        sh(["python3", DSP, "verify", c, "--drive-checksums", "/tmp/CHECKSUMS.drive"], True)
        report(c, ["dry run only (no build, no upload)"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
