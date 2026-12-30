# TG-005 implementation — the tokenizer

Branch `feature/tg-005-tokenizer`, cut from `main` at `c08c1ad`.

## Changed

- [tokenizer/](../../../crates/tacosgpu-core/src/tokenizer/), a new folder of the core: sixteen files and the `mod.rs` that says what
  each holds, 1,331 lines, the longest 165.
  - What is read once from a file: `vocabulary.rs` (`Tokenizer::rows`, `Tokenizer::read`),
    `keys.rs`, `kinds.rs`, `alphabet.rs`, `texts.rs`, `text_index.rs`, `merges.rs`,
    `markers.rs`, and `refusal.rs` for every reason to give no tokenizer or no answer.
  - From a text to its tokens: `encode.rs` (`Tokenizer::encode`, with the three ways to
    read the markers), `split.rs` (`text_pieces`), `classes.rs` (`character_class`),
    `character_table.rs` and the two tables it reads, `piece.rs` and `queue.rs` for the
    merges of one piece.
  - Back: `decode.rs` (`Tokenizer::token_bytes`).
- Two files of bytes in that folder, `character_table.bin` (8,328 bytes) and
  `character_table_tiny.bin` (4,473 bytes), written by [tokenizer_table.py](../../../scripts/tokenizer_table.py) from the
  record of the classes. The feature `tiny-character-table` of the core puts the second
  in the place of the first; the benchmark crate passes it on. [.gitignore](../../../.gitignore) ignores
  every `*.bin`, for the weights of a model: two lines of it now keep these two files,
  by their full path.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) declares the folder and gives its names. No dependency, no `unsafe`, no
  allocation; the core stays `no_std`. The reader, the operators, the block, the
  configuration and the weights are unchanged.
- The scripts. None computes a token or a piece: each drives the reference runtime, or
  reads its source, and holds a record.
  - [reference_record.py](../../../scripts/reference_record.py): what the others share, the lines of a record and its refusals.
  - [reference_classes.py](../../../scripts/reference_classes.py): reads the classes in the source of the reference runtime.
  - [tokenizer_table.py](../../../scripts/tokenizer_table.py): writes the two tables from that record, or finds them again.
  - [vocabulary_file.py](../../../scripts/vocabulary_file.py): writes the file that holds the small vocabulary, for the
    program of the reference runtime. It refuses a record that is not written as one,
    and a key whose value is not of the type that the record gives it.
  - [reference_tokens.py](../../../scripts/reference_tokens.py): drives `llama-tokenize` on the small vocabulary, three ways, or
    on the pinned model, two ways.
  - [reference_pieces.py](../../../scripts/reference_pieces.py): drives `reference_pieces` on the 52 texts of the study.
  - [reference_campaign.py](../../../scripts/reference_campaign.py): builds the 133,481 texts of the campaign and has them cut.
  - Their tests: [test_reference_classes.py](../../../scripts/tests/test_reference_classes.py), [test_tokenizer_table.py](../../../scripts/tests/test_tokenizer_table.py),
    [test_reference_tokens.py](../../../scripts/tests/test_reference_tokens.py) with a [stand-in](../../../scripts/tests/stand_in_tokenize.py) for `llama-tokenize`, and
    [test_reference_pieces.py](../../../scripts/tests/test_reference_pieces.py) with a [stand-in](../../../scripts/tests/stand_in_pieces.py) for `reference_pieces`.
- [reference_pieces.cpp](../../../reference/reference_pieces.cpp), a second small program built with the reference runtime, and its
  target in [CMakeLists.txt](../../../reference/CMakeLists.txt). It calls the cut of the runtime itself, with the rules of
  `qwen2`, and writes where each piece ends. It reads no model.
- Records, none written by the engine, with [their page](../../../fixtures/tokenizer/README.md):
  - [character_classes.tsv](../../../fixtures/tokenizer/character_classes.tsv), the runs of letters, numbers and white spaces;
  - [small_vocabulary.tsv](../../../fixtures/tokenizer/small_vocabulary.tsv) and [small_texts.json](../../../fixtures/tokenizer/small_texts.json), written by hand: 331 tokens, 72
    merges, 111 texts; [small_tokens.tsv](../../../fixtures/tokenizer/small_tokens.tsv), their tokens read three ways;
  - [piece_texts.json](../../../fixtures/tokenizer/piece_texts.json), the 52 texts of the study, and [piece_ends.tsv](../../../fixtures/tokenizer/piece_ends.tsv), their 205 pieces;
  - for the pinned model, [token_texts.json](../../../fixtures/bonsai-1.7b/token_texts.json), 102 texts, and [token_ids.tsv](../../../fixtures/bonsai-1.7b/token_ids.tsv), the tokens
    of these and of the 20 prompts of the reference run, read two ways.
