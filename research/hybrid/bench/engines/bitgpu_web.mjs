// The laboratory witness for the bench page: BitGPU computes, in a worker that owns the
// model. Every value comes with the job. The identifiers of the prompt are sent as they are.
let worker = null, waiting = null;

function ask(message, onToken) {
  return new Promise((resolve, reject) => {
    waiting = {resolve, reject, onToken};
    worker.postMessage(message);
  });
}

function heard({data}) {
  if (data.type === "token") return waiting.onToken?.(data.id);
  if (data.type === "error") return waiting.reject(Error(data.reason));
  waiting.resolve(data);
}

export async function prepare(job) {
  worker = new Worker(new URL("./bitgpu_worker.mjs", import.meta.url), {type: "module"});
  worker.onmessage = heard;
  worker.onerror = event => waiting?.reject(Error(event.message || "the worker failed"));
  const ready = await ask({type: "load", job});
  const gpu = `gpu=${ready.gpu} hardware=${ready.hardware}`;
  return {version: `loader=${ready.loader} compute=${ready.compute} ${gpu} kv=${ready.kv}`, context: ready.context};
}

export async function generate(job, onToken) {
  const identifiers = [];
  const done = await ask({type: "generate", job}, id => { identifiers.push(id); onToken(); });
  return {inputTokens: job.prompt.identifiers.length, answer: identifiers.join(" "),
    reused: done.reused ? [`${done.reused} tokens of an earlier prompt`] : []};
}

export function close() {
  worker?.terminate();
  worker = null;
}
