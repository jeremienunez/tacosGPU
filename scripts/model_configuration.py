#!/usr/bin/env python3
"""Write, or check, the configuration of a model: by default the pinned one.

The configuration is what the file of a dense Qwen3 model fixes about the computation:
its figures, the epsilon of its normalizations, the shape of its attention, its rotary
positions and the tensors that it must hold. It is computed here from a manifest: the
reference one of the pinned file, which the reader of another project wrote, or the
small one of fixtures/configuration. No Rust code and no model file are used. The Rust
tests R01, R02 and R05 compute the same lines. See docs/CONFIGURATION.md.

    model_configuration.py [--manifest <manifest.tsv>] --write <file.tsv>
    model_configuration.py [--manifest <manifest.tsv>] --check <file.tsv>

Needs Python 3.9 and nothing else.
"""
import argparse
import re
import sys
import zlib
from pathlib import Path

import attention_exact
import attention_mirror
import position_exact_rotary as rotary_exact
import position_mirror
from model_census import census, header_counts, require
from model_memory import FIXTURES, length, read_lines, read_manifest
from operator_float32 import fingerprint, from_bits
from operator_mirror import Refused, is_finite

HEADER = [
    "# What a model file fixes about the computation: keys, tensors, figures and plans.",
    "# Written by scripts/model_configuration.py from {}: do not edit by hand.",
    "# Lines and fields are described in fixtures/configuration/README.md.",
]
ARCHITECTURE_KEY, TOKENS = "general.architecture", "tokenizer.ggml.tokens"
# A key of the first family that is not read below, or any key of the second, changes
# what the reference runtime computes, or may: such a file gives no configuration.
FAMILY, FOLDED_FAMILY = "qwen3.", "prism."
COUNTS = {"blocks": "qwen3.block_count", "embedding": "qwen3.embedding_length",
          "kv_heads": "qwen3.attention.head_count_kv", "key_length": "qwen3.attention.key_length",
          "value_length": "qwen3.attention.value_length", "trained_context": "qwen3.context_length",
          "feed_forward": "qwen3.feed_forward_length", "heads": "qwen3.attention.head_count",
          "original_context": "qwen3.rope.scaling.original_context_length"}
WORDS = {"epsilon": "qwen3.attention.layer_norm_rms_epsilon", "freq_base": "qwen3.rope.freq_base",
         "factor": "qwen3.rope.scaling.factor"}
SCALING_KEY, SCALING = "qwen3.rope.scaling.type", "yarn"
READ = {*COUNTS.values(), *WORDS.values(), SCALING_KEY}
FIGURES = ("blocks", "embedding", "heads", "kv_heads", "head", "feed_forward", "vocabulary",
           "trained_context")
# The exact checks of the tables cost a time that grows fast with the values of a head:
# about a second for the 128 of the pinned model, minutes past 512. A limit of this
# script, not of the engine: a longer head gets no record, at once.
LARGEST_HEAD = 256


def is_text(pairs, key, content):
    """The manifest holds the length and the checksum of a text, not the text."""
    data = content.encode()
    return pairs.get(key) == ("STRING", f"{len(data)}:{zlib.crc32(data):08x}")


def token_count(kind, stored):
    """A list of texts, as a manifest writes it: `STRING`, how many they are, the bytes
    that they take in the file and the checksum of these bytes."""
    require(kind == "ARRAY" and stored.startswith("STRING:"), f"{TOKENS}: not a list of texts")
    fields = stored.split(":")
    require(len(fields) == 4, f"{TOKENS}: not four fields")
    count, size = length(TOKENS, fields[1]), length(TOKENS, fields[2])
    require(re.fullmatch(r"[0-9a-f]{8}", fields[3]), f"{TOKENS}: invalid checksum")
    # A text is stored after the 8 bytes of its length.
    require(size >= 8 * count, f"{TOKENS}: under 8 bytes for each text")
    return count


def read_keys(pairs):
    """What the keys declare, each with the type that the engine reads."""
    require(is_text(pairs, ARCHITECTURE_KEY, "qwen3"), "the architecture is not qwen3")
    read = {}
    for name, key in COUNTS.items():
        require(key in pairs, f"{key}: absent")
        kind, stored = pairs[key]
        require(kind == "UINT32" and re.fullmatch(r"[0-9]{1,10}", stored)
                and 0 < int(stored) < 1 << 32, f"{key}: not a positive UINT32")
        read[name] = int(stored)
    for name, key in WORDS.items():
        require(key in pairs, f"{key}: absent")
        kind, stored = pairs[key]
        require(kind == "FLOAT32" and re.fullmatch(r"[0-9a-f]{8}", stored), f"{key}: not a FLOAT32")
        read[name] = from_bits(int(stored, 16))
    require(TOKENS in pairs, f"{TOKENS}: absent")
    read["vocabulary"] = token_count(*pairs[TOKENS])
    require(read["vocabulary"] > 0, f"{TOKENS}: empty")
    require(SCALING_KEY in pairs, f"{SCALING_KEY}: absent")
    require(pairs[SCALING_KEY][0] == "STRING", f"{SCALING_KEY}: not a text")
    require(is_text(pairs, SCALING_KEY, SCALING), f"{SCALING_KEY}: only {SCALING} is read")
    for key in pairs:
        require(not key.startswith(FAMILY) or key in READ, f"{key}: a key of the model that is not read")
        require(not key.startswith(FOLDED_FAMILY), f"{key}: folded weights are not read")
    return read