- Tests of the core, each scenario of [tokenizer.feature](../../../features/tokenizer.feature) one test:
  [tests/tokenizer.rs](../../../crates/tacosgpu-core/tests/tokenizer.rs) (D01, D03 to D07), [tests/tokenizer_refusals.rs](../../../crates/tacosgpu-core/tests/tokenizer_refusals.rs) (D02),
  [tests/pieces.rs](../../../crates/tacosgpu-core/tests/pieces.rs) (D09), [tests/pieces_allocation.rs](../../../crates/tacosgpu-core/tests/pieces_allocation.rs) (D10),
  [tests/model_tokenizer.rs](../../../crates/tacosgpu-core/tests/model_tokenizer.rs) (D08, on the real file), [tests/pieces_campaign.rs](../../../crates/tacosgpu-core/tests/pieces_campaign.rs) (D11, on
  the campaign), with four files of [support](../../../crates/tacosgpu-core/tests/support/mod.rs) that read the records. One unit test in
  `queue.rs`.
- [pieces.rs](../../../crates/tacosgpu-bench/src/bin/pieces.rs), a second program of the benchmark crate: the cut of six texts of the
  study, measured. `default-run` keeps `cargo run -p tacosgpu-bench` on the first one.
- The workflows:
  - [ci.yml](../../../.github/workflows/ci.yml): the tables found again, the four script tests, the core tested with the
    tiny table, the benchmark of the cut with each table, on both Linux runners; Clippy
    with the feature; the tests with Rust 1.81 and as WASM with the feature; the
    benchmark as WASM.
  - [reference.yml](../../../.github/workflows/reference.yml): builds `reference_pieces`; finds the four records again from the
    reference runtime; builds the campaign; D11 required to fail without it, then D11
    with each table.
  - [model.yml](../../../.github/workflows/model.yml): D08 required to fail without the file, then D08 with each table.
  - [test_workflow_paths.py](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py) holds the lists of paths of both workflows, and for the
    reference one every file that its steps run and what those import.
- A new page, [TOKENIZER.md](../../../docs/TOKENIZER.md), and what the earlier pages say of the tokenizer: the
  [README](../../../README.md), [MODEL.md](../../../docs/MODEL.md), [MEMORY.md](../../../docs/MEMORY.md), [REFERENCE.md](../../../docs/REFERENCE.md), [BLOCK.md](../../../docs/BLOCK.md), [DEVELOPMENT.md](../../../docs/DEVELOPMENT.md),
  the pages of the records.

## Design

- **The expected values come from the reference runtime.** Tokens and ends of pieces
  are whole numbers, and the runtime gives them exactly. No script computes one. The
  scripts hold the records: they refuse a program that fails or prints something else,
  a record that differs by one line, a text that the record does not hold.
- **A small vocabulary made to tell.** 331 tokens, the 256 bytes at places that are not
  their values, 72 merges whose ranks do not follow their lengths, a joining that two
  merges make, markers of both types, one the beginning of another. `llama-tokenize`
  reads the file that a script writes from it, and the tests build the same file.
- **Numbers, not texts, for the pairs.** A vocabulary must be closed: each byte has a
  token, and both texts of a merge and their joining are ordinary tokens. The index
  then keeps, for each rank, three tokens, and a table that finds a rank by its pair.
  The texts stay in the file.
- **Two rows of the caller.** One is kept, the index. One serves only while the lists
  are read, to find a token by its text. `Tokenizer::rows` gives both lengths for a
  file before anything is lent: for the pinned file, 1,130,118 and 524,288 numbers.
- **A queue for the merges of a piece**, in the working row of the caller: seven numbers
  for each byte of the longest piece. The lowest rank comes out first, the leftmost
  among equal ranks. An entry is looked at again when it comes out: its pair may have
  been merged away since it went in.
