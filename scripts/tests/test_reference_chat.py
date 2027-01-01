"""reference_chat.py keeps what the program answers and refuses anything else.

No llama.cpp and no model: stand_in_chat.py plays the program built with it. The part
that builds the file of a small vocabulary needs the pinned chat template, which is not
in the repository: it runs when TACOSGPU_CHAT_TEMPLATE names that file, as the
"Reference runtime" workflow does. The last part holds the two committed records
against the conversations they were written from, without the program.
"""
import hashlib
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

STAND_IN = Path(__file__).resolve().parent / "stand_in_chat.py"
SMALL, PINNED = ROOT / "fixtures" / "text", ROOT / "fixtures" / "bonsai-1.7b"
TEMPLATE = os.environ.get("TACOSGPU_CHAT_TEMPLATE")
SHA256 = "30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7"
TALKS = [
    {"name": "chat", "shows": "one", "messages": [{"role": "user", "text": "ab"}]},
    {"name": "chat-in-french", "shows": "two", "messages": [{"role": "user", "text": "\u00e9"}]},
    {"name": "chat-with-system", "shows": "three",
     "messages": [{"role": "system", "text": ""}, {"role": "user", "text": "c"}]},
    {"name": "last", "shows": "four", "messages": [{"role": "assistant", "text": "~^"}, {"role": "user", "text": "d\n"}]}]
MODEL = b"stands for a model"
failures, cases = [], []


def numbers(tokens):
    return " ".join(map(str, tokens)) or "-"


def expected(talks, second=None):
    """The lines that the script must write for what the stand-in answers, found here
    without it: a token is a byte, `^` is 301 where the template wrote it or in the
    whole text, `~` is 300 but in a message of the second run."""
    lines = []
    for talk in talks:
        name, parts = talk["name"], []
        for place, message in enumerate(talk["messages"]):
            lines.append(f"message\t{name}\t{place}\t{message['role']}\t{message['text'].encode().hex() or '-'}")
            parts += [("template", b"["), ("message", message["role"].encode()), ("template", b":"),
                      ("message", message["text"].encode()), ("template", b"]")]
        parts.append(("template", b">"))
        read = lambda text, message, plain: [  # noqa: E731
            {94: 94 if message else 301, 126: 126 if message and plain else 300}.get(byte, byte) for byte in text]
        for place, (mark, text) in enumerate(parts):
            found = read(text, mark == "message", False)
            lines.append(f"part\t{name}\t{place}\t{mark}\t{text.hex() or '-'}\t{len(found)}\t{numbers(found)}")
        whole = read(b"".join(text for _, text in parts), False, False)
        lines.append(f"whole\t{name}\t{len(whole)}\t{numbers(whole)}")
        if second:
            found = [token for mark, text in parts for token in read(text, mark == "message", True)]
            lines.append(f"text\t{name}\t{len(found)}\t{numbers(found)}")
    return lines


def outputs_of(talks):
    """The outputs of a reference run that holds the first three conversations as prompts."""
    wholes = [line.split("\t") for line in expected(talks) if line.startswith("whole\t")]
    return "model\tnot read\n" + "".join(f"tokens\t{name}\tspecial\t{count}\t{tokens}\nadded\t{name}\tlimit\t1\t7\n"
                                         for _, name, count, tokens in wholes[:3])


def run(*arguments, fault="", keep="", folder=None):
    environment = {**os.environ, "STAND_IN_CHAT_FAULT": fault, "STAND_IN_CHAT_KEEP": str(keep)}
    return subprocess.run([sys.executable, "-B", str(SCRIPTS / "reference_chat.py"), *map(str, arguments)],
                          capture_output=True, text=True, env=environment, cwd=folder)


def refused(what, done, words, absent=None):
    """Note a failure unless the run stopped with these words, and wrote nothing at `absent`."""
    cases.append(what)
    if done.returncode == 0 or words not in done.stderr or "Traceback" in done.stderr:
        failures.append(f"{what}: not refused with `{words}`: {done.returncode} {done.stderr[-300:]!r}")
    if absent is not None and absent.exists():
        failures.append(f"{what}: {absent.name} was written")
        absent.unlink()


