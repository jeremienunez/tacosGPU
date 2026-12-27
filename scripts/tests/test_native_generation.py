"""Native execution metadata, fallback, preserved experimental packets and routing."""
import argparse
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import benchmark_generation
from generation import device, report
from generation.workload import case
from test_generation import base, packet


def native(n=4):
    return dict(packet(), kernel_variant="panel4" if n > 1 else "scalar", threads=n,
                helpers_created=n-1, helpers_joined=n-1, block_projections=2156,
                head_projections=3, setup_ms=1.5)


def checked(n, requested=None, **changes):
    row = dict(base(), requested_threads=requested, phase="first")
    report.check(row, {**native(n), **changes}, case("code"))
    return row


class NativeTrials(unittest.TestCase):
    def test_selected_or_explicit(self):
        for n in range(1, 5):
            for requested in (None, n):
                row = checked(n, requested)
                self.assertEqual(row["threads"], n)
                self.assertEqual(row["helpers_created"], n-1)
                self.assertEqual(row["helpers_joined"], n-1)
                self.assertEqual(row["kernel_variant"], "panel4" if n > 1 else "scalar")
                self.assertEqual(row["setup_ms"], 1.5)
                self.assertEqual(row["request_tps"], 2.5)
                self.assertAlmostEqual(row["load_and_request_tps"], 3000/2700)

    def test_fallback_is_visible_and_excluded_from_comparison(self):
        for launched in (0, 1, 2):
            row = checked(1, 4, helpers_created=launched, helpers_joined=launched)
            self.assertEqual((row["requested_threads"], row["threads"]), (4, 1))
            self.assertEqual(row["kernel_variant"], "scalar")
            with self.assertRaises(ValueError):
                report.summarize([dict(row, phase=p) for p in report.COMPARISON])
        rows = [dict(checked(4), phase=p) for p in report.COMPARISON]
        self.assertEqual(report.summarize(rows)["metrics"]["setup_ms"]["median"], 1.5)
        legacy = rows[-1].copy()
        del legacy["requested_threads"]
        with self.assertRaises(ValueError):
            report.summarize(rows[:-1] + [legacy])
        rows[-1] = dict(checked(3), phase="measured")
        with self.assertRaises(ValueError):
            report.summarize(rows)

    def test_reject_inconsistent_reports(self):
        for change in (dict(helpers_joined=2), dict(helpers_created=2, helpers_joined=2),
                       dict(threads=0), dict(threads=True), dict(threads=5), dict(kernel_variant="scalar"),
                       dict(setup_ms=-1), dict(setup_ms=float("inf")), dict(setup_ms=150),
                       dict(block_projections=2155), dict(head_projections=4), dict(head_projections=3.0)):
            with self.subTest(change=change), self.assertRaises(ValueError):
                checked(4, **change)
        with self.assertRaises(ValueError):
            checked(3, 2)
        with self.assertRaises(ValueError):
            checked(1, 1, helpers_created=1, helpers_joined=1)

    def test_eos_scored_but_not_advanced(self):
        ref = case("chat-with-system")
        row = dict(base(), requested_threads=4, max_new_tokens=128)
        trial = dict(native(), prompt_ids=ref.prompt, output_ids=[10331], stop_reason="eos",
                     prefill_tps=41.25, decode_tps=None, decode_ms=None, ms_per_token=None,
                     head_projections=2, block_projections=(33+1)*196)
        report.check(row, trial, ref)
        self.assertTrue(row["valid_quality"])
        with self.assertRaises(ValueError):
            report.check(row, dict(trial, head_projections=1), ref)

    def test_only_old_lab_packets_may_omit_engine_metadata(self):
        report.check(base(), packet(), case("code"))
        with self.assertRaises(ValueError):
            report.check(dict(base(), requested_threads=None), packet(), case("code"))
        for key in ("threads", "kernel_variant", "setup_ms"):
            trial = native()
            del trial[key]
            with self.assertRaises(ValueError):
                report.check(base(), trial, case("code"))

    def test_thread_argument(self):
        for invalid in ("+1", " 1", "0", "5", "1.0", "two", "１２"):
            with self.assertRaises(argparse.ArgumentTypeError):
                benchmark_generation.threads(invalid)
        self.assertEqual(benchmark_generation.threads("4"), 4)
        args = SimpleNamespace(threads=4, adb=False, context=512, max_new_tokens=128,
                               cap_4gb=False, model=Path("model"))
        with device.command(args, "generation", case("code")) as (cmd, _):
            self.assertEqual(cmd, ["generation", "--threads", "4", "model", "512", "128"])
        args.adb = True
        with patch("generation.device.adb", return_value="/data/local/tmp/tg007.12345678"), \
                patch("generation.device.subprocess.run"):
            with device.command(args, "generation", case("code")) as (cmd, _):
                self.assertTrue(cmd[-1].endswith("exec ./generation --threads 4 model 512 128"))
            args.threads = None
            with device.command(args, "generation", case("code")) as (cmd, _):
                self.assertTrue(cmd[-1].endswith("exec ./generation model 512 128"))


if __name__ == "__main__":
    unittest.main()
