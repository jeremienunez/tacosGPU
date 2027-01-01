"""reference_thinking.py keeps what the program answers and refuses anything else.

No llama.cpp and no model: stand_in_thinking.py plays the program, on small files built from
the record of a vocabulary with two short templates made here, which stand for the known
ones. The last part holds the two committed records against the conversations they were
written from and against each other, without the program.
"""
import contextlib
import hashlib
import io
import json
import os
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SCRIPTS = Path(__file__).resolve().parents[1]
ROOT = SCRIPTS.parent
sys.path.insert(0, str(SCRIPTS))
import reference_thinking  # noqa: E402
import vocabulary_file  # noqa: E402
from disguised_markers import disguised  # noqa: E402
from hybrid_directory import header  # noqa: E402
from reference_record import read_lines  # noqa: E402
from reference_talks import conversations_of  # noqa: E402

STAND_IN = Path(__file__).resolve().parent / "stand_in_thinking.py"
TEXT = ROOT / "fixtures" / "text"
VOCABULARY, TALKS = TEXT / "thinking_vocabulary.tsv", TEXT / "thinking_conversations.json"
SMALL, REAL = TEXT / "thinking_tokens.tsv", ROOT / "fixtures" / "hybrid" / "conversation_tokens.tsv"
KNOWN = dict(reference_thinking.LAYOUTS)
TEMPLATES = {name: f"{{# {name} #}}{{{{ '<|im_start|>' + '<think>\n' + '\n</think>' }}}}{{% if '</think>' in x %}}"
             for name in ("first", "second")}
ASKED = [
    {"name": "typed", "shows": "a marker typed", "messages": [{"role": "user", "text": "a<think>"}]},
    {"name": "thought", "shows": "a thinking", "messages": [
        {"role": "user", "text": "b"}, {"role": "assistant", "text": "c", "thinking": "d"}]},
    {"name": "nobody", "shows": "a refusal", "messages": [{"role": "system", "text": "e"}]}]
failures, cases = [], []


def case(name, good):
    cases.append(name)
    if not good:
        failures.append(name)


def run(folder, models, more=(), fault="", talks=ASKED):
    """What the script says, and the lines that it wrote, or None if it stopped."""
    (folder / "talks.json").write_text(json.dumps({"conversations": talks}))
    os.environ["STAND_IN_THINKING_FAULT"] = fault
    out = folder / "out.tsv"
    out.unlink(missing_ok=True)
    action = more if "--check" in more else [*more, "--write", str(out)]
    sys.argv = ["reference_thinking.py", str(STAND_IN), *(part for model in models for part in ("--model", str(model))),
                "--conversations", str(folder / "talks.json"), *action]
    said = io.StringIO()
    try:
        with contextlib.redirect_stdout(said):
            reference_thinking.main()
    except SystemExit as stopped:
        return str(stopped), None
    return said.getvalue(), read_lines("test", out) if out.exists() else []


def refused(name, said, words):
    case(f"{name}: {said[0][:200]}", said[1] is None and words in said[0])


