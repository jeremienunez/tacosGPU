# Records of the tokenizer

Six small text files say what the tokenizer must do, and none of them was written by
the engine. The [tokenizer page](../../docs/TOKENIZER.md) explains each rule.

| File | What it holds | Written by |
|---|---|---|
| `character_classes.tsv` | the letters, the numbers and the white spaces, as runs of code points | [reference_classes.py](../../scripts/reference_classes.py), from the source of llama.cpp |
| `small_vocabulary.tsv` | a vocabulary of 331 tokens and 72 merges, made for the tests | hand |
| `small_texts.json` | 111 texts for this vocabulary, each with what it is there for | hand |
| `small_tokens.tsv` | the tokens of each of these texts, read three ways | [reference_tokens.py](../../scripts/reference_tokens.py), from the program `llama-tokenize` of llama.cpp |
| `piece_texts.json` | 52 texts that are cut into pieces, each with what it is there for | the owner's study of 2026-12-26; the `shows` were written for this repository |
| `piece_ends.tsv` | where each piece of these texts ends | [reference_pieces.py](../../scripts/reference_pieces.py), from the rules of llama.cpp |

Fields are separated by tabs. Lines that start with `#` are comments. Do not edit the
three written records by hand: the "Reference runtime" workflow writes them again and
wants the same lines, on x86-64 and on ARM64.

## Classes of characters

The [third-party notices](../../THIRD_PARTY_NOTICES) cover llama.cpp
and the Unicode data used by the generated character tables.

The reference runtime cuts a text by looking at each character: a letter, a number, a
white space, or none of these. Its source holds a table of them, and the record is that
table and nothing else.

| First field | Then |
|---|---|
| `source` | the repository, the revision and the file that were read, with the length and the SHA-256 of the file |
| `count` | a class, how many runs it has, and how many code points |
| `letter`, `number`, `space` | the first and the last code point of one run, in hexadecimal |

The engine reads a class in one of [two tables of bytes](../../docs/TOKENIZER.md#the-classes-of-characters-and-the-two-tables),
`character_table.bin` and `character_table_tiny.bin`, in the [folder of the tokenizer](../../crates/tacosgpu-core/src/tokenizer/).
[tokenizer_table.py](../../scripts/tokenizer_table.py) writes both from this record, and the usual CI wants them
unchanged:

```sh
python3 scripts/tokenizer_table.py --check
```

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

The value of a key is a text (`STRING`), a whole number that 32 bits hold (`UINT32`), or
`true` or `false` (`BOOL`). The script refuses a record written otherwise, and says
where: a line of another kind, a key or a list given twice, a token that is not at the
place of its number, a merge that is not at the place of its rank, bytes that are not
pairs of hexadecimal digits in small letters, a marker without a text.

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
program of the reference runtime cuts it three times.

| First field | Then |
|---|---|
| `vocabulary` | the record of the vocabulary, the length of the file built from it, and the fingerprint of its bytes |
| `count` | how many texts were cut |
| `tokens` | the name of a text; how its markers were read; the bytes of the text in hexadecimal; how many tokens; the tokens |

The three ways to read the markers of a text:

| Written | The program reads as tokens | In the engine |
|---|---|---|
| `special` | every marker | `Markers::AsTokens` |
| `plain` | the user-defined markers only | `Markers::ControlAsText` |
| `text` | none | `Markers::AsText` |

The reference runtime always reads a user-defined marker as a token. For `text`, the
script gives the program a second file, built from the same record with each
user-defined marker typed as a control marker, and tells it not to read the control
markers. The [record of the pinned model](../bonsai-1.7b/README.md) has the first two ways only: the
script does not write a second copy of a 248 MB file.

A text with no byte and a list with no token are written `-`. A fingerprint is the
64-bit FNV-1a of the bytes, as in the [record of the weights](../weights/README.md).

To write the record again, with the program built by the workflow of the
[reference run](../../docs/REFERENCE.md):

```sh
python3 scripts/reference_tokens.py <build>/bin/llama-tokenize \
  --vocabulary fixtures/tokenizer/small_vocabulary.tsv \
  --texts fixtures/tokenizer/small_texts.json --write fixtures/tokenizer/small_tokens.tsv
```

## The texts and their pieces

Between two markers, a text is cut into pieces before any merge. `piece_texts.json`
holds the 52 named texts of the owner's study of 2026-12-26, in its order: French with
accents as one character and as two, Arabic, Hebrew, Thai, Hindi, Tamil, Chinese,
Japanese, Korean, emojis, U+0085, U+FEFF, carriage returns and runs of spaces. Do not
change them: the texts of the campaign are built from them, and the campaign is held by
the SHA-256 of all its texts.

| First field | Then |
|---|---|
| `count` | how many texts were cut |
| `pieces` | the name of a text; its bytes in hexadecimal; how many pieces; the place in bytes where each piece ends |

The ends come from [reference_pieces.cpp](../../reference/reference_pieces.cpp), a program of this repository that is built
with llama.cpp at the pinned revision: it asks llama.cpp for its rules for `qwen2` and
applies them. To write the record again:

```sh
python3 scripts/reference_pieces.py <build>/reference_pieces \
  --texts fixtures/tokenizer/piece_texts.json --write fixtures/tokenizer/piece_ends.tsv
```

## The campaign of pieces

133,481 texts are too many for the repository. [reference_campaign.py](../../scripts/reference_campaign.py) builds them
again, always the same, in six families:

| Family | Texts |
|---|---|
| the 52 texts above | 52 |
| the stretches of ordinary text of the [prompts of the reference run](../bonsai-1.7b/prompts.json), cut at their markers | 34 |
| every string of 1 to 4 symbols among 18 | 111,150 |
| mixes of 1 to 54 characters among 62, drawn with a fixed seed | 20,000 |
| every character, 512 to a text, each between `a` and `b!` | 2,172 |
| long repeats of a short text, up to 1,048,577 bytes | 73 |

It gives them to the same program and writes two files in an empty folder, `cases.bin`
and `ends.bin`: 3,583,260 ends. It stops unless the texts and the ends have the SHA-256
that the study found for them. Scenario D11 then cuts every text with the engine: see
the [tokenizer page](../../docs/TOKENIZER.md#on-the-real-file).
