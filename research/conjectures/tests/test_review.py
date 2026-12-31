"""CJ07: a parent is read again when what it said through a child was contradicted."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import gate
import review
import tree


def leaf(name, parent="P", **more):
    return {"id": name, "parent": parent, "kind": "leaf", "statement": f"claim {name}", "forbids": "its contrary",
            "next_test": "measure", "evidence": {"kind": "exact"}, **more}


def small(aside=True, **parent):
    """T holds P, and P holds A, set aside for B: the shape of X, X3, X3a and X3c."""
    return [{"id": "T", "parent": None, "kind": "all", "statement": "the engine is exact"},
            {"id": "P", "parent": "T", "kind": "all", "statement": "both paths follow", **parent},
            leaf("A", bears=not aside, revised_by="B"), leaf("B")]


FOUND = {"A": "refuted", "B": "standing"}


def reviewed(nodes, name, *against, **more):
    """The record of a review of this node as it stands."""
    by_id, status = {node["id"]: node for node in nodes}, tree.settle(nodes, FOUND)
    return {"against": list(against), "why": "the sentence was cut to what B covers",
            "sha256": review.digest(by_id[name], [by_id[child] for child in against], status), **more}


class ReviewTest(unittest.TestCase):
    def failures(self, nodes, found=FOUND):
        tree.validate(nodes)
        return gate.unread(nodes, tree.settle(nodes, found))

    def test_cj07_a_parent_not_read_again_cannot_stand(self):
        nodes = small()
        status = tree.settle(nodes, FOUND)
        self.assertEqual((status["P"], status["T"]), ("contested", "contested"))
        failures = self.failures(nodes)
        self.assertEqual(len(failures), 1, failures)
        for word in ("P", "A", "review.py P"):
            self.assertIn(word, failures[0])

    def test_cj07_a_reviewed_parent_stands(self):
        nodes = small()
        nodes[1]["reviewed"] = reviewed(nodes, "P", "A")
        self.assertEqual(tree.settle(nodes, FOUND)["T"], "standing")
        self.assertEqual(self.failures(nodes), [])

    def test_cj07_a_review_holds_for_one_sentence_and_one_list(self):
        changes = {"the parent's sentence": lambda nodes: nodes[1].update(statement="another sentence"),
                   "the child's sentence": lambda nodes: nodes[2].update(statement="another claim"),
                   "one more child": lambda nodes: nodes.append(leaf("C", bears=False, revised_by="B"))}
        for name, change in changes.items():
            nodes = small()
            nodes[1]["reviewed"] = reviewed(nodes, "P", "A")
            change(nodes)
            with self.subTest(change=name):
                found = {**FOUND, "C": "contested"}
                self.assertEqual(tree.settle(nodes, found)["P"], "contested")
                self.assertEqual(len(self.failures(nodes, found)), 1)

    def test_cj07_a_review_made_before_the_refutation_does_not_hold_after_it(self):
        nodes = small()
        contested = {**FOUND, "A": "contested"}
        nodes[1]["reviewed"] = reviewed(nodes, "P", "A")          # read when A was refuted
        self.assertEqual(tree.settle(nodes, contested)["P"], "contested")
        nodes[1]["reviewed"]["sha256"] = review.digest(nodes[1], [nodes[2]], contested)
        self.assertEqual(tree.settle(nodes, contested)["P"], "standing")
        self.assertEqual(tree.settle(nodes, FOUND)["P"], "contested")

    def test_cj07_nothing_to_read_again_when_no_child_was_contradicted(self):
        for found in ({"A": "standing", "B": "standing"}, {"A": "untested", "B": "standing"}):
            with self.subTest(found=found):
                self.assertEqual(tree.settle(small(), found)["P"], "standing")

    def test_cj07_a_child_that_still_bears_already_weighs(self):
        nodes = small(aside=False)
        self.assertEqual(tree.settle(nodes, FOUND)["P"], "refuted")
        self.assertEqual(self.failures(nodes), [])

    def test_cj07_one_way_that_failed_is_read_again_when_another_way_is_enough(self):
        nodes = small(aside=False)
        nodes[1]["kind"] = "any"
        self.assertEqual(tree.settle(nodes, FOUND)["P"], "contested")
        self.assertEqual(len(self.failures(nodes)), 1)
        nodes[1]["reviewed"] = reviewed(nodes, "P", "A")
        self.assertEqual(tree.settle(nodes, FOUND)["P"], "standing")
        self.assertEqual(self.failures(nodes), [])
        both = {"A": "refuted", "B": "refuted"}
        self.assertEqual(tree.settle(nodes, both)["P"], "refuted")
        self.assertEqual(self.failures(nodes, both), [])       # a refuted parent claims nothing more

    def test_cj07_a_corrected_sentence_sends_the_review_up(self):
        nodes = small()
        nodes[1]["reviewed"] = reviewed(nodes, "P", "A", before="both paths follow everywhere")
        self.assertEqual(tree.settle(nodes, FOUND)["T"], "contested")
        self.assertIn("T", self.failures(nodes)[0])
        nodes[0]["reviewed"] = reviewed(nodes, "T", "P")
        self.assertEqual(tree.settle(nodes, FOUND)["T"], "standing")
        self.assertEqual(self.failures(nodes), [])

    def test_cj07_a_review_says_why_and_keeps_the_former_sentence(self):
        for change in ({"why": ""}, {"before": "both paths follow"}, {"sha256": "abc"}, {"against": []},
                       {"against": ["ghost"]}, {"by": "someone"}):
            nodes = small()
            nodes[1]["reviewed"] = {**reviewed(nodes, "P", "A"), **change}
            with self.subTest(change=change), self.assertRaises(ValueError):
                tree.validate(nodes)

    def test_cj07_every_parent_of_the_real_tree_was_read_again(self):
        import falsify
        nodes, status, _ = falsify.run()
        self.assertEqual(gate.unread(nodes, status), [])
        by_id = {node["id"]: node for node in nodes}
        self.assertIn("X3a", by_id["X3"]["reviewed"]["against"])
        self.assertIn("before", by_id["X3"]["reviewed"])


if __name__ == "__main__":
    unittest.main()
