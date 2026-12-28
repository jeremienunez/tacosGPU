// Local secure context shared by the timing and score probes. Serve
// explicitly supplied assets only. The GGUF stays in the file input.
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { createRequire } from "node:module";

export async function withGpu(assets, run) {
  const { chromium } = createRequire(import.meta.url)("playwright");
  const { CHROME, CHROME_ARGS, VENDOR } = process.env;
  assert.ok(["intel", "nvidia"].includes(VENDOR), "require a physical VENDOR");
  const server = createServer((req, res) => {
    res.setHeader("Cache-Control", "no-store");
    if (req.url === "/") {
      res.setHeader("Content-Type","text/html");
      return res.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
    }
    const asset = assets.get(req.url);
    if (!asset) {
      res.writeHead(404);
      return res.end();
    }
    res.setHeader("Content-Type",req.url.endsWith(".mjs") ? "text/javascript" :
      req.url.endsWith(".wasm") ? "application/wasm" : "text/plain");
    res.end(asset);
  });
  let browser;
  try {
    await new Promise((ok,fail) => server.once("error",fail).listen(0,"127.0.0.1",ok));
    browser = await chromium.launch({
      executablePath:CHROME, headless:false, args:JSON.parse(CHROME_ARGS ?? "[]"),
    });
    const page = await browser.newPage();
    const errors=[];
    page.on("pageerror", e => errors.push(e.message));
    await page.goto("http://127.0.0.1:"+server.address().port);
    const info = await page.evaluate(async () => {
      const adapter = await navigator.gpu?.requestAdapter({ powerPreference:"high-performance" });
      if (!adapter || adapter.info.isFallbackAdapter) throw Error("Hardware required");
      const { vendor, architecture } = adapter.info;
      return { vendor, architecture, timestamps:adapter.features.has("timestamp-query") };
    });
    assert.equal(info.vendor, VENDOR);
    const result = await run(page, {...info, browser:browser.version()});
    assert.deepEqual(errors,[]);
    return result;
  } finally {
    await browser?.close();
    server.close();
  }
}
