# TG-005 — fourth slice: the tokenizer

## Requirements and baseline

The [TODO](../../../TODO.md) lists the fourth slice of TG-005 as "Tokenizer". The [PO](../../../docs/PO.md) asks
for a compatible tokenizer in the MVP, for calculations that can be trusted (US-04) and
for memory that is known before loading (US-02, NFR-03): nothing is allocated, and what
the tokenizer keeps to search is counted.

Baseline `c08c1ad`, `main` after [pull request 24](https://github.com/jeremienunez/tacosGPU/pull/24) (#24), green CI
([51976900479](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900479), and [51976900473](https://github.com/jeremienunez/tacosGPU/actions/runs/51976900473) on the real model). The crate takes one token
through one block, and a token is a number that the caller gives:

- no text is cut into tokens, and no token is turned back into text;
- the [reader](../../../docs/GGUF.md) gives the lists that a file stores for its tokenizer, left in
  place, and the [memory plan](../../../docs/MEMORY.md) counts their bytes;
- the [configuration](../../../docs/CONFIGURATION.md) reads the count of tokens and leaves the family
  `tokenizer.` to the tokenizer;
- the [reference run](../../../docs/REFERENCE.md) records the token ids that the reference runtime gives
  for 20 prompts, 12 of them written to be cut only. Nothing in Rust reads them yet.

The previous delivery record named this slice as its [next action](../s2-block/04-delivery.md).

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), the pages of the [reader](../../../docs/GGUF.md), the [pinned model](../../../docs/MODEL.md), the
  [configuration](../../../docs/CONFIGURATION.md), the [memory plan](../../../docs/MEMORY.md) and the [reference run](../../../docs/REFERENCE.md).
- The reference runtime at its pinned commit `868803e`, read in its source on
  2026-12-26: `src/llama-vocab.cpp` (how the lists are loaded, how a text is cut around
  the markers, how the merges are applied to one piece, how a token gives back its
  text), `src/unicode.cpp` (`unicode_split_qwen2`, the cut into pieces written by hand
  for this pre-tokenizer) and `src/unicode-data.cpp` (the classes of the characters).
- Read on 2026-12-26 in the pinned file, with a throwaway script:
  - `tokenizer.ggml.model` is `gpt2` and `tokenizer.ggml.pre` is `qwen2`;
  - 151,669 tokens: 151,643 ordinary ones (type 1), 20 control markers (type 3) and 6
    user-defined markers (type 4: `<tool_call>`, `</tool_call>`, `<tool_response>`,
    `</tool_response>`, `<think>`, `</think>`); no two tokens have the same text;
  - the ordinary tokens are written with 256 characters, one per byte, and each byte
    has a token of its own; the longest token is 256 bytes;
  - 151,387 merges, each two texts with one space between them; both texts and their
    joining are ordinary tokens; no pair is listed twice;
  - no marker ends as another one begins, and none holds another;
  - the end token is 151,645, the padding token 151,643, and no token is added in
    front of a text.
- Tried the same day: the program `llama-tokenize` of the reference runtime, built at
  the pinned commit, reads a file that holds 9 pairs and no tensor — a vocabulary of
  266 tokens written by a throwaway script — and cuts texts with it. On the pinned
  file it gives `<think>` as one token whether markers are asked for or not, and
  `<|im_end|>` as one token only when they are.
- Measured the same day, once: the table of the reference runtime gives each of the
  1,114,112 code points the general category of Unicode 15.1.0 (`UnicodeData.txt`,
  SHA-256 `2fc713e6…fb86`), and its 25 white spaces are the `White_Space` of
  `PropList.txt` (SHA-256 `05672956…fcd1`). 136,726 letters in 660 runs, 1,831 numbers
  in 137 runs. Python 3.12 carries Unicode 15.0, which differs on 627 code points, and
  Python 3.9 carries 13.0, which differs on 5,954.

## Scope

One slice: the tokenizer that the pinned file stores, from a text to its tokens and
from a token to its bytes. `no_std`, without allocation, dependency or `unsafe`.

1. **The vocabulary of a file, read once.** The tokenizer is built from the directory
   of a file. The texts stay in the file. The caller lends two rows of 32-bit numbers:
   one that the tokenizer keeps to search, one that only the building uses. Their
   lengths are given for a file before anything is lent.
2. **A text is cut around its markers.** A marker is a token whose text is looked for
   in the text itself. The caller says how control markers are read: as tokens, for a
   text that the program writes, or as ordinary text, for a text that a person gives.
   User-defined markers are tokens in both cases, as in the reference runtime. At a
   place where several markers begin, the longest is taken.
3. **Each stretch between two markers is cut into pieces**, as `unicode_split_qwen2`
   cuts it: a contraction (`'s`, `'t`, `'re`, `'ve`, `'m`, `'ll`, `'d`, in any case);
   letters, with one character before them that is no letter, number or line end; one
   number; characters that are no letter, number or space, with a space before them
   and line ends after them; spaces up to a last line end; spaces. A piece never
   crosses a marker. Letters, numbers and spaces are those of the reference runtime:
   the letters and the numbers of Unicode 15.1.0 and its 25 white spaces.
4. **The merges are applied to each piece.** A piece starts as its bytes, one token
   per byte. The pair of neighbours with the lowest rank is merged first, the leftmost
   one when a rank occurs several times, until no pair of neighbours is a merge. This
   is the order of the queue of the reference runtime.
5. **A token gives back its bytes.** An ordinary token gives the bytes that its text
   stands for; a marker gives its text. The bytes of the tokens of a text, put end to
   end, are the text. One token may hold a part of a character.
6. **The caller owns every row.** The tokens are written in a row of the caller. A
   call with no room counts the tokens and writes none. The merges work in a row of
   the caller: seven numbers per byte of the longest piece of the text.

## Expected results

**The keys of the family `tokenizer.`.** Each key that is read is required, with one
accepted type; the defaults of the reference runtime are not reproduced.

| Key | Type | Accepted |
|---|---|---|
| `tokenizer.ggml.model` | text | `gpt2` |
| `tokenizer.ggml.pre` | text | `qwen2` |
| `tokenizer.ggml.tokens` | list of texts | at least the 256 bytes |
| `tokenizer.ggml.token_type` | list of `INT32` | as many as the tokens; 1, 3 or 4 |
| `tokenizer.ggml.merges` | list of texts | see below |
| `tokenizer.ggml.eos_token_id` | `UINT32` | a token |
| `tokenizer.ggml.add_bos_token` | `BOOL` | false |

Two keys are let through without being read: `tokenizer.chat_template`, which belongs
to the template, and `tokenizer.ggml.padding_token_id`, which a batch of one never
uses. Any other key of the family gives no tokenizer: the reference runtime reads
several of them, and they change what it does.

**A vocabulary that is refused**, each with the place at fault:

- a token of a type that is not read; an empty text;
- an ordinary token written with a character that stands for no byte; a byte that no
  token stands for; two tokens with the same text;
- a merge that is not two texts with a space between them; a merge of which a text,
  or the joining of both, is no ordinary token; a pair listed twice;
- more than 256 markers; two markers of which one ends as the other begins: the
  reference runtime cuts longest marker first, the engine leftmost place first, and
  the two orders give the same cut only without such a pair;
- an index crowded beyond 256 steps of search: no file made of honest lists does it,
  and a file made to do it is refused instead of read slowly;
- a row lent for the index or for the building that is too short: the refusal gives
  the length.

**Refusals at work**: a working row too short for a piece, with the length that the
piece needs; a row of tokens too short, with the count of the tokens; a token that
the vocabulary does not hold; a row of bytes too short for a token, with its length.
Nothing is written past a row. A text is always valid UTF-8: the engine takes a
`&str`.

**Figures for the pinned file**, to be found by the tests: 26 markers; an index of
1,130,118 numbers, 4,520,472 bytes, kept; 524,288 numbers more, 2,097,152 bytes,
while it is built.

**Three records**, none written by the engine:

- `fixtures/tokenizer/character_classes.tsv`: the runs of letters, of numbers and of
  white spaces, read by a script in the source of the reference runtime at its pinned
  commit.
- `fixtures/tokenizer/small_tokens.tsv`: the tokens that `llama-tokenize` gives for the
  texts of a small vocabulary. The vocabulary is written for the tests, in
  `fixtures/tokenizer/small_vocabulary.tsv`: the 256 bytes at places that are not
  their values, a few merges whose ranks do not follow their lengths, a joining that
  two merges make, control and user-defined markers, one of them the beginning of
  another. A script writes the file that holds it, and the tests build the same file.
- `fixtures/bonsai-1.7b/token_ids.tsv`: the tokens that `llama-tokenize` gives on the
  pinned file for the 20 prompts of the reference run and for texts written for this
  slice, one or more per rule of the cut.

## Acceptance

New scenarios in `features/tokenizer.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| D01 | the small vocabulary read from its file, with the length and the fingerprint of the record: its counts, its markers, its end token, the lengths of the two rows; a longer row taken and its rest untouched |
| D02 | each key absent, of another type or with another value; each unread key of the family; each refused vocabulary of the list above, the fault late in its list; each row one number short |
| D03 | letter, number and white space for every code point: the record, run by run |
| D04 | each text of the small record that holds no marker: the tokens of the reference runtime, one text or more per rule of the cut and of the queue |
| D05 | each text of the small record with markers, read both ways: the tokens of the reference runtime |
| D06 | a token back to its bytes: each token of the small vocabulary appears in a text of the record, and the bytes of the tokens of each text, end to end, are the text; a token outside the vocabulary and a row one byte short refused |
| D07 | the rows at work: a working row one number short for the longest piece refused with the length; a row of tokens too short refused with the count, and nothing written past it; the count alone with no row; a piece of 4,096 bytes |
| D08 | on the real pinned file: the index of the stated lengths; the 20 prompts with the token ids of the reference run; the texts written for this slice with the token ids of the record; each text found again from its tokens; the eight continuations of the reference run as the texts that its page gives |

The scripts that read the reference runtime run in the workflow that builds it, on
x86-64 and on native ARM64, and must find the three records again. In the usual CI a
test gives them a stand-in for `llama-tokenize` and holds what they refuse: a record
that differs by one token, a text that the record does not hold, a program that fails
or prints something else. The table of the classes in the Rust code is written from
its record by a script, and the usual CI finds it again. Scripts run under Python 3.9
and 3.12.

The validation record will hold deliberate faults put in the Rust code and in the
scripts, each part of a compound control removed alone, and the test that catches
each. It will also hold one comparison that no test holds: texts drawn at random, cut
by the engine and by `llama-tokenize`, on the small vocabulary and on the pinned file.

D01 to D07 run in the default test run on x86-64, ARM64 and WASM32, and with the
minimum Rust version. D08 needs the 248 MB file: ignored by default, failing when asked
to run without it, run by the workflow of the real model on both architectures. The
earlier fixtures must still be found word for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- The chat template. A conversation is written with its markers by the caller, as the
  prompts of the reference run are.
- Normalization. The file of the publisher, `tokenizer.json`, composes characters
  (NFC) before it cuts; the reference runtime does not, and neither does the engine. A
  text that is not composed gives other tokens than the publisher's tokenizer.
- Any other tokenizer: another model than `gpt2`, another pre-tokenizer than `qwen2`,
  scores, a token added in front or at the end of a text.
- Text that is not valid UTF-8, which the reference runtime replaces character by
  character.
- What a program shows of a control marker when it prints the tokens of an answer.
- The index of the tokenizer in the memory plan: the plan still counts the stored
  bytes alone. It joins the plan with the rows of the session.
- Speed. Nothing is measured on a device.
- No change to the reader, the operators, the block, the configuration or the weights.

## Dependencies

None added. Python 3.9 for the scripts, as for the others. The two scripts that read
the reference runtime need its source or its program `llama-tokenize`, which the
workflow of the reference run already fetches and builds.

## Addition of 2026-12-26 — the owner's study of the cut

The owner gave, the same day, a study of the cut into pieces ("[TG-005] R&D —
Optimisation de la pré-tokenisation Unicode"), "to take into account for
`feature/tg-005-tokenizer` before the implementation of the Rust tokenizer", and then
its sources: a prototype in C++, in JavaScript and in Rust, two tables, 52 texts with
their pieces and their tokens, and a campaign of 133,481 texts. Most of the Rust code of
this slice was already written when it came. The scope above stays as it was written;
this section says what the study adds to it and what it replaces.

**Replaced.**

- *The table of the classes.* The scope kept the 797 runs of the record as a table of
  about 6 kB. The crate now holds the table of the study: two bits for each code point,
  found through pages, 8,328 bytes, with the first 256 code points read in one step.
  A second table of 4,473 bytes, slower to read, takes its place when the crate is
  built with the feature `tiny-character-table`. Both are files that a script writes
  from the record of the reference runtime and that the usual CI finds again; they are
  byte for byte the tables of the study. The standard one is the default, as the study
  asks, until both are measured on a device.
- *User-defined markers in a text that a person gives.* The scope read `<think>` and the
  five others as tokens in every text, as the reference runtime does. The study asks to
  keep the markers for the template and to read what a person types as text. A third
  way to read a text is added, where no marker is read at all. The two ways of the
  reference runtime are unchanged and are still held against it.
- *"Speed. Nothing is measured on a device."* Still no device. But a program measures
  the cut on six texts of the study with each table, and the CI runs it on x86-64, on
  an ARM64 runner and as WASM. These are shared machines: an order of magnitude.

**Added.**

- The cut into pieces is given to the caller: `text_pieces(text)` gives each piece as a
  part of the text itself, without a copy and without a row. The tokenizer uses the
  same function.
- Two records, none written by the engine: `fixtures/tokenizer/piece_texts.json`, the
  52 texts of the study, and `fixtures/tokenizer/piece_ends.tsv`, where a small program
  built with the reference runtime (`reference/reference_pieces.cpp`, which calls its
  own cut) ends each of their pieces.
- The campaign of the study, rebuilt by a script from its rules: 133,481 texts and
  3,583,260 ends, held to the SHA-256 of the files of the study. It is not committed
  (two files, 29.6 MB together): the workflow of the reference run builds it with the reference runtime.
- The 52 texts join the texts of the pinned file, and the three ways are recorded for
  the small vocabulary: the third one is what `llama-tokenize` gives for the same
  vocabulary whose markers are all declared as control markers.

| Scenario | Proof |
|---|---|
| D03, more | the class of every code point with the table that the crate was built with, and the sizes of both tables |
| D04 to D06, more | the three ways to read the markers |
| D08, more | the 52 texts of the study on the pinned file; a text read with no marker; a word given whole and in two parts |
| D09 | the pieces of the 52 texts end where the reference runtime ends them; each piece is a part of the text; the pieces end to end are the text |
| D10 | the cut asks for no memory: a program that counts every request sees none |
| D11 | the campaign: every end of every text, with each table. Ignored by default, failing when asked to run without the campaign, run by the workflow of the reference run |

**What the study asks and where it is held**: parity with the reference runtime at
`868803e` (D08, D09, D11); every classification (D03); French composed and decomposed,
Arabic, Thai, Hindi, Chinese, Japanese, Korean, emojis, U+0085, U+FEFF, line ends and
several spaces (its 52 texts, D08 and D09); the bytes kept (D09, D11); no allocation
(D10); both tables (every test with each); benchmarks that can be run again on ARM64
and WASM (the program, in the CI).

**Left for the next slices**, with the study's own words for them: the template, which
alone writes markers as tokens; the parts of one text that arrive one after the other,
which must be joined before the cut ("Hel" and "lo" do not give the tokens of "Hello":
D08 and D09 show it, and nothing joins them yet); a measure on a stable ARM64 device
before one table is kept.