def plans(read):
    """The shape of the attention and the plan of the positions that the keys lead to."""
    require(is_finite(read["epsilon"]) and read["epsilon"] >= 0.0, f"{WORDS['epsilon']}: not zero or more")
    require(read["key_length"] == read["value_length"], "keys and values of different lengths")
    read["head"] = read["key_length"]
    require(read["heads"] % read["kv_heads"] == 0, "heads of queries that the heads of keys do not divide")
    require(read["head"] % 2 == 0, f"{COUNTS['key_length']}: an odd number of values in a head")
    require(read["head"] <= LARGEST_HEAD, f"{COUNTS['key_length']}: over {LARGEST_HEAD} values in a head, "
            "the limit of this script")
    require(is_finite(read["freq_base"]) and read["freq_base"] > 1.0, f"{WORDS['freq_base']}: not over 1")
    scaling = position_mirror.Yarn(read["factor"], read["original_context"])
    try:
        attention = attention_mirror.plan(read["heads"], read["kv_heads"], read["head"])
        positions = position_mirror.plan(read["head"], read["freq_base"], scaling)
    except Refused as refusal:
        # The base and the counts were checked above: only the factor is left.
        sys.exit(f"model_configuration.py: {WORDS['factor']}: {refusal}")
    # Each word of the two plans is required by the exact checks of their own oracles.
    attention_exact.check_scale(attention)
    _, _, power, slower = rotary_exact.check_plan(read["head"], read["freq_base"], scaling, positions)
    return attention, positions, power, slower


def lines(manifest):
    # The file is opened once: the header line is held against the lines of the same reading.
    held = read_lines(manifest)
    pairs, tensors, _ = read_manifest(manifest, lines=held)
    read = read_keys(pairs)
    attention, positions, power, slower = plans(read)
    outside, block = census(read, tensors)
    header_counts(held, pairs, tensors)
    texts = {ARCHITECTURE_KEY: "STRING\tqwen3", SCALING_KEY: f"STRING\t{SCALING}",
             TOKENS: f"STRINGS\t{read['vocabulary']}"}
    out = [f"key\t{key}\t{texts.get(key) or chr(9).join(pairs[key])}"
           for key in pairs if key in READ or key in texts]
    out += [f"tensor\t{name}\t{kind}\t{'x'.join(map(str, dims))}" for name, kind, dims
            in outside + [(f"blk.N.{name}", kind, dims) for name, kind, dims in block]]
    out.append("\t".join(["figures"] + [f"{name}={read[name]}" for name in FIGURES]))
    out.append(f"epsilon\t{pairs[WORDS['epsilon']][1]}")
    out.append(f"attention\tscale={attention_exact.bits(attention.scale):08x}"
               f"\tqueries={read['heads'] * read['head']}\tkeys={read['kv_heads'] * read['head']}")
    out.append(f"positions\tfreq_base={pairs[WORDS['freq_base']][1]}"
               f"\tfactor={pairs[WORDS['factor']][1]}\toriginal_context={read['original_context']}")
    last = read["trained_context"] - 1
    for position in sorted({0, 1, read["original_context"] - 1, read["original_context"], last}):
        entries = position_mirror.table(positions, position)
        rotary_exact.check_table(positions, position, position_mirror.angles(positions, position),
                                 entries, power, slower)
        out.append(f"table\t{position}\tfnv:{fingerprint(entries):016x}")
    out.append(f"census\ttensors={len(tensors)}")
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--write", type=Path)
    action.add_argument("--check", type=Path)
    parser.add_argument("--manifest", type=Path, default=FIXTURES / "reference_directory.tsv")
    arguments = parser.parse_args()
    fresh = lines(arguments.manifest)
    if arguments.write:
        header = "\n".join(HEADER).format(arguments.manifest.name)
        arguments.write.write_text("\n".join([header] + fresh) + "\n", encoding="utf-8")
        print(f"Configuration written: {len(fresh)} lines.")
    if arguments.check:
        recorded = [line for line in read_lines(arguments.check) if not line.startswith("#")]
        for wanted, found in zip(recorded, fresh):
            require(wanted == found, f"recorded `{wanted}`, computed `{found}`")
        require(len(recorded) == len(fresh), f"{len(recorded)} recorded lines, {len(fresh)} computed")
        print(f"Configuration reproduced: {len(fresh)} lines identical.")


if __name__ == "__main__":
    main()
