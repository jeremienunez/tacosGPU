// The context of the web module, without a model: what the page checks, what the worker
// asks of the engine, and what each refusal says. Run by module.mjs, on the same build.
import assert from "node:assert/strict";
import { copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const dir = resolve(process.argv[2] ?? "artifacts/web");
const { loadBonsai, BonsaiError } = await import(pathToFileURL(dir + "/index.mjs"));
const CONTEXT = "context";
const QUOTA = "maxNewTokens";
// The context that the stand-in engine gives to the kernels of its device.
const KERNELS = 512;
class SizedBlob extends Blob {
  get size() { return 248302272; }
}

test("refuse a context that is not a positive integer before creating a worker", async t => {
  globalThis.Worker = class { constructor() { assert.fail("a worker was created"); } };
  t.after(() => { delete globalThis.Worker; });
  const named = e => e instanceof BonsaiError && e.code === "InvalidContext" && e.setting === CONTEXT;
  for (const context of [0, -1, 1.5, NaN, Infinity, 2 ** 32, "512", null, {}]) {
    await assert.rejects(loadBonsai(new SizedBlob(), { context }), named);
  }
  // The module writes no default: without a context nothing is created, on any backend.
  await assert.rejects(loadBonsai(new SizedBlob()), named);
  await assert.rejects(loadBonsai(new SizedBlob(), {}), named);
  await assert.rejects(loadBonsai(new SizedBlob(), { backend: "scalar" }), named);
  await assert.rejects(loadBonsai(new SizedBlob(), { backend: "webgpu", gpuBudgetBytes: 2 ** 32 - 1 }), named);
});

test("the context goes to the worker once, and the quota has no bound of the page", async t => {
  const sent = [];
  globalThis.Worker = class {
    postMessage(message) {
      sent.push(message);
      const reply = message.type === "load"
        ? { type: "ready", backend: "simd", context: message.context, room: message.context }
        : { type: "done", stop: "limit", tail: "" };
      queueMicrotask(() => this.onmessage({ data: reply }));
    }
    terminate() {}
  };
  t.after(() => { delete globalThis.Worker; });
  const small = await loadBonsai(new SizedBlob(), { context: 512 });
  const chosen = await loadBonsai(new SizedBlob(), { context: 8192 });
  assert.deepEqual([small.context, chosen.context], [512, 8192]);
  assert.deepEqual(sent.map(message => message.context), [512, 8192]);
  // The module writes no default quota: a request without one is refused by the name of the
  // setting, and nothing is sent. Any quota that the context can hold is sent as it is.
  const named = e => e instanceof BonsaiError && e.code === "InvalidPrompt" && e.setting === QUOTA;
  await assert.rejects(chosen.generate("a"), named);
  await assert.rejects(chosen.generate("a", {}), named);
  for (const maxNewTokens of [1, 128, 129, 600, 8191]) await chosen.generate("a", { maxNewTokens });
  assert.deepEqual(sent.slice(2).map(message => message.limit), [1, 128, 129, 600, 8191]);
  for (const maxNewTokens of [0, -1, 1.5, NaN, Infinity, "8", null, 8192, 2 ** 40]) {
    await assert.rejects(chosen.generate("a", { maxNewTokens }), named);
  }
  assert.equal(sent.length, 7);
  // Under a smaller context the same quota is refused: the context alone decides.
  await assert.rejects(small.generate("a", { maxNewTokens: 600 }), named);
  await small.generate("a", { maxNewTokens: 511 });
  assert.equal(sent.at(-1).limit, 511);
});

let cases = 0;
// One worker for one case: the module holds the state of a single worker.
async function worker(t, exports, from = dir) {
  const posted = [];
  const fetched = [];
  t.mock.method(globalThis, "fetch", async url => {
    fetched.push(url.pathname.split("/").at(-1));
    return new Response(new Uint8Array());
  });
  t.mock.method(WebAssembly, "validate", () => false);
  t.mock.method(WebAssembly, "instantiate", async () => ({ instance: { exports } }));
  globalThis.self = { postMessage: message => posted.push(message) };
  t.after(() => { delete globalThis.self; });
  await import(pathToFileURL(from + "/worker.mjs").href + "?case=" + cases++);
  return { posted, fetched, send: data => self.onmessage({ data }) };
}

// A stand-in engine: it records the context asked and the quota of each request.
function engine(file, refusal = 0) {
  const seen = { contexts: [], quotas: [] };
  const exports = {
    memory: { buffer: new ArrayBuffer(file.size + 4096) }, simd: () => 0,
    model_bytes: () => file.size, reserve_file: () => 1, seal: () => 0,
    choose_context: context => (seen.contexts.push(context), refusal),
    // What one request may send is counted by the engine from its context.
    request_bytes: () => seen.contexts.at(-1) * 3,
    prompt_buffer: () => 1,
    generate: (bytes, quota) => (seen.quotas.push(quota), 0),
    // What the kernels of the device hold, as every binary of the build says it.
    device_admits: context => (context === KERNELS ? 0 : 7),
  };
  return { seen, exports };
}

test("the worker takes the context asked, and bounds a quota by it alone", async t => {
  const file = new Blob([new Uint8Array(17)]);
  const { seen, exports } = engine(file);
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, backend: "auto", context: 1024 });
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "scalar", context: 1024, room: 1024 * 3 }]);
  assert.deepEqual(seen.contexts, [1024]);
  const input = () => Uint8Array.of(97);
  for (const limit of [1, 129, 600, 1023]) await send({ type: "generate", input: input(), limit });
  assert.deepEqual(seen.quotas, [1, 129, 600, 1023]);
  assert.deepEqual(posted.splice(0).map(message => message.type), Array(4).fill("done"));
  // A request without a quota, or with one that leaves no place to a prompt, never reaches
  // the engine: the worker has no quota of its own to give.
  for (const limit of [undefined, 0, 1024, 1025, 2 ** 31]) await send({ type: "generate", input: input(), limit });
  assert.deepEqual(posted.splice(0), Array(5).fill({ type: "error", code: "InvalidPrompt" }));
  assert.equal(seen.quotas.length, 4);
  // The bytes of a request are bounded by what the engine counted for this context, and
  // by nothing written here: past 65,536 bytes a request is taken, past the count it is not.
  await send({ type: "generate", input: new Uint8Array(1024 * 3), limit: 1 });
  assert.deepEqual(posted.splice(0).map(message => message.type), ["done"]);
  await send({ type: "generate", input: new Uint8Array(1024 * 3 + 1), limit: 1 });
  assert.deepEqual(posted, [{ type: "error", code: "InvalidPrompt" }]);
  assert.equal(seen.quotas.length, 5);
});

