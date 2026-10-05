#!/usr/bin/env python3
"""recall.py: SQLite FTS5 full-text index over the project docs, and search on it.

  recall.py index            build/refresh tools/agentkit/index.db (gitignored)
  recall.py search "query" [-n 10] [--root opgrok|plans|supervision] [--kind md|json|py] [--json]

Corpus: every .md, .json and .py file under /workspace/bot/opgrok, /workspace/bot/plans and
/workspace/bot/supervision (PASS-LOGs, DECISIONS, SHIFT-LOGs and STATE included), skipping
.git, target, node_modules, __pycache__ and macOS ._* files. Files are split into chunks
(blank-line separated blocks, at most 40 lines), each stored with its first line number.
Refresh is incremental (size + mtime); deleted files are dropped. Deterministic order.
The query uses FTS5 syntax: words are ANDed, "exact phrase", OR, NOT, prefix*. Plain text is
quoted per word automatically when it contains FTS5 punctuation (e.g. docs/pcvc, G7).
Read-only on every indexed tree; writes only index.db. Standard library only.
"""
from __future__ import annotations

import argparse
import json
import re
import sqlite3
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from akcommon import BOT, HERE, walk  # noqa: E402

DB = HERE / "index.db"
ROOTS = {"opgrok": BOT / "opgrok", "plans": BOT / "plans", "supervision": BOT / "supervision"}
SUFFIXES = (".md", ".json", ".py")
MAX_BYTES = 4_000_000
CHUNK_MAX = 40


def connect() -> sqlite3.Connection:
    db = sqlite3.connect(DB)
    db.executescript("""
    CREATE TABLE IF NOT EXISTS files(path TEXT PRIMARY KEY, root TEXT, kind TEXT, size INT, mtime REAL, lines INT);
    CREATE VIRTUAL TABLE IF NOT EXISTS chunks USING fts5(
        text, path UNINDEXED, root UNINDEXED, kind UNINDEXED, line UNINDEXED, endline UNINDEXED,
        tokenize = "unicode61 tokenchars '_'");
    CREATE VIEW IF NOT EXISTS passlogs AS SELECT * FROM files WHERE path LIKE '%PASS-LOG%' OR path LIKE '%DECISIONS%' OR path LIKE '%SHIFT-LOG%';
    """)
    return db


def chunks(text: str):
    lines = text.split("\n")
    start, buf = 1, []
    for i, line in enumerate(lines, 1):
        if not buf:
            start = i
        if line.strip() == "" and buf:
            yield start, i - 1, "\n".join(buf)
            buf = []
            continue
        if line.strip() == "" and not buf:
            continue
        buf.append(line)
        if len(buf) >= CHUNK_MAX:
            yield start, i, "\n".join(buf)
            buf = []
    if buf:
        yield start, start + len(buf) - 1, "\n".join(buf)


def index() -> None:
    t0 = time.time()
    db = connect()
    known = {p: (s, m) for p, s, m in db.execute("SELECT path, size, mtime FROM files")}
    seen, added, skipped = set(), 0, 0
    for root, base in ROOTS.items():
        if not base.is_dir():
            continue
        for f in walk(base, SUFFIXES):
            if root == "opgrok" and "/opgrok/tools/agentkit/out/" in str(f):
                continue
            try:
                st = f.stat()
            except OSError:
                continue
            p = str(f)
            seen.add(p)
            if st.st_size > MAX_BYTES:
                skipped += 1
                continue
            if known.get(p) == (st.st_size, st.st_mtime):
                continue
            try:
                text = f.read_text(encoding="utf-8")
            except (UnicodeDecodeError, OSError):
                skipped += 1
                continue
            db.execute("DELETE FROM chunks WHERE path = ?", (p,))
            db.executemany("INSERT INTO chunks(text, path, root, kind, line, endline) VALUES (?,?,?,?,?,?)",
                           [(t, p, root, f.suffix[1:], a, b) for a, b, t in chunks(text)])
            db.execute("INSERT OR REPLACE INTO files VALUES (?,?,?,?,?,?)",
                       (p, root, f.suffix[1:], st.st_size, st.st_mtime, text.count("\n") + 1))
            added += 1
    gone = [p for p in known if p not in seen]
    for p in gone:
        db.execute("DELETE FROM chunks WHERE path = ?", (p,))
        db.execute("DELETE FROM files WHERE path = ?", (p,))
    db.commit()
    nf = db.execute("SELECT count(*) FROM files").fetchone()[0]
    nc = db.execute("SELECT count(*) FROM chunks").fetchone()[0]
    db.execute("INSERT INTO chunks(chunks) VALUES ('optimize')")
    db.commit()
    print(f"index.db: {nf} files, {nc} chunks ({added} (re)indexed, {len(gone)} removed, {skipped} skipped) "
          f"in {time.time() - t0:.1f}s -> {DB}")


