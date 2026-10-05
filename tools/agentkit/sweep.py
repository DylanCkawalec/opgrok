#!/usr/bin/env python3
"""sweep.py: DoD G7 naming sweep for one concept (dry run by default).

Rules (supervision/standards/NAMING.md, DEFINITION-OF-DONE.md G7):
  bare-mode4   "Mode 4" not preceded by "PCVC " is forbidden ANYWHERE in the concept
               (prose, code spans, fences, JSON, Rust, Python, generated outputs).
               Prose hits in .md/.txt are auto-fixable; the rest are manual.
               "PCVC Mode 4" and "APPENDIX parity READY" are fine.
  prose-pcvc   lowercase "pcvc" in PROSE of a Markdown file is forbidden. In prose the term
               must be "PCVC" or "PCVC-tagged" (so "helper (pcvc-tagged)" in prose is a hit).
               Lowercase is allowed only inside inline code spans, fenced code and
               identifiers: paths (docs/pcvc/, pcvc/mode4), keys and names joined by "_",
               "." or ":" or camelCase (pcvc_impact, pcvcSavedWrites, pcvc.* tables,
               origin:pcvc), quoted JSON keys/tags ("pcvc"), link destinations, URLs and
               front-matter tags. JSON, code and every non-Markdown file are never checked
               for this rule (they are machine text).

Markdown-aware: a small CommonMark-style scanner tracks ``` / ~~~ fences (length and
char must match to close), inline code spans (backtick runs of equal length), link
destinations, autolinks and bare URLs, and YAML front matter. Known limit: indented
(4-space) code blocks are treated as prose, and a code span cannot span lines.

Usage:
  sweep.py <app> [--fix] [--json] [--check] [--no-out]
    <app>      update | bin-concept-update | a path to a file or folder
    --fix      rewrite PROSE hits in .md/.txt files in place (prints a diff per change).
               JSON, Rust, Python and every other file type are never auto-fixed, and
               nothing inside code spans or fences is touched.
    --check    exit 1 when any hit remains (for gates / CI)
    --no-out   skip docs/out/ (generated outputs)
Without --fix it is a dry run: file:line:col  rule  where  fixable  excerpt.
"""
from __future__ import annotations

import argparse
import difflib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from akcommon import REPO, rel, resolve, walk  # noqa: E402

TEXT_SUFFIXES = {".md", ".markdown", ".txt", ".json", ".jsonc", ".rs", ".py", ".sh", ".toml", ".yaml", ".yml",
                 ".html", ".htm", ".css", ".js", ".mjs", ".ts", ".vue", ".csv", ".tsv", ".tla", ".lean", ".sql",
                 ".mmd", ".d2", ".dot", ".gv", ".svg", ".xml", ".jsonl", ".ini", ".cfg"}
MD_SUFFIXES = {".md", ".markdown"}
FIXABLE_SUFFIXES = {".md", ".markdown", ".txt"}  # never .json / .rs / .py (or any other code/data)

MODE4 = re.compile(r"(?<!PCVC )\bMode\s+4\b")
# lowercase whole-word pcvc that is NOT part of an identifier/path/tag
PCVC = re.compile(r"""(?<![\w/.:#"'`@])pcvc(?![\w/"'`]|\.(?:\w|\*(?!\*))|:\w)""")
URL = re.compile(r"(?:https?|file|ftp)://\S+|www\.\S+")
FENCE = re.compile(r"^( {0,3})(`{3,}|~{3,})(.*)$")


def _code_spans(line: str) -> list[tuple[int, int]]:
    """[start, end) ranges of inline code spans, link destinations, autolinks and URLs."""
    spans: list[tuple[int, int]] = []
    i, n = 0, len(line)
    while i < n:
        if line[i] == "\\" and i + 1 < n:
            i += 2
            continue
        if line[i] == "`":
            j = i
            while j < n and line[j] == "`":
                j += 1
            run = j - i
            k = j
            close = -1
            while k < n:
                if line[k] == "`":
                    m = k
                    while m < n and line[m] == "`":
                        m += 1
                    if m - k == run:
                        close = m
                        break
                    k = m
                else:
                    k += 1
            if close < 0:  # unmatched run is literal text
                i = j
                continue
            spans.append((i, close))
            i = close
            continue
        i += 1
    # link destinations ](...), autolinks <...>, bare URLs
    for m in re.finditer(r"\]\(([^)\s]*)(?:\s+\"[^\"]*\")?\)", line):
        spans.append((m.start(1), m.end(1)))
    for m in re.finditer(r"<(?:[a-z]+:|/|\./|\.\./)[^>\s]*>", line):
        spans.append((m.start(), m.end()))
    for m in URL.finditer(line):
        spans.append((m.start(), m.end()))
    return spans


