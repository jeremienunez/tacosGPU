# Paired OnePlus trial · helper lifetime

This uses the [same four-row projection](../../../docs/PANELS.md) and
the [same generation workload](../pairs/README.md) for both modes.
[compare.py](compare.py) schedules, checks and summarizes trials.
[test_compare.py](test_compare.py) tests the alternating order, counts,
warm-up exclusions, incomplete runs and direction of the ratios.

Build the [isolated worker](../reuse/README.md#build-from-the-repository-root)
first. From the repository root continue in the same Bash session, with
`tmp` and `bin` from that build. Use a single authorized USB OnePlus with
logical CPUs 4–7 available and the verified TACOSGPU_BONSAI_GGUF file.

```bash
set -euo pipefail
runner=research/oneplus/reuse-run
python3 research/oneplus/pairs/test_summary.py
python3 "$runner/test_compare.py"
echo "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3  $TACOSGPU_BONSAI_GGUF" | sha256sum -c
test "$(adb -d shell -T getprop ro.product.model)" = CPH2747
d=$(adb -d shell -T 'umask 077; mktemp -d /data/local/tmp/tg008.XXXXXXXX')
[[ "$d" =~ ^/data/local/tmp/tg008\.[a-zA-Z0-9]{8}$ ]]
trap 'adb -d shell -T "cd $d && rm -f generation model && cd / && rmdir $d"' EXIT
adb -d push "$TACOSGPU_BONSAI_GGUF" "$d/model"
adb -d push "$bin" "$d/generation"
adb -d shell -T "cd $d && chmod 600 model && chmod 700 generation"
python3 "$runner/compare.py" "$tmp/data" --remote "$d" --binary "$bin"
python3 "$runner/compare.py" "$tmp/data" > "$tmp/summary.json"
echo "$tmp"
```

Every process handles one sequence of 15 prompt IDs and 128 generated IDs.
The caller computes one stripe. The original panel4 schedule creates and
joins three helpers for each of the 28,028 block and 128 head projections.
The pool creates three helpers during load, moves reusable rows over
bounded queues, and closes and joins all three before request completion.
The timings include the scheduling costs. The verified model remains
borrowed. Only the lab worker selected by the command changes.

Use the five measured pairs. The first three pairs are warm-ups, including
one with a complete score fingerprint check. Each trial records the 4 GB
virtual address ceiling, CPU set, observed peak thread count, lifecycle
counts and ID sequence. The offline check requires every worker to exit
cleanly and the final counts to match the trace. Both modes must agree
with the prior 128-ID replay. The ordinary eight-ID reference cannot
validate the whole suffix, so the raw packet's valid_quality stays null.
The verification covers numerical fidelity to the measured model. The
list itself still omits 58.

The historical 1.627318 tok/s is a useful scale. Use the same-binary
paired control to estimate the benefit of changing the thread schedule.
Its comparison also includes the cost of copying input and result rows
and synchronization. Compare the median steady decode rate, then request
throughput with and without load. The individual paired ratios expose
variation from run order, thermal changes and OS scheduling.