with TemporaryDirectory() as temporary:
    work = Path(temporary)
    program, talks, record, target = work / "reference_chat", work / "talks.json", work / "tokens.tsv", work / "new.tsv"
    model, outputs = work / "model.gguf", work / "outputs.tsv"
    program.symlink_to(STAND_IN)
    model.write_bytes(MODEL)
    talks.write_text(json.dumps({"conversations": TALKS}), encoding="utf-8")
    outputs.write_text(outputs_of(TALKS), encoding="utf-8")
    pinned = [program, "--model", model, "--outputs", outputs, "--conversations", talks]

    written = run(*pinned, "--write", record)
    assert written.returncode == 0 and "46 lines written" in written.stdout, written
    kept = record.read_bytes()
    lines = kept.decode("utf-8").split("\n")
    first = f"model\tmodel.gguf\t{len(MODEL)}\t{hashlib.sha256(MODEL).hexdigest()}"
    assert lines[3:] == [first, "count\tconversations\t4"] + expected(TALKS) + [""], kept.decode("utf-8")
    assert lines[5:13] == [
        "message\tchat\t0\tuser\t6162", "part\tchat\t0\ttemplate\t5b\t1\t91",
        "part\tchat\t1\tmessage\t75736572\t4\t117 115 101 114", "part\tchat\t2\ttemplate\t3a\t1\t58",
        "part\tchat\t3\tmessage\t6162\t2\t97 98", "part\tchat\t4\ttemplate\t5d\t1\t93",
        "part\tchat\t5\ttemplate\t3e\t1\t62", "whole\tchat\t10\t91 117 115 101 114 58 97 98 93 62"], lines[5:13]
    # Where markers are read, `~` and `^` are tokens; in a message, `^` is a byte.
    assert "part\tlast\t3\tmessage\t7e5e\t2\t300 94" in lines and lines[-2].split("\t")[3].split(" ")[11:13] == [
        "300", "301"], lines[-2]
    checked = run(*pinned, "--check", record)
    assert checked.returncode == 0 and "46 lines identical" in checked.stdout, checked
    assert record.read_bytes() == kept

    # A record that says otherwise, the difference late in it.
    other = work / "other.tsv"
    for what, changed, words in [
            ("one token", lines[:-2] + [lines[-2][:-1] + "9"] + lines[-1:], "line 46 differs"),
            ("one line less", lines[:-2] + lines[-1:], "45 lines, found again 46"),
            ("one line more", lines[:-1] + lines[-2:], "47 lines, found again 46"),
            ("no final line end", lines[:-1], "the last line is not ended")]:
        other.write_text("\n".join(changed), encoding="utf-8")
        refused(what, run(*pinned, "--check", other), words)
    other.write_bytes(kept + b"#" * (1 << 20))
    refused("a record too long", run(*pinned, "--check", other), "longer than")
    refused("no record", run(*pinned, "--check", work / "none.tsv"), "no such file")

    # Conversations that are not what the script takes.
    said = TALKS[3]["messages"]
    for what, content, words in [
            ("a name twice", TALKS + [dict(TALKS[3], name="chat")], "the same name: chat"),
            ("no name", TALKS + [{"shows": "x", "messages": said}], "an entry has no name"),
            ("a name with a tab", TALKS + [dict(TALKS[3], name="a\tb")], "an entry has no name"),
            ("nothing shown", TALKS + [{"name": "bare", "messages": said}], "bare: nothing says what it shows"),
            ("an empty `shows`", TALKS + [dict(TALKS[3], name="bare", shows="")], "bare: nothing says what it shows"),
            ("no messages", TALKS + [{"name": "bare", "shows": "x"}], "bare: no message"),
            ("an empty list of messages", TALKS + [dict(TALKS[3], name="bare", messages=[])], "bare: no message"),
            ("65 messages", TALKS + [dict(TALKS[3], name="long", messages=said[:1] * 65)], "long: no message, or more"),
            ("a role of a tool", TALKS + [dict(TALKS[3], name="tool", messages=[{"role": "tool", "text": "a"}])],
             "tool: a message is not a role and a text"),
            ("a message with a third field", TALKS + [dict(TALKS[3], name="more", messages=[
                {"role": "user", "text": "a", "name": "b"}])], "more: a message is not a role and a text"),
            ("a text that is a number", TALKS + [dict(TALKS[3], name="count", messages=[{"role": "user", "text": 1}])],
             "count: a message is not a role and a text"),
            ("a message without a text", TALKS + [dict(TALKS[3], name="mute", messages=[{"role": "user"}])],
             "mute: a message is not a role and a text"),
            ("half a character", TALKS + [dict(TALKS[3], name="half", messages=[{"role": "user", "text": "\ud800"}])],
             "half: a text is not made of whole characters"),
            ("a conversation of the reference run less", TALKS[:2] + TALKS[3:],
             "chat-with-system: the conversation of the reference run is not listed"),
            ("an entry that is a text", TALKS + ["chat"], "an entry has no name"),
            ("a message that is a list of its two fields", TALKS + [dict(TALKS[3], name="flat", messages=[
                ["role", "text"]])], "flat: a message is not a role and a text"),
            ("a table in the place of the list", {"chat": TALKS[0]}, "lists nothing"),
            ("no list", [], "lists nothing")]:
        talks.write_text(json.dumps({"conversations": content}), encoding="utf-8")
        refused(what, run(*pinned, "--write", target), words, absent=target)
    talks.write_text(json.dumps({"texts": TALKS}), encoding="utf-8")
    refused("another key", run(*pinned, "--write", target), "not a JSON file with `conversations`", absent=target)
    for what, changed, words in [("a text changed", [dict(TALKS[3], messages=said[:1] + [{"role": "user", "text": "d"}])],
                                  "line 34 differs"), ("a conversation renamed", [dict(TALKS[3], name="final")],
                                                       "line 33 differs"),
                                 ("a conversation more", [TALKS[3], dict(TALKS[3], name="more")], "line 2 differs")]:
        talks.write_text(json.dumps({"conversations": TALKS[:3] + changed}), encoding="utf-8")
        refused(what, run(*pinned, "--check", record), words)

    # A reference run that holds other tokens for its three prompts, or holds them otherwise.
    # A `^` typed in the first one is a byte part by part and a token in the whole text.
    held = outputs_of(TALKS).split("\n")
    typed = [dict(TALKS[0], messages=[{"role": "user", "text": "a^"}])] + TALKS[1:]
    apart = held[:1] + ["tokens\tchat\tspecial\t10\t91 117 115 101 114 58 97 94 93 62"] + held[2:]
    whole = held[:1] + ["tokens\tchat\tspecial\t10\t91 117 115 101 114 58 97 301 93 62"] + held[2:]
    for what, given, content, words in [
            ("another token in a prompt", TALKS, held[:5] + [held[5][:-2] + "63"] + held[6:], "chat-with-system: the reference run holds"),
            ("another count", TALKS, held[:1] + [held[1].replace("\t10\t", "\t11\t")] + held[2:], "chat: the reference run holds"),
            ("a prompt read without markers", TALKS, held[:3] + [held[3].replace("special", "plain")] + held[4:],
             "chat-in-french: the reference run holds"),
            ("a prompt less", TALKS, held[:1] + held[3:], "chat: no tokens in the outputs of the reference run"),
            ("the tokens of a prompt stated twice, the first time wrong", TALKS,
             held[:5] + [held[5][:-2] + "63"] + held[5:], "bad or duplicate tokens"),
            ("the tokens of a prompt stated twice, the second time wrong", TALKS,
             held[:6] + [held[5][:-2] + "63"] + held[6:], "bad or duplicate tokens"),
            ("the tokens of a prompt stated twice, the same", TALKS, held[:6] + held[5:], "bad or duplicate tokens"),
            ("a line of tokens with nothing after its first word", TALKS, held[:1] + ["tokens"] + held[1:],
             "bad or duplicate tokens"),
            ("a line of tokens cut after its count", TALKS, held[:1] + ["tokens\tearlier\tspecial\t1"] + held[1:],
             "bad or duplicate tokens"),
            ("a line of tokens with a field more", TALKS, held[:1] + ["tokens\tearlier\tspecial\t1\t7\t7"] + held[1:],
             "bad or duplicate tokens"),
            ("a typed marker, held part by part", typed, apart, "62] whole"),
            ("a typed marker, held whole", typed, whole, "62] part by part")]:
        talks.write_text(json.dumps({"conversations": given}), encoding="utf-8")
        outputs.write_text("\n".join(content), encoding="utf-8")
        refused(what, run(*pinned, "--write", target), words, absent=target)
    talks.write_text(json.dumps({"conversations": TALKS}), encoding="utf-8")
    outputs.write_text(outputs_of(TALKS), encoding="utf-8")
    refused("no outputs", run(*pinned[:3], "--outputs", work / "none.tsv", *pinned[5:], "--write", target),
            "no such file", absent=target)

    # A program that fails, or whose answer is not the parts of these conversations.
    for fault, words in [("other token", "line 44 differs"), ("other whole", "line 46 differs"),
                         ("fails", "failed with code 1"), ("a mark of 2", "last: part 10 has the mark 2"),
                         ("half a character", "part 10 of last is not made of whole characters"),
                         ("a token too large", "a token of the whole text of last is no token"),
                         ("no part", "last: the template refuses it: no part"), ("1,001 parts", "last: 1001 parts"),
                         ("one conversation less", "stops inside the parts of last"),
                         ("one conversation more", "answered for more than 4 conversations"),
                         ("one byte more", "answered for more than 4 conversations"),
                         ("half a number", "stops inside the whole text of last"),
                         ("one number less", "stops inside the whole text of last"),
                         ("nothing", "stops inside the parts of chat"),
                         ("a text past the answer", "stops inside part 10 of last"),
                         ("tokens past the answer", "stops inside the whole text of last")]:
        refused(fault, run(*pinned, "--check", record, fault=fault), words)
        if fault not in ("other token", "other whole"):
            refused(f"{fault}, written", run(*pinned, "--write", target, fault=fault), words, absent=target)
    refused("no program", run(work / "absent", *pinned[1:], "--write", target), "no such program", absent=target)
    idle = work / "idle"
    idle.write_bytes(STAND_IN.read_bytes())
    idle.chmod(0o644)
    refused("a program that may not be run", run(idle, *pinned[1:], "--write", target),
            "the program did not run to its end", absent=target)
    # The program named from its own folder is that file, not a command to look for elsewhere.
    for near in ("./reference_chat", "reference_chat"):
        done = run(near, *pinned[1:], "--check", record, folder=work)
        if done.returncode != 0 or "46 lines identical" not in done.stdout:
            failures.append(f"the program named {near} from its folder: {done.returncode} {done.stderr[-300:]!r}")
    refused("no model", run(program, "--model", work / "absent", *pinned[3:], "--write", target), "no such file",
            absent=target)

    # Arguments that do not go together, and a template that is not the pinned one.
    vocabulary, short, wrong = SMALL / "small_vocabulary.tsv", work / "short.jinja", work / "wrong.jinja"
    short.write_bytes(b"{" * 4062)
    wrong.write_bytes(b"{" * 4063)
    small = [program, "--vocabulary", vocabulary, "--conversations", talks]
    for what, arguments, words in [
            ("both actions", pinned + ["--write", target, "--check", record], "not allowed with"),
            ("no action", pinned, "one of the arguments --write --check is required"),
            ("a model and a vocabulary", pinned + ["--vocabulary", vocabulary, "--write", target], "not allowed with"),
            ("a model without outputs", pinned[:3] + pinned[5:] + ["--write", target], "give --model and --outputs together"),
            ("a model with a template", pinned + ["--template", wrong, "--write", target], "give --vocabulary and --template"),
            ("a vocabulary without a template", small + ["--write", target], "give --vocabulary and --template together"),
            ("a vocabulary with outputs", small + ["--template", wrong, "--outputs", outputs, "--write", target],
             "give --model and --outputs together"),
            ("a template one byte short", small + ["--template", short, "--write", target], "not 4063 bytes"),
            ("a template of the same length", small + ["--template", wrong, "--write", target], f"not {SHA256}"),
            ("no template", small + ["--template", work / "none.jinja", "--write", target], "no such file")]:
        refused(what, run(*arguments), words, absent=target)

    # With the pinned template: the file of a small vocabulary, given twice to the program.
    if TEMPLATE is not None:
        folder = work / "given"
        folder.mkdir()
        small += ["--template", TEMPLATE]
        written = run(*small, "--write", record, keep=folder)
        assert written.returncode == 0 and "51 lines written" in written.stdout, written
        lines = record.read_text(encoding="utf-8").split("\n")
        source = read_lines("test", vocabulary)
        bare = vocabulary_file.build(source)
        assert lines[3:] == [f"vocabulary\tsmall_vocabulary.tsv\tbytes={len(bare)}\tfnv:{fnv1a64(bare):016x}",
                             f"template\ttokenizer.chat_template\t4063\t{SHA256}",
                             "count\tconversations\t4"] + expected(TALKS, second=True) + [""], lines
        # In a message of the second run, `~` is a byte.
        assert lines[-2].split("\t")[3].split(" ")[11:13] == ["126", "94"], lines[-2]
        more = [("tokenizer.chat_template", "STRING", Path(TEMPLATE).read_text(encoding="utf-8"))]
        plain = [line.replace("\tuser\t", "\tcontrol\t") for line in source]
        assert plain != source and sorted(path.name for path in folder.iterdir()) == ["no_marker.gguf", "vocabulary.gguf"]
        assert (folder / "vocabulary.gguf").read_bytes() == vocabulary_file.build(source, more)
        assert (folder / "no_marker.gguf").read_bytes() == vocabulary_file.build(plain, more)
        assert Path(TEMPLATE).read_bytes() in (folder / "vocabulary.gguf").read_bytes()
        assert run(*small, "--check", record).returncode == 0
        for fault, words in [("other parts in the second run", "last: the two runs of the program do not write the same"),
                             ("other marks in the second run", "last: the two runs of the program do not write the same"),
                             ("other whole in the second run", "last: the two runs of the program do not write the same"),
                             ("other tokens of the template in the second run",
                              "last: part 10, of the template, has other tokens in the second run")]:
            refused(fault, run(*small, "--write", target, fault=fault), words, absent=target)
        for what, given, words in [("a key given twice", [more[0], more[0]], "is given twice"),
                                   ("a key of the record given again", [("tokenizer.ggml.pre", "STRING", "a")],
                                    "is in the record already"), ("a value of another type", [("a", "UINT32", "b")],
                                                                  "is not a UINT32")]:
            cases.append(what)
            try:
                vocabulary_file.build(source, given)
                failures.append(f"{what}: a file was built")
            except SystemExit as stopped:
                if words not in str(stopped):
                    failures.append(f"{what}: not refused with `{words}`: {stopped}")

