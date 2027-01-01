// Put the home page together: the page, the engine built by build_web.sh, and
// the fonts. The output is a folder of static files that any server can host.
import assert from "node:assert/strict";
import { cp, mkdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { read } from "./records.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const source = resolve(process.argv[2] ?? join(root, "artifacts/web"));
const output = resolve(process.argv[3] ?? join(root, "artifacts/site"));

const pages = ["index.html", "icon.svg", "page.mjs", "nodes.mjs", "copy.mjs", "machine.mjs", "models.mjs", "tokens", "styles", "chat", "pictures"];
const engine = ["index.mjs", "worker.mjs", "scalar.wasm", "simd.wasm", "webgpu.wasm", "gpu"];
const fonts = [
  ["Gabarito", "gabarito", [700]],
  ["Figtree", "figtree", [400, 500, 700]],
  ["DM Mono", "dm-mono", [400, 500]],
];

await stat(join(source, "webgpu.wasm")).catch(() => assert.fail("run scripts/build_web.sh first"));
await rm(output, { recursive: true, force: true });
await mkdir(join(output, "fonts"), { recursive: true });
for (const name of pages) await cp(join(here, name), join(output, name), { recursive: true });
await cp(join(here, "../standalone/measurements.mjs"), join(output, "measurements.mjs"));
// What the files of the models say, from the records of the repository.
const figures = Object.entries(await read(root)).map(([name, value]) => `export const ${name} = ${JSON.stringify(value, null, 2)};\n`);
await writeFile(join(output, "files.mjs"), `// Written by web/site/build.mjs from the records of the files.\n${figures.join("")}`);
// The wall of the page spells the README, from its title on.
const readme = await readFile(join(root, "README.md"), "utf8");
await writeFile(join(output, "words.mjs"), `export const words = ${JSON.stringify(readme.slice(readme.indexOf("# TacosGPU")))};\n`);
for (const name of engine) await cp(join(source, name), join(output, "engine", name), { recursive: true });
// A static host reads the type of a file from its extension.
for (const name of ["LICENSE", "THIRD_PARTY_NOTICES"]) await cp(join(root, name), join(output, `${name}.txt`));

let css = "";
for (const [family, name, weights] of fonts) {
  const from = join(here, "node_modules/@fontsource", name);
  await cp(join(from, "LICENSE"), join(output, "fonts", `${name}-LICENSE`));
  for (const weight of weights) {
    const file = `${name}-latin-${weight}-normal.woff2`;
    await cp(join(from, "files", file), join(output, "fonts", file));
    css += `@font-face { font-family: "${family}"; font-weight: ${weight}; font-display: swap; ` +
      `src: url("fonts/${file}") format("woff2"); }\n`;
  }
}
await writeFile(join(output, "fonts.css"), css);
// The sentences of the page leave a place for each figure. Written here, they are whole before
// any script runs.
const { said } = await import(pathToFileURL(join(output, "pictures/claims.mjs")));
const html = (await readFile(join(output, "index.html"), "utf8")).replace(/(<span data-figure="(\w+)">)(?=<)/g, (place, _, name) => {
  assert.ok(said[name], `index.html: no figure "${name}"`);
  return place + said[name];
});
await writeFile(join(output, "index.html"), html);
console.log("Site", Buffer.byteLength(html), "bytes of HTML,", output);
