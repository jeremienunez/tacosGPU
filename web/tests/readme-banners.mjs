// The banners of the README, under Node: their files, what they spell, the
// instants they play and where they lead. No browser looks at them here.
import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../..", import.meta.url).pathname;
const folder = "docs/assets/readme/banners";
const TONES = ["light", "dark", "light-mobile", "dark-mobile"];
const NAMES = ["answer", "bounce", "bow", "copy", "dance", "door-rust", "door-speed", "door-start", "door-try", "engine", "family", "fight", "fold", "hero", "hide", "knock", "leapfrog", "measurements", "memory", "path", "proof", "pull-request", "race", "rust", "squeeze", "start", "steps", "tower", "unfolded", "wall"];
const SCENES = ["bounce", "bow", "copy", "dance", "fight", "hide", "knock", "leapfrog", "squeeze", "tower"];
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
    if (name === "steps" || SCENES.includes(name)) return; // RD11 and RD13 read their moves.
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
  assert.deepEqual(Object.keys(led).sort(), NAMES.filter((n) => n === "answer" || n === "wall" || n.startsWith("door-")));
  assert.equal(led.answer, live);
  assert.equal(led["door-try"], live);
  assert.equal(led.wall, live);
  for (const door of ["door-start", "door-rust", "door-speed"]) assert.ok(anchors.includes(led[door]), `${door}: ${led[door]}`);
  assert.match(readme, /<details>\s*<summary><picture>[\s\S]*?banners\/fold\/light\.svg[\s\S]*?<\/picture><\/summary>[\s\S]*?banners\/unfolded\/light\.svg[\s\S]*?<\/details>/);
});

test("RD09 · the arches of the family have the areas of their files", async () => {
  const text = await readFile(join(root, "crates/tacosgpu-cli/src/admitted.rs"), "utf8");
  const model = await readFile(join(root, "crates/tacosgpu-cli/src/model.rs"), "utf8");
  const sizes = [model.match(/const SIZE: usize = ([\d_]+)/)[1], ...[...text.matchAll(/^\s+size: ([\d_]+),/gm)].map(([, n]) => n)].map((n) => Number(n.replaceAll("_", "")));
  for (const tone of TONES) {
    const svg = await draw("family", tone);
    const widths = [...svg.matchAll(/<path class="arch" data-r="([\d.]+)"/g)].map(([, r]) => Number(r));
    assert.equal(widths.length, sizes.length);
    // Every arch has the same shape, so its area goes with the square of its radius.
    widths.forEach((r, n) => assert.ok(Math.abs((r / widths[0]) ** 2 / (sizes[n] / sizes[0]) - 1) < .01, `${tone}, arch ${n}`));
    for (const size of sizes) assert.ok(words(svg).includes(`${Number((size / 1048576).toFixed(1)).toLocaleString("en-US")} MiB`), `${tone}: ${size}`);
  }
});

test("RD10 · the wall spells the sentence of the project", async () => {
  const sentence = Buffer.from("Local inference. Within your means. ");
  for (const tone of TONES) {
    const svg = await draw("wall", tone);
    const [, w, h] = svg.match(/viewBox="0 0 (\d+) (\d+)"/).map(Number);
    const [side, across] = [20, Math.floor(w / 20) + 1];
    const signs = [...svg.matchAll(/M([\d.]+) ([\d.]+)a7\.4 7\.4 0 0 ([01]) 14\.8 0/g)];
    assert.ok(signs.length >= across * Math.floor(h / side));
    for (const [, x, y, up] of signs) {
      const [column, row] = [Math.floor(x / side), Math.floor(y / side)];
      assert.equal(Number(up), sentence[(Math.floor(row / 8) * across + column) % sentence.length] >> row % 8 & 1, `${tone} ${column},${row}`);
    }
  }
});

// Each sign of a scene: its letter, its pose at rest, and its frames.
function actors(svg) {
  return [...svg.matchAll(/<g class="(a\d)" data-sign="(n|u)" transform="([^"]+)">/g)].map(([, id, sign, pose]) => {
    const [, seconds] = svg.match(new RegExp(`\\.${id}\\{animation:${id} (\\d+)s linear infinite\\}`));
    const [, body] = svg.match(new RegExp(`@keyframes ${id}\\{(.*?\\})\\}`));
    const frames = [...body.matchAll(/([\d.]+)%\{transform:([^}]+)\}/g)].map(([, at, to]) => [Number(at), to]);
    return { sign, pose, frames, seconds: Number(seconds) };
  });
}

