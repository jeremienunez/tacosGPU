// Optional local browser check. No server, network, download or GGUF in Git.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { chromium } = createRequire(import.meta.url)("playwright");
const url = pathToFileURL(resolve(process.argv[2] ?? "artifacts/TacosGPU.html")).href;
const file = process.env.TACOSGPU_BONSAI_GGUF;
assert.ok(file, "set TACOSGPU_BONSAI_GGUF");
const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  headless: process.env.HEADED !== "1",
  args: JSON.parse(process.env.CHROME_ARGS ?? "[]"),
});

try {
  const context = await browser.newContext({ offline: true });
  const requests = [];
  context.on("request", r => {
    if (r.url() !== url && !r.url().startsWith("blob:")) requests.push(r.url().split(":")[0]);
  });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.setDefaultTimeout(90000);
  await page.goto(url);
  assert.equal(await page.evaluate(() => navigator.onLine), false);
  const text = id => page.locator("#" + id).textContent();
  const run = async () => {
    await page.click("#run");
    await page.locator("#cancel").waitFor({ state: "hidden" });
    assert.equal(await text("status"), "Quota atteint");
  };

  await page.setInputFiles("#file", {
    name: "short.gguf", mimeType: "application/octet-stream", buffer: Buffer.from("GGUF"),
  });
  assert.equal(await text("status"), "Fichier incompatible");
  assert.ok(await page.isDisabled("#run"));
  const chooser = page.waitForEvent("filechooser");
  await page.click("#open");
  await (await chooser).setFiles(file);
  await page.click("#hello");
  await run();
  assert.equal(await text("output"), ":");
  const backend = await text("engine");
  console.log(browser.version(), backend);
  if (process.env.REQUIRE_HARDWARE === "1") assert.equal(backend, "WebGPU + WASM");

  if (backend === "WebGPU + WASM") {
    const [worker] = page.workers();
    const adapter = await worker.evaluate(async () => {
      const device = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
      const { vendor, architecture, isFallbackAdapter } = device.info;
      return { vendor, architecture, isFallbackAdapter };
    });
    console.log(adapter);
    if (process.env.REQUIRE_HARDWARE === "1") assert.equal(adapter.isFallbackAdapter, false);
    if (process.env.VENDOR) assert.equal(adapter.vendor, process.env.VENDOR);

    await worker.evaluate(() => {
      self.observed = [];
      const post = self.postMessage.bind(self);
      self.postMessage = (data, ...rest) => {
        if (data.type === "token") self.observed.push(data.id);
        return post(data, ...rest);
      };
    });
    await page.click("#sequence");
    await run();
    const ids = await worker.evaluate(() => self.observed);
    assert.equal(ids.length, 128);
    assert.equal(createHash("sha256").update(ids.join(" ")).digest("hex"),
      "d6f46f8f28b04ec1a2182411c6926b472549b3971d2224483e340c8532a3b8b4");
    assert.equal(await text("count"), "128 / 128 tokens");
    assert.equal(await text("reads"), "17");
    assert.notEqual(await text("rate"), "—");
    assert.notEqual(await text("latency"), "—");
    const closed = worker.waitForEvent("close");
    await page.click("#run");
    await page.click("#cancel");
    await closed;
    assert.equal(await text("status"), "Arrêt demandé");
    console.log("128 IDs correct, worker closed after abort");
  }

  await page.selectOption("#budget", "134217728");
  await page.click("#hello");
  await run();
  assert.match(await text("engine"), /^WASM/);
  assert.equal(await text("output"), ":");
  assert.deepEqual(errors, []);
  assert.deepEqual(requests, []);
  console.log("CPU fallback succeeded with no network or companion files");
} finally {
  await browser.close();
}
