"""model_weights.py reproduces the record of the small weights and refuses what contradicts it.

No model file: the script writes the file of the small model in memory. Each case alters
that file, its manifest or its record at one place, so that each part of each control is
seen to refuse alone. The cases of the file are those of the Rust test V03: a payload cut
by one byte, a scale or a gain that is no number, the order of the table. Other cases
give each mirror a wrong value, late in its result, to see its exact check refuse it. The
last ones are models of more values than the script may hold: it refuses them before it
draws one weight, and writes nothing.
"""
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import model_configuration  # noqa: E402
import model_weights  # noqa: E402
import operator_mirror  # noqa: E402
import position_mirror  # noqa: E402
import weights_file  # noqa: E402
from operator_float32 import bits, from_bits  # noqa: E402
from oracle_gguf import read_gguf  # noqa: E402

FIXTURES = SCRIPTS.parent / "fixtures"
RECORD = FIXTURES / "weights" / "small_weights.tsv"
MANIFEST = FIXTURES / "configuration" / "small_manifest.tsv"
BONSAI = FIXTURES / "bonsai-1.7b" / "reference_directory.tsv"
RECORDED = RECORD.read_text(encoding="utf-8")
SMALL_TEXT = MANIFEST.read_text(encoding="utf-8")
# Half-floats and floats that are no number: both infinities and two NaN.
NO_SCALE = (0x7C00, 0xFC00, 0x7E00, 0xFFFF)
NO_GAIN = (0x7F800000, 0xFF800000, 0x7FC00000, 0x7F800001)
# The finite extremes: the largest scales, both zeros, the smallest and largest scales
# under the smallest normal half-float, and that one; then the same for a gain.
SCALES = {0x7BFF: 65504.0, 0xFBFF: -65504.0, 0x0000: 0.0, 0x8000: -0.0, 0x0001: 2.0 ** -24,
          0x03FF: 1023 * 2.0 ** -24, 0x0400: 2.0 ** -14}
GAINS = (0x7F7FFFFF, 0xFF7FFFFF, 0x00800000, 0x00000001, 0x00000000, 0x80000000)
PREFIX = "model_weights.py: "
# How many values the script may hold, how it refuses a model of more, and what is
# answered here when the script starts to write the file of a model.
CEILING = 2_000_000
TOO_LARGE = PREFIX + "model exceeds oracle limit of {} values"
STARTED = "the file of the model was started"
# The address space of a script run under a limit, in MiB: for a file far too long, and
# for the manifest of the pinned model, which took all of it before the ceiling.
LONG_FILE_LIMIT, PINNED_LIMIT = 96, 48
# A count of tokens that no memory holds, then the most that the configuration lets
# through for an embedding width of 256, the one of the small model: one token more and
# the table of tokens holds 2^63 values, which the configuration refuses first.
MANY_TOKENS, MOST_TOKENS = 10 ** 15, 2 ** 55 - 1
problems = []


def answer(action, *arguments):
    """What a function of the script gives, or the text of its refusal."""
    try:
        return action(*arguments)
    except SystemExit as refused:
        return str(refused.code)


def must(what, found, expected):
    if found != expected:
        shown = found if isinstance(found, str) else f"no refusal: {str(found)[:80]}"
        problems.append(f"{what}: expected `{expected}`, got: {shown}")


def run(*arguments, limit=None):
    def limit_memory():
        import resource
        resource.setrlimit(resource.RLIMIT_AS, (limit << 20, limit << 20))

    script = str(SCRIPTS / "model_weights.py")
    return subprocess.run([sys.executable, script, *map(str, arguments)], capture_output=True,
                          text=True, preexec_fn=limit_memory if limit else None)


def altered(data, at, stored):
    return data[:at] + stored + data[at + len(stored):]


def with_patch(module, name, replacement, action, *arguments):
    """What an action answers while a function of a mirror is replaced."""
    real = getattr(module, name)
    setattr(module, name, replacement)
    try:
        return answer(action, *arguments)
    finally:
        setattr(module, name, real)


def opened_once(path, first, second, action):
    """What an action answers, and how many times it opens the file, when the file is
    replaced as soon as it is opened: a second opening would read the second text."""
    path.write_text(first, encoding="utf-8")
    other = path.with_name("replacement.tsv")
    other.write_text(second, encoding="utf-8")
    opened, real = [], Path.open

    def counted(self, *arguments, **named):
        stream = real(self, *arguments, **named)
        if self == path:
            opened.append(arguments)
            if len(opened) == 1:
                os.replace(other, path)
        return stream

    Path.open = counted
    try:
        return answer(action), len(opened)
    finally:
        Path.open = real


