#!/usr/bin/env python3
"""Write the campaign of pieces: many texts, and where the reference runtime cuts them.

The campaign is the one of the study of 2026-12-26 on the cut of Unicode text: 133,481
texts in six families, always the same ones, in this order.

- the texts of the record of pieces;
- the stretches of ordinary text of the prompts of the reference run, cut at their markers;
- every string of 1 to 4 symbols among 18;
- 20,000 mixes of 1 to 54 characters among 62, drawn with a fixed seed;
- every character, 512 at a time, each between `a` and `b!`;
- 73 long repeats of a short text, up to 1,048,577 bytes.

    reference_campaign.py <reference_pieces> --texts <piece_texts.json>
                          --prompts <prompts.json> --folder <empty folder>

Two files are written in the folder, for the test of the engine: cases.bin, the length
of each text as a little-endian 32-bit number and then its bytes; ends.bin, for each
text the count of its pieces and then the place after each. Both must have the SHA-256
written below, which are those of the files of the study: otherwise nothing is written.
Needs Python 3.9 and nothing else. See docs/TOKENIZER.md.
"""
import argparse
import hashlib
import random
import re
from itertools import product
from pathlib import Path

from reference_pieces import cut, packed, require, texts_of
from reference_record import listed, stop

SCRIPT = "reference_campaign.py"
CASES_SHA256 = "825aef9206ace1c13bbbed5c2d5f2ea001df253caaabf63b5983319ec9c8dd60"
ENDS_SHA256 = "f15121ac3369710787639062b7a7e1dc60c7c0b7c66f1c4b688ee35729fbfbfa"
# 18 symbols that the rules tell apart: a letter, a digit, white spaces and line ends, a
# sign, what makes a contraction, and characters of two, three and four bytes.
SYMBOLS = ["a", "7", " ", "\t", "\r", "\n", "!", "'", "R", "e", "\u017f", "\u0085", "\ufeff", "\u0e39",
           "\u00e9", "\u2163", "\u4e2d", "\U0001f642"]
# What the mixes draw from: the symbols, the letters of the contractions, signs and
# letters of several scripts, marks, white spaces, and characters of later Unicode.
MIXED = SYMBOLS + list("sStTmMdDvVrElL:-?+\u064f\u094d\u6f22\u0915\u03a9\u0639\u2764\u0e2f") + [
    "\x00", "\u200d", "\u0301", "\ufe0f", "\u2029", "\xa0", "\u3000", "\u2028", "\U00010d40",
    "\u088f", "\u2007", "\u00b2", "\U0001f1ee", "\U0001f1f9", "\u00ad", "\u2067", "\U00031350", "\U0002ebf0"]
SEED = 2262026
# A marker of a prompt: the tokenizer takes it out before the cut.
MARKER = re.compile(r"(<\|[^|]*\|>|</?(?:think|tool_call)>)")
REPEATED = ["a", "\t", " ", "!", "\u6f22", "\u0301", "\U0001f44d", "\n \t", "\r\n", "\u3000"]
LENGTHS = (63, 64, 65, 4095, 4096, 4097, 65536)


def stretches(prompts):
    """The stretches of ordinary text of the prompts: a prompt whose markers are read is
    cut at each of them, and an empty stretch is left out."""
    found = []
    for prompt in prompts:
        require(SCRIPT, isinstance(prompt.get("special"), bool), f"{prompt['name']}: no `special`")
        parts = MARKER.split(prompt["text"]) if prompt["special"] else [prompt["text"]]
        found += [part for place, part in enumerate(parts) if place % 2 == 0 and part]
    return found


def families(texts, prompts):
    """Each family and its texts, in the order of the campaign."""
    draw = random.Random(SEED)
    yield "record", texts
    yield "prompts", stretches(prompts)
    yield "strings", ["".join(symbols) for length in range(1, 5) for symbols in product(SYMBOLS, repeat=length)]
    yield "mixes", ["".join(draw.choices(MIXED, k=draw.randint(1, 54))) for _ in range(20000)]
    yield "characters", ["".join("a" + chr(point) + "b!" for point in range(start, start + 512))
                         for start in range(0, 0x110000, 512) if not 0xD800 <= start < 0xE000]
    yield "repeats", [text * length + "X" for text in REPEATED for length in LENGTHS] + [
        " " * 1048576 + "A", "a" * 1048576, "A!2" * 300000 + "\n"]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("program", type=Path)
    parser.add_argument("--texts", type=Path, required=True)
    parser.add_argument("--prompts", type=Path, required=True)
    parser.add_argument("--folder", type=Path, required=True)
    arguments = parser.parse_args()
    folder = arguments.folder
    require(SCRIPT, folder.is_dir() and not any(folder.iterdir()), f"{folder}: not an empty folder")
    entries, _ = texts_of(SCRIPT, arguments.texts)
    prompts = listed(SCRIPT, arguments.prompts, "prompts")
    counts, texts = [], []
    for name, family in families([entry["text"] for entry in entries], prompts):
        counts.append(f"{name} {len(family)}")
        try:
            texts += [text.encode("utf-8") for text in family]
        except UnicodeEncodeError:
            stop(SCRIPT, f"a text of the family {name} is not made of whole characters")
    cases = packed(texts)
    found = hashlib.sha256(cases).hexdigest()
    # The SHA-256 holds the count too: each text is written after its length.
    require(SCRIPT, found == CASES_SHA256,
            f"not the texts of the campaign: {len(texts)} texts ({', '.join(counts)}), SHA-256 {found}")
    answer, ends = cut(SCRIPT, arguments.program, texts)
    found = hashlib.sha256(answer).hexdigest()
    require(SCRIPT, found == ENDS_SHA256, f"not the ends of the campaign: SHA-256 {found}")
    (folder / "cases.bin").write_bytes(cases)
    (folder / "ends.bin").write_bytes(answer)
    print(f"Campaign of pieces: {len(texts)} texts ({', '.join(counts)}), "
          f"{sum(len(found) for found in ends)} ends, written in {folder}.")


if __name__ == "__main__":
    main()
