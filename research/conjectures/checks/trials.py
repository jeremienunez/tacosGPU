"""The two desk-computer trials: crossover and the second session of floors."""
import math
from collections import defaultdict

from evidence import found, reading
from records import exists, french, median, number, rows

from . import check
from .exactness import same_bits
from .native import table_over_panels

CROSSOVER = "research/conjectures/trials/crossover.csv"
FLOORS = "research/conjectures/trials/floors.csv"
BLOCK_TABLE = "lut8_k128"
FOUR_BIT = "lut4"
ROUNDS = 16      # timed rounds of a shape, in the rule of the trial


def _not_run():
    return found([], lambda: "essai pas encore conduit")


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
            per_round[key][int(row["round"])][row["method"]] = number(row, "microseconds")
    medians = defaultdict(dict)
    for (run, rows_count), rounds in per_round.items():
        ratios = [pair[BLOCK_TABLE] / pair[FOUR_BIT] for pair in rounds.values() if len(pair) == 2]
        if len(ratios) == ROUNDS:
            medians[run][rows_count] = median(ratios)
    return {run: dict(sorted(shapes.items())) for run, shapes in medians.items()}


@check("trial.change_within_a_factor_of_two")
def change_within_a_factor_of_two():
    if not exists(CROSSOVER):
        return _not_run()
    table = rows(CROSSOVER)
    if any(number(row, "check_error") > 1e-4 for row in table):
        raise ValueError("discard the run: a kernel left its reference")
    medians = _crossover_medians(table)
    # The three runs follow each other within a minute; the rule, written before, lets two of them refute.
    readings = [reading(shapes[count] < 1.0 if count == 225 else shapes[count] > 1.0, device="desk", session="crossover",
                        run=run, rows=count) for run, shapes in medians.items() for count in (225, 900) if count in shapes]

    def text():
        parts = []
        for run in sorted(medians, key=int):
            cross = _crossing(medians[run])
            parts.append(f"série {run} : {french(medians[run][225])} à 225 lignes, {french(medians[run][900])} à 900, "
                         + ("aucun croisement" if cross is None else f"croisement vers {cross} lignes"))
        return " ; ".join(parts)
    return found(readings, text, CROSSOVER)


@check("trial.table_doubles_panels_again")
def table_doubles_panels_again():
    if not exists(FLOORS):
        return _not_run()
    ratios, readings = table_over_panels(FLOORS, "floors")
    return found(readings, lambda: f"deuxième session, {len(ratios)} séries : la table lit "
                 f"{french(min(ratios.values()))} à {french(max(ratios.values()))} fois plus de poids par seconde", FLOORS)


@check("trial.panels_same_bits_again")
def panels_same_bits_again():
    if not exists(FLOORS):
        return _not_run()
    readings = same_bits(FLOORS, "floors")
    return found(readings, lambda: f"deuxième session : {sum(not entry.against for entry in readings)} séries sur "
                 f"{len(readings)} sans écart au chemin scalaire", FLOORS)
