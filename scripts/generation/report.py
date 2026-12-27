"""Keep every trial, even failed ones. Only compare complete matched samples."""
import csv
import json
import math
import statistics

from .workload import quality

COMPARISON = ["first"] + ["warmup"] * 3 + ["measured"] * 5
METRICS = ("load_ms", "ttft_ms", "prefill_tps", "decode_tps", "ms_per_token", "rss_peak_bytes")


def check(row, packet, reference):
    prompt = packet.pop("prompt_ids")
    ids = packet["output_ids"]
    if prompt != reference.prompt:
        raise ValueError("input IDs differ from reference")
    if row["cap_4gb"] and packet["address_limit_bytes"] != 4_000_000_000:
        raise ValueError("unverified process limit")
    if not isinstance(ids, list):
        raise ValueError("invalid output IDs")
    valid = quality(ids, packet["stop_reason"], row["max_new_tokens"], reference)
    for key in ("load_ms", "tokenize_ms", "prefill_ms", "request_ms", "prefill_tps",
                "decode_ms", "decode_tps", "ms_per_token", "ttft_ms", "rss_peak_bytes"):
        value = packet[key]
        if value is not None and (type(value) not in (int, float)
                                  or not math.isfinite(value) or value < 0):
            raise ValueError("invalid measurement")
    if (packet["ttft_ms"] is None) != (not ids):
        raise ValueError("inconsistent time to first ID")
    if len(ids) < 2 and any(packet[k] is not None for k in ("decode_tps", "decode_ms", "ms_per_token")):
        raise ValueError("decode without two IDs")
    row.update(packet)
    first = row["phase"] == "first"
    row.update(prompt_tokens=len(prompt), output_tokens=len(ids), valid_quality=valid,
               reference_tokens=min(len(reference.expected), len(ids)),
               cold_load_ms=packet["load_ms"] if first else None,
               warm_load_ms=None if first else packet["load_ms"],
               load_to_first_ms=packet["load_ms"] + packet["ttft_ms"] if ids else None)
    if valid is False:
        raise ValueError("output IDs or stop differ from reference")


def summarize(rows):
    if [r["phase"] for r in rows] != COMPARISON or any(r["error"] for r in rows):
        raise ValueError("incomplete comparison")
    for field in ("output_ids", "stop_reason", "model_sha", "binary_sha", "device_id",
                  "prompt_id", "context", "max_new_tokens", "address_limit_bytes"):
        if any(r[field] != rows[0][field] for r in rows):
            raise ValueError("divergent comparison")
    samples = [r for r in rows if r["phase"] == "measured"]
    summary = {}
    for key in METRICS:
        values = [r[key] for r in samples]
        if any(v is None for v in values):
            summary[key] = None
        else:
            median = statistics.median(values)
            summary[key] = dict(median=median,
                                mad=statistics.median(abs(v - median) for v in values))
    return dict(measured=len(samples), metrics=summary)


def export(path, rows):
    """Update after each run so an interrupted campaign retains completed trials."""
    data = json.dumps(rows, indent=2, allow_nan=False)
    keys = dict.fromkeys(k for row in rows for k in row)
    csv_path = path / "runs.csv.tmp"
    with csv_path.open("w", newline="", encoding="utf-8") as file:
        writer = csv.DictWriter(file, fieldnames=keys)
        writer.writeheader()
        for row in rows:
            writer.writerow({k: json.dumps(v) if isinstance(v, (list, bool)) else v
                             for k, v in row.items()})
    json_path = path / "runs.json.tmp"
    json_path.write_text(data + "\n", encoding="utf-8")
    csv_path.replace(path / "runs.csv")
    json_path.replace(path / "runs.json")
