"""tokenizer_table.py writes the two tables of a record and refuses what is not them.

The committed tables are checked where they are. Everything that writes, and every
refusal, works in a temporary folder on a copy of the record.
"""
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
ROOT = SCRIPTS.parent
RECORD = ROOT / "fixtures" / "tokenizer" / "character_classes.tsv"
FOLDER = ROOT / "crates" / "tacosgpu-core" / "src" / "tokenizer"
FILES = {"character_table.bin": 8328, "character_table_tiny.bin": 4473}
failures, cases = [], []


def run(*arguments):
    return subprocess.run([sys.executable, "-B", str(SCRIPTS / "tokenizer_table.py"), *map(str, arguments)],
                          capture_output=True, text=True)


def refused(what, done, words, empty=None):
    """Note a failure unless the run stopped with these words and left `empty` empty."""
    cases.append(what)
    if done.returncode == 0 or words not in done.stderr or "Traceback" in done.stderr:
        failures.append(f"{what}: not refused with `{words}`: {done.returncode} {done.stderr[-300:]!r}")
    if empty is not None and list(empty.iterdir()):
        failures.append(f"{what}: something was written")


def with_runs(lines, name, more):
    """The lines of a record with more runs in one class, in order and counted."""
    runs = sorted([tuple(int(point, 16) for point in line.split("\t")[1:]) for line in lines
                   if line.startswith(name + "\t")] + more)
    points = sum(last - first + 1 for first, last in runs)
    kept = [line for line in lines[:-1] if not line.startswith((name + "\t", f"count\t{name}\t"))]
    return kept + [f"count\t{name}\truns={len(runs)}\tpoints={points}"] + [
        f"{name}\t{first:04X}\t{last:04X}" for first, last in runs] + [""]


# The committed tables are those of the committed record, with the lengths that the
# Rust code states: no option, nothing written.
before = {file: (FOLDER / file).read_bytes() for file in FILES}
assert {file: len(content) for file, content in before.items()} == FILES
committed = run("--check")
assert committed.returncode == 0 and "2 files identical, 8328 and 4473 bytes." in committed.stdout, committed
assert {file: (FOLDER / file).read_bytes() for file in FILES} == before

