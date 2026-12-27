# Matched four-thread Bonsai generation on the OnePlus

This experiment extends [the row sweep](../README.md) to compare the
[panel kernel](../../../docs/PANELS.md) with the scalar kernel for a whole
response. Production and the two public CLI binaries in the checkout
stay unchanged. The new comparison runs only in an exported source tree.

- [prepare.py](prepare.py) exports the pinned TG-008 tree, routes all
  seven block projections and the vocabulary head through the lab adapter
  and adds an optional score fingerprint to the generation worker.
- [four.rs](four.rs) splits each projection in the same four stripes
  for both kernels. Three scoped workers join the caller. The scalar tail
  of the four-row code always calls the unchanged scalar method. A test
  checks exact output words including the 151,669-row vocabulary tail.
- [run.py](run.py) launches the workers and enforces the paired protocol.
  [monitor.py](monitor.py) reads process and Android thermal counters.
- [summary.py](summary.py) verifies the packets against the logs, all 128
  prior scalar decisions and the score audit. [test_summary.py](test_summary.py)
  exercises the schedule, aggregation, sensor parser and incomplete inputs.

## Run

Use the verified model file, Python 3.11+, ADB, Git history and the NDK
linker settings from the [Android guide](../../../docs/BENCHMARK.md#arm64-and-a01).
These commands assume a OnePlus with CPUs 4 through 7 online. Run in Bash
from the repository root. Start in a cool state and keep USB connected.
All measurement artifacts go outside Git.

```bash
set -euo pipefail
lab=research/oneplus/pairs
tmp=$(mktemp -d)
export CARGO_TARGET_DIR="$tmp/target"
python3 "$lab/test_summary.py"
python3 "$lab/prepare.py" "$tmp/src"
(
  cd "$tmp/src"
  cargo test --locked --offline --release -p tacosgpu-core --lib q1::four
  cargo build --locked --offline --release --target aarch64-linux-android \
    -p tacosgpu-bench --bin generation
)
bin="$CARGO_TARGET_DIR/aarch64-linux-android/release/generation"
echo "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3  $TACOSGPU_BONSAI_GGUF" | sha256sum -c
test "$(adb -d shell -T getprop ro.product.model)" = CPH2747
d=$(adb -d shell -T 'umask 077; mktemp -d /data/local/tmp/tg008.XXXXXXXX')
[[ "$d" =~ ^/data/local/tmp/tg008\.[a-zA-Z0-9]{8}$ ]]
trap 'adb -d shell -T "cd $d && rm -f generation model && cd / && rmdir $d"' EXIT
adb -d push "$TACOSGPU_BONSAI_GGUF" "$d/model"
adb -d push "$bin" "$d/generation"
adb -d shell -T "cd $d && chmod 600 model && chmod 700 generation"
python3 "$lab/run.py" "$d" "$bin" "$tmp/data"
python3 "$lab/summary.py" "$tmp/data" > "$tmp/data/summary.json"
echo "$tmp/data"
```

## Interpretation

One process at a time, one pinned GGUF SHA, one binary. The same Q1_0
weights, greedy policy, 512-slot F32 KV and F32 activations are used.
The CPU mask is f0 (4–7), with no frequency lock. RLIMIT_AS is
4,000,000,000 bytes. It bounds virtual addresses. Resident peaks are
reported separately. Before each launch check available memory and
thermal status. The observer stops an active worker on a configuration
mismatch, thermal state 2 or above, less than 700 MB available, or
an elapsed time above 420 seconds. The summary requires all sampled
active thermal states to be zero.

The first three pairs are warm-ups. The first pair also hashes each
decision's 151,669 little-endian F32 scores with SHA-256. This audit is
outside the reported timing samples. All streams are checked against
the earlier [independent replay](../../../icm/runs/s2-generation/03-validation.md).
The benchmark's `valid_quality` remains null beyond the eight-ID fixture.
Matching this output reproduces its arithmetic mistake (missing 58).

Pairs 4 through 8 give five measured passes per mode. Scalar leads
three measured pairs. The order alternates to reduce drift. Compute the
median and median absolute deviation of each metric per mode. Report
the ratio of medians and the distribution of within-pair ratios.
Preserve slow measurements. A partial campaign is never a full result.

- `decode_tps` divides the 127 intervals by the elapsed seconds between
  the first and last emitted ID. The [core contract](../../../docs/GENERATION.md)
  feeds each winner through all blocks before returning it.
- `request_tps` divides all 128 IDs by the time from tokenization through
  the quota stop. `load_and_request_tps` includes the validated model load
  and buffer preparation as well. ADB setup and transfer are excluded.
- Each worker must execute 28 × 7 × (15 + 128) block products and 128
  full vocabulary products. All other work, including spawning and
  joining workers, is timed identically. No thread pool, GPU or second
  simultaneous generation. Input transport, observer time on the host
  and hardware power measurements are outside scope.
