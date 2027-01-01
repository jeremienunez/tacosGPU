import assert from "node:assert/strict";
import { test } from "node:test";
import { measurements, samples, csv } from "../standalone/measurements.mjs";

const options = {
  backend: "webgpu", context: 512, maxNewTokens: 128, loadMs: 200, prefillStart: 10, input: 15,
  account: { card: { bytes: 360846312 }, settings: [{ name: "steps", origin: "given", value: "8" },
    { name: "activation", origin: "given", value: "int8" }, { name: "kv-format", origin: "given", value: "f16" }] },
  offsets: [40, ...Array(8).fill(80), 100], stop: "eos", totalMs: 150,
  modelSha: "a".repeat(64), runtimeSha: "b".repeat(64), gitSha: "c".repeat(40),
};

test("page latency excludes load, prefill starts after setup, decode spans N-1 intervals", () => {
  const r = measurements(options);
  // The context reported is the one that the module took, never a number of the report.
  assert.equal(r.context, 512);
  assert.equal(measurements({ ...options, context: 1024 }).context, 1024);
  assert.equal(r.model_load_ms, 200);
  assert.equal(r.ttft_ms, 40);
  assert.equal(r.prefill_ms, 30);
  assert.equal(r.prefill_tps, 500);
  assert.equal(r.decode_tps, 150);
  assert.equal(r.request_ms, 150);
  assert.equal(r.context_used, 25);
  assert.equal(r.output_tokens, 10);
  assert.equal(r.max_new_tokens, 128);
  assert.equal(r.stop, "eos");
  assert.equal(r.gpu_reserved_bytes, 360846312);
  assert.equal(r.rss_peak_bytes, null);
  assert.deepEqual([r.activation_dtype, r.kv_dtype, r.gpu_batch], ["int8", "f16", 8]);
  assert.deepEqual(samples(r), [[9, 200], [10, 150]]);
});

test("no fabricated first token, rate or GPU memory on WASM and early EOS", () => {
  const base = { ...options, backend: "simd", fallback: "SoftwareCard", account: { settings: [] }, loadMs: null };
  const eos = measurements({ ...base, offsets: [] });
  assert.equal(eos.fallback, "SoftwareCard");
  assert.deepEqual([eos.activation_dtype, eos.kv_dtype, eos.gpu_batch], ["float", "f32", null]);
  assert.equal(eos.gpu_reserved_bytes, null);
  assert.equal(eos.model_load_ms, null);
  assert.equal(eos.context_used, 15);
  for (const key of ["ttft_ms", "prefill_ms", "prefill_tps", "decode_tps"]) assert.equal(eos[key], null);
  assert.deepEqual(samples(eos), []);
  const one = measurements({ ...base, offsets: [40], stop: "limit", maxNewTokens: 1 });
  assert.equal(one.ttft_ms, 40);
  assert.equal(one.decode_tps, null);
  assert.deepEqual(samples(one), []);
  const tied = measurements({ ...base, offsets: [10, 10] });
  assert.equal(tied.prefill_tps, null);
  assert.equal(tied.decode_tps, null);
  assert.deepEqual(samples(tied), []);
  assert.equal(measurements({ ...base, prefillStart: undefined }).prefill_tps, null);
});

test("complete context and final partial group contribute exactly once", () => {
  const offsets = Array.from({ length: 128 }, (_, i) => 50 + 10 * i);
  const r = measurements({ ...options, input: 384, offsets, stop: "limit", totalMs: 1330 });
  assert.equal(r.context_used, 512);
  assert.equal(samples(r).length, 16);
  assert.deepEqual(samples(r).at(-1), [128, 100]);
  const full = measurements({ ...options, offsets: offsets.slice(0, 9) });
  assert.deepEqual(samples(full), [[9, 100]]);
});

test("JSON and CSV carry only performance data and retain unrounded values", () => {
  const secret = "PRIVATE_CONTENT";
  const r = measurements({ ...options, text: secret, prompt: secret, filename: secret, ids: [secret],
    account: { ...options.account, extra: secret } });
  assert.doesNotMatch(JSON.stringify(r), /PRIVATE_CONTENT/);
  const lines = csv(r).split("\r\n");
  assert.equal(lines.length, 3);
  assert.equal(lines[0], Object.keys(r).join(","));
  assert.equal(lines[2], "");
  assert.doesNotMatch(lines[1], /PRIVATE_CONTENT|NaN|Infinity|undefined|null/);
  assert.ok(lines[1].endsWith(',"[40,80,80,80,80,80,80,80,80,100]"'));
  assert.ok(lines[1].includes(",500,150,"));
});

test("the optional page reports a fixed architecture decision without calibration", async t => {
  const { reportAttention } = await import("../standalone/attention.mjs");
  const note = {};
  globalThis.document = { getElementById: () => note };
  t.after(() => { delete globalThis.document; });
  const gpu = { attentionMode: "architecture", heads: 10, sharedSteps: 10, extraPipelineMs: 2 };
  const report = reportAttention({ ...options, gpu });
  assert.equal(report.attention_mode, "architecture");
  assert.equal(report.shared_steps, 10);
  assert.equal(report.scheduled_steps, 10);
  assert.equal(report.extra_pipeline_ms, 2);
  assert.equal(report.calibration_ms, undefined);
  assert.match(note.textContent, /10 \/ 10/);
  assert.doesNotMatch(note.textContent, /Intel|calibrage/i);
  reportAttention({ ...options, gpu: { ...gpu, attentionMode: "original", sharedSteps: 0 } });
  assert.match(note.textContent, /noyau d’origine/);
  assert.doesNotMatch(note.textContent, /Intel/);
});
