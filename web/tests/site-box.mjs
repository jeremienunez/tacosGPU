// The chat box under Node: what its signs spell and what its arches weigh.
// site-browser.mjs talks through it in Chrome.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { paper } from "./site-paper.mjs";

const site = resolve(process.env.TACOSGPU_SITE ?? new URL("../../artifacts/site", import.meta.url).pathname);
const load = (name) => import(pathToFileURL(`${site}/${name}`));
const encode = (text) => new TextEncoder().encode(text);
const { CELL, bow } = await load("pictures/signs.mjs");
const HAIKU = "Small roots in cold earth, a green thumb of light waits. Then the wind says its name.";

// Read a drawing back. A byte stands in a column, or lies in a row with `down`.
function read(art, columns, rows, down = false) {
  const [, width, height] = art.match(/viewBox="0 0 (\d+) (\d+)"/).map(Number);
  assert.deepEqual([width / CELL, height / CELL], [columns, rows]);
  const drawn = (name) => art.match(new RegExp(`class="${name}" d="([^"]*)"`))?.[1] ?? "";
  const [one, zero] = [drawn("one"), drawn("zero")];
  const found = [];
  for (let n = 0; n < (columns * rows) / 8; n++) {
    let [byte, seen] = [0, 0];
    for (let bit = 0; bit < 8; bit++) {
      const [x, y] = down ? [((n * 8) % columns) + bit, Math.floor((n * 8) / columns)] : [n, bit];
      if (one.includes(bow(x * CELL, y * CELL, true))) [byte, seen] = [byte | (1 << bit), seen + 1];
      else if (zero.includes(bow(x * CELL, y * CELL, false))) seen++;
    }
    if (seen === 8) found.push(byte);
  }
  return new TextDecoder().decode(Uint8Array.from(found));
}

test("W25 · an answer has its last bytes woven under it, on one row", async () => {
  const { hem } = await load("chat/weaves.mjs");
  assert.equal(read(hem(HAIKU, 64), 64, 1, true), HAIKU.slice(-8));
  assert.equal(read(hem(HAIKU, 40), 40, 1, true), HAIKU.slice(-5));
  // A short answer leaves the rest of the row idle.
  assert.equal(read(hem("Blue", 64), 64, 1, true), "Blue");
  assert.doesNotMatch(hem("", 64), /class="(one|zero)"/);
});

test("W35 · one box holds the message, the model, the reasoning and Ask, each with its name", async () => {
  const html = await readFile(`${site}/index.html`, "utf8");
  const box = html.match(/<form[^>]* id="composer"[^]*?<\/form>/)[0];
  assert.match(box, /<label[^>]* for="message">Your message<\/label>/);
  assert.match(box, /<button[^>]* id="send"[^>]*>Ask<\/button>/);
  assert.match(box, /<button[^>]* id="stop"[^>]*>Stop<\/button>/);
  for (const [id, name] of [["model", "Model"], ["mode", "Reasoning"]]) {
    const [, open, inside] = box.match(new RegExp(`<button([^>]* id="${id}"[^>]*)>([^]*?)</button>`));
    assert.ok(inside.startsWith(`<small>${name}</small>`), id);
    assert.match(open, /aria-expanded="false"/);
    assert.match(html, new RegExp(`id="${open.match(/aria-controls="([^"]+)"/)[1]}"[^>]* hidden`));
  }
  // Return in a radio button would send the form: the menus are outside it.
  assert.doesNotMatch(box, /<fieldset|type="radio"/);
  assert.equal(html.match(/<textarea/g).length, 1);
});

test("W21 · the paths of the menu follow what the browser can open", async () => {
  const { ways } = await load("machine.mjs");
  const gpu = { name: "acme one", software: false, binding: 2 ** 30 };
  const list = (found) => ways({ gpu, suspends: true, simd: true, ...found }).map(({ id, path, closed }) => [id, path, Boolean(closed)]);
  assert.deepEqual(list({}), [["auto", "webgpu", false], ["webgpu", "webgpu", false], ["cpu", "simd", false]]);
  assert.deepEqual(list({ gpu: null }), [["auto", "simd", false], ["webgpu", "webgpu", true], ["cpu", "simd", false]]);
  assert.deepEqual(list({ suspends: false, simd: false }), [["auto", "scalar", false], ["webgpu", "webgpu", true], ["cpu", "scalar", false]]);
  // An emulated card is a poor pick, not an impossible one.
  assert.deepEqual(list({ gpu: { ...gpu, software: true } })[1], ["webgpu", "webgpu", false]);
  for (const way of ways({ gpu: null, suspends: false, simd: true })) assert.ok(way.why.length > 8, way.id);
});