function rests(svg, file) {
  const cast = actors(svg);
  const busy = new Set();
  for (const { pose, frames, seconds } of cast) {
    const bare = (to) => to.replace(/px|deg/g, "").replace(/rotate\((-?\d+)\)/, (_, r) => `rotate(${r % 360 + 0})`);
    assert.equal(seconds, 9, file);
    assert.equal(bare(frames[0][1]), bare(pose), `${file}: still pose`);
    assert.equal(bare(frames.at(-1)[1]), bare(pose), `${file}: ends as it starts`);
    frames.slice(1).forEach(([at, to], n) => {
      if (to !== frames[n][1]) for (let t = Math.floor(frames[n][0] * 10); t < at * 10; t++) busy.add(t);
    });
  }
  assert.ok(busy.size > 200 && busy.size <= 600, `${file}: moves ${busy.size / 10}% of the time`);
  assert.match(svg, /@media\(prefers-reduced-motion:reduce\)\{\*\{animation:none/);
  return cast;
}

test("RD11 · the signs n u n u hop on the steps of the quick start, then rest", async () => {
  const part = readme.slice(readme.indexOf("## Quick start"), readme.indexOf("## Generate from Rust"));
  const steps = [...part.matchAll(/^\d\. \*\*(\w+)/gm)].map(([, name]) => name);
  assert.equal(steps.length, 4);
  for (const tone of TONES) {
    const svg = await draw("steps", tone);
    assert.match(words(svg), new RegExp(steps.join(", ")), tone);
    const cast = rests(svg, `steps ${tone}`);
    assert.equal(cast.map(({ sign }) => sign).join(""), "nunu");
    for (const { frames } of cast) assert.ok(frames.some(([, to]) => to.includes("rotate(180deg)")), "a sign turns over");
  }
});

test("RD13 · n and u act between the sections, then rest", async () => {
  const opened = [...readme.matchAll(/([\w-]+)\/light\.svg"[^>]*><\/picture>\n<\/p>\n\n## (.+)/g)].map(([, name, title]) => [title, name]);
  const titles = [...readme.replace(/```[\s\S]*?```/g, "").matchAll(/^## (.+)/gm)].map(([, title]) => title);
  assert.deepEqual(opened.map(([title]) => title), titles.filter((title) => !title.startsWith("Quick start")));
  assert.deepEqual(opened.map(([, name]) => name).sort(), SCENES);
  for (const name of SCENES) {
    for (const tone of TONES) {
      const svg = await draw(name, tone);
      const cast = rests(svg, `${name} ${tone}`);
      assert.deepEqual([...new Set(cast.map(({ sign }) => sign))].sort(), ["n", "u"]);
      assert.doesNotMatch(words(svg), /\d/);
    }
  }
});

test("RD14 · a section is a drawing, a line of links, and its detail is in the documentation", async () => {
  const parts = { "Generate from Rust": "rust", FAQ: "start", Architecture: "path", Memory: "memory", Validation: "proof", Contributing: "pull-request" };
  for (const [title, name] of Object.entries(parts)) {
    const [, part] = readme.match(new RegExp(`\\n## ${title}\\n([\\s\\S]*?)<p align="center">\\n  <picture>(?:(?!</p>)[\\s\\S])*</picture>\\n</p>([\\s\\S]*?)(?=\\n<p align|\\n## )`)).slice(1).join("").match(/([\s\S]*)/);
    const said = part.replace(/<!--[^>]*-->/g, "").trim();
    assert.match(said, /\]\(docs\//, `${title} leads to the documentation`);
    assert.doesNotMatch(said, /\n/, `${title} says the rest in docs/`);
  }
  assert.match(readme, /\n# TacosGPU\n\n<p align="center">\n  <picture>(?:(?!<\/p>)[\s\S])*banners\/engine\/light\.svg/);
  for (const name of ["engine", ...Object.values(parts)]) {
    const alt = readme.match(new RegExp(`banners/${name}/light\\.svg" alt="([^"]+)"`))[1];
    for (const tone of TONES) assert.equal((await draw(name, tone)).match(/<desc id="d">([^<]+)/)[1], alt, name);
  }
  const text = readme.replace(/<[^>]*>|\]\([^)]*\)|```[\s\S]*?```/g, " ");
  assert.ok(text.split(/\s+/).length < 900, "the front page stays short");
});
