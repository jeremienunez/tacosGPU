import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import csv
import io
import re
from collections import Counter

import evidence
import falsify
import records
import tree
from checks import REGISTRY

OUTPUT_NAMES = ("verdicts.csv", "ARBRE.fr.md")


class FalsifyTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.nodes, cls.status, cls.outputs = falsify.run()

    def test_two_runs_give_the_same_two_texts(self):
        _, _, again = falsify.run()
        self.assertEqual(set(self.outputs), set(OUTPUT_NAMES))
        self.assertEqual(set(again), set(OUTPUT_NAMES))
        for name in OUTPUT_NAMES:
            with self.subTest(name=name):
                self.assertEqual(
                    self.outputs[name].encode("utf-8"),
                    again[name].encode("utf-8"),
                )

    def test_committed_files_equal_what_run_gives(self):
        for name in OUTPUT_NAMES:
            with self.subTest(name=name):
                committed = (falsify.HERE / name).read_text(encoding="utf-8")
                self.assertEqual(committed, self.outputs[name])

    def test_registry_and_tree_checks_match_one_to_one(self):
        leaf_checks = Counter(
            node["check"]
            for node in self.nodes
            if node["kind"] == "leaf" and node.get("check")
        )
        self.assertEqual(set(leaf_checks), set(REGISTRY))
        for name in sorted(REGISTRY):
            with self.subTest(name=name):
                self.assertEqual(leaf_checks[name], 1)
        for node in self.nodes:
            if node.get("check"):
                with self.subTest(node=node["id"]):
                    self.assertIn(node["check"], REGISTRY)

    def test_verdict_rows_hold_known_statuses_and_existing_files(self):
        reader = csv.DictReader(
            io.StringIO(self.outputs["verdicts.csv"], newline="")
        )
        table = list(reader)
        self.assertTrue(table)
        for row in table:
            with self.subTest(node=row["id"], field="status"):
                self.assertIn(row["status"], evidence.STATUSES)
            if not row["files"]:
                continue
            for entry in row["files"].split("; "):
                with self.subTest(node=row["id"], entry=entry):
                    match = re.fullmatch(r"(.+)@([0-9a-fA-F]{12})", entry)
                    self.assertIsNotNone(match)
                    path, expected = match.groups()
                    target = records.REPO / path
                    self.assertTrue(target.exists(), f"{path} does not exist")
                    self.assertEqual(records.digest(path), expected)

    def test_a_verdict_row_says_what_its_evidence_is_and_what_carries_it(self):
        for row in csv.DictReader(io.StringIO(self.outputs["verdicts.csv"], newline="")):
            with self.subTest(node=row["id"]):
                self.assertEqual(row["evidence"] in evidence.KINDS, row["kind"] == "leaf")
                if row["kind"] == "leaf" and row["status"] != "untested":
                    self.assertIn(row["support"], evidence.SUPPORT)
                    self.assertEqual(int(row["against"]) > 0, row["status"] in ("refuted", "contested"))
                    self.assertGreaterEqual(int(row["units"]), int(row["against"]))
                else:
                    self.assertEqual(row["support"], "")
                if row["evidence"] in ("repeats", "unpaired"):
                    self.assertNotEqual(row["status"], "refuted")

    def test_the_page_shows_the_kind_the_support_and_the_former_sentence(self):
        page = self.outputs["ARBRE.fr.md"]
        for kind in ("compte exact, 0 contre sur 15, appui : répliqué", "répétitions d'une seule session, "):
            self.assertIn(f"  - Preuve : {kind}", page)
        parents = [node for node in self.nodes if node.get("reviewed")]
        self.assertTrue(parents)
        for node in parents:
            with self.subTest(node=node["id"]):
                self.assertIn(f"Phrase relue après {', '.join(node['reviewed']['against'])} : ", page)
                self.assertIn(node["reviewed"].get("before", ""), page)
        self.assertEqual(page.count("  - Preuve : "), sum(1 for node in self.nodes if node.get("check")))

    def test_outputs_hold_no_date_and_no_machine_folder(self):
        patterns = (
            r"20[0-9]{2}-[0-9]{2}-[0-9]{2}",
            r"/home/",
            r"/media/",
        )
        for name in OUTPUT_NAMES:
            for pattern in patterns:
                with self.subTest(name=name, pattern=pattern):
                    self.assertNotRegex(self.outputs[name], pattern)

    def test_root_status_follows_its_bearing_children(self):
        root = next(node for node in self.nodes if node["parent"] is None)
        bearing = [
            child
            for child in tree.children(self.nodes, root["id"])
            if child.get("bears", True)
        ]
        self.assertTrue(bearing)
        expected = tree.carry(
            root["kind"],
            [self.status[child["id"]] for child in bearing],
        )
        self.assertEqual(self.status[root["id"]], expected)

    def test_every_untested_leaf_names_its_next_test(self):
        for node in self.nodes:
            if node["kind"] == "leaf" and self.status[node["id"]] == "untested":
                with self.subTest(node=node["id"]):
                    self.assertTrue((node.get("next_test") or "").strip())


if __name__ == "__main__":
    unittest.main()
