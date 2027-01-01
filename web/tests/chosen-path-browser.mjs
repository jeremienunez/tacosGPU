// Which way is open for a model that a page asks a graphics card for, and why, in desktop Chrome:
// without WebGPU, without JSPI, with a card that the processor imitates, then with a real one.
// Run by hand, never by a hosted workflow: it computes. chrome.mjs says what it reads from the
// environment; CHROME_ARGS are the switches of the real card.
import assert from "node:assert/strict";
import { DENSE, hybrid, open, passed, PLAN, SWITCHES, until } from "./chrome.mjs";

const context = 64;
// No switch of Chrome 159 takes JSPI away: its two entries are removed from the worker instead.
function withoutJspi() {
  delete WebAssembly.Suspending;
  delete WebAssembly.promising;
}
const SOFTWARE = ["--use-webgpu-adapter=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"];
// A page that comes from no safe place has no WebGPU.
const UNSAFE = { host: "worker.test", switches: ["--host-resolver-rules=MAP worker.test 127.0.0.1", "--no-proxy-server"] };
// What a worker of each browser finds: WebGPU, JSPI, and whether its card is imitated.
const browsers = [
  { name: "no WebGPU", has: [false, true, null], why: "BackendUnavailable", ...UNSAFE },
  { name: "no JSPI", has: [true, false, false], why: "NoJSPI", first: withoutJspi, switches: SWITCHES },
  { name: "a software card", has: [true, true, true], why: "SoftwareCard", switches: SOFTWARE },
  { name: "a real card", has: [true, true, false], switches: SWITCHES },
];

// Said by a worker that the page makes itself, so that it has the origin of the page.
async function found(page, first) {
  const look = async () => {
    let card;
    // A browser that has just started may say at first that it has no card.
    for (let tries = 0; navigator.gpu && !card && tries < 50; tries++) {
      card = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
      if (!card) await new Promise((later) => setTimeout(later, 100));
    }
    postMessage([Boolean(navigator.gpu), "Suspending" in WebAssembly && "promising" in WebAssembly,
      card?.info.isFallbackAdapter ?? null]);
  };
  return page.evaluate(async (source) => {
    const worker = new Worker(URL.createObjectURL(new Blob([source])));
    const seen = await new Promise((heard) => { worker.onmessage = ({ data }) => heard(data); });
    worker.terminate();
    return seen;
  }, (first ? `(${first})();\n` : "") + `(${look})()`);
}

for (const { name, has, why, ...given } of browsers) {
  const { browser, page, requests, close } = await open(given);
  try {
    assert.deepEqual(await found(page, given.first), has, name);
    const load = async (path) => {
      await page.setInputFiles("input", path);
      const before = requests.length;
      const seen = await page.evaluate(async ([settings, context]) => {
        const file = document.querySelector("input").files[0];
        const model = await api.loadBonsai(file, { backend: "webgpu", settings, context }).catch((e) => e);
        if (model instanceof api.BonsaiError) return { code: model.code, setting: model.setting };
        const { tokens, account } = await model.generate("The sky is blue", { maxNewTokens: 1 });
        model.dispose();
        return { backend: model.backend, fallback: model.fallback, tokens,
          blocks: [...new Set(account.blocks)], onCard: account.card?.chosen };
      }, [PLAN, context]);
      await until(() => page.workers().length === 0, "the end of the worker");
      return { ...seen, modules: requests.slice(before).filter((path) => path.endsWith(".wasm")) };
    };
    const [small, dense] = [await load(hybrid()), await load(DENSE)];
    console.log("Chrome", browser.version(), "with", name + ":", JSON.stringify({ small, dense }));
    const onCard = { backend: "webgpu", fallback: undefined, tokens: 1, blocks: ["card"], onCard: 1,
      modules: ["/webgpu.wasm"] };
    // Nothing but a card computes a hybrid: it is refused, for that reason and no other, and the
    // module of the card is not even asked for. The processor stands in for the 1.7B alone: the
    // page hears that it is the processor, and why.
    assert.deepEqual(small, why ? { code: why, setting: "backend", modules: ["/simd.wasm"] } : onCard);
    assert.deepEqual(dense, why ? { backend: "simd", fallback: why, tokens: 1, blocks: ["processor"],
      onCard: undefined, modules: ["/simd.wasm"] } : onCard);
  } finally {
    await close();
  }
}
passed("bdd_w51_backend_reason");