with TemporaryDirectory() as temporary:
    folder, record = Path(temporary), read_lines("test", VOCABULARY)
    files = {}
    for name, template in {**TEMPLATES, "unknown": "{{ '<|im_start|>' }}"}.items():
        files[name] = folder / f"{name}.gguf"
        files[name].write_bytes(vocabulary_file.build(record, [("tokenizer.chat_template", "STRING", template)]))
    reference_thinking.LAYOUTS = {hashlib.sha256(text.encode()).hexdigest(): name for name, text in TEMPLATES.items()}

    data = files["first"].read_bytes()
    other = disguised(data)
    before, after = header(data)[0], header(other)[0]
    case("the disguise keeps the length", len(other) == len(data))
    case("the disguise is on the markers alone", [
        "\x01" + text[1:] if kind in (3, 4) else text
        for text, kind in zip(before["tokenizer.ggml.tokens"][1], before["tokenizer.ggml.token_type"][1])
    ] == after["tokenizer.ggml.tokens"][1])
    case("what the template looks for stays", after["tokenizer.chat_template"][1] == (
        "{# first #}{{ '\x01|im_start|>' + '\x01think>\n' + '\n\x01/think>' }}{% if '</think>' in x %}"))

    said, lines = run(folder, [files["first"], files["second"]])
    byte = lambda text: [1000 + value for value in text.encode()]  # noqa: E731
    line = lambda kind, name, ways, tokens: "\t".join(  # noqa: E731
        [kind, "first", name, ways, str(len(tokens)), " ".join(map(str, tokens))])
    typed, thought = [1, *byte("user\na"), 7, 2, *byte("\n"), 1], [
        1, *byte("user\nb"), 2, *byte("\n"), 1, *byte("assistant\n"), 7, *byte("d"), 8, *byte("c"), 2, *byte("\n"), 1]
    text = [1, *byte("user\na<think>"), 2, *byte("\n"), 1]
    found = [one for one in lines or []
             if one.split("\t")[:2] in (["whole", "first"], ["text", "first"], ["refused", "first"])]
    case(f"the lines of a template: {found}", found == [
        line("whole", "typed", "unset,on", typed + [7]), line("text", "typed", "unset,on", text + [7]),
        line("whole", "typed", "off", typed), line("text", "typed", "off", text),
        line("whole", "thought", "unset,on", thought + [7]), line("whole", "thought", "off", thought),
        "refused\tfirst\tnobody\tunset,on,off\tno user"])
    kept = folder / "kept.tsv"
    kept.write_text("\n".join(lines or []) + "\n")
    case("the record is found again",
         "identical" in run(folder, [files["first"], files["second"]], ["--check", str(kept)])[0])
    kept.write_text("\n".join(lines or []).replace("no user", "no one") + "\n")
    refused("a record that says otherwise", run(folder, [files["first"], files["second"]], ["--check", str(kept)]), "differs")
    refused("an unknown template", run(folder, [files["unknown"]]), "not a known one")
    refused("no file", run(folder, [folder / "none.gguf"]), "no such file")
    for fault, words in {"another text": "do not write the same text", "another token": "the two runs differ",
                         "another reason": "two reasons", "one run alone refuses": "one run alone"}.items():
        refused(fault, run(folder, [files["first"]], fault=fault, talks=ASKED[1:]), words)
    hidden = [{"name": "hidden", "shows": "the byte", "messages": [{"role": "user", "text": "\u0001"}]}]
    refused("the byte of the disguise", run(folder, [files["first"]], talks=hidden), "disguise")
    spoken = [{"name": "spoken", "shows": "no", "messages": [{"role": "user", "text": "a", "thinking": "b"}]}]
    refused("a question that thinks", run(folder, [files["first"]], talks=spoken), "not a role and a text")

# The committed records, held without the program.
talks = conversations_of("test", TALKS, thinking=True)
for path, models in ((SMALL, 2), (REAL, 4)):
    fields = [one.split("\t") for one in read_lines("test", path)]
    kinds = lambda kind: [one[1:] for one in fields if one[0] == kind]  # noqa: E731
    case(f"{path.name}: the messages", ["\t".join(one) for one in fields if one[0] == "message"]
         == reference_thinking.messages_of(talks))
    case(f"{path.name}: the templates", {(one[2], one[0]) for one in kinds("layout")} == set(KNOWN.items()))
    case(f"{path.name}: the files", len(kinds("model")) == models)
    wanted = {(layout, talk["name"], way) for layout in KNOWN.values() for talk in talks for way in reference_thinking.WAYS}
    answers = [(one[0], one[1], way) for kind in ("whole", "refused") for one in kinds(kind) for way in one[2].split(",")]
    case(f"{path.name}: one answer for each ask", len(answers) == len(wanted) and set(answers) == wanted)
    case(f"{path.name}: the counts", all(int(one[3]) == len(one[4].split(" ")) for kind in ("whole", "text") for one in kinds(kind)))
refusals = [[one for one in read_lines("test", path) if one.startswith("refused")] for path in (SMALL, REAL)]
case("both records refuse the same conversations", refusals[0] == refusals[1] and len(refusals[0]) == 8)

if failures:
    sys.exit("failed:\n  " + "\n  ".join(failures))
print(f"The record is kept or refused as it must be, and the two committed records hold: {len(cases)} cases.")
