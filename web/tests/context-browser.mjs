// The context of the web module in Chrome, on the pinned file. Run by hand, never by a
// hosted workflow: it computes. TACOSGPU_BONSAI_GGUF is the file, CHROME the browser and
// TACOSGPU_CLI the command line built from the same tree, which gives the tokens to match.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const bundle = resolve(process.argv[2] ?? "artifacts/web");
const model = process.env.TACOSGPU_BONSAI_GGUF;
const cli = process.env.TACOSGPU_CLI;
assert.ok(model && cli, "set TACOSGPU_BONSAI_GGUF and TACOSGPU_CLI");
const fixture = new URL("../../fixtures/bonsai-1.7b/", import.meta.url);
const { conversations } = JSON.parse(await readFile(new URL("conversations.json", fixture), "utf8"));
const asked = conversations.find(c => c.name === "chat-with-system").messages;
const configuration = await readFile(new URL("configuration.tsv", fixture), "utf8");
const { prompts } = JSON.parse(await readFile(new URL("prompts.json", fixture), "utf8"));
// The public list of even numbers goes on for long, and 136 tokens pass the 128 that the
// module added at most before.
const listed = prompts.find(p => p.name === "even-numbers").text;
const many = 136;
const declared = Number(configuration.split("\n")
  .find(row => row.startsWith("key\tqwen3.context_length\t")).split("\t")[3]);
// The longest token of the pinned vocabulary is a run of 128 spaces. 513 of them pass at
// once the 512 positions and the 65,536 bytes that bounded a request before.
const long = " ".repeat(128).repeat(513);
const tokens = 513;
const added = 4;
// Contexts that the ceiling of 512 MiB of the build refused before: each is created now.
const beyond = [2048, 4096, 8192];
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z]+\.(mjs|wgsl))$/;