def md_line_kinds(lines: list[str]):
    """Yield (lineno, line, in_fence, code_spans, is_frontmatter_machine) per line."""
    fence: tuple[str, int] | None = None
    front = bool(lines) and lines[0].rstrip() == "---"
    for no, line in enumerate(lines, 1):
        if front:
            if no > 1 and line.rstrip() in ("---", "..."):
                front = False
                yield no, line, True, [], True
                continue
            key = line.split(":", 1)[0].strip()
            machine = no == 1 or key in {"tags", "references", "doc_id", "layer", "status", "id", "aliases"}
            yield no, line, False, [] if not machine else [(0, len(line))], machine
            continue
        m = FENCE.match(line)
        if fence is None and m:
            fence = (m.group(2)[0], len(m.group(2)))
            yield no, line, True, [], False
            continue
        if fence is not None:
            if m and m.group(2)[0] == fence[0] and len(m.group(2)) >= fence[1] and not m.group(3).strip():
                fence = None
            yield no, line, True, [], False
            continue
        yield no, line, False, _code_spans(line), False


def _inside(pos: int, spans) -> bool:
    return any(a <= pos < b for a, b in spans)


def scan_file(path: Path) -> list[dict]:
    hits: list[dict] = []
    try:
        text = path.read_text(encoding="utf-8")
    except (UnicodeDecodeError, OSError):
        return hits
    lines = text.split("\n")
    suffix = path.suffix.lower()
    is_md = suffix in MD_SUFFIXES
    generated = "/docs/out/" in str(path)
    fix_ok = suffix in FIXABLE_SUFFIXES and not generated
    if is_md:
        for no, line, in_fence, spans, _machine in md_line_kinds(lines):
            for m in MODE4.finditer(line):
                code = in_fence or _inside(m.start(), spans)
                hits.append(_hit(path, no, m.start(), "bare-mode4", "code" if code else "prose", fix_ok and not code, line, generated))
            if in_fence:
                continue
            for m in PCVC.finditer(line):
                if _inside(m.start(), spans):
                    continue
                hits.append(_hit(path, no, m.start(), "prose-pcvc", "prose", fix_ok, line, generated))
    else:
        for no, line in enumerate(lines, 1):
            for m in MODE4.finditer(line):
                where = "prose" if suffix == ".txt" else "code/data"
                hits.append(_hit(path, no, m.start(), "bare-mode4", where, fix_ok, line, generated))
    return hits


def _hit(path, no, col, rule, where, fixable, line, generated):
    hint = ""
    if generated:
        hint = "generated output: fix the generator, then rebuild"
    elif not fixable:
        hint = "manual (code span, fence or non-Markdown file)"
    return {"file": rel(path), "line": no, "col": col + 1, "rule": rule, "where": where,
            "fixable": fixable, "hint": hint, "text": line.strip()[:200]}


def targets(arg: str) -> list[Path]:
    p = Path(arg)
    if p.exists() and not (REPO / "concepts" / p.name).is_dir():
        return [p.resolve()]
    return [REPO / "concepts" / resolve(arg)]


def sweep(arg: str, include_out: bool = True) -> list[dict]:
    hits: list[dict] = []
    for root in targets(arg):
        for f in walk(root):
            if f.suffix.lower() not in TEXT_SUFFIXES:
                continue
            if not include_out and "/docs/out/" in str(f):
                continue
            hits.extend(scan_file(f))
    return hits


# ---------------------------------------------------------------- --fix (prose only, .md/.txt only)
MODE4_FIXES = [
    (re.compile(r"(?<!PCVC )\bMode\s+4\s+NOT READY\b"), "APPENDIX parity NOT READY"),
    (re.compile(r"(?<!PCVC )\bMode\s+4\s+READY\b"), "APPENDIX parity READY"),
    (re.compile(r"(?<!PCVC )\bMode\s+4\s+readiness\b"), "APPENDIX parity readiness"),
    (re.compile(r"(?<!PCVC )\bMode\s+4\s+(report|check|checks|verifier|verify|run)\b"), r"APPENDIX parity \1"),
    (re.compile(r"(?<!PCVC )\bMode\s+4\s+(?=[IQ]\d)"), "parity check "),
    (re.compile(r"(?<=\b[Tt]he )Mode\s+4\b"), "APPENDIX parity check"),
    (re.compile(r"(?<!PCVC )\bMode\s+4\b"), "the APPENDIX parity check"),
]
PCVC_FIXES = [  # prose only; the diff is printed so a human can review every rewrite
    (re.compile(r"""(?<![\w/.:#"'`@])pcvc-"""), "PCVC-"),
    (re.compile(r"""(?<![\w/.:#"'`@])pcvc (?=(?:lookups?|points?|helpers?|coverage|fields?|blocks?|tags?|"""
                r"""generative|routes?|sources?)\b)"""), "PCVC-tagged "),
    (PCVC, "PCVC"),
]


