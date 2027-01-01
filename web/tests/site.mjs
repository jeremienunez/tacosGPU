// The built home page under Node: files, pictures, conversation, model file
// and the choice for the device. site-browser.mjs runs it in Chrome.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const site = resolve(process.env.TACOSGPU_SITE ?? new URL("../../artifacts/site", import.meta.url).pathname);
const load = (name) => import(pathToFileURL(`${site}/${name}`));
const bytes = (text) => new TextEncoder().encode(text);
const refused = Object.assign(new Error("InvalidPrompt"), { code: "InvalidPrompt" });

test("W17 · every file the page names is in the folder, and nothing else is fetched to draw it", async () => {
  const html = await readFile(`${site}/index.html`, "utf8");
  const named = [...html.matchAll(/(?:src|href)="([^"#]+)"/g)].map(([, name]) => name);
  for (const name of named.filter((n) => !n.startsWith("https://")))
    assert.ok(existsSync(`${site}/${name}`), name);
  const ids = [...html.matchAll(/ id="([^"]+)"/g)].map(([, id]) => id);
  assert.equal(new Set(ids).size, ids.length);
  for (const [, id] of html.matchAll(/href="#([^"]+)"/g)) assert.ok(ids.includes(id), id);
  const modules = (await readdir(site, { recursive: true })).filter((n) => n.endsWith(".mjs") && !n.startsWith("engine"));
  assert.ok(modules.length > 10);
  // The policy refuses style attributes: they would be dropped without a word.
  assert.doesNotMatch(html, / style="/);
  for (const name of modules) {
    const code = await readFile(`${site}/${name}`, "utf8");
    assert.doesNotMatch(code, /<[^>]* style=/, name);
    for (const [, id] of code.matchAll(/get\("([^"]+)"\)(?!\.)?/g)) assert.ok(ids.includes(id), `${name}: ${id}`);
    for (const [, from] of code.matchAll(/from "(\.[^"]+)"/g)) {
      assert.ok(existsSync(resolve(dirname(`${site}/${name}`), from)), `${name}: ${from}`);
      // The page calls the public API and nothing under it.
      if (from.includes("engine/")) assert.equal(from, "../engine/index.mjs", name);
    }
  }
  for (const [, url] of (await readFile(`${site}/fonts.css`, "utf8")).matchAll(/url\("([^"]+)"\)/g))
    assert.ok(existsSync(`${site}/${url}`), url);
  const policy = html.match(/Content-Security-Policy" content="([^"]+)"/)[1];
  assert.match(policy, /default-src 'none'/);
  assert.doesNotMatch(policy, /unsafe-inline|unsafe-eval'(?<!wasm-unsafe-eval')|\*(?!\.hf\.co)/);
});

test("the signs of a wall read back as its text", async () => {
  const { CELL, bow, bytes: encode, weave } = await load("pictures/signs.mjs");
  const text = "Local inference. Within your means. ";
  const art = weave(encode(text), { columns: 40, rows: 8 });
  const drawn = (name) => art.match(new RegExp(`class="${name}" d="([^"]*)"`))[1];
  const back = Array.from(encode(text), (_, x) => Array.from({ length: 8 }, (_, bit) =>
    Number(drawn("one").includes(bow(x * CELL, bit * CELL, true))) << bit).reduce((byte, sign) => byte | sign));
  assert.equal(new TextDecoder().decode(Uint8Array.from(back)), text);
  // Past the end of the text the places stay idle.
  assert.equal(drawn("idle").match(/M/g).length, (40 - text.length) * 8);
});

test("W19 · each claim is drawn from its own figures, and complete without motion", async () => {
  const { BLOCK, PLAN, SESSION, landing } = await load("pictures/claims.mjs");
  const { files } = await load("files.mjs");
  const { MIB } = await load("machine.mjs");
  assert.equal(BLOCK.weights / 8 + 2, BLOCK.packed);
  assert.equal(BLOCK.weights * 4, BLOCK.plain);
  assert.deepEqual(PLAN, { fixed: Math.round(files["1.7b"].fixed / MIB), whole: Math.round(files["1.7b"].whole / MIB) });
  // Both speeds stand in one row of the device matrix, measured in one session.
  const devices = await readFile(new URL("../../docs/DEVICES.md", import.meta.url), "utf8");
  const row = devices.split("\n").find((line) => line.startsWith("| 128 |"));
  for (const [, rate] of SESSION) assert.ok(row.includes(` ${rate} `), String(rate));
  // Played in real time: after one second each lane holds its measured rate.
  for (const [, rate] of SESSION)
    assert.equal(Array.from({ length: 120 }, (_, i) => landing(i, rate)).filter((ms) => ms < 1000).length, Math.min(120, Math.ceil(rate)));
  const css = await readFile(`${site}/pictures/claims.css`, "utf8");
  for (const [, body] of css.matchAll(/@keyframes [\w-]+ \{(.*)\}/g)) assert.doesNotMatch(body, /width|height|margin|top:/);
  assert.match(await readFile(`${site}/styles/base.css`, "utf8"), /prefers-reduced-motion: reduce/);
});

test("W12 · a conversation keeps its turns and drops the oldest exchange when it is full", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const asked = [];
  const engine = {
    room: 3,
    can: { context: 512 },
    async open() {},
    async generate(turns) {
      asked.push(turns.map((turn) => turn.text));
      if (turns.length > this.room) throw refused;
      return { text: `<think>\n\n</think>\n\nanswer ${asked.length}`, tokens: 2, stop: "eos" };
    },
  };
  const talk = new Dialogue();
  assert.equal((await talk.ask(engine, "one")).dropped, 0);
  assert.equal((await talk.ask(engine, "two")).dropped, 0);
  assert.equal((await talk.ask(engine, "three")).dropped, 1);
  assert.deepEqual(asked.at(-1), ["two", "<think>\n\n</think>\n\nanswer 2", "three"]);
  const before = structuredClone(talk.turns);
  engine.room = 0;
  await assert.rejects(talk.ask(engine, "too long"), { code: "InvalidPrompt" });
  assert.deepEqual(talk.turns, before);
});

test("W13 · figures come from the times of the tokens", async () => {
  const { figures } = await load("chat/dialogue.mjs");
  assert.deepEqual(figures({ input: 20, read: 100, offsets: [600, 700, 800] }),
    { first: 600, speed: 10, reading: 40, used: 23 });
  assert.deepEqual(figures({ offsets: [] }), { first: null, speed: null, reading: null, used: 0 });
  const { count, memory, time } = await load("chat/figures.mjs");
  assert.deepEqual([count(null), count(3.456, 2), time(420), time(2500)], ["–", "3.46", "420 ms", "2.50 s"]);
  // A card has a whole to fill: what the whole context would take. The processor has none.
  assert.deepEqual(memory({ bytes: 360846312, whole: 7778276328 }),
    { value: "344 / 7,418", name: "MiB VRAM", share: 360846312 / 7778276328 });
  assert.deepEqual(memory({ bytes: 365742784, whole: null }), { value: "349", name: "MiB RAM, estimated", share: null });
});

const cancelled = () => Object.assign(new Error("Cancelled"), { code: "Cancelled" });

test("W14 · the engine opens on the picked path, at the context of the file, and again after a stop", async () => {
  const { Engine, PLAN } = await load("chat/engine.mjs");
  const { files } = await load("files.mjs");
  const record = files["1.7b"];
  const opened = [];
  let stop = true;
  let backend = "webgpu";
  const start = async (_file, options) => {
    opened.push(options);
    return {
      backend,
      context: options.context,
      thinks: false,
      closed: stop,
      dispose() {},
      async generate() {
        if (stop) throw cancelled();
        return { text: "ok", account: backend === "webgpu" ? { card: { bytes: 360000000, whole: 7000000000 } } : {} };
      },
    };
  };
  const engine = new Engine(new Blob(["model"]), record, "webgpu", start);
  // Before it is open, what the records of the file say.
  assert.deepEqual([engine.can, engine.card], [{ context: record.context, think: false }, { bytes: record.fixed, whole: record.whole }]);
  await assert.rejects(engine.generate([], {}), { code: "Cancelled" });
  assert.deepEqual(engine.memory(), { bytes: record.fixed, whole: record.whole });
  stop = false;
  await engine.generate([], {});
  await engine.generate([], {});
  // The engine writes no default: the page gives its path, its plan and the context of the file.
  const given = ["webgpu", PLAN, record.context];
  assert.deepEqual(opened.map(({ backend, settings, context }) => [backend, settings, context]), [given, given]);
  assert.equal(PLAN["gpu-budget-bytes"], undefined, "the card alone limits what it takes");
  assert.deepEqual(engine.memory(), { bytes: 360000000, whole: 7000000000 });
  // Asked for the card, opened on the processor: the figures follow what opened.
  backend = "simd";
  const fallen = new Engine(new Blob(["model"]), record, "webgpu", start);
  await fallen.generate([], {});
  assert.deepEqual(fallen.memory(), { bytes: 5 + record.context * record.slot, whole: null });
});

test("W115 · a processor that cannot hold the context of the file is asked for less", async () => {
  const { Engine } = await load("chat/engine.mjs");
  const { files } = await load("files.mjs");
  const record = files["1.7b"];
  let refusal = { code: "InsufficientMemory", setting: "context" };
  let room = 5000;
  const asked = [];
  const start = async (_file, { context, backend }) => {
    asked.push(context);
    if (context > room) throw Object.assign(new Error(refusal.code), refusal);
    return { backend: backend === "auto" ? "simd" : backend, context, thinks: false, dispose() {} };
  };
  const engine = new Engine(new Blob(["model"]), record, "simd", start);
  await engine.open();
  assert.deepEqual(asked, [record.context, record.context / 2, record.context / 4, record.context / 8]);
  assert.deepEqual([engine.can.context, engine.memory().bytes], [4096, 5 + 4096 * record.slot]);
  // What this path held is asked at once the next time, and another path starts from the file.
  engine.close();
  await engine.open();
  assert.deepEqual(asked.slice(4), [4096]);
  engine.close();
  engine.path = "webgpu";
  room = record.context;
  await engine.open();
  assert.deepEqual(asked.slice(5), [record.context]);
  // A refusal that is not of the context is the answer.
  for (const other of [{ code: "InsufficientMemory" }, { code: "DeviceLimits", setting: "context" }]) {
    [refusal, room] = [other, 0];
    const refused = new Engine(new Blob(["model"]), record, "webgpu", start);
    asked.length = 0;
    await assert.rejects(refused.open(), { code: other.code });
    assert.equal(asked.length, 1);
  }
});

test("W36 · the page takes what the open engine announces", async () => {
  const { Engine } = await load("chat/engine.mjs");
  const { files } = await load("files.mjs");
  let closed = 0;
  let code = "Unsupported";
  const start = async () => ({
    backend: "webgpu", context: 2048, thinks: true,
    // A refused request leaves the engine there. A card that fails does not.
    get closed() { return code === "GPUError"; },
    dispose() { closed++; },
    async generate() { throw Object.assign(new Error(code), { code }); },
  });
  const engine = new Engine(new Blob(["x"]), files["2b"], "webgpu", start);
  assert.deepEqual(engine.can, { context: files["2b"].context, think: true });
  await engine.open();
  assert.deepEqual(engine.can, { context: 2048, think: true });
  await assert.rejects(engine.generate([], {}), { code: "Unsupported" });
  assert.equal(closed, 0);
  code = "GPUError";
  await assert.rejects(engine.generate([], {}), { code: "GPUError" });
  assert.equal(closed, 1);
  assert.deepEqual(engine.can, { context: 2048, think: true }, "what it announced holds until it opens again");
});

test("W115 · a message has no bound of the page", async () => {
  const html = await readFile(`${site}/index.html`, "utf8");
  assert.doesNotMatch(html.match(/<textarea[^>]*id="message"[^>]*>/)[0], /maxlength/);
});

test("W10 · the device decides the path, and large models are never promised", async () => {
  const { choose, inspect } = await load("machine.mjs");
  const { fit, models } = await load("models.mjs");
  const adapter = (software) => ({
    info: { vendor: "acme", architecture: "one", isFallbackAdapter: software },
    limits: { maxBufferSize: 2 ** 28, maxStorageBufferBindingSize: 2 ** 27 },
  });
  const browser = (found) => ({ gpu: { requestAdapter: async () => found }, hardwareConcurrency: 8 });
  const wasm = { Suspending: class {}, promising() {}, validate: (code) => WebAssembly.validate(code) };
  // The vector module that the engine loads decides, not a probe of the page.
  const vector = () => readFile(`${site}/engine/simd.wasm`);
  const path = async (from, to, module = vector) => choose(await inspect(from, to, module)).path;
  assert.equal(await path(browser(adapter(false)), wasm), "webgpu");
  assert.equal(await path(browser(adapter(true)), wasm), "simd");
  assert.equal(await path(browser(null), wasm), "simd");
  assert.equal(await path({}, wasm), "simd");
  assert.equal(await path(browser(adapter(false)), { ...wasm, promising: undefined }), "simd");
  assert.equal(await path({}, { validate: () => false }), "scalar");
  assert.equal(await path({}, wasm, async () => new ArrayBuffer(0)), "scalar");
  const found = await inspect(browser(adapter(false)), wasm, vector);
  assert.equal(found.gpu.name, "acme one");
  // What no engine of the page runs is never offered, whatever the card.
  for (const model of models)
    assert.equal(fit(model, found).fits === "no", !model.engine, model.name);
});

test("W20 · Auto picks the largest model that surely fits, the menu closes what cannot open", async () => {
  const { fit, models, pick, size } = await load("models.mjs");
  assert.deepEqual(models.map(({ bytes }) => size(bytes)), ["237 MiB", "409 MiB", "906 MiB", "1.9 GiB", "5.6 GiB"]);
  // As if an engine ran them all: the choice depends on the device alone.
  const all = models.map((model) => ({ ...model, engine: "any" }));
  const card = { gpu: { software: false, binding: 2 ** 31 }, memory: 8, mobile: false, saveData: false };
  const chosen = (device, list = all) => pick({ ...card, ...device }, list).model.id;
  assert.equal(chosen({ memory: 32 }), "27b");
  assert.equal(chosen({ memory: 16 }), "9b");
  assert.equal(chosen({ memory: 8 }), "9b");
  assert.equal(chosen({ memory: 4 }), "4b");
  assert.equal(chosen({ memory: 2 }), "2b");
  assert.equal(chosen({ memory: null }), "1.7b");
  // The largest table of the 4B is past this limit, and not the one of the 2B.
  assert.equal(chosen({ memory: 32, gpu: { software: false, binding: 2 ** 27 } }), "2b");
  assert.equal(chosen({ memory: 32, gpu: { software: true, binding: 2 ** 31 } }), "1.7b");
  assert.equal(chosen({ memory: 32, gpu: null }), "1.7b");
  assert.equal(chosen({ memory: 32, mobile: true }), "1.7b");
  assert.equal(chosen({ memory: 32, saveData: true }), "1.7b");
  // Memory that no browser tells leaves the menu open, and Auto careful.
  assert.equal(fit(all[1], { ...card, memory: null }).fits, "unknown");
  assert.equal(fit(all.at(-1), { ...card, gpu: { software: false, binding: 2 ** 28 } }).fits, "no");
  // With the engines of this page.
  assert.ok(models.find((model) => model.id === chosen({ memory: 32 }, models)).engine);
});

test("W15 · a download is counted as it comes, and a file that the browser keeps needs no network", async (t) => {
  const { download, forget, kept, obtain, saved } = await load("chat/model.mjs");
  const model = { address: "https://huggingface.co/prism-ml/any/resolve/0/any.gguf", bytes: 12 };
  const other = { ...model, address: "https://huggingface.co/prism-ml/any/resolve/0/other.gguf" };
  const asked = [];
  let body = "too short";
  t.mock.method(globalThis, "fetch", async (address, options) => {
    asked.push(address);
    assert.deepEqual([options.credentials, options.referrerPolicy], ["omit", "no-referrer"]);
    return typeof body === "function" ? body(options.signal) : new Response(body);
  });
  // With no storage in the browser, the file is counted and given to the visit.
  const seen = [];
  await assert.rejects(download(model, (size) => seen.push(size)), { message: "Unavailable" });
  assert.deepEqual([seen, await kept(model)], [[9], false]);
  body = "more than the file has";
  await assert.rejects(download(model, () => {}), { message: "Unavailable" });
  // A browser that keeps files takes this one whole or not at all.
  const held = new Map();
  let full = false;
  globalThis.caches = { open: async () => ({
    match: async (address) => held.has(address) ? new Response(held.get(address)) : undefined,
    put: async (address, answer) => {
      const file = await answer.blob();
      if (full) throw new DOMException("no room", "QuotaExceededError");
      held.set(address, file);
    },
    delete: async (address) => held.delete(address),
  }) };
  t.after(() => delete globalThis.caches);
  for (const wrong of ["too short", "more than the file has"]) {
    body = wrong;
    asked.length = 0;
    await assert.rejects(download(model, () => {}), wrong);
    assert.deepEqual([asked.length, held.size], [1, 0], "nothing is kept, and nothing asked again");
  }
  body = "twelve bytes";
  asked.length = 0;
  assert.equal(await (await download(model, () => {})).text(), body);
  assert.equal(await (await obtain(model, () => {})).text(), body);
  assert.deepEqual([asked.length, await kept(model), held.size], [1, true, 1]);
  // Each model keeps its own file, and forgetting one leaves the others.
  await download(other, () => {});
  await forget(model);
  assert.deepEqual([await kept(model), await kept(other)], [false, true]);
  held.set(model.address, new Blob(["half"]));
  assert.equal(await saved(model), null, "a file of another length is not the model");
  // A browser with no room for it refuses the write: the file is not asked again.
  held.clear();
  full = true;
  asked.length = 0;
  const counts = [];
  assert.equal(await (await download(model, (size) => counts.push(size))).text(), body);
  assert.deepEqual([asked.length, held.size, counts.at(-1), new Set(counts).size], [1, 0, 12, counts.length]);
  full = false;
  // Two tabs take the same model at once: the one that is stopped leaves the file that the other keeps.
  const stop = new AbortController();
  body = (signal) => new Response(new ReadableStream({
    start(out) {
      out.enqueue(new TextEncoder().encode("half"));
      signal.addEventListener("abort", () => out.error(signal.reason));
    },
  }));
  const first = download(model, () => {}, stop.signal);
  body = "twelve bytes";
  await download(model, () => {});
  stop.abort();
  await assert.rejects(first, { name: "AbortError" });
  assert.equal(await (await saved(model)).text(), body);
});

test("W11 · the page downloads the files that the project pins", async () => {
  const { files } = await load("files.mjs");
  const script = await readFile(new URL("../../scripts/fetch_pinned_model.sh", import.meta.url), "utf8");
  const revision = script.match(/weights_revision=(\w+)/)[1];
  // The address of the 1.7B is the one the page used before: a file already kept is not asked again.
  assert.equal(files["1.7b"].address, `https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/resolve/${revision}/Bonsai-1.7B-Q1_0.gguf`);
  assert.ok(script.includes(`Bonsai-1.7B-Q1_0.gguf ${files["1.7b"].bytes}`));
});
