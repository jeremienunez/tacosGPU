# TG-005 implementation — a text through the model

Branch `feature/tg-005-text`, cut from `main` at `b84bf96`.

## Changed

- [conversation/](../../../crates/tacosgpu-core/src/conversation/), a new folder of the core: `fingerprint.rs` (`sha256`), `template.rs`
  (`ChatTemplate`, its `read`, `fingerprint` and `working_len`), `write.rs`
  (`ChatTemplate::write`), `message.rs` (`Message`, `Role`), `refusal.rs`
  (`ConversationRefusal`) and the `mod.rs` that says what each holds. 403 lines, the
  longest file 143.
- [text/](../../../crates/tacosgpu-core/src/text/), a second new folder: `joined.rs` (`JoinedText`), `whole.rs` (`TextOut`),
  `refusal.rs` (`TextRefusal`) and its `mod.rs`. 229 lines, the longest file 122.
- [lib.rs](../../../crates/tacosgpu-core/src/lib.rs) declares both folders and gives their names. No dependency, no `unsafe`,
  no allocation; the core stays `no_std`. The reader, the operators, the positions, the
  attention, the configuration, the weights, the block, the cache and the tokenizer are
  unchanged.
- A third reference program, [reference_chat.cpp](../../../reference/reference_chat.cpp), 154 lines, built with llama.cpp at
  the pinned revision: it has llama.cpp run the template of a file on conversations and
  cut each part and the whole text into tokens.
- Two scripts, each with its test:
  - [reference_chat.py](../../../scripts/reference_chat.py), with [reference_chat_answer.py](../../../scripts/reference_chat_answer.py), gives conversations to that
    program and keeps its answer: [small_tokens.tsv](../../../fixtures/text/small_tokens.tsv), 31 conversations with a small
    vocabulary, read three ways, and [conversation_tokens.tsv](../../../fixtures/bonsai-1.7b/conversation_tokens.tsv), 33 with the pinned
    file, read two ways. [test_reference_chat.py](../../../scripts/tests/test_reference_chat.py) plays the program with
    [stand_in_chat.py](../../../scripts/tests/stand_in_chat.py). [vocabulary_file.py](../../../scripts/vocabulary_file.py) takes keys more than those of a record:
    the template.
  - [text_fingerprints.py](../../../scripts/text_fingerprints.py) writes [fingerprints.tsv](../../../fixtures/text/fingerprints.tsv), the SHA-256 of 205 messages from
    `hashlib`; [test_text_fingerprints.py](../../../scripts/tests/test_text_fingerprints.py).
