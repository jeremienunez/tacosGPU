#!/usr/bin/env python3
"""Reference directory of the pinned Bonsai GGUF, read with gguf-py and NumPy.

No code of this repository is used. `--write` rebuilds the manifest and
`--check` compares it with the committed one. Needs Python 3.11 or later,
as the pinned NumPy does, and the gguf-py of llama.cpp at the revision pinned
in docs/MODEL.md.
"""
import argparse
import hashlib
import json
import pathlib
import struct
import sys
import zlib

import numpy as np
from gguf import GGUFReader, GGUFValueType as T

MODEL = "Bonsai-1.7B-Q1_0.gguf"
ARRAY_DTYPES = {
    T.UINT8: "<u1", T.INT8: "<i1", T.UINT16: "<u2", T.INT16: "<i2", T.UINT32: "<u4",
    T.INT32: "<i4", T.FLOAT32: "<f4", T.BOOL: "?", T.UINT64: "<u8", T.INT64: "<i8",
    T.FLOAT64: "<f8",
}
Q1_WEIGHTS, Q1_BYTES = 128, 18


def crc(data):
    return f"{zlib.crc32(data) & 0xffffffff:08x}"


def require(condition, message):
    """Stop with a message; unlike `assert`, this is never compiled away."""
    if not condition:
        sys.exit(f"reference refused: {message}")


def stored_string(text):
    raw = text.encode("utf-8")
    return struct.pack("<Q", len(raw)) + raw


def value_text(field):
    """Type and value of one metadata pair; long values as length and checksum."""
    kind, value = field.types[0], field.contents()
    if kind == T.ARRAY:
        element = field.types[-1]
        if element == T.STRING:
            payload = b"".join(stored_string(item) for item in value)
        else:
            payload = np.asarray(value, dtype=ARRAY_DTYPES[element]).tobytes()
        return f"ARRAY\t{element.name}:{len(value)}:{len(payload)}:{crc(payload)}"
    if kind == T.STRING:
        raw = value.encode("utf-8")
        return f"STRING\t{len(raw)}:{crc(raw)}"
    if kind in (T.FLOAT32, T.FLOAT64):
        stored = field.parts[-1].tobytes()
        return f"{kind.name}\t{int.from_bytes(stored, 'little'):0{2 * len(stored)}x}"
    if kind == T.BOOL:
        return f"BOOL\t{'true' if value else 'false'}"
    return f"{kind.name}\t{int(value)}"


def stored_bytes(tensor):
    """The tensor as stored in the file: a view, copied only if it is not contiguous."""
    view = memoryview(tensor.data)
    return view.cast("B") if view.c_contiguous else memoryview(tensor.data.tobytes())


def tensor_text(tensor):
    """Name, type, shape, position, size and checksums of one tensor."""
    payload = stored_bytes(tensor)
    require(len(payload) == tensor.n_bytes, f"{tensor.name}: payload size")
    dims = "x".join(str(int(dim)) for dim in tensor.shape)
    line = (f"tensor\t{tensor.name}\t{tensor.tensor_type.name}\t{dims}\t"
            f"{tensor.data_offset}\t{tensor.n_bytes}\tpayload={crc(payload)}")
    if tensor.tensor_type.name != "Q1_0":
        return line
    # A Q1_0 block: one little-endian binary16 scale, then 128 sign bits, low bit first.
    blocks = np.frombuffer(payload, dtype=np.uint8).reshape(-1, Q1_BYTES)
    first_row = blocks[:int(tensor.shape[0]) // Q1_WEIGHTS]
    scale = first_row[:, :2].copy().view("<f2").astype("<f4")
    positive = np.unpackbits(first_row[:, 2:], axis=1, bitorder="little").astype(bool)
    row = np.where(positive, scale, -scale).astype("<f4")
    return (f"{line}\tblocks={len(blocks)}\tscales={crc(blocks[:, :2].tobytes())}"
            f"\trow0={crc(row.tobytes())}")


def tokenizer_text(reader, folder):
    """Refuse a GGUF whose vocabulary, merges or template differ from the pinned files."""
    official = json.loads((folder / "tokenizer.json").read_text(encoding="utf-8"))
    by_id = {index: token for token, index in official["model"]["vocab"].items()}
    by_id.update({added["id"]: added["content"] for added in official["added_tokens"]})
    require(sorted(by_id) == list(range(len(by_id))), "token identifiers are not contiguous")
    tokens = reader.fields["tokenizer.ggml.tokens"].contents()
    require(tokens == [by_id[index] for index in range(len(by_id))], "vocabulary differs")
    merges = [pair if isinstance(pair, str) else " ".join(pair)
              for pair in official["model"]["merges"]]
    require(merges == reader.fields["tokenizer.ggml.merges"].contents(), "merges differ")
    template = (folder / "chat_template.jinja").read_bytes()
    stored = reader.fields["tokenizer.chat_template"].contents().encode("utf-8")
    require(stored == template, "chat template differs")
    return f"tokenizer\ttokens={len(tokens)}\tmerges={len(merges)}\ttemplate_bytes={len(template)}"


def manifest(folder):
    path = folder / MODEL
    reader = GGUFReader(path)
    with path.open("rb") as stream:  # hashed in pieces, never held whole in memory
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    pairs = [(name, field) for name, field in reader.fields.items()
             if not name.startswith("GGUF.")]
    sizes = [tensor.n_bytes for tensor in reader.tensors]
    ends = [tensor.data_offset + tensor.n_bytes for tensor in reader.tensors]
    lines = [
        "# Reference directory of the pinned Bonsai 1.7B Q1_0 GGUF. Do not edit by hand.",
        "# Written by scripts/model_reference.py with gguf-py (llama.cpp 868803eb) and NumPy.",
        "# Checksums are CRC-32. Floats are the hexadecimal bits of the stored value.",
        f"file\t{MODEL}\t{path.stat().st_size}\t{digest}",
        (f"header\tversion={reader.fields['GGUF.version'].contents()}"
         f"\talignment={reader.alignment}\tpairs={len(pairs)}\ttensors={len(reader.tensors)}"
         f"\tdata_offset={reader.data_offset}\ttensor_bytes={sum(sizes)}"
         f"\trequired_len={max(ends)}"),
        tokenizer_text(reader, folder),
    ]
    lines += [f"meta\t{name}\t{value_text(field)}" for name, field in pairs]
    lines += [tensor_text(tensor) for tensor in reader.tensors]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=pathlib.Path, help="where fetch_pinned_model.sh put the files")
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=pathlib.Path, metavar="MANIFEST")
    action.add_argument("--check", type=pathlib.Path, metavar="MANIFEST")
    arguments = parser.parse_args()
    require(sys.version_info >= (3, 11), "Python 3.11 or later is needed")
    text = manifest(arguments.folder)
    if arguments.write:
        arguments.write.write_text(text, encoding="utf-8")
        print(f"Reference manifest written: {len(text.splitlines())} lines.")
        return
    committed = arguments.check.read_text(encoding="utf-8")
    if committed != text:
        old_lines, new_lines = committed.splitlines(), text.splitlines()
        differing = [f"committed: {old}\nreference: {new}"
                     for old, new in zip(old_lines, new_lines) if old != new]
        sys.exit(f"reference manifest differs ({len(old_lines)} committed lines, "
                 f"{len(new_lines)} from the reference):\n" + "\n".join(differing[:5]))
    print(f"Reference manifest reproduced: {len(text.splitlines())} lines identical.")


if __name__ == "__main__":
    main()
