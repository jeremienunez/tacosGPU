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
  for (const name of modules) {
    const code = await readFile(`${site}/${name}`, "utf8");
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
  const { wall } = await load("pictures/walls.mjs");
  const text = "Local inference. Within your means. ";
  const [, first] = wall(1280, 400, bytes(text)).match(/data-block="0">.*?<path d="([^"]+)"/);
  const signs = [...first.matchAll(/a[\d.]+ [\d.]+ 0 0 ([01])/g)].map(([, up]) => Number(up));
  assert.equal(signs.length, 128);
  const back = Array.from({ length: 16 }, (_, i) =>
    signs.reduce((byte, _sign, j) => (j < 8 ? byte | (signs[j * 16 + i] << j) : byte), 0));
  assert.equal(new TextDecoder().decode(Uint8Array.from(back)), text.slice(0, 16));
});

test("a block never holds half a character", async () => {
  const { pack } = await load("pictures/block.mjs");
  assert.deepEqual(pack("é").bytes.slice(0, 3), [0xc3, 0xa9, 32]);
  assert.equal(pack("a".repeat(15) + "é").bytes[15], 32);
  assert.equal(pack("🌮🌮🌮🌮🌮").bytes.length, 16);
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

test("W13 · figures come from the times of the tokens", async () => {
  const { figures } = await load("chat/dialogue.mjs");
  assert.deepEqual(figures({ input: 20, read: 100, offsets: [600, 700, 800] }),
    { first: 600, speed: 10, reading: 40, used: 23 });
  assert.deepEqual(figures({ offsets: [] }), { first: null, speed: null, reading: null, used: 0 });
  const { count, curve, time } = await load("chat/figures.mjs");
  assert.deepEqual([count(null), count(3.456, 2), time(420), time(2500)], ["–", "3.46", "420 ms", "2.50 s"]);
  // Tokens handed over together share one point.
  assert.deepEqual(curve([0, 100, 100, 200]).map(([n]) => n), [3, 4]);
});

test("W14 · the engine opens on the picked path and again after a stop", async () => {
  const { Engine, GPU_BUDGET } = await load("chat/engine.mjs");
  const opened = [];
  let stop = true;
  const start = async (_file, options) => {
    opened.push(options);
    return {
      backend: "webgpu",
      dispose() {},
      async generate() {
        if (stop) throw Object.assign(new Error("Cancelled"), { code: "Cancelled" });
        return { text: "ok", gpu: { gpuBytes: 360846312 } };
      },
    };
  };
  const engine = new Engine(new Blob(["model"]), "webgpu", start);
  assert.equal(engine.memory(), 5 + 512 * 224 * 1024);
  await assert.rejects(engine.generate([], {}), { code: "Cancelled" });
  stop = false;
  await engine.generate([], {});
  await engine.generate([], {});
  assert.deepEqual(opened.map(({ backend, gpuBudgetBytes }) => [backend, gpuBudgetBytes]),
    [["webgpu", GPU_BUDGET], ["webgpu", GPU_BUDGET]]);
  assert.equal(engine.memory(), 360846312);
});

test("W10 · the device decides the path, and large models are never promised", async () => {
  const { choose, inspect, models, verdict } = await load("machine.mjs");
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
  assert.deepEqual(models.filter((model) => verdict(model, found) === "Runs now").map((m) => m.name), ["Bonsai 1.7B"]);
  for (const model of models.slice(1)) assert.match(verdict(model, found), /^Not in this build/);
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
