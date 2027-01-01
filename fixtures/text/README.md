# Records of a conversation

Seven small text files say what the engine must make of a conversation, and how it must
compute the fingerprint of a chat template. None of them was written by the engine. The
[text page](../../docs/TEXT.md) explains each rule.

| File | What it holds | Written by |
|---|---|---|
| `small_vocabulary.tsv` | a vocabulary of 280 tokens and 15 merges, made for the tests of a conversation | hand; a throwaway loop laid out the 256 lines of the bytes |
| `small_conversations.json` | 31 conversations for this vocabulary, each with what it is there for | hand |
| `small_tokens.tsv` | the text that the pinned chat template writes for each of them, part by part, and its tokens, read three ways | [reference_chat.py](../../scripts/reference_chat.py), from the program [reference_chat](../../reference/reference_chat.cpp), built with llama.cpp |
| `thinking_vocabulary.tsv` | a vocabulary of 292 tokens and 27 merges, cut as the hybrid files cut, made for conversations with thinking | hand, from the lines of `small_vocabulary.tsv` |
| `thinking_conversations.json` | 60 conversations, each with what it is there for; an answer may carry its thinking | hand |
| `thinking_tokens.tsv` | the tokens that the two chat templates of the hybrid files give for each of them with this vocabulary, with the thinking asked, refused and not chosen | [reference_thinking.py](../../scripts/reference_thinking.py), from the program [reference_chat](../../reference/reference_chat.cpp), built with the llama.cpp of the hybrid files |
| `fingerprints.tsv` | the SHA-256 of 205 messages | [text_fingerprints.py](../../scripts/text_fingerprints.py), from the `hashlib` of Python |

Fields are separated by tabs. Lines that start with `#` are comments. Do not edit the
two written records by hand: the "Reference runtime" workflow writes `small_tokens.tsv`
again and wants the same lines, on x86-64 and on ARM64, and the usual CI does the same
for `fingerprints.tsv`. `thinking_tokens.tsv` is written on the desk computer, where the hybrid
files are: no hosted run has them.

The Rust tests of scenarios X01 to X09 read them: [tests/fingerprint.rs](../../crates/tacosgpu-core/tests/fingerprint.rs),
[tests/conversation.rs](../../crates/tacosgpu-core/tests/conversation.rs), [tests/text.rs](../../crates/tacosgpu-core/tests/text.rs) and [tests/text_allocation.rs](../../crates/tacosgpu-core/tests/text_allocation.rs). They
build the file of the small vocabulary from its record, and must give the tokens of
the `text` lines.

## What is not here

The chat template of the pinned model is a file of its publisher, and the project does
not redistribute it: [the model page](../../docs/MODEL.md) pins its size and its SHA-256, and
[fetch_pinned_model.sh](../../scripts/fetch_pinned_model.sh) fetches it beside the model. `small_tokens.tsv`
names it by these two figures. The script refuses any other file in its place.

## The small vocabulary

