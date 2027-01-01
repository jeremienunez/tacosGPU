// What stands in for a model in the tests of the web module: a page whose worker answers at
// once, and a worker of the build beside an engine that records what it is asked. No test here.
import assert from "node:assert/strict";
import { copyFile, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

export const dir = resolve(process.argv[2] ?? "artifacts/web");
export const { loadBonsai, BonsaiError } = await import(pathToFileURL(dir + "/index.mjs"));
// The ways to compute, with all that each asks of its caller beside the context; then the
// context that the kernels of the device hold.
export const AUTO = { backend: "auto" };
export const DEVICE = { backend: "webgpu", precision: "int8", gpuBudgetBytes: 2 ** 32 - 1 };
export const KERNELS = 512;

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
        ? { type: "ready", backend: "simd", context: message.context, room: message.context, ...ready }
        : { type: "done", tail: "", ...done };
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
  t.mock.method(WebAssembly, "instantiate", async () => ({ instance: { exports } }));
  return { posted, fetched, send: await started(t, posted, from) };
}

// The worker alone: what it posts, and how a message reaches it.
export async function started(t, posted, from = dir) {
  globalThis.self = { postMessage: message => posted.push(message) };
  t.after(() => { delete globalThis.self; });
  await import(pathToFileURL(from + "/worker.mjs").href + "?case=" + cases++);
  return data => self.onmessage({ data });
}

// An engine without a model. Its file declares `declared` tokens; `refused` is what it says of
// any context, and `status` how each of its generations ends.
export function engine(file, { declared = 32768, refused = 0, status = () => 0 } = {}) {
  const seen = { contexts: [], quotas: [] };
  const run = (bytes, quota) => (seen.quotas.push(quota), status());
  const exports = {
    memory: { buffer: new ArrayBuffer(file.size + 4096) }, simd: () => 0,
    model_bytes: () => file.size, reserve_file: () => 1, seal: () => 0,
    declared_context: () => declared,
    choose_context: context => (seen.contexts.push(context), refused),
    // What one request may send is counted by the engine from its context.
    request_bytes: () => seen.contexts.at(-1) * 3,
    prompt_buffer: () => 1, generate: run, chat: run,
    // What the kernels of the device hold, as every binary of the build says it.
    device_admits: context => (context === KERNELS ? 0 : 7),
  };
  return { seen, exports };
}

// The worker of the build in a folder where `globalThis.standIn` prepares the device.
export async function withDevice(t, prepare) {
  const stage = await mkdtemp(join(tmpdir(), "tacosgpu-worker-"));
  t.after(() => rm(stage, { recursive: true }));
  await mkdir(join(stage, "gpu"));
  await copyFile(dir + "/worker.mjs", join(stage, "worker.mjs"));
  await writeFile(join(stage, "gpu", "generation.mjs"),
    "export const prepare = (...given) => globalThis.standIn(...given);\n");
  globalThis.standIn = prepare;
  t.after(() => { delete globalThis.standIn; });
  return stage;
}

// A runtime without JSPI.
export function withoutJSPI(t) {
  const before = Object.getOwnPropertyDescriptor(WebAssembly, "Suspending");
  Object.defineProperty(WebAssembly, "Suspending", { value: undefined, configurable: true });
  t.after(() => {
    if (before) Object.defineProperty(WebAssembly, "Suspending", before);
    else delete WebAssembly.Suspending;
  });
}
