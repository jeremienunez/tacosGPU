"""CJ01 to CJ07: the tree of conjectures as a check, on small trees and on a copy of the repository."""
from pathlib import Path
import csv
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
STUDY = ROOT / "research" / "conjectures"
sys.path.insert(0, str(STUDY))
import gate  # noqa: E402
import review  # noqa: E402
import tree  # noqa: E402

TABLE = ("id,parent,kind,bears,status,units,observed,threshold,check,files\n"
         "A,T,leaf,yes,standing,1,o,t,c,data/a.csv@aaaaaaaaaaaa; data/b.csv@bbbbbbbbbbbb\n"
         "B,T,leaf,yes,standing,1,o,t,c,data/b.csv@bbbbbbbbbbbb\n")
MATRIX = ("| Scenario | Expected | Status |\n|---|---|---|\n"
          "| W03 | BitGPU comparison | {w03} |\n"
          "| [RD01](../features/readme.feature) | A figure follows | Planned in the registry. [Passed on Linux](x.md) |\n"
          "| T01/T02 | Sustained mobile | {t01} |\n"
          "| [Q15–16](../features/quantization.feature) | Four rows | [Passed on x86-64](y.md) |\n")
RULES = ("# Decision rules\n\nWritten before any run.\n\n"
         "## 1. `first` — a rule\n\nTwo series of three refute.\n\n"
         "## 2. `second` — another rule\n\nOne row that is not zero refutes.\n")
KNOWN = {"bdd_w03", "bdd_t01", "bdd_q15", "bdd_rd01_figures_follow"}


def node(name, kind="leaf", parent="T", **more):
    base = {"id": name, "parent": parent, "kind": kind, "statement": "a claim"}
    if kind == "leaf":
        base.update(forbids="what it forbids", next_test="a test to run", evidence={"kind": "exact"},
                    needs=[{"session": ["one"]}])
    return {**base, **more}


def judged(leaves, statuses, matrix=None, rules=RULES, top="all", read=True):
    """Every reason to fail for a small tree: its root, these leaves and their verdicts.

    `read`: the sentence of the root was read again after each leaf that was contradicted without weighing.
    """
    root = node("T", kind=top, parent=None)
    nodes = [root] + leaves
    against = review.due(root, leaves, statuses)
    if read and against:
        root["reviewed"] = {"against": [leaf["id"] for leaf in against], "why": "it does not say what they said",
                            "sha256": review.digest(root, against, statuses)}
    tree.validate(nodes)
    status = tree.settle(nodes, statuses)
    return gate.judge(nodes, status, KNOWN, matrix or MATRIX.format(w03="Planned.", t01="Planned."), rules)


