# The tokenizer

The fourth slice of TG-005. A model reads numbers, not text: each number names a *token*
of its vocabulary. This page says how the engine goes from a text to the tokens of the
[pinned model](MODEL.md), and from a token back to its bytes. The tokens must be those that the
[reference runtime](REFERENCE.md) gives for the same bytes: every expected token of the tests comes
from a program of llama.cpp at the pinned revision `868803e`, none from the engine.

| Function | What it does |
|---|---|
| `Tokenizer::rows` | the lengths of the two rows that a file asks for, before anything is lent |
| `Tokenizer::read` | the tokenizer that a file stores, checked token by token and merge by merge |
| `Tokenizer::encode` | the tokens of a text, with the markers read in one of three ways |
| `Tokenizer::working_len` | the length of a working row that serves any text of some bytes |
| `Tokenizer::token_bytes` | the bytes that a token stands for |
| `Tokenizer::kind`, `token_count`, `merge_count`, `marker_count`, `end_token` | what the vocabulary holds |
| `text_pieces` | the pieces of a stretch of text, each a part of the text itself |
| `character_class` | whether a character is a letter, a number, a white space or something else |
| `Tokenizer::cut` | which cut the file asks for: `TextCut::Qwen2` or `TextCut::Qwen35` |
| `text_pieces_as` | the pieces of a stretch of text, cut as the caller asks |
| `is_combining_mark` | whether a character is a combining mark, of Unicode category M |

They are in [tokenizer/](../crates/tacosgpu-core/src/tokenizer/). The crate stays `no_std`, without `unsafe`, without a
dependency and without allocation: the caller lends every row.

## In plain words

1. **The markers come out first.** A marker is a token whose text is looked for in the
   text itself, such as `<|im_end|>`. What lies between two markers is ordinary text.
2. **Ordinary text is cut into pieces**: a word with the space before it, one number, a
   run of punctuation, a run of white space. A piece is never copied: it is a part of
   the text.
3. **Each piece is merged.** It starts as its bytes, one token per byte. The file lists
   pairs of tokens that become one token, in an order. The pair of neighbours that comes
   first in that order is joined, again and again, until no pair of neighbours is listed.

Going back is simpler: a token gives the bytes that it stands for, and the bytes of the
tokens of a text, put end to end, are the text.

## The keys that are read

A file gives a tokenizer only if each key below is there, with this type and this value.
The defaults of the reference runtime are not reproduced.

| Key | Type | Accepted |
|---|---|---|
| `tokenizer.ggml.model` | text | `gpt2` |
| `tokenizer.ggml.pre` | text | `qwen2`, or `qwen35` for a hybrid file |
| `tokenizer.ggml.tokens` | list of texts | each byte has a token of its own |
| `tokenizer.ggml.token_type` | list of `INT32` | as many as the tokens; 1 (ordinary), 3 (control marker) or 4 (user-defined marker); 5 (unused) in a hybrid file |
| `tokenizer.ggml.merges` | list of texts | two texts with one space between them |
| `tokenizer.ggml.eos_token_id` | `UINT32` | a token |
| `tokenizer.ggml.add_bos_token` | `BOOL` | false |
| `tokenizer.ggml.bos_token_id` | `UINT32` | a hybrid file only: a token |

