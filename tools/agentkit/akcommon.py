"""Shared helpers for the agentkit tools (standard library only).

Paths, concept-name resolution, PT time, and a deterministic file walker.
Nothing in agentkit calls an AI model, a paid API, Google Drive or the Mac.
"""
from __future__ import annotations

import datetime as dt
import os
import subprocess
from pathlib import Path
from zoneinfo import ZoneInfo

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent  # /workspace/bot/opgrok
BOT = REPO.parent  # /workspace/bot
STANDARDS = Path(os.environ.get("AGENTKIT_STANDARDS", BOT / "supervision/standards"))
APPENDIX = Path(os.environ.get("AGENTKIT_APPENDIX", BOT / "APPENDIX-baseline/APPENDIX"))  # read-only, never written
PT = ZoneInfo("America/Los_Angeles")
OUT = HERE / "out"  # gitignored
SKIP_DIRS = {".git", "target", "node_modules", "__pycache__", ".venv", "venv", ".vale-cache"}


def now_pt() -> str:
    return dt.datetime.now(PT).strftime("%Y-%m-%d %H:%M PT")


def concepts() -> list[str]:
    """Every concept folder with a docs/ tree, template excluded, sorted."""
    out = []
    for d in sorted((REPO / "concepts").iterdir()):
        if d.is_dir() and d.name.startswith("bin-concept-") and not d.name.endswith("-template") and (d / "docs").is_dir():
            out.append(d.name)
    return out


def resolve(app: str) -> str:
    """'update' | 'bin-concept-update' | 'concepts/bin-concept-update' -> 'bin-concept-update'."""
    name = Path(app.rstrip("/")).name
    if not name.startswith("bin-concept-"):
        name = "bin-concept-" + name
    if not (REPO / "concepts" / name).is_dir():
        known = ", ".join(c.removeprefix("bin-concept-") for c in concepts())
        raise SystemExit(f"unknown concept '{app}' (known: {known})")
    return name


def slug(concept: str) -> str:
    return concept.removeprefix("bin-concept-")


def walk(root: Path, suffixes: tuple[str, ...] | None = None):
    """Deterministic walk (sorted), skipping build/VCS dirs and macOS ._* files."""
    root = Path(root)
    if root.is_file():
        yield root
        return
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS and not d.startswith("._"))
        for f in sorted(filenames):
            if f.startswith("._") or f == ".DS_Store":
                continue
            p = Path(dirpath) / f
            if suffixes is None or p.suffix.lower() in suffixes:
                yield p


def run(cmd: list[str], cwd: Path | None = None, timeout: int = 600) -> tuple[int, str]:
    """Run a command, return (exit code, combined output). Never raises on failure."""
    try:
        p = subprocess.run(cmd, cwd=cwd or REPO, capture_output=True, text=True, timeout=timeout)
        return p.returncode, (p.stdout or "") + (p.stderr or "")
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


def rel(p: Path) -> str:
    try:
        return str(Path(p).resolve().relative_to(REPO))
    except ValueError:
        return str(p)
