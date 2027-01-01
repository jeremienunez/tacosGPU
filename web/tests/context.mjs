// The context that a caller gives to the web module, without a model: what the page checks, what
// the worker asks of the engine, and what each refusal says. Run by module.mjs, on the same
// build. file-answers.mjs holds what happens when nobody gives one.
import assert from "node:assert/strict";
import { copyFile, mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { answering, AUTO, DEVICE, dir, engine, KERNELS, loadBonsai, NO_ROOM, noWorker, OUTSIDE,
  refusal, SizedBlob, started, withDevice, withoutJSPI, worker } from "./stand-in.mjs";

const CONTEXT = "context";
const small = () => new Blob([new Uint8Array(17)]);

test("refuse a context that is not a positive integer before creating a worker", async t => {
  noWorker(t);
  for (const given of [AUTO, { backend: "scalar" }, DEVICE]) {
    for (const context of [0, -1, 1.5, NaN, Infinity, 2 ** 32, "512", null, {}]) {
      await assert.rejects(loadBonsai(new SizedBlob(), { ...given, context }),
        refusal("InvalidContext", CONTEXT));
    }
  }
});

test("the context goes to the worker once, as it is given", async t => {
  const sent = answering(t);
  const small = await loadBonsai(new SizedBlob(), { ...AUTO, context: 512 });
  const chosen = await loadBonsai(new SizedBlob(), { ...AUTO, context: 8192 });
  assert.deepEqual([small.context, chosen.context], [512, 8192]);
  await chosen.generate("a");
  assert.deepEqual(sent.map(message => message.context), [512, 8192, undefined]);
});

test("the worker takes the context asked, and the bytes of a request follow it", async t => {
  const file = small();
  const { seen, exports } = engine(file);
  const { posted, send } = await worker(t, exports);
  await send({ type: "load", file, ...AUTO, context: 1024 });
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "scalar", context: 1024, room: 1024 * 3 }]);
  assert.deepEqual(seen.contexts, [1024]);
  // The bytes of a request are bounded by what the engine counted for this context, and
  // by nothing written here: past 65,536 bytes a request is taken, past the count it is not.
  await send({ type: "generate", input: new Uint8Array(1024 * 3), limit: 1 });
  assert.deepEqual(posted.splice(0).map(message => message.type), ["done"]);
  await send({ type: "generate", input: new Uint8Array(1024 * 3 + 1), limit: 1 });
  assert.deepEqual(posted, [{ type: "error", code: "InvalidPrompt" }]);
  assert.equal(seen.quotas.length, 1);
});

// One test for each case: the worker of a test keeps the state of its one creation.
for (const context of [0, -1, 1.5, "512", null]) {
  test(`with no count of tokens for a context (${context}) the worker creates nothing, and names it`, async t => {
    const file = small();
    const { seen, exports } = engine(file);
    const { posted, fetched, send } = await worker(t, exports);
    await send({ type: "load", file, ...AUTO, context });
    assert.deepEqual(posted, [{ type: "error", code: "InvalidContext", setting: CONTEXT }]);
    // No module is fetched, and the engine is asked for nothing.
    assert.deepEqual([fetched, seen.contexts], [[], []]);
  });
}

for (const refused of [NO_ROOM, OUTSIDE]) {
  const { code } = refused;
  test(code + " at creation names the setting, and no other context is tried", async t => {
    const file = small();
    const { seen, exports } = engine(file, { refused });
    const { posted, send } = await worker(t, exports);
    await send({ type: "load", file, ...AUTO, context: 32768 });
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
  const { prepare } = await import(pathToFileURL(dir + "/gpu/generation.mjs"));
  const env = { fragment() {}, prefill() {}, read: () => 0 };
  for (const context of [1, 511, 513, 1024, 32768]) {
    await assert.rejects(prepare(env, 2 ** 32 - 1, "int8", context), { message: "UnsupportedContext" });
  }
  // Its own context passes that check, and so does none, which waits for the file: the next
  // refusal is the one of the budget.
  for (const context of [KERNELS, undefined]) {
    await assert.rejects(prepare(env, 1, "int8", context), { message: "InsufficientMemory" });
  }
  const posted = [];
  const send = await started(t, posted);
  fetched.length = 0;
  await send({ type: "load", file: small(), ...DEVICE, context: 1024 });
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
for (const [how, reason, served] of away) {
  test(`WebGPU asked by name ${how}, another context: refused, and the processor does not stand in`, async t => {
    withoutJSPI(t);
    class Unread extends Blob {
      slice() { assert.fail("the file was read"); }
    }
    const file = new Unread([new Uint8Array(17)]);
    const { seen, exports } = engine(file);
    const { posted, send } = await worker(t, exports, await served(t));
    await send({ type: "load", file, ...DEVICE, context: 1024 });
    assert.deepEqual(posted.splice(0), [{ type: "error", code: "UnsupportedContext", setting: CONTEXT }]);
    // The engine of the processor took no context, and the module serves nothing.
    assert.deepEqual(seen.contexts, []);
    await send({ type: "generate", input: Uint8Array.of(97), limit: 1 });
    assert.deepEqual([posted, seen.quotas], [[{ type: "error", code: "Busy" }], []]);
  });

  test(`WebGPU asked by name ${how}, the context of its kernels: the processor stands in, with the reason`, async t => {
    withoutJSPI(t);
    const file = small();
    const { seen, exports } = engine(file);
    const { posted, send } = await worker(t, exports, await served(t));
    await send({ type: "load", file, ...DEVICE, context: KERNELS });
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
    const env = { fragment: unexpected, prefill: unexpected, read: unexpected, next: unexpected,
      request: unexpected, refused: unexpected };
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
  const file = small();
  let serving = false;
  const asked = [];
  const entered = value => () => {
    assert.equal(serving, false, "the module was entered during a suspension");
    return value;
  };
  const stage = await withDevice(t, () => ({
    wasm: {
      memory: { buffer: new ArrayBuffer(file.size + 64) }, load: entered(0),
      request_bytes: entered(3), declared_context: entered(KERNELS), choose_context: entered(0),
    },
    async start() { serving = true; },
    async generate(input, quota) { asked.push([input.length, quota]); return { status: 0 }; },
    dispose() {},
  }));
  const posted = [];
  const send = await started(t, posted, stage);
  await send({ type: "load", file, ...DEVICE, context: KERNELS });
  assert.deepEqual(posted.splice(0), [{ type: "ready", backend: "webgpu", context: KERNELS, room: 3 }]);
  // Three bytes are what a request may send.
  const input = count => new Uint8Array(count).fill(97);
  await send({ type: "generate", input: input(1), limit: 1 });
  await send({ type: "generate", input: input(3), limit: 8 });
  await send({ type: "generate", input: input(4), limit: 8 });
  await send({ type: "generate", input: input(1) });
  assert.deepEqual(posted.map(message => [message.type, message.code]),
    [["done", undefined], ["done", undefined], ["error", "InvalidPrompt"], ["done", undefined]]);
  assert.deepEqual(asked, [[1, 1], [3, 8], [1, KERNELS]]);
});
