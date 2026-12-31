"""What every comparison of the record takes for granted about its own measures."""
from records import french, gain, median, rows, seen

from . import check

PHONE = "research/prefill/oneplus.csv"
SHARING = "research/prefill/profile/sharing-sessions.csv"
CALIBRATION = "research/prefill/profile/calibration.csv"
DECODE = "research/prefill/decode.csv"
ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
ONE_WORKER = "research/prefill/profile/one-worker.csv"
SELECTION = "research/prefill/profile/selection.csv"


def witness_rates():
    """Median decode rate of BitGPU on the phone at 128 input tokens, campaign by campaign."""
    rates = {}
    for campaign in ("1", "3"):
        table = rows(PHONE, campaign=campaign, input_tokens="128", engine="BitGPU", phase="measured")
        rates[f"préremplissage, campagne {campaign}"] = median([float(row["decode_tps"]) for row in table])
    for row in rows(SHARING, device="oneplus", input_tokens="128"):
        rates["partage KV"] = float(row["decode_tps_BitGPU"])
    for row in rows(CALIBRATION, device="oneplus", input_tokens="128"):
        rates[f"calibrage, {row['version']}"] = float(row["decode_tps_bitgpu"])
    for variant in ("control", "fusion", "shared", "combined"):
        table = rows(DECODE, campaign="paired", device="oneplus", input="128", variant=variant, engine="BitGPU")
        rates[f"variantes, {variant}"] = median([float(row["decode_tps"]) for row in table])
    return rates


@check("method.witness_keeps_its_rate")
def witness_keeps_its_rate():
    rates = witness_rates()
    low, high = min(rates, key=rates.get), max(rates, key=rates.get)
    spread = gain(rates[high], rates[low])
    away = sum(gain(rate, rates[low]) > 5.0 for rate in rates.values())
    return seen(away, f"BitGPU sur Adreno 840 à 128 tokens d'entrée : de {french(rates[low])} tok/s ({low}) à "
                f"{french(rates[high])} ({high}), soit {french(spread, 1)} % d'écart sur {len(rates)} campagnes",
                PHONE, SHARING, CALIBRATION, DECODE, units=len(rates))


@check("method.small_gaps_keep_their_sign")
def small_gaps_keep_their_sign():
    flips, parts = 0, []
    apart = [float(row["decode_tps_vs_control_pct"]) for row in rows(SHARING, device="oneplus")]
    together = [float(row["decode_tps_vs_other_pct"]) for row in rows(ARCHITECTURE, device="oneplus")]
    if min(apart) > 0.0 > max(together):
        flips += 1
        parts.append(f"partage sur Adreno : +{french(min(apart))} à +{french(max(apart))} % avec des workers "
                     f"distincts, {french(min(together))} à {french(max(together))} % dans un worker")
    for name, label in (("shared", "partage"), ("adaptive", "seuil fixe")):
        resident = [float(row["duration_pct"]) for row in rows(ONE_WORKER, name=name)]
        models = [float(row["duration_pct"]) for row in rows(SELECTION, vendor="intel", input="384", name=name)]
        contrary = [value for value in models if value > 0.0]
        if max(resident) < 0.0 and contrary:
            flips += 1
            parts.append(f"{label} sur Xe-LPG : durée {french(max(resident))} % au pire dans un worker, "
                         f"+{french(max(contrary))} % dans une session à trois modèles résidents")
    return seen(flips, " ; ".join(parts) or "aucun signe inversé", SHARING, ARCHITECTURE, ONE_WORKER, SELECTION)
