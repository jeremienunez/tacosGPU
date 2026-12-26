"""model_session.py reproduces the record of the two texts and refuses what contradicts it.

No model file: the script builds the file of the small model in memory. The cases hold
the count of a cache against the committed plan of the pinned model, tie the first token
of the record to the record of the block, give each control of the script what it must
refuse, alter the record, and run the whole script once. The steps of a block and their
exact checks have their own cases in test_model_block.py: here the mirrors are run once
without their checks, to see that the lines do not depend on them.
"""
import os
import subprocess
import sys
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))

import block_exact  # noqa: E402
import block_mirror  # noqa: E402
import model_block  # noqa: E402
import model_session  # noqa: E402
import model_weights  # noqa: E402
from model_memory import read_lines  # noqa: E402
from operator_mirror import Refused  # noqa: E402

FIXTURES = SCRIPTS.parent / "fixtures"
RECORD = FIXTURES / "session" / "small_session.tsv"
BLOCK_RECORD = FIXTURES / "block" / "small_block.tsv"
WEIGHTS_RECORD = FIXTURES / "weights" / "small_weights.tsv"
BONSAI = FIXTURES / "bonsai-1.7b" / "reference_directory.tsv"
PINNED_RECORD = FIXTURES / "bonsai-1.7b" / "configuration.tsv"
PINNED_PLAN = FIXTURES / "bonsai-1.7b" / "memory_plan.tsv"
RECORDED = RECORD.read_text(encoding="utf-8")
PREFIX = "model_session.py: "
LINES = 27
# The address space of a script run under a limit, in MiB.
LONG_FILE_LIMIT = 96
DISTANCES = ("Largest distances: add 0.500, mix 0.588, product 0.425, rms_norm 2.725, rotate 0.610, score 0.301, "
             "softmax 0.304, swiglu 2.282.")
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

    return subprocess.run([sys.executable, str(SCRIPTS / "model_session.py"), *map(str, arguments)],
                          capture_output=True, text=True, preexec_fn=limit_memory if limit else None)


def with_patches(patches, action, *arguments):
    """What an action answers while some functions of some modules are replaced."""
    real = [(module, name, getattr(module, name)) for module, name, _ in patches]
    for module, name, replacement in patches:
        setattr(module, name, replacement)
    try:
        return answer(action, *arguments)
    finally:
        for module, name, function in real:
            setattr(module, name, function)


def cache_cases():
    """The count of a cache: 512 values per token for the small model; for the pinned
    model, four times the count is each 32-bit figure of the committed plan, which
    another script wrote from the manifest. A context of zero or past the trained one
    is refused."""
    small = model_session.counts_of(read_lines(FIXTURES / "configuration" / "small_model.tsv"))
    for context, values in ((1, 512), (3, 1_536), (4_096, 2_097_152)):
        must(f"the cache of the small model for {context} tokens", model_session.cache_values(small, context), values)
    must("the lines of the cache", model_session.cache_lines(small),
         ["cache\tcontext=1\tvalues=512", "cache\tcontext=3\tvalues=1536", "cache\tcontext=4096\tvalues=2097152"])
    for context in (0, -1, 4_097):
        must(f"a context of {context} for the small model", answer(model_session.cache_values, small, context),
             f"{PREFIX}a context of {context} is not between 1 and 4096")
    pinned = model_session.counts_of(read_lines(PINNED_RECORD))
    must("one token of the pinned model", model_session.cache_values(pinned, 1), 57_344)
    planned = [line.split("\t")[2:] for line in read_lines(PINNED_PLAN) if line.startswith("kv\tF32\t")]
    assert [context for context, _ in planned] == ["512", "2048", "32768"], planned
    for context, stored in planned:
        must(f"the cache of the pinned model for {context} tokens, in bytes",
             4 * model_session.cache_values(pinned, int(context)), int(stored))
    must("a context past the trained one for the pinned model", answer(model_session.cache_values, pinned, 32_769),
         f"{PREFIX}a context of 32769 is not between 1 and 32768")
    return 3 + len(planned) + 1, 4


def tie_case(recorded):
    """The first token of text a is the first token of the record of the block, at the
    same position and seeing nothing: the same words in both records."""
    block = [line.split("\t") for line in read_lines(BLOCK_RECORD) if line.startswith(("step\t", "scores\t"))]
    theirs = [fields for fields in block if fields[1:3] == ["token=4", "position=0"] or fields[2:4] == ["token=4", "position=0"]]
    ours = [line.split("\t") for line in recorded
            if line.startswith(("step\ttext=a\tplace=0\t", "scores\ttext=a\tplace=0\t"))]
    assert [fields[0] for fields in ours] == [fields[0] for fields in theirs] == ["step", "step", "scores"], (ours, theirs)
    assert [fields[3] for fields in ours[:2]] == [fields[1] for fields in theirs[:2]] == ["block=0", "block=1"]
    # After the fields that say where a line is: three fingerprints, or five scores.
    for mine, other, first, second in ((ours[0], theirs[0], 5, 5), (ours[1], theirs[1], 5, 5), (ours[2], theirs[2], 4, 3)):
        must(f"the first token of text a, {' '.join(mine[:first])}", mine[first:], other[second:])
        assert len(mine[first:]) == (3 if mine[0] == "step" else 1), mine