# The file of the small model, as the script builds it, and what it must give.
record = model_configuration.lines(MANIFEST)
pairs, tensors = weights_file.described(record)
sources = [weights_file.source(place, storage, sizes) for place, (_, storage, sizes) in enumerate(tensors)]
data = weights_file.build(pairs, tensors, sources)
ranges = read_gguf(data)[3]
names = [name for name, _, _ in tensors]
tables = [name for name, storage, _ in tensors if storage == "Q1_0"]
gains = [name for name, storage, _ in tensors if storage == "F32"]
first, last = names[0], names[-1]
assert (len(names), len(tables), len(gains), first, last) == (24, 15, 9, "token_embd.weight", "blk.1.ffn_down.weight")
end = {name: ranges[name][0] + ranges[name][1] for name in names}
recorded = [line for line in RECORDED.splitlines() if not line.startswith("#")]
held = model_weights.views(data, tensors)
whole = model_weights.payloads(data, tensors)
assert len(recorded) == 60 and model_weights.view_lines(held) == recorded[25:49]
assert model_weights.operator_lines(held, record) == recorded[49:59]
# The same model, its tensors in the opposite order in the file: the table of tokens is last.
turned = weights_file.build(pairs, tensors[::-1], sources[::-1])
turned_end = {name: start + size for name, (start, size) in read_gguf(turned)[3].items()}
assert turned != data and len(turned) == len(data) and turned_end[first] == len(turned) - 12


def cut_cases():
    """A payload that the bytes do not hold whole, named in the order of the table."""
    def cut(name):
        return f"{PREFIX}{name}: the file ends before its payload"

    for name in names:
        must(f"{name} cut", answer(model_weights.payloads, data[:end[name] - 1], tensors), cut(name))
        must(f"opposite order, {name} cut",
             answer(model_weights.payloads, turned[:turned_end[name] - 1], tensors), cut(first))
    for before, after in zip(names, names[1:]):
        must(f"bytes that end with {before}", answer(model_weights.payloads, data[:end[before]], tensors),
             cut(after))
    must("bytes that end with the last payload", answer(model_weights.payloads, turned[:turned_end[first]], tensors),
         whole)
    must("the opposite order", answer(model_weights.payloads, turned, tensors), whole)
    return 3 * len(names) - 1


def not_finite_cases():
    """A scale or a gain that is no number, in the last block or value, then in the first."""
    count = 0
    for name in names:
        start, size = ranges[name]
        table = name in tables
        what, width, patterns = ("scale", 2, NO_SCALE) if table else ("gain", 4, NO_GAIN)
        for at in (start + size - (18 if table else 4), start):
            for pattern in patterns:
                faulty = altered(data, at, pattern.to_bytes(width, "little"))
                must(f"{name}, {what} {pattern:x} at {at - start}", answer(model_weights.payloads, faulty, tensors),
                     f"{PREFIX}{name}: a {what} is infinite or not a number")
                count += 1
    return count


def last_value(file, name, pattern):
    """The file with the last gain of a tensor, or the scale of its last block, replaced."""
    place = read_gguf(file)[3][name]
    table = name in tables
    at = place[0] + place[1] - (18 if table else 4)
    return altered(file, at, pattern.to_bytes(2 if table else 4, "little"))


def order_cases():
    """Of two faults, the first in the order of the table; a cut before any value."""
    pairs_of_faults = (("blk.0.attn_k_norm.weight", last), ("blk.0.attn_norm.weight", "blk.0.attn_q.weight"),
                       ("blk.0.attn_v.weight", "blk.0.attn_q_norm.weight"))
    for early, late in pairs_of_faults:
        for what, file in (("", data), ("opposite order, ", turned)):
            for name in (early, late):
                file = last_value(file, name, NO_SCALE[2] if name in tables else NO_GAIN[0])
            what_early = "scale" if early in tables else "gain"
            must(f"{what}{early} and {late}", answer(model_weights.payloads, file, tensors),
                 f"{PREFIX}{early}: a {what_early} is infinite or not a number")
    faulty = altered(data, ranges[first][0], NO_SCALE[0].to_bytes(2, "little"))
    must("a faulty first table", answer(model_weights.payloads, faulty, tensors),
         f"{PREFIX}{first}: a scale is infinite or not a number")
    must("a faulty first table, the last payload cut", answer(model_weights.payloads, faulty[:end[last] - 1], tensors),
         f"{PREFIX}{last}: the file ends before its payload")
    return 2 * len(pairs_of_faults) + 2


