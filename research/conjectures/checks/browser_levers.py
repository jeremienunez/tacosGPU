"""The WebGPU levers tried one at a time: KV sharing, calibration, fused passes."""
from collections import defaultdict

from records import gain, median, rows, seen, verdict
from records import span as _span

from . import check

ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
SHARING = "research/prefill/profile/sharing-sessions.csv"
IMPACT = "research/prefill/profile/impact-sessions.csv"
PAIRS = "research/prefill/profile/impact-pairs.csv"
ONE_WORKER = "research/prefill/profile/one-worker.csv"
SELECTION = "research/prefill/profile/selection.csv"
DECODE = "research/prefill/decode.csv"


@check("levers.sharing_on_every_gpu")
def sharing_on_every_gpu():
    table = rows(SHARING, device="rtx")
    slower = [row for row in table if float(row["decode_tps_vs_control_pct"]) < 0.0]
    sessions = {row["session"] for row in slower}
    values = [float(row["decode_tps_vs_control_pct"]) for row in table]
    return seen(len(sessions), f"RTX : débit de {_span(values)} % face au noyau d'origine, "
                f"{len(slower)} séries sur {len(table)} plus lentes, {len(sessions)} sessions", SHARING)


@check("levers.sharing_on_xe")
def sharing_on_xe():
    same_worker = [float(row["decode_tps_vs_other_pct"]) for row in rows(ARCHITECTURE, device="intel")]
    resident = [float(row["duration_pct"]) for row in rows(ONE_WORKER, name="shared")]
    impact = [float(row["duration_pct"]) for row in rows(IMPACT, name="shared")]
    against = sum(value <= 0.0 for value in same_worker) + sum(value >= 0.0 for value in resident + impact)
    apart = [float(row["duration_pct"]) for row in rows(SELECTION, vendor="intel", name="shared")]
    observed = (f"même worker : débit +{_span(same_worker)} % sur {len(same_worker)} séries, durée "
                f"{_span(resident + impact)} % sur {len(resident + impact)} sessions ; trois modèles résidents : "
                f"{sum(value > 0.0 for value in apart)} séries sur {len(apart)} plus lentes")
    return seen(against, observed, ARCHITECTURE, ONE_WORKER, IMPACT, SELECTION,
                units=len(same_worker) + len(resident) + len(impact))


@check("levers.sharing_on_adreno")
def sharing_on_adreno():
    apart = [float(row["decode_tps_vs_control_pct"]) for row in rows(SHARING, device="oneplus")]
    together = [float(row["decode_tps_vs_other_pct"]) for row in rows(ARCHITECTURE, device="oneplus")]
    observed = (f"workers distincts +{_span(apart)} % ; même worker {_span(together)} % "
                f"sur {len(together)} prompts : une session de chaque signe")
    if all(value > 0.0 for value in apart + together):
        return verdict("standing", observed, 2, SHARING, ARCHITECTURE)
    if all(value < 0.0 for value in apart + together):
        return verdict("refuted", observed, 2, SHARING, ARCHITECTURE)
    return verdict("contested", observed, 2, SHARING, ARCHITECTURE)


@check("levers.calibration_matches_sharing")
def calibration_matches_sharing():
    table = rows(PAIRS, reference="shared")
    losing = [row for row in table if float(row["saved_ms"]) < 0.0 and row["wins"] == "0"]
    lost = [-float(row["saved_ms"]) for row in table]
    return seen(len(losing), f"calibrage plus lent que le partage permanent de {_span(lost)} ms par requête, "
                f"0 tour gagné sur 8 dans {len(losing)} sessions sur {len(table)}", PAIRS)


@check("levers.fixed_threshold_on_xe")
def fixed_threshold_on_xe():
    resident = [float(row["duration_pct"]) for row in rows(ONE_WORKER, name="adaptive")]
    apart = [float(row["duration_pct"]) for row in rows(SELECTION, vendor="intel", input="384", name="adaptive")]
    shared = [float(row["duration_pct"]) for row in rows(ONE_WORKER, name="shared")]
    observed = (f"durée {_span(resident)} % dans un worker ({len(resident)} sessions), {_span(apart)} % avec "
                f"trois modèles résidents ; le partage permanent fait {_span(shared)} %")
    return seen(sum(value >= 0.0 for value in resident), observed, ONE_WORKER, SELECTION, units=len(resident))


@check("levers.fusion_speeds_decode")
def fusion_speeds_decode():
    table = rows(DECODE, campaign="rotation")
    rate = defaultdict(dict)
    for row in table:
        rate[(row["device"], row["series"], row["run"])][row["variant"]] = float(row["decode_tps"])
    series = defaultdict(list)
    for (device, number, _), variants in rate.items():
        series[(device, number)].append(gain(variants["fusion"], variants["control"]))
    medians = {key: median(values) for key, values in sorted(series.items())}
    slower = [key for key, value in medians.items() if value <= 0.0]
    parts = []
    for device in sorted({key[0] for key in medians}):
        values = [value for key, value in medians.items() if key[0] == device]
        parts.append(f"{device} {_span(values)} %")
    return seen(len(slower), f"fusion seule face au témoin, par session : {' ; '.join(parts)} ; "
                f"{len(slower)} sessions sur {len(medians)} sans gain", DECODE, units=len(medians))
