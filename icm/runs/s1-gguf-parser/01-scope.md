# TG-001 — bounded GGUF v3 reader

## Requirements and baseline

S1 / contributes to US-02 (metadata compatibility) and US-03 (GGUF parsing) in [PO](../../../docs/PO.md); [G01/G02](../../../features/roadmap.feature).
Baseline `5c45f09`, [green CI](https://github.com/jeremienunez/tacosGPU/actions/runs/51383659847).
Q1Matrix already reads the actual GGML Q1_0 tensor payload but does not parse a file.

## Inputs

- [q1.rs](../../../crates/tacosgpu-core/src/q1.rs), [lib.rs](../../../crates/tacosgpu-core/src/lib.rs),
  [FORMAT.md](../../../docs/FORMAT.md) and [memory.rs](../../../crates/tacosgpu-core/src/memory/ledger.rs), since moved to `memory/ledger.rs`.
- [Rust BDD tests](../../../crates/tacosgpu-core/tests/bdd.rs), [roadmap](../../../features/roadmap.feature),
  [BDD matrix](../../../docs/BDD.md), [engineering rules](../../_shared/engineering.md).
- GGUF format and GGML quantization references in [PO](../../../docs/PO.md);
  verify against pinned upstream revisions before implementation.

## Scope

Borrow immutable bytes; validate GGUF v3 little-endian header, counts, metadata,
tensor shapes (rank 1–4), types, alignment and checked ranges. Select a named
tensor's validated payload without copying model weights. Document supported
metadata/tensor types, explicit resource limits (including array counts and
validation complexity) and deterministic errors. Keep core dependency-free
and no_std; bounded scratch, if needed, belongs to the caller. Prefer a
deliberately restricted supported subset over silently accepting unknown types.

Q1_0 (GGML type 41): 128 weights per block, 18 bytes (LE FP16 scale + 16 sign bytes).
Use the existing Q1Matrix; calculate F32/F16 payload sizes separately.
Expose validated metadata and total tensor bytes for a later dry-run memory plan;
network/upload integration of US-02 is outside this slice.
Keep logical quantization block boundaries and tensor ordering consistent with
the pinned upstream format.

## Expected tests

| Given | When | Then |
|---|---|---|
| Minimal valid GGUF v3 fixture, correct metadata, aligned Q1_0 payload | Resolve by name | Borrow the exact range and produce the independent golden projection |
| Valid small F32/F16 directory | Resolve typed tensors | Exact byte ranges, no copies or type confusion |
| Every truncated prefix of a small valid fixture | Parse | Stable error; no panic or out-of-bounds read |
| Huge counts/lengths/dimensions, offset addition or products overflow | Parse | Reject before unbounded work/allocation |
| Invalid UTF-8, duplicate metadata keys/names, illegal rank or alignment | Parse | Explicit rejection |
| Overlapping/out-of-file/unaligned ranges and unknown quantization types | Parse | Explicit rejection, no silently coerced tensor |
| Bad magic, unsupported version, invalid metadata type | Parse | Explicit rejection |

Add stable scenario IDs for synthetic cases and independent expected data.
G02 can be implemented when full stated hostile-file acceptance is covered;
G01 stays planned until the pinned actual model satisfies its requirement.

## Out of scope and dependencies

No tokenizer, transformer inference, NEON, WebGPU, mmap/OS abstraction,
shipping model weights or claimed performance gain. Actual model G01 is TG-002;
license, artifact checksum and reference runtime revision must be pinned first.
Synthetic work may proceed now. Future model compatibility beyond the supported
types remains explicit.

## Acceptance

- Public reader API and documented limits; synthetically verified borrowed
  ranges, independent Q1 projection and F32/F16 size math.
- Deterministic adversarial tests, bounded work and explicit errors.
- Registry/oracle pass; Rust tests and release builds on native x86-64/ARM64;
  core WASM32 compilation, and any target-specific requirements in validation.
- Status distinguishes implementation from real-model loading and records
  all missing evidence.
