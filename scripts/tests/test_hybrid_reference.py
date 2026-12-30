"""The scenarios of scripts/tests/hybrid.feature: the Python reference of the hybrid graph.

One function `bdd_<id>` per realised scenario, and one only: the last check holds that
rule. The reference is judged here on its own: two writings that must agree, copies with
one wrong rule that the records must catch, shapes, byte-for-byte regeneration, bounds
kept in one table, one record per activation rule. No Rust code runs.
"""
import io
import os
import re
import subprocess
import sys
import tokenize
import types
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import hybrid_compare as bounds  # noqa: E402
import hybrid_model  # noqa: E402
import hybrid_ptq  # noqa: E402
import hybrid_records as records  # noqa: E402
import hybrid_reference  # noqa: E402
import hybrid_small  # noqa: E402

ROOT = SCRIPTS.parent
FIXTURES, PAGE = ROOT / "fixtures" / "hybrid", ROOT / "docs" / "HYBRID.md"
FEATURE, HERE = SCRIPTS / "tests" / "hybrid.feature", Path(__file__)
SOURCES = [SCRIPTS / f"hybrid_{name}.py" for name in
           ("attention_cases", "cases", "compare", "configuration", "directory", "math", "model", "parts", "ptq",
            "records", "recurrence_cases", "reference", "small", "steps")]
# The files that compare values: they may name a bound, never write one.
JUDGES = (HERE, SCRIPTS / "hybrid_compare.py", SCRIPTS / "hybrid_records.py")
# What a writing of the reference would need to call the engine.
# A record of configuration that comes from a pinned file, the smallest one.
PINNED = "configuration_2b.tsv"
ENGINE = ("subprocess", "ctypes", "cargo", "tacosgpu_core", "crates/", ".wasm")
# One rule made wrong in a copy: its name, the module, the text replaced and its replacement.
FAULTS = (
    ("rotation sign", hybrid_model, "value * sign for value, sign in zip(rotate(row, self.block), signs)",
     "value for value, sign in zip(rotate(row, self.block), signs)"),
    ("head order", hybrid_reference, "key, query = k[h % nk], q[h % nk]",
     "key, query = k[h * nk // nv], q[h * nk // nv]"),
    ("convolution order", hybrid_reference, "taps[c][i] * line[t + i][c]",
     "taps[c][model.kernel - 1 - i] * line[t + i][c]"),
    ("gate", hybrid_reference, "row += [value * silu(z) for value, z in zip(rms(read, gains, eps), gate)]",
     "row += [value * sigmoid(z) for value, z in zip(rms(read, gains, eps), gate)]"),
    ("decay", hybrid_reference, "softplus(math.fsum(map(mul, forget[h], a[t])) + bias[h])",
     "(math.fsum(map(mul, forget[h], a[t])) + bias[h])"),
    ("position", hybrid_reference, "out[j] = x[j] * cosine - x[j + half] * sine",
     "out[j] = x[j] * cosine + x[j + half] * sine"),
)
# The model whose record must catch the faults: its value heads are grouped.
JUDGE = "a"
problems = []


def must(condition, message):
    if not condition:
        problems.append(message)


def refusal(action, *arguments):
    try:
        action(*arguments)
    except (bounds.Refused, ValueError) as why:
        return str(why)
    return ""


def kept(name):
    return records.parse((FIXTURES / name).read_text(encoding="utf-8"))


def bdd_f01_two_writings():
    for name in hybrid_small.settings():
        for label in records.RULES:
            must(refusal(records.held, name, label) == "", f"f01: {name} {label}: the writings differ")
    for source in SOURCES:
        text = source.read_text(encoding="utf-8")
        must(not any(word in text for word in ENGINE), f"f01: {source.name} can reach the engine")
    draw = hybrid_small.words(hybrid_small.SEED_STEP)
    row = [next(draw) % 3 - 1.0 for _ in range(hybrid_ptq.BLOCK_WEIGHTS)]
    for block in (1, 2, 8, hybrid_ptq.BLOCK_WEIGHTS):
        slow, fast = hybrid_ptq.rotate_by_definition(row, block), hybrid_ptq.rotate(row, block)
        found = {"activation": "float", "states": {"rotation": fast}}
        wanted = {"activation": "float", "states": {"rotation": slow}}
        must(refusal(bounds.compare, found, wanted, "two_writings") == "", f"f01: rotation by {block}")
        must(refusal(bounds.compare, {**found, "states": {"rotation": hybrid_ptq.rotate(fast, block)}},
                     {**wanted, "states": {"rotation": row}}, "two_writings") == "", "f01: rotated twice")
    trits = [next(draw) % 3 - 1 for _ in range(hybrid_ptq.BLOCK_WEIGHTS)]
    block = hybrid_ptq.encode(trits, hybrid_small.SCALE_BASE)
    must(hybrid_ptq.decode(block)[0] == trits, "f01: a block does not come back from its bytes")
    example = hybrid_ptq.byte_of([2, 0, 1, 1, 2])
    must(hybrid_ptq.digits_of(example, hybrid_ptq.DIGITS) == [2, 0, 1, 1, 2], "f01: the worked byte")


