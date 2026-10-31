"""Tests for the staged-asset part-graph planner (stdlib unittest, no network).
Run: python3 -m unittest discover -s experts/staged-assets/adapters -p 'test_*.py'
"""
import copy
import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import stage_router as R  # noqa: E402

EXAMPLE = json.loads((HERE / "example-part-graph.json").read_text())


def g():
    return copy.deepcopy(EXAMPLE)


def part(graph, pid):
    return next(p for p in graph["parts"] if p["id"] == pid)


def codes(graph):
    return {e["code"] for e in R.validate(graph)}


class StagedAssets(unittest.TestCase):
    def test_example_is_valid(self):
        self.assertEqual(R.validate(g()), [])

    def test_schema_file_lists_eight_stages(self):
        s = json.loads((HERE / "part-graph.schema.json").read_text())
        self.assertEqual(sorted(s["$defs"]["part"]["properties"]["stage"]["required"]), list(R.STAGES))

    def test_build_order_puts_body_base_first(self):
        order = R.build_order(g())
        self.assertEqual(order[0], "body_base")
        self.assertLess(order.index("helm"), order.index("hair_cards"))

    def test_cycle_is_rejected(self):
        x = g()
        part(x, "body_base")["depends_on"] = ["hair_cards"]
        self.assertIn("dependency_cycle", codes(x))

    def test_exactly_one_body_base(self):
        x = g()
        part(x, "sword")["kind"] = "body_base"
        self.assertIn("body_base_count", codes(x))

    def test_unknown_dependency(self):
        x = g()
        part(x, "cloak")["depends_on"] = ["nope"]
        self.assertIn("unknown_dependency", codes(x))

    def test_pass_after_unpassed_stage_is_an_order_violation(self):
        x = g()
        part(x, "cloak")["stage"]["S5"] = {"state": "PASS"}  # S3, S4 never ran
        self.assertIn("order_violation", codes(x))

    def test_na_rules(self):
        x = g()
        part(x, "cloak")["stage"]["S6"] = {"state": "NA"}
        self.assertIn("na_without_reason", codes(x))
        y = g()
        part(y, "hair_cards")["stage"]["S6"] = {"state": "NA", "na_reason": "x"}
        self.assertIn("na_not_allowed", codes(y))
        z = g()
        part(z, "body_base")["stage"]["S3"] = {"state": "NA", "na_reason": "x"}
        self.assertIn("na_not_allowed", codes(z))

    def test_dependent_cannot_start_topology_before_dependency_cleanup(self):
        x = g()
        part(x, "body_base")["stage"]["S4"] = {"state": "NOT_RUN"}
        self.assertIn("dependency_not_ready", codes(x))  # helm already started S3

    def test_next_actions_block_hair_until_helm_cleanup(self):
        n = {a["part"]: a for a in R.next_actions(g())}
        self.assertFalse(n["hair_cards"]["ready"])
        self.assertEqual(n["hair_cards"]["blocked_by"], ["helm:S4"])
        self.assertTrue(n["cloak"]["ready"])

    def test_generator_part_is_blockout_until_cleanup_passes(self):
        x = g()
        for p in x["parts"]:
            for s in ("S3", "S4"):
                p["stage"][s] = {"state": "NOT_RUN"}
        self.assertEqual(R.validate(x), [])
        st = R.status(x)
        self.assertEqual(st["verdict"], "blockout (concept only)")
        self.assertEqual(st["generator_blockout_only"], ["body_base"])

    def test_full_pass_reaches_showcase_candidate(self):
        x = g()
        for p in x["parts"]:
            for s in R.STAGES:
                if p["stage"][s]["state"] != "NA":
                    p["stage"][s] = {"state": "PASS"}
        self.assertEqual(R.validate(x), [])
        st = R.status(x)
        self.assertEqual(st["verdict"], "showcase candidate")
        self.assertEqual(st["generator_blockout_only"], [])

    def test_cli_exit_codes(self):
        self.assertEqual(R.main(["validate", str(HERE / "example-part-graph.json")]), 0)
        self.assertEqual(R.main(["bogus"]), 2)


if __name__ == "__main__":
    unittest.main()
