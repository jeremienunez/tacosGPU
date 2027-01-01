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
  const { GPU_BUDGET, GPU_PLAN } = await load("chat/engine.mjs");
  const { MIB } = await load("machine.mjs");
  assert.equal(BLOCK.weights / 8 + 2, BLOCK.packed);
  assert.equal(BLOCK.weights * 4, BLOCK.plain);
  assert.equal(PLAN.fixed + PLAN.cache, Math.round(GPU_PLAN / MIB));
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
  const { Dialogue, LIMIT } = await load("chat/dialogue.mjs");
  const asked = [];
  const engine = {
    room: 3,
    async generate(turns, { maxNewTokens }) {
      assert.equal(maxNewTokens, LIMIT);
      asked.push(turns.map((turn) => turn.text));
      if (turns.length > this.room) throw refused;
      return { text: `<think>\n\n</think>\n\nanswer ${asked.length}`, tokens: 2, stop: "eos" };
    },
  };
  const talk = new Dialogue();
  assert.equal((await talk.ask(engine, "one")).dropped, 0);
  assert.equal((await talk.ask(engine, "two")).dropped, 0);
  assert.equal((await talk.ask(engine, "three")).dropped, 1);
  assert.deepEqual(asked.at(-1), ["two", "\n\nanswer 2", "three"]);
  const before = structuredClone(talk.turns);
  engine.room = 0;
  await assert.rejects(talk.ask(engine, "too long"), { code: "InvalidPrompt" });
  assert.deepEqual(talk.turns, before);
});

// An engine that counts as the real one does: a frame around each message, one token for each
// byte, and the end of the context. Its answers have `natural` tokens when nothing cuts them.
const counting = (context, natural) => ({
  can: { context, maxNewTokens: 128 },
  asked: [],
  async generate(turns, { maxNewTokens, onPrefill }) {
    const input = turns.reduce((all, { text }) => all + 5 + bytes(text).length, 3);
    if (input > context) throw refused;
    this.asked.push(turns.length);
    onPrefill?.(input);
    const room = context - input;
    const tokens = Math.min(natural, maxNewTokens, room);
    const stop = tokens === natural ? "eos" : tokens === maxNewTokens ? "limit" : "context";
    return { text: "x".repeat(tokens), tokens, stop };
  },
});

test("W12 · an answer is not cut short while an old exchange can leave", async () => {
  const { Dialogue } = await load("chat/dialogue.mjs");
  const system = "Give the answer in one sentence.";
  for (const order of [{}, { system }])
    for (const question of [1, 10, 20, 44, 90])
      for (const [natural, whole, stop] of [[1000, 128, "limit"], [100, 100, "eos"], [60, 60, "eos"]]) {
        const [engine, talk, heard] = [counting(512, natural), new Dialogue(), []];
        const name = `question of ${question}, answer of ${natural}, ${order.system ? "with" : "no"} system message`;
        for (let n = 0; n < 12; n++) {
          const input = [];
          const answer = await talk.ask(engine, "q".repeat(question), { onPrefill: (tokens) => input.push(tokens) }, order);
          assert.deepEqual([answer.tokens, answer.stop], [whole, stop], `${name}, number ${n}`);
          assert.equal(input.length, 1, "the page hears the count once");
          heard.push(input[0]);
          // The oldest exchange leaves only when the answer would not fit beside it.
          if (!answer.dropped) continue;
          const exchange = 5 + question + 5 + whole;
          assert.ok(input[0] + answer.dropped * exchange + 128 > 512, `${name}, number ${n}: ${answer.dropped} left too early`);
          assert.ok(engine.asked.at(-1) > 1, `${name}: the last exchange stays`);
        }
        assert.ok(Math.max(...heard) > 256, `${name}: the context is used`);
      }
});

