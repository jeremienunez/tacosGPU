"""What every comparison of the record takes for granted about its own measures."""
from evidence import found, reading
from records import french, gain, median, number, rows

from . import check

PHONE = "research/prefill/oneplus.csv"
SHARING = "research/prefill/profile/sharing-sessions.csv"
CALIBRATION = "research/prefill/profile/calibration.csv"
DECODE = "research/prefill/decode.csv"
ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
ONE_WORKER = "research/prefill/profile/one-worker.csv"
SELECTION = "research/prefill/profile/selection.csv"


def witness_rates():
    """Median decode rate of BitGPU on the phone at 128 input tokens, by (campaign, series)."""
    rates = {}

    def keep(campaign, series, table, column="decode_tps"):
        if table:
            rates[(campaign, series)] = median([number(row, column) for row in table])
    for number_of in ("1", "3"):
        keep("préremplissage", f"campagne {number_of}",
             rows(PHONE, campaign=number_of, input_tokens="128", engine="BitGPU", phase="measured"))
    keep("partage KV", "", rows(SHARING, device="oneplus", input_tokens="128"), "decode_tps_BitGPU")
    for version in ("pilot", "final"):
        keep("calibrage", version, rows(CALIBRATION, device="oneplus", input_tokens="128", version=version),
             "decode_tps_bitgpu")
    for variant in ("control", "fusion", "shared", "combined"):
        keep("variantes", variant, rows(DECODE, campaign="paired", device="oneplus", input="128", variant=variant,
                                        engine="BitGPU"))
    return rates


def _campaign(campaign, series):
    """The two prefill campaigns ran apart; the series of the others belong to one campaign each."""
    return f"{campaign} {series}" if campaign == "préremplissage" else campaign


@check("method.witness_keeps_its_rate")
def witness_keeps_its_rate():
    rates = witness_rates()
    lowest = min(rates.values(), default=None)
    readings = [reading(gain(rate, lowest) > 5.0, device="oneplus", session=_campaign(*key), series=key[1])
                for key, rate in rates.items()]

    def text():
        low, high = min(rates, key=rates.get), max(rates, key=rates.get)
        return (f"BitGPU sur Adreno 840 à 128 tokens d'entrée : de {french(rates[low])} tok/s ({', '.join(low)}) à "
                f"{french(rates[high])} ({', '.join(high)}), soit {french(gain(rates[high], rates[low]), 1)} % d'écart sur "
                f"{len(rates)} séries de {len({entry.labels['session'] for entry in readings})} campagnes")
    return found(readings, text, PHONE, SHARING, CALIBRATION, DECODE)


def _flipped(first, second):
    """Whether one plan gives a sign everywhere and the other holds the contrary sign."""
    return (min(first) > 0.0 > min(second)) or (max(first) < 0.0 < max(second))


@check("method.small_gaps_keep_their_sign")
def small_gaps_keep_their_sign():
    apart = [number(row, "decode_tps_vs_control_pct") for row in rows(SHARING, device="oneplus")]
    together = [number(row, "decode_tps_vs_other_pct") for row in rows(ARCHITECTURE, device="oneplus")]
    readings, parts = [], []
    if apart and together:
        readings.append(reading(_flipped(apart, together), device="oneplus", session="plans", setting="partage"))
        parts.append(f"partage sur Adreno : +{french(min(apart))} à +{french(max(apart))} % avec des workers "
                     f"distincts, {french(min(together))} à {french(max(together))} % dans un worker")
    for name, label in (("shared", "partage"), ("adaptive", "seuil fixe")):
        resident = [number(row, "duration_pct") for row in rows(ONE_WORKER, name=name)]
        models = [number(row, "duration_pct") for row in rows(SELECTION, vendor="intel", input="384", name=name)]
        if resident and models:
            readings.append(reading(_flipped(resident, models), device="intel", session="plans", setting=label))
            parts.append(f"{label} sur Xe-LPG : durée {french(max(resident))} % au pire dans un worker, "
                         f"{max(models):+.2f} % dans une session à trois modèles résidents".replace(".", ","))
    return found(readings, lambda: " ; ".join(parts), SHARING, ARCHITECTURE, ONE_WORKER, SELECTION)
