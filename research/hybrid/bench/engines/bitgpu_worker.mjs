// The worker of the laboratory witness. The laboratory runner loads the model with the
// settings of the job and checks the context it applies; each token is told as it comes.
import {setup} from "./runner.mjs";

let state = null;

async function read(name) {
  const answer = await fetch(name, {cache: "no-store"});
  if (!answer.ok) throw Error(name + " unavailable");
  return answer;
}

async function load(job) {
  const options = job.options;
  state = await setup({size: options.size, fileBytes: job.bytes.weights, available: job.available_bytes,
    reserve: options.reserve_bytes, context: job.point.context, ceiling: job.point.context,
    manifest: await (await read("manifest.json")).json(), aux: await (await read("aux.bin")).arrayBuffer(),
    wasm: options.importer ? await (await read("ptq.wasm")).arrayBuffer() : null,
    source: async () => (await read("weights")).body, backend: "./engine.mjs"});
  const {hw, loader, compute, maxSeqLen, kvCache} = state.meta;
  self.postMessage({type: "ready", context: maxSeqLen, loader, compute, kv: kvCache,
    gpu: `${hw.vendor}/${hw.architecture}`, hardware: hw.available && !hw.isFallback});
}

async function generate(job) {
  const made = await state.engine.generate(job.prompt.identifiers, {maxTokens: job.point.output,
    temperature: 0, stopTokens: job.options.stop_tokens, reuseCache: false, reusePrefix: false,
    onToken: id => self.postMessage({type: "token", id})});
  self.postMessage({type: "done", reused: made.reusedTokens});
}

self.onmessage = async ({data}) => {
  try {
    await (data.type === "load" ? load(data.job) : generate(data.job));
  } catch (error) {
    self.postMessage({type: "error", reason: String(error?.message ?? error)});
  }
};
