"""block_reference.py records the values of three files and refuses every other file.

The files of BitGPU are not in the repository: the cases write files of their own, with
the lengths that the pinned configuration gives, and give the script their SHA-256. Each
line of the record is computed again here another way. Then a file is cut, lengthened,
altered in its last byte, given a token outside the vocabulary or a value that is no
number, and the script must refuse it and write nothing. The command is then run in
this process with the SHA-256 of these files: what it writes, each altered record that
a check refuses, and each file opened once. The committed record is held to what it
says of itself; with the folder of BitGPU in TACOSGPU_BITGPU_FORWARD, it is also built
again.
"""
import hashlib
import math
import os
import struct
import subprocess
import sys
from contextlib import redirect_stdout
from fractions import Fraction
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import block_reference  # noqa: E402
from operator_float32 import uniform  # noqa: E402

RECORD = SCRIPTS.parent / "fixtures" / "bonsai-1.7b" / "first_block.tsv"
PREFIX = "block_reference.py: "
VARIABLE = "TACOSGPU_BITGPU_FORWARD"
TOKENS, WIDTH, VOCABULARY = 12, 2048, 151_669
IDS, LOOKUP, STATES = "ids.i32.bin", "embed.bin", "layer0.bin"
LENGTHS = {IDS: 4 * TOKENS, LOOKUP: 4 * TOKENS * WIDTH, STATES: 4 * TOKENS * WIDTH}
# The address space of a script that is given a file far too long, in MiB.
LONG_FILE_LIMIT = 96
problems = []


def answer(action, *arguments):
    """What a function of the script gives, or the text of its refusal."""
    try:
        return action(*arguments)
    except SystemExit as refused:
        return str(refused.code)


def must_start(what, found, start):
    if not (isinstance(found, str) and found.startswith(PREFIX + start)):
        problems.append(f"{what}: expected a refusal that starts with `{start}`, got: {str(found)[:160]}")


def run(*arguments, limit=None):
    def limit_memory():
        import resource
        resource.setrlimit(resource.RLIMIT_AS, (limit << 20, limit << 20))

    command = [sys.executable, str(SCRIPTS / "block_reference.py"), *map(str, arguments)]
    return subprocess.run(command, capture_output=True, text=True, preexec_fn=limit_memory if limit else None)


def written(work, name, contents):
    """A folder that holds the three files, and the SHA-256 of each."""
    folder = work / name
    folder.mkdir()
    for file, content in contents.items():
        (folder / file).write_bytes(content)
    return folder, {file: hashlib.sha256(content).hexdigest() for file, content in contents.items()}


def words_of(content):
    return struct.unpack(f"<{len(content) // 4}I", content)


def expected(contents, pinned):
    """The lines of the record, from the bytes alone: no function of the script."""
    tokens = struct.unpack(f"<{TOKENS}i", contents[IDS])
    out = ["source\t" + "\t".join(block_reference.SOURCE)]
    out += [f"file\t{name}\tbytes={LENGTHS[name]}\tsha256:{pinned[name]}" for name in (IDS, LOOKUP, STATES)]
    out.append(f"text\ttokens={','.join(map(str, tokens))}\tpositions=0,1,2,3,4,5,6,7,8,9,10,11")
    lookup, states = words_of(contents[LOOKUP]), words_of(contents[STATES])
    for place, token in enumerate(tokens):
        print_ = 0xCBF29CE484222325
        for word in lookup[place * WIDTH:(place + 1) * WIDTH]:
            print_ = ((print_ ^ word) * 0x100000001B3) % (1 << 64)
        row = states[place * WIDTH:(place + 1) * WIDTH]
        values = struct.unpack(f"<{WIDTH}f", contents[STATES][4 * place * WIDTH:4 * (place + 1) * WIDTH])
        # The sum of the squares on fractions: no rounding before the square root.
        squares = sum(Fraction(x) * Fraction(x) for x in values)
        size = struct.unpack("<I", struct.pack("<f", math.sqrt(squares)))[0]
        probes = ",".join(f"{word:08x}" for word in row[::32])
        out.append(f"row\ttoken={token}\tposition={place}\tlookup=fnv:{print_:016x}\tsize={size:08x}\t{probes}")
    return out


def floats(values):
    return struct.pack(f"<{len(values)}f", *values)


def command(pinned, *arguments, opened=None, replaced=None):
    """What the command answers and prints, in this process, with the SHA-256 of files
    written here. `opened` counts the openings of each file; `replaced` is a file and
    the one that takes its place as soon as it is opened."""
    real, real_arguments, real_open = block_reference.SHA256, sys.argv, Path.open

    def counted(self, *given, **named):
        stream = real_open(self, *given, **named)
        opened[self] = opened.get(self, 0) + 1
        if replaced and self == replaced[0] and opened[self] == 1:
            os.replace(replaced[1], self)
        return stream

    block_reference.SHA256, sys.argv = pinned, ["block_reference.py", *map(str, arguments)]
    if opened is not None:
        Path.open = counted
    try:
        with redirect_stdout(StringIO()) as said:
            found = answer(block_reference.main)
        return found, said.getvalue()
    finally:
        block_reference.SHA256, sys.argv, Path.open = real, real_arguments, real_open


