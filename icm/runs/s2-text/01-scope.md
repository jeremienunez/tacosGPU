# TG-005 — sixth slice: a text through the model

## Requirements and baseline

The [TODO](../../../TODO.md) names this slice "a text through the model" and gives it the four
requests that the owner's study of 2026-12-26 makes to the consumer of the tokenizer,
and one more: a text put back together from tokens that share a character. The [PO](../../../docs/PO.md)
asks that the template of a model is locked before integration, with the fingerprints
of its files; that tokens are streamed (NFR-09, step 8 of its pipeline); that memory is
known and lent, never taken (NFR-03, ADR-004); and that calculations can be trusted
(US-04).

Baseline `b84bf96`, `main` after [pull request 27](https://github.com/jeremienunez/tacosGPU/pull/27) (#27) and its correction
[pull request 28](https://github.com/jeremienunez/tacosGPU/pull/28) (#28), green CI ([52069339470](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339470), on the real model [52069339456](https://github.com/jeremienunez/tacosGPU/actions/runs/52069339456)).
The crate has both ends and nothing between a person and them:

- the [tokenizer](../../../docs/TOKENIZER.md) gives the tokens of one text, read one of three ways, and the bytes
  of one token. It knows no conversation, and the bytes of a token may be a part of a
  character;
- the [cache](../../../docs/SESSION.md) takes tokens, given as numbers, through every block, and the [scores](../../../docs/BLOCK.md#the-scores-of-the-output)
  of the output follow;
- the prompts of the [reference run](../../../docs/REFERENCE.md) that are conversations were written by hand, with
  their markers: no code writes them.

The delivery record of the cache named this slice as its [next action](../s2-session/04-delivery.md).

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md), [layout rule](../../../CONTRIBUTING.md), the pages
  of the [tokenizer](../../../docs/TOKENIZER.md), the [cache](../../../docs/SESSION.md), the [pinned model](../../../docs/MODEL.md) and the [reference run](../../../docs/REFERENCE.md).
- The owner's study of the cut of Unicode text, of 2026-12-26: its four requests to the
  consumer, its order of priorities, its criterion of parity with llama.cpp at
  `868803eb`.
- The chat template of the pinned model: 4,063 bytes, SHA-256 `30a75d10…7b30f7`, which
  the [model page](../../../docs/MODEL.md) pins and which the file stores under `tokenizer.chat_template`. Read on
  2026-12-27. For messages that are plain texts and no tool, it writes each message as
  `<|im_start|>`, the role, a new line, the text, `<|im_end|>` and a new line, and then
  opens the answer with `<|im_start|>assistant`, a new line and an empty think block,
  `<think>`, two new lines, `</think>`, two new lines. Two cases are written otherwise:
  an answer that is the last message, and an answer that holds `</think>`.
- The source of llama.cpp at the pinned revision, read the same day. Its server reads a
  conversation two ways (`tokenize_chat_prompt`, `tools/server/server-common.cpp`). By
  default the text that the template wrote is read whole, with every marker: a marker
  that a person typed becomes its token. Started with `--no-chat-input-special`, it
  reads each part alone, and a part that comes from a message without the control
  markers. It says of this option: "not a security feature".
- Tried the same day with a throwaway program linked to that source, on the pinned file,
  for 27 conversations:
  - the three conversations of the reference run, given as messages, come out as the
    19, 22 and 33 tokens that the [recorded outputs](../../../fixtures/bonsai-1.7b/reference_outputs.tsv) hold for the prompts written by hand;
  - any order of the three roles gives the layout above; a system message is written
    the same way wherever it stands;
  - an answer that is the last message gets a think block of its own and loses its
    first new lines; an answer `a</think>b` is written as `b`;
  - the two ways give other tokens for 5 conversations: a text that begins with a new
    line (14 tokens part by part, 13 whole: the new line of the template and the one of
    the text are one token when they are read together), and four texts in which a
    control marker is typed (29 against 20 tokens for a typed turn of the system);
  - read part by part, a typed `<think>`, `</think>`, `<tool_call>` or `<tool_response>`
    is still its token: these six markers are user-defined, and the runtime reads them
    in any text.
- Tried the same day: a file that holds a vocabulary of 275 tokens, no tensor and the
  same template is accepted by that program; with its user-defined markers written as
  control markers, the parts that come from a message are read with no marker at all.
  The [records of the tokenizer](../../../fixtures/tokenizer/README.md) already use this.
- Measured once the same day, by a throwaway test, on one core at the lowest priority:
  after the 5 tokens of the prompt `capital`, the highest score of the engine names
  token 12095, the one that the reference run added (18.39, the next one 13.96). After
  the 33 tokens of `chat-with-system` it names 10331, `Blue` (23.88 against 19.45), and
  after that token the end token 151645 (18.84 against 17.22): the whole answer of the
  reference run. After the 19 tokens of `chat` it names, one after the other, the five
  tokens that the reference run added, each ahead by 5.8 or more; after `one-token` and
  `code`, the one token and the three tokens that it added. About 8 seconds per token:
  642 seconds for the five prompts.

## Scope

One slice: from the messages of a conversation to the tokens of the model, and from the
tokens that come out back to a text. `no_std`, without allocation, dependency or
`unsafe`. The cache, the blocks and the tokenizer are used as they are.

1. **The template of a file, recognised.** The engine does not run a template: it
   writes the layout of the one it knows. It knows the template of the pinned model by
   the SHA-256 of its text, the value that the model page pins, and computes that
   fingerprint itself. A file that stores no template, or another, gives no
   conversation. The text of the template is not in the repository: the project does
   not redistribute the files of the publisher.
2. **A conversation becomes tokens.** Messages, each a role (system, user, assistant)
   and a text, are written into a row of tokens that the caller lends, followed by the
   opening of the answer. What the template writes is read with every marker
   (`Markers::AsTokens`); the text of a message is read with none (`Markers::AsText`),
   alone, so that nothing typed joins a token of the template.
3. **What the engine does not write as the template does, it refuses.** An answer as
   the last message; an answer that holds `</think>`; a conversation without a message.
   A vocabulary in which a marker of the template is not one marker, or whose end token
   is not the one that ends a turn, gives no conversation either.
4. **The parts of a text, joined before the cut.** A text that arrives in parts is put
   together in a row of bytes that the caller lends, and is cut once whole. A part may
   end inside a character. A part that does not fit is refused whole, with the length
   that the row would need: it is never cut, and the row then gives no text until it is
   emptied. Bytes that are not UTF-8 are refused, with the place.
5. **Every limit is reported.** The row of the text, the working row of the tokenizer
   and the row of tokens each refuse with the length that they would need; an empty
   row of tokens asks for the count alone, so the count of a conversation is known
   before its first token enters a cache, and a full cache refuses with its context
   (S04, as it is).
6. **A text from the tokens that come out.** The bytes of each token go in, whole
   characters come out: the bytes of a character that is not finished wait for the
   next token, three at most. Bytes that can be no character give U+FFFD, the
   replacement character, once for each longest run that begins a character and
   cannot end it: the rule of the Unicode standard, which the standard library of Rust
   and the browsers follow. The row for the text out is lent, and too short a row is
   refused with nothing lost.
7. **The whole way on the real file**, as a test: the conversation `chat-with-system`
   of the reference run, given as messages, through the 28 blocks, to the text of its
   answer.

## Expected results

**The fingerprint**: the SHA-256 of FIPS 180-4, for any bytes, in one call. Its
examples in the standard, and a record written by a Python script from `hashlib` for
every length from 0 to 200 bytes and a few longer ones, 4,063 among them.

**The tokens of a conversation**: those that llama.cpp gives at the pinned revision,
part by part, a part that comes from a message read without any marker. For a text
that holds no user-defined marker this is what its server does with
`--no-chat-input-special`. Where the text holds one, the engine differs from the
runtime, by the decision of the study: a marker that a person typed is text.

**Records written by llama.cpp**, by a new reference program, `reference_chat`, linked
to its chat library, and a script that runs it:

- for a small vocabulary made for this slice, with the markers of the template, a few
  merges, and the six user-defined markers of the pinned one: each conversation of a
  list, as the parts that the template wrote, each with its tokens, then the tokens of
  the whole text (the default of the server), then the tokens with no marker read in a
  message (the engine's way);
- for the pinned file: each conversation of a second list, part by part and whole.
  The three conversations of the reference run must come out as the prompts of the
  recorded outputs, which another program wrote.

The lists hold the cases of the tries: each role in each place, empty texts, new lines
and spaces at the edges, a text that looks like a turn, each kind of marker typed in
each role, text that looks like template code, and the two cases that the engine
refuses, with what the runtime writes for them.

**Refusals of a file**: no value under `tokenizer.chat_template` (`MissingKey`); a value
that is no text (`InvalidKey`); a text with another fingerprint (`UnknownTemplate`).

**Refusals of a vocabulary**: `<|im_start|>`, `<|im_end|>`, `<think>` or `</think>` is not
one marker of the vocabulary (`Marker`, with its text); the end token is not
`<|im_end|>` (`EndToken`).

**Refusals of a conversation**, looked for in this order, before anything is written: no
message (`NoMessage`); an answer as the last message (`AnswerLast`); an answer that holds
`</think>` (`AnswerThinks`, with the place of the message). Then, at work: a working row
too short for a piece (`WorkingTooShort`, with the length); a row of tokens too short
(`TokensTooShort`, with the count of the whole conversation; the row holds the first
tokens).

**Refusals of a text in parts**: `RowTooShort`, with the length that the row would need
for the part; `NotText`, with the place of the first byte that belongs to no character.

**Refusals of a text out**: `RowTooShort`, with the length; the bytes that wait are kept,
and the same call with a longer row gives the text.

## Acceptance

New scenarios in `features/text.feature`, each mapped to one Rust test. The letter is X,
for text.

| Scenario | Proof |
|---|---|
| X01 | the fingerprint of the examples of FIPS 180-4, the million letters included, and of every length of the record, against what `hashlib` wrote |
| X02 | a file that gives no conversation: the three refusals of the key, each alone; a vocabulary that gives none: each of the four markers missing alone, and another end token |
| X03 | each conversation of the small record gives the tokens that llama.cpp gave with no marker read in a message; asked with an empty row, their count; where no marker is typed, also the tokens of its part-by-part way |
| X04 | each conversation in which a marker is typed, of each kind and in each role: no token of a marker but those of the template, the bytes of the tokens of each text give the text back, and the tokens differ from those that the server gives by default, which the record holds |
| X05 | the three refusals of a conversation in the stated order, the row of tokens untouched; the record shows what the runtime writes for the two that it accepts |
| X06 | a row of tokens one short is refused with the count of the conversation and holds its first tokens; a working row one number short is refused with the length; with that length the conversation passes; the length that serves a text of a given size |
| X07 | `Hel` and `lo` joined give the token of `Hello`, apart they give others; a character that arrives in two parts; a part that does not fit is refused whole with the length, the next part and the text are refused too, and the row serves again once emptied; bytes that are no text, with the place |
| X08 | tokens that share a character: nothing comes out before its last byte; for each of a set of byte strings, good and bad, and each way to cut it, the pieces put together are what the standard library gives for the whole, and each piece is whole characters; a row too short, then the same call with a longer row |
| X09 | while a conversation is written, a text joined and a text put back together, nothing is asked of the system: a counter in front of the allocator, in a test program of its own |
| X10 | on the whole pinned file: its template is recognised; each conversation of the pinned record gives the tokens of llama.cpp part by part, or, where a user-defined marker is typed, no marker and the text back; the conversation `chat-with-system`, given as messages, gives the 33 tokens of the reference run; through the 28 blocks, the highest score names `Blue`, then the end token, as the reference run recorded; the text out is `Blue`. Two texts of the record of the tokenizer whose tokens share characters come out whole. Ignored in a default run; asked without the file, it fails |

The reference program is built and run in the "Reference runtime" workflow, on x86-64
and on ARM64, and must find both committed records again. The script has a test, with a
stand-in for the program, that alters each line of a record and removes each of its
controls alone. The script of the fingerprints runs in the usual workflow. Scripts run
under Python 3.9 and 3.12, and read each file once.

The validation record will hold deliberate faults put in the Rust code and in the
scripts, each part of a compound control removed alone, and the test that catches each.

X01 to X09 run in the default test run on x86-64, ARM64 and WASM32, with each table of
characters and with the minimum Rust version. X10 runs on the real file on x86-64 and on
native ARM64. Every earlier scenario and every earlier record must be found word for
word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy of the CI, the WASM32 targets.
The lists of paths of the workflows hold every file that their steps run, and the
[test of the lists](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py) says so.

## What the owner's study asks, and where it goes

| Request of the study | Where |
|---|---|
| the special tokens are kept for the template; a marker that a person typed is text | X03, X04, X10 |
| the parts of a text that arrive apart are joined before the cut | X07 |
| a long piece is never cut to fit a row | X06, X07: a row that is too short refuses, and nothing is shortened |
| the consumer reports every limit of capacity | X06, X07, X08, and S04 for the cache |
| conformity first, then memory, then speed; the standard table by default | every expected token comes from llama.cpp; both tables run the same scenarios; nothing is measured for speed |
| parity with llama.cpp at `868803eb` | the two records, written by its own code; the one difference, the six user-defined markers typed by a person, is the study's own request and is shown case by case |

## Out of scope

- The choice of a next token and the loop that generates: the sampler, the next slice.
  X10 reads the highest score in the test itself. Scenario S01 stays planned.
- Tools, the role of a tool, an answer with its thinking, an answer to continue,
  pictures: the template has branches for them, and the engine refuses or does not
  offer what would need them.
- Any other template, and running a template: a file with another template gives no
  conversation.
- Keeping the tokens of the earlier turns in the cache from one question to the next:
  each conversation is written whole.
- One call that takes all the tokens of a prompt or none.
- Any change of the text: no normal form, no trimming. The reference runtime does none.
- The comparison of scores with the reference run, which rounds to 8 bits before each
  product: TG-006. X10 holds an order, not a distance.
- Speed. About 8 seconds for one token of the pinned model on one core of the
  development machine: the kernels are TG-008.
- No change to the reader, the operators, the positions, the attention, the
  configuration, the weights, the block, the cache or the tokenizer.

## Dependencies

None added. Python 3.9 for the scripts, as for the others. The reference program links
the chat library of llama.cpp, which the "Reference runtime" workflow already builds.
