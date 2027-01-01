# A text through the model

The sixth slice of TG-005. The [tokenizer](TOKENIZER.md) gives the tokens of one text, and the
[cache](SESSION.md) takes tokens through every block. This page says what lies between a person and
them: how the messages of a conversation become the tokens of the [pinned model](MODEL.md), how a
text that arrives in parts is put together first, and how the tokens that come out become
a text again. Every expected token comes from llama.cpp at the pinned revision `868803e`,
none from the engine.

| Function | What it does |
|---|---|
| `ChatTemplate::read` | the chat template that a file stores, if the engine knows it |
| `ChatTemplate::write` | the tokens of a conversation, then of the opening of the answer |
| `ChatTemplate::working_len` | the length of a working row that serves any conversation whose texts have at most some bytes |
| `ChatTemplate::fingerprint`, `sha256` | the SHA-256 by which a template is known, and the SHA-256 of any bytes |
| `Message`, `Role` | a message: who says it, `System`, `User` or `Assistant`, and its text |
| `JoinedText` | the parts of one text, put together in a row of bytes |
| `TextOut` | the bytes of tokens in, whole characters out |

They are in [conversation/](../crates/tacosgpu-core/src/conversation/) and [text/](../crates/tacosgpu-core/src/text/). The crate stays `no_std`, without
`unsafe`, without a dependency and without allocation: the caller lends every row.

## In plain words

A model was trained on conversations written one way: a marker where a message begins,
who speaks, the text, a marker where the message ends. A model file stores a small
program, its *chat template*, that writes a conversation that way. If the layout is
wrong by one token, the model still answers, and answers worse.

The engine does not run that program. It knows the template of the pinned model, checks
that a file stores exactly that one, and writes the same layout itself.

Two rules keep a person from passing for the template. The markers of the template are
written by their own tokens, and by no other. What a person typed is read as plain text:
a marker typed in a message is a few ordinary tokens, never the token that ends a turn
or opens one.

Text does not always arrive whole. The tokens of a text depend on all of it, so parts
are put together before the cut, in a row that the caller lends. On the way out it is
the reverse: one token may hold the first half of a character and the next token the
rest, so the engine holds the half until the character is whole.

No row is ever shortened to make something fit. A row that is too short refuses, and
says how long it should be.

## The template of a file, recognised

The pinned file stores its template under `tokenizer.chat_template`: 4,063 bytes, with
the SHA-256 that the [model page](MODEL.md) pins. `ChatTemplate::read` computes the SHA-256 of
the stored text and gives `ChatTemplate::PinnedBonsai` for that value alone. A template
that differs by one byte gives no conversation.

The text of the template is not in the repository, in the crate or in a test: it is a
file of the publisher, and the project does not redistribute it. The engine holds 32
bytes of fingerprint and the layout below, written by hand from a reading of the
template on 2026-12-27.

`sha256` is the function of the standard FIPS 180-4, for any bytes, in one call. A
caller may also name `ChatTemplate::PinnedBonsai` without a file. The tests of the small
vocabulary do, since no file of the repository can hold the template.

## What the template writes

For messages that are plain texts, with no tool, the template writes each message as:

```text
<|im_start|>ROLE
TEXT<|im_end|>
```

followed by a new line, where `ROLE` is `system`, `user` or `assistant`. After the last
message it opens the answer, with an empty think block:

```text
<|im_start|>assistant
<think>

</think>

```

The conversation `chat-with-system` of the [reference run](REFERENCE.md), given as two messages, is 33
tokens: 3 for `<|im_start|>system` and its new line, 6 for the instructions, 3 between
the two messages, 1 for `user`, 1 for its new line, 10 for the question, and 9 for the
end of the turn and the opening of the answer.

A message keeps every byte of its text: nothing is trimmed, at either edge, in any role.
The roles may come in any order, a system message may come later than the first place,
and a text may be empty.

The template writes the word `system` itself for a system message in the first place,
and takes every other role from its message. The engine reads each role as a word of
text. The tokens are the same.