// One test for each case: the worker of a test keeps the state of its one creation.
for (const context of [undefined, 0, 1.5, "512"]) {
  test(`without a context (${context}) the worker creates nothing, and names the setting`, async t => {
    const file = new Blob([new Uint8Array(17)]);
    const { seen, exports } = engine(file);
    const { posted, fetched, send } = await worker(t, exports);
    await send({ type: "load", file, backend: "auto", context });
    assert.deepEqual(posted, [{ type: "error", code: "InvalidContext", setting: CONTEXT }]);
    // No module is fetched, and the engine is asked for nothing.
    assert.deepEqual([fetched, seen.contexts], [[], []]);
  });
}

for (const [status, code] of [[4, "InsufficientMemory"], [6, "InvalidContext"]]) {
  test(code + " at creation names the setting, and no other context is tried", async t => {
    const file = new Blob([new Uint8Array(17)]);
    const { seen, exports } = engine(file, status);
    const { posted, send } = await worker(t, exports);
    await send({ type: "load", file, backend: "auto", context: 32768 });
    assert.deepEqual(posted.splice(0), [{ type: "error", code, setting: CONTEXT }]);
    assert.deepEqual(seen.contexts, [32768]);
    // The module was not created: it serves nothing.
    await send({ type: "generate", input: Uint8Array.of(97), limit: 1 });
    assert.deepEqual([posted, seen.quotas], [[{ type: "error", code: "Busy" }], []]);
  });
}

