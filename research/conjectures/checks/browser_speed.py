"""WebGPU decoding of the 1.7B against BitGPU, session by session."""
from collections import defaultdict

from records import french, gain, median, rows, seen, span, verdict

from . import check

ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
RTX = "research/prefill/profile/rtx-sessions.csv"
RTX_FOUR = "research/prefill/profile/architecture-rtx4.csv"
SHARING = "research/prefill/profile/sharing-sessions.csv"
CALIBRATION = "research/prefill/profile/calibration.csv"
DECODE = "research/prefill/decode.csv"
PHONE = "research/prefill/oneplus.csv"
SOURCES = (ARCHITECTURE, RTX, SHARING, CALIBRATION, DECODE, PHONE)
GPU = {"rtx": "nvidia"}
BAR = 20.0                      # NFR-06 of docs/PO.md, in percent
LATE = 5.0                      # a first token this much later counts; set here, after the data
WEIGHTS, POSITION = 241_861_536, 229_376   # bytes read per token: weights, one KV position
TOLERANCE = 0.03                # set here, after the data
SIXTEEN_ON_ADRENO, FOUR_ON_RTX, PILOT = "seize voies sur Adreno", "quatre voies sur RTX", "calibrage pilote"
SET_ASIDE = (SIXTEEN_ON_ADRENO, FOUR_ON_RTX, PILOT)


def _paired(table, keys, run):
    """Median over paired runs of our rate against BitGPU's, one value per group."""
    groups = defaultdict(lambda: defaultdict(dict))
    for row in table:
        groups[tuple(row[key] for key in keys)][row["engine"]][row[run]] = float(row["decode_tps"])
    result = {}
    for group, engines in groups.items():
        if "TacosGPU" in engines and "BitGPU" in engines:
            shared = sorted(set(engines["TacosGPU"]) & set(engines["BitGPU"]))
            result[group] = median([gain(engines["TacosGPU"][key], engines["BitGPU"][key]) for key in shared])
    return result


def gaps(every=False):
    """Paired sessions as (gpu, campaign, detail, gain in percent).

    Only the sessions run with a profile kept for their GPU, unless `every`: then also
    the profiles the record set aside, named in SET_ASIDE.
    """
    found = []
    for row in rows(ARCHITECTURE):
        if row["policy_exact"] == "True":      # a rate with other tokens compares nothing
            found.append((row["device"], "architecture", f"s{row['session']} {row['scenario']}",
                          float(row["decode_tps_vs_BitGPU_pct"])))
    for row in rows(RTX):
        found.append(("nvidia", "seize voies ordonnées", f"s{row['session']} {row['scenario']}",
                      float(row["decode_tps_fixed_vs_BitGPU_pct"])))
    for row in rows(RTX_FOUR):
        found.append(("nvidia", FOUR_ON_RTX, f"s{row['session']} {row['scenario']}",
                      float(row["decode_tps_vs_BitGPU_pct"])))
    for row in rows(SHARING):
        found.append((GPU.get(row["device"], row["device"]), "partage", f"s{row['session']} {row['input_tokens']}",
                      float(row["decode_tps_vs_BitGPU_pct"])))
    for row in rows(CALIBRATION):
        campaign = "calibrage" if row["version"] == "final" else PILOT
        found.append((row["device"], campaign, f"s{row['session']} {row['input_tokens']}",
                      float(row["decode_tps_delta_pct"])))
    variants = _paired(rows(DECODE, campaign="paired"), ("device", "input", "variant", "series"), "run")
    for (device, size, variant, series), value in sorted(variants.items()):
        found.append((device, "variantes", f"{variant} s{series} {size}", value))
    phone = _paired(rows(PHONE, phase="measured"), ("campaign", "input_tokens"), "round")
    for (campaign, size), value in sorted(phone.items()):
        found.append(("oneplus", SIXTEEN_ON_ADRENO if campaign == "1" else "quatre voies",
                      f"campagne {campaign} {size}", value))
    return [gap for gap in found if every or gap[1] not in SET_ASIDE]


def _by_gpu(found):
    grouped = defaultdict(list)
    for gpu, _, _, value in found:
        grouped[gpu].append(value)
    return dict(sorted(grouped.items()))


@check("browser.faster_in_every_session")
def faster_in_every_session():
    found = gaps()
    slower = [gap for gap in found if gap[3] <= 0.0]
    gpu, campaign, detail, lowest = min(found, key=lambda gap: (gap[3], gap))
    return seen(len(slower), f"{len(found)} sessions appariées, minimum {lowest:+.2f} % ".replace(".", ",")
                + f"({gpu}, {campaign}, {detail})", *SOURCES, units=len(found))


