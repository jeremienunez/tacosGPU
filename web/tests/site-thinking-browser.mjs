// A real hybrid on the page, in Chrome on a graphics card, as a visitor talks with it: several
// questions with its thought, one stopped in a long thought on a small screen, then one without.
// The trial cuts a long answer, the page does not. Writes pictures of the chat to the given folder.
// Usage: CHROME=/path/to/chrome TACOSGPU_HYBRID_MODELS=/path/to/directory \
//   node web/tests/site-thinking-browser.mjs [site] [pictures]
import assert from "node:assert/strict";
import { mkdir, readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { extname, join, resolve } from "node:path";

const { chromium } = createRequire(new URL("../site/package.json", import.meta.url))("playwright-core");
const site = resolve(process.argv[2] ?? "artifacts/site");
const pictures = resolve(process.argv[3] ?? "artifacts/pictures");
assert.ok(process.env.TACOSGPU_HYBRID_MODELS, "set TACOSGPU_HYBRID_MODELS");
const file = resolve(process.env.TACOSGPU_HYBRID_MODELS, "Ternary-Bonsai-2-2B-PTQ1_0.gguf");
const types = { ".html": "text/html", ".css": "text/css", ".mjs": "text/javascript", ".wasm": "application/wasm",
  ".woff2": "font/woff2", ".wgsl": "text/plain", ".svg": "image/svg+xml" };
// The engine of the page with the trial listening: it keeps what each request sends, and cuts an
// answer at a few hundred tokens, a thought included. The real module is served beside it.
const WATCHED = `import { loadBonsai as load } from "./index.real.mjs";
export * from "./index.real.mjs";
export async function loadBonsai(file, options) {
  const model = await load(file, options);
  const generate = (turns, more) => {
    (globalThis.asked ??= []).push({ think: more.think, turns: structuredClone(turns) });
    return model.generate(turns, { ...more, maxNewTokens: more.think ? 600 : 100 });
  };
  const of = (name) => (typeof model[name] === "function" ? model[name].bind(model) : model[name]);
  return new Proxy(model, { get: (_, name) => (name === "generate" ? generate : of(name)) });
}
`;

const server = createServer(async (request, response) => {
  const path = new URL(request.url, "http://x").pathname;
  try {
    const body = path === "/engine/index.mjs" ? WATCHED
      : await readFile(join(site, path === "/" ? "index.html" : path === "/engine/index.real.mjs" ? "engine/index.mjs" : path));
    response.setHeader("Content-Type", types[extname(path)] ?? (path === "/" ? "text/html" : "text/plain"));
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const browser = await chromium.launch({ executablePath: process.env.CHROME, args: JSON.parse(process.env.CHROME_ARGS ?? "[]") });
// A page that never answers is closed, and the trial fails.
const end = setTimeout(() => browser.close(), 150_000);
const began = Date.now();
const step = (what) => console.log(((Date.now() - began) / 1000).toFixed(1), what);
const passed = (id) => console.log("passed", id);
await mkdir(pictures, { recursive: true });
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: "reduce" });
  const problems = [];
  page.on("pageerror", (error) => problems.push(String(error)));
  page.on("console", (line) => line.type() === "error" && problems.push(line.text()));
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  // A browser that has just started may find its card late: the page is loaded once it has it.
  await page.waitForFunction(async () => Boolean(await navigator.gpu?.requestAdapter()), null,
    { polling: 200, timeout: 10_000 });
  await page.reload();
  await page.waitForFunction(() => document.querySelectorAll("#models dt").length === 5);
  const shot = (name) => page.screenshot({ path: join(pictures, `${name}.png`) });
  const pick = async (button, list, name) => {
    await page.click(button);
    await page.locator(`${list} label`, { hasText: name }).click();
    await page.locator(`${button}-menu`).waitFor({ state: "hidden" });
  };
  const send = async (text) => {
    await page.fill("#message", text);
    await page.press("#message", "Enter");
  };
  // The answers that are over, each with something said or offered under it, or what the page says
  // went wrong.
  const answered = async (count) => {
    const over = "#log .turn:has(.after > :is(.acts, .note):not([hidden]))";
    await page.waitForFunction(([turn, n]) => document.querySelectorAll(turn).length === n ||
      document.querySelector("#trouble").textContent, [over, count], { timeout: 60_000 });
    assert.equal(await page.locator("#trouble").textContent(), "");
    step(`answer ${count}`);
  };
  const turns = () => page.locator("#log .turn").evaluateAll((all) => all.map((turn) => {
    const [thought, answer] = [turn.querySelector(".thought"), turn.querySelector(".ans")];
    return { thought: thought.hidden ? null : thought.querySelector("p").textContent, open: thought.open,
      summary: thought.querySelector("summary").textContent, answer: answer.hidden ? "" : answer.dataset.said,
      note: turn.querySelector(".note").textContent };
  }));

  await page.waitForFunction(() => document.querySelector("#why").textContent);
  step(await page.locator("#device").textContent());
  // The model that Auto takes does not think, and the choice is closed to it. The 2B is taken from
  // the menu, and its file opened from the disk rather than downloaded.
  assert.equal(await page.locator('#mode-list input[value="think"]').isDisabled(), true);
  await pick("#model", "#model-list", "Bonsai 2 2B");
  await page.setInputFiles("#file", file);
  await page.waitForFunction(() => document.querySelector("#console").dataset.state === "ready" ||
    document.querySelector("#trouble").textContent, null, { timeout: 60_000 })
    .catch(async () => assert.fail(`not open: ${await page.locator("#status").textContent()} ${problems.join(" | ")}`));
  assert.equal(await page.locator("#trouble").textContent(), "", problems.join(" | "));
  step("the 2B is open");

  await pick("#mode", "#mode-list", "Think first");
  await send("Write a short Python function that removes the <think>...</think> block from a model output.");
  await answered(1);
  await send("And how much is 17 times 3?");
  await answered(2);

  // A long thought on a small screen: its drawer is closed. Opened, it shows the last words above
  // the box, with its count and Stop in sight.
  await page.setViewportSize({ width: 390, height: 844 });
  await send("Sum up this talk in five words.");
  await page.waitForFunction(() => Number(/Thinking, (\d+) tokens/.exec(
    document.querySelector("#log .last .thought summary").textContent)?.[1]) > 250, null, { timeout: 60_000 });
  assert.equal(await page.evaluate(() => document.querySelector("#log .last .thought").open), false);
  await page.locator("#log .last .thought summary").click();
  await page.waitForFunction(() => document.querySelector("#log .last .thought p").scrollTop > 0);
  const seen = await page.evaluate(() => {
    // Whether the middle of an element is where the reader sees it, nothing over it.
    const clear = (node) => {
      const { left, top, width, height } = node.getBoundingClientRect();
      return node.contains(document.elementFromPoint(left + width / 2, top + height / 2));
    };
    const [summary, words] = document.querySelector("#log .last .thought").children;
    return [words.scrollHeight - words.scrollTop - words.clientHeight < words.clientHeight / 2,
      words.getBoundingClientRect().bottom <= document.querySelector("#dock").getBoundingClientRect().top + 1,
      clear(summary), clear(document.querySelector("#stop"))];
  });
  assert.deepEqual(seen, [true, true, true, true], "the last words, above the box, the count and Stop");
  await shot("thinking-long");
  await page.click("#stop");
  await answered(3);
  assert.equal((await turns())[2].note, "Stopped while it was thinking, left out of the context");

  await pick("#mode", "#mode-list", "Direct");
  await send("And how much is 6 times 7?");
  await answered(4);

  const [shown, asked] = [await turns(), await page.evaluate(() => globalThis.asked)];
  console.log(JSON.stringify(shown.map(({ thought, ...turn }) => ({ thought: thought && thought.slice(0, 80), ...turn })), null, 1));
  assert.deepEqual(asked.map(({ think }) => think), [true, true, true, false]);
  for (const [index, turn] of shown.slice(0, 3).entries()) assert.ok(turn.thought, `answer ${index + 1} has its thought`);
  assert.deepEqual([shown[3].thought, Boolean(shown[3].answer)], [null, true]);
  // The answers of before: their thought folded, unless nothing came after it.
  assert.equal(shown[2].open, false);
  for (const turn of shown.slice(0, 2))
    if (!turn.answer) assert.match(turn.note, /while it was still thinking/);
    else assert.deepEqual([turn.open, /^Thought for \d+\.\d s$/.test(turn.summary)], [false, true]);
  assert.ok(shown.slice(0, 2).some(({ answer }) => answer), "an answer after a thought");
  // The last question holds the past answers whole, as they came, without the one stopped.
  const past = asked[3].turns.filter(({ role }) => role === "assistant");
  assert.deepEqual(past.map(({ text, thinking }) => [text.trim(), thinking]),
    shown.slice(0, 2).map(({ answer, thought }) => [answer, thought]));

  // The first thought, opened again: the page has one theme, on a small and a large screen.
  await page.locator("#log .turn .thought summary").first().click();
  for (const [size, viewport] of [["small", { width: 390, height: 844 }], ["large", { width: 1440, height: 900 }]]) {
    await page.setViewportSize(viewport);
    await page.evaluate(() => (document.querySelector("#log").scrollTop = 0));
    await shot(`chat-${size}`);
  }
  assert.deepEqual(problems, []);
  step("every step passed");
  passed("bdd_w140_site_shows_thinking_apart");
} finally {
  clearTimeout(end);
  await browser.close();
  server.close();
}
