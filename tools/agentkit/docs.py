#!/usr/bin/env python3
"""docs.py: compile one concept's docs into a single PDF and render its diagrams to SVG.

  docs.py <app> [--out DIR] [--no-pdf]

Writes ONLY to tools/agentkit/out/docs/<app>/ (gitignored) or --out (e.g. /tmp/...), never
into the concept tree:
  <app>.pdf          every concept doc in reading order (docs/README, PRD, MASTER, then the
                     other docs/*.md, design/, schemas/, pcvc/), front matter stripped,
                     pandoc (gfm -> typst) + typst compile
  combined.md        the exact Markdown that went into the PDF
  diagrams/*.svg     mermaid fences and *.mmd files (mmdc, headless Chrome), ```d2 fences and
                     *.d2 files (d2), ```dot fences and *.dot/*.gv files (graphviz), plus
                     grammar.svg: node kinds and verbs drawn from docs/pcvc/MAPPING.json (graphviz)
  build.log          every command and its exit code
Mermaid fences are replaced in the PDF by their rendered SVG. A renderer that is missing
or fails is logged and skipped; the PDF still builds. No network, no AI.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from akcommon import HERE, OUT, REPO, now_pt, resolve, slug, walk  # noqa: E402

ENV = dict(os.environ, PATH=f"{Path.home()}/.local/bin:{os.environ.get('PATH', '')}")
FIRST = ["README.md", "PRD.md", "MASTER.md", "BRIEFING.md", "CONCEPT.md"]
FENCE = re.compile(r"^(`{3,}|~{3,})\s*(mermaid|d2|dot|graphviz)\s*$")
MAINFONT = "DejaVu Sans"


class Log:
    def __init__(self, path: Path):
        self.f = path.open("w", encoding="utf-8")

    def run(self, cmd: list[str], **kw) -> bool:
        try:
            p = subprocess.run(cmd, capture_output=True, text=True, env=ENV, timeout=180, **kw)
            code, out = p.returncode, (p.stdout + p.stderr).strip()
        except (OSError, subprocess.TimeoutExpired) as e:
            code, out = 127, str(e)
        self.f.write(f"$ {' '.join(cmd)}\n[exit {code}] {out[-2000:]}\n\n")
        return code == 0

    def note(self, s: str):
        self.f.write(s + "\n")


def ordered_docs(docs: Path) -> list[Path]:
    top = sorted(p for p in docs.glob("*.md") if not p.name.startswith("._"))
    first = [docs / n for n in FIRST if (docs / n).is_file()]
    rest = [p for p in top if p not in first]
    sub = []
    for d in ("design", "schemas", "pcvc"):
        if (docs / d).is_dir():
            sub += [p for p in walk(docs / d, (".md",))]
    other = [p for p in walk(docs, (".md",)) if p not in first + rest + sub and "/out/" not in str(p)]
    return first + rest + sub + other


def strip_front(text: str) -> str:
    if text.startswith("---\n"):
        end = text.find("\n---", 4)
        if end > 0:
            return text[text.find("\n", end + 1) + 1:]
    return text


def render(kind: str, src: str, dst: Path, log: Log) -> bool:
    tmp = dst.with_suffix("." + {"mermaid": "mmd", "d2": "d2", "dot": "dot", "graphviz": "dot"}[kind])
    tmp.write_text(src, encoding="utf-8")
    if kind == "mermaid":
        return shutil.which("mmdc", path=ENV["PATH"]) is not None and log.run(
            ["mmdc", "-q", "-p", str(HERE / "puppeteer.json"), "-c", str(HERE / "mermaid.json"), "-i", str(tmp), "-o", str(dst)])
    if kind == "d2":
        return log.run(["d2", "--layout=dagre", str(tmp), str(dst)])
    return log.run(["dot", "-Tsvg", str(tmp), "-o", str(dst)])


def grammar_dot(mapping: Path) -> str | None:
    if not mapping.is_file():
        return None
    m = json.loads(mapping.read_text())
    lines = ["digraph grammar {", '  rankdir=LR; node [shape=box, style="rounded,filled", fillcolor="#eef3fb", fontname="DejaVu Sans"];',
             '  edge [fontname="DejaVu Sans", fontsize=9];', f'  label="{m["concept"].get("appId")} graph grammar (from MAPPING.json)"; labelloc=t;']
    for n in m.get("nodes", []):
        cls = n.get("entity_intelligence_definition", "")
        color = "#fde2e2" if cls == "new" else "#eeeeee" if cls == "private-only" else "#e2f5e6"
        lines.append(f'  "{n["kind"]}" [fillcolor="{color}", tooltip="{cls}"];')
    for r in m.get("relations", []):
        ends = re.split(r"\s+to\s+", str(r.get("ends", "")), maxsplit=1)
        if len(ends) == 2:
            for a in ends[0].split("|"):
                for b in ends[1].split("|"):
                    lines.append(f'  "{a.strip()}" -> "{b.strip()}" [label="{r["verb"]}"];')
    lines.append("}")
    return "\n".join(lines)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("app")
    ap.add_argument("--out")
    ap.add_argument("--no-pdf", action="store_true")
    a = ap.parse_args(argv)
    concept = resolve(a.app)
    c = REPO / "concepts" / concept
    out = Path(a.out).resolve() if a.out else OUT / "docs" / slug(concept)
    if str(out).startswith(str(c.resolve())):
        sys.exit("refusing to write inside the concept tree")
    diag = out / "diagrams"
    shutil.rmtree(out, ignore_errors=True)
    diag.mkdir(parents=True)
    log = Log(out / "build.log")
    log.note(f"# docs {concept} at {now_pt()}")
    docs = ordered_docs(c / "docs")
    parts = [f"---\ntitle: \"{concept}: concept docs\"\nsubtitle: \"compiled by tools/agentkit/docs.py, {now_pt()}\"\n---\n"]
    counts = {"mermaid": 0, "d2": 0, "dot": 0, "failed": 0}
    for f in docs:
        relp = f.relative_to(c)
        body = strip_front(f.read_text(encoding="utf-8"))
        lines, new, i = body.split("\n"), [], 0
        while i < len(lines):
            m = FENCE.match(lines[i])
            if m:
                fence, kind = m.group(1), m.group(2)
                j = i + 1
                while j < len(lines) and not lines[j].startswith(fence):
                    j += 1
                src = "\n".join(lines[i + 1:j])
                key = "dot" if kind == "graphviz" else kind
                counts[key] += 1
                name = f"{str(relp).replace('/', '_').removesuffix('.md')}-{counts[key]}-{key}.svg"
                if render(kind, src, diag / name, log):
                    new.append(f"![{relp} diagram {counts[key]}](diagrams/{name}){{width=100%}}")
                else:
                    counts["failed"] += 1
                    new += lines[i:j + 1]
                i = j + 1
                continue
            new.append(lines[i])
            i += 1
        # demote headings one level so every file is a chapter under its own title
        parts.append(f"\n\n# {relp}\n\n" + "\n".join(re.sub(r"^(#{1,5}) ", r"#\1 ", x) for x in new))
    # standalone diagram files anywhere in the concept (crate/inputs included)
    for f in walk(c, (".mmd", ".d2", ".dot", ".gv")):
        kind = {".mmd": "mermaid", ".d2": "d2", ".dot": "dot", ".gv": "dot"}[f.suffix]
        counts[kind if kind != "mermaid" else "mermaid"] += 1
        if not render(kind, f.read_text(encoding="utf-8"), diag / (str(f.relative_to(c)).replace("/", "_") + ".svg"), log):
            counts["failed"] += 1
    g = grammar_dot(c / "docs/pcvc/MAPPING.json")
    if g and render("dot", g, diag / "grammar.svg", log):
        parts.insert(1, "\n\n# Graph grammar (from docs/pcvc/MAPPING.json)\n\n![grammar](diagrams/grammar.svg){width=100%}\n")
    combined = out / "combined.md"
    combined.write_text("\n".join(parts), encoding="utf-8")
    for p in diag.glob("*"):
        if p.suffix != ".svg":
            p.unlink()
    pdf = out / f"{slug(concept)}.pdf"
    ok = True
    if not a.no_pdf:
        typ = out / f"{slug(concept)}.typ"
        ok = log.run(["pandoc", str(combined), "-f", "gfm+yaml_metadata_block+attributes", "-t", "typst", "-s",
                      "--toc", "-V", f"mainfont={MAINFONT}", "-V", "papersize=us-letter", "-o", str(typ)], cwd=out)
        if ok:  # pandoc 3.1 typst writer: a wrapped line starting with "/ " parses as a term list
            t = typ.read_text(encoding="utf-8")
            typ.write_text(re.sub(r"(?m)^(\s*)/ ", r"\1\\/ ", t), encoding="utf-8")
        ok = ok and log.run(["typst", "compile", "--root", str(out), str(typ), str(pdf)], cwd=out)
        if typ.exists():
            typ.unlink()
    svgs = sorted(diag.glob("*.svg"))
    print(f"docs {concept}: {len(docs)} Markdown files -> {pdf if ok and not a.no_pdf else '(no PDF)'}"
          f"{f' ({pdf.stat().st_size // 1024} KiB)' if ok and pdf.exists() else ''}")
    print(f"diagrams: {len(svgs)} SVG in {diag} (mermaid {counts['mermaid']}, d2 {counts['d2']}, dot {counts['dot']} "
          f"+ grammar; {counts['failed']} failed) | log {out / 'build.log'}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
