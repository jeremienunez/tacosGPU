// The banners of the README, under Node: their files, what they spell, the
// instants they play and where they lead. No browser looks at them here.
import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../..", import.meta.url).pathname;
const folder = "docs/assets/readme/banners";
const TONES = ["light", "dark", "light-mobile", "dark-mobile"];
const NAMES = ["answer", "door-rust", "door-speed", "door-start", "door-try", "fold", "hero", "measurements", "race", "unfolded"];
const readme = await readFile(join(root, "README.md"), "utf8");
const draw = (name, tone) => readFile(join(root, folder, name, `${tone}.svg`), "utf8");
const every = async (look) => { for (const name of NAMES) for (const tone of TONES) look(await draw(name, tone), `${name}/${tone}`, name); };
const words = (svg) => svg.match(/<desc id="d">([^<]+)</)[1];

// | Campaign | Path | Activations | First token, ms | Decode, tok/s | Request, ms |
const baseline = (await readFile(join(root, "research/baseline/README.md"), "utf8"))
  .split("\n").filter((line) => /^\| 2[78] Dec/.test(line)).map((line) => {
    const cells = line.split("|").slice(1, -1).map((cell) => cell.trim());
    const [first, rate, whole] = cells.slice(3).map((cell) => Number(cell.replaceAll(",", "")));
    return { campaign: cells[0], path: cells[1], first, rate, whole };
  });
const time = (ms) => ms < 1000 ? `${Number(ms.toFixed(1))} ms` : `${(ms / 1000).toFixed(2)} s`;

test("W39 · four drawings for each banner, and words for each image", async () => {
  assert.deepEqual((await readdir(join(root, folder))).sort(), NAMES);
  const pictures = [...readme.matchAll(/<picture>([\s\S]*?)<\/picture>/g)].map(([, inside]) => inside).filter((inside) => inside.includes(folder));
  assert.equal(pictures.length, NAMES.length);
  for (const name of NAMES) {
    assert.deepEqual((await readdir(join(root, folder, name))).sort(), TONES.map((tone) => `${tone}.svg`).sort());
    const inside = pictures.find((text) => text.includes(`${folder}/${name}/light.svg`));
    // The first source that fits wins, so the narrowest condition comes first.
    const sources = [...inside.matchAll(/<source media="([^"]+)" srcset="([^"]+)">/g)].map(([, media, file]) => [media, file]);
    assert.deepEqual(sources, [
      ["(prefers-color-scheme: dark) and (max-width: 600px)", `${folder}/${name}/dark-mobile.svg`],
      ["(max-width: 600px)", `${folder}/${name}/light-mobile.svg`],
      ["(prefers-color-scheme: dark)", `${folder}/${name}/dark.svg`],
    ], name);
    const [, file, alt] = inside.match(/<img src="([^"]+)" alt="([^"]+)" width="\d+%">/);
    assert.equal(file, `${folder}/${name}/light.svg`);
    assert.ok(alt.length > 5, name);
  }
});

test("W40 · the signs of the first banner spell its first line", async () => {
  const q1 = await readFile(join(root, "crates/tacosgpu-core/src/q1.rs"), "utf8");
  const [weights, bytes] = ["Q1_WEIGHTS", "Q1_BYTES"].map((name) => Number(q1.match(new RegExp(`${name}: usize = (\\d+)`))[1]));
  assert.deepEqual([Buffer.byteLength("Local inference."), Buffer.byteLength("Within your means.")], [weights / 8, bytes]);
  for (const name of ["hero", "unfolded"]) for (const tone of TONES) {
    const signs = [...(await draw(name, tone)).matchAll(/class="flip"[^>]*><path fill="none" stroke="var\(--(one|zero)\)"/g)].map(([, bit]) => bit === "one");
    assert.equal(signs.length, weights);
    const spelled = Buffer.from(Array.from({ length: weights / 8 }, (_, n) => signs.slice(n * 8, n * 8 + 8).reduce((byte, bit, place) => byte | bit << place, 0)));
    assert.equal(spelled.toString(), "Local inference.", `${name}/${tone}`);
  }
});