@check("browser.bar_in_every_session")
def bar_in_every_session():
    grouped = _by_gpu(gaps())
    under = {gpu: sum(value < BAR for value in values) for gpu, values in grouped.items()}
    parts = [f"{gpu} {under[gpu]} sur {len(grouped[gpu])} sous +20 %, minimum {min(grouped[gpu]):+.2f} %"
             for gpu in grouped]
    return seen(max(under.values()), " ; ".join(parts).replace(".", ","), *SOURCES,
                units=sum(map(len, grouped.values())))


def _bar_in_median(gpu):
    """The median of the paired sessions of one GPU against the bar, campaign by campaign."""
    campaigns = defaultdict(list)
    for device, campaign, _, value in gaps():
        if device == gpu:
            campaigns[campaign].append(value)
    medians = {name: median(values) for name, values in sorted(campaigns.items())}
    under = [name for name, value in medians.items() if value < BAR]
    whole = median([value for values in campaigns.values() for value in values])
    parts = [f"{name} +{french(value, 1)} %" for name, value in medians.items()]
    return seen(len(under), f"médiane de toutes les sessions +{french(whole, 1)} % ; par campagne : "
                + ", ".join(parts), *SOURCES, units=sum(map(len, campaigns.values())))


@check("browser.bar_in_median_on_adreno")
def bar_in_median_on_adreno():
    return _bar_in_median("oneplus")


@check("browser.bar_in_median_on_xe")
def bar_in_median_on_xe():
    return _bar_in_median("intel")


@check("browser.bar_in_median_on_rtx")
def bar_in_median_on_rtx():
    return _bar_in_median("nvidia")


@check("browser.one_profile_for_every_gpu")
def one_profile_for_every_gpu():
    found = gaps(every=True)
    adreno = [gap[3] for gap in found if gap[1] == SIXTEEN_ON_ADRENO]
    rtx = [gap[3] for gap in found if gap[1] == FOUR_ON_RTX]
    under = sum(value < BAR for value in rtx)
    return seen(sum(value < 0.0 for value in adreno) + under,
                f"seize voies sur Adreno : {span(adreno)} % face à BitGPU ; quatre voies sur RTX : "
                f"+{span(rtx)} %, {under} séries sur {len(rtx)} sous +20 %", PHONE, RTX_FOUR,
                units=len(adreno) + len(rtx))


@check("browser.first_token_never_later")
def first_token_never_later():
    late = defaultdict(list)
    for row in rows(RTX):
        late[("nvidia", row["scenario"])].append(float(row["ttft_ms_fixed_vs_BitGPU_pct"]))
    for row in rows(ARCHITECTURE):
        late[(row["device"], row["scenario"])].append(float(row["ttft_ms_vs_BitGPU_pct"]))
    late = {key: [value for value in values if value > LATE] for key, values in late.items()}
    late = {key: values for key, values in late.items() if values}
    if not late:
        return verdict("standing", "aucun premier token plus de 5 % plus tardif", 0, RTX, ARCHITECTURE)
    (gpu, prompt), values = max(late.items(), key=lambda item: (len(item[1]), item[0]))
    return seen(len(values), f"{gpu}, prompt {prompt} : premier token plus tardif de {span(values)} % dans "
                f"{len(values)} sessions ; {len(late)} couples GPU-prompt touchés", RTX, ARCHITECTURE)


def _follows_bytes(device, short=128, long=384, produced=128):
    """Rate at `long` over rate at `short`, against what reading memory alone would give."""
    read = lambda size: WEIGHTS + POSITION * (size + (produced + 1) / 2)   # noqa: E731
    expected, ratios = read(short) / read(long), []
    table = rows(CALIBRATION, version="final", device=device)
    for session in sorted({row["session"] for row in table}):
        rate = {row["input_tokens"]: float(row["decode_tps_tacos"]) for row in table if row["session"] == session}
        ratios.append(rate[str(long)] / rate[str(short)])
    away = [ratio for ratio in ratios if abs(ratio - expected) > TOLERANCE]
    observed = (f"débit à {long} sur débit à {short} : attendu {french(expected, 3)}, mesuré "
                + ", ".join(french(ratio, 3) for ratio in ratios))
    return seen(len(away), observed, CALIBRATION, units=len(ratios))


@check("browser.bytes_set_the_rate_on_xe")
def bytes_set_the_rate_on_xe():
    return _follows_bytes("intel")


@check("browser.bytes_set_the_rate_on_adreno")
def bytes_set_the_rate_on_adreno():
    return _follows_bytes("oneplus")


@check("browser.bytes_set_the_rate_on_rtx")
def bytes_set_the_rate_on_rtx():
    return _follows_bytes("nvidia")
