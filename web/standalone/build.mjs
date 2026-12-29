// Bundle the existing web client and its worker. No worker files or weights
// are requested by the resulting page. page.html, page.mjs and style.css
// define the UI. The hosted modules keep their original URL resolution.
import { build } from "esbuild";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../..");
const source = resolve(process.argv[2] ?? join(root, "artifacts/web"));
const output = resolve(process.argv[3] ?? join(root, "artifacts/TacosGPU.html"));
const hash = (text) => createHash("sha256").update(text).digest("base64");

// Only these five resources have a meaning in the worker's virtual URL
// space. At build time the GPU and CPU modules share this flat base.
const files = ["scalar.wasm", "simd.wasm", "webgpu.wasm", "gpu/state.wgsl", "gpu/products.wgsl"];
const assets = {};
for (const name of files) {
  const bytes = await readFile(join(source, name));
  if (name.endsWith(".wasm")) assert.ok(WebAssembly.validate(bytes), name);
  const url = "offline://tacosgpu/" + name.split("/").at(-1);
  assert.ok(!Object.hasOwn(assets, url));
  assets[url] = bytes.toString("base64");
}

// These functions run in the output, in separate worker and page scopes.
function readAsset(url) {
  if (!Object.hasOwn(resources, url.href)) throw new Error("Missing offline resource");
  const raw = atob(resources[url.href]);
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return new Response(bytes);
}

function OfflineWorker(url) {
  if (url.href !== "offline://tacosgpu/worker.mjs") throw new Error("Unknown worker");
  return new Worker(workerURL);
}

async function bundle(entry, define, banner) {
  const result = await build({
    entryPoints: [entry],
    alias: { tacosgpu: join(source, "index.mjs") },
    bundle: true,
    format: "iife",
    platform: "browser",
    charset: "utf8",
    minify: true,
    target: "es2022",
    write: false,
    metafile: true,
    banner: { js: banner },
    define: { "import.meta.url": JSON.stringify("offline://tacosgpu/"), ...define },
  });
  assert.equal(result.outputFiles.length, 1);
  for (const file of Object.values(result.metafile.outputs)) assert.equal(file.imports.length, 0);
  const js = result.outputFiles[0].text.replaceAll("\r\n", "\n");
  assert.doesNotMatch(js, /\bfetch\s*\(|\bimport\s*\(|import\.meta|<\/script/i);
  return js;
}

const worker = await bundle(
  join(source, "worker.mjs"),
  { fetch: "readAsset" },
  "const resources=" + JSON.stringify(assets) + ";\n" + readAsset.toString(),
);
// Record the actual runtime bytes even for a local build outside Git.
const manifest = await readFile(join(root, "fixtures/bonsai-1.7b/reference_directory.tsv"), "utf8");
const modelSha = manifest.match(/^file\t[^\t]+\t248302272\t([a-f0-9]{64})$/m)?.[1];
assert.ok(modelSha, "expected the pinned GGUF record");
const gitSha = process.env.TACOSGPU_GIT_SHA || process.env.GITHUB_SHA || null;
if (gitSha) assert.match(gitSha, /^[0-9a-f]{40}$/);
const runtimeSha = createHash("sha256").update(worker).digest("hex");
assert.ok(["0","1"].includes(process.env.ADAPTIVE_DEMO ?? "0"), "Invalid ADAPTIVE_DEMO");
const adaptiveDemo = process.env.ADAPTIVE_DEMO === "1";
let boundary = "";
if (adaptiveDemo) {
  assert.ok(worker.includes("attentionMode") && worker.includes("sharedSteps"), "build with SHARE_KV=auto, calibrate or architecture");
  const { workload } = await import("../gpu/tests/workload.mjs");
  boundary = workload("384").prompt;
}
const script = await bundle(
  join(here, "page.mjs"),
  {
    Worker: "OfflineWorker", BUILD_INFO: JSON.stringify({ modelSha, runtimeSha, gitSha }),
    ADAPTIVE_DEMO: JSON.stringify(adaptiveDemo), BOUNDARY_PROMPT: JSON.stringify(boundary),
  },
  "const workerURL=URL.createObjectURL(new Blob([" +
    JSON.stringify(worker) +
    '],{type:"text/javascript"}));\n' +
    OfflineWorker.toString(),
);
const css = (await readFile(join(here, "style.css"), "utf8")).replaceAll("\r\n", "\n");
assert.doesNotMatch(css, /<\/style/i);
const policy = [
  "default-src 'none'",
  "script-src 'sha256-" + hash(script) + "' 'wasm-unsafe-eval'",
  "worker-src blob:",
  "style-src 'sha256-" + hash(css) + "'",
  "connect-src 'none'",
  "img-src data:",
  "base-uri 'none'",
  "form-action 'none'",
  "object-src 'none'",
].join("; ");
const notices = await Promise.all(["LICENSE", "THIRD_PARTY_NOTICES"].map(
  name => readFile(join(root, name), "utf8"),
));
let html = await readFile(join(here, "page.html"), "utf8");
for (const [slot, value] of Object.entries({
  policy: '<meta http-equiv="Content-Security-Policy" content="' + policy + '">',
  notices: notices.join("\n").replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;"),
  style: "<style>" + css + "</style>",
  app: "<script>" + script + "</script>",
})) {
  const marker = "<!-- " + slot + " -->";
  assert.equal(html.split(marker).length, 2, slot);
  html = html.replace(marker, () => value);
}
await mkdir(dirname(output), { recursive: true });
await writeFile(output, html);
console.log("Standalone HTML", Buffer.byteLength(html), "bytes", output);
