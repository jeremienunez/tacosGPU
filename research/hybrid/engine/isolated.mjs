// Scenario y02: play the control request alone, after a longer one, after a shorter one,
// after a cancelled one and once more, on one loaded model, and keep the tokens of each play.
//
//   node research/hybrid/engine/isolated.mjs <model key> <output file>
//
// Run from the repository root with the environment of the launcher: L (the lab's models),
// E (ptq.wasm and <key>/requests.json), CHROME, CHROME_ARGS and VENDOR. The witness is
// served as it is; nothing of it is changed here.
import { readFileSync as read, writeFileSync as save } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const SETTINGS = JSON.parse(read(join(HERE, "settings.json")));
const MODULES = ["kernel", "projection", "linear", "attention", "weights", "graph", "runtime", "loader"];
const CANCELLED = "after_cancelled";
const [key, out] = process.argv.slice(2);
const { L, E } = process.env;
const { inspect } = await import(pathToFileURL(join(HERE, "directory.mjs")));
const { withGpu } = await import(pathToFileURL(resolve("research/prefill/profile/browser.mjs")));
const pinned = JSON.parse(read(join(HERE, "..", "models.json"))).find((one) => one.filename.includes("-" + key + "B-"));
const file = join(L, "models", pinned.filename);
const directory = await inspect(file, pinned, key);
const assets = new Map(MODULES.map((name) => ["/" + name + ".mjs", read(join(HERE, name + ".mjs"))]));
assets.set("/ptq.wasm", read(join(E, "ptq.wasm")));
const requests = JSON.parse(read(join(E, key, "requests.json")));
const { control, longer, shorter, cancelled, cancel_after_ms: after } = SETTINGS.isolation;
const ORDER = [["alone", null], ["after_longer", longer], ["after_shorter", shorter], [CANCELLED, cancelled], ["again", null]];

await withGpu(assets, async (page, adapter) => {
  await page.setInputFiles("input", file);
  await page.evaluate(async ({ directory, budget }) => {
    const { create } = await import("/runtime.mjs");
    const wasm = await (await fetch("./ptq.wasm")).arrayBuffer();
    window.model = await create(document.querySelector("input").files[0], directory, wasm, budget);
  }, { directory, budget: SETTINGS.budget_bytes });
  const play = (index, stopAfter) => page.evaluate(async ({ input, limit, stopAfter }) => {
    const controller = new AbortController();
    if (stopAfter !== null) setTimeout(() => controller.abort(), stopAfter);
    try {
      return { tokens: (await window.model.generate(input, limit, controller.signal)).tokens };
    } catch (error) {
      return { stopped: error.name };
    }
  }, { input: requests[index].input, limit: Math.min(requests[index].limit, SETTINGS.token_limit), stopAfter });
  const plays = {};
  let stopped = null;
  for (const [name, before] of ORDER) {
    if (before !== null) {
      const earlier = await play(before, name === CANCELLED ? after : null);
      if (name === CANCELLED) stopped = earlier.stopped ?? null;
    }
    plays[name] = (await play(control, null)).tokens;
    console.log(name, plays[name]?.length, stopped);
  }
  save(out, JSON.stringify({ adapter, control, plays, stopped }));
  await page.evaluate(() => window.model.dispose());
});
