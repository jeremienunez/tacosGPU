# Reference files of the pinned Bonsai 1.7B Q1_0 model

Twelve small text files describe the [pinned model](../../docs/MODEL.md).
They cover fixed inputs, the GGUF directory and measurements from
llama.cpp, BitGPU and a scalar F32 oracle. The weights stay outside Git.

| File | What it holds | Written by |
|---|---|---|
| `reference_directory.tsv` | the directory of the GGUF file: names, shapes, positions, checksums | the reader of llama.cpp |
| `prompts.json` | the fixed prompts given to the reference runtime | hand |
| `reference_outputs.tsv` | the token ids and the logits that llama.cpp computes on these prompts | the runtime of llama.cpp |
| `long_prompts.json` | one prompt of 2,593 tokens, written by a rule, for a context past 2,048 | hand |
| `long_reference.tsv` | what llama.cpp adds to that prompt: the token ids, and the logits of the generated steps only | the runtime of llama.cpp, by the two commands of the [reference page](../../docs/REFERENCE.md#a-prompt-past-2048-tokens) |
| `scalar_logits.tsv` | five F32 scores per position of the two S12 sequences | [independent oracle](../../docs/LOGITS.md) |
| `token_texts.json` | 102 more texts, each with what it is there for | hand; 51 are texts of the owner's study of 2026-12-26 |
| `token_ids.tsv` | the token ids of the 20 prompts and of these 102 texts, each read two ways | the program `llama-tokenize` of llama.cpp |
| `conversations.json` | 33 conversations, each with what it is there for | hand; the first three are prompts of `prompts.json`, as messages |
| `conversation_tokens.tsv` | the text that the chat template of the file writes for each of them, part by part, and its tokens, read two ways | the program `reference_chat` of this repository, built with llama.cpp |
| `memory_plan.tsv` | the bytes that the file fixes: weights, scales, stored tokenizer, one row of logits, KV cache | a script of this repository, from `reference_directory.tsv` |
| `configuration.tsv` | what the file fixes about the computation: the keys that are read, the sorts of tensors, the figures and the two plans | a script of this repository, from `reference_directory.tsv` |
| `first_block.tsv` | 12 tokens, a fingerprint of the row of each in the table of tokens, and one value in 32 of the state of each after the first block | a script of this repository, from three files of BitGPU; it computes nothing |
| `all_blocks.tsv` | the same 12 tokens, and for each, after the 28 blocks: its five highest scores with the tokens that they name, the size of the row of its scores, and one score in 1,024 | a script of this repository, from two files of BitGPU; it computes that size and that order, and nothing else |

## Reference directory

`reference_directory.tsv` describes the [pinned model](../../docs/MODEL.md)
as another project's reader sees it. It holds names, shapes, positions and
checksums. It holds no weights.

- Written by [model_reference.py](../../scripts/model_reference.py), which
  uses `gguf-py` from llama.cpp and NumPy, and no code of this repository.
- Read by the Rust test of scenario G01, [tests/model.rs](../../crates/tacosgpu-core/tests/model.rs),
  which must find the same figures with the project's own reader.
- Do not edit it by hand. Rebuild it with `--write`, or compare it with
  `--check`, as the [model page](../../docs/MODEL.md) shows.

## Lines

Fields are separated by tabs. Lines that start with `#` are comments.

| First field | Then |
|---|---|
| `file` | file name, size in bytes, SHA-256 |
| `header` | version, alignment, number of pairs and tensors, start of tensor data, tensor bytes, length the file must have |
| `tokenizer` | number of tokens and merges and size of the chat template, written only after they were found equal to the pinned tokenizer files |
| `meta` | key, type, value |
| `tensor` | name, type, shape, position in the file, size, checksum of the payload |

A `meta` value is written in full for numbers and booleans. A float is the
hexadecimal form of its stored bits, so that nothing is rounded. A string is
its length and checksum. An array is its element type, its number of
elements, the size of its stored bytes and their checksum.

A Q1_0 `tensor` line has three more fields: the number of blocks, the
checksum of all the scales, and the checksum of the first row once decoded to
32-bit floats.

Checksums are CRC-32, as in zlib. They detect a difference; they are not a
protection against tampering. The SHA-256 of the `file` line plays that role.

## Prompts and reference outputs

[prompts.json](prompts.json) lists the prompts of the [reference run](../../docs/REFERENCE.md).
Each has a name, a text, and `special`: whether markers such as
`<|im_start|>` are read as the model's special tokens or as ordinary text. A
prompt with `new_tokens` is evaluated, then continued greedily for that many
tokens, or until the model ends its answer. The number is chosen so that
the continuation stops before its first close choice. The others are only
cut into tokens. The texts were written for this
project.

`reference_outputs.tsv` is what the reference runtime computes on them.

- Written by [reference_outputs.py](../../scripts/reference_outputs.py), which runs the program built from
  [reference/](../../reference/) against llama.cpp at the pinned revision. No code of the engine is involved.
- Nothing in Rust reads it yet. The tokenizer of the engine (TG-005) will be
  compared with its token ids. For the logits, the 0.5 and 0.06 of the
  [reference page](../../docs/REFERENCE.md) serve only the comparison of the
  runtime with itself between architectures: the thresholds of the engine
  are defined apart, in TG-006, against an independent scalar oracle in
  32-bit floats.
- A row with a NaN or an infinity is never written.
- Do not edit it by hand. After a change of `prompts.json`, write it again
  on an x86-64 machine, as the [reference page](../../docs/REFERENCE.md)
  explains. The "Reference runtime" workflow then wants the same lines on
  its x86-64 runner, and the same token ids with logits within 0.5 on ARM64.

| First field | Then |
|---|---|
| `model` | file name, size in bytes, SHA-256, size of the vocabulary |
| `runtime` | processor architecture and instruction sets of the build that wrote the file |
| `tokens` | prompt name, `plain` or `special`, number of tokens, token ids |
| `added` | prompt name, why the continuation stopped (`limit`, or `end token` and its id), number of added tokens, their ids |
| `row` | prompt name, position, token id at that position, then the summary of the logits computed after that token |
| `digest` | prompt name, number of rows, SHA-256 of all the rows of that prompt as 32-bit floats |

A row of logits has one value per token of the vocabulary, 151,669 here. Its
summary has four fields: the eight highest logits, written `token id:value`
from the highest down; the logit of every 10,000th token id, in the same
form; the mean of the whole row; its standard deviation. Values have nine
significant digits, enough to give back the same 32-bit float.

The first pair of a `row` is the token that a greedy continuation would
choose next. A file is written only if every choice actually made leads the
second pair by 1.0 or more: the reference runtime itself differs by up to
0.15 on a logit between x86-64 and ARM64, so a closer choice could go the
other way on another processor. The rows of the other positions are
recorded as they are, close or not.

## Scalar F32 scores

Each of the 57 lines of [scalar_logits.tsv](scalar_logits.tsv) has ten
fields. The case name, zero-based position and input token ID identify
the row. Next come the top ID and its score, the second ID and its score,
then the scores at vocabulary IDs 0, 77777 and 151668. Each score has nine
significant digits to preserve the F32 value. [S13](../../docs/LOGITS.md#reproduce)
checks these fixed values against the independent calculation and compares
the engine against every freshly computed score.

## Texts and token ids

[token_texts.json](token_texts.json) lists texts that are only cut into tokens: one or more for each
rule of the [tokenizer](../../docs/TOKENIZER.md), in several scripts, with every marker of the
model. Each has a name, and `shows` says why it is there. The first 48 were written for
this project; two of them take the words of the checks of BitGPU. The 51 named `study-`
are the texts of the [record of pieces](../tokenizer/README.md#the-texts-and-their-pieces), but the empty one, which is already
there: a test of the script holds the two files against each other. The last three are
a word given whole, then its two parts given alone.

`token_ids.tsv` holds the tokens of the 20 prompts, then of these 102 texts.

- Written by [reference_tokens.py](../../scripts/reference_tokens.py), which gives each text twice to the program
  `llama-tokenize` of llama.cpp at the pinned revision: with control markers read as
  tokens (`special`), and with control markers read as ordinary text (`plain`). The
  script computes no token. A user-defined marker is a token both ways.
- For each prompt, the script wants the tokens that `reference_outputs.tsv` holds for
  the way this prompt reads markers. That file was written by another program.
- Read by the Rust test of scenario D08, which must give the same tokens for the same
  bytes on the real file.
- Do not edit it by hand. Its lines are those of the [small record](../tokenizer/README.md), with a
  first line `model`: the name of the file, its size in bytes and its SHA-256.

```sh
python3 scripts/reference_tokens.py <build>/bin/llama-tokenize --model <Bonsai-1.7B-Q1_0.gguf> \
  --texts fixtures/bonsai-1.7b/token_texts.json --prompts fixtures/bonsai-1.7b/prompts.json \
  --outputs fixtures/bonsai-1.7b/reference_outputs.tsv --write fixtures/bonsai-1.7b/token_ids.tsv
```

## Conversations

[conversations.json](conversations.json) lists conversations: messages, each a role and a text. Each
has a name, and `shows` says why it is there. They are those of the
[small record](../text/README.md#the-conversations-and-their-tokens), with real words, and one more: two private
characters, which another part of the runtime removes from a text and which stay here.

`conversation_tokens.tsv` holds what the chat template that the file stores writes for
each of them, and the tokens of that text.

- Written by [reference_chat.py](../../scripts/reference_chat.py), which gives the conversations to the program
  [reference_chat](../../reference/reference_chat.cpp), built with llama.cpp at the pinned revision. The script
  computes no token and writes no text of its own.
- The first three conversations are the prompts `chat`, `chat-in-french` and
  `chat-with-system` of the reference run, which `prompts.json` writes by hand with the
  markers of the template. The script wants, for each, the tokens that
  `reference_outputs.tsv` holds, part by part and whole: the template gives the text
  that was written by hand.
- Read by the Rust test of scenario X10, [tests/model_text.rs](../../crates/tacosgpu-core/tests/model_text.rs), which must write
  the same tokens for the same messages on the real file.
- Do not edit it by hand. Its lines are those of the [small record](../text/README.md#the-conversations-and-their-tokens), with a
  first line `model` in the place of `vocabulary` and `template`, and no `text` line:
  the name of the file, its size in bytes and its SHA-256.
- Where no user-defined marker is in the text of a message, the engine must give the
  tokens of the parts, one after the other. Four conversations hold one: there, the
  engine reads it as text, and the record of the small vocabulary holds what it gives.

```sh
python3 scripts/reference_chat.py <build>/reference_chat --model <Bonsai-1.7B-Q1_0.gguf> \
  --outputs fixtures/bonsai-1.7b/reference_outputs.tsv \
  --conversations fixtures/bonsai-1.7b/conversations.json --write fixtures/bonsai-1.7b/conversation_tokens.tsv
```

## Memory figures

`memory_plan.tsv` holds the bytes that the pinned file fixes, as the
[memory page](../../docs/MEMORY.md) explains them. They are arithmetic on
`reference_directory.tsv`, not a measure of any program.

- Written by [model_memory.py](../../scripts/model_memory.py), in Python, with
  no Rust code and without the model file.
- Read by the Rust test of scenario M08, [tests/model_memory.rs](../../crates/tacosgpu-core/tests/model_memory.rs),
  which must compute the same lines from the directory of the real file.
- Do not edit it by hand. Write it again with `--write` after a change of
  `reference_directory.tsv`; the usual CI compares it with `--check`.

| First field | Then |
|---|---|
| `shape` | what the directory declares, as `name=value`: blocks, width of the embedding, KV heads, key length, value length, vocabulary, trained context |
| `item` | `weights`, `scales`, `tokenizer` or `logits`, then its bytes |
| `kv` | how a value is stored (`F32` or `F16`), the context, then the bytes of the KV cache |

The contexts are 512 and 2,048, which the PO names, and the context the
model was trained for.

## Configuration

`configuration.tsv` holds what the pinned file fixes about the computation, as the
[configuration page](../../docs/CONFIGURATION.md) explains it: the keys that are read, the sorts
of tensors, the figures and the words of the two plans. It follows from
`reference_directory.tsv` and is not a measure of any program.

- Written by [model_configuration.py](../../scripts/model_configuration.py), in Python, with no Rust code and
  without the model file.
- Read by the Rust tests of scenarios R02 and R05: [tests/configuration.rs](../../crates/tacosgpu-core/tests/configuration.rs)
  builds a directory from its keys and tensors, and [tests/model_configuration.rs](../../crates/tacosgpu-core/tests/model_configuration.rs)
  reads the directory of the real file. Both must find the other lines.
- Its lines are described with the [records of configuration](../configuration/README.md).
- Do not edit it by hand. Write it again with `--write` after a change of
  `reference_directory.tsv`; the usual CI compares it with `--check`.

## First block, as another engine computes it

`first_block.tsv` holds what the reference computation of [BitGPU](https://github.com/stfurkan/bitgpu) gives for
the pinned file after its first block, as the [block page](../../docs/BLOCK.md) explains. That
computation is a NumPy script: it shares no code with this repository nor with
llama.cpp.

- Written by [block_reference.py](../../scripts/block_reference.py), from three files of the folder
  `test-fixtures/forward-1.7b-gguf` of BitGPU at the revision
  `fb2d6c00a9a6800a1d92722b87af03007c59ab10`: `ids.i32.bin`, the 12 tokens;
  `embed.bin`, their rows in the table of tokens; `layer0.bin`, their states
  after the first block. Each file is held to its length and to a SHA-256
  written in the script. The script copies values and computes none, apart from
  a fingerprint and the size of a row.
- Read by the Rust test of scenario B07, [tests/model_block.rs](../../crates/tacosgpu-core/tests/model_block.rs), which
  takes the same tokens through the first block of the real file.
- BitGPU is under the MIT licence, copyright (c) 2026 Sait Furkan Teke. The
  three files are not copied here: the record holds 768 of their values.
- Do not edit it by hand. Write it again with `--from <folder> --write`, or
  compare it with `--check`; the workflow of the real model fetches the three
  files at the pinned revision and compares.

| First field | Then |
|---|---|
| `source` | the repository, the revision and the folder that the three files come from |
| `file` | a file name, its size in bytes, its SHA-256 |
| `text` | the 12 tokens, and the position of each: 0 to 11 |
| `row` | a token, its position, the fingerprint of its row in the table of tokens, the size of its state after the first block, then one value of that state in 32: 64 values |

The fingerprint is 64 bits over the 32-bit words of the 2,048 values of the
row, as in the [fixture of the operators](../operators/README.md). The size of a state is the square
root of the sum of the squares of its 2,048 values, as a 32-bit word. The 64
values are the values 0, 32, 64 and so on, each as a 32-bit word.

## Scores after every block, as another engine computes them

`all_blocks.tsv` holds what the same reference computation of [BitGPU](https://github.com/stfurkan/bitgpu) gives for the
pinned file after its 28 blocks: the output scores of the same 12 tokens, as the
[page of the cache](../../docs/SESSION.md#on-the-real-file) explains.

- Written by [session_reference.py](../../scripts/session_reference.py), from two files of the same folder at the same
  revision: `ids.i32.bin`, the 12 tokens, and `logits.bin`, 7,280,112 bytes, the 151,669
  scores of each. Each file is held to its length and to a SHA-256 written in the
  script. The script copies values. It computes two things: the size of each row of
  scores, and which scores are the highest.
- Read by the Rust test of scenario S08, [tests/model_session.rs](../../crates/tacosgpu-core/tests/model_session.rs), which takes
  the same tokens through every block of the real file, in a cache.
- The script refuses to write the record when, among the six highest scores of a
  token, two neighbours are closer than 1/1024: the order of the five highest would not
  be decided. In the files of BitGPU the closest two are 0.0025 apart.
- `logits.bin` is not copied here. Of its 1,820,028 values the record holds one in
  1,024, 1,788 values, and the five highest of each token. BitGPU is under the MIT
  licence, copyright (c) 2026 Sait Furkan Teke.
- Do not edit it by hand. Write it again with `--from <folder> --write`, or compare it
  with `--check`; the workflow of the real model fetches the two files at the pinned
  revision and compares.

| First field | Then |
|---|---|
| `source` | the repository, the revision and the folder that the two files come from |
| `file` | a file name, its size in bytes, its SHA-256 |
| `text` | the 12 tokens, and the position of each: 0 to 11 |
| `scores` | a token, its position, the size of the row of its scores, its five highest scores, each written `token:score` from the highest down, the step between two recorded scores, then one score in 1,024: 149 values |

The size of a row is the square root of the sum of the squares of its 151,669 scores,
as a 32-bit word. The 149 values are the scores of the tokens 0, 1,024, 2,048 and so
on, each as a 32-bit word, as is each of the five highest.
