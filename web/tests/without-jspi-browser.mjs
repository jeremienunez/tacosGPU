// The WebGPU variant asked by name in a Chrome worker without JSPI, on the pinned file. Run
// by hand, never by a hosted workflow: it computes. TACOSGPU_BONSAI_GGUF is the file and
// CHROME the browser. No switch of Chrome 159 takes JSPI away, so the worker of the build is
// served with one line in front, which removes the two entries of JSPI from its own runtime.
// Nothing else of the build changes.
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
const { conversations } = JSON.parse(await readFile(new URL("conversations.json", fixture), "utf8"));
const asked = conversations.find(c => c.name === "chat-with-system").messages;
const context = 1024;
// The length that the file declares, in its record.
const configuration = await readFile(new URL("configuration.tsv", fixture), "utf8");
const declared = Number(configuration.split("\n")
  .find(row => row.startsWith("key\tqwen3.context_length\t")).split("\t")[3]);
// What the page asks of a card.
const PLAN = { activation: "int8", "activation-group": 32, "kv-format": "f32", "kv-home": "card",
  placement: "card", steps: 8, lanes: 16 };
const WITHOUT = "delete WebAssembly.Suspending; delete WebAssembly.promising;\n";
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z-]+\.mjs)$/;

const server = createServer(async (req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html");
    return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (SERVED.test(req.url)) {
    res.setHeader("Cache-Control", "no-store");
    const kind = { mjs: "text/javascript", wasm: "application/wasm" };
    res.setHeader("Content-Type", kind[req.url.split(".").at(-1)]);
    try {
      const bytes = await readFile(bundle + req.url);
      return res.end(req.url === "/worker.mjs" ? Buffer.concat([Buffer.from(WITHOUT), bytes]) : bytes);
    } catch { /* missing build */ }
  }
  res.writeHead(404).end();
});
const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  args: ["--host-resolver-rules=MAP worker.test 127.0.0.1", "--no-proxy-server"],
});
try {
  await new Promise(done => server.listen(0, "127.0.0.1", done));
  const page = await browser.newPage();
  const requests = [];
  page.on("request", r => requests.push(new URL(r.url()).pathname));
  await page.goto("http://worker.test:" + server.address().port);
  await page.setInputFiles("input", model);
  // The line does what it says: in a worker of its own, both entries are gone.
  const entries = await page.evaluate(async line => {
    window.api = await import("./index.mjs");
    window.file = document.querySelector("input").files[0];
    const source = line + "postMessage([typeof WebAssembly.Suspending, typeof WebAssembly.promising])";
    const worker = new Worker(URL.createObjectURL(new Blob([source])));
    const seen = await new Promise(done => { worker.onmessage = e => done(e.data); });
    worker.terminate();
    return seen;
  }, WITHOUT);
  assert.deepEqual(entries, ["undefined", "undefined"]);
  const binaries = from => requests.slice(from).filter(path => path.endsWith(".wasm"));

  // Without JSPI there is no card for the engine: the processor stands in for the file that it
  // serves, at the context asked, says why, and gives the recorded answer. The module of the card
  // is not downloaded.
  const before = requests.length;
  const fallen = await page.evaluate(async ([asked, settings, context]) => {
    const engine = await api.loadBonsai(file, { backend: "webgpu", settings, context });
    const { text, tokens, stop, account } = await engine.generate(asked, { maxNewTokens: 4 });
    engine.dispose();
    return { backend: engine.backend, fallback: engine.fallback, context: engine.context,
      answer: { text, tokens, stop }, blocks: new Set(account.blocks).size, card: account.card };
  }, [asked, PLAN, context]);
  assert.deepEqual(fallen, { backend: "simd", fallback: "NoJSPI", context,
    answer: { text: "Blue", tokens: 1, stop: "eos" }, blocks: 1, card: undefined });
  assert.deepEqual(binaries(before), ["/simd.wasm"]);
  console.log("WebGPU by name without JSPI: the processor stood in, and said why");

  // The length that the file declares passes the memory of the processor. A text takes its places
  // as it goes on (W142): a short one is served there, and no smaller context stood in.
  const whole = await page.evaluate(async ([asked, settings]) => {
    const engine = await api.loadBonsai(file, { backend: "webgpu", settings });
    const { text, account } = await engine.generate(asked, { maxNewTokens: 4 });
    engine.dispose();
    return [engine.context, text, account.memory < 2 * file.size];
  }, [asked, PLAN]);
  assert.deepEqual(whole, [declared, "Blue", true]);
  for (let tries = 0; tries < 100 && page.workers().length; tries++) {
    await new Promise(done => setTimeout(done, 50));
  }
  assert.equal(page.workers().length, 0);
  console.log("the whole context of the file there: served in less than twice the bytes of the file");
} finally {
  await browser.close();
  server.close();
}
