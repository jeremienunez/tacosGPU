// Built ABI and model-free protocol checks. Browser coverage is in browser.mjs.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

// A cap of the memory is a choice of the build. Without one the module declares none.
const limit = process.env.TACOSGPU_WEB_MEMORY_BYTES && Number(process.env.TACOSGPU_WEB_MEMORY_BYTES);
const PAGE = 65536;
// The length of the published file.
const FILE = 248302272n;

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
const AUTO = { backend: "auto" };

for (const name of ["simd", "scalar", "webgpu"]) {
  test(name + " module, memory without a ceiling of ours and unopened state", async () => {
    const bytes = await readFile(dir + "/" + name + ".wasm");
    const unexpected = () => assert.fail("output without a model");
    const callbacks = ["fragment", "prefill", "read"];
    callbacks.push(...(name === "webgpu" ? ["next", "request"] : ["refused"]));
    const env = Object.fromEntries(callbacks.sort().map(key => [key, unexpected]));
    // A file whose first reading gives five bytes, and the next one none.
    const asked = [];
    env.read = (start, offset, size) => (asked.push([start, size]), asked.length === 1 ? 5 : 0);
    // Why the engine gives nothing: it says so before it returns.
    const refusals = [];
    env.refused = (offset, size) => refusals.push(JSON.parse(new TextDecoder().decode(
      new Uint8Array(instance.exports.memory.buffer, offset >>> 0, size))));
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
    assert.ok(wasm.memory.buffer instanceof ArrayBuffer);
    const pages = wasm.memory.buffer.byteLength / PAGE;
    // Built without a setting, the module writes no ceiling: its memory may grow as far as
    // the machine lets it, and the context chosen is what asks for it.
    assert.deepEqual(declared(bytes), [pages, limit && limit / PAGE]);
    if (limit) assert.throws(() => wasm.memory.grow(limit / PAGE + 1 - pages), RangeError);
    // The module writes no default: it exports none.
    // Without a model the processor has no file to bound a context; the device answers
    // from its kernels, which hold 512 tokens.
    assert.deepEqual(Object.keys(wasm).filter(key => key.startsWith("default")), []);
    // Nor has a module without a model any length that a file declares.
    assert.equal(wasm.declared_context(), 0);
    if (name === "webgpu") {
      assert.equal(wasm.choose_context(512), 0);
      for (const other of [0, 1, 511, 513, 1024, 8192, 32768, 2 ** 32 - 1]) {
        assert.equal(wasm.choose_context(other), 7);
      }
    } else {
      // A setting is taken, or refused by its name, before the file is given.
      const chosen = lines => {
        const at = wasm.prompt_buffer(lines.length) >>> 0;
        new Uint8Array(wasm.memory.buffer, at, lines.length).set(new TextEncoder().encode(lines));
        return [wasm.choose(lines.length), refusals.splice(0).map(({ code, setting }) => [code, setting])];
      };
      assert.deepEqual(chosen("window=1\n"), [11, [["InvalidSetting", null]]]);
      assert.deepEqual(chosen("context=1e3\n"), [11, [["InvalidSetting", "context"]]]);
      assert.deepEqual(chosen("context=512\n"), [0, []]);
    }
    // Nothing is read of a file that is not as long as the published one.
    for (const size of [0n, 4n, FILE - 1n, FILE + 1n, 2n ** 32n + FILE, 2n ** 64n - 1n]) {
      assert.equal(wasm.load(size), 2, String(size));
    }
    assert.deepEqual(asked, []);
    // That one is asked for piece by piece, each from where the bytes that came end. It is cut
    // here, and there is no model. A memory that has no place for it refuses it before.
    const room = !limit || limit > FILE;
    assert.equal(wasm.load(FILE), room ? 9 : 4);
    assert.deepEqual(asked, room ? [[0n, 2 ** 20], [5n, 2 ** 20]] : []);
    assert.equal(wasm.declared_context(), 0);
    // Nothing may be sent before a context is chosen.
    assert.equal(wasm.request_bytes(), 0);
    if (name === "webgpu") {
      assert.equal(wasm.gpu_batch(), 8);
      assert.equal(wasm.serve(), 2);
      assert.equal(wasm.generate, undefined);
    } else {
      assert.notEqual(wasm.prompt_buffer(10), 0);
      refusals.length = 0;
      assert.deepEqual([wasm.generate(10, 1n), wasm.chat(10, 1n)], [2, 2]);
      // Each refusal was said before its export returned.
      assert.deepEqual(refusals.map(reason => reason.code), ["InvalidModel", "InvalidModel"]);
    }
  });
}

