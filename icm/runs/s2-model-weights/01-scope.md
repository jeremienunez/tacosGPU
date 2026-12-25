# TG-005 — second slice: the weights of a model, as the views that the operators read

## Requirements and baseline

The [TODO](../../../TODO.md) lists TG-005 as "tokenizer, Qwen3 model configuration, bounded KV
cache, session and sampler". The [PO](../../../docs/PO.md) asks that valid GGUF files are read and the
others refused (US-03), that the calculations can be trusted (US-04), and that memory is
known before loading (US-02): the weights stay where the file is, and are not copied.

Baseline `0ca192e`, `main` after [pull request 20](https://github.com/jeremienunez/tacosGPU/pull/20), green CI
([51859772440](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772440), and [51859772486](https://github.com/jeremienunez/tacosGPU/actions/runs/51859772486) on the real model). The crate reads the
[configuration](../../../docs/CONFIGURATION.md) of a dense Qwen3 file from its directory, and checks that the directory
holds the 13 sorts of tensors that a block computes with. No payload is read. The
[operators](../../../docs/OPERATORS.md) take a 1-bit table as a `Q1Matrix` and gains as a row of 32-bit floats; the
[reader](../../../docs/GGUF.md) gives one tensor by its name. Nothing ties the two: a caller would look up
310 names by hand, could take one table for another, and would learn of a weight that is
not a number only when a product meets it.

The previous delivery record named this slice as its [next action](../s2-model-configuration/04-delivery.md). The TODO had
it as one item with the block on one token; it is cut in two, so that each part can be
reviewed alone: this slice says what the views hold, the next what a block computes with
them.

## Inputs

- [PO](../../../docs/PO.md), [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md),
  [layout rule](../../../CONTRIBUTING.md), [reader page](../../../docs/GGUF.md), [format page](../../../docs/FORMAT.md),
  [configuration page](../../../docs/CONFIGURATION.md), [operators page](../../../docs/OPERATORS.md), [model page](../../../docs/MODEL.md).
- The [record of the small model](../../../fixtures/configuration/small_model.tsv): 15 keys and 13 sorts of tensors, with a
  different size in each place where the pinned model has 2048. Its file would hold 24
  tensors, 15 tables and 9 gains, in 190,644 bytes: 10,250 blocks of 18 bytes, which are
  1,312,000 weights, and 1,536 gains.
- The [reference manifest](../../../fixtures/bonsai-1.7b/reference_directory.tsv) of the pinned file, written by the reader of llama.cpp. For
  each of its 310 tensors it holds the dimensions and the CRC-32 of the payload, and for
  each 1-bit table the CRC-32 of its first row once decoded. 197 tables and 113 gains, in
  242,357,152 bytes.
- Measured once on the pinned file, 2026-12-25, with a throwaway script: its 13,436,752
  blocks of 18 bytes each start with a scale that is finite and over zero. None is
  negative, none is zero.
- In the crate: `Q1Matrix::new` walks every scale of a table before it gives the view;
  `GgufTensor::payload` gives the bytes of a tensor, or `DataOutOfBounds` when the bytes
  given end before them; `Gguf::parse` refuses a file that does not hold every payload,
  `Gguf::parse_directory` reads a directory alone. The reader refuses payloads that
  overlap or leave a gap.

## Scope

One slice: the weights of a dense Qwen3 file, given as the views that the operators read.
`no_std`, without allocation, dependency or `unsafe`.

1. **The weights of a model**, read from a validated directory and the bytes behind it.
   The reading starts with the [configuration](../../../docs/CONFIGURATION.md): weights can only be those of the
   file that gave their configuration, and they keep it.
2. **A view for each tensor that a block computes with.** A matrix is the `Q1Matrix`
   that the products and the lookup of tokens already take. Gains are a view of their
   own: 32-bit floats written in the file low byte first, at a place that need not suit
   a float in memory. They are written into a row of the caller, which the
   normalization then reads.
3. **Outside the blocks**: the table of tokens, which is also the output table, and the
   gains of the last normalization. **In a block**, asked by its number: the 7 tables
   and the 4 gains, each under the name of what it does. A number past the last block
   gives nothing.
4. **Nothing is copied.** A view borrows the bytes of the file: it stays valid as long
   as they do, after the directory and its index are gone.
5. **Every weight is checked once, at reading.** Each payload must be whole in the bytes
   given; each scale of each table and each gain must be a finite number. A view asked
   later walks nothing again: a block is found by 11 lookups in the index of the
   directory.

The names in the file and in the engine:

| In the file | In the engine | View |
|---|---|---|
| `token_embd.weight` | tokens | table, one row per token |
| `output_norm.weight` | output gains | gains |
| `blk.N.attn_norm.weight` | attention gains | gains |
| `blk.N.attn_q.weight` | queries | table |
| `blk.N.attn_k.weight` | keys | table |
| `blk.N.attn_v.weight` | values | table |
| `blk.N.attn_q_norm.weight` | query gains | gains, one head long |
| `blk.N.attn_k_norm.weight` | key gains | gains, one head long |
| `blk.N.attn_output.weight` | attention output | table |
| `blk.N.ffn_norm.weight` | feed-forward gains | gains |
| `blk.N.ffn_gate.weight` | gate | table |
| `blk.N.ffn_up.weight` | up | table |
| `blk.N.ffn_down.weight` | down | table |

## Expected results

Refusals, looked for in this order. The first one found is the answer:

1. every refusal of the [configuration](../../../docs/CONFIGURATION.md), in its own order: nothing of a payload is
   read before the directory is the one that the engine computes with;
2. a payload that the bytes given do not hold whole: `TensorTruncated`, with the block
   and the name of the first such tensor in the order of the table — the two outside the
   blocks, then block by block in the order that a block uses them. Every payload is
   looked for before any value is read: a file cut short is refused without a walk of
   its weights;
3. a scale of a table, or a gain, that is infinite or not a number: `TensorNotFinite`,
   with the block and the name of the first such tensor in the same order.

Both are new refusals of the type that the memory plan and the configuration share. A
gain written into a row of another length is refused (`InvalidLength`) and the row is
left as it was.

Accepted, because the format allows them and the operators compute with them: a scale
that is negative, zero or smaller than the smallest normal half-float; the largest finite
scale; a gain that is negative, zero, the largest or the smallest float.

The small model gets a file: its directory, then a payload for each of its 24 tensors,
drawn from a seed that its record states, each tensor from its own. A Python script
writes this file without the engine, reads it back with the [independent reader](../../../scripts/oracle_gguf.py) of the
first slice of the reader, and records:

- the length of the file and a fingerprint of all its bytes: the tests build the same
  file and must find both;
- for each table, its rows, its columns and the fingerprint of all its weights, row
  after row; for each gain, how many values and their fingerprint. No two of the 24 are
  the same, so a view of the wrong tensor is seen;
- the rows that the lookup of tokens gives for tokens 4, 0, 2, 2 through the table of
  tokens, and what the normalization gives with each of the 9 gains on a drawn row. The
  two mirrors and their exact checks are those of the [operators](../../../docs/OPERATORS.md) and of the
  [positions](../../../docs/POSITIONS.md): none is new.

Stated, and to be shown by tests:

- the configuration that the weights keep is the one that the directory gives alone;
- a block asked once the directory and its index are gone still gives its weights;
- a file that the full reader refuses for a missing payload gives `TensorTruncated`
  through the directory reader, and its configuration all the same;
- every weight of the pinned file is the one that the reference reader saw: each table
  decoded row by row and packed again as the format packs it, and each gain, has the
  CRC-32 of its tensor in the reference manifest.

## Acceptance

New scenarios in `features/weights.feature`, each mapped to one Rust test:

| Scenario | Proof |
|---|---|
| V01 | the file of the small model, the same bytes as the script wrote: 15 tables and 9 gains, each with its rows, columns and fingerprint; blocks 0 and 1 given, block 2 and the largest number not; the configuration kept; a block that outlives the directory |
| V02 | the views in the operators that read them: the rows of 4 tokens through the table of tokens; each of the 9 gains written into a row, then a normalization with the epsilon of the configuration. Word for word against the script |
| V03 | the refusals in the stated order: the configuration first; each of the 24 payloads cut by one byte, named with its block; the order of the table and not of the file; each table with a scale that is infinite or not a number in its last block, each gain so in its last value; truncation before values; the finite extremes accepted; a row of another length |
| V04 | the real pinned file: 197 tables and 113 gains, 242,357,152 bytes; every weight packed again and every gain have the CRC-32 of the reference manifest, and each first row its recorded CRC-32; the directory alone gives `TensorTruncated` for the table of tokens. Ignored by a default test run; in the workflow of the real model on x86-64 and ARM64 |

The Python script runs in CI on both Linux runners and must reproduce the committed
record; its own test alters the record of the small model and the file, expects a refusal
for each part of each control, and puts a wrong value in each mirror to see the exact
check refuse it. It runs under Python 3.9 and 3.12, and reads each file once. The
validation record will hold deliberate faults put in the Rust code and in the script,
each part of a compound control removed alone, and the test that catches each.

V01 to V03 run in the default test run on x86-64, ARM64 and WASM32, and with the minimum
Rust version. The lines of the configuration, the words of the three slices of TG-004 and
the figures of the memory plan must not change: their fixtures must still be found word
for word.

The checks of the repository stay green: `check_bdd.py`, `check_oracle.py`,
`check_icm.py`, `check_layout.py`, formatting, Clippy, the WASM32 targets.

## Out of scope

- Anything computed with the weights: the product of a table by a row through these
  views, the block on one token, the output scores. They are the next slice, with the
  second writing of the product. This slice says what each view holds, weight by weight;
  a product follows from the weights.
- The row that receives a gain, and the working rows of a block, in the [memory plan](../../../docs/MEMORY.md):
  counted with the block that needs them.
- The tokenizer, the bounded cache of keys and values, the session and the sampler: the
  later slices of TG-005.
- Matrices stored in 32 or 16 bits, gains in 16 bits: the configuration already refuses
  such a file.
- A weight that is finite but unlikely: a scale of zero, a gain of the largest float. The
  reference runtime computes with them; so does the engine.
- A comparison with llama.cpp on the real model: TG-006.
- No change to the reader, to the operators, the positions, the attention, or to what
  the configuration and the memory plan read and refuse. One addition to the 1-bit view:
  a way, kept inside the crate, to build it over scales that were already walked.

## Dependencies

None added. Python 3.9 for the script, as for the others.
