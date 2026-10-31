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


def _stages(upto, kind):
    st = {}
    for i in range(1, 9):
        s = f"S{i}"
        if i <= upto:
            st[s] = {"state": "PASS"}
        elif s == "S6" and kind != "hair":
            st[s] = {"state": "NA", "na_reason": "not hair"}
        else:
            st[s] = {"state": "NOT_RUN"}
    if kind != "hair":
        st["S6"] = {"state": "NA", "na_reason": "not hair"}
    return st


def chain(n, upto, rings=False, root_kind="body_base"):
    """Synthetic split body: seg_0 .. seg_{n-1}, each depends on the previous and is joined to it."""
    parts = []
    for i in range(n):
        kind = root_kind if i == 0 else "body_segment"
        parts.append({"id": f"seg_{i}", "kind": kind, "depends_on": [f"seg_{i-1}"] if i else [],
                      "stage": _stages(upto, kind)})
    joins = []
    for i in range(1, n):
        j = {"parts": [f"seg_{i-1}", f"seg_{i}"], "joint": f"j{i}", "shared_ring": True, "min_summed": 3}
        if rings:
            j["rings"] = {f"seg_{i-1}": 3, f"seg_{i}": 3}
        joins.append(j)
    return {"schema": "asset.part_graph.v1", "asset_id": "synthetic", "parts": parts, "joins": joins}