def extreme_cases():
    """The finite extremes are read, each alone; then all at once, decoded and checked."""
    for pattern in SCALES:
        found = answer(model_weights.payloads, last_value(data, last, pattern), tensors)
        if isinstance(found, str):
            problems.append(f"scale {pattern:04x}: {found}")
    for pattern in GAINS:
        found = answer(model_weights.payloads, last_value(data, "output_norm.weight", pattern), tensors)
        if isinstance(found, str):
            problems.append(f"gain {pattern:08x}: {found}")
    file = data
    for name, pattern in list(zip(tables[::-1], SCALES)) + list(zip(gains, GAINS)):
        file = last_value(file, name, pattern)
    found = answer(model_weights.views, file, tensors)
    if isinstance(found, str):
        return problems.append(f"every finite extreme at once: {found}")
    values = {name: values for name, _, values, _ in found}
    for name, pattern in zip(tables[::-1], SCALES):
        if bits(values[name][-1]) not in (bits(SCALES[pattern]), bits(-SCALES[pattern])):
            problems.append(f"{name}: scale {pattern:04x} decoded as {values[name][-1]!r}")
    for name, pattern in zip(gains, GAINS):
        if bits(values[name][-1]) != pattern:
            problems.append(f"{name}: gain {pattern:08x} read as {values[name][-1]!r}")
    return len(SCALES) + len(GAINS)


def moved(values, place, change):
    """The values with one of them changed; -1 is the last."""
    place %= len(values)
    return values[:place] + [change(values[place])] + values[place + 1:]


def one_step(value):
    return from_bits(bits(value) + 1)


def exact_check_cases():
    """A wrong value from a mirror never reaches a record."""
    start, size = ranges[first]
    payload, weights = data[start:start + size], held[0][2]
    count = len(weights)
    assert count == 1280 and held[0][0] == first
    not_scale = f"{PREFIX}{first}: weight {{}} is not the scale of its block, as its bit says"
    cases = [
        ("one weight short", weights[:-1], f"{PREFIX}{first}: 1279 weights decoded, not 1280"),
        ("one weight more", weights + weights[-1:], f"{PREFIX}{first}: 1281 weights decoded, not 1280"),
        ("the last weight with the other sign", moved(weights, -1, lambda w: -w), not_scale.format(1279)),
        ("the last weight one step away", moved(weights, -1, one_step), not_scale.format(1279)),
        ("the first weight with the other sign", moved(weights, 0, lambda w: -w), not_scale.format(0)),
        ("the weights as decoded", weights, None),
    ]
    for what, values, expected in cases:
        must(f"check of a table, {what}", answer(model_weights.check_table, first, count, payload, values), expected)

    # Through the script: the mirror decodes the last table wrong, in its last weight.
    real_embedding = position_mirror.embedding
    late = len(held[-1][2])

    def wrong_table(rows, stored, tokens):
        values = real_embedding(rows, stored, tokens)
        return moved(values, -1, one_step) if len(values) == late and stored == held[-1][3] else values

    must("a table decoded wrong in its last weight",
         with_patch(position_mirror, "embedding", wrong_table, model_weights.views, data, tensors),
         f"{PREFIX}{last}: weight {late - 1} is not the scale of its block, as its bit says")

    def wrong_lookup(rows, stored, tokens):
        return moved(real_embedding(rows, stored, tokens), -1, one_step)

    found = with_patch(position_mirror, "embedding", wrong_lookup, model_weights.operator_lines, held, record)
    if not (isinstance(found, str) and found.startswith("position oracle: embedding:")):
        problems.append(f"a lookup wrong in its last value: {found}")

    # The normalization of the last gain, wrong in its last value.
    real_norm, calls = operator_mirror.rms_norm, []
    for what, change in (("with the other sign", lambda v: moved(v, -1, lambda x: -x)),
                         ("doubled", lambda v: moved(v, -1, lambda x: 2 * x)),
                         ("one value short", lambda v: v[:-1])):
        def wrong_norm(values, gain, epsilon, change=change):
            calls.append(what)
            result = real_norm(values, gain, epsilon)
            return change(result) if calls.count(what) == len(gains) else result

        found = with_patch(operator_mirror, "rms_norm", wrong_norm, model_weights.operator_lines, held, record)
        if not (isinstance(found, str) and found.startswith("operator oracle: rms_norm:")):
            problems.append(f"the last normalization {what}: {found}")
        if calls.count(what) != len(gains):
            problems.append(f"the last normalization {what}: refused at call {calls.count(what)}")
    return len(cases) - 1 + 2 + 3


