// What stands in for a model in the tests of the web module: a page whose worker answers at
// once, and a worker of the build beside an engine that records what it is asked. No test here.
import assert from "node:assert/strict";
import { copyFile, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export const dir = resolve(process.argv[2] ?? "artifacts/web");
export const { loadBonsai, BonsaiError } = await import(pathToFileURL(dir + "/index.mjs"));
// The ways to compute, with all that each asks of its caller beside the context.
export const AUTO = { backend: "auto", settings: { "kv-format": "f32" } };
export const CARD = { backend: "webgpu", settings: { activation: "int8", "activation-group": 32,
  "kv-format": "f32", "kv-home": "card", placement: "card", steps: 8, lanes: 16 } };

// A file of the length of the pinned one, without its bytes.
export class SizedBlob extends Blob {
  get size() { return 248302272; }
}

// A refusal by its code, which names this setting, or none.
export const refusal = (code, setting) => e => {
  assert.ok(e instanceof BonsaiError, String(e));
  assert.deepEqual([e.code, e.setting], [code, setting]);
  return true;
};

// A page whose worker is never created.
export function noWorker(t) {
  globalThis.Worker = class { constructor() { assert.fail("a worker was created"); } };
  t.after(() => { delete globalThis.Worker; });
}

// A page whose worker answers each message at once. `ready` completes what it says of a module.
export function answering(t, ready = {}, done = { stop: "limit" }) {
  const sent = [];
  globalThis.Worker = class {
    postMessage(message) {
      sent.push(message);
      const reply = message.type === "load"
        ? { type: "ready", backend: "simd", context: message.context, room: message.context, thinks: false, ...ready }
        : { type: "done", tail: "", part: "answer", ...done };
      queueMicrotask(() => this.onmessage({ data: reply }));
    }
    terminate() {}
  };
  t.after(() => { delete globalThis.Worker; });
  return sent;
}

let cases = 0;
// One worker of the build for one case: its module keeps the state of its one creation.
export async function worker(t, exports, from = dir) {
  const posted = [];
  const fetched = [];
  t.mock.method(globalThis, "fetch", async url => {
    fetched.push(url.pathname.split("/").at(-1));
    return new Response(new Uint8Array());
  });
  t.mock.method(WebAssembly, "validate", () => false);
  // The engine is given the page that it speaks to, as the module of the build is.
  t.mock.method(WebAssembly, "instantiate", async (_, { env }) => (exports.page = env, { instance: { exports } }));
  return { posted, fetched, send: await started(t, posted, from) };
}

// The worker alone: what it posts, and how a message reaches it.
export async function started(t, posted, from = dir) {
  globalThis.self = { navigator: {}, postMessage: message => posted.push(message) };
  t.after(() => { delete globalThis.self; });
  await import(pathToFileURL(from + "/worker.mjs").href + "?case=" + cases++);
  return data => self.onmessage({ data });
}

// An engine without a model. Its file declares `declared` tokens; `refused` is why it takes no
// context, `status` how each of its generations ends, `takes` whether it serves that file, and
// `thinks` whether its answers may think first.
export function engine(file, { declared = 32768, refused, status = () => 0, takes = true, thinks = false } = {}) {
  const seen = { lines: [], contexts: [], quotas: [], thinking: [] };
  const memory = { buffer: new ArrayBuffer(2 ** 16) };
  const run = (bytes, quota) => (seen.quotas.push(quota), status());
  // Say why, where the page reads it, before the export returns.
  const refuse = ({ word, ...reason }) => {
    const text = new TextEncoder().encode(JSON.stringify(reason));
    new Uint8Array(memory.buffer).set(text);
    exports.page.refused(0, text.length);
    return word;
  };
  let given;
  const exports = {
    memory, simd: () => 0, prompt_buffer: () => 1,
    // The settings come before the file, a line for each one that the page gives.
    choose: bytes => {
      const lines = new TextDecoder().decode(new Uint8Array(memory.buffer, 1, bytes));
      seen.lines.push(lines);
      given = Number(/^context=([0-9]+)$/m.exec(lines)?.[1]);
      return 0;
    },
    load: size => {
      assert.equal(size, BigInt(file.size));
      seen.contexts.push(given || declared);
      return refused ? refuse(refused) : 0;
    },
    declared_context: () => declared,
    // What one request may send is counted by the engine from its context.
    request_bytes: () => seen.contexts.at(-1) * 3,
    generate: run,
    chat: (bytes, quota, think) => (seen.thinking.push(think), run(bytes, quota)),
    thinks: () => Number(thinks),
    takes: size => takes && size === BigInt(file.size),
  };
  return { seen, exports };
}

// The refusals of a context, each with the word that its export gives.
export const NO_ROOM = { word: 4, code: "InsufficientMemory", setting: "context" };
export const OUTSIDE = { word: 6, code: "InvalidContext", setting: "context" };
// The quota of a request that gives none.
export const NONE = 2n ** 64n - 1n;

// The worker of the build in a folder where `find` answers for the graphics card of the browser.
export async function withCard(t, find) {
  const stage = await mkdtemp(join(tmpdir(), "tacosgpu-worker-"));
  t.after(() => rm(stage, { recursive: true }));
  await mkdir(join(stage, "gpu"));
  await copyFile(dir + "/worker.mjs", join(stage, "worker.mjs"));
  await writeFile(join(stage, "gpu", "find-card.mjs"), "export class CardFailure extends Error {}\n" +
    "export const find = async gpu => globalThis.standIn(CardFailure, gpu);\n");
  globalThis.standIn = find;
  t.after(() => { delete globalThis.standIn; });
  return stage;
}

// A runtime with JSPI, or without: Node has none by default. An export that suspends answers later.
export function jspi(t, there = true) {
  const values = there ? { Suspending: function (call) { return call; },
    promising: call => async (...given) => call(...given) } : { Suspending: undefined, promising: undefined };
  for (const [name, value] of Object.entries(values)) {
    const before = Object.getOwnPropertyDescriptor(WebAssembly, name);
    Object.defineProperty(WebAssembly, name, { value, configurable: true, writable: true });
    t.after(() => {
      if (before) Object.defineProperty(WebAssembly, name, before);
      else delete WebAssembly[name];
    });
  }
}
