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
// The context of the kernels of the device, and another one that the processor would hold.
const kernels = 512;
const other = 1024;
const WITHOUT = "delete WebAssembly.Suspending; delete WebAssembly.promising;\n";
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z]+\.(mjs|wgsl))$/;

const server = createServer(async (req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html");
    return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (SERVED.test(req.url)) {
    res.setHeader("Cache-Control", "no-store");
    const kind = { mjs: "text/javascript", wasm: "application/wasm", wgsl: "text/plain" };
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

  // Another context than the one of the kernels: refused by the name of the setting. The
  // processor does not stand in, and the module of the device is not downloaded.
  let before = requests.length;
  // So is the length that the file declares, when nobody gives a context.
  const asDevice = { backend: "webgpu", precision: "int8", gpuBudgetBytes: 2 ** 32 - 1 };
  const refused = await page.evaluate(([options, other]) => Promise.all(
    [{ ...options, context: other }, options].map(given => api.loadBonsai(file, given)
      .then(engine => ["created", engine.backend, engine.fallback], e => [e.code, e.setting]))),
    [asDevice, other]);
  assert.deepEqual(refused, Array(2).fill(["UnsupportedContext", "context"]));
  assert.ok(!binaries(before).includes("/webgpu.wasm"));
  for (let tries = 0; tries < 100 && page.workers().length; tries++) {
    await new Promise(done => setTimeout(done, 50));
  }
  assert.equal(page.workers().length, 0);
  console.log("WebGPU by name without JSPI, another context or none: refused, nothing stood in");

  // The context of the kernels: the processor stands in, says why, and gives the recorded answer.
  before = requests.length;
  const fallen = await page.evaluate(async ([asked, options]) => {
    const engine = await api.loadBonsai(file, options);
    const answer = await engine.generate(asked, { maxNewTokens: 4 });
    engine.dispose();
    return { backend: engine.backend, fallback: engine.fallback, context: engine.context, answer };
  }, [asked, { ...asDevice, context: kernels }]);
  assert.deepEqual(fallen, { backend: "simd", fallback: "NoJSPI", context: kernels,
    answer: { text: "Blue", tokens: 1, stop: "eos" } });
  assert.deepEqual(binaries(before), ["/simd.wasm"]);
  console.log("WebGPU by name without JSPI, the context of its kernels: the processor stood in");
} finally {
  await browser.close();
  server.close();
}
