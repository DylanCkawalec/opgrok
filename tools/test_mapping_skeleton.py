"""tools/mapping_skeleton.py: determinism, merge idempotence, TODO marking, and the Update MAPPING passing check_mapping.py.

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
            self.assertEqual(run(CHECK, a).returncode, 0, "skeleton must stay schema-valid with 100% coverage")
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


if __name__ == "__main__":
    unittest.main()