def told_apart_cases():
    """Each control of `told_apart`, alone: two states or two keys of the same values;
    a value that is the row of another where it must not be; two values of the same
    token in the first block that are not the same row."""
    def step(block, token, state, key, value):
        return (block, token, [state], [key], [value])

    good = [step(0, 0, 1.0, 2.0, 3.0), step(1, 0, 4.0, 5.0, 6.0), step(0, 1, 7.0, 8.0, 9.0),
            step(1, 1, 10.0, 11.0, 12.0), step(0, 0, 13.0, 14.0, 3.0), step(1, 0, 15.0, 16.0, 17.0)]
    must("results that are told apart", answer(model_session.told_apart, good), None)
    cases = (
        ("the last state is the first", good[:-1] + [step(1, 0, 1.0, 16.0, 17.0)], "two states hold the same values"),
        ("the last key is the first", good[:-1] + [step(1, 0, 15.0, 2.0, 17.0)], "two keys hold the same values"),
        ("in the second block, the two values of a token are one row", good[:-1] + [step(1, 0, 15.0, 16.0, 6.0)],
         "the values of tokens 0 and 0 in blocks 1 and 1: the same row"),
        ("in the first block, the values of two tokens are one row", good[:2] + [step(0, 1, 7.0, 8.0, 3.0)],
         "the values of tokens 0 and 1 in blocks 0 and 0: the same row"),
        ("a value of the second block is one of the first", good[:1] + [step(1, 0, 4.0, 5.0, 3.0)],
         "the values of tokens 0 and 0 in blocks 0 and 1: the same row"),
        ("in the first block, the two values of a token differ", good[:4] + [step(0, 0, 13.0, 14.0, 3.5)],
         "the values of tokens 0 and 0 in blocks 0 and 0: not the same row"),
    )
    for what, results, message in cases:
        must(what, answer(model_session.told_apart, results), PREFIX + message)
    return len(cases)


def script_cases(recorded):
    """The mirrors without their exact checks write the same lines. Then what `lines`
    refuses: a token outside the vocabulary, a text without a token, two texts of one
    name, a step that the mirror refuses, results that are not told apart."""
    built = model_weights.small_model(model_block.MANIFEST)
    unchecked = [(model_weights, "small_model", lambda manifest: built),
                 (block_exact, "check_step", lambda *arguments: {}),
                 (block_exact, "check_scores", lambda *arguments: {})]
    fresh, measured = with_patches(unchecked, model_session.lines)
    must("the lines of the mirrors alone", fresh, recorded)
    must("the distances of the mirrors alone", measured, {})

    def refusing(*arguments):
        raise Refused("NonFiniteOutput")

    real_step, calls = block_mirror.step, []

    def blind(own, figures, position, state, keys, values):
        # A step that sees no token before its own.
        calls.append(position)
        return real_step(own, figures, position, state, [], [])

    short = (("b", (1, 3, 1)),)
    cases = (
        ("a token outside the vocabulary", unchecked, (("a", (4, 5)),), "text a: a token is not one of 5"),
        ("a negative token", unchecked, (("a", (-1,)),), "text a: a token is not one of 5"),
        ("a text without a token", unchecked, (("a", ()),), "text a: no token"),
        ("two texts of one name", unchecked, (("a", (4,)), ("a", (0,))), "two texts have the same name"),
        ("a step that the mirror refuses", unchecked + [(block_mirror, "step", refusing)], short,
         "a step of the small model is refused: NonFiniteOutput"),
        ("a text whose tokens see nothing", unchecked + [(block_mirror, "step", blind)], short,
         "two states hold the same values"),
    )
    for what, patches, texts, message in cases:
        must(what, with_patches(patches, model_session.lines, texts), PREFIX + message)
    assert calls == [0, 0, 1, 1, 2, 2], calls
    return len(cases)


