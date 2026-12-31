// Built ABI and model-free protocol checks. Browser coverage is in browser.mjs.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

// A cap of the memory is a choice of the build. Without one the module declares none.
const limit = process.env.TACOSGPU_WEB_MEMORY_BYTES && Number(process.env.TACOSGPU_WEB_MEMORY_BYTES);
const PAGE = 65536;

// The limits that the binary declares for its memory: [pages at start, most pages or undefined].
function declared(bytes) {
  const number = at => {
    let value = 0, shift = 0, byte;
    do { byte = bytes[at++]; value += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128);
    return [value, at];
  };
  for (let at = 8; at < bytes.length;) {
    const id = bytes[at];
    const [size, body] = number(at + 1);
    if (id === 5) {
      const [memories, flags] = number(body);
      assert.equal(memories, 1);
      const [least, next] = number(flags + 1);
      return [least, bytes[flags] & 1 ? number(next)[0] : undefined];
    }
    at = body + size;
  }
  assert.fail("no memory section");
}
const dir = resolve(process.argv[2] ?? "artifacts/web");
const { loadBonsai, BonsaiError } = await import(pathToFileURL(dir + "/index.mjs"));

for (const name of ["simd", "scalar", "webgpu"]) {
  test(name + " module, memory without a ceiling of ours and unopened state", async () => {
    const bytes = await readFile(dir + "/" + name + ".wasm");
    const unexpected = () => assert.fail("output without a model");
    const callbacks = ["fragment", "prefill"];
    if (name === "webgpu") callbacks.push("next","request");
    const env = Object.fromEntries(callbacks.sort().map(key => [key, unexpected]));
    const { instance, module } = await WebAssembly.instantiate(bytes, { env });
    const wasm = instance.exports;
    assert.equal(wasm.simd(), Number(name === "simd"));
    const imports = WebAssembly.Module.imports(module);
    assert.deepEqual(imports.map(i => [i.module, i.name, i.kind]).sort(),
      callbacks.map(key => ["env", key, "function"]));
    // Every expected callback must be required, never a linker stub.
    for (const omitted of callbacks) {
      await assert.rejects(WebAssembly.instantiate(module, {
        env: { ...env, [omitted]: undefined },
      }), WebAssembly.LinkError);
    }
    if (name === "webgpu") {
      assert.equal(wasm.gpu_bytes(), 360846312);
      assert.equal(wasm.gpu_plan(1 << 27, 65535, wasm.gpu_bytes()), 1);
      assert.equal(wasm.gpu_plan(1 << 27, 65535, wasm.gpu_bytes() - 1), 0);
    }
    assert.equal(wasm.model_bytes(), 248302272);
    // The module writes no default: it exports none, and the caller gives the context.
    // Without a model the processor has no file to bound a context; the device answers
    // from its kernels, which hold 512 tokens.
    assert.deepEqual(Object.keys(wasm).filter(key => key.startsWith("default")), []);
    const standing = wasm.choose_context(512);
    assert.equal(standing, name === "webgpu" ? 0 : 2);
    if (name === "webgpu") {
      for (const other of [0, 1, 511, 513, 1024, 8192, 32768, 2 ** 32 - 1]) {
        assert.equal(wasm.choose_context(other), 7);
      }
    }
    assert.ok(wasm.memory.buffer instanceof ArrayBuffer);
    const pages = wasm.memory.buffer.byteLength / PAGE;
    // Built without a setting, the module writes no ceiling: its memory may grow as far as
    // the machine lets it, and the context chosen is what asks for it.
    assert.deepEqual(declared(bytes), [pages, limit && limit / PAGE]);
    if (limit) assert.throws(() => wasm.memory.grow(limit / PAGE + 1 - pages), RangeError);
    if (limit < wasm.model_bytes()) assert.equal(wasm.reserve_file(), 0);
    // Nothing may be sent before a context is chosen.
    assert.equal(wasm.request_bytes(), 0);
    if (name === "webgpu") {
      assert.equal(wasm.gpu_batch(), 8);
      assert.equal(wasm.serve(), 2);
      assert.equal(wasm.generate, undefined);
    } else {
      assert.equal(wasm.generate(10, 1), 2);
      assert.equal(wasm.prompt_buffer(100), 0);
    }
    assert.equal(wasm.seal(), 2);
  });
}

test("refuse invalid file and signal before creating a worker", async () => {
  await assert.rejects(loadBonsai(new Blob(["GGUF"])), e =>
    e instanceof BonsaiError && e.code === "InvalidModel");
  await assert.rejects(loadBonsai(new Blob(), { signal: AbortSignal.abort() }), { code: "Cancelled" });
  await assert.rejects(loadBonsai(new Blob(), { signal: {} }), TypeError);
});

