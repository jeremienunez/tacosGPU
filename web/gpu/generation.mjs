// Private to the generation worker. device.mjs checks baseline WebGPU
// capabilities. q1.wgsl projects one row per workgroup. Rust selects
// matrices and plans the resident byte bound and maximum tile height.
import { connect, deviceLimits, GPUFailure } from "./device.mjs";

async function resource(name) {
  const response = await fetch(new URL(name, import.meta.url), { credentials: "omit" });
  if (!response.ok) throw new GPUFailure("BackendUnavailable");
  return response;
}

export async function prepare(env, budget) {
  if (!WebAssembly.Suspending || !WebAssembly.promising) throw new GPUFailure("NoJSPI");
  let runtime;
  const project = new WebAssembly.Suspending((...args) => runtime.project(...args));
  const module = await (await resource("../webgpu.wasm")).arrayBuffer();
  const { instance } = await WebAssembly.instantiate(module, { env: { ...env, project } });
  const wasm = instance.exports;
  if (budget < wasm.gpu_bytes()) throw new GPUFailure("InsufficientMemory");
  const generate = WebAssembly.promising(wasm.generate);
  const device = await connect(self.navigator.gpu);
  try {
    const rows = wasm.gpu_plan(...deviceLimits(device), budget);
    if (!rows) throw new GPUFailure("DeviceLimits");
    const shader = await (await resource("q1.wgsl")).text();
    runtime = await resident(device, shader, wasm, rows);
    return {
      wasm,
      async generate(bytes, limit) {
        runtime.reset();
        const status = await generate(bytes, limit);
        return { status, gpu: runtime.report() };
      },
    };
  } catch (e) {
    device.destroy();
    throw e;
  }
}

async function resident(device, code, wasm, tileRows) {
  let lost = false;
  device.lost.then(() => { lost = true; });
  // Each operation finishes before its result can be consumed by WASM.
  // Pop all scopes together to avoid additional round trips per row.
  async function checked(action) {
    if (lost) throw new GPUFailure("DeviceLost");
    device.pushErrorScope("internal");
    device.pushErrorScope("out-of-memory");
    device.pushErrorScope("validation");
    let operation;
    try {
      operation = action();
    } catch (e) {
      operation = Promise.reject(e);
    }
    const [result, ...errors] = await Promise.allSettled([
      operation, device.popErrorScope(), device.popErrorScope(), device.popErrorScope(),
    ]);
    if (lost) throw new GPUFailure("DeviceLost");
    if (result.status === "rejected" || errors.some(e => e.status === "rejected" || e.value)) {
      throw new GPUFailure("GPUError");
    }
    return result.value;
  }

  let gpuBytes = 0;
  const maximum = wasm.gpu_bytes();
  const usage = GPUBufferUsage;
  function allocate(size, flags) {
    if (gpuBytes + size > maximum) throw new GPUFailure("InsufficientMemory");
    gpuBytes += size;
    return device.createBuffer({ size, usage: flags });
  }
  const inputBytes = wasm.gpu_input_bytes();
  const outputBytes = wasm.gpu_output_bytes();
  const pipeline = await checked(() => {
    const module = device.createShaderModule({ code });
    return device.createComputePipelineAsync({
      layout: "auto", compute: { module, entryPoint: "project" },
    });
  });
  const { layout, x, y, readback } = await checked(() => {
    return {
      layout: pipeline.getBindGroupLayout(0),
      x: allocate(inputBytes, usage.STORAGE | usage.COPY_DST),
      y: allocate(outputBytes, usage.STORAGE | usage.COPY_SRC),
      readback: allocate(outputBytes, usage.COPY_DST | usage.MAP_READ),
    };
  });

  // Keys are offsets in the immutable verified GGUF. No JS view survives
  // a call, since Rust can grow memory between projection requests.
  const tables = new Map();
  function upload(offset, bytes, cols, rows) {
    const stride = cols / 128 * 18;
    if (bytes !== rows * stride || cols * 4 > inputBytes || rows * 4 > outputBytes) {
      throw new GPUFailure("InvalidShape");
    }
    const tiles = [];
    for (let first = 0; first < rows; first += tileRows) {
      const count = Math.min(tileRows, rows - first);
      const packed = allocate(count * stride, usage.STORAGE | usage.COPY_DST);
      device.queue.writeBuffer(packed, 0, wasm.memory.buffer, offset + first * stride, count * stride);
      const group = device.createBindGroup({ layout, entries: [
        { binding: 0, resource: { buffer: packed } },
        { binding: 1, resource: { buffer: x, size: cols * 4 } },
        { binding: 2, resource: { buffer: y } },
      ] });
      tiles.push({ group, first, count });
    }
    const table = { tiles, cols, rows };
    tables.set(offset, table);
    return table;
  }

  let stats;
  return {
    reset() {
      stats = { blocks: 0, heads: 0, dispatches: 0, uploads: 0 };
    },
    report() {
      return { ...stats, gpuBytes, tileRows, tables: tables.size };
    },
    project(head, packed, bytes, input, cols, output, rows) {
      return checked(async () => {
        let table = tables.get(packed >>> 0);
        if (!table) {
          table = upload(packed >>> 0, bytes, cols, rows);
          stats.uploads++;
        }
        if (table.cols !== cols || table.rows !== rows) throw new GPUFailure("InvalidShape");
        device.queue.writeBuffer(x, 0, wasm.memory.buffer, input >>> 0, cols * 4);
        const encoder = device.createCommandEncoder();
        for (const { group, first, count } of table.tiles) {
          const pass = encoder.beginComputePass();
          pass.setPipeline(pipeline);
          pass.setBindGroup(0, group);
          pass.dispatchWorkgroups(count);
          pass.end();
          encoder.copyBufferToBuffer(y, 0, readback, first * 4, count * 4);
          stats.dispatches++;
        }
        device.queue.submit([encoder.finish()]);
        await readback.mapAsync(GPUMapMode.READ, 0, rows * 4);
        try {
          const dst = new Float32Array(wasm.memory.buffer, output >>> 0, rows);
          dst.set(new Float32Array(readback.getMappedRange(0, rows * 4)));
        } finally {
          readback.unmap();
        }
        if (head) stats.heads++;
        else stats.blocks++;
      });
    },
  };
}
