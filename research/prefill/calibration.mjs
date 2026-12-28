// Specialize only the measured worker. The calibration module provides
// the decision rule. This file owns scratch, queue timing and integration.
import { specialize } from "./prompt.mjs";
import { calibrate } from "./calibrate.mjs";

// Embedded in the worker. Use a single 4 MiB slice of the existing KV
// buffer before any request. No model inputs participate in selection.
export async function timeAttention(device, memory, group, decode, checked) {
  const started = performance.now();
  const { state, kv } = memory;
  const layerBytes = 512 * 1024 * 2 * 4;
  const tmpOffset = (2 + 512 + 2048 + 6144) * 4;
  const values = new Float32Array(layerBytes / 4);
  for (let i=0;i<values.length;i++) values[i] = ((i*113 % 2039)-1019)/1024;
  device.queue.writeBuffer(kv, 0, values);
  device.queue.writeBuffer(state, tmpOffset, values, 0, 2048);
  await device.queue.onSubmittedWorkDone();

  function measure(length, shared, repeats) {
    if (!Number.isInteger(length) || length < 1 || length > 511 ||
        !Number.isInteger(repeats) || repeats < 1 || repeats > 512) throw Error("Invalid probe");
    return checked(async () => {
      const enc = device.createCommandEncoder();
      const pass = enc.beginComputePass();
      pass.setBindGroup(0, group);
      pass.setPipeline(shared ? decode.paired.pipeline : decode.attention.pipeline);
      const stripes = Math.ceil(length/32);
      for (let i=0;i<repeats;i++) pass.dispatchWorkgroups(shared ? 8 : 16, stripes);
      pass.end();
      const commands = enc.finish();
      device.queue.writeBuffer(state, 0, Uint32Array.of(length-1, 0));
      const begin = performance.now();
      device.queue.submit([commands]);
      await device.queue.onSubmittedWorkDone();
      return performance.now()-begin;
    });
  }
  let decision;
  try {
    decision = await calibrate(measure);
  } finally {
    await checked(async () => {
      const reset = device.createCommandEncoder();
      reset.clearBuffer(kv, 0, layerBytes);
      reset.clearBuffer(state);
      device.queue.submit([reset.finish()]);
      await device.queue.onSubmittedWorkDone();
    });
  }
  return { ...decision, elapsedMs:performance.now()-started };
}

export function measuredGraph(source) {
  // Opt in on any real WebGPU adapter, without a vendor-specific threshold.
  source = specialize(source,
    'info?.vendor !== "intel" || info.architecture !== "xe-lpg" || info.isFallbackAdapter !== false',
    'info?.isFallbackAdapter !== false');
  source = specialize(source, "if (extra.pipeline) decode.paired = { pipeline: extra.pipeline };",
    `if (extra.pipeline) decode.paired = { pipeline: extra.pipeline };
  let calibration = {threshold:null, reason:extra.mode, samples:[], elapsedMs:0};
  async function tune(memory, tables, checked) {
    if (extra.pipeline) {
      calibration = await timeAttention(device, memory, tables.layers[0][0], decode, checked);
    }
  }`);
  source = specialize(source,"Math.ceil(length/32) === 16",
    "calibration.threshold !== null && length >= calibration.threshold");
  source = specialize(source,"stats.attentionMode = extra.mode;",
    `stats.attentionMode = extra.pipeline ? "calibrated" : extra.mode;
      stats.calibration = calibration;`);
  source = specialize(source,"return { layout, record, span };","return { layout, record, span, tune };");
  return calibrate.toString()+"\n"+timeAttention.toString()+"\n"+source;
}

export function measuredTables(source) {
  const writable = specialize(source,"allocate(28 * layerKV, usage.STORAGE)","allocate(28 * layerKV, rw)");
  return specialize(writable,"return { state, readers, install,","return { state, kv, readers, install,");
}

export function measuredRuntime(source) {
  const anchor = "await device.queue.onSubmittedWorkDone();\n      if (lost)";
  return specialize(source, anchor, `await device.queue.onSubmittedWorkDone();
      if (lost) throw new GPUFailure("DeviceLost");
      if (ops.tune) await checked(() => ops.tune(memory, tables, checked));
      if (lost)`);
}
