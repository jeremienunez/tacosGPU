"""Does the engine give the tokens of its references?"""
import re

from evidence import found, reading
from records import document, number, quoted, rows

from . import check

BASELINE = "research/baseline/oneplus.csv"
RTX = "research/prefill/profile/rtx-sessions.csv"
RTX_PAGE = "research/prefill/RTX.fr.md"
ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
RTX_FOUR = "research/prefill/profile/architecture-rtx4.csv"
FLOORS = "research/magnitude/floors.csv"
PROBES = ("research/edge/data/probe512.json", "research/edge/data/refine.json",
          "research/edge/data/holdout.json")
ROUNDS = 6      # timed outputs of a series; RTX counts the exact ones and its page gives the total


@check("exactness.four_paths_one_answer")
def four_paths_one_answer():
    table = []
    for row in rows(BASELINE):
        digest = row["output_sha256"]
        if not digest or not digest.strip():
            continue  # The missing path and run will be named by the coverage check.
        if not re.fullmatch(r"[a-fA-F0-9]{64}", digest):
            raise ValueError(f"{BASELINE}: malformed output_sha256 for {row['path']} run {row['run']}")
        table.append(dict(row, output_sha256=digest.lower()))
    native = [row["output_sha256"] for row in table if row["path"] == "native"]
    answer = (native or [row["output_sha256"] for row in table] or [None])[0]
    readings = [reading(row["output_sha256"] != answer or row["stop"] != "limit" or row["output_tokens"] != "128",
                        device="oneplus", session=row["path"], input_tokens=row["input_tokens"], run=row["run"])
                for row in table]
    return found(readings, lambda: f"{len(table)} sorties sur {len({row['path'] for row in table})} séries, "
                 f"{len({row['output_sha256'] for row in table})} empreinte", BASELINE)


def _native_outputs(column):
    """Each series of the RTX against the native tokens, never against the other engine."""
    quoted(RTX_PAGE, "la médiane des six tours")
    return [(row, int(row[column]), reading(int(row[column]) != ROUNDS, device="nvidia", session=row["session"],
                                            scenario=row["scenario"])) for row in rows(RTX)]


@check("exactness.sum_order_is_free")
def sum_order_is_free():
    series = _native_outputs("original_exact")
    broken = [(row, exact) for row, exact, entry in series if entry.against]
    return found([entry for _, _, entry in series],
                 lambda: f"{sum(ROUNDS - exact for _, exact in broken)} sorties sur seize voies libres quittent les "
                 f"identifiants natifs ({', '.join(sorted({row['scenario'] for row, _ in broken}))}), "
                 f"{len({row['session'] for row, _ in broken})} sessions", RTX, RTX_PAGE)


@check("exactness.ordered_lanes_native")
def ordered_lanes_native():
    series = _native_outputs("fixed_exact")
    return found([entry for _, _, entry in series],
                 lambda: f"{sum(exact for _, exact, _ in series)} sorties chronométrées sur {ROUNDS * len(series)} égales "
                 f"aux identifiants natifs, {len(series)} séries, {len({row['scenario'] for row, _, _ in series})} prompts",
                 RTX, RTX_PAGE)


@check("exactness.four_lanes_native")
def four_lanes_native():
    readings = [reading(row["policy_exact"] != "True", device=row["device"], session=row["session"],
                        scenario=row["scenario"]) for row in rows(RTX_FOUR)]
    return found(readings, lambda: f"{sum(not entry.against for entry in readings)} séries sur {len(readings)} "
                 "égales aux identifiants natifs", RTX_FOUR)


@check("exactness.sharing_keeps_tokens")
def sharing_keeps_tokens():
    readings = [reading(row["bit_exact"] != "True", device=row["device"], session=row["session"],
                        scenario=row["scenario"]) for row in rows(ARCHITECTURE)]
    return found(readings, lambda: f"{sum(not entry.against for entry in readings)} séries sur {len(readings)} avec "
                 "les mêmes identifiants avec et sans partage, "
                 f"{len({entry.labels['device'] for entry in readings})} GPU", ARCHITECTURE)


@check("exactness.kernels_same_top")
def kernels_same_top():
    readings, worst = [], []
    for path in PROBES:
        probe = document(path)
        replay, text = probe["rust_replay"], " + ".join(sorted(probe["corpora"].values()))
        expected = probe["last_top_ids"][:1]     # the token of the reference at the end of the replayed text
        worst += replay.get("worst_rel_l2", [])
        # Four kernels wrong together would agree: each is held to the token of the reference.
        readings += [reading([top] != expected, device="replay", session=text[:12], probe=path.split("/")[-1], kernel=kernel)
                     for kernel, top in zip(replay.get("modes", []), replay.get("top", []))]
    return found(readings, lambda: f"{len({entry.labels['session'] for entry in readings})} positions de sortie, même "
                 f"token pour les quatre noyaux, écart relatif au plus {max(worst):.2e}".replace(".", ","), *PROBES)


def same_bits(path, session):
    """The rows of the four-row kernel in a table of floors: any gap to the scalar path is one too many."""
    return [reading(number(row, "rel_rms_vs_scalar") != 0.0, device="desk", session=session, threads=row["threads"],
                    regime=row["regime"]) for row in rows(path, method="panel4")]


@check("exactness.panels_same_bits")
def panels_same_bits():
    readings = same_bits(FLOORS, "magnitude")
    return found(readings, lambda: f"{sum(not entry.against for entry in readings)} séries sur {len(readings)} sans "
                 "écart au chemin scalaire", FLOORS)