def record_cases():
    """What the record of the configuration, the draws and the committed record may not say."""
    same = [entry if place != 5 else (entry[0],) + held[4][1:] for place, entry in enumerate(held)]
    assert held[4][1] == held[5][1] and names[4:6] == ["blk.0.attn_k.weight", "blk.0.attn_v.weight"]
    must("two tensors with the same values", answer(model_weights.view_lines, same),
         f"{PREFIX}two tensors hold the same values")
    for place, wrong in ((0, "bytes:179:9e3779b9"), (0, "bytes:181:9e3779b9"),
                         (23, "bytes:18414:d5336958"), (1, "draw:255:3c6ef372:c0000000:40000000")):
        found = answer(weights_file.build, pairs, tensors, sources[:place] + [wrong] + sources[place + 1:])
        if not (isinstance(found, str) and found.startswith(f"{PREFIX}{names[place]}: ") and "bytes drawn" in found):
            problems.append(f"{names[place]} drawn as {wrong}: {found}")
    for number, line in enumerate(recorded, start=1):
        other = [line + "0" if theirs is line else theirs for theirs in recorded]
        found = model_weights.problem(recorded, other)
        if not (found and found.startswith(f"line {number} differs: ")):
            problems.append(f"line {number} altered: {found}")
    must("a record one line short", model_weights.problem(recorded, recorded[:-1]), "59 lines, computed 60")
    must("a record one line longer", model_weights.problem(recorded, recorded + recorded[-1:]),
         "61 lines, computed 60")
    must("a record with its comments", model_weights.problem(recorded, RECORDED.splitlines()), None)
    return 1 + 4 + len(recorded) + 2


class Started(Exception):
    """Raised in place of the first text, bytes or values of a file: nothing is held."""


def drawing(path, ceiling=None):
    """What the script answers to a manifest when the first thing that it would put in
    the file stops it, a text of the directory or the bytes or values of a payload: the
    text of its refusal, or STARTED. The pinned model is never drawn, and no list of
    tokens is held. With a ceiling, the limit of the script is replaced meanwhile."""
    def stop(*_):
        raise Started

    real = (weights_file.gguf_string, weights_file.drawn_bytes, weights_file.uniform,
            getattr(model_weights, "MAX_ORACLE_VALUES", None))
    weights_file.gguf_string = weights_file.drawn_bytes = weights_file.uniform = stop
    model_weights.MAX_ORACLE_VALUES = real[3] if ceiling is None else ceiling
    try:
        return answer(model_weights.lines, path)
    except Started:
        return STARTED
    finally:
        (weights_file.gguf_string, weights_file.drawn_bytes, weights_file.uniform,
         model_weights.MAX_ORACLE_VALUES) = real


def sized(tokens, blocks=2):
    """The small manifest with another count of tokens, and with one block or two: the
    table of tokens and the header line follow."""
    kept = [line for line in SMALL_TEXT.splitlines() if not line.startswith("#")]
    out = []
    for line in (line for line in kept if blocks == 2 or "\tblk.1." not in line):
        line = line.replace("block_count\tUINT32\t2", f"block_count\tUINT32\t{blocks}")
        line = line.replace("STRING:5:51:", f"STRING:{tokens}:{8 * tokens + 11}:")
        out.append(line.replace("256x5\t0\t180\tpayload=00000000\tblocks=10",
                                f"256x{tokens}\t0\t{36 * tokens}\tpayload=00000000\tblocks={2 * tokens}"))
    stored = [int(line.split("\t")[5]) for line in out if line.startswith("tensor\t")]
    out[0] = f"header\tversion=3\talignment=32\tpairs=17\ttensors={len(stored)}\ttensor_bytes={sum(stored)}"
    return "\n".join(out) + "\n"