def command_cases(work, folder, pinned, lines):
    """The command on files written here: the record that it writes, byte for byte; a
    check that takes it, with other comments too; each altered record refused, and
    never written; each file opened once."""
    record, text = work / "own.tsv", "\n".join(block_reference.HEADER + lines) + "\n"
    found, said = command(pinned, "--from", folder, "--write", record)
    if found is not None or record.read_bytes() != text.encode("utf-8") or "17 lines written" not in said:
        problems.append(f"the record written from files written here: {found}, {said}")

    def other_line(line):
        return line[:-1] + ("1" if line.endswith("0") else "0")

    records = [("the record", text, None), ("the record with other comments", "# another\n" + "\n".join(lines) + "\n", None),
               ("a record one line short", "\n".join(lines[:-1]) + "\n", "16 lines, computed 17"),
               ("a record one line longer", "\n".join(lines + lines[-1:]) + "\n", "18 lines, computed 17"),
               ("a record with two lines exchanged", "\n".join(lines[:5] + [lines[6], lines[5]] + lines[7:]) + "\n",
                "line 6 differs: ")]
    records += [(f"line {number} altered", "\n".join(other_line(line) if theirs is line else theirs for theirs in lines) + "\n",
                 f"line {number} differs: ") for number, line in enumerate(lines, start=1)]
    for what, given, expected in records:
        record.write_text(given, encoding="utf-8")
        found, said = command(pinned, "--from", folder, "--check", record)
        right = (found is None and "17 lines identical" in said) if expected is None else (
            str(found).startswith(f"{PREFIX}{record}: {expected}") and not said)
        if not right or record.read_text(encoding="utf-8") != given:
            problems.append(f"a check of {what}: {found}, {said}")
    # Each file is opened once: a record replaced by an altered one as soon as it is
    # opened is still found identical.
    record.write_text(text, encoding="utf-8")
    (work / "replacement.tsv").write_text(text[:-2] + other_line(text[-2:-1]) + "\n", encoding="utf-8")
    opened = {}
    found, _ = command(pinned, "--from", folder, "--check", record, opened=opened, replaced=(record, work / "replacement.tsv"))
    once = {record: 1, block_reference.CONFIGURATION: 1, **{folder / name: 1 for name in (IDS, LOOKUP, STATES)}}
    if found is not None or opened != once:
        problems.append(f"a record replaced once opened: {found}; opened {sorted(map(str, opened.items()))}")
    return len(records) - 2


