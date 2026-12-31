"""WebGPU decoding of the 1.7B against BitGPU, on the paired sessions of the record."""
from collections import defaultdict

from evidence import found, reading
from records import french, median, number, rows, span

from . import check
from .paired import (ARCHITECTURE, CALIBRATION, PHONE, RTX, RTX_FOUR, SOURCES, four_on_rtx, gaps,
                     sixteen_on_adreno)

BAR = 20.0                      # NFR-06 of docs/PO.md, in percent
LATE = 5.0                      # a first token this much later counts; set here, after the data
WEIGHTS, POSITION = 241_861_536, 229_376   # bytes read per token: weights, one KV position
TOLERANCE = 0.03                # set here, after the data


def _against(gap, against):
    return reading(against, device=gap.device, campaign=gap.campaign, session=f"{gap.campaign} {gap.session}", input=gap.input)


def _by_gpu(series):
    grouped = defaultdict(list)
    for gap in series:
        grouped[gap.device].append(gap.gain)
    return dict(sorted(grouped.items()))


@check("browser.faster_in_every_session")
def faster_in_every_session():
    series = gaps()
    readings = [_against(gap, not gap.gain > 0.0) for gap in series]

    def text():
        low = min(series, key=lambda gap: (gap.gain, gap))
        return (f"{len(series)} séries appariées en {len({(gap.device, gap.campaign, gap.session) for gap in series})} "
                f"sessions, minimum {low.gain:+.2f} % ".replace(".", ",")
                + f"({low.device}, {low.campaign}, session {low.session}, {low.input})")
    return found(readings, text, *SOURCES)


@check("browser.bar_in_every_session")
def bar_in_every_session():
    series = gaps()
    grouped = _by_gpu(series)
    return found([_against(gap, not gap.gain >= BAR) for gap in series], lambda: " ; ".join(
        f"{gpu} {sum(value < BAR for value in values)} sur {len(values)} sous +20 %, minimum {min(values):+.2f} %"
        for gpu, values in grouped.items()).replace(".", ","), *SOURCES)


def _bar_in_median(gpu):
    """The median of the paired series of one GPU against the bar, campaign by campaign."""
    series = [gap for gap in gaps(include_incomplete=True) if gap.device == gpu]
    incomplete = {gap.campaign for gap in series if gap.gain is None}
    campaigns = defaultdict(list)
    for gap in series:
        if gap.campaign not in incomplete:
            campaigns[gap.campaign].append(gap.gain)
    medians = {name: median(values) for name, values in sorted(campaigns.items())}
    # Keep the covered cells for diagnostics. A partial campaign supplies no median
    # and casts no vote. A contradiction in another complete campaign still counts.
    readings = [_against(gap, gap.campaign in medians and medians[gap.campaign] < BAR)
                for gap in series if gap.gain is not None]
    rates = [value for values in campaigns.values() for value in values]
    return found(readings, lambda: f"médiane de toutes les séries +{french(median(rates), 1)} % ; "
                 "par campagne : " + ", ".join(f"{name} +{french(value, 1)} %" for name, value in medians.items()), *SOURCES)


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
    adreno, rtx = sixteen_on_adreno(), four_on_rtx()
    readings = [_against(gap, not gap.gain > 0.0) for gap in adreno] + [_against(gap, not gap.gain >= BAR) for gap in rtx]
    return found(readings, lambda: f"seize voies sur Adreno : {span([gap.gain for gap in adreno])} % face à BitGPU ; quatre "
                 f"voies sur RTX : +{span([gap.gain for gap in rtx])} %, {sum(gap.gain < BAR for gap in rtx)} séries sur "
                 f"{len(rtx)} sous +20 %", PHONE, RTX_FOUR)


@check("browser.first_token_never_later")
def first_token_never_later():
    delays = [("nvidia", f"seize voies {row['session']}", row["scenario"], number(row, "ttft_ms_fixed_vs_BitGPU_pct"))
              for row in rows(RTX)]
    delays += [(row["device"], f"architecture {row['session']}", row["scenario"], number(row, "ttft_ms_vs_BitGPU_pct"))
               for row in rows(ARCHITECTURE)]
    readings = [reading(value > LATE, device=device, session=session, scenario=scenario)
                for device, session, scenario, value in delays]

    def text():
        late = defaultdict(list)
        for device, _, scenario, value in delays:
            if value > LATE:
                late[(device, scenario)].append(value)
        if not late:
            return "aucun premier token plus de 5 % plus tardif"
        (gpu, prompt), values = max(late.items(), key=lambda item: (len(item[1]), item[0]))
        return (f"{gpu}, prompt {prompt} : premier token plus tardif de {span(values)} % dans {len(values)} sessions ; "
                f"{len(late)} couples GPU-prompt touchés")
    return found(readings, text, RTX, ARCHITECTURE)


def _follows_bytes(device, short=128, long=384, produced=128):
    """Rate at `long` over rate at `short`, against what reading memory alone would give."""
    read = lambda size: WEIGHTS + POSITION * (size + (produced + 1) / 2)   # noqa: E731
    expected, ratios = read(short) / read(long), {}
    table = rows(CALIBRATION, version="final", device=device)
    for session in sorted({row["session"] for row in table}):
        rate = {row["input_tokens"]: number(row, "decode_tps_tacos") for row in table if row["session"] == session}
        if str(short) in rate and str(long) in rate:
            ratios[session] = rate[str(long)] / rate[str(short)]
    readings = [reading(abs(ratio - expected) > TOLERANCE, device=device, session=session) for session, ratio in ratios.items()]
    return found(readings, lambda: f"débit à {long} sur débit à {short} : attendu {french(expected, 3)}, mesuré "
                 + ", ".join(french(ratio, 3) for ratio in ratios.values()), CALIBRATION)


@check("browser.bytes_set_the_rate_on_xe")
def bytes_set_the_rate_on_xe():
    return _follows_bytes("intel")


@check("browser.bytes_set_the_rate_on_adreno")
def bytes_set_the_rate_on_adreno():
    return _follows_bytes("oneplus")


@check("browser.bytes_set_the_rate_on_rtx")
def bytes_set_the_rate_on_rtx():
    return _follows_bytes("nvidia")
