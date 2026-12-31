import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import corpus


class CorpusTest(unittest.TestCase):
    def test_heading_trail(self):
        page = "# A\n## B\n\n" + "a" * 100 + "\n\n## C\n\n" + "b" * 100 + "\n"
        ps = corpus.passages_of("x.md", page)
        self.assertEqual([p.heading for p in ps], ["A › B", "A › C"])
        self.assertEqual([p.text for p in ps], ["a" * 100, "b" * 100])

    def test_blocks_join_and_heading_splits(self):
        page = "# H\n\n" + "a" * 100 + "\n\n" + "b" * 100 + "\n\n# K\n\n" + "c" * 100 + "\n"
        ps = corpus.passages_of("x.md", page)
        self.assertEqual(len(ps), 2)
        self.assertEqual(ps[0].heading, "H")
        self.assertEqual(ps[0].text, "a" * 100 + "\n\n" + "b" * 100)
        self.assertEqual(ps[1].heading, "K")
        self.assertEqual(ps[1].text, "c" * 100)

    def test_table_cut_at_lines(self):
        lines = [f"|{i:03d}" + "x" * 45 + "|" for i in range(60)]
        for line in lines:
            self.assertEqual(len(line), 50)
        table = "\n".join(lines)
        ps = corpus.passages_of("table.md", table)
        self.assertGreater(len(ps), 1)
        self.assertTrue(all(len(p.text) <= corpus.LONGEST for p in ps))
        self.assertEqual("\n".join(p.text for p in ps), table)

    def test_line_cut_at_sentences(self):
        sentence = "s" + "x" * 58 + "."
        self.assertEqual(len(sentence), 60)
        paragraph = " ".join([sentence] * 30)
        ps = corpus.passages_of("sentences.md", paragraph)
        self.assertGreater(len(ps), 1)
        self.assertTrue(all(len(p.text) <= corpus.LONGEST for p in ps))
        self.assertTrue(all(p.text.endswith(".") for p in ps))
        self.assertEqual(" ".join(p.text for p in ps), paragraph)

    def test_short_page_kept_only_with_digit(self):
        self.assertEqual(corpus.passages_of("short.md", "a" * 20), [])
        ps = corpus.passages_of("gain.md", "Gain : +21 %")
        self.assertEqual(len(ps), 1)
        self.assertEqual(ps[0].text, "Gain : +21 %")

    def test_heading_in_code_block(self):
        page = "# Real\n\n```\n# Inside\ny = 2\n```\n\n" + "z" * 100 + "\n"
        ps = corpus.passages_of("code.md", page)
        self.assertEqual(len(ps), 1)
        self.assertEqual(ps[0].heading, "Real")
        self.assertIn("# Inside", ps[0].text)
        self.assertIn("z" * 100, ps[0].text)

    def test_scrub(self):
        raw = "voir https://example.com/a et http://example.org alice@example.com /home/alice/projet"
        out = corpus.scrub(raw)
        self.assertNotIn("https://", out)
        self.assertNotIn("http://", out)
        self.assertNotIn("alice@example.com", out)
        self.assertNotIn("/home/alice", out)
        self.assertIn("[lien]", out)
        self.assertIn("[adresse]", out)
        self.assertIn("/home/user/projet", out)
        self.assertEqual(corpus.scrub(out), out)

    def test_ids_stable_and_local(self):
        page = "# A\n\n" + "a" * 100 + "\n\n# B\n\n" + "b" * 100 + "\n"
        first = corpus.passages_of("page.md", page)
        again = corpus.passages_of("page.md", page)
        self.assertEqual([p.id for p in first], [p.id for p in again])
        self.assertEqual(len(first), 2)
        self.assertTrue(all(len(p.id) == 12 for p in first))
        changed_page = page.replace("b" * 100, "b" * 99 + "c")
        changed = corpus.passages_of("page.md", changed_page)
        self.assertEqual(changed[0].id, first[0].id)
        self.assertNotEqual(changed[1].id, first[1].id)

    def test_numbers(self):
        text = "1 009 accords, KL 0,000887, +20 %, NFR-02, Q8, 3,50"
        self.assertEqual(corpus.numbers(text), ("0.000887", "1009", "20", "3.5"))
        self.assertEqual(corpus.numbers("v2 x86 4B lut8_k128 tg-013"), ())
        self.assertEqual(corpus.numbers("57\u00A0344 1\u202F009 2,0"), ("1009", "2", "57344"))

    def test_repository_read(self):
        data = corpus.read()
        self.assertGreaterEqual(len(data), 100)
        for label in data:
            self.assertFalse(label.startswith("research/conjectures/"))


class DecimalsTest(unittest.TestCase):
    def test_keeps_fractions_and_reads_english_thousands(self):
        self.assertEqual(corpus.decimals("the file of 242,357,152 bytes is read in 1.5 s and 2,048 rows"), ("1.5",))
        self.assertEqual(corpus.decimals("les 2 048 lignes sont lues en 0,178 ms"), ("0.178",))
        self.assertEqual(corpus.decimals("| 2,741 ms | 0,178 ms |", french=True), ("0.178", "2.741"))
        self.assertEqual(corpus.decimals("| 2,741 ms | 0,178 ms |", french=False), ())

    def test_measured_needs_a_unit_and_two_fractions(self):
        self.assertTrue(corpus.measured("decode 1.62 tok/s against 0.70 tok/s"))
        self.assertFalse(corpus.measured("ratios 1.62 and 0.70"))
        self.assertFalse(corpus.measured("run 51967101021, 24 ms and 26 ms"))
        self.assertFalse(corpus.measured("only 5.5 ms"))


if __name__ == "__main__":
    unittest.main()
