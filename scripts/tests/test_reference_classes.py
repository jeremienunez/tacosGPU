"""reference_classes.py records the classes of a table and refuses a table it cannot read.

No llama.cpp: the tests write a small source file in the layout of the real one. The
pinned length and SHA-256 are tried through the command line, which takes no other.
"""
import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(SCRIPTS))
import reference_classes  # noqa: E402
from reference_record import read_lines  # noqa: E402

RECORD = SCRIPTS.parent / "fixtures" / "tokenizer" / "character_classes.tsv"
FLAGS = ["{0x000000, 0x0080},", "{0x000030, 0x0002},", "{0x00003A, 0x0020},", "{0x000041, 0x0204},",
         "{0x00005B, 0x0020},", "{0x0000AA, 0x0004},", "{0x0000AB, 0x0001},", "{0x110000, 0x0000},"]
SPACES = ["0x000009,", "0x00000A,", "0x000020,", "0x003000,"]
failures, cases = [], []


def source(flags=FLAGS, spaces=SPACES, between="\n"):
    return ("// a comment\nconst std::initializer_list<std::pair<uint32_t, uint16_t>> unicode_ranges_flags = {  // start, flags\n"
            + "\n".join(flags) + "\n};\n" + between
            + "const std::unordered_set<uint32_t> unicode_set_whitespace = {\n" + "\n".join(spaces) + "\n};\n")


def lines_of(text, folder):
    """The lines that the script finds in a source file made of this text."""
    content = text.encode("utf-8")
    (folder / "src").mkdir(exist_ok=True)
    (folder / "src" / "unicode-data.cpp").write_bytes(content)
    return reference_classes.lines(folder, pinned=(len(content), hashlib.sha256(content).hexdigest()))


def refused(what, action, words):
    cases.append(what)
    try:
        action()
    except SystemExit as stopped:
        if words not in str(stopped.code):
            failures.append(f"{what}: stopped with {stopped.code!r}, not with `{words}`")
    else:
        failures.append(f"{what}: accepted")


def run(*arguments):
    return subprocess.run([sys.executable, "-B", str(SCRIPTS / "reference_classes.py"), *map(str, arguments)],
                          capture_output=True, text=True)


def refused_run(what, done, words, absent):
    cases.append(what)
    if done.returncode == 0 or words not in done.stderr:
        failures.append(f"{what}: not refused with `{words}`: {done.returncode} {done.stderr[-300:]!r}")
    if absent.exists():
        failures.append(f"{what}: {absent.name} was written")


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    found = lines_of(source(), work)
    content = source().encode("utf-8")
    assert found == [
        "source\tggml-org/llama.cpp\t868803eb50d0c014f8c68a6ab94a877e90920416\tsrc/unicode-data.cpp"
        f"\tbytes={len(content)}\tsha256:{hashlib.sha256(content).hexdigest()}",
        "count\tletter\truns=2\tpoints=27", "count\tnumber\truns=1\tpoints=10", "count\tspace\truns=3\tpoints=4",
        "letter\t0041\t005A", "letter\t00AA\t00AA", "number\t0030\t0039",
        "space\t0009\t000A", "space\t0020\t0020", "space\t3000\t3000"], found

    def changed(place, entry, flags=True):
        entries = list(FLAGS if flags else SPACES)
        entries[place:place + 1] = entry
        return lambda: lines_of(source(flags=entries) if flags else source(spaces=entries), work)

    for what, action, words in [
            ("an entry in lower case", changed(6, ["{0x0000ab, 0x0001},"]), "not an entry of the table"),
            ("an entry with a comment", changed(6, ["{0x0000AB, 0x0001}, // note"]), "not an entry of the table"),
            ("an empty line in the table", changed(6, ["", FLAGS[6]]), "not an entry of the table"),
            ("runs out of order", changed(6, ["{0x0000A9, 0x0001},"]), "the runs are not in order"),
            ("a run twice", changed(6, [FLAGS[5]]), "the runs are not in order"),
            ("no run at zero", changed(0, []), "does not go from 0"),
            ("no end of the code points", changed(7, []), "does not go from 0"),
            ("an end with flags", changed(7, ["{0x110000, 0x0001},"]), "does not go from 0"),
            ("a run past the end", changed(7, [FLAGS[7], "{0x110001, 0x0000},"]), "does not go from 0"),
            ("two categories", changed(6, ["{0x0000AB, 0x0006},"]), "the run at 00AB has not one category"),
            ("no category", changed(6, ["{0x0000AB, 0x0100},"]), "the run at 00AB has not one category"),
            ("a white space that is no code point", changed(3, ["0x110000,"], False), "not code points in order"),
            ("white spaces out of order", changed(3, ["0x000020,"], False), "not code points in order"),
            ("a white space written otherwise", changed(3, ["0x3000,"], False), "not a white space of the set"),
            ("no white space", lambda: lines_of(source().replace("\n".join(SPACES) + "\n", ""), work),
             "not code points in order"),
            ("no run", lambda: lines_of(source().replace("\n".join(FLAGS) + "\n", ""), work), "does not go from 0"),
            ("a white space that is a letter", changed(3, ["0x0000AA,"], False), "a white space is a letter or a number"),
            ("a white space that is a number", changed(3, ["0x000039,"], False), "a white space is a letter or a number"),
            ("no table of flags", lambda: lines_of(source().replace("unicode_ranges_flags", "ranges"), work),
             "no single table unicode_ranges_flags"),
            ("two tables of white spaces", lambda: lines_of(source() + source().split("\n\n")[1], work),
             "no single table unicode_set_whitespace"),
            ("a table that is not closed", lambda: lines_of(source().replace("\n};\n", "\n"), work),
             "is not closed"),
            ("a file that is no text", lambda: (
                (work / "src" / "unicode-data.cpp").write_bytes(b"\xff"),
                reference_classes.lines(work, pinned=(1, hashlib.sha256(b"\xff").hexdigest()))), "not a text file")]:
        refused(what, action, words)

    # The command line takes the pinned file alone.
    target = work / "classes.tsv"
    data = work / "src" / "unicode-data.cpp"
    data.write_bytes(source().encode("utf-8"))
    refused_run("another length", run("--from", work, "--write", target), "not 312975 bytes", target)
    data.write_bytes(b"/" * reference_classes.LENGTH)
    refused_run("another content", run("--from", work, "--write", target), "SHA-256", target)
    data.write_bytes(b"/" * (reference_classes.LENGTH + 1))
    refused_run("a longer file", run("--from", work, "--write", target), "longer than 312975 bytes", target)
    data.unlink()
    refused_run("no file", run("--from", work, "--write", target), "no such file", target)
    refused_run("no record", run("--from", work, "--check", target), "classes.tsv: no such file", target)
    refused_run("both actions", run("--from", work, "--write", target, "--check", RECORD), "not allowed with", target)
    refused_run("no action", run("--from", work), "one of the arguments --write --check is required", target)
    refused_run("no source", run("--write", target), "--from", target)

# The committed record names the file that the script pins.
first = read_lines("test", RECORD)[0].split("\t")
assert first == ["source", *reference_classes.SOURCE, f"bytes={reference_classes.LENGTH}",
                 f"sha256:{reference_classes.SHA256}"], first

assert not failures, "\n" + "\n".join(failures)
print(f"reference_classes.py: a small table is recorded, and {len(cases)} other cases are refused.")
