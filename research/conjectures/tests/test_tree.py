import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import review
import tree

ALL_STATUSES = ("refuted", "contested", "standing", "untested")
ALL_WORST = ("refuted", "contested", "untested", "standing")
ANY_BEST = ("standing", "untested", "contested", "refuted")


def make_node(node_id, parent, kind, **extra):
    node = {
        "id": node_id,
        "parent": parent,
        "kind": kind,
        "statement": f"statement of {node_id}",
    }
    node.update(extra)
    return node


def make_leaf(node_id, parent, **extra):
    fields = {"forbids": "a forbidden thing", "check": f"check_{node_id}", "evidence": {"kind": "exact"},
              "needs": [{"session": ["one"]}]}
    fields.update(extra)
    return make_node(node_id, parent, "leaf", **fields)


class TreeTest(unittest.TestCase):
    def test_carry_picks_the_worst_for_all_and_the_best_for_any(self):
        orders = {"all": ALL_WORST, "any": ANY_BEST}
        for kind, order in orders.items():
            for left in ALL_STATUSES:
                for right in ALL_STATUSES:
                    with self.subTest(kind=kind, statuses=(left, right)):
                        expected = next(
                            status for status in order if status in (left, right)
                        )
                        self.assertEqual(tree.carry(kind, [left, right]), expected)

    def test_a_child_set_aside_weighs_nothing_on_its_parent(self):
        root = make_node("root", None, "all")
        standing = make_leaf("standing_leaf", "root")
        refuted = make_leaf("refuted_leaf", "root", bears=False)
        nodes = [root, standing, refuted]
        leaves = {"standing_leaf": "standing", "refuted_leaf": "refuted"}
        root["reviewed"] = {"against": ["refuted_leaf"], "sha256": review.digest(root, [refuted], leaves)}
        self.assertEqual(tree.settle(nodes, leaves)["root"], "standing")
        refuted["bears"] = True
        self.assertEqual(tree.settle(nodes, leaves)["root"], "refuted")

    def test_an_any_branch_with_one_standing_leaf_holds_its_all_root(self):
        nodes = [
            make_node("root", None, "all"),
            make_node("branch", "root", "any"),
            make_leaf("refuted_leaf", "branch"),
            make_leaf("standing_leaf", "branch"),
        ]
        leaves = {"refuted_leaf": "refuted", "standing_leaf": "standing"}
        nodes[1]["reviewed"] = {"against": ["refuted_leaf"], "sha256": review.digest(nodes[1], [nodes[2]], leaves)}
        status = tree.settle(nodes, leaves)
        self.assertEqual(status["branch"], "standing")
        self.assertEqual(status["root"], "standing")

    def test_validate_raises_for_each_broken_shape(self):
        no_statement = make_leaf("a", None)
        del no_statement["statement"]
        cases = {
            "two roots": [make_leaf("a", None), make_leaf("b", None)],
            "no root": [make_node("a", "a", "all")],
            "unknown kind": [make_node("a", None, "every")],
            "duplicated id": [make_leaf("a", None), make_leaf("a", None)],
            "missing parent": [
                make_node("root", None, "all"),
                make_leaf("ok", "root"),
                make_leaf("orphan", "missing"),
            ],
            "parent is a leaf": [
                make_node("root", None, "all"),
                make_leaf("parent_leaf", "root"),
                make_leaf("child", "parent_leaf"),
            ],
            "leaf without forbids": [make_leaf("a", None, forbids=None)],
            "leaf without check or next test": [make_leaf("a", None, check=None)],
            "leaf without its kind of evidence": [make_leaf("a", None, evidence=None)],
            "leaf with a check and nothing it needs": [make_leaf("a", None, needs=None)],
            "revised_by missing": [make_leaf("a", None, revised_by="ghost")],
            "all children set aside": [
                make_node("root", None, "all"),
                make_leaf("a", "root", bears=False),
                make_leaf("b", "root", bears=False),
            ],
            "missing statement": [no_statement],
        }
        for name, nodes in cases.items():
            with self.subTest(case=name):
                with self.assertRaises(ValueError):
                    tree.validate(nodes)

    def test_validate_accepts_a_leaf_with_next_test_and_no_check(self):
        nodes = [make_leaf("root", None, check=None, next_test="measure again")]
        by_id = tree.validate(nodes)
        self.assertIn("root", by_id)

    def test_ordered_puts_each_node_before_its_branch_and_depth_counts_parents(self):
        root = make_node("root", None, "all")
        nodes = [
            root,
            make_node("branch", "root", "any"),
            make_leaf("other", "root"),
            make_leaf("second", "branch"),
            make_leaf("first", "branch"),
        ]
        self.assertEqual(
            [node["id"] for node in tree.ordered(nodes)],
            ["root", "branch", "second", "first", "other"],
        )
        by_id = {node["id"]: node for node in nodes}
        self.assertEqual(tree.depth(nodes, by_id["root"]), 0)
        self.assertEqual(tree.depth(nodes, by_id["second"]), 2)

    def test_the_real_tree_loads_without_error(self):
        nodes = tree.load()
        self.assertIsInstance(nodes, list)
        self.assertTrue(nodes)


if __name__ == "__main__":
    unittest.main()