- The records and their pages: [fixtures/text/](../../../fixtures/text/README.md), new, with a small vocabulary of 280
  tokens made for conversations, and a section of [fixtures/bonsai-1.7b/README.md](../../../fixtures/bonsai-1.7b/README.md#conversations).
- [text.feature](../../../features/text.feature), ten scenarios, each one Rust test of the same name:
  [tests/fingerprint.rs](../../../crates/tacosgpu-core/tests/fingerprint.rs) (X01), [tests/conversation.rs](../../../crates/tacosgpu-core/tests/conversation.rs) (X02 to X06), [tests/text.rs](../../../crates/tacosgpu-core/tests/text.rs)
  (X07, X08), [tests/text_allocation.rs](../../../crates/tacosgpu-core/tests/text_allocation.rs) (X09), [tests/model_text.rs](../../../crates/tacosgpu-core/tests/model_text.rs) (X10, on the real
  file), and [support/conversation_record.rs](../../../crates/tacosgpu-core/tests/support/conversation_record.rs), which reads the two records.
  [support/vocabulary_record.rs](../../../crates/tacosgpu-core/tests/support/vocabulary_record.rs) reads any record of a vocabulary, not one only.
- The workflows:
  - [ci.yml](../../../.github/workflows/ci.yml): the record of the fingerprints found again and the two script tests.
    X01 to X09 run with the other tests of the core: on both Linux runners, with Rust
    1.81 and as WASM, with each table of the classes of characters.
  - [reference.yml](../../../.github/workflows/reference.yml): `reference_chat` built; both records of the conversations written
    again and compared; the script test run with the pinned template. Five paths more
    in each list.
  - [model.yml](../../../.github/workflows/model.yml): X10 required to fail without the model file, then X10. The two
    folders and the file that reads the records are in each list. The file was at 200
    lines: the eight tests of the real file, X10 among them, are now named by one
    line of each list, `model*.rs`, and the file is at 200 lines again. No other file
    of the folder of tests has such a name.
- A new page, [TEXT.md](../../../docs/TEXT.md), and what the earlier pages say of a conversation: the
  [README](../../../README.md), the [context map](../../../CONTEXT.md), [DEVELOPMENT.md](../../../docs/DEVELOPMENT.md), [TOKENIZER.md](../../../docs/TOKENIZER.md), [SESSION.md](../../../docs/SESSION.md),
  [REFERENCE.md](../../../docs/REFERENCE.md).

## Design

- **No template is run.** The engine knows one template, by the SHA-256 of its text,
  and writes its layout for messages that are plain texts. The fingerprint is computed
  by the crate: one function, one call, a block or two of 64 bytes on the stack. The
  text of the template is nowhere in the repository.
- **A caller may name the template without a file.** `ChatTemplate::PinnedBonsai` is a
  public name. The tests of the small vocabulary need it: no file of the repository can
  store the template. `read` is the way that holds a file to its fingerprint.
- **Each part is cut alone.** What the template writes goes to the tokenizer with
  `Markers::AsTokens`; the role and the text of a message, each alone, with
  `Markers::AsText`. Nothing typed can join a token of the template, and no marker
  typed is a marker.
- **The vocabulary is looked at on each call, first.** Each of the four markers of the
  template is cut with no working row and a row of one token: only one marker gives one
  token that way. The end token must be the token of `<|im_end|>`.
- **Refusals before any work, in one order.** The vocabulary, then the conversation: no
  message, an answer last, an answer that thinks, the size. Nothing is written before
  all have passed.
- **The size of a conversation is bounded by the row of its tokens.** A token is one
  byte of the text or more and takes four bytes in a row; a row has `isize::MAX` bytes
  at most. A conversation whose text has more bytes than a quarter of that is refused,
  with sums that cannot wrap. The count that `write` gives then always fits a row.
- **One row of tokens, as `encode` has.** Empty, it asks for the count. Too short, it
  is refused with the count of the whole conversation and holds the first tokens.
- **A working row for the longest piece.** `working_len` gives seven numbers per byte
  of the longest text, never less than for the word `assistant`, and no length that a
  row cannot have.
- **A text in parts is a row and a count.** A part that does not fit is refused whole.
  The row then remembers that a part is missing and gives no text until it is emptied:
  a text that lacks a part must not be cut into tokens.
- **A text out is three bytes and a count.** `push` walks the bytes twice: once to
  count what it will write, once to write. A row that is too short is refused before
  anything is taken. `end` gives a text of the program itself, so it needs no row.
- **The rule of the standard for bad bytes.** One U+FFFD for each longest run that
  begins a character and cannot end it, from the table of first bytes of the Unicode
  standard: what `String::from_utf8_lossy` gives, which X08 holds for 2,944 cuts.

## Against the scope

- **A refusal of the tokenizer at work is passed on as it is.** The scope named
  `WorkingTooShort`. The engine gives `Tokenizer(TokenizerRefusal)`: the tokenizer can
  refuse a piece in more than one way, and a caller that knows its refusals reads them
  here unchanged.
- **Two refusals more than the scope listed.**
  - `SizeOverflow`, for a conversation whose tokens no row could hold. It is looked for
    after the other refusals of a conversation and before any work. Its edge is tested
    where a count is 32 bits, so as WASM32 alone: 536,870,911 bytes pass the control,
    one byte more is refused.
  - `PartMissing`, for a row of text after a part was refused. The scope said that the
    row then gives no text; it had no name for it.
- **The role of a system message is read as the other roles are.** The template writes
  the word `system` itself for a system message in the first place, and the records
  say so. A first writing had a branch for it. The tokens are the same either way in
  both records, so no test could tell the branch: it was removed, and the page says
  how each role is read.
- **Scenarios that hold more than the scope listed.**
  - X02: a marker that became an ordinary token, a marker cut in two markers, the first
    marker named when two are missing, and the vocabulary looked at before the
    conversation.
  - X03: a row longer than the conversation keeps its end.
  - X05: `</think>` in a question or in a system message is text.
  - X06: no length is given for a working row that cannot exist, with both edges; the
    edge of `SizeOverflow`, and its place after the other refusals.
  - X07: a row that is emptied serves again up to its last byte; an empty part.
  - X10: the figures that the page states for the pinned file are in the test: the
    tokens of each part of `chat-with-system`, its rows in bytes, the two conversations
    that the server reads otherwise by default, and how far a character is spread over
    tokens.
- **A conversation was added to both records after their first writing**:
  `answer-with-new-lines`, an earlier answer that begins and ends with new lines. The
  template keeps them there and drops them in the last place only.
- **The test of the script does not remove the controls of the script itself.** It
  gives the script 84 cases that it must refuse. Removing each control, and each part
  of a control, is done by hand in the validation, where four cases were found missing
  and added.

## Found while writing

- For an answer in the last place, llama.cpp writes the answer with a think block of
  its own and then opens another answer. The record holds it; the engine refuses the
  conversation.
- The conversation `two-turns` is 45 tokens with the small vocabulary, not the 37
  first written in its scenario.
- In the pinned vocabulary a character is spread over up to four tokens, in the text
  `code-points-not-assigned` of the record of the tokenizer. X10 holds two texts where
  it is three.
- `isize::MAX / 4` is a multiple of seven on no width that the engine runs on, so the
  longest working row is one number under the bound.
- `JoinedText::len` and `is_empty` are not `const`: the row is borrowed for writing,
  and Rust 1.81 has no such function for it.

## Not done here

- No token is chosen and nothing generates: the sampler is the next slice, and S01
  with it.
- No tool, no thinking kept apart, no answer to continue, no other template.
- No earlier turn is kept in a cache: each conversation is written whole.
- The memory plan does not add the rows of a conversation.

## Commands

```sh
python3 scripts/text_fingerprints.py --check fixtures/text/fingerprints.tsv
python3 scripts/tests/test_text_fingerprints.py
python3 scripts/tests/test_reference_chat.py
cargo test --locked --offline -p tacosgpu-core \
  --test fingerprint --test conversation --test text --test text_allocation
TACOSGPU_BONSAI_GGUF=/path/to/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_text -- --ignored --nocapture
```

## Review of pull request 29

The owner reviewed [pull request 29](https://github.com/jeremienunez/tacosGPU/pull/29) (#29) at `6ab2487` on 2026-12-27: four remarks of the
third priority. The correction is on `correction/tg-005-text/pr-29`, cut from the feature
branch at `463fa0f` and proposed as [pull request 30](https://github.com/jeremienunez/tacosGPU/pull/30) (#30) into the feature branch. Each
remark was reproduced before anything changed, and the tests came first, in `8ac3211`
and `842acd0`.

1. **One more marker could drop the end of a turn.** `write` checked each of the four
   markers alone, then cut them again with the text beside them, the longest marker
   first. With `<|im_end|>` followed by a new line as one more marker, the end token was
   written nowhere. `a3965ea` keeps the four tokens that the check found and writes them
   as they are; the roles and the new lines are read with `Markers::AsText`, as the
   review asks. No other marker of a vocabulary can take the place of one of the
   template. X02 and X04 hold it; `d33ba23` adds the step of X02 for the roles and the
   new lines, after the correction. Fault of `82437e0`.
2. **A working row that no row can be.** Where a count is 32 bits, a piece of 76,695,845
   letters was refused with 536,870,915 numbers, 2,147,483,660 bytes, more than
   `isize::MAX`. `437a345` adds the arm that the review writes: above a quarter of
   `isize::MAX` numbers the refusal is `SizeOverflow`. X06 holds both sides of the limit.
   Fault of `82437e0`.
3. **A recorded output stated twice, or cut.** `reference_chat.py` read the tokens of the
   reference run into a dictionary that kept the last line of a prompt. `b4e31f6` adds
   the control of the review: five fields in each line, one line for each prompt,
   `bad or duplicate tokens`. The file stays at 200 lines. Fault of `f6da839`.
4. **The reference program named from its folder.** `./reference_chat` was found as a
   file, then looked for in the `PATH`. `fcac9cd` runs it by its absolute path, as the
   review writes it. Fault of `f6da839`.

The first correction replaces what [Design](#design) says above of the parts that the
template writes: they no longer go to the tokenizer with `Markers::AsTokens`, which now
serves only to look at the four markers of a vocabulary.

`1503071` updates the page of the text, two comments of the engine and the rows X02, X04
and X06 of the BDD matrix. `dd79aba` came after a failure of the CI: the new step of X06
holds a text of 76 MB, and Node.js 22 stops on such a program. The command that runs the
WASM32 tests gives Node.js `--no-incremental-marking`, in the workflow, in the
development page and in the context of the validation stage. No test was changed for it.

The commit of the records also corrects one sentence each of the [context map](../../../CONTEXT.md) and
of [DEVELOPMENT.md](../../../docs/DEVELOPMENT.md), which still said that what the template writes is read with its
markers.

Not changed, and left to the owner: `encode`, used alone, still names the working row
that no row can be; `reference_pieces.py`, `reference_tokens.py` and
`reference_outputs.py`, merged earlier, run their program as it is named, as
`reference_chat_answer.py` did.
