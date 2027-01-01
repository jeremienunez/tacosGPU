// Desktop Chrome. No model file or request text goes to the test server.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const bundle = resolve(process.argv[2] ?? "artifacts/web");
const model = process.env.TACOSGPU_BONSAI_GGUF;
const lab = process.env.PREFILL_LAB === "1";
assert.ok(model, "set TACOSGPU_BONSAI_GGUF");
const fixture = new URL("../../../fixtures/bonsai-1.7b/", import.meta.url);
const { prompts } = JSON.parse(await readFile(new URL("prompts.json", fixture), "utf8"));
const reference = await readFile(new URL("reference_outputs.tsv", fixture), "utf8");
const prompt = name => prompts.find(p => p.name === name).text;
const ids = name => reference.split("\n").find(r => r.startsWith("added\t" + name + "\t"))
  .split("\t")[4].split(" ").map(Number);
const files = ["/index.mjs", "/worker.mjs", "/simd.wasm", "/scalar.wasm", "/webgpu.wasm",
  "/gpu/device.mjs", "/gpu/generation.mjs", "/gpu/graph.mjs", "/gpu/tables.mjs",
  "/gpu/products.wgsl", "/gpu/state.wgsl"];
const server = createServer(async (req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html");
    return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (files.includes(req.url)) {
    res.setHeader("Content-Type", req.url.endsWith(".mjs") ? "text/javascript" : "application/octet-stream");
    try {
      return res.end(await readFile(bundle + req.url));
    } catch { /* missing build */ }
  }
  res.writeHead(404).end();
});
const browser = await chromium.launch({
  headless: process.env.HEADED !== "1",
  executablePath: process.env.CHROME,
  args: JSON.parse(process.env.CHROME_ARGS ?? "[]"),
});
try {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const page = await browser.newPage();
  const requests = [];
  page.on("request", r => requests.push(new URL(r.url()).pathname));
  page.on("console", m => console.log(m.text()));
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.setInputFiles("input", model);
  const loaded = await page.evaluate(async precision => {
    window.precision = precision;
    window.api = await import("./index.mjs");
    window.file = document.querySelector("input").files[0];
    window.openModel = async gpuBudgetBytes => {
      // The context of the kernels: the module writes no default, and this variant holds no other.
      window.engine = await api.loadBonsai(file,
        { backend: "webgpu", gpuBudgetBytes, precision: window.precision, context: 512 });
      return { backend: engine.backend, fallback: engine.fallback };
    };
    return openModel(360846312);
  }, process.env.PRECISION ?? 'int8');
  console.log("Chrome", browser.version(), loaded);
  assert.equal(loaded.backend, "webgpu");
  assert.equal(loaded.fallback, undefined);
  const [worker] = page.workers();
  await worker.evaluate(() => {
    self.dispatched = self.reads = self.submissions = 0;
    for (const [type, name, key] of [[GPUBuffer, "mapAsync", "reads"], [GPUQueue, "submit", "submissions"]]) {
      const original = type.prototype[name];
      type.prototype[name] = function (...args) {
        self[key]++;
        return original.apply(this, args);
      };
    }
    const original = GPUComputePassEncoder.prototype.dispatchWorkgroups;
    GPUComputePassEncoder.prototype.dispatchWorkgroups = function(...args) {
      self.dispatched++;
      return original.apply(this, args);
    };
    const encode = GPUDevice.prototype.createCommandEncoder;
    GPUDevice.prototype.createCommandEncoder = function(...args) {
      if (!self.gpuDevice) self.gpuDevice = this;
      if (self.gpuDevice !== this) throw Error("changed GPU device");
      return encode.apply(this, args);
    };
  });
  await page.context().setOffline(true);
  const before = requests.length;
  async function check(name, limit) {
    await worker.evaluate(() => { self.dispatched = self.reads = self.submissions = 0; });
    const result = await page.evaluate(async ({ text, limit }) => {
      const ids = [], ticks = [];
      let count;
      const t = performance.now();
      const request = engine.generate(text, {
        maxNewTokens: limit, onPrefill: n => count = n,
        onToken({id}) { ids.push(id); ticks.push(performance.now() - t); },
      });
      const overlap = await engine.generate(text).catch(e => e.code);
      const answer = await request;
      const ttft = ticks[0];
      const elapsed = performance.now() - t;
      const decode = ticks.length > 1 ? 1000 * (ticks.length - 1) / (ticks.at(-1) - ttft) : null;
      return { ...answer, count, ids, overlap, ttft, elapsed, decode };
    }, { text: prompt(name), limit });
    const { gpu, count, elapsed, ttft, decode } = result;
    const hash = createHash("sha256").update(result.ids.join(" ")).digest("hex");
    console.log(JSON.stringify({ name, limit, count, gpu, elapsed, ttft, decode, hash }));
    assert.equal(result.overlap, "Busy");
    assert.equal(count, name === "one-token" ? 1 : 15);
    assert.equal(result.stop, "limit");
    assert.equal(result.tokens, limit);
    assert.equal(gpu.uploads, 0);
    assert.equal(gpu.tables, 197);
    assert.equal(gpu.gpuBytes, 360846312);
    assert.equal(gpu.blocks, (count + limit - 1) * 28 * 7);
    assert.equal(gpu.heads, limit);
    assert.equal(gpu.readbacks, 1 + Math.ceil((limit - 1) / gpu.batch));
    const width = lab ? 16 : gpu.batch;
    assert.equal(gpu.submissions, gpu.readbacks + Math.ceil((count - 1) / width));
    assert.equal(gpu.precision, process.env.PRECISION ?? "int8");
    assert.deepEqual(await worker.evaluate(() => [self.dispatched,self.reads,self.submissions]),
      [gpu.dispatches,gpu.readbacks,gpu.submissions]);
    const expected = ids(name);
    assert.deepEqual(result.ids.slice(0, expected.length), expected);
    if (limit === 128) {
      assert.equal(hash, "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4");
    } else assert.equal(result.text, limit === 1 ? ":" : " 12, 14,");
  }

  await check("one-token", 1);
  const info = await worker.evaluate(() => {
    const { vendor, architecture, description, isFallbackAdapter } = gpuDevice.adapterInfo;
    return { vendor, architecture, description, isFallbackAdapter,
      optional: gpuDevice.features.has("shader-f16") || gpuDevice.features.has("subgroups") };
  });
  console.log("WebGPU", info);
  if (process.env.REQUIRE_HARDWARE === "1") assert.equal(info.isFallbackAdapter, false);
  assert.equal(info.optional, false);
  await check("even-numbers", process.env.LONG === "1" ? 128 : 8);

  // W112 on the device: 384 recorded tokens leave a room of 128. A quota of that room is a
  // quota. One token more, or none, stops at the end of the context, and says so: the device
  // chose one token more than it gave. A prompt that fills the context leaves no room at all.
  const { workload } = await import("./workload.mjs");
  const { prompt: filling, digest } = workload("384");
  const ends = await page.evaluate(async filling => {
    const run = async (text, maxNewTokens) => {
      const ids = [];
      const { tokens, stop, gpu } = await engine.generate(text, { maxNewTokens, onToken: t => ids.push(t.id) });
      return { ids: ids.join(" "), tokens, stop, chosen: gpu.heads };
    };
    return { exact: await run(filling, 128), past: await run(filling, 129), open: await run(filling),
      none: await run(" a".repeat(512)),
      over: await engine.generate(" a".repeat(513)).catch(e => e.code) };
  }, filling);
  const given = { ids: digest, tokens: 128 };
  for (const end of [ends.exact, ends.past, ends.open])
    end.ids = createHash("sha256").update(end.ids).digest("hex");
  assert.deepEqual(ends, { exact: { ...given, stop: "limit", chosen: 128 },
    past: { ...given, stop: "context", chosen: 129 }, open: { ...given, stop: "context", chosen: 129 },
    none: { ids: "", tokens: 0, stop: "context", chosen: 1 }, over: "InvalidPrompt" });
  console.log("a quota past the room, or none, stops at the end of the context");

  if (lab) {
    const { checkContext } = await import("../../../research/prefill/tests/context.mjs");
    await checkContext(page);
  }

  // Inject device loss after one streamed ID. If this silently reruns on
  // CPU, a duplicate ID or a successful response will fail the test.
  await worker.evaluate(() => {
    const post = self.postMessage.bind(self);
    self.postMessage = data => {
      post(data);
      if (data.type === "token") self.gpuDevice.destroy();
    };
  });
  const loss = await page.evaluate(async text => {
    const seen = [];
    const error = await engine.generate(text, {
      maxNewTokens: 2, onToken: t => seen.push(t.id),
    }).catch(e => e.code);
    const closed = await engine.generate(text).catch(e => e.code);
    return { seen, error, closed };
  }, prompt("one-token"));
  assert.deepEqual(loss, { seen: [25], error: "DeviceLost", closed: "Disposed" });
  assert.deepEqual(requests.slice(before), []);
  await page.context().setOffline(false);

  const fallback = await page.evaluate(async text => {
    const backend = await openModel(360846311);
    const seen = [];
    const answer = await engine.generate(text, {
      maxNewTokens: 1, onToken: t => seen.push(t.id),
    });
    engine.dispose();
    return { ...backend, seen, answer };
  }, prompt("one-token"));
  assert.deepEqual(fallback, {
    backend: "simd", fallback: "InsufficientMemory", seen: [25],
    answer: { text: ":", tokens: 1, stop: "limit" },
  });

  const abort = await page.evaluate(async text => {
    const { backend } = await openModel(360846312);
    const controller = new AbortController();
    const seen = [];
    const error = await engine.generate(text, {
      maxNewTokens: 8, signal: controller.signal,
      onToken(t) { seen.push(t.id); controller.abort(); },
    }).catch(e => e.code);
    const closed = await engine.generate(text).catch(e => e.code);
    return { backend, seen, error, closed };
  }, prompt("one-token"));
  assert.deepEqual(abort, { backend: "webgpu", seen: [25], error: "Cancelled", closed: "Disposed" });
  console.log("offline generation, device loss, budget fallback and abort passed");
} finally {
  await browser.close();
  server.close();
}
