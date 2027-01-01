"""Offline checks for trial planning, sensor interpretation and both export formats."""
import argparse
import csv
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import benchmark_generation as benchmark
from generation import device, report
from generation.workload import case, quality


def packet():
    return dict(prompt_ids=case("code").prompt, output_ids=[264, 488, 293], stop_reason="limit",
                load_ms=1500, tokenize_ms=2, prefill_ms=800, prefill_tps=10,
                request_ms=1200, ttft_ms=940, decode_ms=250, decode_tps=8, ms_per_token=125,
                rss_peak_bytes=12345678, address_limit_bytes=4000000000)


def base():
    return dict(cap_4gb=True, file_cache_bytes_before=None, max_new_tokens=3, device_id="test",
                prompt_id="code", model_sha="test-model", binary_sha="test-worker",
                context=512, error=None)


def sample(phase="first", cached=None):
    row = dict(base(), phase=phase)
    row["file_cache_bytes_before"] = cached
    report.check(row, packet(), case("code"))
    return row


class Trials(unittest.TestCase):
    def test_quality_does_not_certify_an_unknown_suffix(self):
        ref = case("even-numbers")
        self.assertEqual(len(ref.prompt), 15)
        self.assertEqual(len(ref.expected), 8)
        self.assertIs(quality(ref.expected, "limit", 8, ref), True)
        self.assertIs(quality(ref.expected + [3] * 120, "limit", 128, ref), None)
        self.assertIs(quality(ref.expected, "eos", 128, ref), None)
        for ids, stop in [(ref.expected[:-1], "eos"), (ref.expected, "limit"),
                          (ref.expected[::-1], "eos"), (ref.expected, "context"),
                          (ref.expected + [151645], "eos"), (ref.expected + [True], "eos")]:
            self.assertIs(quality(ids, stop, 128, ref), False)

    def test_eos_and_limit_priority(self):
        ref = case("chat-with-system")
        self.assertEqual(len(ref.prompt), 33)
        self.assertTrue(ref.system)
        self.assertIs(quality([10331], "eos", 128, ref), True)
        self.assertIs(quality([10331], "limit", 1, ref), True)
        self.assertIs(quality([10331], "eos", 1, ref), False)
        self.assertIs(quality([10331, 0], "eos", 128, ref), False)
        self.assertIs(quality([], "eos", 128, ref), False)

    def test_real_cases_and_known_rates(self):
        row = sample()
        self.assertEqual((row["prompt_tokens"], row["output_tokens"]), (8, 3))
        self.assertEqual(row["load_to_first_ms"], 2440)
        self.assertTrue(row["valid_quality"])
        self.assertNotIn("prompt_ids", row)
        self.assertNotIn("text", row)
        for changed in [dict(decode_tps=12), dict(ms_per_token=250), dict(prefill_tps=11),
                        dict(prompt_ids=None), dict(output_ids=[264, 488, 0]), dict(ttft_ms=800),
                        dict(decode_ms=0), dict(rss_peak_bytes=-1), dict(load_ms=float("nan")),
                        dict(request_ms=1100), dict(address_limit_bytes=None),
                        dict(address_limit_bytes=4294967296), dict(text="unwanted")]:
            with self.subTest(changed=changed), self.assertRaises(ValueError):
                report.check(base(), {**packet(), **changed}, case("code"))

    def test_no_intervals(self):
        trial = dict(packet(), decode_ms=None, decode_tps=None, ms_per_token=None)
        for n in (0, 1):
            trial["ttft_ms"] = 940 if n else None
            report.check_times(trial, 8, n)
            with self.assertRaises(ValueError):
                report.check_times(dict(trial, decode_tps=0), 8, n)

    def test_temperatures_and_memory(self):
        self.assertEqual(device.battery("  level: 47\n  temperature: 315\n"), (31.5, 47))
        self.assertEqual(device.battery("Capacity level: 3\n  temperature: -15"), (-1.5, None))
        self.assertEqual(device.battery("not accessible"), (None, None))
        self.assertEqual(device.memory("MemTotal:   4000000 kB\n"), 4096000000)
        self.assertIsNone(device.memory("MemAvailable: 100 kB"))

    def test_cache_evidence(self):
        self.assertEqual(sample(cached=0)["cold_load_ms"], 1500)
        self.assertEqual(sample(cached=248303616)["warm_load_ms"], 1500)
        for resident in (None, 42):
            row = sample(cached=resident)
            self.assertIsNone(row["cold_load_ms"])
            self.assertIsNone(row["warm_load_ms"])

    def test_only_five_measured_trials_in_statistics(self):
        rows = [sample(p) for p in benchmark.phases("comparison")]
        self.assertEqual([r["phase"] for r in rows], ["first"] + ["warmup"] * 3 + ["measured"] * 5)
        for row, value in zip(rows, [5000] * 4 + [2500, 3100, 2900, 3200, 3000]):
            row["load_ms"] = value
        summary = report.summarize(rows)
        self.assertEqual(summary["measured"], 5)
        self.assertEqual(summary["metrics"]["load_ms"], {"median": 3000, "mad": 100})
        self.assertNotIn("p95", json.dumps(summary))
        for bad in (rows[1:], rows[:-1], rows[::-1], rows + rows[-1:]):
            with self.assertRaises(ValueError):
                report.summarize(bad)
        for change in (dict(error="OOM"), dict(output_ids=[264, 293, 488]),
                       dict(context=2048), dict(device_id="other"), dict(stop_reason="eos")):
            with self.assertRaises(ValueError):
                report.summarize(rows[:-1] + [{**rows[-1], **change}])

    def test_only_the_model_file_bounds_the_request(self):
        def refused(context, quota):
            args = argparse.Namespace(prompt_id="code", context=context, max_new_tokens=quota,
                                      model=Path("absent.gguf"))
            with self.assertRaises(ValueError) as told:
                benchmark.run(args)
            return str(told.exception)
        for context, quota in [(2049, 1), (512, 257), (262144, 4096)]:
            self.assertIn("pinned model file", refused(context, quota))  # the request is valid
        prompt = len(case("code").prompt)
        for context, quota in [(0, 1), (-1, 1), (512, 0), (prompt, 1), (prompt + 3, 4)]:
            self.assertIn("room for the prompt", refused(context, quota))

    def test_sustained_is_separate(self):
        with patch("benchmark_generation.time.monotonic", side_effect=[10, 10, 1809, 1810]):
            self.assertEqual(list(benchmark.phases("sustained")), ["sustained"] * 2)

    def test_failed_process_has_no_synthetic_timings(self):
        with patch("benchmark_generation.subprocess.run",
                   side_effect=subprocess.CalledProcessError(137, "worker")):
            row = benchmark.measure(base() | {"error": None}, "first", 1, case("code"),
                                    (["worker"], None), lambda: (None, None))
        self.assertEqual(row["error"], "worker exit 137")
        for key in ("output_ids", "ttft_ms", "decode_tps", "rss_peak_bytes", "valid_quality"):
            self.assertIsNone(row[key])

    def test_csv_json_round_trip(self):
        row = sample()
        row["notes"] = 'a, "b"\nété'
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            report.export(directory, [row])
            self.assertEqual(json.loads((directory / "runs.json").read_bytes()), [row])
            with (directory / "runs.csv").open(newline="", encoding="utf-8") as file:
                record, = csv.DictReader(file)
            self.assertEqual(record["notes"], row["notes"])
            self.assertEqual(record["error"], "")
            self.assertEqual(json.loads(record["output_ids"]), row["output_ids"])
            self.assertEqual(record["valid_quality"], "true")
            with self.assertRaises(ValueError):
                report.export(directory, [dict(row, load_ms=float("inf"))])
            self.assertEqual(json.loads((directory / "runs.json").read_bytes()), [row])


if __name__ == "__main__":
    unittest.main()
