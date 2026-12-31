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


class Gap(NamedTuple):
    device: str
    campaign: str
    session: str
    input: str
    gain: float      # percent


def _by_round(table, keys, run):
    """Median over paired runs of our rate against BitGPU's, one value per group."""
    groups = defaultdict(lambda: defaultdict(dict))
    for row in table:
        groups[tuple(row[key] for key in keys)][row["engine"]][row[run]] = number(row, "decode_tps")
    for group, engines in sorted(groups.items()):
        ours, theirs = engines.get("TacosGPU", {}), engines.get("BitGPU", {})
        shared = sorted(set(ours) & set(theirs))
        if shared:
            yield group, median([gain(ours[key], theirs[key]) for key in shared])


def _on_phone(campaign, name):
    """One prefill campaign of the phone, which is one session."""
    table = rows(PHONE, phase="measured", campaign=campaign)
    return [Gap("oneplus", name, campaign, size, value) for (size,), value in _by_round(table, ("input_tokens",), "round")]


def sixteen_on_adreno():
    """A profile set aside: the sixteen lanes of the RTX, on the phone."""
    return _on_phone("1", "seize voies sur Adreno")


def four_on_rtx():
    """A profile set aside: the four lanes of the phone, on the RTX."""
    return [Gap("nvidia", "quatre voies sur RTX", row["session"], row["scenario"], number(row, "decode_tps_vs_BitGPU_pct"))
            for row in rows(RTX_FOUR)]


def gaps():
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
    return kept + _on_phone("3", "quatre voies")
