"""Native kernels measured on the phone: panels against scalar, helper threads kept or recreated.

These measurements live in the tables of two validation records, not in a CSV file:
the tests read the rows of those tables.
"""
import re

from records import REPO, french, quoted, seen, span, verdict

from . import check

GENERATION = "icm/runs/s3-arm-generation/03-validation.md"
REUSE = "icm/runs/s3-thread-reuse/03-validation.md"
FIRST_BLOCK = "icm/runs/s3-arm-panels/03-validation.md"
# | 7 repeated | panel first | 0.70091 | 1.72111 | ...: pair, order, rate of the control, rate of the candidate
PAIR = re.compile(r"^\| *\d+(?: repeated)? *\| *\w+ first *\| *([\d.]+) *\| *([\d.]+) *\|", re.M)
# | 32 | 80.417657 ± 0.402918 | 20.355052 ± 0.013281 | 3.951 | ...: the ratio of the first block
BLOCK = re.compile(r"^\| *\d+ *\| *[\d.]+ ± [\d.]+ *\| *[\d.]+ ± [\d.]+ *\| *([\d.]+) *\|", re.M)


def _ratios(path):
    """Rate of the candidate over rate of the control, for each measured pair of a record."""
    text = (REPO / path).read_text(encoding="utf-8")
    pairs = [float(candidate) / float(control) for control, candidate in PAIR.findall(text)]
    if not pairs:
        raise LookupError(f"{path} no longer holds its table of pairs")
    return pairs


@check("phone.panels_double_scalar")
def panels_double_scalar():
    ratios = _ratios(GENERATION)
    first = [float(value) for value in BLOCK.findall((REPO / FIRST_BLOCK).read_text(encoding="utf-8"))]
    under = [ratio for ratio in ratios if ratio < 2.0]
    observed = (f"{len(ratios)} paires alternées, génération entière : le noyau à quatre lignes décode "
                f"{span(ratios)} fois plus vite que le scalaire ; premier bloc seul, un thread : "
                f"{span(first)} fois")
    return seen(len(under), observed, GENERATION, FIRST_BLOCK, units=len(ratios))


@check("phone.kept_threads_beat_recreated")
def kept_threads_beat_recreated():
    ratios = _ratios(REUSE)
    lost = [ratio for ratio in ratios if ratio <= 1.0]
    observed = (f"{len(ratios)} paires alternées : les threads gardés décodent {span(ratios)} fois plus vite "
                f"que les threads recréés, soit +{french(100 * (min(ratios) - 1), 1)} % au moins")
    return seen(len(lost), observed, REUSE, units=len(ratios))


@check("phone.panels_same_bits")
def panels_same_bits():
    quoted(FIRST_BLOCK, "All 32 replays across both lengths agreed with production",
           "Each word had to be finite and bit-identical.")
    quoted(GENERATION, "All 16 retained streams passed pin, position, projection count and ID checks.")
    observed = ("32 rejeux du premier bloc, à 32 et 512 tokens visibles, identiques au bit près à la "
                "production ; 16 générations retenues aux mêmes identifiants (comptes lus dans les pages)")
    return verdict("standing", observed, 32, FIRST_BLOCK, GENERATION)
