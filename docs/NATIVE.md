# Native generation on ARM64

The [text command](CLI.md) and [generation benchmark](BENCHMARK.md) use
the same [request engine](../crates/tacosgpu-cli/src/engine/mod.rs).
Build the regular workspace binaries. No patched checkout, custom feature,
opt-in environment variable or model conversion is needed.

See the [OnePlus results](DEVICES.md#cpu-generation) for the measured
ARM64 configuration, process limit and Chrome comparison. The scalar
reference remains available for checking a change on the same input.

| Request | Selection |
|---|---|
| No option on AArch64 with detected NEON and at least two available CPUs | Four-row Q1 products, up to four total threads, bounded by the reported parallelism |
| No option on other hosts, unknown parallelism or one available CPU | Single-thread scalar reference |
| `--threads 1` | Force the single-thread scalar reference |
| `--threads 2`, `3` or `4` on native hosts | Request that many total threads with the portable four-row kernel, including the caller |
| CLI engine built for WebAssembly | Scalar, no helper threads. The [browser worker](WEB.md) has its own SIMD128 and scalar modules. |

The same selection applies to `Model::generate`, `Model::prepare` and
the explicit `*_with_threads` variants. Explicit requests can exceed
the number of CPUs available to the process. Use the actual counts in
the report. Native Rust accepts an optional count, where `None` selects
automatic dispatch. The raw `no_std` APIs retain their existing scalar
contract. An embedding can pass a [projection strategy](../crates/tacosgpu-core/src/block/projection.rs)
to `Greedy::new_with` and reuse it for `step_with`. No new crate is needed.

## A request

1. The loader verifies the file and constructs the checked views.
   One [session arena](MEMORY.md#native-buffer-budget) holds the cache,
   state, working and score rows.
2. Before evaluating the prompt, the scheduler starts at most three
   helpers. A failure to reserve helper rows or launch a worker closes
   any open queues and joins all started helpers before scalar prefill.
   A mid-request computation or I/O error ends the request. There is no
   automatic replay of a partially emitted answer.
3. For each of the 28 blocks, split the seven matrices into disjoint
   contiguous output ranges. Use the same scheme on the full output head.
   Each worker reads the original checked model through its borrowed
   `Q1Matrix` stripe. The [four-row kernel](PANELS.md) preserves ordered
   sums, including a scalar remainder. The caller computes the final stripe.
4. The [bounded queues](../crates/tacosgpu-cli/src/engine/jobs.rs) move
   scratch rows between the caller and each helper. One job at a time
   per helper. Only activations and results are copied. At four threads
   on pinned Bonsai, each helper reserves 6,144 input floats and 37,918
   output floats. The three pairs use 528,744 payload bytes in total,
   plus queues and a 256 KiB stack request per helper. This arithmetic
   excludes allocator overhead and is distinct from measured RSS.
5. The same helpers serve all tokens. Completion, an early stop or an
   error disconnects the queues. The request returns after all helpers
   have exited. There is no shared scheduler or cross-request state.

## Inspect the selected path

```bash
cargo build --release --locked --offline -p tacosgpu-cli -p tacosgpu-bench
python3 scripts/benchmark_generation.py --output artifacts/native-auto
python3 scripts/benchmark_generation.py --threads 1 --output artifacts/native-scalar
```

With the [Android setup](BENCHMARK.md#arm64-and-a01) and the model
environment variable set, use the public driver with a fresh output directory.

```bash
python3 scripts/benchmark_generation.py --adb --cap-4gb --profile comparison \
  --context 512 --max-new-tokens 128 --output artifacts/phone-default
python3 scripts/benchmark_generation.py --adb --cap-4gb --threads 4 \
  --prompt-id chat-with-system --output artifacts/phone-explicit
```

The driver does not pin CPU affinity. For a controlled OnePlus run,
the device-side equivalent after staging verified files is
`ulimit -v 3906250 && export TACOSGPU_CAP_4GB=1 && exec taskset f0 ./generation model 512 128`.
The hexadecimal mask selects CPUs 4 through 7 on the measured phone.
The cap limits virtual addresses, not installed RAM. Check thread count,
panel selection, helper counts and reported affinity before comparing.

## Correctness

The [core tests](../crates/tacosgpu-core/tests/projection.rs) exercise
a full small model, error ordering, cache state and the vocabulary head.
The [native tests](../crates/tacosgpu-cli/src/engine/tests.rs) compare
all 151,669 output rows for a synthetic matrix and cover partial startup,
worker exit and an interrupted consumer. The additional [pinned check](../crates/tacosgpu-cli/src/engine/pinned.rs)
runs separately from the benchmark.

```bash
cargo test --release --locked --offline -p tacosgpu-cli --lib -- --ignored --test-threads=1
```

For each of 128 decisions of the even-numbers fixture, hash the full
151,669-element score vector encoded as F32 little-endian bytes. Hash
the 128 raw 32-byte digests in order. The expected digest
`06c82f7428c4d50e19882aa506a8fa57f7d3e005fc5b8b4de490015d5160c081`
was recovered from the original [scalar and panel audit](../icm/runs/s3-arm-generation/03-validation.md)
and [helper reuse audit](../icm/runs/s3-thread-reuse/03-validation.md).
The output digest hashes space-separated decimal IDs without a newline.
It agrees with the earlier [independent replay](../icm/runs/s2-generation/03-validation.md).
This checks regression on a single trajectory. The model still skips
58 in that list. Keep the S13 numerical tolerance and broader A02, energy
and multi-device acceptance separate.
