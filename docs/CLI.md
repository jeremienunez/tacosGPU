# Generate text locally with `tacosgpu`

The [CPU command](../crates/tacosgpu-cli/src/main.rs) reads one prompt from
stdin, writes a continuation as it becomes available, and exits. It uses
the [pinned Bonsai 1.7B Q1_0 file](MODEL.md). Inference needs no network,
GPU, external runtime or additional tokenizer file.

## Run a first prompt

From the repository root with Rust 1.81 or later, build the release binary.
The separate fetch step downloads the reference files to a directory
outside the checkout. Skip it if you already have the pinned GGUF.
The [quick start](../README.md#quick-start-rust-181) uses `printf` for
the same prompt. See [Generate from Rust](../README.md#generate-from-rust)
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

## Ask a question

Use `--chat` for one user message. To supply an optional system message,
pass its UTF-8 file separately. For example, put the system message in
`system.txt` and the user question in `question.txt`.

```sh
target/release/tacosgpu --model "$TACOSGPU_BONSAI_GGUF" \
  --context 512 --max-new-tokens 128 --chat --system-file system.txt \
  --trace-ids < question.txt
```

The [pinned chat test](../crates/tacosgpu-cli/tests/pinned.rs) uses the
two messages from [chat-with-system](../fixtures/bonsai-1.7b/conversations.json)
and a context of 34. Stdout contains `Blue`. Stderr contains two lines, `token 10331` and
`stop Eos`. The 33 input tokens include the chat template. After the
answer the cache is full, but EOS still wins. The program never prints
the end token as part of the answer or the trace.

## Command contract

```text
tacosgpu --model PATH --context N --max-new-tokens K [--chat [--system-file PATH]] [--trace-ids] [--threads T] [--memory-budget-bytes B]
tacosgpu --model PATH --context N --memory-plan [--threads T] [--memory-budget-bytes B]
```

- For generation supply the model, context and token limit once. Run `tacosgpu --help` for usage.
  For a filename beginning with a dash, use a path such as `./-model.gguf`.
  Generation checks the file size and SHA-256 before parsing the full file.
- `--memory-plan` prints a JSON buffer estimate without reading tensor
  payloads or stdin. Omit the token limit, chat and trace flags in this mode.
- `--memory-budget-bytes B` takes a decimal byte count. Both modes refuse a
  shortfall before loading the weights. Omit it for no application budget.
  See [buffer accounting](MEMORY.md#native-buffer-budget).
- N is the total capacity for input and output, from 1 to 2048 tokens.
  K is a nonnegative decimal output quota that fits the platform's
  `usize`. K may exceed N. A zero quota still validates and prefills the prompt.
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
| 1 | Diagnostic | Model, text, memory, generation or I/O error |
| 2 | Diagnostic and usage | Invalid command |

Invalid input leaves stdout empty. If a write or flush fails, generation
ends immediately. A prefix already written may remain visible.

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
