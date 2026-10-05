#!/usr/bin/env python3
"""mapq.py: DuckDB SQL over every concept MAPPING and the 167 Entity Intelligence definitions.

  mapq.py "SELECT * FROM coverage"      run SQL, print a Markdown table (or --json / --csv)
  mapq.py                               list the tables and views with their row counts

Sources (read-only):
  concepts/*/docs/pcvc/MAPPING.json (template excluded)
  supervision/standards/_source/tracn-api-contracts-pcvc/entity-intelligence-configuration.v1.json
      (the 167 definitions; the same file tools/check_mapping.py reads)
  .../product-research-configuration.v2.json (executableRequirement per definition)
  check_mapping.py --json per MAPPING (coverage of node kinds, verbs, properties)

Tables: definitions, mapping_rows (one row per node / relation / property / value_map entry),
        mappings (one row per concept), check_coverage
Views:  coverage (per app), new_definitions (rows naming 'new'), definition_usage (per real
        definition: apps and row count), unused_definitions (of the 167, used by no app),
        non_executable_used, research_feeds, private_only, pg18_targets
Runs in memory (nothing is written). Needs the duckdb Python package (agentkit venv).
"""
from __future__ import annotations

import argparse
import csv
import io
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from akcommon import REPO, STANDARDS, concepts, run, slug  # noqa: E402

try:
    import duckdb
except ImportError:  # pragma: no cover
    sys.exit("mapq needs duckdb: run it with ~/.local/share/agentkit/venv/bin/python (tools/agentkit/install.sh)")

SRC = STANDARDS / "_source/tracn-api-contracts-pcvc"

VIEWS = {
    "coverage": """
        SELECT m.app,
               count(*) FILTER (WHERE r.row_type = 'node')      AS nodes,
               count(*) FILTER (WHERE r.row_type = 'relation')  AS relations,
               count(*) FILTER (WHERE r.row_type = 'property')  AS properties,
               count(*) FILTER (WHERE r.row_type <> 'value_map' AND r.def_class = 'real')         AS real_defs,
               count(*) FILTER (WHERE r.row_type <> 'value_map' AND r.def_class = 'new')          AS new_defs,
               count(*) FILTER (WHERE r.row_type <> 'value_map' AND r.def_class = 'private-only') AS private_only,
               count(*) FILTER (WHERE r.row_type = 'value_map' AND r.def_class = 'new')           AS new_in_value_maps,
               count(DISTINCT r.definition) FILTER (WHERE r.def_class = 'real')                   AS distinct_real_incl_value_maps,
               count(*) FILTER (WHERE r.feeds_research)                                           AS feeds_research,
               any_value(c.nodes_pct) AS nodes_pct, any_value(c.relations_pct) AS relations_pct,
               any_value(c.properties_pct) AS properties_pct, any_value(c.check) AS check_mapping
        FROM mappings m JOIN mapping_rows r USING (app) LEFT JOIN check_coverage c USING (app)
        GROUP BY m.app ORDER BY m.app""",
    "new_definitions": """
        SELECT app, row_type, key, structural_class, notes FROM mapping_rows
        WHERE def_class = 'new' ORDER BY app, row_type, key""",
    "definition_usage": """
        SELECT d.id, d.label, d.executable, list(DISTINCT r.app ORDER BY r.app) AS apps, count(*) AS rows
        FROM mapping_rows r JOIN definitions d ON d.id = r.definition
        GROUP BY d.id, d.label, d.executable ORDER BY rows DESC, d.id""",
    "unused_definitions": """
        SELECT d.id, d.label, d.section, d.executable FROM definitions d
        WHERE d.id NOT IN (SELECT definition FROM mapping_rows WHERE def_class = 'real') ORDER BY d.id""",
    "non_executable_used": """
        SELECT r.app, r.row_type, r.key, d.id, r.feeds FROM mapping_rows r JOIN definitions d ON d.id = r.definition
        WHERE NOT d.executable ORDER BY r.app, r.key""",
    "research_feeds": """
        SELECT app, row_type, key, definition, feeds FROM mapping_rows WHERE feeds_research ORDER BY app, key""",
    "private_only": """
        SELECT app, row_type, key, must_not_cross FROM mapping_rows WHERE def_class = 'private-only' ORDER BY app, key""",
    "pg18_targets": """
        SELECT app, pg18_status, pg18_table, count(*) AS rows FROM mapping_rows
        WHERE row_type <> 'value_map' GROUP BY ALL ORDER BY app, rows DESC""",
}