- **A piece is never cut to fit.** A working row too short for a piece is refused with
  the length that the piece needs, as the study asks: the caller must know.
- **Markers from the left, the longest at each place.** A vocabulary where a marker
  ends as another begins is refused: the reference runtime would cut it otherwise.
- **Three ways to read the markers.** `AsTokens` and `ControlAsText` are the two ways
  of `llama-tokenize`. `AsText` reads no marker: it is for what a person types, as the
  study asks. The reference runtime has no such way for a given file; the record of the
  small vocabulary gets it from the same vocabulary with every marker declared as a
  control marker.
- **The cut is the cut of the study, on the engine's own table reading.** `split.rs`
  follows the order of the prototype of the study: one class read for the first
  character, one for the next, then one branch for each rule. A class is two bits. An
  ASCII byte is read in one step in the last 256 bytes of the table; any other
  character goes through the pages.
- **`char::is_alphabetic` is not used**, nor any class of the standard library: they
  follow the Unicode version of the compiler. The classes are those of the record.
- **No normalization, no copy.** A piece is a part of the text. `text_pieces` is an
  iterator that holds only what is left of the text.
- **The tables are files, and a script finds them again.** They cannot be typed. The
  script writes them from the record of the classes, and its test holds them against
  the record for every code point. They are byte for byte the tables of the study: its
  SHA-256 are in the page.
- **The tiny table reads out of line.** Its four steps, put in line, made the cut of
  ASCII text slower on the machine where it was measured, though ASCII never takes
  them.
- **The campaign is rebuilt, not committed.** Its rules are in the script, and the
  script writes nothing unless the texts and the ends have the SHA-256 of the files of
  the study. So the ends that the workflow gives to D11 are those of the reference
  runtime built by that workflow, and they are also the ends that the study found.

## Against the scope

Said openly, where the code is not what the [scope](01-scope.md) wrote:

- **The study.** It came after the scope gate. What it replaces and adds is in the
  addition to the scope: the two tables and the feature, `text_pieces` given to the
  caller, the third way to read the markers, two records and the campaign, D09 to D11,
  the benchmark. The cut was first written from the source of the reference runtime,
  then written again on the order of the prototype of the study when the measure
  showed it faster.
- **D06 says less than the scope planned.** The scope wrote that each token of the
  small vocabulary appears in a text of the record. That is not so and is not needed:
  D06 takes each of the 331 tokens back to its bytes and holds them against the
  vocabulary record, and holds the texts of the record found again from their tokens.
- **One refusal more, `MarkerTooLong`**: a marker of more than 256 bytes. The search of
  the markers looks at most that far.
- **D02 has a file of its own**, `tests/tokenizer_refusals.rs`: one scenario, one test,
  but 427 lines of cases.
- **The comparison on texts drawn at random** that the scope promised for the
  validation is the campaign of the study, which holds 20,000 drawn mixes among its
  families: D11 for the pieces, and for the tokens a measure made once on the pinned
  file. It is in the validation record.
- **The refusals `SizeOverflow` are reached by no test.** They guard lengths that 32
  bits or `usize` cannot hold; a file of more than 4 GiB of lists would be needed.

## Not done here

- No chat template, no joining of the parts of a text that arrive one after the other,
  no text put back together from tokens that share a character: the session.
- No measure on a device. The standard table is the default.
- The index of the tokenizer is not in the memory plan: with the rows of the session.

## After the first runs of the CI

Two changes of code after this record was written, each found by the runners:

- `6121406` — one line of [tests/pieces.rs](../../../crates/tacosgpu-core/tests/pieces.rs). The CI runs Clippy 1.100, which has a
  lint that the Clippy 1.95 of the development machine does not have. D09 builds the
  same list of the cuts that differ, written the way that lint asks.
- `61ad01a` — one attribute in
  [split.rs](../../../crates/tacosgpu-core/src/tokenizer/split.rs). The benchmark of the CI showed the build for WebAssembly with the
  standard table slower than the one with the tiny table on texts made of ASCII, where
  neither reads its pages. The compiler did not put `read`, which gives the class of
  the character at a place, in line in that build: the attribute `#[inline]` only
  asks. It is now `#[inline(always)]`. The pieces and the tokens cannot change; the
  figures before and after are on [the page](../../../docs/TOKENIZER.md#measured), and what was tried in the
  validation record.
