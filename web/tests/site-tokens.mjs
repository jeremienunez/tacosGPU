// The design tokens of the home page. Tier 1 holds raw values, tier 2 gives them
// roles and a layout, tier 3 gives each component its own names. Everything else
// reads tokens. This test refuses a value written anywhere else.
import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const site = fileURLToPath(new URL("../site", import.meta.url));
const names = (await readdir(site, { recursive: true })).filter((name) => !name.startsWith("node_modules"));
const bare = (code) => code.replace(/\/\*[\s\S]*?\*\/|^\s*\/\/.*$/gm, "");
const files = new Map(await Promise.all(names.filter((name) => /\.(css|mjs|html)$/.test(name))
  .map(async (name) => [name, bare(await readFile(`${site}/${name}`, "utf8"))])));
const styles = [...files].filter(([name]) => name.endsWith(".css"));
const tokens = styles.filter(([name]) => name.startsWith("tokens/"));
const painted = styles.filter(([name]) => !name.startsWith("tokens/"));
const breakpoint = /@media \(max-width: (\d+)px\)/g;
const all = (code, pattern) => [...code.matchAll(pattern)].map(([hit]) => hit);

test("W18 · no colour, size, duration or typeface outside the tokens", () => {
  assert.ok(tokens.length === 4 && painted.length === 5);
  for (const [name, code] of painted) {
    const rules = code.replace(breakpoint, "");
    assert.deepEqual(all(rules, /#[0-9a-f]{3,8}\b|\b(?:rgb|hsl|oklch|color)a?\(/gi), [], `${name}: colour`);
    assert.deepEqual(all(rules, /(?<![\w-])\d*\.?\d+(?:px|rem|vw|vh|svh)\b/g), [], `${name}: size`);
    assert.deepEqual(all(rules, /(?<![\w-])\d*\.?\d+m?s\b/g), [], `${name}: duration`);
    assert.deepEqual(all(rules, /font-family:(?! inherit)[^;]+/g), [], `${name}: typeface`);
    assert.deepEqual(all(rules, /var\(--(?:ink|ivory|sapin|copper|ember)-\d+\)/g), [], `${name}: a primitive colour`);
  }
  for (const [name, code] of styles) assert.equal(all(code, /\{/g).length, all(code, /\}/g).length, `${name}: a brace alone`);
  for (const [name, code] of tokens.filter(([name]) => !name.endsWith("primitive.css")))
    assert.deepEqual(all(code, /#[0-9a-f]{3,8}\b/gi), [], `${name}: colour`);
  for (const [name, code] of files)
    if (!name.endsWith(".css")) assert.deepEqual(all(code, /(?<!&)#[0-9a-f]{6}\b/gi), [], `${name}: colour`);
});

test("W18 · every token that is read exists, and every token is read", () => {
  const whole = [...files.values()].join("\n");
  const defined = new Set(all(whole, /--[\w-]+(?=:)/g));
  // Set by a script on one element, for its place in a movement.
  for (const [, name] of whole.matchAll(/setProperty\("(--[\w-]+)"/g)) defined.add(name);
  const read = new Set([...whole.matchAll(/(?:var\(|getPropertyValue\(")(--[\w-]+)/g)].map(([, name]) => name));
  assert.deepEqual([...read].filter((name) => !defined.has(name)), []);
  const scale = /^--(?:space|step|stroke|leading|tracking|duration|ease|ink|ivory|sapin|copper|ember)-/;
  assert.deepEqual([...defined].filter((name) => !read.has(name) && !scale.test(name)), []);
});

test("W18 · one breakpoint, and no geometry copied into a script", () => {
  const widths = new Set(styles.flatMap(([, code]) => [...code.matchAll(breakpoint)].map(([, width]) => width)));
  assert.equal(widths.size, 1);
  for (const [name, code] of files) {
    if (!name.endsWith(".mjs") || name === "build.mjs") continue;
    assert.doesNotMatch(code, /innerWidth|innerHeight|max-width/, `${name}: the layout decides, not the script`);
  }
  // What draws the layout holds no unnamed number: a value above 9 has a name.
  for (const name of ["page.mjs", "chat/rings.mjs", "chat/figures.mjs", "chat/follow.mjs", "chat/loader.mjs", "chat/turn.mjs", "chat/weaves.mjs",
    "pictures/claims.mjs", "pictures/wall.mjs"]) {
    const lines = files.get(name).split("\n").filter((line) => !/^(?:export )?const [A-Z]/.test(line));
    const code = lines.join("\n").replace(/"[^"]*"/g, '""');
    assert.deepEqual(all(code, /(?<![\w.#-])\d{2,}(?:\.\d+)?\b/g), [], name);
  }
});