test("W12 · a question longer than expected leaves one exchange more, and a cut is said", async () => {
  const { Dialogue, notes } = await load("chat/dialogue.mjs");
  const said = (answer) => notes(answer, 128).filter(Boolean);
  const [engine, talk] = [counting(512, 100), new Dialogue()];
  for (let n = 0; n < 4; n++) await talk.ask(engine, "q".repeat(10));
  // Nothing of the conversation fits beside this one: it is asked alone, and its answer is cut.
  const long = await talk.ask(engine, "q".repeat(480));
  assert.deepEqual([engine.asked.at(-1), long.stop, long.tokens], [1, "context", 24]);
  assert.deepEqual(said(long), ["cut at the end of the context", "the oldest messages were dropped to make room"]);
  // The context is full: the next question starts again with what fits.
  const next = await talk.ask(engine, "q".repeat(10));
  assert.deepEqual([next.stop, next.tokens, next.dropped], ["eos", 100, 1]);
  // Too long alone: refused, and the conversation stays as it was.
  const before = structuredClone([talk.turns, talk.taken]);
  await assert.rejects(talk.ask(engine, "q".repeat(600)), { code: "InvalidPrompt" });
  assert.deepEqual([talk.turns, talk.taken], before);
  assert.deepEqual(said({ stop: "limit", dropped: 0 }), ["cut at 128 tokens"]);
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
  const { Engine, GPU_BUDGET, GPU_PLAN, NOW } = await load("chat/engine.mjs");
  const opened = [];
  let stop = true;
  let backend = "webgpu";
  const start = async (_file, options) => {
    opened.push(options);
    return {
      backend,
      dispose() {},
      async generate() {
        if (stop) throw Object.assign(new Error("Cancelled"), { code: "Cancelled" });
        return { text: "ok", ...(backend === "webgpu" && { gpu: { gpuBytes: 360000000 } }) };
      },
    };
  };
  const engine = new Engine(new Blob(["model"]), "webgpu", start);
  await assert.rejects(engine.generate([], {}), { code: "Cancelled" });
  assert.deepEqual(engine.memory(), { bytes: GPU_PLAN, budget: GPU_BUDGET });
  stop = false;
  await engine.generate([], {});
  await engine.generate([], {});
  // The engine writes no default: the page gives its path, its precision and its context at
  // each opening.
  const given = ["webgpu", "int8", GPU_BUDGET, NOW.context];
  assert.deepEqual(opened.map(({ backend, precision, gpuBudgetBytes, context }) =>
    [backend, precision, gpuBudgetBytes, context]), [given, given]);
  assert.deepEqual(engine.memory(), { bytes: 360000000, budget: GPU_BUDGET });
  // Asked for the card, opened on the processor: the figures follow what opened.
  backend = "simd";
  const fallen = new Engine(new Blob(["model"]), "webgpu", start);
  await fallen.generate([], {});
  assert.deepEqual(fallen.memory(), { bytes: 5 + 512 * 224 * 1024, budget: null });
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
  // The study fixes files, plans and tables. The hashes name the same files.
  const study = await readFile(new URL("../../research/scaling/README.md", import.meta.url), "utf8");
  for (const model of models.slice(1)) {
    for (const value of [model.bytes, model.binding]) assert.ok(study.includes(value.toLocaleString("en")), `${model.name} ${value}`);
    assert.ok(study.includes((model.plan / 1048576).toLocaleString("en", { minimumFractionDigits: 2 })), model.name);
  }
  assert.deepEqual(models.map(({ bytes }) => size(bytes)), ["237 MiB", "906 MiB", "1.9 GiB", "5.6 GiB"]);
  // As if an engine ran them all: the choice depends on the device alone.
  const all = models.map((model) => ({ ...model, engine: "any" }));
  const card = { gpu: { software: false, binding: 2 ** 31 }, memory: 8, mobile: false, saveData: false };
  const chosen = (device, list = all) => pick({ ...card, ...device }, list).model.id;
  assert.equal(chosen({ memory: 32 }), "27b");
  assert.equal(chosen({ memory: 16 }), "9b");
  assert.equal(chosen({ memory: 8 }), "4b");
  assert.equal(chosen({ memory: 4 }), "1.7b");
  assert.equal(chosen({ memory: null }), "1.7b");
  assert.equal(chosen({ memory: 32, gpu: { software: false, binding: 2 ** 27 } }), "1.7b");
  assert.equal(chosen({ memory: 32, gpu: { software: true, binding: 2 ** 31 } }), "1.7b");
  assert.equal(chosen({ memory: 32, gpu: null }), "1.7b");
  assert.equal(chosen({ memory: 32, mobile: true }), "1.7b");
  assert.equal(chosen({ memory: 32, saveData: true }), "1.7b");
  // Memory that no browser tells leaves the menu open, and Auto careful.
  assert.equal(fit(all[1], { ...card, memory: null }).fits, "unknown");
  assert.equal(fit(all[3], { ...card, gpu: { software: false, binding: 2 ** 28 } }).fits, "no");
  // With the engines of this page.
  assert.match(pick({ ...card, memory: 32 }).why, /not in this engine yet/);
  assert.ok(models.find((model) => model.id === chosen({ memory: 32 }, models)).engine);
});

test("W15 · a download is refused unless it has the exact size, and a kept file needs no network", async (t) => {
  const { SIZE, download, kept, saved } = await load("chat/model.mjs");
  const seen = [];
  t.mock.method(globalThis, "fetch", async (address, options) => {
    assert.match(address, /^https:\/\/huggingface\.co\/prism-ml\//);
    assert.equal(options.credentials, "omit");
    return new Response("too short");
  });
  await assert.rejects(download((size) => seen.push(size)), { message: "Unavailable" });
  assert.deepEqual(seen, [9]);
  assert.equal(await kept(), false);
  const file = { size: SIZE };
  globalThis.caches = { open: async () => ({ match: async () => ({ blob: async () => file }) }) };
  t.after(() => delete globalThis.caches);
  assert.equal(await saved(), file);
  file.size = 4;
  assert.equal(await saved(), null);
});

test("W11 · the page downloads the file that the project pins", async () => {
  const { ADDRESS, SIZE } = await load("chat/model.mjs");
  const script = await readFile(new URL("../../scripts/fetch_pinned_model.sh", import.meta.url), "utf8");
  const revision = script.match(/weights_revision=(\w+)/)[1];
  assert.equal(ADDRESS, `https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/resolve/${revision}/Bonsai-1.7B-Q1_0.gguf`);
  assert.ok(script.includes(`Bonsai-1.7B-Q1_0.gguf ${SIZE}`));
});