test("refuse invalid file and signal before creating a worker", async () => {
  await assert.rejects(loadBonsai(new Blob(["GGUF"])), e =>
    e instanceof BonsaiError && e.code === "InvalidModel");
  await assert.rejects(loadBonsai(new Blob(), { signal: AbortSignal.abort() }), { code: "Cancelled" });
  await assert.rejects(loadBonsai(new Blob(), { signal: {} }), TypeError);
});

// One worker of the build beside an engine that reads `file` as `load` says, and what it posts.
async function reading(t, file, load) {
  const memory = { buffer: new ArrayBuffer(64) };
  const fetched = [];
  const posted = [];
  t.mock.method(globalThis, "fetch", async url => {
    fetched.push(url.pathname.split("/").at(-1));
    return new Response(new Uint8Array());
  });
  t.mock.method(WebAssembly, "validate", () => false);
  t.mock.method(WebAssembly, "instantiate", async (bytes, { env }) => ({ instance: { exports: {
    memory, simd: () => 0, load: size => load(env.read, size, memory),
    prompt_buffer: () => 1, choose: () => 0, request_bytes: () => 512,
  } } }));
  // Node reads no blob while it waits: here a piece holds its bytes.
  globalThis.FileReaderSync = class { readAsArrayBuffer(piece) { return piece.bytes().buffer; } };
  globalThis.self = { postMessage: m => posted.push(m) };
  t.after(() => { delete globalThis.self; delete globalThis.FileReaderSync; });
  await import(pathToFileURL(dir + "/worker.mjs") + "?reading=" + t.name.length);
  await self.onmessage({ data: { type: "load", file, backend: "auto", context: 512 } });
  return { fetched, posted, memory };
}

// A file whose pieces are read where `bytes` says. It records the places that were asked for.
class Paper extends Blob {
  constructor(size, bytes) {
    super();
    Object.defineProperty(this, "size", { value: size });
    this.asked = [];
    this.slice = (start, end) => (this.asked.push([start, end]), { bytes: () => bytes(start, end) });
  }
}

test("automatic fallback, and a file that the engine reads at its places", async t => {
  const far = 2 ** 33 + 3;
  const held = Uint8Array.from({ length: 40 }, (_, at) => at + 1);
  const file = new Paper(far + 2, (start, end) => start < far ? held.slice(start, end) : Uint8Array.of(98, 99));
  const counts = [];
  const { fetched, posted, memory } = await reading(t, file, (read, size, memory) => {
    assert.equal(size, BigInt(far + 2));
    counts.push(read(0n, 1, 16));
    // The memory of the module may grow, and move, between two pieces.
    const before = new Uint8Array(memory.buffer);
    memory.buffer = new ArrayBuffer(128);
    new Uint8Array(memory.buffer).set(before);
    counts.push(read(16n, 17, 24), read(BigInt(far), 100, 16));
    return 0;
  });
  assert.deepEqual(fetched, ["scalar.wasm"]);
  assert.deepEqual(posted, [{ type: "ready", backend: "scalar", context: 512, room: 512 }]);
  // Each piece is asked for alone, where the engine says, past 32 bits too.
  assert.deepEqual(file.asked, [[0, 16], [16, 40], [far, far + 16]]);
  assert.deepEqual(counts, [16, 24, 2]);
  // It lands there, and nothing is written around it.
  const expected = new Uint8Array(128);
  expected.set(held, 1);
  expected.set([98, 99], 100);
  assert.deepEqual(new Uint8Array(memory.buffer), expected);
});

test("a file that cannot be read any more is refused with this reason", async t => {
  const file = new Paper(40, start => {
    if (start) throw new DOMException("changed on the disk", "NotReadableError");
    return new Uint8Array(16);
  });
  const counts = [];
  const { posted } = await reading(t, file, read => {
    counts.push(read(0n, 0, 16), read(16n, 16, 16));
    return 9;
  });
  assert.deepEqual([counts, posted], [[16, 0], [{ type: "error", code: "ModelCut" }]]);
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
  await assert.rejects(prepare({}, 360846312, "int8"), { message: "NoJSPI" });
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
  const model = await loadBonsai(new SizedBlob(), { ...AUTO, context: 8192 });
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
// What nobody gives: the file answers for the context and the quota, the caller for the rest.
await import("./file-answers.mjs");
// The bytes of a request: bounded by the page before it copies or sends them.
await import("./request.mjs");