An answer has two fields, its text and what the model thought before it, which may be empty.
The engine always gives both, and writes what the template writes of them. An answer that
holds `</think>` is then text like any other: the template cuts at that marker only an answer
that comes without the second field. This template leaves out what was thought before the last
question. It has one exception, which the engine does not follow: a question written as the
answer of a tool, `<tool_response>` to `</tool_response>`, counts for none, and the template
writes the thinking of the answer before it. The engine leaves it out there too.

One case is refused rather than written otherwise than it was given: an answer in the last
place. The template then gives it a think block of its own and drops its first new lines.
`AnswerLast`.

A conversation with no message is refused too, `NoMessage`. The tools and the role of a
tool have branches in the template: the engine does not offer them.

## How the text is read

The reference runtime gives the text of a conversation in parts, and says of each whether
the template wrote it or whether it comes from a message. Its server reads these parts
in one of two ways, and the engine in a third:

| | A part that the template wrote | A part that comes from a message |
|---|---|---|
| the server of llama.cpp, by default | the whole text is read at once, with every marker | the same: a marker that a person typed becomes its token |
| the server with `--no-chat-input-special` | each part alone, with every marker | each part alone, with the user-defined markers only |
| the engine | its four markers by the tokens that the vocabulary gives for them; the roles and the new lines around them alone, `Markers::AsText` | each part alone, `Markers::AsText`: no marker |

By default, then, a person who types `<|im_end|>` and a new turn of the system writes a
real turn: the conversation `looks-like-a-turn` has three beginnings of a turn for the
server and two for the engine. Read at once, a text that begins with a new line also
joins the new line that the template wrote before it: 13 tokens where the parts give 14.

The engine gives the tokens of the second way wherever a message holds none of the six
user-defined markers of the vocabulary: `<think>`, `</think>`, `<tool_call>`,
`</tool_call>`, `<tool_response>`, `</tool_response>`. Where a message holds one, the
runtime still reads it as a token, and the engine as text. This is the first of two
places where the engine differs from the reference runtime on purpose: the owner's study
asks that a marker typed by a person is text. Its help says of `--no-chat-input-special`
that it is "not a security feature", and neither is this: it settles which tokens a
model reads, not what a model does with them.

An earlier answer is read as text too. An answer that the model gave with a marker in it
does not get that marker back as a token when it is given again.

