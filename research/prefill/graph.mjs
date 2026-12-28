// Lab graph. The original decoder is selected for F32 and for controls.
export async function graph(device, code, integer) {
  if (!integer || (span === 1 && !split)) return original(device, code, integer);
  const layout = device.createBindGroupLayout({
    entries: ["storage", "read-only-storage", "read-only-storage", "read-only-storage", "storage"].map(
      (type, binding) => ({ binding, visibility: GPUShaderStage.COMPUTE, buffer: { type } }),
    ),
  });
  const pipelines = device.createPipelineLayout({ bindGroupLayouts: [layout] });
  const lanes = device.adapterInfo?.architecture === "xe-lpg" ? 4 : 16;
  const sizes = {
    qkv: [4096, 16, 0],
    out: [2048, 16, 1],
    gateUp: [12288, 16, 3],
    down: [2048, 48, 1],
    head: [151669, 16, 2],
  };
  async function compile(source, prompt) {
    const module = device.createShaderModule({ code: source });
    const entries = ["embed","attNorm","rotate","attention","ffnNorm","quantize","qkv","out","gateUp","down"];
    if (prompt) entries.push("advance");
    else {
      entries.push("head","shortlist","choose","advance");
      if (split) entries.push("combine");
    }
    const group = {};
    await Promise.all(entries.map(async name => {
      const compute = { module, entryPoint: name };
      let x = 1, y = 1;
      if (sizes[name]) {
        const [ROWS, WIDTH, MODE] = sizes[name];
        const LANES = prompt ? (lanes === 4 ? 1 : 4) : lanes;
        compute.entryPoint = "product";
        compute.constants = { ROWS, WIDTH, MODE, INTEGER: true, LANES };
        const count = Math.ceil(ROWS * LANES / 128);
        [x, y] = count <= 512 ? [count, 1] : [256, Math.ceil(count / 256)];
        if (MODE !== 2 && x*y*128 !== ROWS*LANES) throw Error("Invalid product grid");
      }
      const pipeline = await device.createComputePipelineAsync({ layout: pipelines, compute });
      group[name] = { pipeline, x, y };
    }));
    return group;
  }
  const [decode, prefix] = await Promise.all([compile(decodeCode, false), span > 1 && compile(promptCode, true)]);
  function record(pass, tables, score, stats, length, count = 1) {
    const prompt = !score && count > 1;
    const ops = prompt ? prefix : decode;
    function run(name, x, y) {
      const op = ops[name];
      pass.setPipeline(op.pipeline);
      const z = name === "advance" ? 1 : sizes[name] ? Math.ceil(count/4) : count;
      pass.dispatchWorkgroups(x ?? op.x, y ?? op.y, z);
      stats.dispatches++;
    }
    pass.setBindGroup(0, tables.head);
    run("embed", 32);
    for (const layer of tables.layers) {
      pass.setBindGroup(0, layer[0]);
      run("attNorm");
      run("quantize", 8);
      run("qkv");
      run("rotate", 24);
      if (split && !prompt) {
        run("attention", 16, Math.ceil(length/32));
        run("combine", 16);
      } else run("attention", 16);
      run("quantize", 8);
      pass.setBindGroup(0, layer[1]);
      run("out");
      pass.setBindGroup(0, layer[2]);
      run("ffnNorm");
      run("quantize", 8);
      run("gateUp");
      run("quantize", 24);
      pass.setBindGroup(0, layer[3]);
      run("down");
      stats.blocks += 7 * count;
    }
    if (!score) {
      run("advance");
      return;
    }
    pass.setBindGroup(0, tables.head);
    run("attNorm");
    run("quantize", 8);
    run("head");
    run("shortlist", 297);
    run("choose");
    stats.heads++;
  }
  return { layout, record, span };
}
