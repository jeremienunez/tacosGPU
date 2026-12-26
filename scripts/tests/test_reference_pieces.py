"""reference_pieces.py and reference_campaign.py keep what the program answers and
refuse anything else.

No llama.cpp: stand_in_pieces.py plays the program built with it. The last part holds
the committed record against the texts it was written from, without the program.
"""
import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
ROOT = SCRIPTS.parent
sys.path.insert(0, str(SCRIPTS))
from reference_record import read_lines  # noqa: E402

STAND_IN = Path(__file__).resolve().parent / "stand_in_pieces.py"
FOLDER = ROOT / "fixtures" / "tokenizer"
PROMPTS = ROOT / "fixtures" / "bonsai-1.7b" / "prompts.json"
TEXTS = {"texts": [{"name": "first", "text": "ab cd"}, {"name": "empty", "text": ""},
                   {"name": "last", "text": "\u00e9 x yz"}]}
failures, cases = [], []


def run(script, *arguments, fault=""):
    return subprocess.run([sys.executable, "-B", str(SCRIPTS / script), *map(str, arguments)],
                          capture_output=True, text=True, env={**os.environ, "STAND_IN_PIECES_FAULT": fault})


def refused(what, done, words, absent=None, empty=None):
    """Note a failure unless the run stopped with these words, wrote nothing at `absent`
    and left the folder `empty` empty."""
    cases.append(what)
    if done.returncode == 0 or words not in done.stderr or "Traceback" in done.stderr:
        failures.append(f"{what}: not refused with `{words}`: {done.returncode} {done.stderr[-300:]!r}")
    if absent is not None and absent.exists():
        failures.append(f"{what}: {absent.name} was written")
    if empty is not None and list(empty.iterdir()):
        failures.append(f"{what}: something was written in the folder")


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    program, texts, record = work / "reference_pieces", work / "texts.json", work / "ends.tsv"
    program.symlink_to(STAND_IN)
    texts.write_text(json.dumps(TEXTS), encoding="utf-8")
    pieces = ["reference_pieces.py", program, "--texts", texts]

    written = run(*pieces, "--write", record)
    assert written.returncode == 0 and "4 lines written" in written.stdout, written
    assert record.read_text(encoding="utf-8").split("\n")[3:] == [
        "count\ttexts\t3", "pieces\tfirst\t6162206364\t2\t3 5", "pieces\tempty\t-\t0\t-",
        "pieces\tlast\tc3a9207820797a\t3\t3 5 7", ""], record.read_text(encoding="utf-8")
    kept = record.read_bytes()
    checked = run(*pieces, "--check", record)
    assert checked.returncode == 0 and "4 lines identical" in checked.stdout, checked
    assert record.read_bytes() == kept

    # A record that says otherwise, the difference late in it.
    other = work / "other.tsv"
    lines = kept.decode("utf-8").split("\n")
    for what, changed, words in [
            ("one end", lines[:-2] + [lines[-2][:-1] + "8"] + lines[-1:], "line 4 differs"),
            ("one line less", lines[:-2] + lines[-1:], "3 lines, found again 4"),
            ("one line more", lines[:-1] + lines[-2:], "5 lines, found again 4"),
            ("no final line end", lines[:-1], "the last line is not ended")]:
        other.write_text("\n".join(changed), encoding="utf-8")
        refused(what, run(*pieces, "--check", other), words)
    other.write_bytes(kept + b"#" * (1 << 20))
    refused("a record too long", run(*pieces, "--check", other), "longer than")
    refused("no record", run(*pieces, "--check", work / "none.tsv"), "no such file")

    # Texts that the record does not hold, or that are no texts.
    target = work / "new.tsv"
    for what, entries, words in [
            ("a text renamed", TEXTS["texts"][:2] + [{"name": "final", "text": "\u00e9 x yz"}], "line 4 differs"),
            ("a text changed", TEXTS["texts"][:2] + [{"name": "last", "text": "\u00e9 x y"}], "line 4 differs"),
            ("a text more", TEXTS["texts"] + [{"name": "more", "text": "a"}], "line 1 differs")]:
        texts.write_text(json.dumps({"texts": entries}), encoding="utf-8")
        refused(what, run(*pieces, "--check", record), words)
    for what, content, words in [
            ("a name twice", {"texts": TEXTS["texts"] + [{"name": "first", "text": "a"}]}, "the same name: first"),
            ("no text", {"texts": TEXTS["texts"] + [{"name": "bare"}]}, "no name or no text"),
            ("a name with a tab", {"texts": TEXTS["texts"] + [{"name": "a\tb", "text": "a"}]}, "is not a name"),
            ("half a character", {"texts": TEXTS["texts"] + [{"name": "half", "text": "\ud800"}]}, "whole characters"),
            ("no list", {"texts": []}, "lists nothing"), ("another key", {"prompts": TEXTS["texts"]}, "not a JSON file")]:
        texts.write_text(json.dumps(content), encoding="utf-8")
        refused(what, run(*pieces, "--write", target), words, absent=target)
    texts.write_text(json.dumps(TEXTS), encoding="utf-8")

    # A program that fails, or whose answer is not the ends of these texts.
    for fault, words in [("other end", "line 4 differs"), ("fails", "failed with code 1"),
                         ("an end past the text", "text 2 do not follow each other to its end"),
                         ("an end short of the text", "text 2 do not follow each other to its end"),
                         ("ends out of order", "text 2 do not follow each other to its end"),
                         ("an empty piece", "text 2 do not follow each other to its end"),
                         ("one text less", "no pieces for text 2"), ("one text more", "pieces for more than 3 texts"),
                         ("half a number", "not whole numbers"), ("one number less", "stops inside the pieces of text 2"),
                         ("nothing", "no pieces for text 0")]:
        refused(fault, run(*pieces, "--check", record, fault=fault), words)
        if fault != "other end":
            refused(f"{fault}, written", run(*pieces, "--write", target, fault=fault), words, absent=target)
    refused("no program", run(pieces[0], work / "absent", *pieces[2:], "--write", target), "no such program",
            absent=target)
    for what, arguments, words in [("both actions", pieces + ["--write", target, "--check", record], "not allowed with"),
                                   ("no action", pieces, "one of the arguments --write --check is required")]:
        refused(what, run(*arguments), words, absent=target)

    # The campaign: only its own texts, only the ends that its record states, only in an empty folder.
    folder, full = work / "campaign", work / "full"
    folder.mkdir()
    full.mkdir()
    (full / "kept").write_bytes(b"kept")
    committed = FOLDER / "piece_texts.json"
    campaign = ["reference_campaign.py", program, "--texts", committed, "--prompts", PROMPTS, "--folder"]
    refused("a folder that holds a file", run(*campaign, full), "not an empty folder")
    assert [path.name for path in full.iterdir()] == ["kept"] and (full / "kept").read_bytes() == b"kept"
    refused("no folder", run(*campaign, work / "none"), "not an empty folder")
    assert not (work / "none").exists()
    refused("other texts", run(campaign[0], program, "--texts", texts, "--prompts", PROMPTS, "--folder", folder),
            "not the texts of the campaign: 133432 texts (record 3, prompts 34, strings 111150, mixes 20000, "
            "characters 2172, repeats 73)", empty=folder)
    prompts = work / "prompts.json"
    listed = json.loads(PROMPTS.read_text(encoding="utf-8"))["prompts"]
    prompts.write_text(json.dumps({"prompts": listed[1:]}), encoding="utf-8")
    refused("the first prompt less", run(*campaign[:4], "--prompts", prompts, "--folder", folder),
            "not the texts of the campaign: 133480 texts (record 52, prompts 33,", empty=folder)
    # As many texts as the campaign has, and the last one of the record with a letter more.
    changed = work / "changed.json"
    entries = json.loads(committed.read_text(encoding="utf-8"))["texts"]
    changed.write_text(json.dumps({"texts": entries[:-1] + [dict(entries[-1], text=entries[-1]["text"] + "a")]}),
                       encoding="utf-8")
    refused("the last text of the record changed",
            run(campaign[0], program, "--texts", changed, "--prompts", PROMPTS, "--folder", folder),
            "not the texts of the campaign: 133481 texts (record 52, prompts 34, strings 111150, mixes 20000, "
            "characters 2172, repeats 73)", empty=folder)
    prompts.write_text(json.dumps({"prompts": listed[:-1] + [{"name": "last", "text": "a"}]}), encoding="utf-8")
    refused("a prompt without `special`", run(*campaign[:4], "--prompts", prompts, "--folder", folder),
            "last: no `special`", empty=folder)
    # The texts are the right ones, and the stand-in does not cut them as the reference runtime does.
    refused("other ends", run(*campaign, folder), "not the ends of the campaign", empty=folder)
    refused("no program for the campaign", run(campaign[0], work / "absent", *campaign[2:], folder),
            "no such program", empty=folder)

# The committed record, held against the texts it was written from.
record = read_lines("test", FOLDER / "piece_ends.tsv")
entries = json.loads((FOLDER / "piece_texts.json").read_text(encoding="utf-8"))["texts"]
assert record[0] == f"count\ttexts\t{len(entries)}" and len(entries) == 52, record[0]
found = [line.split("\t") for line in record[1:]]
assert [tuple(fields[:3]) for fields in found] == [
    ("pieces", entry["name"], entry["text"].encode("utf-8").hex() or "-") for entry in entries]
for fields, entry in zip(found, entries):
    ends = [] if fields[4] == "-" else [int(end) for end in fields[4].split(" ")]
    assert len(fields) == 5 and fields[3] == str(len(ends)) and fields[4] == (" ".join(map(str, ends)) or "-"), fields
    assert all(before < after for before, after in zip([0] + ends, ends)), fields[:2]
    assert (ends[-1] if ends else 0) == len(entry["text"].encode("utf-8")), fields[:2]
    assert isinstance(entry.get("shows"), str) and entry["shows"], entry["name"]

assert not failures, "\n" + "\n".join(failures)
print(f"reference_pieces.py: the record is kept, and {len(cases)} other cases are refused; "
      "the committed record holds with its texts.")