Two keys are let through without being read by the tokenizer:
`tokenizer.chat_template`, which [the template](TEXT.md#the-template-of-a-file-recognised) reads, and
`tokenizer.ggml.padding_token_id`. Any other key of the family `tokenizer.` gives no
tokenizer: the reference runtime reads several of them, and they change its tokens.

A vocabulary is **hybrid** when `tokenizer.ggml.pre` is `qwen35`. The three things go
together: the cut `qwen35`, the key `tokenizer.ggml.bos_token_id` and tokens of type 5.
With `qwen2`, `bos_token_id` is still an unknown key (`UnknownKey`) and a type 5 is
still a type not read (`TokenType`). `add_bos_token` must still be false: the first
token is checked and never added.

## The two rows of a vocabulary

The three lists stay in the file. To search them, the tokenizer keeps one row of 32-bit
numbers, the *index*; a second row, the *building*, serves only while the file is read.

| Row | Numbers | For the pinned file |
|---|---|---|
| index | one per token, three per merge, and a table of the first power of two that holds twice the merges | 151,669 + 3 × 151,387 + 524,288 = 1,130,118 numbers, 4,520,472 bytes |
| building | a table of the first power of two that holds twice the tokens | 524,288 numbers, 2,097,152 bytes |

`Tokenizer::rows` gives both lengths from the keys alone. A longer row is accepted and
its end is left as it is; what a row holds before the call changes nothing. Once the
vocabulary is read, the building row may be used for anything else. These bytes are not
yet in the [memory plan](MEMORY.md): they join it with the rows of the session.

The pinned file has 151,669 tokens: 151,643 ordinary ones, 20 control markers and 6
user-defined markers (`<tool_call>`, `</tool_call>`, `<tool_response>`,
`</tool_response>`, `<think>`, `</think>`). It has 151,387 merges, and its end token is
151,645.

## Three ways to read the markers

`encode` takes a `Markers` value:

| Value | Read as tokens | For |
|---|---|---|
| `Markers::AsTokens` | every marker | a text that the program wrote itself, such as a prompt built from a template |
| `Markers::ControlAsText` | the user-defined markers only | what the reference runtime does when it is told not to read the control markers |
| `Markers::AsText` | none | what a person typed |

With `AsText`, `<think>` typed by a person is cut and merged like any other text, and no
token of the result is a marker. The program then adds the tokens of the markers itself.
The reference runtime has no such way: its user-defined markers are always tokens. The
expected tokens come from it all the same. For the small vocabulary, the script gives the
program a second file in which each user-defined marker is typed as a control marker, and
tells it not to read the control markers.

At a place where several markers begin, the longest is taken. A vocabulary in which a
marker ends as another one begins is refused: the reference runtime looks for the longest
marker first and the engine for the leftmost place first, and the two orders give the
same cut only without such a pair.

## The cut into pieces

`text_pieces(text)` gives the pieces in order. The rules are those of
`unicode_split_qwen2` in the reference runtime, tried in this order at the start of what
is left:

1. **A contraction**: the apostrophe of ASCII, U+0027, then `s`, `t`, `m` or `d`, or
   then `re`, `ve` or `ll`, in capitals or not. The long s, `ſ`, counts as an `s`.
2. **One number.** Each digit is a piece of its own.
3. **Letters**, with one character before them if it is no letter, no number and no
   line end: ` word`, `-word`, a mark and the letters after it.
4. **Other characters** — punctuation, symbols, marks, controls — with one space of ASCII
   before them, and the line ends that follow them.
5. **White space.** It ends after its last line end if it has one. Else, if something
   follows it and it is more than one character, its last character is left for the
   next piece.

A line end is a carriage return or a line feed. Letters, numbers and white spaces are
those of the reference runtime: see the next section.

What a caller must know:

- **Nothing is copied or changed.** Each piece is a slice of the text, of at least one
  character, and the pieces put end to end are the text, byte for byte. No character is
  composed or decomposed: `é` written as one character and `é` written as `e` and an
  accent are two texts, with two cuts and other tokens. The file of the publisher
  composes characters before it cuts; the reference runtime does not, and neither does
  the engine.
- **The text must be whole.** A text that arrives in parts must be joined before it is
  cut. `Hello` is one token of the pinned vocabulary, 9707; `Hel` and `lo`, cut one
  after the other, give 32713 and 385.
- **A piece is never cut to fit a row.** A long run of letters is one piece, however
  long. If the working row is too short for it, `encode` refuses with the length that
  the piece needs, and the caller decides.
- **No marker is looked for.** `encode` takes the markers out before the cut.

## The classes of characters, and the two tables

The reference runtime holds the class of each code point in a table of its source. A
script reads that table and writes it as runs in
[character_classes.tsv](../fixtures/tokenizer/character_classes.tsv): 136,726 letters in 660 runs, 1,831 numbers in 137
runs, 25 white spaces in 10 runs. They are the letters and the numbers of Unicode 15.1.0
and its 25 `White_Space`. The functions of the standard library of Rust follow the
Unicode version of the compiler, and other definitions: the engine does not use them.

The engine reads a class in a table of bytes, written from that record by
[tokenizer_table.py](../scripts/tokenizer_table.py). Two bits hold the class of a code point, four code points to a
byte. No character has a class from U+32400 on, so the tables stop there. A page that
occurs several times is stored once. Both tables end with one byte for each of the first
256 code points, which is read in one step: a byte of ASCII is not even decoded.

| Table | Bytes | How a class is read past the first 256 code points | Parts |
|---|---|---|---|
| standard | 8,328 | two steps: the pattern of the page of 128 code points, then the byte | 1,608 pages, 202 patterns of 32 bytes, 256 bytes |
| tiny | 4,473 | four steps: the block of 1,024, its page of 128, its leaf of 8, then the byte | 201 blocks, 58 patterns of 8 pages, 202 patterns of 16 leaves, 160 leaves of 2 bytes, 256 bytes |

The standard table is the default. The feature `tiny-character-table` of the crate puts
the tiny one in its place; nothing else changes, and one build holds one table.

```sh
cargo test -p tacosgpu-core --features tiny-character-table
```

The classes are the same with both: scenario D03 asks the class of each of the
1,112,064 characters, and the CI runs every test of the core with each table, natively
on x86-64 and on ARM64, with the minimum Rust version, and as WASM. The tiny table saves
3,855 bytes and costs two more steps for a character past the first 256.

SHA-256 of the two files:

- [character_table.bin](../crates/tacosgpu-core/src/tokenizer/character_table.bin): `1f96d500c2f337529713811c7642b85451081887557713e2f5b1b4c99a563563`
- [character_table_tiny.bin](../crates/tacosgpu-core/src/tokenizer/character_table_tiny.bin): `4df6a4c2c53143eb51e607345f63fc5bc5afb6467401ac8a9f9a37c69ebd9a3e`

## The cut of the hybrid files

`qwen35` is the cut of the hybrid files. `Tokenizer::cut()` gives the cut that the file
asks for, `TextCut::Qwen2` or `TextCut::Qwen35`. `text_pieces` cuts as `qwen2`;
`text_pieces_as` cuts as asked.

The cut `qwen35` is the cut `qwen2` with two differences:

1. **A combining mark is read as a letter.** It goes in the piece of the letters around
   it, where `qwen2` reads it as something else. `a` then U+0301 is two pieces with
   `qwen2` and one piece with `qwen35`.
2. **A contraction is read only with ASCII letters**, upper or lower case. The long s,
   U+017F, after an apostrophe makes a contraction with `qwen2` and none with `qwen35`.

A combining mark is a character of Unicode category M; `is_combining_mark` says whether
a character is one. The marks that the source of the reference runtime holds are 2,450
code points in 310 runs, stored in [mark_table.bin](../crates/tacosgpu-core/src/tokenizer/mark_table.bin):
1,240 bytes, four bytes per run, a little-endian `u32` equal to the first code point
times 256 plus the count of the code points that follow it in the run. `is_mark` finds
a run by binary search. A code point has one category: a mark is never also a letter,
a number or a white space of the first tables.

[reference_marks.py](../scripts/reference_marks.py) records the marks of the source of
the reference runtime, `src/unicode-data.cpp`, 312,975 bytes at its pinned revision, into
[character_marks.tsv](../fixtures/hybrid/character_marks.tsv). The form
`--from <source> --write|--check <record>` writes or checks the record;
`--table --write|--check` writes or checks the binary table from the record.

## The merges of a piece

A piece starts as one token per byte. Every pair of neighbours that the file lists as a
merge waits in a queue. The merge of the lowest rank comes out first, and the one most
to the left among equal ranks: this is the order of the queue of the reference runtime.
The two tokens become one, and its new pairs of neighbours wait in turn. A merge that
waited for two tokens of which one is gone is dropped.

All of this happens in a *working row* of the caller: seven 32-bit numbers for each byte
of the piece. `Tokenizer::working_len(bytes)` gives a length that serves any text of
that many bytes; a text needs it for its longest piece only.

The tokens go to a row of the caller. With an empty row, `encode` counts the tokens and
writes none. A row that is too short is refused with the count; nothing is written past
a row.

## A token back to its bytes

`token_bytes` gives the bytes of one token: for an ordinary token, the bytes that its
stored text stands for; for a marker, its text. A file writes each byte of an ordinary
token as one character: the bytes that print stand for themselves, and the 68 others
take the code points from U+0100 on. One token may hold a part of a character, which
the tokens around it complete: putting the bytes of several tokens into a text is left
to the slice of the session.

An unused token, of type 5 (`TokenKind::Unused`), is no marker, and no typed text gives
it. `token_bytes` gives it zero bytes, so a generated one adds nothing to the text and
is still counted as a generated token. Its text is still checked: non-empty and unique.
The reference runtime does the same: asked for the text of such a token, it gives an
empty text (seen on the 2B file, token 248077).

## Refusals

A file that gives no tokenizer, each with the place at fault:

| Refusal | When |
|---|---|
| `MissingKey`, `InvalidKey` | a key that a file must hold is absent, of another type or of another value; for `pre`, a value that is neither `qwen2` nor `qwen35` |
| `UnknownKey` | another key of the family `tokenizer.`, with its place among the pairs; `tokenizer.ggml.bos_token_id` in a file that is not hybrid |
| `TokenType`, `EmptyToken` | a token of a type that is not read (5 outside a hybrid file), or with an empty text |
| `TokenNotBytes`, `TokenTwice` | an ordinary token written with a character that stands for no byte; a text that an earlier token has |
| `ByteWithoutToken` | a byte that no token stands for alone |
| `TooManyMarkers`, `MarkerTooLong` | a 257th marker; a marker of more than 256 bytes |
| `MarkersOverlap` | a marker that ends as another begins |
| `Merge` | a merge that is not two texts with a space between them, whose texts or whose joining are no ordinary token, or whose pair an earlier merge has |
| `CrowdedIndex` | a search of 256 steps without an answer: lists made to crowd one place of an index |
| `IndexTooShort`, `BuildingTooShort` | a row shorter than `rows` asked, with the length |
| `SizeOverflow` | a length that 32 bits or `usize` cannot hold |

At work: `WorkingTooShort` with the numbers that a piece needs, `TokensTooShort` with the
count of the tokens, `UnknownToken`, and `BytesTooShort` with the count of the bytes.

## Where the expected values come from

Five records, none written by the engine. Each is written by a script that computes
nothing itself: it gives texts to a program of the reference runtime and keeps the
answer. The "Reference runtime" workflow builds the programs at the pinned revision and
wants every record found again, line for line, on x86-64 and on ARM64.

| Record | What it holds | From |
|---|---|---|
| [character_classes.tsv](../fixtures/tokenizer/character_classes.tsv) | the classes of the characters | the source of llama.cpp |
| [small_tokens.tsv](../fixtures/tokenizer/small_tokens.tsv) | the tokens of 111 texts with a small vocabulary, read three ways | `llama-tokenize` |
| [token_ids.tsv](../fixtures/bonsai-1.7b/token_ids.tsv) | the tokens of 122 texts with the pinned model, read two ways | `llama-tokenize` |
| [piece_ends.tsv](../fixtures/tokenizer/piece_ends.tsv) | where each piece of 52 texts ends | the rules of llama.cpp, through [reference_pieces.cpp](../reference/reference_pieces.cpp) |
| the campaign, not kept in the repository | where each piece of 133,481 texts ends | the same program |

`reference_pieces.cpp` is a short program of this repository. It asks llama.cpp for its
own rules for `qwen2` and applies them to each text; it holds no rule of its own. For
each text under 10,000 bytes it also asks for the cut by the rules alone, without the
function written by hand for them, and stops if the two differ.

The [small vocabulary](../fixtures/tokenizer/README.md) can be read whole by a person: 331 tokens, 72 merges and 5
markers, made to show each rule. The texts of the pinned model are in
[token_texts.json](../fixtures/bonsai-1.7b/token_texts.json), beside the 20 prompts of the reference run.

The scripts are tested in the usual CI with stand-ins for the two programs: a record
that differs by one token or by one end, a text that the record does not hold, a program
that fails or answers something else are each refused.

Six records of the hybrid files are under
[fixtures/hybrid](../fixtures/hybrid/README.md); none is written by the engine. Their
tokens come from the program `llama-tokenize` of the reference runtime of the hybrid
files, a build of llama.cpp that reads them; it cuts `qwen35` through its generic
pattern path.

| Record | What it holds |
|---|---|
| [small_vocabulary.tsv](../fixtures/hybrid/small_vocabulary.tsv) | the small vocabulary with `pre = qwen35`: 339 tokens, 77 merges; a first token, five more merges that tell a mark from another character, three unused tokens |
| [small_texts.json](../fixtures/hybrid/small_texts.json) | 37 texts written for it |
| [small_tokens.tsv](../fixtures/hybrid/small_tokens.tsv) | those 37 texts, three ways to read the markers |
| [shared_tokens.tsv](../fixtures/hybrid/shared_tokens.tsv) | the 111 texts of [small_texts.json of the first vocabulary](../fixtures/tokenizer/small_texts.json) with the hybrid vocabulary; exactly three of them change against the first record: `mark-after-letter`, `mark-between-letters`, `contraction-long-s` |
| [real_tokens.tsv](../fixtures/hybrid/real_tokens.tsv) | the 37 texts with the real 2B file, two ways |
| [character_marks.tsv](../fixtures/hybrid/character_marks.tsv) | the combining marks, from the source of llama.cpp |

## The study of 2026-12-26

Before this slice was finished, the owner of the project studied the cut of Unicode text
for this model, with prototypes in C++, JavaScript and Rust. The slice takes from it:

- the two tables, byte for byte: the files written here from the record of the classes
  have the SHA-256 of the study's `latin2.bin` and `latin4.bin`;
- the cut as an iterator of borrowed slices, with the fast path for ASCII, and the
  structure of its loop;
- its 52 named texts, which are [piece_texts.json](../fixtures/tokenizer/piece_texts.json), and 51 of which are also cut
  into tokens on the pinned model;
- its campaign of 133,481 texts: [reference_campaign.py](../scripts/reference_campaign.py) builds the same texts
  again, and stops unless they have the SHA-256 of the study's file, `825aef92…c9c8dd60`,
  and unless the ends that the reference runtime gives them have the SHA-256 of the
  study's ends, `f15121ac…29fbfbfa`: 3,583,260 ends;
- the third way to read markers, for what a person typed;
- its six texts of about 8 KiB for the benchmark, with their checksums.

What each of its acceptance criteria rests on here:

| Criterion of the study | Held by |
|---|---|
| exact parity with llama.cpp at `868803eb` | D04, D05, D06, D08, D09 and D11; the workflow that writes the records again |
| every classification of Unicode | D03, with each table |
| French composed and decomposed, Arabic, Thai, Hindi, Chinese, Japanese, Korean, emojis | the 52 texts: D09 for the pieces, D08 for the tokens |
| U+0085, U+FEFF, carriage return and line feed, several spaces | the same texts |
| the bytes kept exactly | D09 and D11: each piece is a slice of the text, and the pieces end to end are the text |
| no allocation in the cut | D10, and a crate without `alloc` |
| both tables | D03 and every test of the core with each table; D08 and D11 with each table |
| benchmarks that can be run again on ARM64 and WASM | the program below, run by the CI on an ARM64 runner and as WASM. No device of a user was measured |

## Measured

`pieces`, a program of the [benchmark crate](../crates/tacosgpu-bench/src/bin/pieces.rs), cuts six texts of about 8 KiB again and
again and prints the median of 31 samples for each. It stops before any measure if a
text or its pieces are not those of the study.

```sh
cargo run --release -p tacosgpu-bench --bin pieces
cargo run --release -p tacosgpu-bench --bin pieces --features tiny-character-table
```

The CI runs it with each table on x86-64, on ARM64 and as WASM under Node. Its runners
are shared machines: the figures tell that the program runs there and give an order of
magnitude, nothing about a phone or a small board. The standard table stays the default
until both are measured on such a device.

One run on the shared x86-64 machine where this slice was written, on 2026-12-26, in
microseconds for one cut of the whole text:

| Text | Bytes | Pieces | Standard, native | Tiny, native | Standard, WASM | Tiny, WASM |
|---|---|---|---|---|---|---|
| `code` | 8,253 | 3,275 | 69.7 | 83.6 | 81.4 | 86.3 |
| `fr` | 8,262 | 2,142 | 56.3 | 60.8 | 54.7 | 61.3 |
| `mixed` | 8,288 | 1,344 | 51.2 | 71.0 | 46.3 | 92.2 |
| `cjk` | 8,250 | 750 | 40.8 | 60.4 | 32.9 | 72.1 |
| `thai` | 8,330 | 735 | 41.2 | 61.1 | 34.3 | 70.7 |
| `blanks` | 8,208 | 1,217 | 50.2 | 50.7 | 55.0 | 55.7 |

Native is x86-64, two cores of a Xeon Platinum 8167M at 2.0 GHz, at the lowest priority;
WASM is the same program as `wasm32-wasip1` under Node.js 26.15.1 there. In this run the
standard table was the faster one on every text: the tiny one took between 1.01 and
1.48 times as long natively, and between 1.01 and 2.19 times as long as WebAssembly.
This is one run on a shared machine: no figure here chooses between the tables.

Where the compiler puts two functions counts, and both were measured on that machine:

- **The read of a character is always put in line.** Left to the compiler, the build
  for WebAssembly with the standard table called it as a function for each character:
  it cut `blanks` in 118 microseconds, where it now takes 55, and `code` in 108, where
  it now takes 81. The first runs of the CI showed it: as WebAssembly, the build with
  the tiny table was there the faster one on four texts of six. On x86-64 the native
  build, and both builds with the tiny table, are byte for byte the same files with
  and without it. The tables of these runs are in the [validation record](../icm/runs/s2-tokenizer/03-validation.md#the-speed-and-where-the-read-of-a-character-is-put).
- **The four steps of the tiny table are kept out of line.** Put in line, they slowed
  the native cut of ASCII text, which never takes them.

## Measured once, held by no test

- The six texts of the benchmark, given to `reference_pieces`: 9,463 pieces, and the
  checksums that the benchmark holds.
- The tokens of the first 131,236 texts of the campaign, as the study computed them with
  another program: 1,110,404 tokens. The engine gives the same on the pinned file, with
  each table, and each text is found again from its tokens.
- A copy of the pinned file in which the six user-defined markers are typed as control
  markers, given to `llama-tokenize` told not to read the control markers: for the 122
  texts of the record, 3,445 tokens, the tokens that the engine gives with
  `Markers::AsText` on the pinned file. Scenario D08 holds less: see below.
- The Rust prototype of the study, built here for the first time: its tests pass with
  each of its tables, under Rust 1.81 and under the current one.
- The tokens that `llama-tokenize` gives for the 52 texts of the study on the pinned
  model are the 305 that the study wrote for them.

## On the real file

Scenario D08 reads the pinned file. It is ignored by default, fails when asked to run
without the file, and runs in the workflow of the real model on x86-64 and on ARM64, with
each table.

```sh
TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release -p tacosgpu-core --test model_tokenizer -- --ignored
```

It finds the figures of this page; the tokens of the 122 texts, read two ways; the
tokens that the reference run recorded for its 20 prompts with another program; each
text again from the bytes of its tokens; and the eight continuations of the reference
run as the texts that [its page](REFERENCE.md) shows.

With `Markers::AsText`, the record of the pinned model has no line: the reference
runtime cannot read the pinned file that way. D08 holds that the 111 texts which write
no user-defined marker give the tokens of `Markers::ControlAsText`, and that the 11
others give no marker and are found again from their tokens. That these 11 give the
tokens of the reference runtime is the measure above, made once. On the small
vocabulary, D05 holds it for every text.

Scenario D11, the campaign, is ignored by default too:

```sh
mkdir /path/campaign
python3 scripts/reference_campaign.py <build>/reference_pieces \
  --texts fixtures/tokenizer/piece_texts.json --prompts fixtures/bonsai-1.7b/prompts.json \
  --folder /path/campaign
TACOSGPU_PIECE_CAMPAIGN=/path/campaign \
  cargo test --release -p tacosgpu-core --test pieces_campaign -- --ignored
```

The four pinned hybrid files (2B, 4B, 9B and 27B) share one vocabulary: 248,320 tokens
— 248,044 ordinary, 27 control markers, 6 user-defined markers, 243 unused, `[PAD248077]`
to `[PAD248319]` — 247,587 merges, end token 248046 (`<|im_end|>`), first token 248044
(`<|endoftext|>`), 33 markers. Scenario D12 reads this vocabulary and the refusals, D13
an unused token, and D14 the tokens of the reference; they are in
[hybrid_tokenizer.rs](../crates/tacosgpu-core/tests/hybrid_tokenizer.rs).

One test of that file, `real_vocabularies`, is outside the scenarios and ignored by
default. It reads the vocabulary of each pinned file found under
`TACOSGPU_HYBRID_MODELS` and compares every recorded text. `TACOSGPU_HYBRID_FILES` picks
some of the files; `TACOSGPU_HYBRID_TOKEN_RECORDS` adds records. The record of the real
file is of the 2B file only; the three others are held to it because the vocabulary is
the same.

On 30 December 2026 the same test was given 800 random texts more, written by a seeded
generator: letters of several scripts, combining marks, contractions, white spaces and
ends of line, typed markers whole and cut, texts of unused tokens. `llama-tokenize` gave
their tokens with the 2B file, read two ways: 1,600 readings. Each of the four files
gave the tokens of the reference for every one of them, and one token changed in a
record made the test fail. These records are kept outside the repository: this is
measured once, and no test of the suite holds it.

```sh
TACOSGPU_HYBRID_MODELS=/path/to/hybrid \
  cargo test -p tacosgpu-core --test hybrid_tokenizer -- --ignored
```

## What this page does not say

- **No chat template.** `encode` takes one text. A conversation is written by
  [the template](TEXT.md), a later slice.
- **No normalization**, as said above. A text that is not composed gives other tokens
  than the tokenizer of the publisher.
- **No other tokenizer**: another model than `gpt2`, another cut than `qwen2` or
  `qwen35`, scores, or a token added in front of a text give no tokenizer.
- **No chat template of the hybrid files.** The template of a hybrid file is not read
  by this slice; the 27B file has another template than the other three.
- **The record of a real hybrid file is of the 2B file.** The 4B, 9B and 27B files are
  held to it because the vocabulary is the same.
- **No text that is not valid UTF-8.** The engine takes a `&str`.
- **No text put back together.** `token_bytes` gives bytes; [`TextOut`](TEXT.md#a-text-from-the-tokens-that-come-out), a
  later slice, holds the bytes of a character that several tokens share.
- **No speed on a device**, and no measure of a whole tokenizer.
- **The refusals `SizeOverflow`** guard lengths that 32 bits or `usize` cannot hold. No
  test reaches them: a file of more than 4 GiB of lists would be needed.
- **Two properties that the small vocabulary does not show.** A merge that waited in the
  queue is applied only if its pair is still there with its rank: the small vocabulary
  has no four tokens that tell, and the deliberate fault that removes this check passes
  every scenario of the usual run and the campaign, and fails D08, on the real file.
  And a queue that forgets the place of an entry that goes up gives the right tokens for
  every text of the records: a unit test of the queue alone refuses it. Both are in the
  [validation record](../icm/runs/s2-tokenizer/03-validation.md#deliberate-faults-in-the-rust-code).
