#!/usr/bin/env python3
"""gates.py: G1-G8 table per concept, from real evidence only (DEFINITION-OF-DONE.md v1).

Every cell is PASS, FAIL or unverified. "unverified" means the box has no evidence that
decides it (a review gate without a PASS-LOG record, a check that needs the Mac, a
missing artifact). Nothing is inferred from prose alone; nothing is written anywhere.

Evidence per gate (all read-only):
  G1 APPENDIX parity READY  docs/out/{appendix-parity,mode4}/READINESS.json
                            summary.appendixParityReady (falls back to summary.ready).
                            Read only: `opgrok-m4 verify` writes into the concept, so it is not run.
  G2 MAPPING 100%           python3 standards/check_mapping.py docs/pcvc/MAPPING.json --json
                            ok and nodes/relations/properties all 100.0%
  G3 room-kernel verify     python3 standards/verify_pack_port.py docs/out docs/out/tamper
                            (box stand-in; the real verifyPackDir needs Node >= 22.6) plus the
                            exact spec v2 CERTIFICATE key set (VALIDATORS.md §2)
  G4 PCVC schema checks     check_mapping feeds: 0 goal_research and 0 enrichment_gap and no
                            sample dispatch file -> PASS (vacuous). Otherwise unverified
                            (tracn-api vitest runs on the Mac; Dylan runs it).
  G5 PIPE-FIT filled        mechanical: docs/PIPE-FIT.md exists, sections 0-8, every hop has a
                            non-empty Status, §7 and §8 have content, no TODO/stub markers.
                            A defect -> FAIL. Clean + a PASS-LOG G5 record -> PASS; else unverified.
  G6 Reuse                  docs/IMPLEMENTATION.md has a Reuse section naming createRoomApp,
                            RoomWorkspace, catalog.ts, shelfBans, market-maps and interfaceTable,
                            no TODO-justify. Defect -> FAIL; clean + PASS-LOG G6 record -> PASS.
  G7 Naming                 tools/agentkit/sweep.py (bare "Mode 4" anywhere; lowercase pcvc in prose)
  G8 PCVC impact declared   MAPPING pcvc_impact at concept level and on every node and relation
                            (4 fields), non-none memory changes carry dev_branch; PIPE-FIT §7 filled
Counts toward the 25 (countrule.py, shared with ship.py): YES only when (1) G1-G8 all PASS,
(2) docs/JUDGES.md gives "pass" from all four judges (Thesis, Investor, Focus and clarity,
Logic and contract) in its last run with no open blocking finding, and (3) Drive is in sync
(drive_lag.py OK and the last verified CHECKSUMS sha256 equals a freshly staged local one).
On NO it prints which of the three failed. Extra column: opgrok-mode-gate check violations
that name the concept.

Usage: gates.py [app ...] [--json] [--no-mode-gate]
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import countrule  # noqa: E402
import sweep as sweepmod  # noqa: E402
from akcommon import REPO, STANDARDS, concepts, now_pt, resolve, run, slug  # noqa: E402

GATES = ["G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8"]
NAMES = {"G1": "APPENDIX parity READY", "G2": "MAPPING 100%", "G3": "room-kernel verify",
         "G4": "PCVC schema checks", "G5": "PIPE-FIT filled", "G6": "Reuse", "G7": "Naming",
         "G8": "PCVC impact declared"}
SPEC_V2_KEYS = {"kind", "specVersion", "packedAt", "appId", "appSlug", "roomId", "ccv", "profileId",
                "packetSchemaId", "packetSchemaHash", "graphSchemaHash", "parentCertificateSha256",
                "pcvcSavedWrites", "members", "records", "provenance", "links", "certificateSha256"}
STUB = re.compile(r"SCAFFOLD-STUB|TODO-fill|TODO-justify|TODO-judgment|\bTODO\b|_SCAFFOLD")


def g(status: str, evidence: str) -> dict:
    return {"status": status, "evidence": evidence}


def passlog_mentions(c: Path) -> dict[str, list[str]]:
    """Gate -> PASS-LOG rows (date cell) that name it with bold **Gn** or 'Gn ' evidence."""
    out: dict[str, list[str]] = {k: [] for k in GATES}
    f = c / "docs/PASS-LOG.md"
    if not f.is_file():
        return out
    for no, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
        if not line.startswith("|") or line.startswith("|---"):
            continue
        for k in GATES:
            if re.search(rf"\b{k}\b\**\s*(?:is\s+)?(?:open|FAIL|fails?|not run)\b", line, re.I):
                continue  # the row records the gate as open/failing, not as evidence of a pass
            if re.search(rf"\*\*{k}\*\*|\b{k}\b(?!\s*[–-]\s*G)", line) and "SCAFFOLD" not in line:
                date = line.split("|")[1].strip()
                out[k].append(f"PASS-LOG.md:{no} ({date})")
    return out


def readiness(c: Path):
    for sub in ("appendix-parity", "mode4"):
        f = c / "docs/out" / sub / "READINESS.json"
        if f.is_file():
            try:
                return f, json.loads(f.read_text())
            except (OSError, json.JSONDecodeError):
                return f, None
    return None, None


def gate1(c: Path) -> dict:
    f, r = readiness(c)
    if f is None:
        return g("unverified", "no READINESS.json under docs/out/{appendix-parity,mode4}/ (run the parity check)")
    if r is None:
        return g("FAIL", f"{f.relative_to(REPO)} unreadable")
    s = r.get("summary", {})
    ready = s.get("appendixParityReady", s.get("ready"))
    ev = f"{f.relative_to(REPO)}: appendixParityReady={ready}, {s.get('passed')}/{s.get('total')}"
    if s.get("failed"):
        ev += f", failed {','.join(s['failed'])}"
    return g("PASS" if ready is True else "FAIL", ev)


def gate2(c: Path):
    m = c / "docs/pcvc/MAPPING.json"
    if not m.is_file():
        return g("FAIL", "docs/pcvc/MAPPING.json missing"), None
    code, out = run(["python3", str(STANDARDS / "check_mapping.py"), str(m), "--json"])
    try:
        rep = json.loads(out[out.index("{"):])
    except ValueError:
        return g("FAIL", f"check_mapping.py exit {code}: {out.strip()[:200]}"), None
    cov = rep.get("coverage") or {}
    parts = [f"{k} {cov[k]['mapped']}/{cov[k]['total']}" for k in ("nodes", "relations", "properties") if k in cov]
    full = all(cov.get(k, {}).get("pct") == 100.0 for k in ("nodes", "relations", "properties"))
    ok = rep.get("ok") and full and code == 0
    ev = f"check_mapping {'PASS' if ok else 'FAIL'} ({', '.join(parts) or 'no coverage'})"
    if rep.get("errors"):
        ev += f"; {len(rep['errors'])} error(s), first: {rep['errors'][0][:120]}"
    if rep.get("warnings"):
        ev += f"; {len(rep['warnings'])} warning(s)"
    return g("PASS" if ok else "FAIL", ev), rep


def gate3(c: Path) -> dict:
    out_dir, tamper = c / "docs/out", c / "docs/out/tamper"
    cert = out_dir / "CERTIFICATE.json"
    if not cert.is_file():
        return g("FAIL", "docs/out/CERTIFICATE.json missing")
    code, out = run(["python3", str(STANDARDS / "verify_pack_port.py"), str(out_dir), str(tamper)])
    res = []
    for line in out.splitlines():
        try:
            res.append(json.loads(line))
        except json.JSONDecodeError:
            pass
    if len(res) < 2:
        return g("FAIL", f"verify_pack_port.py gave no result (exit {code}): {out.strip()[:160]}")
    main_ok = res[0].get("ok") is True
    tamper_fails = res[1].get("ok") is False and tamper.is_dir()
    try:
        keys = set(json.loads(cert.read_text()))
    except (OSError, json.JSONDecodeError):
        keys = set()
    missing, extra = SPEC_V2_KEYS - keys, keys - SPEC_V2_KEYS
    ok = main_ok and tamper_fails and not missing
    ev = (f"port: out ok={res[0].get('ok')} ({res[0].get('reason')}); tamper ok={res[1].get('ok')} "
          f"({res[1].get('reason')}); spec v2 keys {len(SPEC_V2_KEYS - missing)}/18")
    if missing:
        ev += f", missing {','.join(sorted(missing))}"
    if extra:
        ev += f", extra {','.join(sorted(extra))}"
    ev += " (box stand-in; real verifyPackDir not run)"
    return g("PASS" if ok else "FAIL", ev)


def gate4(c: Path, rep) -> dict:
    if not rep or "coverage" not in rep:
        return g("unverified", "no check_mapping coverage (G2 failed to run)")
    feeds = rep["coverage"].get("feeds", {})
    research = feeds.get("goal_research", 0) + feeds.get("enrichment_gap", 0)
    samples = [p for d in ("docs", "inputs") for p in (c / d).rglob("*dispatch*.json")
               if "/out/" not in str(p)] if (c / "docs").is_dir() else []
    if research == 0 and not samples:
        return g("PASS", f"vacuous: feeds goal_research {feeds.get('goal_research', 0)}, enrichment_gap "
                         f"{feeds.get('enrichment_gap', 0)}; no sample dispatch file in docs/ or inputs/")
    return g("unverified", f"{research} research-feeding row(s), {len(samples)} sample dispatch file(s): needs the "
                           "tracn-api vitest run (Mac, Dylan)")


def sections(text: str) -> dict[str, str]:
    out, cur = {}, None
    for line in text.splitlines():
        m = re.match(r"^## (\d+)\.", line)
        if m:
            cur = m.group(1)
            out[cur] = ""
        elif line.startswith("## "):
            cur = None
        elif cur is not None:
            out[cur] += line + "\n"
    return out


def _has_rows(body: str) -> bool:
    rows = [r for r in body.splitlines() if r.startswith("|") and not r.startswith("|---")]
    data = rows[1:]  # first row is the header
    filled = [r for r in data if re.sub(r"[|\s]", "", r.replace("not-started / open / merged-to-dev", ""))]
    items = [r for r in body.splitlines() if re.match(r"^\s*(\d+\.|-)\s+\S", r)]
    return bool(filled or items or re.search(r"none found", body, re.I))


def pipefit_defects(c: Path) -> list[str]:
    f = c / "docs/PIPE-FIT.md"
    if not f.is_file():
        return ["docs/PIPE-FIT.md missing"]
    text = f.read_text(encoding="utf-8")
    d = []
    stubs = [i for i, ln in enumerate(text.splitlines(), 1) if STUB.search(ln)]
    if stubs:
        d.append(f"{len(stubs)} TODO/stub line(s) (first :{stubs[0]})")
    secs = sections(text)
    miss = [s for s in "012345678" if s not in secs]
    if miss:
        d.append(f"missing section(s) {','.join(miss)}")
    hops = re.split(r"^### ", text, flags=re.M)[1:]
    no_status = [h.split("\n", 1)[0][:20] for h in hops
                 if not re.search(r"^- Status:\s*\S", h, re.M) and re.match(r"H\d", h)]
    if no_status:
        d.append(f"hop(s) without a Status: {', '.join(no_status)}")
    for s in ("7", "8"):
        if s in secs and not _has_rows(secs[s]):
            d.append(f"§{s} empty")
    return d


def gate5(c: Path, log) -> dict:
    d = pipefit_defects(c)
    if d:
        return g("FAIL", "PIPE-FIT: " + "; ".join(d))
    if log["G5"]:
        return g("PASS", f"PIPE-FIT mechanically complete; review recorded {log['G5'][-1]}")
    return g("unverified", "PIPE-FIT mechanically complete; G5 is a review gate and PASS-LOG has no G5 record")


def gate6(c: Path, log) -> dict:
    f = c / "docs/IMPLEMENTATION.md"
    if not f.is_file():
        return g("FAIL", "docs/IMPLEMENTATION.md missing (no Reuse table)")
    text = f.read_text(encoding="utf-8")
    m = re.search(r"^## Reuse.*?(?=^## (?!#)|\Z)", text, re.M | re.S)
    if not m:
        return g("FAIL", "IMPLEMENTATION.md has no '## Reuse' section")
    body = text[m.start():]
    need = ["createRoomApp", "RoomWorkspace", "catalog.ts", "shelfBans", "market-maps", "interfaceTable"]
    miss = [k for k in need if k not in body]
    stub = len(re.findall(r"TODO-justify|SCAFFOLD-STUB", text))
    if miss or stub:
        return g("FAIL", f"Reuse section: missing {', '.join(miss) or '-'}; TODO-justify {stub}")
    if log["G6"]:
        return g("PASS", f"Reuse names all 5 items + interfaceTable; recorded {log['G6'][-1]}")
    return g("unverified", "Reuse section complete mechanically; PASS-LOG has no G6 record")


def gate7(c: Path) -> dict:
    hits = sweepmod.sweep(c.name)
    s = sweepmod.summarize(hits)
    if not hits:
        return g("PASS", "sweep.py: 0 bare 'Mode 4', 0 prose lowercase pcvc")
    return g("FAIL", f"sweep.py: bare-mode4 {s['bare-mode4']}, prose-pcvc {s['prose-pcvc']} in {s['files']} file(s) "
                     f"(fixable {s['fixable']}, manual {s['manual']})")


def gate8(c: Path, rep) -> dict:
    m = c / "docs/pcvc/MAPPING.json"
    if not m.is_file():
        return g("FAIL", "docs/pcvc/MAPPING.json missing")
    try:
        mp = json.loads(m.read_text())
    except (OSError, json.JSONDecodeError):
        return g("FAIL", "MAPPING.json unreadable")
    d = []
    fields = ("memory_schema", "possible_memory_return_shape", "expectations", "dev_branch")
    top = mp.get("pcvc_impact")
    if not isinstance(top, dict) or not top:
        d.append("no concept-level pcvc_impact")
    entries = [("node", e.get("kind")) for e in mp.get("nodes", [])] + [("relation", e.get("verb")) for e in mp.get("relations", [])]
    rows = mp.get("nodes", []) + mp.get("relations", [])
    bad = [f"{t}:{n}" for (t, n), e in zip(entries, rows, strict=True)
           if not isinstance(e.get("pcvc_impact"), dict) or any(not str(e["pcvc_impact"].get(k, "")).strip() for k in fields)]
    if bad:
        d.append(f"{len(bad)} node/relation row(s) without a full pcvc_impact (e.g. {bad[0]})")
    nonnone = [e for e in rows if isinstance(e.get("pcvc_impact"), dict)
               and not str(e["pcvc_impact"].get("memory_schema", "none")).lower().startswith("none")
               and not str(e["pcvc_impact"].get("dev_branch", "")).strip()]
    if nonnone:
        d.append(f"{len(nonnone)} non-none memory change(s) without dev_branch")
    pf = c / "docs/PIPE-FIT.md"
    if pf.is_file():
        s7 = sections(pf.read_text(encoding="utf-8")).get("7", "")
        if not _has_rows(s7) or STUB.search(s7):
            d.append("PIPE-FIT §7 not filled")
    else:
        d.append("PIPE-FIT.md missing (§7)")
    if d:
        return g("FAIL", "; ".join(d))
    return g("PASS", f"concept pcvc_impact + {len(rows)}/{len(rows)} node/relation pcvc_impact; PIPE-FIT §7 filled")


def mode_gate() -> list[str]:
    exe = REPO / "target/release/opgrok-mode-gate"
    if not exe.exists():
        return ["(opgrok-mode-gate not built)"]
    _, out = run([str(exe), "check"], timeout=300)
    return out.splitlines()


def drive_lag() -> dict[str, str]:
    _, out = run(["python3", str(REPO / "tools/drive_lag.py")], timeout=300)
    res = {}
    for line in out.splitlines():
        parts = line.split(None, 2)
        if len(parts) >= 2 and parts[0] in ("OK", "LAG"):
            res[parts[1]] = f"{parts[0]}: {parts[2] if len(parts) > 2 else ''}"
    return res


def identity_check(app: str) -> dict:
    """Registry id + collision guard (tools/agentkit/identity.py). Shown as a row; not part
    of the Counts rule (DEFINITION-OF-DONE v1 has no identity gate)."""
    import identity
    try:
        r = identity.check_concept(app)
    except (OSError, ValueError, KeyError) as e:
        return {"status": "FAIL", "evidence": f"identity check error: {e}"}
    head = f"registry {r['registry_id']}, slug `{r['slug']}`, display `{r['display_name']}`"
    if r["ok"]:
        return {"status": "PASS", "evidence": head + (f", {r['kind']}" if r.get("kind") else "") + "; no collision"}
    return {"status": "FAIL", "evidence": head + "; " + "; ".join(r["conflicts"])}


def evaluate(names: list[str], with_mode_gate: bool = True) -> dict:
    mg = mode_gate() if with_mode_gate else []
    lag = drive_lag()
    rows = []
    for name in names:
        c = REPO / "concepts" / name
        log = passlog_mentions(c)
        g2, rep = gate2(c)
        gates = {"G1": gate1(c), "G2": g2, "G3": gate3(c), "G4": gate4(c, rep), "G5": gate5(c, log),
                 "G6": gate6(c, log), "G7": gate7(c), "G8": gate8(c, rep)}
        for k in GATES:
            gates[k]["passlog"] = log[k][-1] if log[k] else None
        viol = [x for x in mg if x.startswith("[") and name in x]
        judge = countrule.judges(name)
        idn = identity_check(slug(name))
        drv = countrule.drive(name, lag.get(name))
        ok, why = countrule.counts(gates, judge, drv)
        rows.append({
            "concept": name, "app": slug(name), "gates": gates,
            "judges": judge, "driveSync": drv, "counts": ok, "countsFailed": why,
            "drive": lag.get(name, "unknown"), "identity": idn,
            "modeGate": {"violations": len(viol), "rules": sorted({v.split("]")[0][1:] for v in viol})},
        })
    verdict = next((x for x in mg if x.startswith("MODE GATE")), "not run")
    return {"generatedAt": now_pt(), "standard": "DEFINITION-OF-DONE.md v1", "modeGate": verdict, "concepts": rows}


def short(s: str) -> str:
    return {"PASS": "PASS", "FAIL": "**FAIL**", "unverified": "unverified"}[s]


def render(rep: dict) -> str:
    L = [f"# Gates G1–G8 ({rep['standard']}), {rep['generatedAt']}", ""]
    L.append("| Concept | " + " | ".join(f"{k} {NAMES[k]}" for k in GATES)
             + " | Judges | Drive sync | Counts toward the 25 | mode-gate |")
    L.append("|---" * (len(GATES) + 5) + "|")
    for r in rep["concepts"]:
        mgv = r["modeGate"]["violations"] if rep["modeGate"] != "not run" else "not run:"
        L.append(f"| {r['app']} | " + " | ".join(short(r["gates"][k]["status"]) for k in GATES)
                 + f" | {short(r['judges']['status'])} | {short(r['driveSync']['status'])}"
                 + f" | {'**YES**' if r['counts'] else 'NO'} | {str(mgv).replace(':', '')}"
                 + (" violation(s) |" if rep["modeGate"] != "not run" else " |"))
    L.append("")
    L.append(f"Repo-wide `opgrok-mode-gate check`: {rep['modeGate']}")
    no = [r for r in rep["concepts"] if not r["counts"]]
    if no:
        L += ["", "Why NO (the three conditions: G1–G8 all PASS, four judges pass, Drive in sync):"]
        for r in no:
            L.append(f"- {r['app']}: failed " + "; ".join(r["countsFailed"]))
    for r in rep["concepts"]:
        L += ["", f"## {r['concept']}", "", "| Gate | Status | Evidence | PASS-LOG |", "|---|---|---|---|"]
        for k in GATES:
            x = r["gates"][k]
            L.append(f"| {k} {NAMES[k]} | {short(x['status'])} | {x['evidence'].replace('|', '/')} | {x['passlog'] or '-'} |")
        L.append(f"| Judges (JUDGES.md) | {short(r['judges']['status'])} | {r['judges']['evidence'].replace('|', '/')} | |")
        L.append(f"| Drive sync | {short(r['driveSync']['status'])} | {r['driveSync']['evidence'].replace('|', '/')} | |")
        L.append(f"| Identity (registry, collisions; not in Counts) | {short(r['identity']['status'])} | {r['identity']['evidence'].replace('|', '/')} | |")
        L.append(f"| **Counts toward the 25** | {'**YES**' if r['counts'] else 'NO'} | "
                 f"{'all three hold' if r['counts'] else 'failed: ' + '; '.join(r['countsFailed']).replace('|', '/')} | |")
        rules = ", ".join(r["modeGate"]["rules"]) or "-"
        L.append(f"| mode gate | {r['modeGate']['violations']} | rules: {rules} | |")
    return "\n".join(L) + "\n"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("apps", nargs="*")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--no-mode-gate", action="store_true")
    a = ap.parse_args(argv)
    names = [resolve(x) for x in a.apps] if a.apps and a.apps != ["all"] else concepts()
    rep = evaluate(names, not a.no_mode_gate)
    print(json.dumps(rep, indent=2) if a.json else render(rep), end="" if not a.json else "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