test("W29 · the button says what happened to the text", async (t) => {
  const { copy } = await load("copy.mjs");
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const [button, node, taken, selected] = [{ textContent: "Copy" }, { textContent: "Blue" }, [], []];
  const clipboard = { writeText: async (text) => taken.push(text) };
  const selection = { selectAllChildren: (item) => selected.push(item) };
  assert.equal(await copy(button, node, { clipboard, selection }), "Copied");
  assert.deepEqual([button.textContent, taken, selected], ["Copied", ["Blue"], []]);
  // A second press while the word is still there keeps the name of the button.
  await copy(button, node, { clipboard, selection });
  t.mock.timers.tick(5000);
  assert.equal(button.textContent, "Copy");
  // Without a clipboard, or when the browser refuses it, the text is selected.
  const refused = { writeText: async () => { throw new Error("NotAllowedError"); } };
  for (const closed of [undefined, refused]) {
    assert.equal(await copy(button, node, { clipboard: closed, selection }), "Selected");
    assert.equal(button.textContent, "Selected");
    t.mock.timers.tick(5000);
  }
  assert.deepEqual(selected, [node, node]);
});

test("W38 · Copy takes the text as the model wrote it", async () => {
  const { copy } = await load("copy.mjs");
  const taken = [];
  const node = { textContent: "Pens12 euros", dataset: { said: "1. **Pens:** 12 euros" } };
  await copy({ textContent: "Copy" }, node, { clipboard: { writeText: async (text) => taken.push(text) } });
  assert.deepEqual(taken, ["1. **Pens:** 12 euros"]);
});

test("W29 · Try again is offered after a stop alone", async (t) => {
  paper(t);
  const { Turn } = await load("chat/turn.mjs");
  const offered = ({ copy, again, acts }) => (acts.hidden ? [] : [copy, again].filter(({ hidden }) => !hidden).map(({ textContent }) => textContent));
  const turn = new Turn("Count to ten.");
  assert.deepEqual(offered(turn), [], "nothing while the answer is on its way");
  turn.end("1, 2, 3");
  assert.deepEqual(offered(turn), ["Copy"]);
  turn.end("1, 2, 3", ["cut at 480 tokens, at the end of the context"]);
  assert.deepEqual(offered(turn), ["Copy"], "a greedy sampler would repeat it");
  turn.stop("1, 2");
  assert.deepEqual(offered(turn), ["Copy", "Try again"]);
  assert.match(turn.note.textContent, /Stopped, left out of the context/);
  // Stopped before its first word: nothing to copy.
  turn.stop("");
  assert.deepEqual(offered(turn), ["Try again"]);
});

test("W36 · a thought is written in a closed drawer, which closes again when the answer begins", async (t) => {
  paper(t);
  const { Turn } = await load("chat/turn.mjs");
  const turn = new Turn("What do I pay?");
  assert.equal(turn.thought.hidden, true, "no thought, no place for one");
  turn.think("Four pens, so 12.", 5);
  assert.deepEqual([turn.thought.hidden, turn.thought.open, turn.thinking.textContent], [false, false, "Four pens, so 12."]);
  // The reader opens it: it stays open, on its last words, until the reader goes up in it.
  Object.assign(turn.thinking, { scrollHeight: 900, clientHeight: 300 });
  turn.thought.open = true;
  turn.think("Four pens, so 12. Two notebooks.", 9);
  assert.deepEqual([turn.thought.open, turn.thinking.scrollTop], [true, 900]);
  turn.thinking.scrollTop = 100;
  turn.thinking.onscroll();
  turn.think("Four pens, so 12. Two notebooks, so 10.", 5);
  assert.equal(turn.thinking.scrollTop, 100);
  assert.equal(turn.summary.textContent, "Thinking, 5 tokens");
  assert.equal(turn.wait.hidden, true);
  turn.fold(840);
  assert.deepEqual([turn.thought.open, turn.summary.textContent], [false, "Thought for 0.8 s"]);
  turn.write("You pay 22 euros.");
  assert.equal(turn.words.dataset.said, "You pay 22 euros.");
});
