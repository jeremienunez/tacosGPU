"""Tests for weighted progress, conservative ETA and generated SVGs."""
from pathlib import Path
import sys
import subprocess
import tempfile
import unittest
from xml.etree import ElementTree

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from roadmap.tasks import parse, totals
from roadmap.history import DAY, estimate, snapshots
from roadmap.render import render


def sample(done=(), weight=3):
    return parse("\n".join(
        f"- [{'x' if i in done else ' '}] <!-- eta:S{i}/task-{i}:{weight} --> evidence"
        for i in range(7)))


class RoadmapTests(unittest.TestCase):
    def test_real_backlog(self):
        root = Path(__file__).resolve().parents[2]
        tasks = parse((root / "TODO.md").read_text())
        self.assertIn("physical-arm", tasks)
        self.assertIn("mvp-gate", tasks)
        self.assertNotIn("optional", tasks)
        self.assertGreater(totals(tasks)[1], 0)

    def test_validation(self):
        valid = "\n".join(f"- [ ] <!-- eta:S{i}/task-{i}:3 --> evidence" for i in range(7))
        for invalid in (
            valid + "\n- [x] <!-- eta:S0/task-0:3 --> duplicate",
            valid.replace("task-0:3", "task-0:4"),
            valid.replace("S0/", "S7/"),
            valid.replace("- [ ] <!-- eta:S0", "- [ ] extra <!-- eta:S0"),
            valid.replace("<!-- eta:S0", "<!-- eta:S0", 1) + "\n  <!-- eta:broken -->",
            "\n".join(valid.splitlines()[1:]),
        ):
            with self.subTest(invalid=invalid):
                with self.assertRaises(ValueError):
                    parse(invalid)
        self.assertEqual(totals(sample([0, 1])), (6, 21))

    def test_weighted(self):
        tasks = sample([0])
        from dataclasses import replace
        tasks["task-0"] = replace(tasks["task-0"], weight=8)
        self.assertEqual(totals(tasks), (8, 26))

    def test_history(self):
        initial, partial, current = sample(), sample([0]), sample([0, 1, 2])
        history = [(0, None), (DAY, initial), (3 * DAY, partial), (8 * DAY, current)]
        self.assertIsNone(estimate(current, history, 6 * DAY))
        self.assertEqual(estimate(current, history, 15 * DAY), (19, 19))
        self.assertIsNone(estimate(current, history, 40 * DAY))
        self.assertIsNone(estimate(current, [(DAY, initial), (8 * DAY, current)], 15 * DAY))
        self.assertIsNone(estimate(current, history[:-1], 15 * DAY))
        self.assertIsNone(estimate(current, history + [(12 * DAY, sample([0, 1, 2], 5)),
                                                        (13 * DAY, current)], 15 * DAY))
        reopened = sample([0, 1])
        self.assertIsNone(estimate(reopened, history + [(12 * DAY, reopened)], 15 * DAY))
        self.assertEqual(estimate(sample(range(7)), [], 0), (0, 0))

    def test_first_parent_history_and_publication(self):
        root = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            repo, remote = folder / "repo", folder / "origin.git"
            repo.mkdir()

            def run(*args, cwd=repo):
                return subprocess.check_output(args, cwd=cwd, text=True,
                                               stderr=subprocess.STDOUT).strip()

            run("git", "init", "--bare", str(remote), cwd=folder)
            run("git", "init", "-b", "main")
            run("git", "config", "user.name", "Test")
            run("git", "config", "user.email", "test@example.invalid")
            run("git", "remote", "add", "origin", str(remote))

            def commit_todo(done):
                (repo / "TODO.md").write_text("\n".join(
                    f"- [{'x' if i in done else ' '}] <!-- eta:S{i}/task-{i}:3 --> evidence"
                    for i in range(7)))
                run("git", "add", "TODO.md")
                run("git", "commit", "-m", "backlog")

            commit_todo([])
            run("git", "switch", "-c", "feature/example")
            commit_todo([0])
            commit_todo([0, 1, 2])
            run("git", "switch", "main")
            run("git", "merge", "--no-ff", "feature/example")
            self.assertEqual(len(snapshots(repo)), 2)
            self.assertEqual(totals(snapshots(repo)[-1][1]), (9, 21))
            run("git", "push", "origin", "main")
            base = run("git", "rev-parse", "main")
            source = folder / "assets"
            source.mkdir()
            for name in ("progress.svg", "progress-mobile.svg"):
                (source / name).write_text(render(sample([0]), None))
            script = root / "scripts/roadmap/publish.sh"
            run("bash", str(script), str(source))
            generated = run("git", "rev-parse", "HEAD")
            self.assertEqual(run("git", "rev-parse", "main"), base)
            self.assertEqual(run("git", "diff", "--name-only", base, generated).splitlines(),
                             ["docs/assets/readme/progress-mobile.svg", "docs/assets/readme/progress.svg"])
            run("git", "switch", "main")
            run("bash", str(script), str(source))
            self.assertEqual(run("git", "rev-parse", "HEAD"), generated)
            self.assertEqual(run("git", "rev-parse", "main"), base)

    def test_svg(self):
        for mobile in (False, True):
            svg = render(sample([0, 1]), None, mobile)
            root = ElementTree.fromstring(svg)
            self.assertEqual(root.attrib["width"], "560" if mobile else "1200")
            self.assertIn("28%", svg)
            self.assertIn("Collecting history", svg)
            self.assertNotIn("<script", svg)
            self.assertIn("~9–12 days", render(sample([0]), (9, 12), mobile))
            self.assertIn("Complete", render(sample(range(7)), (0, 0), mobile))


if __name__ == "__main__":
    unittest.main()
