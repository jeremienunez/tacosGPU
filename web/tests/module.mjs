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
// Those of the hybrid files.
const HYBRID = [429183456n, 949549920n, 1997486976n, 5993834848n];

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
const AUTO = { backend: "auto", settings: { "kv-format": "f32" } };

for (const name of ["simd", "scalar", "webgpu"]) {
  test(name + " module, memory without a ceiling of ours and unopened state", async () => {
    const bytes = await readFile(dir + "/" + name + ".wasm");
    const unexpected = () => assert.fail("output without a model");
    const names = {
      env: ["cancelled", "ended", "fragment", "prefill", "read", "refused"],
      // The card alone computes for that variant, and nothing else is asked of the page.
      ...(name === "webgpu" && { card: ["clear", "close", "compile", "copy", "forget", "give_back", "has",
        "limit", "open", "read", "ready", "says", "settle", "speaks", "submit", "take", "write"] }),
    };
    const given = Object.fromEntries(Object.entries(names).map(([from, calls]) =>
      [from, Object.fromEntries(calls.map(key => [key, unexpected]))]));
    const { env } = given;
    // A file whose first reading gives five bytes, and the next one none.
    const asked = [];
    env.read = (start, offset, size) => (asked.push([start, size]), asked.length === 1 ? 5 : 0);
    // Why the engine gives nothing: it says so before it returns.
    const refusals = [];
    env.refused = (offset, size) => refusals.push(JSON.parse(new TextDecoder().decode(
      new Uint8Array(instance.exports.memory.buffer, offset >>> 0, size))));
    const { instance, module } = await WebAssembly.instantiate(bytes, given);
    const wasm = instance.exports;
    assert.equal(wasm.simd(), Number(name === "simd"));
    const wanted = Object.entries(names).flatMap(([from, calls]) => calls.map(key => [from, key, "function"]));
    const imports = WebAssembly.Module.imports(module);
    assert.deepEqual(imports.map(i => [i.module, i.name, i.kind]).sort(), wanted.sort());
    // Every expected callback must be required, never a linker stub.
    for (const [from, omitted] of wanted) {
      await assert.rejects(WebAssembly.instantiate(module, {
        ...given, [from]: { ...given[from], [omitted]: undefined },
      }), WebAssembly.LinkError);
    }
    // One set of exports, whatever computes: the page enters them all in the same way.
    assert.deepEqual(Object.keys(wasm).filter(key => typeof wasm[key] === "function").sort(), ["chat",
      "choose", "declared_context", "generate", "ids", "load", "prompt_buffer", "request_bytes", "simd", "takes", "thinks"]);
    // The processor serves the 1.7B alone, and a card every published file.
    for (const size of HYBRID) assert.equal(Boolean(wasm.takes(size)), name === "webgpu", String(size));
    assert.deepEqual([wasm.takes(FILE), wasm.takes(FILE + 1n)].map(Boolean), [true, false]);
    assert.ok(wasm.memory.buffer instanceof ArrayBuffer);
    const pages = wasm.memory.buffer.byteLength / PAGE;
    // Built without a setting, the module writes no ceiling: its memory may grow as far as
    // the machine lets it, and the context chosen is what asks for it.
    assert.deepEqual(declared(bytes), [pages, limit && limit / PAGE]);
    if (limit) assert.throws(() => wasm.memory.grow(limit / PAGE + 1 - pages), RangeError);
    // The module writes no default, and without a model it has no length that a file declares.
    assert.equal(wasm.declared_context(), 0);
    assert.equal(wasm.thinks(), 0);
    // A setting is taken, or refused by its name, before the file is given.
    const chosen = lines => {
      const at = wasm.prompt_buffer(lines.length) >>> 0;
      new Uint8Array(wasm.memory.buffer, at, lines.length).set(new TextEncoder().encode(lines));
      return [wasm.choose(lines.length), refusals.splice(0).map(({ code, setting }) => [code, setting])];
    };
    assert.deepEqual(chosen("window=1\n"), [11, [["InvalidSetting", null]]]);
    assert.deepEqual(chosen("context=1e3\n"), [11, [["InvalidSetting", "context"]]]);
    assert.deepEqual(chosen("context=512\n"), [0, []]);
    // Nothing is read of a file that is not as long as the published one.
    for (const size of [0n, 4n, FILE - 1n, FILE + 1n, 2n ** 32n + FILE, 2n ** 64n - 1n]) {
      assert.equal(wasm.load(size), 2, String(size));
    }
    assert.deepEqual(asked, []);
    // That one is asked for piece by piece, each from where the bytes that came end. It is cut
    // here, and there is no model. The processor keeps the file in the memory of the module, which
    // refuses it before when it has no place for it. A card takes each piece as it comes.
    const room = name === "webgpu" || !limit || limit > FILE;
    assert.equal(wasm.load(FILE), room ? 9 : 4);
    // A card reads the start of the file in one row, and asks for what is left of it.
    const next = name === "webgpu" ? 2 ** 20 - 5 : 2 ** 20;
    assert.deepEqual(asked, room ? [[0n, 2 ** 20], [5n, next]] : []);
    assert.equal(wasm.declared_context(), 0);
    // Nothing may be sent before a context is chosen.
    assert.equal(wasm.request_bytes(), 0);
    assert.notEqual(wasm.prompt_buffer(10), 0);
    refusals.length = 0;
    for (const kind of ["generate", "chat", "ids"]) assert.equal(wasm[kind](10, 1n, 0), 2);
    // Each refusal was said before its export returned.
    assert.deepEqual(refusals.map(reason => reason.code), Array(3).fill("InvalidModel"));
  });
}

