"""The WebGPU levers tried one at a time: KV sharing, calibration, fused passes."""
from collections import defaultdict

from evidence import found, reading
from records import gain, median, number, rows
from records import span as _span

from . import check

ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
SHARING = "research/prefill/profile/sharing-sessions.csv"
IMPACT = "research/prefill/profile/impact-sessions.csv"
PAIRS = "research/prefill/profile/impact-pairs.csv"
ONE_WORKER = "research/prefill/profile/one-worker.csv"
SELECTION = "research/prefill/profile/selection.csv"
DECODE = "research/prefill/decode.csv"


def _read(path, column, plan, lost, gpu, **where):
    """One column of a table, with a reading for each row; a session belongs to its measurement plan."""
    table = rows(path, **where)
    values = [number(row, column) for row in table]
    return values, [reading(lost(value), device=gpu, session=f"{plan} {row['session']}", plan=plan,
                            input=row.get("scenario") or row.get("input_tokens") or row.get("input") or "384")
                    for row, value in zip(table, values)]


def _slower(value):
    return not value > 0.0


def _longer(value):
    return not value < 0.0


@check("levers.sharing_on_every_gpu")
def sharing_on_every_gpu():
    values, readings = _read(SHARING, "decode_tps_vs_control_pct", "partage", _slower, "rtx", device="rtx")
    phone = _read(SHARING, "decode_tps_vs_control_pct", "partage", _slower, "oneplus", device="oneplus")[1]
    intel = _read(ARCHITECTURE, "decode_tps_vs_other_pct", "architecture", _slower, "intel", device="intel")[1]
    slower = [entry for entry in readings if entry.against]
    return found(readings + phone + intel, lambda: f"RTX : débit de {_span(values)} % face au noyau d'origine, "
                 f"{len(slower)} séries sur {len(values)} plus lentes, "
                 f"{len({entry.labels['session'] for entry in slower})} sessions", SHARING, ARCHITECTURE)


@check("levers.sharing_on_xe")
def sharing_on_xe():
    same, first = _read(ARCHITECTURE, "decode_tps_vs_other_pct", "architecture", _slower, "intel", device="intel")
    resident, second = _read(ONE_WORKER, "duration_pct", "un worker", _longer, "intel", name="shared")
    impact, third = _read(IMPACT, "duration_pct", "calibrage", _longer, "intel", name="shared")
    apart = [number(row, "duration_pct") for row in rows(SELECTION, vendor="intel", name="shared")]
    return found(first + second + third, lambda: f"même worker : débit +{_span(same)} % sur {len(same)} séries, durée "
                 f"{_span(resident + impact)} % sur {len(resident + impact)} sessions ; trois modèles résidents : "
                 f"{sum(value > 0.0 for value in apart)} séries sur {len(apart)} plus lentes",
                 ARCHITECTURE, ONE_WORKER, IMPACT, SELECTION)


@check("levers.sharing_on_adreno")
def sharing_on_adreno():
    apart, first = _read(SHARING, "decode_tps_vs_control_pct", "partage", _slower, "oneplus", device="oneplus")
    together, second = _read(ARCHITECTURE, "decode_tps_vs_other_pct", "architecture", _slower, "oneplus", device="oneplus")
    return found(first + second, lambda: f"workers distincts +{_span(apart)} % ; même worker {_span(together)} % sur "
                 f"{len(together)} prompts : une session pour chaque plan", SHARING, ARCHITECTURE)


@check("levers.calibration_matches_sharing")
def calibration_matches_sharing():
    table = rows(PAIRS, reference="shared")
    readings = [reading(number(row, "saved_ms") < 0.0 and row["wins"] == "0", device="intel", session=row["session"])
                for row in table]
    return found(readings, lambda: "calibrage plus lent que le partage permanent de "
                 f"{_span([-number(row, 'saved_ms') for row in table])} ms par requête, 0 tour gagné sur 8 dans "
                 f"{sum(entry.against for entry in readings)} sessions sur {len(table)}", PAIRS)


@check("levers.fixed_threshold_on_xe")
def fixed_threshold_on_xe():
    resident, readings = _read(ONE_WORKER, "duration_pct", "un worker", _longer, "intel", name="adaptive")
    apart = [number(row, "duration_pct") for row in rows(SELECTION, vendor="intel", input="384", name="adaptive")]
    shared = [number(row, "duration_pct") for row in rows(ONE_WORKER, name="shared")]
    return found(readings, lambda: f"durée {_span(resident)} % dans un worker ({len(resident)} sessions), {_span(apart)} % "
                 f"avec trois modèles résidents ; le partage permanent fait {_span(shared)} %", ONE_WORKER, SELECTION)


@check("levers.fusion_speeds_decode")
def fusion_speeds_decode():
    rate = defaultdict(dict)
    for row in rows(DECODE, campaign="rotation"):
        rate[(row["device"], row["series"], row["run"])][row["variant"]] = number(row, "decode_tps")
    series = defaultdict(list)
    for (device, session, _), variants in rate.items():
        if "fusion" in variants and "control" in variants:
            series[(device, session)].append(gain(variants["fusion"], variants["control"]))
    medians = {key: median(values) for key, values in sorted(series.items())}
    readings = [reading(_slower(value), device=device, session=session) for (device, session), value in medians.items()]

    def text():
        parts = [f"{device} {_span([value for key, value in medians.items() if key[0] == device])} %"
                 for device in sorted({key[0] for key in medians})]
        return (f"fusion seule face au témoin, par session : {' ; '.join(parts)} ; "
                f"{sum(entry.against for entry in readings)} sessions sur {len(medians)} sans gain")
    return found(readings, text, DECODE)