def fts_query(q: str) -> str:
    """Pass FTS5 syntax through (quoted phrases, AND/OR/NOT/NEAR, parentheses, prefix*), and
    quote any other token that has punctuation (16/16, market-maps, docs/pcvc) so it is a phrase."""
    out = []
    for tok in re.findall(r'"[^"]*"|\(|\)|[^\s()]+', q):
        if tok.startswith('"') or tok in ("(", ")") or tok in ("AND", "OR", "NOT") or tok.startswith("NEAR"):
            out.append(tok)
        elif re.fullmatch(r"\w+\*?", tok):
            out.append(tok)
        else:
            out.append('"' + tok.replace('"', '""') + '"')
    return " ".join(out)


def search(q: str, n: int, root: str | None, kind: str | None, as_json: bool) -> int:
    if not DB.exists():
        print("no index yet: run `just index`", file=sys.stderr)
        return 2
    db = connect()
    where, args = ["chunks MATCH ?"], [fts_query(q)]
    if root:
        where.append("root = ?")
        args.append(root)
    if kind:
        where.append("kind = ?")
        args.append(kind)
    sql = (f"SELECT path, line, endline, text, snippet(chunks, 0, '[', ']', ' … ', 18), bm25(chunks) "
           f"FROM chunks WHERE {' AND '.join(where)} ORDER BY bm25(chunks), path, line LIMIT ?")
    try:
        rows = db.execute(sql, args + [n]).fetchall()
    except sqlite3.OperationalError as e:
        print(f"bad query {q!r}: {e}", file=sys.stderr)
        return 2
    terms = [t.strip('"*').lower() for t in re.findall(r'"[^"]+"|\S+', q) if t.upper() not in ("AND", "OR", "NOT")]
    hits = []
    for path, line, endline, text, snip, score in rows:
        exact = line  # first line inside the chunk that contains a query term
        for off, ln in enumerate(text.split("\n")):
            if any(t and t in ln.lower() for t in terms):
                exact = line + off
                break
        hits.append({"file": path, "line": exact, "chunk": [line, endline], "score": round(score, 3),
                     "snippet": " ".join(snip.split())})
    if as_json:
        print(json.dumps({"query": q, "hits": hits}, indent=2))
    else:
        for h in hits:
            print(f"{h['file']}:{h['line']}  ({h['score']})\n    {h['snippet'][:300]}")
        print(f"# {len(hits)} hit(s) for {q!r}")
    return 0 if hits else 1


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("index")
    s = sub.add_parser("search")
    s.add_argument("query", nargs="+")
    s.add_argument("-n", type=int, default=10)
    s.add_argument("--root", choices=sorted(ROOTS))
    s.add_argument("--kind", choices=["md", "json", "py"])
    s.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    if a.cmd == "index":
        index()
        return 0
    return search(" ".join(a.query), a.n, a.root, a.kind, a.json)


if __name__ == "__main__":
    sys.exit(main())
