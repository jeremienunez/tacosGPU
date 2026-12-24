# TG-002 — memory accounting of the pinned model

## Requirements and baseline

The [PO](../../../docs/PO.md) asks for an explicit memory budget. Its inference
pipeline reads the header of the GGUF "without downloading everything", then
builds a memory plan: weights, scales, tokenizer, scratch, logits, KV, recurrent
states, staging and margin. Its memory strategy gives the size of the KV cache:
2 × attention layers × KV heads × head dimension × context × bytes per value.
US-07 asks for contexts 512 and 2048 and an explicit refusal when the budget is
under the plan. NFR-03 asks for each item to be counted separately.

Baseline `e032301`, `main` after [pull request 7](https://github.com/jeremienunez/tacosGPU/pull/7), green CI
([51605669397](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669397), [51605669483](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669483), [51605669358](https://github.com/jeremienunez/tacosGPU/actions/runs/51605669358)).
The crate has a [ledger](../../../crates/tacosgpu-core/src/memory/ledger.rs), `MemoryPlan`, whose nine figures
the caller types by hand (scenarios M01 to M03), and a [reader](../../../docs/GGUF.md) that
validates the directory of a GGUF. Nothing links the two: no figure of the
ledger comes from a model file yet.

## Inputs

- [Model page](../../../docs/MODEL.md) and the [reference manifest](../../../fixtures/bonsai-1.7b/reference_directory.tsv) of the pinned file,
  written by the reader of another project (`gguf-py` of llama.cpp).
- [Reference page](../../../docs/REFERENCE.md): llama.cpp at the pinned revision, built on
  the owner's VM and in CI.
- [Memory scenarios](../../../features/memory.feature), [BDD matrix](../../../docs/BDD.md),
  [engineering rules](../../_shared/engineering.md), [layout rule](../../../CONTRIBUTING.md).
- Read on 2026-12-24 in the pinned source of llama.cpp, `src/llama-kv-cache.cpp`:
  for each layer the runtime keeps one tensor of keys of
  `head_count_kv × key_length` values per cell and one of values of
  `head_count_kv × value_length`. This is the formula of the PO.
- Seen on the owner's VM the same day, in the log of the reference program on
  the pinned file: "model buffer size = 231.13 MiB", "KV … size = 56.00 MiB
  (256 cells, 28 layers), K (f32): 28.00 MiB, V (f32): 28.00 MiB", "output
  buffer size = 0.58 MiB". The formulas below give the same three figures.

## Scope

One vertical slice: from the directory of a model file and a context length,
the crate counts the bytes that the file fixes, item by item, and the ledger
can then be filled without typing these figures by hand.

1. The figures of the model are read from the directory: number of blocks,
   width, KV heads, key and value lengths, vocabulary, trained context. Only a
   dense Qwen3 directory is accepted, the architecture of the pinned model.
2. These figures are checked against the tensors of the same directory: the
   embedding table, and the key and value projections of every block. A
   directory whose keys and tensors disagree gives no figure.
3. Five items are counted, in bytes:
   - weights: every tensor payload, less the scales below;
   - scales: two bytes per Q1_0 block of 128 weights;
   - tokenizer: the values stored under the keys `tokenizer.*`;
   - logits: one row, four bytes per token of the vocabulary;
   - KV cache: blocks × context × KV heads × (key length + value length) ×
     bytes per value, for 32-bit or 16-bit values.
4. The four other items of the ledger are not in the file. The recurrent
   state is zero for this architecture. Scratch, staging and margin depend on
   the engine: the caller must give them before a plan can be admitted. No
   plan can be built with these three left unsaid.
5. The whole computation needs the directory alone, not the 242 MB of tensor
   payloads, and stays `no_std`, without allocation, dependency or `unsafe`.
6. A Python script computes the same items from the reference manifest, with
   no Rust code, and writes `fixtures/bonsai-1.7b/memory_plan.tsv`. A Rust
   test computes them from the real file and must give the same lines.
7. A page `docs/MEMORY.md` explains the items and gives the figures of the
   pinned model in plain words.

## Expected results

On the pinned Bonsai 1.7B Q1_0 file:

| Item | Bytes |
|---|---|
| weights | 215,483,648 |
| scales | 26,873,504 |
| tokenizer | 5,925,480 |
| logits | 606,676 |
| KV cache, 32-bit, context 512 | 117,440,512 |
| KV cache, 32-bit, context 2048 | 469,762,048 |
| KV cache, 32-bit, context 32768 | 7,516,192,768 |
| KV cache, 16-bit, context 512 | 58,720,256 |

Weights and scales add up to the 242,357,152 tensor bytes of the manifest.

Refused, each with a typed reason that names the key or the tensor:

- another architecture than `qwen3`, or none;
- a needed key that is absent, of another type than `u32`, or zero;
- a block without its key or value projection, a projection or an embedding
  table whose dimensions contradict the keys, a block beyond the declared count;
- a context of zero, or longer than the trained context;
- a count of bytes that leaves `usize`: `SizeOverflow`, never a wrapped
  figure. On a 32-bit target the 7.5 GB line above is such a case.

## Acceptance

New scenarios in [memory.feature](../../../features/memory.feature), each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| M04 | a small synthetic Qwen3 directory, without payload: the five items, to the byte, for 32-bit and 16-bit values |
| M05 | each refusal of the directory above, one alteration at a time; the unaltered directory is accepted |
| M06 | context bounds; byte counts compared with exact arithmetic on wider integers, on 64-bit and 32-bit targets |
| M07 | a plan filled from the file is admitted at exactly its total and refused one byte under; under one budget, context 512 fits and 2048 does not |
| M08 | the pinned file, in the workflow of the real model: the lines of `memory_plan.tsv`, computed from the directory alone; an altered line is refused and named |

M04 to M07 run in the default test run, on x86-64, ARM64 and WASM32. M08
needs the 248 MB file and is ignored by default, as G01 is. The Python script
and its test run in the default CI: they need the manifest only.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, `cargo test`, the WASM32 targets.

## Out of scope

- Scratch, staging and margin of a real engine: nothing computes yet. They
  come with TG-004 to TG-006, and their measure with TG-007.
- Measured memory of a process. Every figure here is arithmetic on the
  directory, and the page says so.
- The memory of a tokenizer at work (TG-005): only its stored bytes are counted.
- Other architectures, 8-bit or 4-bit KV caches, paged caches (K01), several
  sessions (S01).
- Target-device metadata, device and browser baselines, the project licence:
  the other open boxes of TG-002. Device metadata needs the owner's devices.
- No change to the reference runtime, its workflow or its recorded outputs.

## Dependencies

None added. Python 3.9 for the script, as for the other scripts. The real
model test uses the pinned file fetched by `fetch_pinned_model.sh`.
