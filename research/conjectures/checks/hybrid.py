"""Ternary Bonsai 2 on the phone and the desktop. BitGPU computes every token here."""
from collections import defaultdict

from records import french, gain, median, quoted, rows, seen, verdict

from . import check

PHONE = "research/hybrid/oneplus.csv"
DESKTOP = "research/scaling/timings.csv"
SCALING = "research/scaling/README.md"
IMPORTER, STOCK = "TacosGPU-load+BitGPU", "BitGPU"


def _sessions(phases=("timed",)):
    """Rows of each phone session, kept apart: (model size, battery at start) -> rows."""
    sessions = defaultdict(list)
    for row in rows(PHONE):
        if row["phase"] in phases:
            sessions[(row["size"], int(row["charge_pct"]), row["session"])].append(row)
    return dict(sorted(sessions.items()))


@check("hybrid.first_token_is_most_of_a_request")
def first_token_is_most_of_a_request():
    shares = {key: median([float(row["ttft_ms"]) / float(row["elapsed_ms"]) for row in table])
              for key, table in _sessions().items()}
    under = [key for key, share in shares.items() if share <= 0.5]
    parts = [f"{size}B à {charge} % de batterie {french(100 * share, 1)} %"
             for (size, charge, _), share in shares.items()]
    return seen(len(under), "part du premier token dans la requête : " + ", ".join(parts), PHONE,
                units=len(shares))


@check("hybrid.low_battery_rate_is_typical")
def low_battery_rate_is_typical():
    rate = {(size, charge): median([float(row["decode_tps"]) for row in table])
            for (size, charge, _), table in _sessions(("timed", "pilot")).items()}
    moved, parts = 0, []
    for size in sorted({key[0] for key in rate}):
        charges = sorted(charge for model, charge in rate if model == size)
        if len(charges) > 1:
            change = gain(rate[(size, charges[-1])], rate[(size, charges[0])])
            moved += abs(change) > 5.0
            parts.append(f"{size}B {french(rate[(size, charges[0])])} tok/s à {charges[0]} % de batterie, "
                         f"{french(rate[(size, charges[-1])])} à {charges[-1]} % ({change:+.1f} %)".replace(".", ","))
    return seen(moved, " ; ".join(parts), PHONE)


@check("hybrid.importer_leaves_the_rate")
def importer_leaves_the_rate():
    rate = defaultdict(dict)
    for row in rows(DESKTOP, phase="timed"):
        rate[row["size"]].setdefault(row["backend"], []).append(float(row["decode_tps"]))
    changes = {size: gain(median(engines[IMPORTER]), median(engines[STOCK]))
               for size, engines in sorted(rate.items(), key=lambda item: int(item[0]))}
    moved = [size for size, change in changes.items() if abs(change) > 5.0]
    quoted(SCALING, "The two loaders ran in separate sessions.")
    observed = ", ".join(f"{size}B {change:+.1f} %".replace(".", ",") for size, change in changes.items())
    # Sessions were not paired: the record itself refuses to charge the loader.
    return verdict("contested" if moved else "standing", observed + " ; sessions distinctes, non appariées",
                   len(changes), DESKTOP, SCALING)


@check("hybrid.webgpu_equals_cuda")
def webgpu_equals_cuda():
    quoted(SCALING, "the outputs differed on 4, 3 and 2 requests for 4B, 9B and 27B respectively")
    return seen(3, "sorties WebGPU différentes de CUDA sur 4, 3 et 2 des 56 requêtes (4B, 9B, 27B)", SCALING)
