// Put the home page together: the page, the engine built by build_web.sh, and
// the fonts. The output is a folder of static files that any server can host.
import assert from "node:assert/strict";
import { cp, mkdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const source = resolve(process.argv[2] ?? join(root, "artifacts/web"));
const output = resolve(process.argv[3] ?? join(root, "artifacts/site"));

const pages = ["index.html", "icon.svg", "style.css", "chat.css", "block.mjs", "chat.mjs", "dialogue.mjs", "engine.mjs",
  "kpi.mjs", "log.mjs", "machine.mjs", "model.mjs", "page.mjs", "pictures.mjs", "signs.mjs", "troubles.mjs"];
const engine = ["index.mjs", "worker.mjs", "scalar.wasm", "simd.wasm", "webgpu.wasm", "gpu"];
const fonts = [
  ["Jost", "jost", [700]],
  ["DM Sans", "dm-sans", [400, 500, 700]],
  ["DM Mono", "dm-mono", [400, 500]],
];

await stat(join(source, "webgpu.wasm")).catch(() => assert.fail("run scripts/build_web.sh first"));
await rm(output, { recursive: true, force: true });
await mkdir(join(output, "fonts"), { recursive: true });
for (const name of pages) await cp(join(here, name), join(output, name));
await cp(join(here, "../standalone/measurements.mjs"), join(output, "measurements.mjs"));
for (const name of engine) await cp(join(source, name), join(output, "engine", name), { recursive: true });
for (const name of ["LICENSE", "THIRD_PARTY_NOTICES"]) await cp(join(root, name), join(output, name));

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
const html = await readFile(join(output, "index.html"), "utf8");
console.log("Site", Buffer.byteLength(html), "bytes of HTML,", output);
