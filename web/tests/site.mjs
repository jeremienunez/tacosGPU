// The built home page under Node: files, pictures, conversation, model file
// and the choice for the device. site-browser.mjs runs it in Chrome.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile, readdir } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { desk } from "./site-paper.mjs";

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
  assert.deepEqual(memory({ bytes: 365742784, whole: null }), { value: "349", name: "MiB RAM", share: null });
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
        return { text: "ok", account: backend === "webgpu" ? { card: { bytes: 360000000, whole: 7000000000 } } : { memory: 260000000 } };
      },
    };
  };
  const engine = new Engine(new Blob(["model"]), record, { path: "webgpu" }, start);
  // Before it is open, what the records of the file say.
  assert.deepEqual([engine.can, engine.card], [{ context: record.context, think: false }, { bytes: record.fixed, whole: record.whole }]);
  await assert.rejects(engine.generate([], {}), { code: "Cancelled" });
  assert.deepEqual(engine.memory(), { bytes: record.fixed, whole: record.whole });
  stop = false;
  await engine.generate([], {});
  await engine.generate([], {});
  // The engine writes no default: the page gives its path, its plan and the context of the file.
  const given = ["webgpu", { ...PLAN, "kv-format": "f32" }, record.context];
  assert.deepEqual(opened.map(({ backend, settings, context }) => [backend, settings, context]), [given, given]);
  assert.equal(PLAN["gpu-budget-bytes"], undefined, "the card alone limits what it takes");
  assert.deepEqual(engine.memory(), { bytes: 360000000, whole: 7000000000 });
  // Asked for the card, opened on the processor: the figures follow what opened.
  backend = "simd";
  const fallen = new Engine(new Blob(["model"]), record, { path: "webgpu" }, start);
  await fallen.open();
  assert.deepEqual(fallen.memory(), { bytes: 5, whole: null });
  await fallen.generate([], {});
  assert.deepEqual(fallen.memory(), { bytes: 260000000, whole: null });
  // Picked for itself, the processor reads the format of the keys and values, and no plan of a card.
  for (const [path, asked] of [["simd", "auto"], ["scalar", "scalar"]]) {
    await new Engine(new Blob(["model"]), record, { path }, start).generate([], {});
    const { backend, settings } = opened.at(-1);
    assert.deepEqual([backend, settings], [asked, { "kv-format": "f32" }]);
  }
});

test("W144 · the prompt of a hybrid is read by batches where the browser can, and there alone", async () => {
  const { Engine, PLAN } = await load("chat/engine.mjs");
  const { files } = await load("files.mjs");
  const language = new Set(["packed_4x8_integer_dot_product"]);
  const given = async (id, path, features) => {
    let asked;
    const start = async (_file, { context, settings }) => ((asked = settings), { backend: path, context, thinks: true, dispose() {} });
    await new Engine(new Blob(["model"]), files[id], { path }, start, features).open();
    return asked;
  };
  // A hybrid keeps its keys and values in 4 bits on a card, and the 1.7B in floats everywhere.
  for (const id of ["2b", "4b", "9b"]) {
    const plan = { ...PLAN, "kv-format": "h4" };
    assert.deepEqual(await given(id, "webgpu", language), { ...plan, batch: PLAN.steps }, id);
    for (const without of [new Set(), undefined]) assert.deepEqual(await given(id, "webgpu", without), plan, id);
  }
  // The engine refuses batches for the 1.7B, and a processor has none.
  assert.deepEqual(await given("1.7b", "webgpu", language), { ...PLAN, "kv-format": "f32" });
  assert.deepEqual(await given("1.7b", "simd", language), { "kv-format": "f32" });
});