with TemporaryDirectory() as temporary:
    work = Path(temporary)
    record, folder, blank = work / "record.tsv", work / "tables", work / "blank"
    folder.mkdir()
    blank.mkdir()
    kept = RECORD.read_bytes()
    record.write_bytes(kept)
    written = run("--write", "--record", record, "--folder", folder)
    assert written.returncode == 0 and "2 files written, 8328 and 4473 bytes." in written.stdout, written
    assert {file: (folder / file).read_bytes() for file in FILES} == before
    again = run("--check", "--record", record, "--folder", folder)
    assert again.returncode == 0 and "2 files identical" in again.stdout, again

    # A file that is not the table of the record: each table in turn, the other one right.
    for file in FILES:
        path, whole = folder / file, before[file]
        last = bytes([whole[-1] ^ 1])
        for what, content, words in [("its last byte changed", whole[:-1] + last, "not the table"),
                                     ("its first byte changed", bytes([whole[0] ^ 1]) + whole[1:], "not the table"),
                                     ("a byte more", whole + b"\0", "not the table"),
                                     ("a byte less", whole[:-1], "not the table"),
                                     ("twice as long and more", whole * 2 + b"\0", "longer than"),
                                     ("empty", b"", "not the table")]:
            assert content != whole
            path.write_bytes(content)
            refused(f"{file}: {what}", run("--check", "--record", record, "--folder", folder), f"{file}: {words}")
        path.unlink()
        refused(f"{file}: missing", run("--check", "--record", record, "--folder", folder), f"{file}: no such file")
        path.write_bytes(whole)
    refused("no folder", run("--write", "--record", record, "--folder", work / "none"), "no such folder")

    # A record that does not hold together, the fault in its last lines where it can be.
    lines = kept.decode("utf-8").split("\n")
    assert lines[-2] == "space\t3000\t3000" and lines[-3] == "space\t205F\t205F", lines[-3:]
    # 55 pages in which the record classes nothing, each given letters as no page has them:
    # two runs for each. The record has 202 kinds of pages, and a byte names 256.
    empty = [0xD800 + 128 * page for page in range(55)]
    pages = [run for page, first in enumerate(empty) for run in ((first + 1, first + 1), (first + 3, first + 3 + page))]
    for what, changed, words in [
            ("a run longer than counted", lines[:-2] + ["space\t3000\t3001", ""], "class space has not the runs"),
            ("a run less than counted", lines[:-2] + [""], "class space has not the runs"),
            ("a run that touches the one before", lines[:-2] + ["space\t2060\t2060", ""], "class space are not in order"),
            ("a run before the one before", lines[:-2] + ["space\t2000\t2000", ""], "class space are not in order"),
            ("a run that ends before it begins", lines[:-2] + ["space\t3001\t3000", ""], "class space are not in order"),
            ("a run past the code points", lines[:-2] + ["space\t110000\t110000", ""], "class space are not in order"),
            ("a run that is no code point", lines[:-2] + ["space\t3000\tend", ""], "class space is not two code points"),
            ("a run of three fields", lines[:-2] + ["space\t3000", ""], "class space is not two code points"),
            ("a line of another kind", lines[:-1] + ["symbol\t0024\t0024", ""], "of no known kind"),
            ("a class not counted", [line for line in lines if not line.startswith("count\tspace")], "count each"),
            ("a class counted twice", lines[:5] + lines[4:], "count each"),
            ("a count of two fields", [line[:line.rindex("\t")] if line.startswith("count\tspace") else line
                                       for line in lines], "count each"),
            ("no run of a class", [line for line in lines if not line.startswith("space\t")], "class space are not in order"),
            ("no final line end", lines[:-1], "the last line is not ended"),
            # What only the making of the tables sees: each record below is in order and rightly counted.
            ("a letter where the tables stop", with_runs(lines, "letter", [(0x32400, 0x32400)]), "from U+32400 on"),
            ("a white space that is a letter too", with_runs(lines, "space", [(0x5A, 0x5A)]), "has another class too"),
            ("a page more of its own kind", with_runs(lines, "letter", [(0xE000, 0xE000)]),
             "character_table.bin: parts of (1608, 6496, 256) bytes"),
            ("two leaves less of their own kind", with_runs([line for line in lines if line != "space\t0085\t0085"], "space", []),
             "character_table_tiny.bin: parts of (201, 464, 3232, 318, 256) bytes"),
            ("as many kinds of pages as a byte names", with_runs(lines, "letter", pages[:-2]),
             "character_table.bin: parts of (1608, 8192, 256) bytes"),
            ("one kind of pages more than a byte names", with_runs(lines, "letter", pages),
             "257 different parts of 32 bytes: a byte cannot name them")]:
        record.write_text("\n".join(changed), encoding="utf-8")
        refused(what, run("--write", "--record", record, "--folder", blank), words, empty=blank)
    # A record that gives tables of the same lengths and other bytes: one letter more in the last page.
    record.write_text("\n".join(with_runs(lines, "letter", [(0x323F0, 0x323F0)])), encoding="utf-8")
    other = run("--write", "--record", record, "--folder", blank)
    assert other.returncode == 0 and sorted(path.name for path in blank.iterdir()) == sorted(FILES), other
    for file in FILES:
        assert len((blank / file).read_bytes()) == FILES[file] and (blank / file).read_bytes() != before[file]
        (blank / file).unlink()
    refused("the tables of another record", run("--check", "--record", record, "--folder", folder),
            "character_table.bin: not the table")
    record.write_bytes(kept)
    for what, arguments, words in [("both actions", ["--write", "--check"], "not allowed with"),
                                   ("no action", [], "one of the arguments --write --check is required")]:
        refused(what, run(*arguments, "--record", record, "--folder", blank), words, empty=blank)

assert not failures, "\n" + "\n".join(failures)
print(f"tokenizer_table.py: the committed tables are those of the record, and {len(cases)} other cases are refused.")
