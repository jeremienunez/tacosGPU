// The published 1.7B on a graphics card, through the module that a page loads, in desktop Chrome.
// Run by hand, never by a hosted workflow: it computes. TACOSGPU_BONSAI_GGUF is the file, CHROME
// the browser and CHROME_ARGS its switches, as a list in JSON. LONG=1 generates 128 tokens, and
// REQUIRE_HARDWARE=1 refuses a card that is software. No model file nor request text goes to the
// test server.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const { workload } = await import("./workload.mjs");
const bundle = resolve(process.argv[2] ?? "artifacts/web");
const model = process.env.TACOSGPU_BONSAI_GGUF;
// The plan that the pages ask for, and the bytes that it takes at the context of this trial.
const PLAN = { activation: process.env.ACTIVATION ?? "int8", "activation-group": 32, "kv-format": "f32",
  "kv-home": "card", placement: "card", steps: 8, lanes: 16 };
const [context, whole] = [512, 360846312];
assert.ok(model, "set TACOSGPU_BONSAI_GGUF");
const fixture = new URL("../../../fixtures/bonsai-1.7b/", import.meta.url);
const { prompts } = JSON.parse(await readFile(new URL("prompts.json", fixture), "utf8"));
const reference = await readFile(new URL("reference_outputs.tsv", fixture), "utf8");
const configuration = await readFile(new URL("configuration.tsv", fixture), "utf8");
const declared = Number(configuration.split("\n").find(row => row.startsWith("key\tqwen3.context_length\t")).split("\t")[3]);
const passed = id => console.log("passed", id);
const prompt = name => prompts.find(p => p.name === name).text;
const ids = name => reference.split("\n").find(r => r.startsWith("added\t" + name + "\t"))
  .split("\t")[4].split(" ").map(Number);
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z-]+\.mjs)$/;
const server = createServer(async (req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html");
    return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (SERVED.test(req.url)) {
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
  const loaded = await page.evaluate(async ([plan, context, whole]) => {
    window.api = await import("./index.mjs");
    window.file = document.querySelector("input").files[0];
    window.openModel = async budget => {
      window.engine = await api.loadBonsai(file,
        { backend: "webgpu", settings: { ...plan, "gpu-budget-bytes": budget }, context });
      return { backend: engine.backend, fallback: engine.fallback, context: engine.context };
    };
    return openModel(whole);
  }, [PLAN, context, whole]);
  console.log("Chrome", browser.version(), loaded);
  assert.deepEqual(loaded, { backend: "webgpu", fallback: undefined, context });
  const [worker] = page.workers();
  await worker.evaluate(() => {
    self.dispatched = self.reads = self.passes = self.submissions = 0;
    for (const [type, name, key] of [[GPUBuffer, "mapAsync", "reads"], [GPUQueue, "submit", "submissions"],
      [GPUCommandEncoder, "beginComputePass", "passes"]]) {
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
    await worker.evaluate(() => { self.dispatched = self.reads = self.passes = self.submissions = 0; });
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
    const { account: { card, settings, blocks }, count, elapsed, ttft, decode } = result;
    const hash = createHash("sha256").update(result.ids.join(" ")).digest("hex");
    console.log(JSON.stringify({ name, limit, count, card, elapsed, ttft, decode, hash }));
    assert.equal(result.overlap, "Busy");
    assert.equal(count, name === "one-token" ? 1 : 15);
    assert.equal(result.stop, "limit");
    assert.equal(result.tokens, limit);
    // The account of the engine is what this browser saw.
    const seen = await worker.evaluate(() => [self.dispatched, self.passes, self.reads, self.submissions]);
    assert.deepEqual(seen.splice(0, 3), [card.calls, card.submissions, card.readBack]);
    // What is asked beside it: to clear what the text before left, then one copy for each block
    // when its keys and values go into a larger buffer. The text before may have left the room.
    const copies = seen[0] - card.submissions - 1;
    assert.ok(copies % blocks.length === 0 && (copies > 0 || limit < 128), `${copies} copies`);
    // The keys and values have the places of the text so far, and not yet those of the context.
    assert.equal(card.whole, whole);
    assert.ok(card.bytes < whole, `${card.bytes} bytes`);
    assert.ok(card.tokens >= count + limit - 1 && card.chosen >= limit, "every token went through the card");
    assert.deepEqual(blocks, Array(28).fill("card"));
    const held = Object.fromEntries(settings.map(({ name, value }) => [name, value]));
    for (const [setting, value] of Object.entries({ ...PLAN, context })) assert.equal(held[setting], String(value));
    const expected = ids(name);
    assert.deepEqual(result.ids.slice(0, expected.length), expected);
    if (limit === 128) {
      assert.equal(hash, "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4");
      // What the former record of this request holds: docs/WEBGPU_GENERATION.md.
      assert.deepEqual([card.submissions, card.readBack], [19, 17]);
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
  // quota. One token more, or none, stops at the end of the context, and says so.
  // A prompt that fills the context leaves no room at all.
  const { prompt: filling, digest } = workload("384");
  const ends = await page.evaluate(async filling => {
    const run = async (text, maxNewTokens) => {
      const ids = [];
      const { tokens, stop } = await engine.generate(text, { maxNewTokens, onToken: t => ids.push(t.id) });
      return { ids: ids.join(" "), tokens, stop };
    };
    return { exact: await run(filling, 128), past: await run(filling, 129), open: await run(filling),
      none: await run(" a".repeat(512)),
      over: await engine.generate(" a".repeat(513)).catch(e => e.code) };
  }, filling);
  const given = { ids: digest, tokens: 128 };
  for (const end of [ends.exact, ends.past, ends.open])
    end.ids = createHash("sha256").update(end.ids).digest("hex");
  assert.deepEqual(ends, { exact: { ...given, stop: "limit" },
    past: { ...given, stop: "context" }, open: { ...given, stop: "context" },
    none: { ids: "", tokens: 0, stop: "context" }, over: "InvalidPrompt" });
  console.log("a quota past the room, or none, stops at the end of the context");

  // The card is lost after one token. Were the request run again in silence on the processor, a
  // token given twice, or an answer, would fail the test.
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

  // One byte under the plan: refused with the two figures, and the processor does not stand in.
  const refused = await page.evaluate(budget => openModel(budget)
    .then(() => "opened", ({ code, setting, says }) => ({ code, setting, says })), whole - 1);
  assert.deepEqual([refused.code, refused.setting], ["InsufficientMemory", "gpu-budget-bytes"]);
  for (const figure of [whole, whole - 1]) assert.ok(refused.says.includes(String(figure)), refused.says);

  // The context is the one that the page gives, and the tokens do not follow it. LONG=1 opens the
  // whole context that the file declares. Without a budget, the card alone is the limit.
  const given384 = workload("384");
  for (const larger of [2048, ...(process.env.LONG === "1" ? [undefined] : [])]) {
    const made = await page.evaluate(async ([settings, context, text]) => {
      window.engine = await api.loadBonsai(file, { backend: "webgpu", settings, context });
      const ids = [];
      const { account } = await engine.generate(text, { maxNewTokens: 128, onToken: t => ids.push(t.id) });
      engine.dispose();
      return { context: engine.context, ids: ids.join(" "), ...account.card };
    }, [PLAN, larger, given384.prompt]);
    assert.equal(made.context, larger ?? declared);
    assert.equal(createHash("sha256").update(made.ids).digest("hex"), given384.digest);
    console.log("context", made.context, "gives the same 128 tokens, in", made.bytes, "bytes of", made.whole);
  }

  // A request that the page gives up ends there, and the next one answers.
  const abort = await page.evaluate(async ([text, whole]) => {
    await openModel(whole);
    const controller = new AbortController();
    const seen = [];
    const error = await engine.generate(text, {
      maxNewTokens: 64, signal: controller.signal,
      onToken(t) { seen.push(t.id); controller.abort(); },
    }).catch(e => e.code);
    const next = await engine.generate(text, { maxNewTokens: 2 });
    // A request that the context cannot hold asks nothing of the card.
    const long = await engine.generate(" a".repeat(513)).catch(({ code, account }) =>
      ({ code, asked: account.card.calls, blocks: account.blocks.every(one => one === "card") }));
    engine.dispose();
    return { seen, error, next: next.text.slice(0, 1), tokens: next.tokens, long };
  }, [prompt("one-token"), whole]);
  // The card had chosen more than one token when it heard: none of them is given.
  assert.deepEqual(abort, { seen: [25], error: "Cancelled", next: ":", tokens: 2,
    long: { code: "InvalidPrompt", asked: 0, blocks: true } });
  console.log("offline generation, device loss, budget refusal and abort passed");
  // The record is for activations of 8 bits, and holds 128 tokens.
  if (process.env.LONG === "1" && PLAN.activation === "int8") {
    passed("bdd_w66_dense_web_unchanged");
    passed("bdd_w98_dense_kernels_context");
  }
} finally {
  await browser.close();
  server.close();
}
