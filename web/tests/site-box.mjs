// The chat box under Node: what its signs spell and what its arches weigh.
// site-browser.mjs talks through it in Chrome.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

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

test("W25 · an answer is woven from its last bytes, and folds to one row", async () => {
  const { frieze, hem, reading } = await load("chat/weaves.mjs");
  assert.equal(read(frieze(HAIKU, 64), 64, 8), HAIKU.slice(-64));
  assert.equal(read(frieze(HAIKU, 40), 40, 8), HAIKU.slice(-40));
  // A short answer leaves the rest of the row idle.
  assert.equal(read(frieze("Blue", 64), 64, 8), "Blue");
  assert.equal(read(hem(HAIKU, 64), 64, 1, true), HAIKU.slice(0, 8));
  // While the engine reads, each letter of the question is a column of its own.
  const columns = [...reading("What is a GPU?", 64).matchAll(/<g transform="translate\((\d+) 0\)"><g class="read">(.*?)<\/g><\/g>/g)];
  assert.deepEqual(columns.map(([, x]) => x / CELL), Array.from("What is a GPU?", (_, i) => i));
  const spelled = columns.map(([, , body]) => read(`viewBox="0 0 ${CELL} ${8 * CELL}"${body}`, 1, 8)).join("");
  assert.equal(spelled, "What is a GPU?");
  assert.equal([...reading(HAIKU.repeat(4), 40).matchAll(/class="read"/g)].length, 40);
});

test("W26 · the row above the field spells what is typed", async () => {
  const { loom } = await load("chat/weaves.mjs");
  assert.equal(read(loom("Hi there", 80), 80, 2, true), "Hi there");
  assert.equal(read(loom(HAIKU, 80), 80, 2, true), HAIKU.slice(-20));
  assert.equal(read(loom(HAIKU, 48), 48, 2, true), HAIKU.slice(-12));
  assert.doesNotMatch(loom("", 80), /class="(one|zero)"/);
  // Words name the two sides of the button. The signs are never read aloud.
  const html = await readFile(`${site}/index.html`, "utf8");
  assert.match(html, /<button[^>]* id="send"[^>]*>Ask<\/button>/);
  assert.match(html, /<button[^>]* id="stop"[^>]*>Stop<\/button>/);
  for (const name of ["loom", "sizes"]) assert.match(html, new RegExp(`id="${name}"[^>]*aria-hidden="true"`));
  assert.match(html, /<label[^>]* for="message">Your message<\/label>/);
});

test("W27 · the area of an arch is the weight of its model", async () => {
  const { weights } = await load("chat/weaves.mjs");
  const { models } = await load("models.mjs");
  for (const own of models) {
    const arches = [...weights(models, own).matchAll(/<path class="(\w+)" d="M[\d.]+ [\d.]+a([\d.]+) /g)]
      .map(([, name, r]) => ({ name, area: Number(r) ** 2 }));
    assert.equal(arches.length, models.length);
    // The largest first, so that no arch hides another.
    const sorted = models.toSorted((a, b) => b.bytes - a.bytes);
    arches.forEach(({ name, area }, i) => {
      const share = sorted[i].bytes / sorted[0].bytes;
      assert.ok(Math.abs(area / arches[0].area - share) < 0.005, `${sorted[i].name} ${area}`);
      assert.equal(name, sorted[i] === own ? "own" : "far");
    });
  }
  const html = await readFile(`${site}/index.html`, "utf8");
  assert.match(html, /<label[^>]* for="model">Model<\/label>[^]*<select[^>]* id="model"[^>]*aria-describedby="model-why"/);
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

// The least of a page that an exchange needs to be built.
function paper(t) {
  const node = () => ({
    dataset: {}, children: [], hidden: false,
    append(...items) { this.children.push(...items); },
    setAttribute() {},
    get firstChild() { return this.children[0]; },
  });
  const log = node();
  Object.assign(globalThis, {
    document: { createElement: node, getElementById: () => log },
    getComputedStyle: () => ({ getPropertyValue: () => "64" }),
  });
  t.after(() => ["document", "getComputedStyle"].forEach((name) => delete globalThis[name]));
}

test("W29 · Try again is offered after a stop alone", async (t) => {
  paper(t);
  const { Turn } = await load("chat/turn.mjs");
  const offered = (turn) => {
    const acts = turn.item.children.find(({ className }) => className === "acts");
    return acts.hidden ? [] : acts.children.filter(({ hidden }) => !hidden).map(({ textContent }) => textContent);
  };
  const turn = new Turn("Count to ten.");
  assert.deepEqual(offered(turn), [], "nothing while the answer is on its way");
  turn.end("1, 2, 3");
  assert.deepEqual(offered(turn), ["Copy"]);
  turn.end("1, 2, 3", ["cut at 128 tokens"]);
  assert.deepEqual(offered(turn), ["Copy"], "a greedy sampler would repeat it");
  turn.stop("1, 2");
  assert.deepEqual(offered(turn), ["Copy", "Try again"]);
  assert.match(turn.note.textContent, /Stopped, left out of the context/);
  // Stopped before its first word: nothing to copy.
  turn.stop("");
  assert.deepEqual(offered(turn), ["Try again"]);
});
