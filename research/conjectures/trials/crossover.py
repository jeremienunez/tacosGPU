"""Run the crossover trial on the desk computer and record its samples."""
import csv
import re
import shutil
import statistics
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
LAB_RS = Path("research/edge/lab.rs")
LAB_DIR = Path("research/edge/lab")
OUT = Path("research/conjectures/trials/crossover.csv")
CORE = Path("crates/tacosgpu-core/src/lib.rs")
NEW_SHAPES = [(112, 2048), (160, 2048), (225, 2048), (318, 2048),
              (450, 2048), (636, 2048), (900, 2048)]
METHODS = ("scalar", "lanes", "lut4", "lut4_k512", "lut8", "lut8_k128",
           "panel256", "panel1024")
LUT4 = METHODS.index("lut4")
LARGEST_ERROR = 1e-4  # criteria.md: beyond it the session is discarded
BLOCK_TABLE = METHODS.index("lut8_k128")
FLAGS = ["--edition", "2021", "-C", "opt-level=3", "-C", "codegen-units=1",
         "-C", "panic=abort", "-C", "target-cpu=native"]
SHAPES_RE = re.compile(
    r"const\s+SHAPES\s*:\s*\[\(usize,\s*usize\);\s*6\]\s*=\s*\[[^\]]*\];"
)
SAMPLE_RE = re.compile(
    r"SAMPLE\s+(\d+)\s+(\d+)\s+(\d+)\s+(\S+)\s+\[([^\]]*)\]"
)


def replace_shapes(source):
    matches = list(SHAPES_RE.finditer(source))
    if len(matches) != 1:
        raise SystemExit(f"the declaration of SHAPES was found {len(matches)} times, not once")
    body = ",\n    ".join(f"({rows}, {k})" for rows, k in NEW_SHAPES)
    declaration = f"const SHAPES: [(usize, usize); 7] = [\n    {body},\n];"
    start, end = matches[0].span()
    return source[:start] + declaration + source[end:]


def build(tmp):
    core = tmp / "libtacosgpu_core.rlib"
    subprocess.run(
        ["rustc", *FLAGS, "--crate-type", "rlib", "--crate-name",
         "tacosgpu_core", str(CORE), "-o", str(core)],
        cwd=ROOT, check=True)
    binary = tmp / "crossover"  # "lab" is the folder of the modules, next to lab.rs
    subprocess.run(
        ["rustc", *FLAGS, "--extern", f"tacosgpu_core={core}",
         "-C", "lto=fat", str(tmp / "lab.rs"), "-o", str(binary)],
        cwd=ROOT, check=True)
    return binary


def parse(output, run):
    records = []
    for line in output.splitlines():
        if not line.strip():
            continue
        match = SAMPLE_RE.fullmatch(line.strip())
        if match is None:
            raise SystemExit(f"a line of the program is not a sample: {line!r}")
        rows, k, round_, error, times_text = match.groups()
        times = [part.strip() for part in times_text.split(",")]
        if len(times) != len(METHODS):
            raise SystemExit(f"eight times expected, {len(times)} found: {line!r}")
        records.append((run, rows, k, round_, error, times))
    return records


def medians(records):
    collected = {}
    for run, rows, _k, round_, _error, times in records:
        slots = collected.setdefault((run, rows), {})
        slots[round_] = (float(times[LUT4]), float(times[BLOCK_TABLE]))
    result = {}
    for key, slots in collected.items():
        ratios = [late / four for four, late in slots.values()]
        result[key] = statistics.median(ratios)
    return result


def write_csv(records):
    with open(ROOT / OUT, "w", newline="", encoding="utf-8") as handle:
        writer = csv.writer(handle, lineterminator="\n")
        writer.writerow(["run", "rows", "k", "round", "method", "microseconds",
                         "check_error"])
        for run, rows, k, round_, error, times in records:
            for method, value in zip(METHODS, times):
                writer.writerow([run, rows, k, round_, method, value, error])


def main():
    with tempfile.TemporaryDirectory() as name:
        tmp = Path(name)
        shutil.copyfile(ROOT / LAB_RS, tmp / "lab.rs")
        shutil.copytree(ROOT / LAB_DIR, tmp / "lab", copy_function=shutil.copyfile)
        source = (tmp / "lab.rs").read_text(encoding="utf-8")
        (tmp / "lab.rs").write_text(replace_shapes(source), encoding="utf-8", newline="\n")
        binary = build(tmp)
        records = []
        for run in (1, 2, 3):
            result = subprocess.run(
                [str(binary)], cwd=ROOT, check=True, stdout=subprocess.PIPE,
                text=True, encoding="utf-8")
            records.extend(parse(result.stdout, run))
        worst = max(float(record[4]) for record in records)
        if worst > LARGEST_ERROR:
            raise SystemExit(f"discarded: a kernel left its reference by {worst:g}")
        write_csv(records)
        for (run, rows), value in sorted(
                medians(records).items(),
                key=lambda item: (int(item[0][0]), int(item[0][1]))):
            print(f"run {int(run)}: lut8_k128 / lut4 = {value:.2f} at {int(rows)} rows")


if __name__ == "__main__":
    main()
