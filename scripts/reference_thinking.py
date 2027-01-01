#!/usr/bin/env python3
"""Write, or check, what the reference runtime makes of conversations that carry thinking.

The reference runtime is llama.cpp at the revision of the hybrid files. Its program
reference_chat runs the chat template that a file stores, with the thinking of the model
asked, refused, or not chosen, and gives the tokens of the whole text, as its server
reads them. This script computes none: it gives the conversations and keeps the answers.

    reference_thinking.py <reference_chat> --model <file.gguf> [--model <file.gguf> ...]
                          [--vocabulary <thinking_vocabulary.tsv>]
                          --conversations <conversations.json> (--write | --check) <tokens.tsv>

Each model file gives its chat template, which must be one of the known ones, and its
vocabulary. With --vocabulary, the files give their templates alone: the vocabulary is the
small one of the record. Files of the same template must give the same tokens.
The program runs a second time on each file with its markers under a disguise (see
disguised_markers.py): a marker typed in a message is then ordinary text (`text`).
No weight is read. Needs Python 3.9 and nothing else. See docs/TEXT.md.
"""
import argparse
import hashlib
import tempfile
from pathlib import Path

import vocabulary_file
from disguised_markers import DISGUISE, TEMPLATE, disguised, markers_of, shown
from hybrid_directory import FIRST_READ, header, header_of
from reference_chat_answer import Refused, asked
from reference_record import fnv1a64, read_lines, settle, stop
from reference_talks import conversations_of

SCRIPT = "reference_thinking.py"
HEADER = [
    "# What llama.cpp, at the revision of the hybrid files, makes of conversations with thinking.",
    "# Written by scripts/reference_thinking.py: do not edit by hand.",
    "# Lines and fields are described in fixtures/text/README.md.",
]
# The chat templates that the engine writes, by their SHA-256, with the names of the records.
LAYOUTS = {
    "a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715": "bonsai-2",
    "c3cf9e34abf4f9e36c2d72165aa9c132d3e2a725b6c2586aaa3a8af9d7a81041": "bonsai-2.5",
}
# What is asked of the thinking; the ways that give the same tokens share a line.
WAYS = ("unset", "on", "off")


def require(condition, message):
    if not condition:
        stop(SCRIPT, message)


def reason(refusal):
    """The sentence that a template gives when it refuses, out of what the runtime adds."""
    lines = [line.strip() for line in str(refusal).split("\n") if line.strip()]
    require(lines, "a refusal gives no reason")
    return lines[-1].replace("\t", " ")


def start_of(path):
    """The start of a model file, its directory included."""
    with path.open("rb") as stream:
        data = stream.read(FIRST_READ)
    try:
        header(data)
    except Exception as error:  # a directory that does not fit, or is not one
        stop(SCRIPT, f"{path}: its directory cannot be read: {error!r}")
    return data


def files_of(path, vocabulary, folder):
    """The layout of a model file, the markers that a person could type, and the two files
    that the program is given: as it is, and under the disguise."""
    template = header_of(path)[0].get(TEMPLATE, ("STRING", ""))[1]
    stored = template.encode("utf-8")
    digest = hashlib.sha256(stored).hexdigest()
    require(digest in LAYOUTS, f"{path}: its chat template is not a known one")
    plain, other = path, folder / "disguised.gguf"
    if vocabulary is not None:
        data, size = vocabulary_file.build(vocabulary, [(TEMPLATE, "STRING", template)]), 0
        plain = folder / "vocabulary.gguf"
        plain.write_bytes(data)
    else:
        data, size = start_of(path), path.stat().st_size
    with other.open("wb") as stream:
        stream.write(disguised(data))
        # The weights are not copied: the file only has their length.
        stream.truncate(max(size, len(data)))
    return (LAYOUTS[digest], len(stored), digest), markers_of(header(data)[0]), plain, other


def whole(answer):
    return b"".join(text for _, text, _ in answer[0]), answer[1]


