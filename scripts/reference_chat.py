#!/usr/bin/env python3
"""Write, or check, what the reference runtime makes of fixed conversations.

The reference runtime is llama.cpp at the pinned revision. Its program reference_chat
runs the chat template that a file stores and gives the text that it writes for a
conversation, part by part, with the tokens of each part cut alone and of the whole
text. This script computes none: it gives the conversations and keeps the answers.

    reference_chat.py <reference_chat> --vocabulary <small_vocabulary.tsv> --template <chat_template.jinja>
                      --conversations <conversations.json> (--write | --check) <tokens.tsv>
    reference_chat.py <reference_chat> --model <file.gguf> --outputs <reference_outputs.tsv>
                      --conversations <conversations.json> (--write | --check) <tokens.tsv>

With --vocabulary, the file given to the program is built from the record of a small
vocabulary, with the pinned template under its key. The program then runs a second time,
on the same vocabulary with its user-defined markers written as control markers: a part
that comes from a message is then read with no marker at all (`text`). With --model, the
three conversations of the reference run must come out as the prompts that --outputs
holds, which another program wrote.
Needs Python 3.9 and nothing else. See docs/TEXT.md.
"""
import argparse
import hashlib
import json
import re
import tempfile
from pathlib import Path

import vocabulary_file
from reference_chat_answer import asked
from reference_record import LONGEST_RECORD, fnv1a64, read_bytes, read_lines, read_pinned, settle, stop
from reference_tokens import without_markers

SCRIPT = "reference_chat.py"
HEADER = [
    "# What llama.cpp, at the pinned revision, writes for fixed conversations, and its tokens.",
    "# Written by scripts/reference_chat.py: do not edit by hand.",
    "# Lines and fields are described in the README.md of this folder.",
]
ROLES, MOST_MESSAGES = ("system", "user", "assistant"), 64
# The chat template of the pinned model, as docs/MODEL.md pins it, and its key in a file.
TEMPLATE = (4063, "30a75d10e60b57e2f260420163dd59720dacf9f63b9a8de070d65dd80a7b30f7")
TEMPLATE_KEY = "tokenizer.chat_template"
# The conversations of the reference run, which its prompts write by hand.
REFERENCE = ("chat", "chat-in-french", "chat-with-system")


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def conversations_of(path):
    """The conversations that a JSON file lists, each name once: a name, what it shows,
    and messages, each a role and a text. Roles and texts are given back as bytes."""
    try:
        entries = json.loads(read_bytes(SCRIPT, path, LONGEST_RECORD).decode("utf-8"))["conversations"]
    except (ValueError, KeyError, TypeError):
        stop(SCRIPT, f"{path}: not a JSON file with `conversations`")
    require(isinstance(entries, list) and entries, f"{path}: `conversations` lists nothing")
    found = []
    for entry in entries:
        require(isinstance(entry, dict) and isinstance(entry.get("name"), str)
                and re.fullmatch(r"[a-z0-9-]+", entry["name"]) is not None, f"{path}: an entry has no name")
        name, messages = entry["name"], entry.get("messages")
        require(isinstance(entry.get("shows"), str) and entry["shows"] != "", f"{name}: nothing says what it shows")
        require(isinstance(messages, list) and 0 < len(messages) <= MOST_MESSAGES,
                f"{name}: no message, or more than {MOST_MESSAGES}")
        for message in messages:
            require(isinstance(message, dict) and set(message) == {"role", "text"} and message["role"] in ROLES
                    and isinstance(message["text"], str), f"{name}: a message is not a role and a text")
        try:
            found.append({"name": name, "messages": [
                {"role": message["role"].encode("ascii"), "text": message["text"].encode("utf-8")}
                for message in messages]})
        except UnicodeEncodeError:
            stop(SCRIPT, f"{name}: a text is not made of whole characters")
    names = [entry["name"] for entry in found]
    twice = sorted({name for name in names if names.count(name) > 1})
    require(not twice, f"several conversations have the same name: {', '.join(twice)}")
    return found


def numbers(tokens):
    return " ".join(map(str, tokens)) or "-"


def apart(parts):
    """The tokens of the parts of a conversation, each cut alone, one after the other."""
    return [token for _, _, tokens in parts for token in tokens]


def same_but_messages(conversations, found, plain):
    """Stop unless the second run wrote the same parts, with the same tokens for the
    parts of the template and for the whole text: only a part that comes from a message
    may have other tokens when the user-defined markers are written as control markers."""
    for entry, (parts, whole), (others, again) in zip(conversations, found, plain):
        require([part[:2] for part in parts] == [part[:2] for part in others] and whole == again,
                f"{entry['name']}: the two runs of the program do not write the same text")
        for place, ((mark, _, tokens), (_, _, read)) in enumerate(zip(parts, others)):
            require(mark == "message" or tokens == read,
                    f"{entry['name']}: part {place}, of the template, has other tokens in the second run")