test("W40 · the race plays each token at its measured instant", async () => {
  assert.equal(baseline.length, 6);
  const lanes = [baseline[4], baseline[5], baseline[2], baseline[3]];
  assert.deepEqual(lanes.map((lane) => lane.path.split(" ")[0]), ["TacosGPU", "BitGPU", "TacosGPU", "BitGPU"]);
  for (const tone of TONES) {
    const said = [...words(await draw("race", tone)).matchAll(/\d+\.\d+/g)].map(([rate]) => rate);
    assert.deepEqual(said, lanes.map(({ rate }) => rate.toFixed(2)), tone);
    const at = [...(await draw("race", tone)).matchAll(/class="k" style="--d:([\d.]+)s"/g)].map(([, d]) => Number(d));
    assert.equal(at.length, 4 * 128);
    lanes.forEach(({ first, rate }, n) => {
      const lane = at.slice(n * 128, n * 128 + 128);
      // The flag drops half a second after the image appears.
      lane.forEach((d, i) => assert.ok(Math.abs(d - .5 - first / 1000 - i / rate) < .001, `${tone}, lane ${n}, token ${i}`));
    });
  }
});

test("W40 · the drawn table and its text carry the figures of the source", async () => {
  const table = readme.slice(readme.indexOf("## Measured on hardware"), readme.indexOf("## Quick start"));
  for (const { path, first, rate, whole } of baseline) {
    const row = `| ${rate.toFixed(2)} | ${time(first)} | ${time(whole)} |`;
    assert.ok(table.includes(row), `${path}: ${row}`);
    for (const tone of TONES) assert.ok(words(await draw("measurements", tone)).replaceAll(" tokens per second", "").includes(`${rate.toFixed(2)}, ${time(first)}, ${time(whole)}`), path);
  }
});

test("W41 · a banner loads nothing, runs nothing and comes to rest", async () => {
  await every((svg, file, name) => {
    assert.doesNotMatch(svg, /<script|<foreignObject|<image|\son\w+=|@import|url\(|(?:src|href)="(?!#)/, file);
    assert.match(svg, /^<svg [^>]*role="img" aria-labelledby="t d"><title id="t">[^<]+<\/title><desc id="d">[^<]+<\/desc>/, file);
    if (!svg.includes("animation:")) return;
    assert.match(svg, /@media\(prefers-reduced-motion:reduce\)\{(\*|\.k)\{animation:none/, file);
    const last = Math.max(...[...svg.matchAll(/--d:([\d.]+)s/g)].map(([, d]) => Number(d)));
    const [, period] = svg.match(/animation:k ([\d.]+)s linear var\(--d\) infinite/) ?? [];
    assert.equal(Boolean(period), name === "race", file);
    // The longest step of the motion scale is 0.4 s. The race moves a fifth of the time.
    assert.ok(period ? last < period / 5 : last + .4 < 5, `${file} ends at ${last}`);
  });
});

test("W42 · each door and the answer lead somewhere", async () => {
  const [, owner, name] = readme.match(/git clone https:\/\/github\.com\/([\w-]+)\/([\w-]+)\.git/);
  const live = `https://${owner}.github.io/${name}/`;
  const anchors = readme.split("\n").filter((line) => /^#+ /.test(line)).map((line) => "#" + line.replace(/^#+ /, "").toLowerCase().replace(/[^\w\- ]/g, "").replaceAll(" ", "-"));
  const links = [...readme.matchAll(/<a href="([^"]+)">\s*<picture>(?:(?!<\/a>)[\s\S])*?banners\/([\w-]+)\/light\.svg/g)].map(([, href, banner]) => [banner, href]);
  const led = Object.fromEntries(links);
  assert.deepEqual(Object.keys(led).sort(), NAMES.filter((n) => n === "answer" || n.startsWith("door-")));
  assert.equal(led.answer, live);
  assert.equal(led["door-try"], live);
  for (const door of ["door-start", "door-rust", "door-speed"]) assert.ok(anchors.includes(led[door]), `${door}: ${led[door]}`);
  assert.match(readme, /<details>\s*<summary><picture>[\s\S]*?banners\/fold\/light\.svg[\s\S]*?<\/picture><\/summary>[\s\S]*?banners\/unfolded\/light\.svg[\s\S]*?<\/details>/);
});
