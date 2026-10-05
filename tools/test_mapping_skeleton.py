"""tools/mapping_skeleton.py: determinism, merge idempotence, TODO marking, v2 rules (fail-closed, private-only,
agreeing with Update's hand rows), carry-forward, and the Update and Desk MAPPINGs passing check_mapping.py.

Run: python3 tools/test_mapping_skeleton.py   (skips when the supervision standards folder is absent)
"""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
GEN = REPO / "tools/mapping_skeleton.py"
STANDARDS = Path(os.environ.get("TRACN_STANDARDS", "/workspace/bot/supervision/standards"))
CHECK = STANDARDS / "check_mapping.py"
UPDATE = REPO / "concepts/bin-concept-update"
MAPPING = UPDATE / "docs/pcvc/MAPPING.json"
DESK = REPO / "concepts/bin-concept-desk"
DESK_MAPPING = DESK / "docs/pcvc/MAPPING.json"
sys.path.insert(0, str(REPO / "tools"))


def run(*args):
    return subprocess.run([sys.executable, *map(str, args)], capture_output=True, text=True)


@unittest.skipUnless(CHECK.is_file(), "supervision standards not on this machine")
class MappingSkeleton(unittest.TestCase):
    def test_skeleton_is_deterministic_and_schema_valid(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = Path(d, "a.json"), Path(d, "b.json")
            for p in (a, b):
                r = run(GEN, UPDATE, "--mapped-at", "2026-10-04", "--out", p)
                self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(a.read_bytes(), b.read_bytes())
            # check_mapping fails TODO rows; the skeleton must fail for that reason only (schema-valid, 100% coverage)
            rep = json.loads(run(CHECK, a, "--json").stdout)
            self.assertFalse(rep["ok"])
            self.assertEqual(len(rep["errors"]), 1, rep["errors"])
            self.assertIn("still marked TODO", rep["errors"][0])
            for part in ("nodes", "relations", "properties"):
                self.assertEqual(rep["coverage"][part]["pct"], 100.0)
            m = json.loads(a.read_text())
            rows = m["nodes"] + m["relations"] + m["properties"]
            todo = [r for r in rows if r.get("status") == "TODO-judgment"]
            pre = [r for r in rows if r.get("notes", "").startswith("generator:")]
            self.assertEqual(len(todo) + len(pre), len(rows))
            self.assertTrue(pre and todo)
            # every generator row is fail-closed
            for r in pre:
                self.assertTrue(r["must_not_cross_boundary"]["value"])
                self.assertEqual(r["feeds"], ["none"])

    def test_require_complete_rejects_skeleton(self):
        r = run(GEN, UPDATE, "--mapped-at", "2026-10-04", "--stdout", "--require-complete")
        self.assertEqual(r.returncode, 1)

    def test_update_mapping_passes_and_merge_is_idempotent(self):
        r = run(CHECK, MAPPING)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("117/117", r.stdout)
        with tempfile.TemporaryDirectory() as d:
            out = Path(d, "m.json")
            r = run(GEN, UPDATE, "--merge", MAPPING, "--out", out, "--require-complete")
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(out.read_bytes(), MAPPING.read_bytes())


    # ------------------------------------------------------------ v2 rules
    def _fresh(self, concept, *extra):
        r = run(GEN, concept, "--mapped-at", "2026-10-04", "--stdout", *extra)
        self.assertEqual(r.returncode, 0, r.stderr)
        return json.loads(r.stdout), r.stderr

    def test_v2_update_prefill_agrees_with_hand_mapping(self):
        import mapping_skeleton as ms
        ref = json.loads(MAPPING.read_text())
        for extra, want in (((), 51), (("--carry", MAPPING), 116)):
            m, _ = self._fresh(UPDATE, *extra)
            c = ms.compare(m, ref)
            self.assertEqual(c["disagree"], [], extra)
            self.assertEqual(c["missing"], [])
            self.assertEqual(c["prefilled"], want, (extra, c["byRule"]))
            for part in ("nodes", "relations", "properties"):
                for r in m[part]:
                    n = r.get("notes", "")
                    rule = n.split(":")[1].split(" ")[0] if n.startswith("generator:") else None
                    if rule and rule not in ("hash", "source-record", "contract-field", "match-key", "evidence-kind", "evidence-edge"):
                        self.assertEqual(r["entity_intelligence_definition"], "private-only", n)
                    if rule:
                        self.assertTrue(r["must_not_cross_boundary"]["value"])
                        self.assertEqual(r["feeds"], ["none"])

    def test_v2_carry_is_deterministic(self):
        a, _ = self._fresh(DESK, "--carry", MAPPING)
        b, _ = self._fresh(DESK, "--carry", MAPPING)
        self.assertEqual(a, b)

    def _synthetic(self, d, carry_rows=None):
        g = {"nodeKinds": ["co", "draft", "prof", "room", "ev"],
             "nodeProperties": {
                 "co": {"collapse": "issuerId", "fam": "fact", "share": "workspace", "note": "Anchor. tags is a list of lock ids.",
                        "properties": ["issuerId", "entityId", "text", "tags", "label", "averaged", "reason", "kind", "mixed"]},
                 "draft": {"collapse": "draftId", "fam": "assertion", "share": "workspace", "note": "Helper prose. GENERATED, Draft.",
                           "properties": ["body", "text"]},
                 "prof": {"collapse": "x", "fam": "fact", "share": "profile-only", "properties": ["x", "y"]},
                 "room": {"collapse": "r", "fam": "classification", "share": "workspace", "properties": ["cadence", "mixed"]},
                 "ev": {"collapse": "sha256", "fam": "evidence", "share": "workspace", "properties": ["sha256"]}},
             "edgeVerbs": ["LOOP", "BOTH", "HALF", "CROSS"],
             "edgeProperties": {"LOOP": {"ends": "co to co", "properties": "w"},
                                "BOTH": {"ends": "draft to prof", "properties": "z"},
                                "HALF": {"ends": "co or draft to co", "properties": "q"},
                                "CROSS": {"ends": "free text, not kinds", "properties": "c"},
                                "AVERAGE": {"ends": "forbidden", "properties": ""}},
             "forbiddenRelations": ["AVERAGE"]}
        c = Path(d, "bin-concept-syn")
        (c / "docs/schemas").mkdir(parents=True)
        (c / "docs/schemas/graph.schema.json").write_text(json.dumps(g))
        args = [GEN, c, "--mapped-at", "2026-10-04", "--stdout"]
        if carry_rows is not None:
            src = Path(d, "carry.json")
            src.write_text(json.dumps({"concept": {"appId": "tracn.src"}, **carry_rows}))
            args += ["--carry", src]
        r = run(*args)
        self.assertEqual(r.returncode, 0, r.stderr)
        m = json.loads(r.stdout)
        rows = {f"node {x['kind']}": x for x in m["nodes"]} | {f"relation {x['verb']}": x for x in m["relations"]} \
            | {f"{x['owner']}.{x['name']}": x for x in m["properties"]}
        rule = {k: (x["notes"].split(":")[1].split(" ")[0] if x["notes"].startswith("generator:") else "TODO") for k, x in rows.items()}
        return rows, rule

    def test_v2_rules_fire_and_fail_closed(self):
        with tempfile.TemporaryDirectory() as d:
            rows, rule = self._synthetic(d)
        want = {"node:co.issuerId": "room-id", "node:co.tags": "room-id", "node:co.averaged": "ban-guard",
                "node:co.reason": "free-text", "node draft": "draft-node", "node:draft.body": "private-owner",
                "node prof": "profile-only", "node:prof.x": "private-owner", "relation LOOP": "self-edge",
                "relation:LOOP.w": "private-owner", "relation BOTH": "private-ends", "relation:BOTH.z": "private-owner",
                # never decided by v2: API-owned id, generic text on a non-private owner, mixed ends, prose ends
                "node:co.entityId": "TODO", "node:co.text": "TODO", "node:co.label": "TODO", "relation HALF": "TODO",
                "relation CROSS": "TODO", "node room": "TODO", "node:room.cadence": "TODO"}
        for k, v in want.items():
            self.assertEqual(rule[k], v, k)
        for k, r in rows.items():
            if rule[k] not in ("TODO", "hash", "source-record", "contract-field", "match-key", "evidence-kind", "evidence-edge"):
                self.assertEqual(r["entity_intelligence_definition"], "private-only", k)
                self.assertTrue(r["must_not_cross_boundary"]["value"], k)
                self.assertEqual(r["feeds"], ["none"], k)
                self.assertNotIn("status", r, k)
                self.assertTrue(r["must_not_cross_boundary"]["reason"], k)

    def test_v2_carry_copies_only_private_only_hand_decisions(self):
        po = lambda note: {"entity_intelligence_definition": "private-only", "must_not_cross_boundary": {"value": True, "reason": "src reason"},  # noqa: E731
                           "feeds": ["none"], "notes": note}
        real = {"entity_intelligence_definition": "entity-intelligence.universal.023.recent-material-activities",
                "must_not_cross_boundary": {"value": True, "reason": "r"}, "feeds": ["none"], "notes": "hand: real"}
        src = {"nodes": [{"kind": "room", **po("hand: room is private")}, {"kind": "other", **real}],
               "relations": [{"verb": "HALF", "ends": "a to b", **real}],
               "properties": [{"owner": "node:room", "name": "cadence", **po("hand: cfg")},
                              {"owner": "node:other", "name": "mixed", **real},
                              {"owner": "node:x", "name": "mixed", **po("hand: x")},
                              {"owner": "node:x", "name": "label", **po("generator:hash: not a hand row")}]}
        with tempfile.TemporaryDirectory() as d:
            rows, rule = self._synthetic(d, src)
        self.assertEqual(rule["node room"], "carry-forward")
        self.assertIn("carried from tracn.src", rows["node room"]["notes"])
        self.assertIn("Carried from tracn.src", rows["node room"]["must_not_cross_boundary"]["reason"])
        self.assertEqual(rule["node:room.cadence"], "carry-forward")
        self.assertIn("carry-forward (owner)", rows["node:room.mixed"]["notes"])  # every source room property was private-only
        self.assertEqual(rule["node:co.mixed"], "TODO")        # 'mixed' is real in one source row: not carried by name
        self.assertEqual(rule["relation HALF"], "TODO")        # a real-definition verb is never carried
        self.assertEqual(rule["node:co.label"], "TODO")        # generator rows in the source are not hand decisions
        for k, r in rows.items():
            if rule[k] == "carry-forward":
                self.assertEqual(r["entity_intelligence_definition"], "private-only")
                self.assertEqual(r["feeds"], ["none"])

    @unittest.skipUnless(DESK_MAPPING.is_file(), "Desk MAPPING not written yet")
    def test_desk_mapping_passes_complete_and_merge_is_idempotent(self):
        r = run(CHECK, DESK_MAPPING)
        self.assertEqual(r.returncode, 0, r.stdout)
        with tempfile.TemporaryDirectory() as d:
            out = Path(d, "m.json")
            r = run(GEN, DESK, "--merge", DESK_MAPPING, "--carry", MAPPING, "--out", out, "--require-complete")
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertEqual(out.read_bytes(), DESK_MAPPING.read_bytes())


    # ------------------------------------------------------------ Update PIPE-FIT vs MAPPING (no standards checker exists for PIPE-FIT)
    @unittest.skipUnless((UPDATE / "docs/PIPE-FIT.md").is_file(), "Update PIPE-FIT not written yet")
    def test_update_pipe_fit_matches_mapping(self):
        text = (UPDATE / "docs/PIPE-FIT.md").read_text()
        m = json.loads(MAPPING.read_text())
        for h in ("## 0. Summary", "## 1. Call-type table", "## 2. Pipe", "## 3. Contracts", "## 4. Fields that must never leave",
                  "## 5. Write map", "## 6. Failure map", "## 7. PCVC impact", "## 8. Open deltas"):
            self.assertIn(h, text)
        hops = [b for b in text.split("\n### ")[1:] if b.startswith("H")]
        self.assertTrue(hops)
        for b in hops:
            self.assertIn("- Status:", b, b.splitlines()[0])
        # G7: no bare "Mode 4"
        self.assertNotRegex(text.replace("PCVC Mode 4", ""), r"Mode 4")
        # §4 lists every must-not-cross row with its reason verbatim
        sec4 = text.split("## 4.")[1].split("## 5.")[0]
        rows = [("node", n["kind"], "(node)", n) for n in m["nodes"]] + [("relation", r["verb"], "(relation)", r) for r in m["relations"]] \
            + [(*p_["owner"].split(":"), p_["name"], p_) for p_ in m["properties"]]
        for ok, on, f, r in rows:
            if r["must_not_cross_boundary"]["value"]:
                reason = r["must_not_cross_boundary"]["reason"].replace("|", "\\|")
                self.assertIn(f"| {ok}:{on} | {f} | ", sec4)
                self.assertIn(reason, sec4)
        # §7: concept-level pcvc_impact verbatim, and both 'new' rows logged as not-started deltas
        sec7 = text.split("## 7.")[1].split("## 8.")[0]
        for v in m["pcvc_impact"].values():
            self.assertIn(v.replace("|", "\\|"), sec7)
        news = [f"{p_['owner'].split(':')[1]}.{p_['name']}" for p_ in m["properties"] if p_["entity_intelligence_definition"] == "new"]
        self.assertEqual(sorted(news), ["lp_report.benchmark", "process.fxRate"])
        for n in news:
            line = next(x for x in sec7.splitlines() if f"`{n}`" in x)
            self.assertIn("not-started", line)
            self.assertIn(n, text.split("## 8.")[1])


if __name__ == "__main__":
    unittest.main()