def faulty(module, old, new):
    """A copy of a module of the reference with one text replaced."""
    source = Path(module.__file__).read_text(encoding="utf-8")
    if source.count(old) != 1:
        raise AssertionError(f"{module.__name__}: {old!r} is not there exactly once")
    copy = types.ModuleType(module.__name__ + "_faulty")
    exec(compile(source.replace(old, new), module.__file__, "exec"), copy.__dict__)
    return copy


def bdd_f02_faults_caught():
    s = hybrid_small.settings()[JUDGE]
    data, ids = hybrid_small.build(s, JUDGE), [int(token) for token in s["text"].split(",")]
    wanted = kept(f"{JUDGE}_float.tsv")
    for name, module, old, new in FAULTS:
        copy = faulty(module, old, new)
        model = (copy if module is hybrid_model else hybrid_model).Model(data)
        reference = copy if module is hybrid_reference else hybrid_reference
        states = reference.forward(model, ids, reference.Rule("float"))
        why = refusal(bounds.compare, {"activation": "float", "states": states}, wanted, "states")
        must(re.match(r"state [\w.]+, value \d+: ", why), f"f02: the fault of {name} is not caught: {why!r}")
    whole = records.passes(JUDGE, "float")[0]
    must(refusal(bounds.compare, whole, wanted, "states") == "", "f02: the reference itself is refused")


def bdd_f03_model_shapes():
    rules = [line.split("\t")[:3] for line in (FIXTURES / "shapes.tsv").read_text().splitlines()
             if line and not line.startswith("#")]
    models = hybrid_small.settings()
    for name, s in models.items():
        tables = [sizes for _, storage, sizes in hybrid_small.layout(s) if storage == hybrid_small.PTQ]
        sizes = {"table_columns": [columns for columns, _ in tables],
                 "table_rows": [rows for _, rows in tables],
                 "rotation_block": [s["rotation_block"]], "rotary": [s["rotary"]],
                 "vocabulary": [s["vocabulary"]]}
        for dimension, rule, value in rules:
            for size in sizes[dimension]:
                fits = {"multiple_of": size % int(value) == 0, "at_least": size >= int(value),
                        "power_of_two": size & (size - 1) == 0}[rule]
                must(fits, f"f03: model {name}: {dimension} {size} is not {rule} {value}")
        must(all(columns % s["rotation_block"] == 0 for columns, _ in tables), f"f03: {name}: rotation")
    seen = {(s["rotation_version"], s["grouped"], s["rotation_block"] == s["width"],
             s["value_heads"] > s["key_heads"]) for s in models.values()}
    must(seen == {(1, "true", False, True), (2, "false", True, False)},
         f"f03: the models do not cover both output tables, head layouts and rotation groups: {seen}")


def run(arguments, seed):
    return subprocess.run([sys.executable, str(SCRIPTS / "hybrid_records.py"), *arguments],
                          capture_output=True, text=True, env={**os.environ, "PYTHONHASHSEED": seed})


