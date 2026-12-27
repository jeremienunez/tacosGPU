// Built ABI and model-free protocol checks. Browser coverage is in browser.mjs.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const limit = Number(process.env.TACOSGPU_WEB_MEMORY_BYTES ?? 536870912);
const dir = resolve(process.argv[2] ?? "artifacts/web");
const { loadBonsai, BonsaiError } = await import(pathToFileURL(dir + "/index.mjs"));

for (const name of ["simd", "scalar"]) {
  test(name + " module, memory cap and unopened state", async () => {
    const bytes = await readFile(dir + "/" + name + ".wasm");
    const unexpected = () => assert.fail("output without a model");
    const { instance, module } = await WebAssembly.instantiate(bytes, {
      env: { fragment: unexpected, prefill: unexpected },
    });
    const wasm = instance.exports;
    assert.equal(wasm.simd(), Number(name === "simd"));
    const imports = WebAssembly.Module.imports(module);
    assert.deepEqual(imports.map(i => [i.module, i.name, i.kind]).sort(), [
      ["env", "fragment", "function"],
      ["env", "prefill", "function"],
    ]);
    // Neither callback may become an internal stub or an optional binding.
    for (const supplied of ["prefill", "fragment"]) {
      await assert.rejects(WebAssembly.instantiate(module, {
        env: { [supplied]: unexpected },
      }), WebAssembly.LinkError);
    }
    assert.equal(wasm.model_bytes(), 248302272);
    assert.ok(wasm.memory.buffer instanceof ArrayBuffer);
    const pages = wasm.memory.buffer.byteLength / 65536;
    assert.throws(() => wasm.memory.grow(limit / 65536 + 1 - pages), RangeError);
    if (limit < wasm.model_bytes()) assert.equal(wasm.reserve_file(), 0);
    assert.equal(wasm.generate(10, 1), 2);
    assert.equal(wasm.prompt_buffer(100), 0);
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
  const exports = {
    memory, reserve_file: () => 1, simd: () => 0,
    model_bytes: () => file.size, seal: () => 0,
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
  await self.onmessage({ data: { type: "load", file, backend: "auto" } });
  assert.deepEqual(fetched, ["scalar.wasm"]);
  assert.deepEqual(posted, [{ type: "ready", backend: "scalar" }]);
  assert.deepEqual(reads, [block, block, 17]);
  assert.deepEqual(new Uint8Array(memory.buffer, 1, bytes.length), bytes);
  assert.equal(new Uint8Array(memory.buffer).at(0), 0);
  assert.equal(new Uint8Array(memory.buffer).at(-1), 0);
});
