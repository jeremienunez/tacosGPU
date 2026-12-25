# TG-005 — first slice: the configuration of a model, read from its file

## Requirements and baseline

The [TODO](../../../TODO.md) lists TG-005 as "tokenizer, Qwen3 model configuration, bounded KV
cache, session and sampler". The [PO](../../../docs/PO.md) plans for sprint S2 a dense Qwen3,
asks that a user knows before loading whether a file is compatible (US-02: a dry run from
the header, an error before any upload), that valid GGUF files are read and the others
refused (US-03), and that the calculations can be trusted (US-04). Its second model, a
hybrid with Hadamard rotations, is a later task: it is not a dense Qwen3.

Baseline `9c958b6`, `main` after [pull request 18](https://github.com/jeremienunez/tacosGPU/pull/18), green CI
([51807071939](https://github.com/jeremienunez/tacosGPU/actions/runs/51807071939)). The crate reads the [directory](../../../docs/GGUF.md) of a file, counts the
[bytes](../../../docs/MEMORY.md) that it fixes from seven of its figures, and has every [operator](../../../docs/OPERATORS.md) of a
block, its [positions](../../../docs/POSITIONS.md) and its [attention](../../../docs/ATTENTION.md). Each of these takes its figures from its
caller: 16 heads, 128 values in a head, an epsilon, a frequency base. Nothing reads them
in a file, and nothing says whether a file holds the tensors that a block will compute
with.

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), [reader page](../../../docs/GGUF.md), [memory page](../../../docs/MEMORY.md),
  [positions page](../../../docs/POSITIONS.md), [attention page](../../../docs/ATTENTION.md), [model page](../../../docs/MODEL.md).
- [Reference manifest](../../../fixtures/bonsai-1.7b/reference_directory.tsv) of the pinned file, written by the reader of llama.cpp:
  32 pairs, of which 13 in the `qwen3.` family, and 310 tensors: 2 outside the blocks and
  11 in each of the 28 blocks.
- Read on 2026-12-25 in the pinned source of llama.cpp (`868803e`), the reference runtime:
  - `src/llama-model.cpp`, `load_hparams`: the keys that every architecture reads, and
    what an absent key becomes. An absent head count of keys is the head count; an absent
    key length is the width divided by the heads; an absent frequency base is 10000; an
    absent kind of extension is `linear`; an absent trained context of the extension is
    the context of the model.
  - `src/models/qwen3.cpp`: the epsilon of the normalizations is the only key that this
    architecture adds. Its tensors: the table of tokens, the gains of the last
    normalization, and in each block the gains of two normalizations, the projections of
    queries, keys and values, the gains of queries and of keys, the output projection,
    and the three tables of the feed-forward layer. An output table is optional: without
    it the table of tokens serves. The graph stops unless keys and values have the same
    length, which is also the number of values that the positions turn.
  - `src/llama-model.cpp`, `create_tensor_qkv`: the queries are `heads × key length`
    wide, which need not be the width of the model; biases and a fused projection are
    read when the file has them.
  - `src/llama-context.cpp` and `get_yarn_attn_factor`: with the `yarn` extension and no
    other key, the extension is on, its two thresholds are 32 turns and 1 turn, and the
    magnitude is the one of the [positions page](../../../docs/POSITIONS.md). Other keys of the family
    change these figures when a file carries them: the factors of the extension and its
    two thresholds among them.
  - `load_hparams_hadamard`: keys of a `prism.hadamard.` family change the graph: the
    inputs of the tables that they name are rotated. The pinned file has none.

## Scope

One slice: what the directory of a dense Qwen3 file fixes about the computation, read and
checked before any weight is read. `no_std`, without allocation, dependency or `unsafe`.

1. **A configuration**, read from a validated directory. The directory alone is enough:
   no tensor payload is read. It holds the seven figures of the [memory plan](../../../docs/MEMORY.md), the
   heads of queries, the width of the feed-forward layer, the epsilon of the
   normalizations, the frequency base and the extension of the positions.
2. **The two plans** that the earlier slices take from their caller, built once from
   these figures: the shape of the [attention](../../../docs/ATTENTION.md) and the plan of the [positions](../../../docs/POSITIONS.md). A
   configuration can only come from a file: its figures cannot be written by hand, so its
   plans are always those of a file that was checked.
3. **Every key is required, with one accepted type.** The defaults of the reference
   runtime are not reproduced, as for the memory plan. The extension must be `yarn`,
   the one that the pinned file declares.
4. **A key that is not read gives no configuration**: any other key of the `qwen3.`
   family, and any key of the `prism.` family. The engine cannot tell what such a key
   changes. Keys of other families are not judged here.
5. **The census of the tensors.** The file must hold the 2 tensors outside the blocks
   and the 11 of each block, each stored as the engine reads it — a 1-bit table for a
   matrix, 32-bit floats for gains — and with the dimensions that the figures give.
   Any other tensor gives no configuration: a bias, a separate output table, a block
   past the last one, a block number written with a zero in front.
6. The walk is bounded by the directory, whatever the keys declare: an absent tensor
   ends it.
7. **Independent computation**: all of this written a second time in Python, from the
   reference manifest and the pinned source, with no Rust code. It writes
   `fixtures/bonsai-1.7b/configuration.tsv`: the keys read, the 13 sorts of tensors, the
   figures, and the words of the two plans, each required by the exact checks of the
   oracles of the earlier slices. `--check` and `--write` cannot be combined.
8. A page `docs/CONFIGURATION.md` gives each key, each tensor and each refusal in plain
   words.

## Expected results

Computed by the Python script on 2026-12-25 from the reference manifest, before any Rust
code, with Python 3.9.25 and 3.12.16: the same 38 lines. 32-bit words in hexadecimal.

| What | Expected for the pinned file |
|---|---|
| figures | 28 blocks, 2048 wide, 16 heads of queries on 8 heads of keys and values, 128 values in a head, feed-forward layer of 6144, 151,669 tokens, trained context 32,768 |
| epsilon | `358637bd` (0.000001) |
| attention | scale `3db504f3`; queries of 2048 values, keys and values of 1024 |
| positions | base `49742400` (1,000,000), `yarn` with factor `40800000` (4) and a trained context of 8192 |
| tables of positions 0, 1, 8191, 8192, 32767 | fingerprints `1e47a4ec8ef57725`, `8d3b7ebdb9fb6dea`, `b301bebc72032b94`, `3589e4e422101039`, `730cafcc36939299` |
| census | 310 tensors, all known |

The five fingerprints are those that the [fixture of the positions](../../../fixtures/positions/rotary_positions.tsv) already holds for the
plan that the second slice of TG-004 wrote by hand: read from the file, the plan is the
same one.

The tensors, with the dimensions in the order of the file, the first one being the
length of a row:

| Tensor | Stored as | Dimensions | Pinned file |
|---|---|---|---|
| `token_embd.weight` | Q1_0 | width × tokens | 2048 × 151669 |
| `output_norm.weight` | F32 | width | 2048 |
| `blk.N.attn_norm.weight` | F32 | width | 2048 |
| `blk.N.attn_q.weight` | Q1_0 | width × (heads × head) | 2048 × 2048 |
| `blk.N.attn_k.weight` | Q1_0 | width × (heads of keys × head) | 2048 × 1024 |
| `blk.N.attn_v.weight` | Q1_0 | width × (heads of keys × head) | 2048 × 1024 |
| `blk.N.attn_q_norm.weight` | F32 | head | 128 |
| `blk.N.attn_k_norm.weight` | F32 | head | 128 |
| `blk.N.attn_output.weight` | Q1_0 | (heads × head) × width | 2048 × 2048 |
| `blk.N.ffn_norm.weight` | F32 | width | 2048 |
| `blk.N.ffn_gate.weight` | Q1_0 | width × feed-forward | 2048 × 6144 |
| `blk.N.ffn_up.weight` | Q1_0 | width × feed-forward | 2048 × 6144 |
| `blk.N.ffn_down.weight` | Q1_0 | feed-forward × width | 6144 × 2048 |

A small model written for the tests has four different sizes where the pinned file has
one, so that a dimension taken for another is seen: 2 blocks, 256 wide, 6 heads on 2,
64 values in a head, queries of 384 values and keys of 128, a feed-forward layer of 512,
5 tokens, trained for 4096; epsilon `3727c5ac`, base `461c4000`, `yarn` with factor
`40000000` and a trained context of 1024. The script gives for it a scale of `3e000000`
(exactly 1/8) and, for the tables of positions 0, 1, 1023, 1024 and 4095, the
fingerprints `e9c27c385c168825`, `04e079886e806ef0`, `cf5c91e573f9fb98`,
`a35da123c425f4d0`, `d67fc035f7cce718`.

Refused, looked for in this order; nothing is returned:

1. an architecture that is absent, not a text, or not `qwen3`: `UnsupportedArchitecture`;
2. a key that is absent (`MissingKey`) or has another type or value than the accepted
   one (`InvalidKey`), in this order: the seven figures of the memory plan in its own
   order, each a `UINT32` that is not zero and the tokens a list of texts that is not
   empty; the feed-forward length and the head count, the same; the epsilon, a
   `FLOAT32` that is a number of zero or more; the frequency base, a `FLOAT32`; the kind
   of extension, a text; the factor, a `FLOAT32`; the trained context of the extension,
   a `UINT32` that is not zero;
3. a kind of extension that is not `yarn`: `UnsupportedScaling`. It comes at its place in
   the order above;
4. a key that is not read, of the `qwen3.` or of the `prism.` family: `UnknownKey`, with
   the place of the pair in the file;
5. keys and values of different lengths, then heads of queries that the heads of keys
   do not divide: `KeysDisagree`, with the two keys; a row of heads longer than the
   machine can count: `SizeOverflow`;
6. what the plan of the positions refuses, under the key at fault: a head of an odd
   number of values, a frequency base that is not a number over 1, a factor that is not
   a number of 1 or more or is one of the three largest floats: `InvalidKey`;
7. for each tensor of the table, the two outside the blocks then block by block in the
   order of the table: absent (`TensorMismatch`), stored otherwise (`TensorStorage`),
   other dimensions (`TensorMismatch`);
8. a tensor that is not in the table: `UnknownTensor`, with its place in the file.

Stated, and to be shown by tests:

- a file that gives a configuration gives the memory plan the same seven figures, and
  what the memory plan refuses about tensors gives no configuration either;
- the epsilon of a configuration is one that the normalization accepts, and an epsilon
  that the normalization refuses gives no configuration;
- the queries and the keys of the attention plan are as long as the rows of the
  projections that make them.

## Acceptance

New scenarios in `features/configuration.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| R01 | the small model, directory alone: every figure, the epsilon, the scale and the lengths of the attention, the five tables by their fingerprint, the plans equal to those built from the same values; the memory plan reads the same seven figures |
| R02 | a directory built from the recorded keys and tensors of the pinned file, without payload: every recorded line, on every target of the default test run; an altered record is refused by naming the line |
| R03 | every refusal about keys, in the stated order: each key absent, of another type, zero; each bound of the epsilon, the base and the factor on both sides; another extension; each unknown key; each pair of keys that disagree; the overflow on a 32-bit machine |
| R04 | every refusal about tensors: each of the 13 sorts absent, stored otherwise, with each dimension wrong alone, in the first and in the last block; each unknown tensor; the refusals of the memory plan |
| R05 | the directory of the real pinned file, read up to its first tensor: every recorded line. Ignored by a default test run; in the workflow of the real model on x86-64 and ARM64 |

The Python script runs in CI on both Linux runners and must reproduce the committed
fixture; its own test alters the manifest and the fixture and expects a refusal for each
part of each control, and pins the lines of the small model. It runs under Python 3.9 and
3.12. The validation record will hold deliberate faults put in the Rust code and in the
script, each part of a compound control removed alone, and the test that catches each.

R01 to R04 run in the default test run on x86-64, ARM64 and WASM32, and with the minimum
Rust version. The words of the three slices of TG-004 and the figures of the memory plan
must not change: their fixtures must still be found word for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- Reading a weight: the views of the tables and of the gains of a block, and the block
  itself, are the next slice. This slice reads a directory.
- The tokenizer, the bounded cache of keys and values, the session and the sampler: the
  later slices of TG-005. The keys of the `tokenizer.` and `general.` families are not
  judged here, the sampling keys of the pinned file included.
- A file without extension of the positions, or with a `linear` one. The [positions](../../../docs/POSITIONS.md)
  know the first case; no pinned file declares it, and none was run by the reference.
- Matrices stored in 32 or 16 bits, gains in 16 bits, biases, a separate output table, a
  fused projection, sliding windows, Hadamard rotations: a file with one of them gives
  no configuration.
- The other sizes of Qwen3. A file with their figures and these tensors is read; none
  was fetched, and nothing is claimed about them.
- A comparison with llama.cpp on the real model: TG-006.
- No change to the reader, to the operators, the positions or the attention, or to what
  the memory plan computes and refuses.

## Dependencies

None added. Python 3.9 for the script, as for the others.
