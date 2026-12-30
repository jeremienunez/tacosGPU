// The size of a figure says its value, under Node: the claims of the page, then
// the speed of an answer and the download. site-browser.mjs measures them in Chrome.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const site = resolve(process.env.TACOSGPU_SITE ?? new URL("../../artifacts/site", import.meta.url).pathname);
const load = (name) => import(pathToFileURL(`${site}/${name}`));
const read = (name) => readFile(`${site}/${name}`, "utf8");
const near = (a, b, by = 1e-9) => assert.ok(Math.abs(a - b) < by, `${a} for ${b}`);
const numbers = (markup) => [...markup.replace(/<[^>]*>/g, " ").matchAll(/\d+(?:\.\d+)?/g)].map(([hit]) => Number(hit));

test("W43 · each speed of the race ends at the size of its value", async () => {
  const { SESSION, landing, pictures, sizes } = await load("pictures/claims.mjs");
  const [[, ours], [, theirs]] = SESSION;
  const [first, second] = sizes.speed();
  near(first, 1);
  near(second, theirs / ours);
  // Growing from nothing in one second, a figure is as tall as the tokens that landed.
  const css = await read("pictures/claims.css");
  assert.match(css, /\.play \.lane b \{ animation: grow var\(--duration-4\) linear backwards; \}/);
  assert.match(await read("tokens/primitive.css"), /--duration-4: 1000ms/);
  for (const [i, [, rate]] of SESSION.entries())
    near(((rate * landing(50, rate)) / 1000) * (sizes.speed()[i] / rate), 50 / ours);
  assert.deepEqual(numbers(pictures.speed().replace(/<svg.*?<\/svg>/gs, "")), [ours, theirs]);
});

test("W43 · the plan shows its two real steps, and the block its two real weights", async () => {
  const { BLOCK, PLAN, pictures, sizes } = await load("pictures/claims.mjs");
  const words = (name) => pictures[name]().replace(/<svg.*?<\/svg>/gs, "");
  // No count between two values: every number that can be seen has a source.
  assert.deepEqual(numbers(words("plan")), [PLAN.fixed, PLAN.fixed + PLAN.cache, PLAN.budget]);
  near(sizes.plan()[0], PLAN.fixed / (PLAN.fixed + PLAN.cache));
  assert.deepEqual(numbers(words("pack")).filter((n) => n !== 32), [BLOCK.packed, BLOCK.plain]);
  // A reader hears the total once, and never the step on the way.
  assert.match(words("plan"), /<i class="part" aria-hidden="true">232<\/i><b>344<\/b>/);
});

test("W43 · a figure is laid out at its full size, and only scaled", async () => {
  const css = await read("pictures/claims.css");
  const moves = new Map([...css.matchAll(/@keyframes ([\w-]+) \{((?:[^{}]*\{[^}]*\})*)\s*\}/g)].map(([, name, body]) => [name, body]));
  for (const name of ["grow", "rise", "sink", "add"]) {
    const set = [...moves.get(name).matchAll(/([\w-]+):/g)].map(([, property]) => property);
    assert.ok(set.length && set.every((property) => ["transform", "opacity"].includes(property)), `${name}: ${set}`);
    // The end is not written: it is the rest of the page without motion.
    assert.doesNotMatch(moves.get(name), /\bto\b|100%/, name);
  }
  assert.match(css, /\.part \{[^}]*opacity: 0/);
  assert.doesNotMatch(css + (await read("chat/turn.css")) + (await read("chat/chat.css")), /transition:[^;]*font-size/);
});

// The nodes that the figures write to, and what they are given.
function desk() {
  const nodes = new Map();
  const node = (id) => {
    if (!nodes.has(id)) {
      const set = [];
      nodes.set(id, { set, append() {}, style: { setProperty: (name, value) => set.push([name, Number(value)]) } });
    }
    return nodes.get(id);
  };
  return { node, document: { getElementById: node } };
}

test("W44 · the speed and the download grow with their value, the rest keeps its size", async () => {
  const { node, document } = desk();
  const before = globalThis.document;
  globalThis.document = document;
  try {
    const { Figures, SCALE } = await load("chat/figures.mjs");
    const rings = { shares: [], set(shares) { this.shares = shares; } };
    const view = new Figures({ rings, loader: { set() {} }, wall: { light() {} } });
    const last = (id) => node(id).set.at(-1);
    // One token every 10 ms, then the same answer at its end.
    const run = { input: 20, read: 0, offsets: [] };
    node("speed").set.length = 0;
    for (let i = 1; i <= 60; i++) {
      run.offsets.push(i * 10 + (i > 30 ? (i - 30) * 5 : 0));
      view.show(run);
      near(last("speed")?.[1] ?? 0, rings.shares[0]);
    }
    assert.ok(node("speed").set.length <= 7, `${node("speed").set.length} sizes for 60 tokens`);
    view.show({ ...run, done: true });
    near(last("speed")[1], Math.min(1, Number(node("speed").textContent.replace(",", "")) / SCALE), 1e-3);
    // Faster than the ring can say, a speed stays in its place.
    view.show({ input: 1, read: 0, offsets: [1, 2, 3], done: true });
    assert.deepEqual(last("speed"), ["--share", 1]);
    for (const share of [0.1, 0.5, 1]) {
      view.progress(share, 237 * share, { bytes: 1 });
      assert.deepEqual(last("got"), ["--share", share]);
    }
    view.check({ size: 1 });
    assert.deepEqual(last("got"), ["--share", 1]);
    for (const id of ["first", "reading", "reserved", "used"]) assert.deepEqual(node(id).set, [], id);
  } finally {
    globalThis.document = before;
  }
});

test("W44 · a slow speed stays readable, and motion can be refused", async () => {
  const [layout, base, turn, chat] = await Promise.all(["tokens/layout.css", "styles/base.css", "chat/turn.css", "chat/chat.css"].map(read));
  const least = Number(layout.match(/--least: ([\d.]+);/)[1]);
  const step = Number((await read("tokens/primitive.css")).match(/--step-7: (\d+)px/)[1]);
  assert.match(layout, /--type-live: 700 var\(--step-7\)/);
  assert.ok(least * step >= 16, `${least * step} px at rest`);
  const size = /transform: scale\(calc\(var\(--least\) \+ \(1 - var\(--least\)\) \* var\(--share\)\)\)/;
  assert.match(turn, size);
  assert.match(chat, size);
  // The room of the widest speed is kept, so its neighbours stay where they are.
  assert.match(turn, /\.live b \{[^}]*min-width: 5ch/);
  assert.match(base, /prefers-reduced-motion: reduce\) \{\s*:root \{ --least: 1; \}/);
});