def held_by_outputs(conversations, found, outputs):
    """Stop unless each conversation of the reference run has, in its recorded outputs,
    the tokens found here, part by part and whole."""
    rows = [s.split("\t") for s in outputs if s.partition("\t")[0] == "tokens"]
    require(all(len(r) == 5 for r in rows) and len({r[1] for r in rows}) == len(rows), "bad or duplicate tokens")
    recorded = {r[1]: r[2:] for r in rows}
    given = {entry["name"]: answer for entry, answer in zip(conversations, found)}
    for name in REFERENCE:
        require(name in given, f"{name}: the conversation of the reference run is not listed")
        require(name in recorded, f"{name}: no tokens in the outputs of the reference run")
        parts, whole = given[name]
        for way, tokens in (("part by part", apart(parts)), ("whole", whole)):
            require(recorded[name] == ["special", str(len(tokens)), numbers(tokens)],
                    f"{name}: the reference run holds {recorded[name]}, the program gives {tokens} {way}")


def lines_of(conversations, found, plain):
    """For each conversation: its messages as given; the parts that the template wrote,
    each with its tokens; the tokens of the whole text; and, with a second run, `text`."""
    lines = []
    for which, (entry, (parts, whole)) in enumerate(zip(conversations, found)):
        name = entry["name"]
        for place, message in enumerate(entry["messages"]):
            lines.append("\t".join(["message", name, str(place), message["role"].decode("ascii"),
                                    message["text"].hex() or "-"]))
        for place, (mark, text, tokens) in enumerate(parts):
            lines.append("\t".join(["part", name, str(place), mark, text.hex() or "-", str(len(tokens)),
                                    numbers(tokens)]))
        lines.append("\t".join(["whole", name, str(len(whole)), numbers(whole)]))
        if plain is not None:
            tokens = apart(plain[which][0])
            lines.append("\t".join(["text", name, str(len(tokens)), numbers(tokens)]))
    return lines


def with_vocabulary(arguments, conversations):
    """The first lines of the record and the two runs of the program, on the file of a
    small vocabulary that stores the pinned template."""
    record = read_lines(SCRIPT, arguments.vocabulary)
    try:
        template = read_pinned(SCRIPT, arguments.template, *TEMPLATE).decode("utf-8")
    except UnicodeDecodeError:
        stop(SCRIPT, f"{arguments.template}: not a text file")
    more = [(TEMPLATE_KEY, "STRING", template)]
    with tempfile.TemporaryDirectory() as temporary:
        model, plain = Path(temporary) / "vocabulary.gguf", Path(temporary) / "no_marker.gguf"
        model.write_bytes(vocabulary_file.build(record, more))
        plain.write_bytes(vocabulary_file.build(without_markers(record), more))
        found = asked(SCRIPT, arguments.program, model, conversations)
        again = asked(SCRIPT, arguments.program, plain, conversations)
    same_but_messages(conversations, found, again)
    bare = vocabulary_file.build(record)
    return [f"vocabulary\t{arguments.vocabulary.name}\tbytes={len(bare)}\tfnv:{fnv1a64(bare):016x}",
            f"template\t{TEMPLATE_KEY}\t{TEMPLATE[0]}\t{TEMPLATE[1]}"], found, again


def with_model(arguments, conversations, outputs):
    """The first line of the record and the run of the program, on a model file."""
    model = arguments.model
    require(model.is_file(), f"{model}: no such file")
    digest = hashlib.sha256()
    with model.open("rb") as stream:
        for piece in iter(lambda: stream.read(1 << 20), b""):
            digest.update(piece)
    found = asked(SCRIPT, arguments.program, model, conversations)
    held_by_outputs(conversations, found, outputs)
    return [f"model\t{model.name}\t{model.stat().st_size}\t{digest.hexdigest()}"], found, None


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("program", type=Path)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--vocabulary", type=Path)
    source.add_argument("--model", type=Path)
    parser.add_argument("--template", type=Path)
    parser.add_argument("--outputs", type=Path)
    parser.add_argument("--conversations", type=Path, required=True)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    require((arguments.vocabulary is None) == (arguments.template is None), "give --vocabulary and --template together")
    require((arguments.model is None) == (arguments.outputs is None), "give --model and --outputs together")
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check else None
    conversations = conversations_of(arguments.conversations)
    if arguments.vocabulary:
        first, found, plain = with_vocabulary(arguments, conversations)
    else:
        first, found, plain = with_model(arguments, conversations, read_lines(SCRIPT, arguments.outputs))
    fresh = first + [f"count\tconversations\t{len(conversations)}"] + lines_of(conversations, found, plain)
    settle(SCRIPT, "Reference conversations", HEADER, fresh, arguments.write, arguments.check, recorded)


if __name__ == "__main__":
    main()
