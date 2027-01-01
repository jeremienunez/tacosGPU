// The proofs of the judge on a real card, in Chrome. Run by hand, never by a hosted workflow.
//
//     node web/tests/card-browser.mjs MODULE [NAME...]
//
// MODULE is the example `card_proof` of tacosgpu-web for wasm32-unknown-unknown. Without a name
// every proof runs. CHROME is the browser. SOFTWARE=1 takes the card that the processor imitates:
// it settles a proof, and proves nothing of a real one. FAULT="a text => another" plants a fault in
// the kernels, or in the script that drives the card: the proofs must then find it, and the run
// succeeds when every one of them does.
// A scenario has passed once all its proofs are right, on a real card and without a fault.
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";

const { chromium } = createRequire(import.meta.url)("playwright");
const [module, ...asked] = process.argv.slice(2);
const software = process.env.SOFTWARE === "1";
const fault = process.env.FAULT?.split(" => ");
const card = software ? ["--use-webgpu-adapter=swiftshader", "--enable-unsafe-swiftshader"]
  : ["--enable-gpu", "--enable-features=Vulkan", "--use-angle=vulkan"];
const here = (path) => new URL(path, import.meta.url);
// The script that drives the card, and whether it has the fault.
const DRIVER = "/gpu/card.mjs";
let driven = false;
const SERVED = new Map([
  ["/card-page.mjs", ["text/javascript", here("card-page.mjs")]],
  [DRIVER, ["text/javascript", here("../gpu/card.mjs")]],
  ["/gpu/find-card.mjs", ["text/javascript", here("../gpu/find-card.mjs")]],
  ["/gpu/card-buffers.mjs", ["text/javascript", here("../gpu/card-buffers.mjs")]],
  ["/proof.wasm", ["application/wasm", module]],
]);

const server = createServer(async (request, answer) => {
  if (request.url === "/") {
    answer.setHeader("Content-Type", "text/html");
    return answer.end('<!doctype html><link rel="icon" href="data:,">');
  }
  const served = SERVED.get(request.url);
  if (!served) return answer.writeHead(404).end();
  answer.setHeader("Content-Type", served[0]);
  const body = await readFile(served[1]);
  if (request.url !== DRIVER || !fault || !body.includes(fault[0])) return answer.end(body);
  driven = true;
  answer.end(body.toString().replace(fault[0], () => fault[1]));
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  args: [...card, "--enable-unsafe-webgpu", "--enable-webgpu-developer-features"],
});
let wrong = 0;
// The proofs that were right, and the scenarios that they prove together.
const right = new Set();
const all = (...names) => !software && !fault && names.every((name) => right.has(name));
const passed = (id) => console.log("passed", id);
try {
  const page = await browser.newPage();
  page.on("console", (said) => { if (said.type() === "error") console.log("    page:", said.text()); });
  await page.goto("http://127.0.0.1:" + server.address().port);
  const ask = (name, ...given) => page.evaluate(async ([name, given]) =>
    (await import("./card-page.mjs"))[name](...given), [name, given]);
  console.log("Chrome", browser.version(), fault ? "with a fault: " + fault.join(" => ") : "");
  const names = await ask("names");
  for (const name of asked) if (!names.includes(name)) throw Error("no proof " + name);
  for (const [at, name] of names.entries()) {
    if (asked.length && !asked.includes(name)) continue;
    const started = performance.now();
    const { card, lines, planted } = await ask("prove", at, software, fault);
    if (fault && !planted && !driven) throw Error(name + " runs nothing that holds the text of the fault");
    const faults = lines.filter(({ right }) => !right).length;
    for (const { right, line } of lines) console.log(right ? "   " : "NO ", line);
    const seconds = ((performance.now() - started) / 1000).toFixed(1);
    const verdict = faults ? faults + " wrong lines" : lines.length + " lines, all right";
    console.log(name + ":", verdict, "in", seconds, "s on", JSON.stringify(card));
    wrong += fault ? faults === 0 : faults || lines.length === 0;
    if (lines.length > 0 && faults === 0) right.add(name);
  }
  if (all("states-of-a", "states-of-b", "small-dense-float", "small-dense-int8")) {
    passed("bdd_w58_small_models_states");
  }
  if (all("contexts-of-a", "contexts-of-b", "contexts-of-dense")) passed("bdd_w59_same_scores_any_context");
  if (all("growth-of-a", "growth-of-b", "growth-of-dense")) passed("bdd_w109_kv_grows_same_scores");
  if (all("equal-scores")) passed("bdd_w61_ties");
  if (all("wrong-scores", "spoiled-a", "spoiled-b", "spoiled-dense", "spoiled-place")) {
    passed("bdd_w62_nonfinite");
  }
  if (all("rounding")) passed("bdd_w63_int8_kernel");
  if (all("trits")) passed("bdd_w64_ternary_kernel");
  if (all("no-room-for-a", "no-room-for-dense")) passed("bdd_w49_load_memory");
  if (all("lost-with-a", "lost-with-dense")) passed("bdd_w50_device_lost");
  if (all("processor-then-card")) passed("bdd_w65_cpu_gpu_placement");
  if (all("read-in-batches-of-a", "read-in-batches-of-b")) passed("bdd_w76_batch_bits");
  if (all("batches-at-both-ends-of-a", "batches-at-both-ends-of-b", "read-in-batches-of-a",
    "read-in-batches-of-b")) {
    passed("bdd_w77_batch_ends");
  }
  if (all("batches-see-no-later-token-of-a", "batches-see-no-later-token-of-b")) {
    passed("bdd_w78_batch_causal");
  }
} finally {
  await browser.close();
  server.close();
}
process.exitCode = wrong ? 1 : 0;