def armor_on(graph, base, upto):
    a = {"id": "plate", "kind": "armor", "depends_on": [base], "stage": _stages(upto, "armor")}
    graph["parts"].append(a)
    return a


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

    def test_dependent_cannot_start_topology_before_dependency_is_split(self):
        x = g()
        for s in ("S2", "S3", "S4"):
            part(x, "body_base")["stage"][s] = {"state": "NOT_RUN"}
        self.assertIn("dependency_not_ready", codes(x))  # helm already started S3

    def test_next_actions_topology_needs_only_split_dependencies(self):
        n = {a["part"]: a for a in R.next_actions(g())}
        self.assertTrue(n["hair_cards"]["ready"])  # helm and body passed S2
        x = g()
        part(x, "helm")["stage"]["S2"] = {"state": "NOT_RUN"}
        part(x, "helm")["stage"]["S3"] = {"state": "NOT_RUN"}
        n = {a["part"]: a for a in R.next_actions(x)}
        self.assertFalse(n["hair_cards"]["ready"])
        self.assertEqual(n["hair_cards"]["blocked_by"], ["helm:S2"])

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

    # ---- synthetic graphs for the joint, split-body and stage-order rules -----------------
    def test_dep_req_has_no_dead_rows(self):
        self.assertEqual(R.DEP_REQ, {"S3": "S2", "S7": "S7"})

    def test_order_is_enforced_for_fail_too(self):
        x = g()  # cloak: S1, S2 PASS; S3-S5 NOT_RUN. A recorded S7 FAIL is impossible.
        part(x, "cloak")["stage"]["S7"] = {"state": "FAIL"}
        self.assertIn("order_violation", codes(x))
        y = g()
        part(y, "cloak")["stage"]["S2"] = {"state": "NOT_RUN"}
        part(y, "cloak")["stage"]["S3"] = {"state": "FAIL"}
        self.assertIn("order_violation", codes(y))

    def test_split_body_is_valid_and_one_base_is_not_required(self):
        x = chain(6, upto=2)
        self.assertEqual(R.validate(x), [])
        self.assertEqual(sum(p["kind"] == "body_base" for p in x["parts"]), 1)
        y = chain(6, upto=2, root_kind="body_segment")
        self.assertEqual(R.validate(y), [])  # a base made only of segments, one root

    def test_split_body_rules(self):
        x = chain(4, upto=2)
        part(x, "seg_2")["kind"] = "body_base"
        self.assertIn("body_base_count", codes(x))  # two body_base
        y = chain(4, upto=2)
        part(y, "seg_2")["depends_on"] = []
        self.assertIn("body_root_count", codes(y))  # two roots
        z = chain(4, upto=2)
        part(z, "seg_1")["stage"]["S3"] = {"state": "NA", "na_reason": "x"}
        self.assertIn("na_not_allowed", codes(z))  # body_segment may not skip topology
        w = chain(3, upto=2)
        armor_on(w, "seg_1", upto=2)
        w["parts"] = [p for p in w["parts"] if p["kind"] not in R.BODY_KINDS]
        w["parts"][0]["depends_on"] = []
        w["joins"] = []
        self.assertIn("body_base_count", codes(w))  # no body at all

    def test_deep_chain_after_s3_is_valid(self):
        # a 7-deep chain, retopologised in one pass, then cleanup not yet run
        x = chain(7, upto=3, rings=True)
        self.assertEqual(R.validate(x), [])
        st = R.status(x)
        self.assertEqual(st["stages"]["S3"], "PASS")
        self.assertEqual(st["verdict"], "blockout (concept only)")
        n = R.next_actions(x)
        self.assertTrue(all(a["stage"] == "S4" and a["ready"] for a in n))

    def test_joined_group_is_one_s3_batch(self):
        x = chain(5, upto=2)
        n = R.next_actions(x)
        self.assertEqual(len(n), 5)
        self.assertTrue(all(a["stage"] == "S3" and a["ready"] and len(a["batch"]) == 5 for a in n))
        # one member not split yet: nobody in the batch is ready
        part(x, "seg_3")["stage"]["S2"] = {"state": "NOT_RUN"}
        n = {a["part"]: a for a in R.next_actions(x)}
        self.assertFalse(n["seg_0"]["ready"])
        self.assertIn("seg_3:S2", n["seg_0"]["blocked_by"])

    def test_batch_must_pass_together(self):
        x = chain(4, upto=3, rings=True)
        part(x, "seg_2")["stage"]["S3"] = {"state": "NOT_RUN"}
        self.assertIn("batch_incomplete", codes(x))
        y = chain(4, upto=3, rings=True)
        part(y, "seg_2")["stage"]["S3"] = {"state": "FAIL"}
        self.assertIn("batch_incomplete", codes(y))  # others PASS while one failed

    def test_joint_rings_must_reach_the_declared_minimum(self):
        x = chain(3, upto=3, rings=True)
        self.assertEqual(R.validate(x), [])
        x["joins"][0]["rings"] = {"seg_0": 1, "seg_1": 1}  # 1 + 1 - 1 = 1 < 3
        self.assertIn("join_rings_below_minimum", codes(x))
        x["joins"][0]["rings"] = {"seg_0": 2, "seg_1": 2}  # 2 + 2 - 1 = 3 meets 3
        self.assertEqual(R.validate(x), [])
        x["joins"][0]["rings"] = {"seg_0": 5, "seg_1": 4}  # above the minimum is fine: not an equality
        self.assertEqual(R.validate(x), [])
        y = chain(3, upto=3, rings=True)
        del y["joins"][1]["rings"]
        self.assertIn("join_rings_missing", codes(y))
        z = chain(3, upto=3, rings=True)
        z["joins"][0]["rings"] = {"seg_0": 3, "other": 3}
        self.assertIn("bad_join", codes(z))

    def test_min_summed_is_required_on_every_join(self):
        x = chain(3, upto=3, rings=True)
        del x["joins"][0]["min_summed"]
        self.assertIn("join_min_missing", codes(x))  # elbow-style 1+1 can no longer slip through unchecked
        y = chain(3, upto=2)  # planning state: still required before any ring is recorded
        del y["joins"][1]["min_summed"]
        self.assertIn("join_min_missing", codes(y))
        for bad in (0, -1, True, "3", None):
            z = chain(3, upto=2)
            z["joins"][0]["min_summed"] = bad
            self.assertIn("join_min_missing", codes(z), bad)
        s = json.loads((HERE / "part-graph.schema.json").read_text())
        self.assertIn("min_summed", s["$defs"]["join"]["required"])

    def test_bad_joins(self):
        x = chain(3, upto=2)
        x["joins"].append({"parts": ["seg_0", "seg_0"]})
        self.assertIn("bad_join", codes(x))
        y = chain(3, upto=2)
        y["joins"].append({"parts": ["seg_0", "nope"]})
        self.assertIn("bad_join", codes(y))

    def test_rig_follows_skeleton_owner_outside_a_batch(self):
        x = chain(3, upto=6, rings=True)
        a = armor_on(x, "seg_2", upto=6)
        for s in ("S7",):
            a["stage"][s] = {"state": "PASS"}  # rigid piece rigged while seg_2 is not
        self.assertIn("dependency_not_ready", codes(x))
        for p in x["parts"]:
            p["stage"]["S7"] = {"state": "PASS"}
        self.assertEqual(R.validate(x), [])

    def test_schema_matches_router_vocabulary(self):
        s = json.loads((HERE / "part-graph.schema.json").read_text())
        self.assertEqual(tuple(s["$defs"]["part"]["properties"]["kind"]["enum"]), R.KINDS)
        self.assertIn("joins", s["properties"])

    def test_split_body_example_is_valid_and_batches_s4(self):
        x = json.loads((HERE / "example-split-body-graph.json").read_text())
        self.assertEqual(R.validate(x), [])
        n = {a["part"]: a for a in R.next_actions(x)}
        self.assertEqual(n["torso"]["stage"], "S4")
        self.assertEqual(n["gauntlet"]["stage"], "S3")

    def test_cli_exit_codes(self):
        self.assertEqual(R.main(["validate", str(HERE / "example-part-graph.json")]), 0)
        self.assertEqual(R.main(["bogus"]), 2)


if __name__ == "__main__":
    unittest.main()
