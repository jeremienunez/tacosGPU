"""Tests for matching, worker counts and the direction of speedup."""
import unittest
from compare import CONTROL, CANDIDATE, check_workers
from run import schedule
from summary import summarize, FIELDS


class Campaign(unittest.TestCase):
    def test_orders_and_medians(self):
        plan = list(schedule(CONTROL, CANDIDATE))
        self.assertEqual(len(plan), 16)
        self.assertEqual(plan[:4], [(1, "pool"), (1, "panel4"), (2, "panel4"), (2, "pool")])
        self.assertEqual(plan[6:8], [(4, "panel4"), (4, "pool")])
        rows = [dict.fromkeys(FIELDS, 100 if pair <= 3 else 2 if mode == "pool" else 1)
                | dict(pair=pair, kernel_variant=mode, phase="measured" if pair > 3 else "warmup")
                for pair, mode in plan]
        summary = summarize(rows, CONTROL, CANDIDATE)
        self.assertEqual(summary["speedups"]["decode_tps"]["ratio_of_medians"], 2)
        for bad in (rows[:-1], rows[::-1], rows+rows[-1:]):
            with self.assertRaises(ValueError):
                summarize(bad, CONTROL, CANDIDATE)

    def test_counts(self):
        self.assertEqual(check_workers(["workers 84468 84468"], CONTROL), 84468)
        self.assertEqual(check_workers(["workers 3 3"], CANDIDATE), 3)
        for lines in ([], ["workers 3 2"], ["workers 4 4"], ["workers 3 3"]*2, ["workers 84468 84468"]):
            with self.assertRaises(ValueError):
                check_workers(lines, CANDIDATE)

    def test_unknown_kernel(self):
        with self.assertRaises(ValueError):
            list(schedule("x", "pool"))


if __name__ == "__main__":
    unittest.main()
