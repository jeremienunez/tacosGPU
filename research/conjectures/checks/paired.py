"""The paired series of the record: our decode rate against BitGPU's, with the session of each one."""
from collections import defaultdict
from typing import NamedTuple

from records import gain, median, number, rows

from .exactness import ROUNDS

ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
RTX = "research/prefill/profile/rtx-sessions.csv"
RTX_FOUR = "research/prefill/profile/architecture-rtx4.csv"
SHARING = "research/prefill/profile/sharing-sessions.csv"
CALIBRATION = "research/prefill/profile/calibration.csv"
DECODE = "research/prefill/decode.csv"
PHONE = "research/prefill/oneplus.csv"
SOURCES = (ARCHITECTURE, RTX, SHARING, CALIBRATION, DECODE, PHONE)
GPU = {"rtx": "nvidia"}
ENGINES = ("TacosGPU", "BitGPU")
# Both recorded protocols exclude the first launch and the three warm-ups.
MEASURED = ("5", "6", "7", "8", "9")


class Gap(NamedTuple):
    device: str
    campaign: str
    session: str
    input: str
    gain: float | None      # percent, absent if any round lacks its pair


def _by_round(table, keys, run):
    """Median over paired runs of our rate against BitGPU's, one value per group."""
    groups = defaultdict(lambda: {engine: {} for engine in ENGINES})
    for row in table:
        engine = row["engine"]
        if engine not in ENGINES:
            raise ValueError(f"unexpected engine: {engine!r}")
        round_key = row[run]
        if round_key not in MEASURED:
            raise ValueError(f"unexpected round: {round_key!r}")
        rate = number(row, "decode_tps")
        if rate <= 0:
            raise ValueError(f"decode_tps must be positive: {rate}")
        group = tuple(row[key] for key in keys)
        slots = groups[group][engine]
        if round_key in slots:
            raise ValueError(f"duplicate round {round_key!r} for {engine} in {group}")
        slots[round_key] = rate
    for group, engines in sorted(groups.items()):
        if any(len(side) != len(MEASURED) for side in engines.values()):
            yield group, None
            continue
        ours, theirs = engines["TacosGPU"], engines["BitGPU"]
        yield group, median([gain(ours[key], theirs[key]) for key in MEASURED])


def _on_phone(campaign, name):
    """One prefill campaign of the phone, which is one session."""
    table = rows(PHONE, phase="measured", campaign=campaign)
    return [Gap("oneplus", name, campaign, size, value) for (size,), value in _by_round(table, ("input_tokens",), "round")]


def sixteen_on_adreno():
    """A profile set aside: the sixteen lanes of the RTX, on the phone."""
    return [gap for gap in _on_phone("1", "seize voies sur Adreno") if gap.gain is not None]


def four_on_rtx():
    """A profile set aside: the four lanes of the phone, on the RTX."""
    return [Gap("nvidia", "quatre voies sur RTX", row["session"], row["scenario"], number(row, "decode_tps_vs_BitGPU_pct"))
            for row in rows(RTX_FOUR)]


def gaps(include_incomplete=False):
    """The series run with the profile kept for their GPU.

    A rate with other tokens compares nothing: such a series is left out. Today it is the prompt
    fr of the RTX under free lanes; one more would be missing from what the leaf needs.
    """
    kept = [Gap(row["device"], "architecture", row["session"], row["scenario"], number(row, "decode_tps_vs_BitGPU_pct"))
            for row in rows(ARCHITECTURE) if row["policy_exact"] == "True"]
    kept += [Gap("nvidia", "seize voies ordonnées", row["session"], row["scenario"],
                 number(row, "decode_tps_fixed_vs_BitGPU_pct"))
             for row in rows(RTX) if row["fixed_exact"] == row["BitGPU_exact"] == str(ROUNDS)]
    kept += [Gap(GPU.get(row["device"], row["device"]), "partage", row["session"], row["input_tokens"],
                 number(row, "decode_tps_vs_BitGPU_pct")) for row in rows(SHARING)]
    kept += [Gap(row["device"], "calibrage", row["session"], row["input_tokens"], number(row, "decode_tps_delta_pct"))
             for row in rows(CALIBRATION, version="final")]
    kept += [Gap(device, "variantes", series, f"{variant} {size}", value)
             for (device, size, variant, series), value in
             _by_round(rows(DECODE, campaign="paired"), ("device", "input", "variant", "series"), "run")]
    kept += _on_phone("3", "quatre voies")
    return kept if include_incomplete else [gap for gap in kept if gap.gain is not None]
