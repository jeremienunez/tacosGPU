// Optional local browser integration. The server never serves the model.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const bundle = resolve(process.argv[2] ?? "artifacts/web");
const model = process.env.TACOSGPU_BONSAI_GGUF;
assert.ok(model, "set TACOSGPU_BONSAI_GGUF");
const fixture = new URL("../../fixtures/bonsai-1.7b/", import.meta.url);
const { prompts } = JSON.parse(await readFile(new URL("prompts.json", fixture), "utf8"));
const reference = await readFile(new URL("reference_outputs.tsv", fixture), "utf8");
const prompt = name => prompts.find(p => p.name === name).text;
const ids = name => reference.split("\n").find(r => r.startsWith("added\t" + name + "\t"))
  .split("\t")[4].split(" ").map(Number);

const server = createServer(async (req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html");
    return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (["/index.mjs", "/worker.mjs", "/simd.wasm", "/scalar.wasm"].includes(req.url)) {
    res.setHeader("Cache-Control", "no-store");
    res.setHeader("Content-Type", req.url.endsWith(".mjs") ? "text/javascript" : "application/wasm");
    try {
      return res.end(await readFile(bundle + req.url));
    } catch { /* missing build */ }
  }
  res.writeHead(404).end();
});
const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  // Exercise a local non-secure origin so neither page nor worker exposes
  // WebGPU, including on browsers where disabling adapters retains the API.
  args: ["--host-resolver-rules=MAP worker.test 127.0.0.1", "--no-proxy-server"],
});
try {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const page = await browser.newPage();
  const requests = [];
  page.on("request", r => requests.push(new URL(r.url()).pathname));
  await page.goto("http://worker.test:" + server.address().port);
  assert.equal(await page.evaluate(() => navigator.gpu === undefined), true);
  await page.setInputFiles("input", model);
  const stoppedLoad = await page.evaluate(async () => {
    window.api = await import("./index.mjs");
    window.file = document.querySelector("input").files[0];
    // The context of the recorded outputs, and a way to compute: the module has none of its own.
    window.given = { backend: "auto", settings: { "kv-format": "f32" }, context: 512 };
    const controller = new AbortController();
    const loading = api.loadBonsai(file, { ...given, signal: controller.signal });
    controller.abort();
    return loading.catch(e => e.code);
  });
  assert.equal(stoppedLoad, "Cancelled");
  const backend = await page.evaluate(async () => {
    const missing = await api.loadBonsai(file, { context: 512 }).catch(e => [e.code, e.setting]);
    if (String(missing) !== "BackendUnavailable,backend") throw Error("created without a way to compute");
    window.engine = await api.loadBonsai(file, given);
    return engine.backend;
  });
  assert.equal(backend, "simd");
  // The module says the context that it was given.
  assert.equal(await page.evaluate(() => engine.context), 512);
  assert.equal(page.workers().length, 1);
  assert.equal(await page.workers()[0].evaluate(() => navigator.gpu === undefined), true);
  console.log("ready", browser.version(), backend);
  await page.context().setOffline(true);
  const before = requests.length;
  const failures = await page.evaluate(async () => {
    // A quota is a count of tokens. No quota, or one past the context, is no fault:
    // context-browser.mjs runs them to the end of a small context.
    const denied = [0, -1, 0.1, Number.NaN].map(maxNewTokens => engine.generate("x", { maxNewTokens }));
    denied.push(engine.generate("", { maxNewTokens: 1 }), engine.generate("é".repeat(32769), { maxNewTokens: 1 }));
    return Promise.all(denied.map(p => p.catch(e => e.code)));
  });
  assert.deepEqual(failures, Array(6).fill("InvalidPrompt"));
  const result = await page.evaluate(async text => {
    let ticks = 0;
    const interval = setInterval(() => ticks++, 30);
    const invalid = await engine.generate("1 ".repeat(512), { maxNewTokens: 1 }).catch(e => e.code);
    const tokens = [];
    let promptTokens;
    const sequence = engine.generate(text, {
      maxNewTokens: 8,
      onPrefill: count => { promptTokens = count; },
      onToken: t => tokens.push({ ...t, ticks }),
    });
    const overlap = await engine.generate(text).catch(e => e.code);
    const { account, ...answer } = await sequence;
    clearInterval(interval);
    return { invalid, overlap, answer, tokens, ticks, promptTokens };
  }, prompt("even-numbers"));
  assert.equal(result.promptTokens, 15);
  assert.equal(result.invalid, "InvalidPrompt");
  assert.equal(result.overlap, "Busy");
  assert.deepEqual(result.tokens.map(t => t.id), ids("even-numbers"));
  assert.equal(result.answer.text, result.tokens.map(t => t.text).join(""));
  // Nothing of the answer was computed elsewhere, and the account says so.
  const { account, ...answer } = result.answer;
  assert.deepEqual(answer, { text: " 12, 14,", thinking: "", tokens: 8, stop: "limit" });
  assert.deepEqual([...new Set(account.blocks)], ["processor"]);
  assert.equal(account.settings.find(({ name }) => name === "context").value, "512");
  assert.ok(result.tokens[0].ticks > 0 && result.tokens[7].ticks > result.tokens[0].ticks);
  console.log("offline", result.answer.tokens, "tokens, timer ticks", result.ticks);

  const terminated = page.workers()[0].waitForEvent("close", { timeout: 60000 });
  const abort = await page.evaluate(async text => {
    const controller = new AbortController();
    const seen = [];
    const stopped = await engine.generate(text, {
      maxNewTokens: 8, signal: controller.signal,
      onToken: t => { seen.push(t.id); controller.abort(); },
    }).catch(e => e.code);
    return { stopped, seen, closed: await engine.generate(text).catch(e => e.code) };
  }, prompt("one-token"));
  assert.deepEqual(abort, { stopped: "Cancelled", seen: ids("one-token"), closed: "Disposed" });
  await terminated;
  assert.deepEqual(requests.slice(before), []);
  console.log("cancelled after first token, no new requests");

  await page.context().setOffline(false);
  const restart = await page.evaluate(async text => {
    window.next = await api.loadBonsai(file, { ...given, backend: "scalar" });
    const seen = [];
    const { account, ...result } = await next.generate(text, { maxNewTokens: 1, onToken: t => seen.push(t.id) });
    return { backend: next.backend, seen, result };
  }, prompt("one-token"));
  assert.deepEqual(restart, {
    backend: "scalar", seen: ids("one-token"), result: { text: ":", thinking: "", tokens: 1, stop: "limit" },
  });
  console.log("fresh scalar load matched", restart.seen.length, "token");

  const closed = page.workers()[0].waitForEvent("close", { timeout: 60000 });
  const interrupted = await page.evaluate(async () => {
    const controller = new AbortController();
    let seen = 0;
    let promptTokens;
    const stopped = await next.generate("1 ".repeat(192), {
      maxNewTokens: 1,
      signal: controller.signal,
      onPrefill(count) {
        promptTokens = count;
        setTimeout(() => controller.abort(), 50);
      },
      onToken() { seen++; },
    }).catch(e => e.code);
    return { stopped, seen, promptTokens };
  });
  assert.deepEqual(interrupted, { stopped: "Cancelled", seen: 0, promptTokens: 384 });
  await closed;
  console.log("cancelled long prefill, worker closed");

  const refusal = await page.evaluate(async () => {
    const altered = new Blob([new Uint8Array([0]), file.slice(1)]);
    return api.loadBonsai(altered, given).catch(e => e.code);
  });
  assert.equal(refusal, "InvalidModel");
  console.log("equal-size damaged file refused");
} finally {
  await browser.close();
  server.close();
}