class ConjecturesTests(unittest.TestCase):
    def one(self, failures, *words):
        """One reason to fail, and it names what it must."""
        self.assertEqual(len(failures), 1, failures)
        for word in words:
            self.assertIn(word, failures[0])

    def test_cj01_a_recorded_file_changed(self):
        now = {"data/a.csv": "aaaaaaaaaaaa", "data/b.csv": "cccccccccccc"}
        self.one(gate.changed(TABLE, now.__getitem__), "data/b.csv changed", "read by A, B", "falsify.py")
        now["data/b.csv"] = "bbbbbbbbbbbb"
        self.assertEqual(gate.changed(TABLE, now.__getitem__), [])

    def test_cj01_a_recorded_file_is_gone(self):
        def digest(path):
            if path == "data/a.csv":
                raise FileNotFoundError(path)
            return "bbbbbbbbbbbb"
        self.one(gate.changed(TABLE, digest), "data/a.csv is missing", "read by A")

    def test_cj01_the_tree_changed_and_the_verdicts_did_not(self):
        written = {"verdicts.csv": "new", "ARBRE.fr.md": "same"}
        self.one(gate.stale(written, {"verdicts.csv": "old", "ARBRE.fr.md": "same"}), "verdicts.csv", "falsify.py")
        self.one(gate.stale(written, {"verdicts.csv": "new"}), "ARBRE.fr.md")
        self.assertEqual(gate.stale(written, dict(written)), [])

    def test_cj01_on_a_copy_of_the_repository(self):
        with open(STUDY / "verdicts.csv", newline="", encoding="utf-8") as handle:
            read = sorted({entry.rsplit("@", 1)[0] for row in csv.DictReader(handle)
                           for entry in filter(None, row["files"].split("; "))})
        page = next(path for path in read if path.endswith(".md"))
        with tempfile.TemporaryDirectory() as work:
            copy = Path(work)
            shutil.copytree(STUDY, copy / "research" / "conjectures", ignore=shutil.ignore_patterns("__pycache__"))
            shutil.copytree(ROOT / "features", copy / "features")
            for path in read + ["docs/BDD.md", "scripts/check_conjectures.py"]:
                (copy / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / path, copy / path)

            def run(script):
                return subprocess.run([sys.executable, "-B", str(copy / script)], capture_output=True, text=True)

            self.assertEqual(run("scripts/check_conjectures.py").returncode, 0)
            with open(copy / page, "a", encoding="utf-8") as handle:
                handle.write("\n")
            before = (copy / "research/conjectures/verdicts.csv").read_text(encoding="utf-8")
            failed = run("scripts/check_conjectures.py")
            self.assertEqual(failed.returncode, 1)
            self.one(failed.stdout.strip().splitlines(), f"{page} changed", "read by")
            self.assertEqual(run("research/conjectures/falsify.py").returncode, 0)
            self.assertEqual(run("scripts/check_conjectures.py").returncode, 0)
            self.assertNotEqual((copy / "research/conjectures/verdicts.csv").read_text(encoding="utf-8"), before)
            (copy / page).unlink()
            lines = run("scripts/check_conjectures.py").stdout.strip().splitlines()
            self.assertEqual(len(lines), 2, lines)
            self.assertIn(f"{page} is missing; read by", lines[0])
            self.assertIn("its test cannot read the record", lines[1])

    def test_a_test_that_cannot_read_the_record_names_its_leaf(self):
        import falsify

        def gone():
            raise LookupError("docs/PAGE.md no longer says: 32 replays")
        kept, falsify.REGISTRY = falsify.REGISTRY, {"page.sentence": gone}
        try:
            with self.assertRaises(falsify.Unreadable) as raised:
                falsify.verdicts([node("T", kind="all", parent=None), node("A", check="page.sentence")])
        finally:
            falsify.REGISTRY = kept
        self.assertIn("A: its test cannot read the record", str(raised.exception))
        self.assertIn("docs/PAGE.md no longer says", str(raised.exception))

    def test_cj02_a_kept_claim_is_refuted(self):
        leaves = [node("A"), node("B"), node("C")]
        self.one(judged(leaves, {"A": "refuted", "B": "standing", "C": "refuted"}), "root T", "A, C", "lesson")
        aside = [node("A", bears=False, revised_by="B", lesson="no longer believed"), node("B"),
                 node("C", bears=False, revised_by="B", lesson="no longer believed")]
        self.assertEqual(judged(aside, {"A": "refuted", "B": "standing", "C": "refuted"}), [])
        mixed = [node("A"), node("B"), node("C", bears=False, revised_by="B", lesson="no longer believed")]
        self.one(judged(mixed, {"A": "refuted", "B": "standing", "C": "refuted"}), "refuted by A:")

    def test_cj02_one_way_among_several_is_refuted(self):
        leaves = [node("A"), node("B")]
        self.assertEqual(judged(leaves, {"A": "refuted", "B": "standing"}, top="any"), [])
        self.one(judged(leaves, {"A": "refuted", "B": "refuted"}, top="any"), "A, B")

    def test_cj07_a_parent_is_read_again_before_it_stands(self):
        leaves = [node("A", bears=False, revised_by="B", lesson="no longer believed"), node("B")]
        for status in ("refuted", "contested"):
            with self.subTest(status=status):
                found = {"A": status, "B": "standing"}
                self.one(judged(leaves, found, read=False), "sentence of T", "after A", "review.py T")
                self.assertEqual(judged(leaves, found), [])

    def test_cj03_open_claims_do_not_block(self):
        leaves = [node("A", scenario=["bdd_w03"]), node("B"), node("C")]
        self.assertEqual(judged(leaves, {"A": "contested", "B": "untested", "C": "standing"}), [])

    def test_cj04_a_leaf_names_a_scenario_that_does_not_exist(self):
        self.one(judged([node("A", scenario=["bdd_zz99"])], {"A": "standing"}), "A names", "bdd_zz99", "features/")
        self.assertEqual(judged([node("A", scenario=["bdd_w03"])], {"A": "standing"}), [])

    def test_cj04_a_scenario_is_a_whole_tag(self):
        for wrong in ("W03", ["W03"], [], ["bdd_w03", 3]):
            with self.subTest(scenario=wrong), self.assertRaises(ValueError):
                tree.validate([node("T", kind="all", parent=None), node("A", scenario=wrong)])

    def test_cj05_the_matrix_says_passed_too_early(self):
        passed = MATRIX.format(w03="Passed on three GPUs", t01="[Passed on Android](z.md)")
        for status in ("contested", "untested"):
            leaves = [node("A", scenario=["bdd_w03"]), node("B", scenario=["bdd_w03"])]
            with self.subTest(status=status):
                self.one(judged(leaves, {"A": "standing", "B": status}, matrix=passed), "Passed for W03", f"B is {status}")
        standing = [node("A", scenario=["bdd_w03"]), node("B", scenario=["bdd_t01"])]
        self.assertEqual(judged(standing, {"A": "standing", "B": "standing"}, matrix=passed), [])
        self.one(judged(standing, {"A": "standing", "B": "untested"}, matrix=passed), "Passed for T01", "B is untested")

    def test_cj05_planned_then_passed_elsewhere_is_not_passed(self):
        leaves = [node("A", scenario=["bdd_rd01_figures_follow"]), node("B", scenario=["bdd_w03"])]
        self.assertEqual(judged(leaves, {"A": "untested", "B": "contested"}), [])

    def test_cj05_a_leaf_set_aside_does_not_hold_a_scenario_back(self):
        passed = MATRIX.format(w03="Passed on three GPUs", t01="Planned.")
        leaves = [node("A", scenario=["bdd_w03"]),
                  node("B", scenario=["bdd_w03"], bears=False, revised_by="A", lesson="set aside")]
        self.assertEqual(judged(leaves, {"A": "standing", "B": "refuted"}, matrix=passed), [])

    def test_cj05_rows_of_several_scenarios(self):
        table = gate.rows(MATRIX.format(w03="Planned.", t01="Planned."))
        self.assertEqual(sorted(table), ["Q15", "Q16", "RD01", "T01", "T02", "W03"])
        self.one(judged([node("A", scenario=["bdd_q15"])], {"A": "contested"}), "Passed for Q15", "A is contested")
        missing = MATRIX.format(w03="Planned.", t01="Planned.").replace("| W03 |", "| W04 |")
        self.one(judged([node("A", scenario=["bdd_w03"])], {"A": "standing"}, matrix=missing), "no row W03")

    def test_cj06_the_rule_of_a_trial_changed(self):
        kept = {"trial": "first", "sha256": gate.rule(RULES, "first")}
        leaves = [node("A", check="trial.first", rule=kept)]
        self.assertEqual(judged(leaves, {"A": "standing"}), [])
        self.one(judged(leaves, {"A": "standing"}, rules=RULES.replace("Two series", "One series")),
                 "trial first", "changed", "new name")
        later = RULES.replace("One row", "A single row") + "\n## 3. `third` — a new rule\n\nWritten later.\n"
        self.assertEqual(judged(leaves, {"A": "standing"}, rules=later), [])
        self.one(judged(leaves, {"A": "standing"}, rules=RULES.replace("`first`", "`renamed`")), "no single rule named first")

    def test_cj06_a_trial_records_its_rule(self):
        self.one(judged([node("A", check="trial.first")], {"A": "standing"}), "A is a trial", "no rule")
        with self.assertRaises(ValueError):
            tree.validate([node("T", kind="all", parent=None), node("A", rule={"trial": "first", "sha256": "abc"})])

    def test_the_repository_passes_today(self):
        done = subprocess.run([sys.executable, "-B", str(ROOT / "scripts" / "check_conjectures.py")],
                              capture_output=True, text=True)
        self.assertEqual((done.returncode, done.stderr), (0, ""), done.stdout)
        self.assertIn("leaves follow the record", done.stdout)

    def test_cj06_the_digest_to_record_is_the_one_the_tree_holds(self):
        kept = {node["rule"]["trial"]: node["rule"]["sha256"] for node in tree.load() if node.get("rule")}
        self.assertEqual(sorted(kept), ["crossover", "floors", "kv_threshold", "native_card"])
        for trial, digest in kept.items():
            done = subprocess.run([sys.executable, "-B", str(STUDY / "gate.py"), trial], capture_output=True, text=True)
            self.assertEqual(done.stdout.strip(), digest)


if __name__ == "__main__":
    unittest.main()