test("W115 · every path opens the context of the file, once, and a refusal is the answer", async () => {
  const { Engine } = await load("chat/engine.mjs");
  const { files } = await load("files.mjs");
  for (const path of ["webgpu", "simd", "scalar"]) {
    const asked = [];
    let refusal;
    const start = async (_file, { context }) => {
      asked.push(context);
      if (refusal) throw Object.assign(new Error(refusal.code), refusal);
      return { backend: path, context, thinks: false, dispose() {} };
    };
    const engine = new Engine(new Blob(["model"]), files["1.7b"], { path }, start);
    await engine.open();
    assert.deepEqual([asked, engine.can.context], [[32768], 32768]);
    // No smaller context is asked for in its place.
    for (refusal of [{ code: "InsufficientMemory", setting: "context" }, { code: "DeviceLimits" }]) {
      engine.close();
      asked.length = 0;
      await assert.rejects(engine.open(), { code: refusal.code });
      assert.deepEqual(asked, [32768]);
    }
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
  const engine = new Engine(new Blob(["x"]), files["2b"], { path: "webgpu" }, start);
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
  // Nothing surely opens but the model that runs on every path: the card of a browser tells no memory.
  assert.deepEqual(models.filter((model) => fit(model, found).fits === "yes").map(({ id }) => id), ["1.7b"]);
  // The processor stands in for the card with the 1.7B alone, and the menu says so.
  const { ways } = await load("machine.mjs");
  assert.equal(ways(found).find(({ id }) => id === "webgpu").why, "The graphics card. When it cannot, Bonsai 1.7B runs on the processor.");
});

test("W20 · the menu keeps the choice of the visitor while it can open, and Auto otherwise", async (t) => {
  const { models, size } = await load("models.mjs");
  assert.deepEqual(models.map(({ bytes }) => size(bytes)), ["237 MiB", "409 MiB", "906 MiB", "1.9 GiB", "5.6 GiB"]);
  const { Picker } = await load("chat/picker.mjs");
  const { get } = desk(t);
  const card = { gpu: { software: false, binding: 2 ** 31 }, suspends: true, simd: true, mobile: false };
  const used = [];
  const picker = new Picker({ onModel: ({ id }) => used.push(id), onPath() {} });
  picker.look(card);
  assert.deepEqual(used, ["1.7b"], "Auto keeps the model that opens everywhere");
  get("model-list").onchange({ target: { value: "9b" } });
  assert.equal(used.at(-1), "9b", "a larger one is a click away");
  // On the processor by choice, then back on the card.
  get("paths").onchange({ target: { value: "cpu" } });
  assert.equal(used.at(-1), "1.7b");
  get("paths").onchange({ target: { value: "auto" } });
  assert.equal(used.at(-1), "9b");
});

// The console on paper, with its menu and the real module. Only the worker is played: it opens
// the published files and refuses any other, as the engine does.
async function onPaper(t) {
  const { models } = await load("models.mjs");
  const { Chat } = await load("chat/chat.mjs");
  const { Picker } = await load("chat/picker.mjs");
  const { get } = desk(t);
  const published = (size) => models.some(({ bytes }) => bytes === size);
  const engine = { asked: [], ended: 0, knows: published, reply: (answer) => queueMicrotask(answer) };
  globalThis.Worker = class {
    postMessage({ file, context }) {
      engine.asked.push([file.size, context]);
      const known = engine.knows(file.size);
      engine.reply(() => this.onmessage({ data: known ? { type: "ready", backend: "webgpu", context, thinks: true, room: 1 }
        : { type: "error", code: "InvalidModel", says: "this is not a published file that the module takes" } }));
    }
    terminate() { engine.ended += 1; }
  };
  t.after(() => delete globalThis.Worker);
  const read = [];
  const view = { used: 0, rings: { fit() {} }, check: (file) => read.push(file.size), engine() {}, show() {}, load() {}, rest() {},
    progress() {}, clear() {} };
  const chat = new Chat(view, { on: false }, { look() {} });
  const picker = (chat.picker = new Picker({ onModel: (model) => chat.use(model), onPath: (way) => chat.route(way) }));
  const card = { gpu: { software: false, binding: 2 ** 31 }, suspends: true, simd: true, mobile: false };
  const of = Object.fromEntries(models.map((model) => [model.id, model]));
  const settle = () => new Promise((done) => setImmediate(done));
  // A file of the disk, as the browser gives it: only its length is read here.
  const disk = (bytes) => new (class extends Blob { get size() { return bytes; } })();
  const open = async (bytes) => {
    get("file").files = [disk(bytes)];
    get("file").onchange();
    await settle();
  };
  const state = () => get("console").dataset.state;
  const checked = () => get("model-list").children.map((row) => row.children[0]).find((input) => input.checked).value;
  return { chat, picker, card, of, get, engine, read, open, settle, state, checked };
}

test("W116 · a file from the disk is the model of its weight, and one that is closed is not read", async (t) => {
  const { chat, picker, card, of, get, engine, read, open, state, checked } = await onPaper(t);
  // The browser keeps the file of the 1.7B, and no other.
  globalThis.caches = { open: async () => ({ match: async (address) => address === of["1.7b"].address ? new Response("kept") : undefined }) };
  t.after(() => delete globalThis.caches);
  picker.look(card);
  await chat.look();
  assert.equal(get("get").textContent, "Open the saved model");
  await open(of["4b"].bytes);
  assert.deepEqual([chat.model.id, checked(), state()], ["4b", "4b", "ready"]);
  assert.equal(get("model-name").textContent, "Bonsai 2 4B");
  assert.equal(get("message").placeholder, "Write to Bonsai 2 4B");
  assert.deepEqual(engine.asked, [[of["4b"].bytes, of["4b"].context]]);
  assert.deepEqual([get("get").textContent, get("forget").hidden], ["Load Bonsai 2 4B, 906 MiB", true], "the kept file is not its own");
  // On a phone the 27B has the reason of the menu, before anything of it is read: the open model
  // stays.
  picker.look({ ...card, mobile: true });
  await open(of["27b"].bytes);
  assert.equal(get("trouble").textContent, "Bonsai 2.5 27B does not open here: on a computer with a graphics card only.");
  picker.look(card);
  assert.deepEqual([engine.asked.length, read.length, chat.model.id, state()], [1, 1, "4b", "ready"]);
  // A file of another weight is left to the engine, and no model is named for it.
  await open(1234);
  assert.equal(get("trouble").textContent, "This file was refused. The engine says: this is not a published file that the module takes.");
  assert.deepEqual([engine.asked.length, chat.model.id, state()], [2, "4b", "empty"]);
  // Where the menu closes a model, so does its file.
  for (const [close, model, why] of [
    [() => picker.look({ ...card, mobile: true, suspends: false }), "4b", "needs a browser with JSPI, such as Chrome"],
    [() => (picker.look(card), get("paths").onchange({ target: { value: "cpu" } })), "9b", "needs a graphics card, through WebGPU"]]) {
    close();
    await open(of[model].bytes);
    assert.equal(get("trouble").textContent, `${of[model].name} does not open here: ${why}.`);
    assert.deepEqual([engine.asked.length, chat.model.id], [2, "1.7b"]);
  }
  // A file of the model in use leaves Auto where it is.
  picker.choice = "auto";
  picker.look(card);
  await open(of["1.7b"].bytes);
  assert.deepEqual([chat.model.id, checked(), state()], ["1.7b", "auto", "ready"]);
  const ended = engine.ended;
  get("model-list").onchange({ target: { value: "2b" } });
  assert.equal(engine.ended, ended + 1, "the engine of the model left behind ends");
});

test("W15 · a kept file that the engine refuses is not kept, and one from the disk forgets nothing", async (t) => {
  const { chat, picker, card, of, get, open, state } = await onPaper(t);
  const held = new Map([[of["1.7b"].address, "kept"]]);
  globalThis.caches = { open: async () => ({ match: async (address) => held.has(address) ? new Response(held.get(address)) : undefined,
    delete: async (address) => held.delete(address) }) };
  t.after(() => delete globalThis.caches);
  picker.look(card);
  await open(1234);
  assert.deepEqual([held.size, state()], [1, "empty"]);
  // Twelve bytes under the name of a model of twelve bytes, and refused.
  const bad = { ...of["9b"], bytes: 12 };
  held.set(bad.address, "twelve bytes");
  chat.use(bad);
  await chat.fetch();
  assert.deepEqual([held.has(bad.address), held.size, state(), get("forget").hidden], [false, 1, "empty", true]);
  assert.match(get("trouble").textContent, /not the file that the page expects for Bonsai 2 9B/);
});

test("W116 · a card that the first answer missed is asked again when the menu opens", async (t) => {
  const { Picker } = await load("chat/picker.mjs");
  const { get } = desk(t);
  let asked = 0;
  const adapter = { info: { vendor: "acme" }, limits: { maxBufferSize: 2 ** 31, maxStorageBufferBindingSize: 2 ** 31 } };
  const browser = { gpu: { requestAdapter: async () => (asked++, asked > 1 ? adapter : null) } };
  const cards = [];
  const picker = new Picker({ onModel() {}, onPath() {}, onCard: (found) => cards.push(found.gpu.name) }, undefined, browser);
  picker.look({ gpu: null, suspends: true, simd: true, mobile: false });
  const closed = () => get("model-list").children.map((row) => row.children[0]).filter((input) => input.disabled).map(({ value }) => value);
  const webgpu = () => get("paths").children.map((row) => row.children[0]).find(({ value }) => value === "webgpu").disabled;
  const openMenu = async () => {
    get("model-menu").hidden = true;
    get("model").onclick();
    await new Promise((done) => setImmediate(done));
  };
  assert.deepEqual([closed(), webgpu()], [["2b", "4b", "9b", "27b"], true]);
  await openMenu();
  assert.deepEqual([asked, cards, closed()], [1, [], ["2b", "4b", "9b", "27b"]], "still none: the next opening asks again");
  // A question left before the card answered: its answer keeps the engine that it has.
  get("model").disabled = true;
  await openMenu();
  assert.deepEqual([asked, cards, closed()], [2, [], ["2b", "4b", "9b", "27b"]]);
  get("model").disabled = false;
  await openMenu();
  assert.deepEqual([asked, cards, closed(), webgpu()], [3, ["acme"], [], false]);
  await openMenu();
  assert.equal(asked, 3, "a card that was found is not asked for again");
});

test("W20 · a model chosen while another downloads or opens leaves nothing of the other", { timeout: 5_000 }, async (t) => {
  const { chat, of, get, engine, settle, state } = await onPaper(t);
  let stopped = false;
  t.mock.method(globalThis, "fetch", async (address, { signal }) => new Response(new ReadableStream({
    start(out) {
      signal.addEventListener("abort", () => (stopped = true, out.error(signal.reason)));
    },
  })));
  // The first question can come before the device is known, and with it the choice of the menu.
  const first = chat.fetch();
  await settle();
  chat.use(of["9b"]);
  await first;
  assert.deepEqual([stopped, engine.asked.length, state(), get("trouble").textContent], [true, 0, "empty", ""]);
  // The same while the engine reads a file: what it opens, or refuses, is nobody's.
  let ready;
  engine.reply = (answer) => (ready = answer);
  globalThis.caches = { open: async () => ({ match: async () => new Response("a".repeat(12)) }) };
  t.after(() => delete globalThis.caches);
  for (const opens of [true, false]) {
    [engine.knows, ready] = [() => opens, undefined];
    chat.use({ ...of["9b"], bytes: 12 });
    const reading = chat.fetch();
    while (!ready) await settle();
    chat.use(of["4b"]);
    ready();
    await reading;
    assert.deepEqual([chat.engine, state(), get("trouble").textContent], [null, "empty", ""], `opens: ${opens}`);
  }
  assert.equal(engine.ended, 2, "what was read is given back");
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
  // A browser that kept a file and refuses to open it again has none: it is downloaded.
  globalThis.caches = { open: async () => ({ match: async () => { throw new DOMException("too large", "UnknownError"); } }) };
  assert.deepEqual([await kept(model), await saved(model)], [false, null]);
  assert.equal(await (await obtain(model, () => {})).text(), body);
});

test("W11 · the page downloads the files that the project pins", async () => {
  const { files } = await load("files.mjs");
  const script = await readFile(new URL("../../scripts/fetch_pinned_model.sh", import.meta.url), "utf8");
  const revision = script.match(/weights_revision=(\w+)/)[1];
  // The address of the 1.7B is the one the page used before: a file already kept is not asked again.
  assert.equal(files["1.7b"].address, `https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/resolve/${revision}/Bonsai-1.7B-Q1_0.gguf`);
  assert.ok(script.includes(`Bonsai-1.7B-Q1_0.gguf ${files["1.7b"].bytes}`));
});
