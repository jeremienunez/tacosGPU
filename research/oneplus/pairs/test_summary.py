"""Offline checks for the matched schedule and its two different speedup summaries."""
import unittest
from unittest.mock import patch

from run import schedule
from summary import FIELDS, summarize, verify
from monitor import remote, snapshot


def campaign():
    rows = []
    for i, (pair, mode) in enumerate(schedule(), 1):
        value = (10, 11, 12, 1, 2, 3, 4, 5)[pair-1]
        if mode == "panel4":
            value = (100, 110, 120, 10, 6, 12, 4, 10)[pair-1]
        rows.append(dict.fromkeys(FIELDS, value) | dict(
            pair=pair, kernel_variant=mode, phase="measured" if pair >= 4 else "warmup", run=i))
    return rows


class Matched(unittest.TestCase):
    def test_orders_and_medians(self):
        rows = campaign()
        self.assertEqual(len(rows), 16)
        self.assertEqual([r["kernel_variant"] for r in rows[:4]], ["panel4", "scalar", "scalar", "panel4"])
        result = summarize(rows)
        gain = result["speedups"]["decode_tps"]
        self.assertAlmostEqual(gain["ratio_of_medians"], 10/3)
        self.assertEqual(gain["paired_ratios"]["median"], 3)
        self.assertEqual(result["samples"]["scalar"]["decode_tps"]["mad"], 1)
        self.assertEqual(result["samples"]["panel4"]["decode_tps"]["mad"], 2)

    def test_never_treat_partial_as_final(self):
        rows = campaign()
        with self.assertRaises(ValueError):
            verify(None, rows[:-1])
        for bad in (rows[:-1], rows[::-1], rows+[rows[-1]]):
            with self.assertRaises(ValueError):
                summarize(bad)

    def test_staging_path_and_current_sensor(self):
        for bad in ("", "a; b", "/data/local/tmp/tg008.12345678/model", "/data/local/tmp/*"):
            with self.assertRaises(ValueError):
                remote(bad)
        text = """pid: 123
Threads: 4
Cpus_allowed_list: 4-7
VmHWM:   4096 kB
Max address space  4000000000  4000000000  bytes
  temperature: 299
Thermal Status: 0
Temperature{mValue=41.5, mType=0, mName=CPU0, mStatus=0}
Temperature{mValue=43.0, mType=0, mName=CPU1, mStatus=0}
Temperature{mValue=32.0, mType=1, mName=GPU0, mStatus=0}"""
        with patch("monitor.adb", return_value=text):
            s = snapshot("/data/local/tmp/tg008.12345678")
        self.assertEqual((s["cpu_c"], s["gpu_c"], s["battery_c"]), (43, 32, 29.9))
        self.assertEqual((s["affinity"], s["threads"], s["cap"]), ("4-7", 4, 4000000000))
        self.assertEqual(s["hwm_bytes"], 4194304)


if __name__ == "__main__":
    unittest.main()
