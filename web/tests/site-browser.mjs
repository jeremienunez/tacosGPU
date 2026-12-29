// The home page in Chrome with the real model, as a visitor uses it: download,
// talk, stop, start again. Writes pictures of the page to the given folder.
// Prints each scenario of features/site.feature once its steps have passed.
// Usage: CHROME=/path/to/chrome node web/tests/site-browser.mjs [site] [pictures]
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { extname, join, resolve } from "node:path";

const { chromium } = createRequire(new URL("../site/package.json", import.meta.url))("playwright-core");
const site = resolve(process.argv[2] ?? "artifacts/site");
const pictures = resolve(process.argv[3] ?? "artifacts/pictures");
const types = { ".html": "text/html", ".css": "text/css", ".mjs": "text/javascript", ".wasm": "application/wasm",
  ".woff2": "font/woff2", ".wgsl": "text/plain", ".svg": "image/svg+xml" };
const passed = (id) => console.log("passed", id);
const minutes = (n) => ({ timeout: n * 60_000 });

const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://x").pathname;
  try {
    const body = await readFile(join(site, path === "/" ? "index.html" : path));
    response.setHeader("Content-Type", types[extname(path)] ?? (path === "/" ? "text/html" : "text/plain"));
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const browser = await chromium.launch({ executablePath: process.env.CHROME });
await mkdir(pictures, { recursive: true });
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  const page = await context.newPage();
  const problems = [];
  const hosts = new Set();
  page.on("pageerror", (error) => problems.push(String(error)));
  page.on("console", (line) => line.type() === "error" && problems.push(line.text()));
  page.on("response", (answer) => answer.status() >= 400 && problems.push(`${answer.status()} ${answer.url()}`));
  page.on("request", (request) => hosts.add(new URL(request.url()).hostname));
  const shot = (name, options) => page.screenshot({ path: join(pictures, `${name}.png`), ...options });
  const state = (name, time) => page.locator(`#console[data-state="${name}"]`).waitFor(time);
  const value = async (id) => page.locator(`#${id}`).textContent();
  const send = async (text) => {
    await page.fill("#message", text);
    await page.press("#message", "Enter");
    await state("busy");
  };
  // Nothing scrolls sideways, no text is cut, and the parts of the first screen
  // don't cover each other. Returns what is wrong, in words.
  const layout = () => page.evaluate(() => {
    const found = [];
    const root = document.documentElement;
    if (root.scrollWidth > root.clientWidth) found.push(`page ${root.scrollWidth} > ${root.clientWidth}`);
    for (const item of document.querySelectorAll("h1, h2, h3, p, b, span, button, .star, dd, dt, li, th, td"))
      if (item.scrollWidth > item.clientWidth + 1 && getComputedStyle(item).display !== "inline")
        found.push(`cut: ${item.id || item.tagName} "${item.textContent.slice(0, 40)}"`);
    const box = (query) => document.querySelector(query).getBoundingClientRect();
    const apart = (a, b) => a.right <= b.left + 1 || b.right <= a.left + 1 || a.bottom <= b.top + 1 || b.bottom <= a.top + 1;
    const parts = ["nav", "#top", "#console", "#figures", "#machine"];
    parts.forEach((a, i) => parts.slice(i + 1).forEach((b) => {
      if (!apart(box(a), box(b))) found.push(`${a} covers ${b}`);
    }));
    const [send, frame] = [box("#composer"), box("#console")];
    if (send.bottom > frame.bottom + 1) found.push("the message box leaves the console");
    const start = document.querySelector("#start");
    if (start.scrollHeight > start.clientHeight + 1) found.push(`the start is ${start.scrollHeight - start.clientHeight} px too tall`);
    return found;
  });

  const address = `http://127.0.0.1:${server.address().port}/`;
  await page.goto(address);
  await page.waitForFunction(() => document.querySelectorAll("#models tr").length === 4);
  assert.deepEqual([...hosts], ["127.0.0.1"], "nothing leaves before a click");
  await page.evaluate(() => document.fonts.ready);
  assert.ok(await page.evaluate(() => document.fonts.check('700 20px "Jost"')));
  await shot("1-first-screen");
  // The widest values each figure can take.
  await page.evaluate(() => {
    const widest = { speed: "118.7", first: "12.86 s", reading: "1,343", used: "512", reserved: "349", loaded: "12.63 s",
      backend: "WebAssembly SIMD" };
    for (const [id, text] of Object.entries(widest)) document.getElementById(id).textContent = text;
  });
  for (const [width, height] of [[1920, 1080], [1440, 900], [1024, 768], [768, 1024], [390, 844], [360, 640], [1440, 900]]) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(150);
    assert.deepEqual(await layout(), [], `layout at ${width} x ${height}`);
    assert.ok(await page.evaluate(() => {
      document.querySelector("#console").scrollIntoView();
      return document.querySelector("#composer").getBoundingClientRect().bottom <= innerHeight;
    }), "the whole chat fits one screen");
  }
  console.log("picked", await value("choice"), "|", await value("why"), "|", await value("gpu"), "|", await value("cpu"));

  passed("W16");
  await page.reload();
  await page.waitForFunction(() => document.querySelectorAll("#models tr").length === 4);
  // The first message fetches the model from its repository, then gets its answer.
  await page.fill("#message", "Say hello.");
  await page.press("#message", "Enter");
  await state("busy", minutes(6));
  await state("ready", minutes(6));
  assert.ok(await page.locator("#log .bonsai p").first().textContent());
  passed("W11");
  await page.click("#new");
  console.log("opened", await value("backend"), await value("loaded"), "hosts", [...hosts].join(" "));

  // The public conversation of fixtures/bonsai-1.7b, on the engine that the page serves.
  const answer = await page.evaluate(async () => {
    const [{ loadBonsai }, { saved }] = await Promise.all([import("/engine/index.mjs"), import("/chat/model.mjs")]);
    const model = await loadBonsai(await saved());
    const ids = [];
    const done = await model.generate([
      { role: "system", text: "You answer in one word." },
      { role: "user", text: "What colour is the sky on a clear day?" },
    ], { onToken: ({ id }) => ids.push(id) });
    model.dispose();
    return { ids, text: done.text, stop: done.stop };
  });
  assert.deepEqual(answer, { ids: [10331], text: "Blue", stop: "eos" });

  await send("My name is Ada. What is a GPU, in one sentence?");
  await page.waitForFunction(() => document.querySelector("#speed").textContent !== "–", null, minutes(4));
  await shot("2-answering");
  await state("ready", minutes(6));
  const first = await page.locator("#log .bonsai p").first().textContent();
  assert.ok(first.length > 10, first);
  console.log("answer", JSON.stringify(first), "|", await page.locator("#log .bonsai small").first().textContent());
  for (const id of ["speed", "first", "reading", "used", "reserved", "loaded"]) {
    const text = await value(id);
    assert.match(text, /^[\d.,]+( ms| s)?$/, `${id}: ${text}`);
    console.log(id, text);
  }

  assert.equal(await value("choice"), await value("backend"));
  passed("W10");
  passed("W13");

  const before = Number(await value("used"));
  await send("What is my name?");
  await state("ready", minutes(6));
  console.log("second", JSON.stringify(await page.locator("#log .bonsai p").nth(1).textContent()));
  assert.ok(Number(await value("used")) > before, "the first exchange was read again");
  passed("W12");
  await shot("3-conversation");

  await send("Count from one to one hundred.");
  await page.waitForFunction(() => document.querySelectorAll("#log .bonsai p")[2]?.textContent, null, minutes(4));
  await page.click("#stop");
  await state("ready");
  assert.match(await page.locator("#log .bonsai small").nth(2).textContent(), /stopped/);
  await page.click("#new");
  assert.equal(await page.locator("#log li").count(), 0);
  await send("Say hello.");
  await state("ready", minutes(6));
  assert.ok(await page.locator("#log .bonsai p").first().textContent());

  passed("W14");

  assert.deepEqual(await layout(), []);
  await shot("4-whole-page", { fullPage: true });
  const width = { width: 390, height: 844 };
  await page.setViewportSize(width);
  await page.waitForTimeout(500);
  assert.deepEqual(await layout(), [], "layout of a conversation on a phone");
  await shot("5-phone-talk", { fullPage: true });

  // A second visit finds the model in the browser.
  await page.reload();
  await page.getByRole("button", { name: "Open the saved model" }).waitFor();
  await page.waitForTimeout(500);
  await shot("6-phone-first-screen");
  hosts.clear();
  await page.click("#get");
  await state("ready", minutes(3));
  assert.deepEqual([...hosts], ["127.0.0.1"], "the saved model needs no download");
  await page.click("#forget");
  await page.getByRole("button", { name: "Get the model, 237 MiB" }).waitFor();
  passed("W15");
  assert.deepEqual(problems, []);
  passed("W17");
  await writeFile(join(pictures, "chrome.txt"), browser.version() + "\n");
  console.log("home page: OK in Chrome", browser.version());
} finally {
  await browser.close();
  server.close();
}
