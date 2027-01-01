// The context of the web module in Chrome, on the pinned file. Run by hand, never by a
// hosted workflow: it computes. TACOSGPU_BONSAI_GGUF is the file, CHROME the browser and
// TACOSGPU_CLI the command line built from the same tree, which gives the tokens to match.
// LONG=1 adds a prompt of 513 tokens, which one thread of a processor reads in three minutes.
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
// What a page asks of a card. This browser is started without one.
const PLAN = { activation: "int8", "activation-group": 32, "kv-format": "f32", "kv-home": "card",
  placement: "card", steps: 8, lanes: 16 };
// A context that the list of even numbers fills in a few tokens.
const small = 32;
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z-]+\.mjs)$/;

// Without a quota, the command line too goes to the end of the text or of the context.
function commandLine(context, text, quota) {
  const args = ["--model", model, "--context", String(context), "--threads", "4", "--trace-ids",
    ...(quota === undefined ? [] : ["--max-new-tokens", String(quota)])];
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
    const kind = { mjs: "text/javascript", wasm: "application/wasm" };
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

  // The module writes no default. Without a way to compute nothing is created: no file says it.
  const missing = await page.evaluate(() => refusal(api.loadBonsai(file, { context: 512 })));
  assert.deepEqual(missing, ["BackendUnavailable", "backend"]);
  await noWorker(page);
  // A module that holds the recorded answer gives it without a quota, and with one past the
  // context: the text ends first. Only the prompt longer than the context is refused.
  const standing = await page.evaluate(async ([asked, long]) => {
    const engine = await api.loadBonsai(file, { backend: "auto", settings: { "kv-format": "f32" }, context: 512 });
    const answer = ({ account, ...rest }) => rest;
    const answers = [answer(await engine.generate(asked)), answer(await engine.generate(asked, { maxNewTokens: 600 }))];
    const refused = await engine.generate(long).catch(e => e.code);
    engine.dispose();
    return { context: engine.context, backend: engine.backend, answers, refused };
  }, [asked, long]);
  const blue = { text: "Blue", thinking: "", tokens: 1, stop: "eos" };
  assert.deepEqual(standing, { context: 512, backend: "simd", answers: [blue, blue], refused: "InvalidPrompt" });
  console.log("at 512: no quota, then one of 600, both end with the text; the long prompt is refused");

  // W112: a text that does not end stops at the end of the context, and says so. No quota, or
  // one past the room, gives the tokens of the command line at the same context. A quota that
  // fills the room exactly is still a quota.
  const filled = commandLine(small, listed);
  const ends = await page.evaluate(async ([listed, small]) => {
    const engine = await api.loadBonsai(file, { backend: "auto", settings: { "kv-format": "f32" }, context: small });
    const run = async maxNewTokens => {
      const ids = [];
      let read;
      const { tokens, stop } = await engine.generate(listed, { maxNewTokens,
        onPrefill: count => { read = count; }, onToken: token => ids.push(token.id) });
      return { read, ids, tokens, stop };
    };
    const open = await run();
    const room = small - open.read;
    const made = { open, past: await run(room + 1), exact: await run(room) };
    engine.dispose();
    return made;
  }, [listed, small]);
  const whole = { read: small - filled.length, ids: filled, tokens: filled.length };
  assert.ok(filled.length > 1);
  assert.deepEqual(ends, { open: { ...whole, stop: "context" }, past: { ...whole, stop: "context" },
    exact: { ...whole, stop: "limit" } });
  console.log("at", small, "tokens:", filled.length, "added as the command line, stopped at the end of the context");

  // W113: past the file, the setting, and no module is left behind. Without a context, it is the
  // length of the file, whole. Its F32 rows pass the address space of 32-bit WebAssembly: a text
  // takes its places as it goes on (W142), so a short one is served. The processor that stands in
  // for a card does the same.
  const past = await page.evaluate(declared =>
    refusal(api.loadBonsai(file, { backend: "auto", settings: { "kv-format": "f32" }, context: declared + 1 })), declared);
  assert.deepEqual(past, ["InvalidContext", "context"]);
  await noWorker(page);
  const whole = await page.evaluate(async settings => {
    const given = [];
    for (const options of [{ backend: "auto", settings: { "kv-format": "f32" } }, { backend: "webgpu", settings }]) {
      const engine = await api.loadBonsai(file, options);
      const { text, account } = await engine.generate("Hello", { maxNewTokens: 1 });
      given.push([engine.context, text, account.memory < 2 * file.size]);
      engine.dispose();
    }
    return given;
  }, PLAN);
  assert.deepEqual(whole, Array(2).fill([declared, ":", true]));
  await noWorker(page);
  console.log("the whole context of the file, served in less than twice the bytes of the file");

  // No ceiling is written on the memory of the module: each of these contexts is created,
  // and the largest one serves a request.
  const created = await page.evaluate(async beyond => {
    const given = [];
    for (const context of beyond) {
      const engine = await api.loadBonsai(file, { backend: "auto", settings: { "kv-format": "f32" }, context });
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

  // W100: a request far past what the context holds is refused, and the next one is served. A
  // generation past the 128 tokens of before gives the tokens of the command line.
  const numbers = commandLine(1024, listed, many);
  assert.equal(numbers.length, many);
  const longer = await page.evaluate(async ([listed, many]) => {
    window.engine = await api.loadBonsai(file, { backend: "auto", settings: { "kv-format": "f32" }, context: 1024 });
    const past = await engine.generate("a".repeat(2 ** 24), { maxNewTokens: 1 }).catch(e => e.code);
    const ids = [];
    const made = await engine.generate(listed, { maxNewTokens: many, onToken: token => ids.push(token.id) });
    return { context: engine.context, backend: engine.backend, past, ids, tokens: made.tokens, stop: made.stop };
  }, [listed, many]);
  assert.deepEqual(longer, { context: 1024, backend: "simd", past: "InvalidPrompt", ids: numbers,
    tokens: many, stop: "limit" });
  console.log("context 1024:", many, "tokens added to the list of numbers, as the command line");

  // LONG=1: three minutes more. This context takes the prompt that 512 tokens refused, and gives
  // the tokens of the command line. Its own length is its only bound.
  if (process.env.LONG === "1") {
    const expected = commandLine(1024, long, added);
    assert.equal(expected.length, added);
    const larger = await page.evaluate(async ([long, added]) => {
      const ids = [];
      let promptTokens;
      const started = performance.now();
      const { stop } = await engine.generate(long, { maxNewTokens: added,
        onPrefill: count => { promptTokens = count; }, onToken: token => ids.push(token.id) });
      return { promptTokens, ids, stop, seconds: (performance.now() - started) / 1000 };
    }, [long, added]);
    assert.deepEqual({ ...larger, seconds: 0 }, { promptTokens: tokens, ids: expected, stop: "limit", seconds: 0 });
    console.log("context 1024:", long.length, "bytes,", larger.promptTokens, "tokens read,", added,
      "added as the command line,", larger.seconds.toFixed(1), "s");
  }
  await page.evaluate(() => engine.dispose());
  await noWorker(page);

  // Asked for a card where there is none, the processor stands in at the context given, and says
  // why. The module of the card is not fetched.
  const before = requests.length;
  const device = await page.evaluate(async settings => {
    const engine = await api.loadBonsai(file, { backend: "webgpu", settings, context: 1024 });
    engine.dispose();
    return [engine.backend, engine.fallback, engine.context];
  }, PLAN);
  assert.ok(["BackendUnavailable", "SoftwareCard"].includes(device[1]), device[1]);
  assert.deepEqual([device[0], device[2]], ["simd", 1024]);
  const fetched = requests.slice(before).filter(path => path.endsWith(".wasm"));
  assert.deepEqual(fetched, ["/simd.wasm"]);
  await noWorker(page);
  console.log("WebGPU without a card: the processor stood in, and said why");
} finally {
  await browser.close();
  server.close();
}
