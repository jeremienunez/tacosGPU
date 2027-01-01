// A build of the web module in a real Chrome, for the trials that compute. No test here.
// TACOSGPU_BONSAI_GGUF is the 1.7B file, TACOSGPU_HYBRID_MODELS the directory of the hybrids,
// CHROME the browser and CHROME_ARGS its switches, as a list in JSON. A trial may have a function
// run first in the worker of the build: nothing else of the build changes.
// FAULT="/worker.mjs => a text => another" plants a fault in the copy that is served, never in
// the build: the trial must then fail. No model file nor request text goes to the server.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const bundle = resolve(process.argv[2] ?? "artifacts/web");
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z-]+\.mjs)$/;
const KINDS = { mjs: "text/javascript", wasm: "application/wasm" };
const [faulty, text, other] = process.env.FAULT?.split(" => ") ?? [];
if (faulty) assert.ok((await readFile(bundle + faulty)).includes(text), "no such text in " + faulty);

// What the page asks of a card.
export const PLAN = { activation: "int8", "activation-group": 32, "kv-format": "f32", "kv-home": "card",
  placement: "card", steps: 8, lanes: 16 };
export const passed = (id) => console.log("passed", id);
// A page that never answers is closed, and the trial fails: milliseconds, past what any trial takes.
const LONGEST = 90_000;
export const SWITCHES = JSON.parse(process.env.CHROME_ARGS ?? "[]");

export const DENSE = process.env.TACOSGPU_BONSAI_GGUF;
assert.ok(DENSE, "set TACOSGPU_BONSAI_GGUF");
export function hybrid() {
  const models = process.env.TACOSGPU_HYBRID_MODELS;
  assert.ok(models, "set TACOSGPU_HYBRID_MODELS");
  return resolve(models, "Ternary-Bonsai-2-2B-PTQ1_0.gguf");
}

async function served(path, first) {
  const bytes = await readFile(bundle + path);
  if (path !== faulty && path !== "/worker.mjs") return bytes;
  const source = path === faulty ? bytes.toString().replace(text, () => other) : bytes.toString();
  return path === "/worker.mjs" && first ? `(${first})();\n${source}` : source;
}

// Open a page on the build, with a place for a file. `first` runs in the worker before the build.
// `asked` holds what the trial asks of the server beside the build: a path, and what is done
// before the answer.
export async function open({ first, asked = {}, switches = SWITCHES, host = "127.0.0.1" } = {}) {
  const server = createServer(async (request, answer) => {
    answer.setHeader("Cache-Control", "no-store");
    if (request.url === "/") {
      answer.setHeader("Content-Type", "text/html");
      return answer.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
    }
    if (Object.hasOwn(asked, request.url)) {
      await asked[request.url]();
      return answer.end();
    }
    if (!SERVED.test(request.url)) return answer.writeHead(404).end();
    answer.setHeader("Content-Type", KINDS[request.url.split(".").at(-1)]);
    answer.end(await served(request.url, first));
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const browser = await chromium.launch({ executablePath: process.env.CHROME, args: switches });
  const end = setTimeout(() => browser.close(), LONGEST);
  const page = await browser.newPage();
  const requests = [];
  page.on("request", (request) => requests.push(new URL(request.url()).pathname));
  page.on("console", (said) => console.log(said.text()));
  await page.goto("http://" + host + ":" + server.address().port);
  await page.evaluate(async () => { window.api = await import("./index.mjs"); });
  return { browser, page, requests, async close() {
    clearTimeout(end);
    await browser.close();
    server.close();
  } };
}

// Wait until `seen` gives something true, for ten seconds at most.
export async function until(seen, what) {
  for (let tries = 0; tries < 200; tries++) {
    const found = await seen();
    if (found) return found;
    await new Promise((later) => setTimeout(later, 50));
  }
  assert.fail("never seen: " + what);
}
