"""Checks of the arithmetic of the tiers study, on small random arrays. No model needed.

    python3 research/horizonkv/tests/test_tiers.py -v
"""
import contextlib
import io
import json
import sys
import unittest
from unittest import mock
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "edge"))
import budget  # noqa: E402
import model_probe_math as edge  # noqa: E402
import tiers  # noqa: E402
from tiers_math import (Codec, attention, bias, hadamard, lloyd_max, mass,  # noqa: E402
                        reads_near, relative_error, rounded)

MODES, TEXTS, SIZE = 3, 2, 24
SPAN = 128
LOWER = np.tril_indices(SPAN)


def arrays(seed=7):
    rng = np.random.default_rng(seed)
    q = rng.standard_normal((MODES, TEXTS, 16, SIZE, edge.HEAD), dtype='f')
    k = rng.standard_normal((MODES, TEXTS, 8, SIZE, edge.HEAD), dtype='f')
    v = rng.standard_normal((MODES, TEXTS, 8, SIZE, edge.HEAD), dtype='f')
    return q, k, v


def rows(seed, positions=64):
    return np.random.default_rng(seed).standard_normal((2, 8, positions, edge.HEAD), dtype='f')


def everywhere(near):
    return np.stack([reads_near(SIZE, recent=SIZE if near else 0)] * MODES)


class Rounding(unittest.TestCase):
    def test_the_rotation_is_its_own_inverse_and_keeps_dot_products(self):
        turn, x = hadamard(), rows(1)
        np.testing.assert_allclose(turn @ turn, np.eye(edge.HEAD), atol=1e-6)
        np.testing.assert_array_equal(turn, turn.T)
        np.testing.assert_allclose((x @ turn) @ (x @ turn).swapaxes(-1, -2),
                                   x @ x.swapaxes(-1, -2), rtol=1e-4, atol=1e-3)

    def test_the_levels_are_those_of_the_table_of_max(self):
        # J. Max, "Quantizing for minimum distortion", 1960, table I: 4 and 16 levels.
        levels, edges = lloyd_max(2)
        np.testing.assert_allclose(levels, [-1.510, -0.4528, 0.4528, 1.510], atol=1e-3)
        np.testing.assert_allclose(edges, [-0.9816, 0, 0.9816], atol=1e-3)
        levels, edges = lloyd_max(4)
        self.assertAlmostEqual(float(levels[-1]), 2.733, places=2)
        self.assertAlmostEqual(float(edges[-1]), 2.401, places=2)

    def test_four_bits_on_normal_values_lose_a_tenth(self):
        x = rows(2)
        for codec in (Codec("lloyd", 4, 128), Codec("turned", 4, 32), Codec("grouped", 4, 32)):
            self.assertAlmostEqual(relative_error(x, rounded(x, codec)), 0.0975, delta=0.006)

    def test_the_rotation_spreads_one_strong_channel(self):
        x = rows(3)
        x[..., 5] *= 20
        self.assertLess(relative_error(x, rounded(x, Codec("turned", 4, 32))),
                        relative_error(x, rounded(x, Codec("grouped", 4, 32))))

    def test_a_scale_per_channel_shields_the_others_from_a_strong_one(self):
        x = rows(4)
        calm = np.delete(rounded(x, Codec("paged", 8, 16)) - x, 5, axis=-1)
        x[..., 5] *= 20
        for kind, same in (("paged", True), ("grouped", False)):
            error = np.delete(rounded(x, Codec(kind, 8, 16)) - x, 5, axis=-1)
            self.assertEqual(np.allclose(np.abs(error).mean(), np.abs(calm).mean(), rtol=0.05), same)

    def test_a_page_is_rounded_without_the_later_pages(self):
        x = rows(5)
        before = rounded(x, Codec("paged", 8, 16))
        x[..., 32:, :] += 50
        np.testing.assert_array_equal(rounded(x, Codec("paged", 8, 16))[..., :32, :],
                                      before[..., :32, :])

    def test_centring_helps_when_the_mean_is_large(self):
        x = rows(6) + 3
        later = (..., slice(16, None), slice(None))
        plain = rounded(x, Codec("grouped", 4, 32))
        centred = rounded(x, Codec("grouped", 4, 32, centred=True), first=16)
        self.assertLess(relative_error(x[later], centred[later]) * 2,
                        relative_error(x[later], plain[later]))


