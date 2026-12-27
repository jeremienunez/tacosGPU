"""text_fingerprints.py writes the record again, and a record that says otherwise is refused.

The last part holds the committed record against a value that this script did not write:
the SHA-256 of the empty message, as FIPS 180-4 states it.
"""
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
RECORD = SCRIPTS.parent / "fixtures" / "text" / "fingerprints.tsv"
EMPTY = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
failures, cases = [], []


def run(*arguments):
    return subprocess.run([sys.executable, "-B", str(SCRIPTS / "text_fingerprints.py"), *map(str, arguments)],
                          capture_output=True, text=True)


def refused(what, done, words):
    cases.append(what)
    if done.returncode == 0 or words not in done.stderr or "Traceback" in done.stderr:
        failures.append(f"{what}: not refused with `{words}`: {done.returncode} {done.stderr[-300:]!r}")


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    record, other = work / "fingerprints.tsv", work / "other.tsv"
    written = run("--write", record)
    assert written.returncode == 0 and "207 lines written" in written.stdout, written
    kept = record.read_bytes()
    assert kept == RECORD.read_bytes(), "the committed record is not what the script writes"
    checked = run("--check", record)
    assert checked.returncode == 0 and "207 lines identical" in checked.stdout, checked
    assert record.read_bytes() == kept

    # Each line of the record changed alone: its last character, then its length or its rule.
    lines = kept.decode("utf-8").split("\n")
    for place in range(3, len(lines) - 1):
        last = "0" if lines[place][-1] != "0" else "1"
        other.write_text("\n".join(lines[:place] + [lines[place][:-1] + last] + lines[place + 1:]), encoding="utf-8")
        refused(f"line {place - 2} changed", run("--check", other), f"line {place - 2} differs")
    for what, changed, words in [
            ("a length changed", lines[:-2] + [lines[-2].replace("\t100000\t", "\t100001\t")] + lines[-1:],
             "line 207 differs"),
            ("one line less", lines[:-2] + lines[-1:], "206 lines, found again 207"),
            ("one line more", lines[:-1] + lines[-2:], "208 lines, found again 207"),
            ("no final line end", lines[:-1], "the last line is not ended")]:
        assert changed != lines
        other.write_text("\n".join(changed), encoding="utf-8")
        refused(what, run("--check", other), words)
    other.write_bytes(kept + b"#" * (1 << 20))
    refused("a record too long", run("--check", other), "longer than")
    refused("no record", run("--check", work / "none.tsv"), "no such file")
    refused("both actions", run("--write", other, "--check", record), "not allowed with")
    refused("no action", run(), "one of the arguments --write --check is required")

# The committed record: its lengths, in their order, and a value that comes from elsewhere.
found = [line.split("\t") for line in RECORD.read_text(encoding="utf-8").split("\n")[3:-1]]
assert found[0] == ["rule", "byte i of a message is (131 * i + 89) modulo 256"] and found[1] == [
    "count", "messages", "205"], found[:2]
lengths = [int(fields[1]) for fields in found[2:]]
assert lengths == list(range(201)) + [1000, 4063, 65536, 100000], lengths
assert all(fields[0] == "sha256" and len(fields) == 3 and len(fields[2]) == 64 for fields in found[2:])
assert len({fields[2] for fields in found[2:]}) == 205
assert found[2] == ["sha256", "0", EMPTY], found[2]

assert not failures, "\n" + "\n".join(failures)
print(f"text_fingerprints.py: the record is written again, and {len(cases)} altered records are refused; "
      "the committed record starts from the value of the standard.")
