// Optional local browser check. File URL, offline, local downloads only.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { chromium } = createRequire(import.meta.url)("playwright");
const url = pathToFileURL(resolve(process.argv[2] ?? "artifacts/TacosGPU.html")).href;
const file = process.env.TACOSGPU_BONSAI_GGUF;
assert.ok(file, "set TACOSGPU_BONSAI_GGUF");
const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  headless: process.env.HEADED !== "1",
  args: JSON.parse(process.env.CHROME_ARGS ?? "[]"),
});

try {
  const context = await browser.newContext({ offline: true });
  const requests = [];
  context.on("request", r => {
    if (r.url() !== url && !r.url().startsWith("blob:")) requests.push(r.url().split(":")[0]);
  });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.setDefaultTimeout(90000);
  await page.goto(url);
  assert.equal(await page.evaluate(() => navigator.onLine), false);
  const text = id => page.locator("#" + id).textContent();
  const run = async () => {
    await page.click("#run");
    await page.locator("#cancel").waitFor({ state: "hidden" });
    assert.equal(await text("status"), "Quota atteint");
  };

  async function download(format) {
    const [item] = await Promise.all([page.waitForEvent("download"), page.click("#" + format)]);
    assert.equal(item.suggestedFilename(), "TacosGPU." + format);
    const data = await readFile(await item.path(), "utf8");
    await item.delete();
    assert.doesNotMatch(data, /Hello|2, 4, 6, 8, 10,|\.gguf|NaN|Infinity|undefined/i);
    return data;
  }

  await page.click("summary");
  assert.ok(await page.isHidden("#results"));
  await page.setInputFiles("#file", {
    name: "short.gguf", mimeType: "application/octet-stream", buffer: Buffer.from("GGUF"),
  });
  assert.equal(await text("status"), "Fichier incompatible");
  assert.ok(await page.isDisabled("#run"));
  const chooser = page.waitForEvent("filechooser");
  await page.click("#open");
  await (await chooser).setFiles(file);
  await page.click("#hello");
  await run();
  assert.equal(await text("output"), ":");
  assert.equal(await text("rate"), "—");
  const one = JSON.parse(await download("json"));
  assert.equal(one.model_sha, "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3");
  assert.match(one.runtime_sha, /^[0-9a-f]{64}$/);
  assert.ok(one.model_load_ms > 0 && one.ttft_ms > 0);
  assert.equal(one.decode_tps, null);
  assert.equal(one.output_tokens, 1);
  assert.ok(await page.isHidden("#plot"));
  const backend = await text("engine");
  console.log(browser.version(), backend);
  if (process.env.REQUIRE_HARDWARE === "1") assert.equal(backend, "WebGPU + WASM");

  if (backend === "WebGPU + WASM") {
    const [worker] = page.workers();
    const adapter = await worker.evaluate(async () => {
      const device = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
      const { vendor, architecture, isFallbackAdapter } = device.info;
      return { vendor, architecture, isFallbackAdapter };
    });
    console.log(adapter);
    if (process.env.REQUIRE_HARDWARE === "1") assert.equal(adapter.isFallbackAdapter, false);
    if (process.env.VENDOR) assert.equal(adapter.vendor, process.env.VENDOR);

    await worker.evaluate(() => {
      self.observed = [];
      const post = self.postMessage.bind(self);
      self.postMessage = (data, ...rest) => {
        if (data.type === "token") self.observed.push(data.id);
        return post(data, ...rest);
      };
    });
    await page.click("#sequence");
    await run();
    const ids = await worker.evaluate(() => self.observed);
    assert.equal(ids.length, 128);
    assert.equal(createHash("sha256").update(ids.join(" ")).digest("hex"),
      "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4");
    assert.equal(await text("count"), "128 / 128 tokens");
    assert.equal(await text("reads"), "17");
    assert.notEqual(await text("rate"), "—");
    assert.notEqual(await text("latency"), "—");
    const r = JSON.parse(await download("json"));
    assert.equal(r.model_load_ms, null);
    assert.equal(r.backend, "webgpu");
    // The 143 tokens have 256 places, and not yet the 512 of the context: 360846312 bytes.
    assert.equal(r.gpu_reserved_bytes, 302126056);
    assert.equal(r.context_used, 143);
    assert.equal(r.prompt_tokens, 15);
    assert.equal(r.output_tokens, 128);
    assert.equal(r.stop, "limit");
    assert.ok(r.prefill_ms > 0 && r.prefill_ms <= r.ttft_ms);
    assert.equal(r.prefill_tps, 15000 / r.prefill_ms);
    const offsets = r.token_offsets_ms;
    assert.equal(offsets.length, 128);
    assert.equal(offsets[0], r.ttft_ms);
    assert.equal(r.decode_tps, 127000 / (offsets.at(-1) - r.ttft_ms));
    assert.ok(r.request_ms >= offsets.at(-1));
    const [keys, row, end] = (await download("csv")).split("\r\n");
    assert.equal(keys, Object.keys(r).join(","));
    assert.equal(end, "");
    assert.equal(row, Object.values(r).map(v => Array.isArray(v)
      ? '"' + JSON.stringify(v) + '"' : (v ?? "")).join(","));
    assert.ok(await page.isVisible("#plot"));
    assert.equal((await page.getAttribute("#curve", "points")).split(" ").length, 16);
    assert.equal(await text("lastSample"), "Token 128");
    assert.equal(await text("context"), "143 / 512");
    const viewport = page.viewportSize();
    await page.setViewportSize({ width: 375, height: 812 });
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await page.setViewportSize(viewport);

    // Repeated single-token input for context accounting, not language quality.
    await worker.evaluate(() => { self.observed = []; });
    await page.fill("#prompt", " a".repeat(128));
    await run();
    const long = JSON.parse(await download("json"));
    assert.equal(long.prompt_tokens, 128);
    assert.equal(long.context_used, 256);
    assert.equal(long.output_tokens, 128);
    assert.deepEqual(await worker.evaluate(() => self.observed), Array(128).fill(25));
    assert.equal(await text("context"), "256 / 512");
    if (process.env.ADAPTIVE_DEMO === "1") {
      const { workload } = await import("../gpu/tests/workload.mjs");
      const fixture = workload("384");
      const { shareByArchitecture } = await import("../../research/prefill/architecture.mjs");
      const byFamily = process.env.SHARE_KV === "architecture";
      const paired = byFamily && shareByArchitecture(adapter);
      const adaptive = !byFamily && adapter.isFallbackAdapter === false &&
        adapter.vendor === "intel" && adapter.architecture === "xe-lpg";
      const tuned = process.env.SHARE_KV === "calibrate";
      const nShared = (n,from) => from == null ? 0 : Math.min(128, Math.max(0,n+128-from));
      const mode = tuned ? "calibrated" : paired ? "architecture" : adaptive ? "adaptive" : "original";
      assert.equal(r.attention_mode, mode);
      assert.equal(r.shared_steps, tuned ? nShared(15,r.shared_from) : paired ? 128 : 0);
      assert.equal(r.scheduled_steps, 128);
      await worker.evaluate(() => { self.observed = []; });
      await page.click("#boundary");
      assert.equal(await page.inputValue("#prompt"), fixture.prompt);
      await run();
      const last = JSON.parse(await download("json"));
      if (tuned) {
        assert.ok(last.calibration_ms > 0 && last.calibration_ms === r.calibration_ms);
        assert.equal(last.shared_from,r.shared_from);
        assert.ok(last.shared_from===null || ([497,505].includes(last.shared_from) || (last.shared_from%32===1 && last.shared_from<=481)));
      }
      assert.equal(last.attention_mode, mode);
      assert.equal(last.shared_steps, tuned ? nShared(384,last.shared_from) : paired ? 128 : adaptive ? 31 : 0);
      assert.equal(last.scheduled_steps, 128);
      assert.equal(last.extra_pipeline_ms, r.extra_pipeline_ms);
      assert.equal(last.context_used, 512);
      const full = await worker.evaluate(() => self.observed);
      assert.equal(createHash("sha256").update(full.join(" ")).digest("hex"),fixture.digest);
      const label = tuned ? "Calibrage local" : paired ? "128 / 128" : adaptive ? "31 / 128" : "noyau d’origine";
      assert.ok((await text("note")).includes(label));
      console.log("Adaptive full-context replay", last.attention_mode, last.shared_steps);
    }
    // A request given up leaves the model on the card: the next one needs no loading.
    await page.click("#run");
    await page.click("#cancel");
    await page.locator("#cancel").waitFor({ state: "hidden" });
    assert.equal(await text("status"), "Arrêt demandé");
    assert.ok(await page.isHidden("#results"));
    assert.equal(await text("rate"), "—");
    assert.equal(page.workers()[0], worker);
    await page.click("#hello");
    await run();
    assert.equal(await text("output"), ":");
    assert.equal(JSON.parse(await download("json")).model_load_ms, null);
    console.log("15 and 128 input tokens, 128 IDs each, exports correct, same worker after an abort");

    // A budget under the plan is refused with its figures: the processor does not stand in.
    await page.selectOption("#budget", "134217728");
    await page.click("#hello");
    await page.click("#run");
    await page.locator("#cancel").waitFor({ state: "hidden" });
    assert.equal(await text("status"), "Erreur");
    assert.match(await text("note"), /gpu-budget-bytes.*360846312.*134217728/);
    assert.ok(await page.isHidden("#results"));
    console.log("a budget under the plan is refused, and nothing stands in");
  } else {
    assert.match(backend, /^WASM/);
    assert.match(one.backend, /^(scalar|simd)$/);
    assert.equal(one.gpu_reserved_bytes, null);
    assert.equal(one.attention_mode, undefined);
    assert.equal(one.activation_dtype, "float");
    console.log("without a card the processor stood in");
  }

  await page.selectOption("#budget", "402653184");
  await page.fill("#prompt", "1 ".repeat(512));
  await page.click("#run");
  await page.locator("#cancel").waitFor({ state: "hidden" });
  assert.equal(await text("status"), "Erreur");
  assert.ok(await page.isHidden("#results"));
  assert.deepEqual(errors, []);
  assert.deepEqual(requests, []);
  console.log("a prompt longer than the context is refused; no network, no companion file");
} finally {
  await browser.close();
}
