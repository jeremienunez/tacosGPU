"""Does the engine give the tokens of its references?"""
from records import document, quoted, rows, seen, verdict

from . import check

BASELINE = "research/baseline/oneplus.csv"
RTX = "research/prefill/profile/rtx-sessions.csv"
ARCHITECTURE = "research/prefill/profile/architecture-sessions.csv"
RTX_FOUR = "research/prefill/profile/architecture-rtx4.csv"
FLOORS = "research/magnitude/floors.csv"
WITNESS = "research/hybrid/engine/EXACTITUDE.md"
SETTINGS = "research/hybrid/engine/settings.json"
PROBES = ("research/edge/data/probe512.json", "research/edge/data/refine.json",
          "research/edge/data/holdout.json")

# First gaps of the witness against the CUDA runtime, copied from WITNESS and bound
# to its lines by `quoted`: (row, margin, the line up to its class).
GAPS_4B = (
    (11, 0.0393, "| 11 | CUDA | 105 | 25 | two tokens | 0.0393 | the witness | near tie |"),
    (13, 0.0901, "| 13 | CUDA | 72 | 22 | two tokens | 0.0901 | the reference | **to explain** |"),
    (15, 0.0630, "| 15 | CUDA | 73 | 61 | two tokens | 0.0630 | the reference | **to explain** |"),
    (39, 0.1062, "| 39 | CUDA | 61 | 2 | the reference ends, the witness goes on | 0.1062 |"
                 " the reference | **to explain** |"),
    (42, 0.0630, "| 42 | CUDA | 35 | 0 | two tokens | 0.0630 | the reference | **to explain** |"),
)
GAPS_9B = ((11, 0.0143, "| 11 | CUDA | 105 | 2 | two tokens | 0.0143 | the witness | near tie |"),)
CONTROL_9B = "| 8 | BitGPU | 60 | 82 | two tokens | 0.0092 | the witness | near tie |"
REPLAYED = "same tokens on 56 of 56 rows"


@check("exactness.four_paths_one_answer")
def four_paths_one_answer():
    table = rows(BASELINE)
    answers = {row["output_sha256"] for row in table}
    short = [row for row in table if row["stop"] != "limit" or row["output_tokens"] != "128"]
    paths = {row["path"] for row in table}
    status = "standing" if len(answers) == 1 and not short else "refuted"
    return verdict(status, f"{len(table)} sorties sur {len(paths)} séries, {len(answers)} empreinte",
                   len(table), BASELINE)


@check("exactness.sum_order_is_free")
def sum_order_is_free():
    table = rows(RTX)
    broken = [row for row in table if row["original_exact"] != row["fixed_exact"]]
    sessions = {row["session"] for row in broken}
    prompts = sorted({row["scenario"] for row in broken})
    lost = sum(int(row["fixed_exact"]) - int(row["original_exact"]) for row in broken)
    return seen(len(sessions), f"{lost} sorties sur seize voies libres quittent les identifiants natifs "
                f"({', '.join(prompts)}), {len(sessions)} sessions", RTX)


@check("exactness.ordered_lanes_native")
def ordered_lanes_native():
    table = rows(RTX)
    short = [row for row in table if row["fixed_exact"] != row["BitGPU_exact"]]
    exact = sum(int(row["fixed_exact"]) for row in table)
    return seen(len(short), f"{exact} sorties chronométrées égales aux identifiants natifs, "
                f"{len(table)} séries, {len({row['scenario'] for row in table})} prompts", RTX,
                units=len(table))


@check("exactness.four_lanes_native")
def four_lanes_native():
    table = rows(RTX_FOUR)
    broken = [row for row in table if row["policy_exact"] != "True"]
    return seen(len(broken), f"{len(table) - len(broken)} séries sur {len(table)} égales aux identifiants natifs",
                RTX_FOUR, units=len(table))


@check("exactness.sharing_keeps_tokens")
def sharing_keeps_tokens():
    table = rows(ARCHITECTURE)
    broken = [row for row in table if row["bit_exact"] != "True"]
    devices = len({row["device"] for row in table})
    return seen(len(broken), f"{len(table) - len(broken)} séries sur {len(table)} avec les mêmes identifiants "
                f"avec et sans partage, {devices} GPU", ARCHITECTURE, units=len(table))


def _to_explain(gaps):
    limit = document(SETTINGS)["near_tie"]
    quoted(WITNESS, REPLAYED, *(line for _, _, line in gaps))
    return limit, [(row, margin) for row, margin, line in gaps if "to explain" in line]


@check("exactness.witness_4b")
def witness_4b():
    limit, open_gaps = _to_explain(GAPS_4B)
    margins = sorted(margin for _, margin in open_gaps)
    observed = (f"{len(open_gaps)} écarts à expliquer sur 56 lignes, marges {margins[0]:.4f} à {margins[-1]:.4f} "
                f"pour une quasi-égalité sous {limit}".replace(".", ","))
    return seen(len(open_gaps), observed, WITNESS, SETTINGS)


@check("exactness.witness_9b")
def witness_9b():
    limit, open_gaps = _to_explain(GAPS_9B)
    observed = f"1 écart sur 56 lignes, marge {GAPS_9B[0][1]:.4f} sous {limit}".replace(".", ",")
    return seen(len(open_gaps), observed, WITNESS, SETTINGS, units=1)


@check("exactness.gap_9b_is_a_defect")
def gap_9b_is_a_defect():
    limit = document(SETTINGS)["near_tie"]
    quoted(WITNESS, CONTROL_9B, REPLAYED)
    # A near tie where the witness takes the reference's best candidate is what a
    # defect of the kernel forbids; two replays gave it.
    return seen(2, f"écart à la position 82, marge 0,0092 sous {limit}".replace(".", ",")
                + " : le témoin prend le premier candidat du runtime CUDA, deux rejeux", WITNESS, SETTINGS)


@check("exactness.engine_takes_first_candidate")
def engine_takes_first_candidate():
    lines = ("**to explain** | as the reference | as the reference |",
             "| 15 | CUDA | 73 | 61 | two tokens | 0.0630 | the reference | **to explain** |"
             " as the reference | left the shared prefix earlier, at 44 |")
    quoted(WITNESS, *lines, "the engine's processor path takes the first")
    return verdict("standing", "4 lignes sur 4 sous la règle float ; sous int8, 3 sur 3 là où le préfixe est suivi",
                   4, WITNESS)


@check("exactness.kernels_same_top")
def kernels_same_top():
    tops, worst = set(), 0.0
    split = 0
    for path in PROBES:
        replay = document(path)["rust_replay"]
        tops.add(tuple(replay["top"]))
        split += len(set(replay["top"])) > 1
        worst = max(worst, *replay["worst_rel_l2"])
    return seen(split, f"{len(tops)} positions de sortie, même token pour les quatre noyaux, "
                f"écart relatif au plus {worst:.2e}".replace(".", ","), *PROBES, units=len(tops))


@check("exactness.panels_same_bits")
def panels_same_bits():
    table = rows(FLOORS, method="panel4")
    moved = [row for row in table if float(row["rel_rms_vs_scalar"]) != 0.0]
    return seen(len(moved), f"{len(table) - len(moved)} séries sur {len(table)} sans écart au chemin scalaire",
                FLOORS, units=len(table))
