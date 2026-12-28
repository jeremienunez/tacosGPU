// Build-time specialization for the opt-in lab. Both attention kernels
// produce the same stripe records, so combine and all bindings are shared.
import { specialize } from "./prompt.mjs";
import { architecturePreparation } from "./architecture.mjs";

// Embedded in the worker by adaptiveSource. Compile once after the
// normal graph so the incremental setup interval can be reported.
async function prepareAttention(device, layout, code) {
  const info = device.adapterInfo;
  if (info?.vendor !== "intel" || info.architecture !== "xe-lpg" || info.isFallbackAdapter !== false) {
    return { mode: "original", ms: 0 };
  }
  const start = performance.now();
  let pipeline;
  device.pushErrorScope("validation");
  try {
    const module = device.createShaderModule({ code });
    pipeline = await device.createComputePipelineAsync({
      layout, compute: { module, entryPoint: "attention" },
    });
  } catch {
    // The existing pipeline is usable if just this optional compile failed.
  } finally {
    if (await device.popErrorScope()) pipeline = undefined;
  }
  return {
    mode: pipeline ? "adaptive" : "unavailable",
    ms: performance.now() - start,
    pipeline,
  };
}

export function adaptiveSource(graph, sharedCode, architecture = false) {
  const prepare = prepareAttention.toString();
  const selector = architecture ?
    `// A paired pipeline is available only on selected hardware.
    const paired = score && extra.pipeline !== undefined;` :
    `// Select for each known visible length, even within a readback batch.
    // The 16th stripe starts at 481. No choice persists across requests.
    const paired = score && extra.pipeline !== undefined && Math.ceil(length/32) === 16;`;
  const record = "function record(pass, tables, score, stats, length, count = 1) {";
  const setup = `const extra = await prepareAttention(device, pipelines, ${JSON.stringify(sharedCode)});
  if (extra.pipeline) decode.paired = { pipeline: extra.pipeline };
  ${record}
    ${selector}
    if (score) {
      stats.attentionMode = extra.mode;
      stats.extraPipelineMs = extra.ms;
      stats.sharedSteps = (stats.sharedSteps ?? 0) + Number(paired);
    }`;
  const source = specialize(graph, record, setup);
  return (architecture ? architecturePreparation(prepare) : prepare) + "\n" + specialize(source,
    'run("attention", 16, Math.ceil(length/32));',
    'run(paired ? "paired" : "attention", paired ? 8 : 16, Math.ceil(length/32));');
}
