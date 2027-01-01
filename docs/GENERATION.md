# Greedy generation on CPU

`Greedy::new` takes the tokens of the prompt through the blocks in order.
A call to `step` then scores the last state. The highest finite score
wins, with ties going to the lowest token ID. The engine advances the
winner through the model before returning it. Call again for the next
token. The caller can stop between calls and never has to store a full
answer.

See the [implementation](../crates/tacosgpu-core/src/session/greedy/mod.rs),
the [scenarios](../features/generation.feature) and the [pinned-model
test](../crates/tacosgpu-core/tests/model_text.rs). The model and tokenizer
must come from the same file. Give `Tokenizer::end_token()` to the session.
Use [TextOut](TEXT.md) per session to join bytes across token boundaries.
At the end, drain `TextOut::end()` once.

## What stops a session

1. A quota of zero returns `Limit` without scoring. This also applies
   immediately after the final allowed token.
2. A winning end ID returns `Eos`, even when the cache is full. It never
   enters the cache or the output. Markers in the prompt are input tokens.
3. Any other winner with no space returns `ContextFull`. Nothing slides.
4. Otherwise, `Token(id)` accounts for one more cache entry and one fewer
   token in the quota. Only this result changes the number held.

Repeated calls after a stop return the same reason without reading scratch.
A caller that has a longer row goes on there: `KvCache::copy_to` writes the tokens
in it, and `Greedy::resume` continues the text with nothing computed again.
A bad length on an active step returns `InvalidLength` and is retryable.
An arithmetic error is terminal. Drop that session and discard its scratch.
The original [cache contract](SESSION.md) preserves the visible prefix
if advancing the new token fails.

An empty prompt, the wrong state width, a bad cache row or insufficient
scratch fails before prefill. A prompt longer than context gives
`Error::ContextFull { context }`. Bad end or prompt IDs give
`RowOutOfRange` before advancing any token. An oversized cache length
can report `SizeOverflow`. A standalone call to `greedy_token` rejects
an empty row, any nonfinite score and a winning index outside u32.
The scan is linear, with no sort, softmax or auxiliary array.

## Ownership and memory

Only the validated weights are shared for the lifetime of both sessions.
Each has one caller-owned cache and a separate last state. A single
working row and a single scores row can serve alternating calls. A session
does not retain them. Allocate the working row for the larger context.
All row lengths below count F32 values, so the byte count is four times
the length. The numbers use the pinned configuration at context 512.

| Row | Length | Bytes | Lifetime |
|---|---|---:|---|
| KV | `config.cache_len(512)?` | 117,440,512 | Per session |
| State | `config.shape().embedding` | 8,192 | Per session |
| Working | `config.block_working_len(512)?` | 93,184 | Per call |
| Scores | `config.shape().vocabulary` | 606,676 | Per call |

These four rows total 118,148,564 bytes for one stream and 235,597,268
for two alternating streams. This calculation excludes the model,
tokenizer, prompt, output, stack, metadata and allocator overhead.
It does not measure peak RSS. S11 counts requests in the core only.

## Evidence and limits

- S01 uses two schedules with one read of the small model. It compares all
  five score words at each of six decisions to an [independent record](../fixtures/session/greedy.tsv),
  and both blocks' keys and values to fresh replay after every decision.
  The two complete texts of S06 would both choose 4 repeatedly. Shorter
  histories distinguish crossed streams.
- S09–S11 cover malformed inputs, ties, stopping order, retry, a finite
  gain that overflows at scoring and an allocation counter with a control.
- S12 reads the two [llama.cpp continuations](../fixtures/bonsai-1.7b/reference_outputs.tsv)
  as expectations. A list reaches its eight-token quota. A chat emits
  `Blue` then ends at the exact cache boundary.
- [S13 and S14](LOGITS.md) replay the S12 IDs, check every score against
  a separate F32 calculation and exercise the comparison on invalid rows.

Run from the root, with the [pinned GGUF](MODEL.md) outside the tree.

```sh
python3 scripts/generation_scores.py --check
cargo test --locked --offline -p tacosgpu-core --test generation --test session_allocation
TACOSGPU_BONSAI_GGUF=/path/Bonsai-1.7B-Q1_0.gguf \
  cargo test --release --locked --offline -p tacosgpu-core --test model_text -- --ignored --nocapture --test-threads=1
```

The [scalar CPU checks](../icm/runs/s2-sampler/03-validation.md) passed
on Linux x86-64 and native ARM64. WASI ran the small-model checks.
The [local CLI](CLI.md) uses this loop for plain input and chat. The
[native engine](NATIVE.md) can supply a reusable projection strategy
for all blocks and the vocabulary head.
Device memory admission, concurrent scheduling, randomized
sampling, browser execution and throughput remain separate validations.