def values_in(text):
    """How many values the tensors of a manifest hold, counted here from its lines."""
    total = 0
    for line in text.splitlines():
        if line.startswith("tensor\t"):
            count = 1
            for size in line.split("\t")[3].split("x"):
                count *= int(size)
            total += count
    return total


def ceiling_cases(work):
    """A model of more values than the script may hold is refused before one byte of its
    file is written; a model of exactly that many is drawn, decoded and recorded."""
    found = getattr(model_weights, "MAX_ORACLE_VALUES", None)
    if found != CEILING:
        problems.append(f"the ceiling of the script is {found}, not {CEILING}")
    assert sized(5) == "".join(line + "\n" for line in SMALL_TEXT.splitlines() if not line.startswith("#"))
    path = work / "sized.tsv"
    models = (("the small model", SMALL_TEXT, 1_313_536),
              ("the pinned model", BONSAI.read_text(encoding="utf-8"), 1_720_028_160),
              ("one block and 5249 tokens", sized(5249, 1), CEILING),
              ("two blocks and 2686 tokens", sized(2686), CEILING - 128),
              ("two blocks and 2687 tokens", sized(2687), CEILING + 128),
              ("one block and 5250 tokens", sized(5250, 1), CEILING + 256),
              # Far more than the pinned model: nothing is held for each value before the refusal.
              (f"{MANY_TOKENS} tokens", sized(MANY_TOKENS), 256 * MANY_TOKENS + 1_312_256))
    for what, text, values in models:
        if values_in(text) != values:
            problems.append(f"{what}: {values_in(text)} values, not {values}")
        path.write_text(text, encoding="utf-8")
        must(f"{what}, {values} values", drawing(path),
             STARTED if values <= CEILING else TOO_LARGE.format(CEILING))
    # The ceiling moved to the count of a model, then one value under it.
    moved_ceilings = ((MANIFEST, 1_313_536), (BONSAI, 1_720_028_160))
    for manifest, values in moved_ceilings:
        must(f"{manifest.name}, a ceiling of its {values} values", drawing(manifest, values), STARTED)
        must(f"{manifest.name}, a ceiling one value under", drawing(manifest, values - 1),
             TOO_LARGE.format(values - 1))

    # At the ceiling, the whole record: eight tables and five gains.
    text = sized(5249, 1)
    path.write_text(text, encoding="utf-8")
    stored = [line.split("\t") for line in text.splitlines() if line.startswith("tensor\t")]
    blocks = sum(int(fields[7][len("blocks="):]) for fields in stored if fields[2] == "Q1_0")
    census = f"census\ttables=8\tgains=5\tbytes={sum(int(fields[5]) for fields in stored)}\tblocks={blocks}"
    found = answer(model_weights.lines, path)
    if isinstance(found, str) or (len(found), found[-1]) != (34, census):
        problems.append(f"a model of {CEILING} values: {str(found)[-120:]}")

    # Through the command, under a limit of memory: refused in words, and nothing written.
    # A record that is checked, or written over, keeps its bytes.
    refusal, record = TOO_LARGE.format(CEILING), work / "refused.tsv"
    path.write_text(sized(MOST_TOKENS), encoding="utf-8")
    commands = ((BONSAI, "--write", record, None), (BONSAI, "--check", record, RECORD.read_bytes()),
                (BONSAI, "--write", record, RECORD.read_bytes()), (path, "--write", record, None))
    for manifest, action, target, kept in commands:
        if record.exists():
            record.unlink()
        if kept is not None:
            record.write_bytes(kept)
        refused = run("--manifest", manifest, action, target, limit=PINNED_LIMIT)
        if refused.returncode == 0 or refused.stdout or refused.stderr.strip() != refusal:
            problems.append(f"{action} for {manifest.name} under {PINNED_LIMIT} MiB:"
                            f" exit {refused.returncode}, {refused.stderr.strip()[-80:]}")
        if (record.read_bytes() if record.exists() else None) != kept:
            problems.append(f"{action} for {manifest.name}: the record was written")
    path.write_text(sized(MOST_TOKENS + 1), encoding="utf-8")
    must("a table of tokens of 2^63 values", drawing(path),
         "model_configuration.py: token_embd.weight: element count exceeds int64")
    return len(models) + 2 * len(moved_ceilings) + 1, len(commands)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    manifest, record_file = work / "manifest.tsv", work / "record.tsv"
    counts = [cut_cases(), not_finite_cases(), order_cases(), extreme_cases(), exact_check_cases(),
              record_cases()]
    ceilings = ceiling_cases(work)

    # The committed record is reproduced, and written again byte for byte.
    assert "60 lines identical" in run("--check", RECORD).stdout
    written = run("--write", record_file)
    assert written.returncode == 0 and record_file.read_bytes() == RECORD.read_bytes(), written
    record_file.write_text(RECORDED[:-1] + "0\n", encoding="utf-8")
    refused = run("--check", record_file)
    assert refused.returncode != 0 and f"{record_file}: line 60 differs" in refused.stderr, refused

    # A check must never overwrite the record that it is supposed to verify.
    before = record_file.read_bytes()
    for arguments in (("--check", record_file, "--write", record_file),
                      ("--write", record_file, "--check", record_file)):
        refused = run(*arguments)
        assert refused.returncode != 0 and "--write" in refused.stderr and "--check" in refused.stderr
        assert record_file.read_bytes() == before

    # A file far longer than a manifest or a record is refused without being read in full,
    # and the record that is checked against the long manifest keeps its bytes.
    with (work / "long.tsv").open("wb") as long:
        long.truncate(256 << 20)
    for arguments in (("--check", work / "long.tsv"), ("--manifest", work / "long.tsv", "--check", record_file)):
        refused = run(*arguments, limit=LONG_FILE_LIMIT)
        assert refused.returncode != 0 and "longer than 1048576 bytes" in refused.stderr, refused
        if record_file.read_bytes() != before:
            problems.append(f"{arguments[0]} for a file far too long: the record was written")

    # A manifest that the configuration refuses gives no file and no record.
    record_file.unlink()
    version_2 = SMALL_TEXT.replace("version=3", "version=2")
    refusals = ((version_2, "model_configuration.py: header: version is not 3"),
                (SMALL_TEXT.replace("256\t0\t1024\tpayload", "256\t0\t1020\tpayload", 1),
                 "model_configuration.py: output_norm.weight: invalid byte count"),
                (SMALL_TEXT.replace("5:feca88b3", "5:feca88b4"), "the architecture is not qwen3"))
    for text, message in refusals:
        assert text != SMALL_TEXT
        manifest.write_text(text, encoding="utf-8")
        refused = run("--manifest", manifest, "--write", record_file)
        assert refused.returncode != 0 and message in refused.stderr, refused
        assert not record_file.exists(), message

    # Each file is opened once. A manifest replaced once opened is answered as its first
    # version; a record replaced by an altered one is still found identical.
    for what, first_text, second_text, expected in (
            ("version 2 replaced by the small manifest", version_2, SMALL_TEXT, refusals[0][1]),
            ("the small manifest replaced by version 2", SMALL_TEXT, version_2, recorded)):
        found, opened = opened_once(manifest, first_text, second_text, lambda: model_weights.lines(manifest))
        if found != expected or opened != 1:
            problems.append(f"{what}: opened {opened} times, answered: {str(found)[:80]}")
    real_arguments = sys.argv
    sys.argv = ["model_weights.py", "--check", str(record_file)]
    try:
        found, opened = opened_once(record_file, RECORDED, RECORDED[:-1] + "0\n", model_weights.main)
    finally:
        sys.argv = real_arguments
    if found is not None or opened != 1:
        problems.append(f"a record replaced once opened: opened {opened} times, answered: {found}")

assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"model_weights.py: the record reproduced and written again; {counts[0]} files cut, {counts[1]} "
      f"scales and gains that are no number and {counts[2]} orders of two faults refused, each by "
      f"naming the tensor; {counts[3]} finite extremes read; {counts[4]} wrong values of the mirrors "
      f"refused by the exact checks; {counts[5]} wrong draws and altered records refused; "
      f"{len(refusals)} manifests refused by the configuration first, 2 overlong files refused; "
      f"the manifest and the record opened once each; {ceilings[0]} models at the ceiling of "
      f"{CEILING} values, under it and over it, the models over it refused before their file is started, "
      f"one model at the ceiling recorded whole, {ceilings[1]} commands for the pinned model "
      f"and for a larger one refused under {PINNED_LIMIT} MiB with nothing written.")