class Reading(unittest.TestCase):
    def test_which_positions_are_read_near(self):
        near = reads_near(40, recent=4, first=2, page=0)
        self.assertTrue(near[20, 17] and near[20, 1] and not near[20, 16] and not near[20, 2])
        paged = reads_near(40, page=16)
        self.assertTrue(paged[20, 16] and paged[31, 16] and not paged[32, 31] and paged[5, 5])
        self.assertFalse(reads_near(40).any())
        self.assertFalse(np.triu(reads_near(40, recent=40, first=40, page=16), 1).any())

    def test_one_cache_twice_is_the_attention_of_the_edge_probe(self):
        q, k, v = arrays()
        want = edge.attention(q, k, v)
        for near in (everywhere(True), everywhere(False),
                     np.stack([reads_near(SIZE, recent=5, first=2)] * MODES)):
            np.testing.assert_allclose(attention(q, (k, k), (v, v), near), want,
                                       rtol=1e-4, atol=1e-5)

    def test_all_near_and_all_far_read_one_cache_only(self):
        q, k, v = arrays()
        want = edge.attention(q, k, v)
        np.testing.assert_array_equal(
            attention(q, (k, k * 0), (v, v * 0), everywhere(True)), want)
        np.testing.assert_array_equal(
            attention(q, (k * 0, k), (v * 0, v), everywhere(False)), want)

    def test_each_condition_has_its_own_rule(self):
        q, k, v = arrays()
        near = np.stack([reads_near(SIZE, recent=SIZE), reads_near(SIZE),
                         reads_near(SIZE, recent=SIZE)])
        got, want = attention(q, (k, k * 0), (v, v * 0), near), edge.attention(q, k, v)
        np.testing.assert_array_equal(got[0], want[0])
        np.testing.assert_array_equal(got[2], want[2])
        self.assertFalse(np.allclose(got[1], want[1]))

    def test_a_position_never_reads_a_later_one(self):
        q, k, v = arrays()
        near = np.stack([reads_near(SIZE, recent=4)] * MODES)
        base = attention(q, (k, k), (v, v), near)
        k[..., -1, :] += 100
        v[..., -1, :] += 100
        moved = attention(q, (k, k), (v, v), near)
        np.testing.assert_array_equal(base[..., :-1, :], moved[..., :-1, :])


class Measures(unittest.TestCase):
    def test_the_weights_of_the_reference_are_located(self):
        q, k, v = arrays()
        seen = []
        attention(q, (k, k), (v, v), everywhere(True), seen.append)
        shares = mass(seen[0], late=8, windows=(4, SIZE), first=2)
        self.assertTrue(0 < shares["last4"] < shares[f"last{SIZE}"])
        self.assertAlmostEqual(shares[f"last{SIZE}"], 1, places=4)
        self.assertTrue(0 < shares["first2"] < 1)

    def test_a_mean_far_from_zero_and_a_strong_channel_are_seen(self):
        x = rows(8, positions=96)
        flat = bias(x, first=16)
        shifted = bias(x + 5 * np.random.default_rng(9).standard_normal(edge.HEAD, dtype='f'), 16)
        self.assertLess(flat["mean_over_spread"], 0.2)
        self.assertLess(flat["channels"], 1.5)
        self.assertGreater(shifted["mean_over_spread"], 3)
        self.assertGreater(shifted["first_to_rest"], 0.99)
        self.assertGreater(shifted["shrink"], 3)
        x[..., 5] *= 20
        self.assertGreater(bias(x, first=16)["channels"], 10)