def committed_record_cases():
    """What the committed record says of itself, and, with the files, what they give."""
    recorded = [line for line in RECORD.read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    kinds = [line.split("\t")[0] for line in recorded]
    assert kinds == ["source"] + ["file"] * 3 + ["text"] + ["row"] * TOKENS, kinds
    assert recorded[0] == "source\t" + "\t".join(block_reference.SOURCE)
    assert recorded[1:4] == [f"file\t{name}\tbytes={LENGTHS[name]}\tsha256:{block_reference.SHA256[name]}"
                             for name in (IDS, LOOKUP, STATES)]
    tokens = recorded[4].split("\t")[1].split("=")[1].split(",")
    for place, line in enumerate(recorded[5:]):
        token, position, lookup, size, probes = line.split("\t")[1:]
        assert (token, position) == (f"token={tokens[place]}", f"position={place}"), line[:60]
        assert lookup.startswith("lookup=fnv:") and size.startswith("size=") and len(probes.split(",")) == WIDTH // 32
    folder = os.environ.get(VARIABLE)
    if not folder:
        return f"the committed record was not built again: {VARIABLE} names no folder"
    again = run("--from", folder, "--check", RECORD)
    if again.returncode != 0 or "17 lines identical" not in again.stdout:
        problems.append(f"the committed record, built again from {folder}: {again.stderr.strip()[-200:]}")
    return "the committed record built again from the files of BitGPU"


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    tokens = [785, 0, VOCABULARY - 1, 9625, 374, 12095, 13, 576, 6722, 315, 6323, 374]
    right = {IDS: struct.pack(f"<{TOKENS}i", *tokens),
             LOOKUP: floats(uniform(TOKENS * WIDTH, 0x51, -0.5, 0.5)),
             STATES: floats(uniform(TOKENS * WIDTH, 0x52, -40.0, 40.0))}
    folder, pinned = written(work, "right", right)
    found = answer(block_reference.lines, folder, pinned)
    if found != expected(right, pinned):
        problems.append(f"the lines of files written here: {str(found)[:200]}")
    assert len(expected(right, pinned)) == 17

    # Each file cut, lengthened or altered in its last byte: its SHA-256 stays the pinned one.
    cases = 0
    for name in (IDS, LOOKUP, STATES):
        content = right[name]
        for what, other, start in (("one byte short", content[:-1], f"{{path}}: not {LENGTHS[name]} bytes"),
                                   ("one byte longer", content + b"\0", f"{{path}}: not {LENGTHS[name]} bytes"),
                                   ("empty", b"", f"{{path}}: not {LENGTHS[name]} bytes"),
                                   ("altered in its last byte", content[:-1] + bytes([content[-1] ^ 1]),
                                    "{path}: SHA-256 ")):
            cases += 1
            other_folder, _ = written(work, f"case{cases}", {**right, name: other})
            must_start(f"{name} {what}", answer(block_reference.lines, other_folder, pinned),
                       start.format(path=other_folder / name))
        cases += 1
        other_folder, _ = written(work, f"case{cases}", {file: content for file, content in right.items() if file != name})
        must_start(f"no {name}", answer(block_reference.lines, other_folder, pinned), f"{other_folder / name}: no such file")

    # What only the values say, in the last token: the SHA-256 given is the one of the file.
    values = [(IDS, struct.pack("<i", -1), "a token is not in a vocabulary of 151669"),
              (IDS, struct.pack("<i", VOCABULARY), "a token is not in a vocabulary of 151669")]
    values += [(name, struct.pack("<I", word), "token 11: a value is infinite or not a number")
               for name in (LOOKUP, STATES) for word in (0x7F800000, 0xFF800000, 0x7FC00000)]
    for name, last, start in values:
        cases += 1
        end = len(right[name]) - 4
        other_folder, other_pinned = written(work, f"case{cases}", {**right, name: right[name][:end] + last})
        must_start(f"{name} ending with {last.hex()}", answer(block_reference.lines, other_folder, other_pinned), start)

    # Through the command, the SHA-256 are those of the files of BitGPU: files written
    # here are refused, nothing is written, and a record that is checked keeps its bytes.
    target, copy = work / "written.tsv", work / "copy.tsv"
    copy.write_bytes(RECORD.read_bytes())
    with (work / "long.tsv").open("wb") as long:
        long.truncate(256 << 20)
    long_folder, _ = written(work, "long", {IDS: right[IDS], LOOKUP: right[LOOKUP]})
    with (long_folder / STATES).open("wb") as long:
        long.truncate(256 << 20)
    commands = ((("--from", folder, "--write", target), "SHA-256", None),
                (("--from", folder, "--check", copy), "SHA-256", None),
                (("--from", folder, "--check", copy, "--write", target), "not allowed with argument", None),
                (("--write", target), "the following arguments are required: --from", None),
                (("--from", folder), "one of the arguments --write --check is required", None),
                (("--from", folder, "--check", work / "long.tsv"), "longer than 1048576 bytes", LONG_FILE_LIMIT),
                (("--from", long_folder, "--write", target), "SHA-256", LONG_FILE_LIMIT))
    for arguments, message, limit in commands:
        refused = run(*arguments, limit=limit)
        if refused.returncode == 0 or message not in refused.stderr or refused.stdout:
            problems.append(f"{arguments[2:]}: exit {refused.returncode}, {refused.stderr.strip()[-160:]}")
        if target.exists() or copy.read_bytes() != RECORD.read_bytes():
            problems.append(f"{arguments[2:]}: a file was written")
    # The first file that is read refuses the folder: the long one after it is not opened.
    last = run("--from", long_folder, "--write", target, limit=LONG_FILE_LIMIT).stderr
    if f"{long_folder / IDS}: SHA-256 " not in last:
        problems.append(f"a folder with a file far too long: {last.strip()[-160:]}")
    # With its own SHA-256 pinned, the file far too long is refused for its length, under
    # the limit: no more than its expected length is read, plus one byte.
    code = ("import sys; sys.path.insert(0, sys.argv[1]); from pathlib import Path; import block_reference; "
            "import ast; block_reference.lines(Path(sys.argv[2]), ast.literal_eval(sys.argv[3]))")

    def limit_memory():
        import resource
        resource.setrlimit(resource.RLIMIT_AS, (LONG_FILE_LIMIT << 20, LONG_FILE_LIMIT << 20))

    bounded = subprocess.run([sys.executable, "-c", code, str(SCRIPTS), str(long_folder), repr(pinned)],
                             capture_output=True, text=True, preexec_fn=limit_memory)
    if bounded.returncode == 0 or bounded.stderr.strip() != f"{PREFIX}{long_folder / STATES}: not {LENGTHS[STATES]} bytes":
        problems.append(f"a file far too long under {LONG_FILE_LIMIT} MiB: {bounded.stderr.strip()[-160:]}")
    altered = command_cases(work, folder, pinned, expected(right, pinned))
    said = committed_record_cases()

assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"block_reference.py: the 17 lines of files written here are those computed another way; {cases} files "
      f"cut, lengthened, altered, missing or holding what is no token or no number refused; {len(commands)} "
      f"commands refused with nothing written; a file far too long refused under {LONG_FILE_LIMIT} MiB; the "
      f"command writes the record of these files byte for byte, takes it back, refuses {altered} altered "
      f"records and opens each file once; {said}.")
