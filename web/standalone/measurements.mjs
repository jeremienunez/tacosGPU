// All times are page-clock milliseconds relative to generate(), except model load.
function rate(tokens, ms) {
  return tokens > 0 && ms > 0 ? (tokens * 1000) / ms : null;
}

export function decodeRate(offsets, count = offsets.length) {
  return rate(count - 1, offsets[count - 1] - offsets[0]);
}

// What held for a setting of the engine, by its name.
const held = (account, name) => account?.settings.find((one) => one.name === name)?.value ?? null;

// Only counts, timings and known runtime metadata cross the export boundary.
export function measurements({
  modelSha, runtimeSha, gitSha, backend, fallback, account, context, maxNewTokens, loadMs,
  input, prefillStart, offsets, stop, totalMs,
}) {
  const prefill = offsets[0] - prefillStart;
  const steps = held(account, "steps");
  return {
    model_sha: modelSha,
    runtime_sha: runtimeSha,
    git_sha: gitSha,
    backend,
    fallback: fallback ?? null,
    activation_dtype: held(account, "activation") ?? "float",
    kv_dtype: held(account, "kv-format") ?? "f32",
    sampling: "greedy",
    context,
    context_used: input + offsets.length,
    prompt_tokens: input,
    max_new_tokens: maxNewTokens,
    output_tokens: offsets.length,
    stop,
    model_load_ms: loadMs,
    request_ms: totalMs,
    ttft_ms: offsets[0] ?? null,
    prefill_ms: prefill > 0 ? prefill : null,
    prefill_tps: rate(input, prefill),
    decode_tps: decodeRate(offsets),
    gpu_reserved_bytes: account?.card?.bytes ?? null,
    rss_peak_bytes: null,
    gpu_alloc_peak_bytes: null,
    // The tokens of one submission, `steps`, and not the setting `batch`: kept reports have this name.
    gpu_batch: steps && Number(steps),
    token_offsets_ms: offsets,
  };
}

// The first ID arrives alone. Sample cumulative rates at subsequent readback
// boundaries, including a partial last group. Never time adjacent IDs in a burst.
export function samples({ token_offsets_ms: offsets, gpu_batch: batch }) {
  const points = [];
  for (let n = 2; n <= offsets.length; n++) {
    if (n !== offsets.length && (n - 1) % (batch ?? 1)) continue;
    const value = decodeRate(offsets, n);
    if (value !== null) points.push([n, value]);
  }
  return points;
}

export function csv(report) {
  const fields = Object.values(report).map((value) => {
    if (value == null) return "";
    const s = Array.isArray(value) ? JSON.stringify(value) : String(value);
    return /[",\r\n]/.test(s) ? '"' + s.replaceAll('"', '""') + '"' : s;
  });
  return Object.keys(report).join(",") + "\r\n" + fields.join(",") + "\r\n";
}