test("the WebGPU variant refuses another context before any device, and nothing stands in", async t => {
  const built = await readFile(dir + "/webgpu.wasm");
  // Node has no JSPI by default: an import that suspends is given as it is. The check of the
  // context comes before the first suspension, and before the device is asked for.
  for (const name of ["Suspending", "promising"]) {
    const before = Object.getOwnPropertyDescriptor(WebAssembly, name);
    const value = name === "Suspending" ? function (call) { return call; } : call => call;
    Object.defineProperty(WebAssembly, name, { value, configurable: true });
    t.after(() => {
      if (before) Object.defineProperty(WebAssembly, name, before);
      else delete WebAssembly[name];
    });
  }
  const fetched = [];
  t.mock.method(globalThis, "fetch", async url => {
    fetched.push(url.pathname.split("/").at(-1));
    return new Response(built);
  });
  const posted = [];
  globalThis.self = { postMessage: message => posted.push(message) };
  t.after(() => { delete globalThis.self; });
  const { prepare } = await import(pathToFileURL(dir + "/gpu/generation.mjs"));
  const env = { fragment() {}, prefill() {} };
  for (const context of [undefined, 1, 511, 513, 1024, 32768]) {
    await assert.rejects(prepare(env, 2 ** 32 - 1, "int8", context), { message: "UnsupportedContext" });
  }
  // Its own context passes that check: the next refusal is the one of the budget.
  await assert.rejects(prepare(env, 1, "int8", 512), { message: "InsufficientMemory" });
  await import(pathToFileURL(dir + "/worker.mjs").href + "?case=" + cases++);
  fetched.length = 0;
  const file = new Blob([new Uint8Array(17)]);
  await self.onmessage({ data: { type: "load", file, backend: "webgpu", gpuBudgetBytes: 2 ** 32 - 1, context: 1024 } });
  assert.deepEqual(posted, [{ type: "error", code: "UnsupportedContext", setting: CONTEXT }]);
  // Neither module of the processor was asked for.
  assert.deepEqual(fetched, ["webgpu.wasm"]);
});
// Found by the review of 2026-12-31: asked by name in a runtime without JSPI, the device could
// not serve, and the processor stood in at a context that its kernels do not hold. The refusal
// of the context comes before every reason to fall back; at the context of the kernels the
// fallback stays. One test for each case: a worker keeps the state of its one creation.
const away = [
  // Without JSPI the build declines the device before it downloads its module.
  ["without JSPI", "NoJSPI", async () => dir],
  // Without the files of the device, nothing of it can answer at all.
  ["without the files of the device", "BackendUnavailable", async t => {
    const stage = await mkdtemp(join(tmpdir(), "tacosgpu-no-device-"));
    t.after(() => rm(stage, { recursive: true }));
    await copyFile(dir + "/worker.mjs", join(stage, "worker.mjs"));
    return stage;
  }],
];
function withoutJSPI(t) {
  const before = Object.getOwnPropertyDescriptor(WebAssembly, "Suspending");
  Object.defineProperty(WebAssembly, "Suspending", { value: undefined, configurable: true });
  t.after(() => {
    if (before) Object.defineProperty(WebAssembly, "Suspending", before);
    else delete WebAssembly.Suspending;
  });
}
for (const [how, reason, served] of away) {
  test(`WebGPU asked by name ${how}, another context: refused, and the processor does not stand in`, async t => {
    withoutJSPI(t);
    class Unread extends Blob {
      slice() { assert.fail("the file was read"); }
    }
    const file = new Unread([new Uint8Array(17)]);
    const { seen, exports } = engine(file);
    const { posted, send } = await worker(t, exports, await served(t));
    await send({ type: "load", file, backend: "webgpu", gpuBudgetBytes: 2 ** 32 - 1, context: 1024 });
    assert.deepEqual(posted.splice(0), [{ type: "error", code: "UnsupportedContext", setting: CONTEXT }]);
    // The engine of the processor took no context, and the module serves nothing.
    assert.deepEqual(seen.contexts, []);
    await send({ type: "generate", input: Uint8Array.of(97), limit: 1 });
    assert.deepEqual([posted, seen.quotas], [[{ type: "error", code: "Busy" }], []]);
  });

  test(`WebGPU asked by name ${how}, the context of its kernels: the processor stands in, with the reason`, async t => {
    withoutJSPI(t);
    const file = new Blob([new Uint8Array(17)]);
    const { seen, exports } = engine(file);
    const { posted, send } = await worker(t, exports, await served(t));
    await send({ type: "load", file, backend: "webgpu", gpuBudgetBytes: 2 ** 32 - 1, context: KERNELS });
    assert.deepEqual(posted.splice(0),
      [{ type: "ready", fallback: reason, backend: "scalar", context: KERNELS, room: KERNELS * 3 }]);
    assert.deepEqual(seen.contexts, [KERNELS]);
    await send({ type: "generate", input: Uint8Array.of(97), limit: 1 });
    assert.deepEqual(posted.map(message => message.type), ["done"]);
  });
}

