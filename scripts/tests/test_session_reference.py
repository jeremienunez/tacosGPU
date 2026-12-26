"""session_reference.py records the values of two files and refuses every other file.

The files of BitGPU are not in the repository: the cases write files of their own, with
the lengths that the pinned configuration gives, and give the script their SHA-256. Each
line of the record is computed again here another way. Then a file is cut, lengthened,
altered in its last byte, given a token outside the vocabulary or a score that is no
number, or two high scores too close to be put in order, and the script must refuse it
and write nothing; two high scores exactly as far apart as it asks are taken. A vocabulary of six tokens gives lines that are written here by hand.
The command is then run in this process with the SHA-256 of these files: what it writes,
each altered record that a check refuses, and each file opened once. The committed
record is held to what it says of itself and to the record of the first block; with the
folder of BitGPU in TACOSGPU_BITGPU_FORWARD, it is also built again.
"""
import hashlib
import math
import os
import shutil
import struct
import subprocess
import sys
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import session_reference  # noqa: E402
from operator_float32 import uniform  # noqa: E402

FIXTURES = SCRIPTS.parent / "fixtures" / "bonsai-1.7b"
RECORD, FIRST_BLOCK = FIXTURES / "all_blocks.tsv", FIXTURES / "first_block.tsv"
PREFIX = "session_reference.py: "
VARIABLE = "TACOSGPU_BITGPU_FORWARD"
TOKENS, VOCABULARY, LINES = 12, 151_669, 16
IDS, SCORES = "ids.i32.bin", "logits.bin"
LENGTHS = {IDS: 4 * TOKENS, SCORES: 4 * TOKENS * VOCABULARY}
# The address space of a script that is given a file far too long, in MiB.
LONG_FILE_LIMIT = 96
# Where the cases put the seven highest scores of a row: the first and the last token,
# a token that the record probes, and four others. Two neighbours are 1/512 apart, which
# the script takes, but the last two, 1/2048 apart: the seventh is not looked at.
HIGH_TOKENS = (VOCABULARY - 1, 0, 2_048, 77, 150_001, 5, 1_023)
HIGH_SCORES = (20.0, 20.0 - 1 / 512, 20.0 - 2 / 512, 20.0 - 3 / 512, 20.0 - 4 / 512, 20.0 - 5 / 512,
               20.0 - 5 / 512 - 1 / 2048)
# The closest that two of the six highest scores may be, and the step between two 32-bit
# floats from 16 to 32: a gap one step under the first is the widest that is refused.
GAP, STEP = 1 / 1024, 2.0 ** -19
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

    command = [sys.executable, str(SCRIPTS / "session_reference.py"), *map(str, arguments)]
    return subprocess.run(command, capture_output=True, text=True, preexec_fn=limit_memory if limit else None)


def written(work, name, contents):
    """A folder that holds the files, and the SHA-256 of each."""
    folder = work / name
    folder.mkdir()
    for file, content in contents.items():
        (folder / file).write_bytes(content)
    return folder, {file: hashlib.sha256(content).hexdigest() for file, content in contents.items()}


def floats(values):
    return struct.pack(f"<{len(values)}f", *values)


