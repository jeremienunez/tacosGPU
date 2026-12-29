// Check the shipped HTML against its real compiled inputs without a GPU or GGUF.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";

const root = fileURLToPath(new URL("../../artifacts/", import.meta.url));
const html = await readFile(join(root, "TacosGPU.html"), "utf8");
const script = html.match(/<script>([\s\S]+?)<\/script>/)[1];
const style = html.match(/<style>([\s\S]+?)<\/style>/)[1];

test("the web package and offline page carry the current licenses", async () => {
  for (const name of ["LICENSE", "THIRD_PARTY_NOTICES"]) {
    const source = await readFile(join(root, "..", name), "utf8");
    assert.equal(await readFile(join(root, "web", name), "utf8"), source);
    assert.ok(html.includes(source.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;")));
  }
});

test("standalone page permits only its own inline code and local worker", () => {
  const policy = html.match(/http-equiv="Content-Security-Policy" content="([^"]+)"/)[1];
  assert.ok(policy.includes("default-src 'none'"));
  assert.ok(policy.includes("connect-src 'none'"));
  assert.ok(policy.includes("worker-src blob:"));
  for (const [kind, value] of [
    ["script", script],
    ["style", style],
  ]) {
    const hash = createHash("sha256").update(value).digest("base64");
    assert.ok(policy.includes(kind + "-src 'sha256-" + hash + "'"));
  }
  assert.doesNotMatch(html, /<script[^>]+src=|rel="stylesheet"|unsafe-inline|https?:\/\//i);
  assert.doesNotMatch(script, /\bfetch\s*\(|\bimport\s*\(|import\.meta/);
  assert.ok(Buffer.byteLength(html) < 2 * 1024 * 1024, "keep weights out of the page");
});

test("blob worker resolves all five embedded assets locally and preserves each byte", async () => {
  let blob;
  class LocalURL extends URL {
    static createObjectURL(value) {
      blob = value;
      return "blob:test";
    }
  }
  const elements = new Map();
  const document = {
    body: { dataset: {} },
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, { classList: { toggle() {} } });
      return elements.get(id);
    },
    addEventListener() {},
  };
  runInNewContext(script, { URL: LocalURL, Blob, document, window: { addEventListener() {} } });
  assert.equal(blob.type, "text/javascript");
  const source = await blob.text();
  const context = { Response, URL, atob, TextDecoder, self: {} };
  runInNewContext(source, context);
  assert.equal(typeof context.self.onmessage, "function");
  for (const name of ["scalar.wasm", "simd.wasm", "webgpu.wasm", "gpu/products.wgsl", "gpu/state.wgsl"]) {
    const url = new URL(name.split("/").at(-1), "offline://tacosgpu/");
    const response = context.readAsset(url);
    const bytes = Buffer.from(await response.arrayBuffer());
    assert.deepEqual(bytes, await readFile(join(root, "web", name)));
    if (name.endsWith(".wasm")) assert.ok(WebAssembly.validate(bytes));
  }
  assert.throws(() => context.readAsset(new URL("offline://tacosgpu/unexpected")), /Missing offline/);
});
