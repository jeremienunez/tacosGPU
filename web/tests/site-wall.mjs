// What stands behind the console and in its dome, under Node: the wall of signs
// with the mark, the loader and the typefaces. site-browser.mjs runs them in Chrome.
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

const site = resolve(process.env.TACOSGPU_SITE ?? new URL("../../artifacts/site", import.meta.url).pathname);
const load = (name) => import(pathToFileURL(`${site}/${name}`));
const encode = (text) => new TextEncoder().encode(text);

// Every sign of a drawing: its centre, its size, its bit and its class.
function signs(art) {
  return [...art.matchAll(/<g class="block" transform="translate\(([\d.]+) ([\d.]+)\) scale\(([\d.]+)\)">(.*?)<\/g>/g)]
    .map(([, x, y, scale, body]) => [...body.matchAll(/<path class="([^"]+)"(?: data-turn="(-?[\d.]+)")? d="([^"]+)"/g)]
      .flatMap(([, name, turn, d]) => [...d.matchAll(/M(\d+) (\d+)a6 6 0 0 ([01])/g)].map(([, a, b, up]) => {
        const [column, row] = [(a - 2) / 16, (b - (up === "1" ? 12 : 4)) / 16];
        return { name, turn: Number(turn), up: up === "1", column, row, scale: Number(scale),
          x: Number(x) + (column + 0.5) * 16 * scale, y: Number(y) + (row + 0.5) * 16 * scale };
      })));
}

test("W22 · the wall spells the README, and its mark follows the shape it is given", async () => {
  const { draw } = await load("pictures/wall.mjs");
  const { words } = await load("words.mjs");
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.ok(readme.includes(words) && words.startsWith("# TacosGPU") && words.length > 4000);
  const data = encode(words);
  // An arch: a half ring around the middle of the ground.
  const [width, height, centre] = [1280, 768, [700, 700]];
  const inside = (x, y) => y < centre[1] && Math.abs(Math.hypot(x - centre[0], y - centre[1]) - 400) < 80;
  const art = draw(data, { width, height, centre, inside });
  assert.equal(art, draw(data, { width, height, centre, inside }), "the same wall at each visit");
  const blocks = signs(art);
  assert.ok(new Set(blocks.map(([{ scale }]) => scale)).size === 2, "two sizes of blocks");
  blocks.forEach((block, n) => {
    assert.equal(block.length, 128);
    for (const { column, row, up } of block)
      assert.equal(up, Boolean((data[(n * 16 + column) % data.length] >> row) & 1), `block ${n}`);
    for (const { x, y, name } of block) assert.equal(name.startsWith("trace"), inside(x, y), `${x} ${y}`);
  });
  // The blocks cover the whole ground, once.
  const area = blocks.reduce((sum, [{ scale }]) => sum + 16 * 16 * 8 * 16 * scale * scale, 0);
  assert.equal(area, Math.ceil(width / 256) * 256 * Math.ceil(height / 128) * 128);
  // The mark lights from its left foot to its right one.
  const mark = blocks.flat().filter(({ name }) => name.startsWith("trace"));
  assert.ok(mark.length > 500);
  for (const { turn } of mark) assert.ok(turn >= 0 && turn <= 1, String(turn));
  const mean = (list) => list.reduce((sum, { x }) => sum + x, 0) / list.length;
  assert.ok(mean(mark.filter(({ turn }) => turn < 0.4)) < centre[0]);
  assert.ok(mean(mark.filter(({ turn }) => turn > 0.6)) > centre[0]);
});

test("W23 · 128 signs share the file, and take bits that have just arrived", async (t) => {
  const { SIGNS, lit, places, up } = await load("chat/loader.mjs");
  const { download } = await load("chat/model.mjs");
  const { files } = await load("files.mjs");
  const { MIB } = await load("machine.mjs");
  const all = places();
  assert.equal(SIGNS, 128);
  assert.equal(all.length, SIGNS);
  assert.deepEqual(Array.from({ length: 8 }, (_, ring) => all.filter((sign) => sign.ring === ring).length), [2, 6, 10, 14, 18, 22, 26, 30]);
  assert.equal((files["1.7b"].bytes / SIGNS / MIB).toFixed(2), "1.85");
  // The same room for each sign, from the middle outwards.
  const reach = all.map(({ x, y }) => Math.hypot(x, y));
  for (let n = 1; n < SIGNS; n++) assert.ok(reach[n] >= reach[n - 1] - 1e-6);
  for (const { y } of all) assert.ok(y > 0, "above the floor");
  // A sign lights only when its share of the file is there.
  assert.deepEqual([0, 0.0077, 0.5, 0.9999, 1].map(lit), [0, 0, 64, 127, 128]);
  // Its direction is a bit of the piece that brought it.
  const piece = Uint8Array.from([0b10110010, 0b00000001]);
  assert.deepEqual(Array.from({ length: 16 }, (_, n) => Number(up(piece, n))), [0, 1, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
  t.mock.method(globalThis, "fetch", async () => new Response(piece));
  const seen = [];
  await assert.rejects(download(files["1.7b"], (size, bytes) => seen.push([size, ...bytes])));
  assert.deepEqual(seen, [[2, ...piece]]);
});

test("W24 · the page brings its typefaces and their licences", async () => {
  const css = await readFile(`${site}/fonts.css`, "utf8");
  const families = new Set([...css.matchAll(/font-family: "([^"]+)"/g)].map(([, name]) => name));
  assert.deepEqual([...families], ["Gabarito", "Figtree", "DM Mono"]);
  for (const name of ["gabarito", "figtree", "dm-mono"])
    assert.match(await readFile(`${site}/fonts/${name}-LICENSE`, "utf8"), /SIL OPEN FONT LICENSE/i);
  for (const [, url] of css.matchAll(/url\("([^"]+)"\)/g)) assert.ok(existsSync(`${site}/${url}`), url);
  const values = await readFile(`${site}/tokens/primitive.css`, "utf8");
  assert.match(values, /--geometric: Gabarito,/);
  assert.match(values, /--sans: Figtree,/);
  // Every figure that moves asks for digits of one width.
  for (const [name, rule] of [["chat", ".got b"], ["turn", ".after"], ["box", ".facts"]]) {
    const painted = await readFile(`${site}/chat/${name}.css`, "utf8");
    assert.match(painted.split(`\n${rule} {`)[1].split("}")[0], /tabular-nums/, rule);
  }
});
