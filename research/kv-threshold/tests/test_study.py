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
import control  # noqa: E402
import model_probe_math as edge  # noqa: E402
import tiers_math as tiers  # noqa: E402
from conditions import CANDIDATES, REFERENCE  # noqa: E402
from control import missed  # noqa: E402
from formats import EXACT, HALF, Format, bits_for_each_value, rounded  # noqa: E402
from intervals import SIDE, bounds, weights  # noqa: E402
from judge import FAR, far, judged, verdict  # noqa: E402
from pairs import compared, kind, refused  # noqa: E402
from recall import DIGITS, WORDS, lines, written  # noqa: E402
from tables import gathered, of_the_stage  # noqa: E402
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

    def test_the_bounds_are_those_of_one_draw_in_a_hundred(self):
        """Each draw takes one block, and the blocks go from 0 to 100."""
        self.assertEqual(bounds(np.eye(101), np.arange(101), np.ones(101)), (50, SIDE, 100 - SIDE))

    def test_a_bound_is_rarely_on_the_wrong_side(self):
        """Ten texts drawn from laws whose mean is one: even, then with a few texts far above."""
        rng = np.random.default_rng(5)
        drawn = weights(np.repeat(np.arange(10), 4)).astype("d")
        share = (drawn / drawn.sum(1, keepdims=True)).T

        def spread(size, shape):
            return np.exp(np.sqrt(np.log1p(size ** 2)) * rng.standard_normal(shape) - np.log1p(size ** 2) / 2)
        even = 1 + .3 * rng.standard_normal((1000, 10, 1)) + .3 * rng.standard_normal((1000, 10, 4))
        uneven = spread(1, (1000, 10, 1)) * spread(.5, (1000, 10, 4))
        for values, most in ((even, .05), (uneven, .15)):
            low, high = np.percentile(values.reshape(1000, -1) @ share, (SIDE, 100 - SIDE), axis=1)
            self.assertLess((low > 1).mean(), most)
            self.assertLess((high < 1).mean(), most)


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


