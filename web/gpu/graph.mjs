// One compute pass advances the decoder through multiple positions.
// The position counter and greedy choices live in the device arena.
export async function graph(device, code, integer) {
  const layout = device.createBindGroupLayout({
    entries: ["storage", "read-only-storage", "read-only-storage", "read-only-storage", "storage"].map(
      (type, binding) => ({ binding, visibility: GPUShaderStage.COMPUTE, buffer: { type } }),
    ),
  });
  const pipelines = device.createPipelineLayout({ bindGroupLayouts: [layout] });
  const module = device.createShaderModule({ code });
  const entries = ["embed", "attNorm", "rotate", "attention", "ffnNorm", "advance", "shortlist", "choose"];
  const encode = integer ? "quantize" : "prepareF32";
  entries.push(encode);
  // Xe-LPG shares more input work between rows with narrower reductions.
  // Vendor information is optional. Unknown adapters use the portable path.
  const LANES = device.adapterInfo?.architecture === "xe-lpg" ? 4 : 16;
  const shapes = {};
  const sizes = {
    qkv: [4096, 16, 0],
    out: [2048, 16, 1],
    gateUp: [12288, 16, 3],
    down: [2048, 48, 1],
    head: [151669, 16, 2],
  };
  const ops = {};
  await Promise.all(
    [...entries, ...Object.keys(sizes)].map(async (name) => {
      const compute = { module, entryPoint: name };
      if (sizes[name]) {
        const [ROWS, WIDTH, MODE] = sizes[name];
        compute.entryPoint = "product";
        compute.constants = { ROWS, WIDTH, MODE, INTEGER: integer, LANES };
        const count = Math.ceil((ROWS * LANES) / 128);
        // The planner admits 512 groups per axis. In particular Xe-LPG
        // needs exactly 384 groups for gate/up, with no padded row pairs.
        shapes[name] = count <= 512 ? [count, 1] : [256, Math.ceil(count / 256)];
      }
      ops[name] = await device.createComputePipelineAsync({ layout: pipelines, compute });
    }),
  );
  function record(pass, tables, score, stats) {
    function run(pipeline, x = 1, y = 1) {
      pass.setPipeline(pipeline);
      pass.dispatchWorkgroups(x, y);
      stats.dispatches++;
    }
    pass.setBindGroup(0, tables.head);
    run(ops.embed, 32);
    for (const layer of tables.layers) {
      pass.setBindGroup(0, layer[0]);
      run(ops.attNorm);
      run(ops[encode], 8);
      run(ops.qkv, ...shapes.qkv);
      run(ops.rotate, 24);
      run(ops.attention, 16);
      run(ops[encode], 8);
      pass.setBindGroup(0, layer[1]);
      run(ops.out, ...shapes.out);
      pass.setBindGroup(0, layer[2]);
      run(ops.ffnNorm);
      run(ops[encode], 8);
      run(ops.gateUp, ...shapes.gateUp);
      run(ops[encode], 24);
      pass.setBindGroup(0, layer[3]);
      run(ops.down, ...shapes.down);
      stats.blocks += 7;
    }
    if (!score) {
      run(ops.advance);
      return;
    }
    pass.setBindGroup(0, tables.head);
    run(ops.attNorm);
    run(ops[encode], 8);
    run(ops.head, ...shapes.head);
    run(ops.shortlist, 297);
    run(ops.choose);
    stats.heads++;
  }
  return { layout, record };
}
