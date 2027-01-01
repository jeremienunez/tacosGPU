#!/usr/bin/env python3
"""Stands in for reference_chat in the tests: no llama.cpp.

It reads conversations as reference_chat.py writes them. For each message it writes
five parts: `[` from the template, the role from the message, `:` from the template,
the text from the message, `]` from the template; then `>` from the template. A token
is a byte, but for two characters that play the markers: `^`, a control marker, is
token 301 where markers are read, which a part from a message is not; `~`, a
user-defined marker, is token 300 everywhere, unless the file is named
`no_marker.gguf`, where a part from a message keeps it as a byte. One environment
variable makes it misbehave in a chosen way, late in its answer; another names a
folder in which it keeps a copy of the file that it was given.

    reference_chat <file.gguf> < conversations > parts
"""
import os
import struct
import sys
from pathlib import Path

fault = os.environ.get("STAND_IN_CHAT_FAULT", "")
if len(sys.argv) != 2 or not Path(sys.argv[1]).is_file():
    sys.exit("stand-in: reference_chat takes one file")
if fault == "fails":
    sys.exit("stand-in: asked to fail")
second = Path(sys.argv[1]).name == "no_marker.gguf"
if os.environ.get("STAND_IN_CHAT_KEEP"):
    (Path(os.environ["STAND_IN_CHAT_KEEP"]) / Path(sys.argv[1]).name).write_bytes(Path(sys.argv[1]).read_bytes())
data, at, conversations = sys.stdin.buffer.read(), 0, []
while at < len(data):
    count, think = struct.unpack_from("<II", data, at)
    if think not in (0, 1, 2):
        sys.exit("stand-in: a conversation says nothing of thinking")
    at += 8
    messages = []
    for _ in range(3 * count):
        length, = struct.unpack_from("<I", data, at)
        messages.append(data[at + 4:at + 4 + length])
        at += 4 + length
    conversations.append(messages)


def tokens(text, message):
    marker = {ord("^"): ord("^") if message else 301, ord("~"): ord("~") if message and second else 300}
    return [marker.get(byte, byte) for byte in text]


answers = []
for messages in conversations:
    parts = []
    for role, text in zip(messages[::3], messages[1::3]):
        parts += [(0, b"["), (1, role), (0, b":"), (1, text), (0, b"]")]
    parts.append((0, b">"))
    whole = tokens(b"".join(text for _, text in parts), False)
    answers.append(([[mark, text, tokens(text, mark == 1)] for mark, text in parts], whole))

parts, whole = answers[-1]
if fault == "other token":
    parts[-2][2] = [token + 1 for token in parts[-2][2]]
elif fault == "other whole":
    whole[-1] += 1
elif fault == "a mark of 2":
    parts[-1][0] = 2
elif fault == "half a character":
    parts[-1][1] = b"\xc3"
elif fault == "a token too large":
    whole[-1] = 1 << 31
elif fault == "no part":
    parts.clear()
elif fault == "1,001 parts":
    parts.extend([[0, b"", []]] * (1001 - len(parts)))
elif fault == "one conversation less":
    answers.pop()
elif fault == "one conversation more":
    answers.append(answers[-1])
elif second and fault == "other parts in the second run":
    parts[-1][1] = b"}"
elif second and fault == "other marks in the second run":
    parts[-1][0] = 1
elif second and fault == "other tokens of the template in the second run":
    parts[-1][2] = [0]
elif second and fault == "other whole in the second run":
    whole[-1] += 1


def listed(numbers, more=0):
    """A count, then the numbers; `more` is added to the count that is stated."""
    return struct.pack(f"<{len(numbers) + 1}I", len(numbers) + more, *numbers)


out = b""
for parts, whole in answers:
    last = parts is answers[-1][0]
    out += struct.pack("<I", len(parts))
    if not parts:
        out += struct.pack("<I", 7) + b"no part"
        continue
    for place, (mark, text, found) in enumerate(parts):
        longer = 100 if last and place == len(parts) - 1 and fault == "a text past the answer" else 0
        out += struct.pack("<II", mark, len(text) + longer) + text + listed(found)
    out += listed(whole, 9 if last and fault == "tokens past the answer" else 0)
out = {"half a number": out[:-1], "one number less": out[:-4], "nothing": b"",
       "one byte more": out + b"\0"}.get(fault, out)
sys.stdout.buffer.write(out)
