"""CJ08 and CJ10: every check of a leaf turns red on contradicting data and answers untested on none.

Each edit is made on a copy of the files that the verdict names, and the record is never written.
"""
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import evidence
import falsify
import records
import tree
from checks import REGISTRY
from mutated_records import CANNOT_TURN_RED, HEALED, PROTOCOL, RED, empty, first_row

NODES = {node["id"]: node for node in tree.load() if node.get("check")}
CONTRADICTED = ("refuted", "contested")
REPOSITORY = records.REPO


class MutationTest(unittest.TestCase):
    def setUp(self):
        self.recorded = {name: falsify.tested(node) for name, node in NODES.items()}
        self.addCleanup(setattr, records, "REPO", REPOSITORY)

    def on(self, name, *edits):
        """The verdict of a leaf on a changed copy of the files that its verdict names."""
        with tempfile.TemporaryDirectory() as work:
            for path in self.recorded[name].files:
                (Path(work) / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(REPOSITORY / path, Path(work) / path)
            for edit in edits:
                edit(Path(work))
            records.REPO = Path(work)
            try:
                return falsify.tested(NODES[name])
            finally:
                records.REPO = REPOSITORY

    def test_cj10_every_leaf_is_mutated_once_or_left_out_with_its_reason(self):
        self.assertEqual(sorted([*RED, *HEALED, *CANNOT_TURN_RED]), sorted(NODES))
        for name, reason in CANNOT_TURN_RED.items():
            with self.subTest(leaf=name):
                self.assertGreater(len(reason.split()), 5)
                self.assertEqual(self.recorded[name].status, "untested")

    def test_cj10_contradicting_data_turns_a_leaf_red(self):
        for name, (status, *edits) in RED.items():
            with self.subTest(leaf=name):
                self.assertNotIn(self.recorded[name].status, CONTRADICTED)
                self.assertIn(status, CONTRADICTED)
                self.assertEqual(self.on(name, *edits).status, status)

    def test_cj10_a_red_leaf_is_red_because_of_the_data(self):
        for name, (status, *edits) in HEALED.items():
            with self.subTest(leaf=name):
                self.assertIn(self.recorded[name].status, CONTRADICTED)
                self.assertNotIn(status, CONTRADICTED)
                self.assertEqual(self.on(name, *edits).status, status)

    def test_cj08_emptied_data_leave_every_leaf_untested(self):
        for name in NODES:
            with self.subTest(leaf=name):
                data = [path for path in self.recorded[name].files if path not in PROTOCOL.get(name, ())]
                self.assertTrue(data)
                self.assertEqual(self.on(name, *(empty(path) for path in data)).status, "untested")

    def test_cj08_no_leaf_stands_when_one_of_its_files_is_empty_or_cut_to_one_row(self):
        for name in NODES:
            for path in self.recorded[name].files:
                for cut in (empty, first_row):
                    with self.subTest(leaf=name, file=path, cut=cut.__name__):
                        try:
                            found = self.on(name, cut(path))
                        except falsify.Unreadable:   # the check of the repository fails, and names the leaf
                            continue
                        if found.status == "standing":   # only if the cut took nothing that the check weighs
                            kept = self.recorded[name]
                            self.assertEqual((found.status, found.units), (kept.status, kept.units))

    def test_cj08_no_leaf_stands_without_one_of_the_cells_it_needs(self):
        for name, node in NODES.items():
            data = REGISTRY[node["check"]]()
            for cell in [cell for block in node["needs"] for cell in evidence.cells(block)]:
                with self.subTest(leaf=name, missing=cell):
                    kept = [entry for entry in data.readings
                            if any(entry.labels.get(label) != value for label, value in cell.items())]
                    self.assertNotEqual(evidence.judge(node, data._replace(readings=kept)).status, "standing")

    def test_cj08_no_reading_disappears_unseen(self):
        """W1 reads 95 series in 25 sessions: with one series left in each, it must not stand."""
        for name, node in NODES.items():
            data = REGISTRY[node["check"]]()
            for index, entry in enumerate(data.readings):
                with self.subTest(leaf=name, gone=entry.labels):
                    self.assertTrue(evidence.missing(node["needs"], data.readings[:index] + data.readings[index + 1:]))

    def test_cj08_a_page_that_no_longer_gives_the_protocol_stops_the_check(self):
        for name, pages in PROTOCOL.items():
            for path in pages:
                with self.subTest(leaf=name, page=path), self.assertRaises(falsify.Unreadable):
                    self.on(name, empty(path))


if __name__ == "__main__":
    unittest.main()
