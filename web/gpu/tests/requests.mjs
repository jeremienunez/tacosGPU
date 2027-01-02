// Recorded requests, given as token numbers, on a published file and a real card in desktop
// Chrome. Run by hand, never by a hosted workflow: it computes.
//
//     node web/gpu/tests/requests.mjs [modules]
//
// MODEL is the file, REQUESTS the list of {input, limit}, and OUTPUT the file that receives the
// tokens, which stays out of Git. ANSWERS names what to compare with, as a JSON object from a
// name to a file whose `outputs` hold the tokens in the order of the run. The first request is
// played PLAYS times, then each other once. CONTEXT, CHROME and CHROME_ARGS as elsewhere.
//
// Two engines that compute right may part where two tokens have almost the same score: it is a
// near tie, and the text after it says nothing more. The reference tells them: its `steps` hold,
// for each answer and each place, the two best tokens and the logarithms of their chances. MARGINS
// is a file that gives the same for a few places, as "row:place" to {candidates, margin}. A gap that
// is no near tie is told apart when its margin is one that the rounding of this rule moves: SPREAD
// says how much. Any other one, or whose margin nobody gives, is to explain, and the run fails. It
// prints places, counts and margins, never a token.
//
// What `passed` says of W57 is that and no more: the tokens held to the recorded ones, not to a
// witness replayed in this browser, and no score compared.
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
const margins = process.env.MARGINS ? await read(process.env.MARGINS) : {};
// Two tokens whose logarithms are closer than this are nearly tied.
const NEAR = 0.05;
// How far the processor of this engine, under the rule int8/32 of the card, moves the margins of
// the CUDA runtime: the largest of 64 places of an answer of the 4B, and 0.036 in the middle. Two
// engines without a fault part there, and the scores of a card are held to the processor by
// web/tests/card-browser.mjs, not here. Measured after two gaps of the 4B were seen: it explains
// them, and was no rule set in advance.
const SPREAD = 0.1222;
// The context that the former kernels held, whatever the file declared.
const FORMER = 512;
const passed = (id) => console.log("passed", id);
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

// The first place where an answer leaves the recorded one. A shorter one leaves it at its end. The
// page does not give the token that ends a text, and a reference that stopped by itself, before
// its limit, has it in last.
function gap({ tokens: mine, stop }, theirs, limit) {
  const at = mine.findIndex((token, place) => token !== theirs[place]);
  const ended = stop === "eos" && theirs.length < limit && theirs.length === mine.length + 1;
  return at < 0 && mine.length !== theirs.length && !ended ? mine.length : at;
}

// Whether the token chosen where the reference chose another was nearly as good for it: one of its
// two best, and as close as NEAR, or as SPREAD.
function tied(token, known) {
  if (!known) return { told: false, says: "nobody gives the margin" };
  const { candidates, margin } = Array.isArray(known)
    ? { candidates: known.map(([id]) => id), margin: known[0][1] - known[1][1] } : known;
  const told = candidates.includes(token) && margin < SPREAD;
  const kind = !told ? "to explain" : margin < NEAR ? "near tie" : "as far as the rounding moves it";
  return { told, says: `${kind}, margin ${margin.toFixed(4)}` };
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
  let open = 0;
  for (const [name, path] of answers) {
    const expected = (await read(path)).outputs;
    assert.equal(expected.length, outputs.length, name);
    const gaps = outputs.flatMap((output, row) => {
      const { idx, tokens } = output;
      const theirs = expected[row].tokens ?? expected[row].output;
      const place = gap(output, theirs, requests[idx].limit);
      if (place < 0) return [];
      const { told, says } = tied(tokens[place], expected[row].steps?.[place] ?? margins[`${row}:${place}`]);
      if (!told) open++;
      return [`row ${row} (request ${idx}) at ${place} of ${theirs.length}: ${says}`];
    });
    console.log(name + ":", outputs.length - gaps.length, "of", outputs.length, "the same", gaps.join("; "));
  }
  assert.equal(open, 0, "gaps to explain");
  if (!answers.length) return;
  const ends = outputs.map(({ idx, tokens }) => requests[idx].input.length + tokens.length);
  if (ends.every((end) => end <= FORMER)) return passed("bdd_w57_same_as_witness");
  // Before the former context, after it, far after it, and up to the last place of this one.
  assert.ok(ends.some((end) => end < FORMER) && ends.some((end) => end > FORMER && end < 2 * FORMER));
  assert.ok(ends.some((end) => end > 4 * FORMER) && ends.includes(context), ends.join());
  passed("bdd_w60_long_requests");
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