def expected(contents, pinned, vocabulary=VOCABULARY):
    """The lines of the record, from the bytes alone: no function of the script. The
    highest scores are found one after the other, each the largest of those left; the
    squares are added as whole numbers, with no rounding before the square root."""
    tokens = struct.unpack(f"<{TOKENS}i", contents[IDS])
    out = ["source\t" + "\t".join(session_reference.SOURCE)]
    out += [f"file\t{name}\tbytes={len(contents[name])}\tsha256:{pinned[name]}" for name in (IDS, SCORES)]
    out.append(f"text\ttokens={','.join(map(str, tokens))}\tpositions=0,1,2,3,4,5,6,7,8,9,10,11")
    words = struct.unpack(f"<{TOKENS * vocabulary}I", contents[SCORES])
    values = struct.unpack(f"<{TOKENS * vocabulary}f", contents[SCORES])
    for place, token in enumerate(tokens):
        row, left = words[place * vocabulary:(place + 1) * vocabulary], {}
        for index in range(vocabulary):
            left[index] = values[place * vocabulary + index]
        top = []
        for _ in range(5):
            best = max(left, key=left.get)
            top.append(f"{best}:{row[best]:08x}")
            del left[best]
        squares = 0
        for value in values[place * vocabulary:(place + 1) * vocabulary]:
            numerator, denominator = value.as_integer_ratio()
            # A 32-bit float is a whole number over a power of two, 2^149 at most.
            squares += numerator * numerator * ((1 << 298) // (denominator * denominator))
        size = struct.unpack("<I", struct.pack("<f", math.sqrt(squares / (1 << 298))))[0]
        probes = ",".join(f"{word:08x}" for word in row[::1024])
        out.append(f"scores\ttoken={token}\tposition={place}\tsize={size:08x}\ttop={','.join(top)}\tevery=1024\t{probes}")
    return out


def command(pinned, *arguments, opened=None, replaced=None, lines=None):
    """What the command answers and prints, in this process, with the SHA-256 of files
    written here. `opened` counts the openings of each file; `replaced` is a file and
    the one that takes its place as soon as it is opened; `lines` stands for the lines
    of the files, when they were computed already."""
    real, real_arguments, real_open, real_lines = (session_reference.SHA256, sys.argv, Path.open,
                                                   session_reference.lines)

    def counted(self, *given, **named):
        stream = real_open(self, *given, **named)
        opened[self] = opened.get(self, 0) + 1
        if replaced and self == replaced[0] and opened[self] == 1:
            os.replace(replaced[1], self)
        return stream

    session_reference.SHA256, sys.argv = pinned, ["session_reference.py", *map(str, arguments)]
    if opened is not None:
        Path.open = counted
    if lines is not None:
        session_reference.lines = lambda folder: lines
    try:
        with redirect_stdout(StringIO()) as said:
            found = answer(session_reference.main)
        return found, said.getvalue()
    finally:
        session_reference.SHA256, sys.argv, Path.open, session_reference.lines = (real, real_arguments, real_open,
                                                                                real_lines)


def command_cases(work, folder, pinned, lines):
    """The command on files written here: the record that it writes, byte for byte; a
    check that takes it, with other comments too; each altered record refused, and
    never written; each file opened once."""
    record, text = work / "own.tsv", "\n".join(session_reference.HEADER + lines) + "\n"
    found, said = command(pinned, "--from", folder, "--write", record)
    if found is not None or record.read_bytes() != text.encode("utf-8") or f"{LINES} lines written" not in said:
        problems.append(f"the record written from files written here: {found}, {said}")

    def other_line(line):
        return line[:-1] + ("1" if line.endswith("0") else "0")

    records = [("the record", text, None), ("the record with other comments", "# another\n" + "\n".join(lines) + "\n", None),
               ("a record one line short", "\n".join(lines[:-1]) + "\n", f"{LINES - 1} lines, computed {LINES}"),
               ("a record one line longer", "\n".join(lines + lines[-1:]) + "\n", f"{LINES + 1} lines, computed {LINES}"),
               ("a record with two lines exchanged", "\n".join(lines[:4] + [lines[5], lines[4]] + lines[6:]) + "\n",
                "line 5 differs: ")]
    records += [(f"line {number} altered", "\n".join(other_line(line) if theirs is line else theirs for theirs in lines) + "\n",
                 f"line {number} differs: ") for number, line in enumerate(lines, start=1)]
    for place, (what, given, wanted) in enumerate(records):
        record.write_text(given, encoding="utf-8")
        # The files are read for the first three records; the lines that they give stand
        # for them after that.
        found, said = command(pinned, "--from", folder, "--check", record, lines=None if place < 3 else lines)
        right = (found is None and f"{LINES} lines identical" in said) if wanted is None else (
            str(found).startswith(f"{PREFIX}{record}: {wanted}") and not said)
        if not right or record.read_text(encoding="utf-8") != given:
            problems.append(f"a check of {what}: {found}, {said}")
    # Each file is opened once: a record replaced by an altered one as soon as it is
    # opened is still found identical.
    record.write_text(text, encoding="utf-8")
    (work / "replacement.tsv").write_text(text[:-2] + other_line(text[-2:-1]) + "\n", encoding="utf-8")
    opened = {}
    found, _ = command(pinned, "--from", folder, "--check", record, opened=opened, replaced=(record, work / "replacement.tsv"))
    once = {record: 1, session_reference.CONFIGURATION: 1, **{folder / name: 1 for name in (IDS, SCORES)}}
    if found is not None or opened != once:
        problems.append(f"a record replaced once opened: {found}; opened {sorted(map(str, opened.items()))}")
    return len(records) - 2


def small_vocabulary_cases(work):
    """A vocabulary of six tokens: the six scores of a row are its six highest, and the
    lines are written here by hand. Five tokens are too few."""
    def record_of(vocabulary):
        path = work / f"figures{vocabulary}.tsv"
        path.write_text(f"figures\tvocabulary={vocabulary}\n", encoding="utf-8")
        return path

    tokens = [5, 0, 1, 2, 3, 4, 5, 0, 1, 2, 3, 4]
    row = [1.0, -2.0, 0.5, 4.0, 3.0, 2.0]
    contents = {IDS: struct.pack(f"<{TOKENS}i", *tokens), SCORES: floats(row * TOKENS)}
    folder, pinned = written(work, "six", contents)
    real = session_reference.CONFIGURATION
    try:
        session_reference.CONFIGURATION = record_of(6)
        found = answer(session_reference.lines, folder, pinned)
        # The size: the square root of 1 + 4 + 1/4 + 16 + 9 + 4 = 34.25, rounded to 32 bits.
        by_hand = ("\tsize=40bb4673\ttop=3:40800000,4:40400000,5:40000000,0:3f800000,2:3f000000"
                   "\tevery=1024\t3f800000")
        wanted = [f"scores\ttoken={token}\tposition={place}{by_hand}" for place, token in enumerate(tokens)]
        if not isinstance(found, list) or found[4:] != wanted or found != expected(contents, pinned, 6):
            problems.append(f"a vocabulary of six tokens: {str(found)[-300:]}")
        assert struct.unpack("<I", struct.pack("<f", math.sqrt(34.25)))[0] == 0x40BB4673
        session_reference.CONFIGURATION = record_of(5)
        must_start("a vocabulary of five tokens", answer(session_reference.lines, folder, pinned),
                   "a vocabulary of 5 tokens has no 6 highest scores")
    finally:
        session_reference.CONFIGURATION = real


def committed_record_cases():
    """What the committed record says of itself and shares with the record of the first
    block, and, with the files, what they give."""
    recorded = [line for line in RECORD.read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    kinds = [line.split("\t")[0] for line in recorded]
    assert kinds == ["source"] + ["file"] * 2 + ["text"] + ["scores"] * TOKENS, kinds
    assert recorded[0] == "source\t" + "\t".join(session_reference.SOURCE)
    assert recorded[1:3] == [f"file\t{name}\tbytes={LENGTHS[name]}\tsha256:{session_reference.SHA256[name]}"
                             for name in (IDS, SCORES)]
    # The same tokens, from the same file at the same revision, as the record of the first block.
    first = [line for line in FIRST_BLOCK.read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    assert recorded[0] == first[0] and recorded[1] == first[1] and recorded[3] == first[4], "another text than the first block"
    tokens = recorded[3].split("\t")[1].split("=")[1].split(",")
    for place, line in enumerate(recorded[4:]):
        token, position, size, top, every, probes = line.split("\t")[1:]
        assert (token, position, every) == (f"token={tokens[place]}", f"position={place}", "every=1024"), line[:60]
        assert size.startswith("size=") and len(top[4:].split(",")) == 5 and top.startswith("top=")
        assert len(probes.split(",")) == 149, len(probes.split(","))
    folder = os.environ.get(VARIABLE)
    if not folder:
        return f"the committed record was not built again: {VARIABLE} names no folder"
    again = run("--from", folder, "--check", RECORD)
    if again.returncode != 0 or f"{LINES} lines identical" not in again.stdout:
        problems.append(f"the committed record, built again from {folder}: {again.stderr.strip()[-200:]}")
    return "the committed record built again from the files of BitGPU"


def scores_with(drawn, place, high_scores=HIGH_SCORES):
    """The drawn scores, with the highest scores of the row at `place` put by hand."""
    scores = list(drawn)
    for token, score in zip(HIGH_TOKENS, high_scores):
        scores[place * VOCABULARY + token] = score
    return scores


def refused_case(work, what, contents, start, pinned=None):
    """One folder of files that the script must refuse; the folder is removed after."""
    folder, own = written(work, "case", contents)
    must_start(what, answer(session_reference.lines, folder, own if pinned is None else pinned), start.format(folder=folder))
    shutil.rmtree(folder)
    return 1


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    tokens = [785, 0, VOCABULARY - 1, 9625, 374, 12095, 13, 576, 6722, 315, 6323, 374]
    drawn = uniform(TOKENS * VOCABULARY, 0x53, -10.0, 10.0)
    for place in range(TOKENS):
        drawn = scores_with(drawn, place)
    right = {IDS: struct.pack(f"<{TOKENS}i", *tokens), SCORES: floats(drawn)}
    folder, pinned = written(work, "right", right)
    found, wanted = answer(session_reference.lines, folder, pinned), expected(right, pinned)
    if found != wanted:
        problems.append(f"the lines of files written here: {str(found)[:200]}")
    assert len(wanted) == LINES
    assert "\ttop=151668:41a00000,0:419ffc00,2048:419ff800,77:419ff400,150001:419ff000\t" in wanted[-1], wanted[-1][:200]

    # Each file cut, lengthened or altered in its last byte: its SHA-256 stays the pinned one.
    cases = 0
    for name in (IDS, SCORES):
        content = right[name]
        for what, other, start in (("one byte short", content[:-1], f"not {LENGTHS[name]} bytes"),
                                   ("one byte longer", content + b"\0", f"not {LENGTHS[name]} bytes"),
                                   ("empty", b"", f"not {LENGTHS[name]} bytes"),
                                   ("altered in its last byte", content[:-1] + bytes([content[-1] ^ 1]), "SHA-256 ")):
            cases += refused_case(work, f"{name} {what}", {**right, name: other}, f"{{folder}}/{name}: {start}", pinned)
        missing = {file: content for file, content in right.items() if file != name}
        cases += refused_case(work, f"no {name}", missing, f"{{folder}}/{name}: no such file", pinned)

    # What only the values say, in the last token: the SHA-256 given is the one of the file.
    values = [(IDS, struct.pack("<i", -1), "a token is not in a vocabulary of 151669"),
              (IDS, struct.pack("<i", VOCABULARY), "a token is not in a vocabulary of 151669")]
    values += [(SCORES, struct.pack("<I", word), "token 11: a score is infinite or not a number")
               for word in (0x7F800000, 0xFF800000, 0x7FC00000)]
    for name, last, start in values:
        end = len(right[name]) - 4
        cases += refused_case(work, f"{name} ending with {last.hex()}", {**right, name: right[name][:end] + last}, start)
    # Two neighbours among the six highest scores of the last token, one step of a
    # 32-bit float closer than 1/1024, or equal: each of the five pairs alone, every
    # other pair 1/512 apart. Exactly 1/1024 apart, the pair is taken.
    assert session_reference.SMALLEST_GAP == GAP
    edges = 0
    for pair in range(5):
        for gap in (GAP, GAP - STEP, 0.0):
            high = [20.0]
            for place in range(1, 6):
                high.append(high[-1] - (gap if place == pair + 1 else 1 / 512))
            words = struct.unpack("<6f", floats(high))
            assert list(words) == high and words[pair] - words[pair + 1] == gap, high
            first, second = HIGH_TOKENS[pair], HIGH_TOKENS[pair + 1]
            if gap == 0.0:
                # Of two equal scores, the one of the lower token is found first.
                first, second = sorted((first, second))
            contents = {**right, SCORES: floats(scores_with(drawn, TOKENS - 1, high + [high[-1] - 1 / 2048]))}
            if gap == GAP:
                edge, own = written(work, "edge", contents)
                if answer(session_reference.lines, edge, own) != expected(contents, own):
                    problems.append(f"high scores {high}, two of them exactly 1/1024 apart: not the lines computed another way")
                shutil.rmtree(edge)
                edges += 1
                continue
            cases += refused_case(work, f"high scores {high}", contents,
                                  f"token 11: the scores of tokens {first} and {second}, among its 6 highest, "
                                  "are closer than 1/1024")
    small_vocabulary_cases(work)

    # Through the command, the SHA-256 are those of the files of BitGPU: files written
    # here are refused, nothing is written, and a record that is checked keeps its bytes.
    target, copy = work / "written.tsv", work / "copy.tsv"
    copy.write_bytes(RECORD.read_bytes())
    with (work / "long.tsv").open("wb") as long:
        long.truncate(256 << 20)
    long_folder, long_pinned = written(work, "long", {IDS: right[IDS]})
    with (long_folder / SCORES).open("wb") as long:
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
    # With the SHA-256 of its first file pinned, the file far too long is refused for
    # its length, under the limit: no more than its expected length is read, plus one byte.
    code = ("import sys; sys.path.insert(0, sys.argv[1]); from pathlib import Path; import session_reference; "
            "import ast; session_reference.lines(Path(sys.argv[2]), ast.literal_eval(sys.argv[3]))")

    def limit_memory():
        import resource
        resource.setrlimit(resource.RLIMIT_AS, (LONG_FILE_LIMIT << 20, LONG_FILE_LIMIT << 20))

    bounded = subprocess.run([sys.executable, "-c", code, str(SCRIPTS), str(long_folder), repr({**pinned, **long_pinned})],
                             capture_output=True, text=True, preexec_fn=limit_memory)
    if bounded.returncode == 0 or bounded.stderr.strip() != f"{PREFIX}{long_folder / SCORES}: not {LENGTHS[SCORES]} bytes":
        problems.append(f"a file far too long under {LONG_FILE_LIMIT} MiB: {bounded.stderr.strip()[-160:]}")
    altered = command_cases(work, folder, pinned, wanted)
    said = committed_record_cases()

assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"session_reference.py: the {LINES} lines of files written here are those computed another way; {cases} "
      f"files cut, lengthened, altered, missing, holding what is no token or no number, or with two high "
      f"scores too close refused, and {edges} with two high scores exactly 1/1024 apart taken; a vocabulary of six tokens gives the lines written by hand and one of five "
      f"is refused; {len(commands)} commands refused with nothing written; a file far too long refused under "
      f"{LONG_FILE_LIMIT} MiB; the command writes the record of these files byte for byte, takes it back, "
      f"refuses {altered} altered records and opens each file once; {said}.")
