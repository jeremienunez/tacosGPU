"""What the program reference_chat is given, and what it answers.

The program reads conversations and answers, for each, the parts of the text that the
chat template of a file wrote, with the tokens of each part, and the tokens of the whole
text. Every number is little-endian, on 32 bits. Nothing here computes a token.
"""
import struct
import subprocess

from reference_record import stop

# Longer than any run: the vocabulary of the pinned file loads in a few seconds.
SECONDS = 300
# The two marks of a part: written by the template, or come from a message.
MARKS = {0: "template", 1: "message"}
# No conversation of the records comes near this.
MOST_PARTS = 1000


def packed(conversations):
    """Conversations as the program reads them: the count of the messages, then the role
    and the text of each, each as its length in bytes followed by its bytes."""
    out = b""
    for entry in conversations:
        out += struct.pack("<I", len(entry["messages"]))
        for message in entry["messages"]:
            for field in (message["role"], message["text"]):
                out += struct.pack("<I", len(field)) + field
    return out


class Answer:
    """The bytes that the program answered, read from their start."""

    def __init__(self, script, data):
        self.script, self.data, self.place = script, data, 0

    def number(self, what):
        if self.place + 4 > len(self.data):
            stop(self.script, f"the answer of the program stops inside {what}")
        value, = struct.unpack_from("<I", self.data, self.place)
        self.place += 4
        return value

    def tokens(self, what):
        count = self.number(what)
        if count > (len(self.data) - self.place) // 4:
            stop(self.script, f"the answer of the program stops inside {what}")
        found = list(struct.unpack_from(f"<{count}I", self.data, self.place))
        self.place += 4 * count
        if any(token >= 1 << 31 for token in found):
            stop(self.script, f"a token of {what} is no token")
        return found

    def text(self, what):
        length = self.number(what)
        if length > len(self.data) - self.place:
            stop(self.script, f"the answer of the program stops inside {what}")
        found = self.data[self.place:self.place + length]
        self.place += length
        try:
            found.decode("utf-8")
        except UnicodeDecodeError:
            stop(self.script, f"{what} is not made of whole characters")
        return found


def asked(script, program, model, conversations):
    """What one run of the program answers for these conversations with this file: for
    each, its parts, each a mark, a text and its tokens, then the tokens of the whole
    text. The answer must be that and nothing else."""
    if not program.is_file():
        stop(script, f"{program}: no such program")
    try:
        done = subprocess.run([str(program.absolute()), str(model)], input=packed(conversations), capture_output=True,
                              timeout=SECONDS, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        stop(script, f"the program did not run to its end: {error}")
    if done.returncode != 0:
        stop(script, f"the program failed with code {done.returncode}:\n"
             f"{done.stderr[-2000:].decode('utf-8', 'replace')}")
    answer, found = Answer(script, done.stdout), []
    for entry in conversations:
        name = entry["name"]
        count = answer.number(f"the parts of {name}")
        if not 0 < count <= MOST_PARTS:
            stop(script, f"{name}: {count} parts")
        parts = []
        for place in range(count):
            mark = answer.number(f"part {place} of {name}")
            if mark not in MARKS:
                stop(script, f"{name}: part {place} has the mark {mark}")
            text = answer.text(f"part {place} of {name}")
            parts.append((MARKS[mark], text, answer.tokens(f"part {place} of {name}")))
        found.append((parts, answer.tokens(f"the whole text of {name}")))
    if answer.place != len(answer.data):
        stop(script, f"the program answered for more than {len(conversations)} conversations")
    return found
