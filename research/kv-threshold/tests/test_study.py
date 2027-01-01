"""Checks of the study that need neither a graphics card nor a model: NumPy only.

    python3 research/kv-threshold/tests/test_study.py -v
"""
import csv
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE), str(HERE.parent / "horizonkv"), str(HERE.parent / "edge")]
import model_probe_math as edge  # noqa: E402
import tiers_math as tiers  # noqa: E402
from conditions import CANDIDATES, REFERENCE  # noqa: E402
from formats import EXACT, HALF, Format, bits_for_each_value, rounded  # noqa: E402
from intervals import bounds, weights  # noqa: E402
from judge import judged, verdict  # noqa: E402
from recall import DIGITS, WORDS, lines, written  # noqa: E402
from tables import gathered  # noqa: E402
from texts import frozen, recognized  # noqa: E402


def channels(positions=70, size=128, seed=5):
    return np.random.default_rng(seed).standard_normal((2, 3, positions, size)).astype("f") * 3


class Formats(unittest.TestCase):
    def test_a_group_is_the_rounding_of_the_edge_study(self):
        x = channels()
        for bits, group in ((8, 16), (8, 32), (6, 16), (4, 32)):
            np.testing.assert_array_equal(rounded(x, Format(bits, group)), edge.qdq(x, bits, group=group))

    def test_a_full_page_is_the_rounding_of_the_tiers_study(self):
        x = channels(64)
        for bits, page in ((8, 16), (6, 16), (8, 64)):
            np.testing.assert_array_equal(rounded(x, Format(bits, page=page)), tiers.paged(x, bits, page))

    def test_the_page_that_is_not_full_stays_exact(self):
        x = channels(70)
        out = rounded(x, Format(4, page=16))
        np.testing.assert_array_equal(out[..., 64:, :], x[..., 64:, :])
        self.assertTrue((out[..., :64, :] != x[..., :64, :]).any())

    def test_a_value_out_of_the_normal_half_precision_is_settled(self):
        normal, under, large, over = 2.0 ** -14, 2.0 ** -14 * (1 - 2 ** -9), 65504, 70000
        x = np.array([0, normal, under, -under, 2e-8, large, over, -over, 1 + 2 ** -11, 1 + 3 * 2 ** -11], "f")
        np.testing.assert_array_equal(rounded(x, HALF), np.array(
            [0, normal, 0, 0, 0, large, large, -large, 1, 1 + 2 ** -9], "f"))

    def test_the_exact_cache_is_left_alone(self):
        x = channels()
        self.assertIs(rounded(x, EXACT), x)

    def test_what_a_value_costs(self):
        cost = {c.name: (bits_for_each_value(c.keys, 128) + bits_for_each_value(c.values, 128)) / 2
                for c in (REFERENCE, *CANDIDATES)}
        self.assertEqual({name: cost[name] for name in ("f32", "kv16", "kv8_g32", "kv8_g16", "k8p_v8p", "k8p64_v8p64",
                                                        "k6p_v6g", "k6p_v4g", "k4p_v4g", "kv4_g32")},
                         {"f32": 32, "kv16": 16, "kv8_g32": 8.5, "kv8_g16": 9, "k8p_v8p": 9, "k8p64_v8p64": 8.25,
                          "k6p_v6g": 7, "k6p_v4g": 6, "k4p_v4g": 5, "kv4_g32": 4.5})


class Intervals(unittest.TestCase):
    def test_equal_blocks_leave_no_doubt(self):
        drawn = weights(["a"] * 4 + ["b"] * 4, draws=200)
        self.assertEqual(bounds(drawn, [3] * 8, [100] * 8), (0.03, 0.03, 0.03))

    def test_texts_that_differ_widen_the_interval(self):
        drawn = weights(["a"] * 4 + ["b"] * 4, draws=400)
        mean, low, high = bounds(drawn, [1] * 4 + [5] * 4, [100] * 8)
        self.assertEqual((mean, low, high), (0.03, 0.01, 0.05))

    def test_every_draw_takes_as_many_blocks(self):
        drawn = weights(["a"] * 3 + ["b"] * 3, draws=50)
        self.assertEqual(set(drawn.sum(1)), {6})


class Texts(unittest.TestCase):
    def test_a_text_that_changed_is_refused(self):
        with open(HERE / "data" / "texts.csv", newline="") as file:
            row = next(csv.DictReader(file))
        with self.assertRaisesRegex(ValueError, f"{row['text']}: not the text of the study"):
            recognized(row["model"], row["text"], [1, 2, 3])
        with self.assertRaisesRegex(ValueError, "other: not a text of the study"):
            recognized(row["model"], "other", [1, 2, 3])

    def test_a_text_is_recognized_by_its_hash(self):
        with tempfile.TemporaryDirectory() as folder:
            table = Path(folder) / "texts.csv"
            table.write_text(f"model,text,sha256\nm,t,{frozen([1, 2, 3])}\n")
            self.assertIsNone(recognized("m", "t", np.array([1, 2, 3]), table))


