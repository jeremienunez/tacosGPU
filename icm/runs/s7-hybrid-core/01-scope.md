# TG-013 · Ternary weights and the hybrid Qwen3.5 graph, first slice

The owner asked on 29 December 2026 to start TG-013, to write the engine in
house with **no external dependency**, never to add BitGPU as an engine, and
to write the BDD tests **before** the code. This run takes the CPU reference
path as far as [H01](../../../features/roadmap.feature): Ternary-Bonsai-2 2B,
its attention, convolution and recurrence compared one by one. The 4B, 9B and
2.5 27B files use the same graph and are read by the same code. WebGPU and
the browser menu come in later runs.

## Problem

`tacosgpu-core` reads F32, F16 and Q1_0 tensors of a dense Qwen3 file. These
models need three things that it lacks:

1. **PTQ1_0** (GGML type 143): 128 weights in 28 bytes, five base-3 digits per
   byte, one binary16 scale. It is not the internal two-bit format of
   [matrix/](../../../crates/tacosgpu-core/src/matrix/mod.rs), as the
   [PO](../../../docs/PO.md) warns.
2. **A rotated basis**: the file holds `W_f` with `y = W_f H (D x)`, `H` a
   normalized Walsh–Hadamard transform by blocks and `D` a row of signs. The
   keys are of the `prism.hadamard.` family, which the
   [configuration](../../../docs/CONFIGURATION.md) of a dense file refuses.
3. **Two kinds of blocks**: three gated DeltaNet blocks (causal convolution,
   then a recurrent state per head) for one gated attention block.

## What the R&D of the repository gives, and what it leaves open

| Source | Reused here | Left open |
| --- | --- | --- |
| [Edge study, §1](../../../research/edge/RESULTS.fr.md) and [paper, §1](../../../research/edge/paper/main.tex) | One table of partial sums per block of 128 columns, built once per input and read by every row: the 16 KiB choice that stayed within 3.98 % and 2.11 % of the best kernels. A base-3 byte is already an index: 26 lookups per block replace 128 products | The break-even row count for base 3, and timings on ARM |
| [Edge study, §3](../../../research/edge/RESULTS.fr.md) and its [regression test](../../../research/edge/test_lab.py) | A zero scale with extreme activations overflows a precomputed sum: the table path must fall back to the ordered product | |
| [Sources](../../../research/edge/SOURCES.md), Bitnet.cpp | Ternary lookups named there for TG-013 | Its T-MAC and TL layouts reorder weights: not used, the file order is kept |
| [Edge study, §4 and §5](../../../research/edge/RESULTS.fr.md) | F32 keys and values as the reference | Q8/16 for the attention blocks: K01, on these models too |
| [Larger models](../../../research/scaling/README.md) and [checksums](../../../research/scaling/models.sha256) | The three pinned files, 1,165.14, 2,376.67 and 7,120.47 MiB planned at 512 slots, largest binding 317,849,600 bytes | That prototype computes with BitGPU: it proves no hybrid layer of TacosGPU |
| [Roadmap study](../s6-roadmap-update/02-implementation.md) | The 128-ID input and medians of rounds 4 to 8, for later timings | Phone measurements |
| [Architecture](../../../research/prefill/ARCHITECTURE.fr.md), [sharing](../../../research/prefill/PARTAGE.fr.md), [RTX](../../../research/prefill/RTX.fr.md), [Adreno](../../../research/prefill/ADRENO.fr.md) | For the WebGPU run: per-family choice of the attention kernel, ordered reduction on Blackwell, four lanes on Adreno | None of them covers a recurrent block |
| [OnePlus lab](../../../research/oneplus/README.md) | Rows split in stripes between at most four threads, each product in its own order | |

The streaming importer of the prototype is announced by the owner on its own
branch. It is not needed by this run and is read before the browser run.

## Inputs

- [H01](../../../features/roadmap.feature), [US-14](../../../docs/PO.md),
  [engineering rules](../../_shared/engineering.md).
- Files pinned by revision, size and SHA-256 in
  [fetch_hybrid_model.sh](../../../scripts/fetch_hybrid_model.sh). They are
  read in GitHub Actions only and never enter Git.
- Definitions: PrismML llama.cpp at `cec1602`
  (`ggml-quants.c`, `models/qwen35.cpp`, `llama-model.cpp`).
- Recorded values of another engine: BitGPU `fb2d6c0`,
  `test-fixtures/forward-t2-2b-gguf`, made by a NumPy program on unrotated
  weights, and 48 greedy tokens of llama.cpp. **Test data only: nothing of
  that project is linked, copied or shipped.**

## Acceptance

- Each scenario of [hybrid.feature](../../../features/hybrid.feature) exists,
  and its test fails, before the code that satisfies it.
- Core stays `no_std`, without dependency, `unsafe` or allocation. Files hold
  at most 200 lines. The dense path and its tests do not change results.
- A small hybrid file is compared, state by state, with a reference written
  apart in Python: 64-bit floats, weights brought back to the plain basis,
  the convolution on the whole text at once. Tolerances are stated.
- On the real 2B file, embedding, first block, last normalization, scores and
  the greedy tokens meet the recorded values within stated tolerances. The
  convolution, the recurrent state and the attention are compared apart.
- What ran, and on which hardware, is written as it happened.

## Out of scope

WebGPU, browser import, tokenizer and template of these files, vision, the
extra blocks of multi-token prediction, Q8 caches, phones, speed claims.

## Addendum of 30 December 2026

The owner's plan of 30 December brings three things of the list above into this run:
the tokenizer of these files, the settings of the engine in one table, and the command
line that generates with the four pinned files on the processor. The
[fifth part](02-implementation.md#fifth-part-text-settings-and-the-command-line) of the
implementation records them. The chat template of these files, WebGPU, the browser
import, vision and speed claims stay out. The validation uses a phone as a native
ARM64 runner; it measures nothing there.