def held(entry, first, second, markers):
    """The tokens of a conversation as the server reads it, and with typed markers read as
    text: the two runs must write the same text, and differ on a typed marker alone."""
    name = f"{entry['name']} ({entry['think']})"
    given = [message[field] for message in entry["messages"] for field in ("text", "thinking")]
    require(not any(DISGUISE in field for field in given), f"{name}: a text holds the byte of the disguise")
    require(isinstance(first, Refused) == isinstance(second, Refused), f"{name}: one run alone refuses it")
    if isinstance(first, Refused):
        require(reason(first) == reason(second), f"{name}: the two runs give two reasons")
        return ("refused", reason(first))
    (text, tokens), (hidden, apart) = whole(first), whole(second)
    require(shown(hidden) == text, f"{name}: the two runs do not write the same text")
    typed = any(marker in field for marker in markers for field in given)
    require(typed or tokens == apart, f"{name}: no marker is typed, and the two runs differ")
    return ("whole", tokens, apart)


def answers_of(arguments, path, conversations, vocabulary):
    """The layout of a file, and the lines that the program's answers for it make."""
    asks = [dict(entry, think=think) for entry in conversations for think in WAYS]
    with tempfile.TemporaryDirectory() as temporary:
        layout, markers, plain, other = files_of(path, vocabulary, Path(temporary))
        runs = [asked(SCRIPT, arguments.program, file, asks, refusals=True) for file in (plain, other)]
    found = [held(*one, markers) for one in zip(asks, *runs)]
    lines = []
    for place, entry in enumerate(conversations):
        ways = dict(zip(WAYS, found[place * len(WAYS):]))
        for answer in dict.fromkeys(map(repr, ways.values())):
            same = [way for way in WAYS if repr(ways[way]) == answer]
            kind, *rest = ways[same[0]]
            start = [layout[0], entry["name"], ",".join(same)]
            if kind == "refused":
                lines.append("\t".join(["refused", *start, rest[0]]))
                continue
            lines += ["\t".join([what, *start, str(len(tokens)), " ".join(map(str, tokens))])
                      for what, tokens in zip(("whole", "text"), rest) if what == "whole" or tokens != rest[0]]
    return layout, lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("program", type=Path)
    parser.add_argument("--model", type=Path, action="append", required=True)
    parser.add_argument("--vocabulary", type=Path)
    parser.add_argument("--conversations", type=Path, required=True)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    arguments = parser.parse_args()
    recorded = read_lines(SCRIPT, arguments.check) if arguments.check else None
    conversations = conversations_of(SCRIPT, arguments.conversations, thinking=True)
    vocabulary = read_lines(SCRIPT, arguments.vocabulary) if arguments.vocabulary else None
    fresh, seen = [], {}
    if vocabulary is not None:
        bare = vocabulary_file.build(vocabulary)
        fresh.append(f"vocabulary\t{arguments.vocabulary.name}\tbytes={len(bare)}\tfnv:{fnv1a64(bare):016x}")
    for path in arguments.model:
        require(path.is_file(), f"{path}: no such file")
        layout, lines = answers_of(arguments, path, conversations, vocabulary)
        fresh.append("\t".join(["model", path.name, str(path.stat().st_size), layout[0]]))
        require(seen.setdefault(layout, lines) == lines, f"{path}: other tokens than a file of the same template")
    fresh += ["\t".join(map(str, ("layout", *layout))) for layout in seen]
    fresh.append(f"count\tconversations\t{len(conversations)}")
    fresh += messages_of(conversations)
    fresh += [line for lines in seen.values() for line in lines]
    settle(SCRIPT, "Conversations with thinking", HEADER, fresh, arguments.write, arguments.check, recorded)


def messages_of(conversations):
    """A line for each message that was given: its role, its text, its thinking."""
    return ["\t".join(["message", entry["name"], str(place), message["role"].decode("ascii"),
                       message["text"].hex() or "-", message["thinking"].hex() or "-"])
            for entry in conversations for place, message in enumerate(entry["messages"])]


if __name__ == "__main__":
    main()
