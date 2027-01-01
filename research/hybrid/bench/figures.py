"""Turn what an engine gives into comparable figures: one pass, then one session."""
import hashlib
import json
import math
import statistics

from engines import Unreadable, trial

MS = 1000.0
BENCH_DEFINITION = "tokens after the first / time since the first"
TIMED, COMPUTED = "timed", "computed"  # how the first token of a pass is known
SUMMARY = ("measures", "valid_measures", "median_rate", "min_rate", "max_rate", "spread",
           "outliers", "rate_definition", "median_first_token_ms", "throttled_passes")


def digest(text):
    return hashlib.sha256(str(text).encode()).hexdigest()


def positive(value):
    return isinstance(value, (int, float)) and math.isfinite(value) and value > 0


def moment(value):
    """A token time: a finite number, never negative. A truth value is not a number."""
    number = isinstance(value, (int, float)) and not isinstance(value, bool)
    return number and math.isfinite(value) and value >= 0


def rate(result):
    """One definition for every engine: tokens after the first, over the time since the first.
    An engine that only gives its own figure keeps the name of its own definition.
    Token times count only when there is one for each token that the engine says it produced.
    One token leaves no interval: there is no rate, whatever the engine gives for its own."""
    times, count = result.get("token_ms"), result["output_tokens"]
    if times is not None:
        if not all(moment(time) for time in times) or sorted(times) != list(times):
            raise Unreadable("token times are not finite, increasing numbers from zero up")
        if len(times) != count:
            raise Unreadable(f"{len(times)} token times for {count} tokens produced")
    if count < 2:
        return None, BENCH_DEFINITION
    if times is None:
        if not positive(result.get("own_rate")):
            raise Unreadable(f"rate {result.get('own_rate')} is not a positive finite number")
        return result["own_rate"], result.get("rate_definition") or "unspecified"
    if not positive(times[-1] - times[0]):
        raise Unreadable("no time passed between the first and the last token")
    return (len(times) - 1) * MS / (times[-1] - times[0]), BENCH_DEFINITION


def measure(result, point):
    """Figures of one pass. A pass that did other work than the point is invalid, with reasons."""
    if result["context"] != point["context"]:
        raise Unreadable(f"engine applied context {result['context']}, "
                         f"the point asks {point['context']}")
    value, definition = rate(result)
    reasons = [f"{name}_tokens is {result[name + '_tokens']}, the point asks {point[name]}"
               for name in ("input", "output") if result[name + "_tokens"] != point[name]]
    reasons += [f"engine reused work: {what}" for what in result.get("reused", [])]
    times = result.get("token_ms")
    return {"valid": not reasons, "verdict": "invalid" if reasons else "measured",
            "cause": "; ".join(reasons), "decode_rate": value, "rate_definition": definition,
            "first_token_ms": times[0] if times else result.get("first_token_ms"),
            "first_token": COMPUTED if result.get("first_token_computed") else TIMED,
            "input_tokens": result["input_tokens"], "output_tokens": result["output_tokens"],
            "backend": result.get("backend") or trial.UNCONFIRMED,
            "answer": public(result.get("answer", ""))}


def summarize(passes, wanted, series):
    """Median and spread over every measure of one session. Warm-ups never count, an
    outlier is kept and named, and fewer valid measures than asked give no median."""
    measures = [entry for entry in passes if entry["role"] == "measure"]
    rates = [entry["decode_rate"] for entry in measures
             if entry.get("valid") and entry.get("decode_rate") is not None]
    firsts = [entry["first_token_ms"] for entry in measures
              if entry.get("valid") and entry.get("first_token_ms") is not None]
    summary = dict.fromkeys(SUMMARY)
    summary.update(measures=len(measures), valid_measures=len(rates), outliers=[],
                   throttled_passes=sum(bool(entry.get("throttled")) for entry in passes),
                   rate_definition=next((e.get("rate_definition") for e in measures), None))
    if not rates or len(rates) < wanted:
        return summary
    middle = statistics.median(rates)
    far = [value for value in rates
           if max(value / middle, middle / value) > series["outlier_ratio"]]
    summary.update(median_rate=middle, min_rate=min(rates), max_rate=max(rates),
                   spread=(max(rates) - min(rates)) / middle, outliers=far,
                   median_first_token_ms=statistics.median(firsts) if firsts else None)
    return summary


def public(value):
    """A number stays; a text is replaced by its fingerprint and its length."""
    if isinstance(value, (bool, int, float)):
        return value
    text = value if isinstance(value, str) else json.dumps(value, sort_keys=True)
    return f"sha256:{digest(text)} length:{len(text)}"
