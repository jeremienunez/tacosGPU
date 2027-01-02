# Memory accounting of a model

Before it loads a model, the engine must know how many bytes the model will
need, and refuse one that does not fit. This page says what the crate counts
today, gives the figures of the [pinned model](MODEL.md), and says what these
figures leave out.

The original M01–M08 figures come from the directory. The [native buffer
budget](#native-buffer-budget) adds the CLI storage for TG-009. See the
[session tests](../crates/tacosgpu-cli/tests/allocation.rs) for actual allocation counts.

## The nine items of a plan

The [PO](PO.md) lists nine items. The ledger `MemoryPlan` adds them and
compares the total with a budget (scenarios M01 to M03).

| Item | Where its figure comes from |
|---|---|
| weights | the model file |
| scales | the model file |
| tokenizer | the model file |
| logits | the model file |
| KV cache | the model file and the chosen context |
| recurrent state | zero for this architecture |
| scratch | the engine: the caller states it |
| staging | the engine: the caller states it |
| margin | the caller states it |

`ModelBytes::count` gives the first five from the directory of a GGUF file
and a context length. On the pinned file the directory and its padding end
at byte offset 5,945,120, where the first tensor begins.

The last three are not in the file. `WorkingBytes` holds them and has no
default value: a plan cannot be built with them left unsaid, even when they
are zero.

## How each item is counted

- **Weights**: the bytes of every tensor, less the scales below. A Q1_0
  tensor stores its weights in blocks of 128, one bit per weight: 16 bytes.
- **Scales**: each Q1_0 block also stores one scale on 2 bytes.
- **Tokenizer**: the bytes of the values stored under the keys `tokenizer.*`:
  the tokens, the merges, the token types, the chat template. A tokenizer at
  work needs at least this, plus what it builds to search. It is a floor.
- **Logits**: one row, four bytes per token of the vocabulary.
- **KV cache**: blocks × context × KV heads × (key length + value length) ×
  bytes per value. With keys and values of the same length, this is the
  formula of the PO: 2 × layers × KV heads × head dimension × context ×
  bytes per value. A value takes four bytes (`KvStorage::F32`, the
  reference) or two (`KvStorage::F16`, the default of llama.cpp). A cache in
  pages of 4 or of 2 bits has [a count of its own](KV_CACHE.md#the-bytes).

## Figures of the pinned model

What the directory of Bonsai 1.7B Q1_0 declares:

| Blocks | Width | KV heads | Key length | Value length | Vocabulary | Trained context |
|---|---|---|---|---|---|---|
| 28 | 2,048 | 8 | 128 | 128 | 151,669 | 32,768 |

The four items that do not depend on the context:

| Item | Bytes |
|---|---|
| weights | 215,483,648 |
| scales | 26,873,504 |
| tokenizer | 5,925,480 |
| logits | 606,676 |
| together | 248,889,308 |

Weights and scales add up to 242,357,152, the tensor bytes of the file.

The KV cache, by context:

| Context | 32-bit values | 16-bit values |
|---|---|---|
| 512 | 117,440,512 | 58,720,256 |
| 2,048 | 469,762,048 | 234,881,024 |
| 32,768 | 7,516,192,768 | 3,758,096,384 |

The five items together, the share of the file in a plan:

| Context | 32-bit values | 16-bit values |
|---|---|---|
| 512 | 366,329,820 | 307,609,564 |
| 2,048 | 718,651,356 | 483,770,332 |
| 32,768 | 7,765,082,076 | 4,006,985,692 |

A real plan is larger: scratch, staging and margin are missing from these
totals.

## What the figures show

- At context 512 the cache in 32-bit values weighs 117 MB, about half of the
  tensors of the model. At context 2,048 it weighs 470 MB, almost twice the
  model.
- At the trained context the cache alone needs 7.5 GB. On a 32-bit target
  such as WASM32, that count does not even fit the integer of the machine:
  the crate answers `SizeOverflow`, never a wrapped figure.
## NFR-03 and the KV cache

On 29 December 2026 the owner chose to report KV separately from
the [25% working overhead target](PO.md#3-exigences-non-fonctionnelles-et-mesure).
**Include KV in every admission decision and in total memory.** Its
size depends on context capacity and storage precision. Separating it
for this ratio does not free any RAM or change allocation limits.

At 512 slots the pinned model has 242,357,152 tensor bytes including
scales. The working allowance is 60,589,288 bytes (57.78 MiB). F32 KV
adds 117,440,512 bytes (112 MiB) to the plan. The F16 sizing example
adds 58,720,256 bytes (56 MiB). Neither consumes the 57.78 MiB allowance.

For example, the [native four-thread plan](#native-buffer-budget)
requests 375,565,856 bytes. Subtract the tensor bytes once and the
F32 KV bytes once. The remaining 15,768,192 bytes are 6.51% of the
tensor bytes in this plan. Keep tokenizer, logits, scratch and staging
in the ledger. Do not subtract KV from a measured peak to claim
compliance. Allocator costs, untracked copies and runtime costs require
separate evidence. The PO excludes irreducible browser runtime from
the ratio. Report physical peaks and the full plan alongside it.

## Refusals

A model that the crate cannot count gives a typed reason and no figure.

| Reason | When |
|---|---|
| `UnsupportedArchitecture` | `general.architecture` is absent or is not `qwen3` |
| `MissingKey(key)` | a needed key is absent |
| `InvalidKey(key)` | its value has another type than expected, is zero, or is an empty list |
| `TensorMismatch { block, tensor }` | a required tensor is absent, its dimensions contradict the keys, or a K/V projection is outside the declared blocks, even after a gap |
| `VocabularyMismatch { tokens, rows }` | a hybrid file only: a table of tokens as wide as the model whose rows are not as many as the tokens of the vocabulary; see [HYBRID.md](HYBRID.md) |
| `ContextOutOfRange { requested, trained }` | the context is zero or longer than the trained context |
| `SizeOverflow` | a byte count or block index exceeds `usize` |

Only a dense Qwen3 directory is accepted, the architecture of the pinned
model. The keys must be present: the defaults that llama.cpp applies to an
absent key are not reproduced.

## Use

```rust
use tacosgpu_core::{Gguf, GgufLimits, KvStorage, ModelBytes, WorkingBytes};

/// `prefix` holds the start of the file, at least its whole directory.
fn fits(prefix: &[u8], index: &mut [usize], budget: usize) -> bool {
    let Ok(gguf) = Gguf::parse_directory(prefix, &GgufLimits::default(), index) else {
        return false;
    };
    let Ok(file) = ModelBytes::count(&gguf, 512, KvStorage::F32) else {
        return false;
    };
    // What the engine adds is stated by the caller, never guessed.
    let working = WorkingBytes { scratch: 8 << 20, staging: 0, margin: 16 << 20 };
    file.plan(working).admit(budget).is_ok()
}
```

The three working figures of this example are placeholders, not a
recommendation. `admit` is a dry run: passing it does not guarantee that the
system will grant the memory.

## How the figures are checked

1. [model_memory.py](../scripts/model_memory.py) computes the same items in
   Python from the [reference manifest](../fixtures/bonsai-1.7b/README.md),
   which the reader of llama.cpp wrote. It uses no code of this repository
   and writes [memory_plan.tsv](../fixtures/bonsai-1.7b/memory_plan.tsv). The
   usual CI checks that the recorded file is still what the script computes.
   Use exactly one of `--check` and `--write` per invocation. The script rejects
   negative string and array lengths before adding up the tokenizer bytes.
2. Scenario M08, [tests/model_memory.rs](../crates/tacosgpu-core/tests/model_memory.rs),
   counts the same items in Rust from the real file and must find the same
   lines. It reads exactly `data_offset` bytes from the pinned file and checks
   the file position and buffer length against the Rust reader's offset.
   It runs in the "Real model import" workflow on x86-64 and ARM64. It
   needs the model file, so a default `cargo test` reports it as ignored.
3. Scenarios M04 to M07, [tests/memory_model.rs](../crates/tacosgpu-core/tests/memory_model.rs),
   use a small synthetic directory: exact figures, every refusal, context
   bounds, overflow and admission. They run everywhere, WASM32 included.

One more comparison was made by hand on 2026-12-24 and is not automated. The
reference runtime, llama.cpp at the pinned revision, prints its own sizes
when it loads the pinned file. It counts in MiB, 1,048,576 bytes:

| Line of its log | In bytes | Figure of this page |
|---|---|---|
| `model buffer size = 231.13 MiB` | 242,357,152 | weights and scales |
| `llama_kv_cache: size = 56.00 MiB (256 cells, 28 layers …), K (f32): 28.00 MiB, V (f32): 28.00 MiB` | 58,720,256 | the formula at 256 cells, 32-bit values |
| `output buffer size = 0.58 MiB` | 606,676 | one row of logits |

The same log gives `compute buffer size = 3.17 MiB` for a batch of 5 tokens.
That is the scratch of llama.cpp, not of this engine: an order of magnitude,
nothing more.

## What the directory alone leaves out

- Scratch, staging and margin. They come with the operators and the
  generation (TG-004 to TG-006) and their measure with TG-007. A first part of
  the scratch is known since the third slice of TG-005: the working row of a
  [block](BLOCK.md), 22,784 values and one per visible token for the pinned
  model, at most 222,208 bytes at its trained context, and the working row of
  the scores, 4,096 values, 16,384 bytes. One row of each serves the whole
  model. `ModelConfiguration::block_working_len` gives the first; the caller
  still states its scratch to the portable planner. Since the
  fifth slice the rows of a text are counted: the [page of the cache](SESSION.md#what-a-text-of-the-pinned-model-needs-at-context-512)
  lists them for the pinned model at context 512.
- The row of the [cache in 32 bits](SESSION.md), which has a bound of its own:
  `ModelConfiguration::cache_len` is the 32-bit figure of this page, in values, for as
  long as one row can hold its bytes: the plan counts bytes up to what a count holds,
  and a row is [at most half as long](SESSION.md#the-row-of-a-cache).
- The memory of a [tokenizer](TOKENIZER.md) at work. Its two rows are counted from the
  file, 4,520,472 bytes kept and 2,097,152 more while it is read for the pinned model,
  and its working row is seven numbers per byte of the longest piece of a text. The
  native plan below includes these rows.
- The rest of the file. A program that keeps the whole file in memory holds
  248,302,272 bytes: 19,640 more than weights, scales and tokenizer together.
  They are the other keys, the list of tensors and the padding.
- The program itself, the system, and in a browser its own runtime.
- Other architectures, 8-bit caches, several sessions.
- The rounding of llama.cpp, which gives a small context at least 256 cells.
  The crate counts exactly the requested context.
- Device-specific allocator behaviour and system memory pressure.

## Native buffer budget

The [CLI](CLI.md#check-a-budget) reads exactly the pinned 5,945,120-byte
directory and verifies its SHA-256 before using its dimensions. One read
serves the bound of the context and the plan. The
[planner](../crates/tacosgpu-cli/src/budget.rs) drops that prefix and the
temporary tokenizer before the full-file loader runs. A budget below the
file plus its probe byte fails without opening the file, with 248,302,273
as a lower bound: the length that admits the file, plus one. Otherwise `InsufficientMemory` reports the computed total
and the supplied budget. The generation path still verifies all file bytes.

| Context | KV F32 | Session arena | Scalar budget | Four-thread budget |
|---:|---:|---:|---:|---:|
| 512 | 117,440,512 | 118,148,564 | 375,037,112 | 375,565,856 |
| 2,048 | 469,762,048 | 470,476,244 | 733,269,176 | 733,797,920 |

All values are bytes. Sum only the nine fields in `ledger` to reproduce
`required_bytes`. The top-level arena, text and helper totals are views of
those same entries. The CLI reserves for one request using these rules.

- The file includes the scales, weights and stored tokenizer. Staging
  includes the other 19,640 bytes, the probe byte and the temporary
  tokenizer building row. Scratch includes the tokenizer index.
- A single F32 [arena](../crates/tacosgpu-core/src/memory/arena.rs) holds
  the cache, state, block work and logits. The state and work count toward
  scratch. The ledger lists the cache and logits separately. In
  [16, 4 or 2 bits](KV_CACHE.md) the cache leaves the arena for a row of its own, and a
  token is computed in another, which counts toward scratch.
- Text includes both maximum input buffers and probe bytes, the merging
  row, prompt IDs and UTF-8 output buffers. This deliberately overestimates
  peak usage since several allocations have disjoint lifetimes.
- [Projection helpers](NATIVE.md#a-request) add two rows each. Three
  helpers cost 528,744 bytes in total. The calling thread uses the arena.

The budget bounds these buffer requests only. Leave separate room for
allocator overhead, code, stacks, channels, I/O runtime and the system.
The default margin field is zero. This check neither reserves RAM nor
predicts RSS. No application memory ceiling applies without a budget.

### The memory of a context

The command asks for the room of the whole context at once. It does not write that
room: a system such as Linux gives the pages of a row of zeros when something is written
in them. A generation then takes the memory of the tokens that it holds, and a long
context costs nothing until the text is that long. The plan and the budget still count
the whole context, as if the text filled it.

Each row is asked for twice: first by a request that answers with an error when there is
no room, then, once that room is given back, by one that gives zeros without writing
them. One lock holds the two requests, so that no other row of the process takes the
room between them. No row needs unsafe code.

| When | What the command says |
|---|---|
| The budget does not hold the plan | `InsufficientMemory`, with the bytes required and the budget |
| The system refuses the room of a row that follows the context | `cannot allocate the memory of this context: give a smaller --context` |
| The machine cannot count these bytes, on 32 bits | the same words |
| The system granted more room than it has memory, and the text fills it | nothing: the system may stop the program on the way |

The first three end with exit code 1, and no smaller context is taken instead. The last
one is a limit of this method: most systems grant more than they have. On a small
machine, give `--context`, or a budget, which counts the whole context before any weight
is read.

Scenario M16 holds the rule on Linux. A small model declares 1,048,576 tokens, the
command gives no context and generates three tokens, and
[the test](../crates/tacosgpu-cli/tests/whole_context.rs) reads what the system counts
for the process: the room of the whole cache, 536,870,912 bytes, and less than one eighth
of it taken as memory.

### Cancellation and restart

`Prepared::run_cancellable` accepts a cancellation predicate and a token
sink. The predicate can read an application-owned atomic flag. It runs
before each prompt or output token. A previously reached stop takes
precedence. Cancellation returns `Completion::Cancelled` with final worker
counts. Already emitted tokens stay visible. A new call reuses the arena
with a logically empty KV cache. Discard `Prepared` to release its arena.
The allocator test counts setup and teardown for ten scalar requests per
context with one already loaded model. Worker teardown is tested separately.

## A hybrid file

`HybridBytes::count(gguf, context)` counts what a [hybrid file](HYBRID.md) and one
session fix, from the directory alone. No tensor payload is read.

| Item | What it counts |
|---|---|
| `weights` | every tensor payload, less the scales |
| `scales` | the scales of the PTQ1_0 blocks: 2 bytes of the 28 of a block |
| `tokenizer` | the values stored under the keys `tokenizer.*` |
| `logits` | one row of scores, four bytes per token |
| `attention_cache` | keys and values of the attention blocks only; it follows the context |
| `convolution`, `recurrent` | the memories of the recurrent blocks; they do not depend on the context |
| `working` | the working row and the sums of a product through sums |

`HybridBytes::plan` gives the [nine items](#the-nine-items-of-a-plan) of any plan:
`kv_cache` is the attention cache and `recurrent_state` the two memories.
`MemoryPlan::admit` then accepts the exact total and refuses one byte less
(`InsufficientMemory`), before any weight is read.

Bytes of the four pinned files, from [memory.tsv](../fixtures/hybrid/memory.tsv):

| File | Weights and scales | Scores | Recurrent memories | Attention cache at 512 | at 8192 |
|---|---:|---:|---:|---:|---:|
| 2B | 418,184,448 | 993,280 | 20,201,472 | 12,582,912 | 201,326,592 |
| 4B | 938,512,384 | 993,280 | 52,690,944 | 33,554,432 | 536,870,912 |
| 9B | 1,986,447,360 | 993,280 | 52,690,944 | 33,554,432 | 536,870,912 |
| 27B | 5,982,713,856 | 993,280 | 156,893,184 | 67,108,864 | 1,073,741,824 |

A hybrid model keeps a cache for one block in four, so its cache grows four times
slower with the context than that of a model of attention alone.
[hybrid_memory.py](../scripts/hybrid_memory.py) computes the record from the
[records of configuration](../fixtures/hybrid/README.md#a-record-of-configuration),
without the engine; `bdd_m13_hybrid_ledger` holds the crate to it for every offered
context. A 32-bit machine, the browser among them, reads the directory of the 27B
file with exact positions, but cannot hold the file: `HybridBytes::count` refuses it
there (`SizeOverflow`). A graphics card takes the file piece by piece and follows its
own [plan](WEBGPU_GENERATION.md#device-graph-and-memory), counted on 64 bits. Nobody
has opened the 27B in a browser yet.

The [command](CLI.md#hybrid-files) adds what it allocates itself: the rows of its
helper threads, the tokenizer, the text buffers and the index of the reader. It counts
the row of sums although its product does not use it: its total is a little over what
it allocates, never under.

## Commands

```sh
python3 scripts/hybrid_memory.py --contexts 512,1024,2048,4096,8192 --check fixtures/hybrid/memory.tsv
cargo test --locked --offline -p tacosgpu-core --test hybrid_memory
python3 scripts/model_memory.py --check fixtures/bonsai-1.7b/memory_plan.tsv
python3 scripts/tests/test_model_memory.py
cargo test --locked --offline -p tacosgpu-core --test memory_model
TACOSGPU_BONSAI_GGUF=/path/outside/bonsai/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_memory -- --ignored
```

After a change of the reference manifest, write the figures again with
`python3 scripts/model_memory.py --write fixtures/bonsai-1.7b/memory_plan.tsv`.
