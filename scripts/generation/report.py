"""Keep every trial, even failed ones. Only compare complete matched samples."""
import csv
import json
import math
import statistics

from .workload import quality

COMPARISON = ["first"] + ["warmup"] * 3 + ["measured"] * 5
METRICS = ("load_ms", "ttft_ms", "prefill_tps", "decode_tps", "ms_per_token", "rss_peak_bytes")


DURATIONS = ("load_ms", "tokenize_ms", "prefill_ms", "request_ms", "prefill_tps",
             "decode_ms", "decode_tps", "ms_per_token", "ttft_ms")
WORKER = (*DURATIONS, "rss_peak_bytes", "address_limit_bytes", "output_ids", "stop_reason")


COUNTERS = ("threads", "helpers_created", "helpers_joined", "block_projections", "head_projections")
EXECUTION = ("kernel_variant", *COUNTERS, "setup_ms")
NATIVE_METRICS = ("setup_ms", "request_ms", "request_tps", "load_and_request_tps")


def check_execution(row, packet, inputs, outputs):
    for key in COUNTERS:
        if type(packet[key]) is not int or packet[key] < 0:
            raise ValueError("invalid native counter")
    requested = row["requested_threads"]
    count = packet["threads"]
    created = packet["helpers_created"]
    if requested is not None and (type(requested) is not int or requested not in range(1, 5)):
        raise ValueError("invalid thread request")
    if count not in range(1, 5) or (requested is not None and count not in (1, requested)):
        raise ValueError("inconsistent thread count")
    if created != packet["helpers_joined"]:
        raise ValueError("unjoined helper")
    if count == 1:
        # A partial startup falls back before prefill. At least one helper
        # must have failed to start, so at most N-2 were created.
        if packet["kernel_variant"] != "scalar" or created > max(0, (requested or 4) - 2):
            raise ValueError("inconsistent scalar execution")
    elif packet["kernel_variant"] != "panel4" or created != count - 1:
        raise ValueError("inconsistent panel execution")
    if packet["block_projections"] != (inputs + outputs) * 28 * 7:
        raise ValueError("incomplete block projection coverage")
    if packet["head_projections"] != outputs + (packet["stop_reason"] == "eos"):
        raise ValueError("inconsistent vocabulary projection count")
    row.update({key: packet[key] for key in EXECUTION})
    duration = packet["request_ms"]
    total = duration + packet["load_ms"]
    row["request_tps"] = outputs * 1000 / duration if duration else None
    row["load_and_request_tps"] = outputs * 1000 / total if total else None


def empty():
    return dict.fromkeys((*WORKER, *EXECUTION, *NATIVE_METRICS, "prompt_tokens", "output_tokens", "reference_tokens",
                          "cold_load_ms", "warm_load_ms", "load_to_first_ms"))


def check_times(packet, inputs, outputs):
    durations = (*DURATIONS, "setup_ms") if "setup_ms" in packet else DURATIONS
    for key in durations:
        value = packet[key]
        if value is not None and (type(value) not in (int, float)
                                  or not math.isfinite(value) or value < 0):
            raise ValueError("invalid measurement")
    for key in ("rss_peak_bytes", "address_limit_bytes"):
        value = packet[key]
        if value is not None and (type(value) is not int or value <= 0):
            raise ValueError("invalid memory reading")

    def require(key, expected):
        value = packet[key]
        if value is None or expected is None:
            if value != expected:
                raise ValueError(f"inconsistent {key}")
        elif not math.isclose(value, expected):
            raise ValueError(f"inconsistent {key}")

    prefill = packet["prefill_ms"]
    require("prefill_tps", 1000 * inputs / prefill if prefill else None)
    if (packet["ttft_ms"] is None) != (outputs == 0):
        raise ValueError("inconsistent time to first ID")
    duration = packet["decode_ms"]
    if (duration is None) != (outputs < 2):
        raise ValueError("inconsistent decode duration")
    require("decode_tps", 1000 * (outputs - 1) / duration if duration else None)
    require("ms_per_token", duration / (outputs - 1) if duration else None)
    if any(packet[k] is None for k in ("load_ms", "tokenize_ms", "prefill_ms", "request_ms")):
        raise ValueError("missing trial duration")
    setup = packet.get("setup_ms", 0)
    if setup is None:
        raise ValueError("missing setup time")
    earliest = packet["tokenize_ms"] + setup + prefill
    first = packet["ttft_ms"] if outputs else earliest
    if first + 1e-6 < earliest or packet["request_ms"] + 1e-6 < first + (duration or 0):
        raise ValueError("inconsistent event order")


def check(row, packet, reference):
    # Only archived experiments omit the native execution fields.
    native = "requested_threads" in row
    expected = {*WORKER, "prompt_ids"}
    if native:
        expected.update(EXECUTION)
    if not isinstance(packet, dict) or set(packet) != expected:
        raise ValueError("unexpected worker fields")
    prompt = packet["prompt_ids"]
    ids = packet["output_ids"]
    if prompt != reference.prompt or not all(type(n) is int for n in prompt):
        raise ValueError("input IDs differ from reference")
    if row["cap_4gb"] and packet["address_limit_bytes"] != 4_000_000_000:
        raise ValueError("unverified process limit")
    if not isinstance(ids, list):
        raise ValueError("invalid output IDs")
    valid = quality(ids, packet["stop_reason"], row["max_new_tokens"], reference)
    check_times(packet, len(prompt), len(ids))
    if native:
        check_execution(row, packet, len(prompt), len(ids))
    row.update({key: packet[key] for key in WORKER})
    # File-cache measurements are distinct from a fresh process. ADB cannot
    # tell us if the transfer left every page resident.
    resident = row["file_cache_bytes_before"]
    hot = resident is not None and resident >= reference.model_bytes
    row.update(prompt_tokens=len(prompt), output_tokens=len(ids), valid_quality=valid,
               reference_tokens=min(len(reference.expected), len(ids)),
               cold_load_ms=packet["load_ms"] if resident == 0 else None,
               warm_load_ms=packet["load_ms"] if hot else None,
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
    native = "requested_threads" in rows[0]
    if any(("requested_threads" in r) != native for r in rows):
        raise ValueError("mixed packet formats")
    if native:
        for key in ("requested_threads", "kernel_variant", "threads", "helpers_created", "helpers_joined"):
            if any(row[key] != rows[0][key] for row in rows):
                raise ValueError("mixed execution modes")
        if rows[0]["requested_threads"] not in (None, rows[0]["threads"]):
            raise ValueError("requested parallelism unavailable")
    samples = [r for r in rows if r["phase"] == "measured"]
    summary = {}
    metrics = METRICS + NATIVE_METRICS if native else METRICS
    for key in metrics:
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
