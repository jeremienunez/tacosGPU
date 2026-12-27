# Response-scoped projection helpers

A laboratory comparison with the [existing four-row control](../pairs/README.md).
Each new process runs one greedy response. Both modes use three helper
threads plus the caller, the same partition, direct panel calls and scalar
tails. Production sources in the checkout stay unchanged.

- [prepare.py](prepare.py) extends the previous export at `f60b74e` with
  the lab adapter and timing boundaries.
- [four.rs](four.rs) holds the one-shot scoped control, counts and dispatch.
- [lifetime.rs](lifetime.rs) owns startup, disconnect and joining.
- [jobs.rs](jobs.rs) moves bounded work and results between threads.
- [tests.rs](tests.rs) checks correctness and cleanup on synthetic rows.
- [compare.py](../reuse-run/compare.py) drives the matched device series.

## Build from the repository root

Use the [Android linker setup](../../../docs/BENCHMARK.md#arm64-and-a01)
and an external directory. The archive requires the original Git history.

```bash
set -euo pipefail
tmp=$(mktemp -d)
export CARGO_TARGET_DIR="$tmp/target"
python3 research/oneplus/reuse/prepare.py "$tmp/src"
(
  cd "$tmp/src"
  cargo test --release --locked --offline -p tacosgpu-core --lib q1::four
  cargo build --release --locked --offline --target aarch64-linux-android \
    -p tacosgpu-bench --bin generation
)
bin="$CARGO_TARGET_DIR/aarch64-linux-android/release/generation"
```

The one executable accepts `TG_KERNEL=panel4` or `TG_KERNEL=pool`. Keep
`TG_SCORE_AUDIT` unset for all measured passes. A successful worker
prints the ordinary generation JSON on stdout and streams the usual IDs
on stderr. Immediately before the final projection counts it prints
`workers <created> <joined>` for all helper threads. For 15+128 IDs
expect `workers 84468 84468` for panel4 and `workers 3 3` for pool.

## Cost and safety

Each pool helper holds its own 6,144-value activation buffer and output
capacity for 37,918 floats, sufficient for a quarter of the vocabulary.
The three pairs reserve 528,744 payload bytes in total. Each worker also
has a 256 KiB stack request, queue and thread overhead. Only activation
and result rows are copied. The verified model stays live in the enclosing
scope. The caller computes numeric offsets of its borrowed matrices and
checks the file range. Helpers index ordinary slices and never reconstruct
pointers. No unsafe code or external dependency is used.

Each of the three workers owns one receiving endpoint and one reply
endpoint. At most one job is in flight per worker. The caller computes
the last stripe locally, drains all replies and reuses the returned buffers.
Closing the caller's ports lets each worker exit even on error. A drop
guard disconnects on unwind before the outer scoped join. A worker
failure prevents a valid result. The launch phase is in `load_ms`.
The shutdown and joins are in `request_ms`, after the final ID and stop
decision and outside the steady decoding window. Timed input, computation
and transport between threads include the extra row copies.
