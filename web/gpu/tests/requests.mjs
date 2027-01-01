// Recorded requests, given as token numbers, on a published file and a real card in desktop
// Chrome. Run by hand, never by a hosted workflow: it computes.
//
//     node web/gpu/tests/requests.mjs [modules]
//
// MODEL is the file, REQUESTS the list of {input, limit}, and OUTPUT the file that receives the
// tokens, which stays out of Git. ANSWERS names what to compare with, as a JSON object from a
// name to a file whose `outputs` hold the tokens in the order of the run. The first request is
// played PLAYS times, then each other once. CONTEXT, CHROME and CHROME_ARGS as elsewhere. It
// prints places and counts, never a token. Equal or not, every answer is compared; the exit code
// says only whether the run itself held.
import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const { MODEL, REQUESTS, OUTPUT, CHROME } = process.env;
assert.ok(MODEL && REQUESTS && OUTPUT, "set MODEL, REQUESTS and OUTPUT");
const bundle = resolve(process.argv[2] ?? "artifacts/web");
const read = async (path) => JSON.parse(await readFile(path, "utf8"));
const requests = await read(REQUESTS);
const answers = Object.entries(JSON.parse(process.env.ANSWERS ?? "{}"));
const plays = Number(process.env.PLAYS ?? 1);
const order = [...Array(plays).fill(0), ...requests.keys()].filter((row, at) => row || at < plays);
const PLAN = { activation: "int8", "activation-group": 32, "kv-format": "f32", "kv-home": "card",
  placement: "card", steps: 8, lanes: 16 };
const context = process.env.CONTEXT === "file" ? undefined : Number(process.env.CONTEXT ?? 512);
const SERVED = /^\/(index\.mjs|worker\.mjs|(simd|scalar|webgpu)\.wasm|gpu\/[a-z-]+\.mjs)$/;

const server = createServer(async (request, response) => {
  if (request.url === "/") {
    response.setHeader("Content-Type", "text/html");
    return response.end('<!doctype html><link rel="icon" href="data:,"><input type="file">');
  }
  if (!SERVED.test(request.url)) return response.writeHead(404).end();
  response.setHeader("Content-Type", request.url.endsWith(".mjs") ? "text/javascript" : "application/wasm");
  response.end(await readFile(bundle + request.url));
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const browser = await chromium.launch({ executablePath: CHROME, args: JSON.parse(process.env.CHROME_ARGS ?? "[]") });

// The first place where two rows differ. A shorter one differs at its end.
function gap(mine, theirs) {
  const at = mine.findIndex((token, place) => token !== theirs[place]);
  return at < 0 && mine.length !== theirs.length ? mine.length : at;
}

// What the run says: the same tokens each time the first request is played, and where each answer
// leaves the ones that were recorded.
async function judge(outputs) {
  assert.ok(outputs.every(({ card }) => card.tokens > 0), "every request went through the card");
  const middle = (values) => values.sort((a, b) => a - b)[values.length >> 1];
  const long = outputs.filter(({ tokens }) => tokens.length === 128);
  console.log(outputs.length, "requests,", outputs[0].card.bytes, "bytes on the card; middle first token",
    middle(outputs.map(({ times }) => times[0])).toFixed(1), "ms, middle rate",
    long.length ? middle(long.map(({ times }) => 127000 / (times.at(-1) - times[0]))).toFixed(1) : "none", "tok/s");
  const first = new Set(outputs.filter(({ idx }) => idx === 0).map(({ tokens }) => tokens.join(" ")));
  assert.equal(first.size, 1, "the first request gives the same tokens each time");
  for (const [name, path] of answers) {
    const expected = (await read(path)).outputs.map(({ tokens, output }) => tokens ?? output);
    assert.equal(expected.length, outputs.length, name);
    const gaps = outputs.flatMap(({ idx, tokens }, row) => {
      const place = gap(tokens, expected[row]);
      return place < 0 ? [] : [`row ${row} (request ${idx}) at ${place} of ${expected[row].length}`];
    });
    console.log(name + ":", outputs.length - gaps.length, "of", outputs.length, "the same", gaps.join("; "));
  }
}

try {
  const page = await browser.newPage();
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.setInputFiles("input", MODEL);
  const opened = await page.evaluate(async ([settings, context]) => {
    const { loadBonsai } = await import("./index.mjs");
    const start = performance.now();
    window.engine = await loadBonsai(document.querySelector("input").files[0], { backend: "webgpu", settings, context })
      .catch(({ code, setting, says }) => ({ refused: { code, setting, says } }));
    const { vendor, architecture } = (await navigator.gpu.requestAdapter())?.info ?? {};
    return { refused: engine.refused, backend: engine.backend, context: engine.context, vendor, architecture,
      seconds: (performance.now() - start) / 1000 };
  }, [PLAN, context]);
  console.log("Chrome", browser.version(), JSON.stringify(opened));
  // REFUSED is the code of the refusal that this file must meet here: nothing else is run then.
  if (process.env.REFUSED) assert.equal(opened.refused?.code, process.env.REFUSED);
  else assert.equal(opened.backend, "webgpu");
  const outputs = [];
  for (const index of opened.refused ? [] : order) {
    const { input, limit } = requests[index];
    const made = await page.evaluate(async ([input, limit]) => {
      const tokens = [], times = [];
      const start = performance.now();
      const { stop, account } = await engine.generate(Uint32Array.from(input), { maxNewTokens: limit,
        onToken: ({ id }) => { tokens.push(id); times.push(performance.now() - start); } });
      return { tokens, times, stop, card: account.card };
    }, [input, limit]);
    outputs.push({ idx: index, ...made });
  }
  await writeFile(OUTPUT, JSON.stringify({ opened, settings: PLAN, outputs }));
  if (!opened.refused) await judge(outputs);
} finally {
  await browser.close();
  server.close();
}