The second place is a vocabulary that holds one more marker, made of a marker of the
template and of what the template writes after it. The runtime reads what the template
wrote and takes the longest marker that fits. With `<|im_end|>` followed by a new line
as one more control marker, token 280 of the small vocabulary, it writes the shortest
conversation in 20 tokens, and the end token is in none of them. A model that ends its
turn with the end token would not read it once in what came before. The engine writes
each of the four markers by the token that the vocabulary gives for it alone, and reads
the roles and the new lines with no marker: the same 21 tokens as without that marker,
the end token after the question (X02), and the marker of 280 nowhere, even where a
person typed it (X04). A new line or the word `assistant` that a vocabulary also holds
as a marker stays text in what the template writes (X02). The owner's review of pull
request 29 asked for it, as the study did: the special tokens are kept for the template.
The pinned vocabulary and the small one hold no such marker, and their tokens stay those
of the runtime (X03, X10). What the runtime writes with token 280 was measured once, on
the development machine, and is in no record of the repository: see the
[validation record](../icm/runs/s2-text/03-validation.md#review-of-pull-request-29).

## The hybrid files

The 2B, 4B and 9B files share one template, and the 27B has its own. Each is known by its
SHA-256, as the one of the 1.7B, and written by hand in
[layout.rs](../crates/tacosgpu-core/src/conversation/layout.rs). Their tokens come from
llama.cpp at `30256a2`, the revision that reads these files.

| | 1.7B | 2B, 4B, 9B | 27B |
|---|---|---|---|
| White space of ASCII at the two ends of a text | kept | taken off | taken off |
| A system message | anywhere | first, or refused | first, or refused |
| No question of a user | written | refused | refused |
| The opening of an answer, thinking asked or not chosen | asked: refused. Not chosen: an empty block | `<think>`, left open | `<think>`, left open |
| The opening, thinking refused | an empty block | an empty block | an empty block |
| What was thought before the last question | left out | left out | kept |
| A sentence added to the system message | none | none | its level of reasoning, unless the thinking is refused |

A caller says `think` or says nothing, and then the template decides. Asked at several turns
in a row, the thinking opens at each of them: the block that is left open is the end of the
prompt, and it belongs to no message.

`ReplyOut` gives what the model writes in pieces, each said to be thinking or answer. The
first `</think>` that comes while the model thinks is the boundary, and it is in no piece. After it, a tag
that the model writes is text of its answer, as the server of llama.cpp gives it.

A message that begins with `<tool_response>` and ends with `</tool_response>` is not a
question for these templates, nor for the engine.

## The vocabulary that a template needs

`write` first looks at the vocabulary, on each call. Each of `<|im_start|>`,
`<|im_end|>`, `<think>` and `</think>` must be one marker of it, of either kind;
otherwise `Marker`, with the text of the first one that is not. The end token of the
vocabulary must be `<|im_end|>`, otherwise `EndToken`: a model that ends its turn with
one token must not be stopped on another. The four tokens found there are the ones that
`write` then writes for the markers of the template.

## The rows of a conversation

`write` takes two rows, as [`encode`](TOKENIZER.md#refusals) does.

- **The row of tokens.** An empty row asks for the count alone, so the count of a
  conversation is known before a row is lent and before its first token enters a
  [cache](SESSION.md). A row that is too short is refused with the count,
  `TokensTooShort`, and holds the first tokens.
- **The working row.** A part is cut into pieces and each piece is merged in this row:
  seven numbers per byte of the longest piece. `working_len` gives a length that serves
  any conversation whose texts have at most some bytes, and never less than 63 numbers:
  the word `assistant`, which every conversation writes, is 9 bytes. A row that is too
  short for a piece is refused with the length that the piece needs,
  `Tokenizer(WorkingTooShort)`.

For `chat-with-system`: 33 tokens, 132 bytes; a working row of 266 numbers for its longest
text of 38 bytes, 1,064 bytes.

A row of Rust holds `isize::MAX` bytes at most, half of what the machine addresses.
`working_len` gives no length that such a row could not have. `write` refuses with
`SizeOverflow`, before any work, a conversation whose text is longer than a quarter of
that: a token is at least one byte of the text and takes four in the row of tokens, so
the count that `write` gives always fits a row. Where a count is 32 bits, that is
536,870,911 bytes of conversation.

A working row has the same bound, and one piece may ask for more. Where a count is 32
bits, a piece of 76,695,844 letters asks for 536,870,908 numbers, and a row that is
shorter is refused with that length. One letter more asks for 536,870,915 numbers,
2,147,483,660 bytes, which no row can be: `SizeOverflow`, at work, as `working_len`
gives no length for it. Where a count is 64 bits no text is that long.

## A text that arrives in parts

`JoinedText` is cut in a row of bytes that the caller lends. `push` adds a part after
those already there; `text` gives the whole; `clear` empties the row for a new text.

- `Hel` and `lo`, joined, are the one token of `Hello` in the small vocabulary. Cut
  apart they are four tokens.
- A part may end inside a character. Until the next part ends it, `text` refuses with
  `NotText` and the place of the first byte that belongs to no whole character. Bytes
  that are not UTF-8 are refused the same way.
- A part that does not fit is refused whole, `RowTooShort`, with the length that the
  row would need for it. It is never cut. The row then refuses every part and gives no
  text, `PartMissing`, until `clear`: a text that lacks a part must not be cut.

## A text from the tokens that come out

`TextOut::push` takes the bytes of a token and writes, in a row that the caller lends,
the whole characters that these bytes end or hold. The bytes of a character that is not
finished wait, three at most, for the token that ends it. `end` gives what the waiting
bytes are worth when nothing follows.

Bytes that can be no character give U+FFFD, the replacement character, once for each
longest run that begins a character and cannot end it. This is the rule of the Unicode
standard, which the standard library of Rust follows in `String::from_utf8_lossy`:
whatever the places where a row of bytes is cut, the texts that come out, end to end,
are what that function gives for the whole row.

A row that is too short is refused with the length that it must have, and nothing is
taken: the same call with a longer row gives the text.

In the pinned vocabulary this is common. The 29 tokens of the text `pictures` of the
[record of the tokenizer](../fixtures/bonsai-1.7b/README.md#texts-and-token-ids) include 18 whose bytes are not whole characters,
and one character of `letters-beyond-the-first-plane` is spread over three tokens.

## Refusals

A file that gives no template:

| Refusal | When |
|---|---|
| `MissingKey` | no value under `tokenizer.chat_template` |
| `InvalidKey` | a value that is not a text |
| `UnknownTemplate` | a text with another fingerprint |

A conversation that is not written. Nothing is written before all have passed:

| Refusal | When |
|---|---|
| `Marker` | a marker of the template is not one marker of the vocabulary |
| `EndToken` | the end token of the vocabulary is not `<\|im_end\|>` |
| `NoMessage` | no message |
| `AnswerLast` | the last message is an answer |
| `NoThinking` | the thinking is asked, and the template has none |
| `SystemNotFirst` | a system message that is not in the first place, with its place. Hybrid files only |
| `NoQuestion` | no message is a question. Hybrid files only |
| `SizeOverflow` | more bytes than a row of tokens can have tokens |

Then, at work: `Tokenizer`, with what the tokenizer said of a piece; `SizeOverflow`
again, for a piece whose working row no row can be; and `TokensTooShort`, with the count
of the conversation. After `Tokenizer` or that `SizeOverflow`, what the row of tokens
holds means nothing.

A row of text: `RowTooShort` with the length, `NotText` with the place, `PartMissing`.

## Where the expected values come from

Five records, none written by the engine.

| Record | What it holds | From |
|---|---|---|
| [small_tokens.tsv](../fixtures/text/small_tokens.tsv) | 31 conversations with a small vocabulary: the parts that the template wrote, the tokens of each, and the tokens read three ways | llama.cpp, through [reference_chat.cpp](../reference/reference_chat.cpp) |
| [conversation_tokens.tsv](../fixtures/bonsai-1.7b/conversation_tokens.tsv) | 33 conversations with the pinned model, read two ways | the same program |
| [thinking_tokens.tsv](../fixtures/text/thinking_tokens.tsv) | 60 conversations, each with the thinking asked, refused and not chosen, with a small vocabulary and the two hybrid templates | llama.cpp at `30256a2`, through the same program |
| [conversation_tokens.tsv](../fixtures/hybrid/conversation_tokens.tsv) | the same conversations with the four published files | the same |
| [fingerprints.tsv](../fixtures/text/fingerprints.tsv) | the SHA-256 of 205 messages | the `hashlib` of Python |

`reference_chat.cpp` is a short program of this repository, built with llama.cpp at the
pinned revision. It asks llama.cpp to run the template that a file stores, and to cut
each part and the whole text into tokens. It holds no layout and no rule of its own.
[reference_chat.py](../scripts/reference_chat.py) gives it the conversations and keeps its answer. The "Reference
runtime" workflow builds the program and wants both records found again, line for line,
on x86-64 and on ARM64.

The [small vocabulary](../fixtures/text/README.md) has the markers of the template and the six user-defined
markers of the pinned one. The file given to the program stores the pinned template,
which the script holds by its size and its SHA-256. A second run, with the user-defined
markers written as control markers, gives the third way: no marker read in a message.
The [record of the pinned model](../fixtures/bonsai-1.7b/README.md#conversations) has two ways only, since the script does not write a
second copy of a 248 MB file. Its three first conversations are prompts of the reference
run, and must come out as the tokens that another program recorded for them.

The script is tested in the usual CI with a stand-in for the program. A record that
differs by one token, a conversation that the record does not hold, a program that fails
or answers something else are each refused.

## The study of 2026-12-26

The owner's study of the cut of Unicode text makes four requests to whoever uses the
tokenizer. Each is held by a scenario:

| Request of the study | Held by |
|---|---|
| the special tokens are kept for the template; a marker that a person typed is text | X03, X04, and X10 on the real file; X02 and X04 for a vocabulary with a longer marker |
| the parts of a text that arrive apart are joined before the cut | X07 |
| a long piece is never cut to fit a row | X06 and X07: a row that is too short refuses, and nothing is shortened |
| the consumer reports every limit of capacity | X06, X07 and X08 for the rows of this page, with no length that a row cannot have; S04 for a full cache |

Its order of priorities is kept: every expected token comes from llama.cpp, the rows are
lent and counted, and nothing here is measured for speed. Both tables of characters run
the same scenarios, the standard one by default.

## On the real file

Scenario X10 reads the pinned file. It is ignored by default, fails when asked to run
without the file, and runs in the workflow of the real model on x86-64 and on ARM64.
The command also runs [S12](GENERATION.md). Each test loads the 248 MB file.
Use one test thread so that the first copy is released before the second loads.

```sh
TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_text -- --ignored --nocapture --test-threads=1
```

It finds that the template of the file is recognised; that 27 conversations of the record
give the tokens of llama.cpp, part by part; that the 5 in which a user-defined marker is
typed give no token of a marker but those of the template, and the text back; and that
the conversation which the template writes otherwise is refused.

Then the whole way. The conversation `chat-with-system`, given as two messages, gives the
33 tokens of the reference run. These go through the 28 blocks in a [cache](SESSION.md). The
highest score then names token 10331, and after that token the end token 151645: the
whole answer that the reference run recorded. The bytes of token 10331, through
`TextOut`, are `Blue`.

X10 holds which token has the highest score, not the scores themselves: the reference
run rounds to 8 bits before each product, and the engine does not. Comparing scores with
it is TG-006.

It prints the two highest scores each time. On the development machine and on both
runners the lines are the same: token 10331, 23.883062 ahead of 19.453402, then token
151645, 18.836905 ahead of 17.215971. See the [validation record](../icm/runs/s2-text/03-validation.md#x10-on-three-machines).

## What this page does not say

- **Choice of the next token.** X10 reads the highest score in the test itself.
  [S12](GENERATION.md) exercises the engine's own loop on the same conversation.
- **No fourth template, and no template run.** A file with another template gives no
  conversation. Each layout was written from a reading of its template; a new template
  is a new variant, with records of its own.
- **No tool, no answer to continue, no picture, no level of reasoning.** The 27B takes the
  one that its template writes when nobody gives any.
- **No earlier turn kept in a cache.** Each conversation is written whole.
- **No change of a text of the 1.7B**: no normal form, no trimming. The reference runtime does
  none. The [hybrid files](#the-hybrid-files) lose the white space of their ends.
- **A typed marker is text, and that is all.** What a model does when it reads the
  words of a marker is not something a tokenizer settles.
- **The tokenizer used alone still names a working row that no row can be.** Where a
  count is 32 bits, `encode` refuses that piece of 76,695,845 letters with
  `WorkingTooShort` and 536,870,915 numbers. `write` turns it into `SizeOverflow`; the
  [tokenizer](TOKENIZER.md#refusals), merged before this slice, is not changed here.
- **The length that `RowTooShort` gives may be one that no row can have.** For
  `JoinedText` it is the sum of two lengths of rows that exist; for `TextOut` it stops
  at the largest count. Both are refusals: nothing is lent on their word.
- **The SHA-256 of a row of 2^61 bytes or more** is outside the standard, which writes
  a length in bits on 64 bits. No machine holds such a row; the length is then written
  modulo 2^64.
- **No speed.** One token of the pinned model takes about 9 seconds on one core of the
  development machine at the lowest priority, about 1 second on the x86-64 runner of
  the CI and 1.5 on its ARM64 runner: one run each, on shared machines. The kernels are
  TG-008.

## Commands

```sh
cargo test -p tacosgpu-core --test fingerprint --test conversation --test text --test text_allocation
python3 scripts/text_fingerprints.py --check fixtures/text/fingerprints.tsv
python3 scripts/tests/test_text_fingerprints.py
python3 scripts/tests/test_reference_chat.py
```

The records of llama.cpp are written again with the commands of [their](../fixtures/text/README.md)
[pages](../fixtures/bonsai-1.7b/README.md#conversations), after the build of the [reference run](REFERENCE.md#run-it).
