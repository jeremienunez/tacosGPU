"""Validate the S0 OnePlus observations and print medians. No device or model needed."""

import csv
from math import isclose, isfinite
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
DIGEST = "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4"
PATHS = ("native", "wasm", "TacosGPU-1", "BitGPU-1", "TacosGPU-3", "BitGPU-3")
PHASES = ["first"] + ["warmup"] * 3 + ["measured"] * 5


def read_rows(path):
    with path.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def gpu_reference(rows):
    result = {}
    for row in rows:
        campaign = row["campaign"]
        if row["input_tokens"] != "15" or campaign not in ("1", "3"):
            continue
        key = (f"{row['engine']}-{campaign}", int(row["round"]))
        if key in result:
            raise ValueError(f"duplicate Adreno result {key}")
        result[key] = row
    return result


def checked(rows, gpu):
    values = {name: {} for name in PATHS}
    for row in rows:
        name, run = row["path"], int(row["run"])
        if name not in values or not 1 <= run <= 9 or run in values[name]:
            raise ValueError(f"unexpected or duplicate observation {name} {run}")
        if (row["phase"] != PHASES[run - 1] or row["input_tokens"] != "15"
                or row["output_tokens"] != "128" or row["stop"] != "limit"
                or row["output_sha256"] != DIGEST):
            raise ValueError(f"workload or output mismatch {name} {run}")
        fields = ("ttft_ms", "decode_tps", "elapsed_ms")
        sample = tuple(float(row[k]) for k in fields)
        ttft, rate, elapsed = sample
        span = float(row["decode_ms"])
        if (not all(isfinite(x) and x > 0 for x in (*sample, span))
                or ttft + span > elapsed + 0.00001
                or not isclose(rate, 127000 / span, abs_tol=0.000001)):
            raise ValueError(f"inconsistent token timing {name} {run}")
        if name not in ("native", "wasm"):
            source = gpu.get((name, run))
            if (not source or source["phase"] != row["phase"]
                    or source["output_tokens"] != row["output_tokens"]
                    or any(not isclose(float(source[k]), x, rel_tol=0, abs_tol=0.00001)
                           for k, x in zip(fields, sample))):
                raise ValueError(f"Adreno source mismatch {name} {run}")
        values[name][run] = sample
    if any(len(series) != 9 for series in values.values()):
        raise ValueError("incomplete campaign")
    return values


def main():
    records = read_rows(HERE / "oneplus.csv")
    source = read_rows(HERE.parent / "prefill" / "oneplus.csv")
    print("path,ttft_ms,decode_tps,elapsed_ms")
    for name, series in checked(records, gpu_reference(source)).items():
        measured = [series[n] for n in range(5, 10)]
        ttft, rate, elapsed = map(median, zip(*measured))
        print(f"{name},{ttft:.2f},{rate:.5f},{elapsed:.2f}")


if __name__ == "__main__":
    main()
