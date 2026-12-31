import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import hashlib
import tempfile

import records


class RecordsTest(unittest.TestCase):
    def point_repo_at(self, directory):
        old = records.REPO
        records.REPO = Path(directory)
        self.addCleanup(setattr, records, "REPO", old)

    def test_number_refuses_what_compares_with_nothing(self):
        self.assertEqual(records.number({"rate": "1.5"}, "rate"), 1.5)
        for cell in ("nan", "inf", "-inf", "", "fast"):
            with self.subTest(cell=cell), self.assertRaises(ValueError):
                records.number({"rate": cell}, "rate")

    def test_page_and_exists_look_under_the_repository(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.point_repo_at(tmp)
            Path(tmp, "page.md").write_text("alpha\n", encoding="utf-8")
            self.assertEqual(records.page("page.md"), "alpha\n")
            self.assertTrue(records.exists("page.md"))
            self.assertFalse(records.exists("ghost.md"))

    def test_quoted_matches_text_across_whitespace_and_names_the_missing_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.point_repo_at(tmp)
            Path(tmp, "page.md").write_text(
                "alpha\nbeta   gamma\n\ndelta epsilon\n",
                encoding="utf-8",
            )
            self.assertEqual(
                records.quoted("page.md", "alpha beta gamma", "delta\n  epsilon"),
                "page.md",
            )
            with self.assertRaises(LookupError) as caught:
                records.quoted("page.md", "alpha beta gamma", "absent text")
            self.assertIn("page.md", str(caught.exception))

    def test_rows_compare_cells_as_text(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.point_repo_at(tmp)
            Path(tmp, "sessions.csv").write_text(
                "session,prompt\n"
                "2,a\n"
                "1,b\n"
                "2,c\n",
                encoding="utf-8",
            )
            two = records.rows("sessions.csv", session=2)
            self.assertEqual([row["prompt"] for row in two], ["a", "c"])
            one = records.rows("sessions.csv", session=1)
            self.assertEqual([row["prompt"] for row in one], ["b"])
            exact = records.rows("sessions.csv", session=2, prompt="c")
            self.assertEqual([row["prompt"] for row in exact], ["c"])

    def test_gain_french_and_span_write_the_expected_values(self):
        self.assertAlmostEqual(records.gain(110, 100), 10.0)
        self.assertEqual(records.french(1.5), "1,50")
        self.assertEqual(records.french(0.8304, 3), "0,830")
        self.assertEqual(records.span([3.0, 1.5, 2.0]), "1,50 à 3,00")

    def test_digest_is_the_first_twelve_hex_digits_of_sha256(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.point_repo_at(tmp)
            data = b"some bytes for the digest\n"
            Path(tmp, "data.bin").write_bytes(data)
            expected = hashlib.sha256(data).hexdigest()[:12]
            self.assertEqual(records.digest("data.bin"), expected)


if __name__ == "__main__":
    unittest.main()
