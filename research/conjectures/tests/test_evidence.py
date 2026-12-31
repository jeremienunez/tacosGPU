"""CJ08 and CJ09: what the data must cover, and what each kind of evidence can decide."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import evidence
import tree
from evidence import found, reading

NEEDS = [{"device": ["phone"], "session": ["1", "2"]}]


def leaf(kind="independent", needs=None, **more):
    return {"id": "A", "kind": "leaf", "check": "a.test", "evidence": {"kind": kind, **more},
            "needs": NEEDS if needs is None else needs}


def readings(*against, device="phone", session=None):
    return [reading(value, device=device, session=session or index + 1) for index, value in enumerate(against)]


def judge(node, table, text=lambda: "text"):
    return evidence.judge(node, found(table, text, "data.csv"))


class EvidenceTest(unittest.TestCase):
    def test_cj08_nothing_read_is_untested(self):
        result = judge(leaf(), [], lambda: f"{min([])}")
        self.assertEqual((result.status, result.units, result.support), ("untested", 0, ""))
        self.assertIn("device=phone session=1", result.observed)

    def test_cj08_a_missing_cell_is_untested_and_named(self):
        result = judge(leaf(), readings(False))
        self.assertEqual(result.status, "untested")
        self.assertIn("il manque : device=phone session=2", result.observed)
        self.assertEqual(judge(leaf(), readings(False, False)).status, "standing")

    def test_cj08_a_range_names_each_of_its_values(self):
        needs = [{"row": "1..3"}]
        rows = [reading(False, device="d", session=1, row=row) for row in (1, 3)]
        self.assertEqual(evidence.missing(needs, rows), [{"row": "2"}])

    def test_cj08_contradicting_data_speak_even_when_a_part_is_missing(self):
        result = judge(leaf(kind="exact"), readings(True), lambda: f"{min([])}")
        self.assertEqual(result.status, "refuted")
        self.assertIn("il manque", result.observed)

    def test_a_sentence_that_fails_on_whole_data_is_an_error(self):
        with self.assertRaises(ValueError):
            judge(leaf(), readings(False, False), lambda: f"{min([])}")

    def test_cj09_one_exact_gap_refutes(self):
        self.assertEqual(judge(leaf(kind="exact"), readings(True, False)).status, "refuted")

    def test_cj09_two_independent_observations_refute_and_one_contests(self):
        self.assertEqual(judge(leaf(), readings(True, False)).status, "contested")
        self.assertEqual(judge(leaf(), readings(True, True)).status, "refuted")

    def test_cj09_repeats_of_one_session_count_once(self):
        result = judge(leaf(needs=[{"session": ["1"]}]), readings(True, True, True, session=1))
        self.assertEqual((result.status, result.against, result.support), ("contested", 3, "one observation"))

    def test_cj09_declared_repeats_never_refute(self):
        node = leaf(kind="repeats", needs=[{"session": ["1"]}])
        self.assertEqual(judge(node, readings(*[True] * 9, session=1)).status, "contested")
        with self.assertRaises(ValueError):  # a second session makes them independent: say so
            judge(node, readings(False, False))

    def test_cj09_an_unpaired_comparison_never_refutes(self):
        self.assertEqual(judge(leaf(kind="unpaired"), readings(True, True)).status, "contested")

    def test_cj09_a_rule_written_before_the_measure_sets_its_own_count(self):
        node = leaf(kind="rule", refutes=2, by=["pair"], needs=[{"session": ["1"]}])
        table = [reading(pair < 3, device="desk", session=1, pair=pair) for pair in (1, 2, 3)]
        result = judge(node, table)
        self.assertEqual((result.status, result.support), ("refuted", "one observation"))
        self.assertEqual(judge(node, table[1:]).status, "contested")

    def test_cj09_the_unit_and_its_group_follow_the_leaf(self):
        two = [reading(True, device=device, session=1, campaign="a") for device in ("phone", "desk")]
        needs = [{"session": ["1"]}]
        self.assertEqual(judge(leaf(needs=needs), two).status, "refuted")
        self.assertEqual(judge(leaf(needs=needs, by=["campaign"]), two).status, "contested")
        self.assertEqual(judge(leaf(needs=needs, within=["device"]), two).status, "contested")
        with self.assertRaises(LookupError):
            judge(leaf(needs=needs, by=["campain"]), two)

    def test_cj09_support_says_how_the_verdict_is_held(self):
        cases = (("one observation", readings(False, False, session=1), [{"session": ["1"]}]),
                 ("replicated", readings(False, False), NEEDS),
                 ("independent devices", readings(False) + readings(False, device="desk"), [{"session": ["1"]}]))
        for support, table, needs in cases:
            with self.subTest(support=support):
                self.assertEqual(judge(leaf(needs=needs), table).support, support)
        # The support of a refutation counts what contradicts, not all that was read.
        table = readings(True, session=1) + readings(False, device="desk")
        self.assertEqual(judge(leaf(kind="exact", needs=[{"session": ["1"]}]), table).support, "one observation")

    def test_a_leaf_declares_its_evidence_and_its_coverage(self):
        rule = {"trial": "t", "sha256": "0" * 64}
        wrong = {"no evidence": {"evidence": None}, "unknown kind": {"evidence": {"kind": "seen twice"}},
                 "unknown key": {"evidence": {"kind": "exact", "than": 2}}, "by is a word": {"evidence": {"kind": "exact", "by": "device"}},
                 "no coverage": {"needs": None}, "empty coverage": {"needs": []}, "empty cell": {"needs": [{"device": []}]},
                 "a count without a rule": {"evidence": {"kind": "independent", "refutes": 1}},
                 "a rule without its count": {"evidence": {"kind": "rule"}, "rule": rule},
                 "a rule never written": {"evidence": {"kind": "rule", "refutes": 2}}}
        for name, change in wrong.items():
            with self.subTest(case=name), self.assertRaises(ValueError):
                evidence.declared({**leaf(), **change})
        evidence.declared(leaf())
        evidence.declared({**leaf(kind="rule", refutes=2), "rule": rule})
        evidence.declared({"id": "B", "next_test": "measure", "evidence": {"kind": "exact"}})

    def test_a_verdict_has_a_known_status(self):
        with self.assertRaises(ValueError):
            evidence.verdict("done", "text", 1)


class RecordedLeavesTest(unittest.TestCase):
    """The same rules on what the checks read today."""
    @classmethod
    def setUpClass(cls):
        from checks import REGISTRY
        cls.read = [(node, REGISTRY[node["check"]]()) for node in tree.load() if node.get("check")]

    def test_cj08_without_any_one_required_cell_no_leaf_stands(self):
        for node, data in self.read:
            calm = [entry._replace(against=False) for entry in data.readings]
            for block in node["needs"]:
                for cell in evidence.cells(block):
                    left = [entry for entry in calm if any(entry.labels.get(key) != cell[key] for key in cell)]
                    with self.subTest(leaf=node["id"], cell=cell):
                        self.assertEqual(evidence.judge(node, data._replace(readings=left)).status, "untested")

    def test_cj09_all_contradicting_gives_what_the_kind_allows(self):
        most = {"exact": "refuted", "repeats": "contested", "unpaired": "contested", "rule": "refuted"}
        for node, data in self.read:
            if not data.readings:
                continue
            result = evidence.judge(node, data._replace(readings=[entry._replace(against=True) for entry in data.readings]))
            with self.subTest(leaf=node["id"]):
                if node["evidence"]["kind"] == "independent":
                    self.assertEqual(result.status, "contested" if result.support == "one observation" else "refuted")
                else:
                    self.assertEqual(result.status, most[node["evidence"]["kind"]])


if __name__ == "__main__":
    unittest.main()