def table(length=8192, texts="ab", **conditions):
    """Losses of a few texts: each condition gives its agreement and its loss for a position, or
    how to have them from the text and the position."""
    each = lambda given, text, start: given(text, start) if callable(given) else given
    return [{"text": text, "condition": name, "start": str(start), "positions": "512", "same": str(512 * same),
             "clear_misses": "0", "loss": str(512 * loss), "cost": "0"}
            for name, given in conditions.items() for text in texts for start in range(0, length, 512)
            for same, loss in [each(given, text, start)]]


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


    def test_the_long_texts_have_their_own_table(self):
        names = ("a", "r", "far-b")
        rows = [dict(text=name, tokens=size) for name, size in zip(names, ("8192", "8181", "32768"))]
        self.assertEqual(of_the_stage(rows, False), ["a", "r"])
        self.assertEqual(of_the_stage(rows, True), ["far-b"])
        with self.assertRaisesRegex(ValueError, "far-b: not a text of this stage"):
            self.gathered(self.LOSSES + "a,a8,0,512,500,1,0.1,0.2\n", self.LOSSES + "far-b,a8,0,512,500,1,0.1,0.2\n")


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
        self.assertEqual(verdict([(.99, .985, 1e-3, 2e-3, 1), (.98, .985, 1e-3, 2e-3, 1)], 0, 300, 0), "no")

    def test_a_cache_is_not_asked_for_more_than_the_activations_give(self):
        losses = table(a8=(.975, 4e-4), equal=(.975, 3e-4), under=(.97, 3e-4))
        self.assertEqual(self.verdicts(losses, asked(a8=0, equal=0, under=0)),
                         {"a8": "acceptable", "equal": "acceptable", "under": "no"})

    def test_a_default_is_held_to_the_thresholds_whatever_the_activations_lose(self):
        """A cache may cost less than activations that are seen: it is acceptable, and no default."""
        losses = table(a8=(.9, .2), both=(.91, .19), loss=(.99, .19), agreement=(.91, 1e-3), neither=(.99, 1e-3))
        self.assertEqual(self.verdicts(losses, asked(a8=0, both=0, loss=0, agreement=0, neither=0)),
                         {"a8": "acceptable", "both": "acceptable", "loss": "acceptable", "agreement": "acceptable",
                          "neither": "unseen"})

    def test_the_bound_of_the_activations_is_asked_and_not_their_mean(self):
        wave = lambda mean: lambda text, start: (mean + (.004 if text == "a" else -.004), 3e-4)
        losses = table(a8=wave(.986), lower=wave(.9855), equal=wave(.986))
        self.assertEqual(self.verdicts(losses, asked(a8=0, lower=0, equal=0)),
                         {"a8": "acceptable", "lower": "no", "equal": "acceptable"})

    def test_a_cache_may_lose_as_much_as_the_activations(self):
        """The loss follows the same sentence as the agreement: the upper bound of `a8` is allowed
        once it is over 0.002, and nothing is gained under it."""
        losses = table(a8=(.99, 3e-3), equal=(.99, 3e-3), over=(.99, 3.1e-3))
        self.assertEqual(self.verdicts(losses, asked(a8=0, equal=0, over=0)), {"a8": "acceptable", "equal": "acceptable", "over": "no"})
        wave = lambda mean: lambda text, start: (.99, mean * (1.2 if text == "a" else .8))
        losses = table(a8=wave(2.5e-3), between=(.99, 2.8e-3), over=(.99, 3.1e-3))
        self.assertEqual(self.verdicts(losses, asked(a8=0, between=0, over=0)), {"a8": "acceptable", "between": "acceptable", "over": "no"})

    def test_each_band_has_its_own_exception(self):
        """What the activations miss in the first positions excuses nothing in the others."""
        early = lambda first, after: lambda text, start: first if start < 2048 else after
        losses = table(a8=early((.99, 3e-3), (.99, 1e-3)), cache=(.99, 2.5e-3))
        self.assertEqual(self.verdicts(losses, asked(a8=0, cache=0))["cache"], "no")
        losses = table(a8=early((.97, 1e-3), (.99, 1e-3)), cache=(.975, 1e-3))
        self.assertEqual(self.verdicts(losses, asked(a8=0, cache=0))["cache"], "no")

    def test_a_band_that_was_not_read_is_refused(self):
        with self.assertRaisesRegex(ValueError, "long: no block"):
            self.verdicts(table(2048, a8=(.99, 4e-4)), asked(a8=0))

    def test_the_margins_decide_and_not_the_means(self):
        """`wide` loses under 0.002 on average and more at its bound. `near` loses less than the
        activations on average, and more at the bound of the difference."""
        wave = lambda mean, part: lambda text, start: (.99, mean * (1 + part if text == "a" else 1 - part))
        losses = table(a8=(.99, 1.5e-3), wide=wave(1.8e-3, .5), near=wave(1.4e-3, .2))
        self.assertEqual(self.verdicts(losses, asked(a8=0, wide=0, near=0)), {"a8": "unseen", "wide": "no", "near": "acceptable"})

    def test_the_bands_are_those_of_the_page(self):
        found = [line[1:3] for line in judged(table(a8=(.99, 4e-4)), asked(a8=0))]
        self.assertEqual(found, [("first", 2 * 2048), ("long", 2 * 6144)])

    def test_a_cache_may_lose_as_many_numbers_as_the_activations(self):
        losses = table(a8=(.99, 4e-4), equal=(.995, 3e-4), more=(.995, 3e-4))
        self.assertEqual(self.verdicts(losses, asked(90, a8=5, equal=5, more=6)), {"a8": "unseen", "equal": "unseen", "more": "no"})

    def test_a_reference_that_finds_no_number_gives_no_verdict(self):
        losses = table(a8=(.99, 4e-4), other=(.995, 3e-4), refused=(.98, 3e-4))
        self.assertEqual(self.verdicts(losses, asked(0, a8=0, other=0, refused=0)),
                         {"a8": "numbers not found", "other": "numbers not found", "refused": "no"})

    def test_a_long_text_is_judged_by_itself_from_8192_on(self):
        late = lambda text, start: (.98, 3e-3) if start < FAR else (.99, 1e-3)
        one = lambda text, start: (.995, 3e-4) if text == "a" else (.98, 3e-4)
        losses = table(32768, a8=(.99, 4e-4), late=late, one=one, loss=(.99, 3e-3))
        found = {(condition, text): held for condition, text, *_, held in far(losses)}
        self.assertEqual(found, {("a8", "a"): "holds", ("a8", "b"): "holds", ("late", "a"): "holds", ("late", "b"): "holds",
                                 ("one", "a"): "holds", ("one", "b"): "no", ("loss", "a"): "no", ("loss", "b"): "no"})
        self.assertEqual({line[2] for line in far(losses)}, {32768 - FAR})

    def test_a_long_text_does_not_ask_for_more_than_the_activations_give(self):
        losses = table(32768, a8=(.975, 4e-4), equal=(.975, 4e-4), under=(.974, 4e-4))
        self.assertEqual({line[0]: line[-1] for line in far(losses)}, {"a8": "holds", "equal": "holds", "under": "no"})

    def test_a_long_text_is_held_to_the_activations_of_that_text(self):
        losses = table(32768, a8=lambda text, start: (.975 if text == "a" else .99, 4e-4), cache=(.98, 4e-4))
        self.assertEqual({line[1]: line[-1] for line in far(losses) if line[0] == "cache"}, {"a": "holds", "b": "no"})

    def test_a_long_text_may_lose_as_much_as_the_activations_of_that_text(self):
        losses = table(32768, a8=lambda text, start: (.99, 3e-3 if text == "a" else 1e-3), cache=(.99, 2.5e-3))
        self.assertEqual({line[1]: line[-1] for line in far(losses) if line[0] == "cache"}, {"a": "holds", "b": "no"})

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


