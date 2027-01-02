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

// A refusal of the engine names the setting it is about: the line of the series keeps it. The
// model is refused when it opens, or later, when it takes the places of a prompt.
const refused = (error, context) =>
  error.setting ? Error(`${error.code}: ${error.setting} ${context}`) : error;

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
    throw refused(error, context);
  }
  const fallback = engine.fallback ? ` fallback=${engine.fallback}` : "";
  const gpu = engine.backend === "webgpu" ? ` gpu=${await graphics()}` : "";
  return {version: `backend=${engine.backend}${fallback}${gpu}`, context: engine.context};
}

export async function generate(job, onToken) {
  const identifiers = [];
  let inputTokens = null;
  const {context, input, output} = job.point;
  const {stop} = await engine.generate(job.options.word.repeat(input - job.options.added_tokens), {
    maxNewTokens: output,
    onPrefill: count => { inputTokens = count; },
    onToken: token => { identifiers.push(token.id); onToken(); },
  }).catch(error => { throw refused(error, context); });
  // A card that fills up after the prompt ends the answer: the same refusal, said the same way.
  if (stop === "memory") throw Error(`InsufficientMemory: context ${context}`);
  return {inputTokens, reused: [], answer: identifiers.join(" ")};
}

export function close() {
  engine?.dispose();
  engine = null;
}
