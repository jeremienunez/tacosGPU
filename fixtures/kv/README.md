# What the formats of the KV cache must give

Written by [kv_oracle.py](../../scripts/kv_oracle.py), which shares no code with the Rust crate.
Do not edit these files by hand.

```sh
python3 scripts/kv_oracle.py --check fixtures/kv
python3 scripts/kv_oracle.py --write fixtures/kv
```

Fields are separated by tabs. A line that starts with `#` is a comment. A 32-bit value is its word,
eight hexadecimal digits; a 16-bit one has four.

## sixteen_bits.tsv

| Line | Fields |
|---|---|
| `value` | a 32-bit value, the 16 bits that store it, the 32-bit value read back |
| `sweep` | first word, last word, step, how many values, and the fingerprint of those read back |

The [script](../../scripts/kv_sixteen_bits.py) packs each number with the binary16 of Python, to the
nearest, ties to even. One that rounds to less than 2^-14, the smallest normal number, is stored as
zero, without a sign: every number under 2^-14 - 2^-25. Above 65,504 a number is stored as 65,504. The fingerprint is the one of the [operators](../operators/README.md#values).
