"""reference_tokens.py keeps what the program gives and refuses anything else.

No llama.cpp and no model: stand_in_tokenize.py plays llama-tokenize. The last part
holds the committed records against the files they were written from, without the
program: the texts, the small vocabulary and the outputs of the reference run.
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
import vocabulary_file  # noqa: E402
from reference_record import fnv1a64, read_lines  # noqa: E402

STAND_IN = Path(__file__).resolve().parent / "stand_in_tokenize.py"
SMALL = ROOT / "fixtures" / "tokenizer"
PINNED = ROOT / "fixtures" / "bonsai-1.7b"
TEXTS = {"texts": [{"name": "first", "text": "ab"}, {"name": "empty", "text": ""},
                   {"name": "last", "text": "\u00e9\n"}]}
PROMPTS = {"prompts": [{"name": "said", "special": False, "text": "hi"},
                       {"name": "written", "special": True, "text": "<x>"}]}
# The file that stands for a model, and the first token that the stand-in prints for it.
MODEL = b"eleven byte"
MARK = sum(MODEL)
OUTPUTS = f"model\tnot read\ntokens\tsaid\tplain\t3\t{MARK} 104 105\nadded\tsaid\tlimit\t1\t7\n" \
          f"tokens\twritten\tspecial\t4\t{MARK} 1060 1120 1062\n"
failures, cases = [], []


def run(*arguments, fault=""):
    return subprocess.run([sys.executable, "-B", str(SCRIPTS / "reference_tokens.py"), *map(str, arguments)],
                          capture_output=True, text=True, env={**os.environ, "STAND_IN_TOKENIZE_FAULT": fault})


def refused(what, done, words, absent=None):
    """Note a failure unless the run stopped with these words, and wrote nothing at `absent`."""
    cases.append(what)
    if done.returncode == 0 or words not in done.stderr:
        failures.append(f"{what}: not refused with `{words}`: {done.returncode} {done.stderr[-300:]!r}")
    if absent is not None and absent.exists():
        failures.append(f"{what}: {absent.name} was written")


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    program, texts, record = work / "llama-tokenize", work / "texts.json", work / "tokens.tsv"
    program.symlink_to(STAND_IN)
    vocabulary = work / "vocabulary.tsv"
    vocabulary.write_bytes((SMALL / "small_vocabulary.tsv").read_bytes())
    texts.write_text(json.dumps(TEXTS), encoding="utf-8")
    small = [program, "--vocabulary", vocabulary, "--texts", texts]
    built = vocabulary_file.build(read_lines("test", vocabulary))
    # The third way is given another file of the same length: the two user-defined markers
    # of the vocabulary are control markers in it, and the type of each is one lower.
    plain = vocabulary_file.build([line.replace("\tuser\t", "\tcontrol\t") for line in read_lines("test", vocabulary)])
    mark, other_mark = sum(built), sum(plain)
    # A token that a hybrid file sets aside is kept as its text, under its own type.
    aside = vocabulary_file.described([line.replace("\t330\tnormal\t", "\t330\tunused\t")
                                       for line in read_lines("test", vocabulary)])[1]
    assert aside[330] == ("unused", "61f0"), aside[330]
    assert len(plain) == len(built) and other_mark == mark - 2

    written = run(*small, "--write", record)
    assert written.returncode == 0 and "11 lines written" in written.stdout, written
    size = len(built)
    assert record.read_text(encoding="utf-8").split("\n")[3:] == [
        f"vocabulary\tvocabulary.tsv\tbytes={size}\tfnv:{fnv1a64(built):016x}", "count\ttexts\t3",
        f"tokens\tfirst\tspecial\t6162\t3\t{mark} 1097 1098", f"tokens\tfirst\tplain\t6162\t3\t{mark} 97 98",
        f"tokens\tfirst\ttext\t6162\t3\t{other_mark} 97 98",
        f"tokens\tempty\tspecial\t-\t1\t{mark}", f"tokens\tempty\tplain\t-\t1\t{mark}",
        f"tokens\tempty\ttext\t-\t1\t{other_mark}",
        f"tokens\tlast\tspecial\tc3a90a\t4\t{mark} 1195 1169 1010",
        f"tokens\tlast\tplain\tc3a90a\t4\t{mark} 195 169 10",
        f"tokens\tlast\ttext\tc3a90a\t4\t{other_mark} 195 169 10", ""], record.read_text(encoding="utf-8")
    kept = record.read_bytes()
    checked = run(*small, "--check", record)
    assert checked.returncode == 0 and "11 lines identical" in checked.stdout, checked
    assert record.read_bytes() == kept

    # A record that says otherwise, the difference late in it.
    other = work / "other.tsv"
    lines = kept.decode("utf-8").split("\n")
    for what, changed, words in [
            ("one token", lines[:-2] + [lines[-2][:-2] + "11"] + lines[-1:], "line 11 differs"),
            ("one line less", lines[:-2] + lines[-1:], "10 lines, found again 11"),
            ("one line more", lines[:-1] + lines[-2:], "12 lines, found again 11"),
            ("another vocabulary", lines[:3] + [lines[3][:-1] + "0"] + lines[4:], "line 1 differs"),
            ("no final line end", lines[:-1], "the last line is not ended")]:
        other.write_text("\n".join(changed), encoding="utf-8")
        refused(what, run(*small, "--check", other), words)
    other.write_bytes(kept + b"#" * (1 << 20))
    refused("a record too long", run(*small, "--check", other), "longer than")
    refused("no record", run(*small, "--check", work / "none.tsv"), "no such file")

    # Texts that the record does not hold.
    for what, entries, words in [
            ("a text renamed", TEXTS["texts"][:2] + [{"name": "final", "text": "\u00e9\n"}], "line 9 differs"),
            ("a text changed", TEXTS["texts"][:2] + [{"name": "last", "text": "\u00e9"}], "line 9 differs"),
            ("a text more", TEXTS["texts"] + [{"name": "more", "text": "a"}], "line 2 differs")]:
        texts.write_text(json.dumps({"texts": entries}), encoding="utf-8")
        refused(what, run(*small, "--check", record), words)
    target = work / "new.tsv"
    for what, content, words in [
            ("a name twice", {"texts": TEXTS["texts"] + [{"name": "first", "text": "a"}]}, "the same name: first"),
            ("no text", {"texts": TEXTS["texts"] + [{"name": "bare"}]}, "no name or no text"),
            ("no name", {"texts": TEXTS["texts"] + [{"text": "a"}]}, "no name or no text"),
            ("a name that is a number", {"texts": TEXTS["texts"] + [{"name": 7, "text": "a"}]}, "no name or no text"),
            ("an entry that is no object", {"texts": TEXTS["texts"] + ["first"]}, "no name or no text"),
            ("texts that are no list", {"texts": {"name": "first", "text": "ab"}}, "lists nothing"),
            ("a name with a tab", {"texts": TEXTS["texts"] + [{"name": "a\tb", "text": "a"}]}, "is not a name"),
            ("half a character", {"texts": TEXTS["texts"] + [{"name": "half", "text": "\ud800"}]}, "whole characters"),
            ("no list", {"texts": []}, "lists nothing"), ("another key", {"prompts": TEXTS["texts"]}, "not a JSON file")]:
        texts.write_text(json.dumps(content), encoding="utf-8")
        refused(what, run(*small, "--write", target), words, absent=target)
    texts.write_text(json.dumps(TEXTS), encoding="utf-8")

    # A vocabulary that is not written as the record of one: the fault is in the last line of its kind.
    bad = work / "bad.tsv"
    whole = (SMALL / "small_vocabulary.tsv").read_text(encoding="utf-8")
    key, number = "key\ttokenizer.ggml.add_bos_token\tBOOL\tfalse", "key\ttokenizer.ggml.padding_token_id\tUINT32\t270"
    stored, token, merge = "list\ttokenizer.ggml.merges", "token\t330\tnormal\t61f0", "merge\t71\tc2a0\t61"
    for what, old, new, words in [
            ("a line of another kind", merge, merge + "\nscore\t0\t1.0", "of no known kind"),
            ("an empty line", merge, merge + "\n", "of no known kind"),
            ("a key without its value", key, key[:-6], "a key of the record is not written"),
            ("a key of a type that is not written", key, key.replace("BOOL\tfalse", "INT32\t0"),
             "a key of the record is not written"),
            ("a truth value that is none", key, key[:-5] + "no", "add_bos_token has a value that is not a BOOL: `no`"),
            ("a number that is none", number, number[:-3] + "27x", "has a value that is not a UINT32: `27x`"),
            ("a number with a sign", number, number[:-3] + "+270", "has a value that is not a UINT32: `+270`"),
            ("a number that 32 bits do not hold", number, number[:-3] + "4294967296",
             "has a value that is not a UINT32: `4294967296`"),
            ("a list that a vocabulary does not store", stored, "list\ttokenizer.ggml.scores", "not one of the three"),
            ("a list with a value", stored, stored + "\t0", "not one of the three"),
            ("a key twice", key, key + "\n" + key, "a key is written twice"),
            ("a list twice", stored, stored + "\n" + stored, "a key is written twice"),
            ("a token without its text", token, token[:-5], "token 330 is not written as"),
            ("a token of another number", token, token.replace("330", "331"), "token 330 is not written as"),
            ("a token of a type that a record does not name", token, token.replace("normal", "byte"),
             "token 330 is not written as"),
            ("a token of an empty text", token, token[:-4], "token 330 is not written as"),
            ("a marker of an empty text", "token\t259\tcontrol\t<|end|>", "token\t259\tcontrol\t",
             "token 259 is not written as"),
            ("a token that is not bytes", token, token[:-1] + "g", "token 330: `61fg` is not bytes in hexadecimal"),
            ("a token of half a byte", token, token[:-1], "token 330: `61f` is not bytes in hexadecimal"),
            ("a merge of one text", merge, merge[:-3], "merge 71 is not written as"),
            ("a merge of another rank", merge, merge.replace("71", "72"), "merge 71 is not written as"),
            ("a merge that is not bytes", merge, merge[:-1] + "G", "merge 71: `6G` is not bytes in hexadecimal")]:
        assert whole.count(old + "\n") == 1, old
        bad.write_text(whole.replace(old + "\n", new + "\n"), encoding="utf-8")
        refused(what, run(program, "--vocabulary", bad, "--texts", texts, "--write", target), words, absent=target)
    # The largest number that 32 bits hold is written.
    bad.write_text(whole.replace(number, number[:-3] + "4294967295"), encoding="utf-8")
    largest = run(program, "--vocabulary", bad, "--texts", texts, "--write", target)
    assert largest.returncode == 0 and target.exists(), largest
    target.unlink()

    # A program that fails, or that prints something else than token ids.
    for fault, words in [("other token", "line 10 differs"), ("fails", "failed with code 1"),
                         ("log line", "something else than token ids"), ("no list", "something else than token ids"),
                         ("no line end", "something else than token ids"), ("two lists", "something else than token ids"),
                         ("not ids", "something else than token ids"), ("nothing", "something else than token ids")]:
        refused(fault, run(*small, "--check", record, fault=fault), words)
        if fault != "other token":
            refused(f"{fault}, written", run(*small, "--write", target, fault=fault), words, absent=target)
    refused("no program", run(work / "absent", *small[1:], "--write", target), "no such program", absent=target)

    # The options: one source, one action, the prompts with their outputs.
    model = work / "model.gguf"
    model.write_bytes(MODEL)
    for what, arguments, words in [
            ("both actions", small + ["--write", target, "--check", record], "not allowed with"),
            ("no action", small, "one of the arguments --write --check is required"),
            ("both sources", small + ["--model", model, "--write", target], "not allowed with"),
            ("no source", [program, "--texts", texts, "--write", target], "--vocabulary --model is required"),
            ("prompts alone", small + ["--prompts", texts, "--write", target], "--prompts and --outputs together"),
            ("no model", [program, "--model", work / "none.gguf", "--texts", texts, "--write", target], "no such file")]:
        refused(what, run(*arguments), words, absent=target)

    # The prompts of the reference run, held against its outputs.
    prompts, outputs = work / "prompts.json", work / "outputs.tsv"
    prompts.write_text(json.dumps(PROMPTS), encoding="utf-8")
    whole = [program, "--model", model, "--texts", texts, "--prompts", prompts, "--outputs", outputs]
    outputs.write_text(OUTPUTS, encoding="utf-8")
    held = run(*whole, "--write", target)
    assert held.returncode == 0 and "12 lines written" in held.stdout, held
    first = target.read_text(encoding="utf-8").split("\n")[3:6]
    assert first[0].startswith("model\tmodel.gguf\t11\t") and len(first[0].split("\t")[3]) == 64, first
    assert first[1:] == ["count\ttexts\t5", f"tokens\tsaid\tspecial\t6869\t3\t{MARK} 1104 1105"], first
    target.unlink()
    for what, content, words in [
            ("one token of a prompt", OUTPUTS.replace("1062\n", "1063\n"), "written: the reference run holds"),
            ("markers read the other way", OUTPUTS.replace("written\tspecial", "written\tplain"), "written: the reference run holds"),
            ("a prompt that the outputs do not hold", OUTPUTS[:OUTPUTS.index("tokens\twritten")], "written: no tokens in the outputs")]:
        outputs.write_text(content, encoding="utf-8")
        refused(what, run(*whole, "--write", target), words, absent=target)
    outputs.write_text(OUTPUTS, encoding="utf-8")
    prompts.write_text(json.dumps({"prompts": [PROMPTS["prompts"][0], {"name": "written", "text": "<x>"}]}),
                       encoding="utf-8")
    refused("a prompt without `special`", run(*whole, "--write", target), "written: no `special`", absent=target)

# The committed records, held against the files they were written from.
for folder, name, ways, sources in [
        (SMALL, "small_tokens.tsv", ("special", "plain", "text"), [("small_texts.json", "texts")]),
        (PINNED, "token_ids.tsv", ("special", "plain"), [("prompts.json", "prompts"), ("token_texts.json", "texts")])]:
    record = read_lines("test", folder / name)
    entries = [entry for file, key in sources
               for entry in json.loads((folder / file).read_text(encoding="utf-8"))[key]]
    assert record[1] == f"count\ttexts\t{len(entries)}", (name, record[1])
    wanted = [(entry["name"], mode, entry["text"].encode("utf-8").hex() or "-")
              for entry in entries for mode in ways]
    found = [line.split("\t") for line in record[2:]]
    assert [tuple(fields[1:4]) for fields in found] == wanted, f"{name}: not the texts of {sources}"
    for fields in found:
        tokens = [] if fields[5] == "-" else fields[5].split(" ")
        assert fields[0] == "tokens" and len(fields) == 6 and fields[4] == str(len(tokens)), fields[:5]
        assert all(token.isdigit() and str(int(token)) == token for token in tokens), fields[:3]
built = vocabulary_file.build(read_lines("test", SMALL / "small_vocabulary.tsv"))
first = read_lines("test", SMALL / "small_tokens.tsv")[0]
assert first == f"vocabulary\tsmall_vocabulary.tsv\tbytes={len(built)}\tfnv:{fnv1a64(built):016x}", first
outputs = {fields[1]: fields[2:] for fields in
           (line.split("\t") for line in read_lines("test", PINNED / "reference_outputs.tsv")) if fields[0] == "tokens"}
ids = {tuple(fields[1:3]): fields[4:] for fields in
       (line.split("\t") for line in read_lines("test", PINNED / "token_ids.tsv")[2:])}
prompts = json.loads((PINNED / "prompts.json").read_text(encoding="utf-8"))["prompts"]
assert len(prompts) == 20 and sorted(outputs) == sorted(prompt["name"] for prompt in prompts)
for prompt in prompts:
    mode = "special" if prompt["special"] else "plain"
    assert outputs[prompt["name"]] == [mode] + ids[(prompt["name"], mode)], prompt["name"]
# The texts named `study-` are those of the record of pieces, in its order, but the empty one.
texts = json.loads((PINNED / "token_texts.json").read_text(encoding="utf-8"))["texts"]
pieces = json.loads((SMALL / "piece_texts.json").read_text(encoding="utf-8"))["texts"]
study = [(entry["name"], entry["text"]) for entry in texts if entry["name"].startswith("study-")]
assert study == [("study-" + entry["name"], entry["text"]) for entry in pieces if entry["text"]], "the texts of the study"
assert len(study) == 51 and len(texts) == 102, (len(study), len(texts))

assert not failures, "\n" + "\n".join(failures)
print(f"reference_tokens.py: the record is kept, and {len(cases)} other cases are refused; "
      "the committed records hold with their texts.")
