// Optional desktop A/B benchmark. See docs/WEBGPU_GENERATION.md.
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const http = require("node:http");
const { readFileSync: read, writeFileSync: save, mkdirSync } = require("node:fs");
const { createHash } = require("node:crypto");
const assert = require("node:assert/strict");
const path = require("node:path");
const root = path.resolve(process.argv[2] ?? "artifacts/web");
const vendor = process.env.VENDOR;
assert.match(vendor ?? "", /^[a-zA-Z0-9_-]+$/, "set VENDOR to require a specific hardware vendor");
const precision = process.env.PRECISION ?? "int8";
assert.ok(["int8", "f32"].includes(precision));
const repo = process.env.BITGPU_REPO;
assert.ok(repo && process.env.BITGPU_MODULE, "set BITGPU_REPO and BITGPU_MODULE");
const revision = execFileSync("git", ["-C", repo, "rev-parse", "HEAD"], { encoding: "utf8" }).trim();
assert.equal(revision, "fb2d6c00a9a6800a1d92722b87af03007c59ab10");
const folder = repo + "/models/bonsai-1.7b-gguf/";
const assets = {
  "/bitgpu.mjs": process.env.BITGPU_MODULE,
  "/bit-worker.mjs": fileURLToPath(new URL("./reference-worker.mjs", import.meta.url)),
  "/manifest.json": folder + "manifest.json",
  "/aux.bin": folder + "Bonsai-1.7B-Q1_0.aux.bin",
};
const list = [
  "/index.mjs", "/worker.mjs", "/scalar.wasm", "/simd.wasm", "/webgpu.wasm",
  "/gpu/device.mjs", "/gpu/generation.mjs", "/gpu/tables.mjs",
  "/gpu/graph.mjs", "/gpu/state.wgsl", "/gpu/products.wgsl",
];
list.forEach((f) => (assets[f] = root + f));
const bench = http.createServer((req, res) => {
  if (req.url === "/") {
    res.setHeader("content-type", "text/html");
    return res.end('<link rel="icon" href="data:,"><input type="file">');
  }
  if (!Object.hasOwn(assets, req.url)) {
    res.writeHead(404);
    return res.end();
  }
  res.setHeader(
    "Content-Type",
    req.url.endsWith(".mjs") ? "text/javascript" : req.url.endsWith(".wasm") ? "application/wasm" : "text/plain",
  );
  res.setHeader("Cache-Control", "no-store");
  res.end(read(assets[req.url]));
});
const data = fileURLToPath(new URL("../../../fixtures/bonsai-1.7b/", import.meta.url));
const prompt = JSON.parse(read(data + "prompts.json")).prompts.find((p) => p.name === "even-numbers").text;
const input = read(data + "reference_outputs.tsv", "utf8")
  .split("\n")
  .find((x) => x.startsWith("tokens\teven-numbers\t"))
  .split("\t")[4]
  .split(" ")
  .map(Number);
const digest = "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4";
const info = { vendor, revision, precision, input, timestamp: new Date().toISOString(), hashes: {}, samples: [] };
for (const [id, file] of Object.entries(assets))
  info.hashes[id] = createHash("sha256").update(read(file)).digest("hex");