# The two committed records, held against the conversations they were written from.
ALTERED = ["answer-last"]
TYPED = ["typed-think", "typed-tool-call", "answer-opens-think", "tool-response-question", "answer-closes-think"]
OTHER_WHOLE = ["new-line-first", "only-new-lines", "answer-with-new-lines", "looks-like-a-turn",
               "typed-end-of-text", "typed-in-system", "typed-in-answer"]
MARKERS = [b"<tool_call>", b"</tool_call>", b"<tool_response>", b"</tool_response>", b"<think>", b"</think>"]
for folder, record, listed, count, second in [(SMALL, "small_tokens.tsv", "small_conversations.json", 31, True),
                                               (PINNED, "conversation_tokens.tsv", "conversations.json", 33, False)]:
    lines = [line.split("\t") for line in read_lines("test", folder / record)]
    entries = json.loads((folder / listed).read_text(encoding="utf-8"))["conversations"]
    head = 3 if second else 2
    assert lines[head - 1] == ["count", "conversations", str(count)] and len(entries) == count, lines[head - 1]
    if second:
        bare = vocabulary_file.build(read_lines("test", folder / "small_vocabulary.tsv"))
        assert lines[0] == ["vocabulary", "small_vocabulary.tsv", f"bytes={len(bare)}", f"fnv:{fnv1a64(bare):016x}"]
        assert lines[1] == ["template", "tokenizer.chat_template", "4063", SHA256], lines[1]
    else:
        assert lines[0] == read_lines("test", folder / "token_ids.tsv")[0].split("\t"), lines[0]
        prompts = {fields[1]: fields[4] for fields in map(lambda line: line.split("\t"), read_lines(
            "test", folder / "reference_outputs.tsv")) if fields[0] == "tokens"}
    at, found = head, {"other whole": [], "typed": [], "altered": []}
    for entry in entries:
        name, messages = entry["name"], entry["messages"]
        assert isinstance(entry.get("shows"), str) and entry["shows"], name
        given = [(message["role"], message["text"].encode("utf-8")) for message in messages]
        for place, (role, text) in enumerate(given):
            assert lines[at] == ["message", name, str(place), role, text.hex() or "-"], lines[at]
            at += 1
        parts = []
        while lines[at][0] == "part":
            kind, named, place, mark, text, counted, tokens = lines[at]
            tokens = [] if tokens == "-" else [int(token) for token in tokens.split(" ")]
            assert named == name and place == str(len(parts)) and mark in ("template", "message"), lines[at]
            assert counted == str(len(tokens)) and lines[at][6] == numbers(tokens), lines[at]
            parts.append((mark, b"" if text == "-" else bytes.fromhex(text), tokens))
            at += 1
        apart = [token for _, _, tokens in parts for token in tokens]
        assert parts and lines[at][:3] == ["whole", name, str(len(lines[at][3].split(" ")))], lines[at]
        if lines[at][3] != numbers(apart):
            found["other whole"].append(name)
        if not second and name in prompts:
            assert prompts[name] == lines[at][3] == numbers(apart), name
        at += 1
        # A user-defined marker in a part that comes from a message: the only texts that
        # the two files of the small vocabulary read otherwise.
        typed = any(marker in text for mark, text, _ in parts if mark == "message" for marker in MARKERS)
        if second:
            assert lines[at][:3] == ["text", name, str(len(lines[at][3].split(" ")))], lines[at]
            assert (lines[at][3] != numbers(apart)) == typed, name
            at += 1
        if typed:
            found["typed"].append(name)
        # The parts that come from the messages are their roles and their texts, in their
        # order; the role of a system message in the first place is written by the template.
        said = [text for mark, text, _ in parts if mark == "message"]
        wanted = [field for role, text in given for field in (role.encode("ascii"), text)]
        if said != wanted[given[0][0] == "system":]:
            found["altered"].append(name)
    assert at == len(lines), (at, len(lines))
    assert found == {"other whole": OTHER_WHOLE, "typed": TYPED, "altered": ALTERED}, found
    if not second:
        assert sorted(set(prompts) & {entry["name"] for entry in entries}) == [
            "chat", "chat-in-french", "chat-with-system"]

assert not failures, "\n" + "\n".join(failures)
print(f"reference_chat.py: the record is kept, and {len(cases)} other cases are refused, "
      f"{'with' if TEMPLATE is not None else 'without'} the part that needs the pinned template; "
      "the two committed records hold with their conversations.")
