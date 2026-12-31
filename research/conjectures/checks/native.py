"""Processor kernels for one-bit projections: the edge study and the floors of the desk computer."""
from collections import defaultdict

from records import french, rows, seen

from . import check

SUMMARY = "research/edge/data/summary.csv"
POLICIES = "research/edge/data/policies.csv"
FLOORS = "research/magnitude/floors.csv"
BLOCK_TABLE = "lut8_k128"
HEAD_ROWS = "151669"


def _series(**where):
    """Median time in microseconds of each method, per (file of rounds, platform)."""
    times = defaultdict(dict)
    for row in rows(SUMMARY, **where):
        times[(row["source"], row["platform"])][row["method"]] = float(row["median_us"])
    return dict(sorted(times.items()))


@check("native.block_table_beats_scalar_and_lanes")
def block_table_beats_scalar_and_lanes():
    times = _series(rows="2048", k="2048")
    behind = [key for key, method in times.items() if method[BLOCK_TABLE] >= min(method["scalar"], method["lanes"])]
    scalar = [method["scalar"] / method[BLOCK_TABLE] for method in times.values()]
    lanes = [method["lanes"] / method[BLOCK_TABLE] for method in times.values()]
    return seen(len(behind), f"{len(times)} séries sur trois plateformes : {french(min(scalar), 1)} à "
                f"{french(max(scalar), 1)} fois le scalaire, {french(min(lanes), 1)} à {french(max(lanes), 1)} "
                "fois les voies", SUMMARY, units=len(times))


@check("native.block_table_best_on_every_shape")
def block_table_best_on_every_shape():
    times = _series(rows=HEAD_ROWS)
    behind = {key: method for key, method in times.items() if method[BLOCK_TABLE] > min(method.values())}
    worst = max((method[BLOCK_TABLE] / min(method.values()) for method in behind.values()), default=1.0)
    platforms = sorted({key[1] for key in behind})
    return seen(len(behind), f"tête de sortie : devancée dans {len(behind)} séries sur {len(times)} "
                f"({', '.join(platforms)}), jusqu'à {french(worst)} fois le meilleur noyau", SUMMARY,
                units=len(times))


@check("native.one_rule_near_the_best")
def one_rule_near_the_best():
    table = rows(POLICIES, budget_KiB="16")
    over = [row for row in table if float(row["overhead_pct"]) > 5.0]
    worst = max(float(row["overhead_pct"]) for row in table)
    rules = {(row["q_o"], row["head"]) for row in table}
    return seen(len(over), f"{len(table)} séries, {len(rules)} règle, surcoût au plus {french(worst)} % "
                "du meilleur noyau par forme", POLICIES, units=len(table))


@check("native.crossover_between_16_and_1024_rows")
def crossover_between_16_and_1024_rows():
    small, large = _series(rows="16", k="2048"), _series(rows="1024", k="2048")
    against = [key for key, method in small.items() if method["lut4"] >= method[BLOCK_TABLE]]
    against += [key for key, method in large.items() if method[BLOCK_TABLE] >= method["lut4"]]
    return seen(len(against), f"à 16 lignes la table de 4 bits gagne dans {len(small)} séries, à 1 024 la table "
                f"de 8 bits dans {len(large)} ; aucune mesure entre les deux", SUMMARY,
                units=len(small) + len(large))


def _floors(method):
    return {(int(row["threads"]), row["regime"]): row for row in rows(FLOORS, method=method)}


@check("native.table_doubles_panels_on_the_desk")
def table_doubles_panels_on_the_desk():
    table, panels = _floors("lut8-panel1024"), _floors("panel4")
    ratios = {key: float(table[key]["gb_per_s"]) / float(panels[key]["gb_per_s"]) for key in sorted(table)}
    under = [key for key, ratio in ratios.items() if ratio < 2.0]
    return seen(len(under), f"{len(ratios)} séries, la table lit {french(min(ratios.values()))} à "
                f"{french(max(ratios.values()))} fois plus de poids par seconde", FLOORS, units=len(ratios))


@check("native.panels_under_a_tenth_of_the_floor")
def panels_under_a_tenth_of_the_floor():
    panels = _floors("panel4")
    over = {key: float(row["fraction_of_floor"]) for key, row in panels.items()
            if float(row["fraction_of_floor"]) >= 0.10}
    few = [float(row["fraction_of_floor"]) for key, row in panels.items() if key[0] <= 4]
    threads = sorted({key[0] for key in over})
    return seen(len(over), f"un à quatre cœurs : {french(100 * min(few), 1)} à {french(100 * max(few), 1)} % du "
                f"plancher ; à {' et '.join(map(str, threads))} threads : jusqu'à "
                f"{french(100 * max(over.values(), default=0.0), 1)} %", FLOORS, units=len(panels))