const main = async () => {
  mkdirSync(process.argv[3] ?? "artifacts", { recursive: true });
  await new Promise((resolve) => bench.listen(0, "127.0.0.1", resolve));
  let browser;
  try {
    browser = await chromium.launch({
      executablePath: process.env.CHROME,
      headless: false,
      args: JSON.parse(process.env.FLAGS || '["--enable-gpu","--enable-features=Vulkan","--use-angle=vulkan"]'),
    });
    info.chrome = browser.version();
    const page = await browser.newPage();
    const net = [];
    page.on("console", (m) => {
      if (m.type() === "error") console.error(m.text().slice(0, 200));
    });
    page.on("pageerror", (e) => console.log("error", e.message));
    page.on("request", (req) => net.push(new URL(req.url()).pathname));
    await page.goto("http://127.0.0.1:" + bench.address().port);
    await page.setInputFiles("input", process.env.TACOSGPU_BONSAI_GGUF);
    info.setup = await page.evaluate(async (precision) => {
      const api = await import("./index.mjs");
      const file = document.querySelector("input").files[0];
      const start = performance.now();
      window.model = await api.loadBonsai(file, { backend: "webgpu", precision, gpuBudgetBytes: 360846312 });
      const loaded = performance.now() - start;
      window.w = new Worker("/bit-worker.mjs", { type: "module" });
      window.send = (message, offsets = [], ids = []) =>
        new Promise((resolve, reject) => {
          const go = performance.now();
          w.onmessage = ({ data }) => {
            if (data.type === "id") {
              offsets.push(performance.now() - go);
              ids.push(data.id);
            } else if (data.type === "error") reject(Error(data.message + " " + data.stack));
            else resolve({ elapsed_ms: performance.now() - go, ...data, offsets, ids });
          };
          w.onerror = (e) => reject(Error(e.message));
          w.postMessage(message);
        });
      const bit = await send({ type: "load", file, opts: { activation: precision, kvCache: "f32" } });
      return { backend: model.backend, fallback: model.fallback, load_ms: loaded, bit };
    }, precision);
    assert.equal(info.setup.backend, "webgpu", JSON.stringify(info.setup));
    assert.equal(info.setup.bit.cap.kvCache, "f32");
    assert.equal(info.setup.bit.cap.activation, precision);
    assert.equal(info.setup.bit.cap.maxSeqLen, 512);
    assert.equal(info.setup.bit.adapter[0], vendor);
    assert.equal(info.setup.bit.adapter[2], false);
    const worker = page.workers().find((x) => x.url().endsWith("/worker.mjs"));
    info.device = await worker.evaluate(async () => {
      const a = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
      const { vendor, architecture, isFallbackAdapter } = a.info;
      return { vendor, architecture, isFallbackAdapter };
    });
    assert.equal(info.device.architecture, info.setup.bit.adapter[1]);
    assert.equal(info.device.vendor, vendor);
    assert.equal(info.device.isFallbackAdapter, false);
    await page.context().setOffline(true);
    const before = net.length;
    for (let i = 0; i < 9; i++) {
      for (const engine of i % 2 ? ["BitGPU", "TacosGPU"] : ["TacosGPU", "BitGPU"]) {
        const v = await page.evaluate(
          async ({ prompt, input, engine }) => {
            if (engine === "BitGPU") return send({ type: "run", ids: input });
            const ids = [],
              offsets = [];
            let promptTokens;
            const start = performance.now();
            const result = await model.generate(prompt, {
              maxNewTokens: 128,
              onPrefill: (n) => {
                promptTokens = n;
              },
              onToken: (t) => {
                offsets.push(performance.now() - start);
                ids.push(t.id);
              },
            });
            return { elapsed_ms: performance.now() - start, promptTokens, ids, offsets, result };
          },
          { prompt, input, engine },
        );
        const times = v.offsets;
        const r = {
          engine,
          run: i + 1,
          phase: i === 0 ? "first" : i <= 3 ? "warmup" : "measured",
          ttft_ms: times[0],
          decode_tps: 127000 / (times.at(-1) - times[0]),
          elapsed_ms: v.elapsed_ms,
          sha: createHash("sha256").update(v.ids.join(" ")).digest("hex"),
          tokens: v.ids.length,
          offsets: times,
          gpu: v.result.gpu,
        };
        info.samples.push(r);
        save(
          path.resolve(process.argv[3] ?? "artifacts", vendor + "-" + precision + "-comparison.json"),
          JSON.stringify(info, null, 2) + "\n",
        );
        console.log(r.run, r.engine, r.phase, r.decode_tps.toFixed(2), r.ttft_ms.toFixed(2),
          r.elapsed_ms.toFixed(2), r.tokens);
        assert.equal(r.sha, digest);
        assert.equal(net.length, before);
        assert.equal(times.length, 128);
        assert.ok(r.decode_tps > 0 && Number.isFinite(r.decode_tps));
        if (engine === "TacosGPU") {
          assert.equal(v.promptTokens, 15);
          assert.equal(v.result.tokens, 128);
          assert.equal(v.result.gpu.precision, precision);
          assert.equal(v.result.gpu.readbacks, 17);
        } else {
          assert.equal(v.result.reusedTokens, 0);
          assert.equal(v.cap.kvCache, "f32");
          assert.equal(v.cap.activation, precision);
          assert.deepEqual(v.result.tokens, v.ids);
        }
      }
    }
    await page.evaluate(async () => {
      model.dispose();
      await send({ type: "close" });
      w.terminate();
    });
  } finally {
    await browser?.close();
    bench.close();
  }
};
main().catch((e) => {
  console.error(e);
  process.exit(1);
});
