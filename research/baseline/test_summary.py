"""Regression cases for incomplete, incomparable or invalid S0 measurements."""

import unittest
from statistics import median

from summary import HERE, checked, gpu_reference, read_rows


class BaselineTests(unittest.TestCase):
    def setUp(self):
        self.rows = read_rows(HERE / "oneplus.csv")
        self.gpu = gpu_reference(read_rows(HERE.parent / "prefill" / "oneplus.csv"))

    def test_six_series_with_five_timed_runs(self):
        series = checked(self.rows, self.gpu)
        medians = {k: round(median(v[i][1] for i in range(5, 10)), 5) for k, v in series.items()}
        self.assertEqual(medians, {
            "native": 2.65577, "wasm": 1.3174,
            "TacosGPU-1": 78.78901, "BitGPU-1": 99.5766,
            "TacosGPU-3": 127.24176, "BitGPU-3": 98.34288,
        })

    def test_reject_missing_duplicate_or_mixed_rounds(self):
        for rows in (self.rows[:-1], self.rows + self.rows[:1]):
            with self.assertRaises(ValueError):
                checked(rows, self.gpu)
        for key, value in (("phase", "measured"), ("input_tokens", "128"), ("stop", "eos"),
                           ("output_sha256", "0" * 64), ("output_tokens", "127")):
            with self.subTest(key=key), self.assertRaises(ValueError):
                checked([dict(self.rows[0], **{key: value})] + self.rows[1:], self.gpu)

    def test_reject_invalid_timings_and_changed_reference(self):
        for key, value in (("ttft_ms", "nan"), ("elapsed_ms", "1"), ("decode_ms", "0"),
                           ("decode_tps", "100"), ("decode_ms", "inf")):
            with self.subTest(key=key), self.assertRaises(ValueError):
                checked([dict(self.rows[0], **{key: value})] + self.rows[1:], self.gpu)
        self.gpu["BitGPU-3", 5]["ttft_ms"] = "nan"
        with self.assertRaises(ValueError):
            checked(self.rows, self.gpu)


if __name__ == "__main__":
    unittest.main()