test("automatic fallback and bounded sequential copies using a stand-in module", async t => {
  const block = 1024 * 1024;
  const bytes = new Uint8Array(2 * block + 17);
  bytes.fill(137);
  bytes[block] = 15;
  bytes[2 * block] = 27;
  const file = new Blob([bytes]);
  const reads = [];
  let active = false;
  file.slice = (start, end) => ({
    async arrayBuffer() {
      if (active) throw new Error("overlapping file reads");
      active = true;
      const buffer = await Blob.prototype.slice.call(file, start, end).arrayBuffer();
      reads.push(buffer.byteLength);
      active = false;
      return buffer;
    },
  });
  const memory = { buffer: new ArrayBuffer(bytes.length + 2) };
  const asked = [];
  const exports = {
    memory, reserve_file: () => 1, simd: () => 0,
    model_bytes: () => file.size, seal: () => 0,
    choose_context: context => (asked.push(context), 0), request_bytes: () => 512,
  };
  const fetched = [];
  t.mock.method(globalThis, "fetch", async url => {
    fetched.push(url.pathname.split("/").at(-1));
    return new Response(new Uint8Array());
  });
  t.mock.method(WebAssembly, "validate", () => false);
  t.mock.method(WebAssembly, "instantiate", async () => ({ instance: { exports } }));
  const posted = [];
  globalThis.self = { postMessage: m => posted.push(m) };
  t.after(() => { delete globalThis.self; });
  await import(pathToFileURL(dir + "/worker.mjs"));
  await self.onmessage({ data: { type: "load", file, backend: "auto", context: 512 } });
  assert.deepEqual(fetched, ["scalar.wasm"]);
  assert.deepEqual(posted, [{ type: "ready", backend: "scalar", context: 512, room: 512 }]);
  assert.deepEqual(asked, [512]);
  assert.deepEqual(reads, [block, block, 17]);
  assert.deepEqual(new Uint8Array(memory.buffer, 1, bytes.length), bytes);
  assert.equal(new Uint8Array(memory.buffer).at(0), 0);
  assert.equal(new Uint8Array(memory.buffer).at(-1), 0);
});

test("reject a missing or invalid device budget before starting a worker", async () => {
  class SizedBlob extends Blob {
    get size() { return 248302272; }
  }
  await assert.rejects(loadBonsai(new SizedBlob(), {
    backend: "webgpu", gpuBudgetBytes: 400000000, precision: "unknown", context: 512,
  }), {code: "InvalidPrecision"});
  for (const gpuBudgetBytes of [undefined, 0, -1, 1.5, 2 ** 32, NaN, Infinity]) {
    const load = loadBonsai(new SizedBlob(), { backend: "webgpu", gpuBudgetBytes, context: 512 });
    await assert.rejects(load, { code: "InvalidBudget" });
  }
});

test("no JSPI declines the optional backend before any module download", async t => {
  const descriptor = Object.getOwnPropertyDescriptor(WebAssembly, "Suspending");
  Object.defineProperty(WebAssembly, "Suspending", { value: undefined, configurable: true });
  t.after(() => {
    if (descriptor) Object.defineProperty(WebAssembly, "Suspending", descriptor);
    else delete WebAssembly.Suspending;
  });
  t.mock.method(globalThis, "fetch", () => assert.fail("unexpected fetch"));
  const { prepare } = await import(pathToFileURL(dir + "/gpu/generation.mjs"));
  await assert.rejects(prepare({}, 360846312), { message: "NoJSPI" });
});

test("a conversation reaches the worker as records, and a bad one never does", async t => {
  class SizedBlob extends Blob {
    get size() { return 248302272; }
  }
  const sent = [];
  globalThis.Worker = class {
    postMessage(message) {
      sent.push(message);
      const reply = message.type === "load" ? { type: "ready", backend: "simd", context: message.context, room: 1089536 }
        : { type: "done", stop: "eos", tail: "" };
      queueMicrotask(() => this.onmessage({ data: reply }));
    }
    terminate() {}
  };
  t.after(() => { delete globalThis.Worker; });
  const model = await loadBonsai(new SizedBlob(), { context: 8192 });
  const quota = { maxNewTokens: 1 };
  await model.generate([{ role: "system", text: "Hé" }, { role: "user", text: "a" }], quota);
  await model.generate("a", quota);
  const [, chat, text] = sent;
  assert.deepEqual([...chat.input], [0, 3, 0, 0, 0, 72, 0xc3, 0xa9, 1, 1, 0, 0, 0, 97]);
  assert.deepEqual([chat.chat, text.chat, [...text.input]], [true, false, [97]]);
  const bad = [[], [{ role: "tool", text: "a" }], [{ role: "user" }], [null]];
  for (const turns of bad) {
    await assert.rejects(model.generate(turns, quota), e => e.code === "InvalidPrompt" && !e.setting);
  }
  assert.equal(sent.length, 3);
  // The page writes no count of bytes nor of messages: the engine knows what its context holds.
  await model.generate([{ role: "user", text: "é".repeat(32768) }], quota);
  await model.generate(Array(81).fill({ role: "user", text: "a" }), quota);
  await model.generate("a".repeat(65537), quota);
  assert.deepEqual(sent.slice(3).map(message => message.input.length), [5 + 65536, 81 * 6, 65537]);
});

// The context of the module: chosen at creation, refused by its name.
await import("./context.mjs");
// The bytes of a request: bounded by the page before it copies or sends them.
await import("./request.mjs");
