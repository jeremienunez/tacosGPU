"""Reject partial runs and keep warm-ups out of the measured series."""
import csv
import io
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from profile_summary import COLUMNS, case, summarize


def run(visible):
    return dict(block=0, visible=visible, bit_exact=True, model_sha=case("even-numbers").model_sha,
                arch="test", threads=1, prompt_id="even-numbers-cycled", backend="scalar-f32",
                kv_bytes=visible * 8192, state_bytes=8192, work_bytes=91136 + 4 * visible,
                verification_bytes=16384, rss_peak_bytes=None, columns=COLUMNS,
                warmup_ns=[[999] * 8] * 3,
                measured_ns=[[a, b, 1, 1, 1, 1, 1, 42] for a, b in
                             [(1, 5), (1, 6), (7, 1), (8, 1), (1, 1)]])


class Summary(unittest.TestCase):
    def test_paired_sum_before_median(self):
        buf = io.StringIO()
        summarize(run(32), run(512), buf)
        rows = list(csv.DictReader(io.StringIO(buf.getvalue())))
        self.assertEqual(len(rows), 18)
        for group in [rows[:9], rows[9:]]:
            self.assertEqual(group[7]["median_ns"], "42")
            self.assertEqual(group[8]["operator"], "projections")
            self.assertEqual(group[8]["median_ns"], "12")
            self.assertEqual(group[8]["mad_ns"], "1")
            self.assertEqual(group[8]["rss_peak_bytes"], "")

    def test_paired_kernels(self):
        def pair(n):
            data = run(n)
            data["panel4"] = dict(order="alternating-scalar-first",
                                  warmup_ns=[[777] * 8] * 3, measured_ns=[[1] * 8] * 5)
            return data
        buf = io.StringIO()
        summarize(pair(32), pair(512), buf)
        rows = list(csv.DictReader(io.StringIO(buf.getvalue())))
        for index in (8, 17):
            self.assertEqual(rows[index]["median_ns"], "12")
            self.assertEqual(rows[index]["panel4_median_ns"], "7")
            self.assertEqual(rows[index]["panel4_mad_ns"], "0")
            self.assertEqual(float(rows[index]["scalar_over_panel4"]), 12 / 7)
        for change in (None, dict(order="wrong"), dict(measured_ns=[])):
            long = pair(512)
            if change is None:
                del long["panel4"]
            else:
                long["panel4"].update(change)
            buf = io.StringIO()
            with self.assertRaises(ValueError):
                summarize(pair(32), long, buf)
            self.assertEqual(buf.getvalue(), "")

    def test_refuse_before_output(self):
        for change in (dict(measured_ns=[]), dict(bit_exact=False), dict(arch="other"),
                       dict(columns=COLUMNS[::-1]), dict(warmup_ns=[[0] * 8] * 3),
                       dict(visible=32), dict(work_bytes=0), dict(model_sha="other")):
            buf = io.StringIO()
            with self.assertRaises(ValueError):
                summarize(run(32), run(512) | change, buf)
            self.assertEqual(buf.getvalue(), "")


if __name__ == "__main__":
    unittest.main()
