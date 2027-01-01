// The proofs of the judge on a real card, in Chrome. Run by hand, never by a hosted workflow.
//
//     node web/tests/card-browser.mjs MODULE [NAME...]
//
// MODULE is the example `card_proof` of tacosgpu-web for wasm32-unknown-unknown. Without a name
// every proof runs. CHROME is the browser. SOFTWARE=1 takes the card that the processor imitates:
// it settles a proof, and proves nothing of a real one. FAULT="a text => another" plants a fault in
// the kernels: the proofs must then find it, and the run succeeds when every one of them does.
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
const SERVED = new Map([
  ["/card-page.mjs", ["text/javascript", here("card-page.mjs")]],
  ["/gpu/card.mjs", ["text/javascript", here("../gpu/card.mjs")]],
  ["/gpu/find-card.mjs", ["text/javascript", here("../gpu/find-card.mjs")]],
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
  answer.end(await readFile(served[1]));
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await chromium.launch({
  executablePath: process.env.CHROME,
  args: [...card, "--enable-unsafe-webgpu", "--enable-webgpu-developer-features"],
});
let wrong = 0;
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
    if (fault && !planted) throw Error(name + " runs no kernel that holds the text of the fault");
    const faults = lines.filter(({ right }) => !right).length;
    for (const { right, line } of lines) console.log(right ? "   " : "NO ", line);
    const seconds = ((performance.now() - started) / 1000).toFixed(1);
    const verdict = faults ? faults + " wrong lines" : lines.length + " lines, all right";
    console.log(name + ":", verdict, "in", seconds, "s on", JSON.stringify(card));
    wrong += fault ? faults === 0 : faults || lines.length === 0;
  }
} finally {
  await browser.close();
  server.close();
}
process.exitCode = wrong ? 1 : 0;