test("refuse invalid file and signal before creating a worker", async () => {
  await assert.rejects(loadBonsai("model.gguf"), e =>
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
    memory, simd: () => 0, load: size => load(env.read, size, memory, env.refused),
    prompt_buffer: () => 1, choose: () => 0, request_bytes: () => 512, thinks: () => 0,
  } } }));
  // Node reads no blob while it waits: here a piece holds its bytes.
  globalThis.FileReaderSync = class { readAsArrayBuffer(piece) { return piece.bytes().buffer; } };
  globalThis.self = { postMessage: m => posted.push(m) };
  t.after(() => { delete globalThis.self; delete globalThis.FileReaderSync; });
  await import(pathToFileURL(dir + "/worker.mjs") + "?reading=" + t.name.length);
  await self.onmessage({ data: { type: "load", file, ...AUTO, context: 512 } });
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
  let later;
  const { fetched, posted, memory } = await reading(t, file, (read, size, memory) => {
    assert.equal(size, BigInt(far + 2));
    later = () => read(0n, 1, 16);
    counts.push(read(0n, 1, 16));
    // The memory of the module may grow, and move, between two pieces.
    const before = new Uint8Array(memory.buffer);
    memory.buffer = new ArrayBuffer(128);
    new Uint8Array(memory.buffer).set(before);
    counts.push(read(16n, 17, 24), read(BigInt(far), 100, 16));
    return 0;
  });
  assert.deepEqual(fetched, ["scalar.wasm"]);
  assert.deepEqual(posted, [{ type: "ready", backend: "scalar", context: 512, room: 512, thinks: false }]);
  // Each piece is asked for alone, where the engine says, past 32 bits too.
  assert.deepEqual(file.asked, [[0, 16], [16, 40], [far, far + 16]]);
  assert.deepEqual(counts, [16, 24, 2]);
  // It lands there, and nothing is written around it.
  const expected = new Uint8Array(128);
  expected.set(held, 1);
  expected.set([98, 99], 100);
  assert.deepEqual(new Uint8Array(memory.buffer), expected);
  // Once the engine has read it, the page holds the file no more.
  assert.equal(later(), 0);
});

test("a file that cannot be read any more is refused with this reason", async t => {
  const file = new Paper(40, start => {
    if (start) throw new DOMException("changed on the disk", "NotReadableError");
    return new Uint8Array(16);
  });
  const counts = [];
  const { posted } = await reading(t, file, (read, size, memory, refused) => {
    counts.push(read(0n, 0, 16), read(16n, 16, 16));
    const told = new TextEncoder().encode('{"code":"ModelCut","setting":null,"says":"16 of 40"}');
    new Uint8Array(memory.buffer).set(told);
    refused(0, told.length);
    return 9;
  });
  assert.deepEqual([counts, posted], [[16, 0], [{ type: "error", code: "ModelCut", says: "16 of 40" }]]);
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
        : { type: "done", stop: "eos", tail: "", part: "answer" };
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
  assert.deepEqual([chat.kind, text.kind, [...text.input]], ["chat", "text", [97]]);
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
// The thinking of a model: asked, refused or left to its template, and told apart.
await import("./conversation.mjs");
// A graphics card: who finds it, what the engine is told, and when the processor stands in.
await import("./card.mjs");
