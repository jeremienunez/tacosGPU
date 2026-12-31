"""Ternary Bonsai 2 on the phone and the desktop. BitGPU computes every token here."""
import re
from collections import defaultdict

from evidence import found, reading
from records import french, gain, median, number, page, quoted, rows

from . import check

PHONE = "research/hybrid/oneplus.csv"
DESKTOP = "research/scaling/timings.csv"
SCALING = "research/scaling/README.md"
IMPORTER, STOCK = "TacosGPU-load+BitGPU", "BitGPU"
COUNTS = re.compile(r"the outputs differed on (\d+), (\d+) and (\d+) requests for 4B, 9B and 27B respectively")


def _sessions(phases=("timed",)):
    """Rows of each phone session, kept apart: (model size, battery at start, session) -> rows."""
    sessions = defaultdict(list)
    for row in rows(PHONE):
        if row["phase"] in phases:
            sessions[(row["size"], int(row["charge_pct"]), row["session"])].append(row)
    return dict(sorted(sessions.items()))


@check("hybrid.first_token_is_most_of_a_request")
def first_token_is_most_of_a_request():
    shares = {key: median([number(row, "ttft_ms") / number(row, "elapsed_ms") for row in table])
              for key, table in _sessions().items()}
    readings = [reading(share <= 0.5, device="oneplus", session=session, size=size)
                for (size, _, session), share in shares.items()]
    return found(readings, lambda: "part du premier token dans la requête : " + ", ".join(
        f"{size}B à {charge} % de batterie {french(100 * share, 1)} %" for (size, charge, _), share in shares.items()), PHONE)


@check("hybrid.low_battery_rate_is_typical")
def low_battery_rate_is_typical():
    """Each session at the lowest battery against the longest session of the same model at the highest."""
    rates = {key: [number(row, "decode_tps") for row in table] for key, table in _sessions(("timed", "pilot")).items()}
    readings, parts = [], []
    for size in sorted({key[0] for key in rates}):
        charges = [charge for model, charge, _ in rates if model == size]
        low, high = min(charges), max(charges)
        if low == high:
            continue
        weak = {key: median(values) for key, values in rates.items() if key[:2] == (size, low)}
        charged = median(max((values for key, values in rates.items() if key[:2] == (size, high)), key=len))
        readings += [reading(abs(gain(charged, rate)) > 5.0, device="oneplus", session=key[2], size=size)
                     for key, rate in weak.items()]
        longest = weak[max(weak, key=lambda key: len(rates[key]))]
        parts.append(f"{size}B {french(longest)} tok/s à {low} % de batterie, {french(charged)} à {high} % "
                     f"({gain(charged, longest):+.1f} %)".replace(".", ","))
    return found(readings, lambda: " ; ".join(parts), PHONE)


@check("hybrid.importer_leaves_the_rate")
def importer_leaves_the_rate():
    quoted(SCALING, "The two loaders ran in separate sessions.")     # so the comparison is not paired
    rate = defaultdict(lambda: defaultdict(list))
    for row in rows(DESKTOP, phase="timed"):
        rate[row["size"]][row["backend"]].append(number(row, "decode_tps"))
    changes = {size: gain(median(engines[IMPORTER]), median(engines[STOCK]))
               for size, engines in sorted(rate.items(), key=lambda item: int(item[0]))
               if engines.get(IMPORTER) and engines.get(STOCK)}
    readings = [reading(abs(change) > 5.0, device="desk", session="scaling", size=size) for size, change in changes.items()]
    return found(readings, lambda: ", ".join(f"{size}B {change:+.1f} %".replace(".", ",") for size, change in changes.items())
                 + " ; sessions distinctes, non appariées", DESKTOP, SCALING)


@check("hybrid.webgpu_equals_cuda")
def webgpu_equals_cuda():
    line = COUNTS.search(" ".join(page(SCALING).split()))
    counts = line.groups() if line else ()
    readings = [reading(int(count) != 0, device="desk", session="scaling", size=size)
                for size, count in zip(("4", "9", "27"), counts)]
    return found(readings, lambda: "sorties WebGPU différentes de CUDA sur {}, {} et {} des 56 requêtes "
                 "(4B, 9B, 27B)".format(*counts), SCALING)
