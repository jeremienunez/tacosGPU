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
  const { GPU_BUDGET } = await load("chat/engine.mjs");
  const { plan } = await load("files.mjs");
  const { MIB } = await load("machine.mjs");
  assert.equal(BLOCK.weights / 8 + 2, BLOCK.packed);
  assert.equal(BLOCK.weights * 4, BLOCK.plain);
  assert.equal(PLAN.fixed + PLAN.cache, Math.round(plan / MIB));
  assert.equal(PLAN.budget, GPU_BUDGET / MIB);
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
  // A card has a budget to fill. The processor path has none, and says so.
  assert.deepEqual(memory({ bytes: 360846312, budget: 402653184 }),
    { value: "344 / 384", name: "MiB VRAM", share: 360846312 / 402653184 });
  assert.deepEqual(memory({ bytes: 365742784, budget: null }), { value: "349", name: "MiB RAM, estimated", share: null });
});

test("W14 · the engine opens on the picked path and again after a stop", async () => {
  const { Engine, GPU_BUDGET, NOW, PLAN } = await load("chat/engine.mjs");
  const { files, plan } = await load("files.mjs");
  const opened = [];
  let stop = true;
  let backend = "webgpu";
  const start = async (_file, options) => {
    opened.push(options);
    return {
      backend,
      context: options.context,
      closed: stop,
      dispose() {},
      async generate() {
        if (stop) throw Object.assign(new Error("Cancelled"), { code: "Cancelled" });
        return { text: "ok", account: backend === "webgpu" ? { card: { bytes: 360000000 } } : {} };
      },
    };
  };
  const engine = new Engine(new Blob(["model"]), "webgpu", start);
  await assert.rejects(engine.generate([], {}), { code: "Cancelled" });
  assert.deepEqual(engine.memory(), { bytes: plan, budget: GPU_BUDGET });
  stop = false;
  await engine.generate([], {});
  await engine.generate([], {});
  // The engine writes no default: the page gives its path, its plan and its context at each opening.
  const given = ["webgpu", PLAN, NOW.context];
  assert.deepEqual(opened.map(({ backend, settings, context }) => [backend, settings, context]), [given, given]);
  assert.equal(PLAN["gpu-budget-bytes"], GPU_BUDGET);
  assert.deepEqual(engine.memory(), { bytes: 360000000, budget: GPU_BUDGET });
  // Asked for the card, opened on the processor: the figures follow what opened.
  backend = "simd";
  const fallen = new Engine(new Blob(["model"]), "webgpu", start);
  await fallen.generate([], {});
  assert.deepEqual(fallen.memory(), { bytes: 5 + NOW.context * files["1.7b"].slot, budget: null });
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
    return new Response(body);
  });
  // With no storage in the browser, the file is counted in memory.
  const seen = [];
  await assert.rejects(download(model, (size) => seen.push(size)), { message: "Unavailable" });
  assert.deepEqual([seen, await kept(model)], [[9], false]);
  body = "more than the file has";
  await assert.rejects(download(model, () => {}), { message: "Unavailable" });
  // A browser that keeps files takes this one as it comes, whole or not at all.
  const held = new Map();
  let refuses = false;
  let written = 0;
  globalThis.caches = { open: async () => ({
    match: async (address) => held.has(address) ? new Response(held.get(address)) : undefined,
    put: async (address, answer) => {
      written++;
      const file = await answer.blob();
      if (refuses) throw new Error("QuotaExceededError");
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
  // A browser that refuses to keep still gets the file, in memory.
  held.clear();
  refuses = true;
  asked.length = 0;
  assert.equal(await (await download(model, () => {})).text(), body);
  assert.deepEqual([asked.length, held.size], [2, 0]);
  // When the browser says that it has no room, it is not asked to write.
  Object.defineProperty(globalThis.navigator, "storage", { configurable: true, value: { estimate: async () => ({ quota: 100, usage: 95 }) } });
  t.after(() => delete globalThis.navigator.storage);
  asked.length = 0;
  written = 0;
  assert.equal(await (await download(model, () => {})).text(), body);
  assert.deepEqual([asked.length, written], [1, 0]);
});

test("W11 · the page downloads the files that the project pins", async () => {
  const { files } = await load("files.mjs");
  const script = await readFile(new URL("../../scripts/fetch_pinned_model.sh", import.meta.url), "utf8");
  const revision = script.match(/weights_revision=(\w+)/)[1];
  // The address of the 1.7B is the one the page used before: a file already kept is not asked again.
  assert.equal(files["1.7b"].address, `https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/resolve/${revision}/Bonsai-1.7B-Q1_0.gguf`);
  assert.ok(script.includes(`Bonsai-1.7B-Q1_0.gguf ${files["1.7b"].bytes}`));
});
