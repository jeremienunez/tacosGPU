#!/usr/bin/env python3
"""Write the directory of a GGUF v3 file as text, without its weights.

    hybrid_manifest.py <file, or its first bytes> [--check <manifest>]

One line per pair, then one line per tensor. A list, or a long text, is given
by its length and the SHA-256 of its stored bytes, so that the manifest holds
neither the vocabulary nor the template. Shares no code with the Rust reader.
"""
import argparse
import hashlib
import pathlib
import struct
import sys

SCALARS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}
NAMES = {0: "u8", 1: "i8", 2: "u16", 3: "i16", 4: "u32", 5: "i32", 6: "f32", 7: "bool",
         8: "string", 9: "array", 10: "u64", 11: "i64", 12: "f64"}


class Reader:
    def __init__(self, data):
        self.data, self.at = data, 0

    def take(self, size):
        end = self.at + size
        if end > len(self.data):
            raise SystemExit("the bytes end inside the directory")
        piece, self.at = self.data[self.at:end], end
        return piece

    def number(self, code):
        return struct.unpack("<" + code, self.take(struct.calcsize("<" + code)))[0]

    def text(self):
        return self.take(self.number("Q"))

    def value(self):
        """The type and the value of one pair, as the manifest writes them."""
        kind = self.number("I")
        if kind == 8:
            stored = self.text()
            if len(stored) > 80 or not stored.decode().isprintable():
                return f"string:{len(stored)}", hashlib.sha256(stored).hexdigest()
            return "string", stored.decode()
        if kind != 9:
            code = SCALARS[kind]
            if code == "f":
                word = self.number("I")
                return "f32", f"{word:08x}"
            return NAMES[kind], str(self.number(code)).lower()
        inner, count = self.number("I"), self.number("Q")
        start = self.at
        items = [self.text() if inner == 8 else self.number(SCALARS[inner]) for _ in range(count)]
        label = f"array:{NAMES[inner]}:{count}"
        if inner != 8 and count <= 8:
            return label, ",".join(str(item).lower() for item in items)
        return label, hashlib.sha256(self.data[start:self.at]).hexdigest()


def manifest(data):
    reader = Reader(data)
    magic, version = reader.take(4), reader.number("I")
    if magic != b"GGUF" or version != 3:
        raise SystemExit("not a GGUF v3 file")
    tensors, pairs = reader.number("Q"), reader.number("Q")
    lines = [f"counts\t{pairs}\t{tensors}"]
    for _ in range(pairs):
        key = reader.text().decode()
        lines.append("\t".join(("pair", key, *reader.value())))
    for _ in range(tensors):
        name = reader.text().decode()
        dims = [reader.number("Q") for _ in range(reader.number("I"))]
        kind, offset = reader.number("I"), reader.number("Q")
        lines.append(f"tensor\t{name}\t{kind}\t{','.join(map(str, dims))}\t{offset}")
    lines.append(f"data\t{(reader.at + 31) // 32 * 32}")
    return lines


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("file", type=pathlib.Path)
    parser.add_argument("--check", type=pathlib.Path)
    options = parser.parse_args()
    lines = manifest(options.file.read_bytes())
    if options.check is None:
        print("\n".join(lines))
        return
    committed = options.check.read_text(encoding="utf-8").splitlines()
    committed = [line for line in committed if not line.startswith("#")]
    if lines != committed:
        differing = [pair for pair in zip(lines, committed) if pair[0] != pair[1]][:5]
        sys.exit(f"{options.check} differs: {len(lines)} and {len(committed)} lines, {differing}")
    print(f"{options.check}: {len(lines)} lines reproduced")


if __name__ == "__main__":
    main()