def bdd_f04_reproducible():
    with TemporaryDirectory() as fresh:
        done = run(["--write", fresh], "1")
        must(done.returncode == 0, f"f04: the records are not written: {done.stderr}")
        written = sorted(path.name for path in Path(fresh).iterdir())
        must(written == sorted(records.files()[0]) and records.GROUPS in written, f"f04: {written}")
        parts = len(records.hybrid_parts.TRACED) * len(records.RULES)
        must(len(written) == len(hybrid_small.settings()) * (len(records.RULES) + 1) + parts + 4, f"f04: {written}")
        for name in written:
            same = (Path(fresh) / name).read_bytes() == (FIXTURES / name).read_bytes()
            must(same, f"f04: {name} is not the committed file, byte for byte")
        must(records.differing(Path(fresh), records.files()[0]) == "", "f04: fresh records are refused")
        # The record of a pinned file is not written again: it is held against its own keys and tensors.
        pinned = Path(fresh) / PINNED
        lines = (FIXTURES / PINNED).read_text(encoding="utf-8").splitlines()
        place = next(at for at, line in enumerate(lines) if line.startswith("kinds\t"))
        for kept, refused in ((lines, False), (lines[:place] + [lines[place][:-1]] + lines[place + 1:], True)):
            pinned.write_text("\n".join(kept) + "\n", encoding="utf-8")
            done = run(["--check", fresh], "3")
            must((done.returncode != 0 and PINNED in done.stderr) == refused, f"f04: {PINNED}: {done.stderr!r}")
        pinned.unlink()
        target = Path(fresh) / written[0]
        lines = target.read_text(encoding="utf-8").splitlines()
        place = next(at for at, line in enumerate(lines) if line.startswith("state\tblock."))
        lines[place] = lines[place][:-1] + ("0" if lines[place][-1] != "0" else "1")
        target.write_text("\n".join(lines) + "\n", encoding="utf-8")
        refused = run(["--check", fresh], "2")
        must(refused.returncode != 0 and f"differs from line {place + 1}:" in refused.stderr,
             f"f04: a changed record is not refused at its line: {refused.stderr!r}")


def bdd_f05_named_tolerances():
    table, nothing = bounds.tolerances(), {"activation": "float", "states": {}}
    must(refusal(bounds.compare, nothing, nothing, "states") == "", "f05: an empty comparison")
    for name, (operator, written, value, what) in table.items():
        must(operator in bounds.OPERATORS and float(written) == value and what,
             f"f05: the bound {name} has no operator, value or purpose")
        held_as_states = refusal(bounds.compare, nothing, nothing, name) == ""
        must(held_as_states == (operator == bounds.SCALED), f"f05: {name} is held with the wrong operator")
    must("not a bound" in refusal(bounds.compare, nothing, nothing, table["states"][1]),
         "f05: a value is accepted where the name of a bound is wanted")
    for source in JUDGES:
        tokens = tokenize.generate_tokens(io.StringIO(source.read_text(encoding="utf-8")).readline)
        loose = [token.string for token in tokens if token.type == tokenize.NUMBER
                 and re.search(r"[.eE]", token.string) and float(token.string) not in (0, 1)]
        must(not loose, f"f05: {source.name} writes a bound of its own: {loose}")
    page = PAGE.read_text(encoding="utf-8")
    for line in bounds.page():
        must(line in page, f"f05: docs/HYBRID.md does not show {line!r}")
    must(set(bounds.observed()) == set(table), "f05: a bound has no measure, or a measure no bound")


def bdd_f06_activation_rules():
    for name in hybrid_small.settings():
        found = {label: kept(f"{name}_{label.partition('/')[0]}.tsv") for label in records.RULES}
        for label, record in found.items():
            must(record["activation"] == label, f"f06: {name}: a record labelled {record['activation']}")
        plain, packed = (found[label] for label in records.RULES)
        must(plain["states"]["lookup"] == packed["states"]["lookup"], f"f06: {name}: the lookup differs")
        must(plain["states"]["scores"] != packed["states"]["scores"], f"f06: {name}: one record twice")
        why = refusal(bounds.compare, packed, plain, "states")
        must("each activation rule has its own record" in why, f"f06: {name}: rules compared: {why!r}")
    for label in ("int8", "float/32", "int16/32"):
        must(refusal(hybrid_reference.Rule, label) != "", f"f06: the rule {label} is accepted")


def main():
    feature = FEATURE.read_text(encoding="utf-8")
    realised = re.findall(r"@implemented @(bdd_\w+)", feature)
    planned = re.findall(r"@planned @(bdd_\w+)", feature)
    source = HERE.read_text(encoding="utf-8")
    for scenario in realised:
        must(len(re.findall(rf"^def {scenario}\(", source, re.M)) == 1, f"{scenario}: not one test")
        try:
            globals()[scenario]()
        except Exception as why:  # A scenario that cannot run to its end has failed.
            problems.append(f"{scenario[len('bdd_'):][:3]}: stopped by {type(why).__name__}: {why}")
    for scenario in planned:
        must(f"def {scenario}(" not in source, f"{scenario}: tested but still planned")
    if problems:
        sys.exit("\n".join(problems))
    print(f"Hybrid reference: {len(realised)} scenarios pass, {len(planned)} are still planned.")


if __name__ == "__main__":
    main()
