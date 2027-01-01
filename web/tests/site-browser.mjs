// The home page in Chrome with the real model, as a visitor uses it: download,
// talk, stop, start again. Writes pictures of the page to the given folder.
// Prints each scenario of features/site.feature once its steps have passed.
// Usage: CHROME=/path/to/chrome node web/tests/site-browser.mjs [site] [pictures]
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { extname, join, resolve } from "node:path";
import { everySize, layout } from "./site-layout.mjs";
import { motion, sizes } from "./site-motion.mjs";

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
const browser = await chromium.launch({ executablePath: process.env.CHROME, args: JSON.parse(process.env.CHROME_ARGS ?? "[]") });
await mkdir(pictures, { recursive: true });
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce",
    permissions: ["clipboard-read", "clipboard-write"] });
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
  const address = `http://127.0.0.1:${server.address().port}/`;
  await page.goto(address);
  await page.waitForFunction(() => document.querySelectorAll("#models dt").length === 5);
  assert.deepEqual([...hosts], ["127.0.0.1"], "nothing leaves before a click");
  await page.evaluate(() => document.fonts.ready);
  // The typefaces of the page, and digits of one width where a figure moves.
  for (const name of ["700 20px Gabarito", "400 20px Figtree"])
    assert.ok(await page.evaluate((font) => document.fonts.check(font) && [...document.fonts].some((face) =>
      font.endsWith(face.family.replaceAll('"', "")) && face.status === "loaded"), name), name);
  assert.equal(await page.evaluate(() => {
    const speed = document.querySelector("#speed").cloneNode();
    document.querySelector("#rings").append(speed);
    speed.style.cssText = "position: absolute; font: var(--type-figure); font-variant-numeric: tabular-nums";
    const widths = ["111.11", "888.88", "400.70"].map((text) => (speed.textContent = text) && speed.getBoundingClientRect().width);
    speed.remove();
    return new Set(widths.map((width) => width.toFixed(1))).size;
  }), 1);
  passed("W24");
  await shot("1-first-screen");
  await everySize(page, shot);
  // Its made-up conversation goes away with the page: what follows is a first visit.
  await page.reload();
  await page.waitForFunction(() => document.querySelectorAll("#models dt").length === 5);
  const picked = await page.locator("[data-path][aria-current] b").textContent();
  console.log("picked", picked, "|", await value("why"), "|", await value("device"));
  // A card that the page can use: the larger models are open to try. Elsewhere each says why.
  const card = picked === "WebGPU";

  passed("W16");
  passed("W22");
  passed("W32");
  // One box, with its names. The foot says what the first question downloads.
  for (const [role, name, id] of [["textbox", "Your message", "message"], ["button", /^Model/, "model"], ["button", /^Reasoning/, "mode"], ["button", "Ask", "send"]])
    assert.equal(await page.locator("#composer").getByRole(role, { name, exact: typeof name === "string" }).getAttribute("id"), id);
  assert.match(await value("fact"), /first question downloads 237 MiB, once/);
  // What a card takes for each model before its first token, why it opens here or not, and what
  // one more token adds. Each model has the context of its file.
  const listed = await page.locator("#models div").evaluateAll((all) => all.map((row) => [...row.children].map((cell) => cell.textContent)));
  assert.deepEqual(listed.map(([name, fixed, , slot]) => [name, fixed, slot]), [
    ["Bonsai 1.7B", "250 MiB", "+ 224 KiB a token"],
    ["Bonsai 2 2B", "512 MiB", "+ 24 KiB a token"],
    ["Bonsai 2 4B", "1.1 GiB", "+ 64 KiB a token"],
    ["Bonsai 2 9B", "2.3 GiB", "+ 64 KiB a token"],
    ["Bonsai 2.5 27B", "6.9 GiB", "+ 128 KiB a token"],
  ]);
  const here = card ? /^opens if the card has [\d.]+ (MiB|GiB) free$/ : /^needs a (graphics card|browser with JSPI)/;
  assert.equal(listed[0][2], "runs here, on every path");
  for (const [, , why] of listed.slice(1, 4)) assert.match(why, here);
  assert.equal(listed[4][2], "command line only, for now");
  assert.match(await page.locator("#path .note").last().textContent(),
    /has the context of its file: 32,768 tokens for Bonsai 1\.7B, 262,144 for the others\.$/);
  assert.match(await page.locator(".plan .claim p").textContent(),
    /^On WebGPU, Bonsai 1\.7B takes 250 MiB of .* 224 KiB of F32 KV cache for each token read or written: 7\.0 GiB for the 32,768 tokens of its file\./);
  passed("W106");
  // The menu: Auto and five models. What nothing here can open is closed, with
  // its reason. A choice is found again on the next visit.
  const chosen = (group) => page.locator(`input[name="${group}"]:checked`).getAttribute("value");
  const choose = async (menu, group, id) => {
    await page.click(`#${menu}`);
    await page.locator(`label:has(input[name="${group}"][value="${id}"])`).click();
  };
  await page.click("#model");
  const rows = await page.locator("#model-list label").evaluateAll((all) => all.map((row) => [row.control.value, row.control.disabled, row.textContent]));
  assert.deepEqual(rows.map(([id]) => id), ["auto", "1.7b", "2b", "4b", "9b", "27b"]);
  const larger = card ? [false, /Opens if the card has [\d.]+ (MiB|GiB) free/] : [true, /Needs a (graphics card|browser with JSPI)/];
  const menuRows = { auto: [false, /Takes Bonsai 1\.7B: opens on every device/], "1.7b": [false, /Runs here, on every path/],
    "2b": larger, "4b": larger, "9b": larger, "27b": [true, /Command line only, for now/] };
  for (const [id, disabled, text] of rows) {
    const [closed, reason] = menuRows[id];
    assert.equal(disabled, closed, text);
    assert.match(text, reason);
    if (id !== "auto") assert.match(text, /\d (MiB|GiB)$/);
  }
  passed("W105");
  assert.equal(await chosen("model"), "auto");
  // From the keyboard: the choice has the focus, Escape gives it back to the button.
  assert.equal(await page.evaluate(() => document.activeElement.value), "auto");
  await page.keyboard.press("ArrowDown");
  assert.equal(await chosen("model"), "1.7b");
  assert.ok(await page.locator("#model-menu").isVisible(), "an arrow key leaves the menu open");
  await page.keyboard.press("Escape");
  assert.deepEqual([await page.locator("#model-menu").isVisible(), await page.evaluate(() => document.activeElement.id)], [false, "model"]);
  await page.click("#mode");
  assert.ok(await page.locator("#mode-menu").isVisible());
  // The header is never under a menu.
  await page.click("#backend");
  assert.equal(await page.locator("#mode-menu").isVisible(), false, "a click elsewhere closes it");
  passed("W35");
  await page.reload();
  await page.waitForFunction(() => document.querySelectorAll("#model-list label").length === 6);
  assert.equal(await chosen("model"), "1.7b");
  await choose("model", "model", "auto");
  // A choice closes the menu, once its click is over.
  await page.locator("#model-menu").waitFor({ state: "hidden" });
  passed("W27");
  console.log("menu", rows.map(([, , text]) => text).join(" | "), "| path:", await value("path-why"));
  // Think first is closed to a model that does not think, as 1.7B.
  await page.click("#mode");
  assert.deepEqual(await page.locator("#mode-list input").evaluateAll((all) => all.map((row) => [row.value, row.disabled])),
    [["direct", false], ["steps", false], ["think", true]]);
  await page.keyboard.press("Escape");
  // Going through the page with the keyboard opens nothing. Writing does.
  const full = () => page.evaluate(() => document.body.classList.contains("full"));
  await page.focus("#message");
  assert.equal(await full(), false);
  await page.keyboard.type("a");
  assert.equal(await full(), true);
  assert.equal(await page.locator(".top").evaluate((node) => node.inert), true);
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => !document.body.classList.contains("full"));
  assert.deepEqual([await page.inputValue("#message"), await page.evaluate(() => document.activeElement.id)], ["a", "arch"]);
  await page.click("#message");
  assert.equal(await full(), true);
  await page.goBack();
  await page.waitForFunction(() => !document.body.classList.contains("full"));
  await page.fill("#message", "");
  await page.reload();
  await page.waitForFunction(() => document.querySelectorAll("#models dt").length === 5);
  // The first message fetches the model from its repository, then gets its answer.
  await page.fill("#message", "Say hello.");
  await page.evaluate(() => {
    const console = document.querySelector("#console");
    const lit = (query) => document.querySelectorAll(`${query}.on`).length / document.querySelectorAll(query).length;
    globalThis.steps = [];
    new MutationObserver(() => globalThis.steps.push([console.dataset.load, lit("#loader .sign"), lit("#wall .trace"),
      document.querySelector("#got").textContent + document.querySelector("#unit").textContent])).observe(console, { attributes: true, childList: true, characterData: true, subtree: true });
  });
  await page.press("#message", "Enter");
  await page.waitForFunction(() => Number(document.querySelector("#got").textContent) > 2, null, minutes(2));
  await shot("2-download");
  // Back to the site: the download goes on, and the chat can be opened again.
  await page.click("#back");
  await page.waitForFunction(() => !document.body.classList.contains("full"));
  await page.click("#open");
  // On a graphics card the answer may be over already: only its end is waited for.
  await state("ready", minutes(6));
  assert.ok(await page.locator("#log .ans").first().textContent());
  passed("W11");
  // What the loader and the wall showed on the way: the same share, never a percentage.
  const steps = await page.evaluate(() => globalThis.steps);
  assert.deepEqual(steps.map(([name]) => name).filter((name, i, all) => name !== all[i - 1]), ["load", "check", "done", "idle"]);
  const filling = steps.filter(([name]) => name === "load");
  assert.ok(filling.some(([, signs]) => signs > 0 && signs < 1), `${filling.length} steps`);
  filling.forEach(([, signs, wall], i) => {
    assert.ok(signs >= (filling[i - 1]?.[1] ?? 0), "the loader never goes back");
    assert.ok(Math.abs(signs - wall) < 0.03, `loader ${signs}, wall ${wall}`);
  });
  for (const [name, signs, , words] of steps) {
    assert.ok(!words.includes("%"), words);
    if (["check", "done"].includes(name)) assert.equal(signs, 1);
  }
  console.log("loader", filling.length, "steps,", steps.filter(([name]) => name === "check").at(-1)[3].trim());
  passed("W23");
  await page.click("#new");
  console.log("opened", await value("backend"), "hosts", [...hosts].join(" "));

  // The public conversation of fixtures/bonsai-1.7b, on the engine that the page serves: on the
  // processor, with a context that holds this conversation and takes little memory.
  const answer = await page.evaluate(async () => {
    const [{ loadBonsai }, { saved }, { models }, { PLAN }] = await Promise.all(
      [import("/engine/index.mjs"), import("/chat/model.mjs"), import("/models.mjs"), import("/chat/engine.mjs")]);
    const model = await loadBonsai(await saved(models[0]), { backend: "auto",
      settings: { "kv-format": PLAN["kv-format"] }, context: 512 });
    const ids = [];
    const done = await model.generate([
      { role: "system", text: "You answer in one word." },
      { role: "user", text: "What colour is the sky on a clear day?" },
    ], { maxNewTokens: 8, onToken: ({ id }) => ids.push(id) });
    model.dispose();
    return { ids, text: done.text, stop: done.stop };
  });
  assert.deepEqual(answer, { ids: [10331], text: "Blue", stop: "eos" });

  await send("My name is Ada. What is a GPU, in one sentence?");
  await page.waitForFunction(() => document.querySelector("#speed").textContent !== "–", null, minutes(4));
  await shot("2-answering");
  await state("ready", minutes(6));
  const first = await page.locator("#log .ans").first().textContent();
  assert.ok(first.length > 10, first);
  console.log("answer", JSON.stringify(first), "|", await value("backend"));
  for (const id of ["speed", "first", "reading", "reserved"]) {
    const text = await value(id);
    assert.match(text, /^[\d.,]+( ms| s| \/ [\d,]+)?$/, `${id}: ${text}`);
    console.log(id, text, id === "reserved" ? await value("reserved-name") : "");
  }
  // Memory follows the path that opened: on a card, what the engine took beside what the whole
  // context would take. On the processor, the memory of the module.
  assert.equal(await value("reserved-name"), card ? "MiB VRAM" : "MiB RAM");
  const [, held] = (await value("used")).match(/^[\d,]+ of ([\d,]+) tokens$/) ?? [];
  // The context is that of the file on every path, and a processor takes its memory with the text.
  assert.equal(held, "32,768");
  if (!card) assert.ok(Number((await value("reserved")).replace(",", "")) < 2 * 237);
  assert.equal(await page.locator("#rings .r3").getAttribute("visibility"), card ? "visible" : "hidden");
  assert.equal(await page.locator("#rings .r2").getAttribute("visibility"), "visible");
  assert.ok((await value("backend")).startsWith(picked), await value("backend"));
  // Without motion a figure stands at its full size.
  assert.ok(await page.evaluate(() => {
    const speed = document.querySelector("#speed");
    return Math.abs(speed.getBoundingClientRect().height - speed.offsetHeight) < 1;
  }));
  passed("W10");
  passed("W13");

  // The words stay words. Under them, the last bytes in signs, hidden from a reader.
  const woven = () => page.evaluate(async () => {
    const { hem } = await import("/chat/weaves.mjs");
    const signs = (html) => [...html.matchAll(/ d="([^"]+)"/g)].map(([, d]) => d).join("|");
    return [...document.querySelectorAll("#log .turn")].map((turn) => {
      const [said, weave] = [turn.querySelector(".ans").dataset.said, turn.querySelector(".hem")];
      return [weave.getAttribute("aria-hidden"), signs(weave.innerHTML) === signs(hem(said, 64)), turn.querySelector(".wait").hidden];
    });
  });
  assert.deepEqual(await woven(), [["true", true, true]]);
  const slots = async () => Number((await value("used")).split(" ")[0].replaceAll(",", ""));
  const before = await slots();
  await send("What is my name?");
  await state("ready", minutes(6));
  console.log("second", JSON.stringify(await page.locator("#log .ans").nth(1).textContent()));
  assert.ok(await slots() > before, "the first exchange was read again");
  passed("W12");
  assert.deepEqual(await woven(), [["true", true, true], ["true", true, true]]);
  assert.deepEqual(await layout(page), [], "layout of a real conversation");
  assert.equal(await page.locator("#log[aria-live=polite]").getAttribute("aria-busy"), "false");
  passed("W25");
  // Copy stands under the last answer alone, and takes the words. The sampler is
  // greedy: a finished answer would come back the same, so nothing offers it.
  const act = (name) => page.locator("#log").getByRole("button", { name, exact: true });
  assert.deepEqual([await act("Copy").count(), await act("Try again").count()], [1, 0]);
  await act("Copy").click();
  await act("Copied").waitFor();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), await page.locator("#log .last .ans").getAttribute("data-said"));
  assert.equal(await value("status"), "Copied");
  await shot("3-conversation");

  await send("Count from one to one hundred.");
  assert.equal(await page.evaluate(() => document.activeElement.id), "stop");
  assert.equal(await page.locator("#log").getAttribute("aria-busy"), "true");
  await page.waitForFunction(() => document.querySelectorAll("#log .ans")[2]?.textContent, null, minutes(4));
  // A key still held down repeats: it must not stop what it has just asked.
  await page.evaluate(() => document.activeElement.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", repeat: true, bubbles: true, cancelable: true })) &&
    document.activeElement.click());
  assert.equal(await page.locator("#console").getAttribute("data-state"), "busy");
  await page.keyboard.press("Enter");
  await state("ready");
  assert.match(await page.locator("#log .note").nth(2).textContent(), /Stopped/);
  assert.equal(await page.evaluate(() => document.activeElement.id), "message");
  passed("W26");
  assert.equal(await act("Try again").count(), 1, "a stopped answer can be asked again");
  await page.click("#new");
  assert.equal(await page.locator("#log li").count(), 0);
  await send("Say hello.");
  await state("ready", minutes(6));
  assert.ok(await page.locator("#log .ans").first().textContent());

  passed("W14");
  // A stopped answer can be asked again, from the keyboard, with a draft in the field.
  const whole = await page.locator("#log .ans").first().textContent();
  await page.click("#new");
  await send("Say hello.");
  await page.waitForFunction(() => document.querySelector("#log .ans")?.textContent, null, minutes(4));
  await page.click("#stop");
  await state("ready");
  await page.fill("#message", "a draft");
  // On a screen too low for the answer, the question stays on top of it.
  const screen = page.viewportSize();
  await page.setViewportSize({ width: screen.width, height: 520 });
  await act("Try again").focus();
  await page.keyboard.press("Enter");
  await state("busy");
  assert.equal(await page.evaluate(() => document.activeElement.id), "stop");
  await state("ready", minutes(6));
  assert.deepEqual(await page.locator("#log .ask").allTextContents(), ["Say hello.", "Say hello."]);
  assert.equal(await page.inputValue("#message"), "a draft");
  assert.deepEqual([await act("Copy").count(), await act("Try again").count()], [1, 0]);
  // The stopped answer is out of the context: the whole one comes, as if asked once.
  const [part, again] = await page.locator("#log .ans").allTextContents();
  console.log("again", JSON.stringify([part, again]));
  assert.ok(part.length < again.length);
  assert.equal(again, whole);
  await page.fill("#message", "");
  passed("W29");
  const lines = page.evaluate(() => {
    const [log, ask] = ["#log", "#log .last .ask"].map((query) => document.querySelector(query));
    return { under: ask.getBoundingClientRect().top - log.getBoundingClientRect().top, room: parseFloat(getComputedStyle(log).paddingTop) };
  });
  const { under, room } = await lines;
  assert.ok(Math.abs(under - room) <= 1, `the question is on top: ${under} for ${room}`);
  const left = await page.evaluate(() => {
    const log = document.querySelector("#log");
    log.scrollTo({ top: log.scrollHeight, behavior: "instant" });
    return document.querySelector("#dock").getBoundingClientRect().top - document.querySelector("#log .last [data-act=copy]").getBoundingClientRect().bottom;
  });
  assert.ok(left >= 0, `Copy is whole above the box: ${left}`);
  await page.setViewportSize(screen);
  passed("W31");

  // One sentence: a system message, that the conversation does not show.
  await page.click("#new");
  await choose("mode", "length", "short");
  await page.keyboard.press("Escape");
  await send("What is a GPU?");
  await state("ready", minutes(6));
  assert.deepEqual(await page.locator("#log .ask").allTextContents(), ["What is a GPU?"]);
  console.log("one sentence", JSON.stringify(await page.locator("#log .last .ans").getAttribute("data-said")));
  await choose("mode", "length", "full");
  await page.keyboard.press("Escape");
  passed("W36");
  passed("W38");
  // An answer longer than the 128 tokens that the page used to allow goes to its end, or to the
  // end of the context, which is then full, and the cut is said.
  await page.click("#new");
  await send("Count from one to one hundred.");
  await state("ready", minutes(6));
  const [written, cut] = await page.locator("#log .last").evaluate((turn) => [turn.querySelector(".ans").dataset.said, turn.querySelector(".note").textContent]);
  console.log("whole", JSON.stringify([await value("used"), cut, written.slice(-40)]));
  assert.ok(await slots() > 200, await value("used"));
  if (cut) {
    assert.match(cut, /^cut at \d+ tokens, at the end of the context$/);
    const [used, , limit] = (await value("used")).split(" ");
    assert.equal(used, limit);
  }
  passed("W107");
  // Another path opens at the next message, from the file that is already here. It reads the
  // whole conversation again, so this one is short.
  await page.click("#new");
  await send("Say hello.");
  await state("ready", minutes(6));
  hosts.clear();
  await choose("model", "path", "cpu");
  await page.keyboard.press("Escape");
  // The answer goes on while the visitor is on the site.
  await send("Say hello.");
  await page.goBack();
  await page.waitForFunction(() => !document.body.classList.contains("full"));
  await state("ready", minutes(6));
  assert.equal(await full(), false, "the end of an answer opens nothing");
  assert.match(await value("backend"), /^WASM/);
  assert.deepEqual([...hosts].filter((host) => host !== "127.0.0.1"), []);
  passed("W21");
  assert.equal(await page.locator("#log .past").first().isVisible(), false, "the site shows the last exchange");
  await page.click("#open");
  assert.equal(await page.locator("#log .past").first().isVisible(), true);
  await page.click("#back");
  await page.waitForFunction(() => !document.body.classList.contains("full"));
  passed("W37");

  // Without motion every claim stands in its final state. With motion each one
  // plays when it comes into view, and ends there too.
  assert.equal(await page.locator(".armed, .play").count(), 0);
  const moving = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
  await moving.goto(address);
  await moving.waitForFunction(() => document.querySelectorAll("#models dt").length === 5);
  await motion(moving);
  passed("W28");
  for (const claim of ["pack", "plan", "path", "speed"]) {
    const item = moving.locator(`[data-claim="${claim}"]`);
    await item.scrollIntoViewIfNeeded();
    await moving.locator(`[data-claim="${claim}"].play`).waitFor(minutes(0.2));
    // A click plays it again from the start.
    await item.locator(".proof").click();
    assert.ok(await item.evaluate((node) => node.getAnimations({ subtree: true }).length > 0), `${claim} moves`);
    await item.evaluate((node) => Promise.all(node.getAnimations({ subtree: true }).map((move) => move.finished)));
    assert.equal(await item.evaluate((node) => getComputedStyle(node.querySelector(".proof")).opacity), "1");
  }
  passed("W19");
  await sizes(moving);
  await moving.context().close();
  passed("W43");
  passed("W44");

  assert.deepEqual(await layout(page), []);
  await shot("4-whole-page", { fullPage: true });
  const width = { width: 390, height: 844 };
  await page.setViewportSize(width);
  await page.waitForTimeout(500);
  assert.deepEqual(await layout(page), [], "layout of a conversation on a phone");
  await shot("5-phone-talk", { fullPage: true });
  await page.click("#open");
  assert.deepEqual(await layout(page), [], "layout of a conversation on a phone, in full screen");
  await shot("5-phone-full");
  await page.goBack();

  // A second visit finds the model in the browser.
  await page.reload();
  await page.waitForFunction(() => document.querySelector("#get").textContent === "Open the saved model");
  await page.waitForTimeout(500);
  await shot("6-phone-first-screen");
  hosts.clear();
  await page.click("#model");
  await page.click("#get");
  await state("ready", minutes(3));
  assert.deepEqual([...hosts], ["127.0.0.1"], "the saved model needs no download");
  await page.click("#model");
  await page.click("#forget");
  await page.click("#model");
  await page.getByRole("button", { name: "Load Bonsai 1.7B, 237 MiB" }).waitFor();
  passed("W15");
  assert.deepEqual(problems, []);
  passed("W17");
  await writeFile(join(pictures, "chrome.txt"), browser.version() + "\n");
  console.log("home page: OK in Chrome", browser.version());
} finally {
  await browser.close();
  server.close();
}
