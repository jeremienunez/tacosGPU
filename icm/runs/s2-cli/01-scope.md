# TG-006 · Stream a local Bonsai continuation from the command line

Start `feature/tg-006-cli` at [295fc9d](https://github.com/jeremienunez/tacosGPU/commit/295fc9d984672cc048d223a7177c5d311e874670).
The [previous handoff](../s2-sampler/04-delivery.md) calls for the two S12
continuations through a real process. This first TG-006 slice covers the CPU
CLI in [US-01](../../../docs/PO.md), part of US-05 and US-07, and the
offline and streaming requirements of NFR-08 and NFR-09.

## Proposed command

Run once per input. The first three options are required.

```text
tacosgpu --model PATH --context N --max-new-tokens K [--chat [--system-file PATH]] [--trace-ids]
```

- Read stdin to EOF as nonempty UTF-8. Preserve whitespace and final newlines.
  For plain input call `Tokenizer::encode` with `Markers::AsText`. For chat,
  pass an optional system message from the file and one user message from
  stdin to [ChatTemplate::write](../../../docs/TEXT.md). Treat typed markers
  as text. Never accept precomputed tokens as a shortcut.
- Use a Rust 1.81 workspace crate `crates/tacosgpu-cli` with `std` and the
  public `tacosgpu-core` API. Read one local [pinned GGUF](../../../docs/MODEL.md)
  per process. Check its size and digest before parsing. No network or telemetry.
- Call [Greedy](../../../docs/GENERATION.md) with the tokenizer's end ID.
  Decode each emitted ID with `token_bytes` and `TextOut::push`. Write and
  flush each nonempty fragment to stdout before the next step. Drain
  `TextOut::end()` once on normal termination. Add no prefix or newline.
- Exit 0 after writing one final line to stderr, `stop Limit`, `stop Eos`
  or `stop ContextFull`. Only `--trace-ids` adds a line `token <id>` per
  emitted ID to stderr. Keep input IDs in the test harness. Never print
  a prompt, an input ID or a diagnostic on stdout.

## Bounds and failures

- Parse unsigned decimal integers into `usize` with checked conversions.
  The proposed context range 1–2048 covers both US-07 sizes. Allow a zero
  quota or a quota larger than the context. Never size a buffer from K.
  Missing, duplicate, malformed or unknown options, or a system file
  outside chat mode, give exit 2 before opening files or reading stdin.
- Bound the GGUF read to 248,302,272 bytes plus an overrun probe. Bound
  combined input bytes by N times the largest decoded token length in
  the pinned vocabulary. Probe one byte past this limit and reject excess.
  Count tokens including template overhead before prefill. Refuse a count
  greater than N without truncation. Use checked sizes and fallible reserves.
- Reuse a single cache, state, working row and scores row sized by the model.
  At context 512 these total 118,148,564 bytes. Budget the file, tokenizer,
  input and decoding scratch separately. Reuse output buffers across steps.
- File, UTF-8, length, allocation, model, arithmetic or I/O errors give exit 1
  with a diagnostic on stderr and no normal stop line. On a failed write or
  flush, stop immediately. A prefix already written may remain visible.

## Acceptance

The [five scenarios](../../../features/cli.feature) are planned. Use
[S12](../../../crates/tacosgpu-core/tests/model_text.rs) for quotas and
text, and the `tokens` and `added` rows of the [reference](../../../fixtures/bonsai-1.7b/reference_outputs.tsv)
for exact ID sequences and stops. Read raw bytes from the `plain` row of
[token_ids.tsv](../../../fixtures/bonsai-1.7b/token_ids.tsv) and the two
separate `message` rows of [conversation_tokens.tsv](../../../fixtures/bonsai-1.7b/conversation_tokens.tsv).
Keep expected IDs outside the process. Compare input IDs at the tokenizer
boundary and trace generated IDs from the actual executable.

| Test | Input and parameters | Expected result |
|---|---|---|
| L01 | Invalid command, missing or truncated GGUF, invalid input | Exit 2 or 1 as above, empty stdout, no echoed input |
| L02 | Split UTF-8, incomplete tail, failing writer and failing flush | Check fragments and flush order with a recording writer, one final U+FFFD for the incomplete tail, no further step after failure |
| L03 | `even-numbers`, 15 input IDs, N=34, K=8 | `220 16 17 11 220 16 19 11`, stdout hex `2031322c2031342c`, Limit |
| L04 | `chat-with-system`, 33 input IDs, N=34, K=128 | Only `10331`, stdout `Blue`, Eos at full context. Never emit 151645 |
| L05 | `even-numbers` with (N,K) = (14,1), (15,1), (15,0) | Empty stdout in all cases. Respectively exit 1, ContextFull, Limit |

## Implementation order and validation

1. Extend [the registry](../../../scripts/check_bdd.py) to discover CLI
   integration tests alongside core tests and reject duplicates across
   crates. Start with L01 and L02 offline. Test the bounded reader with
   a small injected limit so that a missing model cannot mask an invalid
   prompt. Keep each tag planned until its Rust test exists. Update the
   workspace manifest and lockfile.
2. Connect the executable and run L03–L05 serially on the same local file
   as S12. A missing file must fail an explicitly requested run. For the
   proposed test command, set `TACOSGPU_BONSAI_GGUF` to the external file.

   ```sh
   cargo test --release --locked --offline -p tacosgpu-cli --test pinned -- --ignored --test-threads=1
   ```

3. Cover CLI changes in both path lists of [model CI](../../../.github/workflows/model.yml)
   and teach [the path test](https://github.com/jeremienunez/tacosGPU/blob/2397380a7cb3a5f6a29a5f41adbf32c1b5d34c57/scripts/tests/test_workflow_paths.py)
   to resolve the crate owning each test. The workflow already has 200 lines.
   Extract related steps if needed. Keep X10 and S12 serial. Run the
   [validation suite](../../03_validation/CONTEXT.md) and require both
   native Linux runners for the CLI. WASM checks still target the core.

Keep TG-006 open for independent scalar F32 logit thresholds and
[A01](../../../features/roadmap.feature) on a physical 4 GB ARM64 device
at context 512, up to 128 tokens or EOS, with quality, memory and throughput
recorded. Two exact continuations alone establish none of those results.