def _fix_segment(seg: str) -> str:
    for rx, rep in MODE4_FIXES:
        seg = rx.sub(rep, seg)
    for rx, rep in PCVC_FIXES:
        seg = rx.sub(rep, seg)
    return seg


def fix_line(line: str, spans, allow_pcvc: bool = True) -> str:
    """Rewrite only the prose parts of a line (outside code spans / links / URLs)."""
    spans = sorted(spans)
    out, pos = [], 0
    for a, b in spans + [(len(line), len(line))]:
        if a < pos:
            a = pos
        if a > pos:
            out.append(_fix_segment(line[pos:a]) if allow_pcvc else _fix_mode4(line[pos:a]))
        out.append(line[a:b])
        pos = max(pos, b)
    return "".join(out)


def _fix_mode4(seg: str) -> str:
    for rx, rep in MODE4_FIXES:
        seg = rx.sub(rep, seg)
    return seg


def fix_file(path: Path) -> tuple[int, str]:
    suffix = path.suffix.lower()
    if suffix not in FIXABLE_SUFFIXES or "/docs/out/" in str(path):
        return 0, ""
    text = path.read_text(encoding="utf-8")
    lines = text.split("\n")
    new = list(lines)
    if suffix in MD_SUFFIXES:
        for no, line, in_fence, spans, machine in md_line_kinds(lines):
            if in_fence or machine:
                continue
            new[no - 1] = fix_line(line, spans)
    else:  # .txt: whole file is prose for Mode 4; pcvc rule is Markdown-only
        new = [_fix_mode4(x) for x in lines]
    changed = sum(1 for a, b in zip(lines, new, strict=True) if a != b)
    if changed:
        diff = "".join(difflib.unified_diff([x + "\n" for x in lines], [x + "\n" for x in new],
                                            rel(path), rel(path) + " (fixed)", n=0))
        path.write_text("\n".join(new), encoding="utf-8")
        return changed, diff
    return 0, ""


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("app")
    ap.add_argument("--fix", action="store_true")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--no-out", action="store_true", help="skip docs/out/ (generated outputs)")
    a = ap.parse_args(argv)
    if a.fix:
        files = sorted({REPO / h["file"] if not Path(h["file"]).is_absolute() else Path(h["file"])
                        for h in sweep(a.app, not a.no_out) if h["fixable"]})
        total = 0
        for f in files:
            n, diff = fix_file(f)
            if n:
                total += n
                print(diff, end="")
        print(f"# fixed {total} line(s) in {len(files)} file(s); re-scanning")
    hits = sweep(a.app, not a.no_out)
    if a.json:
        print(json.dumps({"target": a.app, "hits": hits, "summary": summarize(hits)}, indent=2))
    else:
        for h in hits:
            print(f"{h['file']}:{h['line']}:{h['col']}  {h['rule']:<10}  {h['where']:<9}  "
                  f"{'fixable' if h['fixable'] else 'manual ':<7}  {h['text'][:120]}")
        s = summarize(hits)
        print(f"# {'fix' if a.fix else 'dry run'}: {a.app}: {s['total']} hit(s): bare-mode4 {s['bare-mode4']}, "
              f"prose-pcvc {s['prose-pcvc']} | fixable {s['fixable']}, manual {s['manual']} | "
              f"{s['files']} file(s); generated (docs/out) {s['generated']}")
    return 1 if (a.check and hits) else 0


def summarize(hits: list[dict]) -> dict:
    return {
        "total": len(hits),
        "bare-mode4": sum(h["rule"] == "bare-mode4" for h in hits),
        "prose-pcvc": sum(h["rule"] == "prose-pcvc" for h in hits),
        "fixable": sum(h["fixable"] for h in hits),
        "manual": sum(not h["fixable"] for h in hits),
        "files": len({h["file"] for h in hits}),
        "generated": sum("/docs/out/" in h["file"] for h in hits),
    }


if __name__ == "__main__":
    sys.exit(main())
