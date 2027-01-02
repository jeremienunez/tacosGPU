# Generate text locally with `tacosgpu`

The [CPU command](../crates/tacosgpu-cli/src/main.rs) reads one prompt from
stdin, writes a continuation as it becomes available, and exits. It takes
the [pinned Bonsai 1.7B Q1_0 file](MODEL.md) or one of the four pinned
[hybrid files](#hybrid-files). Inference needs no network, GPU, external
runtime or additional tokenizer file.

## Run a first prompt

From the repository root with Rust 1.81 or later, build the release binary.
The separate fetch step downloads the reference files to a directory
outside the checkout. Skip it if you already have the pinned GGUF.
The [quick start](../README.md#quick-start-rust-181) uses `printf` for
the same prompt. See [Generate from Rust](RUST.md)
to call the library from a separate Cargo project.
This example uses Python 3 to extract the first reference case without
changing its whitespace.

```sh
cargo build --release --locked --offline -p tacosgpu-cli
bash scripts/fetch_pinned_model.sh "$HOME/tacosgpu-models"
export TACOSGPU_BONSAI_GGUF="$HOME/tacosgpu-models/Bonsai-1.7B-Q1_0.gguf"
python3 -c '
import json, sys
prompts = json.load(sys.stdin)["prompts"]
sys.stdout.write(next(p["text"] for p in prompts if p["name"] == "even-numbers"))
' < fixtures/bonsai-1.7b/prompts.json | target/release/tacosgpu \
    --model "$TACOSGPU_BONSAI_GGUF" --context 34 --max-new-tokens 8
```

The continuation is ` 12, 14,` with a leading space. The program writes
`stop Limit` to stderr. Redirect stdout to a file to keep these streams
separate. No newline is added to the continuation. Input whitespace matters,
so adding a newline to the prompt can change the answer.

Both numbers may be left out. The model file then gives the context, and the
generation goes to the end of the text or of that context.

## Ask a question

Use `--chat` for one user message. To supply an optional system message,
pass its UTF-8 file separately. For example, put the system message in
`system.txt` and the user question in `question.txt`.

```sh
target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" \
  --chat --system-file system.txt --trace-ids < question.txt
```

The [pinned chat test](../crates/tacosgpu-cli/tests/pinned.rs) uses the
two messages from [chat-with-system](../fixtures/bonsai-1.7b/conversations.json)
and a context of 34. Stdout contains `Blue`. Stderr contains two lines, `token 10331` and
`stop Eos`. The 33 input tokens include the chat template. After the
answer the cache is full, but EOS still wins. The program never prints
the end token as part of the answer or the trace. Another
[test](../crates/tacosgpu-cli/tests/file_bound.rs) gives neither the context nor the
quota, as above, and gets the same answer.

## Hold a conversation of several turns

With `--chat --turns`, stdin is a whole conversation, one message a line: a word, a tab, then
the text. The word is `system`, `user` or `assistant`. What the model thought before an
answer is a `thinking` line, right before its `assistant` line.

```sh
printf '%s\t%s\n' \
  user 'Name one colour of the sky.' \
  thinking 'They want one word.\n' \
  assistant 'Blue.' \
  user 'Another?' |
  target/release/tacosgpu --chat --turns --think --context 1024 \
    --model "$HOME/tacosgpu-models/Ternary-Bonsai-2-2B-PTQ1_0.gguf"
```

In a text, `\n`, `\t`, `\r` and `\\` stand for a line end, a tab, a carriage return and a
backslash. Everything else is the text as it is, and a marker typed there stays text. The
last line may have its end or not: the conversation is the same. A line that cannot be read
is refused with its number, and its word when it is one of the four. The rest is never
quoted:

```text
line 2 of the conversation: it starts by no system, user, assistant or thinking
```

The command keeps nothing between two runs: give the earlier turns again each time, with
their thinking. The [chat template](TEXT.md) of the file keeps that thinking or leaves it out.
`--system-file` goes with one message alone: here the system message is a line.

## Let the model think first

The [hybrid files](#hybrid-files) can think before they answer. `--think` asks for it and
`--set think=off` refuses it. Without either the template of the file decides, and these
models do think.

The answer goes to stdout and the thinking to stderr, each as it comes. With `--trace-ids` the
lines `token <id>` are on stderr too, each on a line of its own, so a thinking is cut by them.
If the quota stops the model while it thinks, stdout stays empty.

The 1.7B has no thinking. It refuses `--think` before its weights are read, with exit code 2:

```text
--think: the chat template of this model has no thinking
```

The command and the web module write one conversation with the same tokens: a
[test](../crates/tacosgpu-cli/tests/same_conversation.rs) holds them together on a small model,
thinking included, with the prompt that llama.cpp writes.

## Command contract

```text
tacosgpu --model PATH [--context N] [--max-new-tokens K] [--chat [--system-file PATH | --turns] [--think]] [--prompt-ids] [--ignore-end-of-text] [--activation RULE [--activation-group G]] [--kv-format F] [--trace-ids] [--trace-settings] [--backend cpu|gpu] [--threads T] [--memory-budget-bytes B]
tacosgpu --model PATH [--context N] --memory-plan [--kv-format F] [--backend cpu|gpu] [--threads T] [--memory-budget-bytes B] [--trace-settings]
```

- Only the model is required. A setting is given once at most. Run `tacosgpu --help`
  for usage. For a filename beginning with a dash, use a path such as `./-model.gguf`.
  Generation checks the file size and SHA-256 before parsing the full file.
- `--memory-plan` prints a JSON buffer estimate without reading tensor
  payloads or stdin. Omit the token limit, chat and trace flags in this mode.
- `--memory-budget-bytes B` takes a decimal byte count. Both modes refuse a
  shortfall before loading the weights. Omit it for no application budget.
  See [buffer accounting](MEMORY.md#native-buffer-budget).
- N is the total capacity for input and output: 1 to the context length that
  the file declares (`<architecture>.context_length` in its directory), for
  the 1.7B file as for a [hybrid file](#hybrid-files). Without `--context`, N is
  that whole length. The directory is read before any weight: a longer context is
  refused with that length, and the memory of an accepted one is counted by the plan.
- The room of the whole context is asked for at once, and its memory is
  [taken as the text fills it](MEMORY.md#the-memory-of-a-context): a long context
  costs what is written in it. A context that the budget does not hold is refused
  with the bytes that it needs. One that the machine does not hold is refused by the
  name of the setting: `cannot allocate the memory of this context: give a smaller
  --context`. No smaller context is taken instead. A system may also grant more room
  than it has memory: a text that fills it is then stopped by the system on the way,
  with no message of the command. On a small machine, give `--context` or a budget.
- `--kv-format F` chooses how the keys and values of the text are kept:
  [`f32`, `f16`, `h4` or `h2`](KV_CACHE.md). `f32` is the default and changes no output. `f16`
  halves the cache and rounds what it holds. `h4` keeps it in pages of 4 bits, and `h2` of
  2 bits: [what is known of their quality](KV_CACHE.md#what-is-known-of-them) is little. On the
  graphics card a ternary file takes `f32`, `h4` or `h2`, and the 1.7B `f32` alone.
- K is a nonnegative decimal output quota that fits the platform's `usize`. Without
  `--max-new-tokens`, the generation goes to the end of the text or of the context.
  K may exceed N. A zero quota still validates and prefills the prompt.
- On eligible ARM64 hosts, [automatic dispatch](NATIVE.md) uses up to
  four CPU threads. Use `--threads 1` for the scalar reference or
  `--threads 2` through `--threads 4` for the four-row kernel. The
  caller counts as one thread. The same model file and text format apply.
- Supply nonempty UTF-8 text. In a terminal, end stdin with EOF. Only the
  [chat template](TEXT.md) inserts special markers. Text that looks like a
  marker inside a message stays ordinary text.
- The [greedy loop](GENERATION.md) flushes complete UTF-8 fragments before
  asking for the next token. A character can span multiple tokens. On a
  normal stop, a final incomplete character produces one U+FFFD.
- `--trace-ids` writes one `token <id>` line per generated token to stderr.
  These IDs can reveal the answer. Input IDs and prompts are never logged.

| Exit | Stderr | Meaning |
|---|---|---|
| 0 | `stop Limit` | Output quota reached |
| 0 | `stop Eos` | The model chose the end token |
| 0 | `stop ContextFull` | The next ordinary token would exceed capacity |
| 0 | A reason, then `stop Memory` | [On a graphics card](NATIVE_CARD.md#what-is-refused) alone: it has no room for more of the text |
| 1 | Diagnostic | Model, text, memory, generation or I/O error |
| 2 | Diagnostic and usage | Invalid command |

Invalid input leaves stdout empty. If a write or flush fails, generation
ends immediately. A prefix already written may remain visible.

## Settings

Every option is a row of [one table](../crates/tacosgpu-core/src/settings/table.rs) of
the core: its name, its kind, what stands when it is not given, its bounds and the
values that tests and benches walk. The command line reads its options through that
table (`Request::give`, then `Request::resolve`), and a Rust caller does the same with
`Request::set`. A bound is a number, or it comes from the model and the machine when
the request is resolved (`Limits`).

The value of a setting comes from the first of these that gives one:

1. the command, by the option or by `--set`;
2. the [default configuration](../crates/tacosgpu-cli/default.settings) of the command
   line, one line for each setting that no model file says: what computes the tokens, the
   activation rule of a hybrid file with its group, and the format of the keys and values;
3. the model file, for the context that it declares. The generation then goes to its
   end, or to the end of the text.

The engine holds no default. A Rust caller reads no configuration: on a hybrid file
(`Limits::hybrid`), `Request::resolve` refuses a request that does not give the
activation rule and its group. On any file it refuses one that does not give `kv-format`.
Until the file is read (`Limits::unknown`), the context is absent, and no number stands
for it. A [check](../scripts/planted_defaults.py) refuses
a value written beside the name of a setting anywhere else in the code. It lists those that
the web module and the pages still hold, each with what will remove it. It does not see a
default under a name that the table does not hold, nor one written where no name stands: a
reader still looks for these.

`--set NAME=VALUE` gives any setting of the table by its name, without the dashes:
`--set context=4096`, `--set model=PATH`, `--set activation=int8`. A switch takes `on`
or `off`. The effect and the trace are those of the option; a setting is given once, by
its option or by `--set`. A refusal never quotes what was written: a name that the
table does not hold is refused under `--set` itself. A path that is not UTF-8 is given
by its option.

| Setting | Kind | Not given | Bounds | Offered |
|---|---|---|---|---|
| `model` | path | required | | |
| `context` | count | the length that the file declares | 1 to the context length that the file declares | 512, 1024, 2048, 4096, 8192 |
| `max-new-tokens` | count | to the end of the text or of the context; nothing with `memory-plan` | 0 to what `usize` counts | 16, 64, 256 |
| `backend` | `cpu` or `gpu` | the default configuration | | |
| `threads` | count | counted on the machine: [four at most](NATIVE.md) for the 1.7B file, all of them for a hybrid file | 1 to 4 for the 1.7B file, 1 to the threads of the machine for a hybrid file | 1, 2, 4 |
| `memory-budget-bytes` | count | no budget | 0 to what `usize` counts | |
| `chat` | switch | off | | |
| `system-file` | path | none | | |
| `turns` | switch | off | | |
| `think` | switch | the chat template of the file decides | | |
| `trace-ids` | switch | off | | |
| `memory-plan` | switch | off | | |
| `trace-settings` | switch | off | | |
| `ignore-end-of-text` | switch | off | | |
| `prompt-ids` | switch | off | | |
| `activation` | `float` or `int8` | the default configuration, for a hybrid file | | |
| `activation-group` | count | the default configuration, for a hybrid file | 1 to the width of the model | 32 |
| `kv-format` | `f32`, `f16`, `h4` or `h2` | the default configuration | | |

A setting given twice, without its value, with a value of another kind or out of its
bounds is refused by its name, with exit code 2 and the usage. So are two settings
that cannot go together (`memory-plan` with `chat`, `trace-ids`, `max-new-tokens`,
`ignore-end-of-text` or `prompt-ids`; `prompt-ids` with `chat`; `turns` with
`system-file`) and `system-file`, `turns` or `think` without `chat`. No value is
corrected in silence. The 1.7B file bounds the context alone: every other setting, then
a budget smaller than the file and its probe byte, is judged before the file is opened.
A context of zero, or longer than the file declares, is refused with that length, which
takes one read of the directory. A hybrid file gives its own bounds: its directory is
read first, its weights are not.

`backend` says what computes the tokens: `cpu`, the processor, or `gpu`, a graphics card. The
program built here has no graphics card: it refuses `gpu` by the name of the setting, with exit
code 2, before any file is opened, and the processor never stands in for the card. The program
that has one is [a build of its own](NATIVE_CARD.md), with the same options. The web module has
its [own words](WEBGPU_GENERATION.md) for its paths.

`--trace-settings` writes one line per setting on stderr, before any token:
`setting <name> <origin> <value>`.

| Origin | Who gives the value |
|---|---|
| `given` | the command, by the option or by `--set` |
| `config` | the default configuration of the command line |
| `file` | the model file: the context that it declares |
| `context` | the context of this request: the generation may go to its end |
| `default` | `threads` only: the count comes from the machine |
| `absent` | nobody: the setting has no value, and a switch is off |

A switch is `on` or `off`, an absent value is `-`, and `threads` shows the count that
the request is settled on. On a hybrid file, when the machine starts fewer threads than
that, a generation adds one line before any token, `setting threads started <count>`:
the threads that compute, the caller included. Without that line every thread started.

Eight diagnostics of the 1.7B file changed with the table, and only their first line:
the name of the setting now comes first. `unknown, misplaced or repeated argument` is
now `--<name>: repeated argument` or `unknown or misplaced argument`;
`expected an unsigned decimal integer` and `expected a file path` are prefixed with
`--<name>: `; `--memory-plan cannot be combined with generation options` names the
other setting; and `unexpected model size` now points to the admitted files. Three
commands are no longer refused for their settings, because the file answers: no context,
no quota, and a context above 2,048. Exit codes, outputs and every other diagnostic are
those of before:
[39 recorded commands](../fixtures/hybrid/README.md#the-records-of-the-command-line)
hold them, byte for byte.

## Hybrid files

The command takes the four pinned files of the [hybrid graph](HYBRID.md) with the same
options. The [list](../crates/tacosgpu-cli/src/admitted.rs) holds each file once: its
name, its length, the length of its directory and its SHA-256. The directory is every
byte before the first tensor.

| File | Bytes | Bytes of the directory |
|---|---:|---:|
| `Ternary-Bonsai-2-2B-PTQ1_0.gguf` | 429,183,456 | 10,999,008 |
| `Ternary-Bonsai-2-4B-PTQ1_0.gguf` | 949,549,920 | 11,037,536 |
| `Ternary-Bonsai-2-9B-PTQ1_0.gguf` | 1,997,486,976 | 11,039,616 |
| `Ternary-Bonsai-2.5-27B-PTQ1_0.gguf` | 5,993,834,848 | 11,120,992 |

1. A path whose file has the length of one of them takes the hybrid path. Any other
   path, a missing file included, takes the path of the 1.7B file.
2. A budget smaller than the file and its read sentinel (its length plus one byte) is
   refused with that bound, `InsufficientMemory`, before the file is opened: the 1.7B
   file is held the same way. A setting that the machine alone bounds, `--threads`
   among them, is judged before that budget; a context or a group that only the model
   bounds is judged after it, once the directory is read.
3. The directory is read alone: one read of the length in the list, to the last byte of
   the directory and no byte of a tensor. A directory that ends anywhere else is
   refused, and nothing more is read. The index has the length that the reader asks
   for: no file is refused for an index cut too short. The settings are resolved
   against the directory.
4. The [plan](MEMORY.md#a-hybrid-file) is counted from the directory and admitted
   against the budget. `--memory-plan` prints it and stops there.
5. The whole file is read and held to its SHA-256. The tokenizer cuts the prompt, the
   prompt goes through the model, and the tokens are chosen one at a time until the
   quota, an end-of-text token of the file, or a full context. A prompt and a quota
   that exceed the context together are accepted: generation ends on `stop ContextFull`.

- `--prompt-ids` reads stdin as token IDs in decimal, separated by white space or
  commas, in place of a text. An empty list, an ID outside the vocabulary and a number
  badly written are refused before any computation. It works with the 1.7B file too.
- `--ignore-end-of-text` goes on after an end-of-text token, which is written and
  counted as any other. The quota or the context then ends the generation.
- `--activation` selects what a rotated table receives, `float` or `int8`, and
  `--activation-group` the group of `int8`: the [activation rules](HYBRID.md#activation-rules).
  A group is refused without `--activation int8`. It must divide the four widths that a
  table of the model reads: one that does not is refused with exit code 1 once the
  directory is read, for a plan as for a generation. No plan is printed, and neither the
  weights nor stdin are read.
- `--threads T` cuts each product of a ternary table into stripes of rows, one per
  thread, the caller included. Every count gives the same bits as one thread. Without
  it the command takes every thread that the system offers to the program. The tokens do
  not change with that count; the speed and the rows of the helpers do, and `--threads`
  sets it. No measurement says yet which count is the fastest for a hybrid file. A thread
  that the machine does not start is not waited for: each helper that started keeps the
  rows planned for T threads, the caller computes the rows that are left, and the tokens
  are the same.

Limits:

- **The plan does not count all that `--turns` reads.** The conversation is read whole, and
  the plan counts two copies of the longest text that the context can hold. A past thinking,
  which the template can leave out, and the backslashes of the lines may pass that: these
  bytes are in no plan.
- **A thinking can look like the trace.** Both go to stderr: a model that writes a line
  `token 12` while it thinks gives a line that nothing tells from a traced one.
- **The plan is counted before the SHA-256.** `--memory-plan` reads the directory of a
  file of an admitted length, not the whole file. A changed directory of the same
  length gets its own plan or a refusal. Only a generation proves the file.
- **`--ignore-end-of-text`, `--activation` and `--activation-group` need a hybrid
  file.** With the 1.7B file they are refused by their name.
- **Nothing here is a speed.** The processor computes one token at a time; the GPU is
  the normal path of the engine and does not compute this graph yet.

## Check a budget

```sh
target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" --context 512 \
  --threads 4 --memory-plan
printf '%s' Hello | target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" \
  --context 512 --threads 4 --max-new-tokens 1 --memory-budget-bytes 375565856
```

The second command prints `:`. Reduce the budget by one byte to see
`InsufficientMemory` on stderr with exit code 1. Automatic selection uses
the CPU count at planning time for the rest of that invocation. A fallback
at worker startup can reduce the actual number.

## Memory and reproducibility

One process holds one copy of the 248,302,272-byte file and borrows its
weights. The tokenizer determines the longest decoded token in bytes.
The combined message byte limit is this length times N. The reader probes
one extra byte, and the encoder counts all tokens before allocating the
cache. Excess input is rejected without truncation. Output buffers are
reused regardless of K.

At N = 512 the cache, state, working and score rows total
[118,148,564 bytes](GENERATION.md). This excludes the file, tokenizer,
input, output buffers, [helper rows](NATIVE.md#a-request), stacks and
allocator overhead. See [F32 checks](LOGITS.md). A01 remains open on
physical 4 GB ARM64 hardware.

Run [L01 and L02](../crates/tacosgpu-cli/tests/command.rs) offline. With
`TACOSGPU_BONSAI_GGUF` set, run the [pinned tests](../crates/tacosgpu-cli/tests/pinned.rs)
in sequence to avoid loading multiple copies at once.

```sh
cargo test --locked --offline -p tacosgpu-cli --test command
cargo test --release --locked --offline -p tacosgpu-cli --test pinned -- --ignored --test-threads=1
```

L03 and L04 compare input IDs, emitted IDs, exact output bytes and stops
to [S12](../crates/tacosgpu-core/tests/model_text.rs) and the [reference
records](../fixtures/bonsai-1.7b/reference_outputs.tsv). L05 exercises
context exhaustion and zero quota. The same suite checks empty, invalid
and overlong stdin. An explicitly requested run fails without the model.