test("the three binaries of the build say the same thing of what the device holds", async () => {
  const unexpected = () => assert.fail("output without a model");
  const answers = {};
  for (const name of ["scalar", "simd", "webgpu"]) {
    const env = { fragment: unexpected, prefill: unexpected, next: unexpected, request: unexpected };
    const { instance } = await WebAssembly.instantiate(await readFile(`${dir}/${name}.wasm`), { env });
    // The device answers for itself when it is created; a module of the processor gives the
    // same answer before it stands in for it.
    const ask = name === "webgpu" ? instance.exports.choose_context : instance.exports.device_admits;
    assert.equal(typeof ask, "function", name);
    answers[name] = [0, 1, 511, 512, 513, 1024, 8192, 32768, 2 ** 32 - 1].map(context => ask(context));
  }
  assert.deepEqual(answers.scalar, answers.webgpu);
  assert.deepEqual(answers.simd, answers.webgpu);
  // One context is held, and every other is refused as unsupported.
  assert.deepEqual(answers.webgpu.filter(answer => answer === 0).length, 1);
  assert.deepEqual([...new Set(answers.webgpu)].sort(), [0, 7]);
});

// Found by the short trial of the bench on a real device: the worker asked the module for a
// value at each request, while the device held the module suspended, and every WebGPU
// generation failed. Here the worker of the build runs beside a stand-in device.
test("once the device serves, the worker never enters its module again", async t => {
  const stage = await mkdtemp(join(tmpdir(), "tacosgpu-worker-"));
  t.after(() => rm(stage, { recursive: true }));
  await mkdir(join(stage, "gpu"));
  await copyFile(dir + "/worker.mjs", join(stage, "worker.mjs"));
  await writeFile(join(stage, "gpu", "generation.mjs"),
    "export const prepare = (...given) => globalThis.standIn(...given);\n");
  const file = new Blob([new Uint8Array(17)]);
  let serving = false;
  const asked = [];
  const entered = value => () => {
    assert.equal(serving, false, "the module was entered during a suspension");
    return value;
  };
  globalThis.standIn = (env, budget, precision, context) => ({
    wasm: {
      memory: { buffer: new ArrayBuffer(file.size + 64) }, model_bytes: entered(file.size),
      reserve_file: entered(1), seal: entered(0), request_bytes: entered(3),
      choose_context: entered(0),
    },
    async start() { serving = true; },
    async generate(input, quota) { asked.push([input.length, quota]); return { status: 0 }; },
    dispose() {},
  });
  const posted = [];
  globalThis.self = { postMessage: message => posted.push(message) };
  t.after(() => { delete globalThis.self; delete globalThis.standIn; });
  await import(pathToFileURL(join(stage, "worker.mjs")));
  await self.onmessage({ data: { type: "load", file, backend: "webgpu", gpuBudgetBytes: 1, context: 512 } });
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "webgpu", context: 512, room: 3 }]);
  // Three bytes are what a request may send. Without a quota nothing reaches the device.
  await self.onmessage({ data: { type: "generate", input: Uint8Array.of(97), limit: 1 } });
  await self.onmessage({ data: { type: "generate", input: Uint8Array.of(97, 97, 97), limit: 8 } });
  await self.onmessage({ data: { type: "generate", input: Uint8Array.of(97, 97, 97, 97), limit: 8 } });
  await self.onmessage({ data: { type: "generate", input: Uint8Array.of(97) } });
  assert.deepEqual(posted.map(message => [message.type, message.code]),
    [["done", undefined], ["done", undefined], ["error", "InvalidPrompt"], ["error", "InvalidPrompt"]]);
  assert.deepEqual(asked, [[1, 1], [3, 8]]);
});