class Pairs(unittest.TestCase):
    TEXTS = ("prose-fr-1", "prose-fr-2", "prose-en-1", "prose-en-2", "docs-fr", "docs-en", "code-rust", "code-python",
             "talk-fr", "talk-en")

    def test_two_texts_of_a_kind_make_a_pair(self):
        kinds = [kind(text) for text in self.TEXTS]
        self.assertEqual(kinds[::2], kinds[1::2])
        self.assertEqual(len(set(kinds)), 5)

    def test_a_pair_is_read_against_the_other_condition(self):
        under = lambda text, start: (.98, 1e-3) if text.startswith("prose") else (.99, 1e-3)
        higher = lambda text, start: (.99, 2e-3) if text == "docs-fr" else (.99, 1e-3)
        losses = table(texts=self.TEXTS, other=(.99, 1e-3), same=(.99, 1e-3), under=under, higher=higher)
        count = lambda name: sum(line[-1] for line in compared(losses, name, "other"))
        self.assertEqual([count(name) for name in ("same", "under", "higher")], [0, 2, 1])

    def test_a_pair_is_read_against_the_thresholds(self):
        self.assertEqual([refused(*means) for means in ((.985, .002), (.9849, .002), (.985, .0021))], [False, True, True])

    def test_what_is_no_number_speaks_against_the_condition(self):
        nothing = float("nan")
        self.assertEqual([refused(.99, nothing), refused(nothing, .001)], [True, True])
        losses = table(texts=self.TEXTS, other=(.99, 1e-3), broken=(.99, nothing))
        self.assertEqual(sum(line[-1] for line in compared(losses, "broken", "other")), 5)


class Control(unittest.TestCase):
    def test_a_loss_away_from_its_record_is_named(self):
        recorded = {("a8", "first"): 4e-4, ("kv8_g32", "first"): 1e-3}
        near = {("a8", "first"): 4.56e-4, ("kv8_g32", "first"): 1.049e-3}
        self.assertEqual(missed(near, recorded), [])
        self.assertEqual(missed(near | {("a8", "first"): 3.36e-4}, recorded), [("a8", "first")])
        self.assertEqual(missed(near | {("kv8_g32", "first"): .94e-3}, recorded), [("kv8_g32", "first")])
        self.assertEqual(missed({}, recorded), sorted(recorded))
        self.assertEqual(missed(near | {("a8", "first"): float("nan")}, recorded), [("a8", "first")])

    def test_the_recorded_program_holds_on_any_machine(self):
        """The same program run again with other kernels of its library: data/control.csv."""
        with open(Path(control.__file__).parent / "data" / "control.csv", newline="") as file:
            rows = [row for row in csv.DictReader(file) if row["condition"] in control.NAMES.values()]
        ours = {theirs: name for name, theirs in control.NAMES.items()}
        losses = {}
        for row in rows:
            key = ours[row["condition"]], "first"
            losses.setdefault(row["run"], {})[key] = (float(row["loss_po"]) + float(row["loss_format"])) / 2
        recorded = losses.pop("recorded")
        self.assertEqual({run: missed(found, recorded) for run, found in losses.items()}, dict.fromkeys(losses, []))


if __name__ == "__main__":
    unittest.main()
