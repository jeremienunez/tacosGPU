"""The two desk-computer trials: crossover and the second session of floors."""
import math
from collections import defaultdict

from records import REPO, french, median, rows, seen, verdict

from . import check

CROSSOVER = "research/conjectures/trials/crossover.csv"
FLOORS = "research/conjectures/trials/floors.csv"
BLOCK_TABLE = "lut8_k128"
FOUR_BIT = "lut4"


def _absent(path):
    return not (REPO / path).exists()


def _crossing(shapes):
    """First row count where the median meets 1, on a log scale of rows."""
    items = sorted(shapes.items())
    for index, (rows_count, value) in enumerate(items):
        if value == 1.0:
            return rows_count
        if index + 1 == len(items):
            break
        next_rows, next_value = items[index + 1]
        if (value < 1.0 < next_value) or (value > 1.0 > next_value):
            part = (1.0 - value) / (next_value - value)
            log_rows = math.log(rows_count) + part * (
                math.log(next_rows) - math.log(rows_count))
            return round(math.exp(log_rows))
    return None


def _crossover_medians(table):
    per_round = defaultdict(lambda: defaultdict(dict))
    for row in table:
        if row["method"] in (FOUR_BIT, BLOCK_TABLE):
            key = (row["run"], int(row["rows"]))
            per_round[key][int(row["round"])][row["method"]] = float(row["microseconds"])
    medians = defaultdict(dict)
    for (run, rows_count), rounds in per_round.items():
        ratios = [pair[BLOCK_TABLE] / pair[FOUR_BIT] for pair in rounds.values()]
        medians[run][rows_count] = median(ratios)
    return {run: dict(sorted(shapes.items())) for run, shapes in medians.items()}


@check("trial.change_within_a_factor_of_two")
def change_within_a_factor_of_two():
    if _absent(CROSSOVER):
        return verdict("untested", "essai pas encore conduit", 0)
    table = rows(CROSSOVER)
    if any(float(row["check_error"]) > 1e-4 for row in table):
        raise ValueError("discard the run: a kernel left its reference")
    medians = _crossover_medians(table)
    contradictions = 0
    parts = []
    for run in sorted(medians, key=int):
        shapes = medians[run]
        at_225, at_900 = shapes[225], shapes[900]
        if at_225 < 1.0 or at_900 > 1.0:
            contradictions += 1
        cross = _crossing(shapes)
        where = "aucun croisement" if cross is None else f"croisement vers {cross} lignes"
        parts.append(f"série {int(run)} : {french(at_225)} à 225 lignes, "
                     f"{french(at_900)} à 900, {where}")
    return seen(contradictions, " ; ".join(parts), CROSSOVER, units=len(medians))


def _floor_rows(method):
    return {(int(row["threads"]), row["regime"]): row
            for row in rows(FLOORS, method=method)}


@check("trial.table_doubles_panels_again")
def table_doubles_panels_again():
    if _absent(FLOORS):
        return verdict("untested", "essai pas encore conduit", 0)
    table, panels = _floor_rows("lut8-panel1024"), _floor_rows("panel4")
    ratios = {key: float(table[key]["gb_per_s"]) / float(panels[key]["gb_per_s"])
              for key in sorted(table)}
    under = [key for key, ratio in ratios.items() if ratio < 2.0]
    observed = (f"deuxième session, {len(ratios)} séries : la table lit "
                f"{french(min(ratios.values()))} à {french(max(ratios.values()))} "
                "fois plus de poids par seconde")
    return seen(len(under), observed, FLOORS, units=len(ratios))


@check("trial.panels_same_bits_again")
def panels_same_bits_again():
    if _absent(FLOORS):
        return verdict("untested", "essai pas encore conduit", 0)
    table = rows(FLOORS, method="panel4")
    wrong = [row for row in table if float(row["rel_rms_vs_scalar"]) != 0.0]
    observed = (f"deuxième session : {len(table) - len(wrong)} séries sur {len(table)} "
                "sans écart au chemin scalaire")
    return seen(2 * len(wrong), observed, FLOORS, units=len(table))
