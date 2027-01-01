"""CJ08 and CJ10: every check of a leaf turns red on contradicting data and answers untested on none.

Each edit is made on a copy of the files that the verdict names, and the record is never written.
"""
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import evidence
import falsify
import gate
import records
import tree
from checks import REGISTRY
from mutated_records import (BASELINE, CANNOT_TURN_RED, CONTROL, DECODE, EXECUTOR, FIRST, HEALED, PERFECT, PROTOCOL, RED,
                             ROOM, SECOND, SELECTED, TIERS, WITNESS, cells, empty, first_row, page, parted, quality, table,
                             write)

NODES = {node["id"]: node for node in tree.load() if node.get("check")}
CONTRADICTED = ("refuted", "contested")
REPOSITORY = records.REPO


def change_round(engines, duplicate=False):
    """Change the round that would move the RTX median across the target."""
    match = {"campaign": "paired", "device": "nvidia", "input": "128", "variant": "shared", "run": "6"}

    def edit(root):
        fields, rows = table(root / DECODE)
        chosen = [row for row in rows if row["engine"] in engines and
                  all(row[key] == value for key, value in match.items())]
        assert len(chosen) == len(engines)
        write(root / DECODE, fields, rows + chosen if duplicate else [row for row in rows if row not in chosen])
    return edit


