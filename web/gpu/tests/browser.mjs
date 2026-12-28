// Real WebGPU only. Report fallback adapters separately from physical devices.
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const bundle = resolve(process.argv[2] ?? "artifacts/gpu");
const model = process.env.TACOSGPU_BONSAI_GGUF;
if (model) {
  const sha = createHash("sha256");
  for await (const bytes of createReadStream(model)) sha.update(bytes);
  assert.equal(sha.digest("hex"), "3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3");
}
const files = ["/index.mjs", "/device.mjs", "/projection.wasm", "/q1.wgsl"];
const server = createServer(async (req, res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type", "text/html");
    return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (files.includes(req.url)) {
    res.setHeader("Content-Type", req.url.endsWith(".mjs") ? "text/javascript" : "application/octet-stream");
    try {
      return res.end(await readFile(bundle + req.url));
    } catch { /* missing build */ }
  }
  res.writeHead(404).end();
});
const browser = await chromium.launch({
  headless: process.env.HEADED !== "1",
  executablePath: process.env.CHROME,
  args: JSON.parse(process.env.CHROME_ARGS ?? "[]"),
});
try {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const page = await browser.newPage();
  page.on("console", m => console.log(m.text()));
  await page.goto("http://127.0.0.1:" + server.address().port);
  if (model) await page.setInputFiles("input", model);
  console.log("Chrome", browser.version());
  const report = await page.evaluate(async () => {
    const { loadProjection } = await import("./index.mjs");
    const reference = await loadProjection(null);
    const devices = [];
    let last;
    const project = await loadProjection({
      async requestAdapter(options) {
        const adapter = await navigator.gpu?.requestAdapter(options);
        if (!adapter) return null;
        return { async requestDevice() {
          last = await adapter.requestDevice();
          const info = adapter.info;
          const id = [info.vendor, info.architecture, info.description, info.isFallbackAdapter];
          if (!devices.length) console.log("WebGPU", JSON.stringify(id));
          devices.push(id);
          if (last.features.has("shader-f16") || last.features.has("subgroups")) {
            throw Error("optional feature enabled");
          }
          return last;
        } };
      },
    });
    function check(ok, label) { if (!ok) throw Error(label); }
    function block(scale, mask) {
      return [scale & 255, scale >> 8, ...Array(16).fill(mask)];
    }
    const a = block(0x3800, 0);
    a[2] = 129; a[3] = 1; a[17] = 128;
    const bytes = Uint8Array.from([
      ...a, ...block(0xbc00, 255), ...block(1, 255), ...block(0x3c00, 0), ...block(0x8001, 255),
    ]);
    const input = new Float32Array(128).fill(1);
    const request = { input, weights: new Blob([bytes]), rows: 5, budgetBytes: 592 };
    const exact = async (q, expected) => {
      const result = await project(q);
      check(result.backend === "webgpu", "GPU path required: " + result.fallback);
      check(result.gpuBytes <= q.budgetBytes, "over budget");
      const cpu = await reference(q);
      check(cpu.backend === "wasm" && cpu.gpuBytes === 0, "CPU fallback");
      check(result.output.length === expected.length && result.output.every((v,i) =>
        v === expected[i] && v === cpu.output[i]), "small exact output " + result.output);
      return result;
    };
    const first = await exact(request, [-60, -128, 128 * 2 ** -24, -128, -128 * 2 ** -24]);
    check(first.tileRows === 3 && first.gpuBytes === 592, "odd tile");
    const probe = new Float32Array(128);
    for (const [j, i] of [0, 7, 8, 127, 1, 9].entries()) probe[i] = 2 ** j;
    await exact({ ...request, input: probe }, [-16.5, -63, 63 * 2 ** -24, -63, -63 * 2 ** -24]);
    const both = Uint8Array.from([...block(0x3800,255), ...block(0x4000,0),
      ...block(0x3c00,0), ...block(0x3400,255)]);
    await exact({ weights: new Blob([both]), input: new Float32Array(256).fill(1),
      rows: 2, budgetBytes: 1112 }, [-192, -96]);

    // Every byte mask, with bit-distinct dyadic inputs. Test the lowest
    // and highest fraction bits of a half, plus signed zeros and subnormals.
    const all = new Uint8Array(264 * 18);
    const expected = [];
    const scales = [[0x3c00, 1], [0xbc00,-1], [0x8000,-0], [1,2 ** -24],
      [0x7bff,65504], [0x3c01,1+2 ** -10], [0x3e00,1.5], [0x8001,-(2 ** -24)]];
    for (let mask=0; mask<256; mask++) {
      all.set(block(0x3800, mask), mask*18);
      expected.push((mask*2 - 255) * 0.5);
    }
    for (const [i, [half, value]] of scales.entries()) {
      all.set(block(half, 255), (256+i)*18);
      expected.push(255 * value);
    }
    const distinct = new Float32Array(128);
    for (let j=0; j<8; j++) distinct[120+j] = 2 ** j;
    await exact({ weights: new Blob([all]), input: distinct, rows: 264, budgetBytes: 2048 }, expected);

    const reads = [];
    class Interrupted extends Blob {
      slice(first, end) {
        reads.push(first);
        if (reads.length === 2) last.destroy();
        return super.slice(first, end);
      }
    }
    const resumed = await project({ ...request, weights: new Interrupted([bytes]) });
    check(resumed.backend === "wasm" && resumed.output.every((v,i) => v === first.output[i]), "device loss");
    check(resumed.fallback === "DeviceLost" && resumed.gpuBytes === 592, "failed to signal device loss");
    check(reads.join() === "0,54,0,54", "restart at zero " + reads);

    const file = document.querySelector("input").files[0];
    let real;
    if (file) {
      // Absolute range of blk.0.attn_q.weight in the pinned manifest.
      const weights = file.slice(50527424, 50527424 + 589824);
      const input = Float32Array.from({ length: 2048 }, (_,i) => Math.sin((i+1)*0.0731));
      const q = { input, weights, rows: 2048, budgetBytes: 65536 };
      const cpu = await reference(q);
      const gpu = await project(q);
      check(gpu.backend === "webgpu" && gpu.gpuBytes <= q.budgetBytes, "model GPU path");
      check(gpu.tileRows === 193 && gpu.gpuBytes === 65320, "model allocation");
      let max = 0, nonzero = 0;
      for (let i=0; i<2048; i++) {
        const value = cpu.output[i];
        const diff = Math.abs(gpu.output[i] - value);
        check(diff <= 0.0002 + 0.00002 * Math.abs(value), "mismatch at row " + i);
        max = Math.max(diff, max);
        if (value !== 0) nonzero++;
      }
      check(nonzero > 2000, "degenerate reference");
      real = { max, nonzero, tileRows: gpu.tileRows, gpuBytes: gpu.gpuBytes };
    }
    return { devices, real, recovery: resumed.fallback };
  });
  assert.equal(report.devices.length, model ? 6 : 5);
  if (process.env.REQUIRE_HARDWARE === "1") {
    assert.ok(report.devices.every(d => d[3] === false), "physical adapter required");
  }
  console.log(JSON.stringify(report));
} finally {
  await browser.close();
  server.close();
}