function commandLine(context, text, quota) {
  const args = ["--model", model, "--context", String(context), "--max-new-tokens", String(quota),
    "--threads", "4", "--trace-ids"];
  const run = spawnSync(cli, args, { input: text, encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  return [...run.stderr.matchAll(/^token (\d+)$/gm)].map(found => Number(found[1]));
}

// A refused creation ends its worker. The browser reports the end a moment later.
async function noWorker(page) {
  for (let tries = 0; tries < 100 && page.workers().length; tries++) {
    await new Promise(done => setTimeout(done, 50));
  }
  assert.equal(page.workers().length, 0);
}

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
      return res.end(await readFile(bundle + req.url));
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
  await page.evaluate(async () => {
    window.api = await import("./index.mjs");
    window.file = document.querySelector("input").files[0];
    window.refusal = promise => promise.then(() => "created", e => [e.code, e.setting]);
  });

  // The module writes no default: without a context nothing is created, and a request
  // without a quota is refused; each refusal names its setting. At 512 tokens the module
  // gives the recorded answer, takes a quota of 300, and refuses the long prompt.
  const missing = await page.evaluate(() => refusal(api.loadBonsai(file)));
  assert.deepEqual(missing, ["InvalidContext", "context"]);
  await noWorker(page);
  const standing = await page.evaluate(async ([asked, long, added]) => {
    const engine = await api.loadBonsai(file, { context: 512 });
    const unasked = await refusal(engine.generate(asked));
    const answer = await engine.generate(asked, { maxNewTokens: 300 });
    const refused = await engine.generate(long, { maxNewTokens: added }).catch(e => e.code);
    engine.dispose();
    return { context: engine.context, backend: engine.backend, unasked, answer, refused };
  }, [asked, long, added]);
  assert.deepEqual(standing, { context: 512, backend: "simd", refused: "InvalidPrompt",
    unasked: ["InvalidPrompt", "maxNewTokens"], answer: { text: "Blue", tokens: 1, stop: "eos" } });
  console.log("no default: a module without a context and a request without a quota are refused",
    "by name; at 512 a quota of 300 is taken, the long prompt refused");

  // Past the file: the setting. At the length of the file, the F32 rows of this model pass
  // the address space of 32-bit WebAssembly: the memory, a limit of the machine and not a
  // number of ours. Each refusal names the setting, and leaves no module behind.
  const refusals = await page.evaluate(async declared => {
    const given = {};
    for (const context of [declared + 1, declared]) {
      given[context] = await refusal(api.loadBonsai(file, { context }));
    }
    return given;
  }, declared);
  assert.deepEqual(refusals, { [declared + 1]: ["InvalidContext", "context"],
    [declared]: ["InsufficientMemory", "context"] });
  await noWorker(page);
  console.log("refused by name:", JSON.stringify(refusals));

  // No ceiling is written on the memory of the module: each of these contexts is created,
  // and the largest one serves a request.
  const created = await page.evaluate(async beyond => {
    const given = [];
    for (const context of beyond) {
      const engine = await api.loadBonsai(file, { context });
      const served = context === beyond.at(-1) && await engine.generate("Hello", { maxNewTokens: 1 });
      given.push([engine.context, engine.backend, served && served.text]);
      engine.dispose();
    }
    return given;
  }, beyond);
  assert.deepEqual(created, beyond.map((context, at) =>
    [context, "simd", at === beyond.length - 1 && ":"]));
  await noWorker(page);
  console.log("created past the ceiling of before:", beyond.join(", "));

  // A larger context takes the prompt and the quota that the default refused, and gives the
  // tokens of the command line. Its own length is then its only bound.
  const expected = commandLine(1024, long, added);
  assert.equal(expected.length, added);
  const larger = await page.evaluate(async ([asked, long, added]) => {
    window.engine = await api.loadBonsai(file, { context: 1024 });
    const ids = [];
    let promptTokens;
    // W100: a request far past what the context holds is refused, and the next one is served.
    const past = await engine.generate("a".repeat(2 ** 24), { maxNewTokens: 1 }).catch(e => e.code);
    const started = performance.now();
    const text = await engine.generate(long, { maxNewTokens: added,
      onPrefill: count => { promptTokens = count; }, onToken: token => ids.push(token.id) });
    const seconds = (performance.now() - started) / 1000;
    const answer = await engine.generate(asked, { maxNewTokens: 600 });
    const over = await engine.generate(long, { maxNewTokens: engine.context - promptTokens + 1 })
      .catch(e => e.code);
    return { context: engine.context, backend: engine.backend, promptTokens, ids,
      stop: text.stop, seconds, answer, over, past };
  }, [asked, long, added]);
  assert.deepEqual({ ...larger, seconds: 0 }, { context: 1024, backend: "simd", promptTokens: tokens,
    ids: expected, stop: "limit", seconds: 0, over: "InvalidPrompt", past: "InvalidPrompt",
    answer: { text: "Blue", tokens: 1, stop: "eos" } });
  console.log("context 1024:", long.length, "bytes,", larger.promptTokens, "tokens read,", added,
    "added as the command line,", larger.seconds.toFixed(1), "s");

  // A generation past the 128 tokens of before gives the tokens of the command line too.
  const numbers = commandLine(1024, listed, many);
  assert.equal(numbers.length, many);
  const longer = await page.evaluate(async ([listed, many]) => {
    const ids = [];
    const made = await engine.generate(listed, { maxNewTokens: many, onToken: token => ids.push(token.id) });
    return { ids, tokens: made.tokens, stop: made.stop };
  }, [listed, many]);
  assert.deepEqual(longer, { ids: numbers, tokens: many, stop: "limit" });
  console.log("context 1024:", many, "tokens added to the list of numbers, as the command line");

  // The quota that fills the context exactly is taken: the prefill starts, then is stopped.
  const closed = page.workers()[0].waitForEvent("close", { timeout: 60000 });
  const exact = await page.evaluate(async ([long, room]) => {
    const controller = new AbortController();
    let admitted;
    const stopped = await engine.generate(long, { maxNewTokens: room, signal: controller.signal,
      onPrefill(count) { admitted = count; controller.abort(); } }).catch(e => e.code);
    return { admitted, stopped };
  }, [long, 1024 - larger.promptTokens]);
  assert.deepEqual(exact, { admitted: tokens, stopped: "Cancelled" });
  await closed;
  console.log("a prompt and a quota that fill the context exactly are taken");

  // The WebGPU variant holds the context of its kernels: another one is refused before any
  // device is asked for, and neither module of the processor is fetched in its place.
  const before = requests.length;
  const device = await page.evaluate(() => refusal(api.loadBonsai(file,
    { backend: "webgpu", gpuBudgetBytes: 2 ** 32 - 1, context: 1024 })));
  assert.deepEqual(device, ["UnsupportedContext", "context"]);
  const fetched = requests.slice(before).filter(path => path.endsWith(".wasm"));
  assert.deepEqual(fetched, ["/webgpu.wasm"]);
  await noWorker(page);
  console.log("WebGPU with another context refused, nothing stood in");
} finally {
  await browser.close();
  server.close();
}
