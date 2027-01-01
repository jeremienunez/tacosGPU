# Bonsai generation benchmark · TG-007

Use Python 3.11+, Git, Cargo and the [pinned GGUF](MODEL.md). Run from
the repository root. The [driver](../scripts/benchmark_generation.py) builds
the release [worker](../crates/tacosgpu-bench/src/bin/generation/main.rs) offline.
Each trial runs the [native CPU engine](NATIVE.md) in a fresh process. The default
kernel benchmark and the text CLI keep their existing commands.

[Recorded measurements](DEVICES.md) separate process RSS, linear memory
and explicit GPU buffers. For cross-engine work, retain input and output
IDs, context, stop, precision and the timing boundary. The [shared 15-ID reference](../research/baseline/README.md)
uses the earlier Adreno campaigns. The 128/384-ID fixed KV runs are
different workloads. Run `python3 research/baseline/summary.py` from
the root to recheck the archived medians without a phone.
The [larger model timings](../research/scaling/README.md#desktop-controls)
belong to external inference engines. The commands below target 1.7B.

## Linux

```sh
bash scripts/fetch_pinned_model.sh "$HOME/tacosgpu-models"
export TACOSGPU_BONSAI_GGUF="$HOME/tacosgpu-models/Bonsai-1.7B-Q1_0.gguf"
python3 scripts/benchmark_generation.py --output artifacts/list --cap-4gb
python3 scripts/benchmark_generation.py --output artifacts/chat --cap-4gb \
  --prompt-id chat-with-system
python3 scripts/benchmark_generation.py --output artifacts/comparison --cap-4gb \
  --profile comparison --prompt-id code --max-new-tokens 3 --cold-file
```

Choose a **new** directory per campaign. The worker validates size and SHA-256
before inference. The driver accepts only [public fixtures](../fixtures/bonsai-1.7b/):
`even-numbers` (default, 15 input IDs), `chat-with-system` (33) and `code` (8).
Linux uses `prlimit` for the optional cap. `--cold-file` requests eviction of
the single local model with POSIX_FADV_DONTNEED before the first run. It fails
unless `fincore` confirms zero resident bytes. Use a private copy if others use
the same file. No system cache reset. Without this flag normal caching applies.

## ARM64 and A01

On a physical **4 GB ARM64 Linux** target use the Linux commands directly.
For an Android rehearsal, connect one USB phone with authorized debugging.
On a Linux x86-64 build host set ANDROID_NDK_HOME to an installed NDK (r29
tested). The commands use Android API 28 or later.

```sh
adb -d get-state
rustup target add aarch64-linux-android
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android28-clang"
python3 scripts/benchmark_generation.py --adb --cap-4gb --context 512 \
  --max-new-tokens 128 --output artifacts/phone-list
python3 scripts/benchmark_generation.py --adb --cap-4gb --context 512 \
  --max-new-tokens 128 --prompt-id chat-with-system --output artifacts/phone-chat
```

The driver checks the model before transfer, stages the worker and fixture
files in a unique directory under /data/local/tmp, then removes them on normal
exit and handled failures. Keep USB connected. No root, APK or network service.
`--cap-4gb` sets RLIMIT_AS to **4,000,000,000 bytes** (3,906,250 KiB) and
the worker verifies its own /proc/self/limits before loading. This ceiling
includes virtual mappings. It neither reserves RAM nor reproduces the OS,
memory pressure or cooling of a physical 4 GB device. Keep actual RAM,
process peak RSS and the imposed limit separate in [A01](../features/roadmap.feature).

For A01 retain the device, OS, compiler, model and binary hashes, prompt ID,
all streamed IDs, stop, memory, temperatures and timings. Record power,
ambient conditions, battery and competing workloads when known. Run the
[logit checks](LOGITS.md) on the target and review task quality separately.
Keep results local. A capacity rehearsal alone cannot close A01.

## Timing and reports

- `--threads 1` forces the scalar reference. With no override, eligible
  ARM64 devices select up to four total threads. The `requested_threads`
  field is null for automatic selection. `threads` and `kernel_variant`
  describe the executed request. Always compare those values. An explicit
  request that fell back to scalar cannot produce a comparison summary.
- `helpers_created` and `helpers_joined` count successful launches and
  joins, including partial startup. `block_projections` counts 196 products
  per prompt or emitted ID. `head_projections` counts one per generated ID
  plus the terminal EOS decision if present. No EOS enters the cache.
- `request_tps` divides emitted IDs by request time, including setup
  and teardown. `load_and_request_tps` also includes model load. The
  exported lab binaries retain their original packet format.

- `--context` defaults to 512 and `--max-new-tokens` to 128. Nothing here bounds
  them: the model file gives the longest context, and the worker refuses a longer
  one. Require room for the whole prompt plus quota. The CLI remains free to stop
  at a full context. The benchmark refuses that truncated workload.
- One monotonic clock on the target. `load_ms` covers file read, pin check,
  GGUF, tokenizer, weights and session allocation. Build, transfer and input
  transport are outside the clock. `file_cache_bytes_before` is read on Linux
  when possible. Only a verified empty or fully resident cache fills
  `cold_load_ms` or `warm_load_ms` respectively. Android leaves both unknown.
- `ttft_ms` starts with the loaded request, includes tokenization, helper setup, prefill and
  the first greedy step, and ends when the first ID is available.
  `load_to_first_ms` adds load. No ID means no TTFT. `prefill_tps` divides
  input IDs by time inside Greedy initialization, excluding tokenization
  and the helper startup interval (`setup_ms`).
- IDs stream to stderr. The [greedy step](GENERATION.md) advances the chosen
  ID before returning it. For N emitted IDs, `decode_tps` is (N−1) divided
  by seconds from first to last ID. `ms_per_token` is the mean interval.
  Earlier trace writes are within this window. Stop handling, including an
  EOS decision, is outside it. EOS is never an emitted ID. Fewer than two
  IDs or zero elapsed time give no rate. `request_ms` includes the stop and worker joins.
- `rss_peak_bytes` is VmHWM × 1024 from /proc/self/status after the last step.
  Temperature is sampled before and after each trial. Android reads battery
  tenths of a degree from dumpsys. Linux reads a named CPU/SoC thermal zone
  in millidegrees. Both export °C and the source. Neither is a thermal peak.
  Unobserved measurements, GPU memory and energy stay null (empty CSV cell).
- `runs.json` and `runs.csv` contain the same rows. The CSV encodes output
  IDs as a JSON list. The driver records a failed trial and exits nonzero
  on process, timing or reference failure. Setup failures can precede any trial.
  Never aggregate partial data. No prompts, serial numbers or weight paths
  in the exports.
- `once` runs one fresh process. `comparison` records a first load, three
  warm-ups and five measured reloads. Only those five enter `summary.json`
  (median and median absolute deviation, no p95). Different IDs or stops
  invalidate the series. Use identical devices, input, cache state, precision,
  builds and quality for comparisons. `sustained` starts repeated independent
  trials for 30 minutes and lets the last finish. It includes reloads and
  remains separate from the comparison profile and T01.

## Verify the choices

`valid_quality` covers the recorded continuation only. The reference ends
after eight list IDs or three code IDs. A matching prefix followed by an
unverified suffix gives null. A mismatch gives false. The chat case checks
ID 10331 followed by EOS when the quota permits it.

For the longer list, replay every observed choice **after timing**, on the
host. Use the same GGUF. The command below assumes the default 128-ID
list reached its quota. Pass `eos` instead of `limit` for early EOS.

```sh
python3 -c 'import json,sys; print(*json.load(open(sys.argv[1]))[0]["output_ids"])' \
  artifacts/phone-list/runs.json | \
  cargo run --release --locked --offline -p tacosgpu-bench --example verify_choices -- \
    even-numbers limit 128
```

The [replay](../crates/tacosgpu-bench/examples/verify_choices.rs) evaluates
the recorded prefix with the independent [S13 F32 oracle](LOGITS.md).
It compares all greedy winners, including any EOS decision, and reports
zero-based differences. It holds up to 288 score rows on the host. A
separate `even_sequence_prefix` check decodes the actual tokens and tests
the expected ascending list, allowing a partial last number. A wrong list
can agree with every model choice. This check covers neither distributional
quality on a corpus nor the full mobile logits. Keep S13 as a separate test.

## Profile block zero at 32 and 512 tokens

With the same verified model in TACOSGPU_BONSAI_GGUF, run on one host.

```sh
cargo build --release --locked --offline -p tacosgpu-bench --bin profile
mkdir -p artifacts/profile
for n in 32 512; do
  "${CARGO_TARGET_DIR:-target}/release/profile" "$n" > "artifacts/profile/profile-$n.json" || break
done
python3 scripts/profile_summary.py artifacts/profile/profile-32.json \
  artifacts/profile/profile-512.json > artifacts/profile/summary.csv
```

The [worker](../crates/tacosgpu-bench/src/bin/profile/main.rs) cycles
the 15 pinned even-numbers input IDs. Both prefixes therefore end with
the same input ID. It runs the whole prefix through production block zero
and independently times the last token's operators on that same K/V
history. Every replay replaces the current K/V rows and scratch with
NaNs before recomputing them. It must reproduce every finite state, key
and value word for the last token, including signed zeros.

Three warm-ups precede five measured replays. The [CSV](../scripts/profile_summary.py)
summarizes nanoseconds by median and median absolute deviation. The
projections row sums seven calls per replay before taking the median.
Attention includes the grouped attention operator's validation, softmax
and value mix. Other operators, model setup, prefill of the prefix and
verification are outside these time intervals.

The K/V, state, working and verification byte counts cover the lengths
of live F32 rows in this experiment. Each endpoint has a separate process
peak RSS when VmHWM is available. The [measurements](../icm/runs/s2-profiling/03-validation.md)
are specific to this block and host. Check the same CPU, affinity, OS,
compiler, model and inputs before comparing builds. No model-wide
throughput or gain can be inferred from this profile.
