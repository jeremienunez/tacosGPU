#!/usr/bin/env python3
"""Stands in for reference_chat in the tests of conversations with thinking: no llama.cpp.

It reads the markers and the template of the file that it is given. Its own rule writes the
text, whatever the template says: for each message `<|im_start|>`, the role, a line end, then
the thinking in a think block if there is one, the text, `<|im_end|>` and a line end; then
`<|im_start|>`, with `<think>` unless the thinking is refused. The markers are written with
the first byte that the template gives them. A token is the number of a marker of the file,
or 1000 and the byte. A conversation without a user is refused. One environment variable
makes the run on the disguised file misbehave in a chosen way.

    reference_chat <file.gguf> < conversations > parts
"""
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from hybrid_directory import header  # noqa: E402

pairs, _ = header(Path(sys.argv[1]).read_bytes())
kinds = pairs["tokenizer.ggml.token_type"][1]
markers = {text.encode(): number for number, text in enumerate(pairs["tokenizer.ggml.tokens"][1]) if kinds[number] != 1}
template = pairs["tokenizer.chat_template"][1].encode()
first = template[template.index(b"|im_start|>") - 1:][:1]
fault = os.environ.get("STAND_IN_THINKING_FAULT", "") if first != b"<" else ""
data, at = sys.stdin.buffer.read(), 0


def number():
    global at
    at += 4
    return struct.unpack_from("<I", data, at - 4)[0]


def field():
    global at
    length = number()
    at += length
    return data[at - length:at]


def tokens(text):
    found, place = [], 0
    while place < len(text):
        marker = next((marker for marker in markers if text.startswith(marker, place)), None)
        found.append(1000 + text[place] if marker is None else markers[marker])
        place += len(marker or b"1")
    return found


def sized(text):
    return struct.pack("<I", len(text)) + text


out = b""
while at < len(data):
    count, think = number(), number()
    messages = [(field(), field(), field()) for _ in range(count)]
    if b"user" not in [role for role, _, _ in messages] and fault != "one run alone refuses":
        out += struct.pack("<I", 0) + sized(b"a trace\n no user" + fault.encode() * (fault == "another reason") + b"\n")
        continue
    text = b""
    for role, content, thinking in messages:
        block = first + b"think>" + thinking + first + b"/think>" if thinking else b""
        text += first + b"|im_start|>" + role + b"\n" + block + content + first + b"|im_end|>\n"
    text += first + b"|im_start|>" + (first + b"think>") * (think != 2)
    text += b"!" * (fault == "another text")
    whole = tokens(text)
    whole[-1] += fault == "another token"
    out += struct.pack("<II", 1, 0) + sized(text) + struct.pack(f"<{2 * len(whole) + 2}I", *([len(whole), *whole] * 2))
sys.stdout.buffer.write(out)
