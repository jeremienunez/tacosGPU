"""Compare four-row projections with scoped versus reusable worker threads."""
from pathlib import Path
import argparse
import hashlib
import json
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "pairs"))
from run import run, require
from summary import ID_SHA, summarize, verify

CONTROL = "panel4"
CANDIDATE = "pool"
# TG-008 previous five-pair result. Keep it separate from the new comparison.
HISTORICAL = 1.6273183793873862
EXPECTED = {CONTROL: 3 * (28028 + 128), CANDIDATE: 3}


def check_workers(lines, kernel):
    expected = EXPECTED[kernel]
    workers = [line for line in lines if line.startswith("workers ")]
    require(workers == [f"workers {expected} {expected}"], "unexpected helper lifecycle")
    return expected


def check_trial(raw, row):
    name = row["kernel_variant"]
    path = raw / f"{row['pair']}-{name}"
    count = check_workers(path.with_suffix(".log").read_text().splitlines(), name)
    ids = " ".join(map(str, row["output_ids"])).encode("ascii")
    require(hashlib.sha256(ids).hexdigest() == ID_SHA, "prior 128-ID replay differs")
    require(row["peak_thermal"] == row["peak_sensor_status"] == 0, "observed thermal restriction")
    row.update(helpers_created=count, helpers_joined=count)


def analyze(root):
    rows = json.loads((root / "runs.json").read_bytes())
    raw = root / "raw"
    verify(raw, rows, CONTROL, CANDIDATE)
    for row in rows:
        counts = row["helpers_created"], row["helpers_joined"]
        check_trial(raw, row)
        require(counts == (row["helpers_created"], row["helpers_joined"]), "counter mismatch")
        require(row["profile"] == "thread-reuse" and row["backend"] == "cpu"
                and row["sampling"] == "greedy" and row["kv_dtype"] == row["activation_dtype"] == "f32",
                "unexpected workload")
    result = summarize(rows, CONTROL, CANDIDATE)
    current = result["samples"][CONTROL]["decode_tps"]["median"]
    new = result["samples"][CANDIDATE]["decode_tps"]["median"]
    result.update(control=CONTROL, candidate=CANDIDATE, historical_panel4_tps=HISTORICAL,
                  pool_over_historical=new / HISTORICAL, pool_minus_historical_tps=new - HISTORICAL,
                  control_over_historical=current / HISTORICAL, pool_minus_control_tps=new - current)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--remote")
    parser.add_argument("--binary", type=Path)
    args = parser.parse_args()
    if bool(args.remote) != bool(args.binary):
        parser.error("supply both --remote and --binary to run or neither to verify")
    if args.remote:
        run(args, CONTROL, CANDIDATE, check_trial)
    print(json.dumps(analyze(args.output), indent=2, allow_nan=False))