A vocabulary that a person can read whole, with the lines and fields of the
[small vocabulary of the tokenizer](../tokenizer/README.md#the-small-vocabulary). The file built from it has no tensor.

What was put in it:

- The keys that the pinned file has for its tokenizer. The end token is `<|im_end|>`,
  as in the pinned file.
- Nine markers, with the texts and the kinds that they have in the pinned vocabulary:
  three control markers, `<|endoftext|>`, `<|im_start|>` and `<|im_end|>`, then the six
  user-defined ones, `<tool_call>`, `</tool_call>`, `<tool_response>`,
  `</tool_response>`, `<think>` and `</think>`.
- The 256 bytes, so that every text has tokens: the token of byte `b` is `b + 9`.
- Fifteen merges, each for one thing that a conversation must show:
  - `\n\n`, which the template writes after `<think>` and after `</think>`. A text that
    begins with a new line joins the new line that the template wrote before it, when
    the whole text is read at once.
  - `Hello`, in four merges. `Hel` and `lo` cut apart do not give the token of `Hello`:
    the example of the owner's study of 2026-12-26.
  - `user`, in three merges: the word of a role is one token, as in the pinned file.
  - `é`, a character of two bytes in one token.
  - `<|` and `|>`, the edges of a control marker, typed by a person.
  - ` t` and ` th`, a space joined to the word after it.
  - The two halves of `😀`, a character of four bytes: no token holds it whole, so a
    text given back token by token must wait for the second one.

## The conversations and their tokens

Each conversation of `small_conversations.json` has a name, and `shows` says why it is
there. A message is a role, `system`, `user` or `assistant`, and a text.

The program of this repository asks llama.cpp to run the template that the file stores,
with the answer opened and no tool. llama.cpp gives the text in parts and says of each
whether the template wrote it or whether it comes from a message.

| First field | Then |
|---|---|
| `vocabulary` | the record of the vocabulary, the length of the file built from it without the template, and the fingerprint of its bytes |
| `template` | the key that stores the template in the file given to the program, the length of the template in bytes, its SHA-256 |
| `count` | how many conversations were written |
| `message` | the name of a conversation; the place of a message; its role; the bytes of its text in hexadecimal |
| `part` | the name of a conversation; the place of a part; `template` or `message`; the bytes of the part in hexadecimal; how many tokens; the tokens of the part cut alone |
| `whole` | the name of a conversation; how many tokens; the tokens of the whole text, read with every marker |
| `text` | the name of a conversation; how many tokens; the tokens of the parts, one after the other, when no marker is read in a part that comes from a message |

The three ways to read a conversation:

| Written | The reference runtime reads | Who does so |
|---|---|---|
| `whole` | the whole text at once, with every marker | the server of llama.cpp, unless it is told otherwise |
| `part`, one after the other | each part alone; in a part that comes from a message, the user-defined markers only | the server of llama.cpp with `--no-chat-input-special` |
| `text` | each part alone; in a part that comes from a message, no marker | the engine |

For `text`, the script gives the program a second file, built from the same record with
each user-defined marker typed as a control marker: llama.cpp then reads no marker in a
part that comes from a message. The script wants the same parts from both runs, and the
same tokens for every part that the template wrote and for the whole text. The
[record of the pinned model](../bonsai-1.7b/README.md#conversations) has no `text` line: the script
does not write a second copy of a 248 MB file.

What the record shows, and what the test of the script holds:

- The parts that come from a message are the roles and the texts as they were given, in
  their order, for 30 conversations of 31. A system message in the first place has its
  role written by the template. An earlier answer keeps the new lines at its edges.
- The other one is `answer-last`: the template writes another text than the one it was
  given. The engine refuses it.
- Each answer is given to the template with its thinking, empty here. An answer that holds
  `</think>` is then written whole.
- Seven conversations have other tokens whole than part by part: a text that begins
  with a new line, and a control marker typed by a person.
- Five have other tokens for `text` than part by part: each holds a user-defined
  marker in the text of a message.

A text with no byte and a list with no token are written `-`. A fingerprint is the
64-bit FNV-1a of the bytes, as in the [record of the weights](../weights/README.md).

To write the record again, with the program built by the workflow of the
[reference run](../../docs/REFERENCE.md) and the template fetched beside the model:

```sh
python3 scripts/reference_chat.py <build>/reference_chat \
  --vocabulary fixtures/text/small_vocabulary.tsv --template <chat_template.jinja> \
  --conversations fixtures/text/small_conversations.json --write fixtures/text/small_tokens.tsv
```

## Fingerprints

The engine knows the pinned chat template by its SHA-256, which it computes itself.
`fingerprints.tsv` holds what another program computes for 205 messages.

| First field | Then |
|---|---|
| `rule` | how the bytes of a message are made from its length |
| `count` | how many messages |
| `sha256` | the length of a message in bytes, then its SHA-256 |

The lengths are every one from 0 to 200, then 1,000, 4,063, the length of the pinned
template, 65,536 and 100,000. From 0 to 200, a message fills a block of 64 bytes three
times, and three times its ending needs one block more.
The test of the script holds the line of length 0 against the value that the standard
FIPS 180-4 is known by.

```sh
python3 scripts/text_fingerprints.py --check fixtures/text/fingerprints.tsv
```

## Conversations with thinking

The chat templates of the hybrid files open a think block, and may write the thinking of an
earlier answer again. Two records hold what llama.cpp makes of the same 60 conversations:
`thinking_tokens.tsv` with the small vocabulary below, and
[conversation_tokens.tsv](../hybrid/conversation_tokens.tsv) with the vocabulary of the four
published files. The script reads the chat template in each model file, and no weight.

| First field | Then |
|---|---|
| `vocabulary` | the record of the vocabulary, the length of the file built from it without a template, and the fingerprint of its bytes |
| `model` | a model file, its length in bytes, the template that it stores |
| `layout` | the name that these records give to a template, its length in bytes, its SHA-256 |
| `count` | how many conversations were written |
| `message` | the name of a conversation; the place of a message; its role; the bytes of its text, then of its thinking, in hexadecimal |
| `whole` | a template; a conversation; what was asked of the thinking; how many tokens; the tokens of the whole text, read with every marker, as the server reads it |
| `text` | the same, when a marker typed in a message is ordinary text, as the engine reads it; written only where it differs from `whole` |
| `refused` | a template; a conversation; what was asked of the thinking; the reason that the template gives |

What was asked is `unset`, `on` or `off`. Ways that give the same answer share a line: nothing
chosen is always what is asked, for both templates.

For `text`, the program reads the same file a second time with its markers under a disguise: the
first byte of each is changed, in the vocabulary and where the template writes it. A marker typed
in a message is then no marker, and llama.cpp still reads the whole text at once. The script wants
the same text from both runs, and the same tokens wherever no marker is typed.

What `thinking_vocabulary.tsv` adds to the small vocabulary: the cut of the hybrid files, and
merges that join a line end to what may stand before it. The template writes a line end after a
thinking. Those that the cut allows, a point, an apostrophe, `>`, and the last bytes of a picture,
of an ideographic space and of a wide mark, are one token with it; `a` and `1` have such a merge
too, that the cut must never let happen. In the published vocabulary no token joins a text and a
line end: there, only an empty thinking shows the join, as the token of two line ends.

```sh
python3 scripts/reference_thinking.py <build>/reference_chat \
  --model <Ternary-Bonsai-2-2B-PTQ1_0.gguf> --model <Ternary-Bonsai-2.5-27B-PTQ1_0.gguf> \
  --vocabulary fixtures/text/thinking_vocabulary.tsv \
  --conversations fixtures/text/thinking_conversations.json --write fixtures/text/thinking_tokens.tsv
```

Without `--vocabulary`, and with the four files, it writes the record of the published vocabulary.
