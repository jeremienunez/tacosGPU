"""RD01 to RD12: the README follows the repository, on copies of the real files."""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from readme.facts import load
from readme.links import broken
from readme.text import review

README = (ROOT / "README.md").read_text(encoding="utf-8")


class ReadmeTests(unittest.TestCase):
    def setUp(self):
        self.facts = load(ROOT)

    def changed(self, path, old, new):
        """The facts of the same repository, with one source changed."""
        with tempfile.TemporaryDirectory() as work:
            for source in {fact.source for fact in self.facts.values()}:
                (Path(work) / source).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / source, Path(work) / source)
            text = (Path(work) / path).read_text(encoding="utf-8")
            self.assertIn(old, text)
            (Path(work) / path).write_text(text.replace(old, new), encoding="utf-8")
            return load(Path(work))

    def lines(self, text):
        return [(a, b) for a, b in zip(README.splitlines(), text.splitlines()) if a != b]

    def test_rd01_the_readme_agrees_today(self):
        self.assertEqual(review(README, self.facts), (README, []))

    def test_rd01_a_measurement_changes(self):
        facts = self.changed("research/prefill/profile/sharing-sessions.csv", "118.72489", "121.5")
        text, problems = review(README, facts)
        self.assertEqual([(a.replace("118.72", "121.50"), b) for a, b in self.lines(text)],
                         [(b, b) for _, b in self.lines(text)])
        self.assertEqual(len(self.lines(text)), 1)
        line = next(n for n, row in enumerate(README.splitlines(), 1) if "118.72" in row)
        self.assertEqual(len(problems), 1)
        for part in (f"README.md:{line}:", "118.72", "121.50", "sharing-sessions.csv"):
            self.assertIn(part, problems[0])
        self.assertEqual(review(text, facts), (text, []))

    def test_rd01_the_model_file_changes(self):
        facts = self.changed("crates/tacosgpu-cli/src/model.rs", "248_302_272", "260_046_848")
        text, problems = review(README, facts)
        stale = [n for n, row in enumerate(re.sub(r'alt="[^"]*"', "", text).splitlines(), 1) if re.search(r"236\.8 MiB|348\.8 MiB|684\.8 MiB", row)]
        # A figure that carries no marker is never rewritten. It is refused, with its line.
        for line in stale:
            self.assertIn(f"README.md:{line}: 236.8 MiB has no source.", "\n".join(problems))
        self.assertTrue(any("answer/light.svg" in line for line in problems))
        self.assertIn("| **File + cache** | **360 MiB** | **696 MiB** |", text)

    def test_rd02_a_section_is_rewritten(self):
        text = "Moved and reworded: <!--facts file-->only 200 MiB<!--/facts--> to fetch."
        self.assertEqual(review(text, self.facts)[0], text.replace("200", "236.8"))
        self.assertEqual(review("No marker, 236.8 MiB, Rust 1.81+.", self.facts)[1], [])
        for text, named in [("One\n\n777.7 MiB here.", "README.md:3: 777.7 MiB"),
                            ("A <!--facts nope-->1<!--/facts-->", "nope"),
                            ("A <!--facts file-->no figure<!--/facts-->", "file"),
                            ("A <!--facts file-->236.8 MiB", "never closed"),
                            ("<!--facts file-->236.8 MiB<!--/facts--> to fetch.", "cut the paragraph")]:
            problems = review(text, self.facts)[1]
            self.assertEqual(len(problems), 1, (text, problems))
            self.assertIn(named, problems[0])
        for text in ["```sh\nrun --size 777.7 MiB\n```", "`777.7 MiB`", "[a](b/777.7ms.md)"]:
            self.assertEqual(review(text, self.facts)[1], [], text)

    def test_rd02_units_and_layout_may_change(self):
        for old, new in [("| 0.95 s |", "| 59.1 ms |"), ("**9 KiB**", "**236.8 MiB**")]:
            name = "four.taco.first" if "s |" in old else "file"
            text = f"<!--facts {name}-->\n\n{old}\n\n<!--/facts-->"
            self.assertEqual(review(text, self.facts)[0], text.replace(old, new))

    def test_rd03_the_rust_version(self):
        facts = self.changed("Cargo.toml", 'rust-version = "1.81"', 'rust-version = "1.90"')
        text, problems = review(README, facts)
        self.assertNotIn("1.81", text)
        self.assertNotIn("rust-181", text)
        self.assertIn("badge/Rust-1.90%2B-", text)
        self.assertIn('alt="Rust 1.90+"', text)
        self.assertGreater(len(problems), 1)
        self.assertEqual(broken(ROOT, text), [])

    def test_rd04_a_drawing_is_not_reworded(self):
        facts = self.changed("research/baseline/README.md", "127.24", "130.50")
        text, problems = review(README, facts)
        alt = re.search(r'alt="128 tokens at measured speed[^"]*"', README)[0]
        self.assertIn(alt, text)
        self.assertTrue(any("race/light.svg" in line and "draw" in line for line in problems), problems)
        self.assertTrue(any("race/light.svg" in line for line in review(text, facts)[1]))

    def test_rd05_links(self):
        self.assertEqual(broken(ROOT, README), [])
        text = "[a](docs/NOPE.md) [b](#nope) [c](docs/MODEL.md#nope) <img src=\"nope.svg\">\n[d](docs/MODEL.md#pinned-files)"
        self.assertEqual([line.split(": ")[1] for line in broken(ROOT, text)],
                         ["docs/NOPE.md", "#nope", "docs/MODEL.md#nope", "nope.svg"])

    def test_rd06_a_model_gets_its_engine(self):
        facts = self.changed("web/site/models.mjs", 'name: "Bonsai 2.5 27B", engine: null',
                             'name: "Bonsai 2.5 27B", engine: "tacosgpu"')
        text, _ = review(README, facts)
        self.assertIn("Bonsai 2 9B and Bonsai 2.5 27B<!--/facts-->", text)
        self.assertIn("<!--facts models.wait-->None<!--/facts-->", text)

    def test_rd08_what_runs(self):
        part = README.split("## What runs today")[1].split("\n## ")[0]
        rows = {row.split(" | ")[0][2:]: row for row in part.splitlines() if row.startswith("| Bonsai")}
        menu = dict(re.findall(r'name: "([^"]+)", engine: (null|"\w+")', (ROOT / "web/site/models.mjs").read_text(encoding="utf-8")))
        admitted = re.findall(r'name: "Ternary-(.+)-PTQ1_0', (ROOT / "crates/tacosgpu-cli/src/admitted.rs").read_text(encoding="utf-8"))
        self.assertEqual(list(rows), ["Bonsai 1.7B", *(name.replace("-", " ") for name in admitted)])
        self.assertEqual(set(rows), set(menu))
        for name, row in rows.items():
            tag = name.split()[-1].lower()
            size, context = ("file", "trained") if tag == "1.7b" else (f"file.{tag}", f"context.{tag}")
            self.assertIn(f"| {self.facts[size].text} | {self.facts[context].text} |", row)
            self.assertEqual(row.rstrip(" |").endswith("No"), menu[name] == "null", row)
        facts = self.changed("crates/tacosgpu-cli/src/admitted.rs", "949_549_920", "1_073_741_824")
        self.assertIn("| 1,024 MiB |", review(README, facts)[0])

    def test_rd12_the_points_of_a_stage(self):
        todo = (ROOT / "TODO.md").read_text(encoding="utf-8")
        line = next(row for row in todo.splitlines() if row.startswith("- [ ] <!-- eta:S5/"))
        before = re.search(r"<!--facts stage\.s5-->(\d+) of (\d+)<!--/facts-->", README)
        text, problems = review(README, self.changed("TODO.md", line, line.replace("[ ]", "[x]", 1)))
        after = re.search(r"<!--facts stage\.s5-->(\d+) of (\d+)<!--/facts-->", text)
        self.assertGreater(int(after[1]), int(before[1]))
        self.assertEqual(after[2], before[2])
        self.assertEqual(len(problems), 1, problems)

    def test_rd07_the_check_writes_nothing(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        for command in ("python3 scripts/tests/test_readme.py", "python3 scripts/readme_facts.py", "node --test web/tests/readme-banners.mjs"):
            self.assertIn(f"- run: {command}\n", workflow)
        self.assertRegex(workflow, r"(?m)^permissions:\n  contents: read$")
        self.assertNotIn("contents: write", workflow)
        before = (ROOT / "README.md").read_bytes()
        subprocess.run([sys.executable, str(ROOT / "scripts/readme_facts.py")], check=True, capture_output=True)
        self.assertEqual((ROOT / "README.md").read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
