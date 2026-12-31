"""Processor kernels for one-bit projections: the edge study and the floors of the desk computer."""
from collections import defaultdict

from evidence import found, reading
from records import french, number, quoted, rows

from . import check

SUMMARY = "research/edge/data/summary.csv"
POLICIES = "research/edge/data/policies.csv"
FLOORS = "research/magnitude/floors.csv"
STUDY = "research/edge/README.md"
BLOCK_TABLE = "lut8_k128"
HEAD_ROWS = "151669"
PLATFORMS = ("arm", "x86", "chrome")
# The processor behind each file of rounds and platform: two series of one processor are one device.
SERIES = {"projections": ("Neoverse-N2", "EPYC 9V74", "EPYC 9V45"),
          "panels": ("Neoverse-V3", "Xeon 8370C", "Xeon 6975P-C"),
          "repeat": ("Neoverse-N2", "EPYC 9V74", "EPYC 7763")}


def _host(series, platform):
    quoted(STUDY, *(f"| {' | '.join(hosts)} |" for hosts in SERIES.values()))
    return SERIES[series.replace(".csv", "")][PLATFORMS.index(platform)]


def _series(**where):
    """Median time in microseconds of each method, per (file of rounds, platform, rows, columns)."""
    times = defaultdict(dict)
    for row in rows(SUMMARY, **where):
        times[(row["source"], row["platform"], row["rows"], row["k"])][row["method"]] = number(row, "median_us")
    return dict(sorted(times.items()))


def _timed(against, key):
    source, platform, count, columns = key
    return reading(against, device=_host(source, platform), session=source, platform=platform, rows=count, columns=columns)


@check("native.block_table_beats_scalar_and_lanes")
def block_table_beats_scalar_and_lanes():
    times = _series(rows="2048", k="2048")
    readings = [_timed(method[BLOCK_TABLE] >= min(method["scalar"], method["lanes"]), key) for key, method in times.items()]

    def text():
        scalar = [method["scalar"] / method[BLOCK_TABLE] for method in times.values()]
        lanes = [method["lanes"] / method[BLOCK_TABLE] for method in times.values()]
        return (f"{len(times)} séries sur trois plateformes : {french(min(scalar), 1)} à {french(max(scalar), 1)} fois "
                f"le scalaire, {french(min(lanes), 1)} à {french(max(lanes), 1)} fois les voies")
    return found(readings, text, SUMMARY, STUDY)


@check("native.block_table_best_on_every_shape")
def block_table_best_on_every_shape():
    times = _series()
    readings = [_timed(method[BLOCK_TABLE] > min(method.values()), key) for key, method in times.items()]

    def text():
        head = {key: method for key, method in times.items() if key[2] == HEAD_ROWS}
        behind = {key: method for key, method in head.items() if method[BLOCK_TABLE] > min(method.values())}
        worst = max((method[BLOCK_TABLE] / min(method.values()) for method in behind.values()), default=1.0)
        return (f"tête de sortie : devancée dans {len(behind)} séries sur {len(head)} "
                f"({', '.join(sorted({key[1] for key in behind}))}), jusqu'à {french(worst)} fois le meilleur noyau")
    return found(readings, text, SUMMARY, STUDY)


@check("native.one_rule_near_the_best")
def one_rule_near_the_best():
    table = rows(POLICIES, budget_KiB="16")
    rules = [tuple(row[shape] for shape in ("q_o", "k_v", "gate_up", "down", "head")) for row in table]
    readings = [reading(not number(row, "overhead_pct") < 5.0 or rule != rules[0], device=_host(row["sample"], row["platform"]),
                        session=row["sample"]) for row, rule in zip(table, rules)]
    return found(readings, lambda: f"{len(table)} séries, {len(set(rules))} règle, surcoût au plus "
                 f"{french(max(number(row, 'overhead_pct') for row in table))} % du meilleur noyau par forme", POLICIES, STUDY)


@check("native.crossover_between_16_and_1024_rows")
def crossover_between_16_and_1024_rows():
    small, large = _series(rows="16", k="2048"), _series(rows="1024", k="2048")
    readings = [_timed(method["lut4"] >= method[BLOCK_TABLE], key) for key, method in small.items()]
    readings += [_timed(method[BLOCK_TABLE] >= method["lut4"], key) for key, method in large.items()]
    won = {count: sum(not entry.against for entry in readings if entry.labels["rows"] == count) for count in ("16", "1024")}
    return found(readings, lambda: f"à 16 lignes la table de 4 bits gagne dans {won['16']} séries sur {len(small)}, à 1 024 "
                 f"la table de 8 bits dans {won['1024']} sur {len(large)} ; aucune mesure entre les deux", SUMMARY, STUDY)


def floors(path, method):
    """The rows of one method in a table of floors, by thread count and regime."""
    return {(int(row["threads"]), row["regime"]): row for row in rows(path, method=method)}


def table_over_panels(path, session):
    """How much faster the table reads than the panels, for each pair of thread count and regime."""
    table, panels = floors(path, "lut8-panel1024"), floors(path, "panel4")
    ratios = {key: number(table[key], "gb_per_s") / number(panels[key], "gb_per_s")
              for key in sorted(table) if key in panels}
    return ratios, [reading(ratio < 2.0, device="desk", session=session, threads=threads, regime=regime)
                    for (threads, regime), ratio in ratios.items()]


@check("native.table_doubles_panels_on_the_desk")
def table_doubles_panels_on_the_desk():
    ratios, readings = table_over_panels(FLOORS, "magnitude")
    return found(readings, lambda: f"{len(ratios)} séries, la table lit {french(min(ratios.values()))} à "
                 f"{french(max(ratios.values()))} fois plus de poids par seconde", FLOORS)


@check("native.panels_under_a_tenth_of_the_floor")
def panels_under_a_tenth_of_the_floor():
    share = {key: number(row, "fraction_of_floor") for key, row in floors(FLOORS, "panel4").items()}
    readings = [reading(value >= 0.10, device="desk", session="magnitude", threads=threads, regime=regime)
                for (threads, regime), value in share.items()]

    def text():
        few = [value for (threads, _), value in share.items() if threads <= 4]
        many = [value for (threads, _), value in share.items() if threads > 4]
        return (f"un à quatre cœurs : {french(100 * min(few), 1)} à {french(100 * max(few), 1)} % du plancher ; à 8 et 24 "
                f"threads : jusqu'à {french(100 * max(many), 1)} %, dans une seule session")
    return found(readings, text, FLOORS)