def record_cases(work, fresh):
    """The record: each line held, read once and never written by a check."""
    recorded = [line for line in RECORDED.splitlines() if not line.startswith("#")]
    assert fresh == recorded
    if len(recorded) != LINES:
        problems.append(f"the record holds {len(recorded)} lines, not {LINES}")
    assert recorded[0] == read_lines(WEIGHTS_RECORD)[3], "the file is the one of the record of the weights"
    for number, line in enumerate(recorded, start=1):
        other = [line + "0" if theirs is line else theirs for theirs in recorded]
        found = model_weights.problem(recorded, other)
        if not (found and found.startswith(f"line {number} differs: ")):
            problems.append(f"line {number} altered: {found}")
    must("a record one line short", model_weights.problem(recorded, recorded[:-1]), f"{LINES - 1} lines, computed {LINES}")
    must("a record one line longer", model_weights.problem(recorded, recorded + recorded[-1:]),
         f"{LINES + 1} lines, computed {LINES}")

    # The command, with the lines already computed: a check compares and writes nothing.
    record, real_lines, real_arguments = work / "record.tsv", model_session.lines, sys.argv
    with (work / "long.tsv").open("wb") as long:
        long.truncate(256 << 20)
    model_session.lines = lambda: (fresh, {})
    try:
        for what, text, expected in (("the record", RECORDED, None),
                                     ("a record altered in its last line", RECORDED[:-1] + "0\n",
                                      f"{PREFIX}{record}: line {LINES} differs: ")):
            record.write_text(text, encoding="utf-8")
            sys.argv = ["model_session.py", "--check", str(record)]
            with redirect_stdout(StringIO()):
                found = answer(model_session.main)
            if (found is not None) if expected is None else not str(found).startswith(expected):
                problems.append(f"a check of {what}: {found}")
            if record.read_text(encoding="utf-8") != text:
                problems.append(f"a check of {what} wrote the record")
        # The record is opened once: replaced by an altered one as soon as it is opened,
        # it is still found identical.
        record.write_text(RECORDED, encoding="utf-8")
        (work / "replacement.tsv").write_text(RECORDED[:-1] + "0\n", encoding="utf-8")
        opened, real_open = [], Path.open

        def counted(self, *arguments, **named):
            stream = real_open(self, *arguments, **named)
            if self == record:
                opened.append(arguments)
                if len(opened) == 1:
                    os.replace(work / "replacement.tsv", record)
            return stream

        Path.open = counted
        try:
            with redirect_stdout(StringIO()):
                found = answer(model_session.main)
        finally:
            Path.open = real_open
        if found is not None or len(opened) != 1:
            problems.append(f"a record replaced once opened: opened {len(opened)} times, answered: {found}")
        # A file that cannot be a record is refused before anything is computed.
        computed = []
        model_session.lines = lambda: computed.append("lines") or (fresh, {})
        sys.argv = ["model_session.py", "--check", str(work / "long.tsv")]
        found = answer(model_session.main)
        if not (isinstance(found, str) and found.endswith("longer than 1048576 bytes")) or computed:
            problems.append(f"a check of a file far too long: computed {len(computed)} times, answered: {found}")
    finally:
        model_session.lines, sys.argv = real_lines, real_arguments

    # Without a computation: both actions at once, a manifest on the command line, and a
    # file far too long are refused at once, and the record keeps its bytes.
    before = record.read_bytes()
    commands = ((("--check", record, "--write", record), "not allowed with argument", None),
                (("--write", record, "--check", record), "not allowed with argument", None),
                (("--manifest", BONSAI, "--check", record), "unrecognized arguments: --manifest", None),
                (("--manifest", BONSAI, "--write", record), "unrecognized arguments: --manifest", None),
                (("--check", work / "long.tsv"), "longer than 1048576 bytes", LONG_FILE_LIMIT))
    for arguments, message, limit in commands:
        refused = run(*arguments, limit=limit)
        if refused.returncode == 0 or message not in refused.stderr or refused.stdout:
            problems.append(f"{arguments[0]} {arguments[2:3]}: exit {refused.returncode}, {refused.stderr.strip()[-120:]}")
        if record.read_bytes() != before:
            problems.append(f"{arguments[0]} {arguments[2:3]}: the record was written")
    return len(recorded) + 2, 2, len(commands)


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    committed = [line for line in RECORDED.splitlines() if not line.startswith("#")]
    counts = [cache_cases(), told_apart_cases(), script_cases(committed)]
    tie_case(committed)

    # The whole script, once: it writes the committed record again, byte for byte.
    written = run("--write", work / "written.tsv")
    assert written.returncode == 0, written
    must("what the script says once the record is written", written.stdout,
         f"Texts through the small model written: {LINES} lines. {DISTANCES}\n")
    if (work / "written.tsv").read_bytes() != RECORD.read_bytes():
        problems.append("the script does not write the committed record")
    fresh = [line for line in (work / "written.tsv").read_text(encoding="utf-8").splitlines() if not line.startswith("#")]
    counts.append(record_cases(work, fresh))

assert not problems, "\n".join([f"{len(problems)} problems"] + problems)
print(f"model_session.py: the record written again byte for byte; {counts[0][0]} counts of a cache as the "
      f"plan and the figures give them and {counts[0][1]} contexts refused; the first token of text a has the "
      f"words of the record of the block; {counts[1]} sets of results that are not told apart refused; the "
      f"mirrors without their checks write the same lines and {counts[2]} texts or steps give no record; "
      f"{counts[3][0]} altered records refused, {counts[3][1]} checks write nothing, the record opened once, "
      f"{counts[3][2]} commands refused at once.")