def add_fifth_discrepancy(root):
    path = root / WITNESS
    text = path.read_text(encoding="utf-8")
    old = ("| 11 | CUDA | 105 | 25 | two tokens | 0.0393 | the witness | near tie | "
           "as the witness | left the shared prefix earlier, at 23 |")
    new = ("| 11 | CUDA | 105 | 25 | two tokens | 0.0731 | the reference | **to explain** | "
           "as the reference | left the shared prefix earlier, at 23 |")
    assert old in text, old
    path.write_text(text.replace(old, new), encoding="utf-8")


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

    def test_x1_blank_and_invalid_output_digests_cannot_prove_equality(self):
        for where in ({}, {"path": "wasm", "run": "5"}):
            with self.subTest(rows=where):
                result = self.on("X1", cells(BASELINE, where, output_sha256=""))
                self.assertEqual(result.status, "untested")
                self.assertIn("il manque", result.observed)
        for malformed in ("g" * 64, "a" * 63, "a" * 65):
            with self.subTest(value=malformed), self.assertRaisesRegex(falsify.Unreadable, "X1.*output_sha256"):
                self.on("X1", cells(BASELINE, {}, output_sha256=malformed))

    def test_w3c_requires_each_round_on_both_sides(self):
        for engines in (["BitGPU"], ["TacosGPU"], ["BitGPU", "TacosGPU"]):
            with self.subTest(missing=engines):
                result = self.on("W3c", change_round(engines))
                self.assertEqual(result.status, "untested")
                self.assertIn("input=shared 128", result.observed)
        with self.assertRaisesRegex(falsify.Unreadable, "W3c.*6"):
            self.on("W3c", change_round(["BitGPU"], duplicate=True))

    def test_m4_requires_the_baseline_on_the_same_texts(self):
        def shorten(name, present):
            def edit(root):
                data = json.loads((root / name).read_text(encoding="utf-8"))
                baseline = next(row for row in data["quality"] if row["mode"] == "kv8")
                if present:
                    baseline["matches"] = baseline["matches"][:present]
                else:
                    data["quality"].remove(baseline)
                (root / name).write_text(json.dumps(data), encoding="utf-8")
            return edit
        for present in (0, 1):
            # Without one baseline a single pair of texts is left, which only contests.
            for names, status in (((FIRST, SECOND), "untested"), ((FIRST,), "contested"), ((SECOND,), "contested")):
                with self.subTest(present=present, files=names):
                    result = self.on("M4", *(shorten(name, present) for name in names))
                    self.assertEqual(result.status, status)
                    self.assertNotIn(" 0 accords sans protection", " " + result.observed)
                    self.assertIn("relevé incomplet", result.observed)

    def test_m7_and_m8_read_nothing_in_a_run_that_misses_its_controls(self):
        """Rule 1 of research/horizonkv/criteria.md: one position, and 2 % on the loss of `kv8_g16`."""
        lost = [(TIERS[0], "kv4", [385, 402]), (TIERS[0], "kv8_g16", [503, 505]), (TIERS[1], "kv8_g16", [504, 503]),
                (TIERS[0], "kv8_g16", [503, 507], [0.0009, 0.00092]), (SELECTED, "kv8_g16", [505, 507]),
                (CONTROL, "kv8_g16", [504, 507]), (FIRST, "kv4", [383, 404])]
        for name in ("M7", "M8"):
            for change in lost:
                with self.subTest(leaf=name, change=change):
                    result = self.on(name, quality(*change))
                    self.assertEqual(result.status, "untested")
                    self.assertIn("passage écarté", result.observed)
            with self.subTest(leaf=name, change="one position"):
                kept = self.on(name, quality(TIERS[0], "kv4", [385, 403]), quality(TIERS[0], "kv8_g16", [503, 506]))
                self.assertEqual(kept.status, self.recorded[name].status)

    def test_m7_needs_every_form_to_miss_on_two_pairs(self):
        for mode in ("rot4", "c4", "hkv4"):
            with self.subTest(holds_on_one_pair=mode):
                self.assertEqual(self.on("M7", quality(TIERS[0], mode, *PERFECT)).status, "contested")

    def test_x3b_complete_agreement_has_no_margin(self):
        def agree(root):
            text = (root / WITNESS).read_text(encoding="utf-8")
            line = next(line for line in text.splitlines() if "| CUDA |" in line and "0.0143" in line)
            page(WITNESS, ("51 of 56 | 55 of 56", "51 of 56 | 56 of 56"), (line, ""))(root)
        result = self.on("X3b", agree)
        self.assertEqual((result.status, result.units), ("standing", 56))
        self.assertIn("0 écart", result.observed)

    def test_x3_needs_a_new_review_after_a_fifth_gap_with_the_same_verdict(self):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            for path in {path for result in self.recorded.values() for path in result.files}:
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(REPOSITORY / path, root / path)
            add_fifth_discrepancy(root)
            with patch.object(records, "REPO", root):
                nodes, status, _ = falsify.run()
        self.assertEqual((status["X3a"], status["X3c"]), ("refuted", "standing"))
        self.assertEqual(status["X3"], "contested")
        self.assertTrue(any("after X3a" in message for message in gate.unread(nodes, status)))

    def test_x6b_a_wrong_record_of_the_executor_is_seen(self):
        near = "| 12 | 38 | 19 | 7 | 9 | 0.0499 | 7 | 9 |"
        far = "| 13 | 72 | 22 | 7 | 9 | 0.0500 | 7 | 9 |"          # the limit itself is no near tie
        foreign = "| 14 | 40 | 22 | 7 | 9 | 0.0001 | 7 | 8 |"      # a token that is not one of the two candidates
        turned = "| 15 | 73 | 44 | 7 | 9 | -0.2000 | 7 | 9 |"      # candidates given in the wrong order
        for lines, status in (([near], "standing"), ([far], "contested"), ([near, far], "contested"),
                              ([foreign, far], "refuted"), ([turned, far], "refuted"),
                              # Rows 3 and 7 play one request: two gaps there are one observation.
                              ([far.replace("| 13 |", "| 3 |"), far.replace("| 13 |", "| 7 |")], "contested")):
            with self.subTest(gaps=lines):
                self.assertEqual(self.on("X6b", parted(*lines)).status, status)

    def test_x6_a_record_that_does_not_add_up_cannot_stand(self):
        lost = page(EXECUTOR, ("| 52 of 56 | 56 of 56 |", "| 52 of 56 | 55 of 56 |"))
        self.assertEqual(self.on("X6b", lost).status, "untested")
        outside = parted("| 56 | 38 | 19 | 7 | 9 | 0.0900 | 7 | 9 |")       # the rows go from 0 to 55
        self.assertNotEqual(self.on("X6b", outside).status, "standing")
        with self.assertRaisesRegex(falsify.Unreadable, "X6a.*nan"):
            self.on("X6a", page(EXECUTOR, ("| 0.0850 |", "| nan |")))

    def test_x6c_reads_the_processor_only_where_the_executor_parts(self):
        elsewhere = page(EXECUTOR, ("| 11 | 28 | int8 |", "| 11 | 27 | int8 |"))
        result = self.on("X6c", elsewhere)
        self.assertEqual(result.status, "untested")
        self.assertIn("row=11 rule=int8", result.observed)

    def test_m12_each_count_of_a_growth_can_contradict(self):
        row = "| 5 | dense | 3 | 131 | 0 | 0 | 0 | 0 |"
        for wrong in ("1 | 0 | 0 | 0 |", "0 | 1 | 0 | 0 |", "0 | 0 | 1 | 0 |", "0 | 0 | 0 | 1 |", "0 | 0 | 0 |"):
            with self.subTest(counts=wrong):
                self.assertEqual(self.on("M12", page(ROOM, (row, "| 5 | dense | 3 | 131 | " + wrong))).status, "refuted")
        nothing = page(ROOM, (row, "| 5 | dense | 3 | 0 | 0 | 0 | 0 | 0 |"))
        self.assertEqual(self.on("M12", nothing).status, "untested")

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