def load(con) -> None:
    cat = json.loads((SRC / "entity-intelligence-configuration.v1.json").read_text())["catalogue"]
    execu = {d["id"]: d["executableRequirement"] for d in
             json.loads((SRC / "product-research-configuration.v2.json").read_text())["resultDefinitions"]}
    con.execute("""CREATE TABLE definitions(id TEXT PRIMARY KEY, version INT, label TEXT, section TEXT,
        subsection TEXT, semantic_kind TEXT, structural_classes TEXT[], value_shape TEXT, cardinality TEXT,
        gap_tier TEXT, privacy_policy TEXT, evidence TEXT, body_hash TEXT, executable BOOLEAN)""")
    con.executemany("INSERT INTO definitions VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)", [
        (d["id"], d["version"], d["label"], d.get("sourceSection"), d.get("sourceSubsection"),
         d.get("semanticObjectKind"), d.get("applicableStructuralClasses") or [], d.get("valueShape"),
         d.get("cardinality"), d.get("gapTier"), d.get("privacyPolicy"), d.get("evidenceExpectation"),
         d["bodyHash"], bool(execu.get(d["id"], False))) for d in cat["definitions"]])
    con.execute("""CREATE TABLE mappings(app TEXT, concept TEXT, app_id TEXT, mapped_at TEXT, path TEXT,
        concept_memory_schema TEXT, concept_dev_branch TEXT)""")
    con.execute("""CREATE TABLE mapping_rows(app TEXT, row_type TEXT, key TEXT, structural_class TEXT,
        definition TEXT, def_class TEXT, definition_version INT, feeds TEXT[], feeds_research BOOLEAN,
        must_not_cross BOOLEAN, pg18_status TEXT, pg18_table TEXT, memory_schema TEXT, dev_branch TEXT, notes TEXT)""")
    con.execute("""CREATE TABLE check_coverage(app TEXT, "check" TEXT, nodes_pct DOUBLE, relations_pct DOUBLE,
        properties_pct DOUBLE, errors INT, warnings INT)""")
    for c in concepts():
        f = REPO / "concepts" / c / "docs/pcvc/MAPPING.json"
        if not f.is_file():
            continue
        m = json.loads(f.read_text())
        app = slug(c)
        top = m.get("pcvc_impact") or {}
        con.execute("INSERT INTO mappings VALUES (?,?,?,?,?,?,?)", (app, c, m["concept"].get("appId"),
                    m["concept"].get("mappedAt"), str(f.relative_to(REPO)), top.get("memory_schema"), top.get("dev_branch")))
        rows = []
        for t, key_fn, items in (("node", lambda e: e.get("kind"), m.get("nodes", [])),
                                 ("relation", lambda e: f"{e.get('verb')} ({e.get('ends')})", m.get("relations", [])),
                                 ("property", lambda e: f"{e.get('owner')}.{e.get('name')}", m.get("properties", []))):
            for e in items:
                rows.append(row(app, t, key_fn(e), e, e.get("entity_intelligence_definition")))
                for val, did in (e.get("value_map") or {}).items():
                    rows.append(row(app, "value_map", f"{key_fn(e)}={val}", e, did))
        con.executemany("INSERT INTO mapping_rows VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)", rows)
        code, out = run(["python3", str(STANDARDS / "check_mapping.py"), str(f), "--json"])
        try:
            rep = json.loads(out[out.index("{"):])
            cov = rep.get("coverage") or {}
            con.execute("INSERT INTO check_coverage VALUES (?,?,?,?,?,?,?)", (app, "PASS" if rep.get("ok") else "FAIL",
                        cov.get("nodes", {}).get("pct"), cov.get("relations", {}).get("pct"),
                        cov.get("properties", {}).get("pct"), len(rep.get("errors", [])), len(rep.get("warnings", []))))
        except ValueError:
            con.execute("INSERT INTO check_coverage VALUES (?, 'ERROR', NULL, NULL, NULL, NULL, NULL)", (app,))
    for name, sql in VIEWS.items():
        con.execute(f"CREATE VIEW {name} AS {sql}")


def row(app, t, key, e, did):
    did = did or ""
    cls = "new" if did == "new" else "private-only" if did == "private-only" else "real"
    feeds = e.get("feeds") or []
    pg = e.get("pg18_target") or {}
    imp = e.get("pcvc_impact") or {}
    mnc = (e.get("must_not_cross_boundary") or {}).get("value")
    return (app, t, key, e.get("structural_class"), did, cls,
            e.get("definition_version") if t != "value_map" else None, feeds,
            any(x in ("goal_research", "enrichment_gap", "research_search") for x in feeds), mnc,
            pg.get("status"), pg.get("table"), imp.get("memory_schema"), imp.get("dev_branch"), e.get("notes"))


def md_table(cols, rows, limit=200) -> str:
    def cell(v):
        s = "" if v is None else (", ".join(map(str, v)) if isinstance(v, list) else str(v))
        return s.replace("|", "/").replace("\n", " ")[:120]
    out = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    out += ["| " + " | ".join(cell(v) for v in r) + " |" for r in rows[:limit]]
    if len(rows) > limit:
        out.append(f"\n({len(rows) - limit} more rows; add LIMIT or use --csv)")
    return "\n".join(out)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("sql", nargs="*")
    g = ap.add_mutually_exclusive_group()
    g.add_argument("--json", action="store_true")
    g.add_argument("--csv", action="store_true")
    a = ap.parse_args(argv)
    con = duckdb.connect(":memory:")
    load(con)
    sql = " ".join(a.sql).strip()
    if not sql:
        objs = con.execute("SELECT table_name, table_type FROM information_schema.tables ORDER BY table_type, table_name").fetchall()
        print("| name | type | rows |\n|---|---|---|")
        for n, t in objs:
            print(f"| {n} | {'view' if t == 'VIEW' else 'table'} | {con.execute(f'SELECT count(*) FROM {n}').fetchone()[0]} |")
        print('\nexample: just mapq "SELECT * FROM coverage"')
        return 0
    if sql.split()[0].lower() in VIEWS or sql.split()[0].lower() in ("definitions", "mapping_rows", "mappings", "check_coverage"):
        sql = f"SELECT * FROM {sql}"  # shorthand: `just mapq coverage`
    try:
        cur = con.execute(sql)
    except duckdb.Error as e:
        print(f"SQL error: {e}", file=sys.stderr)
        return 2
    cols = [d[0] for d in cur.description]
    rows = cur.fetchall()
    if a.json:
        print(json.dumps([dict(zip(cols, r, strict=True)) for r in rows], indent=2, default=str))
    elif a.csv:
        buf = io.StringIO()
        w = csv.writer(buf)
        w.writerow(cols)
        w.writerows(rows)
        print(buf.getvalue(), end="")
    else:
        print(md_table(cols, rows))
        print(f"\n({len(rows)} row(s))")
    return 0


if __name__ == "__main__":
    sys.exit(main())
