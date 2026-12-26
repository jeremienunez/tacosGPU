# Records of the tokenizer

Four small text files say what the tokenizer must do, and none of them was written by
the engine. The [tokenizer page](../../docs/TOKENIZER.md) explains each rule.

| File | What it holds | Written by |
|---|---|---|
| `character_classes.tsv` | the letters, the numbers and the white spaces, as runs of code points | [reference_classes.py](../../scripts/reference_classes.py), from the source of llama.cpp |
| `small_vocabulary.tsv` | a vocabulary of 331 tokens and 72 merges, made for the tests | hand |
| `small_texts.json` | 110 texts for this vocabulary, each with what it is there for | hand |
| `small_tokens.tsv` | the tokens of each of these texts, read both ways | [reference_tokens.py](../../scripts/reference_tokens.py), from the program `llama-tokenize` of llama.cpp |

Fields are separated by tabs. Lines that start with `#` are comments. Do not edit the
two written records by hand: the "Reference runtime" workflow writes them again and
wants the same lines, on x86-64 and on ARM64.

## Classes of characters

The reference runtime cuts a text by looking at each character: a letter, a number, a
white space, or none of these. Its source holds a table of them, and the record is that
table and nothing else.

| First field | Then |
|---|---|
| `source` | the repository, the revision and the file that were read, with the length and the SHA-256 of the file |
| `count` | a class, how many runs it has, and how many code points |
| `letter`, `number`, `space` | the first and the last code point of one run, in hexadecimal |

The [Rust tables](../../crates/tacosgpu-core/src/tokenizer/class_letters.rs) are written from this record by
[tokenizer_table.py](../../scripts/tokenizer_table.py), and the usual CI wants them unchanged.

## The small vocabulary

A vocabulary that a person can read whole. [vocabulary_file.py](../../scripts/vocabulary_file.py) writes the
GGUF file that holds it, and the Rust tests build the same file: `small_tokens.tsv`
states its length and the fingerprint of its bytes. The file has no tensor.

| First field | Then |
|---|---|
| `key` | a key of the file, its type and its value |
| `list` | the place of one of the three lists among the keys: the tokens, their types, the merges |
| `token` | the number of a token, its type, then its bytes in hexadecimal for an ordinary token (`normal`), or its text for a marker (`control` or `user`) |
| `merge` | the rank of a merge, then the bytes of its two texts in hexadecimal |

What was put in it:

- The 256 bytes are the first tokens, and the token of byte `b` is at place
  `37 × b + 11`, kept to 8 bits: a place is never the value of its byte.
- The tokens after them are not in the order of the merges.
- Two merges make `abc`, and two make `def`.
- The merge that ends `xyz` has a lower rank than the merge that makes `xy`.
- Many merges join the last byte of a character to the letter `a`, or a character to
  the one after it. Each is there to show an edge of a piece: it applies where the cut
  keeps the two together, and never where the cut parts them.
- Five markers: two control ones, one of them the end token; `<think>`; `<think>+`,
  a control marker that begins as `<think>`; `[<think>]`, which holds it.

## The texts and their tokens

Each text of `small_texts.json` has a name, and `shows` says why it is there. The
program of the reference runtime cuts it twice.

| First field | Then |
|---|---|
| `vocabulary` | the record of the vocabulary, the length of the file built from it, and the fingerprint of its bytes |
| `count` | how many texts were cut |
| `tokens` | the name of a text; `special` when control markers are read as tokens, `plain` when they are read as ordinary text; the bytes of the text in hexadecimal; how many tokens; the tokens |

A text with no byte and a list with no token are written `-`. A fingerprint is the
64-bit FNV-1a of the bytes, as in the [record of the weights](../weights/README.md).

To write the record again, with the program built by the workflow of the
[reference run](../../docs/REFERENCE.md):

```sh
python3 scripts/reference_tokens.py <build>/bin/llama-tokenize \
  --vocabulary fixtures/tokenizer/small_vocabulary.tsv \
  --texts fixtures/tokenizer/small_texts.json --write fixtures/tokenizer/small_tokens.tsv
```
