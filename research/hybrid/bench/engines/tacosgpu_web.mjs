// Our engine for the bench page, through its public module and nothing else. Every value
// comes with the job: the options of the engine entry and the point. The module is created
// with the context of the point, and says the one it took. The prompt is one word repeated:
// the module takes text, and the engine itself counts the tokens it read.
import {loadBonsai} from "./index.mjs";

let engine = null;

// The graphics adapter that the engine asks for, as the browser names it.
async function graphics() {
  const adapter = await navigator.gpu?.requestAdapter({powerPreference: "high-performance"});
  const info = adapter?.info;
  return info ? `${info.vendor}/${info.architecture} hardware=${!info.isFallbackAdapter}` : "none";
}

export async function prepare(job) {
  const options = job.options;
  const answer = await fetch("weights", {cache: "no-store"});
  if (!answer.ok) throw Error("weights unavailable");
  const context = job.point.context;
  const backend = options.asked[job.backend];
  try {
    // Only a graphics card follows the plan of these settings. The processor reads one of them.
    const settings = backend === "webgpu" ? options.settings
      : {"kv-format": options.settings["kv-format"]};
    engine = await loadBonsai(await answer.blob(), {backend, context, settings});
  } catch (error) {
    // A refusal of the engine names the setting it is about: the line of the series keeps it.
    throw error.setting ? Error(`${error.code}: ${error.setting} ${context}`) : error;
  }
  const fallback = engine.fallback ? ` fallback=${engine.fallback}` : "";
  const gpu = engine.backend === "webgpu" ? ` gpu=${await graphics()}` : "";
  return {version: `backend=${engine.backend}${fallback}${gpu}`, context: engine.context};
}

export async function generate(job, onToken) {
  const identifiers = [];
  let inputTokens = null;
  await engine.generate(job.options.word.repeat(job.point.input - job.options.added_tokens), {
    maxNewTokens: job.point.output,
    onPrefill: count => { inputTokens = count; },
    onToken: token => { identifiers.push(token.id); onToken(); },
  });
  return {inputTokens, reused: [], answer: identifiers.join(" ")};
}

export function close() {
  engine?.dispose();
  engine = null;
}