class Recall(unittest.TestCase):
    def test_the_lines_ask_for_each_code_once(self):
        for language, words in WORDS.items():
            told, _, asked, order, codes = lines(language, 1)
            self.assertEqual(len(told), len(words[0]) * len(words[1]))
            self.assertEqual(sorted(order), list(range(len(told))))
            self.assertNotEqual(order, sorted(order))
            self.assertEqual([line[-DIGITS:] for line in asked], [codes[i] for i in order])
            self.assertEqual(lines(language, 1), lines(language, 1))
            self.assertNotEqual(lines(language, 1)[4], lines(language, 2)[4])

    def test_each_answer_points_to_the_digits_that_were_told(self):
        tokens = lambda text: [ord(letter) for letter in text]
        ids, answers, told = written(tokens, tokens("once upon a time " * 600), "en", 0)
        digits = lambda at: ids[at:at + DIGITS]
        self.assertEqual([digits(at) for at in answers], [digits(at) for at in told])
        self.assertLessEqual(len(ids), 8192)
        self.assertLess(max(told), min(answers))


def table(**conditions):
    """Losses of two texts: each condition gives its agreement and its loss for a position."""
    return [{"text": text, "condition": name, "start": str(start), "positions": "512", "same": str(512 * same),
             "clear_misses": "0", "loss": str(512 * loss), "cost": "0"}
            for name, (same, loss) in conditions.items() for text in "ab" for start in range(0, 8192, 512)]


def asked(known=300, **lost):
    """The numbers that the reference finds in a text, and how many of them each condition loses."""
    return [{"text": "r", "condition": name, "known": str(known), "lost": str(count), "gained": "0"}
            for name, count in lost.items()]


class Tables(unittest.TestCase):
    LOSSES = "text,condition,start,positions,same,clear_misses,loss,cost\n"
    RECALL = "text,condition,told,asked,digits,found\n"
    NAMES = ("a", "r")

    def gathered(self, *files):
        with tempfile.TemporaryDirectory() as folder:
            for at, text in enumerate(files):
                (Path(folder) / f"{at}.csv").write_text(text)
            return gathered(self.NAMES, [Path(folder)])

    def test_the_numbers_are_counted_against_the_reference_of_their_run(self):
        found = {"f32": (1, 1, 0, 0), "a8": (1, 0, 1, 0)}
        lines = "".join(f"r,{name},{n},{n + 9},7,{right}\n" for name, rights in found.items() for n, right in enumerate(rights))
        losses, recall = self.gathered(self.LOSSES + "a,a8,0,512,500,1,0.1,0.2\n", self.RECALL + lines)
        self.assertEqual(recall, [("r", "a8", 2, 1, 1)])
        self.assertEqual(losses, [("a", "a8", "0", "512", "500", "1", "0.1", "0.2")])

    def test_a_text_that_was_not_read_is_named(self):
        with self.assertRaisesRegex(ValueError, "not read: r"):
            self.gathered(self.LOSSES + "a,a8,0,512,500,1,0.1,0.2\n")

    def test_a_condition_read_twice_is_refused(self):
        line = "a,a8,0,512,500,1,0.1,0.2\n"
        with self.assertRaisesRegex(ValueError, "a, a8: read twice"):
            self.gathered(self.LOSSES + line, self.LOSSES + line)


class Judge(unittest.TestCase):
    def verdicts(self, losses, recall):
        return {line[0]: line[-1] for line in judged(losses, recall)}

    def test_each_verdict(self):
        losses = table(a8=(.99, 4e-4), under=(.995, 3e-4), over=(.99, 5e-4), loss=(.99, 3e-3), same=(.98, 1e-3),
                       numbers=(.995, 3e-4), few=(.995, 3e-4), later=(.995, 3e-4))
        recall = asked(a8=0, under=0, over=0, loss=0, same=0, numbers=4, few=3)
        self.assertEqual(self.verdicts(losses, recall), {
            "a8": "unseen", "under": "unseen", "over": "acceptable", "loss": "no", "same": "no", "numbers": "no",
            "few": "acceptable", "later": "numbers not asked"})

    def test_one_band_is_enough_to_refuse(self):
        self.assertEqual(verdict([(.99, .985, 1e-3, 1), (.98, .985, 1e-3, 1)], 0, 300, 0), "no")

    def test_a_cache_is_not_asked_for_more_than_the_activations_give(self):
        losses = table(a8=(.975, 4e-4), equal=(.975, 3e-4), under=(.97, 3e-4))
        self.assertEqual(self.verdicts(losses, asked(a8=0, equal=0, under=0)),
                         {"a8": "unseen", "equal": "unseen", "under": "no"})

    def test_a_missing_block_is_refused(self):
        losses = table(a8=(.99, 4e-4), other=(.99, 4e-4))
        with self.assertRaisesRegex(ValueError, "does not cover"):
            self.verdicts(losses[:-1], asked(a8=0, other=0))

    def test_a_text_of_numbers_that_was_not_asked_is_refused(self):
        other = {"text": "s", "condition": "a8", "known": "9", "lost": "0", "gained": "0"}
        with self.assertRaisesRegex(ValueError, "was not asked"):
            self.verdicts(table(a8=(.99, 4e-4), b=(.99, 4e-4)), [*asked(a8=0, b=0), other])

    def test_the_numbers_of_every_text_are_added(self):
        lines = [dict(line, text=text) for text in "rs" for line in asked(150, a8=0, few=1, many=2)]
        losses = table(a8=(.99, 4e-4), few=(.995, 3e-4), many=(.995, 3e-4))
        self.assertEqual(self.verdicts(losses, lines), {"a8": "unseen", "few": "acceptable", "many": "no"})


if __name__ == "__main__":
    unittest.main()
