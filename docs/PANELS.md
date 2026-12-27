# Four-row Q1_0 projection · TG-008 experiment

The [opt-in kernel](../crates/tacosgpu-core/src/q1_panel.rs)
`Q1Matrix::gemv_f32_panel4` consumes the [existing layout](FORMAT.md#interleaved-ggml-q1_0-payload).
It loads one activation and uses it for four rows. Each row has its own
binary16 gain and sign bits. Starting from the negated gain, a set bit
flips the F32 sign by XOR. No zero test or positive-gain assumption.
Each row accumulates F32 products into a separate F64 sum, in the same
column order as `gemv_f32`. The final conversion and finite checks follow
the scalar contract. One to three remaining rows use the scalar method.

No matrix copy, scratch allocation, unsafe block or additional dependency.
The compiler emitted NEON for the measured AArch64 binary. The native implementation
uses no optional target features. Other compilers can generate different
code. The [browser worker](WEB.md) also has a wasm32 SIMD128 build
with explicit vector instructions. The [native engine](NATIVE.md) now selects this kernel automatically on eligible ARM64 devices.

## Measure

The optional `--compare-panels` switch extends the
[profile command](BENCHMARK.md#profile-block-zero-at-32-and-512-tokens).
It interleaves scalar and panel replays of the same last token. The first
pair starts with scalar, and the leading kernel alternates after each
pair. Three warm-up pairs precede five measured pairs. Every replay must
match the production block's finite state and new K/V words exactly.
A failed replay produces no report. The regular scalar fields remain in
the JSON, with paired samples under `panel4`. Mixing paired and unpaired
reports is refused. The last three CSV fields give the panel median,
median absolute deviation and the scalar-to-panel median ratio.

Use the verified model and Android NDK settings from the
[USB guide](BENCHMARK.md#arm64-and-a01). This example pins one worker
to logical CPU 7 on the OnePlus. Select an available core on other devices
and keep it fixed. Run from the repository root with Bash.

```bash
set -euo pipefail
cargo build --locked --offline --release -p tacosgpu-bench --bin profile \
  --target aarch64-linux-android
bin="${CARGO_TARGET_DIR:-target}/aarch64-linux-android/release/profile"
echo "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3  $TACOSGPU_BONSAI_GGUF" | sha256sum -c
out=$(mktemp -d)
d=$(adb -d shell -T 'umask 077; mktemp -d /data/local/tmp/tg008.XXXXXXXX')
[[ "$d" =~ ^/data/local/tmp/tg008\.[a-zA-Z0-9]{8}$ ]]
trap 'adb -d shell -T "cd $d && rm -f profile model && cd / && rmdir $d"' EXIT
adb -d push "$bin" "$d/profile"
adb -d push "$TACOSGPU_BONSAI_GGUF" "$d/model"
adb -d shell -T "cd $d && chmod 700 profile && chmod 600 model"
for n in 32 512; do
  adb -d shell -T "cd $d && ulimit -v 3906250 && export TACOSGPU_BONSAI_GGUF=$d/model && exec taskset 80 ./profile $n --compare-panels" > "$out/profile-$n.json"
done
python3 scripts/profile_summary.py "$out/profile-32.json" "$out/profile-512.json" > "$out/summary.csv"
echo "$out"
```

Record CPU affinity, /proc/PID/limits, peak RSS, battery and thermal state
as in the [validation record](../icm/runs/s3-arm-panels/03-validation.md).
The 4 GB ceiling bounds virtual addresses. The pair shares one process
memory peak. For each replay, sum the seven projection durations first.
The scalar median divided by the panel median was 3.95 at 32 visible
tokens and 3.94 at 512 on the tested phone. Neither the attention operator nor
model-wide generation speed is covered by this ratio. [A02](../features/roadmap.feature)
requires separate comparisons with llama.cpp, thread counts and sustained
workloads before any shipping decision.

## Four-thread generation

The [full model experiment](../research/oneplus/pairs/README.md) uses a
separate matched scalar baseline for the same four-thread schedule. The
[completed results](../icm/runs/s3-arm-generation/03-validation.md#completed-five-pairs-after-reconnect)
give 0.702 and 1.627 decode tok/s for a 15-ID prompt and 128 generated
IDs on the OnePlus. The 2.32 ratio includes all 28 blocks, the output head
and scheduling. It must not be multiplied by the single-block ratio.