class Conditions(unittest.TestCase):
    def caches(self, key, seed):
        x = np.random.default_rng(seed).standard_normal(
            (len(tiers.MODES), 2, 8, SPAN, edge.HEAD), dtype='f') + 3
        with contextlib.redirect_stdout(io.StringIO()):
            return x, *tiers.cache(x, key=key)

    def test_the_reference_comes_first_and_is_untouched(self):
        self.assertEqual(next(iter(tiers.MODES)), "f32")
        x, near, far = self.caches(True, 1)
        np.testing.assert_array_equal(near[0], x[0])
        np.testing.assert_array_equal(far[0], x[0])
        self.assertTrue(tiers.near_rule(SPAN)[0][LOWER].all())

    def test_the_two_controls_are_the_caches_of_the_edge_study(self):
        x, near, far = self.caches(False, 2)
        names = list(tiers.MODES)
        control, four = names.index("kv8_g16"), names.index("kv4")
        np.testing.assert_array_equal(near[control], edge.qdq(x[control], 8, group=16))
        self.assertTrue(tiers.near_rule(SPAN)[control][LOWER].all())
        np.testing.assert_array_equal(far[four], edge.qdq(x[four], 4, group=32))
        self.assertFalse(tiers.near_rule(SPAN)[four].any())

    def test_no_query_reads_a_row_rounded_with_a_later_token(self):
        x, near, far = self.caches(True, 5)
        changed, cut = x.copy(), 100
        changed[..., cut:, :] += 50
        with contextlib.redirect_stdout(io.StringIO()):
            near_after, far_after = tiers.cache(changed, key=True)
        rule = tiers.near_rule(SPAN)
        for i, name in enumerate(tiers.MODES):
            from_near = rule[i][:cut, :cut]
            from_far = np.tril(~from_near)
            kept_near = (near_after[i] == near[i]).all(-1)[..., :cut]
            kept_far = (far_after[i] == far[i]).all(-1)[..., :cut]
            self.assertTrue((kept_near | ~from_near[:, None, None, :]).all(), name)
            self.assertTrue((kept_far | ~from_far[:, None, None, :]).all(), name)

    def test_the_wiring_gives_the_reference_and_the_controls_of_the_edge_probe(self):
        rng = np.random.default_rng(12)
        shape = (len(tiers.MODES), 2, 8, SPAN, edge.HEAD)
        q = rng.standard_normal((len(tiers.MODES), 2, 16, SPAN, edge.HEAD), dtype='f')
        k, v = (np.repeat(rng.standard_normal((1, *shape[1:]), dtype='f'), shape[0], axis=0)
                for _ in range(2))
        with contextlib.redirect_stdout(io.StringIO()), mock.patch.object(tiers, "MASS_FROM", 64):
            got = tiers.tiered(q, tiers.cache(k, key=True), tiers.cache(v, key=False))
        names = list(tiers.MODES)
        for name, bits, group in (("kv8_g16", 8, 16), ("kv4", 4, 32)):
            i = names.index(name)
            want = edge.attention(q, edge.qdq(k, bits, group=group), edge.qdq(v, bits, group=group))
            np.testing.assert_array_equal(got[i], want[i], name)
        np.testing.assert_array_equal(got[0], edge.attention(q, k, v)[0])

    def test_the_losses_are_placed_by_quarter_of_the_text(self):
        rng = np.random.default_rng(11)
        block = np.repeat(rng.standard_normal((1, 2, 16, 40)), len(tiers.MODES), axis=0)
        block[1:] += 0.5 * rng.standard_normal((len(tiers.MODES) - 1, 2, 16, 40))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            top, kl = tiers.placed(iter([block[..., :25], block[..., 25:]]))
        want_top, want_kl = edge.metrics(iter([block[..., :25], block[..., 25:]]))
        np.testing.assert_array_equal(top, want_top)
        np.testing.assert_array_equal(kl, want_kl)
        lines = [json.loads(line.split(" ", 1)[1]) for line in out.getvalue().splitlines()]
        self.assertEqual([line["mode"] for line in lines], list(tiers.MODES))
        self.assertEqual(lines[0]["misses"], [0, 0, 0, 0])
        for i, line in enumerate(lines):
            self.assertEqual(sum(line["misses"]), int((top[i] != top[0]).sum()))
            self.assertAlmostEqual(sum(line["mean_kl"]) / 4, float(kl[i].mean()), places=5)

    def test_the_control_weighs_what_the_edge_study_counted(self):
        table = budget.rows()
        self.assertEqual(table["kv8_g16"](512), 31.5 * budget.MIB)
        self.assertEqual(table["f32"](512), 112 * budget.MIB)
        self.assertEqual(budget.value_bytes(tiers.HKV4) * 2 * edge.HEAD, 132)


if __name__ == '__main__':
    unittest.main()
